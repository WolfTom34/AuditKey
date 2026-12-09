//! Bounded macOS `EC` remediation plans and guarded adapter.
//!
//! H-05 option A: `REM01`, `REM04`, and `REM05` have native macOS commands and an independent
//! readback. `REM02`, `REM03`, and `REM06` return an explicit refusal because no verifiable
//! macOS backend is qualified. No command is inferred from a Windows plan.

use crate::ec_exec::{
    condition_verified, deferred, evidence_ref, projected_value, rollback_verified,
};
use crate::local_identity::run_bounded_command;
use crate::reason_codes::{
    EC_ELEVATION_REFUSED, EC_HELPER_REQUIRED, EC_HOST_NOT_MACOS, EC_MACOS_NOT_VERIFIABLE,
    EC_NO_PLAN, EC_PRE_STATE_DIVERGED, EC_PRE_STATE_UNREADABLE, EC_PROFILE_REFUSED,
    EC_TARGET_MISMATCH, EC_UNQUALIFIED_IN_PRODUCTION,
};
use aak_ports::{
    sha256_digest, ArtifactKind, BoundedCollectorOutput, CancelToken, CapabilitySupport,
    DataQuality, EcExecutionProfile, EcRemediationId, EcTargetParams, EnvironmentMode,
    EvidenceOrigin, EvidenceRef, ExecutionBudget, OriginTag, PortError, RemediationPort,
    SingleUseEcApproval, TargetOs,
};

const SHELL: &str = "sh";
const OSASCRIPT: &str = "osascript";
const ID: &str = "id";
const FIREWALL: &str = "/usr/libexec/ApplicationFirewall/socketfilterfw";
const SYSADMINCTL: &str = "sysadminctl";
const LAUNCHCTL: &str = "launchctl";

const FIREWALL_READ: &str = r#"out=$($FIREWALL --getglobalstate 2>/dev/null) || { echo '{}'; exit 1; }; case "$out" in *enabled*) printf '{"Enabled":true}\n';; *disabled*) printf '{"Enabled":false}\n';; *) echo '{}';; esac"#;
const GUEST_READ: &str = r#"out=$($SYSADMINCTL -guestAccount status 2>&1) || { echo '{}'; exit 1; }; case "$out" in *disabled*) printf '{"Enabled":false}\n';; *enabled*) printf '{"Enabled":true}\n';; *) echo '{}';; esac"#;
const SCREEN_SHARING_READ: &str = r#"out=$($LAUNCHCTL print-disabled system 2>/dev/null) || { echo '{}'; exit 1; }; case "$out" in *'"com.apple.screensharing" => enabled'*) printf '{"Enabled":true}\n';; *'"com.apple.screensharing" => disabled'*) printf '{"Enabled":false}\n';; *) echo '{}';; esac"#;

/// Exact macOS command plan for one EC.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MacEcCommandPlan {
    /// Remediation.
    pub remediation: EcRemediationId,
    /// Read the current state as a bounded JSON object.
    pub read_script: String,
    /// Apply the approved change.
    pub write_script: String,
    /// Restore the captured value.
    pub rollback_script: String,
}

/// Builds the exact macOS plan for a supported EC and target.
///
/// Dispatches to the registered macOS action families.
#[must_use]
pub fn plan_for_macos(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    crate::ec_dispatch::macos_plan(remediation, target)
}

