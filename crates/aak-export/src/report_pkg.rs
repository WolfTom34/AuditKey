//! U11 report packages: strict framing, mission-key or scrypt encryption.
//!
//! The report is never written as a clear sidecar. Two packages share one schema:
//! an internal package encrypted with the mission `K_report`, and a shareable package
//! encrypted with the ephemeral export secret. The manifest is signed with the
//! organization signing authority and binds the exact entry bytes.

use age::secrecy::SecretString;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use ed25519_dalek::VerifyingKey;
use serde::{Deserialize, Serialize};
use std::fmt;
use zeroize::Zeroizing;

use crate::age_profile::{decrypt_age, encrypt_age, SCRYPT_LOG_N};
use crate::trust::{SigningAuthority, SigningIdentity};
use crate::{sign_report_package_manifest, verify_report_package_manifest, SignedArtifact};

/// Report package magic.
pub const REPORT_PACKAGE_MAGIC: &[u8; 7] = b"AAKRP1\n";
/// Report package framing schema.
pub const REPORT_PACKAGE_SCHEMA: u16 = 1;
/// Manifest schema identifier.
pub const REPORT_PACKAGE_MANIFEST_SCHEMA: &str = "AAK-REPORT-PKG-V1";
/// Mission-key encryption profile label.
pub const REPORT_PACKAGE_MISSION_PROFILE: &str = "AAK-REPORT-PKG-MISSION-V1";
/// Scrypt encryption profile label.
pub const REPORT_PACKAGE_SCRYPT_PROFILE: &str = "AAK-REPORT-PKG-SCRYPT-V1";

const PREFIX_LEN: usize = 7 + 2 + 1 + 1;
const MISSION_NONCE_LEN: usize = 24;
const MISSION_HEADER_LEN: usize = PREFIX_LEN + MISSION_NONCE_LEN + 4;
const SCRYPT_HEADER_LEN: usize = PREFIX_LEN + 4;

/// Report audience.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReportAudience {
    /// Internal report, may contain the director name.
    Internal,
    /// Shareable report, redacted according to O7.
    Shareable,
}

impl ReportAudience {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Internal => "INTERNAL",
            Self::Shareable => "SHAREABLE",
        }
    }
}

/// One report file category.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReportEntryCategory {
    /// Static PDF.
    ReportPdf,
    /// Canonical report JSON.
    ReportJson,
    /// Markdown rendering.
    ReportMd,
}

impl ReportEntryCategory {
    /// Stable manifest label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ReportPdf => "REPORT_PDF",
            Self::ReportJson => "REPORT_JSON",
            Self::ReportMd => "REPORT_MD",
        }
    }

    const fn expected_name(self) -> &'static str {
        match self {
            Self::ReportPdf => "report.pdf",
            Self::ReportJson => "report.json",
            Self::ReportMd => "report.md",
        }
    }

    const fn expected_media_type(self) -> &'static str {
        match self {
            Self::ReportPdf => "application/pdf",
            Self::ReportJson => "application/json",
            Self::ReportMd => "text/markdown",
        }
    }
}

/// Report package metadata, stored in the signed manifest.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReportPackageMetadata {
    /// Mission identifier.
    pub audit_id: [u8; 16],
    /// Bound operational key `A` identifier.
    pub key_a_id: [u8; 16],
    /// Ruleset version.
    pub ruleset_version: u32,
    /// Ruleset digest.
    pub ruleset_digest: [u8; 32],
    /// Frozen report candidate digest.
    pub report_digest: [u8; 32],
    /// Frozen presentation digest for this audience.
    pub presentation_digest: [u8; 32],
    /// Redaction policy identifier (`INTERNAL` or an O7 policy).
    pub redaction_policy_id: String,
    /// Generation timestamp.
    pub generated_at_utc_s: u64,
}

/// One report entry supplied to the builder.
pub struct ReportPackageEntry<'a> {
    /// Relative file name.
    pub relative_path: &'a str,
    /// Media type.
    pub media_type: &'a str,
    /// Category.
    pub category: ReportEntryCategory,
    /// Exact bytes.
    pub bytes: &'a [u8],
}

/// Encryption material for the package.
pub enum ReportPackageEncryption<'a> {
    /// Internal package keyed by the mission `K_report`.
    MissionKey(&'a [u8; 32]),
    /// Shareable package keyed by the export secret.
    ScryptSecret(&'a str),
}

/// Explicit size limits. The `TEST` profile is a named hypothesis; production resolves
/// the real values through the policy port (`O-REPORT-LIMITS`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReportPackageLimits {
    /// Maximum entry count.
    pub max_entries: usize,
    /// Maximum bytes per entry.
    pub max_entry_bytes: u64,
    /// Maximum total entry bytes.
    pub max_total_bytes: u64,
    /// Maximum manifest bytes.
    pub max_manifest_bytes: u64,
    /// Maximum signature bytes.
    pub max_signature_bytes: u64,
    /// Maximum whole package bytes.
    pub max_package_bytes: u64,
}

