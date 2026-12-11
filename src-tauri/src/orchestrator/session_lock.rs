//! Persistent session lock (D30).
//!
//! The ten-minute inactivity lock is a security state that must survive an application
//! restart. The snapshot carries an `inactivity_locked` mirror, but the supervisor does not
//! commit a snapshot when the lock engages. This module writes a small authoritative record
//! on the mission directory and verifies it again on open.
//!
//! In PRODUCTION the record is authenticated with the volume-level `K_mac`; in TEST it is a
//! local `0600` record. An unreadable or unauthenticated record is never treated as absent:
//! the session opens locked and requires the Director code.

use aak_ports::{AuditId, AuthorityContext, CredentialEpoch, Revision, ScopeVersion};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Record schema.
pub(super) const SESSION_LOCK_SCHEMA: &str = "AAK-SESSION-LOCK-V1";
/// Record filename inside the mission directory.
pub(super) const SESSION_LOCK_FILE: &str = "session_lock.json";
/// Maximum accepted record size.
const MAX_SESSION_LOCK_BYTES: u64 = 8 * 1024;
/// MAC domain separator.
const MAC_DOMAIN: &[u8] = b"AAK-SESSION-LOCK-V1";
/// Production protection label.
const PROTECTION_K_MAC: &str = "K_MAC";
/// Test protection label.
const PROTECTION_UNPROTECTED: &str = "UNPROTECTED";

/// Persisted session lock.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SessionLockRecord {
    /// Schema, exactly `AAK-SESSION-LOCK-V1`.
    pub schema: String,
    /// Mission identifier, hex encoded.
    pub audit_id: String,
    /// Credential epoch at lock time.
    pub credential_epoch: u32,
    /// Lock timestamp, zero when qualified time was unavailable.
    pub locked_at_utc_s: u64,
    /// Stable reason (`INACTIVITY_10M`).
    pub reason: String,
    /// Interrupted role (`DIRECTOR` or `AUDITOR`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interrupted_role: Option<String>,
    /// Interrupted Auditor delegation epoch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interrupted_epoch: Option<u32>,
    /// Interrupted Auditor scope version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interrupted_scope: Option<u32>,
    /// Interrupted Director auth revision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interrupted_auth_revision: Option<u64>,
    /// `K_MAC` in PRODUCTION, `UNPROTECTED` in TEST.
    pub protection: String,
    /// HMAC-SHA256 hex, absent when unprotected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac: Option<String>,
}

impl SessionLockRecord {
    /// Rebuilds the authority that was interrupted by the lock.
    #[must_use]
    pub fn interrupted_authority(&self) -> Option<AuthorityContext> {
        match self.interrupted_role.as_deref() {
            Some("AUDITOR") => Some(AuthorityContext::Auditor {
                epoch: CredentialEpoch(self.interrupted_epoch?),
                scope_bound: ScopeVersion(self.interrupted_scope?),
            }),
            Some("DIRECTOR") => Some(AuthorityContext::Director {
                auth_revision: Revision(self.interrupted_auth_revision?),
            }),
            _ => None,
        }
    }
}

/// Result of reading the persisted lock.
pub(super) enum SessionLockState {
    /// No record exists. The snapshot mirror decides.
    Absent,
    /// A valid record exists.
    Locked(SessionLockRecord),
    /// The record exists but is malformed, foreign, or unauthenticated.
    Unverified,
}

/// Absolute path of the lock record.
#[must_use]
pub(super) fn path(mission_dir: &Path) -> PathBuf {
    mission_dir.join(SESSION_LOCK_FILE)
}

