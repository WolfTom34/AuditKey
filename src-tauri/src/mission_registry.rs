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
const REGISTRY_SCHEMA: u16 = 2;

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
            index.missions.push(MissionEntry {
                audit_id,
                asset_id,
                state: MissionState::Active,
                created_at_utc_s: now_utc_s,
                last_activity_utc_s: now_utc_s,
                closed_at_utc_s: None,
                display_name,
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
            let bytes = fs::read(&path).map_err(|_| RegistryError::StorageFailure)?;
            let value: serde_json::Value =
                serde_json::from_slice(&bytes).map_err(|_| RegistryError::CorruptIndex)?;
            if value.get("schemaVersion").and_then(|v| v.as_u64())
                != Some(u64::from(REGISTRY_SCHEMA))
            {
                return Err(RegistryError::CorruptIndex);
            }
            return Ok(());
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
        if path.exists() {
            return Ok(());
        }
        self.write_index(&MissionIndex {
            schema_version: REGISTRY_SCHEMA,
            missions: Vec::new(),
        })
    }

    fn read_index(&self) -> Result<MissionIndex, RegistryError> {
        let path = self.registry_dir().join(INDEX_FILE);
        let bytes = fs::read(&path).map_err(|_| RegistryError::StorageFailure)?;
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
            if target.exists() {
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
    #[cfg(unix)]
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
    Ok(())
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
}
