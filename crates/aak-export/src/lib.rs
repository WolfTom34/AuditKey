//! AAK E4 export pipeline: T1–T7 manifest, TEST-only Ed25519 signature, encrypted delivery,
//! static PDF guard, and T1.1 verifier-reader axes.
//!
//! This crate is intentionally explicit about its limits:
//! - the signature is `TEST_SOFTWARE`, never a qualified production signature;
//! - encryption is a laboratory `TEST` profile, not a qualified production crypto layer;
//! - the reader displays integrity/identity/trust/time/freshness/disclosure separately;
//! - no clear-text fallback is accepted for external delivery.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod age_profile;
pub mod backup_v2;
pub mod publication;
pub mod report_pkg;
pub mod trust;

pub use trust::{
    BindingChannel, IdentityStatus, RecipientIdentity, RecipientRole, RecipientStatus,
    SigningAuthority, SigningIdentity, SigningProfile, SoftwareOrganizationSigningAuthority,
    SoftwareTestSigningAuthority, TrustAnchor, TrustAssessment, TrustDomain, TrustError,
    TrustStore, UnavailableSigningAuthority, SIGNING_IDENTITY_MONTHS, TRUST_HORIZON_SECONDS,
};

pub use age_profile::{
    build_package_scrypt, build_package_scrypt_t3, build_package_x25519, build_package_x25519_t3,
    encode_passphrase, identity_from_seed, read_package_scrypt, read_package_scrypt_t3,
    read_package_x25519, read_package_x25519_t3, verify_package_scrypt, verify_package_x25519,
    x25519, SCRYPT_LOG_N, SCRYPT_PROFILE, X25519_PROFILE,
};

use aak_ports::{hex_decode, hex_encode, sha256_digest};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
pub use ed25519_dalek::SigningKey;
use ed25519_dalek::{Signer, Verifier, VerifyingKey};

/// Export schema identifier.
pub const EXPORT_SCHEMA: &str = "AAK-EXPORT-T1-T7-V1";
/// Signature profile label (TEST only).
pub const SIGNATURE_PROFILE: &str = "AAK-ED25519-SHA256-TEST-V1";
/// Encryption profile label (TEST only).
pub const ENCRYPTION_PROFILE: &str = "SECRET-SCRYPT-V1-TEST";
/// Signature statement context for the export manifest.
pub const MANIFEST_CONTEXT: &str = "aak-export-manifest";
/// Signature statement context for report packages.
pub const REPORT_PACKAGE_CONTEXT: &str = "aak-report-package-manifest";
/// Signature statement context for the publication statement.
pub const REPORT_PUBLICATION_CONTEXT: &str = "aak-report-publication";
/// Signature statement context for the semantic readback.
pub const REPORT_READBACK_CONTEXT: &str = "aak-report-readback";

const SECRET_MARKERS: [&[u8]; 4] = [b"Dir#", b"Auditor#", b"EXPORT-SECRET", b"PRIVATE KEY"];
const PDF_ACTIVE_MARKERS: [&[u8]; 6] = [
    b"/JavaScript",
    b"/JS",
    b"/OpenAction",
    b"/Launch",
    b"/URI",
    b"/EmbeddedFile",
];

/// Export category from T1–T7.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportCategory {
    /// Human-readable report PDF.
    ReportPdf,
    /// Canonical report JSON.
    ReportJson,
    /// Detached report signature.
    ReportSignature,
    /// Public attestation.
    PublicAttestation,
    /// Public attestation signature.
    PublicAttestationSignature,
    /// Evidence annex.
    Evidence,
    /// Normalized facts.
    Facts,
    /// Audit log.
    AuditLog,
    /// Other annex.
    Annex,
    /// Content manifest.
    ContentManifest,
    /// Content manifest signature.
    ContentManifestSignature,
}

impl ExportCategory {
    /// Stable manifest label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ReportPdf => "REPORT_PDF",
            Self::ReportJson => "REPORT_JSON",
            Self::ReportSignature => "REPORT_SIGNATURE",
            Self::PublicAttestation => "PUBLIC_ATTESTATION",
            Self::PublicAttestationSignature => "PUBLIC_ATTESTATION_SIGNATURE",
            Self::Evidence => "EVIDENCE",
            Self::Facts => "FACTS",
            Self::AuditLog => "AUDIT_LOG",
            Self::Annex => "ANNEX",
            Self::ContentManifest => "CONTENT_MANIFEST",
            Self::ContentManifestSignature => "CONTENT_MANIFEST_SIGNATURE",
        }
    }
}

