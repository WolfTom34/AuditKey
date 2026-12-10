//! Mission registry and layout `A` v2.
//!
//! Layout:
//! - `aak/volume.json` — volume metadata;
//! - `aak/index.json` — mission entries;
//! - `aak/missions/<audit-hex>/` — per-mission store/artifacts;
//! - `aak/legacy/` — unclassifiable legacy files preserved during migration.
//!
//! The registry only manages metadata and confined directories. Deletion is performed by the
//! orchestrator after Director/time/plan checks; the registry then records `PURGED`.

use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const REGISTRY_DIR: &str = "aak";
const INDEX_FILE: &str = "index.json";
const VOLUME_FILE: &str = "volume.json";
const MISSIONS_DIR: &str = "missions";
const LEGACY_DIR: &str = "legacy";
const REGISTRY_SCHEMA: u16 = 3;
const REGISTRY_SCHEMA_V2: u64 = 2;
const MAX_INDEX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_SNAPSHOT_BYTES: u64 = 64 * 1024 * 1024;

/// Mission lifecycle in the registry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MissionState {
    /// Mission is prepared or active.
    Active,
    /// Mission is archived but its data is retained.
    Archived,
    /// Mission data was purged after an approved deletion.
    Purged,
}

impl MissionState {
    /// Stable UI label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Archived => "ARCHIVED",
            Self::Purged => "PURGED",
        }
    }
}

/// One registry entry.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionEntry {
    /// 16-byte audit identifier.
    pub audit_id: [u8; 16],
    /// 16-byte host asset identifier.
    pub asset_id: [u8; 16],
    /// Registry state.
    pub state: MissionState,
    /// Creation timestamp (UTC seconds, registry metadata).
    pub created_at_utc_s: u64,
    /// Last open/create activity (UTC seconds, registry metadata).
    pub last_activity_utc_s: u64,
    /// Closure timestamp when known.
    pub closed_at_utc_s: Option<u64>,
    /// Display name for the mission list.
    pub display_name: Option<String>,
    /// Monotone audit sequence, assigned under the registry lock.
    #[serde(default)]
    pub audit_sequence: u32,
    /// Previous audit in the follow-up chain.
    #[serde(default)]
    pub previous_audit_id: Option<[u8; 16]>,
    /// License that authorizes this mission.
    #[serde(default)]
    pub license_id: Option<String>,
    /// Next audit due date, at most three months after closure.
    #[serde(default)]
    pub next_audit_due_utc_s: Option<u64>,
    /// SHA-256 of the published report.
    #[serde(default)]
    pub report_digest: Option<[u8; 32]>,
    /// Closure profile used for the mission.
    #[serde(default)]
    pub closure_profile: Option<String>,
}

/// Machine-readable mission index.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionIndex {
    /// Index schema version.
    pub schema_version: u16,
    /// Missions, ordered by creation.
    pub missions: Vec<MissionEntry>,
}

/// Registry errors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RegistryError {
    /// `Clé A` is missing or unusable.
    KeyAAbsent,
    /// The index is corrupt or has duplicate entries.
    CorruptIndex,
    /// The requested mission is unknown.
    MissionNotFound,
    /// The mission is currently active in another session.
    MissionActive,
    /// A path escapes the confined mission/legacy directory.
    ConfinementViolation,
    /// A file operation failed.
    StorageFailure,
    /// The monotone audit sequence is exhausted.
    SequenceOverflow,
    /// Closure metadata is empty or out of bounds.
    InvalidMetadata,
}

impl RegistryError {
    /// Stable error code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::KeyAAbsent => "REGISTRY_KEY_A_ABSENT",
            Self::CorruptIndex => "REGISTRY_INDEX_CORRUPT",
            Self::MissionNotFound => "REGISTRY_MISSION_NOT_FOUND",
            Self::MissionActive => "REGISTRY_MISSION_ACTIVE",
            Self::ConfinementViolation => "REGISTRY_CONFINEMENT_VIOLATION",
            Self::StorageFailure => "REGISTRY_STORAGE_FAILURE",
            Self::SequenceOverflow => "REGISTRY_SEQUENCE_OVERFLOW",
            Self::InvalidMetadata => "REGISTRY_INVALID_METADATA",
        }
    }
}

/// Mission registry rooted at the mounted `Clé A` directory.
pub struct MissionRegistry {
    root: PathBuf,
}

