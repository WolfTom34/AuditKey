//! Opaque 4-slot generational secret slab (`SecretSlab4`) and persistent credential
//! verifier (`VolumeAuthSecretAdapter`) on `Clé A` implementing [`AuthSecretPort`].
//!
//! Invariants enforced:
//! - Raw secrets live exclusively inside `SecretSlab4`, never in `aak-core`, snapshots, logs, or `Clé B`.
//! - `Debug` on `SecretSlab4` is redacted (`"<REDACTED_SECRET_SLAB>"`).
//! - 3 consecutive failures persistently lock the credential on `Clé A` *before* returning the result.
//! - 72-hour auditor credential expiration is anchored to `credential_epoch` and never extended on login/unlock.
//! - 60-second export secret lives in RAM only (slot 3) and is wiped on `mask_and_zeroize_all_secrets`.

use crate::volume_store_and_key::write_fsync_and_verify;
/// OD-1 decision: the V1 `Clé A` is a software keystore on the mounted volume.
pub const KEY_A_PROTECTION_PROFILE: &str = "SOFTWARE_KEYSTORE_ONLY";
/// Hardware secure element/token is specified but not delivered in V1.
pub const KEY_A_HARDWARE_STATUS: &str = "SPECIFIED_NOT_DELIVERED";
/// No hardware attestation, TPM binding, or secure-element claim is made.
pub const KEY_A_ATTESTATION_STATUS: &str = "NOT_CLAIMED";

/// Legacy credential-record integrity (v1): unkeyed SHA-256, tamper-evident only.
///
/// A malicious actor with write access to `Clé A` could recompute the unkeyed SHA-256. Production
/// authenticity requires the keyed v2 record derived from `K_mac` (1A-02).
pub const CREDENTIAL_RECORD_INTEGRITY: &str = "SHA256_UNKEYED_TAMPER_EVIDENT_ONLY";
/// Keyed credential-record integrity (v2, 1A-02).
pub const CREDENTIAL_RECORD_INTEGRITY_V2: &str = "HMAC_SHA256_KEYED_V2";

use aak_ports::{
    hex_encode, sha256_digest, ArtifactKind, ArtifactRef, AuditId, AuditorCodeIssuance,
    AuthSecretPort, AuthVerification, AuthorityContext, CodePresenceSummary, CommitOutcome,
    CredentialEpoch, CredentialPresence, EphemeralSecretSession, PortError, Revision, ScopeVersion,
    SecretHandle, UnknownCommitReason,
};
use argon2::{Algorithm, Argon2, Params, Version};
use core::fmt;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::fs;
use std::path::{Path, PathBuf};
use zeroize::{Zeroize, Zeroizing};

/// Number of fixed slots in [`SecretSlab4`].
pub const SECRET_SLAB_SLOTS: usize = 4;

/// Fixed 72-hour validity window in seconds (`72 * 3600 = 259_200`).
pub const AUDITOR_VALIDITY_72H_SECONDS: u64 = 72 * 3600;

/// Fixed 60-second ephemeral secret reveal duration in milliseconds (`60_000`).
pub const EXPORT_SECRET_60S_MS: u64 = 60_000;

#[derive(Clone)]
struct SecretSlot {
    generation: u32,
    kind: u8,
    role_tag: u8,
    len: u8,
    active: bool,
    bytes: [u8; 64],
}

impl Drop for SecretSlot {
    fn drop(&mut self) {
        self.bytes.zeroize();
    }
}

impl SecretSlot {
    const fn empty() -> Self {
        Self {
            generation: 1,
            kind: 0,
            role_tag: 0,
            len: 0,
            active: false,
            bytes: [0u8; 64],
        }
    }

    fn zeroize(&mut self) {
        self.bytes.zeroize();
        self.len = 0;
        self.active = false;
        self.generation = self.generation.wrapping_add(1).max(1);
    }
}