/// One manifest entry.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ExportEntry {
    /// Relative path inside the package.
    pub relative_path: String,
    /// Media type.
    pub media_type: String,
    /// T1–T7 category.
    pub category: ExportCategory,
    /// Exact bytes digest.
    pub sha256: [u8; 32],
    /// Exact size in bytes.
    pub size_bytes: u64,
}

/// Deterministic T1–T7 manifest.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ExportManifest {
    /// Ruleset version used to produce the report.
    pub ruleset_version: u32,
    /// Ruleset SHA-256.
    pub ruleset_digest: [u8; 32],
    /// Frozen report digest.
    pub report_digest: [u8; 32],
    /// Entries sorted by path.
    pub entries: Vec<ExportEntry>,
}

impl ExportManifest {
    /// Creates an empty manifest.
    #[must_use]
    pub const fn new(
        ruleset_version: u32,
        ruleset_digest: [u8; 32],
        report_digest: [u8; 32],
    ) -> Self {
        Self {
            ruleset_version,
            ruleset_digest,
            report_digest,
            entries: Vec::new(),
        }
    }

    /// Adds one file after path/secret checks.
    ///
    /// # Errors
    /// Returns [`ExportError`] for an invalid/duplicate path or a secret marker.
    pub fn add_file(
        &mut self,
        relative_path: &str,
        media_type: &str,
        category: ExportCategory,
        bytes: &[u8],
    ) -> Result<(), ExportError> {
        if relative_path.is_empty()
            || relative_path.starts_with('/')
            || relative_path.split('/').any(|part| part == "..")
        {
            return Err(ExportError::InvalidPath);
        }
        if self
            .entries
            .iter()
            .any(|entry| entry.relative_path == relative_path)
        {
            return Err(ExportError::DuplicatePath);
        }
        if contains_secret(bytes) {
            return Err(ExportError::ForbiddenSecret);
        }
        self.entries.push(ExportEntry {
            relative_path: relative_path.to_owned(),
            media_type: media_type.to_owned(),
            category,
            sha256: sha256_digest(bytes),
            size_bytes: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
        });
        self.entries
            .sort_unstable_by(|left, right| left.relative_path.cmp(&right.relative_path));
        Ok(())
    }

    /// Returns `true` when `category` is present.
    #[must_use]
    pub fn contains(&self, category: ExportCategory) -> bool {
        self.entries.iter().any(|entry| entry.category == category)
    }

    /// Canonical manifest JSON.
    #[must_use]
    pub fn json(&self) -> String {
        let mut out = String::new();
        out.push_str("{\"schema\":\"");
        out.push_str(EXPORT_SCHEMA);
        out.push_str("\",\"ruleset_version\":");
        out.push_str(&self.ruleset_version.to_string());
        out.push_str(",\"ruleset_digest\":\"");
        out.push_str(&hex_encode(&self.ruleset_digest));
        out.push_str("\",\"report_digest\":\"");
        out.push_str(&hex_encode(&self.report_digest));
        out.push_str("\",\"entries\":[");
        for (index, entry) in self.entries.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str("{\"relative_path\":\"");
            out.push_str(&json_escape(&entry.relative_path));
            out.push_str("\",\"media_type\":\"");
            out.push_str(&json_escape(&entry.media_type));
            out.push_str("\",\"category\":\"");
            out.push_str(entry.category.label());
            out.push_str("\",\"size_bytes\":");
            out.push_str(&entry.size_bytes.to_string());
            out.push_str(",\"sha256\":\"");
            out.push_str(&hex_encode(&entry.sha256));
            out.push_str("\"}");
        }
        out.push_str("]}");
        out
    }

    /// Manifest digest.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        sha256_digest(self.json().as_bytes())
    }
}

/// TEST-only signed artifact.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SignedArtifact {
    /// Canonical statement bytes.
    pub statement_json: String,
    /// Ed25519 signature, lowercase hex.
    pub signature_hex: String,
    /// Signer public-key fingerprint.
    pub fingerprint: [u8; 32],
    /// T3 signing identity, absent on legacy TEST artifacts.
    pub identity: Option<SigningIdentity>,
}