impl MissionRegistry {
    /// Opens (and initializes) the registry on `root`.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the volume is missing, the index is corrupt, or migration
    /// cannot preserve every legacy file.
    pub fn open(root: PathBuf) -> Result<Self, RegistryError> {
        if !root.is_dir() {
            return Err(RegistryError::KeyAAbsent);
        }
        let root = fs::canonicalize(&root).map_err(|_| RegistryError::KeyAAbsent)?;
        let registry = Self { root };
        registry.ensure_layout()?;
        registry.ensure_volume()?;
        registry.ensure_index()?;
        registry.migrate_legacy()?;
        Ok(registry)
    }

    /// Root directory of volume `A`.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Registry directory (`aak/`).
    #[must_use]
    pub fn registry_dir(&self) -> PathBuf {
        self.root.join(REGISTRY_DIR)
    }

    /// Mission directory for `audit_id`.
    #[must_use]
    pub fn mission_dir(&self, audit_id: [u8; 16]) -> PathBuf {
        self.registry_dir().join(MISSIONS_DIR).join(hex(&audit_id))
    }

    /// Returns a mission entry.
    ///
    /// # Errors
    /// Returns [`RegistryError::MissionNotFound`] when unknown.
    pub fn entry(&self, audit_id: [u8; 16]) -> Result<MissionEntry, RegistryError> {
        self.read_index()?
            .missions
            .into_iter()
            .find(|entry| entry.audit_id == audit_id)
            .ok_or(RegistryError::MissionNotFound)
    }

    /// Lists missions.
    ///
    /// # Errors
    /// Returns [`RegistryError`] when the index cannot be read.
    pub fn list(&self) -> Result<Vec<MissionEntry>, RegistryError> {
        Ok(self.read_index()?.missions)
    }

    /// Ensures a mission directory and entry exist.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the confined directory or index cannot be written.
    pub fn ensure_mission(
        &self,
        audit_id: [u8; 16],
        asset_id: [u8; 16],
        now_utc_s: u64,
        display_name: Option<String>,
    ) -> Result<PathBuf, RegistryError> {
        let dir = self.mission_dir(audit_id);
        self.ensure_confined(&dir)?;
        fs::create_dir_all(&dir).map_err(|_| RegistryError::StorageFailure)?;
        let mut index = self.read_index()?;
        if let Some(entry) = index
            .missions
            .iter_mut()
            .find(|entry| entry.audit_id == audit_id)
        {
            entry.last_activity_utc_s = now_utc_s;
            if entry.display_name.is_none() {
                entry.display_name = display_name;
            }
        } else {
            let audit_sequence = next_sequence(&index.missions)?;
            index.missions.push(MissionEntry {
                audit_id,
                asset_id,
                state: MissionState::Active,
                created_at_utc_s: now_utc_s,
                last_activity_utc_s: now_utc_s,
                closed_at_utc_s: None,
                display_name,
                audit_sequence,
                previous_audit_id: None,
                license_id: None,
                next_audit_due_utc_s: None,
                report_digest: None,
                closure_profile: None,
            });
        }
        self.write_index(&index)?;
        Ok(dir)
    }

    /// Updates last activity for an existing mission.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the mission is unknown or the index cannot be written.
    pub fn touch(&self, audit_id: [u8; 16], now_utc_s: u64) -> Result<(), RegistryError> {
        let mut index = self.read_index()?;
        let entry = index
            .missions
            .iter_mut()
            .find(|entry| entry.audit_id == audit_id)
            .ok_or(RegistryError::MissionNotFound)?;
        entry.last_activity_utc_s = now_utc_s;
        self.write_index(&index)
    }

    /// Records closure metadata.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the mission is unknown or the index cannot be written.
    pub fn mark_closed(
        &self,
        audit_id: [u8; 16],
        closed_at_utc_s: u64,
    ) -> Result<(), RegistryError> {
        let mut index = self.read_index()?;
        let entry = index
            .missions
            .iter_mut()
            .find(|entry| entry.audit_id == audit_id)
            .ok_or(RegistryError::MissionNotFound)?;
        entry.closed_at_utc_s = Some(closed_at_utc_s);
        entry.last_activity_utc_s = closed_at_utc_s;
        self.write_index(&index)
    }

    /// Archives a mission without deleting its directory.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the mission is unknown or the index cannot be written.
    pub fn archive(&self, audit_id: [u8; 16], now_utc_s: u64) -> Result<(), RegistryError> {
        let mut index = self.read_index()?;
        let entry = index
            .missions
            .iter_mut()
            .find(|entry| entry.audit_id == audit_id)
            .ok_or(RegistryError::MissionNotFound)?;
        entry.state = MissionState::Archived;
        entry.last_activity_utc_s = now_utc_s;
        self.write_index(&index)
    }