/// Legacy macOS family: REM01, REM04, and REM05.
#[must_use]
pub(crate) fn legacy_plan_macos(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    let read_script = match (remediation, target) {
        (EcRemediationId::Rem01EnableFirewall, EcTargetParams::MacOsFirewall) => FIREWALL_READ,
        (EcRemediationId::Rem04DisableGuestAccount, EcTargetParams::MacOsGuestAccount) => {
            GUEST_READ
        }
        (EcRemediationId::Rem05DisableExposedService, EcTargetParams::MacOsRemoteManagement) => {
            SCREEN_SHARING_READ
        }
        _ => return None,
    };
    let (write_script, rollback_script) = match remediation {
        EcRemediationId::Rem01EnableFirewall => (
            format!("{FIREWALL} --setglobalstate on"),
            format!("{FIREWALL} --setglobalstate off"),
        ),
        EcRemediationId::Rem04DisableGuestAccount => (
            format!("{SYSADMINCTL} -guestAccount off"),
            format!("{SYSADMINCTL} -guestAccount on"),
        ),
        EcRemediationId::Rem05DisableExposedService => (
            format!("{LAUNCHCTL} disable system/com.apple.screensharing"),
            format!("{LAUNCHCTL} enable system/com.apple.screensharing"),
        ),
        _ => return None,
    };
    Some(MacEcCommandPlan {
        remediation,
        read_script: read_script
            .replace("$FIREWALL", FIREWALL)
            .replace("$SYSADMINCTL", SYSADMINCTL)
            .replace("$LAUNCHCTL", LAUNCHCTL),
        write_script,
        rollback_script,
    })
}

/// Guarded macOS EC adapter; refused until an explicit lab or qualified profile is selected.
pub struct RealMacRemediationAdapter {
    target_os: TargetOs,
    profile: EcExecutionProfile,
    environment: EnvironmentMode,
    qualified_actions: Vec<EcRemediationId>,
    helper_path: Option<std::path::PathBuf>,
    helper: std::cell::RefCell<Option<crate::macos_helper::MacHelperClient>>,
}

impl std::fmt::Debug for RealMacRemediationAdapter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RealMacRemediationAdapter")
            .field("target_os", &self.target_os)
            .field("profile", &self.profile)
            .field("environment", &self.environment)
            .field("qualified_actions", &self.qualified_actions)
            .field("helper", &self.helper_path.is_some())
            .finish()
    }
}

impl RealMacRemediationAdapter {
    /// Creates a refusing adapter for the declared target OS.
    #[must_use]
    pub const fn for_os(target_os: TargetOs) -> Self {
        Self {
            target_os,
            profile: EcExecutionProfile::Refused,
            environment: EnvironmentMode::Production,
            qualified_actions: Vec::new(),
            helper_path: None,
            helper: std::cell::RefCell::new(None),
        }
    }

    /// Detects the current OS and stays refused.
    #[must_use]
    pub fn detect() -> Self {
        Self::for_os(crate::local_identity::detect_target_os())
    }

    /// Lab profile: `TEST` only, single-use approval, never qualified.
    #[must_use]
    pub fn lab_unqualified() -> Self {
        Self {
            target_os: TargetOs::MacOs,
            profile: EcExecutionProfile::LabUnqualified,
            environment: EnvironmentMode::Test,
            qualified_actions: Vec::new(),
            helper_path: None,
            helper: std::cell::RefCell::new(None),
        }
    }

    /// Production profile, only for actions with recorded lab evidence.
    #[must_use]
    pub fn qualified(actions: impl IntoIterator<Item = EcRemediationId>) -> Self {
        Self {
            target_os: TargetOs::MacOs,
            profile: EcExecutionProfile::ProductionQualified,
            environment: EnvironmentMode::Production,
            qualified_actions: actions.into_iter().collect(),
            helper_path: None,
            helper: std::cell::RefCell::new(None),
        }
    }

    /// Binds the adapter to an explicit environment mode.
    #[must_use]
    pub const fn with_environment(mut self, environment: EnvironmentMode) -> Self {
        self.environment = environment;
        self
    }

    /// Uses the short-lived privileged helper for all reads and writes.
    #[must_use]
    pub fn with_helper_path(mut self, path: std::path::PathBuf) -> Self {
        self.helper_path = Some(path);
        self
    }

