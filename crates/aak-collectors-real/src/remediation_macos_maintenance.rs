//! macOS `EC` family: signed package installation (REM07/REM22).
//!
//! Only `.pkg` files are accepted. Verification is a closed receipt or process probe chosen by
//! the catalogue. macOS has no generic package rollback: the rollback command fails explicitly
//! and the UI must announce that a vendor uninstaller is required.

use aak_ports::{EcPackageVerifyKind, EcRemediationId, EcTargetParams};

use crate::remediation_macos::MacEcCommandPlan;

fn read_for(kind: EcPackageVerifyKind, value: &str) -> Option<String> {
    match kind {
        EcPackageVerifyKind::PkgReceipt => Some(format!(
            "pkgutil --pkg-info '{value}' >/dev/null 2>&1 && printf '{{\"Enabled\":true}}\\n' || printf '{{\"Enabled\":false}}\\n'"
        )),
        EcPackageVerifyKind::ProcessRunning => Some(format!(
            "pgrep -x '{value}' >/dev/null 2>&1 && printf '{{\"Enabled\":true}}\\n' || printf '{{\"Enabled\":false}}\\n'"
        )),
        _ => None,
    }
}

fn quoted_path(path: &str) -> String {
    let mut value = String::from("'");
    value.push_str(path);
    value.push('\'');
    value
}

/// Builds the exact macOS plan for REM07/REM22.
#[must_use]
pub(crate) fn plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    let (package_path, package_sha256, verify_kind, verify_value, signer) =
        match (remediation, target) {
            (
                EcRemediationId::Rem07InstallUpdates,
                EcTargetParams::UpdatePackage {
                    package_path,
                    package_sha256,
                    verify_kind,
                    verify_value,
                    signer,
                    ..
                },
            )
            | (
                EcRemediationId::Rem22AvInstall,
                EcTargetParams::AvPackage {
                    package_path,
                    package_sha256,
                    verify_kind,
                    verify_value,
                    signer,
                    ..
                },
            ) => (
                package_path,
                package_sha256,
                *verify_kind,
                verify_value,
                signer,
            ),
            _ => return None,
        };
    if !package_path.to_ascii_lowercase().ends_with(".pkg") {
        return None;
    }
    let read = read_for(verify_kind, verify_value)?;
    let path = quoted_path(package_path);
    let digest = aak_ports::hex_encode(package_sha256);
    let mut signature = String::new();
    signature.push_str("sig=$(pkgutil --check-signature ");
    signature.push_str(&path);
    signature.push_str(" 2>&1) || { echo 'SIGNATURE_INVALID' >&2; exit 1; }; ");
    signature.push_str("printf '%s' \"$sig\" | grep -F '(");
    signature.push_str(signer);
    signature.push_str(")' >/dev/null || { echo 'SIGNER_MISMATCH' >&2; exit 1; }; ");
    signature.push_str("spctl --assess --type install -vv ");
    signature.push_str(&path);
    signature.push_str(" >/dev/null 2>&1 || { echo 'NOTARIZATION_INVALID' >&2; exit 1; }; ");
    let mut read_script = signature.clone();
    read_script.push_str(&read);
    let mut write_script = signature;
    write_script.push_str("[ \"$(shasum -a 256 ");
    write_script.push_str(&path);
    write_script.push_str(" | awk '{print $1}')\" = \"");
    write_script.push_str(&digest);
    write_script.push_str("\" ] || { echo 'DIGEST_MISMATCH' >&2; exit 1; }; installer -pkg ");
    write_script.push_str(&path);
    write_script.push_str(" -target /");
    Some(MacEcCommandPlan {
        remediation,
        read_script,
        write_script,
        // A macOS receipt or process check is the independent readback.
        rollback_script: "echo 'PKG_ROLLBACK_UNSUPPORTED: use the vendor uninstaller' >&2; exit 1"
            .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(kind: EcPackageVerifyKind, value: &str, path: &str) -> EcTargetParams {
        EcTargetParams::UpdatePackage {
            package_ref: "upd-1".into(),
            package_path: path.into(),
            package_sha256: [0xAB; 32],
            target_version: "1.2.3".into(),
            verify_kind: kind,
            verify_value: value.into(),
            signer: "TEAMID1234".into(),
        }
    }

    #[test]
    fn pkg_update_uses_installer_and_receipt() {
        let plan = plan(
            EcRemediationId::Rem07InstallUpdates,
            &update(
                EcPackageVerifyKind::PkgReceipt,
                "com.example.update",
                "/Volumes/AAK-A/ec-packages/update.pkg",
            ),
        )
        .expect("plan");
        assert!(plan.write_script.contains("installer -pkg"));
        assert!(plan.write_script.contains("shasum -a 256"));
        assert!(plan.read_script.contains("pkgutil --pkg-info"));
        assert!(plan.read_script.contains("--check-signature"));
        assert!(plan.read_script.contains("SIGNER_MISMATCH"));
        assert!(plan.write_script.contains("SIGNER_MISMATCH"));
        assert!(plan.write_script.contains("NOTARIZATION_INVALID"));
        assert!(plan.rollback_script.contains("PKG_ROLLBACK_UNSUPPORTED"));
    }

    #[test]
    fn av_process_verification_is_supported() {
        let target = EcTargetParams::AvPackage {
            package_ref: "av-1".into(),
            package_path: "/Volumes/AAK-A/ec-packages/av.pkg".into(),
            package_sha256: [0xCD; 32],
            target_version: "5.2.1".into(),
            verify_kind: EcPackageVerifyKind::ProcessRunning,
            verify_value: "ContosoAgent".into(),
            signer: "TEAMID1234".into(),
        };
        let plan = plan(EcRemediationId::Rem22AvInstall, &target).expect("plan");
        assert!(plan.read_script.contains("pgrep -x"));
        assert!(plan.write_script.contains("installer -pkg"));
    }

    #[test]
    fn non_pkg_and_windows_probes_are_refused() {
        assert!(plan(
            EcRemediationId::Rem07InstallUpdates,
            &update(
                EcPackageVerifyKind::KbInstalled,
                "KB5031234",
                "/Volumes/AAK-A/ec-packages/update.msu",
            ),
        )
        .is_none());
        assert!(plan(
            EcRemediationId::Rem07InstallUpdates,
            &update(
                EcPackageVerifyKind::PkgReceipt,
                "com.example.update",
                "/Volumes/AAK-A/ec-packages/update.zip",
            ),
        )
        .is_none());
    }
}
