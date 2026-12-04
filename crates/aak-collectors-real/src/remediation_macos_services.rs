//! macOS `EC` family: one exposed service at a time (REM14).
//!
//! Only `SNMP` and `PRINTING` have a documented launchd backend on the reference build.
//! SMBv1/Telnet/FTP/VNC/RTSP are refused: VNC is already covered by REM05 and the other
//! services have no native macOS backend. A service that is not installed reads as not exposed.

use aak_ports::{EcRemediationId, EcTargetParams, ExposedServiceId};

use crate::remediation_macos::MacEcCommandPlan;

macro_rules! launchd_scripts {
    ($label:literal, $plist:literal) => {
        (
            concat!(
                "if launchctl print system/", $label, " >/dev/null 2>&1; then printf '{\"Enabled\":true}\\n'; else printf '{\"Enabled\":false}\\n'; fi"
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
