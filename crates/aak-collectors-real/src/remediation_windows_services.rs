//! Windows `EC` family: one exposed service at a time (REM14).
//!
//! One target selects exactly one service. The read and verify commands normalize the state to
//! a single `Enabled` boolean meaning "the service is still exposed". VNC is not catalogued: a
//! third-party service name cannot be inferred safely, so it is refused until a bounded
//! catalogue entry exists.

use aak_ports::{EcRemediationId, EcTargetParams, ExposedServiceId};
use serde_json::Value;

use crate::remediation_real::EcCommandPlan;

macro_rules! service_scripts {
    ($name:literal) => {
        (
            concat!(
                "$s=Get-Service -Name ", $name, " -ErrorAction SilentlyContinue; ",
                "if ($null -ne $s) { $on=($s.Status -eq 'Running' -or $s.StartType -ne 'Disabled'); $st=$s.StartType.ToString(); $status=$s.Status.ToString() } else { $on=$false; $st=$null; $status=$null }; ",
                "[pscustomobject]@{Enabled=$on;StartType=$st;Status=$status} | ConvertTo-Json -Compress"
            ),
            concat!(
                "$s=Get-Service -Name ", $name, " -ErrorAction SilentlyContinue; ",
                "if ($null -ne $s) { Stop-Service -Name ", $name, " -Force -ErrorAction SilentlyContinue; Set-Service -Name ", $name, " -StartupType Disabled -ErrorAction SilentlyContinue }"
            ),
            concat!(
                "$s=Get-Service -Name ", $name, " -ErrorAction SilentlyContinue; ",
                "if ($null -ne $s) { Set-Service -Name ", $name, " -StartupType Automatic -ErrorAction SilentlyContinue; Start-Service -Name ", $name, " -ErrorAction SilentlyContinue }"
            ),
        )
    };
}

const FTP: (&str, &str, &str) = service_scripts!("FTPSVC");
const SNMP: (&str, &str, &str) = service_scripts!("SNMP");
const RTSP: (&str, &str, &str) = service_scripts!("WMPNetworkSvc");
const PRINTING: (&str, &str, &str) = service_scripts!("Spooler");

const SMBV1_READ: &str = concat!(
    "$f=Get-WindowsOptionalFeature -Online -FeatureName SMB1Protocol -ErrorAction SilentlyContinue; ",
    "if ($null -eq $f -or $f.State -eq 'Disabled') { '{\"Enabled\":false}' } elseif ($f.State -eq 'DisablePending') { '{\"Deferred\":true}' } else { '{\"Enabled\":true}' }"
);
const SMBV1_WRITE: &str =
    "Disable-WindowsOptionalFeature -Online -FeatureName SMB1Protocol -NoRestart | Out-Null";
const SMBV1_ROLLBACK: &str =
    "Enable-WindowsOptionalFeature -Online -FeatureName SMB1Protocol -NoRestart | Out-Null";

const TELNET_READ: &str = concat!(
    "$f=Get-WindowsOptionalFeature -Online -FeatureName TelnetClient -ErrorAction SilentlyContinue; ",
    "if ($null -eq $f -or $f.State -eq 'Disabled') { '{\"Enabled\":false}' } elseif ($f.State -eq 'DisablePending') { '{\"Deferred\":true}' } else { '{\"Enabled\":true}' }"
);
const TELNET_WRITE: &str =
    "Disable-WindowsOptionalFeature -Online -FeatureName TelnetClient -NoRestart | Out-Null";
const TELNET_ROLLBACK: &str =
    "Enable-WindowsOptionalFeature -Online -FeatureName TelnetClient -NoRestart | Out-Null";