    fn helper_client(
        &self,
    ) -> Result<std::cell::RefMut<'_, crate::macos_helper::MacHelperClient>, PortError> {
        let mut slot = self.helper.borrow_mut();
        if slot.is_none() {
            let path = self
                .helper_path
                .as_ref()
                .ok_or(PortError::CapabilityUnavailable(EC_NO_PLAN))?;
            *slot = Some(crate::macos_helper::MacHelperClient::start(path)?);
        }
        Ok(std::cell::RefMut::map(slot, |value| {
            value.as_mut().expect("helper initialized")
        }))
    }

    fn helper_request(
        &self,
        operation: &str,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        before_state: Option<&[u8]>,
        approval: Option<crate::macos_helper::MacHelperApproval>,
    ) -> Result<crate::macos_helper::MacHelperOutput, PortError> {
        let result = {
            let mut helper = self.helper_client()?;
            helper.request(operation, remediation, target, before_state, approval)
        };
        if result.is_err() {
            // A dead or restarted helper must be re-authorized on the next operation.
            self.helper.borrow_mut().take();
        }
        result
    }

    /// Whether the adapter claims a qualified backend.
    #[must_use]
    pub fn has_any_qualification(&self) -> bool {
        matches!(self.profile, EcExecutionProfile::ProductionQualified)
            && !self.qualified_actions.is_empty()
    }

    /// Current execution profile.
    #[must_use]
    pub const fn profile(&self) -> EcExecutionProfile {
        self.profile
    }

    /// Declared support for `os`, independent of any runtime guard.
    fn support_for(&self, remediation: EcRemediationId, os: TargetOs) -> CapabilitySupport {
        if os != TargetOs::MacOs {
            return CapabilitySupport::NotApplicableWithReason { reason_code: 16 };
        }
        match remediation {
            remediation if crate::ec_dispatch::macos_plan_available(remediation) => {
                match self.profile {
                    EcExecutionProfile::Refused => CapabilitySupport::Unavailable {
                        reason_code: EC_PROFILE_REFUSED,
                    },
                    EcExecutionProfile::LabUnqualified => CapabilitySupport::ImplementedUntested,
                    EcExecutionProfile::ProductionQualified => {
                        if self.qualified_actions.contains(&remediation) {
                            CapabilitySupport::AvailableVerified
                        } else {
                            CapabilitySupport::Unavailable {
                                reason_code: EC_UNQUALIFIED_IN_PRODUCTION,
                            }
                        }
                    }
                }
            }
            EcRemediationId::Rem02EnableRealtimeAv
            | EcRemediationId::Rem06RestrictInboundRule
            | EcRemediationId::Rem09DiskEncryption => CapabilitySupport::Unavailable {
                reason_code: EC_MACOS_NOT_VERIFIABLE,
            },
            // D14: REM17 has no native host UPnP service on macOS.
            EcRemediationId::Rem17UpnpHost => {
                CapabilitySupport::NotApplicableWithReason { reason_code: 16 }
            }
            // D14: macOS has no supported global USB mass-storage policy.
            EcRemediationId::Rem19UsbPolicy => CapabilitySupport::Unavailable {
                reason_code: EC_MACOS_NOT_VERIFIABLE,
            },
            // The guard arm above covers every registered macOS family; this keeps the match
            // total if a future variant is added before its family.
            _ => CapabilitySupport::SpecifiedNotDelivered,
        }
    }

    fn guard(
        &self,
        approval: &SingleUseEcApproval,
        target: &EcTargetParams,
        current_before_digest: [u8; 32],
    ) -> Result<(), PortError> {
        let profile_allowed = match self.profile {
            EcExecutionProfile::Refused => {
                return Err(PortError::CapabilityUnavailable(EC_PROFILE_REFUSED));
            }
            EcExecutionProfile::LabUnqualified => {
                self.environment == EnvironmentMode::Test && self.target_os == TargetOs::MacOs
            }
            EcExecutionProfile::ProductionQualified => {
                self.environment == EnvironmentMode::Production && self.target_os == TargetOs::MacOs
            }
        };
        if !profile_allowed {
            return Err(PortError::CapabilityUnavailable(
                EC_UNQUALIFIED_IN_PRODUCTION,
            ));
        }
        if self.profile == EcExecutionProfile::ProductionQualified
            && !self.qualified_actions.contains(&approval.remediation)
        {
            return Err(PortError::CapabilityUnavailable(
                EC_UNQUALIFIED_IN_PRODUCTION,
            ));
        }
        if !target.is_valid()
            || approval.consumed
            || approval.before_state_digest != current_before_digest
            || target.digest() != approval.target_digest
            || target.kind() != approval.target_kind
        {
            return Err(PortError::CapabilityUnavailable(EC_TARGET_MISMATCH));
        }
        if plan_for_macos(approval.remediation, target).is_none() {
            return Err(PortError::CapabilityUnavailable(EC_NO_PLAN));
        }
        Ok(())
    }

    fn run_script(
        script: &str,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<crate::local_identity::CommandOutput, PortError> {
        run_bounded_command(SHELL, &["-c", script], budget, cancel)
    }

    fn read_text(
        script: &str,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<String, PortError> {
        let output = Self::run_script(script, budget, cancel).map_err(|error| match error {
            PortError::CapabilityUnavailable(_) => {
                PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE)
            }
            other => other,
        })?;
        if output.status_code != Some(0) {
            return Err(PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    fn is_elevated(budget: ExecutionBudget, cancel: &CancelToken) -> Result<bool, PortError> {
        let output = run_bounded_command(ID, &["-u"], budget, cancel)?;
        Ok(output.status_code == Some(0) && String::from_utf8_lossy(&output.stdout).trim() == "0")
    }

    fn apply(
        script: &str,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<i32, PortError> {
        if Self::is_elevated(budget, cancel)? {
            let output = Self::run_script(script, budget, cancel)?;
            return Ok(output.status_code.unwrap_or(-1));
        }
        let applescript = format!(
            "do shell script \"{}\" with administrator privileges",
            escape_applescript(script)
        );
        let output = run_bounded_command(OSASCRIPT, &["-e", &applescript], budget, cancel)?;
        if output.status_code != Some(0) {
            return Err(PortError::CapabilityUnavailable(EC_ELEVATION_REFUSED));
        }
        Ok(0)
    }

    fn read_script_text(
        &self,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        operation: &str,
        script: &str,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<String, PortError> {
        if self.helper_path.is_some() {
            let output = self.helper_request(operation, remediation, target, None, None)?;
            if output.exit != 0 {
                return Err(PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE));
            }
            return Ok(output.stdout.trim().to_owned());
        }
        // Defence in depth: the orchestrator refuses a missing helper before constructing a
        // qualified adapter, so this is reachable only through direct adapter construction.
        if matches!(self.profile, EcExecutionProfile::ProductionQualified) {
            return Err(PortError::CapabilityUnavailable(EC_HELPER_REQUIRED));
        }
        Self::read_text(script, budget, cancel)
    }

    fn apply_script(
        &self,
        approval: &SingleUseEcApproval,
        target: &EcTargetParams,
        before_state: &[u8],
        script: &str,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<i32, PortError> {
        if self.helper_path.is_some() {
            let helper_approval = crate::macos_helper::MacHelperApproval {
                id: approval.approval_id,
                target_digest: approval.target_digest,
                before_state_digest: approval.before_state_digest,
            };
            let output = self.helper_request(
                "write",
                approval.remediation,
                target,
                Some(before_state),
                Some(helper_approval),
            )?;
            return Ok(output.exit);
        }
        if matches!(self.profile, EcExecutionProfile::ProductionQualified) {
            return Err(PortError::CapabilityUnavailable(EC_HELPER_REQUIRED));
        }
        Self::apply(script, budget, cancel)
    }
}

/// Escapes a fixed shell script for embedding in one AppleScript string literal.
fn escape_applescript(script: &str) -> String {
    script.replace('\\', "\\\\").replace('"', "\\\"")
}

impl RemediationPort for RealMacRemediationAdapter {
    fn remediation_support(&self, remediation: EcRemediationId, os: TargetOs) -> CapabilitySupport {
        self.support_for(remediation, os)
    }

    fn execute_ec_remediation(
        &mut self,
        approval: &mut SingleUseEcApproval,
        target: &EcTargetParams,
        current_before_digest: [u8; 32],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<EvidenceRef, PortError> {
        self.guard(approval, target, current_before_digest)?;
        if !cfg!(target_os = "macos") {
            return Err(PortError::CapabilityUnavailable(EC_HOST_NOT_MACOS));
        }
        let plan = plan_for_macos(approval.remediation, target)
            .ok_or(PortError::CapabilityUnavailable(EC_NO_PLAN))?;
        let pre_text = self.read_script_text(
            approval.remediation,
            target,
            "read",
            &plan.read_script,
            budget,
            cancel,
        )?;
        let pre_digest = sha256_digest(pre_text.as_bytes());
        if pre_digest != current_before_digest || pre_digest != approval.before_state_digest {
            return Err(PortError::CapabilityUnavailable(EC_PRE_STATE_DIVERGED));
        }
        approval.consumed = true;
        if condition_verified(approval.remediation, target, &pre_text) == Some(true) {
            // Already compliant: consume the approval but perform no write.
            return Ok(evidence_ref(
                approval.remediation,
                target,
                &pre_digest,
                &pre_text,
                0,
                true,
            ));
        }
        let exit_code = self.apply_script(
            approval,
            target,
            pre_text.as_bytes(),
            &plan.write_script,
            budget,
            cancel,
        )?;
        let post_text = self.read_script_text(
            approval.remediation,
            target,
            "verify",
            &plan.read_script,
            budget,
            &CancelToken::new(),
        )?;
        let verified =
            condition_verified(approval.remediation, target, &post_text).unwrap_or(false);
        Ok(evidence_ref(
            approval.remediation,
            target,
            &pre_digest,
            &post_text,
            exit_code,
            verified,
        ))
    }

    fn verify_remediation_independently(
        &self,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if matches!(self.profile, EcExecutionProfile::Refused) {
            return Err(PortError::CapabilityUnavailable(EC_PROFILE_REFUSED));
        }
        let plan = plan_for_macos(remediation, target)
            .ok_or(PortError::CapabilityUnavailable(EC_NO_PLAN))?;
        let text = self.read_script_text(
            remediation,
            target,
            "verify",
            &plan.read_script,
            budget,
            &CancelToken::default(),
        )?;
        let (quality, observation_code) = if deferred(&text) {
            (DataQuality::Valid, 2)
        } else {
            match condition_verified(remediation, target, &text) {
                Some(true) => (DataQuality::Valid, 1),
                Some(false) => (DataQuality::Valid, 3),
                None => (DataQuality::Unknown, 0),
            }
        };
        Ok(BoundedCollectorOutput {
            evidence_ref: EvidenceRef {
                sha256: sha256_digest(text.as_bytes()),
                revision: 1,
                len_kb: u16::try_from(text.len().saturating_add(1023) / 1024)
                    .unwrap_or(u16::MAX)
                    .max(1),
                origin_tag: OriginTag::Real,
                kind: ArtifactKind::HostEvidence,
            },
            support: self.support_for(remediation, self.target_os),
            quality,
            origin: EvidenceOrigin::Real,
            observation_code,
        })
    }

    fn read_pre_state(
        &self,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<([u8; 32], Vec<u8>), PortError> {
        let plan = plan_for_macos(remediation, target)
            .ok_or(PortError::CapabilityUnavailable(EC_NO_PLAN))?;
        let text = self.read_script_text(
            remediation,
            target,
            "read",
            &plan.read_script,
            budget,
            &CancelToken::default(),
        )?;
        Ok((sha256_digest(text.as_bytes()), text.into_bytes()))
    }

    fn rollback_ec_remediation(
        &mut self,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        before_state: &[u8],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if matches!(self.profile, EcExecutionProfile::Refused) {
            return Err(PortError::CapabilityUnavailable(EC_PROFILE_REFUSED));
        }
        if !cfg!(target_os = "macos") {
            return Err(PortError::CapabilityUnavailable(EC_HOST_NOT_MACOS));
        }
        if self.profile == EcExecutionProfile::LabUnqualified
            && self.environment != EnvironmentMode::Test
        {
            return Err(PortError::CapabilityUnavailable(
                EC_UNQUALIFIED_IN_PRODUCTION,
            ));
        }
        let before_text = std::str::from_utf8(before_state)
            .map_err(|_| PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE))?;
        let before_value = projected_value(remediation, target, before_text)
            .ok_or(PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE))?;
        let plan = plan_for_macos(remediation, target)
            .ok_or(PortError::CapabilityUnavailable(EC_NO_PLAN))?;
        let current_text = self.read_script_text(
            remediation,
            target,
            "verify",
            &plan.read_script,
            budget,
            cancel,
        )?;
        let current = projected_value(remediation, target, &current_text)
            .ok_or(PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE))?;
        let rollback_script =
            match crate::ec_dispatch::macos_rollback_command(remediation, target, before_text) {
                crate::ec_dispatch::EcRollbackCommand::Fixed => plan.rollback_script.clone(),
                crate::ec_dispatch::EcRollbackCommand::FromState(script) => script,
                crate::ec_dispatch::EcRollbackCommand::Invalid => {
                    return Err(PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE));
                }
            };
        if current != before_value {
            if self.helper_path.is_some() {
                let _ =
                    self.helper_request("rollback", remediation, target, Some(before_state), None)?;
            } else {
                if matches!(self.profile, EcExecutionProfile::ProductionQualified) {
                    return Err(PortError::CapabilityUnavailable(EC_HELPER_REQUIRED));
                }
                Self::apply(&rollback_script, budget, cancel)?;
            }
        }
        let after_text = self.read_script_text(
            remediation,
            target,
            "verify",
            &plan.read_script,
            budget,
            cancel,
        )?;
        let (quality, observation_code) =
            match rollback_verified(remediation, target, before_text, &after_text) {
                Some(true) => (DataQuality::Valid, 1),
                Some(false) => (DataQuality::Valid, 3),
                None => (DataQuality::Unknown, 0),
            };
        Ok(BoundedCollectorOutput {
            evidence_ref: EvidenceRef {
                sha256: sha256_digest(after_text.as_bytes()),
                revision: 1,
                len_kb: u16::try_from(after_text.len().saturating_add(1023) / 1024)
                    .unwrap_or(u16::MAX)
                    .max(1),
                origin_tag: OriginTag::Real,
                kind: ArtifactKind::HostEvidence,
            },
            support: self.support_for(remediation, self.target_os),
            quality,
            origin: EvidenceOrigin::Real,
            observation_code,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_plans_cover_only_the_three_supported_remediations() {
        assert!(plan_for_macos(
            EcRemediationId::Rem01EnableFirewall,
            &EcTargetParams::MacOsFirewall
        )
        .is_some());
        assert!(plan_for_macos(
            EcRemediationId::Rem04DisableGuestAccount,
            &EcTargetParams::MacOsGuestAccount
        )
        .is_some());
        assert!(plan_for_macos(
            EcRemediationId::Rem05DisableExposedService,
            &EcTargetParams::MacOsRemoteManagement
        )
        .is_some());
        assert!(plan_for_macos(
            EcRemediationId::Rem02EnableRealtimeAv,
            &EcTargetParams::MacOsFirewall
        )
        .is_none());
        assert!(plan_for_macos(
            EcRemediationId::Rem03SessionLockTimeout,
            &EcTargetParams::MacOsGuestAccount
        )
        .is_none());
        assert!(plan_for_macos(
            EcRemediationId::Rem06RestrictInboundRule,
            &EcTargetParams::MacOsRemoteManagement
        )
        .is_none());
    }

    #[test]
    fn macos_scripts_are_fixed_and_emit_json() {
        let plan = plan_for_macos(
            EcRemediationId::Rem05DisableExposedService,
            &EcTargetParams::MacOsRemoteManagement,
        )
        .expect("plan");
        assert!(plan.read_script.contains("print-disabled"));
        assert!(plan.read_script.contains("\"Enabled\""));
        assert!(plan
            .write_script
            .ends_with("disable system/com.apple.screensharing"));
        assert!(plan
            .rollback_script
            .ends_with("enable system/com.apple.screensharing"));
        assert!(!plan.write_script.contains("bash"));
    }

    #[test]
    fn macos_support_is_honest_and_refused_by_default() {
        let refused = RealMacRemediationAdapter::for_os(TargetOs::MacOs);
        assert_eq!(
            refused.remediation_support(EcRemediationId::Rem01EnableFirewall, TargetOs::MacOs),
            CapabilitySupport::Unavailable {
                reason_code: EC_PROFILE_REFUSED
            }
        );
        assert_eq!(
            refused.remediation_support(EcRemediationId::Rem02EnableRealtimeAv, TargetOs::MacOs),
            CapabilitySupport::Unavailable {
                reason_code: EC_MACOS_NOT_VERIFIABLE
            }
        );
        assert_eq!(
            refused.remediation_support(EcRemediationId::Rem01EnableFirewall, TargetOs::Windows),
            CapabilitySupport::NotApplicableWithReason { reason_code: 16 }
        );
        let lab = RealMacRemediationAdapter::lab_unqualified();
        assert_eq!(
            lab.remediation_support(EcRemediationId::Rem05DisableExposedService, TargetOs::MacOs),
            CapabilitySupport::ImplementedUntested
        );
        assert!(!lab.has_any_qualification());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_read_only_prestate_probes_are_available_in_lab() {
        let adapter = RealMacRemediationAdapter::lab_unqualified();
        let budget = ExecutionBudget {
            timeout_ms: 5_000,
            max_output_bytes: 65_536,
        };
        for (remediation, target) in [
            (
                EcRemediationId::Rem01EnableFirewall,
                EcTargetParams::MacOsFirewall,
            ),
            (
                EcRemediationId::Rem04DisableGuestAccount,
                EcTargetParams::MacOsGuestAccount,
            ),
            (
                EcRemediationId::Rem05DisableExposedService,
                EcTargetParams::MacOsRemoteManagement,
            ),
        ] {
            let (digest, raw) = adapter
                .read_pre_state(remediation, &target, budget)
                .unwrap_or_else(|error| panic!("{remediation:?}: {error:?}"));
            assert_ne!(digest, [0u8; 32]);
            assert!(!raw.is_empty());
            let projected = projected_value(
                remediation,
                &target,
                std::str::from_utf8(&raw).expect("utf8"),
            );
            if remediation == EcRemediationId::Rem05DisableExposedService && projected.is_none() {
                // A CI host may not expose the screen-sharing launchd override. The adapter
                // reports it as unreadable rather than inventing a state; acceptance must run on
                // a host where the service exists.
                assert_eq!(raw, b"{}");
                continue;
            }
            assert!(projected.is_some());
        }
    }

    #[test]
    fn applescript_embedding_escapes_quotes_and_backslashes() {
        assert_eq!(
            escape_applescript(r#"/bin/echo "a\b""#),
            r#"/bin/echo \"a\\b\""#
        );
    }

    #[test]
    fn macos_guard_refuses_a_windows_target_shape() {
        let mut adapter = RealMacRemediationAdapter::lab_unqualified();
        let target = EcTargetParams::FirewallProfile {
            profile: aak_ports::FirewallProfileId::Private,
        };
        let approval = SingleUseEcApproval {
            approval_id: 1,
            audit_id: aak_ports::AuditId([1; 16]),
            asset_id: aak_ports::AssetId([2; 16]),
            remediation: EcRemediationId::Rem01EnableFirewall,
            target_digest: target.digest(),
            target_kind: target.kind(),
            before_state_digest: [0u8; 32],
            consumed: false,
        };
        assert_eq!(
            adapter.execute_ec_remediation(
                &mut { approval },
                &target,
                [0u8; 32],
                ExecutionBudget {
                    timeout_ms: 10,
                    max_output_bytes: 1_024,
                },
                &CancelToken::default(),
            ),
            Err(PortError::CapabilityUnavailable(EC_NO_PLAN))
        );
    }

    #[test]
    fn qualified_macos_adapter_requires_the_helper() {
        let adapter = RealMacRemediationAdapter::qualified([EcRemediationId::Rem01EnableFirewall]);
        let error = adapter
            .read_script_text(
                EcRemediationId::Rem01EnableFirewall,
                &EcTargetParams::MacOsFirewall,
                "read",
                "true",
                ExecutionBudget {
                    timeout_ms: 10,
                    max_output_bytes: 1_024,
                },
                &CancelToken::default(),
            )
            .unwrap_err();
        assert_eq!(error, PortError::CapabilityUnavailable(EC_HELPER_REQUIRED));
    }
}
