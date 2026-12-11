//! Transactional 2-phase volume store (`intent` -> `fsync` -> `commit` -> `SHA-256` readback)
//! on mounted directories `Clé A` and `Clé B`, with zero host fallback copy and laboratory
//! fault injection (`KEY_REMOVED`, `COMMIT_UNKNOWN`, `BACKUP_B_FAILED`).

use aak_ports::{
    hex_encode, sha256_digest, ArtifactKind, ArtifactRef, AssetId, AuditId, CapacityCheck,
    CommitOutcome, EvidenceOrigin, HostControlId, KeyAStatus, KeyBStatus, KeyPort, NetControlId,
    OperationalKeyAId, OriginTag, PortError, ReconciliationReport, Revision, StoreRecoveryPort,
    UnknownCommitReason,
};
use fs2::FileExt;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Snapshot v1 magic (integrity only, legacy).
const SNAPSHOT_MAGIC_V1: &[u8; 8] = b"AAKSNAP1";
/// Snapshot v2 magic (integrity + HMAC).
const SNAPSHOT_MAGIC_V2: &[u8; 8] = b"AAKSNAP2";
/// Domain separator for the snapshot MAC.
const SNAPSHOT_MAC_DOMAIN: &[u8] = b"AAK-SNAPSHOT-MAC-V1";
/// Legacy header: magic + body SHA-256.
const SNAPSHOT_HEADER_V1: usize = 40;
/// Authenticated header: magic + body SHA-256 + MAC.
const SNAPSHOT_HEADER_V2: usize = 72;

/// Result of a read-only `Backup B` reconciliation on `Clé B`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BackupBVerification {
    /// The expected backup file exists and matches the recorded digest/format.
    Confirmed(ArtifactRef),
    /// The backup file is absent; the write had no effect.
    NoEffect,
    /// The backup file exists but its content/size is inconsistent.
    Inconsistent,
}

/// Active laboratory fault flags shared with adapters during `TEST` runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct IncidentControl {
    /// Whether `Clé A` is currently simulated as unplugged.
    pub key_removed: bool,
    /// Whether the next commit should return `CommitOutcome::Unknown` after writing `intent`.
    pub force_next_commit_unknown: bool,
    /// Whether network context / discovery should be refused.
    pub network_refused: bool,
    /// Whether privilege elevation should be refused.
    pub elevation_refused: bool,
    /// Whether `Backup B` verification should fail.
    pub backup_b_failed: bool,
}

/// Writes `bytes` to `path`, calls `sync_all` (`fsync`), and reads the file back to verify its SHA-256.
/// Returns `true` when both paths resolve to the same volume/directory (symlink/alias included).
fn same_volume(left: &Path, right: &Path) -> bool {
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
    }
}

/// Verifies that a snapshot payload exists, has the `AAKSNAP1` envelope, matches the expected
/// body digest, and has the expected rounded size in KiB.
fn snapshot_payload_matches(
    path: &Path,
    expected_digest: [u8; 32],
    expected_len_kb: u16,
    snapshot_key: Option<&[u8; 32]>,
) -> bool {
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return false;
    }
    let Ok(payload) = fs::read(path) else {
        return false;
    };
    if payload.len() < 8 {
        return false;
    }
    let (digest_offset, body, declared_mac) = match &payload[..8] {
        magic if magic == SNAPSHOT_MAGIC_V2 && payload.len() >= SNAPSHOT_HEADER_V2 => {
            (8, &payload[SNAPSHOT_HEADER_V2..], Some(&payload[40..72]))
        }
        magic if magic == SNAPSHOT_MAGIC_V1 && payload.len() >= SNAPSHOT_HEADER_V1 => {
            (8, &payload[SNAPSHOT_HEADER_V1..], None)
        }
        _ => return false,
    };
    let stored_digest = &payload[digest_offset..digest_offset + 32];
    let actual_len_kb = u16::try_from(body.len().saturating_add(1023) / 1024).unwrap_or(u16::MAX);
    if stored_digest != expected_digest
        || sha256_digest(body) != expected_digest
        || actual_len_kb != expected_len_kb
    {
        return false;
    }
    match (snapshot_key, declared_mac) {
        (Some(key), Some(mac)) => snapshot_mac(key, &expected_digest, body).as_slice() == mac,
        (None, None) => true,
        _ => false,
    }
}

fn snapshot_mac(key: &[u8; 32], digest: &[u8; 32], body: &[u8]) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("fixed HMAC key length");
    mac.update(SNAPSHOT_MAC_DOMAIN);
    mac.update(digest);
    mac.update(body);
    mac.finalize().into_bytes().into()
}

/// Short stable prefix used in evidence, declaration, and closure file names.
fn id_prefix(id: &[u8; 16]) -> String {
    hex_encode(&id[..4])
}

/// Opens a record for write without following a symlink/reparse point.
fn open_record_no_follow(path: &Path) -> Result<File, PortError> {
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(PortError::IntegrityOrStorageFailure);
    }
    let mut options = OpenOptions::new();
    options.create(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
        options.custom_flags(libc::O_NOFOLLOW);
        options.truncate(true);
        options
            .open(path)
            .map_err(|_| PortError::IntegrityOrStorageFailure)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
        // Open the reparse point itself, reject it, and only then truncate a regular file.
        let file = options
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
        let is_reparse_point = file
            .metadata()
            .map_err(|_| PortError::IntegrityOrStorageFailure)?
            .file_attributes()
            & FILE_ATTRIBUTE_REPARSE_POINT
            != 0;
        if is_reparse_point {
            return Err(PortError::IntegrityOrStorageFailure);
        }
        file.set_len(0)
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
        Ok(file)
    }
    #[cfg(not(any(unix, windows)))]
    {
        options
            .truncate(true)
            .open(path)
            .map_err(|_| PortError::IntegrityOrStorageFailure)
    }
}

