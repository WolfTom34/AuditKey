//! Internal family dispatcher for `EC` command plans.
//!
//! Each family owns one bounded set of actions and returns a complete
//! read/write/verify/rollback plan. The public adapter shell stays small and every new family
//! lands in its own module. No family is registered before its plan and tests exist.

use aak_ports::{EcRemediationId, EcTargetParams};

use crate::remediation_macos::{legacy_plan_macos, MacEcCommandPlan};
use crate::remediation_real::{legacy_plan, EcCommandPlan};

/// Resolves the Windows plan across registered families.
#[must_use]
pub(crate) fn windows_plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<EcCommandPlan> {
    legacy_plan(remediation, target)
        .or_else(|| crate::remediation_windows_network::plan(remediation, target))
        .or_else(|| crate::remediation_windows_services::plan(remediation, target))
        .or_else(|| crate::remediation_windows_shares::plan(remediation, target))
        .or_else(|| crate::remediation_windows_identity::plan(remediation, target))
        .or_else(|| crate::remediation_windows_maintenance::plan(remediation, target))
        .or_else(|| crate::remediation_windows_encryption::plan(remediation, target))
        .or_else(|| crate::remediation_windows_usb::plan(remediation, target))
}

/// Resolves the macOS plan across registered families.
#[must_use]
pub(crate) fn macos_plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    legacy_plan_macos(remediation, target)
        .or_else(|| crate::remediation_macos_network::plan(remediation, target))
        .or_else(|| crate::remediation_macos_services::plan(remediation, target))
        .or_else(|| crate::remediation_macos_identity::plan(remediation, target))
        .or_else(|| crate::remediation_macos_maintenance::plan(remediation, target))
}

/// How the adapter must obtain the rollback command.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum EcRollbackCommand {
    /// Use the plan's fixed inverse command.
    Fixed,
    /// Rebuild the command from the captured pre-state.
    FromState(String),
    /// The action requires a pre-state-derived rollback, but the captured state is invalid.
    Invalid,
}

/// Resolves the rollback command, including the state-derived REM12 rebuild.
#[must_use]
pub(crate) fn rollback_command(
    remediation: EcRemediationId,
    target: &EcTargetParams,
    before_json: &str,
) -> EcRollbackCommand {
    if remediation != EcRemediationId::Rem12SmbShare {
        return EcRollbackCommand::Fixed;
    }
    let EcTargetParams::SmbShare { share_name } = target else {
        return EcRollbackCommand::Invalid;
    };
    match crate::remediation_windows_shares::rollback_command(before_json, share_name) {
        Some(command) => EcRollbackCommand::FromState(command),
        None => EcRollbackCommand::Invalid,
    }
}

/// Whether a Windows family owns this action.
///
/// This is deliberately independent of the target: the propose gate needs to know whether the
/// action exists before the operator chooses a specific service, share, or package.
#[must_use]
pub(crate) fn windows_plan_available(remediation: EcRemediationId) -> bool {
    matches!(
        remediation,
        EcRemediationId::Rem01EnableFirewall
            | EcRemediationId::Rem02EnableRealtimeAv
            | EcRemediationId::Rem04DisableGuestAccount
            | EcRemediationId::Rem06RestrictInboundRule
            | EcRemediationId::Rem07InstallUpdates
            | EcRemediationId::Rem09DiskEncryption
            | EcRemediationId::Rem11LocalAdminAccount
            | EcRemediationId::Rem12SmbShare
            | EcRemediationId::Rem14ExposedService
            | EcRemediationId::Rem16DiscoveryProtocol
            | EcRemediationId::Rem17UpnpHost
            | EcRemediationId::Rem19UsbPolicy
            | EcRemediationId::Rem22AvInstall
    )
}

/// Whether a macOS family owns this action.
#[must_use]
pub(crate) fn macos_plan_available(remediation: EcRemediationId) -> bool {
    matches!(
        remediation,
        EcRemediationId::Rem01EnableFirewall
            | EcRemediationId::Rem04DisableGuestAccount
            | EcRemediationId::Rem05DisableExposedService
            | EcRemediationId::Rem07InstallUpdates
            | EcRemediationId::Rem11LocalAdminAccount
            | EcRemediationId::Rem14ExposedService
            | EcRemediationId::Rem16DiscoveryProtocol
            | EcRemediationId::Rem22AvInstall
    )
}
