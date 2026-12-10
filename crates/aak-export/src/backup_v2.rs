//! Standalone, encrypted `Backup B` v2 (H-03 B / OD-12 v2).
//!
//! `K_B = Argon2id(passphrase_B, salt_B, 64 MiB, t=3, p=1)` and the plaintext package is sealed
//! with XChaCha20-Poly1305. The manifest is signed by the organisation authority and verified
//! against a trust anchor supplied from outside `B`. No code, credential, export secret, or
//! `Clé A` key is ever included.

use crate::{
    sign_manifest_with_authority, verify_manifest_signature_any, SignedArtifact, SigningAuthority,
    SigningIdentity, TrustStore,
};
use aak_ports::sha256_digest;
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

/// Backup v2 magic.
pub const BACKUP_V2_MAGIC: &[u8; 8] = b"AAKB2V1\n";
/// Backup v2 schema.
pub const BACKUP_V2_SCHEMA: u16 = 2;
/// Protection profile.
pub const BACKUP_V2_PROFILE: &str = "ARGON2ID-XCHACHA20-POLY1305-V1";
/// Point B remains deferred (OD-12).
pub const BACKUP_V2_POINT_B: &str = "DEFERRED";
/// Readback/restore check label.
pub const BACKUP_V2_RESTORE_CHECK: &str = "READBACK_RECONSTRUCTED";
/// Argon2id memory cost (64 MiB).
pub const BACKUP_V2_M_COST_KIB: u32 = 65_536;
/// Argon2id iterations.
pub const BACKUP_V2_T_COST: u32 = 3;
/// Argon2id parallelism.
pub const BACKUP_V2_P_COST: u32 = 1;
/// Salt length.
pub const BACKUP_V2_SALT_LEN: usize = 16;
/// XChaCha20-Poly1305 nonce length.
pub const BACKUP_V2_NONCE_LEN: usize = 24;
/// Header length (magic + salt + nonce).
pub const BACKUP_V2_HEADER_LEN: usize = 8 + BACKUP_V2_SALT_LEN + BACKUP_V2_NONCE_LEN;

/// One file entry.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupV2Entry {
    /// Relative name.
    pub name: String,
    /// SHA-256.
    pub sha256: [u8; 32],
    /// Size in bytes.
    pub size_bytes: u64,
}

/// Signed, encrypted manifest.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupV2Manifest {
    /// Schema.
    pub schema_version: u16,
    /// Mission.
    pub audit_id: [u8; 16],
    /// Creation UTC seconds.
    pub created_at_utc_s: u64,
    /// Environment (`TEST` for the V1 real-limited backup).
    pub environment: String,
    /// Ruleset version.
    pub ruleset_version: u32,
    /// Ruleset digest.
    pub ruleset_digest: [u8; 32],
    /// Frozen report digest.
    pub report_digest: [u8; 32],
    /// Files.
    pub entries: Vec<BackupV2Entry>,
    /// Secret exclusion invariant.
    pub secret_excluded: bool,
    /// Protection profile.
    pub protection_profile: String,
    /// Point B.
    pub point_b_status: String,
    /// Restore check.
    pub restore_check: String,
}

/// Successful open.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OpenedBackupV2 {
    /// Manifest.
    pub manifest: BackupV2Manifest,
    /// Exact files.
    pub files: Vec<(String, Vec<u8>)>,
    /// Signature identity.
    pub signer: SigningIdentity,
    /// Trust assessment labels.
    pub trust: &'static str,
}

/// Backup v2 failure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BackupV2Error {
    /// Empty or invalid manifest.
    InvalidManifest,
    /// Secret-bearing entry.
    SecretPresent,
    /// Duplicate/invalid name.
    InvalidEntry,
    /// File set/hash mismatch.
    FileMismatch,
    /// Wrong passphrase or corrupted ciphertext.
    WrongPassphraseOrCorrupt,
    /// Invalid package framing/header.
    InvalidPackage,
    /// Signature missing/invalid.
    SignatureInvalid,
    /// Trust anchor/identity refused.
    TrustRejected,
    /// Encryption/storage failure.
    CryptoFailure,
}

