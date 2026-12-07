//! Internal family dispatcher for `EC` command plans.
//!
//! Each family owns one bounded set of actions and returns a complete
//! read/write/verify/rollback plan. The public adapter shell stays small and every new family
//! lands in its own module. No family is registered before its plan and tests exist.

use aak_ports::{DiscoveryProtocolId, EcRemediationId, EcTargetParams};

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
        .or_else(|| crate::remediation_windows_session::plan(remediation, target))
        .or_else(|| crate::remediation_windows_shares::plan(remediation, target))
        .or_else(|| crate::remediation_windows_identity::plan(remediation, target))
        .or_else(|| crate::remediation_windows_browser::plan(remediation, target))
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
        .or_else(|| crate::remediation_macos_session::plan(remediation, target))
        .or_else(|| crate::remediation_macos_shares::plan(remediation, target))
        .or_else(|| crate::remediation_macos_identity::plan(remediation, target))
        .or_else(|| crate::remediation_macos_browser::plan(remediation, target))
        .or_else(|| crate::remediation_macos_backup::plan(remediation, target))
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
    match remediation {
        EcRemediationId::Rem03SessionLockTimeout => {
            let Some(previous) = state_dword(before_json, "Value") else {
                return EcRollbackCommand::Invalid;
            };
            EcRollbackCommand::FromState(set_or_remove_dword(
                "HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System",
                "InactivityTimeoutSecs",
                previous,
            ))
        }
        EcRemediationId::Rem05DisableExposedService => {
            if !matches!(target, EcTargetParams::RdpDisable) {
                return EcRollbackCommand::Invalid;
            }
            match crate::remediation_windows_session::rollback_command(before_json) {
                Some(command) => EcRollbackCommand::FromState(command),
                None => EcRollbackCommand::Invalid,
            }
        }
        EcRemediationId::Rem12SmbShare => {
            let EcTargetParams::SmbShare { share_name } = target else {
                return EcRollbackCommand::Invalid;
            };
            match crate::remediation_windows_shares::rollback_command(before_json, share_name) {
                Some(command) => EcRollbackCommand::FromState(command),
                None => EcRollbackCommand::Invalid,
            }
        }
        EcRemediationId::Rem16DiscoveryProtocol => {
            let EcTargetParams::DiscoveryProtocol {
                protocol: DiscoveryProtocolId::NbtNs,
            } = target
            else {
                return EcRollbackCommand::Fixed;
            };
            match crate::remediation_windows_network::nbt_rollback_command(before_json) {
                Some(command) => EcRollbackCommand::FromState(command),
                None => EcRollbackCommand::Invalid,
            }
        }
        EcRemediationId::Rem14ExposedService => {
            let EcTargetParams::ExposedService { service } = target else {
                return EcRollbackCommand::Fixed;
            };
            match crate::remediation_windows_services::rollback_command(before_json, *service) {
                Some(command) => EcRollbackCommand::FromState(command),
                None => EcRollbackCommand::Fixed,
            }
        }
        EcRemediationId::Rem17UpnpHost => {
            match crate::remediation_windows_network::upnp_rollback_command(before_json) {
                Some(command) => EcRollbackCommand::FromState(command),
                None => EcRollbackCommand::Invalid,
            }
        }
        _ => EcRollbackCommand::Fixed,
    }
}

/// Parses a DWORD field, distinguishing an absent/null value from an invalid payload.
fn state_dword(before_json: &str, field: &str) -> Option<Option<u32>> {
    let value: serde_json::Value = serde_json::from_str(before_json).ok()?;
    let item = value.get(field)?;
    if item.is_null() {
        return Some(None);
    }
    u32::try_from(item.as_u64()?).ok().map(Some)
}

fn set_or_remove_dword(key: &str, name: &str, value: Option<u32>) -> String {
    match value {
        Some(value) => format!(
            "$p='{key}'; New-Item -Path $p -Force | Out-Null; Set-ItemProperty -Path $p -Name {name} -Type DWord -Value {value}"
        ),
        None => format!(
            "$p='{key}'; Remove-ItemProperty -Path $p -Name {name} -ErrorAction SilentlyContinue"
        ),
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
            | EcRemediationId::Rem03SessionLockTimeout
            | EcRemediationId::Rem04DisableGuestAccount
            | EcRemediationId::Rem05DisableExposedService
            | EcRemediationId::Rem06RestrictInboundRule
            | EcRemediationId::Rem07InstallUpdates
            | EcRemediationId::Rem09DiskEncryption
            | EcRemediationId::Rem11LocalAdminAccount
            | EcRemediationId::Rem12SmbShare
            | EcRemediationId::Rem14ExposedService
            | EcRemediationId::Rem16DiscoveryProtocol
            | EcRemediationId::Rem17UpnpHost
            | EcRemediationId::Rem19UsbPolicy
            | EcRemediationId::Rem20BrowserExtension
            | EcRemediationId::Rem22AvInstall
    )
}