impl ReportPackageLimits {
    /// V1 PRODUCTION profile, chosen on 9 December 2026 (`O-REPORT-LIMITS`).
    ///
    /// These are the same ceilings that were exercised in TEST: 8 entries, 4 MiB per
    /// entry, 12 MiB total, 64 KiB manifest, 16 KiB signature, 24 MiB package.
    pub const V1: Self = Self {
        max_entries: 8,
        max_entry_bytes: 4 * 1024 * 1024,
        max_total_bytes: 12 * 1024 * 1024,
        max_manifest_bytes: 64 * 1024,
        max_signature_bytes: 16 * 1024,
        max_package_bytes: 24 * 1024 * 1024,
    };

    /// TEST alias for the V1 profile; kept for existing test call sites.
    pub const TEST: Self = Self::V1;
}

/// Report package failure, all secret-free.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportPackageError {
    /// Framing, length, or trailing bytes are invalid.
    InvalidPackage,
    /// Unsupported framing schema.
    UnsupportedSchema,
    /// Audience does not match the encryption profile.
    AudienceMismatch,
    /// Manifest mission binding differs from the expected one.
    BindingMismatch,
    /// Encryption profile is unknown or mismatched.
    ProfileMismatch,
    /// An explicit limit was exceeded.
    LimitsExceeded,
    /// Entry name, category, media type, size, or hash is invalid.
    InvalidEntry,
    /// Manifest schema or contents are invalid.
    InvalidManifest,
    /// Manifest signature is invalid.
    SignatureInvalid,
    /// Encryption or decryption failed.
    CryptoFailure,
    /// Wrong key/passphrase or corrupted ciphertext.
    WrongKeyOrCorrupt,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportPackageEntryMeta {
    relative_path: String,
    media_type: String,
    category: ReportEntryCategory,
    size_bytes: u64,
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    sha256: [u8; 32],
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportPackageManifest {
    schema: String,
    audience: ReportAudience,
    #[serde(
        serialize_with = "serialize_hex16",
        deserialize_with = "deserialize_hex16"
    )]
    audit_id: [u8; 16],
    #[serde(
        serialize_with = "serialize_hex16",
        deserialize_with = "deserialize_hex16"
    )]
    key_a_id: [u8; 16],
    ruleset_version: u32,
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    ruleset_digest: [u8; 32],
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    report_digest: [u8; 32],
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    presentation_digest: [u8; 32],
    redaction_policy_id: String,
    generated_at_utc_s: u64,
    entries: Vec<ReportPackageEntryMeta>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportPackageSignature {
    statement_json: String,
    signature_hex: String,
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    fingerprint: [u8; 32],
    identity: Option<SigningIdentity>,
}

impl ReportPackageSignature {
    fn from_artifact(artifact: &SignedArtifact) -> Self {
        Self {
            statement_json: artifact.statement_json.clone(),
            signature_hex: artifact.signature_hex.clone(),
            fingerprint: artifact.fingerprint,
            identity: artifact.identity.clone(),
        }
    }

    fn to_artifact(&self) -> SignedArtifact {
        SignedArtifact {
            statement_json: self.statement_json.clone(),
            signature_hex: self.signature_hex.clone(),
            fingerprint: self.fingerprint,
            identity: self.identity.clone(),
        }
    }
}

/// One decrypted report entry. Bytes are zeroized on drop.
pub struct OpenedReportEntry {
    /// Relative file name.
    pub relative_path: String,
    /// Media type.
    pub media_type: String,
    /// Category.
    pub category: ReportEntryCategory,
    /// Exact bytes.
    pub bytes: Zeroizing<Vec<u8>>,
}

impl fmt::Debug for OpenedReportEntry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OpenedReportEntry")
            .field("relative_path", &self.relative_path)
            .field("media_type", &self.media_type)
            .field("category", &self.category)
            .field("bytes_len", &self.bytes.len())
            .finish()
    }
}

/// Decrypted report package.
pub struct OpenedReportPackage {
    /// Signed manifest.
    pub manifest: OpenedReportManifest,
    /// Entries in manifest order.
    pub entries: Vec<OpenedReportEntry>,
}

impl fmt::Debug for OpenedReportPackage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OpenedReportPackage")
            .field("manifest", &self.manifest)
            .field("entry_count", &self.entries.len())
            .finish()
    }
}

/// Public view of the verified manifest.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OpenedReportManifest {
    /// Audience.
    pub audience: ReportAudience,
    /// Mission identifier.
    pub audit_id: [u8; 16],
    /// Bound operational key `A` identifier.
    pub key_a_id: [u8; 16],
    /// Ruleset version.
    pub ruleset_version: u32,
    /// Ruleset digest.
    pub ruleset_digest: [u8; 32],
    /// Frozen report digest.
    pub report_digest: [u8; 32],
    /// Frozen presentation digest.
    pub presentation_digest: [u8; 32],
    /// Redaction policy.
    pub redaction_policy_id: String,
    /// Generation timestamp.
    pub generated_at_utc_s: u64,
    /// Entry metadata.
    pub entries: Vec<OpenedReportEntryMeta>,
}

/// Public view of one manifest entry.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OpenedReportEntryMeta {
    /// Relative file name.
    pub relative_path: String,
    /// Media type.
    pub media_type: String,
    /// Category.
    pub category: ReportEntryCategory,
    /// Size in bytes.
    pub size_bytes: u64,
    /// SHA-256 of the exact bytes.
    pub sha256: [u8; 32],
}

