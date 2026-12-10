//! Real age v1 delivery profiles: X25519 recipient and scrypt passphrase.
//!
//! Both profiles produce standard age v1 binary files. The X25519 profile is the laboratory
//! default for E4; the scrypt profile uses the Export v2 parameters (N=2^18, r=8, p=1) and remains
//! available for the secret-remittance mode. No clear fallback is accepted.

use crate::{
    sign_manifest, sign_manifest_with_authority, CiphertextDescriptor, ExportError, ExportManifest,
    ExportPackage, ReaderAxes, ReaderMode, ReaderRequest, RecipientIdentity, SignedArtifact,
    SigningAuthority, TrustStore,
};
use age::secrecy::SecretString;
use std::io::{Read, Write};

/// X25519 age profile label.
pub const X25519_PROFILE: &str = "PK-X25519-V1";
/// Scrypt age profile label.
pub const SCRYPT_PROFILE: &str = "SECRET-SCRYPT-V1";
/// Export v2 scrypt work factor (`N = 2^18`).
pub const SCRYPT_LOG_N: u8 = 18;

/// Re-exported age X25519 types for callers that construct recipients/identities.
pub use age::x25519;

/// Derives a deterministic TEST X25519 identity from a 32-byte seed.
///
/// # Errors
/// Returns [`ExportError::InvalidSeed`] if the seed cannot be encoded as an age secret key.
pub fn identity_from_seed(seed: &[u8; 32]) -> Result<x25519::Identity, ExportError> {
    let hrp = bech32::Hrp::parse("age-secret-key-").map_err(|_| ExportError::InvalidSeed)?;
    let encoded =
        bech32::encode_lower::<bech32::Bech32>(hrp, seed).map_err(|_| ExportError::InvalidSeed)?;
    encoded
        .to_uppercase()
        .parse::<x25519::Identity>()
        .map_err(|_| ExportError::InvalidSeed)
}

pub(crate) fn encrypt_age(
    plaintext: &[u8],
    recipient: &dyn age::Recipient,
) -> Result<Vec<u8>, ExportError> {
    let encryptor = age::Encryptor::with_recipients(std::iter::once(recipient))
        .map_err(|_| ExportError::EncryptionFailed)?;
    let mut ciphertext = Vec::new();
    let mut writer = encryptor
        .wrap_output(&mut ciphertext)
        .map_err(|_| ExportError::EncryptionFailed)?;
    writer
        .write_all(plaintext)
        .map_err(|_| ExportError::EncryptionFailed)?;
    writer.finish().map_err(|_| ExportError::EncryptionFailed)?;
    Ok(ciphertext)
}

pub(crate) fn decrypt_age(
    ciphertext: &[u8],
    identity: &dyn age::Identity,
) -> Result<Vec<u8>, ExportError> {
    let decryptor =
        age::Decryptor::new_buffered(ciphertext).map_err(|_| ExportError::DecryptionFailed)?;
    let mut reader = decryptor
        .decrypt(std::iter::once(identity))
        .map_err(|_| ExportError::DecryptionFailed)?;
    let mut plaintext = Vec::new();
    reader
        .read_to_end(&mut plaintext)
        .map_err(|_| ExportError::DecryptionFailed)?;
    Ok(plaintext)
}

fn descriptor(
    manifest: &ExportManifest,
    signature: &SignedArtifact,
    ciphertext: &[u8],
    profile: &str,
) -> CiphertextDescriptor {
    CiphertextDescriptor {
        opaque_id: "export-test-1".to_owned(),
        manifest_digest: manifest.digest(),
        profile: profile.to_owned(),
        ciphertext_sha256: aak_ports::sha256_digest(ciphertext),
        size_bytes: u64::try_from(ciphertext.len()).unwrap_or(u64::MAX),
        signing_fingerprint: signature.fingerprint,
        recipient_binding: "UNBOUND".to_owned(),
        os_build: "TEST_UNSPECIFIED".to_owned(),
    }
}