/// Writes the lock record before the supervisor returns the lock signal.
///
/// # Errors
/// Returns `Err(())` when the record cannot be built or written. The caller keeps the
/// in-memory lock and surfaces a persistence failure; it never treats the lock as absent.
pub(super) fn write(
    mission_dir: &Path,
    audit_id: AuditId,
    credential_epoch: CredentialEpoch,
    locked_at_utc_s: u64,
    interrupted: Option<AuthorityContext>,
    k_mac: Option<&[u8; 32]>,
    production: bool,
) -> Result<(), ()> {
    let mut record = SessionLockRecord {
        schema: SESSION_LOCK_SCHEMA.to_owned(),
        audit_id: aak_ports::hex_encode(&audit_id.0),
        credential_epoch: credential_epoch.0,
        locked_at_utc_s,
        reason: "INACTIVITY_10M".to_owned(),
        interrupted_role: None,
        interrupted_epoch: None,
        interrupted_scope: None,
        interrupted_auth_revision: None,
        protection: PROTECTION_UNPROTECTED.to_owned(),
        mac: None,
    };
    match interrupted {
        Some(AuthorityContext::Auditor { epoch, scope_bound }) => {
            record.interrupted_role = Some("AUDITOR".to_owned());
            record.interrupted_epoch = Some(epoch.0);
            record.interrupted_scope = Some(scope_bound.0);
        }
        Some(AuthorityContext::Director { auth_revision }) => {
            record.interrupted_role = Some("DIRECTOR".to_owned());
            record.interrupted_auth_revision = Some(auth_revision.0);
        }
        Some(AuthorityContext::BootstrapOnboardingOnly) | Some(AuthorityContext::None) | None => {}
    }
    if production {
        let key = k_mac.ok_or(())?;
        record.protection = PROTECTION_K_MAC.to_owned();
        record.mac = Some(aak_ports::hex_encode(
            &compute_mac(&record, key).map_err(|_| ())?,
        ));
    }
    let bytes = serde_json::to_vec_pretty(&record).map_err(|_| ())?;
    write_atomic(&path(mission_dir), &bytes)
}

/// Reads and authenticates the lock record.
///
/// A malformed, foreign, or unauthenticated record returns [`SessionLockState::Unverified`].
/// It is never downgraded to [`SessionLockState::Absent`].
#[must_use]
pub(super) fn read(
    mission_dir: &Path,
    audit_id: AuditId,
    k_mac: Option<&[u8; 32]>,
    production: bool,
) -> SessionLockState {
    let bytes = match read_bounded(&path(mission_dir)) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return SessionLockState::Absent,
        Err(()) => return SessionLockState::Unverified,
    };
    let record: SessionLockRecord = match serde_json::from_slice(&bytes) {
        Ok(record) => record,
        Err(_) => return SessionLockState::Unverified,
    };
    if record.schema != SESSION_LOCK_SCHEMA
        || record.audit_id != aak_ports::hex_encode(&audit_id.0)
        || record.reason != "INACTIVITY_10M"
    {
        return SessionLockState::Unverified;
    }
    match record.protection.as_str() {
        PROTECTION_K_MAC => {
            let Some(key) = k_mac else {
                return SessionLockState::Unverified;
            };
            let Some(encoded) = record.mac.as_deref() else {
                return SessionLockState::Unverified;
            };
            let Ok(decoded) = aak_ports::hex_decode(encoded) else {
                return SessionLockState::Unverified;
            };
            let Ok(verifier) = mac_verifier(&record, key) else {
                return SessionLockState::Unverified;
            };
            if verifier.verify_slice(&decoded).is_err() {
                return SessionLockState::Unverified;
            }
        }
        PROTECTION_UNPROTECTED if !production => {}
        _ => return SessionLockState::Unverified,
    }
    SessionLockState::Locked(record)
}

