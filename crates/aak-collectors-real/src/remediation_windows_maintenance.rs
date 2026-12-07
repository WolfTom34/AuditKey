//! Windows `EC` family: signed package installation (REM07/REM22).
//!
//! The package path and digest are resolved by the orchestrator from the mission catalogue and
//! bound by the approval. This module only accepts `.msu`/`.msi` files, builds fixed PowerShell
//! commands, and treats a pending reboot as `Deferred` — never as success.

use aak_ports::{EcPackageVerifyKind, EcRemediationId, EcTargetParams};

use crate::remediation_real::EcCommandPlan;

const REBOOT_CHECK: &str = "((Test-Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Component Based Servicing\\RebootPending') -or (Test-Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WindowsUpdate\\Auto Update\\RebootRequired'))";

fn hotfix_read(value: &str) -> String {
    let mut script = String::from("$r=Get-HotFix -Id '");
    script.push_str(value);
    script.push_str("' -ErrorAction SilentlyContinue; if ($null -ne $r) { '{\"Enabled\":true}' } else { '{\"Enabled\":false}' }");
    script
}

fn service_read(value: &str) -> String {
    let mut script = String::from("$s=Get-Service -Name '");
    script.push_str(value);
    script.push_str("' -ErrorAction SilentlyContinue; if ($null -ne $s -and $s.Status -eq 'Running') { '{\"Enabled\":true}' } else { '{\"Enabled\":false}' }");
    script
}

fn read_for(kind: EcPackageVerifyKind, value: &str) -> Option<String> {
    match kind {
        EcPackageVerifyKind::KbInstalled => Some(hotfix_read(value)),
        EcPackageVerifyKind::ServiceRunning => Some(service_read(value)),
        _ => None,
    }
}

fn deferred_verify(read: &str) -> String {
    let mut script = String::from("if ");
    script.push_str(REBOOT_CHECK);
    script.push_str(" { '{\"Deferred\":true}' } else { ");
    script.push_str(read);
    script.push_str(" }");
    script
}

fn quoted_path(path: &str) -> String {
    let mut value = String::from("'");
    value.push_str(path);
    value.push('\'');
    value
}

/// Builds the exact Windows plan for REM07/REM22.
#[must_use]
pub(crate) fn plan(remediation: EcRemediationId, target: &EcTargetParams) -> Option<EcCommandPlan> {
    let (package_path, package_sha256, verify_kind, verify_value) = match (remediation, target) {
        (
            EcRemediationId::Rem07InstallUpdates,
            EcTargetParams::UpdatePackage {
                package_path,
                package_sha256,
                verify_kind,
                verify_value,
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
                ..
            },
        ) => (package_path, package_sha256, *verify_kind, verify_value),
        _ => return None,
    };
    let read = read_for(verify_kind, verify_value)?;
    let path = quoted_path(package_path);
    let signature = format!(
        "$sig=Get-AuthenticodeSignature {path}; if ($sig.Status -ne 'Valid') {{ Write-Error 'SIGNATURE_INVALID'; exit 1 }}; "
    );
    let mut read_with_signature = String::with_capacity(signature.len() + read.len());
    read_with_signature.push_str(&signature);
    read_with_signature.push_str(&read);
    let verify = deferred_verify(&read);
    let digest = aak_ports::hex_encode(package_sha256).to_ascii_uppercase();
    let precheck = format!(
        "$h=(Get-FileHash -Algorithm SHA256 {path}).Hash; if ($h -ne '{digest}') {{ Write-Error 'DIGEST_MISMATCH'; exit 1 }}; "
    );
    let lower = package_path.to_ascii_lowercase();
    let (install, rollback) = if lower.ends_with(".msu") {
        (
            format!("wusa.exe {path} /quiet /norestart"),
            if verify_kind == EcPackageVerifyKind::KbInstalled {
                let kb = verify_value
                    .strip_prefix("KB")
                    .or_else(|| verify_value.strip_prefix("kb"))
                    .unwrap_or(verify_value);
                format!("wusa.exe /uninstall /kb:{kb} /quiet /norestart")
            } else {
                return None;
            },
        )
    } else if lower.ends_with(".msi") {
        (
            format!("msiexec.exe /i {path} /qn /norestart"),
            format!("msiexec.exe /x {path} /qn /norestart"),
        )
    } else {
        return None;
    };
    let mut write = String::with_capacity(precheck.len() + install.len());
    write.push_str(&precheck);
    write.push_str(&install);
    Some(EcCommandPlan {
        remediation,
        read_command: read_with_signature,
        write_command: write,
        verify_command: verify,
        rollback_command: rollback,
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
        }
    }

    #[test]
    fn msu_update_uses_wusa_and_kb_verification() {
        let plan = plan(
            EcRemediationId::Rem07InstallUpdates,
            &update(
                EcPackageVerifyKind::KbInstalled,
                "KB5031234",
                "C:\\ProgramData\\AAK\\ec-packages\\update.msu",
            ),
        )
        .expect("plan");
        assert!(plan.write_command.contains("wusa.exe"));
        assert!(plan.write_command.contains("Get-FileHash"));
        assert!(plan.read_command.contains("Get-HotFix"));
        assert!(plan.read_command.contains("Get-AuthenticodeSignature"));
        assert!(plan.verify_command.contains("Deferred"));
        assert!(plan.rollback_command.contains("/uninstall"));
    }

    #[test]
    fn msi_av_uses_service_verification() {
        let target = EcTargetParams::AvPackage {
            package_ref: "av-1".into(),
            package_path: "C:\\ProgramData\\AAK\\ec-packages\\av.msi".into(),
            package_sha256: [0xCD; 32],
            target_version: "5.2.1".into(),
            verify_kind: EcPackageVerifyKind::ServiceRunning,
            verify_value: "ContosoAgent".into(),
        };
        let plan = plan(EcRemediationId::Rem22AvInstall, &target).expect("plan");
        assert!(plan.write_command.contains("msiexec.exe /i"));
        assert!(plan.read_command.contains("Get-Service"));
        assert!(plan.rollback_command.contains("msiexec.exe /x"));
    }

    #[test]
    fn unsupported_extensions_and_kinds_are_refused() {
        assert!(plan(
            EcRemediationId::Rem07InstallUpdates,
            &update(
                EcPackageVerifyKind::PkgReceipt,
                "com.example.pkg",
                "C:\\pkg.exe",
            ),
        )
        .is_none());
        assert!(plan(
            EcRemediationId::Rem07InstallUpdates,
            &update(EcPackageVerifyKind::KbInstalled, "KB5031234", "C:\\pkg.zip",),
        )
        .is_none());
    }
}