impl BackupV2Manifest {
    /// Validates the v2 invariants.
    ///
    /// # Errors
    /// Returns [`BackupV2Error`] for a secret, duplicate, or invalid entry.
    pub fn validate(&self) -> Result<(), BackupV2Error> {
        if self.schema_version != BACKUP_V2_SCHEMA
            || self.protection_profile != BACKUP_V2_PROFILE
            || self.point_b_status != BACKUP_V2_POINT_B
            || self.restore_check != BACKUP_V2_RESTORE_CHECK
            || !self.secret_excluded
            || self.entries.is_empty()
        {
            return Err(BackupV2Error::InvalidManifest);
        }
        let mut names = std::collections::BTreeSet::new();
        for entry in &self.entries {
            validate_name(&entry.name)?;
            let lower = entry.name.to_ascii_lowercase();
            if lower.contains("secret") || lower.contains("credential") || lower.contains("code") {
                return Err(BackupV2Error::SecretPresent);
            }
            if !names.insert(entry.name.clone()) || entry.size_bytes == 0 {
                return Err(BackupV2Error::InvalidEntry);
            }
        }
        Ok(())
    }
}

fn validate_name(name: &str) -> Result<(), BackupV2Error> {
    if name.is_empty()
        || name.len() > 128
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || name.chars().any(char::is_control)
    {
        return Err(BackupV2Error::InvalidEntry);
    }
    Ok(())
}

/// Builds a signed and encrypted Backup B v2 package.
///
/// # Errors
/// Returns [`BackupV2Error`] on invalid entries, signature failure, or encryption failure.
pub fn build_backup_v2(
    mut manifest: BackupV2Manifest,
    files: &[(&str, &[u8])],
    authority: &dyn SigningAuthority,
    passphrase: &str,
) -> Result<Vec<u8>, BackupV2Error> {
    if passphrase.trim().is_empty() {
        return Err(BackupV2Error::InvalidManifest);
    }
    let mut sorted = files.to_vec();
    sorted.sort_by(|left, right| left.0.cmp(right.0));
    manifest.entries = sorted
        .iter()
        .map(|(name, bytes)| BackupV2Entry {
            name: (*name).to_owned(),
            sha256: sha256_digest(bytes),
            size_bytes: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
        })
        .collect();
    manifest.validate()?;
    let manifest_json =
        serde_json::to_vec(&manifest).map_err(|_| BackupV2Error::InvalidManifest)?;
    let signature = sign_manifest_with_authority(&manifest_json, authority)
        .map_err(|_| BackupV2Error::SignatureInvalid)?;
    let mut plaintext = Vec::with_capacity(manifest_json.len() + 64);
    push_blob(&mut plaintext, &manifest_json)?;
    push_signature(&mut plaintext, &signature)?;
    for (_, bytes) in &sorted {
        push_blob(&mut plaintext, bytes)?;
    }
    seal(&plaintext, passphrase)
}