/// Resolves a macOS rollback command, including the state-derived REM03 defaults.
#[must_use]
pub(crate) fn macos_rollback_command(
    remediation: EcRemediationId,
    target: &EcTargetParams,
    before_json: &str,
) -> EcRollbackCommand {
    if remediation == EcRemediationId::Rem12SmbShare {
        let EcTargetParams::SmbShare { share_name } = target else {
            return EcRollbackCommand::Invalid;
        };
        return match crate::remediation_macos_shares::rollback_command(before_json, share_name) {
            Some(command) => EcRollbackCommand::FromState(command),
            None => EcRollbackCommand::Invalid,
        };
    }
    if remediation == EcRemediationId::Rem14ExposedService {
        let EcTargetParams::ExposedService { service } = target else {
            return EcRollbackCommand::Fixed;
        };
        return match crate::remediation_macos_services::rollback_command(*service, before_json) {
            Some(command) => EcRollbackCommand::FromState(command),
            None => EcRollbackCommand::Fixed,
        };
    }
    if remediation != EcRemediationId::Rem03SessionLockTimeout {
        return EcRollbackCommand::Fixed;
    }
    let EcTargetParams::SessionLock { account, .. } = target else {
        return EcRollbackCommand::Invalid;
    };
    if !aak_ports::is_safe_ec_token(account) {
        return EcRollbackCommand::Invalid;
    }
    let prefix = format!("sudo -u '{account}'");
    let Ok(value) = serde_json::from_str::<serde_json::Value>(before_json) else {
        return EcRollbackCommand::Invalid;
    };
    let mut script = String::new();
    for (field, key) in [
        ("AskForPassword", "askForPassword"),
        ("AskForPasswordDelay", "askForPasswordDelay"),
        ("IdleTime", "idleTime"),
    ] {
        match value.get(field) {
            Some(serde_json::Value::Number(number)) => {
                let Some(previous) = number.as_u64() else {
                    return EcRollbackCommand::Invalid;
                };
                script.push_str(&format!(
                    "{prefix} defaults write com.apple.screensaver {key} -int {previous}; "
                ));
            }
            Some(serde_json::Value::Null) | None => {
                script.push_str(&format!(
                    "{prefix} defaults delete com.apple.screensaver {key} 2>/dev/null || true; "
                ));
            }
            _ => return EcRollbackCommand::Invalid,
        }
    }
    EcRollbackCommand::FromState(script)
}

/// Returns the exact rollback script for a macOS action, including state-derived cases.
#[must_use]
pub fn macos_rollback_script(
    remediation: EcRemediationId,
    target: &EcTargetParams,
    before_json: &str,
) -> Option<String> {
    match macos_rollback_command(remediation, target, before_json) {
        EcRollbackCommand::FromState(script) => Some(script),
        EcRollbackCommand::Fixed => crate::remediation_macos::plan_for_macos(remediation, target)
            .map(|plan| plan.rollback_script),
        EcRollbackCommand::Invalid => None,
    }
}

/// Whether a macOS family owns this action.
#[must_use]
pub(crate) fn macos_plan_available(remediation: EcRemediationId) -> bool {
    matches!(
        remediation,
        EcRemediationId::Rem01EnableFirewall
            | EcRemediationId::Rem03SessionLockTimeout
            | EcRemediationId::Rem04DisableGuestAccount
            | EcRemediationId::Rem05DisableExposedService
            | EcRemediationId::Rem07InstallUpdates
            | EcRemediationId::Rem11LocalAdminAccount
            | EcRemediationId::Rem12SmbShare
            | EcRemediationId::Rem14ExposedService
            | EcRemediationId::Rem16DiscoveryProtocol
            | EcRemediationId::Rem20BrowserExtension
            | EcRemediationId::Rem21Backup
            | EcRemediationId::Rem22AvInstall
    )
}