/// Encrypted delivery mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeliveryMode {
    /// Ciphertext only (accepted).
    Encrypted,
    /// Clear delivery (always refused).
    Clear,
}

/// Ciphertext descriptor.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CiphertextDescriptor {
    /// Opaque export identifier.
    pub opaque_id: String,
    /// Manifest digest (clear binding).
    pub manifest_digest: [u8; 32],
    /// Encryption profile.
    pub profile: String,
    /// Ciphertext digest.
    pub ciphertext_sha256: [u8; 32],
    /// Ciphertext size.
    pub size_bytes: u64,
    /// Signer fingerprint.
    pub signing_fingerprint: [u8; 32],
    /// T1.1 recipient binding (`UNBOUND` for `SECRET-SCRYPT-V1`).
    pub recipient_binding: String,
    /// Exact producer OS/build, or `UNSPECIFIED` in TEST.
    pub os_build: String,
}

/// Export package with encrypted manifest and detached signature.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ExportPackage {
    /// Manifest digest (clear binding).
    pub manifest_digest: [u8; 32],
    /// Detached TEST signature.
    pub signature: SignedArtifact,
    /// Encrypted manifest bytes.
    pub ciphertext: Vec<u8>,
    /// Ciphertext descriptor.
    pub descriptor: CiphertextDescriptor,
    /// T3 recipient identity, when the package was built with a binding.
    pub recipient: Option<RecipientIdentity>,
}

/// Export/reader failure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportError {
    /// A forbidden secret marker was found.
    ForbiddenSecret,
    /// Duplicate path.
    DuplicatePath,
    /// Invalid path.
    InvalidPath,
    /// Empty package.
    EmptyPackage,
    /// Signature verification failed.
    SignatureInvalid,
    /// Hash mismatch.
    HashMismatch,
    /// Clear delivery requested or observed.
    ClearFallback,
    /// Target OS is not qualified.
    UnqualifiedOs,
    /// Auditor code must never be requested by the reader.
    AuditorCodeForbidden,
    /// Portable reader installation/assistance is forbidden.
    PortableInstallForbidden,
    /// Preview and published digests differ.
    PreviewMismatch,
    /// Encryption failed.
    EncryptionFailed,
    /// Decryption failed.
    DecryptionFailed,
    /// Invalid X25519 seed encoding.
    InvalidSeed,
    /// Encryption profile mismatch.
    ProfileMismatch,
    /// T3 trust validation refused the signature or recipient.
    TrustRejected,
}

/// Builds a TEST-signed and encrypted package.
///
/// # Errors
/// Returns [`ExportError`] for clear mode, empty manifest, or crypto failure.
pub fn build_package(
    manifest: &ExportManifest,
    signing_key: &SigningKey,
    encryption_key: &[u8; 32],
    nonce: &[u8; 12],
    mode: DeliveryMode,
) -> Result<ExportPackage, ExportError> {
    if mode == DeliveryMode::Clear {
        return Err(ExportError::ClearFallback);
    }
    if manifest.entries.is_empty() {
        return Err(ExportError::EmptyPackage);
    }
    let manifest_json = manifest.json();
    let signature = sign_manifest(manifest_json.as_bytes(), signing_key);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(encryption_key));
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(nonce), manifest_json.as_bytes())
        .map_err(|_| ExportError::EncryptionFailed)?;
    Ok(ExportPackage {
        manifest_digest: manifest.digest(),
        descriptor: CiphertextDescriptor {
            opaque_id: "export-test-1".to_owned(),
            manifest_digest: manifest.digest(),
            profile: ENCRYPTION_PROFILE.to_owned(),
            ciphertext_sha256: sha256_digest(&ciphertext),
            size_bytes: u64::try_from(ciphertext.len()).unwrap_or(u64::MAX),
            signing_fingerprint: fingerprint(&signing_key.verifying_key()),
            recipient_binding: "UNBOUND".to_owned(),
            os_build: "TEST_UNSPECIFIED".to_owned(),
        },
        signature,
        ciphertext,
        recipient: None,
    })
}

