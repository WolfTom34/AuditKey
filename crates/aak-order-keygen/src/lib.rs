//! AAK order protection key generation and recovery bundle.
//!
//! This crate owns the client-side X25519 identity format used by the desktop helper and
//! the browser/WASM path. It never talks to the network and never writes a private key in
//! clear: the identity is stored encrypted by a generated password, and only the public
//! key and encrypted identity leave the client.

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use age::secrecy::{ExposeSecret, SecretString};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use serde::Serialize;
use zeroize::{Zeroize, Zeroizing};

/// Recovery document schema.
pub const RECOVERY_SCHEMA: &str = "AAK-ORDER-RECOVERY-V1";
/// Default recovery file name.
pub const RECOVERY_FILE: &str = "recovery.json";
/// Default encrypted identity file name.
pub const IDENTITY_FILE: &str = "order-identity.age";
/// Default public recipient file name.
pub const PUBLIC_KEY_FILE: &str = "order-public.age";

/// Instructions embedded in the recovery document.
pub const RECOVERY_INSTRUCTIONS: &str = "Conservez ce fichier hors de la Clé A. Toute personne qui le possède peut lire la commande. Sans lui, la commande est illisible.";

/// Errors returned by the order key generator.
#[derive(Debug, thiserror::Error)]
pub enum OrderKeygenError {
    /// age encryption failed.
    #[error("age encryption failed: {0}")]
    Encrypt(#[from] age::EncryptError),
    /// age decryption failed.
    #[error("age decryption failed: {0}")]
    Decrypt(#[from] age::DecryptError),
    /// Public key is not a valid age X25519 recipient.
    #[error("invalid X25519 public key")]
    InvalidPublicKey,
    /// Identity is not a valid age X25519 identity.
    #[error("invalid X25519 identity")]
    InvalidIdentity,
    /// Password is empty or too short for identity encryption.
    #[error("invalid password")]
    InvalidPassword,
    /// Order identifier contains unsafe characters.
    #[error("invalid order id")]
    InvalidOrderId,
    /// Random generation failed.
    #[error("random generation failed")]
    Random,
    /// System clock is before the Unix epoch.
    #[error("system clock is before the Unix epoch")]
    Clock,
    /// I/O failure.
    #[error("I/O failure: {0}")]
    Io(#[from] std::io::Error),
    /// JSON serialization failure.
    #[error("JSON failure: {0}")]
    Json(#[from] serde_json::Error),
    /// Order payload exceeds the 1 MiB CLI limit.
    #[error("payload exceeds the 1 MiB limit")]
    PayloadTooLarge,
    /// CLI usage error.
    #[error("usage: aak-order-keygen generate --order-id <id> [--out <dir>]")]
    Usage,
}

/// Generated order key material.
///
/// The password is wrapped in [`Zeroizing`] and is cleared when the value is dropped. The
/// private identity itself is dropped after the encrypted identity is produced.
pub struct GeneratedOrderKey {
    /// age X25519 public recipient (`age1…`).
    pub public_key: String,
    /// Generated command password (43 base64url characters).
    pub password: Zeroizing<String>,
    /// age passphrase-encrypted identity (binary).
    pub encrypted_identity: Vec<u8>,
}

impl fmt::Debug for GeneratedOrderKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GeneratedOrderKey")
            .field("public_key", &self.public_key)
            .field("password", &"<redacted>")
            .field("encrypted_identity_len", &self.encrypted_identity.len())
            .finish()
    }
}

/// Paths written by [`write_recovery_bundle`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RecoveryPaths {
    /// Public recipient file.
    pub public_key: PathBuf,
    /// Encrypted identity file.
    pub identity: PathBuf,
    /// Recovery document.
    pub recovery: PathBuf,
}

/// Generates a fresh X25519 identity, a 43-character password, and the encrypted identity.
///
/// # Errors
/// Returns [`OrderKeygenError`] if randomness, encryption, or password generation fails.
pub fn generate_order_key() -> Result<GeneratedOrderKey, OrderKeygenError> {
    let identity = age::x25519::Identity::generate();
    let public_key = identity.to_public().to_string();
    let password = generate_password()?;
    let encrypted_identity = encrypt_identity_with_password(&identity, password.as_str())?;
    Ok(GeneratedOrderKey {
        public_key,
        password,
        encrypted_identity,
    })
}

/// Generates a 32-byte CSPRNG password encoded as 43 base64url characters.
///
/// # Errors
/// Returns [`OrderKeygenError::Random`] when the operating system RNG fails.
pub fn generate_password() -> Result<Zeroizing<String>, OrderKeygenError> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| OrderKeygenError::Random)?;
    let encoded = URL_SAFE_NO_PAD.encode(bytes);
    bytes.zeroize();
    Ok(Zeroizing::new(encoded))
}

