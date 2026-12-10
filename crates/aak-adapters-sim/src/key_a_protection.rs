//! Software protection of `Clé A` (EP-1..EP-5).
//!
//! The mission master key `MK` is random and wrapped by a passphrase-derived
//! `KEK = Argon2id(passphrase, salt, 64 MiB, t=3, p=1)` with XChaCha20-Poly1305. The wrapper
//! binds the mission identifiers and the exact Argon2 parameters as AEAD associated data.
//! HKDF-SHA256 derives `K_mac`, `K_enc`, `K_sign`, and `K_export` from `MK`.
//!
//! No key, passphrase, or derived subkey is ever written on the host filesystem: only the wrapped
//! `MK` envelope lives on `Clé A`. This module does not claim protection against a compromised
//! kernel or physical memory capture.

use aak_core::code_strength::{assess_code, CodeStrength};
use aak_ports::{AuditId, OperationalKeyAId};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305};
use hkdf::Hkdf;
use sha2::Sha256;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Envelope magic.
const MAGIC: &[u8; 8] = b"AAKKP001";
/// Current envelope version.
const VERSION: u8 = 1;
/// Header length before the AEAD ciphertext.
const HEADER_LEN: usize = 8 + 1 + 12 + 16 + 16 + 16 + 24;
/// Wrapped `MK` length (32 bytes + 16-byte tag).
const WRAPPED_MK_LEN: usize = 48;
/// Exact envelope length.
const ENVELOPE_LEN: usize = HEADER_LEN + WRAPPED_MK_LEN;
/// Domain-separated sealed payload magic.
const SEAL_MAGIC: &[u8; 8] = b"AAKSEAL1";
/// Maximum sealed domain length.
const MAX_DOMAIN_LEN: usize = 32;
/// Minimum passphrase length for `Clé A` (PR6 engineering baseline, assessed by
/// `CODE_STRENGTH_V1` in addition to this hard minimum).
pub const MIN_PASSPHRASE_LENGTH: usize = 16;

/// Argon2id costs persisted in the envelope.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyProtectionParams {
    /// Memory cost in KiB.
    pub m_cost_kib: u32,
    /// Iterations.
    pub t_cost: u32,
    /// Parallelism.
    pub p_cost: u32,
}

impl KeyProtectionParams {
    /// Production costs (`64 MiB`, `t=3`, `p=1`).
    pub const PRODUCTION: Self = Self {
        m_cost_kib: 65_536,
        t_cost: 3,
        p_cost: 1,
    };

    /// Low-cost parameters for unit/integration tests only.
    #[cfg(any(test, feature = "test-harness"))]
    pub const TEST: Self = Self {
        m_cost_kib: 4_096,
        t_cost: 1,
        p_cost: 1,
    };

    fn argon2(self) -> Result<Argon2<'static>, KeyProtectionError> {
        let params = Params::new(self.m_cost_kib, self.t_cost, self.p_cost, Some(32))
            .map_err(|_| KeyProtectionError::InvalidFormat)?;
        Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
    }
}

impl Default for KeyProtectionParams {
    fn default() -> Self {
        Self::PRODUCTION
    }
}

/// Persisted protection status.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyProtectionStatus {
    /// No envelope exists; a first initialization is legitimate.
    AbsentVerified,
    /// A well-formed envelope exists but the passphrase has not been supplied.
    Locked,
    /// The envelope is unreadable or malformed; never treated as absent.
    Unknown,
}

/// Deterministic passphrase assessment exposed to the UI.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PassphraseAssessment {
    /// Length in bytes.
    pub length: usize,
    /// `CODE_STRENGTH_V1` assessment.
    pub strength: CodeStrength,
    /// Configured minimum length.
    pub minimum_length: usize,
}

impl PassphraseAssessment {
    /// Whether the passphrase satisfies the configured policy.
    #[must_use]
    pub const fn accepted(self) -> bool {
        self.length >= self.minimum_length && self.strength.accepted()
    }
}

/// Protection failure.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum KeyProtectionError {
    /// No envelope exists.
    Absent,
    /// An envelope already exists; initialization never overwrites it.
    AlreadyInitialized,
    /// The passphrase is below the configured minimum or fails `CODE_STRENGTH_V1`.
    WeakPassphrase(PassphraseAssessment),
    /// Wrong passphrase or tampered envelope; the two are deliberately indistinguishable.
    WrongPassphraseOrCorrupt,
    /// The envelope header is malformed or belongs to another mission.
    InvalidFormat,
    /// Storage read/write/readback failed.
    Storage,
    /// The requested policy is unresolved in production.
    PolicyUnresolved,
}