    /// Marks a mission as purged after the orchestrator verified deletion.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the mission is unknown or the index cannot be written.
    pub fn mark_purged(&self, audit_id: [u8; 16]) -> Result<(), RegistryError> {
        let mut index = self.read_index()?;
        let entry = index
            .missions
            .iter_mut()
            .find(|entry| entry.audit_id == audit_id)
            .ok_or(RegistryError::MissionNotFound)?;
        entry.state = MissionState::Purged;
        self.write_index(&index)
    }

    /// Sets the next audit due date (at most three months after closure).
    ///
    /// # Errors
    /// Returns [`RegistryError::InvalidMetadata`] for a zero date, or [`RegistryError`] if the
    /// mission is unknown or the index cannot be written.
    pub fn set_next_audit_due(
        &self,
        audit_id: [u8; 16],
        due_utc_s: u64,
    ) -> Result<(), RegistryError> {
        if due_utc_s == 0 {
            return Err(RegistryError::InvalidMetadata);
        }
        let mut index = self.read_index()?;
        let entry = index
            .missions
            .iter_mut()
            .find(|entry| entry.audit_id == audit_id)
            .ok_or(RegistryError::MissionNotFound)?;
        entry.next_audit_due_utc_s = Some(due_utc_s);
        self.write_index(&index)
    }

    /// Records the previous audit in the follow-up chain.
    ///
    /// # Errors
    /// Returns [`RegistryError::InvalidMetadata`] for a self-reference, or [`RegistryError`]
    /// if the mission is unknown or the index cannot be written.
    pub fn set_previous_audit(
        &self,
        audit_id: [u8; 16],
        previous_audit_id: [u8; 16],
    ) -> Result<(), RegistryError> {
        if audit_id == previous_audit_id {
            return Err(RegistryError::InvalidMetadata);
        }
        let mut index = self.read_index()?;
        let previous_state = index
            .missions
            .iter()
            .find(|entry| entry.audit_id == previous_audit_id)
            .map(|entry| entry.state)
            .ok_or(RegistryError::MissionNotFound)?;
        if previous_state == MissionState::Purged {
            return Err(RegistryError::InvalidMetadata);
        }
        let entry = index
            .missions
            .iter_mut()
            .find(|entry| entry.audit_id == audit_id)
            .ok_or(RegistryError::MissionNotFound)?;
        entry.previous_audit_id = Some(previous_audit_id);
        self.write_index(&index)
    }

    /// Links a mission to its volume-level licence.
    ///
    /// # Errors
    /// Returns [`RegistryError::InvalidMetadata`] for an empty or oversized licence id, or
    /// [`RegistryError`] if the mission is unknown or the index cannot be written.
    pub fn set_license_id(
        &self,
        audit_id: [u8; 16],
        license_id: &str,
    ) -> Result<(), RegistryError> {
        if license_id.is_empty() || license_id.len() > 128 {
            return Err(RegistryError::InvalidMetadata);
        }
        let mut index = self.read_index()?;
        let entry = index
            .missions
            .iter_mut()
            .find(|entry| entry.audit_id == audit_id)
            .ok_or(RegistryError::MissionNotFound)?;
        entry.license_id = Some(license_id.to_owned());
        self.write_index(&index)
    }

    /// Records the report digest and closure profile.
    ///
    /// # Errors
    /// Returns [`RegistryError::InvalidMetadata`] for an empty or oversized profile, or
    /// [`RegistryError`] if the mission is unknown or the index cannot be written.
    pub fn set_report_metadata(
        &self,
        audit_id: [u8; 16],
        report_digest: [u8; 32],
        closure_profile: &str,
    ) -> Result<(), RegistryError> {
        if closure_profile.is_empty() || closure_profile.len() > 64 {
            return Err(RegistryError::InvalidMetadata);
        }
        let mut index = self.read_index()?;
        let entry = index
            .missions
            .iter_mut()
            .find(|entry| entry.audit_id == audit_id)
            .ok_or(RegistryError::MissionNotFound)?;
        entry.report_digest = Some(report_digest);
        entry.closure_profile = Some(closure_profile.to_owned());
        self.write_index(&index)
    }

    fn ensure_layout(&self) -> Result<(), RegistryError> {
        for dir in [
            self.registry_dir(),
            self.registry_dir().join(MISSIONS_DIR),
            self.registry_dir().join(LEGACY_DIR),
        ] {
            fs::create_dir_all(dir).map_err(|_| RegistryError::StorageFailure)?;
        }
        Ok(())
    }

