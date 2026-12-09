//! Bounded package catalogue for maintenance `EC` (`REM07`/`REM22`).
//!
//! The catalogue lives under `<Clé A>/ec-packages/catalog.json`. It is data, not a command
//! source: the adapter receives only a resolved absolute path, a SHA-256 digest, a version, and
//! a closed verification probe. No free-form command is read from the catalogue.

use std::io::Read;
use std::path::{Path, PathBuf};

use aak_ports::{hex_decode, is_safe_package_ref, EcPackageVerifyKind, TargetOs};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::OrchestratorError;

/// Package family requested by the action.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum EcPackageKind {
    /// REM07 update package.
    Update,
    /// REM22 antivirus/EDR package.
    Av,
}

/// Package resolved from the catalogue and bound to an approval.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct ResolvedPackage {
    /// Absolute path under the package directory.
    pub package_path: String,
    /// SHA-256 computed from the file and compared with the catalogue.
    pub package_sha256: [u8; 32],
    /// Version expected after installation.
    pub target_version: String,
    /// Closed verification probe.
    pub verify_kind: EcPackageVerifyKind,
    /// Probe value.
    pub verify_value: String,
    /// Expected package signer (`Team ID` or certificate thumbprint).
    pub signer: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Catalog {
    packages: Vec<PackageEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackageEntry {
    package_ref: String,
    os: String,
    arch: String,
    kind: String,
    filename: String,
    sha256: String,
    version: String,
    verify: VerifySpec,
    #[serde(default)]
    signer_team_id: Option<String>,
    #[serde(default)]
    signer_thumbprint: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VerifySpec {
    kind: String,
    value: String,
}

/// Resolves `package_ref` from the mission catalogue and verifies the file digest.
///
/// # Errors
/// Returns `EC_PACKAGE_*` workflow errors for a missing catalogue, an unknown or incompatible
/// entry, a path outside the package directory, or a digest mismatch.
pub(super) fn resolve(
    root: &Path,
    package_ref: &str,
    os: TargetOs,
    kind: EcPackageKind,
) -> Result<ResolvedPackage, OrchestratorError> {
    if !is_safe_package_ref(package_ref) {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_REF_INVALID"));
    }
    let package_dir_path = package_dir(root);
    let catalog_path = package_dir_path.join("catalog.json");
    let bytes = std::fs::read(&catalog_path)
        .map_err(|_| OrchestratorError::Workflow("EC_PACKAGE_CATALOG_ABSENT"))?;
    if bytes.is_empty() || bytes.len() > 64 * 1024 {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_CATALOG_INVALID"));
    }
    let catalog: Catalog = serde_json::from_slice(&bytes)
        .map_err(|_| OrchestratorError::Workflow("EC_PACKAGE_CATALOG_INVALID"))?;
    let entry = catalog
        .packages
        .iter()
        .find(|entry| entry.package_ref == package_ref)
        .ok_or(OrchestratorError::Workflow("EC_PACKAGE_NOT_FOUND"))?;
    if entry.os != os_tag(os) || entry.arch != arch_tag(os) {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_OS_MISMATCH"));
    }
    let expected_kind = match kind {
        EcPackageKind::Update => "UPDATE",
        EcPackageKind::Av => "AV",
    };
    if entry.kind != expected_kind {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_KIND_MISMATCH"));
    }
    let signer = match os {
        TargetOs::MacOs => {
            let signer = entry
                .signer_team_id
                .clone()
                .ok_or(OrchestratorError::Workflow("EC_PACKAGE_SIGNER_MISSING"))?;
            if signer.len() != 10 || !signer.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
                return Err(OrchestratorError::Workflow("EC_PACKAGE_SIGNER_INVALID"));
            }
            signer
        }
        TargetOs::Windows => {
            let raw = entry
                .signer_thumbprint
                .clone()
                .ok_or(OrchestratorError::Workflow("EC_PACKAGE_SIGNER_MISSING"))?;
            let normalized: String = raw
                .chars()
                .filter(|character| !character.is_whitespace() && *character != ':')
                .collect();
            if !matches!(normalized.len(), 40 | 64)
                || !normalized.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err(OrchestratorError::Workflow("EC_PACKAGE_SIGNER_INVALID"));
            }
            normalized.to_ascii_uppercase()
        }
        TargetOs::Other => return Err(OrchestratorError::Workflow("EC_PACKAGE_OS_MISMATCH")),
    };
    if !is_safe_filename(&entry.filename) {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_FILENAME_INVALID"));
    }
    let package_path = package_dir_path.join(&entry.filename);
    let metadata = std::fs::symlink_metadata(&package_path)
        .map_err(|_| OrchestratorError::Workflow("EC_PACKAGE_FILE_ABSENT"))?;
    if metadata.file_type().is_symlink()
        || !metadata.is_file()
        || metadata.len() == 0
        || metadata.len() > 2 * 1024 * 1024 * 1024
    {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_FILE_INVALID"));
    }
    let canonical_dir = std::fs::canonicalize(&package_dir_path)
        .map_err(|_| OrchestratorError::Workflow("EC_PACKAGE_FILE_INVALID"))?;
    let canonical_file = std::fs::canonicalize(&package_path)
        .map_err(|_| OrchestratorError::Workflow("EC_PACKAGE_FILE_INVALID"))?;
    if canonical_file.parent() != Some(canonical_dir.as_path()) {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_FILE_INVALID"));
    }
    let expected: [u8; 32] = hex_decode(&entry.sha256)
        .ok()
        .and_then(|value| value.try_into().ok())
        .ok_or(OrchestratorError::Workflow("EC_PACKAGE_DIGEST_INVALID"))?;
    let actual = hash_file(&canonical_file)?;
    if actual != expected {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_DIGEST_MISMATCH"));
    }
    let (verify_kind, verify_value) = parse_verify(&entry.verify)?;
    if !verify_kind_compatible(verify_kind, os) {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_VERIFY_MISMATCH"));
    }
    let package_path = canonical_file
        .to_str()
        .ok_or(OrchestratorError::Workflow("EC_PACKAGE_PATH_INVALID"))?
        .to_owned();
    Ok(ResolvedPackage {
        package_path,
        package_sha256: actual,
        target_version: entry.version.clone(),
        verify_kind,
        verify_value,
        signer,
    })
}

