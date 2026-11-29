//! `EC` remediation identifiers, targets, approval, and the bounded remediation port.

use crate::*;

/// Execution profile governing whether `EC` remediations may run at all.
///
/// The profile never substitutes for qualification evidence: `LabUnqualified` is a
/// `TEST`-only allowance that keeps every result at `IMPLEMENTED_UNTESTED`.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EcExecutionProfile {
    /// No execution; every support query reports `UNAVAILABLE`.
    #[default]
    Refused = 0,
    /// `TEST` only: execution allowed with a single-use approval, never qualified.
    LabUnqualified = 1,
    /// Execution allowed with recorded lab qualification evidence.
    ProductionQualified = 2,
}

/// The 6 executable host remediations (`EC` `REM01` to `REM06`, mapped to bits `0..=5`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EcRemediationId {
    /// REM01: Enable local firewall on standard profiles.
    Rem01EnableFirewall = 0,
    /// REM02: Enable real-time antivirus protection.
    Rem02EnableRealtimeAv = 1,
    /// REM03: Configure interactive session lock timeout.
    Rem03SessionLockTimeout = 2,
    /// REM04: Disable local guest account.
    Rem04DisableGuestAccount = 3,
    /// REM05: Disable non-essential exposed remote management service locally.
    Rem05DisableExposedService = 4,
    /// REM06: Restrict overly permissive local inbound firewall rule.
    Rem06RestrictInboundRule = 5,
}

impl EcRemediationId {
    /// Returns the bitmask (`1u8 << idx`) for this remediation inside `HostCoverageSoA::ec_verified_mask`.
    #[must_use]
    pub const fn bit(self) -> u8 {
        1u8 << (self as u8)
    }
}

impl From<EcRemediationId> for u8 {
    /// Returns the persisted 1-based code used in snapshots, not the `repr(u8)` bit index.
    fn from(value: EcRemediationId) -> Self {
        match value {
            EcRemediationId::Rem01EnableFirewall => 1,
            EcRemediationId::Rem02EnableRealtimeAv => 2,
            EcRemediationId::Rem03SessionLockTimeout => 3,
            EcRemediationId::Rem04DisableGuestAccount => 4,
            EcRemediationId::Rem05DisableExposedService => 5,
            EcRemediationId::Rem06RestrictInboundRule => 6,
        }
    }
}

impl TryFrom<u8> for EcRemediationId {
    type Error = u8;

    fn try_from(code: u8) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(EcRemediationId::Rem01EnableFirewall),
            2 => Ok(EcRemediationId::Rem02EnableRealtimeAv),
            3 => Ok(EcRemediationId::Rem03SessionLockTimeout),
            4 => Ok(EcRemediationId::Rem04DisableGuestAccount),
            5 => Ok(EcRemediationId::Rem05DisableExposedService),
            6 => Ok(EcRemediationId::Rem06RestrictInboundRule),
            other => Err(other),
        }
    }
}

/// Single-use approval token required before executing any `EC` remediation (`HST06`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SingleUseEcApproval {
    /// Unique approval identifier.
    pub approval_id: u64,
    /// Bound mission identifier.
    pub audit_id: AuditId,
    /// Bound host asset identifier.
    pub asset_id: AssetId,
    /// Target executable remediation.
    pub remediation: EcRemediationId,
    /// SHA-256 digest of the typed EC target parameters.
    pub target_digest: [u8; 32],
    /// EC target kind code.
    pub target_kind: u8,
    /// SHA-256 digest of the pre-remediation state (`before_state_digest`).
    pub before_state_digest: [u8; 32],
    /// Whether this approval has already been consumed (`AVAILABLE` vs `CONSUMED`).
    pub consumed: bool,
}

/// Firewall profile for an EC target.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FirewallProfileId {
    /// Domain profile.
    Domain = 1,
    /// Private profile.
    Private = 2,
    /// Public profile.
    Public = 3,
}

impl FirewallProfileId {
    /// Windows profile name.
    #[must_use]
    pub const fn windows_name(self) -> &'static str {
        match self {
            Self::Domain => "Domain",
            Self::Private => "Private",
            Self::Public => "Public",
        }
    }
}

/// Typed target parameters for an EC remediation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EcTargetParams {
    /// REM01: exact firewall profile.
    FirewallProfile {
        /// Profile.
        profile: FirewallProfileId,
    },
    /// REM02: Microsoft Defender real-time protection.
    DefenderRealtime,
    /// REM04: exact local guest SID.
    GuestAccount {
        /// SID string, validated by [`EcTargetParams::is_valid`] and the adapter.
        sid: String,
    },
    /// REM06: exact inbound firewall rule.
    InboundRule {
        /// Rule display name, validated by [`EcTargetParams::is_valid`] and the adapter.
        rule_name: String,
    },
    /// REM03: exact interactive account and timeout.
    SessionLock {
        /// Account identifier.
        account: String,
        /// Idle timeout in seconds.
        timeout_s: u32,
    },
    /// REM05: disable local RDP incoming.
    RdpDisable,
    /// REM01 on macOS: application firewall global state.
    MacOsFirewall,
    /// REM04 on macOS: built-in guest account.
    MacOsGuestAccount,
    /// REM05 on macOS: screen sharing / remote management.
    MacOsRemoteManagement,
}

