//! U11 publication layout: two encrypted report packages, descriptors, publication signature,
//! trust anchor, and semantic readback.
//!
//! The new flow never writes a clear `report.pdf`, `report.json`, or `report.md` sidecar. The
//! internal and shareable packages are built by [`crate::report_pkg`], bound by a canonical
//! publication statement, and re-opened before `readback.json` is produced.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use aak_ports::sha256_digest;
use ed25519_dalek::VerifyingKey;
use serde::{Deserialize, Serialize};

use crate::report_pkg::{
    build_report_package, open_report_package_with_mission_key, open_report_package_with_secret,
    OpenedReportEntryMeta, OpenedReportPackage, ReportAudience, ReportEntryCategory,
    ReportPackageEncryption, ReportPackageEntry, ReportPackageError, ReportPackageLimits,
    ReportPackageMetadata,
};
use crate::trust::{SigningAuthority, SigningIdentity, TrustAnchor};
use crate::{
    sign_publication_statement, sign_readback_statement, verify_publication_statement,
    verify_readback_statement, SignedArtifact,
};

/// Internal report package file name.
pub const REPORT_INTERNAL_PACKAGE_FILE: &str = "report.internal.aakp";
/// Shareable report package file name.
pub const REPORT_SHAREABLE_PACKAGE_FILE: &str = "report.shareable.aakp";
/// Internal descriptor file name.
pub const REPORT_INTERNAL_DESCRIPTOR_FILE: &str = "descriptor.internal.json";
/// Shareable descriptor file name.
pub const REPORT_SHAREABLE_DESCRIPTOR_FILE: &str = "descriptor.shareable.json";
/// Publication signature file name.
pub const REPORT_PUBLICATION_SIGNATURE_FILE: &str = "publication.sig.json";
/// Trust anchor file name.
pub const REPORT_TRUST_ANCHOR_FILE: &str = "trust-anchor.json";
/// Semantic readback file name.
pub const REPORT_READBACK_FILE: &str = "readback.json";
/// Semantic readback signature file name.
pub const REPORT_READBACK_SIGNATURE_FILE: &str = "readback.sig.json";

/// Descriptor schema.
pub const REPORT_PACKAGE_DESCRIPTOR_SCHEMA: &str = "AAK-REPORT-PACKAGE-DESCRIPTOR-V1";
/// Publication statement schema.
pub const REPORT_PUBLICATION_STATEMENT_SCHEMA: &str = "AAK-REPORT-PUBLICATION-V1";
/// Publication signature file schema.
pub const REPORT_PUBLICATION_SIGNATURE_SCHEMA: &str = "AAK-REPORT-PUBLICATION-SIGNATURE-V1";
/// Readback schema.
pub const REPORT_READBACK_SCHEMA: &str = "AAK-REPORT-READBACK-V1";
/// Internal redaction policy identifier.
pub const REDACTION_INTERNAL: &str = "INTERNAL";
/// O7 minimal redaction policy identifier.
pub const REDACTION_O7_MINIMAL: &str = "O7-minimal";
/// Readback audience when both packages were verified.
pub const READBACK_AUDIENCE_BOTH: &str = "BOTH";

const CLEAR_SIDECARS: [&str; 7] = [
    "report.pdf",
    "report.json",
    "report.md",
    "ciphertext.bin",
    "manifest.sig.json",
    "descriptor.json",
    "content-proof.json",
];

/// The exact clear bytes of one report audience.
pub struct ReportAudienceArtifacts<'a> {
    /// Canonical report JSON.
    pub json: &'a [u8],
    /// Markdown rendering.
    pub markdown: &'a [u8],
    /// Static PDF rendering.
    pub pdf: &'a [u8],
}

impl<'a> ReportAudienceArtifacts<'a> {
    /// Returns the three package entries for this audience.
    #[must_use]
    pub fn entries(&self) -> [ReportPackageEntry<'a>; 3] {
        [
            ReportPackageEntry {
                relative_path: "report.pdf",
                media_type: "application/pdf",
                category: ReportEntryCategory::ReportPdf,
                bytes: self.pdf,
            },
            ReportPackageEntry {
                relative_path: "report.json",
                media_type: "application/json",
                category: ReportEntryCategory::ReportJson,
                bytes: self.json,
            },
            ReportPackageEntry {
                relative_path: "report.md",
                media_type: "text/markdown",
                category: ReportEntryCategory::ReportMd,
                bytes: self.markdown,
            },
        ]
    }
}

/// Fixed redaction policy for an audience.
#[must_use]
pub const fn redaction_policy_id(audience: ReportAudience) -> &'static str {
    match audience {
        ReportAudience::Internal => REDACTION_INTERNAL,
        ReportAudience::Shareable => REDACTION_O7_MINIMAL,
    }
}

/// Digest binding the three clear artifacts of one audience.
#[must_use]
pub fn report_presentation_digest(artifacts: &ReportAudienceArtifacts<'_>) -> [u8; 32] {
    let mut bytes = Vec::with_capacity(128);
    bytes.extend_from_slice(b"AAK-REPORT-AUDIENCE-V1");
    bytes.extend_from_slice(&sha256_digest(artifacts.json));
    bytes.extend_from_slice(&sha256_digest(artifacts.markdown));
    bytes.extend_from_slice(&sha256_digest(artifacts.pdf));
    sha256_digest(&bytes)
}

/// Digest binding both exact previews (all six clear artifacts).
#[must_use]
pub fn publication_preview_digest(
    internal: &ReportAudienceArtifacts<'_>,
    shareable: &ReportAudienceArtifacts<'_>,
) -> [u8; 32] {
    let mut bytes = Vec::with_capacity(256);
    bytes.extend_from_slice(b"AAK-REPORT-PREVIEW-V1");
    for artifacts in [internal, shareable] {
        bytes.extend_from_slice(&sha256_digest(artifacts.pdf));
        bytes.extend_from_slice(&sha256_digest(artifacts.json));
        bytes.extend_from_slice(&sha256_digest(artifacts.markdown));
    }
    sha256_digest(&bytes)
}

fn push_len_prefixed(bytes: &mut Vec<u8>, value: &[u8]) {
    bytes.extend_from_slice(&u32::try_from(value.len()).unwrap_or(u32::MAX).to_le_bytes());
    bytes.extend_from_slice(value);
}