fn parse_verify(spec: &VerifySpec) -> Result<(EcPackageVerifyKind, String), OrchestratorError> {
    let kind = match spec.kind.as_str() {
        "KB_INSTALLED" => EcPackageVerifyKind::KbInstalled,
        "SERVICE_RUNNING" => EcPackageVerifyKind::ServiceRunning,
        "PKG_RECEIPT" => EcPackageVerifyKind::PkgReceipt,
        "PROCESS_RUNNING" => EcPackageVerifyKind::ProcessRunning,
        _ => return Err(OrchestratorError::Workflow("EC_PACKAGE_VERIFY_INVALID")),
    };
    if !aak_ports::is_safe_ec_token(&spec.value) {
        return Err(OrchestratorError::Workflow("EC_PACKAGE_VERIFY_INVALID"));
    }
    Ok((kind, spec.value.clone()))
}

const fn verify_kind_compatible(kind: EcPackageVerifyKind, os: TargetOs) -> bool {
    matches!(
        (kind, os),
        (
            EcPackageVerifyKind::KbInstalled | EcPackageVerifyKind::ServiceRunning,
            TargetOs::Windows
        ) | (
            EcPackageVerifyKind::PkgReceipt | EcPackageVerifyKind::ProcessRunning,
            TargetOs::MacOs
        )
    )
}

fn hash_file(path: &Path) -> Result<[u8; 32], OrchestratorError> {
    let mut file = std::fs::File::open(path)
        .map_err(|_| OrchestratorError::Workflow("EC_PACKAGE_FILE_ABSENT"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|_| OrchestratorError::Workflow("EC_PACKAGE_FILE_UNREADABLE"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().into())
}

const fn os_tag(os: TargetOs) -> &'static str {
    match os {
        TargetOs::MacOs => "MACOS",
        TargetOs::Windows => "WINDOWS",
        TargetOs::Other => "OTHER",
    }
}

const fn arch_tag(os: TargetOs) -> &'static str {
    match os {
        TargetOs::MacOs => "AARCH64",
        TargetOs::Windows => "X86_64",
        TargetOs::Other => "UNIVERSAL",
    }
}

fn is_safe_filename(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value != "."
        && value != ".."
        && !value.contains('/')
        && !value.contains('\\')
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}

