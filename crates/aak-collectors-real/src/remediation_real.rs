//! Bounded `EC` remediation plans and guarded real adapter.
//!
//! The plans are exact PowerShell command templates for the Windows-first EC scope. Execution is
//! gated by an explicit [`EcExecutionProfile`], refuses `PRODUCTION` in the lab profile, and only
//! trusts the independent readback — never the command exit code.

use crate::ec_exec::{
    condition_verified, deferred, elevation_launcher, elevation_reported, post_condition,
    projected_value, rollback_verified, POWERSHELL, POWERSHELL_ARGS,
};
use crate::local_identity::run_bounded_command;
use crate::reason_codes::{
    EC_ELEVATION_REFUSED, EC_HOST_NOT_WINDOWS, EC_NO_PLAN, EC_PRE_STATE_DIVERGED,
    EC_PRE_STATE_UNREADABLE, EC_PROFILE_REFUSED, EC_TARGET_MISMATCH, EC_UNQUALIFIED_IN_PRODUCTION,
};
use aak_ports::{
    is_safe_ec_token, sha256_digest, ArtifactKind, BoundedCollectorOutput, CancelToken,
    CapabilitySupport, DataQuality, EcExecutionProfile, EcRemediationId, EcTargetParams,
    EnvironmentMode, EvidenceOrigin, EvidenceRef, ExecutionBudget, OriginTag, PortError,
    RemediationPort, SingleUseEcApproval, TargetOs,
};
use zeroize::Zeroizing;

/// Read/write/verify command plan for one EC.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EcCommandPlan {
    /// Remediation.
    pub remediation: EcRemediationId,
    /// Read the current state.
    pub read_command: String,
    /// Apply the bounded change.
    pub write_command: String,
    /// Independently re-read the condition.
    pub verify_command: String,
    /// Restore the value captured before the remediation.
    pub rollback_command: String,
}

/// Builds the exact command plan for a supported Windows EC.
///
/// Dispatches to the registered action families. Read and verify commands project a single
/// boolean as JSON so the readback is unambiguous.
#[must_use]
pub fn plan_for(remediation: EcRemediationId, target: &EcTargetParams) -> Option<EcCommandPlan> {
    crate::ec_dispatch::windows_plan(remediation, target)
}

/// Legacy Windows family: REM01, REM02, REM04, and REM06.
#[must_use]
pub(crate) fn legacy_plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<EcCommandPlan> {
    match (remediation, target) {
        (EcRemediationId::Rem01EnableFirewall, EcTargetParams::FirewallProfile { profile }) => {
            let profile = profile.windows_name();
            Some(EcCommandPlan {
                remediation,
                read_command: format!(
                    "Get-NetFirewallProfile -Profile {profile} | Select-Object Enabled | ConvertTo-Json -Compress"
                ),
                write_command: format!("Set-NetFirewallProfile -Profile {profile} -Enabled True"),
                verify_command: format!(
                    "Get-NetFirewallProfile -Profile {profile} | Select-Object Enabled | ConvertTo-Json -Compress"
                ),
                rollback_command: format!(
                    "Set-NetFirewallProfile -Profile {profile} -Enabled False"
                ),
            })
        }
        (EcRemediationId::Rem02EnableRealtimeAv, EcTargetParams::DefenderRealtime) => {
            Some(EcCommandPlan {
                remediation,
                read_command:
                    "Get-MpComputerStatus | Select-Object RealTimeProtectionEnabled | ConvertTo-Json -Compress"
                        .into(),
                write_command: "Set-MpPreference -DisableRealtimeMonitoring $false".into(),
                verify_command:
                    "Get-MpComputerStatus | Select-Object RealTimeProtectionEnabled | ConvertTo-Json -Compress"
                        .into(),
                rollback_command: "Set-MpPreference -DisableRealtimeMonitoring $true".into(),
            })
        }
        (EcRemediationId::Rem04DisableGuestAccount, EcTargetParams::GuestAccount { sid })
            if is_safe_ec_token(sid) =>
        {
            Some(EcCommandPlan {
                remediation,
                read_command: format!(
                    "Get-LocalUser -SID '{sid}' | Select-Object Enabled | ConvertTo-Json -Compress"
                ),
                write_command: format!("Disable-LocalUser -SID '{sid}'"),
                verify_command: format!(
                    "Get-LocalUser -SID '{sid}' | Select-Object Enabled | ConvertTo-Json -Compress"
                ),
                rollback_command: format!("Enable-LocalUser -SID '{sid}'"),
            })
        }
        (EcRemediationId::Rem06RestrictInboundRule, EcTargetParams::InboundRule { rule_name })
            if is_safe_ec_token(rule_name) =>
        {
            Some(EcCommandPlan {
                remediation,
                read_command: format!(
                    "Get-NetFirewallRule -DisplayName '{rule_name}' | Select-Object Enabled | ConvertTo-Json -Compress"
                ),
                write_command: format!("Disable-NetFirewallRule -DisplayName '{rule_name}'"),
                verify_command: format!(
                    "Get-NetFirewallRule -DisplayName '{rule_name}' | Select-Object Enabled | ConvertTo-Json -Compress"
                ),
                rollback_command: format!("Enable-NetFirewallRule -DisplayName '{rule_name}'"),
            })
        }
        _ => None,
    }
}

