//! Versioned `Backup B` package for laboratory `TEST` data.
//!
//! The package is a deterministic manifest plus the exact report/export files. It never contains
//! the export secret, codes, credentials, or OS secrets. The real restoration test is a G-08
//! campaign; E6 verifies write, readback, hashes, and in-memory reconstruction only.

use aak_ports::sha256_digest;
use serde::{Deserialize, Serialize};

/// Backup package schema version.
pub const BACKUP_MANIFEST_SCHEMA_VERSION: u16 = 1;
/// Fixed package magic.
pub const BACKUP_PACKAGE_MAGIC: &[u8; 6] = b"AAKB1\n";
/// Protection status: no cryptographic protection is claimed (OD-12).
pub const BACKUP_PROTECTION_NONE_DECLARED: &str = "NONE_DECLARED";
/// Point B remains deferred (OD-12).
pub const BACKUP_POINT_B_DEFERRED: &str = "DEFERRED";
/// Restore check performed by E6.
pub const BACKUP_RESTORE_READBACK: &str = "READBACK_RECONSTRUCTED";
/// Maximum entry name length.
pub const BACKUP_MAX_NAME_BYTES: usize = 128;

/// One file entry in the backup manifest.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    /// Relative file name.
    pub name: String,
    /// SHA-256 of the file bytes.
    pub sha256: [u8; 32],
    /// File size in bytes.
    pub size_bytes: u64,
}

/// `Backup B` manifest.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    /// Schema version.
    pub schema_version: u16,
    /// Mission audit identifier.
    pub audit_id: [u8; 16],
    /// Creation timestamp in UTC seconds.
    pub created_at_utc_s: u64,
    /// Environment (`TEST` only).
    pub environment: String,
    /// G-01 ruleset version.
    pub ruleset_version: u32,
    /// G-01 ruleset digest.
    pub ruleset_digest: [u8; 32],
    /// Frozen report digest.
    pub report_digest: [u8; 32],
    /// File entries, sorted by name.
    pub entries: Vec<BackupEntry>,
    /// The export secret is excluded.
    pub secret_excluded: bool,
    /// Declared protection status.
    pub protection_status: String,
    /// Point B status.
    pub point_b_status: String,
    /// Restore-check status.
    pub restore_check: String,
}

/// Backup manifest/package validation failure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BackupError {
    /// No file entry.
    EmptyManifest,
    /// A file name is empty, too long, or contains a traversal/control character.
    InvalidEntryName,
    /// Two entries use the same name.
    DuplicateEntry,
    /// The package attempts to include a secret-bearing entry.
    SecretPresent,
    /// The manifest is not bound to the `TEST` environment.
    NotTestEnvironment,
    /// The protection status is missing or invalid.
    InvalidProtectionStatus,
    /// The point B status is missing or invalid.
    InvalidPointBStatus,
    /// The file list does not match the manifest.
    FileSetMismatch,
    /// A file hash does not match its manifest entry.
    HashMismatch,
    /// The package framing is corrupt.
    InvalidPackage,
}

impl BackupManifest {
    /// Validates the manifest invariants.
    ///
    /// # Errors
    /// Returns [`BackupError`] for an invalid name, duplicate entry, secret-bearing entry, or
    /// missing mandatory OD-12 fields.
    pub fn validate(&self) -> Result<(), BackupError> {
        if self.schema_version != BACKUP_MANIFEST_SCHEMA_VERSION {
            return Err(BackupError::InvalidPackage);
        }
        if self.environment != "TEST" {
            return Err(BackupError::NotTestEnvironment);
        }
        if !self.secret_excluded {
            return Err(BackupError::SecretPresent);
        }
        if self.protection_status != BACKUP_PROTECTION_NONE_DECLARED {
            return Err(BackupError::InvalidProtectionStatus);
        }
        if self.point_b_status != BACKUP_POINT_B_DEFERRED {
            return Err(BackupError::InvalidPointBStatus);
        }
        if self.entries.is_empty() {
            return Err(BackupError::EmptyManifest);
        }
        let mut names = std::collections::BTreeSet::new();
        for entry in &self.entries {
            validate_name(&entry.name)?;
            if entry.name.to_ascii_lowercase().contains("secret")
                || entry.name.to_ascii_lowercase().contains("credential")
            {
                return Err(BackupError::SecretPresent);
            }
            if !names.insert(entry.name.clone()) {
                return Err(BackupError::DuplicateEntry);
            }
            if entry.size_bytes == 0 {
                return Err(BackupError::InvalidPackage);
            }
        }
        Ok(())
    }

    /// Serializes the manifest to canonical JSON.
    ///
    /// # Errors
    /// Returns [`BackupError::InvalidPackage`] if serialization fails.
    pub fn to_json(&self) -> Result<Vec<u8>, BackupError> {
        serde_json::to_vec(self).map_err(|_| BackupError::InvalidPackage)
    }
}

fn validate_name(name: &str) -> Result<(), BackupError> {
    if name.is_empty()
        || name.len() > BACKUP_MAX_NAME_BYTES
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || name.chars().any(char::is_control)
    {
        return Err(BackupError::InvalidEntryName);
    }
    Ok(())
}