/// Builds an age X25519 package.
///
/// # Errors
/// Returns [`ExportError`] for an empty manifest or encryption failure.
pub fn build_package_x25519(
    manifest: &ExportManifest,
    signing_key: &crate::SigningKey,
    recipient: &x25519::Recipient,
) -> Result<ExportPackage, ExportError> {
    if manifest.entries.is_empty() {
        return Err(ExportError::EmptyPackage);
    }
    let manifest_json = manifest.json();
    let signature = sign_manifest(manifest_json.as_bytes(), signing_key);
    let ciphertext = encrypt_age(manifest_json.as_bytes(), recipient)?;
    Ok(ExportPackage {
        manifest_digest: manifest.digest(),
        descriptor: descriptor(manifest, &signature, &ciphertext, X25519_PROFILE),
        signature,
        ciphertext,
        recipient: None,
    })
}

/// Builds a T3 identity-bound age X25519 package.
///
/// # Errors
/// Returns [`ExportError`] for an empty manifest, unavailable authority, invalid recipient binding,
/// or encryption failure.
pub fn build_package_x25519_t3(
    manifest: &ExportManifest,
    authority: &dyn SigningAuthority,
    recipient: &x25519::Recipient,
    recipient_identity: Option<&RecipientIdentity>,
) -> Result<ExportPackage, ExportError> {
    if manifest.entries.is_empty() {
        return Err(ExportError::EmptyPackage);
    }
    if let Some(identity) = recipient_identity {
        identity
            .validate_binding()
            .map_err(|_| ExportError::TrustRejected)?;
    }
    let manifest_json = manifest.json();
    let signature = sign_manifest_with_authority(manifest_json.as_bytes(), authority)
        .map_err(|_| ExportError::TrustRejected)?;
    let ciphertext = encrypt_age(manifest_json.as_bytes(), recipient)?;
    Ok(ExportPackage {
        manifest_digest: manifest.digest(),
        descriptor: descriptor(manifest, &signature, &ciphertext, X25519_PROFILE),
        signature,
        ciphertext,
        recipient: recipient_identity.cloned(),
    })
}

/// Reads a T3 identity-bound age X25519 package and returns separate T1.1 axes.
///
/// # Errors
/// Returns [`ExportError`] for reader policy, package failure, invalid recipient binding, or a
/// missing T3 identity.
pub fn read_package_x25519_t3(
    package: &ExportPackage,
    verifying_key: &ed25519_dalek::VerifyingKey,
    identity: &x25519::Identity,
    trust_store: &TrustStore,
    now_utc_s: u64,
    request: ReaderRequest,
) -> Result<ReaderAxes, ExportError> {
    let _ = reader_axes(request)?;
    if let Some(recipient) = package.recipient.as_ref() {
        recipient
            .validate_binding()
            .map_err(|_| ExportError::TrustRejected)?;
    }
    verify_package_x25519(package, verifying_key, identity)?;
    let signer = package
        .signature
        .identity
        .as_ref()
        .ok_or(ExportError::TrustRejected)?;
    let assessment = trust_store.assess(signer, now_utc_s);
    Ok(ReaderAxes {
        integrity: "VERIFIED",
        identity: assessment.identity,
        trust: assessment.trust,
        time: assessment.time,
        freshness: assessment.freshness,
        disclosure: "CLEAR_REPORT",
        recipient_binding: package.descriptor.recipient_binding.clone(),
        os_build: package.descriptor.os_build.clone(),
        encryption_profile: package.descriptor.profile.clone(),
    })
}