/// Signs a manifest with a TEST Ed25519 key.
#[must_use]
pub fn sign_manifest(manifest_bytes: &[u8], key: &SigningKey) -> SignedArtifact {
    let fingerprint = fingerprint(&key.verifying_key());
    let statement_json = statement_json(manifest_bytes, fingerprint);
    let signature = key.sign(statement_json.as_bytes());
    SignedArtifact {
        statement_json,
        signature_hex: hex_encode(&signature.to_bytes()),
        fingerprint,
        identity: None,
    }
}

/// Signs a manifest inside a T3 signing authority and returns the identity-bound artifact.
///
/// # Errors
/// Returns [`TrustError`] when the authority is unavailable or refuses the operation.
pub fn sign_manifest_with_authority(
    manifest_bytes: &[u8],
    authority: &dyn SigningAuthority,
) -> Result<SignedArtifact, TrustError> {
    let identity = authority.identity()?.clone();
    let statement_json = statement_json_t3(manifest_bytes, &identity);
    let signature = authority.sign(statement_json.as_bytes())?;
    Ok(SignedArtifact {
        statement_json,
        signature_hex: hex_encode(&signature),
        fingerprint: identity.fingerprint,
        identity: Some(identity),
    })
}

/// Signs a report package manifest with the organization authority.
///
/// # Errors
/// Returns [`TrustError`] when the authority is unavailable or refuses the operation.
pub fn sign_report_package_manifest(
    manifest_bytes: &[u8],
    authority: &dyn SigningAuthority,
) -> Result<SignedArtifact, TrustError> {
    let identity = authority.identity()?.clone();
    let statement_json =
        statement_json_t3_with_context(manifest_bytes, &identity, REPORT_PACKAGE_CONTEXT);
    let signature = authority.sign(statement_json.as_bytes())?;
    Ok(SignedArtifact {
        statement_json,
        signature_hex: hex_encode(&signature),
        fingerprint: identity.fingerprint,
        identity: Some(identity),
    })
}

/// Verifies a report package manifest signature; legacy v1 signatures are refused.
///
/// # Errors
/// Returns [`ExportError::SignatureInvalid`] for a missing identity, wrong domain,
/// mismatched statement, or bad signature.
pub fn verify_report_package_manifest(
    manifest_bytes: &[u8],
    artifact: &SignedArtifact,
    verifying_key: &VerifyingKey,
) -> Result<(), ExportError> {
    let Some(identity) = artifact.identity.as_ref() else {
        return Err(ExportError::SignatureInvalid);
    };
    let expected_fingerprint = fingerprint(verifying_key);
    if identity.fingerprint != expected_fingerprint
        || artifact.fingerprint != expected_fingerprint
        || identity.domain != TrustDomain::ExportSigning
        || artifact.statement_json
            != statement_json_t3_with_context(manifest_bytes, identity, REPORT_PACKAGE_CONTEXT)
    {
        return Err(ExportError::SignatureInvalid);
    }
    verify_ed25519_statement(
        &artifact.statement_json,
        &artifact.signature_hex,
        verifying_key,
    )
}

/// Signs the canonical publication statement with the organization authority.
///
/// # Errors
/// Returns [`TrustError`] when the authority is unavailable or refuses the operation.
pub fn sign_publication_statement(
    statement_bytes: &[u8],
    authority: &dyn SigningAuthority,
) -> Result<SignedArtifact, TrustError> {
    let identity = authority.identity()?.clone();
    let statement_json = statement_json_t3_with_object(
        statement_bytes,
        &identity,
        REPORT_PUBLICATION_CONTEXT,
        "publication-statement.json",
    );
    let signature = authority.sign(statement_json.as_bytes())?;
    Ok(SignedArtifact {
        statement_json,
        signature_hex: hex_encode(&signature),
        fingerprint: identity.fingerprint,
        identity: Some(identity),
    })
}

/// Signs the canonical semantic readback with the organization authority.
///
/// # Errors
/// Returns [`TrustError`] when the authority is unavailable or refuses the operation.
pub fn sign_readback_statement(
    readback_bytes: &[u8],
    authority: &dyn SigningAuthority,
) -> Result<SignedArtifact, TrustError> {
    let identity = authority.identity()?.clone();
    let statement_json = statement_json_t3_with_object(
        readback_bytes,
        &identity,
        REPORT_READBACK_CONTEXT,
        "readback.json",
    );
    let signature = authority.sign(statement_json.as_bytes())?;
    Ok(SignedArtifact {
        statement_json,
        signature_hex: hex_encode(&signature),
        fingerprint: identity.fingerprint,
        identity: Some(identity),
    })
}