/// Builds the exact Windows plan for REM14.
#[must_use]
pub(crate) fn plan(remediation: EcRemediationId, target: &EcTargetParams) -> Option<EcCommandPlan> {
    let (read_command, write_command, rollback_command) = match (remediation, target) {
        (
            EcRemediationId::Rem14ExposedService,
            EcTargetParams::ExposedService {
                service: ExposedServiceId::SmbV1,
            },
        ) => (SMBV1_READ, SMBV1_WRITE, SMBV1_ROLLBACK),
        (
            EcRemediationId::Rem14ExposedService,
            EcTargetParams::ExposedService {
                service: ExposedServiceId::Telnet,
            },
        ) => (TELNET_READ, TELNET_WRITE, TELNET_ROLLBACK),
        (
            EcRemediationId::Rem14ExposedService,
            EcTargetParams::ExposedService {
                service: ExposedServiceId::Ftp,
            },
        ) => FTP,
        (
            EcRemediationId::Rem14ExposedService,
            EcTargetParams::ExposedService {
                service: ExposedServiceId::Snmp,
            },
        ) => SNMP,
        (
            EcRemediationId::Rem14ExposedService,
            EcTargetParams::ExposedService {
                service: ExposedServiceId::Rtsp,
            },
        ) => RTSP,
        (
            EcRemediationId::Rem14ExposedService,
            EcTargetParams::ExposedService {
                service: ExposedServiceId::Printing,
            },
        ) => PRINTING,
        // VNC has no single catalogued Windows service name: refuse rather than guess.
        (
            EcRemediationId::Rem14ExposedService,
            EcTargetParams::ExposedService {
                service: ExposedServiceId::Vnc,
            },
        ) => return None,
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

/// Rebuilds the service state from the captured `StartType` and `Status`.
#[must_use]
pub(crate) fn rollback_command(before_json: &str, service: ExposedServiceId) -> Option<String> {
    let name = match service {
        ExposedServiceId::Ftp => "FTPSVC",
        ExposedServiceId::Snmp => "SNMP",
        ExposedServiceId::Rtsp => "WMPNetworkSvc",
        ExposedServiceId::Printing => "Spooler",
        _ => return None,
    };
    let root: Value = serde_json::from_str(before_json).ok()?;
    let start_type = root.get("StartType")?.as_str()?;
    if !matches!(start_type, "Automatic" | "Manual" | "Disabled") {
        return None;
    }
    let status = root.get("Status")?.as_str()?;
    let action = match status {
        "Running" => "Start-Service",
        "Stopped" => "Stop-Service",
        _ => return None,
    };
    Some(format!(
        "$s=Get-Service -Name '{name}' -ErrorAction SilentlyContinue; if ($null -ne $s) {{ Set-Service -Name '{name}' -StartupType {start_type}; {action} -Name '{name}' -ErrorAction SilentlyContinue }}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_for_service(service: ExposedServiceId) -> Option<EcCommandPlan> {
        plan(
            EcRemediationId::Rem14ExposedService,
            &EcTargetParams::ExposedService { service },
        )
    }

    #[test]
    fn smbv1_and_telnet_use_optional_features() {
        for service in [ExposedServiceId::SmbV1, ExposedServiceId::Telnet] {
            let plan = plan_for_service(service).expect("feature plan");
            assert!(plan.read_command.contains("Get-WindowsOptionalFeature"));
            assert!(plan.read_command.contains("DisablePending"));
            assert!(plan.read_command.contains("Deferred"));
            assert!(plan
                .write_command
                .contains("Disable-WindowsOptionalFeature"));
            assert!(plan
                .rollback_command
                .contains("Enable-WindowsOptionalFeature"));
        }
    }

    #[test]
    fn service_plans_are_exact_and_static() {
        for (service, name) in [
            (ExposedServiceId::Ftp, "FTPSVC"),
            (ExposedServiceId::Snmp, "SNMP"),
            (ExposedServiceId::Rtsp, "WMPNetworkSvc"),
            (ExposedServiceId::Printing, "Spooler"),
        ] {
            let plan = plan_for_service(service).expect("service plan");
            assert!(plan.read_command.contains(name));
            assert!(plan.write_command.contains(name));
            assert!(plan.rollback_command.contains(name));
            assert!(!plan.write_command.contains("{{"));
        }
    }

    #[test]
    fn vnc_is_refused_until_catalogued() {
        assert!(plan_for_service(ExposedServiceId::Vnc).is_none());
    }

    #[test]
    fn service_rollback_restores_start_type_and_status() {
        let state = r#"{"Enabled":true,"StartType":"Manual","Status":"Stopped"}"#;
        let command = rollback_command(state, ExposedServiceId::Printing).expect("rollback");
        assert!(command.contains("-StartupType Manual"));
        assert!(command.contains("Stop-Service"));
        let invalid = r#"{"Enabled":true,"StartType":"Automatic","Status":"PausePending"}"#;
        assert!(rollback_command(invalid, ExposedServiceId::Printing).is_none());
    }

    #[test]
    fn wrong_target_is_refused() {
        assert!(plan(
            EcRemediationId::Rem14ExposedService,
            &EcTargetParams::UpnpHost,
        )
        .is_none());
    }
}