/// Builds a validated manifest from the exact files that will be packaged.
///
/// # Errors
/// Returns [`BackupError`] for a secret-bearing or invalid entry set.
pub fn build_manifest(
    audit_id: [u8; 16],
    created_at_utc_s: u64,
    ruleset_version: u32,
    ruleset_digest: [u8; 32],
    report_digest: [u8; 32],
    files: &[(&str, &[u8])],
) -> Result<BackupManifest, BackupError> {
    if files.is_empty() {
        return Err(BackupError::EmptyManifest);
    }
    let mut entries = files
        .iter()
        .map(|(name, bytes)| BackupEntry {
            name: (*name).to_owned(),
            sha256: sha256_digest(bytes),
            size_bytes: bytes.len() as u64,
        })
        .collect::<Vec<_>>();
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    let manifest = BackupManifest {
        schema_version: BACKUP_MANIFEST_SCHEMA_VERSION,
        audit_id,
        created_at_utc_s,
        environment: "TEST".to_owned(),
        ruleset_version,
        ruleset_digest,
        report_digest,
        entries,
        secret_excluded: true,
        protection_status: BACKUP_PROTECTION_NONE_DECLARED.to_owned(),
        point_b_status: BACKUP_POINT_B_DEFERRED.to_owned(),
        restore_check: BACKUP_RESTORE_READBACK.to_owned(),
    };
    manifest.validate()?;
    Ok(manifest)
}

/// Builds the deterministic binary package from a validated manifest and exact file bytes.
///
/// # Errors
/// Returns [`BackupError`] if the file set or hashes do not match the manifest.
pub fn build_package(
    manifest: &BackupManifest,
    files: &[(&str, &[u8])],
) -> Result<Vec<u8>, BackupError> {
    manifest.validate()?;
    let mut sorted = files.to_vec();
    sorted.sort_by(|left, right| left.0.cmp(right.0));
    if sorted.len() != manifest.entries.len() {
        return Err(BackupError::FileSetMismatch);
    }
    for (entry, (name, bytes)) in manifest.entries.iter().zip(sorted.iter()) {
        if entry.name != *name
            || entry.size_bytes != bytes.len() as u64
            || entry.sha256 != sha256_digest(bytes)
        {
            return Err(BackupError::HashMismatch);
        }
    }
    let manifest_json = manifest.to_json()?;
    let mut package = Vec::new();
    package.extend_from_slice(BACKUP_PACKAGE_MAGIC);
    package.extend_from_slice(&(manifest_json.len() as u32).to_le_bytes());
    package.extend_from_slice(&manifest_json);
    for (name, bytes) in sorted {
        package.extend_from_slice(&(name.len() as u32).to_le_bytes());
        package.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        package.extend_from_slice(name.as_bytes());
        package.extend_from_slice(bytes);
    }
    Ok(package)
}

/// Parses and validates a package, returning its manifest and entry names.
///
/// # Errors
/// Returns [`BackupError::InvalidPackage`] on framing or manifest errors.
pub fn parse_package(package: &[u8]) -> Result<BackupManifest, BackupError> {
    if package.len() < BACKUP_PACKAGE_MAGIC.len() + 4 || &package[..6] != BACKUP_PACKAGE_MAGIC {
        return Err(BackupError::InvalidPackage);
    }
    let manifest_len = u32::from_le_bytes(
        package[6..10]
            .try_into()
            .map_err(|_| BackupError::InvalidPackage)?,
    ) as usize;
    let start: usize = 10;
    let end = start
        .checked_add(manifest_len)
        .ok_or(BackupError::InvalidPackage)?;
    if end > package.len() {
        return Err(BackupError::InvalidPackage);
    }
    let manifest: BackupManifest =
        serde_json::from_slice(&package[start..end]).map_err(|_| BackupError::InvalidPackage)?;
    manifest.validate()?;
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> BackupManifest {
        build_manifest(
            [0x42; 16],
            1_700_000_000,
            1,
            [0x11; 32],
            [0x22; 32],
            &[("report.json", b"{}"), ("report.pdf", b"%PDF")],
        )
        .expect("manifest")
    }

    #[test]
    fn manifest_is_versioned_and_bound_to_test_od12_fields() {
        let manifest = manifest();
        assert_eq!(manifest.schema_version, 1);
        assert_eq!(manifest.environment, "TEST");
        assert!(manifest.secret_excluded);
        assert_eq!(manifest.protection_status, "NONE_DECLARED");
        assert_eq!(manifest.point_b_status, "DEFERRED");
        assert_eq!(manifest.entries.len(), 2);
    }

    #[test]
    fn package_roundtrip_is_deterministic_and_rejects_secret_entries() {
        let manifest = manifest();
        let package = build_package(
            &manifest,
            &[("report.pdf", b"%PDF"), ("report.json", b"{}")],
        )
        .expect("package");
        assert_eq!(parse_package(&package).expect("parse"), manifest);
        assert_eq!(
            package,
            build_package(
                &manifest,
                &[("report.pdf", b"%PDF"), ("report.json", b"{}")]
            )
            .expect("package again")
        );
        assert_eq!(
            build_manifest(
                [0x42; 16],
                1_700_000_000,
                1,
                [0x11; 32],
                [0x22; 32],
                &[("export-secret.txt", b"x")],
            ),
            Err(BackupError::SecretPresent)
        );
    }

    #[test]
    fn package_rejects_hash_mismatch_and_traversal() {
        let manifest = manifest();
        assert_eq!(
            build_package(
                &manifest,
                &[("report.pdf", b"%PDF"), ("report.json", b"{} ")]
            ),
            Err(BackupError::HashMismatch)
        );
        assert_eq!(
            build_manifest(
                [0x42; 16],
                1_700_000_000,
                1,
                [0x11; 32],
                [0x22; 32],
                &[("../report.json", b"{}")],
            ),
            Err(BackupError::InvalidEntryName)
        );
    }
}