/// Verifies the canonical semantic readback signature.
///
/// # Errors
/// Returns [`ExportError::SignatureInvalid`] for a missing identity, wrong domain,
/// mismatched statement, or bad signature.
pub fn verify_readback_statement(
    readback_bytes: &[u8],
    artifact: &SignedArtifact,
    verifying_key: &VerifyingKey,
) -> Result<(), ExportError> {
    let Some(identity) = artifact.identity.as_ref() else {
        return Err(ExportError::SignatureInvalid);
    };
    let expected_fingerprint = fingerprint(verifying_key);
    if identity.fingerprint != expected_fingerprint
        || artifact.fingerprint != expected_fingerprint
        || identity.domain != TrustDomain::ExportSigning
        || artifact.statement_json
            != statement_json_t3_with_object(
                readback_bytes,
                identity,
                REPORT_READBACK_CONTEXT,
                "readback.json",
            )
    {
        return Err(ExportError::SignatureInvalid);
    }
    verify_ed25519_statement(
        &artifact.statement_json,
        &artifact.signature_hex,
        verifying_key,
    )
}

/// Verifies the canonical publication statement signature.
///
/// # Errors
/// Returns [`ExportError::SignatureInvalid`] for a missing identity, wrong domain,
/// mismatched statement, or bad signature.
pub fn verify_publication_statement(
    statement_bytes: &[u8],
    artifact: &SignedArtifact,
    verifying_key: &VerifyingKey,
) -> Result<(), ExportError> {
    let Some(identity) = artifact.identity.as_ref() else {
        return Err(ExportError::SignatureInvalid);
    };
    let expected_fingerprint = fingerprint(verifying_key);
    if identity.fingerprint != expected_fingerprint
        || artifact.fingerprint != expected_fingerprint
        || identity.domain != TrustDomain::ExportSigning
        || artifact.statement_json
            != statement_json_t3_with_object(
                statement_bytes,
                identity,
                REPORT_PUBLICATION_CONTEXT,
                "publication-statement.json",
            )
    {
        return Err(ExportError::SignatureInvalid);
    }
    verify_ed25519_statement(
        &artifact.statement_json,
        &artifact.signature_hex,
        verifying_key,
    )
}

/// Verifies a package, decrypts it, and checks the manifest digest/signature.
///
/// # Errors
/// Returns [`ExportError`] for clear profile, crypto failure, hash mismatch, or bad signature.
pub fn verify_package(
    package: &ExportPackage,
    verifying_key: &VerifyingKey,
    encryption_key: &[u8; 32],
    nonce: &[u8; 12],
) -> Result<Vec<u8>, ExportError> {
    if package.descriptor.profile != ENCRYPTION_PROFILE {
        return Err(ExportError::ClearFallback);
    }
    if package.descriptor.ciphertext_sha256 != sha256_digest(&package.ciphertext) {
        return Err(ExportError::HashMismatch);
    }
    let cipher = ChaCha20Poly1305::new(Key::from_slice(encryption_key));
    let plaintext = cipher
        .decrypt(Nonce::from_slice(nonce), package.ciphertext.as_slice())
        .map_err(|_| ExportError::DecryptionFailed)?;
    if sha256_digest(&plaintext) != package.manifest_digest {
        return Err(ExportError::HashMismatch);
    }
    verify_manifest_signature_any(&plaintext, &package.signature, verifying_key)?;
    Ok(plaintext)
}

/// Verifies the detached manifest signature and its exact statement binding.
///
/// # Errors
/// Returns [`ExportError::SignatureInvalid`] for a bad statement/signature/fingerprint.
pub fn verify_manifest_signature(
    manifest_bytes: &[u8],
    artifact: &SignedArtifact,
    verifying_key: &VerifyingKey,
) -> Result<(), ExportError> {
    let expected_fingerprint = fingerprint(verifying_key);
    if artifact.fingerprint != expected_fingerprint
        || artifact.statement_json != statement_json(manifest_bytes, expected_fingerprint)
    {
        return Err(ExportError::SignatureInvalid);
    }
    let signature_bytes =
        hex_decode(&artifact.signature_hex).map_err(|_| ExportError::SignatureInvalid)?;
    let signature = ed25519_dalek::Signature::from_slice(&signature_bytes)
        .map_err(|_| ExportError::SignatureInvalid)?;
    verifying_key
        .verify(artifact.statement_json.as_bytes(), &signature)
        .map_err(|_| ExportError::SignatureInvalid)
}