fn push_entries(bytes: &mut Vec<u8>, entries: &[ReportPackageEntry<'_>]) {
    let mut indices: Vec<usize> = (0..entries.len()).collect();
    indices.sort_by(|left, right| {
        entries[*left]
            .relative_path
            .cmp(entries[*right].relative_path)
    });
    bytes.extend_from_slice(
        &u32::try_from(entries.len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for index in indices {
        let entry = &entries[index];
        push_len_prefixed(bytes, entry.relative_path.as_bytes());
        push_len_prefixed(bytes, entry.media_type.as_bytes());
        bytes.push(entry.category as u8);
        bytes.extend_from_slice(
            &u64::try_from(entry.bytes.len())
                .unwrap_or(u64::MAX)
                .to_le_bytes(),
        );
        bytes.extend_from_slice(&sha256_digest(entry.bytes));
    }
}

/// Deterministic digest over both clear artifact sets and the publication metadata.
#[must_use]
pub fn publication_plan_digest(
    report_digest: [u8; 32],
    ruleset_version: u32,
    ruleset_digest: [u8; 32],
    internal_entries: &[ReportPackageEntry<'_>],
    shareable_entries: &[ReportPackageEntry<'_>],
) -> [u8; 32] {
    let mut bytes = Vec::with_capacity(512);
    bytes.extend_from_slice(b"AAK-REPORT-PLAN-V1");
    bytes.extend_from_slice(&report_digest);
    bytes.extend_from_slice(&ruleset_version.to_le_bytes());
    bytes.extend_from_slice(&ruleset_digest);
    for (audience, entries) in [
        (ReportAudience::Internal, internal_entries),
        (ReportAudience::Shareable, shareable_entries),
    ] {
        bytes.push(audience as u8);
        push_len_prefixed(&mut bytes, redaction_policy_id(audience).as_bytes());
        push_entries(&mut bytes, entries);
    }
    sha256_digest(&bytes)
}

/// One descriptor written next to a report package.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportPackageDescriptor {
    /// Descriptor schema.
    pub schema: String,
    /// Audience.
    pub audience: ReportAudience,
    /// Encryption profile.
    pub profile: String,
    /// Exact target OS build supplied by the mission configuration.
    pub os_build: String,
    /// Package file name.
    pub package_file: String,
    /// Exact package SHA-256.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub package_sha256: [u8; 32],
    /// Exact package size.
    pub package_size_bytes: u64,
    /// Approved plan digest.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub plan_digest: [u8; 32],
    /// Approved preview digest.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub preview_digest: [u8; 32],
    /// Frozen report digest.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub report_digest: [u8; 32],
    /// Frozen presentation digest for this audience.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub presentation_digest: [u8; 32],
    /// Redaction policy identifier.
    pub redaction_policy_id: String,
}

impl ReportPackageDescriptor {
    /// Builds a descriptor from the exact package bytes.
    #[must_use]
    pub fn new(
        audience: ReportAudience,
        package: &[u8],
        plan_digest: [u8; 32],
        preview_digest: [u8; 32],
        report_digest: [u8; 32],
        presentation_digest: [u8; 32],
        os_build: &str,
    ) -> Self {
        let (profile, package_file) = match audience {
            ReportAudience::Internal => (
                crate::report_pkg::REPORT_PACKAGE_MISSION_PROFILE,
                REPORT_INTERNAL_PACKAGE_FILE,
            ),
            ReportAudience::Shareable => (
                crate::report_pkg::REPORT_PACKAGE_SCRYPT_PROFILE,
                REPORT_SHAREABLE_PACKAGE_FILE,
            ),
        };
        Self {
            schema: REPORT_PACKAGE_DESCRIPTOR_SCHEMA.to_owned(),
            audience,
            profile: profile.to_owned(),
            os_build: os_build.to_owned(),
            package_file: package_file.to_owned(),
            package_sha256: sha256_digest(package),
            package_size_bytes: u64::try_from(package.len()).unwrap_or(u64::MAX),
            plan_digest,
            preview_digest,
            report_digest,
            presentation_digest,
            redaction_policy_id: redaction_policy_id(audience).to_owned(),
        }
    }

    /// Validates the descriptor shape and audience/profile binding.
    ///
    /// # Errors
    /// Returns [`ReportPublicationError::InvalidDescriptor`] on any mismatch.
    pub fn validate(&self, audience: ReportAudience) -> Result<(), ReportPublicationError> {
        let expected_profile = match audience {
            ReportAudience::Internal => crate::report_pkg::REPORT_PACKAGE_MISSION_PROFILE,
            ReportAudience::Shareable => crate::report_pkg::REPORT_PACKAGE_SCRYPT_PROFILE,
        };
        let expected_file = match audience {
            ReportAudience::Internal => REPORT_INTERNAL_PACKAGE_FILE,
            ReportAudience::Shareable => REPORT_SHAREABLE_PACKAGE_FILE,
        };
        if self.schema != REPORT_PACKAGE_DESCRIPTOR_SCHEMA
            || self.audience != audience
            || self.profile != expected_profile
            || self.os_build.trim().is_empty()
            || self.package_file != expected_file
            || self.redaction_policy_id != redaction_policy_id(audience)
        {
            return Err(ReportPublicationError::InvalidDescriptor);
        }
        Ok(())
    }
}

/// Canonical publication statement signed over both packages and the prepared digests.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicationStatement {
    /// Statement schema.
    pub schema: String,
    /// Mission identifier.
    #[serde(
        serialize_with = "serialize_hex16",
        deserialize_with = "deserialize_hex16"
    )]
    pub audit_id: [u8; 16],
    /// Bound operational key `A` identifier.
    #[serde(
        serialize_with = "serialize_hex16",
        deserialize_with = "deserialize_hex16"
    )]
    pub key_a_id: [u8; 16],
    /// Approved plan digest.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub plan_digest: [u8; 32],
    /// Approved preview digest.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub preview_digest: [u8; 32],
    /// Frozen report digest.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub report_digest: [u8; 32],
    /// Internal package SHA-256.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub internal_package_sha256: [u8; 32],
    /// Internal package size.
    pub internal_package_size_bytes: u64,
    /// Internal descriptor SHA-256.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub internal_descriptor_sha256: [u8; 32],
    /// Shareable package SHA-256.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub shareable_package_sha256: [u8; 32],
    /// Shareable package size.
    pub shareable_package_size_bytes: u64,
    /// Shareable descriptor SHA-256.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub shareable_descriptor_sha256: [u8; 32],
}

impl PublicationStatement {
    /// Canonical statement bytes.
    ///
    /// # Errors
    /// Returns [`ReportPublicationError::InvalidPublication`] if serialization fails.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, ReportPublicationError> {
        serde_json::to_vec(self).map_err(|_| ReportPublicationError::InvalidPublication)
    }
}

/// Detached publication signature file.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicationSignatureFile {
    /// Signature schema.
    pub schema: String,
    /// Exact canonical publication statement JSON.
    pub statement: String,
    /// Exact statement text signed by the authority (`aak-signature-statement-v2`).
    pub signature_statement: String,
    /// Ed25519 signature, lowercase hex.
    pub signature: String,
    /// Signer fingerprint.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub fingerprint: [u8; 32],
    /// Signing identity.
    pub identity: Option<SigningIdentity>,
}

impl PublicationSignatureFile {
    fn from_artifact(statement: &str, artifact: &SignedArtifact) -> Self {
        Self {
            schema: REPORT_PUBLICATION_SIGNATURE_SCHEMA.to_owned(),
            statement: statement.to_owned(),
            signature_statement: artifact.statement_json.clone(),
            signature: artifact.signature_hex.clone(),
            fingerprint: artifact.fingerprint,
            identity: artifact.identity.clone(),
        }
    }

    fn to_artifact(&self) -> SignedArtifact {
        SignedArtifact {
            statement_json: self.signature_statement.clone(),
            signature_hex: self.signature.clone(),
            fingerprint: self.fingerprint,
            identity: self.identity.clone(),
        }
    }
}

/// One entry digest in the semantic readback.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadbackEntry {
    /// Relative name (`report.pdf`, `report.json`, `report.md`).
    pub relative_path: String,
    /// Exact size.
    pub size_bytes: u64,
    /// Exact SHA-256.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub sha256: [u8; 32],
}