/// Builds an age scrypt package with the Export v2 work factor.
///
/// # Errors
/// Returns [`ExportError`] for an empty manifest, empty passphrase, or encryption failure.
pub fn build_package_scrypt(
    manifest: &ExportManifest,
    signing_key: &crate::SigningKey,
    passphrase: &str,
) -> Result<ExportPackage, ExportError> {
    if manifest.entries.is_empty() || passphrase.trim().is_empty() {
        return Err(ExportError::EmptyPackage);
    }
    let manifest_json = manifest.json();
    let signature = sign_manifest(manifest_json.as_bytes(), signing_key);
    let mut recipient = age::scrypt::Recipient::new(SecretString::from(passphrase.to_owned()));
    recipient.set_work_factor(SCRYPT_LOG_N);
    let ciphertext = encrypt_age(manifest_json.as_bytes(), &recipient)?;
    Ok(ExportPackage {
        manifest_digest: manifest.digest(),
        descriptor: descriptor(manifest, &signature, &ciphertext, SCRYPT_PROFILE),
        signature,
        ciphertext,
        recipient: None,
    })
}

fn verify_package_with(
    package: &ExportPackage,
    verifying_key: &ed25519_dalek::VerifyingKey,
    profile: &str,
    decrypt: impl Fn(&[u8]) -> Result<Vec<u8>, ExportError>,
) -> Result<Vec<u8>, ExportError> {
    if package.descriptor.profile != profile {
        return Err(ExportError::ProfileMismatch);
    }
    if package.descriptor.ciphertext_sha256 != aak_ports::sha256_digest(&package.ciphertext) {
        return Err(ExportError::HashMismatch);
    }
    let plaintext = decrypt(&package.ciphertext)?;
    if aak_ports::sha256_digest(&plaintext) != package.manifest_digest {
        return Err(ExportError::HashMismatch);
    }
    crate::verify_manifest_signature_any(&plaintext, &package.signature, verifying_key)?;
    Ok(plaintext)
}

/// Verifies an age X25519 package and returns the manifest bytes.
///
/// # Errors
/// Returns [`ExportError`] for profile/hash/decryption/signature failure.
pub fn verify_package_x25519(
    package: &ExportPackage,
    verifying_key: &ed25519_dalek::VerifyingKey,
    identity: &x25519::Identity,
) -> Result<Vec<u8>, ExportError> {
    verify_package_with(package, verifying_key, X25519_PROFILE, |ciphertext| {
        decrypt_age(ciphertext, identity)
    })
}

/// Verifies an age scrypt package and returns the manifest bytes.
///
/// # Errors
/// Returns [`ExportError`] for profile/hash/decryption/signature failure.
pub fn verify_package_scrypt(
    package: &ExportPackage,
    verifying_key: &ed25519_dalek::VerifyingKey,
    passphrase: &str,
) -> Result<Vec<u8>, ExportError> {
    let mut identity = age::scrypt::Identity::new(SecretString::from(passphrase.to_owned()));
    identity.set_max_work_factor(SCRYPT_LOG_N);
    verify_package_with(package, verifying_key, SCRYPT_PROFILE, |ciphertext| {
        decrypt_age(ciphertext, &identity)
    })
}