/// Encrypts an X25519 identity with the command password (age scrypt).
///
/// # Errors
/// Returns [`OrderKeygenError::InvalidPassword`] for a password shorter than 16 bytes, or
/// [`OrderKeygenError::Encrypt`] when age fails.
pub fn encrypt_identity_with_password(
    identity: &age::x25519::Identity,
    password: &str,
) -> Result<Vec<u8>, OrderKeygenError> {
    if password.len() < 16 {
        return Err(OrderKeygenError::InvalidPassword);
    }
    let recipient = age::scrypt::Recipient::new(SecretString::from(password.to_owned()));
    let secret = identity.to_string();
    Ok(age::encrypt(&recipient, secret.expose_secret().as_bytes())?)
}

/// Decrypts an age passphrase-encrypted identity.
///
/// # Errors
/// Returns [`OrderKeygenError::Decrypt`] for a wrong password or corrupted ciphertext, and
/// [`OrderKeygenError::InvalidIdentity`] when the plaintext is not a valid X25519 identity.
pub fn decrypt_identity_with_password(
    ciphertext: &[u8],
    password: &str,
) -> Result<age::x25519::Identity, OrderKeygenError> {
    if password.is_empty() {
        return Err(OrderKeygenError::InvalidPassword);
    }
    let identity = age::scrypt::Identity::new(SecretString::from(password.to_owned()));
    let plaintext = Zeroizing::new(age::decrypt(&identity, ciphertext)?);
    let text =
        std::str::from_utf8(plaintext.as_slice()).map_err(|_| OrderKeygenError::InvalidIdentity)?;
    text.trim()
        .parse::<age::x25519::Identity>()
        .map_err(|_| OrderKeygenError::InvalidIdentity)
}

/// Encrypts an order payload to an age X25519 public key.
///
/// # Errors
/// Returns [`OrderKeygenError::InvalidPublicKey`] for a malformed recipient, or
/// [`OrderKeygenError::Encrypt`] when age fails.
pub fn encrypt_order_for_public_key(
    public_key: &str,
    payload: &[u8],
) -> Result<Vec<u8>, OrderKeygenError> {
    let recipient = public_key
        .trim()
        .parse::<age::x25519::Recipient>()
        .map_err(|_| OrderKeygenError::InvalidPublicKey)?;
    Ok(age::encrypt(&recipient, payload)?)
}

/// Decrypts an order payload with an X25519 identity.
///
/// The caller owns the returned plaintext and must zeroize it after use.
///
/// # Errors
/// Returns [`OrderKeygenError::Decrypt`] when the identity cannot decrypt the payload.
pub fn decrypt_order_with_identity(
    identity: &age::x25519::Identity,
    ciphertext: &[u8],
) -> Result<Vec<u8>, OrderKeygenError> {
    Ok(age::decrypt(identity, ciphertext)?)
}

/// Returns the base64 standard encoding of the encrypted identity.
#[must_use]
pub fn encrypted_identity_base64(key: &GeneratedOrderKey) -> String {
    STANDARD.encode(&key.encrypted_identity)
}

/// Builds the clear `recovery.json` document.
///
/// The document intentionally contains the generated password so a novice client can
/// recover the order. It is therefore a secret: callers must store it with `0600`
/// permissions, away from the Clé A.
///
/// # Errors
/// Returns [`OrderKeygenError::InvalidOrderId`] for an unsafe order id, or
/// [`OrderKeygenError::Json`] / [`OrderKeygenError::Clock`] on serialization failure.
pub fn recovery_json(
    order_id: &str,
    key: &GeneratedOrderKey,
) -> Result<Zeroizing<String>, OrderKeygenError> {
    if !is_safe_order_id(order_id) {
        return Err(OrderKeygenError::InvalidOrderId);
    }
    let document = RecoveryDocument {
        schema: RECOVERY_SCHEMA,
        order_id,
        created_at_utc_s: now_utc_s()?,
        public_key: &key.public_key,
        password: key.password.as_str(),
        encrypted_identity_b64: encrypted_identity_base64(key),
        helper_version: env!("CARGO_PKG_VERSION"),
        instructions: RECOVERY_INSTRUCTIONS,
    };
    let json = serde_json::to_string_pretty(&document)?;
    Ok(Zeroizing::new(json))
}

/// Writes `order-public.age`, `order-identity.age`, and `recovery.json` into `directory`.
///
/// Private files are created with `0600` permissions on Unix.
///
/// # Errors
/// Returns [`OrderKeygenError::InvalidOrderId`], [`OrderKeygenError::Io`], or
/// [`OrderKeygenError::Json`] on failure.
pub fn write_recovery_bundle(
    directory: &Path,
    order_id: &str,
    key: &GeneratedOrderKey,
) -> Result<RecoveryPaths, OrderKeygenError> {
    if !is_safe_order_id(order_id) {
        return Err(OrderKeygenError::InvalidOrderId);
    }
    fs::create_dir_all(directory)?;
    let public_key = directory.join(PUBLIC_KEY_FILE);
    let identity = directory.join(IDENTITY_FILE);
    let recovery = directory.join(RECOVERY_FILE);

    fs::write(&public_key, format!("{}\n", key.public_key))?;
    set_public_permissions(&public_key)?;
    write_private(&identity, &key.encrypted_identity)?;
    let json = recovery_json(order_id, key)?;
    write_private(&recovery, json.as_bytes())?;

    Ok(RecoveryPaths {
        public_key,
        identity,
        recovery,
    })
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<(), OrderKeygenError> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    Ok(())
}

