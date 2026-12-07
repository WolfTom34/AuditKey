//! Windows `EC` family: discovery protocols (REM16) and host UPnP (REM17).
//!
//! Every command is a fixed literal: the target selects a constant, and no operator-supplied
//! text is interpolated into the PowerShell script. The read and verify commands normalize the
//! condition to a single `Enabled` boolean so the shared independent readback contract applies.

use aak_ports::{DiscoveryProtocolId, EcRemediationId, EcTargetParams};
use serde_json::Value;

use crate::remediation_real::EcCommandPlan;

const LLMNR_READ: &str = r#"$p='HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient'; $v=(Get-ItemProperty -Path $p -Name EnableMulticast -ErrorAction SilentlyContinue).EnableMulticast; if ($null -eq $v) { '{"Enabled":true}' } elseif ($v -eq 0) { '{"Enabled":false}' } else { '{"Enabled":true}' }"#;
const LLMNR_WRITE: &str = r#"$p='HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient'; New-Item -Path $p -Force | Out-Null; Set-ItemProperty -Path $p -Name EnableMulticast -Type DWord -Value 0"#;
const LLMNR_ROLLBACK: &str = r#"$p='HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient'; New-Item -Path $p -Force | Out-Null; Set-ItemProperty -Path $p -Name EnableMulticast -Type DWord -Value 1"#;

const MDNS_READ: &str = r#"$p='HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient'; $v=(Get-ItemProperty -Path $p -Name EnableMDNS -ErrorAction SilentlyContinue).EnableMDNS; if ($null -eq $v) { '{"Enabled":true}' } elseif ($v -eq 0) { '{"Enabled":false}' } else { '{"Enabled":true}' }"#;
const MDNS_WRITE: &str = r#"$p='HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient'; New-Item -Path $p -Force | Out-Null; Set-ItemProperty -Path $p -Name EnableMDNS -Type DWord -Value 0"#;
const MDNS_ROLLBACK: &str = r#"$p='HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient'; New-Item -Path $p -Force | Out-Null; Set-ItemProperty -Path $p -Name EnableMDNS -Type DWord -Value 1"#;

const NBT_READ: &str = r#"$base='HKLM:\SYSTEM\CurrentControlSet\Services\NetBT\Parameters\Interfaces'; $s=@(Get-ChildItem $base -ErrorAction Stop | ForEach-Object { $v=(Get-ItemProperty $_.PSPath -Name NetbiosOptions -ErrorAction SilentlyContinue).NetbiosOptions; [pscustomobject]@{Name=$_.PSChildName;Value=$v} }); $on=($s.Count -eq 0) -or (@($s | Where-Object { $null -eq $_.Value -or $_.Value -ne 2 }).Count -gt 0); [pscustomobject]@{Enabled=$on;Interfaces=$s} | ConvertTo-Json -Compress -Depth 4"#;
const NBT_WRITE: &str = r#"$base='HKLM:\SYSTEM\CurrentControlSet\Services\NetBT\Parameters\Interfaces'; Get-ChildItem $base -ErrorAction SilentlyContinue | ForEach-Object { Set-ItemProperty -Path $_.PSPath -Name NetbiosOptions -Type DWord -Value 2 }"#;
const NBT_ROLLBACK: &str = r#"$base='HKLM:\SYSTEM\CurrentControlSet\Services\NetBT\Parameters\Interfaces'; Get-ChildItem $base -ErrorAction SilentlyContinue | ForEach-Object { Set-ItemProperty -Path $_.PSPath -Name NetbiosOptions -Type DWord -Value 0 }"#;

const SMB_SIGNING_READ: &str = r#"$p='HKLM:\SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters'; $v=(Get-ItemProperty -Path $p -Name RequireSecuritySignature -ErrorAction SilentlyContinue).RequireSecuritySignature; if ($v -eq 1) { '{"Enabled":true}' } else { '{"Enabled":false}' }"#;
const SMB_SIGNING_WRITE: &str = r#"$p='HKLM:\SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters'; Set-ItemProperty -Path $p -Name RequireSecuritySignature -Type DWord -Value 1"#;
const SMB_SIGNING_ROLLBACK: &str = r#"$p='HKLM:\SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters'; Set-ItemProperty -Path $p -Name RequireSecuritySignature -Type DWord -Value 0"#;