/// Guarded real EC adapter.
///
/// `Refused` is the default. `LabUnqualified` executes only in `TEST`, marks every result
/// `IMPLEMENTED_UNTESTED`, and never claims qualification.
#[derive(Clone, PartialEq, Eq)]
pub struct RealRemediationAdapter {
    target_os: TargetOs,
    profile: EcExecutionProfile,
    environment: EnvironmentMode,
    generated_secret: Option<Zeroizing<Vec<u8>>>,
    qualified_actions: Vec<EcRemediationId>,
}

impl std::fmt::Debug for RealRemediationAdapter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RealRemediationAdapter")
            .field("target_os", &self.target_os)
            .field("profile", &self.profile)
            .field("environment", &self.environment)
            .field(
                "generated_secret",
                &self.generated_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .field("qualified_actions", &self.qualified_actions)
            .finish()
    }
}

impl RealRemediationAdapter {
    /// Creates a refusing adapter for the target OS.
    #[must_use]
    pub const fn for_os(target_os: TargetOs) -> Self {
        Self {
            target_os,
            profile: EcExecutionProfile::Refused,
            environment: EnvironmentMode::Production,
            generated_secret: None,
            qualified_actions: Vec::new(),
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
            target_os: TargetOs::Windows,
            profile: EcExecutionProfile::LabUnqualified,
            environment: EnvironmentMode::Test,
            generated_secret: None,
            qualified_actions: Vec::new(),
        }
    }

    /// Production profile, only for actions with recorded lab evidence.
    #[must_use]
    pub fn qualified(actions: impl IntoIterator<Item = EcRemediationId>) -> Self {
        Self {
            target_os: TargetOs::Windows,
            profile: EcExecutionProfile::ProductionQualified,
            environment: EnvironmentMode::Production,
            generated_secret: None,
            qualified_actions: actions.into_iter().collect(),
        }
    }

