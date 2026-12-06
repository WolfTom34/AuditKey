//! Windows `EC` family: session lock (REM03) and RDP exposure (REM05).
//!
//! REM03 writes the machine-wide `InactivityTimeoutSecs` policy. REM05 denies RDP at the
//! Terminal Server registry key. Both rollbacks restore the captured DWORD, or remove the value
//! when it was absent.

use aak_ports::{EcRemediationId, EcTargetParams};

use crate::remediation_real::EcCommandPlan;

const SESSION_KEY: &str = "HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System";
const RDP_KEY: &str = "HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Terminal Server";

/// Builds the exact Windows plan for REM03/REM05.
#[must_use]
pub(crate) fn plan(remediation: EcRemediationId, target: &EcTargetParams) -> Option<EcCommandPlan> {
    match (remediation, target) {
        (
            EcRemediationId::Rem03SessionLockTimeout,
            EcTargetParams::SessionLock { timeout_s, .. },
        ) if (60..=3600).contains(timeout_s) => {
            let read = format!(
                "$p='{SESSION_KEY}'; $v=(Get-ItemProperty -Path $p -Name InactivityTimeoutSecs -ErrorAction SilentlyContinue).InactivityTimeoutSecs; $on=($null -ne $v -and $v -gt 0 -and $v -le {timeout_s}); [pscustomobject]@{{Enabled=$on;Value=$v}} | ConvertTo-Json -Compress"
            );
            let write = format!(
                "$p='{SESSION_KEY}'; New-Item -Path $p -Force | Out-Null; Set-ItemProperty -Path $p -Name InactivityTimeoutSecs -Type DWord -Value {timeout_s}"
            );
            Some(EcCommandPlan {
                remediation,
                read_command: read.clone(),
                write_command: write,
                verify_command: read,
                rollback_command: "Write-Error 'ROLLBACK_STATE_REQUIRED'; exit 1".into(),
            })
        }
        (EcRemediationId::Rem05DisableExposedService, EcTargetParams::RdpDisable) => {
            let read = format!(
                "$p='{RDP_KEY}'; $v=(Get-ItemProperty -Path $p -Name fDenyTSConnections -ErrorAction SilentlyContinue).fDenyTSConnections; $on=($null -eq $v -or $v -eq 0); [pscustomobject]@{{Enabled=$on;Value=$v}} | ConvertTo-Json -Compress"
            );
            let write = format!(
                "$p='{RDP_KEY}'; Set-ItemProperty -Path $p -Name fDenyTSConnections -Type DWord -Value 1"
            );
            Some(EcCommandPlan {
                remediation,
                read_command: read.clone(),
                write_command: write,
                verify_command: read,
                rollback_command: "Write-Error 'ROLLBACK_STATE_REQUIRED'; exit 1".into(),
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_lock_plan_is_bounded() {
        let plan = plan(
            EcRemediationId::Rem03SessionLockTimeout,
            &EcTargetParams::SessionLock {
                account: "auditor".into(),
                timeout_s: 600,
            },
        )
        .expect("plan");
        assert!(plan.read_command.contains("InactivityTimeoutSecs"));
        assert!(plan.write_command.contains("-Value 600"));
        assert!(plan.verify_command.contains("Enabled"));
    }

    #[test]
    fn session_lock_rejects_out_of_range_timeouts() {
        for timeout_s in [0, 59, 3601] {
            assert!(plan(
                EcRemediationId::Rem03SessionLockTimeout,
                &EcTargetParams::SessionLock {
                    account: "auditor".into(),
                    timeout_s,
                },
            )
            .is_none());
        }
    }

    #[test]
    fn rdp_plan_denies_connections() {
        let plan = plan(
            EcRemediationId::Rem05DisableExposedService,
            &EcTargetParams::RdpDisable,
        )
        .expect("plan");
        assert!(plan.read_command.contains("fDenyTSConnections"));
        assert!(plan.write_command.contains("-Value 1"));
    }
}