    fn ensure_volume(&self) -> Result<(), RegistryError> {
        let path = self.registry_dir().join(VOLUME_FILE);
        if path.exists() {
            let bytes = read_bounded(&path, MAX_INDEX_BYTES)?;
            let value: serde_json::Value =
                serde_json::from_slice(&bytes).map_err(|_| RegistryError::CorruptIndex)?;
            let schema = value.get("schemaVersion").and_then(|value| value.as_u64());
            if schema == Some(u64::from(REGISTRY_SCHEMA)) {
                return Ok(());
            }
            if schema == Some(REGISTRY_SCHEMA_V2) {
                let migrated = serde_json::json!({
                    "schemaVersion": REGISTRY_SCHEMA,
                    "createdAtUtcS": value
                        .get("createdAtUtcS")
                        .cloned()
                        .unwrap_or_else(|| serde_json::json!(now_utc_s())),
                    "layout": "aak/missions/<audit>",
                    "migratedFrom": REGISTRY_SCHEMA_V2
                });
                return write_atomic(
                    &path,
                    &serde_json::to_vec_pretty(&migrated)
                        .map_err(|_| RegistryError::StorageFailure)?,
                );
            }
            return Err(RegistryError::CorruptIndex);
        }
        let value = serde_json::json!({
            "schemaVersion": REGISTRY_SCHEMA,
            "createdAtUtcS": now_utc_s(),
            "layout": "aak/missions/<audit>"
        });
        write_atomic(
            &path,
            &serde_json::to_vec_pretty(&value).map_err(|_| RegistryError::StorageFailure)?,
        )
    }

    fn ensure_index(&self) -> Result<(), RegistryError> {
        let path = self.registry_dir().join(INDEX_FILE);
        if !path.exists() {
            return self.write_index(&MissionIndex {
                schema_version: REGISTRY_SCHEMA,
                missions: Vec::new(),
            });
        }
        let bytes = fs::read(&path).map_err(|_| RegistryError::StorageFailure)?;
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|_| RegistryError::CorruptIndex)?;
        let schema = value.get("schemaVersion").and_then(|value| value.as_u64());
        if schema == Some(u64::from(REGISTRY_SCHEMA)) {
            return Ok(());
        }
        if schema == Some(REGISTRY_SCHEMA_V2) {
            let mut index: MissionIndex =
                serde_json::from_slice(&bytes).map_err(|_| RegistryError::CorruptIndex)?;
            assign_sequences(&mut index.missions);
            index.schema_version = REGISTRY_SCHEMA;
            return self.write_index(&index);
        }
        Err(RegistryError::CorruptIndex)
    }

    fn read_index(&self) -> Result<MissionIndex, RegistryError> {
        let path = self.registry_dir().join(INDEX_FILE);
        let bytes = read_bounded(&path, MAX_INDEX_BYTES)?;
        let index: MissionIndex =
            serde_json::from_slice(&bytes).map_err(|_| RegistryError::CorruptIndex)?;
        if index.schema_version != REGISTRY_SCHEMA {
            return Err(RegistryError::CorruptIndex);
        }
        let mut seen = std::collections::BTreeSet::new();
        for entry in &index.missions {
            if !seen.insert(entry.audit_id) {
                return Err(RegistryError::CorruptIndex);
            }
        }
        Ok(index)
    }

    fn write_index(&self, index: &MissionIndex) -> Result<(), RegistryError> {
        let path = self.registry_dir().join(INDEX_FILE);
        let bytes = serde_json::to_vec_pretty(index).map_err(|_| RegistryError::StorageFailure)?;
        write_atomic(&path, &bytes)
    }

    fn ensure_confined(&self, path: &Path) -> Result<(), RegistryError> {
        let missions = self.registry_dir().join(MISSIONS_DIR);
        let missions = missions
            .canonicalize()
            .or_else(|_| Ok::<_, std::io::Error>(missions.clone()))
            .map_err(|_| RegistryError::StorageFailure)?;
        if !path.starts_with(&missions) {
            return Err(RegistryError::ConfinementViolation);
        }
        Ok(())
    }

    fn find_single_existing_mission(&self) -> Option<[u8; 16]> {
        let missions = self.registry_dir().join(MISSIONS_DIR);
        let mut found = None;
        for entry in fs::read_dir(missions).ok()?.flatten() {
            if !entry.file_type().ok()?.is_dir() {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_str()?;
            let bytes = hex_decode(name).ok()?;
            let audit = <[u8; 16]>::try_from(bytes.as_slice()).ok()?;
            if found.is_some() {
                return None;
            }
            found = Some(audit);
        }
        found
    }

    fn migrate_legacy(&self) -> Result<(), RegistryError> {
        let entries = match fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(_) => return Err(RegistryError::StorageFailure),
        };
        let mut flat = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if is_legacy_mission_file(name) {
                flat.push(entry.path());
            }
        }
        if flat.is_empty() {
            return Ok(());
        }
        let audit_id = find_legacy_audit(&flat).or_else(|| self.find_single_existing_mission());
        let destination = match audit_id {
            Some(audit_id) => {
                let dir = self.mission_dir(audit_id);
                fs::create_dir_all(&dir).map_err(|_| RegistryError::StorageFailure)?;
                dir
            }
            None => self.registry_dir().join(LEGACY_DIR),
        };
        for source in flat {
            let Some(name) = source.file_name() else {
                continue;
            };
            let target = destination.join(name);
            if source.is_dir() {
                if target.exists() {
                    let fallback = self
                        .registry_dir()
                        .join(LEGACY_DIR)
                        .join(format!("{}.dup", name.to_string_lossy()));
                    fs::rename(&source, fallback).map_err(|_| RegistryError::StorageFailure)?;
                } else {
                    fs::rename(&source, &target).map_err(|_| RegistryError::StorageFailure)?;
                }
                continue;
            }
            if target.exists() {
                let source_len = fs::metadata(&source).map(|m| m.len()).unwrap_or(u64::MAX);
                let target_len = fs::metadata(&target).map(|m| m.len()).unwrap_or(u64::MAX);
                if source_len > MAX_SNAPSHOT_BYTES || target_len > MAX_SNAPSHOT_BYTES {
                    let fallback = self
                        .registry_dir()
                        .join(LEGACY_DIR)
                        .join(format!("{}.large", name.to_string_lossy()));
                    fs::rename(&source, fallback).map_err(|_| RegistryError::StorageFailure)?;
                    continue;
                }
                let source_bytes = fs::read(&source).map_err(|_| RegistryError::StorageFailure)?;
                let target_bytes = fs::read(&target).map_err(|_| RegistryError::StorageFailure)?;
                if source_bytes == target_bytes {
                    fs::remove_file(&source).map_err(|_| RegistryError::StorageFailure)?;
                } else {
                    let fallback = self
                        .registry_dir()
                        .join(LEGACY_DIR)
                        .join(format!("{}.dup", name.to_string_lossy()));
                    fs::rename(&source, fallback).map_err(|_| RegistryError::StorageFailure)?;
                }
            } else {
                fs::rename(&source, &target).map_err(|_| RegistryError::StorageFailure)?;
            }
        }
        if let Some(audit_id) = audit_id {
            self.ensure_mission(audit_id, [0u8; 16], now_utc_s(), None)?;
        }
        Ok(())
    }
}