fn set_public_permissions(path: &Path) -> Result<(), OrderKeygenError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o644))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

fn now_utc_s() -> Result<u64, OrderKeygenError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|_| OrderKeygenError::Clock)
}

/// Returns whether an order identifier is safe for a recovery file and directory name.
///
/// Allowed: ASCII alphanumeric, `-`, `_`, `.`, 1–128 bytes, no surrounding whitespace.
#[must_use]
pub fn is_safe_order_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.trim() == value
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecoveryDocument<'a> {
    schema: &'a str,
    order_id: &'a str,
    created_at_utc_s: u64,
    public_key: &'a str,
    password: &'a str,
    encrypted_identity_b64: String,
    helper_version: &'a str,
    instructions: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_directory(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "aak-order-keygen-{label}-{}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn generated_key_round_trips_through_the_password() {
        let key = generate_order_key().expect("generate");
        assert_eq!(key.password.len(), 43);
        assert!(key.public_key.starts_with("age1"));

        let identity =
            decrypt_identity_with_password(&key.encrypted_identity, key.password.as_str())
                .expect("decrypt identity");
        assert_eq!(identity.to_public().to_string(), key.public_key);
    }

    #[test]
    fn wrong_password_is_rejected() {
        let key = generate_order_key().expect("generate");
        let wrong = "wrong-password-0000000000000000000000000000";
        assert!(decrypt_identity_with_password(&key.encrypted_identity, wrong).is_err());
    }

    #[test]
    fn order_payload_round_trips() {
        let key = generate_order_key().expect("generate");
        let payload = br#"{"schema":"AAK-ORDER-V1","order_id":"ORDER-1"}"#;
        let ciphertext = encrypt_order_for_public_key(&key.public_key, payload).expect("encrypt");
        let identity =
            decrypt_identity_with_password(&key.encrypted_identity, key.password.as_str())
                .expect("identity");
        let plaintext = decrypt_order_with_identity(&identity, &ciphertext).expect("decrypt");
        assert_eq!(plaintext, payload);
    }

    #[test]
    fn recovery_document_contains_no_private_key() {
        let key = generate_order_key().expect("generate");
        let json = recovery_json("ORDER-1", &key).expect("recovery");
        let value: serde_json::Value = serde_json::from_str(&json).expect("json");

        assert_eq!(value["schema"], RECOVERY_SCHEMA);
        assert_eq!(value["orderId"], "ORDER-1");
        assert_eq!(value["publicKey"], key.public_key);
        assert_eq!(value["password"], key.password.as_str());
        assert_eq!(value["helperVersion"], env!("CARGO_PKG_VERSION"));
        assert!(!json.contains("AGE-SECRET-KEY"));

        let encoded = value["encryptedIdentityB64"]
            .as_str()
            .expect("encrypted identity");
        let ciphertext = STANDARD.decode(encoded).expect("base64");
        let identity =
            decrypt_identity_with_password(&ciphertext, key.password.as_str()).expect("identity");
        assert_eq!(identity.to_public().to_string(), key.public_key);
    }

    #[test]
    fn recovery_bundle_files_have_restricted_permissions() {
        let key = generate_order_key().expect("generate");
        let directory = temp_directory("bundle");
        let paths = write_recovery_bundle(&directory, "ORDER-1", &key).expect("bundle");

        assert!(paths.public_key.is_file());
        assert!(paths.identity.is_file());
        assert!(paths.recovery.is_file());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&paths.identity)
                    .expect("identity metadata")
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
            assert_eq!(
                fs::metadata(&paths.recovery)
                    .expect("recovery metadata")
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
            assert_eq!(
                fs::metadata(&paths.public_key)
                    .expect("public metadata")
                    .permissions()
                    .mode()
                    & 0o777,
                0o644
            );
        }

        fs::remove_dir_all(&directory).expect("cleanup");
    }

    #[test]
    fn unsafe_order_ids_are_rejected() {
        let key = generate_order_key().expect("generate");
        for order_id in ["", "bad id", "../escape", "a/b"] {
            assert!(matches!(
                recovery_json(order_id, &key),
                Err(OrderKeygenError::InvalidOrderId)
            ));
        }
    }

    #[test]
    fn malformed_public_keys_are_rejected() {
        assert!(matches!(
            encrypt_order_for_public_key("not-a-key", b"payload"),
            Err(OrderKeygenError::InvalidPublicKey)
        ));
    }
}