fn reader_axes(request: ReaderRequest) -> Result<ReaderAxes, ExportError> {
    if !request.os_qualified {
        return Err(ExportError::UnqualifiedOs);
    }
    if request.auditor_code_present {
        return Err(ExportError::AuditorCodeForbidden);
    }
    if request.mode == ReaderMode::Portable {
        return Err(ExportError::PortableInstallForbidden);
    }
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

/// Reads an age X25519 package and returns the T1.1 axes.
///
/// # Errors
/// Returns [`ExportError`] for reader policy or package failures.
pub fn read_package_x25519(
    package: &ExportPackage,
    verifying_key: &ed25519_dalek::VerifyingKey,
    identity: &x25519::Identity,
    request: ReaderRequest,
) -> Result<ReaderAxes, ExportError> {
    verify_package_x25519(package, verifying_key, identity)?;
    reader_axes(request)
}

/// Builds the production `SECRET-SCRYPT-V1` package with an organisation authority.
///
/// # Errors
/// Returns [`ExportError`] for an empty manifest/passphrase, authority failure, or encryption
/// failure.
pub fn build_package_scrypt_t3(
    manifest: &ExportManifest,
    authority: &dyn SigningAuthority,
    passphrase: &str,
    os_build: &str,
) -> Result<ExportPackage, ExportError> {
    if manifest.entries.is_empty() || passphrase.trim().is_empty() || os_build.trim().is_empty() {
        return Err(ExportError::EmptyPackage);
    }
    let manifest_json = manifest.json();
    let signature = sign_manifest_with_authority(manifest_json.as_bytes(), authority)
        .map_err(|_| ExportError::TrustRejected)?;
    let mut recipient = age::scrypt::Recipient::new(SecretString::from(passphrase.to_owned()));
    recipient.set_work_factor(SCRYPT_LOG_N);
    let ciphertext = encrypt_age(manifest_json.as_bytes(), &recipient)?;
    Ok(ExportPackage {
        manifest_digest: manifest.digest(),
        descriptor: CiphertextDescriptor {
            opaque_id: "export-test-1".to_owned(),
            manifest_digest: manifest.digest(),
            profile: SCRYPT_PROFILE.to_owned(),
            ciphertext_sha256: aak_ports::sha256_digest(&ciphertext),
            size_bytes: u64::try_from(ciphertext.len()).unwrap_or(u64::MAX),
            signing_fingerprint: signature.fingerprint,
            recipient_binding: "UNBOUND".to_owned(),
            os_build: os_build.to_owned(),
        },
        signature,
        ciphertext,
        recipient: None,
    })
}

/// Reads a production `SECRET-SCRYPT-V1` package and returns T1.1 axes.
///
/// # Errors
/// Returns [`ExportError`] for reader policy, profile mismatch, wrong secret, or trust refusal.
pub fn read_package_scrypt_t3(
    package: &ExportPackage,
    verifying_key: &ed25519_dalek::VerifyingKey,
    passphrase: &str,
    trust_store: &TrustStore,
    now_utc_s: u64,
    request: ReaderRequest,
) -> Result<ReaderAxes, ExportError> {
    let _ = reader_axes(request)?;
    if package.descriptor.profile != SCRYPT_PROFILE
        || package.descriptor.recipient_binding != "UNBOUND"
        || package.descriptor.os_build.trim().is_empty()
    {
        return Err(ExportError::ProfileMismatch);
    }
    verify_package_scrypt(package, verifying_key, passphrase)?;
    let signer = package
        .signature
        .identity
        .as_ref()
        .ok_or(ExportError::TrustRejected)?;
    let assessment = trust_store.assess(signer, now_utc_s);
    if !matches!(assessment.trust, "TRUSTED_TEST" | "TRUSTED") {
        return Err(ExportError::TrustRejected);
    }
    Ok(ReaderAxes {
        integrity: "VERIFIED",
        identity: assessment.identity,
        trust: assessment.trust,
        time: assessment.time,
        freshness: assessment.freshness,
        disclosure: "ENCRYPTED_SECRET",
        recipient_binding: package.descriptor.recipient_binding.clone(),
        os_build: package.descriptor.os_build.clone(),
        encryption_profile: package.descriptor.profile.clone(),
    })
}

/// Reads an age scrypt package and returns the T1.1 axes.
///
/// # Errors
/// Returns [`ExportError`] for reader policy or package failures.
pub fn read_package_scrypt(
    package: &ExportPackage,
    verifying_key: &ed25519_dalek::VerifyingKey,
    passphrase: &str,
    request: ReaderRequest,
) -> Result<ReaderAxes, ExportError> {
    verify_package_scrypt(package, verifying_key, passphrase)?;
    reader_axes(request)
}

/// Returns the passphrase as the 43-character base64url form used by Export v2.
#[must_use]
pub fn encode_passphrase(passphrase: &[u8; 32]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(43);
    let mut buffer: u32 = 0;
    let mut bits = 0u8;
    for byte in passphrase {
        buffer = (buffer << 8) | u32::from(*byte);
        bits += 8;
        while bits >= 6 {
            bits -= 6;
            out.push(char::from(ALPHABET[((buffer >> bits) & 0x3F) as usize]));
        }
    }
    if bits > 0 {
        out.push(char::from(
            ALPHABET[((buffer << (6 - bits)) & 0x3F) as usize],
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ExportCategory, SigningKey};

    fn manifest() -> ExportManifest {
        let mut manifest = ExportManifest::new(1, [0xAA; 32], [0xBB; 32]);
        manifest
            .add_file(
                "report.json",
                "application/json",
                ExportCategory::ReportJson,
                b"{\"schema\":\"AAK-REPORT-V1\"}",
            )
            .expect("json");
        manifest
    }

    fn signing_key() -> SigningKey {
        SigningKey::from_bytes(&[7u8; 32])
    }

    #[test]
    fn deterministic_identity_roundtrips_and_scrypt_passphrase_is_43_chars() {
        let identity = identity_from_seed(&[0x42; 32]).expect("identity");
        let public = identity.to_public();
        let parsed: x25519::Recipient = public.to_string().parse().expect("recipient");
        assert_eq!(parsed, public);
        let passphrase = encode_passphrase(&[0x42; 32]);
        assert_eq!(passphrase.len(), 43);
        assert!(!passphrase.contains('='));
        assert_eq!(encode_passphrase(&[0u8; 32]), "A".repeat(43));
    }

    #[test]
    fn production_scrypt_t3_is_unbound_and_requires_the_secret() {
        use crate::trust::{SoftwareTestSigningAuthority, TrustAnchor, TrustStore};
        let authority = SoftwareTestSigningAuthority::new(&[0x44; 32], 1_700_000_000, 1);
        let identity = authority.identity().expect("identity").clone();
        let mut trust = TrustStore::new();
        trust
            .install_anchor(TrustAnchor::from_identity(&identity), 1_700_000_000)
            .expect("anchor");
        let package = build_package_scrypt_t3(
            &manifest(),
            &authority,
            "Correct#Export#Passphrase#9",
            "macOS 27.2.1 (26B131)",
        )
        .expect("package");
        assert_eq!(package.descriptor.profile, SCRYPT_PROFILE);
        assert_eq!(package.descriptor.recipient_binding, "UNBOUND");
        assert_eq!(package.descriptor.os_build, "macOS 27.2.1 (26B131)");
        let request = ReaderRequest {
            mode: ReaderMode::ExternalSecret,
            os_qualified: true,
            auditor_code_present: false,
        };
        let axes = read_package_scrypt_t3(
            &package,
            &authority.verifying_key(),
            "Correct#Export#Passphrase#9",
            &trust,
            1_700_000_100,
            request,
        )
        .expect("read");
        assert_eq!(axes.disclosure, "ENCRYPTED_SECRET");
        assert_eq!(axes.trust, "TRUSTED_TEST");
        assert!(read_package_scrypt_t3(
            &package,
            &authority.verifying_key(),
            "Wrong#Export#Passphrase#9",
            &trust,
            1_700_000_100,
            request,
        )
        .is_err());
    }

    #[test]
    fn x25519_and_scrypt_packages_roundtrip_with_the_reader() {
        let identity = identity_from_seed(&[0x42; 32]).expect("identity");
        let package = build_package_x25519(&manifest(), &signing_key(), &identity.to_public())
            .expect("x25519 package");
        let manifest_bytes =
            verify_package_x25519(&package, &signing_key().verifying_key(), &identity)
                .expect("x25519 verify");
        assert_eq!(manifest_bytes, manifest().json().as_bytes());

        let passphrase = encode_passphrase(&[0x24; 32]);
        let package =
            build_package_scrypt(&manifest(), &signing_key(), &passphrase).expect("scrypt package");
        let manifest_bytes =
            verify_package_scrypt(&package, &signing_key().verifying_key(), &passphrase)
                .expect("scrypt verify");
        assert_eq!(manifest_bytes, manifest().json().as_bytes());
    }
}