fn next_sequence(entries: &[MissionEntry]) -> Result<u32, RegistryError> {
    entries
        .iter()
        .map(|entry| entry.audit_sequence)
        .max()
        .unwrap_or(0)
        .checked_add(1)
        .ok_or(RegistryError::SequenceOverflow)
}

fn assign_sequences(entries: &mut [MissionEntry]) {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by_key(|&index| (entries[index].created_at_utc_s, entries[index].audit_id));
    for (position, index) in order.into_iter().enumerate() {
        entries[index].audit_sequence = u32::try_from(position + 1).unwrap_or(u32::MAX);
    }
}

fn is_legacy_mission_file(name: &str) -> bool {
    name.starts_with("snapshot_")
        || name.starts_with("commit_")
        || name.starts_with("intent_")
        || name.starts_with("slot_")
        || name == "key_a_manifest.bin"
        || name == "credentials.bin"
        || name == "declarations.bin"
        || name == "exports"
        || name == "imports"
        || name == "export"
        || name == "export_delivery"
}

fn find_legacy_audit(files: &[PathBuf]) -> Option<[u8; 16]> {
    let snapshots: Vec<&PathBuf> = files
        .iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("snapshot_") && name.ends_with(".bin"))
        })
        .collect();
    for path in snapshots.iter().rev() {
        let Ok(metadata) = fs::metadata(path) else {
            continue;
        };
        if metadata.len() > MAX_SNAPSHOT_BYTES {
            continue;
        }
        let Ok(bytes) = fs::read(path) else { continue };
        if bytes.len() < 40 || &bytes[..8] != b"AAKSNAP1" {
            continue;
        }
        let Ok(body) = std::str::from_utf8(&bytes[40..]) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(body) else {
            continue;
        };
        let Some(audit) = value.get("auditId").and_then(|value| value.as_str()) else {
            continue;
        };
        let Ok(bytes) = hex_decode(audit) else {
            continue;
        };
        if let Ok(array) = <[u8; 16]>::try_from(bytes.as_slice()) {
            return Some(array);
        }
    }
    None
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), RegistryError> {
    let tmp = path.with_extension("tmp");
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&tmp)
        .map_err(|_| RegistryError::StorageFailure)?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| RegistryError::StorageFailure)?;
    fs::rename(&tmp, path).map_err(|_| RegistryError::StorageFailure)?;
    #[cfg(unix)]
    if let Some(parent) = path.parent() {
        if let Ok(directory) = fs::File::open(parent) {
            let _ = directory.sync_all();
        }
    }
    Ok(())
}

fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>, RegistryError> {
    use std::io::Read;
    let metadata = fs::symlink_metadata(path).map_err(|_| RegistryError::StorageFailure)?;
    if !metadata.file_type().is_file() {
        return Err(RegistryError::StorageFailure);
    }
    let mut file = fs::File::open(path).map_err(|_| RegistryError::StorageFailure)?;
    let mut bytes = Vec::new();
    let mut limited = (&mut file).take(max.saturating_add(1));
    limited
        .read_to_end(&mut bytes)
        .map_err(|_| RegistryError::StorageFailure)?;
    if bytes.len() as u64 > max {
        return Err(RegistryError::CorruptIndex);
    }
    Ok(bytes)
}

fn now_utc_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn hex(bytes: &[u8; 16]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hex_decode(value: &str) -> Result<Vec<u8>, ()> {
    if value.len() != 32 {
        return Err(());
    }
    let mut out = Vec::with_capacity(16);
    for pair in value.as_bytes().as_chunks::<2>().0 {
        let text = std::str::from_utf8(pair).map_err(|_| ())?;
        out.push(u8::from_str_radix(text, 16).map_err(|_| ())?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "aak_registry_{}_{}_{}",
            std::process::id(),
            id,
            label
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn create_list_archive_and_purge_are_confined() {
        let root = temp_dir("lifecycle");
        let registry = MissionRegistry::open(root.clone()).expect("registry");
        let audit_a = [0x11; 16];
        let audit_b = [0x22; 16];
        let dir_a = registry
            .ensure_mission(audit_a, [0x42; 16], 1_700_000_000, Some("A".into()))
            .expect("mission a");
        let dir_b = registry
            .ensure_mission(audit_b, [0x43; 16], 1_700_000_001, Some("B".into()))
            .expect("mission b");
        assert!(dir_a.starts_with(registry.registry_dir().join("missions")));
        assert!(dir_b.starts_with(registry.registry_dir().join("missions")));
        assert_eq!(registry.list().expect("list").len(), 2);
        registry.archive(audit_a, 1_700_000_002).expect("archive");
        let entries = registry.list().expect("list");
        assert_eq!(
            entries
                .iter()
                .find(|entry| entry.audit_id == audit_a)
                .expect("a")
                .state,
            MissionState::Archived
        );
        assert!(dir_b.is_dir());
        registry.mark_purged(audit_a).expect("purge");
        assert_eq!(
            registry.entry(audit_a).expect("a").state,
            MissionState::Purged
        );
    }

    #[test]
    fn legacy_flat_snapshot_migrates_into_a_mission_directory() {
        let root = temp_dir("legacy");
        let audit = [0x33; 16];
        let body = serde_json::json!({
            "auditId": "33".repeat(16),
            "assetId": "44".repeat(16)
        })
        .to_string();
        let mut snapshot = Vec::new();
        snapshot.extend_from_slice(b"AAKSNAP1");
        snapshot.extend_from_slice(&[0u8; 32]);
        snapshot.extend_from_slice(body.as_bytes());
        fs::write(root.join("snapshot_00000001.bin"), snapshot).expect("snapshot");
        fs::write(root.join("commit_00000001.rec"), b"legacy").expect("commit");
        let registry = MissionRegistry::open(root.clone()).expect("registry");
        let mission_dir = registry.mission_dir(audit);
        assert!(mission_dir.join("snapshot_00000001.bin").exists());
        assert!(mission_dir.join("commit_00000001.rec").exists());
        assert!(!root.join("snapshot_00000001.bin").exists());
        assert_eq!(registry.list().expect("list").len(), 1);
        // Idempotent re-open: no duplicate entry and no file loss.
        let registry = MissionRegistry::open(root).expect("registry");
        assert_eq!(registry.list().expect("list").len(), 1);
    }

    #[test]
    fn purge_one_mission_keeps_the_other_intact() {
        let root = temp_dir("purge_isolation");
        let registry = MissionRegistry::open(root.clone()).expect("registry");
        let audit_a = [0x55; 16];
        let audit_b = [0x66; 16];
        let dir_a = registry
            .ensure_mission(audit_a, [0x42; 16], 1_700_000_000, Some("A".into()))
            .expect("a");
        let dir_b = registry
            .ensure_mission(audit_b, [0x43; 16], 1_700_000_000, Some("B".into()))
            .expect("b");
        fs::write(dir_a.join("artifact.json"), b"a").expect("artifact a");
        fs::write(dir_b.join("artifact.json"), b"b").expect("artifact b");
        fs::remove_dir_all(&dir_a).expect("purge a");
        registry.mark_purged(audit_a).expect("mark a");
        assert!(!dir_a.exists());
        assert_eq!(
            fs::read(dir_b.join("artifact.json")).expect("artifact b"),
            b"b"
        );
        assert_eq!(
            registry.entry(audit_a).expect("a").state,
            MissionState::Purged
        );
        assert_eq!(
            registry.entry(audit_b).expect("b").state,
            MissionState::Active
        );
    }

    #[test]
    fn partial_legacy_migration_is_idempotent() {
        let root = temp_dir("partial_migration");
        let body = serde_json::json!({ "auditId": "77".repeat(16) }).to_string();
        let mut snapshot = Vec::new();
        snapshot.extend_from_slice(b"AAKSNAP1");
        snapshot.extend_from_slice(&[0u8; 32]);
        snapshot.extend_from_slice(body.as_bytes());
        let mission_dir = root.join("aak/missions").join("77".repeat(16));
        fs::create_dir_all(&mission_dir).expect("mission dir");
        fs::write(mission_dir.join("snapshot_00000001.bin"), snapshot).expect("snapshot");
        fs::write(root.join("commit_00000001.rec"), b"commit").expect("commit");
        let registry = MissionRegistry::open(root.clone()).expect("registry");
        assert!(mission_dir.join("commit_00000001.rec").exists());
        assert!(!root.join("commit_00000001.rec").exists());
        assert_eq!(registry.list().expect("list").len(), 1);
        let registry = MissionRegistry::open(root).expect("registry again");
        assert_eq!(registry.list().expect("list").len(), 1);
        assert!(mission_dir.join("snapshot_00000001.bin").exists());
    }

    #[test]
    fn unclassifiable_legacy_files_are_preserved_in_legacy() {
        let root = temp_dir("legacy_unknown");
        fs::write(root.join("commit_00000001.rec"), b"unknown").expect("commit");
        let registry = MissionRegistry::open(root.clone()).expect("registry");
        assert!(root.join("aak/legacy/commit_00000001.rec").exists());
        assert!(registry.list().expect("list").is_empty());
    }

    #[test]
    fn registry_v3_assigns_monotonic_sequences_and_keeps_tombstones() {
        let root = temp_dir("v3_sequence");
        let registry = MissionRegistry::open(root).expect("registry");
        let audit_a = [0xa1; 16];
        let audit_b = [0xb2; 16];
        let audit_c = [0xc3; 16];
        let audit_d = [0xd4; 16];
        registry
            .ensure_mission(audit_a, [0; 16], 1_700_000_000, Some("A".into()))
            .expect("a");
        registry
            .ensure_mission(audit_b, [0; 16], 1_700_000_001, Some("B".into()))
            .expect("b");
        registry
            .ensure_mission(audit_c, [0; 16], 1_700_000_002, Some("C".into()))
            .expect("c");
        assert_eq!(registry.entry(audit_a).expect("a").audit_sequence, 1);
        assert_eq!(registry.entry(audit_b).expect("b").audit_sequence, 2);
        assert_eq!(registry.entry(audit_c).expect("c").audit_sequence, 3);

        registry.mark_purged(audit_b).expect("purge b");
        registry
            .ensure_mission(audit_d, [0; 16], 1_700_000_003, Some("D".into()))
            .expect("d");
        assert_eq!(registry.entry(audit_d).expect("d").audit_sequence, 4);
        let purged = registry.entry(audit_b).expect("b");
        assert_eq!(purged.state, MissionState::Purged);
        assert_eq!(purged.audit_sequence, 2);
    }

    #[test]
    fn registry_v3_migrates_v2_index_idempotently() {
        let root = temp_dir("v3_migration");
        fs::create_dir_all(root.join("aak/missions")).expect("missions");
        fs::write(
            root.join("aak/volume.json"),
            serde_json::to_vec(&serde_json::json!({
                "schemaVersion": 2,
                "createdAtUtcS": 1,
                "layout": "aak/missions/<audit>"
            }))
            .expect("volume"),
        )
        .expect("volume file");
        fs::write(
            root.join("aak/index.json"),
            serde_json::to_vec(&serde_json::json!({
                "schemaVersion": 2,
                "missions": [
                    {
                        "auditId": serde_json::to_value([0x21u8; 16]).expect("id"),
                        "assetId": serde_json::to_value([0u8; 16]).expect("asset"),
                        "state": "ACTIVE",
                        "createdAtUtcS": 20,
                        "lastActivityUtcS": 20,
                        "closedAtUtcS": null,
                        "displayName": "Deuxième"
                    },
                    {
                        "auditId": serde_json::to_value([0x11u8; 16]).expect("id"),
                        "assetId": serde_json::to_value([0u8; 16]).expect("asset"),
                        "state": "ACTIVE",
                        "createdAtUtcS": 10,
                        "lastActivityUtcS": 10,
                        "closedAtUtcS": null,
                        "displayName": "Première"
                    }
                ]
            }))
            .expect("index"),
        )
        .expect("index file");

        let registry = MissionRegistry::open(root.clone()).expect("registry");
        let entries = registry.list().expect("list");
        assert_eq!(entries.len(), 2);
        let first = entries
            .iter()
            .find(|entry| entry.audit_id == [0x11u8; 16])
            .expect("first");
        let second = entries
            .iter()
            .find(|entry| entry.audit_id == [0x21u8; 16])
            .expect("second");
        assert_eq!(first.audit_sequence, 1);
        assert_eq!(second.audit_sequence, 2);

        let index: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("aak/index.json")).expect("read"))
                .expect("json");
        assert_eq!(index.get("schemaVersion").and_then(|v| v.as_u64()), Some(3));
        let volume: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("aak/volume.json")).expect("read"))
                .expect("json");
        assert_eq!(
            volume.get("schemaVersion").and_then(|v| v.as_u64()),
            Some(3)
        );

        let registry = MissionRegistry::open(root).expect("registry again");
        assert_eq!(
            registry.entry([0x11u8; 16]).expect("first").audit_sequence,
            1
        );
        assert_eq!(
            registry.entry([0x21u8; 16]).expect("second").audit_sequence,
            2
        );
    }

    #[test]
    fn registry_v3_sets_next_audit_due_and_report_metadata() {
        let root = temp_dir("v3_metadata");
        let registry = MissionRegistry::open(root).expect("registry");
        let audit = [0x42; 16];
        registry
            .ensure_mission(audit, [0; 16], 1_700_000_000, None)
            .expect("mission");
        registry
            .set_next_audit_due(audit, 1_700_000_000 + 90 * 86_400)
            .expect("due");
        registry
            .set_report_metadata(audit, [0x7a; 32], "V1_LIMITED")
            .expect("report");
        let previous = [0x41; 16];
        registry
            .ensure_mission(previous, [0; 16], 1_699_000_000, None)
            .expect("previous mission");
        registry
            .mark_closed(previous, 1_699_500_000)
            .expect("previous closed");
        registry
            .set_previous_audit(audit, previous)
            .expect("previous audit");
        registry
            .set_license_id(audit, "LIC-001")
            .expect("license link");
        let entry = registry.entry(audit).expect("entry");
        assert_eq!(entry.previous_audit_id, Some(previous));
        assert_eq!(entry.license_id.as_deref(), Some("LIC-001"));
        assert_eq!(
            entry.next_audit_due_utc_s,
            Some(1_700_000_000 + 90 * 86_400)
        );
        assert_eq!(entry.report_digest, Some([0x7a; 32]));
        assert_eq!(entry.closure_profile.as_deref(), Some("V1_LIMITED"));

        assert_eq!(
            registry.set_next_audit_due(audit, 0),
            Err(RegistryError::InvalidMetadata)
        );
        assert_eq!(
            registry.set_report_metadata(audit, [0; 32], ""),
            Err(RegistryError::InvalidMetadata)
        );
    }

    #[test]
    fn registry_v3_refuses_sequence_overflow() {
        let root = temp_dir("v3_overflow");
        let registry = MissionRegistry::open(root).expect("registry");
        let audit = [0x51; 16];
        registry
            .ensure_mission(audit, [0; 16], 1_700_000_000, None)
            .expect("mission");
        let mut index = registry.read_index().expect("index");
        index.missions[0].audit_sequence = u32::MAX;
        registry.write_index(&index).expect("write");
        let error = registry
            .ensure_mission([0x52; 16], [0; 16], 1_700_000_001, None)
            .expect_err("overflow");
        assert_eq!(error, RegistryError::SequenceOverflow);
    }
}