impl fmt::Display for KeyProtectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Absent => "KEY_PROTECTION_ABSENT",
            Self::AlreadyInitialized => "KEY_PROTECTION_ALREADY_INITIALIZED",
            Self::WeakPassphrase(_) => "KEY_PROTECTION_WEAK_PASSPHRASE",
            Self::WrongPassphraseOrCorrupt => "KEY_PROTECTION_WRONG_PASSPHRASE_OR_CORRUPT",
            Self::InvalidFormat => "KEY_PROTECTION_INVALID_FORMAT",
            Self::Storage => "KEY_PROTECTION_STORAGE_FAILURE",
            Self::PolicyUnresolved => "KEY_PROTECTION_POLICY_UNRESOLVED",
        })
    }
}

/// Unlocked mission keys. Dropping the value zeroizes every key.
pub struct UnlockedKeyProtection {
    mk: Zeroizing<[u8; 32]>,
    k_mac: Zeroizing<[u8; 32]>,
    k_enc: Zeroizing<[u8; 32]>,
    k_sign: Zeroizing<[u8; 32]>,
    k_export: Zeroizing<[u8; 32]>,
    k_report: Zeroizing<[u8; 32]>,
}

impl fmt::Debug for UnlockedKeyProtection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<REDACTED_UNLOCKED_KEY_PROTECTION>")
    }
}

impl UnlockedKeyProtection {
    fn derive(mk: [u8; 32], audit_id: AuditId, key_a_id: OperationalKeyAId) -> Self {
        let mut salt = [0u8; 32];
        salt[..16].copy_from_slice(&audit_id.0);
        salt[16..].copy_from_slice(&key_a_id.0);
        let hkdf = Hkdf::<Sha256>::new(Some(&salt), &mk);
        let mut k_mac = Zeroizing::new([0u8; 32]);
        let mut k_enc = Zeroizing::new([0u8; 32]);
        let mut k_sign = Zeroizing::new([0u8; 32]);
        let mut k_export = Zeroizing::new([0u8; 32]);
        let mut k_report = Zeroizing::new([0u8; 32]);
        hkdf.expand(b"AAK-KMAC-V1", &mut *k_mac)
            .expect("fixed HKDF output length");
        hkdf.expand(b"AAK-KENC-V1", &mut *k_enc)
            .expect("fixed HKDF output length");
        hkdf.expand(b"AAK-KSIGN-V1", &mut *k_sign)
            .expect("fixed HKDF output length");
        hkdf.expand(b"AAK-KEXPORT-V1", &mut *k_export)
            .expect("fixed HKDF output length");
        hkdf.expand(b"AAK-KREPORT-V1", &mut *k_report)
            .expect("fixed HKDF output length");
        Self {
            mk: Zeroizing::new(mk),
            k_mac,
            k_enc,
            k_sign,
            k_export,
            k_report,
        }
    }

    /// `K_mac` for credential and anchor MACs.
    #[must_use]
    pub fn k_mac(&self) -> &[u8; 32] {
        &self.k_mac
    }

    /// `K_enc` for local envelopes (including `K_time`).
    #[must_use]
    pub fn k_enc(&self) -> &[u8; 32] {
        &self.k_enc
    }

    /// `K_sign` for local signatures.
    #[must_use]
    pub fn k_sign(&self) -> &[u8; 32] {
        &self.k_sign
    }

    /// `K_export` for the export signing-key vault.
    #[must_use]
    pub fn k_export(&self) -> &[u8; 32] {
        &self.k_export
    }

    /// `K_report` for the internal U11 report package.
    #[must_use]
    pub fn k_report(&self) -> &[u8; 32] {
        &self.k_report
    }