/// Builds and encrypts one report package.
///
/// # Errors
/// Returns [`ReportPackageError`] for invalid entries, limits, signature, or encryption.
pub fn build_report_package(
    audience: ReportAudience,
    metadata: &ReportPackageMetadata,
    entries: &[ReportPackageEntry<'_>],
    limits: ReportPackageLimits,
    authority: &dyn SigningAuthority,
    encryption: ReportPackageEncryption<'_>,
) -> Result<Vec<u8>, ReportPackageError> {
    let profile = match (audience, &encryption) {
        (ReportAudience::Internal, ReportPackageEncryption::MissionKey(_)) => 1u8,
        (ReportAudience::Shareable, ReportPackageEncryption::ScryptSecret(_)) => 2u8,
        _ => return Err(ReportPackageError::AudienceMismatch),
    };
    if metadata.ruleset_digest == [0u8; 32]
        || metadata.report_digest == [0u8; 32]
        || metadata.presentation_digest == [0u8; 32]
        || metadata.redaction_policy_id.is_empty()
    {
        return Err(ReportPackageError::InvalidManifest);
    }
    if matches!(audience, ReportAudience::Internal) && metadata.redaction_policy_id != "INTERNAL"
        || matches!(audience, ReportAudience::Shareable)
            && metadata.redaction_policy_id == "INTERNAL"
    {
        return Err(ReportPackageError::InvalidManifest);
    }
    let sorted = sorted_entries(entries, limits)?;
    let total = sorted.iter().try_fold(0u64, |acc, index| {
        let size = u64::try_from(entries[*index].bytes.len())
            .map_err(|_| ReportPackageError::LimitsExceeded)?;
        acc.checked_add(size)
            .ok_or(ReportPackageError::LimitsExceeded)
    })?;
    if total > limits.max_total_bytes {
        return Err(ReportPackageError::LimitsExceeded);
    }
    let manifest = build_manifest(audience, metadata, entries, &sorted);
    let manifest_json =
        serde_json::to_vec(&manifest).map_err(|_| ReportPackageError::InvalidManifest)?;
    if manifest_json.len() as u64 > limits.max_manifest_bytes {
        return Err(ReportPackageError::LimitsExceeded);
    }
    let artifact = sign_report_package_manifest(&manifest_json, authority)
        .map_err(|_| ReportPackageError::SignatureInvalid)?;
    let signature = ReportPackageSignature::from_artifact(&artifact);
    let signature_json =
        serde_json::to_vec(&signature).map_err(|_| ReportPackageError::InvalidManifest)?;
    if signature_json.len() as u64 > limits.max_signature_bytes {
        return Err(ReportPackageError::LimitsExceeded);
    }
    let payload = frame_payload(&manifest_json, &signature_json, entries, &sorted)?;
    if payload.len() as u64 > limits.max_package_bytes {
        return Err(ReportPackageError::LimitsExceeded);
    }
    let package = seal_payload(
        audience,
        profile,
        payload.as_slice(),
        &metadata.audit_id,
        &metadata.key_a_id,
        encryption,
    )?;
    if package.len() as u64 > limits.max_package_bytes {
        return Err(ReportPackageError::LimitsExceeded);
    }
    Ok(package)
}

/// Opens an internal package with `K_report`.
///
/// # Errors
/// Returns [`ReportPackageError`] for a wrong key, corrupted package, invalid audience,
/// invalid entries, or invalid signature.
pub fn open_report_package_with_mission_key(
    package: &[u8],
    key: &[u8; 32],
    audit_id: &[u8; 16],
    key_a_id: &[u8; 16],
    verifying_key: &VerifyingKey,
    limits: ReportPackageLimits,
) -> Result<OpenedReportPackage, ReportPackageError> {
    check_package_len(package, limits)?;
    let header = parse_header(package)?;
    if header.profile != 1 {
        return Err(ReportPackageError::ProfileMismatch);
    }
    if header.audience != ReportAudience::Internal {
        return Err(ReportPackageError::AudienceMismatch);
    }
    let nonce_start = PREFIX_LEN;
    let nonce_end = nonce_start + MISSION_NONCE_LEN;
    let nonce = &package[nonce_start..nonce_end];
    let mut aad = Vec::with_capacity(nonce_end - 7 + 32);
    aad.extend_from_slice(&package[7..nonce_end]);
    aad.extend_from_slice(audit_id);
    aad.extend_from_slice(key_a_id);
    let cipher =
        XChaCha20Poly1305::new_from_slice(key).map_err(|_| ReportPackageError::CryptoFailure)?;
    let plaintext = cipher
        .decrypt(
            XNonce::from_slice(nonce),
            Payload {
                msg: header.body,
                aad: &aad,
            },
        )
        .map_err(|_| ReportPackageError::WrongKeyOrCorrupt)?;
    let plaintext = Zeroizing::new(plaintext);
    let opened = parse_payload(&plaintext, ReportAudience::Internal, verifying_key, limits)?;
    if opened.manifest.audit_id != *audit_id || opened.manifest.key_a_id != *key_a_id {
        return Err(ReportPackageError::BindingMismatch);
    }
    Ok(opened)
}

/// Opens a shareable package with the export secret.
///
/// # Errors
/// Returns [`ReportPackageError`] for a wrong secret, corrupted package, invalid audience,
/// invalid entries, or invalid signature.
pub fn open_report_package_with_secret(
    package: &[u8],
    secret: &str,
    verifying_key: &VerifyingKey,
    limits: ReportPackageLimits,
) -> Result<OpenedReportPackage, ReportPackageError> {
    if secret.is_empty() {
        return Err(ReportPackageError::WrongKeyOrCorrupt);
    }
    check_package_len(package, limits)?;
    let header = parse_header(package)?;
    if header.profile != 2 {
        return Err(ReportPackageError::ProfileMismatch);
    }
    if header.audience != ReportAudience::Shareable {
        return Err(ReportPackageError::AudienceMismatch);
    }
    let mut identity = age::scrypt::Identity::new(SecretString::from(secret.to_owned()));
    identity.set_max_work_factor(SCRYPT_LOG_N);
    let plaintext =
        decrypt_age(header.body, &identity).map_err(|_| ReportPackageError::WrongKeyOrCorrupt)?;
    let plaintext = Zeroizing::new(plaintext);
    parse_payload(&plaintext, ReportAudience::Shareable, verifying_key, limits)
}

struct Header<'a> {
    profile: u8,
    audience: ReportAudience,
    body: &'a [u8],
}