/// One package section of the semantic readback.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadbackPackage {
    /// Package file name.
    pub package_file: String,
    /// Exact package SHA-256.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub package_sha256: [u8; 32],
    /// Exact package size.
    pub package_size_bytes: u64,
    /// Package audience.
    pub audience: ReportAudience,
    /// Entry metadata in manifest order.
    pub entries: Vec<ReadbackEntry>,
    /// Whether the package manifest signature was verified.
    pub signature_verified: bool,
    /// Whether every decrypted entry matched its manifest hash.
    pub entries_verified: bool,
}

/// Semantic readback written after decrypting and verifying both packages.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportReadback {
    /// Readback schema.
    pub schema: String,
    /// `BOTH` when both packages were verified; `SHAREABLE` when only the shareable was opened.
    pub audience: String,
    /// Observation timestamp.
    pub observed_at_utc_s: u64,
    /// Mission identifier.
    #[serde(
        serialize_with = "serialize_hex16",
        deserialize_with = "deserialize_hex16"
    )]
    pub audit_id: [u8; 16],
    /// Approved plan digest.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub plan_digest: [u8; 32],
    /// Approved preview digest.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub preview_digest: [u8; 32],
    /// Frozen report digest.
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub report_digest: [u8; 32],
    /// Internal package section.
    pub internal: Option<ReadbackPackage>,
    /// Shareable package section.
    pub shareable: Option<ReadbackPackage>,
    /// Full artifact-index digest (mandatory publication set).
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub artifact_index_digest: [u8; 32],
    /// Shareable-only artifact-index digest (external delivery set).
    #[serde(
        serialize_with = "serialize_hex32",
        deserialize_with = "deserialize_hex32"
    )]
    pub shareable_artifact_index_digest: [u8; 32],
}

impl ReportReadback {
    /// Canonical serialization with both index fields zeroed.
    ///
    /// The artifact index includes the readback file, so its own hash is computed over this
    /// normalized form to avoid a circular dependency.
    ///
    /// # Errors
    /// Returns [`ReportPublicationError::InvalidReadback`] if serialization fails.
    pub fn normalized_bytes(&self) -> Result<Vec<u8>, ReportPublicationError> {
        let mut normalized = self.clone();
        normalized.artifact_index_digest = [0u8; 32];
        normalized.shareable_artifact_index_digest = [0u8; 32];
        serde_json::to_vec(&normalized).map_err(|_| ReportPublicationError::InvalidReadback)
    }

    /// Builds the shareable-only readback shipped in the external delivery directory.
    ///
    /// The internal section is removed and the audience becomes `SHAREABLE`; the shareable
    /// artifact index is recomputed over the delivery files.
    ///
    /// # Errors
    /// Returns [`ReportPublicationError::InvalidReadback`] if the readback cannot be serialized.
    pub fn for_delivery(
        &self,
        base_files: &[(&str, &[u8])],
    ) -> Result<Self, ReportPublicationError> {
        let mut delivery = self.clone();
        delivery.audience = "SHAREABLE".to_owned();
        delivery.internal = None;
        delivery.artifact_index_digest = [0u8; 32];
        delivery.shareable_artifact_index_digest = [0u8; 32];
        delivery.with_indices(base_files)
    }

    /// Returns a copy with both artifact-index digests sealed over `base_files`.
    ///
    /// `base_files` holds the six non-readback mandatory artifacts. The full and shareable-only
    /// indices both include the normalized readback file.
    /// # Errors
    /// Returns [`ReportPublicationError::InvalidReadback`] when the normalized readback cannot be
    /// serialized.
    pub fn with_indices(
        mut self,
        base_files: &[(&str, &[u8])],
    ) -> Result<Self, ReportPublicationError> {
        self.artifact_index_digest = [0u8; 32];
        self.shareable_artifact_index_digest = [0u8; 32];
        let normalized = self.normalized_bytes()?;
        let readback_hash = sha256_digest(&normalized);
        let readback_size = u64::try_from(normalized.len()).unwrap_or(u64::MAX);
        let mut files: Vec<(String, [u8; 32], u64)> = base_files
            .iter()
            .map(|(name, bytes)| {
                (
                    (*name).to_owned(),
                    sha256_digest(bytes),
                    u64::try_from(bytes.len()).unwrap_or(u64::MAX),
                )
            })
            .collect();
        files.push((
            REPORT_READBACK_FILE.to_owned(),
            readback_hash,
            readback_size,
        ));
        self.artifact_index_digest = artifact_index_digest(&files);
        let shareable_files: Vec<(String, [u8; 32], u64)> = files
            .into_iter()
            .filter(|(name, _, _)| {
                matches!(
                    name.as_str(),
                    REPORT_SHAREABLE_PACKAGE_FILE
                        | REPORT_SHAREABLE_DESCRIPTOR_FILE
                        | REPORT_PUBLICATION_SIGNATURE_FILE
                        | REPORT_TRUST_ANCHOR_FILE
                        | REPORT_READBACK_FILE
                )
            })
            .collect();
        self.shareable_artifact_index_digest = artifact_index_digest(&shareable_files);
        Ok(self)
    }
}