/// Opens and verifies a Backup B v2 package.
///
/// # Errors
/// Returns [`BackupV2Error`] for wrong passphrase, corruption, signature, or trust refusal.
pub fn open_backup_v2(
    package: &[u8],
    passphrase: &str,
    verifying_key: &ed25519_dalek::VerifyingKey,
    trust_store: &TrustStore,
    now_utc_s: u64,
    trust_mode: crate::trust::TrustMode,
) -> Result<OpenedBackupV2, BackupV2Error> {
    let plaintext = open(package, passphrase)?;
    let (manifest_json, rest) = take_blob(&plaintext)?;
    let (signature_json, mut rest) = take_blob(rest)?;
    let manifest: BackupV2Manifest =
        serde_json::from_slice(manifest_json).map_err(|_| BackupV2Error::InvalidManifest)?;
    manifest.validate()?;
    let signature: BackupSignature =
        serde_json::from_slice(signature_json).map_err(|_| BackupV2Error::SignatureInvalid)?;
    let artifact = signature.into_artifact()?;
    verify_manifest_signature_any(manifest_json, &artifact, verifying_key)
        .map_err(|_| BackupV2Error::SignatureInvalid)?;
    let identity = artifact.identity.ok_or(BackupV2Error::SignatureInvalid)?;
    let assessment = match trust_mode {
        crate::trust::TrustMode::Current => trust_store.assess(&identity, now_utc_s),
        crate::trust::TrustMode::Archival => trust_store.assess_archival(&identity, now_utc_s),
    };
    if !matches!(assessment.trust, "TRUSTED_TEST" | "TRUSTED" | "ARCHIVAL") {
        return Err(BackupV2Error::TrustRejected);
    }
    let mut files = Vec::with_capacity(manifest.entries.len());
    for entry in &manifest.entries {
        let (bytes, next) = take_blob(rest)?;
        rest = next;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) != entry.size_bytes
            || sha256_digest(bytes) != entry.sha256
        {
            return Err(BackupV2Error::FileMismatch);
        }
        files.push((entry.name.clone(), bytes.to_vec()));
    }
    if !rest.is_empty() {
        return Err(BackupV2Error::InvalidPackage);
    }
    Ok(OpenedBackupV2 {
        manifest,
        files,
        signer: identity,
        trust: assessment.trust,
    })
}

#[derive(Serialize, Deserialize)]
struct BackupSignature {
    statement: String,
    signature: String,
    fingerprint: [u8; 32],
    identity: Option<SigningIdentity>,
}

impl BackupSignature {
    fn from_artifact(artifact: &SignedArtifact) -> Self {
        Self {
            statement: artifact.statement_json.clone(),
            signature: artifact.signature_hex.clone(),
            fingerprint: artifact.fingerprint,
            identity: artifact.identity.clone(),
        }
    }

    fn into_artifact(self) -> Result<SignedArtifact, BackupV2Error> {
        Ok(SignedArtifact {
            statement_json: self.statement,
            signature_hex: self.signature,
            fingerprint: self.fingerprint,
            identity: self.identity,
        })
    }
}

fn push_signature(out: &mut Vec<u8>, signature: &SignedArtifact) -> Result<(), BackupV2Error> {
    let bytes = serde_json::to_vec(&BackupSignature::from_artifact(signature))
        .map_err(|_| BackupV2Error::SignatureInvalid)?;
    push_blob(out, &bytes)
}

fn push_blob(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), BackupV2Error> {
    let len = u32::try_from(bytes.len()).map_err(|_| BackupV2Error::InvalidPackage)?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

fn take_blob(input: &[u8]) -> Result<(&[u8], &[u8]), BackupV2Error> {
    if input.len() < 4 {
        return Err(BackupV2Error::InvalidPackage);
    }
    let len = usize::try_from(u32::from_le_bytes(
        input[..4]
            .try_into()
            .map_err(|_| BackupV2Error::InvalidPackage)?,
    ))
    .map_err(|_| BackupV2Error::InvalidPackage)?;
    let end = 4_usize
        .checked_add(len)
        .ok_or(BackupV2Error::InvalidPackage)?;
    if end > input.len() {
        return Err(BackupV2Error::InvalidPackage);
    }
    Ok((&input[4..end], &input[end..]))
}

fn derive_key(
    passphrase: &str,
    salt: &[u8; BACKUP_V2_SALT_LEN],
) -> Result<Zeroizing<[u8; 32]>, BackupV2Error> {
    let params = Params::new(
        BACKUP_V2_M_COST_KIB,
        BACKUP_V2_T_COST,
        BACKUP_V2_P_COST,
        Some(32),
    )
    .map_err(|_| BackupV2Error::CryptoFailure)?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, &mut *key)
        .map_err(|_| BackupV2Error::CryptoFailure)?;
    Ok(key)
}