/// Returns the package directory for tests and provisioning.
#[must_use]
pub(crate) fn package_dir(root: &Path) -> PathBuf {
    root.join("ec-packages")
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::{hex_encode, sha256_digest};

    fn fixture() -> (PathBuf, [u8; 32]) {
        let root = std::env::temp_dir().join(format!(
            "aak-ec-packages-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let dir = package_dir(&root);
        std::fs::create_dir_all(&dir).expect("package dir");
        std::fs::write(dir.join("update.msu"), b"payload").expect("package file");
        let sha = sha256_digest(b"payload");
        let catalog = serde_json::json!({
            "packages": [{
                "packageRef": "upd-1",
                "os": "WINDOWS",
                "arch": "X86_64",
                "kind": "UPDATE",
                "filename": "update.msu",
                "sha256": hex_encode(&sha),
                "version": "1.2.3",
                "verify": { "kind": "KB_INSTALLED", "value": "KB5031234" },
                "signerThumbprint": "AABBCCDDEEFF00112233445566778899AABBCCDD"
            }]
        });
        std::fs::write(dir.join("catalog.json"), catalog.to_string()).expect("catalog");
        (root, sha)
    }

    #[test]
    fn resolves_a_matching_package() {
        let (root, sha) = fixture();
        let resolved =
            resolve(&root, "upd-1", TargetOs::Windows, EcPackageKind::Update).expect("resolved");
        assert!(resolved.package_path.ends_with("update.msu"));
        assert_eq!(resolved.package_sha256, sha);
        assert_eq!(resolved.verify_value, "KB5031234");
        assert_eq!(resolved.signer, "AABBCCDDEEFF00112233445566778899AABBCCDD");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn refuses_unknown_ref_and_os_mismatch() {
        let (root, _) = fixture();
        assert!(resolve(&root, "missing", TargetOs::Windows, EcPackageKind::Update).is_err());
        assert!(resolve(&root, "upd-1", TargetOs::MacOs, EcPackageKind::Update).is_err());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn refuses_digest_mismatch() {
        let (root, _) = fixture();
        std::fs::write(package_dir(&root).join("update.msu"), b"tampered").expect("tamper");
        let error = resolve(&root, "upd-1", TargetOs::Windows, EcPackageKind::Update)
            .expect_err("digest mismatch");
        assert!(matches!(
            error,
            OrchestratorError::Workflow("EC_PACKAGE_DIGEST_MISMATCH")
        ));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn refuses_missing_or_invalid_signer() {
        let (root, _) = fixture();
        let catalog = serde_json::json!({
            "packages": [{
                "packageRef": "upd-1",
                "os": "WINDOWS",
                "arch": "X86_64",
                "kind": "UPDATE",
                "filename": "update.msu",
                "sha256": "00".repeat(32),
                "version": "1.2.3",
                "verify": { "kind": "KB_INSTALLED", "value": "KB5031234" }
            }]
        });
        std::fs::write(package_dir(&root).join("catalog.json"), catalog.to_string())
            .expect("catalog");
        assert!(matches!(
            resolve(&root, "upd-1", TargetOs::Windows, EcPackageKind::Update),
            Err(OrchestratorError::Workflow("EC_PACKAGE_SIGNER_MISSING"))
        ));
        let catalog = serde_json::json!({
            "packages": [{
                "packageRef": "upd-1",
                "os": "WINDOWS",
                "arch": "X86_64",
                "kind": "UPDATE",
                "filename": "update.msu",
                "sha256": "00".repeat(32),
                "version": "1.2.3",
                "verify": { "kind": "KB_INSTALLED", "value": "KB5031234" },
                "signerThumbprint": "not-a-thumbprint"
            }]
        });
        std::fs::write(package_dir(&root).join("catalog.json"), catalog.to_string())
            .expect("catalog");
        assert!(matches!(
            resolve(&root, "upd-1", TargetOs::Windows, EcPackageKind::Update),
            Err(OrchestratorError::Workflow("EC_PACKAGE_SIGNER_INVALID"))
        ));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn refuses_traversal_filename() {
        let (root, _) = fixture();
        let catalog = serde_json::json!({
            "packages": [{
                "packageRef": "upd-1",
                "os": "WINDOWS",
                "arch": "X86_64",
                "kind": "UPDATE",
                "filename": "../evil.msu",
                "sha256": "00".repeat(32),
                "version": "1.2.3",
                "verify": { "kind": "KB_INSTALLED", "value": "KB5031234" },
                "signerThumbprint": "AABBCCDDEEFF00112233445566778899AABBCCDD"
            }]
        });
        std::fs::write(package_dir(&root).join("catalog.json"), catalog.to_string())
            .expect("catalog");
        assert!(resolve(&root, "upd-1", TargetOs::Windows, EcPackageKind::Update).is_err());
        let _ = std::fs::remove_dir_all(root);
    }
}