    /// Seals a bounded payload under `K_enc` with a fresh nonce.
    ///
    /// # Errors
    /// Returns [`KeyProtectionError::InvalidFormat`] for an empty/oversized domain.
    pub fn seal_bytes(
        &self,
        domain: &[u8],
        plaintext: &[u8],
    ) -> Result<Vec<u8>, KeyProtectionError> {
        if domain.is_empty() || domain.len() > MAX_DOMAIN_LEN {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let mut nonce = [0u8; 24];
        getrandom::fill(&mut nonce).map_err(|_| KeyProtectionError::Storage)?;
        let mut aad = Vec::with_capacity(8 + 1 + domain.len());
        aad.extend_from_slice(SEAL_MAGIC);
        aad.push(u8::try_from(domain.len()).unwrap_or(0));
        aad.extend_from_slice(domain);
        let cipher = XChaCha20Poly1305::new_from_slice(&*self.k_enc)
            .map_err(|_| KeyProtectionError::InvalidFormat)?;
        let ciphertext = cipher
            .encrypt(
                (&nonce).into(),
                Payload {
                    msg: plaintext,
                    aad: &aad,
                },
            )
            .map_err(|_| KeyProtectionError::Storage)?;
        let mut sealed = Vec::with_capacity(aad.len() + 24 + ciphertext.len());
        sealed.extend_from_slice(&aad);
        sealed.extend_from_slice(&nonce);
        sealed.extend_from_slice(&ciphertext);
        Ok(sealed)
    }

    /// Opens a payload sealed by [`Self::seal_bytes`].
    ///
    /// # Errors
    /// Returns [`KeyProtectionError::InvalidFormat`] or
    /// [`KeyProtectionError::WrongPassphraseOrCorrupt`] when the envelope is invalid.
    pub fn open_bytes(&self, domain: &[u8], sealed: &[u8]) -> Result<Vec<u8>, KeyProtectionError> {
        if domain.is_empty() || domain.len() > MAX_DOMAIN_LEN {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let prefix_len = 8 + 1 + domain.len();
        if sealed.len() < prefix_len + 24 + 16
            || &sealed[..8] != SEAL_MAGIC
            || sealed[8] as usize != domain.len()
            || &sealed[9..9 + domain.len()] != domain
        {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let nonce = &sealed[prefix_len..prefix_len + 24];
        let ciphertext = &sealed[prefix_len + 24..];
        let cipher = XChaCha20Poly1305::new_from_slice(&*self.k_enc)
            .map_err(|_| KeyProtectionError::InvalidFormat)?;
        cipher
            .decrypt(
                nonce.into(),
                Payload {
                    msg: ciphertext,
                    aad: &sealed[..prefix_len],
                },
            )
            .map_err(|_| KeyProtectionError::WrongPassphraseOrCorrupt)
    }

    /// Seals the 32-byte `K_time`.
    ///
    /// # Errors
    /// See [`Self::seal_bytes`].
    pub fn seal_time_key(&self, key: &[u8; 32]) -> Result<Vec<u8>, KeyProtectionError> {
        self.seal_bytes(b"time-key", key)
    }

    /// Opens the sealed 32-byte `K_time`.
    ///
    /// # Errors
    /// See [`Self::open_bytes`]; rejects any payload that is not exactly 32 bytes.
    pub fn open_time_key(&self, sealed: &[u8]) -> Result<Zeroizing<[u8; 32]>, KeyProtectionError> {
        let bytes = self.open_bytes(b"time-key", sealed)?;
        if bytes.len() != 32 {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let mut key = Zeroizing::new([0u8; 32]);
        key.copy_from_slice(&bytes);
        Ok(key)
    }

    /// Seals the 32-byte export signing seed under `K_export`.
    ///
    /// # Errors
    /// See [`Self::seal_bytes`].
    pub fn seal_export_seed(&self, seed: &[u8; 32]) -> Result<Vec<u8>, KeyProtectionError> {
        self.seal_with(b"export-seed", seed, &self.k_export)
    }

    /// Opens the export signing seed.
    ///
    /// # Errors
    /// See [`Self::open_bytes`].
    pub fn open_export_seed(
        &self,
        sealed: &[u8],
    ) -> Result<Zeroizing<[u8; 32]>, KeyProtectionError> {
        let bytes = self.open_with(b"export-seed", sealed, &self.k_export)?;
        if bytes.len() != 32 {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let mut seed = Zeroizing::new([0u8; 32]);
        seed.copy_from_slice(&bytes);
        Ok(seed)
    }

    fn seal_with(
        &self,
        domain: &[u8],
        plaintext: &[u8],
        key: &[u8; 32],
    ) -> Result<Vec<u8>, KeyProtectionError> {
        if domain.is_empty() || domain.len() > MAX_DOMAIN_LEN {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let mut nonce = [0u8; 24];
        getrandom::fill(&mut nonce).map_err(|_| KeyProtectionError::Storage)?;
        let mut aad = Vec::with_capacity(8 + 1 + domain.len());
        aad.extend_from_slice(SEAL_MAGIC);
        aad.push(u8::try_from(domain.len()).unwrap_or(0));
        aad.extend_from_slice(domain);
        let cipher = XChaCha20Poly1305::new_from_slice(key)
            .map_err(|_| KeyProtectionError::InvalidFormat)?;
        let ciphertext = cipher
            .encrypt(
                (&nonce).into(),
                Payload {
                    msg: plaintext,
                    aad: &aad,
                },
            )
            .map_err(|_| KeyProtectionError::Storage)?;
        let mut sealed = Vec::with_capacity(aad.len() + 24 + ciphertext.len());
        sealed.extend_from_slice(&aad);
        sealed.extend_from_slice(&nonce);
        sealed.extend_from_slice(&ciphertext);
        Ok(sealed)
    }

    fn open_with(
        &self,
        domain: &[u8],
        sealed: &[u8],
        key: &[u8; 32],
    ) -> Result<Vec<u8>, KeyProtectionError> {
        if domain.is_empty() || domain.len() > MAX_DOMAIN_LEN {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let prefix_len = 8 + 1 + domain.len();
        if sealed.len() < prefix_len + 24 + 16
            || &sealed[..8] != SEAL_MAGIC
            || sealed[8] as usize != domain.len()
            || &sealed[9..9 + domain.len()] != domain
        {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let nonce = &sealed[prefix_len..prefix_len + 24];
        let ciphertext = &sealed[prefix_len + 24..];
        let cipher = XChaCha20Poly1305::new_from_slice(key)
            .map_err(|_| KeyProtectionError::InvalidFormat)?;
        cipher
            .decrypt(
                nonce.into(),
                Payload {
                    msg: ciphertext,
                    aad: &sealed[..prefix_len],
                },
            )
            .map_err(|_| KeyProtectionError::WrongPassphraseOrCorrupt)
    }
}

/// Envelope store bound to one `Clé A` mission directory.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KeyProtectionStore {
    path: PathBuf,
}

impl KeyProtectionStore {
    /// Creates a store at `key_a_dir/aak/key_protection.bin`.
    #[must_use]
    pub fn new(key_a_dir: &Path) -> Self {
        Self {
            path: key_a_dir.join("aak").join("key_protection.bin"),
        }
    }

    /// Envelope path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads the persisted status without deriving any key.
    #[must_use]
    pub fn status(&self) -> KeyProtectionStatus {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return KeyProtectionStatus::AbsentVerified
            }
            Err(_) => return KeyProtectionStatus::Unknown,
        };
        if bytes.len() == ENVELOPE_LEN && &bytes[..8] == MAGIC && bytes[8] == VERSION {
            KeyProtectionStatus::Locked
        } else {
            KeyProtectionStatus::Unknown
        }
    }

    /// Assesses a passphrase against the configured minimum and `CODE_STRENGTH_V1`.
    #[must_use]
    pub fn assess_passphrase(passphrase: &[u8], minimum_length: usize) -> PassphraseAssessment {
        PassphraseAssessment {
            length: passphrase.len(),
            strength: assess_code(passphrase),
            minimum_length,
        }
    }

    /// Initializes the envelope with the production Argon2 parameters.
    ///
    /// # Errors
    /// Returns [`KeyProtectionError::WeakPassphrase`] or storage errors.
    pub fn initialize(
        &self,
        passphrase: &[u8],
        audit_id: AuditId,
        key_a_id: OperationalKeyAId,
        minimum_length: usize,
    ) -> Result<PassphraseAssessment, KeyProtectionError> {
        self.initialize_with_params(
            passphrase,
            audit_id,
            key_a_id,
            minimum_length,
            KeyProtectionParams::PRODUCTION,
        )
    }

    /// Initializes the envelope with explicit Argon2 parameters.
    ///
    /// # Errors
    /// Returns [`KeyProtectionError::AlreadyInitialized`], [`KeyProtectionError::WeakPassphrase`],
    /// or storage errors.
    pub fn initialize_with_params(
        &self,
        passphrase: &[u8],
        audit_id: AuditId,
        key_a_id: OperationalKeyAId,
        minimum_length: usize,
        params: KeyProtectionParams,
    ) -> Result<PassphraseAssessment, KeyProtectionError> {
        if self.path.exists() {
            return Err(KeyProtectionError::AlreadyInitialized);
        }
        let assessment = Self::assess_passphrase(passphrase, minimum_length);
        if !assessment.accepted() {
            return Err(KeyProtectionError::WeakPassphrase(assessment));
        }
        let mut salt = [0u8; 16];
        let mut nonce = [0u8; 24];
        let mut mk = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut salt).map_err(|_| KeyProtectionError::Storage)?;
        getrandom::fill(&mut nonce).map_err(|_| KeyProtectionError::Storage)?;
        getrandom::fill(&mut *mk).map_err(|_| KeyProtectionError::Storage)?;
        let envelope = wrap_mk(&mk, passphrase, audit_id, key_a_id, params, salt, nonce)?;
        self.write_envelope(&envelope)?;
        Ok(assessment)
    }

    /// Unlocks the envelope and derives the four subkeys.
    ///
    /// # Errors
    /// Returns [`KeyProtectionError::Absent`], [`KeyProtectionError::InvalidFormat`], or
    /// [`KeyProtectionError::WrongPassphraseOrCorrupt`].
    pub fn unlock(
        &self,
        passphrase: &[u8],
        audit_id: AuditId,
        key_a_id: OperationalKeyAId,
    ) -> Result<UnlockedKeyProtection, KeyProtectionError> {
        let bytes = fs::read(&self.path).map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => KeyProtectionError::Absent,
            _ => KeyProtectionError::Storage,
        })?;
        if bytes.len() != ENVELOPE_LEN || &bytes[..8] != MAGIC || bytes[8] != VERSION {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let params = KeyProtectionParams {
            m_cost_kib: u32::from_le_bytes(
                bytes[9..13]
                    .try_into()
                    .map_err(|_| KeyProtectionError::InvalidFormat)?,
            ),
            t_cost: u32::from_le_bytes(
                bytes[13..17]
                    .try_into()
                    .map_err(|_| KeyProtectionError::InvalidFormat)?,
            ),
            p_cost: u32::from_le_bytes(
                bytes[17..21]
                    .try_into()
                    .map_err(|_| KeyProtectionError::InvalidFormat)?,
            ),
        };
        if bytes[21..37] != audit_id.0 || bytes[37..53] != key_a_id.0 {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let mut salt = [0u8; 16];
        salt.copy_from_slice(&bytes[53..69]);
        let mut nonce = [0u8; 24];
        nonce.copy_from_slice(&bytes[69..93]);
        let kek = derive_kek(passphrase, &salt, params)?;
        let cipher = XChaCha20Poly1305::new_from_slice(&*kek)
            .map_err(|_| KeyProtectionError::InvalidFormat)?;
        let mk_bytes = cipher
            .decrypt(
                (&nonce).into(),
                Payload {
                    msg: &bytes[HEADER_LEN..],
                    aad: &bytes[..HEADER_LEN],
                },
            )
            .map_err(|_| KeyProtectionError::WrongPassphraseOrCorrupt)?;
        if mk_bytes.len() != 32 {
            return Err(KeyProtectionError::InvalidFormat);
        }
        let mut mk = [0u8; 32];
        mk.copy_from_slice(&mk_bytes);
        Ok(UnlockedKeyProtection::derive(mk, audit_id, key_a_id))
    }

    /// Re-wraps `MK` under a new passphrase and fresh salt/nonce.
    ///
    /// # Errors
    /// Returns [`KeyProtectionError::WeakPassphrase`] or unwrap/storage errors.
    pub fn change_passphrase(
        &self,
        old_passphrase: &[u8],
        new_passphrase: &[u8],
        audit_id: AuditId,
        key_a_id: OperationalKeyAId,
        minimum_length: usize,
    ) -> Result<PassphraseAssessment, KeyProtectionError> {
        let unlocked = self.unlock(old_passphrase, audit_id, key_a_id)?;
        let assessment = Self::assess_passphrase(new_passphrase, minimum_length);
        if !assessment.accepted() {
            return Err(KeyProtectionError::WeakPassphrase(assessment));
        }
        let mut salt = [0u8; 16];
        let mut nonce = [0u8; 24];
        getrandom::fill(&mut salt).map_err(|_| KeyProtectionError::Storage)?;
        getrandom::fill(&mut nonce).map_err(|_| KeyProtectionError::Storage)?;
        let envelope = wrap_mk(
            &unlocked.mk,
            new_passphrase,
            audit_id,
            key_a_id,
            KeyProtectionParams::PRODUCTION,
            salt,
            nonce,
        )?;
        self.write_envelope(&envelope)?;
        Ok(assessment)
    }

    fn write_envelope(&self, bytes: &[u8]) -> Result<(), KeyProtectionError> {
        let aak_dir = self.path.parent().ok_or(KeyProtectionError::Storage)?;
        fs::create_dir_all(aak_dir).map_err(|_| KeyProtectionError::Storage)?;
        let tmp = self.path.with_extension("tmp");
        let _ = fs::remove_file(&tmp);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&tmp)
            .map_err(|_| KeyProtectionError::Storage)?;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|_| KeyProtectionError::Storage)?;
        drop(file);
        fs::rename(&tmp, &self.path).map_err(|_| KeyProtectionError::Storage)?;
        let readback = fs::read(&self.path).map_err(|_| KeyProtectionError::Storage)?;
        if readback != bytes {
            return Err(KeyProtectionError::Storage);
        }
        Ok(())
    }
}

fn derive_kek(
    passphrase: &[u8],
    salt: &[u8; 16],
    params: KeyProtectionParams,
) -> Result<Zeroizing<[u8; 32]>, KeyProtectionError> {
    let argon2 = params.argon2()?;
    let mut kek = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(passphrase, salt, &mut *kek)
        .map_err(|_| KeyProtectionError::InvalidFormat)?;
    Ok(kek)
}

fn wrap_mk(
    mk: &[u8; 32],
    passphrase: &[u8],
    audit_id: AuditId,
    key_a_id: OperationalKeyAId,
    params: KeyProtectionParams,
    salt: [u8; 16],
    nonce: [u8; 24],
) -> Result<[u8; ENVELOPE_LEN], KeyProtectionError> {
    let kek = derive_kek(passphrase, &salt, params)?;
    let mut header = [0u8; HEADER_LEN];
    header[..8].copy_from_slice(MAGIC);
    header[8] = VERSION;
    header[9..13].copy_from_slice(&params.m_cost_kib.to_le_bytes());
    header[13..17].copy_from_slice(&params.t_cost.to_le_bytes());
    header[17..21].copy_from_slice(&params.p_cost.to_le_bytes());
    header[21..37].copy_from_slice(&audit_id.0);
    header[37..53].copy_from_slice(&key_a_id.0);
    header[53..69].copy_from_slice(&salt);
    header[69..93].copy_from_slice(&nonce);
    let cipher =
        XChaCha20Poly1305::new_from_slice(&*kek).map_err(|_| KeyProtectionError::InvalidFormat)?;
    let ciphertext = cipher
        .encrypt(
            (&nonce).into(),
            Payload {
                msg: mk,
                aad: &header,
            },
        )
        .map_err(|_| KeyProtectionError::Storage)?;
    if ciphertext.len() != WRAPPED_MK_LEN {
        return Err(KeyProtectionError::InvalidFormat);
    }
    let mut envelope = [0u8; ENVELOPE_LEN];
    envelope[..HEADER_LEN].copy_from_slice(&header);
    envelope[HEADER_LEN..].copy_from_slice(&ciphertext);
    Ok(envelope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "aak_keyprot_{}_{}_{}",
            std::process::id(),
            id,
            label
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn ids() -> (AuditId, OperationalKeyAId) {
        (AuditId([0x11; 16]), OperationalKeyAId([0xA1; 16]))
    }

    fn strong() -> &'static [u8] {
        b"Correct#Horse#Battery#9"
    }

    #[test]
    fn initialize_unlock_and_subkeys_are_domain_separated() {
        let dir = temp_dir("roundtrip");
        let (audit, key) = ids();
        let store = KeyProtectionStore::new(&dir);
        assert_eq!(store.status(), KeyProtectionStatus::AbsentVerified);
        let assessment = store
            .initialize_with_params(strong(), audit, key, 16, KeyProtectionParams::TEST)
            .expect("initialize");
        assert!(assessment.accepted());
        assert_eq!(store.status(), KeyProtectionStatus::Locked);
        let unlocked = store.unlock(strong(), audit, key).expect("unlock");
        assert_ne!(unlocked.k_mac(), unlocked.k_enc());
        assert_ne!(unlocked.k_enc(), unlocked.k_sign());
        assert_ne!(unlocked.k_sign(), unlocked.k_export());
        assert_ne!(unlocked.k_export(), unlocked.k_report());
        assert_ne!(unlocked.k_mac(), unlocked.k_report());
        assert_eq!(
            format!("{unlocked:?}"),
            "<REDACTED_UNLOCKED_KEY_PROTECTION>"
        );
    }

    #[test]
    fn wrong_passphrase_and_tampering_are_refused() {
        let dir = temp_dir("wrong");
        let (audit, key) = ids();
        let store = KeyProtectionStore::new(&dir);
        store
            .initialize_with_params(strong(), audit, key, 16, KeyProtectionParams::TEST)
            .expect("initialize");
        assert_eq!(
            store.unlock(b"Wrong#Horse#Battery#9", audit, key).err(),
            Some(KeyProtectionError::WrongPassphraseOrCorrupt)
        );
        let mut bytes = fs::read(store.path()).expect("read");
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;
        fs::write(store.path(), bytes).expect("tamper");
        assert_eq!(
            store.unlock(strong(), audit, key).err(),
            Some(KeyProtectionError::WrongPassphraseOrCorrupt)
        );
    }

    #[test]
    fn a_header_bound_to_another_mission_is_refused() {
        let dir = temp_dir("binding");
        let (audit, key) = ids();
        let store = KeyProtectionStore::new(&dir);
        store
            .initialize_with_params(strong(), audit, key, 16, KeyProtectionParams::TEST)
            .expect("initialize");
        assert_eq!(
            store.unlock(strong(), AuditId([0x22; 16]), key).err(),
            Some(KeyProtectionError::InvalidFormat)
        );
        assert_eq!(
            store
                .unlock(strong(), audit, OperationalKeyAId([0xB2; 16]))
                .err(),
            Some(KeyProtectionError::InvalidFormat)
        );
    }

    #[test]
    fn change_passphrase_invalidates_the_old_one() {
        let dir = temp_dir("rotate");
        let (audit, key) = ids();
        let store = KeyProtectionStore::new(&dir);
        store
            .initialize_with_params(strong(), audit, key, 16, KeyProtectionParams::TEST)
            .expect("initialize");
        store
            .change_passphrase(strong(), b"Another#Correct#Horse#7", audit, key, 16)
            .expect("rotate");
        assert_eq!(
            store.unlock(strong(), audit, key).err(),
            Some(KeyProtectionError::WrongPassphraseOrCorrupt)
        );
        store
            .unlock(b"Another#Correct#Horse#7", audit, key)
            .expect("new passphrase");
    }

    #[test]
    fn sealed_time_key_and_export_seed_round_trip() {
        let dir = temp_dir("seal");
        let (audit, key) = ids();
        let store = KeyProtectionStore::new(&dir);
        store
            .initialize_with_params(strong(), audit, key, 16, KeyProtectionParams::TEST)
            .expect("initialize");
        let unlocked = store.unlock(strong(), audit, key).expect("unlock");
        let time_key = [0x5Au8; 32];
        let sealed = unlocked.seal_time_key(&time_key).expect("seal time");
        assert_eq!(
            &*unlocked.open_time_key(&sealed).expect("open time"),
            &time_key
        );
        let seed = [0x7Bu8; 32];
        let sealed = unlocked.seal_export_seed(&seed).expect("seal export");
        assert_eq!(
            &*unlocked.open_export_seed(&sealed).expect("open export"),
            &seed
        );
        let mut tampered = sealed;
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert_eq!(
            unlocked.open_export_seed(&tampered).err(),
            Some(KeyProtectionError::WrongPassphraseOrCorrupt)
        );
    }

    #[test]
    fn weak_or_short_passphrases_are_refused_without_writing() {
        let dir = temp_dir("weak");
        let (audit, key) = ids();
        let store = KeyProtectionStore::new(&dir);
        assert!(matches!(
            store.initialize_with_params(
                b"password1234",
                audit,
                key,
                16,
                KeyProtectionParams::TEST
            ),
            Err(KeyProtectionError::WeakPassphrase(PassphraseAssessment {
                minimum_length: 16,
                ..
            }))
        ));
        assert!(matches!(
            store.initialize_with_params(b"Ab#1", audit, key, 16, KeyProtectionParams::TEST),
            Err(KeyProtectionError::WeakPassphrase(_))
        ));
        assert_eq!(store.status(), KeyProtectionStatus::AbsentVerified);
    }

    #[test]
    fn initialization_never_overwrites_an_existing_envelope() {
        let dir = temp_dir("overwrite");
        let (audit, key) = ids();
        let store = KeyProtectionStore::new(&dir);
        store
            .initialize_with_params(strong(), audit, key, 16, KeyProtectionParams::TEST)
            .expect("initialize");
        let first = fs::read(store.path()).expect("read");
        assert_eq!(
            store.initialize_with_params(strong(), audit, key, 16, KeyProtectionParams::TEST),
            Err(KeyProtectionError::AlreadyInitialized)
        );
        assert_eq!(fs::read(store.path()).expect("read"), first);
    }

    #[test]
    fn organization_seed_is_sealed_loaded_and_rotated() {
        let dir = temp_dir("org_seed");
        let (audit, key) = ids();
        let store = KeyProtectionStore::new(&dir);
        store
            .initialize_with_params(strong(), audit, key, 16, KeyProtectionParams::TEST)
            .expect("initialize");
        let unlocked = store.unlock(strong(), audit, key).expect("unlock");
        let vault = OrganizationKeyVault::new(&dir);
        let first = vault.load_or_create(&unlocked).expect("create");
        assert_ne!(*first, [0u8; 32]);
        let loaded = vault.load_or_create(&unlocked).expect("load");
        assert_eq!(*first, *loaded);
        let rotated = vault.rotate(&unlocked).expect("rotate");
        assert_ne!(*first, *rotated);
        assert_eq!(*vault.load_or_create(&unlocked).expect("reload"), *rotated);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.join("aak/org_signing.seed"))
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    #[cfg(unix)]
    #[test]
    fn envelope_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir("perms");
        let (audit, key) = ids();
        let store = KeyProtectionStore::new(&dir);
        store
            .initialize_with_params(strong(), audit, key, 16, KeyProtectionParams::TEST)
            .expect("initialize");
        let mode = fs::metadata(store.path())
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
}

/// Organisation signing seed sealed under `K_enc` (`aak/org_signing.seed`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OrganizationKeyVault {
    path: PathBuf,
}

impl OrganizationKeyVault {
    /// Creates the vault path under `key_a_dir/aak/org_signing.seed`.
    #[must_use]
    pub fn new(key_a_dir: &Path) -> Self {
        Self {
            path: key_a_dir.join("aak").join("org_signing.seed"),
        }
    }