fn seal(plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>, BackupV2Error> {
    let mut salt = [0u8; BACKUP_V2_SALT_LEN];
    let mut nonce = [0u8; BACKUP_V2_NONCE_LEN];
    getrandom::fill(&mut salt).map_err(|_| BackupV2Error::CryptoFailure)?;
    getrandom::fill(&mut nonce).map_err(|_| BackupV2Error::CryptoFailure)?;
    let key = derive_key(passphrase, &salt)?;
    let mut header = Vec::with_capacity(BACKUP_V2_HEADER_LEN);
    header.extend_from_slice(BACKUP_V2_MAGIC);
    header.extend_from_slice(&salt);
    header.extend_from_slice(&nonce);
    let cipher =
        XChaCha20Poly1305::new_from_slice(&*key).map_err(|_| BackupV2Error::CryptoFailure)?;
    let ciphertext = cipher
        .encrypt(
            (&nonce).into(),
            Payload {
                msg: plaintext,
                aad: &header,
            },
        )
        .map_err(|_| BackupV2Error::CryptoFailure)?;
    let mut package = header;
    package.extend_from_slice(&ciphertext);
    Ok(package)
}

fn open(package: &[u8], passphrase: &str) -> Result<Vec<u8>, BackupV2Error> {
    if package.len() < BACKUP_V2_HEADER_LEN + 16 || &package[..8] != BACKUP_V2_MAGIC {
        return Err(BackupV2Error::InvalidPackage);
    }
    let mut salt = [0u8; BACKUP_V2_SALT_LEN];
    salt.copy_from_slice(&package[8..24]);
    let mut nonce = [0u8; BACKUP_V2_NONCE_LEN];
    nonce.copy_from_slice(&package[24..48]);
    let key = derive_key(passphrase, &salt)?;
    let cipher =
        XChaCha20Poly1305::new_from_slice(&*key).map_err(|_| BackupV2Error::CryptoFailure)?;
    cipher
        .decrypt(
            (&nonce).into(),
            Payload {
                msg: &package[BACKUP_V2_HEADER_LEN..],
                aad: &package[..BACKUP_V2_HEADER_LEN],
            },
        )
        .map_err(|_| BackupV2Error::WrongPassphraseOrCorrupt)
}

/// Builds a manifest skeleton with the fixed v2 fields.
#[must_use]
pub fn new_manifest(
    audit_id: [u8; 16],
    created_at_utc_s: u64,
    ruleset_version: u32,
    ruleset_digest: [u8; 32],
    report_digest: [u8; 32],
) -> BackupV2Manifest {
    BackupV2Manifest {
        schema_version: BACKUP_V2_SCHEMA,
        audit_id,
        created_at_utc_s,
        environment: "TEST".to_owned(),
        ruleset_version,
        ruleset_digest,
        report_digest,
        entries: Vec::new(),
        secret_excluded: true,
        protection_profile: BACKUP_V2_PROFILE.to_owned(),
        point_b_status: BACKUP_V2_POINT_B.to_owned(),
        restore_check: BACKUP_V2_RESTORE_CHECK.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trust::{SoftwareTestSigningAuthority, TrustAnchor};

    #[allow(clippy::type_complexity)]
    fn fixture() -> (
        SoftwareTestSigningAuthority,
        TrustStore,
        BackupV2Manifest,
        Vec<(&'static str, &'static [u8])>,
    ) {
        let authority = SoftwareTestSigningAuthority::new(&[0x44; 32], 1_700_000_000, 1);
        let identity = authority.identity().expect("identity").clone();
        let mut trust = TrustStore::new();
        trust
            .install_anchor(TrustAnchor::from_identity(&identity), 1_700_000_000)
            .expect("anchor");
        let manifest = new_manifest([0x42; 16], 1_700_000_000, 1, [0x11; 32], [0x22; 32]);
        (
            authority,
            trust,
            manifest,
            vec![
                ("report.json", b"{}".as_slice()),
                ("report.pdf", b"%PDF".as_slice()),
            ],
        )
    }

    #[test]
    fn encrypted_backup_round_trips_and_verifies_signature_and_trust() {
        let (authority, trust, manifest, files) = fixture();
        let package = build_backup_v2(manifest, &files, &authority, "Correct#Backup#Passphrase#9")
            .expect("package");
        assert_eq!(&package[..8], BACKUP_V2_MAGIC);
        let opened = open_backup_v2(
            &package,
            "Correct#Backup#Passphrase#9",
            &authority.verifying_key(),
            &trust,
            1_700_000_100,
            crate::trust::TrustMode::Current,
        )
        .expect("open");
        assert_eq!(opened.files.len(), 2);
        assert_eq!(opened.files[0].1, b"{}");
        assert_eq!(opened.trust, "TRUSTED_TEST");
        assert!(opened.manifest.secret_excluded);
    }

    #[test]
    fn archival_mode_allows_outdated_and_expired_but_not_revoked() {
        let (authority, trust, manifest, files) = fixture();
        let package = build_backup_v2(manifest, &files, &authority, "Correct#Backup#Passphrase#9")
            .expect("package");
        let outdated = 1_700_000_000 + 200 * 3_600;
        assert_eq!(
            open_backup_v2(
                &package,
                "Correct#Backup#Passphrase#9",
                &authority.verifying_key(),
                &trust,
                outdated,
                crate::trust::TrustMode::Current,
            )
            .err(),
            Some(BackupV2Error::TrustRejected)
        );
        let opened = open_backup_v2(
            &package,
            "Correct#Backup#Passphrase#9",
            &authority.verifying_key(),
            &trust,
            outdated,
            crate::trust::TrustMode::Archival,
        )
        .expect("archival open");
        assert_eq!(opened.trust, "ARCHIVAL");
        assert_eq!(opened.files.len(), 2);

        let expired = 1_700_000_000 + 400 * 86_400;
        let opened = open_backup_v2(
            &package,
            "Correct#Backup#Passphrase#9",
            &authority.verifying_key(),
            &trust,
            expired,
            crate::trust::TrustMode::Archival,
        )
        .expect("expired archival open");
        assert_eq!(opened.trust, "ARCHIVAL");
    }

    #[test]
    fn wrong_passphrase_and_tampering_are_refused() {
        let (authority, trust, manifest, files) = fixture();
        let package = build_backup_v2(manifest, &files, &authority, "Correct#Backup#Passphrase#9")
            .expect("package");
        assert_eq!(
            open_backup_v2(
                &package,
                "Wrong#Backup#Passphrase#9",
                &authority.verifying_key(),
                &trust,
                1_700_000_100,
                crate::trust::TrustMode::Current,
            )
            .err(),
            Some(BackupV2Error::WrongPassphraseOrCorrupt)
        );
        let mut tampered = package;
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert_eq!(
            open_backup_v2(
                &tampered,
                "Correct#Backup#Passphrase#9",
                &authority.verifying_key(),
                &trust,
                1_700_000_100,
                crate::trust::TrustMode::Current,
            )
            .err(),
            Some(BackupV2Error::WrongPassphraseOrCorrupt)
        );
    }

    #[test]
    fn secret_entries_and_unknown_anchors_are_refused() {
        let (authority, trust, manifest, _) = fixture();
        assert_eq!(
            build_backup_v2(
                manifest.clone(),
                &[("export-secret.txt", b"x")],
                &authority,
                "Correct#Backup#Passphrase#9",
            )
            .err(),
            Some(BackupV2Error::SecretPresent)
        );
        let package = build_backup_v2(
            manifest,
            &[("report.json", b"{}")],
            &authority,
            "Correct#Backup#Passphrase#9",
        )
        .expect("package");
        assert_eq!(
            open_backup_v2(
                &package,
                "Correct#Backup#Passphrase#9",
                &authority.verifying_key(),
                &TrustStore::new(),
                1_700_000_100,
                crate::trust::TrustMode::Current,
            )
            .err(),
            Some(BackupV2Error::TrustRejected)
        );
        let other = SoftwareTestSigningAuthority::new(&[0x55; 32], 1_700_000_000, 1);
        assert_eq!(
            open_backup_v2(
                &package,
                "Correct#Backup#Passphrase#9",
                &other.verifying_key(),
                &trust,
                1_700_000_100,
                crate::trust::TrustMode::Current,
            )
            .err(),
            Some(BackupV2Error::SignatureInvalid)
        );
    }
}
