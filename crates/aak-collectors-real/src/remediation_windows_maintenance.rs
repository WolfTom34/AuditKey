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
    let read = read_for(verify_kind, verify_value)?;
    let path = quoted_path(package_path);
    let signature = format!(
        "$sig=Get-AuthenticodeSignature {path}; if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Thumbprint -ne '{signer}') {{ Write-Error 'SIGNATURE_INVALID'; exit 1 }}; "
    );
    let mut read_with_signature = String::with_capacity(signature.len() + read.len());
    read_with_signature.push_str(&signature);
    read_with_signature.push_str(&read);
    let verify = deferred_verify(&read);
    let digest = aak_ports::hex_encode(package_sha256).to_ascii_uppercase();
    let lower = package_path.to_ascii_lowercase();
    let extension = if lower.ends_with(".msu") {
        "msu"
    } else if lower.ends_with(".msi") {
        "msi"
    } else {
        return None;
    };
    let staging = format!(
        "$ErrorActionPreference='Stop'; \
         $programData=[Environment]::GetFolderPath([Environment+SpecialFolder]::CommonApplicationData); \
         Get-ChildItem -LiteralPath $programData -Directory -Filter 'AAK-ec-staging-*' -ErrorAction SilentlyContinue | Where-Object {{ $_.LastWriteTime -lt (Get-Date).AddHours(-1) }} | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; \
         $stage=Join-Path $programData ('AAK-ec-staging-' + [guid]::NewGuid().ToString('N')); \
         New-Item -ItemType Directory -Path $stage | Out-Null; \
         $item=Get-Item -LiteralPath $stage -Force; \
         if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {{ Write-Error 'STAGING_REPARSE'; exit 1 }}; \
         icacls $stage /inheritance:r /grant:r '*S-1-5-32-544:(OI)(CI)F' '*S-1-5-18:(OI)(CI)F' | Out-Null; \
         if ($LASTEXITCODE -ne 0) {{ Write-Error 'STAGING_ACL_FAILED'; exit 1 }}; \
         $copy=Join-Path $stage 'package.{extension}'; \
         Copy-Item -LiteralPath {path} -Destination $copy -Force; "
    );
    let precheck = format!(
        "{staging}$sig=Get-AuthenticodeSignature -LiteralPath $copy; if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Thumbprint -ne '{signer}') {{ Write-Error 'SIGNATURE_INVALID'; exit 1 }}; $h=(Get-FileHash -Algorithm SHA256 -LiteralPath $copy).Hash; if ($h -ne '{digest}') {{ Write-Error 'DIGEST_MISMATCH'; exit 1 }}; "
    );
    let (install, rollback) = if extension == "msu" {
        (
            "$p=Start-Process -FilePath 'wusa.exe' -ArgumentList @($copy,'/quiet','/norestart') -Wait -PassThru; if ($p.ExitCode -ne 0 -and $p.ExitCode -ne 3010) { exit $p.ExitCode }".to_owned(),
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
    } else {
        (
            "$p=Start-Process -FilePath 'msiexec.exe' -ArgumentList @('/i',$copy,'/qn','/norestart') -Wait -PassThru; if ($p.ExitCode -ne 0 -and $p.ExitCode -ne 3010) { exit $p.ExitCode }".to_owned(),
            format!("msiexec.exe /x {path} /qn /norestart"),
        )
    };
    let install = format!(
        "try {{ {install} }} finally {{ Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue }}"
    );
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
            signer: "AABBCCDDEEFF00112233445566778899AABBCCDD".into(),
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
        assert!(plan.write_command.contains("Start-Process"));
        assert!(plan.write_command.contains("-Wait"));
        assert!(plan.write_command.contains("Get-FileHash"));
        assert!(plan.write_command.contains("Get-AuthenticodeSignature"));
        assert!(plan.write_command.contains("Copy-Item"));
        assert!(plan.write_command.contains("icacls"));
        assert!(plan.write_command.contains("AAK-ec-staging-"));
        assert!(plan.write_command.contains("ReparsePoint"));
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
            signer: "AABBCCDDEEFF00112233445566778899AABBCCDD".into(),
        };
        let plan = plan(EcRemediationId::Rem22AvInstall, &target).expect("plan");
        assert!(plan.write_command.contains("msiexec.exe"));
        assert!(plan.write_command.contains("'/i'"));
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