impl EcTargetParams {
    /// Stable target kind code.
    #[must_use]
    pub const fn kind(&self) -> u8 {
        match self {
            Self::FirewallProfile { .. } => 1,
            Self::DefenderRealtime => 2,
            Self::GuestAccount { .. } => 3,
            Self::InboundRule { .. } => 4,
            Self::SessionLock { .. } => 5,
            Self::RdpDisable => 6,
            Self::MacOsFirewall => 7,
            Self::MacOsGuestAccount => 8,
            Self::MacOsRemoteManagement => 9,
        }
    }

    /// Canonical SHA-256 digest binding the approval to the target.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        let mut bytes = Vec::new();
        bytes.push(self.kind());
        match self {
            Self::FirewallProfile { profile } => bytes.push(*profile as u8),
            Self::DefenderRealtime
            | Self::RdpDisable
            | Self::MacOsFirewall
            | Self::MacOsGuestAccount
            | Self::MacOsRemoteManagement => {}
            Self::GuestAccount { sid } => bytes.extend_from_slice(sid.as_bytes()),
            Self::InboundRule { rule_name } => bytes.extend_from_slice(rule_name.as_bytes()),
            Self::SessionLock { account, timeout_s } => {
                bytes.extend_from_slice(account.as_bytes());
                bytes.extend_from_slice(&timeout_s.to_le_bytes());
            }
        }
        sha256_digest(&bytes)
    }

    /// Returns whether this target is safe for a bounded remediation adapter.
    ///
    /// `REM03`/`REM05` targets are syntactically accepted but remain non-executable by decision;
    /// [`crate::EcRemediationId`] and the orchestrator carry that policy.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        match self {
            Self::FirewallProfile { .. }
            | Self::DefenderRealtime
            | Self::RdpDisable
            | Self::MacOsFirewall
            | Self::MacOsGuestAccount
            | Self::MacOsRemoteManagement => true,
            Self::GuestAccount { sid } => is_guest_sid(sid),
            Self::InboundRule { rule_name } => is_safe_ec_token(rule_name),
            Self::SessionLock { account, .. } => is_safe_ec_token(account),
        }
    }
}

/// Returns whether a remediation target token is safe for a bounded adapter command.
///
/// The rule is intentionally narrow: ASCII alphanumeric plus `-`, `_`, `.`, and space, at most
/// 128 bytes. It is not a general sanitizer; adapters still apply it at execution time.
#[must_use]
pub fn is_safe_ec_token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.trim() == value
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | ' ' | '.')
        })
}

/// Returns whether a value is a structurally plausible local guest SID (`S-1-...`).
fn is_guest_sid(value: &str) -> bool {
    is_safe_ec_token(value)
        && value.len() > 4
        && value.starts_with("S-1-")
        && value[4..]
            .chars()
            .all(|character| character.is_ascii_digit() || character == '-')
        && value.rsplit('-').next() == Some("501")
}

/// 9. `REMEDIATIONS` (Stage 7): Bounded `EC` remediations (`REM01..REM06`) and independent verification.
pub trait RemediationPort {
    /// Declares whether `remediation` is qualified on `os`.
    fn remediation_support(&self, remediation: EcRemediationId, os: TargetOs) -> CapabilitySupport;

    /// Executes an approved `EC` remediation (`HST06`) after verifying the single-use approval.
    ///
    /// # Errors
    /// Returns [`PortError`] if the adapter is not qualified, approval is invalid, or interrupted.
    fn execute_ec_remediation(
        &mut self,
        approval: &mut SingleUseEcApproval,
        target: &EcTargetParams,
        current_before_digest: [u8; 32],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<EvidenceRef, PortError>;

    /// Performs the mandatory independent post-remediation check (`HST07` — Guard P2/P3).
    ///
    /// # Errors
    /// Returns [`PortError`] if the verification read fails or times out.
    fn verify_remediation_independently(
        &self,
        remediation: EcRemediationId,
        budget: ExecutionBudget,
    ) -> Result<BoundedCollectorOutput, PortError>;

    /// Reads the current pre-remediation state without mutating anything.
    ///
    /// Returns the SHA-256 digest and the raw projected payload. The digest is what
    /// [`SingleUseEcApproval::before_state_digest`] and the execution call must both match;
    /// an unreadable state is an error, never an empty value.
    ///
    /// # Errors
    /// Returns [`PortError`] when the state cannot be read within `budget`.
    fn read_pre_state(
        &self,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<([u8; 32], Vec<u8>), PortError>;

    /// Restores the value captured by [`Self::read_pre_state`] after an explicit consent.
    ///
    /// A rollback never counts as a successful correction. An unparsable `before_state` is
    /// refused rather than replaced by a default.
    ///
    /// # Errors
    /// Returns [`PortError`] when the state cannot be restored or verified.
    fn rollback_ec_remediation(
        &mut self,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        before_state: &[u8],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError>;
}