/// Verifies a T3 identity-bound signature and its exact statement binding.
///
/// # Errors
/// Returns [`ExportError::SignatureInvalid`] for a missing identity, bad statement, or bad
/// signature.
pub fn verify_manifest_signature_t3(
    manifest_bytes: &[u8],
    artifact: &SignedArtifact,
    verifying_key: &VerifyingKey,
) -> Result<(), ExportError> {
    let Some(identity) = artifact.identity.as_ref() else {
        return Err(ExportError::SignatureInvalid);
    };
    let expected_fingerprint = fingerprint(verifying_key);
    if identity.fingerprint != expected_fingerprint
        || artifact.fingerprint != expected_fingerprint
        || artifact.statement_json != statement_json_t3(manifest_bytes, identity)
    {
        return Err(ExportError::SignatureInvalid);
    }
    verify_ed25519_statement(
        &artifact.statement_json,
        &artifact.signature_hex,
        verifying_key,
    )
}

/// Verifies a detached signed statement without decrypting the package.
///
/// This is the post-mask envelope check: it proves the signer signed this exact statement,
/// independent of the ciphertext content.
///
/// # Errors
/// Returns [`ExportError::SignatureInvalid`] on a fingerprint or Ed25519 mismatch.
pub fn verify_signed_statement(
    artifact: &SignedArtifact,
    verifying_key: &VerifyingKey,
) -> Result<(), ExportError> {
    let expected = fingerprint(verifying_key);
    if artifact.fingerprint != expected
        || artifact
            .identity
            .as_ref()
            .is_some_and(|identity| identity.fingerprint != expected)
    {
        return Err(ExportError::SignatureInvalid);
    }
    verify_ed25519_statement(
        &artifact.statement_json,
        &artifact.signature_hex,
        verifying_key,
    )
}

/// Verifies a legacy or T3 artifact.
///
/// # Errors
/// Returns [`ExportError::SignatureInvalid`] when neither form matches.
pub fn verify_manifest_signature_any(
    manifest_bytes: &[u8],
    artifact: &SignedArtifact,
    verifying_key: &VerifyingKey,
) -> Result<(), ExportError> {
    if artifact.identity.is_some() {
        verify_manifest_signature_t3(manifest_bytes, artifact, verifying_key)
    } else {
        verify_manifest_signature(manifest_bytes, artifact, verifying_key)
    }
}

fn verify_ed25519_statement(
    statement_json: &str,
    signature_hex: &str,
    verifying_key: &VerifyingKey,
) -> Result<(), ExportError> {
    let signature_bytes = hex_decode(signature_hex).map_err(|_| ExportError::SignatureInvalid)?;
    let signature = ed25519_dalek::Signature::from_slice(&signature_bytes)
        .map_err(|_| ExportError::SignatureInvalid)?;
    verifying_key
        .verify(statement_json.as_bytes(), &signature)
        .map_err(|_| ExportError::SignatureInvalid)
}

/// Returns the SHA-256 fingerprint of an Ed25519 public key.
#[must_use]
pub fn fingerprint(key: &VerifyingKey) -> [u8; 32] {
    sha256_digest(&key.to_bytes())
}

/// Checks that a PDF is static (no active content markers).
#[must_use]
pub fn is_static_pdf(bytes: &[u8]) -> bool {
    bytes.starts_with(b"%PDF-")
        && bytes.windows(5).any(|window| window == b"%%EOF")
        && !PDF_ACTIVE_MARKERS
            .iter()
            .any(|marker| bytes.windows(marker.len()).any(|window| window == *marker))
}

/// Checks preview and published digests.
///
/// # Errors
/// Returns [`ExportError::PreviewMismatch`] on mismatch.
pub fn verify_preview(preview: [u8; 32], published: [u8; 32]) -> Result<(), ExportError> {
    if preview == published {
        Ok(())
    } else {
        Err(ExportError::PreviewMismatch)
    }
}