    /// Loads the sealed seed or creates it once with a fresh 32-byte value.
    ///
    /// # Errors
    /// Returns [`KeyProtectionError`] if the envelope cannot be opened or written.
    pub fn load_or_create(
        &self,
        unlocked: &UnlockedKeyProtection,
    ) -> Result<Zeroizing<[u8; 32]>, KeyProtectionError> {
        if self.path.exists() {
            let sealed = fs::read(&self.path).map_err(|_| KeyProtectionError::Storage)?;
            let bytes = unlocked.open_bytes(b"org-signing-seed", &sealed)?;
            if bytes.len() != 32 {
                return Err(KeyProtectionError::InvalidFormat);
            }
            let mut seed = Zeroizing::new([0u8; 32]);
            seed.copy_from_slice(&bytes);
            return Ok(seed);
        }
        let mut seed = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *seed).map_err(|_| KeyProtectionError::Storage)?;
        let sealed = unlocked.seal_bytes(b"org-signing-seed", &*seed)?;
        self.write(&sealed)?;
        Ok(seed)
    }

    /// Replaces the organisation seed with a fresh value.
    ///
    /// # Errors
    /// Returns [`KeyProtectionError`] if the sealed file cannot be written.
    pub fn rotate(
        &self,
        unlocked: &UnlockedKeyProtection,
    ) -> Result<Zeroizing<[u8; 32]>, KeyProtectionError> {
        let mut seed = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *seed).map_err(|_| KeyProtectionError::Storage)?;
        let sealed = unlocked.seal_bytes(b"org-signing-seed", &*seed)?;
        self.write(&sealed)?;
        Ok(seed)
    }

    fn write(&self, bytes: &[u8]) -> Result<(), KeyProtectionError> {
        let parent = self.path.parent().ok_or(KeyProtectionError::Storage)?;
        fs::create_dir_all(parent).map_err(|_| KeyProtectionError::Storage)?;
        let tmp = self.path.with_extension("tmp");
        let _ = fs::remove_file(&tmp);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&tmp)
            .map_err(|_| KeyProtectionError::Storage)?;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|_| KeyProtectionError::Storage)?;
        drop(file);
        fs::rename(&tmp, &self.path).map_err(|_| KeyProtectionError::Storage)?;
        let readback = fs::read(&self.path).map_err(|_| KeyProtectionError::Storage)?;
        if readback != bytes {
            return Err(KeyProtectionError::Storage);
        }
        Ok(())
    }
}