/// Removes the lock record after a successful Director unlock.
///
/// # Errors
/// Returns the underlying I/O error. A missing file is not an error.
pub(super) fn clear(mission_dir: &Path) -> std::io::Result<()> {
    match fs::remove_file(path(mission_dir)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn compute_mac(record: &SessionLockRecord, key: &[u8; 32]) -> Result<[u8; 32], ()> {
    let verifier = mac_verifier(record, key)?;
    Ok(verifier.finalize().into_bytes().into())
}

fn mac_verifier(record: &SessionLockRecord, key: &[u8; 32]) -> Result<Hmac<Sha256>, ()> {
    let mut canonical = record.clone();
    canonical.mac = None;
    let bytes = serde_json::to_vec(&canonical).map_err(|_| ())?;
    let mut verifier = Hmac::<Sha256>::new_from_slice(key).map_err(|_| ())?;
    verifier.update(MAC_DOMAIN);
    verifier.update(&bytes);
    Ok(verifier)
}

fn read_bounded(path: &Path) -> Result<Option<Vec<u8>>, ()> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
    };
    if !metadata.file_type().is_file() || metadata.len() > MAX_SESSION_LOCK_BYTES {
        return Err(());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let file = options.open(path).map_err(|_| ())?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_SESSION_LOCK_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| ())?;
    if bytes.len() as u64 > MAX_SESSION_LOCK_BYTES {
        return Err(());
    }
    Ok(Some(bytes))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), ()> {
    let parent = path.parent().ok_or(())?;
    fs::create_dir_all(parent).map_err(|_| ())?;
    let tmp = path.with_extension("tmp");
    let _ = fs::remove_file(&tmp);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp).map_err(|_| ())?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| ())?;
    drop(file);
    fs::rename(&tmp, path).map_err(|_| ())?;
    #[cfg(unix)]
    if let Ok(directory) = fs::File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "aak-session-lock-{label}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        dir
    }

    fn ids() -> (AuditId, [u8; 32]) {
        (AuditId([0x11; 16]), [0x42; 32])
    }

    #[test]
    fn production_record_round_trips_and_authenticates() {
        let dir = temp_dir("round_trip");
        let (audit, key) = ids();
        let interrupted = Some(AuthorityContext::Auditor {
            epoch: CredentialEpoch(7),
            scope_bound: ScopeVersion(3),
        });
        write(
            &dir,
            audit,
            CredentialEpoch(7),
            1_700_000_000,
            interrupted,
            Some(&key),
            true,
        )
        .expect("write");
        match read(&dir, audit, Some(&key), true) {
            SessionLockState::Locked(record) => {
                assert_eq!(
                    record.interrupted_authority(),
                    Some(AuthorityContext::Auditor {
                        epoch: CredentialEpoch(7),
                        scope_bound: ScopeVersion(3),
                    })
                );
            }
            _ => panic!("expected locked"),
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn tampered_or_foreign_record_is_unverified() {
        let dir = temp_dir("tampered");
        let (audit, key) = ids();
        write(&dir, audit, CredentialEpoch(1), 1, None, Some(&key), true).expect("write");
        assert!(matches!(
            read(&dir, AuditId([0x12; 16]), Some(&key), true),
            SessionLockState::Unverified
        ));
        assert!(matches!(
            read(&dir, audit, Some(&[0x43; 32]), true),
            SessionLockState::Unverified
        ));
        let mut bytes = fs::read(path(&dir)).expect("read");
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;
        fs::write(path(&dir), bytes).expect("tamper");
        assert!(matches!(
            read(&dir, audit, Some(&key), true),
            SessionLockState::Unverified
        ));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn unprotected_record_is_refused_in_production() {
        let dir = temp_dir("unprotected");
        let (audit, _) = ids();
        write(&dir, audit, CredentialEpoch(1), 1, None, None, false).expect("write");
        assert!(matches!(
            read(&dir, audit, None, true),
            SessionLockState::Unverified
        ));
        assert!(matches!(
            read(&dir, audit, None, false),
            SessionLockState::Locked(_)
        ));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn clear_is_idempotent() {
        let dir = temp_dir("clear");
        let (audit, key) = ids();
        write(&dir, audit, CredentialEpoch(1), 1, None, Some(&key), true).expect("write");
        clear(&dir).expect("clear");
        assert!(matches!(
            read(&dir, audit, Some(&key), true),
            SessionLockState::Absent
        ));
        clear(&dir).expect("clear again");
        let _ = fs::remove_dir_all(dir);
    }
}