/// Checks published bytes against a readback digest.
///
/// # Errors
/// Returns [`ExportError::HashMismatch`] on mismatch.
pub fn verify_reread(expected: [u8; 32], actual: [u8; 32]) -> Result<(), ExportError> {
    if expected == actual {
        Ok(())
    } else {
        Err(ExportError::HashMismatch)
    }
}

/// T1.1 reader mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReaderMode {
    /// Local A consultation.
    LocalA,
    /// External secret mode.
    ExternalSecret,
    /// External X25519 mode.
    ExternalX25519,
    /// Present qualified tool.
    PresentTool,
    /// Assisted/deferred mode.
    AssistedDeferred,
    /// Historical offline verification.
    HistoricalOffline,
    /// Portable installation requested (forbidden).
    Portable,
}

/// Reader request.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReaderRequest {
    /// Reader mode.
    pub mode: ReaderMode,
    /// Whether the target OS/build is qualified.
    pub os_qualified: bool,
    /// Whether an auditor code was supplied (always forbidden).
    pub auditor_code_present: bool,
}

/// T1.1 axes, displayed separately.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReaderAxes {
    /// Integrity result.
    pub integrity: &'static str,
    /// Signature identity.
    pub identity: &'static str,
    /// Trust status.
    pub trust: &'static str,
    /// Time validity.
    pub time: &'static str,
    /// Freshness.
    pub freshness: &'static str,
    /// Disclosure/profile.
    pub disclosure: &'static str,
    /// Recipient binding (`UNBOUND` for `SECRET-SCRYPT-V1`).
    pub recipient_binding: String,
    /// Exact producer OS/build.
    pub os_build: String,
    /// Encryption profile label.
    pub encryption_profile: String,
}

/// Verifies a package and returns the T1.1 axes.
///
/// # Errors
/// Returns [`ExportError`] for unqualified OS, auditor code, portable mode, or package failure.
pub fn read_package(
    package: &ExportPackage,
    verifying_key: &VerifyingKey,
    encryption_key: &[u8; 32],
    nonce: &[u8; 12],
    request: ReaderRequest,
) -> Result<ReaderAxes, ExportError> {
    if !request.os_qualified {
        return Err(ExportError::UnqualifiedOs);
    }
    if request.auditor_code_present {
        return Err(ExportError::AuditorCodeForbidden);
    }
    if request.mode == ReaderMode::Portable {
        return Err(ExportError::PortableInstallForbidden);
    }
    verify_package(package, verifying_key, encryption_key, nonce)?;
    Ok(ReaderAxes {
        integrity: "VERIFIED",
        identity: "TEST_SOFTWARE",
        trust: "NOT_QUALIFIED",
        time: "NOT_VERIFIED",
        freshness: "UNKNOWN",
        disclosure: "CLEAR_REPORT",
        recipient_binding: "UNBOUND".to_owned(),
        os_build: "UNSPECIFIED".to_owned(),
        encryption_profile: "CLEAR".to_owned(),
    })
}

fn statement_json_t3(manifest_bytes: &[u8], identity: &SigningIdentity) -> String {
    statement_json_t3_with_context(manifest_bytes, identity, MANIFEST_CONTEXT)
}

fn statement_json_t3_with_context(
    manifest_bytes: &[u8],
    identity: &SigningIdentity,
    context: &str,
) -> String {
    statement_json_t3_with_object(manifest_bytes, identity, context, "manifest.json")
}

fn statement_json_t3_with_object(
    manifest_bytes: &[u8],
    identity: &SigningIdentity,
    context: &str,
    object_name: &str,
) -> String {
    let digest = sha256_digest(manifest_bytes);
    format!(
        "{{\"schema\":\"aak-signature-statement-v2\",\"context\":\"{context}\",\"object_name\":\"{object_name}\",\"object_sha256\":\"{}\",\"object_size_bytes\":{},\"signing_key_fingerprint\":\"{}\",\"signing_profile\":\"{}\",\"trust_domain\":\"{}\",\"sequence\":{},\"issued_at_utc_s\":{},\"expires_at_utc_s\":{},\"trust_until_utc_s\":{}}}",
        hex_encode(&digest),
        manifest_bytes.len(),
        hex_encode(&identity.fingerprint),
        identity.profile.label(),
        identity.domain.label(),
        identity.sequence,
        identity.issued_at_utc_s,
        identity.expires_at_utc_s,
        identity.trust_until_utc_s
    )
}