/// Fixed 4-slot generational slab storing raw secrets in RAM for `SECRET_UI`.
///
/// Slot conventions:
/// - `0`: Director code input / creation buffer (`kind = 1, role_tag = 1`)
/// - `1`: Auditor code input buffer (`kind = 2, role_tag = 2`)
/// - `2`: Newly issued 72h Auditor code display buffer (`kind = 2, role_tag = 2`)
/// - `3`: Ephemeral 60-second Stage 8 export secret buffer (`kind = 3, role_tag = 2`)
pub struct SecretSlab4 {
    slots: [SecretSlot; SECRET_SLAB_SLOTS],
}

impl Default for SecretSlab4 {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SecretSlab4 {
    fn drop(&mut self) {
        self.zeroize_all();
    }
}

impl fmt::Debug for SecretSlab4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<REDACTED_SECRET_SLAB>")
    }
}

impl SecretSlab4 {
    /// Creates an empty 4-slot secret slab.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            slots: [
                SecretSlot::empty(),
                SecretSlot::empty(),
                SecretSlot::empty(),
                SecretSlot::empty(),
            ],
        }
    }

    /// Stages a raw secret from `SECRET_UI` into `slot_idx` (`0..4`) and returns its opaque [`SecretHandle`].
    ///
    /// # Errors
    /// Returns [`PortError::InvalidSecretHandle`] if `slot_idx >= 4` or `raw.is_empty()` or `raw.len() > 64`.
    pub fn stage_secret(
        &mut self,
        slot_idx: usize,
        kind: u8,
        role_tag: u8,
        raw: &[u8],
    ) -> Result<SecretHandle, PortError> {
        if slot_idx >= SECRET_SLAB_SLOTS || raw.is_empty() || raw.len() > 64 {
            return Err(PortError::InvalidSecretHandle);
        }
        let slot = &mut self.slots[slot_idx];
        slot.zeroize();
        slot.bytes[..raw.len()].copy_from_slice(raw);
        slot.len = u8::try_from(raw.len()).unwrap_or(0);
        slot.kind = kind;
        slot.role_tag = role_tag;
        slot.active = true;
        Ok(SecretHandle {
            slot: u32::try_from(slot_idx).unwrap_or(0),
            generation: slot.generation,
            kind,
            role_tag,
            pad: [0u8; 6],
        })
    }

    /// Computes an Argon2id verifier for the secret referenced by `handle` without exposing raw bytes.
    pub(crate) fn compute_verifier(
        &self,
        handle: SecretHandle,
        mission_salt: &[u8; 16],
        domain_tag: &[u8],
    ) -> Result<[u8; 32], PortError> {
        let idx = handle.slot as usize;
        if idx >= SECRET_SLAB_SLOTS {
            return Err(PortError::InvalidSecretHandle);
        }
        let slot = &self.slots[idx];
        if !slot.active
            || slot.generation != handle.generation
            || slot.kind != handle.kind
            || slot.role_tag != handle.role_tag
        {
            return Err(PortError::InvalidSecretHandle);
        }
        let mut salt_material = Vec::with_capacity(16 + domain_tag.len());
        salt_material.extend_from_slice(mission_salt);
        salt_material.extend_from_slice(domain_tag);
        let salt_digest = sha256_digest(&salt_material);
        let params = Params::new(65_536, 3, 1, Some(32))
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut output = [0u8; 32];
        argon2
            .hash_password_into(
                &slot.bytes[..slot.len as usize],
                &salt_digest[..16],
                &mut output,
            )
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
        Ok(output)
    }

    fn active_slot(&self, handle: SecretHandle) -> Result<&SecretSlot, PortError> {
        let idx = handle.slot as usize;
        if idx >= SECRET_SLAB_SLOTS {
            return Err(PortError::InvalidSecretHandle);
        }
        let slot = &self.slots[idx];
        if !slot.active
            || slot.generation != handle.generation
            || slot.kind != handle.kind
            || slot.role_tag != handle.role_tag
        {
            return Err(PortError::InvalidSecretHandle);
        }
        Ok(slot)
    }

    /// Returns the byte length of an active staged secret without exposing its bytes.
    ///
    /// # Errors
    /// Returns [`PortError::InvalidSecretHandle`] if the handle is stale, zeroized, or out of range.
    pub fn secret_len(&self, handle: SecretHandle) -> Result<usize, PortError> {
        Ok(self.active_slot(handle)?.len as usize)
    }

    /// Returns whether every byte of an active secret is identical, without exposing it.
    ///
    /// # Errors
    /// Returns [`PortError::InvalidSecretHandle`] if the handle is stale, zeroized, or out of range.
    pub fn secret_is_uniform(&self, handle: SecretHandle) -> Result<bool, PortError> {
        let slot = self.active_slot(handle)?;
        let bytes = &slot.bytes[..slot.len as usize];
        Ok(bytes.windows(2).all(|pair| pair[0] == pair[1]))
    }

    /// Assesses a staged secret with the versioned `CODE_STRENGTH_V1` rules without exposing it.
    ///
    /// # Errors
    /// Returns [`PortError::InvalidSecretHandle`] if the handle is stale, zeroized, or out of range.
    pub fn secret_strength(
        &self,
        handle: SecretHandle,
    ) -> Result<aak_core::code_strength::CodeStrength, PortError> {
        let slot = self.active_slot(handle)?;
        Ok(aak_core::code_strength::assess_code(
            &slot.bytes[..slot.len as usize],
        ))
    }

    /// Returns whether `text` contains an active secret (raw, lower-hex, or upper-hex).
    ///
    /// The secret bytes never leave the slab; only a boolean is returned.
    #[must_use]
    pub fn contains_active_secret_in(&self, text: &[u8]) -> bool {
        self.slots.iter().any(|slot| {
            if !slot.active || slot.len < 8 {
                return false;
            }
            let raw = &slot.bytes[..slot.len as usize];
            if text.windows(raw.len()).any(|window| window == raw) {
                return true;
            }
            let lower = aak_ports::hex_encode(raw);
            let upper = lower.to_ascii_uppercase();
            text.windows(lower.len())
                .any(|window| window == lower.as_bytes() || window == upper.as_bytes())
        })
    }

    /// Reads a staged secret for the isolated `SECRET_UI` component only.
    ///
    /// The returned bytes are a short-lived copy and must never be logged, serialized, or included
    /// in a UI projection. Callers should zeroize their buffer after display/remittance.
    ///
    /// # Errors
    /// Returns [`PortError::InvalidSecretHandle`] if the handle is stale, zeroized, or out of range.
    pub fn read_secret_for_ui(
        &self,
        handle: SecretHandle,
    ) -> Result<Zeroizing<Vec<u8>>, PortError> {
        let slot = self.active_slot(handle)?;
        Ok(Zeroizing::new(slot.bytes[..slot.len as usize].to_vec()))
    }

    /// Zeroizes a single slot immediately and invalidates its handle generation.
    ///
    /// # Errors
    /// Returns [`PortError::InvalidSecretHandle`] if `slot_idx >= 4`.
    pub fn zeroize_slot(&mut self, slot_idx: usize) -> Result<(), PortError> {
        if slot_idx >= SECRET_SLAB_SLOTS {
            return Err(PortError::InvalidSecretHandle);
        }
        self.slots[slot_idx].zeroize();
        Ok(())
    }

    /// Zeroizes all 4 slots immediately and advances all generation counters.
    pub fn zeroize_all(&mut self) {
        for slot in &mut self.slots {
            slot.zeroize();
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PersistedCredRecord {
    audit_id: AuditId,
    director_present: bool,
    director_verifier: [u8; 32],
    director_failures: u8,
    auditor_present: bool,
    auditor_verifier: [u8; 32],
    auditor_failures: u8,
    credential_epoch: u32,
    auditor_first_used_utc_s: u64,
    auditor_expires_utc_s: u64,
    salt: [u8; 16],
}

impl PersistedCredRecord {
    const fn empty(audit_id: AuditId) -> Self {
        Self {
            audit_id,
            director_present: false,
            director_verifier: [0u8; 32],
            director_failures: 0,
            auditor_present: false,
            auditor_verifier: [0u8; 32],
            auditor_failures: 0,
            credential_epoch: 0,
            auditor_first_used_utc_s: 0,
            auditor_expires_utc_s: 0,
            salt: [0u8; 16],
        }
    }

    /// Serializes the record with a keyed HMAC-SHA256 trailer when `k_mac` is present, or the
    /// legacy unkeyed SHA-256 trailer otherwise.
    fn to_bytes(self, k_mac: Option<&[u8; 32]>) -> [u8; 156] {
        let mut buf = [0u8; 156];
        buf[0..4].copy_from_slice(if k_mac.is_some() { b"CRE2" } else { b"CRED" });
        buf[4..20].copy_from_slice(&self.audit_id.0);
        buf[20] = u8::from(self.director_present);
        buf[21] = self.director_failures;
        buf[22] = u8::from(self.auditor_present);
        buf[23] = self.auditor_failures;
        buf[24..28].copy_from_slice(&self.credential_epoch.to_le_bytes());
        buf[28..36].copy_from_slice(&self.auditor_first_used_utc_s.to_le_bytes());
        buf[36..44].copy_from_slice(&self.auditor_expires_utc_s.to_le_bytes());
        buf[44..60].copy_from_slice(&self.salt);
        buf[60..92].copy_from_slice(&self.director_verifier);
        buf[92..124].copy_from_slice(&self.auditor_verifier);
        let mac = match k_mac {
            Some(key) => hmac_sha256(key, &buf[0..124]),
            None => sha256_digest(&buf[0..124]),
        };
        buf[124..156].copy_from_slice(&mac);
        buf
    }

    /// Parses a v1 (`CRED`) or v2 (`CRE2`) record. Returns the record and whether it is legacy.
    fn from_bytes(bytes: &[u8], k_mac: Option<&[u8; 32]>) -> Option<(Self, bool)> {
        if bytes.len() != 156 {
            return None;
        }
        let legacy = match &bytes[0..4] {
            b"CRED" => {
                if sha256_digest(&bytes[0..124]) != bytes[124..156] {
                    return None;
                }
                true
            }
            b"CRE2" => {
                let key = k_mac?;
                if hmac_sha256(key, &bytes[0..124]) != bytes[124..156] {
                    return None;
                }
                false
            }
            _ => return None,
        };
        let mut audit_id = [0u8; 16];
        audit_id.copy_from_slice(&bytes[4..20]);
        let credential_epoch = u32::from_le_bytes(bytes[24..28].try_into().ok()?);
        let auditor_first_used_utc_s = u64::from_le_bytes(bytes[28..36].try_into().ok()?);
        let auditor_expires_utc_s = u64::from_le_bytes(bytes[36..44].try_into().ok()?);
        let mut salt = [0u8; 16];
        salt.copy_from_slice(&bytes[44..60]);
        let mut director_verifier = [0u8; 32];
        director_verifier.copy_from_slice(&bytes[60..92]);
        let mut auditor_verifier = [0u8; 32];
        auditor_verifier.copy_from_slice(&bytes[92..124]);
        Some((
            Self {
                audit_id: AuditId(audit_id),
                director_present: bytes[20] != 0,
                director_failures: bytes[21],
                auditor_present: bytes[22] != 0,
                auditor_failures: bytes[23],
                credential_epoch,
                auditor_first_used_utc_s,
                auditor_expires_utc_s,
                salt,
                director_verifier,
                auditor_verifier,
            },
            legacy,
        ))
    }
}

fn hmac_sha256(key: &[u8; 32], data: &[u8]) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("fixed HMAC key length");
    mac.update(data);
    mac.finalize().into_bytes().into()
}

/// Persistent credential verifier and opaque secret slab bound to `Clé A`.
#[derive(Debug)]
pub struct VolumeAuthSecretAdapter {
    key_a_dir: PathBuf,
    /// Opaque 4-slot secret slab for `SECRET_UI`.
    pub slab: SecretSlab4,
    /// Optional `K_mac` enabling keyed credential records (v2, 1A-02).
    k_mac: Option<Zeroizing<[u8; 32]>>,
    /// Whether `Clé A` is currently simulated as unplugged.
    pub key_removed: bool,
}

impl VolumeAuthSecretAdapter {
    /// Creates a new `VolumeAuthSecretAdapter` storing salted verifiers in `key_a_dir`.
    #[must_use]
    pub fn new(key_a_dir: PathBuf) -> Self {
        Self {
            key_a_dir,
            slab: SecretSlab4::new(),
            k_mac: None,
            key_removed: false,
        }
    }

    /// Creates an adapter whose credential records are authenticated with `K_mac` (v2).
    #[must_use]
    pub fn with_mac(key_a_dir: PathBuf, k_mac: [u8; 32]) -> Self {
        Self {
            key_a_dir,
            slab: SecretSlab4::new(),
            k_mac: Some(Zeroizing::new(k_mac)),
            key_removed: false,
        }
    }

    /// Whether this adapter writes keyed v2 credential records.
    #[must_use]
    pub fn uses_keyed_records(&self) -> bool {
        self.k_mac.is_some()
    }

    /// Returns the path of the credential verifier file on `Clé A`.
    #[must_use]
    pub fn cred_record_path(&self, audit_id: AuditId) -> PathBuf {
        self.key_a_dir
            .join(format!("cred_{}.rec", hex_encode(&audit_id.0)))
    }

    /// Provisions the initial signed credential record (`AbsentVerified`) on `Clé A` when a
    /// mission is prepared on the volume.
    ///
    /// Invariant: A missing credential file on `Clé A` is never assumed to be `AbsentVerified`;
    /// only a signed record with `director_present == false` proves legitimate absence.
    ///
    /// # Errors
    /// Returns [`PortError`] if `Clé A` is unreachable or readback verification fails.
    pub fn provision_prepared_mission(&self, audit_id: AuditId) -> Result<(), PortError> {
        if self.key_removed || !self.key_a_dir.is_dir() {
            return Err(PortError::KeyAAbsentOrInvalid);
        }
        let path = self.cred_record_path(audit_id);
        if path.exists() {
            return Ok(());
        }
        let mut rec = PersistedCredRecord::empty(audit_id);
        getrandom::fill(&mut rec.salt).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        write_fsync_and_verify(&path, &rec.to_bytes(self.k_mac.as_deref())).map(|_| ())
    }

    fn load_verified(&self, audit_id: AuditId) -> Result<Option<PersistedCredRecord>, PortError> {
        if self.key_removed || !self.key_a_dir.is_dir() {
            return Err(PortError::KeyAAbsentOrInvalid);
        }
        let path = self.cred_record_path(audit_id);
        if !path.exists() {
            return Ok(None);
        }
        if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
            return Err(PortError::IntegrityOrStorageFailure);
        }
        let bytes = fs::read(&path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        let (rec, legacy) = PersistedCredRecord::from_bytes(&bytes, self.k_mac.as_deref())
            .ok_or(PortError::IntegrityOrStorageFailure)?;
        if rec.audit_id != audit_id {
            return Err(PortError::IntegrityOrStorageFailure);
        }
        if legacy && self.k_mac.is_some() {
            // One-way migration on first load: a v1 record is accepted once, then rewritten as
            // v2. A failed migration is an integrity failure, never a silent v1 continuation.
            self.save_record(rec)?;
            return self
                .load_verified(audit_id)
                .and_then(|maybe| maybe.ok_or(PortError::IntegrityOrStorageFailure).map(Some));
        }
        Ok(Some(rec))
    }

    fn save_record(&self, rec: PersistedCredRecord) -> Result<(), PortError> {
        if self.key_removed || !self.key_a_dir.is_dir() {
            return Err(PortError::KeyAAbsentOrInvalid);
        }
        let path = self.cred_record_path(rec.audit_id);
        write_fsync_and_verify(&path, &rec.to_bytes(self.k_mac.as_deref())).map(|_| ())
    }

    /// Stages a Director code in slot 0 and returns its opaque handle.
    ///
    /// # Errors
    /// Returns [`PortError::InvalidSecretHandle`] if `raw_code` is empty or exceeds 64 bytes.
    pub fn stage_director_secret(&mut self, raw_code: &[u8]) -> Result<SecretHandle, PortError> {
        self.slab.stage_secret(0, 1, 1, raw_code)
    }

    /// Stages an Auditor code in slot 1 and returns its opaque handle.
    ///
    /// # Errors
    /// Returns [`PortError::InvalidSecretHandle`] if `raw_code` is empty or exceeds 64 bytes.
    pub fn stage_auditor_secret(&mut self, raw_code: &[u8]) -> Result<SecretHandle, PortError> {
        self.slab.stage_secret(1, 2, 2, raw_code)
    }

    /// Returns the mounted directory path for `Clé A`.
    #[must_use]
    pub fn key_a_dir(&self) -> &Path {
        &self.key_a_dir
    }

    /// Returns the explicit credential-record integrity limitation (1A-02).
    #[must_use]
    pub fn credential_record_integrity_status(&self) -> &'static str {
        if self.k_mac.is_some() {
            CREDENTIAL_RECORD_INTEGRITY_V2
        } else {
            CREDENTIAL_RECORD_INTEGRITY
        }
    }
}