const UPNP_READ: &str = r#"$s=@(Get-Service -Name SSDPSRV,upnphost -ErrorAction SilentlyContinue | ForEach-Object { [pscustomobject]@{Name=$_.Name;Status=$_.Status.ToString();StartType=$_.StartType.ToString()} }); $on=@($s | Where-Object { $_.Status -eq 'Running' }).Count -gt 0; [pscustomobject]@{Enabled=$on;Services=$s} | ConvertTo-Json -Compress -Depth 4"#;
const UPNP_WRITE: &str = r#"Get-Service -Name SSDPSRV,upnphost -ErrorAction SilentlyContinue | ForEach-Object { Stop-Service -Name $_.Name -Force -ErrorAction SilentlyContinue; Set-Service -Name $_.Name -StartupType Disabled -ErrorAction SilentlyContinue }"#;
const UPNP_ROLLBACK: &str = r#"Get-Service -Name SSDPSRV,upnphost -ErrorAction SilentlyContinue | ForEach-Object { Set-Service -Name $_.Name -StartupType Automatic -ErrorAction SilentlyContinue; Start-Service -Name $_.Name -ErrorAction SilentlyContinue }"#;

/// Builds the exact Windows plan for REM16/REM17.
#[must_use]
pub(crate) fn plan(remediation: EcRemediationId, target: &EcTargetParams) -> Option<EcCommandPlan> {
    let (read_command, write_command, rollback_command) = match (remediation, target) {
        (
            EcRemediationId::Rem16DiscoveryProtocol,
            EcTargetParams::DiscoveryProtocol {
                protocol: DiscoveryProtocolId::Llmnr,
            },
        ) => (LLMNR_READ, LLMNR_WRITE, LLMNR_ROLLBACK),
        (
            EcRemediationId::Rem16DiscoveryProtocol,
            EcTargetParams::DiscoveryProtocol {
                protocol: DiscoveryProtocolId::Mdns,
            },
        ) => (MDNS_READ, MDNS_WRITE, MDNS_ROLLBACK),
        (
            EcRemediationId::Rem16DiscoveryProtocol,
            EcTargetParams::DiscoveryProtocol {
                protocol: DiscoveryProtocolId::NbtNs,
            },
        ) => (NBT_READ, NBT_WRITE, NBT_ROLLBACK),
        (
            EcRemediationId::Rem16DiscoveryProtocol,
            EcTargetParams::DiscoveryProtocol {
                protocol: DiscoveryProtocolId::SmbSigning,
            },
        ) => (SMB_SIGNING_READ, SMB_SIGNING_WRITE, SMB_SIGNING_ROLLBACK),
        (EcRemediationId::Rem17UpnpHost, EcTargetParams::UpnpHost) => {
            (UPNP_READ, UPNP_WRITE, UPNP_ROLLBACK)
        }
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

/// Rebuilds the per-interface NBT-NS state captured by the read command.
#[must_use]
pub(crate) fn nbt_rollback_command(before_json: &str) -> Option<String> {
    const BASE: &str = "HKLM:\\SYSTEM\\CurrentControlSet\\Services\\NetBT\\Parameters\\Interfaces";
    let root: Value = serde_json::from_str(before_json).ok()?;
    let interfaces = root.get("Interfaces")?.as_array()?;
    if interfaces.is_empty() {
        return Some("true".into());
    }
    let mut script = String::new();
    for interface in interfaces {
        let name = interface.get("Name")?.as_str()?;
        if !is_safe_interface_name(name) {
            return None;
        }
        match interface.get("Value") {
            Some(Value::Null) | None => script.push_str(&format!(
                "Remove-ItemProperty -Path '{BASE}\\{name}' -Name NetbiosOptions -ErrorAction SilentlyContinue; "
            )),
            Some(Value::Number(number)) => {
                let value = number.as_u64()?;
                if !matches!(value, 0..=2) {
                    return None;
                }
                script.push_str(&format!(
                    "Set-ItemProperty -Path '{BASE}\\{name}' -Name NetbiosOptions -Type DWord -Value {value} -ErrorAction SilentlyContinue; "
                ));
            }
            _ => return None,
        }
    }
    Some(script)
}

/// Rebuilds the UPnP host services from the captured `StartType` and `Status`.
#[must_use]
pub(crate) fn upnp_rollback_command(before_json: &str) -> Option<String> {
    let root: Value = serde_json::from_str(before_json).ok()?;
    let services = root.get("Services")?.as_array()?;
    if services.is_empty() {
        return Some("true".into());
    }
    let mut script = String::new();
    for service in services {
        let name = service.get("Name")?.as_str()?;
        if !matches!(name, "SSDPSRV" | "upnphost") {
            return None;
        }
        let start_type = service.get("StartType")?.as_str()?;
        if !matches!(start_type, "Automatic" | "Manual" | "Disabled") {
            return None;
        }
        let status = service.get("Status")?.as_str()?;
        let action = match status {
            "Running" => "Start-Service",
            "Stopped" => "Stop-Service",
            _ => return None,
        };
        script.push_str(&format!(
            "Set-Service -Name '{name}' -StartupType {start_type} -ErrorAction SilentlyContinue; {action} -Name '{name}' -ErrorAction SilentlyContinue; "
        ));
    }
    Some(script)
}

fn is_safe_interface_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.' | '{' | '}')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llmnr_and_mdns_plans_are_exact_and_static() {
        for protocol in [DiscoveryProtocolId::Llmnr, DiscoveryProtocolId::Mdns] {
            let plan = plan(
                EcRemediationId::Rem16DiscoveryProtocol,
                &EcTargetParams::DiscoveryProtocol { protocol },
            )
            .expect("plan");
            assert!(plan.read_command.contains("DNSClient"));
            assert!(plan.read_command.contains("Enabled"));
            assert_eq!(plan.verify_command, plan.read_command);
        }
    }

    #[test]
    fn smb_signing_requires_the_signature_value() {
        let plan = plan(
            EcRemediationId::Rem16DiscoveryProtocol,
            &EcTargetParams::DiscoveryProtocol {
                protocol: DiscoveryProtocolId::SmbSigning,
            },
        )
        .expect("plan");
        assert!(plan.read_command.contains("RequireSecuritySignature"));
        assert!(plan.write_command.contains("-Value 1"));
        assert!(plan.rollback_command.contains("-Value 0"));
    }

    #[test]
    fn upnp_targets_only_the_two_host_services() {
        let plan = plan(EcRemediationId::Rem17UpnpHost, &EcTargetParams::UpnpHost).expect("plan");
        assert!(plan.write_command.contains("SSDPSRV,upnphost"));
        assert!(plan.write_command.contains("Set-Service"));
        assert!(!plan.write_command.contains("router"));
    }

    #[test]
    fn nbt_rollback_restores_each_interface() {
        let state = r#"{"Enabled":true,"Interfaces":[{"Name":"{GUID-1}","Value":0},{"Name":"{GUID-2}","Value":2},{"Name":"{GUID-3}","Value":null}]}"#;
        let command = nbt_rollback_command(state).expect("rollback");
        assert!(command.contains("{GUID-1}") && command.contains("-Value 0"));
        assert!(command.contains("{GUID-2}") && command.contains("-Value 2"));
        assert!(command.contains("Remove-ItemProperty"));
        let malicious = r#"{"Interfaces":[{"Name":"x'; Remove-Item C:\\","Value":0}]}"#;
        assert!(nbt_rollback_command(malicious).is_none());
    }

    #[test]
    fn upnp_rollback_restores_each_service() {
        let state = r#"{"Enabled":false,"Services":[{"Name":"SSDPSRV","Status":"Running","StartType":"Manual"},{"Name":"upnphost","Status":"Stopped","StartType":"Disabled"}]}"#;
        let command = upnp_rollback_command(state).expect("rollback");
        assert!(command.contains("SSDPSRV") && command.contains("-StartupType Manual"));
        assert!(command.contains("upnphost") && command.contains("-StartupType Disabled"));
        assert!(command.contains("Start-Service") && command.contains("Stop-Service"));
    }

    #[test]
    fn wrong_targets_are_refused() {
        assert!(plan(
            EcRemediationId::Rem16DiscoveryProtocol,
            &EcTargetParams::UpnpHost,
        )
        .is_none());
        assert!(plan(
            EcRemediationId::Rem17UpnpHost,
            &EcTargetParams::DiscoveryProtocol {
                protocol: DiscoveryProtocolId::Llmnr,
            },
        )
        .is_none());
    }
}
