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
        .or_else(|| crate::remediation_windows_usb::plan(remediation, target))
}

/// Resolves the macOS plan across registered families.
#[must_use]
pub(crate) fn macos_plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    legacy_plan_macos(remediation, target)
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
            | EcRemediationId::Rem16DiscoveryProtocol
            | EcRemediationId::Rem17UpnpHost
            | EcRemediationId::Rem19UsbPolicy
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
    )
}