impl VolumeAuthSecretAdapter {
    /// Opens a 60-second session for an already generated export secret.
    ///
    /// The secret is staged in the opaque slab and zeroized on masking; it is never returned in
    /// a projection. The bytes are the exact secret displayed to the operator (the encoded
    /// passphrase used by the shareable report package).
    ///
    /// # Errors
    /// Returns [`PortError`] for a missing `Clé A` or a non-deliverable reference.
    pub fn open_export_secret_session_60s_with(
        &mut self,
        secret: &[u8],
        published_ref: ArtifactRef,
        now_mono_ms: u64,
    ) -> Result<EphemeralSecretSession, PortError> {
        if self.key_removed || published_ref.kind != ArtifactKind::DeliverablePackage {
            return Err(PortError::CapabilityUnavailable(810));
        }
        if secret.is_empty() {
            return Err(PortError::IntegrityOrStorageFailure);
        }
        let secret_handle = self.slab.stage_secret(3, 3, 2, secret)?;
        Ok(EphemeralSecretSession {
            secret_handle,
            mask_deadline_mono_ms: now_mono_ms.saturating_add(EXPORT_SECRET_60S_MS),
        })
    }
}

impl AuthSecretPort for VolumeAuthSecretAdapter {
    fn inspect_credentials(&self, audit_id: AuditId) -> Result<CodePresenceSummary, PortError> {
        let Some(rec) = self.load_verified(audit_id)? else {
            return Ok(CodePresenceSummary {
                director: CredentialPresence::Unknown,
                auditor: CredentialPresence::Unknown,
                credential_epoch: CredentialEpoch(0),
                director_failures: 0,
                auditor_failures: 0,
                auditor_expires_utc_s: 0,
            });
        };
        let director = if !rec.director_present {
            CredentialPresence::AbsentVerified
        } else if rec.director_failures >= 3 {
            CredentialPresence::BlockedThreeStrikes
        } else {
            CredentialPresence::PresentVerified
        };
        let auditor = if !rec.auditor_present {
            CredentialPresence::AbsentVerified
        } else if rec.auditor_failures >= 3 {
            CredentialPresence::BlockedThreeStrikes
        } else {
            CredentialPresence::PresentVerified
        };
        Ok(CodePresenceSummary {
            director,
            auditor,
            credential_epoch: CredentialEpoch(rec.credential_epoch),
            director_failures: rec.director_failures,
            auditor_failures: rec.auditor_failures,
            auditor_expires_utc_s: rec.auditor_expires_utc_s,
        })
    }

