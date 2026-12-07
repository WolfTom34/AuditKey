//! macOS `EC` family: one exposed service at a time (REM14).
//!
//! Only `SNMP` and `PRINTING` have a documented launchd backend on the reference build.
//! SMBv1/Telnet/FTP/VNC/RTSP are refused: VNC is already covered by REM05 and the other
//! services have no native macOS backend. A service that is not installed reads as not exposed.

use aak_ports::{EcRemediationId, EcTargetParams, ExposedServiceId};
use serde_json::Value;

use crate::remediation_macos::MacEcCommandPlan;

macro_rules! launchd_scripts {
    ($label:literal, $plist:literal) => {
        (
            concat!(
                "if launchctl print system/", $label, " >/dev/null 2>&1; then l=true; else l=false; fi; if launchctl print-disabled system 2>/dev/null | grep -Fq '\"", $label, "\" => disabled'; then d=true; else d=false; fi; printf '{\"Enabled\":%s,\"Loaded\":%s,\"Disabled\":%s}\\n' \"$l\" \"$l\" \"$d\""
            ),
            concat!(
                "launchctl disable system/", $label, " 2>/dev/null || true; launchctl bootout system/", $label, " 2>/dev/null || true"
            ),
            concat!(
                "launchctl enable system/", $label, " 2>/dev/null || true; [ -f ", $plist, " ] && launchctl bootstrap system ", $plist, " 2>/dev/null || true"
            ),
        )
    };
}

const SNMP: (&str, &str, &str) = launchd_scripts!(
    "com.apple.snmpd",
    "/System/Library/LaunchDaemons/com.apple.snmpd.plist"
);
const PRINTING: (&str, &str, &str) = launchd_scripts!(
    "org.cups.cupsd",
    "/System/Library/LaunchDaemons/org.cups.cupsd.plist"
);

/// Rebuilds the launchd override and loaded state captured before the action.
#[must_use]
pub(crate) fn rollback_command(service: ExposedServiceId, before_json: &str) -> Option<String> {
    let (label, plist) = match service {
        ExposedServiceId::Snmp => (
            "com.apple.snmpd",
            "/System/Library/LaunchDaemons/com.apple.snmpd.plist",
        ),
        ExposedServiceId::Printing => (
            "org.cups.cupsd",
            "/System/Library/LaunchDaemons/org.cups.cupsd.plist",
        ),
        _ => return None,
    };
    let root: Value = serde_json::from_str(before_json).ok()?;
    let loaded = root.get("Loaded")?.as_bool()?;
    let disabled = root.get("Disabled")?.as_bool()?;
    let override_command = if disabled {
        format!("launchctl disable system/{label}")
    } else {
        format!("launchctl enable system/{label}")
    };
    let state_command = if loaded {
        format!("launchctl bootstrap system {plist}")
    } else {
        format!("launchctl bootout system/{label}")
    };
    Some(format!(
        "{override_command} 2>/dev/null || true; {state_command} 2>/dev/null || true"
    ))
}

/// Builds the exact macOS plan for REM14.
#[must_use]
pub(crate) fn plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    let (read_script, write_script, rollback_script) = match (remediation, target) {
        (
            EcRemediationId::Rem14ExposedService,
            EcTargetParams::ExposedService {
                service: ExposedServiceId::Snmp,
            },
        ) => SNMP,
        (
            EcRemediationId::Rem14ExposedService,
            EcTargetParams::ExposedService {
                service: ExposedServiceId::Printing,
            },
        ) => PRINTING,
        _ => return None,
    };
    Some(MacEcCommandPlan {
        remediation,
        read_script: read_script.to_owned(),
        write_script: write_script.to_owned(),
        rollback_script: rollback_script.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan_for_service(service: ExposedServiceId) -> Option<MacEcCommandPlan> {
        plan(
            EcRemediationId::Rem14ExposedService,
            &EcTargetParams::ExposedService { service },
        )
    }

    #[test]
    fn snmp_and_printing_use_their_launchd_jobs() {
        for (service, label) in [
            (ExposedServiceId::Snmp, "com.apple.snmpd"),
            (ExposedServiceId::Printing, "org.cups.cupsd"),
        ] {
            let plan = plan_for_service(service).expect("service plan");
            assert!(plan.read_script.contains(label));
            assert!(plan.write_script.contains("launchctl disable"));
            assert!(plan.rollback_script.contains("launchctl enable"));
        }
    }

    #[test]
    fn rollback_restores_launchd_override_and_loaded_state() {
        let state = r#"{"Enabled":true,"Loaded":true,"Disabled":false}"#;
        let command = rollback_command(ExposedServiceId::Printing, state).expect("rollback");
        assert!(command.contains("launchctl enable system/org.cups.cupsd"));
        assert!(command.contains("launchctl bootstrap system"));
        let stopped = r#"{"Enabled":false,"Loaded":false,"Disabled":true}"#;
        let command = rollback_command(ExposedServiceId::Snmp, stopped).expect("rollback");
        assert!(command.contains("launchctl disable system/com.apple.snmpd"));
        assert!(command.contains("launchctl bootout system/com.apple.snmpd"));
    }

    #[test]
    fn native_absent_services_are_refused() {
        for service in [
            ExposedServiceId::SmbV1,
            ExposedServiceId::Telnet,
            ExposedServiceId::Ftp,
            ExposedServiceId::Vnc,
            ExposedServiceId::Rtsp,
        ] {
            assert!(plan_for_service(service).is_none(), "{service:?}");
        }
    }
}
