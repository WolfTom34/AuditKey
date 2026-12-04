//! Windows `EC` family: host USB mass-storage policy (REM19).
//!
//! Only `BLOCK` and `READ_ONLY` are executable. The allowlist and USB encryption remain AM.
//! The read command normalizes the policy to a single `Enabled` boolean meaning "restriction is
//! active"; rollback restores the permissive default.

use aak_ports::{EcRemediationId, EcTargetParams, UsbPolicyId};

use crate::remediation_real::EcCommandPlan;

const BLOCK_READ: &str = r#"$v=(Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\USBSTOR' -Name Start -ErrorAction SilentlyContinue).Start; if ($v -eq 4) { '{"Enabled":true}' } else { '{"Enabled":false}' }"#;
const BLOCK_WRITE: &str = r#"Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\USBSTOR' -Name Start -Type DWord -Value 4"#;
const BLOCK_ROLLBACK: &str = r#"Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\USBSTOR' -Name Start -Type DWord -Value 3"#;

const READ_ONLY_READ: &str = r#"$p='HKLM:\SYSTEM\CurrentControlSet\Control\StorageDevicePolicies'; $v=(Get-ItemProperty -Path $p -Name WriteProtect -ErrorAction SilentlyContinue).WriteProtect; if ($v -eq 1) { '{"Enabled":true}' } else { '{"Enabled":false}' }"#;
const READ_ONLY_WRITE: &str = r#"$p='HKLM:\SYSTEM\CurrentControlSet\Control\StorageDevicePolicies'; New-Item -Path $p -Force | Out-Null; Set-ItemProperty -Path $p -Name WriteProtect -Type DWord -Value 1"#;
const READ_ONLY_ROLLBACK: &str = r#"$p='HKLM:\SYSTEM\CurrentControlSet\Control\StorageDevicePolicies'; Set-ItemProperty -Path $p -Name WriteProtect -Type DWord -Value 0"#;

/// Builds the exact Windows plan for REM19.
#[must_use]
pub(crate) fn plan(remediation: EcRemediationId, target: &EcTargetParams) -> Option<EcCommandPlan> {
    let (read_command, write_command, rollback_command) = match (remediation, target) {
        (
            EcRemediationId::Rem19UsbPolicy,
            EcTargetParams::UsbPolicy {
                policy: UsbPolicyId::Block,
            },
        ) => (BLOCK_READ, BLOCK_WRITE, BLOCK_ROLLBACK),
        (
            EcRemediationId::Rem19UsbPolicy,
            EcTargetParams::UsbPolicy {
                policy: UsbPolicyId::ReadOnly,
            },
        ) => (READ_ONLY_READ, READ_ONLY_WRITE, READ_ONLY_ROLLBACK),
        _ => return None,
    };
    Some(EcCommandPlan {
        remediation,
        read_command: read_command.to_owned(),
        write_command: write_command.to_owned(),
        verify_command: read_command.to_owned(),
        rollback_command: rollback_command.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_plan_targets_usbstor_only() {
        let plan = plan(
            EcRemediationId::Rem19UsbPolicy,
            &EcTargetParams::UsbPolicy {
                policy: UsbPolicyId::Block,
            },
        )
        .expect("block");
        assert!(plan.read_command.contains("USBSTOR"));
        assert!(plan.write_command.contains("-Value 4"));
        assert!(plan.rollback_command.contains("-Value 3"));
    }

    #[test]
    fn read_only_plan_targets_write_protect_only() {
        let plan = plan(
            EcRemediationId::Rem19UsbPolicy,
            &EcTargetParams::UsbPolicy {
                policy: UsbPolicyId::ReadOnly,
            },
        )
        .expect("read-only");
        assert!(plan.read_command.contains("StorageDevicePolicies"));
        assert!(plan.write_command.contains("WriteProtect"));
        assert!(!plan.write_command.contains("USBSTOR"));
    }

    #[test]
    fn allowlist_is_not_executable() {
        // The typed enum does not expose an allowlist policy; a non-REM19 target must be refused.
        assert!(plan(EcRemediationId::Rem19UsbPolicy, &EcTargetParams::UpnpHost,).is_none());
    }
}