fn statement_json(manifest_bytes: &[u8], fingerprint: [u8; 32]) -> String {
    let digest = sha256_digest(manifest_bytes);
    format!(
        "{{\"schema\":\"aak-signature-statement-v1\",\"context\":\"{MANIFEST_CONTEXT}\",\"object_name\":\"manifest.json\",\"object_sha256\":\"{}\",\"object_size_bytes\":{},\"signing_key_fingerprint\":\"{}\",\"signature_profile\":\"{SIGNATURE_PROFILE}\"}}",
        hex_encode(&digest),
        manifest_bytes.len(),
        hex_encode(&fingerprint)
    )
}

fn contains_secret(bytes: &[u8]) -> bool {
    SECRET_MARKERS
        .iter()
        .any(|marker| bytes.windows(marker.len()).any(|window| window == *marker))
}

fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out
}

fn pdf_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
        .replace(['\r', '\n'], " ")
}

/// One section of the human-readable report PDF.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PdfSection {
    /// Section heading.
    pub title: String,
    /// Section lines (already human-readable).
    pub lines: Vec<String>,
}

/// Renders a deterministic multi-page PDF 1.7 report with a static, Helvetica-only layout.
///
/// The JSON SHA-256 is printed on every first page; no active content is emitted.
#[must_use]
pub fn render_report_pdf(
    title: &str,
    sections: &[PdfSection],
    report_json_sha256: &[u8; 32],
) -> Vec<u8> {
    const LINES_PER_PAGE: usize = 48;
    let mut pages: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let hash_line = format!(
        "Empreinte SHA-256 du JSON : {}",
        hex_encode(report_json_sha256)
    );
    current.push(title.to_owned());
    current.push(hash_line.clone());
    for section in sections {
        let heading = section.title.to_ascii_uppercase();
        let mut block = vec![String::new(), heading];
        for line in &section.lines {
            for wrapped in wrap_text(line, 92) {
                block.push(wrapped);
            }
        }
        for line in block {
            if current.len() >= LINES_PER_PAGE {
                pages.push(std::mem::take(&mut current));
            }
            current.push(line);
        }
    }
    if !current.is_empty() {
        pages.push(current);
    }
    if pages.is_empty() {
        pages.push(vec![title.to_owned(), hash_line]);
    }

    let page_count = pages.len();
    let object_count = 3 + page_count * 2;
    let mut objects = Vec::with_capacity(object_count);
    objects.push("<< /Type /Catalog /Pages 2 0 R >>".to_owned());
    let kids = (0..page_count)
        .map(|index| format!("{} 0 R", 4 + index * 2))
        .collect::<Vec<_>>()
        .join(" ");
    objects.push(format!(
        "<< /Type /Pages /Kids [{kids}] /Count {page_count} >>"
    ));
    objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned());
    for (page_index, lines) in pages.iter().enumerate() {
        let content_id = 5 + page_index * 2;
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {content_id} 0 R >>"
        ));
        let mut content = String::from("BT /F1 10 Tf 50 750 Td ");
        for (line_index, line) in lines.iter().enumerate() {
            if line_index > 0 {
                content.push_str("0 -14 Td ");
            }
            content.push('(');
            content.push_str(&pdf_escape(line));
            content.push_str(") Tj ");
        }
        content.push_str("ET");
        objects.push(format!(
            "<< /Length {} >>\nstream\n{}\nendstream",
            content.len(),
            content
        ));
    }

    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::with_capacity(object_count);
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{}\nendobj\n", index + 1, object));
    }
    let xref_offset = out.len();
    out.push_str(&format!(
        "xref\n0 {}\n0000000000 65535 f \n",
        object_count + 1
    ));
    for offset in offsets {
        out.push_str(&format!("{offset:010} 00000 n \n"));
    }
    out.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
        object_count + 1
    ));
    out.into_bytes()
}

fn wrap_text(value: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in value.split_whitespace() {
        if !current.is_empty() && current.len() + 1 + word.len() > max_chars {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}