    fn create_director_code(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        secret: SecretHandle,
    ) -> CommitOutcome<()> {
        let Some(new_revision) = expected_rev.next() else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        let Ok(maybe_rec) = self.load_verified(audit_id) else {
            return CommitOutcome::Unknown {
                intent_id: new_revision.0,
                reason: UnknownCommitReason::KeyRemovedMidWrite,
            };
        };
        let Some(mut rec) = maybe_rec else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        if rec.director_present {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        }
        let Ok(verifier) = self
            .slab
            .compute_verifier(secret, &rec.salt, b"DIRECTOR-V1")
        else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        rec.director_present = true;
        rec.director_verifier = verifier;
        rec.director_failures = 0;
        if self.save_record(rec).is_err() {
            return CommitOutcome::Unknown {
                intent_id: new_revision.0,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        CommitOutcome::Confirmed {
            new_revision,
            value: (),
        }
    }

    fn verify_director_code(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        secret: SecretHandle,
    ) -> CommitOutcome<AuthVerification> {
        let Some(new_revision) = expected_rev.next() else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        let Ok(maybe_rec) = self.load_verified(audit_id) else {
            return CommitOutcome::Unknown {
                intent_id: new_revision.0,
                reason: UnknownCommitReason::KeyRemovedMidWrite,
            };
        };
        let Some(mut rec) = maybe_rec else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        if !rec.director_present {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        }
        if rec.director_failures >= 3 {
            return CommitOutcome::Confirmed {
                new_revision,
                value: AuthVerification::LockedThreeStrikes,
            };
        }
        let Ok(candidate) = self
            .slab
            .compute_verifier(secret, &rec.salt, b"DIRECTOR-V1")
        else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        if candidate == rec.director_verifier {
            rec.director_failures = 0;
            if self.save_record(rec).is_err() {
                return CommitOutcome::Unknown {
                    intent_id: new_revision.0,
                    reason: UnknownCommitReason::ReadbackVerificationFailed,
                };
            }
            return CommitOutcome::Confirmed {
                new_revision,
                value: AuthVerification::Authenticated {
                    authority: AuthorityContext::Director {
                        auth_revision: new_revision,
                    },
                },
            };
        }
        // Persist incremented failure counter BEFORE announcing the failure result!
        rec.director_failures = rec.director_failures.saturating_add(1).min(3);
        if self.save_record(rec).is_err() {
            return CommitOutcome::Unknown {
                intent_id: new_revision.0,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        let value = if rec.director_failures >= 3 {
            AuthVerification::LockedThreeStrikes
        } else {
            AuthVerification::Rejected {
                remaining_attempts: 3 - rec.director_failures,
            }
        };
        CommitOutcome::Confirmed {
            new_revision,
            value,
        }
    }

    fn issue_auditor_code_72h(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        director_secret: SecretHandle,
        _issued_at_utc_s: u64,
    ) -> CommitOutcome<AuditorCodeIssuance> {
        let Some(new_revision) = expected_rev.next() else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        let auth = self.verify_director_code(audit_id, expected_rev, director_secret);
        match auth {
            CommitOutcome::Confirmed {
                value: AuthVerification::Authenticated { .. },
                ..
            } => {}
            CommitOutcome::Unknown { intent_id, reason } => {
                return CommitOutcome::Unknown { intent_id, reason };
            }
            CommitOutcome::Conflict { expected, actual } => {
                return CommitOutcome::Conflict { expected, actual };
            }
            CommitOutcome::AlreadyConfirmed { .. } => {
                return CommitOutcome::NoEffect {
                    current_revision: expected_rev,
                };
            }
            CommitOutcome::NoEffect { .. }
            | CommitOutcome::Confirmed {
                value:
                    AuthVerification::Rejected { .. }
                    | AuthVerification::LockedThreeStrikes
                    | AuthVerification::ExpiredOrRevoked,
                ..
            } => {
                return CommitOutcome::NoEffect {
                    current_revision: expected_rev,
                };
            }
        }
        let Ok(maybe_rec) = self.load_verified(audit_id) else {
            return CommitOutcome::Unknown {
                intent_id: new_revision.0,
                reason: UnknownCommitReason::KeyRemovedMidWrite,
            };
        };
        let Some(mut rec) = maybe_rec else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        let next_epoch = CredentialEpoch(rec.credential_epoch.saturating_add(1));
        let mut raw_code = [0u8; 12];
        if getrandom::fill(&mut raw_code).is_err() {
            return CommitOutcome::Unknown {
                intent_id: new_revision.0,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
        for byte in &mut raw_code {
            *byte = ALPHABET[(*byte & 0x1F) as usize];
        }
        let Ok(display_handle) = self.slab.stage_secret(2, 2, 2, &raw_code) else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        let epoch_tag = next_epoch.0.to_le_bytes();
        let Ok(verifier) = self
            .slab
            .compute_verifier(display_handle, &rec.salt, &epoch_tag)
        else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        rec.auditor_present = true;
        rec.auditor_verifier = verifier;
        rec.auditor_failures = 0;
        rec.credential_epoch = next_epoch.0;
        rec.auditor_first_used_utc_s = 0;
        rec.auditor_expires_utc_s = 0;
        if self.save_record(rec).is_err() {
            return CommitOutcome::Unknown {
                intent_id: new_revision.0,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        CommitOutcome::Confirmed {
            new_revision,
            value: AuditorCodeIssuance {
                new_epoch: next_epoch,
                display_handle,
                expires_at_utc_s: 0,
            },
        }
    }

    fn verify_auditor_code(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        secret: SecretHandle,
        scope_bound: ScopeVersion,
        now_utc_s: u64,
    ) -> CommitOutcome<AuthVerification> {
        let Some(new_revision) = expected_rev.next() else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        let Ok(maybe_rec) = self.load_verified(audit_id) else {
            return CommitOutcome::Unknown {
                intent_id: new_revision.0,
                reason: UnknownCommitReason::KeyRemovedMidWrite,
            };
        };
        let Some(mut rec) = maybe_rec else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        if !rec.auditor_present || rec.credential_epoch == 0 {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        }
        if rec.auditor_failures >= 3 {
            return CommitOutcome::Confirmed {
                new_revision,
                value: AuthVerification::LockedThreeStrikes,
            };
        }
        let epoch_tag = rec.credential_epoch.to_le_bytes();
        let Ok(candidate) = self.slab.compute_verifier(secret, &rec.salt, &epoch_tag) else {
            return CommitOutcome::NoEffect {
                current_revision: expected_rev,
            };
        };
        if candidate == rec.auditor_verifier {
            if rec.auditor_expires_utc_s != 0 && now_utc_s >= rec.auditor_expires_utc_s {
                return CommitOutcome::Confirmed {
                    new_revision,
                    value: AuthVerification::ExpiredOrRevoked,
                };
            }
            if rec.auditor_expires_utc_s == 0 {
                rec.auditor_first_used_utc_s = now_utc_s;
                rec.auditor_expires_utc_s = now_utc_s.saturating_add(AUDITOR_VALIDITY_72H_SECONDS);
            }
            rec.auditor_failures = 0;
            if self.save_record(rec).is_err() {
                return CommitOutcome::Unknown {
                    intent_id: new_revision.0,
                    reason: UnknownCommitReason::ReadbackVerificationFailed,
                };
            }
            return CommitOutcome::Confirmed {
                new_revision,
                value: AuthVerification::Authenticated {
                    authority: AuthorityContext::Auditor {
                        epoch: CredentialEpoch(rec.credential_epoch),
                        scope_bound,
                    },
                },
            };
        }
        rec.auditor_failures = rec.auditor_failures.saturating_add(1).min(3);
        if self.save_record(rec).is_err() {
            return CommitOutcome::Unknown {
                intent_id: new_revision.0,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        let value = if rec.auditor_failures >= 3 {
            AuthVerification::LockedThreeStrikes
        } else {
            AuthVerification::Rejected {
                remaining_attempts: 3 - rec.auditor_failures,
            }
        };
        CommitOutcome::Confirmed {
            new_revision,
            value,
        }
    }

    fn open_export_secret_session_60s(
        &mut self,
        published_ref: ArtifactRef,
        now_mono_ms: u64,
    ) -> Result<EphemeralSecretSession, PortError> {
        let mut secret_bytes = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *secret_bytes).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        self.open_export_secret_session_60s_with(&secret_bytes[..], published_ref, now_mono_ms)
    }

    fn mask_and_zeroize_all_secrets(&mut self) {
        self.slab.zeroize_all();
    }
}