fn parse_header(package: &[u8]) -> Result<Header<'_>, ReportPackageError> {
    if package.len() < PREFIX_LEN + 4 || &package[..7] != REPORT_PACKAGE_MAGIC {
        return Err(ReportPackageError::InvalidPackage);
    }
    let schema = u16::from_le_bytes([package[7], package[8]]);
    if schema != REPORT_PACKAGE_SCHEMA {
        return Err(ReportPackageError::UnsupportedSchema);
    }
    let audience = match package[9] {
        1 => ReportAudience::Internal,
        2 => ReportAudience::Shareable,
        _ => return Err(ReportPackageError::InvalidPackage),
    };
    let profile = package[10];
    let header_len = match profile {
        1 => MISSION_HEADER_LEN,
        2 => SCRYPT_HEADER_LEN,
        _ => return Err(ReportPackageError::ProfileMismatch),
    };
    if package.len() < header_len {
        return Err(ReportPackageError::InvalidPackage);
    }
    let body_len = u32::from_le_bytes([
        package[header_len - 4],
        package[header_len - 3],
        package[header_len - 2],
        package[header_len - 1],
    ]) as usize;
    let end = header_len
        .checked_add(body_len)
        .ok_or(ReportPackageError::InvalidPackage)?;
    if end != package.len() {
        return Err(ReportPackageError::InvalidPackage);
    }
    Ok(Header {
        profile,
        audience,
        body: &package[header_len..],
    })
}

fn check_package_len(
    package: &[u8],
    limits: ReportPackageLimits,
) -> Result<(), ReportPackageError> {
    if package.len() as u64 > limits.max_package_bytes {
        return Err(ReportPackageError::LimitsExceeded);
    }
    Ok(())
}