pub(crate) fn write_fsync_and_verify(path: &Path, bytes: &[u8]) -> Result<[u8; 32], PortError> {
    let expected = sha256_digest(bytes);
    let mut file = open_record_no_follow(path)?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| PortError::IntegrityOrStorageFailure)?;
    drop(file);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
    }

    let mut readback = Vec::with_capacity(bytes.len());
    File::open(path)
        .and_then(|mut f| f.read_to_end(&mut readback))
        .map_err(|_| PortError::IntegrityOrStorageFailure)?;
    if readback.len() != bytes.len() || sha256_digest(&readback) != expected {
        return Err(PortError::IntegrityOrStorageFailure);
    }
    Ok(expected)
}

/// Packs a 60-byte header + 4-byte magic = 64-byte header, + 32-byte SHA-256 = 96-byte commit record.
fn pack_record_header(
    audit_id: AuditId,
    target_rev: u64,
    kind: ArtifactKind,
    origin_tag: OriginTag,
    len_kb: u16,
    payload_sha256: [u8; 32],
) -> [u8; 64] {
    let mut hdr = [0u8; 64];
    hdr[0..4].copy_from_slice(b"AAK1");
    hdr[4] = kind as u8;
    hdr[5] = origin_tag as u8;
    hdr[6..8].copy_from_slice(&len_kb.to_le_bytes());
    hdr[8..16].copy_from_slice(&target_rev.to_le_bytes());
    hdr[16..32].copy_from_slice(&audit_id.0);
    hdr[32..64].copy_from_slice(&payload_sha256);
    hdr
}

fn unpack_commit_record(bytes: &[u8]) -> Option<(AuditId, u64, ArtifactRef)> {
    if bytes.len() != 96 || &bytes[0..4] != b"AAK1" {
        return None;
    }
    let expected_mac = sha256_digest(&bytes[0..64]);
    if bytes[64..96] != expected_mac {
        return None;
    }
    let kind = match bytes[4] {
        1 => ArtifactKind::StateSnapshot,
        2 => ArtifactKind::NetworkEvidence,
        3 => ArtifactKind::HostEvidence,
        4 => ArtifactKind::ReportProjection,
        5 => ArtifactKind::DeliverablePackage,
        6 => ArtifactKind::ActivationRecord,
        7 => ArtifactKind::Declaration,
        8 => ArtifactKind::ClosureRecord,
        _ => return None,
    };
    let origin_tag = match bytes[5] {
        0 => OriginTag::Real,
        1 => OriginTag::Simulated,
        _ => return None,
    };
    let len_kb = u16::from_le_bytes([bytes[6], bytes[7]]);
    let rev_u64 = u64::from_le_bytes(bytes[8..16].try_into().ok()?);
    let mut audit = [0u8; 16];
    audit.copy_from_slice(&bytes[16..32]);
    let mut sha256 = [0u8; 32];
    sha256.copy_from_slice(&bytes[32..64]);
    Some((
        AuditId(audit),
        rev_u64,
        ArtifactRef {
            sha256,
            revision: u32::try_from(rev_u64).unwrap_or(u32::MAX),
            len_kb,
            origin_tag,
            kind,
        },
    ))
}

const SLOT_MAGIC: &[u8; 4] = b"AAKJ";
const SLOT_RECORD_LEN: usize = 160;
const SLOT_COMMIT_OFFSET: usize = 12;
const SLOT_COMMIT_LEN: usize = 96;
const SLOT_DIGEST_OFFSET: usize = 108;

fn pack_slot_record(sequence: u64, commit_bytes: &[u8; SLOT_COMMIT_LEN]) -> [u8; SLOT_RECORD_LEN] {
    let mut out = [0u8; SLOT_RECORD_LEN];
    out[0..4].copy_from_slice(SLOT_MAGIC);
    out[4..12].copy_from_slice(&sequence.to_le_bytes());
    out[SLOT_COMMIT_OFFSET..SLOT_DIGEST_OFFSET].copy_from_slice(commit_bytes);
    let digest = sha256_digest(&out[0..SLOT_DIGEST_OFFSET]);
    out[SLOT_DIGEST_OFFSET..SLOT_DIGEST_OFFSET + 32].copy_from_slice(&digest);
    out
}

fn unpack_slot_record(bytes: &[u8]) -> Option<(u64, ArtifactRef)> {
    if bytes.len() != SLOT_RECORD_LEN || &bytes[0..4] != SLOT_MAGIC {
        return None;
    }
    let digest = sha256_digest(&bytes[0..SLOT_DIGEST_OFFSET]);
    if bytes[SLOT_DIGEST_OFFSET..SLOT_DIGEST_OFFSET + 32] != digest {
        return None;
    }
    let sequence = u64::from_le_bytes(bytes[4..12].try_into().ok()?);
    let mut commit = [0u8; SLOT_COMMIT_LEN];
    commit.copy_from_slice(&bytes[SLOT_COMMIT_OFFSET..SLOT_DIGEST_OFFSET]);
    let (_, record_sequence, artifact) = unpack_commit_record(&commit)?;
    if record_sequence != sequence {
        return None;
    }
    Some((sequence, artifact))
}

fn read_slot_from_dir(dir: &Path, slot: u8) -> Option<(u64, ArtifactRef)> {
    let path = dir.join(format!("journal_slot_{slot}.rec"));
    if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    unpack_slot_record(&bytes)
}

/// Mounted volume adapter for `Clé A` and `Clé B` implementing [`KeyPort`] and [`StoreRecoveryPort`].
#[derive(Debug)]
pub struct MountedVolumeAdapter {
    key_a_dir: PathBuf,
    key_b_dir: Option<PathBuf>,
    key_a_id: OperationalKeyAId,
    current_revision: Revision,
    pending_unknown_intent: Option<u64>,
    free_bytes_available: u64,
    capacity_simulated: bool,
    origin: EvidenceOrigin,
    /// Exclusive advisory lock held for the lifetime of this adapter.
    _lock_file: File,
    /// Optional `K_snapshot` authenticating new snapshots.
    snapshot_key: Option<Zeroizing<[u8; 32]>>,
    /// Laboratory fault injection controls.
    pub incidents: IncidentControl,
}