    /// Binds the adapter to an explicit environment mode.
    #[must_use]
    pub const fn with_environment(mut self, environment: EnvironmentMode) -> Self {
        self.environment = environment;
        self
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

    /// Declared support for one remediation on `os`, independent of any runtime guard.
    fn support_for(&self, remediation: EcRemediationId, os: TargetOs) -> CapabilitySupport {
        if os != TargetOs::Windows {
            return CapabilitySupport::NotApplicableWithReason { reason_code: 16 };
        }
        if !crate::ec_dispatch::windows_plan_available(remediation) {
            return CapabilitySupport::SpecifiedNotDelivered;
        }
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
                self.environment == EnvironmentMode::Test && self.target_os == TargetOs::Windows
            }
            EcExecutionProfile::ProductionQualified => {
                self.environment == EnvironmentMode::Production
                    && self.target_os == TargetOs::Windows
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
        if post_condition(approval.remediation, target).is_none() {
            return Err(PortError::CapabilityUnavailable(EC_NO_PLAN));
        }
        Ok(())
    }

    fn run_powershell(
        script: &str,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<crate::local_identity::CommandOutput, PortError> {
        let mut args = POWERSHELL_ARGS.to_vec();
        args.push(script);
        run_bounded_command(POWERSHELL, &args, budget, cancel)
    }

    fn read_text(
        script: &str,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<String, PortError> {
        let output = Self::run_powershell(script, budget, cancel).map_err(|error| match error {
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
        let output = Self::run_powershell(
            "([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent())\
             .IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)",
            budget,
            cancel,
        )?;
        Ok(elevation_reported(&String::from_utf8_lossy(&output.stdout)))
    }

    /// Applies the write command, elevating for this single operation only.
    fn apply(
        script: &str,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<i32, PortError> {
        if Self::is_elevated(budget, cancel)? {
            let output = Self::run_powershell(script, budget, cancel)?;
            return Ok(output.status_code.unwrap_or(-1));
        }
        let output = Self::run_powershell(&elevation_launcher(script), budget, cancel)?;
        let text = String::from_utf8_lossy(&output.stdout);
        text.trim()
            .parse::<i32>()
            .map_err(|_| PortError::CapabilityUnavailable(EC_ELEVATION_REFUSED))
    }

    fn evidence(
        remediation: EcRemediationId,
        target: &EcTargetParams,
        pre_digest: &[u8; 32],
        post_text: &str,
        exit_code: i32,
        verified: bool,
    ) -> EvidenceRef {
        crate::ec_exec::evidence_ref(
            remediation,
            target,
            pre_digest,
            post_text,
            exit_code,
            verified,
        )
    }
}

impl RemediationPort for RealRemediationAdapter {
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
        if !cfg!(windows) {
            return Err(PortError::CapabilityUnavailable(EC_HOST_NOT_WINDOWS));
        }
        let plan = plan_for(approval.remediation, target)
            .ok_or(PortError::CapabilityUnavailable(EC_NO_PLAN))?;

        let pre_text = Self::read_text(&plan.read_command, budget, cancel)?;
        let pre_digest = sha256_digest(pre_text.as_bytes());
        if pre_digest != current_before_digest || pre_digest != approval.before_state_digest {
            return Err(PortError::CapabilityUnavailable(EC_PRE_STATE_DIVERGED));
        }
        approval.consumed = true;
        if condition_verified(approval.remediation, target, &pre_text) == Some(true) {
            // Already compliant: consume the approval but perform no write.
            return Ok(Self::evidence(
                approval.remediation,
                target,
                &pre_digest,
                &pre_text,
                0,
                true,
            ));
        }

        let exit_code = Self::apply(&plan.write_command, budget, cancel)?;
        // Past the effect boundary, cancellation must not skip the readback: use a fresh token
        // and let the bounded verification command decide from the actual post-state.
        let post_text = Self::read_text(&plan.verify_command, budget, &CancelToken::new())?;
        let mut verified =
            condition_verified(approval.remediation, target, &post_text).unwrap_or(false);
        if approval.remediation == EcRemediationId::Rem09DiskEncryption {
            match crate::remediation_windows_encryption::parse_recovery_key(&post_text) {
                Some(key) => {
                    self.generated_secret = Some(Zeroizing::new(key.into_bytes()));
                }
                None => verified = false,
            }
        }
        Ok(Self::evidence(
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
        let plan =
            plan_for(remediation, target).ok_or(PortError::CapabilityUnavailable(EC_NO_PLAN))?;
        let text = Self::read_text(&plan.verify_command, budget, &CancelToken::default())?;
        let (mut quality, mut observation_code) = if deferred(&text) {
            (DataQuality::Valid, 2)
        } else {
            match condition_verified(remediation, target, &text) {
                Some(true) => (DataQuality::Valid, 1),
                Some(false) => (DataQuality::Valid, 3),
                None => (DataQuality::Unknown, 0),
            }
        };
        if remediation == EcRemediationId::Rem09DiskEncryption
            && observation_code == 1
            && crate::remediation_windows_encryption::parse_recovery_key(&text).is_none()
        {
            quality = DataQuality::Unknown;
            observation_code = 0;
        }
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
        let plan =
            plan_for(remediation, target).ok_or(PortError::CapabilityUnavailable(EC_NO_PLAN))?;
        let text = Self::read_text(&plan.read_command, budget, &CancelToken::default())?;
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
        if self.profile == EcExecutionProfile::LabUnqualified
            && self.environment != EnvironmentMode::Test
        {
            return Err(PortError::CapabilityUnavailable(
                EC_UNQUALIFIED_IN_PRODUCTION,
            ));
        }
        if !cfg!(windows) {
            return Err(PortError::CapabilityUnavailable(EC_HOST_NOT_WINDOWS));
        }
        // An unreadable pre-state is refused: no default value is restored in its place.
        let before_text = std::str::from_utf8(before_state)
            .map_err(|_| PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE))?;
        let before_value = projected_value(remediation, target, before_text)
            .ok_or(PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE))?;
        let plan =
            plan_for(remediation, target).ok_or(PortError::CapabilityUnavailable(EC_NO_PLAN))?;
        let current_text = Self::read_text(&plan.verify_command, budget, cancel)?;
        let current = projected_value(remediation, target, &current_text)
            .ok_or(PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE))?;
        let rollback_command =
            match crate::ec_dispatch::rollback_command(remediation, target, before_text) {
                crate::ec_dispatch::EcRollbackCommand::Fixed => plan.rollback_command.clone(),
                crate::ec_dispatch::EcRollbackCommand::FromState(command) => command,
                crate::ec_dispatch::EcRollbackCommand::Invalid => {
                    return Err(PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE));
                }
            };
        if current != before_value {
            Self::apply(&rollback_command, budget, cancel)?;
        }
        let after_text = Self::read_text(&plan.verify_command, budget, cancel)?;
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

    fn take_generated_secret(&mut self) -> Option<Zeroizing<Vec<u8>>> {
        self.generated_secret.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::{AssetId, AuditId, FirewallProfileId};

    fn approval_for(target: &EcTargetParams, before: [u8; 32]) -> SingleUseEcApproval {
        SingleUseEcApproval {
            approval_id: 7,
            audit_id: AuditId([0x11; 16]),
            asset_id: AssetId([0x22; 16]),
            remediation: EcRemediationId::Rem01EnableFirewall,
            target_digest: target.digest(),
            target_kind: target.kind(),
            before_state_digest: before,
            consumed: false,
        }
    }

    #[test]
    fn rem01_plan_uses_the_exact_profile() {
        let plan = plan_for(
            EcRemediationId::Rem01EnableFirewall,
            &EcTargetParams::FirewallProfile {
                profile: FirewallProfileId::Private,
            },
        )
        .expect("plan");
        assert!(plan.write_command.contains("-Profile Private"));
        assert!(!plan.write_command.contains("allprofiles"));
        assert!(plan.verify_command.contains("ConvertTo-Json"));
    }

    #[test]
    fn rem02_and_rem04_plans_are_exact() {
        let rem02 = plan_for(
            EcRemediationId::Rem02EnableRealtimeAv,
            &EcTargetParams::DefenderRealtime,
        )
        .expect("rem02");
        assert!(rem02
            .write_command
            .contains("DisableRealtimeMonitoring $false"));
        let rem04 = plan_for(
            EcRemediationId::Rem04DisableGuestAccount,
            &EcTargetParams::GuestAccount {
                sid: "S-1-5-21-1-2-3-501".into(),
            },
        )
        .expect("rem04");
        assert!(rem04.write_command.contains("Disable-LocalUser -SID"));
    }

    #[test]
    fn unsafe_tokens_and_named_backend_gaps_are_refused() {
        assert!(plan_for(
            EcRemediationId::Rem06RestrictInboundRule,
            &EcTargetParams::InboundRule {
                rule_name: "x'; Remove-Item C:\\ -Recurse".into(),
            },
        )
        .is_none());
        assert!(plan_for(
            EcRemediationId::Rem03SessionLockTimeout,
            &EcTargetParams::DefenderRealtime,
        )
        .is_none());
        assert!(plan_for(
            EcRemediationId::Rem05DisableExposedService,
            &EcTargetParams::RdpDisable,
        )
        .is_some());
        assert!(plan_for(
            EcRemediationId::Rem21Backup,
            &EcTargetParams::BackupJob {
                target_ref: "backup-1".into(),
                target_path: "/Volumes/AAK-BACKUP".into(),
            },
        )
        .is_none());
    }

    #[test]
    fn profiles_declare_honest_support_and_the_default_is_refused() {
        let refused = RealRemediationAdapter::for_os(TargetOs::Windows);
        assert_eq!(
            refused.remediation_support(EcRemediationId::Rem01EnableFirewall, TargetOs::Windows),
            CapabilitySupport::Unavailable {
                reason_code: EC_PROFILE_REFUSED
            }
        );
        let lab = RealRemediationAdapter::lab_unqualified();
        assert_eq!(
            lab.remediation_support(EcRemediationId::Rem01EnableFirewall, TargetOs::Windows),
            CapabilitySupport::ImplementedUntested
        );
        assert!(!lab.has_any_qualification());
        assert_eq!(
            lab.remediation_support(EcRemediationId::Rem21Backup, TargetOs::Windows),
            CapabilitySupport::SpecifiedNotDelivered
        );
        assert_eq!(
            lab.remediation_support(EcRemediationId::Rem16DiscoveryProtocol, TargetOs::Windows),
            CapabilitySupport::ImplementedUntested
        );
        assert_eq!(
            lab.remediation_support(EcRemediationId::Rem21Backup, TargetOs::Windows),
            CapabilitySupport::SpecifiedNotDelivered
        );
        assert_eq!(
            lab.remediation_support(EcRemediationId::Rem01EnableFirewall, TargetOs::MacOs),
            CapabilitySupport::NotApplicableWithReason { reason_code: 16 }
        );
        let qualified = RealRemediationAdapter::qualified([EcRemediationId::Rem01EnableFirewall]);
        assert!(qualified.has_any_qualification());
        assert_eq!(
            qualified.remediation_support(EcRemediationId::Rem01EnableFirewall, TargetOs::Windows),
            CapabilitySupport::AvailableVerified
        );
        assert_eq!(
            qualified
                .remediation_support(EcRemediationId::Rem02EnableRealtimeAv, TargetOs::Windows),
            CapabilitySupport::Unavailable {
                reason_code: EC_UNQUALIFIED_IN_PRODUCTION
            }
        );
    }

    #[test]
    fn lab_profile_refuses_production_and_mismatched_approvals() {
        let mut adapter =
            RealRemediationAdapter::lab_unqualified().with_environment(EnvironmentMode::Production);
        let target = EcTargetParams::DefenderRealtime;
        assert_eq!(
            adapter.execute_ec_remediation(
                &mut approval_for(&target, [0u8; 32]),
                &target,
                [0u8; 32],
                crate::NETWORK_PROBE_BUDGET,
                &CancelToken::default(),
            ),
            Err(PortError::CapabilityUnavailable(
                EC_UNQUALIFIED_IN_PRODUCTION
            ))
        );

        let mut lab = RealRemediationAdapter::lab_unqualified();
        let mut approval = approval_for(&target, [1u8; 32]);
        approval.consumed = true;
        assert_eq!(
            lab.execute_ec_remediation(
                &mut approval,
                &target,
                [1u8; 32],
                crate::NETWORK_PROBE_BUDGET,
                &CancelToken::default(),
            ),
            Err(PortError::CapabilityUnavailable(EC_TARGET_MISMATCH))
        );

        let mut approval = approval_for(&target, [1u8; 32]);
        approval.target_kind = 99;
        assert_eq!(
            lab.execute_ec_remediation(
                &mut approval,
                &target,
                [1u8; 32],
                crate::NETWORK_PROBE_BUDGET,
                &CancelToken::default(),
            ),
            Err(PortError::CapabilityUnavailable(EC_TARGET_MISMATCH))
        );
    }

    #[test]
    fn rem03_and_rem05_declare_post_conditions() {
        assert_eq!(
            post_condition(
                EcRemediationId::Rem03SessionLockTimeout,
                &EcTargetParams::SessionLock {
                    account: "auditor".into(),
                    timeout_s: 600,
                }
            ),
            Some(("Enabled", true))
        );
        assert_eq!(
            post_condition(
                EcRemediationId::Rem05DisableExposedService,
                &EcTargetParams::RdpDisable
            ),
            Some(("Enabled", false))
        );
        assert_eq!(
            post_condition(
                EcRemediationId::Rem21Backup,
                &EcTargetParams::BackupJob {
                    target_ref: "backup-1".into(),
                    target_path: "/Volumes/AAK-BACKUP".into(),
                }
            ),
            Some(("Enabled", true))
        );
    }

    #[test]
    fn named_backend_gap_is_refused_before_any_execution() {
        let mut lab = RealRemediationAdapter::lab_unqualified();
        let target = EcTargetParams::BackupJob {
            target_ref: "backup-1".into(),
            target_path: "/Volumes/AAK-BACKUP".into(),
        };
        let mut approval = approval_for(&target, [0u8; 32]);
        approval.remediation = EcRemediationId::Rem21Backup;
        assert!(matches!(
            lab.execute_ec_remediation(
                &mut approval,
                &target,
                [0u8; 32],
                crate::NETWORK_PROBE_BUDGET,
                &CancelToken::default(),
            ),
            Err(PortError::CapabilityUnavailable(132 | 136))
        ));
    }

    #[test]
    fn rollback_refuses_refused_profile_production_and_foreign_host() {
        let target = EcTargetParams::DefenderRealtime;
        let before = br#"{"RealTimeProtectionEnabled":true}"#;
        let mut refused = RealRemediationAdapter::for_os(TargetOs::Windows);
        assert_eq!(
            refused.rollback_ec_remediation(
                EcRemediationId::Rem02EnableRealtimeAv,
                &target,
                before,
                crate::NETWORK_PROBE_BUDGET,
                &CancelToken::default(),
            ),
            Err(PortError::CapabilityUnavailable(EC_PROFILE_REFUSED))
        );
        let mut production =
            RealRemediationAdapter::lab_unqualified().with_environment(EnvironmentMode::Production);
        assert_eq!(
            production.rollback_ec_remediation(
                EcRemediationId::Rem02EnableRealtimeAv,
                &target,
                before,
                crate::NETWORK_PROBE_BUDGET,
                &CancelToken::default(),
            ),
            Err(PortError::CapabilityUnavailable(
                EC_UNQUALIFIED_IN_PRODUCTION
            ))
        );
        #[cfg(not(windows))]
        {
            let mut lab = RealRemediationAdapter::lab_unqualified();
            assert_eq!(
                lab.rollback_ec_remediation(
                    EcRemediationId::Rem02EnableRealtimeAv,
                    &target,
                    before,
                    crate::NETWORK_PROBE_BUDGET,
                    &CancelToken::default(),
                ),
                Err(PortError::CapabilityUnavailable(EC_HOST_NOT_WINDOWS))
            );
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn pre_state_read_is_never_fabricated_when_the_host_cannot_read_it() {
        let adapter = RealRemediationAdapter::lab_unqualified();
        assert_eq!(
            adapter.read_pre_state(
                EcRemediationId::Rem02EnableRealtimeAv,
                &EcTargetParams::DefenderRealtime,
                crate::NETWORK_PROBE_BUDGET,
            ),
            Err(PortError::CapabilityUnavailable(EC_PRE_STATE_UNREADABLE))
        );
    }
}
