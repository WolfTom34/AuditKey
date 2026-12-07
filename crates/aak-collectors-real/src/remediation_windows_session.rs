//! Windows `EC` family: session lock (REM03) and RDP exposure (REM05).
//!
//! REM05 denies RDP at the Terminal Server registry key **and** disables every rule in the
//! built-in `Remote Desktop` firewall group. Rollback restores the captured registry value and
//! the enabled state of each captured rule.

use aak_ports::{EcRemediationId, EcTargetParams};
use serde_json::Value;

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
                "$p='{RDP_KEY}'; $v=(Get-ItemProperty -Path $p -Name fDenyTSConnections -ErrorAction SilentlyContinue).fDenyTSConnections; $rules=@(Get-NetFirewallRule -DisplayGroup 'Remote Desktop' -ErrorAction Stop | Select-Object -Property Name,Enabled); $fw=@($rules | Where-Object {{ $_.Enabled.ToString() -eq 'True' }}).Count -gt 0; $on=($null -eq $v -or $v -eq 0) -or $fw; [pscustomobject]@{{Enabled=$on;Value=$v;Rules=$rules}} | ConvertTo-Json -Compress -Depth 4"
            );
            let write = format!(
                "$p='{RDP_KEY}'; Set-ItemProperty -Path $p -Name fDenyTSConnections -Type DWord -Value 1; Get-NetFirewallRule -DisplayGroup 'Remote Desktop' -ErrorAction SilentlyContinue | ForEach-Object {{ Set-NetFirewallRule -Name $_.Name -Enabled False -ErrorAction SilentlyContinue }}"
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

/// Rebuilds the REM05 rollback from the captured registry value and firewall rules.
#[must_use]
pub(crate) fn rollback_command(before_json: &str) -> Option<String> {
    let root: Value = serde_json::from_str(before_json).ok()?;
    let mut script = match root.get("Value") {
        Some(Value::Null) | None => format!(
            "$p='{RDP_KEY}'; Remove-ItemProperty -Path $p -Name fDenyTSConnections -ErrorAction SilentlyContinue; "
        ),
        Some(Value::Number(number)) => {
            let previous = u32::try_from(number.as_u64()?).ok()?;
            format!(
                "$p='{RDP_KEY}'; Set-ItemProperty -Path $p -Name fDenyTSConnections -Type DWord -Value {previous}; "
            )
        }
        _ => return None,
    };
    if let Some(rules) = root.get("Rules").and_then(Value::as_array) {
        for rule in rules {
            let name = rule.get("Name")?.as_str()?;
            if !is_safe_rule_name(name) {
                return None;
            }
            let enabled = parse_enabled(rule.get("Enabled")?)?;
            script.push_str(&format!(
                "Set-NetFirewallRule -Name '{name}' -Enabled {} -ErrorAction SilentlyContinue; ",
                if enabled { "True" } else { "False" }
            ));
        }
    }
    Some(script)
}

fn parse_enabled(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(value) => Some(*value),
        Value::Number(number) => match number.as_u64()? {
            0 => Some(false),
            1 => Some(true),
            2 => Some(false),
            _ => None,
        },
        Value::String(value) if value.eq_ignore_ascii_case("true") => Some(true),
        Value::String(value) if value.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    }
}

fn is_safe_rule_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '@' | ',' | '.' | '-' | '_' | '{' | '}')
        })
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
    fn rdp_plan_disables_registry_and_firewall_group() {
        let plan = plan(
            EcRemediationId::Rem05DisableExposedService,
            &EcTargetParams::RdpDisable,
        )
        .expect("plan");
        assert!(plan.read_command.contains("fDenyTSConnections"));
        assert!(plan.read_command.contains("Remote Desktop"));
        assert!(plan.write_command.contains("Set-NetFirewallRule"));
    }

    #[test]
    fn rdp_rollback_restores_registry_and_rules() {
        let state = r#"{"Enabled":true,"Value":0,"Rules":[{"Name":"{GUID-1}","Enabled":"False"},{"Name":"@FirewallAPI.dll,-28752","Enabled":true}]}"#;
        let command = rollback_command(state).expect("rollback");
        assert!(command.contains("fDenyTSConnections -Type DWord -Value 0"));
        assert!(command.contains("Set-NetFirewallRule -Name '{GUID-1}' -Enabled False"));
        assert!(
            command.contains("Set-NetFirewallRule -Name '@FirewallAPI.dll,-28752' -Enabled True")
        );
    }

    #[test]
    fn malicious_rule_names_are_refused() {
        let state = r#"{"Value":0,"Rules":[{"Name":"x'; Remove-Item C:\\","Enabled":"False"}]}"#;
        assert!(rollback_command(state).is_none());
    }
}