impl MountedVolumeAdapter {
    /// Creates and binds a mounted volume adapter on `key_a_dir` (and optional `key_b_dir`).
    ///
    /// Scans `key_a_dir` to recover the highest verified `commit_<rev>.rec` and detect any
    /// unreconciled `intent_<rev>.rec` left by an interrupted write.
    ///
    /// # Errors
    /// Returns [`PortError::KeyAAbsentOrInvalid`] if `key_a_dir` does not exist or binding fails.
    pub fn new(
        key_a_dir: PathBuf,
        key_b_dir: Option<PathBuf>,
        key_a_id: OperationalKeyAId,
        free_bytes_available: u64,
        origin: EvidenceOrigin,
    ) -> Result<Self, PortError> {
        if !key_a_dir.is_dir() {
            return Err(PortError::KeyAAbsentOrInvalid);
        }
        // Resolve the mounted-volume root once; every record write then stays under it.
        let key_a_dir = fs::canonicalize(&key_a_dir).map_err(|_| PortError::KeyAAbsentOrInvalid)?;
        let key_b_dir = match key_b_dir {
            Some(dir) if dir.exists() => {
                Some(fs::canonicalize(&dir).map_err(|_| PortError::KeyBAbsentOrInvalid)?)
            }
            other => other,
        };
        let lock_path = key_a_dir.join(".aak_store.lock");
        if fs::symlink_metadata(&lock_path).is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            return Err(PortError::IntegrityOrStorageFailure);
        }
        let mut lock_options = OpenOptions::new();
        lock_options
            .create(true)
            .read(true)
            .write(true)
            .truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            lock_options.custom_flags(libc::O_NOFOLLOW);
        }
        let lock_file = lock_options
            .open(&lock_path)
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
        lock_file
            .try_lock_exclusive()
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
        let manifest_path = key_a_dir.join("key_a_manifest.bin");
        if manifest_path.exists() {
            if fs::symlink_metadata(&manifest_path)
                .is_ok_and(|metadata| metadata.file_type().is_symlink())
            {
                return Err(PortError::KeyAAbsentOrInvalid);
            }
            let bytes = fs::read(&manifest_path).map_err(|_| PortError::KeyAAbsentOrInvalid)?;
            if bytes.as_slice() != key_a_id.0 {
                return Err(PortError::KeyAAbsentOrInvalid);
            }
        } else {
            write_fsync_and_verify(&manifest_path, &key_a_id.0)?;
        }

        let mut max_rev = 0u64;
        let mut pending_intent = None;
        for slot in 0..2u8 {
            if let Some((sequence, _)) = read_slot_from_dir(&key_a_dir, slot) {
                max_rev = max_rev.max(sequence);
            }
        }
        if let Ok(entries) = fs::read_dir(&key_a_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(s) = name.to_str() else { continue };
                if let Some(hex) = s
                    .strip_prefix("commit_")
                    .and_then(|v| v.strip_suffix(".rec"))
                {
                    if let Ok(rev) = hex.parse::<u64>() {
                        let bytes = fs::read(entry.path())
                            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
                        let Some((_, rec_rev, _)) = unpack_commit_record(&bytes) else {
                            return Err(PortError::IntegrityOrStorageFailure);
                        };
                        if rec_rev != rev {
                            return Err(PortError::IntegrityOrStorageFailure);
                        }
                        max_rev = max_rev.max(rev);
                    }
                } else if let Some(hex) = s
                    .strip_prefix("intent_")
                    .and_then(|v| v.strip_suffix(".rec"))
                {
                    if let Ok(rev) = hex.parse::<u64>() {
                        if !key_a_dir.join(format!("commit_{rev:08}.rec")).exists() {
                            pending_intent = Some(rev);
                        }
                    }
                }
            }
        }
        Ok(Self {
            key_a_dir,
            key_b_dir,
            key_a_id,
            current_revision: Revision(max_rev),
            pending_unknown_intent: pending_intent,
            free_bytes_available,
            capacity_simulated: matches!(origin, EvidenceOrigin::Simulated { .. }),
            origin,
            _lock_file: lock_file,
            snapshot_key: None,
            incidents: IncidentControl::default(),
        })
    }

    /// Enables authenticated snapshots with the volume-level `K_snapshot`.
    #[must_use]
    pub fn with_snapshot_key(mut self, key: [u8; 32]) -> Self {
        self.snapshot_key = Some(Zeroizing::new(key));
        self
    }

    /// Returns the current authoritative revision tracked on `Clé A`.
    #[must_use]
    pub const fn current_revision(&self) -> Revision {
        self.current_revision
    }

    /// Returns the pending unconfirmed `intent_id` if an interrupted write awaits reconciliation.
    #[must_use]
    pub const fn pending_unknown_intent(&self) -> Option<u64> {
        self.pending_unknown_intent
    }

    /// Sets the simulated available free space on `Clé A` in bytes.
    pub fn set_free_bytes_available(&mut self, bytes: u64) {
        self.free_bytes_available = bytes;
        self.capacity_simulated = true;
    }

    /// Persists a bounded raw host evidence payload on `Clé A` and returns its real `ArtifactRef`.
    ///
    /// The file is written with `fsync` and readback verification, then the journal records its
    /// SHA-256 and revision. No host fallback copy is created.
    ///
    /// # Errors
    /// Returns [`PortError`] if the payload is empty, the write/readback fails, or the commit is
    /// not confirmed.
    pub fn persist_evidence(
        &mut self,
        audit_id: AuditId,
        asset_id: AssetId,
        control: HostControlId,
        origin: EvidenceOrigin,
        raw: &[u8],
    ) -> Result<ArtifactRef, PortError> {
        self.persist_control_evidence(audit_id, asset_id, control as u8, origin, raw)
    }

    /// Persists a bounded raw network evidence payload on `Clé A` and returns its real `ArtifactRef`.
    ///
    /// Network codes use the `0x80 | control index` range so a network artifact can never collide
    /// with a host control artifact.
    ///
    /// # Errors
    /// Returns [`PortError`] if the payload is empty, the write/readback fails, or the commit is
    /// not confirmed.
    pub fn persist_network_evidence(
        &mut self,
        audit_id: AuditId,
        asset_id: AssetId,
        control: NetControlId,
        origin: EvidenceOrigin,
        raw: &[u8],
    ) -> Result<ArtifactRef, PortError> {
        self.persist_control_evidence(audit_id, asset_id, 0x80 | control.index(), origin, raw)
    }

    fn persist_control_evidence(
        &mut self,
        audit_id: AuditId,
        asset_id: AssetId,
        control_code: u8,
        origin: EvidenceOrigin,
        raw: &[u8],
    ) -> Result<ArtifactRef, PortError> {
        if raw.is_empty() {
            return Err(PortError::CapabilityUnavailable(1));
        }
        let digest = sha256_digest(raw);
        let audit_prefix = id_prefix(&audit_id.0);
        let asset_prefix = id_prefix(&asset_id.0);
        let path = self.key_a_dir.join(format!(
            "evidence_{audit_prefix}_{asset_prefix}_{:02x}_{:02x}{:02x}{:02x}{:02x}.bin",
            control_code, digest[0], digest[1], digest[2], digest[3]
        ));
        write_fsync_and_verify(&path, raw)?;
        let len_kb = u16::try_from(raw.len().saturating_add(1023) / 1024).unwrap_or(u16::MAX);
        let current = self.current_revision;
        match self.commit_artifact(
            audit_id,
            current,
            ArtifactKind::HostEvidence,
            origin,
            digest,
            len_kb,
        ) {
            CommitOutcome::Confirmed { value, .. }
            | CommitOutcome::AlreadyConfirmed { value, .. } => Ok(value),
            _ => Err(PortError::IntegrityOrStorageFailure),
        }
    }

    /// Persists a bounded H26 declaration payload on `Clé A` and returns its real `ArtifactRef`.
    ///
    /// The declaration is written with `fsync` and readback verification, then committed with
    /// [`ArtifactKind::Declaration`]. No host fallback copy is created.
    ///
    /// # Errors
    /// Returns [`PortError`] if the payload is empty, the write/readback fails, or the commit is
    /// not confirmed.
    pub fn persist_declaration(
        &mut self,
        audit_id: AuditId,
        asset_id: AssetId,
        raw: &[u8],
    ) -> Result<ArtifactRef, PortError> {
        if raw.is_empty() {
            return Err(PortError::CapabilityUnavailable(1));
        }
        let digest = sha256_digest(raw);
        let audit_prefix = id_prefix(&audit_id.0);
        let asset_prefix = id_prefix(&asset_id.0);
        let path = self.key_a_dir.join(format!(
            "declaration_{audit_prefix}_{asset_prefix}_{:02x}{:02x}{:02x}{:02x}.json",
            digest[0], digest[1], digest[2], digest[3]
        ));
        write_fsync_and_verify(&path, raw)?;
        let len_kb = u16::try_from(raw.len().saturating_add(1023) / 1024).unwrap_or(u16::MAX);
        let current = self.current_revision;
        match self.commit_artifact(
            audit_id,
            current,
            ArtifactKind::Declaration,
            EvidenceOrigin::Real,
            digest,
            len_kb,
        ) {
            CommitOutcome::Confirmed { value, .. }
            | CommitOutcome::AlreadyConfirmed { value, .. } => Ok(value),
            _ => Err(PortError::IntegrityOrStorageFailure),
        }
    }

    /// Persists a bounded closure record on `Clé A` with fsync/readback and a real revision.
    ///
    /// # Errors
    /// Returns [`PortError`] if the payload is empty, the write/readback fails, or the commit is
    /// not confirmed.
    pub fn persist_closure_record(
        &mut self,
        audit_id: AuditId,
        asset_id: AssetId,
        raw: &[u8],
    ) -> Result<ArtifactRef, PortError> {
        if raw.is_empty() {
            return Err(PortError::CapabilityUnavailable(1));
        }
        let digest = sha256_digest(raw);
        let audit_prefix = id_prefix(&audit_id.0);
        let asset_prefix = id_prefix(&asset_id.0);
        // One closure record per mission/asset: the stable name makes the record recoverable
        // after a restart without trusting the mutable snapshot.
        let path = self
            .key_a_dir
            .join(format!("closure_{audit_prefix}_{asset_prefix}.json"));
        write_fsync_and_verify(&path, raw)?;
        let len_kb = u16::try_from(raw.len().saturating_add(1023) / 1024).unwrap_or(u16::MAX);
        let current = self.current_revision;
        match self.commit_artifact(
            audit_id,
            current,
            ArtifactKind::ClosureRecord,
            EvidenceOrigin::Real,
            digest,
            len_kb,
        ) {
            CommitOutcome::Confirmed { value, .. }
            | CommitOutcome::AlreadyConfirmed { value, .. } => Ok(value),
            _ => Err(PortError::IntegrityOrStorageFailure),
        }
    }

    /// Reads the stable closure record for a mission/asset, if it exists.
    ///
    /// # Errors
    /// Returns [`PortError::IntegrityOrStorageFailure`] when the record exists but cannot be read.
    pub fn read_closure_record(
        &self,
        audit_id: AuditId,
        asset_id: AssetId,
    ) -> Result<Option<Vec<u8>>, PortError> {
        let audit_prefix = id_prefix(&audit_id.0);
        let asset_prefix = id_prefix(&asset_id.0);
        let path = self
            .key_a_dir
            .join(format!("closure_{audit_prefix}_{asset_prefix}.json"));
        match std::fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(PortError::IntegrityOrStorageFailure),
        }
    }

    /// Verifies that a closure record payload was committed in the journal for this mission.
    ///
    /// The stable closure file is not trusted on its own: the journal commit binds its SHA-256.
    ///
    /// # Errors
    /// Returns [`PortError::IntegrityOrStorageFailure`] when a commit record cannot be read or decoded.
    pub fn closure_record_is_committed(
        &self,
        audit_id: AuditId,
        raw: &[u8],
    ) -> Result<bool, PortError> {
        if raw.is_empty() {
            return Ok(false);
        }
        let expected = sha256_digest(raw);
        let entries =
            fs::read_dir(&self.key_a_dir).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if !name.starts_with("commit_") || !name.ends_with(".rec") {
                continue;
            }
            let bytes = fs::read(entry.path()).map_err(|_| PortError::IntegrityOrStorageFailure)?;
            let Some((record_audit, _, artifact)) = unpack_commit_record(&bytes) else {
                return Err(PortError::IntegrityOrStorageFailure);
            };
            if record_audit == audit_id
                && artifact.kind == ArtifactKind::ClosureRecord
                && artifact.sha256 == expected
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Writes a deterministic mission snapshot and commits its digest in the journal.
    ///
    /// File format: `AAKSNAP1` magic + 32-byte SHA-256 of the body + body.
    /// The snapshot file is verified by readback before the journal commit.
    pub fn write_snapshot(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        body: &[u8],
    ) -> CommitOutcome<ArtifactRef> {
        let Some(next_rev) = expected_rev.next() else {
            return CommitOutcome::NoEffect {
                current_revision: self.current_revision,
            };
        };
        let digest = sha256_digest(body);
        let mut payload = Vec::with_capacity(SNAPSHOT_HEADER_V2 + body.len());
        if let Some(key) = &self.snapshot_key {
            payload.extend_from_slice(SNAPSHOT_MAGIC_V2);
            payload.extend_from_slice(&digest);
            payload.extend_from_slice(&snapshot_mac(key, &digest, body));
        } else {
            payload.extend_from_slice(SNAPSHOT_MAGIC_V1);
            payload.extend_from_slice(&digest);
        }
        payload.extend_from_slice(body);
        let path = self
            .key_a_dir
            .join(format!("snapshot_{:08}.bin", next_rev.0));
        if write_fsync_and_verify(&path, &payload).is_err() {
            return CommitOutcome::Unknown {
                intent_id: next_rev.0,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        let len_kb = u16::try_from(body.len().saturating_add(1023) / 1024).unwrap_or(u16::MAX);
        let outcome = self.commit_artifact(
            audit_id,
            expected_rev,
            ArtifactKind::StateSnapshot,
            self.origin,
            digest,
            len_kb,
        );
        match outcome {
            CommitOutcome::Confirmed { .. }
            | CommitOutcome::AlreadyConfirmed { .. }
            | CommitOutcome::Unknown { .. } => outcome,
            CommitOutcome::NoEffect { .. } | CommitOutcome::Conflict { .. } => {
                // Proven no-effect/conflict: the orphan payload is removed. An UNKNOWN outcome
                // keeps it for reconciliation (1A-01).
                let _ = fs::remove_file(&path);
                outcome
            }
        }
    }

    /// Reads the latest committed mission snapshot, verifying its magic and SHA-256.
    ///
    /// # Errors
    /// Returns [`PortError::IntegrityOrStorageFailure`] if the latest snapshot is corrupt or lacks
    /// its corresponding commit record.
    pub fn latest_snapshot(&self) -> Result<Option<(Revision, Vec<u8>)>, PortError> {
        let mut revisions = Vec::new();
        let entries =
            fs::read_dir(&self.key_a_dir).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if let Some(hex) = name
                .strip_prefix("snapshot_")
                .and_then(|value| value.strip_suffix(".bin"))
            {
                if let Ok(rev) = hex.parse::<u64>() {
                    revisions.push(rev);
                }
            } else if let Some(hex) = name
                .strip_prefix("commit_")
                .and_then(|value| value.strip_suffix(".rec"))
            {
                if let Ok(rev) = hex.parse::<u64>() {
                    revisions.push(rev);
                }
            }
        }
        revisions.sort_unstable_by(|left, right| right.cmp(left));
        revisions.dedup();
        for rev in revisions {
            let commit_path = self.commit_path(rev);
            if !commit_path.exists() {
                // A crash between the snapshot write and its journal commit leaves an orphan.
                // It is never treated as committed; keep looking for the last committed snapshot.
                continue;
            }
            let commit_bytes =
                fs::read(&commit_path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
            let Some((_, record_revision, record_artifact)) = unpack_commit_record(&commit_bytes)
            else {
                return Err(PortError::IntegrityOrStorageFailure);
            };
            if record_revision != rev {
                return Err(PortError::IntegrityOrStorageFailure);
            }
            if record_artifact.kind != ArtifactKind::StateSnapshot {
                continue;
            }
            let path = self.key_a_dir.join(format!("snapshot_{rev:08}.bin"));
            if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
                return Err(PortError::IntegrityOrStorageFailure);
            }
            let payload = fs::read(&path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
            if payload.len() < 8 {
                return Err(PortError::IntegrityOrStorageFailure);
            }
            let (digest_bytes, body, declared_mac) = match &payload[..8] {
                magic if magic == SNAPSHOT_MAGIC_V2 => {
                    if payload.len() < SNAPSHOT_HEADER_V2 {
                        return Err(PortError::IntegrityOrStorageFailure);
                    }
                    (
                        &payload[8..40],
                        &payload[SNAPSHOT_HEADER_V2..],
                        Some(&payload[40..72]),
                    )
                }
                magic if magic == SNAPSHOT_MAGIC_V1 => {
                    if payload.len() < SNAPSHOT_HEADER_V1 {
                        return Err(PortError::IntegrityOrStorageFailure);
                    }
                    (&payload[8..40], &payload[SNAPSHOT_HEADER_V1..], None)
                }
                _ => return Err(PortError::IntegrityOrStorageFailure),
            };
            let digest: [u8; 32] = digest_bytes
                .try_into()
                .map_err(|_| PortError::IntegrityOrStorageFailure)?;
            if sha256_digest(body) != digest || record_artifact.sha256 != digest {
                return Err(PortError::IntegrityOrStorageFailure);
            }
            match (&self.snapshot_key, declared_mac) {
                (Some(key), Some(mac)) => {
                    let expected = snapshot_mac(key, &digest, body);
                    if expected.as_slice() != mac {
                        return Err(PortError::IntegrityOrStorageFailure);
                    }
                }
                (Some(_), None) => {
                    // A production-key store never downgrades to a legacy integrity-only
                    // snapshot; the same rule prevents stripping the v2 header.
                    return Err(PortError::IntegrityOrStorageFailure);
                }
                (None, Some(_)) => {
                    // An authenticated snapshot cannot be verified without the key.
                    return Err(PortError::IntegrityOrStorageFailure);
                }
                (None, None) => {}
            }
            return Ok(Some((Revision(rev), body.to_vec())));
        }
        Ok(None)
    }

    fn slot_path(&self, slot: u8) -> PathBuf {
        self.key_a_dir.join(format!("journal_slot_{slot}.rec"))
    }

    fn read_slot(&self, slot: u8) -> Option<(u64, ArtifactRef)> {
        let bytes = fs::read(self.slot_path(slot)).ok()?;
        unpack_slot_record(&bytes)
    }

    fn write_slot(
        &self,
        sequence: u64,
        commit_bytes: &[u8; SLOT_COMMIT_LEN],
    ) -> Result<(), PortError> {
        let slot = (sequence % 2) as u8;
        let record = pack_slot_record(sequence, commit_bytes);
        write_fsync_and_verify(&self.slot_path(slot), &record).map(|_| ())
    }

    fn intent_path(&self, rev: u64) -> PathBuf {
        self.key_a_dir.join(format!("intent_{rev:08}.rec"))
    }

    fn commit_path(&self, rev: u64) -> PathBuf {
        self.key_a_dir.join(format!("commit_{rev:08}.rec"))
    }

    fn check_key_a_online(&self) -> Result<(), PortError> {
        if self.incidents.key_removed || !self.key_a_dir.is_dir() {
            return Err(PortError::KeyAAbsentOrInvalid);
        }
        Ok(())
    }

    /// Writes a real, versioned `Backup B` package to `Clé B`, verifies readback, and commits it.
    ///
    /// The caller is responsible for validating the package manifest (OD-12 fields, secret
    /// exclusion, file hashes) before calling this method.
    ///
    /// # Errors
    /// Returns [`CommitOutcome::Unknown`] on interrupted/readback failure, `NoEffect` on a proven
    /// failure, and `Confirmed`/`AlreadyConfirmed` with a real [`ArtifactRef`] on success.
    pub fn execute_and_verify_backup_b_package(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        package: &[u8],
    ) -> CommitOutcome<ArtifactRef> {
        if let Some(pending_id) = self.pending_unknown_intent {
            return CommitOutcome::Unknown {
                intent_id: pending_id,
                reason: UnknownCommitReason::InjectedLabFault,
            };
        }
        if self.incidents.backup_b_failed || self.poll_key_b_status().is_err() {
            self.incidents.backup_b_failed = false;
            return CommitOutcome::NoEffect {
                current_revision: self.current_revision,
            };
        }
        let Some(ref b_dir) = self.key_b_dir else {
            return CommitOutcome::NoEffect {
                current_revision: self.current_revision,
            };
        };
        if package.is_empty() {
            return CommitOutcome::NoEffect {
                current_revision: self.current_revision,
            };
        }
        let b_path = b_dir.join(format!(
            "backup_b_{:08}.aakb",
            expected_rev.0.saturating_add(1)
        ));
        if write_fsync_and_verify(&b_path, package).is_err() {
            let id = expected_rev.0.saturating_add(1);
            // `Clé B` uncertainty is tracked by Stage 8 (`PendingUncertainty::BackupCommit`);
            // do not block `Clé A` snapshot commits with the store's A-side pending flag.
            return CommitOutcome::Unknown {
                intent_id: id,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        let digest = sha256_digest(package);
        let len_kb = u16::try_from(package.len().saturating_add(1023) / 1024).unwrap_or(u16::MAX);
        self.commit_artifact(
            audit_id,
            expected_rev,
            ArtifactKind::DeliverablePackage,
            EvidenceOrigin::Real,
            digest,
            len_kb,
        )
    }
}

impl KeyPort for MountedVolumeAdapter {
    fn poll_key_a_status(&self) -> Result<KeyAStatus, PortError> {
        self.check_key_a_online()?;
        let manifest_path = self.key_a_dir.join("key_a_manifest.bin");
        let bytes = fs::read(manifest_path).map_err(|_| PortError::KeyAAbsentOrInvalid)?;
        let integrity_verified = bytes.as_slice() == self.key_a_id.0;
        if !integrity_verified {
            return Err(PortError::KeyAAbsentOrInvalid);
        }
        Ok(KeyAStatus {
            key_a_id: self.key_a_id,
            integrity_verified,
            origin: self.origin,
        })
    }

    fn poll_key_b_status(&self) -> Result<KeyBStatus, PortError> {
        let Some(ref b_dir) = self.key_b_dir else {
            return Err(PortError::KeyBAbsentOrInvalid);
        };
        if !b_dir.is_dir() || same_volume(b_dir, &self.key_a_dir) {
            return Err(PortError::KeyBAbsentOrInvalid);
        }
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.subsec_nanos())
            .unwrap_or(0);
        let probe = b_dir.join(format!(".aak_write_probe_{}_{nonce}", std::process::id()));
        let mut probe_file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&probe)
            .map_err(|_| PortError::KeyBAbsentOrInvalid)?;
        probe_file
            .write_all(b"probe")
            .and_then(|()| probe_file.sync_all())
            .map_err(|_| PortError::KeyBAbsentOrInvalid)?;
        drop(probe_file);
        fs::remove_file(&probe).map_err(|_| PortError::KeyBAbsentOrInvalid)?;
        Ok(KeyBStatus {
            present_and_writable: true,
            origin: self.origin,
        })
    }

    fn check_key_a_free_bytes(&self, required_bytes: u64) -> Result<CapacityCheck, PortError> {
        self.check_key_a_online()?;
        let available = if self.capacity_simulated {
            self.free_bytes_available
        } else {
            fs2::available_space(&self.key_a_dir)
                .map_err(|_| PortError::IntegrityOrStorageFailure)?
        };
        if available >= required_bytes {
            Ok(CapacityCheck::Sufficient)
        } else {
            Ok(CapacityCheck::Insufficient {
                available,
                required: required_bytes,
            })
        }
    }
}

impl StoreRecoveryPort for MountedVolumeAdapter {
    fn commit_artifact(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        kind: ArtifactKind,
        origin: EvidenceOrigin,
        payload_sha256: [u8; 32],
        len_kb: u16,
    ) -> CommitOutcome<ArtifactRef> {
        if let Some(pending_id) = self.pending_unknown_intent {
            return CommitOutcome::Unknown {
                intent_id: pending_id,
                reason: UnknownCommitReason::InjectedLabFault,
            };
        }
        let Some(next_rev) = expected_rev.next() else {
            return CommitOutcome::NoEffect {
                current_revision: self.current_revision,
            };
        };
        if self.check_key_a_online().is_err() {
            self.pending_unknown_intent = Some(next_rev.0);
            return CommitOutcome::Unknown {
                intent_id: next_rev.0,
                reason: UnknownCommitReason::KeyRemovedMidWrite,
            };
        }
        let origin_tag = match origin {
            EvidenceOrigin::Real => OriginTag::Real,
            EvidenceOrigin::Simulated { .. } => OriginTag::Simulated,
        };
        if kind == ArtifactKind::StateSnapshot {
            let snapshot_path = self
                .key_a_dir
                .join(format!("snapshot_{:08}.bin", next_rev.0));
            if !snapshot_payload_matches(
                &snapshot_path,
                payload_sha256,
                len_kb,
                self.snapshot_key.as_deref(),
            ) {
                // A StateSnapshot commit without its payload is never a success (1A-01).
                return CommitOutcome::NoEffect {
                    current_revision: self.current_revision,
                };
            }
        }
        let commit_path = self.commit_path(next_rev.0);
        if self.current_revision == next_rev && commit_path.exists() {
            if let Ok(bytes) = fs::read(&commit_path) {
                if let Some((rec_audit, _, art)) = unpack_commit_record(&bytes) {
                    if rec_audit == audit_id && art.sha256 == payload_sha256 && art.kind == kind {
                        return CommitOutcome::AlreadyConfirmed {
                            revision: next_rev,
                            value: art,
                        };
                    }
                }
            }
        }
        if expected_rev != self.current_revision {
            return CommitOutcome::Conflict {
                expected: expected_rev,
                actual: self.current_revision,
            };
        }
        let required_bytes = u64::from(len_kb).saturating_mul(1024);
        if self.free_bytes_available < required_bytes {
            return CommitOutcome::NoEffect {
                current_revision: self.current_revision,
            };
        }

        // Phase 1: Write intent record + fsync on Clé A.
        let hdr = pack_record_header(
            audit_id,
            next_rev.0,
            kind,
            origin_tag,
            len_kb,
            payload_sha256,
        );
        let intent_path = self.intent_path(next_rev.0);
        if write_fsync_and_verify(&intent_path, &hdr).is_err() {
            self.pending_unknown_intent = Some(next_rev.0);
            return CommitOutcome::Unknown {
                intent_id: next_rev.0,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }

        if self.incidents.force_next_commit_unknown {
            self.incidents.force_next_commit_unknown = false;
            self.pending_unknown_intent = Some(next_rev.0);
            return CommitOutcome::Unknown {
                intent_id: next_rev.0,
                reason: UnknownCommitReason::InjectedLabFault,
            };
        }

        // Phase 2: Write commit record + SHA-256 MAC + fsync + readback verification on Clé A.
        let mut commit_bytes = [0u8; 96];
        commit_bytes[0..64].copy_from_slice(&hdr);
        let mac = sha256_digest(&hdr);
        commit_bytes[64..96].copy_from_slice(&mac);
        if write_fsync_and_verify(&commit_path, &commit_bytes).is_err() {
            self.pending_unknown_intent = Some(next_rev.0);
            return CommitOutcome::Unknown {
                intent_id: next_rev.0,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        if self.write_slot(next_rev.0, &commit_bytes).is_err() {
            self.pending_unknown_intent = Some(next_rev.0);
            return CommitOutcome::Unknown {
                intent_id: next_rev.0,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        let _ = fs::remove_file(&intent_path);
        self.free_bytes_available = self.free_bytes_available.saturating_sub(required_bytes);
        self.current_revision = next_rev;
        CommitOutcome::Confirmed {
            new_revision: next_rev,
            value: ArtifactRef {
                sha256: payload_sha256,
                revision: u32::try_from(next_rev.0).unwrap_or(u32::MAX),
                len_kb,
                origin_tag,
                kind,
            },
        }
    }

    fn reconcile_unknown_intent(
        &mut self,
        audit_id: AuditId,
        intent_id: u64,
    ) -> Result<ReconciliationReport, PortError> {
        self.check_key_a_online()?;
        let commit_path = self.commit_path(intent_id);
        let intent_path = self.intent_path(intent_id);
        if commit_path.exists() {
            let bytes = fs::read(&commit_path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
            let Some((rec_audit, rev_u64, artifact_ref)) = unpack_commit_record(&bytes) else {
                return Ok(ReconciliationReport::InconsistentBlocked);
            };
            if rec_audit != audit_id || rev_u64 != intent_id {
                return Ok(ReconciliationReport::InconsistentBlocked);
            }
            if artifact_ref.kind == ArtifactKind::StateSnapshot {
                let snapshot_path = self.key_a_dir.join(format!("snapshot_{intent_id:08}.bin"));
                if !snapshot_payload_matches(
                    &snapshot_path,
                    artifact_ref.sha256,
                    artifact_ref.len_kb,
                    self.snapshot_key.as_deref(),
                ) {
                    return Ok(ReconciliationReport::InconsistentBlocked);
                }
            }
            let _ = fs::remove_file(&intent_path);
            if self.current_revision.0 < intent_id {
                self.current_revision = Revision(intent_id);
            }
            if self.pending_unknown_intent == Some(intent_id) {
                self.pending_unknown_intent = None;
            }
            return Ok(ReconciliationReport::ResolvedCommitted {
                verified_revision: self.current_revision,
                artifact_ref,
            });
        }
        if let Some((sequence, artifact_ref)) = self.read_slot((intent_id % 2) as u8) {
            if sequence == intent_id {
                let _ = fs::remove_file(&intent_path);
                if self.current_revision.0 < intent_id {
                    self.current_revision = Revision(intent_id);
                }
                if self.pending_unknown_intent == Some(intent_id) {
                    self.pending_unknown_intent = None;
                }
                return Ok(ReconciliationReport::ResolvedCommitted {
                    verified_revision: self.current_revision,
                    artifact_ref,
                });
            }
        }
        if intent_path.exists() {
            let _ = fs::remove_file(&intent_path);
        }
        if self.pending_unknown_intent == Some(intent_id) {
            self.pending_unknown_intent = None;
        }
        Ok(ReconciliationReport::ResolvedNoEffect {
            verified_revision: self.current_revision,
        })
    }

    fn publish_and_verify_deliverable(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        plan_digest: [u8; 32],
        package_sha256: [u8; 32],
        len_kb: u16,
    ) -> CommitOutcome<ArtifactRef> {
        if let Some(pending_id) = self.pending_unknown_intent {
            return CommitOutcome::Unknown {
                intent_id: pending_id,
                reason: UnknownCommitReason::InjectedLabFault,
            };
        }
        if self.check_key_a_online().is_err() {
            let id = expected_rev.0.saturating_add(1);
            self.pending_unknown_intent = Some(id);
            return CommitOutcome::Unknown {
                intent_id: id,
                reason: UnknownCommitReason::KeyRemovedMidWrite,
            };
        }
        let mut combined = [0u8; 64];
        combined[0..32].copy_from_slice(&plan_digest);
        combined[32..64].copy_from_slice(&package_sha256);
        let pkg_path = self.key_a_dir.join(format!(
            "deliverable_{:08}.pkg",
            expected_rev.0.saturating_add(1)
        ));
        if write_fsync_and_verify(&pkg_path, &combined).is_err() {
            let id = expected_rev.0.saturating_add(1);
            self.pending_unknown_intent = Some(id);
            return CommitOutcome::Unknown {
                intent_id: id,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        self.commit_artifact(
            audit_id,
            expected_rev,
            ArtifactKind::DeliverablePackage,
            self.origin,
            package_sha256,
            len_kb,
        )
    }

    fn execute_and_verify_backup_b(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        backup_sha256: [u8; 32],
        len_kb: u16,
    ) -> CommitOutcome<ArtifactRef> {
        if let Some(pending_id) = self.pending_unknown_intent {
            return CommitOutcome::Unknown {
                intent_id: pending_id,
                reason: UnknownCommitReason::InjectedLabFault,
            };
        }
        if self.incidents.backup_b_failed || self.poll_key_b_status().is_err() {
            self.incidents.backup_b_failed = false;
            return CommitOutcome::NoEffect {
                current_revision: self.current_revision,
            };
        }
        let Some(ref b_dir) = self.key_b_dir else {
            return CommitOutcome::NoEffect {
                current_revision: self.current_revision,
            };
        };
        let b_path = b_dir.join(format!(
            "backup_b_{:08}.pkg",
            expected_rev.0.saturating_add(1)
        ));
        if write_fsync_and_verify(&b_path, &backup_sha256).is_err() {
            let id = expected_rev.0.saturating_add(1);
            // See `execute_and_verify_backup_b_package`: B-side uncertainty is Stage 8 state.
            return CommitOutcome::Unknown {
                intent_id: id,
                reason: UnknownCommitReason::ReadbackVerificationFailed,
            };
        }
        self.commit_artifact(
            audit_id,
            expected_rev,
            ArtifactKind::DeliverablePackage,
            self.origin,
            backup_sha256,
            len_kb,
        )
    }
}

impl MountedVolumeAdapter {
    /// Verifies a previously unknown `Backup B` write without replaying it.
    ///
    /// `real` selects the `.aakb` package format; the `TEST` double stores the 32-byte digest in
    /// a `.pkg` file. A match clears the store's pending intent; an absent file clears it as a
    /// proven no-effect; an inconsistent file keeps the mission blocked.
    pub fn reconcile_backup_b(
        &mut self,
        expected_rev: Revision,
        expected_sha256: [u8; 32],
        len_kb: u16,
        real: bool,
    ) -> BackupBVerification {
        let Some(ref b_dir) = self.key_b_dir else {
            self.pending_unknown_intent = None;
            return BackupBVerification::NoEffect;
        };
        let revision = expected_rev.0.saturating_add(1);
        let path = b_dir.join(if real {
            format!("backup_b_{revision:08}.aakb")
        } else {
            format!("backup_b_{revision:08}.pkg")
        });
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            self.pending_unknown_intent = None;
            return BackupBVerification::NoEffect;
        };
        if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
            return BackupBVerification::Inconsistent;
        }
        let Ok(bytes) = fs::read(&path) else {
            return BackupBVerification::Inconsistent;
        };
        let matches = if real {
            sha256_digest(&bytes) == expected_sha256
        } else {
            bytes == expected_sha256
        };
        if !matches {
            return BackupBVerification::Inconsistent;
        }
        self.pending_unknown_intent = None;
        BackupBVerification::Confirmed(ArtifactRef {
            sha256: expected_sha256,
            revision: u32::try_from(revision).unwrap_or(u32::MAX),
            len_kb,
            origin_tag: if real {
                OriginTag::Real
            } else {
                OriginTag::Simulated
            },
            kind: ArtifactKind::DeliverablePackage,
        })
    }
}