fn sorted_entries(
    entries: &[ReportPackageEntry<'_>],
    limits: ReportPackageLimits,
) -> Result<Vec<usize>, ReportPackageError> {
    if entries.len() != 3 || entries.len() > limits.max_entries {
        return Err(ReportPackageError::InvalidEntry);
    }
    let mut indices: Vec<usize> = (0..entries.len()).collect();
    indices.sort_by(|left, right| {
        entries[*left]
            .relative_path
            .cmp(entries[*right].relative_path)
    });
    for (position, index) in indices.iter().enumerate() {
        let entry = &entries[*index];
        let expected = match position {
            0 => ReportEntryCategory::ReportJson,
            1 => ReportEntryCategory::ReportMd,
            2 => ReportEntryCategory::ReportPdf,
            _ => return Err(ReportPackageError::InvalidEntry),
        };
        if entry.category != expected
            || entry.relative_path != expected.expected_name()
            || entry.media_type != expected.expected_media_type()
        {
            return Err(ReportPackageError::InvalidEntry);
        }
        if entry.bytes.len() as u64 > limits.max_entry_bytes {
            return Err(ReportPackageError::LimitsExceeded);
        }
    }
    Ok(indices)
}

fn validate_manifest_entries(
    entries: &[ReportPackageEntryMeta],
    limits: ReportPackageLimits,
) -> Result<(), ReportPackageError> {
    if entries.len() != 3 || entries.len() > limits.max_entries {
        return Err(ReportPackageError::InvalidEntry);
    }
    for (position, entry) in entries.iter().enumerate() {
        let expected = match position {
            0 => ReportEntryCategory::ReportJson,
            1 => ReportEntryCategory::ReportMd,
            2 => ReportEntryCategory::ReportPdf,
            _ => return Err(ReportPackageError::InvalidEntry),
        };
        if entry.category != expected
            || entry.relative_path != expected.expected_name()
            || entry.media_type != expected.expected_media_type()
        {
            return Err(ReportPackageError::InvalidEntry);
        }
        if entry.size_bytes > limits.max_entry_bytes {
            return Err(ReportPackageError::LimitsExceeded);
        }
    }
    Ok(())
}

fn build_manifest(
    audience: ReportAudience,
    metadata: &ReportPackageMetadata,
    entries: &[ReportPackageEntry<'_>],
    sorted: &[usize],
) -> ReportPackageManifest {
    ReportPackageManifest {
        schema: REPORT_PACKAGE_MANIFEST_SCHEMA.to_owned(),
        audience,
        audit_id: metadata.audit_id,
        key_a_id: metadata.key_a_id,
        ruleset_version: metadata.ruleset_version,
        ruleset_digest: metadata.ruleset_digest,
        report_digest: metadata.report_digest,
        presentation_digest: metadata.presentation_digest,
        redaction_policy_id: metadata.redaction_policy_id.clone(),
        generated_at_utc_s: metadata.generated_at_utc_s,
        entries: sorted
            .iter()
            .map(|index| {
                let entry = &entries[*index];
                ReportPackageEntryMeta {
                    relative_path: entry.relative_path.to_owned(),
                    media_type: entry.media_type.to_owned(),
                    category: entry.category,
                    size_bytes: entry.bytes.len() as u64,
                    sha256: aak_ports::sha256_digest(entry.bytes),
                }
            })
            .collect(),
    }
}

fn frame_payload(
    manifest_json: &[u8],
    signature_json: &[u8],
    entries: &[ReportPackageEntry<'_>],
    sorted: &[usize],
) -> Result<Zeroizing<Vec<u8>>, ReportPackageError> {
    let mut payload = Zeroizing::new(Vec::new());
    write_u32(&mut payload, manifest_json.len())?;
    payload.extend_from_slice(manifest_json);
    write_u32(&mut payload, signature_json.len())?;
    payload.extend_from_slice(signature_json);
    let count = u16::try_from(sorted.len()).map_err(|_| ReportPackageError::LimitsExceeded)?;
    payload.extend_from_slice(&count.to_le_bytes());
    for index in sorted {
        let entry = &entries[*index];
        write_u32(&mut payload, entry.relative_path.len())?;
        payload.extend_from_slice(entry.relative_path.as_bytes());
        write_u32(&mut payload, entry.bytes.len())?;
        payload.extend_from_slice(entry.bytes);
    }
    Ok(payload)
}

fn seal_payload(
    audience: ReportAudience,
    profile: u8,
    payload: &[u8],
    audit_id: &[u8; 16],
    key_a_id: &[u8; 16],
    encryption: ReportPackageEncryption<'_>,
) -> Result<Vec<u8>, ReportPackageError> {
    let mut header = Vec::with_capacity(MISSION_HEADER_LEN);
    header.extend_from_slice(REPORT_PACKAGE_MAGIC);
    header.extend_from_slice(&REPORT_PACKAGE_SCHEMA.to_le_bytes());
    header.push(match audience {
        ReportAudience::Internal => 1,
        ReportAudience::Shareable => 2,
    });
    header.push(profile);
    let body = match (profile, encryption) {
        (1, ReportPackageEncryption::MissionKey(key)) => {
            let mut nonce = [0u8; MISSION_NONCE_LEN];
            getrandom::fill(&mut nonce).map_err(|_| ReportPackageError::CryptoFailure)?;
            header.extend_from_slice(&nonce);
            let mut aad = Vec::with_capacity(PREFIX_LEN + MISSION_NONCE_LEN + 32);
            aad.extend_from_slice(&header[7..]);
            aad.extend_from_slice(audit_id);
            aad.extend_from_slice(key_a_id);
            let cipher = XChaCha20Poly1305::new_from_slice(key)
                .map_err(|_| ReportPackageError::CryptoFailure)?;
            let ciphertext = cipher
                .encrypt(
                    XNonce::from_slice(&nonce),
                    Payload {
                        msg: payload,
                        aad: &aad,
                    },
                )
                .map_err(|_| ReportPackageError::CryptoFailure)?;
            ciphertext
        }
        (2, ReportPackageEncryption::ScryptSecret(secret)) => {
            if secret.is_empty() {
                return Err(ReportPackageError::WrongKeyOrCorrupt);
            }
            let mut recipient = age::scrypt::Recipient::new(SecretString::from(secret.to_owned()));
            recipient.set_work_factor(SCRYPT_LOG_N);
            encrypt_age(payload, &recipient).map_err(|_| ReportPackageError::CryptoFailure)?
        }
        _ => return Err(ReportPackageError::ProfileMismatch),
    };
    let body_len = u32::try_from(body.len()).map_err(|_| ReportPackageError::LimitsExceeded)?;
    header.extend_from_slice(&body_len.to_le_bytes());
    header.extend_from_slice(&body);
    Ok(header)
}

fn parse_payload(
    payload: &[u8],
    audience: ReportAudience,
    verifying_key: &VerifyingKey,
    limits: ReportPackageLimits,
) -> Result<OpenedReportPackage, ReportPackageError> {
    let mut cursor = 0usize;
    let manifest_len = read_u32(payload, &mut cursor)?;
    let manifest_json = take(payload, &mut cursor, manifest_len as usize)?;
    if manifest_len as u64 > limits.max_manifest_bytes {
        return Err(ReportPackageError::LimitsExceeded);
    }
    let manifest: ReportPackageManifest =
        serde_json::from_slice(manifest_json).map_err(|_| ReportPackageError::InvalidManifest)?;
    if manifest.schema != REPORT_PACKAGE_MANIFEST_SCHEMA || manifest.audience != audience {
        return Err(ReportPackageError::InvalidManifest);
    }
    let signature_len = read_u32(payload, &mut cursor)?;
    let signature_json = take(payload, &mut cursor, signature_len as usize)?;
    if signature_len as u64 > limits.max_signature_bytes {
        return Err(ReportPackageError::LimitsExceeded);
    }
    let signature: ReportPackageSignature =
        serde_json::from_slice(signature_json).map_err(|_| ReportPackageError::InvalidManifest)?;
    verify_report_package_manifest(manifest_json, &signature.to_artifact(), verifying_key)
        .map_err(|_| ReportPackageError::SignatureInvalid)?;
    validate_manifest_entries(&manifest.entries, limits)?;
    let count = read_u16(payload, &mut cursor)? as usize;
    if count != manifest.entries.len() || count > limits.max_entries {
        return Err(ReportPackageError::InvalidEntry);
    }
    let mut total = 0u64;
    let mut entries = Vec::with_capacity(count);
    for meta in &manifest.entries {
        let name_len = read_u32(payload, &mut cursor)?;
        let name = take(payload, &mut cursor, name_len as usize)?;
        if name != meta.relative_path.as_bytes() {
            return Err(ReportPackageError::InvalidEntry);
        }
        let size = read_u32(payload, &mut cursor)?;
        if u64::from(size) != meta.size_bytes || u64::from(size) > limits.max_entry_bytes {
            return Err(ReportPackageError::InvalidEntry);
        }
        let bytes = take(payload, &mut cursor, size as usize)?;
        if aak_ports::sha256_digest(bytes) != meta.sha256 {
            return Err(ReportPackageError::InvalidEntry);
        }
        total = total
            .checked_add(u64::from(size))
            .ok_or(ReportPackageError::LimitsExceeded)?;
        if total > limits.max_total_bytes {
            return Err(ReportPackageError::LimitsExceeded);
        }
        entries.push(OpenedReportEntry {
            relative_path: meta.relative_path.clone(),
            media_type: meta.media_type.clone(),
            category: meta.category,
            bytes: Zeroizing::new(bytes.to_vec()),
        });
    }
    if cursor != payload.len() {
        return Err(ReportPackageError::InvalidPackage);
    }
    Ok(OpenedReportPackage {
        manifest: OpenedReportManifest {
            audience: manifest.audience,
            audit_id: manifest.audit_id,
            key_a_id: manifest.key_a_id,
            ruleset_version: manifest.ruleset_version,
            ruleset_digest: manifest.ruleset_digest,
            report_digest: manifest.report_digest,
            presentation_digest: manifest.presentation_digest,
            redaction_policy_id: manifest.redaction_policy_id,
            generated_at_utc_s: manifest.generated_at_utc_s,
            entries: manifest
                .entries
                .into_iter()
                .map(|entry| OpenedReportEntryMeta {
                    relative_path: entry.relative_path,
                    media_type: entry.media_type,
                    category: entry.category,
                    size_bytes: entry.size_bytes,
                    sha256: entry.sha256,
                })
                .collect(),
        },
        entries,
    })
}

fn write_u32(out: &mut Vec<u8>, value: usize) -> Result<(), ReportPackageError> {
    let value = u32::try_from(value).map_err(|_| ReportPackageError::LimitsExceeded)?;
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn read_u32(input: &[u8], cursor: &mut usize) -> Result<u32, ReportPackageError> {
    let bytes = take(input, cursor, 4)?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_u16(input: &[u8], cursor: &mut usize) -> Result<u16, ReportPackageError> {
    let bytes = take(input, cursor, 2)?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn take<'a>(
    input: &'a [u8],
    cursor: &mut usize,
    len: usize,
) -> Result<&'a [u8], ReportPackageError> {
    let end = cursor
        .checked_add(len)
        .ok_or(ReportPackageError::InvalidPackage)?;
    if end > input.len() {
        return Err(ReportPackageError::InvalidPackage);
    }
    let slice = &input[*cursor..end];
    *cursor = end;
    Ok(slice)
}

fn serialize_hex16<S>(value: &[u8; 16], serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(&aak_ports::hex_encode(value))
}

fn deserialize_hex16<'de, D>(deserializer: D) -> Result<[u8; 16], D::Error>
where
    D: serde::Deserializer<'de>,
{
    let text = String::deserialize(deserializer)?;
    let bytes =
        aak_ports::hex_decode(&text).map_err(|_| serde::de::Error::custom("invalid hex"))?;
    bytes
        .try_into()
        .map_err(|_| serde::de::Error::custom("expected 16 bytes"))
}

fn serialize_hex32<S>(value: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(&aak_ports::hex_encode(value))
}

fn deserialize_hex32<'de, D>(deserializer: D) -> Result<[u8; 32], D::Error>
where
    D: serde::Deserializer<'de>,
{
    let text = String::deserialize(deserializer)?;
    let bytes =
        aak_ports::hex_decode(&text).map_err(|_| serde::de::Error::custom("invalid hex"))?;
    bytes
        .try_into()
        .map_err(|_| serde::de::Error::custom("expected 32 bytes"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trust::SoftwareTestSigningAuthority;

    const AUDIT_ID: [u8; 16] = [0x11; 16];
    const KEY_A_ID: [u8; 16] = [0xA1; 16];
    const KEY: [u8; 32] = [0x42; 32];
    const SECRET: &str = "test-report-secret-000000000000000000000";

    fn metadata() -> ReportPackageMetadata {
        ReportPackageMetadata {
            audit_id: AUDIT_ID,
            key_a_id: KEY_A_ID,
            ruleset_version: 1,
            ruleset_digest: [0x22; 32],
            report_digest: [0x33; 32],
            presentation_digest: [0x44; 32],
            redaction_policy_id: "O7-minimal".to_owned(),
            generated_at_utc_s: 1_700_000_000,
        }
    }

    fn metadata_for(audience: ReportAudience) -> ReportPackageMetadata {
        let mut metadata = metadata();
        metadata.redaction_policy_id = match audience {
            ReportAudience::Internal => "INTERNAL".to_owned(),
            ReportAudience::Shareable => "O7-minimal".to_owned(),
        };
        metadata
    }

    fn authority() -> SoftwareTestSigningAuthority {
        SoftwareTestSigningAuthority::new(&[0x55; 32], 1_700_000_000, 1)
    }

    fn entries<'a>(pdf: &'a [u8], json: &'a [u8], md: &'a [u8]) -> Vec<ReportPackageEntry<'a>> {
        vec![
            ReportPackageEntry {
                relative_path: "report.pdf",
                media_type: "application/pdf",
                category: ReportEntryCategory::ReportPdf,
                bytes: pdf,
            },
            ReportPackageEntry {
                relative_path: "report.json",
                media_type: "application/json",
                category: ReportEntryCategory::ReportJson,
                bytes: json,
            },
            ReportPackageEntry {
                relative_path: "report.md",
                media_type: "text/markdown",
                category: ReportEntryCategory::ReportMd,
                bytes: md,
            },
        ]
    }

    #[test]
    fn internal_package_round_trips_with_mission_key() {
        let pdf = b"%PDF-1.7 internal";
        let json = b"{\"audience\":\"INTERNAL\"}";
        let md = b"# Rapport interne";
        let package = build_report_package(
            ReportAudience::Internal,
            &metadata_for(ReportAudience::Internal),
            &entries(pdf, json, md),
            ReportPackageLimits::TEST,
            &authority(),
            ReportPackageEncryption::MissionKey(&KEY),
        )
        .expect("build");
        let opened = open_report_package_with_mission_key(
            &package,
            &KEY,
            &AUDIT_ID,
            &KEY_A_ID,
            &authority().verifying_key(),
            ReportPackageLimits::TEST,
        )
        .expect("open");
        assert_eq!(opened.manifest.audience, ReportAudience::Internal);
        assert_eq!(opened.manifest.report_digest, [0x33; 32]);
        assert_eq!(opened.entries.len(), 3);
        assert_eq!(opened.entries[0].bytes.as_slice(), json);
        assert_eq!(opened.entries[1].bytes.as_slice(), md);
        assert_eq!(opened.entries[2].bytes.as_slice(), pdf);
    }

    #[test]
    fn shareable_package_round_trips_with_secret() {
        let package = build_report_package(
            ReportAudience::Shareable,
            &metadata_for(ReportAudience::Shareable),
            &entries(b"%PDF shareable", b"{}", b"# shareable"),
            ReportPackageLimits::TEST,
            &authority(),
            ReportPackageEncryption::ScryptSecret(SECRET),
        )
        .expect("build");
        let opened = open_report_package_with_secret(
            &package,
            SECRET,
            &authority().verifying_key(),
            ReportPackageLimits::TEST,
        )
        .expect("open");
        assert_eq!(opened.manifest.audience, ReportAudience::Shareable);
        assert_eq!(opened.entries.len(), 3);
    }

    #[test]
    fn wrong_key_secret_and_audience_are_refused() {
        let package = build_report_package(
            ReportAudience::Internal,
            &metadata_for(ReportAudience::Internal),
            &entries(b"pdf", b"json", b"md"),
            ReportPackageLimits::TEST,
            &authority(),
            ReportPackageEncryption::MissionKey(&KEY),
        )
        .expect("build");
        assert_eq!(
            open_report_package_with_mission_key(
                &package,
                &[0x43; 32],
                &AUDIT_ID,
                &KEY_A_ID,
                &authority().verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("wrong key"),
            ReportPackageError::WrongKeyOrCorrupt
        );
        assert_eq!(
            open_report_package_with_mission_key(
                &package,
                &KEY,
                &AUDIT_ID,
                &[0xA2; 16],
                &authority().verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("wrong key A"),
            ReportPackageError::WrongKeyOrCorrupt
        );
        assert_eq!(
            open_report_package_with_mission_key(
                &package,
                &KEY,
                &[0x12; 16],
                &KEY_A_ID,
                &authority().verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("wrong audit"),
            ReportPackageError::WrongKeyOrCorrupt
        );
        assert_eq!(
            open_report_package_with_secret(
                &package,
                SECRET,
                &authority().verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("wrong profile"),
            ReportPackageError::ProfileMismatch
        );
        assert_eq!(
            build_report_package(
                ReportAudience::Shareable,
                &metadata_for(ReportAudience::Shareable),
                &entries(b"pdf", b"json", b"md"),
                ReportPackageLimits::TEST,
                &authority(),
                ReportPackageEncryption::MissionKey(&KEY),
            )
            .expect_err("audience mismatch"),
            ReportPackageError::AudienceMismatch
        );
    }

    #[test]
    fn wrong_signature_and_tampering_are_refused() {
        let package = build_report_package(
            ReportAudience::Internal,
            &metadata_for(ReportAudience::Internal),
            &entries(b"pdf", b"json", b"md"),
            ReportPackageLimits::TEST,
            &authority(),
            ReportPackageEncryption::MissionKey(&KEY),
        )
        .expect("build");
        let other = SoftwareTestSigningAuthority::new(&[0x99; 32], 1_700_000_000, 1);
        assert_eq!(
            open_report_package_with_mission_key(
                &package,
                &KEY,
                &AUDIT_ID,
                &KEY_A_ID,
                &other.verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("wrong signer"),
            ReportPackageError::SignatureInvalid
        );
        let mut tampered = package.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert_eq!(
            open_report_package_with_mission_key(
                &tampered,
                &KEY,
                &AUDIT_ID,
                &KEY_A_ID,
                &authority().verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("tampered"),
            ReportPackageError::WrongKeyOrCorrupt
        );
    }

    #[test]
    fn header_audience_tampering_is_refused() {
        let package = build_report_package(
            ReportAudience::Shareable,
            &metadata_for(ReportAudience::Shareable),
            &entries(b"pdf", b"json", b"md"),
            ReportPackageLimits::TEST,
            &authority(),
            ReportPackageEncryption::ScryptSecret(SECRET),
        )
        .expect("build");
        let mut tampered = package;
        tampered[9] = 1;
        assert_eq!(
            open_report_package_with_secret(
                &tampered,
                SECRET,
                &authority().verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("audience tamper"),
            ReportPackageError::AudienceMismatch
        );
    }

    #[test]
    fn entry_hash_mismatch_is_refused() {
        let original = entries(b"pdf", b"json", b"md");
        let sorted = sorted_entries(&original, ReportPackageLimits::TEST).expect("sorted");
        let manifest = build_manifest(
            ReportAudience::Internal,
            &metadata_for(ReportAudience::Internal),
            &original,
            &sorted,
        );
        let manifest_json = serde_json::to_vec(&manifest).expect("manifest");
        let artifact = sign_report_package_manifest(&manifest_json, &authority()).expect("sign");
        let signature_json = serde_json::to_vec(&ReportPackageSignature::from_artifact(&artifact))
            .expect("signature");
        let changed = entries(b"tampered pdf", b"json", b"md");
        let payload =
            frame_payload(&manifest_json, &signature_json, &changed, &sorted).expect("payload");
        let package = seal_payload(
            ReportAudience::Internal,
            1,
            payload.as_slice(),
            &AUDIT_ID,
            &metadata().key_a_id,
            ReportPackageEncryption::MissionKey(&KEY),
        )
        .expect("seal");
        assert_eq!(
            open_report_package_with_mission_key(
                &package,
                &KEY,
                &AUDIT_ID,
                &KEY_A_ID,
                &authority().verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("hash mismatch"),
            ReportPackageError::InvalidEntry
        );
    }

    #[test]
    fn malformed_headers_and_package_limits_are_refused() {
        let package = build_report_package(
            ReportAudience::Internal,
            &metadata_for(ReportAudience::Internal),
            &entries(b"pdf", b"json", b"md"),
            ReportPackageLimits::TEST,
            &authority(),
            ReportPackageEncryption::MissionKey(&KEY),
        )
        .expect("build");
        let mut schema = package.clone();
        schema[7] = 2;
        assert_eq!(
            open_report_package_with_mission_key(
                &schema,
                &KEY,
                &AUDIT_ID,
                &KEY_A_ID,
                &authority().verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("schema"),
            ReportPackageError::UnsupportedSchema
        );
        assert_eq!(
            open_report_package_with_mission_key(
                &package[..10],
                &KEY,
                &AUDIT_ID,
                &KEY_A_ID,
                &authority().verifying_key(),
                ReportPackageLimits::TEST,
            )
            .expect_err("truncated"),
            ReportPackageError::InvalidPackage
        );
        let tight = ReportPackageLimits {
            max_package_bytes: (package.len() as u64) - 1,
            ..ReportPackageLimits::TEST
        };
        assert_eq!(
            open_report_package_with_mission_key(
                &package,
                &KEY,
                &AUDIT_ID,
                &KEY_A_ID,
                &authority().verifying_key(),
                tight,
            )
            .expect_err("package limit"),
            ReportPackageError::LimitsExceeded
        );
    }

    #[test]
    fn invalid_entries_and_limits_are_refused() {
        let mut bad = entries(b"pdf", b"json", b"md");
        bad[0].relative_path = "../report.pdf";
        assert_eq!(
            build_report_package(
                ReportAudience::Internal,
                &metadata_for(ReportAudience::Internal),
                &bad,
                ReportPackageLimits::TEST,
                &authority(),
                ReportPackageEncryption::MissionKey(&KEY),
            )
            .expect_err("traversal"),
            ReportPackageError::InvalidEntry
        );

        let tight = ReportPackageLimits {
            max_entry_bytes: 2,
            ..ReportPackageLimits::TEST
        };
        assert_eq!(
            build_report_package(
                ReportAudience::Internal,
                &metadata_for(ReportAudience::Internal),
                &entries(b"pdf", b"json", b"md"),
                tight,
                &authority(),
                ReportPackageEncryption::MissionKey(&KEY),
            )
            .expect_err("too large"),
            ReportPackageError::LimitsExceeded
        );
    }
}