/// Deterministic artifact-index digest over a sorted file set.
#[must_use]
pub fn artifact_index_digest(files: &[(String, [u8; 32], u64)]) -> [u8; 32] {
    let mut sorted = files.to_vec();
    sorted.sort_by(|left, right| left.0.cmp(&right.0));
    let mut bytes = Vec::with_capacity(64 + sorted.len() * 96);
    bytes.extend_from_slice(b"AAK-REPORT-ARTIFACT-INDEX-V1");
    bytes.extend_from_slice(
        &u32::try_from(sorted.len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for (name, sha256, size) in sorted {
        push_len_prefixed(&mut bytes, name.as_bytes());
        bytes.extend_from_slice(&sha256);
        bytes.extend_from_slice(&size.to_le_bytes());
    }
    sha256_digest(&bytes)
}

/// Complete in-memory publication set produced before the first write.
pub struct ReportPublicationArtifacts {
    /// Internal package.
    pub internal_package: Vec<u8>,
    /// Shareable package.
    pub shareable_package: Vec<u8>,
    /// Internal descriptor.
    pub internal_descriptor: Vec<u8>,
    /// Shareable descriptor.
    pub shareable_descriptor: Vec<u8>,
    /// Publication signature.
    pub publication_signature: Vec<u8>,
    /// Trust anchor.
    pub trust_anchor: Vec<u8>,
    /// Semantic readback.
    pub readback: Vec<u8>,
    /// Detached signature over the exact readback bytes.
    pub readback_signature: Vec<u8>,
    /// Parsed readback.
    pub readback_manifest: ReportReadback,
    /// Full artifact-index digest.
    pub artifact_index_digest: [u8; 32],
    /// Shareable-only artifact-index digest.
    pub shareable_artifact_index_digest: [u8; 32],
}

impl ReportPublicationArtifacts {
    /// Mandatory files in canonical sorted order.
    #[must_use]
    pub fn files(&self) -> [(&'static str, &[u8]); 8] {
        [
            (
                REPORT_INTERNAL_DESCRIPTOR_FILE,
                self.internal_descriptor.as_slice(),
            ),
            (
                REPORT_SHAREABLE_DESCRIPTOR_FILE,
                self.shareable_descriptor.as_slice(),
            ),
            (
                REPORT_PUBLICATION_SIGNATURE_FILE,
                self.publication_signature.as_slice(),
            ),
            (REPORT_READBACK_FILE, self.readback.as_slice()),
            (
                REPORT_READBACK_SIGNATURE_FILE,
                self.readback_signature.as_slice(),
            ),
            (
                REPORT_INTERNAL_PACKAGE_FILE,
                self.internal_package.as_slice(),
            ),
            (
                REPORT_SHAREABLE_PACKAGE_FILE,
                self.shareable_package.as_slice(),
            ),
            (REPORT_TRUST_ANCHOR_FILE, self.trust_anchor.as_slice()),
        ]
    }

    /// Total bytes of the mandatory publication set.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.files()
            .iter()
            .map(|(_, bytes)| u64::try_from(bytes.len()).unwrap_or(u64::MAX))
            .sum()
    }
}

fn readback_package(
    opened: &OpenedReportPackage,
    package: &[u8],
    audience: ReportAudience,
) -> ReadbackPackage {
    ReadbackPackage {
        package_file: match audience {
            ReportAudience::Internal => REPORT_INTERNAL_PACKAGE_FILE,
            ReportAudience::Shareable => REPORT_SHAREABLE_PACKAGE_FILE,
        }
        .to_owned(),
        package_sha256: sha256_digest(package),
        package_size_bytes: u64::try_from(package.len()).unwrap_or(u64::MAX),
        audience,
        entries: opened.entries.iter().map(readback_entry).collect(),
        signature_verified: true,
        entries_verified: true,
    }
}

fn readback_entry(entry: &crate::report_pkg::OpenedReportEntry) -> ReadbackEntry {
    ReadbackEntry {
        relative_path: entry.relative_path.clone(),
        size_bytes: u64::try_from(entry.bytes.len()).unwrap_or(u64::MAX),
        sha256: sha256_digest(&entry.bytes),
    }
}

/// Builds both encrypted packages, descriptors, publication signature, anchor, and readback.
///
/// Both packages are decrypted and verified before the readback is produced; the returned bytes
/// are not yet written. Callers must consume the single-use approval before writing.
///
/// # Errors
/// Returns [`ReportPackageError`] for invalid entries, limits, signing, or encryption.
#[allow(clippy::too_many_arguments)]
pub fn build_report_publication(
    authority: &dyn SigningAuthority,
    internal_metadata: &ReportPackageMetadata,
    internal_entries: &[ReportPackageEntry<'_>],
    shareable_metadata: &ReportPackageMetadata,
    shareable_entries: &[ReportPackageEntry<'_>],
    limits: ReportPackageLimits,
    report_key: &[u8; 32],
    export_secret: &str,
    plan_digest: [u8; 32],
    preview_digest: [u8; 32],
    observed_at_utc_s: u64,
    os_build: &str,
) -> Result<ReportPublicationArtifacts, ReportPackageError> {
    if internal_metadata.redaction_policy_id != REDACTION_INTERNAL
        || shareable_metadata.redaction_policy_id != REDACTION_O7_MINIMAL
        || internal_metadata.report_digest != shareable_metadata.report_digest
        || os_build.trim().is_empty()
    {
        return Err(ReportPackageError::InvalidManifest);
    }
    let internal_package = build_report_package(
        ReportAudience::Internal,
        internal_metadata,
        internal_entries,
        limits,
        authority,
        ReportPackageEncryption::MissionKey(report_key),
    )?;
    let shareable_package = build_report_package(
        ReportAudience::Shareable,
        shareable_metadata,
        shareable_entries,
        limits,
        authority,
        ReportPackageEncryption::ScryptSecret(export_secret),
    )?;
    let identity = authority
        .identity()
        .map_err(|_| ReportPackageError::SignatureInvalid)?
        .clone();
    let verifying_key = authority
        .verifying_key()
        .map_err(|_| ReportPackageError::SignatureInvalid)?;
    let internal_opened = open_report_package_with_mission_key(
        &internal_package,
        report_key,
        &internal_metadata.audit_id,
        &internal_metadata.key_a_id,
        &verifying_key,
        limits,
    )?;
    let shareable_opened =
        open_report_package_with_secret(&shareable_package, export_secret, &verifying_key, limits)?;
    let internal_descriptor = ReportPackageDescriptor::new(
        ReportAudience::Internal,
        &internal_package,
        plan_digest,
        preview_digest,
        internal_metadata.report_digest,
        internal_metadata.presentation_digest,
        os_build,
    );
    let shareable_descriptor = ReportPackageDescriptor::new(
        ReportAudience::Shareable,
        &shareable_package,
        plan_digest,
        preview_digest,
        shareable_metadata.report_digest,
        shareable_metadata.presentation_digest,
        os_build,
    );
    let internal_descriptor_json = serde_json::to_vec(&internal_descriptor)
        .map_err(|_| ReportPackageError::InvalidManifest)?;
    let shareable_descriptor_json = serde_json::to_vec(&shareable_descriptor)
        .map_err(|_| ReportPackageError::InvalidManifest)?;
    let statement = PublicationStatement {
        schema: REPORT_PUBLICATION_STATEMENT_SCHEMA.to_owned(),
        audit_id: internal_metadata.audit_id,
        key_a_id: internal_metadata.key_a_id,
        plan_digest,
        preview_digest,
        report_digest: internal_metadata.report_digest,
        internal_package_sha256: internal_descriptor.package_sha256,
        internal_package_size_bytes: internal_descriptor.package_size_bytes,
        internal_descriptor_sha256: sha256_digest(&internal_descriptor_json),
        shareable_package_sha256: shareable_descriptor.package_sha256,
        shareable_package_size_bytes: shareable_descriptor.package_size_bytes,
        shareable_descriptor_sha256: sha256_digest(&shareable_descriptor_json),
    };
    let anchor = TrustAnchor::from_identity(&identity);
    let anchor_json =
        serde_json::to_vec(&anchor).map_err(|_| ReportPackageError::InvalidManifest)?;
    let statement_bytes = statement
        .canonical_bytes()
        .map_err(|_| ReportPackageError::InvalidManifest)?;
    let statement_text = String::from_utf8(statement_bytes.clone())
        .map_err(|_| ReportPackageError::InvalidManifest)?;
    let signature = sign_publication_statement(&statement_bytes, authority)
        .map_err(|_| ReportPackageError::SignatureInvalid)?;
    let publication_signature = serde_json::to_vec(&PublicationSignatureFile::from_artifact(
        &statement_text,
        &signature,
    ))
    .map_err(|_| ReportPackageError::InvalidManifest)?;
    let readback = ReportReadback {
        schema: REPORT_READBACK_SCHEMA.to_owned(),
        audience: READBACK_AUDIENCE_BOTH.to_owned(),
        observed_at_utc_s,
        audit_id: internal_metadata.audit_id,
        plan_digest,
        preview_digest,
        report_digest: internal_metadata.report_digest,
        internal: Some(readback_package(
            &internal_opened,
            &internal_package,
            ReportAudience::Internal,
        )),
        shareable: Some(readback_package(
            &shareable_opened,
            &shareable_package,
            ReportAudience::Shareable,
        )),
        artifact_index_digest: [0u8; 32],
        shareable_artifact_index_digest: [0u8; 32],
    }
    .with_indices(&[
        (REPORT_INTERNAL_DESCRIPTOR_FILE, &internal_descriptor_json),
        (REPORT_SHAREABLE_DESCRIPTOR_FILE, &shareable_descriptor_json),
        (REPORT_PUBLICATION_SIGNATURE_FILE, &publication_signature),
        (REPORT_INTERNAL_PACKAGE_FILE, &internal_package),
        (REPORT_SHAREABLE_PACKAGE_FILE, &shareable_package),
        (REPORT_TRUST_ANCHOR_FILE, &anchor_json),
    ])
    .map_err(|_| ReportPackageError::InvalidManifest)?;
    let readback_json =
        serde_json::to_vec(&readback).map_err(|_| ReportPackageError::InvalidManifest)?;
    let readback_text = String::from_utf8(readback_json.clone())
        .map_err(|_| ReportPackageError::InvalidManifest)?;
    let readback_signature = sign_readback_statement(&readback_json, authority)
        .map_err(|_| ReportPackageError::SignatureInvalid)?;
    let readback_signature = serde_json::to_vec(&PublicationSignatureFile::from_artifact(
        &readback_text,
        &readback_signature,
    ))
    .map_err(|_| ReportPackageError::InvalidManifest)?;
    Ok(ReportPublicationArtifacts {
        internal_package,
        shareable_package,
        internal_descriptor: internal_descriptor_json,
        shareable_descriptor: shareable_descriptor_json,
        publication_signature,
        trust_anchor: anchor_json,
        readback: readback_json,
        readback_signature,
        artifact_index_digest: readback.artifact_index_digest,
        shareable_artifact_index_digest: readback.shareable_artifact_index_digest,
        readback_manifest: readback,
    })
}

/// Signs a delivery-specific readback with the organization authority.
///
/// # Errors
/// Returns [`ReportPublicationError::SignatureInvalid`] or `InvalidReadback` when signing or
/// serialization fails.
pub fn sign_delivery_readback(
    readback_bytes: &[u8],
    authority: &dyn SigningAuthority,
) -> Result<Vec<u8>, ReportPublicationError> {
    let text = String::from_utf8(readback_bytes.to_vec())
        .map_err(|_| ReportPublicationError::InvalidReadback)?;
    let artifact = sign_readback_statement(readback_bytes, authority)
        .map_err(|_| ReportPublicationError::SignatureInvalid)?;
    serde_json::to_vec(&PublicationSignatureFile::from_artifact(&text, &artifact))
        .map_err(|_| ReportPublicationError::InvalidReadback)
}

/// Recomputes the presentation digest from the decrypted report entries.
///
/// # Errors
/// Returns [`ReportPublicationError::InvalidEntry`] when one of the three entries is missing.
pub fn opened_presentation_digest(
    opened: &OpenedReportPackage,
) -> Result<[u8; 32], ReportPublicationError> {
    let json = opened
        .entries
        .iter()
        .find(|entry| entry.category == ReportEntryCategory::ReportJson)
        .ok_or(ReportPublicationError::InvalidEntry)?;
    let markdown = opened
        .entries
        .iter()
        .find(|entry| entry.category == ReportEntryCategory::ReportMd)
        .ok_or(ReportPublicationError::InvalidEntry)?;
    let pdf = opened
        .entries
        .iter()
        .find(|entry| entry.category == ReportEntryCategory::ReportPdf)
        .ok_or(ReportPublicationError::InvalidEntry)?;
    let artifacts = ReportAudienceArtifacts {
        json: json.bytes.as_slice(),
        markdown: markdown.bytes.as_slice(),
        pdf: pdf.bytes.as_slice(),
    };
    Ok(report_presentation_digest(&artifacts))
}

/// Publication-layout verification failure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportPublicationError {
    /// A mandatory artifact is missing.
    MissingArtifact,
    /// A clear legacy sidecar is present in a new-layout directory.
    ClearSidecarPresent,
    /// An unexpected file, directory, or symlink is present.
    UnexpectedArtifact,
    /// A descriptor is invalid.
    InvalidDescriptor,
    /// A publication statement or signature file is invalid.
    InvalidPublication,
    /// A signature is invalid.
    SignatureInvalid,
    /// A package size or digest differs.
    HashMismatch,
    /// The readback is invalid or not canonical.
    InvalidReadback,
    /// The readback does not match the packages or the statement.
    ReadbackMismatch,
    /// The artifact-index digest differs from the readback or expected value.
    IndexMismatch,
    /// A package entry is invalid or mismatched.
    InvalidEntry,
    /// The trust anchor does not match the verifying key.
    AnchorMismatch,
    /// The shareable secret is required to open the package.
    SecretRequired,
    /// The package could not be opened with the supplied key/secret.
    WrongKeyOrCorrupt,
    /// Extraction would escape the destination or overwrite a file.
    ExtractionRefused,
}

/// Successful report package directory verification.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct VerifiedReportPackageDir {
    /// Signing identity from the publication signature.
    pub signer: SigningIdentity,
    /// Parsed semantic readback.
    pub readback: ReportReadback,
    /// Recomputed full or shareable-only artifact-index digest.
    pub artifact_index_digest: [u8; 32],
    /// Whether this was a shareable-only (delivery) directory.
    pub shareable_only: bool,
}

fn read_required(dir: &Path, name: &str) -> Result<Vec<u8>, ReportPublicationError> {
    std::fs::read(dir.join(name)).map_err(|_| ReportPublicationError::MissingArtifact)
}

fn parse_descriptor(
    bytes: &[u8],
    audience: ReportAudience,
) -> Result<ReportPackageDescriptor, ReportPublicationError> {
    let descriptor: ReportPackageDescriptor =
        serde_json::from_slice(bytes).map_err(|_| ReportPublicationError::InvalidDescriptor)?;
    descriptor.validate(audience)?;
    Ok(descriptor)
}

fn check_package(
    package: &[u8],
    descriptor: &ReportPackageDescriptor,
) -> Result<(), ReportPublicationError> {
    if u64::try_from(package.len()).unwrap_or(u64::MAX) != descriptor.package_size_bytes
        || sha256_digest(package) != descriptor.package_sha256
    {
        return Err(ReportPublicationError::HashMismatch);
    }
    Ok(())
}

fn check_readback_entries(
    entries: &[ReadbackEntry],
    opened: &OpenedReportPackage,
) -> Result<(), ReportPublicationError> {
    if entries.len() != opened.entries.len() {
        return Err(ReportPublicationError::ReadbackMismatch);
    }
    for (entry, actual) in entries.iter().zip(opened.entries.iter()) {
        if entry.relative_path != actual.relative_path
            || entry.size_bytes != u64::try_from(actual.bytes.len()).unwrap_or(u64::MAX)
            || entry.sha256 != sha256_digest(&actual.bytes)
        {
            return Err(ReportPublicationError::ReadbackMismatch);
        }
    }
    Ok(())
}

fn check_readback_manifest(
    readback: &ReadbackPackage,
    opened: &OpenedReportPackage,
    descriptor: &ReportPackageDescriptor,
) -> Result<(), ReportPublicationError> {
    if readback.package_file != descriptor.package_file
        || readback.package_sha256 != descriptor.package_sha256
        || readback.package_size_bytes != descriptor.package_size_bytes
        || readback.audience != descriptor.audience
        || !readback.signature_verified
        || !readback.entries_verified
    {
        return Err(ReportPublicationError::ReadbackMismatch);
    }
    check_readback_entries(&readback.entries, opened)
}

fn check_manifest(
    manifest: &crate::report_pkg::OpenedReportManifest,
    descriptor: &ReportPackageDescriptor,
    statement: &PublicationStatement,
) -> Result<(), ReportPublicationError> {
    if manifest.audience != descriptor.audience
        || manifest.audit_id != statement.audit_id
        || manifest.key_a_id != statement.key_a_id
        || manifest.report_digest != descriptor.report_digest
        || manifest.presentation_digest != descriptor.presentation_digest
        || manifest.redaction_policy_id != descriptor.redaction_policy_id
    {
        return Err(ReportPublicationError::ReadbackMismatch);
    }
    Ok(())
}

/// Verifies a publication directory (full or shareable-only delivery).
///
/// The internal package is hashed and compared to its descriptor/readback but is **never**
/// decrypted here: the portable reader has no `K_report`. The shareable package is decrypted when
/// a secret is supplied.
///
/// # Errors
/// Returns [`ReportPublicationError`] on any missing, modified, or mismatched artifact.
pub fn verify_report_package_dir(
    dir: &Path,
    secret: Option<&str>,
    verifying_key: &VerifyingKey,
    limits: ReportPackageLimits,
    expected_artifact_index: Option<[u8; 32]>,
    extract_dir: Option<&Path>,
) -> Result<VerifiedReportPackageDir, ReportPublicationError> {
    for sidecar in CLEAR_SIDECARS {
        if dir.join(sidecar).exists() {
            return Err(ReportPublicationError::ClearSidecarPresent);
        }
    }
    let allowed: std::collections::BTreeSet<&str> = [
        REPORT_INTERNAL_PACKAGE_FILE,
        REPORT_SHAREABLE_PACKAGE_FILE,
        REPORT_INTERNAL_DESCRIPTOR_FILE,
        REPORT_SHAREABLE_DESCRIPTOR_FILE,
        REPORT_PUBLICATION_SIGNATURE_FILE,
        REPORT_TRUST_ANCHOR_FILE,
        REPORT_READBACK_FILE,
        REPORT_READBACK_SIGNATURE_FILE,
    ]
    .into_iter()
    .collect();
    for entry in std::fs::read_dir(dir).map_err(|_| ReportPublicationError::MissingArtifact)? {
        let entry = entry.map_err(|_| ReportPublicationError::UnexpectedArtifact)?;
        let name = entry.file_name();
        let name = name
            .to_str()
            .ok_or(ReportPublicationError::UnexpectedArtifact)?;
        let metadata = std::fs::symlink_metadata(entry.path())
            .map_err(|_| ReportPublicationError::UnexpectedArtifact)?;
        if !allowed.contains(name) || !metadata.file_type().is_file() {
            return Err(ReportPublicationError::UnexpectedArtifact);
        }
    }
    let shareable_descriptor_bytes = read_required(dir, REPORT_SHAREABLE_DESCRIPTOR_FILE)?;
    let shareable_descriptor =
        parse_descriptor(&shareable_descriptor_bytes, ReportAudience::Shareable)?;
    let shareable_package = read_required(dir, REPORT_SHAREABLE_PACKAGE_FILE)?;
    check_package(&shareable_package, &shareable_descriptor)?;

    let internal_descriptor_path = dir.join(REPORT_INTERNAL_DESCRIPTOR_FILE);
    let internal_descriptor = if internal_descriptor_path.exists() {
        let bytes = read_required(dir, REPORT_INTERNAL_DESCRIPTOR_FILE)?;
        let descriptor = parse_descriptor(&bytes, ReportAudience::Internal)?;
        let package = read_required(dir, REPORT_INTERNAL_PACKAGE_FILE)?;
        check_package(&package, &descriptor)?;
        Some((descriptor, package))
    } else {
        if dir.join(REPORT_INTERNAL_PACKAGE_FILE).exists() {
            return Err(ReportPublicationError::InvalidDescriptor);
        }
        None
    };
    let shareable_only = internal_descriptor.is_none();

    let publication_signature_bytes = read_required(dir, REPORT_PUBLICATION_SIGNATURE_FILE)?;
    let signature_file: PublicationSignatureFile =
        serde_json::from_slice(&publication_signature_bytes)
            .map_err(|_| ReportPublicationError::InvalidPublication)?;
    if signature_file.schema != REPORT_PUBLICATION_SIGNATURE_SCHEMA {
        return Err(ReportPublicationError::InvalidPublication);
    }
    let artifact = signature_file.to_artifact();
    verify_publication_statement(
        signature_file.statement.as_bytes(),
        &artifact,
        verifying_key,
    )
    .map_err(|_| ReportPublicationError::SignatureInvalid)?;
    let signer = signature_file
        .identity
        .clone()
        .ok_or(ReportPublicationError::SignatureInvalid)?;
    let statement: PublicationStatement = serde_json::from_str(&signature_file.statement)
        .map_err(|_| ReportPublicationError::InvalidPublication)?;
    if statement.schema != REPORT_PUBLICATION_STATEMENT_SCHEMA
        || statement.plan_digest != shareable_descriptor.plan_digest
        || statement.preview_digest != shareable_descriptor.preview_digest
        || statement.report_digest != shareable_descriptor.report_digest
        || statement.shareable_package_sha256 != shareable_descriptor.package_sha256
        || statement.shareable_package_size_bytes != shareable_descriptor.package_size_bytes
        || statement.shareable_descriptor_sha256 != sha256_digest(&shareable_descriptor_bytes)
    {
        return Err(ReportPublicationError::InvalidPublication);
    }
    if let Some((descriptor, package)) = &internal_descriptor {
        if statement.internal_package_sha256 != descriptor.package_sha256
            || statement.internal_package_size_bytes != descriptor.package_size_bytes
            || statement.internal_descriptor_sha256
                != sha256_digest(&read_required(dir, REPORT_INTERNAL_DESCRIPTOR_FILE)?)
            || statement.plan_digest != descriptor.plan_digest
            || statement.preview_digest != descriptor.preview_digest
            || statement.report_digest != descriptor.report_digest
            || package.len() as u64 != descriptor.package_size_bytes
        {
            return Err(ReportPublicationError::InvalidPublication);
        }
    }

    let anchor_bytes = read_required(dir, REPORT_TRUST_ANCHOR_FILE)?;
    let anchor: TrustAnchor = serde_json::from_slice(&anchor_bytes)
        .map_err(|_| ReportPublicationError::AnchorMismatch)?;
    if !anchor
        .authorities
        .contains(&crate::fingerprint(verifying_key))
        || anchor.subject_domain != crate::trust::TrustDomain::ExportSigning
    {
        return Err(ReportPublicationError::AnchorMismatch);
    }

    let readback_bytes = read_required(dir, REPORT_READBACK_FILE)?;
    let readback: ReportReadback = serde_json::from_slice(&readback_bytes)
        .map_err(|_| ReportPublicationError::InvalidReadback)?;
    if readback.schema != REPORT_READBACK_SCHEMA
        || serde_json::to_vec(&readback).map_err(|_| ReportPublicationError::InvalidReadback)?
            != readback_bytes
        || readback.audit_id != statement.audit_id
        || readback.plan_digest != statement.plan_digest
        || readback.preview_digest != statement.preview_digest
        || readback.report_digest != statement.report_digest
    {
        return Err(ReportPublicationError::InvalidReadback);
    }
    let expected_audience = if internal_descriptor.is_some() {
        READBACK_AUDIENCE_BOTH
    } else {
        "SHAREABLE"
    };
    if readback.audience != expected_audience
        || (internal_descriptor.is_none() && readback.internal.is_some())
        || (internal_descriptor.is_some() && readback.internal.is_none())
    {
        return Err(ReportPublicationError::InvalidReadback);
    }
    let readback_signature_bytes = read_required(dir, REPORT_READBACK_SIGNATURE_FILE)?;
    let readback_signature: PublicationSignatureFile =
        serde_json::from_slice(&readback_signature_bytes)
            .map_err(|_| ReportPublicationError::SignatureInvalid)?;
    if readback_signature.schema != REPORT_PUBLICATION_SIGNATURE_SCHEMA {
        return Err(ReportPublicationError::SignatureInvalid);
    }
    verify_readback_statement(
        &readback_bytes,
        &readback_signature.to_artifact(),
        verifying_key,
    )
    .map_err(|_| ReportPublicationError::SignatureInvalid)?;
    if shareable_only && expected_artifact_index.is_some() {
        return Err(ReportPublicationError::IndexMismatch);
    }
    let shareable_readback = readback
        .shareable
        .as_ref()
        .ok_or(ReportPublicationError::ReadbackMismatch)?;
    if shareable_readback.package_file != REPORT_SHAREABLE_PACKAGE_FILE
        || shareable_readback.package_sha256 != shareable_descriptor.package_sha256
        || shareable_readback.package_size_bytes != shareable_descriptor.package_size_bytes
        || shareable_readback.audience != ReportAudience::Shareable
    {
        return Err(ReportPublicationError::ReadbackMismatch);
    }
    if let Some((descriptor, _)) = &internal_descriptor {
        let internal_readback = readback
            .internal
            .as_ref()
            .ok_or(ReportPublicationError::ReadbackMismatch)?;
        if internal_readback.package_file != REPORT_INTERNAL_PACKAGE_FILE
            || internal_readback.package_sha256 != descriptor.package_sha256
            || internal_readback.package_size_bytes != descriptor.package_size_bytes
            || internal_readback.audience != ReportAudience::Internal
        {
            return Err(ReportPublicationError::ReadbackMismatch);
        }
    }

    let mut opened_shareable = None;
    if let Some(secret) = secret {
        let opened =
            open_report_package_with_secret(&shareable_package, secret, verifying_key, limits)
                .map_err(|_| ReportPublicationError::WrongKeyOrCorrupt)?;
        check_manifest(&opened.manifest, &shareable_descriptor, &statement)?;
        check_readback_manifest(shareable_readback, &opened, &shareable_descriptor)?;
        opened_shareable = Some(opened);
    } else if !shareable_readback.signature_verified || !shareable_readback.entries_verified {
        return Err(ReportPublicationError::SecretRequired);
    }

    let mut files: Vec<(String, [u8; 32], u64)> = vec![
        (
            REPORT_SHAREABLE_DESCRIPTOR_FILE.to_owned(),
            sha256_digest(&shareable_descriptor_bytes),
            u64::try_from(shareable_descriptor_bytes.len()).unwrap_or(u64::MAX),
        ),
        (
            REPORT_SHAREABLE_PACKAGE_FILE.to_owned(),
            sha256_digest(&shareable_package),
            u64::try_from(shareable_package.len()).unwrap_or(u64::MAX),
        ),
        (
            REPORT_PUBLICATION_SIGNATURE_FILE.to_owned(),
            sha256_digest(&publication_signature_bytes),
            u64::try_from(publication_signature_bytes.len()).unwrap_or(u64::MAX),
        ),
        (
            REPORT_TRUST_ANCHOR_FILE.to_owned(),
            sha256_digest(&anchor_bytes),
            u64::try_from(anchor_bytes.len()).unwrap_or(u64::MAX),
        ),
    ];
    if let Some((_, package)) = &internal_descriptor {
        files.push((
            REPORT_INTERNAL_DESCRIPTOR_FILE.to_owned(),
            sha256_digest(&read_required(dir, REPORT_INTERNAL_DESCRIPTOR_FILE)?),
            u64::try_from(read_required(dir, REPORT_INTERNAL_DESCRIPTOR_FILE)?.len())
                .unwrap_or(u64::MAX),
        ));
        files.push((
            REPORT_INTERNAL_PACKAGE_FILE.to_owned(),
            sha256_digest(package),
            u64::try_from(package.len()).unwrap_or(u64::MAX),
        ));
    }
    let normalized = readback.normalized_bytes()?;
    files.push((
        REPORT_READBACK_FILE.to_owned(),
        sha256_digest(&normalized),
        u64::try_from(normalized.len()).unwrap_or(u64::MAX),
    ));
    let computed_index = if shareable_only {
        let shareable_files: Vec<(String, [u8; 32], u64)> = files
            .into_iter()
            .filter(|(name, _, _)| {
                matches!(
                    name.as_str(),
                    REPORT_SHAREABLE_PACKAGE_FILE
                        | REPORT_SHAREABLE_DESCRIPTOR_FILE
                        | REPORT_PUBLICATION_SIGNATURE_FILE
                        | REPORT_TRUST_ANCHOR_FILE
                        | REPORT_READBACK_FILE
                )
            })
            .collect();
        if readback.shareable_artifact_index_digest != artifact_index_digest(&shareable_files) {
            return Err(ReportPublicationError::IndexMismatch);
        }
        readback.shareable_artifact_index_digest
    } else {
        let digest = artifact_index_digest(&files);
        if readback.artifact_index_digest != digest
            || expected_artifact_index.is_some_and(|expected| expected != digest)
        {
            return Err(ReportPublicationError::IndexMismatch);
        }
        digest
    };

    if let Some(destination) = extract_dir {
        let opened = opened_shareable.ok_or(ReportPublicationError::SecretRequired)?;
        extract_entries(destination, &opened)?;
    }

    Ok(VerifiedReportPackageDir {
        signer,
        readback,
        artifact_index_digest: computed_index,
        shareable_only,
    })
}

fn extract_entries(
    destination: &Path,
    opened: &OpenedReportPackage,
) -> Result<(), ReportPublicationError> {
    std::fs::create_dir_all(destination).map_err(|_| ReportPublicationError::ExtractionRefused)?;
    let root = std::fs::canonicalize(destination)
        .map_err(|_| ReportPublicationError::ExtractionRefused)?;
    for entry in &opened.entries {
        if !matches!(
            entry.relative_path.as_str(),
            "report.pdf" | "report.json" | "report.md"
        ) || entry.relative_path.contains('/')
            || entry.relative_path.contains("..")
        {
            return Err(ReportPublicationError::ExtractionRefused);
        }
        let target = root.join(&entry.relative_path);
        if target.parent() != Some(root.as_path()) {
            return Err(ReportPublicationError::ExtractionRefused);
        }
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&target)
            .map_err(|_| ReportPublicationError::ExtractionRefused)?;
        file.write_all(&entry.bytes)
            .map_err(|_| ReportPublicationError::ExtractionRefused)?;
    }
    Ok(())
}

/// Returns the manifest entry names of an opened package (test helper).
#[must_use]
pub fn opened_entry_names(opened: &OpenedReportPackage) -> Vec<&str> {
    opened
        .entries
        .iter()
        .map(|entry| entry.relative_path.as_str())
        .collect()
}

/// Returns metadata for one opened entry, if present.
#[must_use]
pub fn opened_entry_meta<'a>(
    opened: &'a OpenedReportPackage,
    name: &str,
) -> Option<&'a OpenedReportEntryMeta> {
    opened
        .manifest
        .entries
        .iter()
        .find(|entry| entry.relative_path == name)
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
    const REPORT_KEY: [u8; 32] = [0x42; 32];
    const SECRET: &str = "test-publication-secret";

    fn metadata(audience: ReportAudience) -> ReportPackageMetadata {
        ReportPackageMetadata {
            audit_id: AUDIT_ID,
            key_a_id: KEY_A_ID,
            ruleset_version: 1,
            ruleset_digest: [0x22; 32],
            report_digest: [0x33; 32],
            presentation_digest: match audience {
                ReportAudience::Internal => [0x44; 32],
                ReportAudience::Shareable => [0x55; 32],
            },
            redaction_policy_id: redaction_policy_id(audience).to_owned(),
            generated_at_utc_s: 1_700_000_000,
        }
    }

    fn artifacts() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        (
            b"{\"audience\":\"X\"}".to_vec(),
            b"# Rapport".to_vec(),
            b"%PDF-1.7\n%%EOF\n".to_vec(),
        )
    }

    fn build() -> ReportPublicationArtifacts {
        let internal = artifacts();
        let shareable = artifacts();
        let internal_artifacts = ReportAudienceArtifacts {
            json: &internal.0,
            markdown: &internal.1,
            pdf: &internal.2,
        };
        let shareable_artifacts = ReportAudienceArtifacts {
            json: &shareable.0,
            markdown: &shareable.1,
            pdf: &shareable.2,
        };
        let plan = publication_plan_digest(
            [0x33; 32],
            1,
            [0x22; 32],
            &internal_artifacts.entries(),
            &shareable_artifacts.entries(),
        );
        let preview = publication_preview_digest(&internal_artifacts, &shareable_artifacts);
        build_report_publication(
            &SoftwareTestSigningAuthority::new(&[0x77; 32], 1_700_000_000, 1),
            &metadata(ReportAudience::Internal),
            &internal_artifacts.entries(),
            &metadata(ReportAudience::Shareable),
            &shareable_artifacts.entries(),
            ReportPackageLimits::TEST,
            &REPORT_KEY,
            SECRET,
            plan,
            preview,
            1_700_000_100,
            "macOS 27.2.1 (26B131)",
        )
        .expect("publication")
    }

    fn write(dir: &Path, publication: &ReportPublicationArtifacts) {
        std::fs::create_dir_all(dir).expect("dir");
        for (name, bytes) in publication.files() {
            std::fs::write(dir.join(name), bytes).expect("file");
        }
    }

    #[test]
    fn round_trip_verifies_both_indices_and_extracts_shareable() {
        let publication = build();
        let dir = std::env::temp_dir().join(format!(
            "aak_publication_{}_{}",
            std::process::id(),
            aak_ports::hex_encode(&publication.artifact_index_digest[..4])
        ));
        let extract = dir.with_extension("extract");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&extract);
        write(&dir, &publication);
        let authority = SoftwareTestSigningAuthority::new(&[0x77; 32], 1_700_000_000, 1);
        let verified = verify_report_package_dir(
            &dir,
            Some(SECRET),
            &authority.verifying_key(),
            ReportPackageLimits::TEST,
            Some(publication.artifact_index_digest),
            Some(&extract),
        )
        .expect("verify");
        assert!(!verified.shareable_only);
        assert_eq!(
            verified.readback.shareable_artifact_index_digest,
            publication.shareable_artifact_index_digest
        );
        assert!(extract.join("report.json").exists());
        assert!(!extract.join("report.internal.aakp").exists());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&extract);
    }

    #[test]
    fn tampering_and_wrong_secret_are_refused() {
        let publication = build();
        let dir = std::env::temp_dir().join(format!(
            "aak_publication_tamper_{}_{}",
            std::process::id(),
            aak_ports::hex_encode(&publication.artifact_index_digest[..4])
        ));
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir, &publication);
        let authority = SoftwareTestSigningAuthority::new(&[0x77; 32], 1_700_000_000, 1);
        assert_eq!(
            verify_report_package_dir(
                &dir,
                Some("wrong"),
                &authority.verifying_key(),
                ReportPackageLimits::TEST,
                None,
                None,
            )
            .expect_err("wrong secret"),
            ReportPublicationError::WrongKeyOrCorrupt
        );
        let mut readback = std::fs::read(dir.join(REPORT_READBACK_FILE)).expect("readback");
        readback.push(b' ');
        std::fs::write(dir.join(REPORT_READBACK_FILE), readback).expect("tamper readback");
        assert_eq!(
            verify_report_package_dir(
                &dir,
                Some(SECRET),
                &authority.verifying_key(),
                ReportPackageLimits::TEST,
                None,
                None,
            )
            .expect_err("readback tamper"),
            ReportPublicationError::InvalidReadback
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn shareable_only_directory_is_accepted_for_delivery() {
        let publication = build();
        let dir = std::env::temp_dir().join(format!(
            "aak_publication_delivery_{}_{}",
            std::process::id(),
            aak_ports::hex_encode(&publication.artifact_index_digest[..4])
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        for (name, bytes) in publication.files() {
            if name != REPORT_INTERNAL_PACKAGE_FILE
                && name != REPORT_INTERNAL_DESCRIPTOR_FILE
                && name != REPORT_READBACK_FILE
                && name != REPORT_READBACK_SIGNATURE_FILE
            {
                std::fs::write(dir.join(name), bytes).expect("file");
            }
        }
        let readback: ReportReadback =
            serde_json::from_slice(&publication.readback).expect("readback");
        let base = [
            (
                REPORT_SHAREABLE_PACKAGE_FILE,
                publication.shareable_package.as_slice(),
            ),
            (
                REPORT_SHAREABLE_DESCRIPTOR_FILE,
                publication.shareable_descriptor.as_slice(),
            ),
            (
                REPORT_PUBLICATION_SIGNATURE_FILE,
                publication.publication_signature.as_slice(),
            ),
            (
                REPORT_TRUST_ANCHOR_FILE,
                publication.trust_anchor.as_slice(),
            ),
        ];
        let delivery = readback.for_delivery(&base).expect("delivery readback");
        assert_eq!(delivery.audience, "SHAREABLE");
        assert!(delivery.internal.is_none());
        let delivery_bytes = serde_json::to_vec(&delivery).expect("delivery readback json");
        std::fs::write(dir.join(REPORT_READBACK_FILE), &delivery_bytes).expect("readback file");
        let authority = SoftwareTestSigningAuthority::new(&[0x77; 32], 1_700_000_000, 1);
        std::fs::write(
            dir.join(REPORT_READBACK_SIGNATURE_FILE),
            sign_delivery_readback(&delivery_bytes, &authority).expect("readback signature"),
        )
        .expect("readback signature file");
        let verified = verify_report_package_dir(
            &dir,
            Some(SECRET),
            &authority.verifying_key(),
            ReportPackageLimits::TEST,
            None,
            None,
        )
        .expect("delivery");
        assert!(verified.shareable_only);
        assert_eq!(
            verify_report_package_dir(
                &dir,
                Some(SECRET),
                &authority.verifying_key(),
                ReportPackageLimits::TEST,
                Some(publication.artifact_index_digest),
                None,
            )
            .expect_err("full index on delivery"),
            ReportPublicationError::IndexMismatch
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn publication_descriptor_records_the_exact_target_os_build() {
        let publication = build();
        let descriptor: ReportPackageDescriptor =
            serde_json::from_slice(&publication.shareable_descriptor).expect("descriptor");
        assert_eq!(descriptor.os_build, "macOS 27.2.1 (26B131)");
        let internal: ReportPackageDescriptor =
            serde_json::from_slice(&publication.internal_descriptor).expect("internal descriptor");
        assert_eq!(internal.os_build, "macOS 27.2.1 (26B131)");
    }
}
