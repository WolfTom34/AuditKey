//! Tauri command layer. Every command is transport glue only: it converts DTOs, locks the
//! orchestrator, and returns a secret-free projection.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::State;

use tauri::command;
use zeroize::{Zeroize, Zeroizing};

#[cfg(feature = "test-harness")]
use crate::f1_replay::ReplayMode;
use crate::ipc_dto::{
    error_text, hex32, parse_hex16, parse_key16, parse_mode, parse_secret_purpose, AlfredBlockDto,
    ArchiveMissionRequest, AskAlfredRequest, CapabilityManifestDto, ExportDeliveryDto,
    InternalReportDto, MissionConfigDto, MissionListRequest, MissionSummaryDto,
    NextAuditDueRequest, PurgeMissionDto, PurgeMissionRequest, ReaderAxesDto, RestoreVolumeRequest,
    RotateVolumePassphraseRequest, SecretHandleDto, SecretSubmissionDto, UiEventDto,
    UiProjectionDto,
};
#[cfg(feature = "test-harness")]
use crate::ipc_dto::{parse_incident, F1ReplayDto, F1ReplayRequest};
use crate::mission_registry::MissionRegistry;
use crate::orchestrator::MissionOrchestrator;
use crate::orchestrator::SecretPurpose;
use aak_adapters_sim::key_a_protection::{
    ensure_volume_binding, ensure_volume_id, open_recovery_kit, read_or_create_volume_id,
    read_recovery_kit, read_volume_binding, read_volume_id, recovery_kit_binding,
    write_recovery_kit, KeyProtectionError, KeyProtectionStatus, KeyProtectionStore,
    UnlockedKeyProtection, MIN_PASSPHRASE_LENGTH,
};
use aak_adapters_sim::SecretSlab4;
use aak_ports::OriginTaggedEvent;
use aak_ports::TimePort;

fn registry_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Shared Tauri application state.
#[derive(Default)]
pub struct AppState {
    /// Current mission orchestrator, if a mission was created.
    pub orchestrator: Mutex<Option<MissionOrchestrator>>,
    /// Supervisor cancellation token shared with the running orchestrator.
    pub cancel: aak_ports::CancelToken,
    /// Pre-mission `Clé A` passphrase slab (never mixed with mission code handles).
    pub key_passphrase: Mutex<SecretSlab4>,
    /// Active pre-mission passphrase handle, if one was staged.
    pub key_passphrase_handle: Mutex<Option<aak_ports::SecretHandle>>,
    /// One-time volume recovery code staged for `SECRET_UI`.
    pub volume_recovery_code: Mutex<SecretSlab4>,
    /// Staged handle for the one-time recovery code.
    pub volume_recovery_handle: Mutex<Option<aak_ports::SecretHandle>>,
    /// Pre-mission restoration secrets (recovery code and new passphrase).
    pub restore_secrets: Mutex<SecretSlab4>,
    /// Last mounted volume root used by create/open, for pre-mission commands.
    pub volume_root: Mutex<Option<PathBuf>>,
    /// Whether the operator confirmed saving the current recovery code.
    pub volume_recovery_confirmed: Mutex<bool>,
    /// Whether the recovery code was actually read in `SECRET_UI`.
    pub volume_recovery_code_read: Mutex<bool>,
}

#[cfg(feature = "test-harness")]
const RUNTIME_PROFILE: &str = "test-harness";
#[cfg(not(feature = "test-harness"))]
const RUNTIME_PROFILE: &str = "production";

/// Returns the compile-time runtime profile (`production` or `test-harness`).
#[command]
pub fn runtime_profile() -> &'static str {
    RUNTIME_PROFILE
}

/// Stages the `Clé A` passphrase before a mission is opened.
///
/// The raw bytes go to a dedicated zeroize-on-drop slab, never to the mission slab or the
/// orchestrator. The returned handle is consumed by `create_mission` or `open_mission`.
///
/// # Errors
/// Returns a message for an invalid purpose or oversized/empty passphrase.
#[command]
pub fn submit_key_passphrase(
    state: State<'_, AppState>,
    request: Request<'_>,
) -> Result<SecretHandleDto, String> {
    let (purpose, mut secret) = parse_secret_body(request.body())?;
    if purpose != SecretPurpose::KeyPassphrase {
        secret.zeroize();
        return Err("KEY_PASSPHRASE_PURPOSE_REQUIRED".to_owned());
    }
    let mut slab = state
        .key_passphrase
        .lock()
        .map_err(|_| "key passphrase state is poisoned".to_owned())?;
    let handle = slab
        .stage_secret(0, 4, 1, &secret)
        .map_err(|_| "KEY_PASSPHRASE_INVALID".to_owned())?;
    secret.zeroize();
    let mut active = state
        .key_passphrase_handle
        .lock()
        .map_err(|_| "key passphrase handle state is poisoned".to_owned())?;
    *active = Some(handle);
    Ok(handle.into())
}

/// Stages a pre-mission restoration secret for `SECRET_UI`.
///
/// Only the recovery code and the new volume passphrase are accepted; they never enter the
/// mission slab or a projection.
///
/// # Errors
/// Returns a message for a wrong purpose or oversized/empty secret.
#[command]
pub fn submit_pre_mission_secret(
    state: State<'_, AppState>,
    request: Request<'_>,
) -> Result<SecretHandleDto, String> {
    let (purpose, mut secret) = parse_secret_body(request.body())?;
    let (slot, kind, role) = match purpose {
        SecretPurpose::VolumeRecoveryCode => (0, 8, 3),
        SecretPurpose::VolumeNewPassphrase => (1, 9, 3),
        SecretPurpose::VolumeOldPassphrase => (2, 10, 3),
        _ => {
            secret.zeroize();
            return Err("PRE_MISSION_SECRET_PURPOSE_REQUIRED".to_owned());
        }
    };
    let mut slab = state
        .restore_secrets
        .lock()
        .map_err(|_| "RESTORE_SECRET_STATE_POISONED".to_owned())?;
    let handle = slab
        .stage_secret(slot, kind, role, &secret)
        .map_err(|_| "RESTORE_SECRET_INVALID".to_owned())?;
    secret.zeroize();
    Ok(handle.into())
}

fn take_key_passphrase(state: &State<'_, AppState>) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
    let mut active = state
        .key_passphrase_handle
        .lock()
        .map_err(|_| "key passphrase handle state is poisoned".to_owned())?;
    let Some(handle) = active.take() else {
        return Ok(None);
    };
    let mut slab = state
        .key_passphrase
        .lock()
        .map_err(|_| "key passphrase state is poisoned".to_owned())?;
    let bytes = slab
        .read_secret_for_ui(handle)
        .map_err(|_| "KEY_PASSPHRASE_INVALID".to_owned())?;
    let _ = slab.zeroize_slot(handle.slot as usize);
    Ok(Some(bytes))
}

fn protection_error(error: KeyProtectionError) -> String {
    error.to_string()
}

/// Refuses a missing licence when the registry already authorized an audit.
///
/// A MAC proves integrity, not freshness: deleting `license.json` must never restart a
/// 365-day term. The registry keeps `license_id` on every authorized mission.
fn require_license_continuity(
    registry: &MissionRegistry,
    license: Option<&crate::license::LicenseRecord>,
) -> Result<(), String> {
    let prior_license = registry
        .list()
        .map_err(|error| error.code().to_owned())?
        .iter()
        .any(|entry| entry.license_id.is_some());
    if license.is_none() && prior_license {
        return Err("LICENSE_RECORD_MISSING".to_owned());
    }
    Ok(())
}

/// Initializes a missing envelope or unlocks an existing volume-level one.
fn unlock_volume(
    root: &std::path::Path,
    key_a_id: aak_ports::OperationalKeyAId,
    passphrase: &[u8],
    create: bool,
) -> Result<(UnlockedKeyProtection, bool), String> {
    let store = KeyProtectionStore::new_volume(root);
    match read_volume_binding(root) {
        Ok((_, bound_key)) if bound_key != key_a_id.0 => {
            return Err("VOLUME_KEY_ID_MISMATCH".to_owned());
        }
        Ok(_) | Err(KeyProtectionError::Absent) => {}
        Err(error) => return Err(protection_error(error)),
    }
    let status = store.status();
    let created = matches!(status, KeyProtectionStatus::AbsentVerified) && create;
    let keys = match status {
        KeyProtectionStatus::AbsentVerified if create => {
            match read_volume_id(root) {
                // A volume id without its envelope is not a first use: never replace the
                // volume key silently, it would orphan the licence, K_time and org seed.
                Ok(_) => return Err("KEY_PROTECTION_ENVELOPE_MISSING".to_owned()),
                Err(KeyProtectionError::Absent) => {}
                Err(error) => return Err(protection_error(error)),
            }
            let volume_id = read_or_create_volume_id(root).map_err(protection_error)?;
            store
                .initialize_volume(passphrase, volume_id, key_a_id, MIN_PASSPHRASE_LENGTH)
                .map_err(protection_error)?;
            store
                .unlock_volume(passphrase, volume_id, key_a_id)
                .map_err(protection_error)?
        }
        KeyProtectionStatus::AbsentVerified => {
            return Err("KEY_PROTECTION_ENVELOPE_MISSING".to_owned())
        }
        KeyProtectionStatus::Locked => {
            let volume_id = read_volume_id(root).map_err(protection_error)?;
            store
                .unlock_volume(passphrase, volume_id, key_a_id)
                .map_err(protection_error)?
        }
        KeyProtectionStatus::Unknown => return Err("KEY_PROTECTION_UNKNOWN".to_owned()),
    };
    let volume_id = read_volume_id(root).map_err(protection_error)?;
    ensure_volume_binding(root, volume_id, key_a_id).map_err(protection_error)?;
    Ok((keys, created))
}

/// Creates the recovery kit once and stages the one-time recovery code for `SECRET_UI`.
///
/// A pending marker is written before the kit. If the application stops before the operator
/// confirms the code, the next open discards the orphan kit and generates a fresh code, so a
/// kit whose code was never delivered is never silently kept.
///
/// A missing kit is created on first production initialization or on the first open of a
/// pre-D34 volume. An existing but unreadable kit is never overwritten.
fn ensure_volume_recovery(
    state: &State<'_, AppState>,
    root: &std::path::Path,
    key_a_id: aak_ports::OperationalKeyAId,
    volume: &UnlockedKeyProtection,
) -> Result<Option<SecretHandleDto>, String> {
    let pending_path = recovery_pending_path(root);
    let pending = pending_path.exists();
    match read_recovery_kit(root) {
        Ok(_) => {
            if !pending {
                *state
                    .volume_recovery_handle
                    .lock()
                    .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())? = None;
                return Ok(None);
            }
            // The previous code was never confirmed: the kit is unusable. Remove it and
            // generate a fresh code/kit rather than silently locking the volume.
            let _ = fs::remove_file(aak_adapters_sim::key_a_protection::recovery_kit_path(root));
            let _ = fs::remove_file(&pending_path);
        }
        Err(KeyProtectionError::Absent) => {}
        Err(error) => return Err(protection_error(error)),
    }
    mark_recovery_pending(root)?;
    let volume_id = read_volume_id(root).map_err(protection_error)?;
    let mut code = Zeroizing::new([0u8; 32]);
    getrandom::fill(&mut *code).map_err(|_| "RECOVERY_CODE_GENERATION_FAILED".to_owned())?;
    let kit = volume
        .create_recovery_kit(volume_id, key_a_id, &*code)
        .map_err(protection_error)?;
    write_recovery_kit(root, &kit).map_err(protection_error)?;
    let mut slab = state
        .volume_recovery_code
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())?;
    let _ = slab.zeroize_slot(0);
    let display_code = Zeroizing::new(aak_ports::hex_encode(&*code));
    let handle = slab
        .stage_secret(0, 7, 3, display_code.as_bytes())
        .map_err(|_| "RECOVERY_CODE_STAGING_FAILED".to_owned())?;
    *state
        .volume_recovery_handle
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())? = Some(handle);
    *state
        .volume_recovery_confirmed
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())? = false;
    *state
        .volume_recovery_code_read
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())? = false;
    Ok(Some(handle.into()))
}

fn recovery_pending_path(root: &std::path::Path) -> PathBuf {
    root.join("aak").join("volume_recovery.pending")
}

fn mark_recovery_pending(root: &std::path::Path) -> Result<(), String> {
    let path = recovery_pending_path(root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| "RECOVERY_PENDING_WRITE_FAILED".to_owned())?;
    }
    fs::write(&path, b"AAK-RECOVERY-PENDING-V1\n")
        .map_err(|_| "RECOVERY_PENDING_WRITE_FAILED".to_owned())
}

fn clear_recovery_pending(root: &std::path::Path) -> Result<(), String> {
    match fs::remove_file(recovery_pending_path(root)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("RECOVERY_PENDING_CLEAR_FAILED".to_owned()),
    }
}

fn unlock_or_initialize_with(
    passphrase: &[u8],
    mission: &crate::orchestrator::MissionConfig,
    create: bool,
) -> Result<Option<UnlockedKeyProtection>, String> {
    let store = KeyProtectionStore::new(&mission.key_a_dir);
    match store.status() {
        KeyProtectionStatus::AbsentVerified if create || can_migrate(mission) => {
            store
                .initialize(
                    passphrase,
                    mission.audit_id,
                    mission.key_a_id,
                    MIN_PASSPHRASE_LENGTH,
                )
                .map_err(protection_error)?;
        }
        KeyProtectionStatus::AbsentVerified => {
            return Err("KEY_PROTECTION_ENVELOPE_MISSING".to_owned())
        }
        KeyProtectionStatus::Locked => {}
        KeyProtectionStatus::Unknown => return Err("KEY_PROTECTION_UNKNOWN".to_owned()),
    }
    store
        .unlock(passphrase, mission.audit_id, mission.key_a_id)
        .map(Some)
        .map_err(protection_error)
}

/// A pre-PR6 mission is migratable only if it has no sealed `K_time` and no keyed v2
/// credential record. A v2 record or sealed time key without its envelope means the key
/// material is lost; initializing a new envelope would make recovery impossible.
fn can_migrate(mission: &crate::orchestrator::MissionConfig) -> bool {
    if mission.key_a_dir.join("aak/time_key.sealed").exists() {
        return false;
    }
    let record = mission.key_a_dir.join(format!(
        "cred_{}.rec",
        aak_ports::hex_encode(&mission.audit_id.0)
    ));
    match fs::read(record) {
        Ok(bytes) => !bytes.starts_with(b"CRE2"),
        Err(_) => true,
    }
}

fn with_orchestrator<T>(
    state: &State<'_, AppState>,
    action: impl FnOnce(&mut MissionOrchestrator) -> Result<T, String>,
) -> Result<T, String> {
    let mut guard = state
        .orchestrator
        .lock()
        .map_err(|_| "orchestrator state is poisoned".to_owned())?;
    let orchestrator = guard
        .as_mut()
        .ok_or_else(|| "no mission created yet".to_owned())?;
    action(orchestrator)
}

/// Creates a new mission from the "Nouvelle mission" form.
///
/// # Errors
/// Returns a message if the configuration is invalid or a volume is missing.
#[command]
pub fn create_mission(
    state: State<'_, AppState>,
    config: MissionConfigDto,
) -> Result<UiProjectionDto, String> {
    let previous_audit_id = config.previous_audit_id.clone();
    let mut mission = config.into_config()?;
    let root = mission.key_a_dir.clone();
    *state
        .volume_root
        .lock()
        .map_err(|_| "VOLUME_STATE_POISONED".to_owned())? = Some(root.clone());
    let production = mission.environment == aak_ports::EnvironmentMode::Production;
    let registry = MissionRegistry::open(root.clone()).map_err(|error| error.code().to_owned())?;
    match registry.entry(mission.audit_id.0) {
        Ok(_) => return Err("AUDIT_ID_ALREADY_EXISTS".to_owned()),
        Err(crate::mission_registry::RegistryError::MissionNotFound) => {}
        Err(error) => return Err(error.code().to_owned()),
    }
    let previous_audit = previous_audit_id
        .as_deref()
        .map(parse_hex16)
        .transpose()?
        .map(|id| id.0);
    let passphrase = if production {
        Some(take_key_passphrase(&state)?.ok_or("KEY_PASSPHRASE_REQUIRED")?)
    } else {
        None
    };
    let volume_unlocked = match passphrase.as_deref() {
        Some(passphrase) => Some(unlock_volume(&root, mission.key_a_id, passphrase, true)?.0),
        None => None,
    };
    let recovery_handle = if production {
        match volume_unlocked.as_ref() {
            Some(volume) => {
                let handle = ensure_volume_recovery(&state, &root, mission.key_a_id, volume)?;
                *state
                    .volume_recovery_confirmed
                    .lock()
                    .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())? = handle.is_none();
                handle
            }
            None => None,
        }
    } else {
        None
    };
    let license = crate::license::load_for(
        &root,
        production,
        volume_unlocked.as_ref().map(UnlockedKeyProtection::k_mac),
    )
    .map_err(|error| error.code().to_owned())?;
    require_license_continuity(&registry, license.as_ref())?;
    let (now, time_available) = if production {
        let volume = volume_unlocked
            .as_ref()
            .ok_or("KEY_PROTECTION_REQUIRED".to_owned())?;
        let time = aak_adapters_sim::PlatformTimeAdapter::new_protected(
            root.clone(),
            aak_ports::EnvironmentMode::Production,
            volume,
            None,
        )
        .map_err(|_| "LICENSE_TIME_UNAVAILABLE".to_owned())?;
        let observation = time
            .observe_qualified_time()
            .map_err(|_| "LICENSE_TIME_UNAVAILABLE".to_owned())?;
        (observation.utc_seconds, observation.is_usable())
    } else {
        (registry_now(), true)
    };
    let license_state = license
        .as_ref()
        .map_or(crate::license::LicenseState::Absent, |record| {
            record.state_at(now, time_available)
        });
    if license.is_some() && !time_available {
        return Err("LICENSE_TIME_UNAVAILABLE".to_owned());
    }
    if license.is_some() && license_state != crate::license::LicenseState::Active {
        return Err("LICENSE_NOT_ACTIVE".to_owned());
    }
    if let Some(previous) = previous_audit {
        if previous == mission.audit_id.0 {
            return Err("PREVIOUS_AUDIT_SELF_REFERENCE".to_owned());
        }
        let entry = registry
            .entry(previous)
            .map_err(|error| error.code().to_owned())?;
        if entry.state == crate::mission_registry::MissionState::Purged {
            return Err("PREVIOUS_AUDIT_PURGED".to_owned());
        }
        if entry.closed_at_utc_s.is_none() {
            return Err("PREVIOUS_AUDIT_NOT_CLOSED".to_owned());
        }
        if let (Some(entry_license), Some(record)) = (entry.license_id.as_deref(), license.as_ref())
        {
            if entry_license != record.license_id {
                return Err("PREVIOUS_AUDIT_LICENSE_MISMATCH".to_owned());
            }
        }
        if license_state != crate::license::LicenseState::Active {
            return Err("LICENSE_NOT_ACTIVE".to_owned());
        }
    }
    let mission_dir = registry
        .ensure_mission(mission.audit_id.0, mission.asset_id.0, registry_now(), None)
        .map_err(|error| error.code().to_owned())?;
    if let Some(previous) = previous_audit {
        registry
            .set_previous_audit(mission.audit_id.0, previous)
            .map_err(|error| error.code().to_owned())?;
    }
    if let Some(record) = license.as_ref() {
        registry
            .set_license_id(mission.audit_id.0, &record.license_id)
            .map_err(|error| error.code().to_owned())?;
    }
    mission.key_a_root = Some(root);
    mission.key_a_dir = mission_dir;
    let mission_unlocked = match passphrase.as_deref() {
        Some(passphrase) => unlock_or_initialize_with(passphrase, &mission, true)?,
        None => None,
    };
    let mut guard = state
        .orchestrator
        .lock()
        .map_err(|_| "orchestrator state is poisoned".to_owned())?;
    if let Some(existing) = guard.as_ref() {
        if existing.projection().phase != crate::orchestrator::MissionPhase::Closed {
            return Err("MISSION_ALREADY_ACTIVE".to_owned());
        }
    }
    state.cancel.reset();
    let orchestrator = match (mission_unlocked.as_ref(), volume_unlocked.as_ref()) {
        (Some(mission_keys), Some(volume_keys)) => MissionOrchestrator::new_with_volume_protection(
            mission,
            state.cancel.clone(),
            mission_keys,
            volume_keys,
        ),
        _ => MissionOrchestrator::new_with_cancel(mission, state.cancel.clone()),
    }
    .map_err(|error| error_text(&error))?;
    let projection = orchestrator.projection();
    *guard = Some(orchestrator);
    let mut dto = UiProjectionDto::from(projection);
    dto.volume_recovery_handle = recovery_handle;
    Ok(dto)
}

/// Opens an existing mission from its latest verified snapshot.
///
/// # Errors
/// Returns a message if no mission exists, a mission is already open, or the snapshot is invalid.
#[command]
pub fn open_mission(
    state: State<'_, AppState>,
    config: MissionConfigDto,
) -> Result<UiProjectionDto, String> {
    let mut mission = config.into_config()?;
    let root = mission.key_a_dir.clone();
    *state
        .volume_root
        .lock()
        .map_err(|_| "VOLUME_STATE_POISONED".to_owned())? = Some(root.clone());
    let registry = MissionRegistry::open(root.clone()).map_err(|error| error.code().to_owned())?;
    let entry = registry
        .entry(mission.audit_id.0)
        .map_err(|error| error.code().to_owned())?;
    if entry.state == crate::mission_registry::MissionState::Purged {
        return Err("MISSION_PURGED".to_owned());
    }
    let mission_dir = registry.mission_dir(mission.audit_id.0);
    registry
        .touch(mission.audit_id.0, registry_now())
        .map_err(|error| error.code().to_owned())?;
    mission.key_a_root = Some(root);
    mission.key_a_dir = mission_dir;
    let production = mission.environment == aak_ports::EnvironmentMode::Production;
    let passphrase = if production {
        Some(take_key_passphrase(&state)?.ok_or("KEY_PASSPHRASE_REQUIRED")?)
    } else {
        None
    };
    let volume_unlocked = match passphrase.as_deref() {
        Some(passphrase) => {
            Some(unlock_volume(mission.root_dir(), mission.key_a_id, passphrase, false)?.0)
        }
        None => None,
    };
    let recovery_handle = if production {
        match volume_unlocked.as_ref() {
            Some(volume) => {
                let handle =
                    ensure_volume_recovery(&state, mission.root_dir(), mission.key_a_id, volume)?;
                *state
                    .volume_recovery_confirmed
                    .lock()
                    .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())? = handle.is_none();
                handle
            }
            None => None,
        }
    } else {
        None
    };
    let mission_unlocked = match passphrase.as_deref() {
        Some(passphrase) => unlock_or_initialize_with(passphrase, &mission, false)?,
        None => None,
    };
    let mut guard = state
        .orchestrator
        .lock()
        .map_err(|_| "orchestrator state is poisoned".to_owned())?;
    if guard.is_some() {
        return Err("MISSION_ALREADY_OPEN".to_owned());
    }
    state.cancel.reset();
    let orchestrator = match (mission_unlocked.as_ref(), volume_unlocked.as_ref()) {
        (Some(mission_keys), Some(volume_keys)) => {
            MissionOrchestrator::open_existing_with_volume_protection(
                mission,
                state.cancel.clone(),
                mission_keys,
                volume_keys,
            )
        }
        _ => MissionOrchestrator::open_existing_with_cancel(mission, state.cancel.clone()),
    }
    .map_err(|error| error_text(&error))?;
    let projection = orchestrator.projection();
    *guard = Some(orchestrator);
    let mut dto = UiProjectionDto::from(projection);
    dto.volume_recovery_handle = recovery_handle;
    Ok(dto)
}

/// Lists missions stored on mounted `Clé A`.
///
/// # Errors
/// Returns a message if the registry is missing or corrupt.
#[command]
pub fn list_missions(request: MissionListRequest) -> Result<Vec<MissionSummaryDto>, String> {
    let registry = MissionRegistry::open(PathBuf::from(&request.key_a_dir))
        .map_err(|error| error.code().to_owned())?;
    let entries = registry.list().map_err(|error| error.code().to_owned())?;
    Ok(entries.iter().map(MissionSummaryDto::from_entry).collect())
}

/// Sets the next audit due date for a mission in the registry.
///
/// # Errors
/// Returns a message if the audit identifier is invalid, the mission is unknown, or the
/// registry cannot be written.
#[command]
pub fn set_next_audit_due(request: NextAuditDueRequest) -> Result<(), String> {
    let audit = parse_hex16(&request.audit_id)?.0;
    let registry = MissionRegistry::open(PathBuf::from(&request.key_a_dir))
        .map_err(|error| error.code().to_owned())?;
    let entry = registry
        .entry(audit)
        .map_err(|error| error.code().to_owned())?;
    if entry.closed_at_utc_s.is_none() {
        return Err("MISSION_NOT_CLOSED".to_owned());
    }
    let now = registry_now();
    if request.due_utc_s <= now {
        return Err("NEXT_AUDIT_DATE_PAST".to_owned());
    }
    if request.due_utc_s > aak_core::add_calendar_months_utc(now, 3) {
        return Err("NEXT_AUDIT_DATE_TOO_FAR".to_owned());
    }
    registry
        .set_next_audit_due(audit, request.due_utc_s)
        .map_err(|error| error.code().to_owned())
}

/// Archives a mission without deleting its directory.
///
/// # Errors
/// Returns a message if the mission is active or the registry cannot be written.
#[command]
pub fn archive_mission(
    state: State<'_, AppState>,
    request: ArchiveMissionRequest,
) -> Result<(), String> {
    let audit = parse_hex16(&request.audit_id)?.0;
    let guard = state
        .orchestrator
        .lock()
        .map_err(|_| "orchestrator state is poisoned".to_owned())?;
    if let Some(existing) = guard.as_ref() {
        if existing.audit_id().0 == audit {
            return Err("MISSION_ACTIVE".to_owned());
        }
    }
    drop(guard);
    let registry = MissionRegistry::open(PathBuf::from(&request.key_a_dir))
        .map_err(|error| error.code().to_owned())?;
    registry
        .archive(audit, registry_now())
        .map_err(|error| error.code().to_owned())
}

/// Purges a mission after Director/time/plan checks, then verifies absence and writes a
/// `DeletionRecord` outside the deleted directory.
///
/// # Errors
/// Returns a message if the mission is not open, the Director code is invalid, time is
/// unavailable, the plan is not approved, or deletion/record verification fails.
#[command]
pub fn purge_mission(
    state: State<'_, AppState>,
    request: PurgeMissionRequest,
) -> Result<PurgeMissionDto, String> {
    let audit = parse_hex16(&request.audit_id)?.0;
    let root = PathBuf::from(&request.key_a_dir);
    let registry = MissionRegistry::open(root.clone()).map_err(|error| error.code().to_owned())?;
    let mission_dir = registry.mission_dir(audit);
    let mut guard = state
        .orchestrator
        .lock()
        .map_err(|_| "orchestrator state is poisoned".to_owned())?;
    let Some(existing) = guard.as_mut() else {
        return Err("MISSION_NOT_OPEN".to_owned());
    };
    if existing.audit_id().0 != audit {
        return Err("ANOTHER_MISSION_ACTIVE".to_owned());
    }
    let plan = existing
        .authorize_purge(request.director_secret.into(), request.confirmed)
        .map_err(|error| error_text(&error))?;
    let digest = plan.digest().map_err(|error| error.code().to_owned())?;
    *guard = None;
    drop(guard);

    let removed = fs::remove_dir_all(&mission_dir);
    let confirmed = removed.is_ok() && !mission_dir.exists();
    let verified = if confirmed {
        vec![mission_dir.to_string_lossy().into_owned()]
    } else {
        Vec::new()
    };
    let record = if confirmed {
        aak_core::DeletionRecord::confirmed(&plan, 2, plan.created_at_utc_s, verified.clone())
    } else {
        aak_core::DeletionRecord::unknown(&plan, 2, plan.created_at_utc_s)
    }
    .map_err(|error| error.code().to_owned())?;

    let deletions = root.join("aak").join("deletions");
    let record_written = fs::create_dir_all(&deletions)
        .and_then(|()| {
            fs::write(
                deletions.join(format!("{}.json", aak_ports::hex_encode(&audit))),
                serde_json::to_vec_pretty(&record).map_err(|_| std::io::Error::other("json"))?,
            )
        })
        .is_ok();
    let registry_updated = confirmed && registry.mark_purged(audit).is_ok();
    let status = if confirmed && record_written && registry_updated {
        "PURGED"
    } else {
        "UNKNOWN"
    };
    Ok(PurgeMissionDto {
        status: status.to_owned(),
        plan_digest: hex32(&digest),
        verified_locations: verified,
    })
}

/// Returns the current projection, or `null` before mission creation.
///
/// # Errors
/// Returns a message if the state lock is poisoned.
#[command]
pub fn get_projection(state: State<'_, AppState>) -> Result<Option<UiProjectionDto>, String> {
    let guard = state
        .orchestrator
        .lock()
        .map_err(|_| "orchestrator state is poisoned".to_owned())?;
    Ok(guard
        .as_ref()
        .map(|orchestrator| orchestrator.projection().into()))
}

/// Dispatches a typed UI event.
///
/// # Errors
/// Returns a message if no mission exists or the event is rejected.
#[command]
pub fn dispatch_ui_event(
    state: State<'_, AppState>,
    event: UiEventDto,
) -> Result<UiProjectionDto, String> {
    let event = event.into_event()?;
    let recovery_confirmed = *state
        .volume_recovery_confirmed
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())?;
    with_orchestrator(&state, |orchestrator| {
        if matches!(&event, crate::orchestrator::UiEvent::Activate { .. })
            && orchestrator.environment() == aak_ports::EnvironmentMode::Production
            && !recovery_confirmed
        {
            return Err("VOLUME_RECOVERY_NOT_CONFIRMED".to_owned());
        }
        orchestrator
            .dispatch_tagged(OriginTaggedEvent::real(event))
            .map(UiProjectionDto::from)
            .map_err(|error| error_text(&error))
    })
}

/// Verifies the local export package with the T1.1 reader.
///
/// # Errors
/// Returns a message if no mission exists or the package is invalid.
#[command]
pub fn verify_export_axes(state: State<'_, AppState>) -> Result<ReaderAxesDto, String> {
    with_orchestrator(&state, |orchestrator| {
        orchestrator
            .verify_export_package()
            .map(ReaderAxesDto::from)
            .map_err(|error| error_text(&error))
    })
}

/// Copies the export package to the local TEST delivery directory.
///
/// # Errors
/// Returns a message if no mission exists or the package is missing.
#[command]
pub fn deliver_export_package(state: State<'_, AppState>) -> Result<ExportDeliveryDto, String> {
    with_orchestrator(&state, |orchestrator| {
        orchestrator
            .deliver_export_package()
            .map(|copied_files| ExportDeliveryDto {
                status: "DELIVERED_TEST_LOCAL",
                copied_files,
            })
            .map_err(|error| error_text(&error))
    })
}

/// Runs the debug-only F1 replay on a freshly created mission and persists its proof on `Clé A`.
///
/// # Errors
/// Returns a message if no mission exists, the mission is not fresh, the environment is not
/// `TEST`, or a replay guard rejects a step.
#[cfg(feature = "test-harness")]
#[command]
pub fn run_f1_replay(
    state: State<'_, AppState>,
    request: F1ReplayRequest,
) -> Result<F1ReplayDto, String> {
    let mode = match request.mode.as_deref().unwrap_or("SIMULATED") {
        "SIMULATED" => ReplayMode::Simulated,
        "REAL" => return Err("F1_REPLAY_REAL_MODE_IPC_FORBIDDEN".to_owned()),
        other => return Err(format!("unknown replay mode: {other}")),
    };
    with_orchestrator(&state, |orchestrator| {
        crate::f1_replay::run_replay_with_proof(orchestrator, mode, None)
            .map(|receipt| F1ReplayDto::from(&receipt))
            .map_err(|error| error_text(&error))
    })
}

fn parse_secret_body(body: &InvokeBody) -> Result<(SecretPurpose, Vec<u8>), String> {
    match body {
        InvokeBody::Raw(raw) => {
            let (&tag, rest) = raw.split_first().ok_or("SECRET_PAYLOAD_EMPTY")?;
            let purpose =
                SecretPurpose::try_from(tag).map_err(|()| "UNKNOWN_SECRET_PURPOSE".to_owned())?;
            Ok((purpose, rest.to_vec()))
        }
        InvokeBody::Json(value) => {
            // Deserialize directly from the borrowed value: a clone would leave another
            // unzeroized copy of the secret in the request buffer.
            let dto =
                SecretSubmissionDto::deserialize(value).map_err(|_| "SECRET_PAYLOAD_INVALID")?;
            Ok((parse_secret_purpose(&dto.purpose)?, dto.bytes))
        }
    }
}

/// Stages a raw secret in the opaque slab and returns an opaque handle.
///
/// # Errors
/// Returns a message if no mission exists or the secret is invalid.
#[command]
pub fn submit_secret_ui(
    state: State<'_, AppState>,
    request: Request<'_>,
) -> Result<SecretHandleDto, String> {
    let (purpose, mut secret) = parse_secret_body(request.body())?;
    let result = with_orchestrator(&state, |orchestrator| {
        orchestrator
            .submit_secret_ui(purpose, &secret)
            .map(SecretHandleDto::from)
            .map_err(|error| error_text(&error))
    });
    secret.zeroize();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::{AssetId, AuditId, OperationalKeyAId};
    use std::path::Path;

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "aak_commands_{}_{}_{}",
            std::process::id(),
            label,
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn production_mission(dir: &Path) -> crate::orchestrator::MissionConfig {
        let key_b = dir.join("b");
        fs::create_dir_all(&key_b).expect("key b");
        crate::orchestrator::MissionConfig {
            audit_id: AuditId([0x11; 16]),
            key_a_id: OperationalKeyAId([0xA1; 16]),
            asset_id: AssetId([0x42; 16]),
            key_a_dir: dir.to_path_buf(),
            key_a_root: None,
            key_b_dir: key_b,
            envelope_id_expected: "ENV-2026-001".into(),
            environment: aak_ports::EnvironmentMode::Production,
            target_os: aak_ports::TargetOs::MacOs,
            target_build: "TEST macOS".to_owned(),
            network_mode: aak_core::NetworkMode::Real,
            collector_mode: crate::orchestrator::CollectorMode::Auto,
            free_bytes_available: 10 * 1024 * 1024,
            backup_b_real_test: false,
            closure_profile: aak_core::ClosureProfile::Demo,
        }
    }

    #[test]
    fn key_protection_initializes_on_create_and_unlocks_on_open() {
        let dir = temp_dir("protection_flow");
        let mission = production_mission(&dir);
        let first =
            unlock_or_initialize_with(b"Correct#Horse#Battery#9", &mission, true).expect("create");
        assert!(first.is_some());
        assert!(dir.join("aak/key_protection.bin").exists());
        drop(first);
        let reopened =
            unlock_or_initialize_with(b"Correct#Horse#Battery#9", &mission, false).expect("open");
        assert!(reopened.is_some());
        assert!(
            unlock_or_initialize_with(b"Wrong#Horse#Battery#9", &mission, false)
                .unwrap_err()
                .contains("WRONG_PASSPHRASE")
        );
        let weak = temp_dir("protection_weak");
        let weak_mission = production_mission(&weak);
        assert!(unlock_or_initialize_with(b"Ab#1", &weak_mission, true)
            .unwrap_err()
            .contains("WEAK_PASSPHRASE"));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&weak);
    }

    #[test]
    fn volume_protection_initializes_once_and_reopens_across_audits() {
        let dir = temp_dir("volume_flow");
        let mission = production_mission(&dir);
        let passphrase = b"Correct#Horse#Battery#9";
        let (first, created) =
            unlock_volume(&dir, mission.key_a_id, passphrase, true).expect("create");
        assert!(created);
        assert!(dir.join("aak/volume_protection.bin").exists());
        assert!(dir.join("aak/volume_id.bin").exists());
        let (bound_volume, bound_key) =
            aak_adapters_sim::key_a_protection::read_volume_binding(&dir).expect("binding");
        assert_eq!(bound_volume, read_volume_id(&dir).expect("volume id"));
        assert_eq!(bound_key, mission.key_a_id.0);
        assert_eq!(
            unlock_volume(&dir, OperationalKeyAId([0xA2; 16]), passphrase, false).err(),
            Some("VOLUME_KEY_ID_MISMATCH".to_owned())
        );
        let k_mac = *first.k_mac();
        drop(first);

        let (reopened, created) =
            unlock_volume(&dir, mission.key_a_id, passphrase, false).expect("open");
        assert!(!created);
        assert_eq!(*reopened.k_mac(), k_mac);
        assert!(
            unlock_volume(&dir, mission.key_a_id, b"Wrong#Horse#Battery#9", false)
                .unwrap_err()
                .contains("WRONG_PASSPHRASE")
        );

        fs::remove_file(dir.join("aak/volume_protection.bin")).expect("remove envelope");
        assert_eq!(
            unlock_volume(&dir, mission.key_a_id, passphrase, true).err(),
            Some("KEY_PROTECTION_ENVELOPE_MISSING".to_owned())
        );
        assert!(!dir.join("aak/volume_protection.bin").exists());

        let other = temp_dir("volume_other");
        let other_mission = production_mission(&other);
        assert_eq!(
            unlock_volume(&other, other_mission.key_a_id, passphrase, false).err(),
            Some("KEY_PROTECTION_ENVELOPE_MISSING".to_owned())
        );
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&other);
    }

    #[test]
    fn recovery_pending_marker_round_trips() {
        let dir = temp_dir("recovery_pending");
        mark_recovery_pending(&dir).expect("mark");
        assert!(recovery_pending_path(&dir).exists());
        clear_recovery_pending(&dir).expect("clear");
        assert!(!recovery_pending_path(&dir).exists());
        clear_recovery_pending(&dir).expect("clear idempotent");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn restore_volume_from_kit_rewraps_the_same_mk() {
        use aak_adapters_sim::key_a_protection::{KeyProtectionParams, KeyProtectionStore};

        let dir = temp_dir("restore_kit");
        let mission = production_mission(&dir);
        let passphrase = b"Correct#Horse#Battery#9";
        let new_passphrase = b"Another#Correct#Horse#7";
        let code = [0x42; aak_adapters_sim::key_a_protection::RECOVERY_CODE_LEN];
        let volume_id = read_or_create_volume_id(&dir).expect("volume id");
        let store = KeyProtectionStore::new_volume(&dir);
        store
            .initialize_volume_with_params(
                passphrase,
                volume_id,
                mission.key_a_id,
                16,
                KeyProtectionParams::TEST,
            )
            .expect("volume");
        let unlocked = store
            .unlock_volume(passphrase, volume_id, mission.key_a_id)
            .expect("unlock");
        let kit = unlocked
            .create_recovery_kit_with_params(
                volume_id,
                mission.key_a_id,
                &code,
                KeyProtectionParams::TEST,
            )
            .expect("kit");
        write_recovery_kit(&dir, &kit).expect("write kit");
        let k_mac = *unlocked.k_mac();
        drop(unlocked);
        fs::remove_file(store.path()).expect("remove envelope");
        fs::remove_file(dir.join("aak/volume_id.bin")).expect("remove volume id");
        let _ = fs::remove_file(dir.join("aak/volume_binding.bin"));
        restore_volume_from_kit(
            &dir,
            mission.key_a_id,
            &aak_ports::hex_encode(&code),
            new_passphrase,
            false,
        )
        .expect("restore");
        let restored = store
            .unlock_volume(new_passphrase, volume_id, mission.key_a_id)
            .expect("unlock restored");
        assert_eq!(*restored.k_mac(), k_mac);
        assert_eq!(
            aak_adapters_sim::key_a_protection::read_volume_id(&dir).expect("volume id"),
            volume_id
        );
        assert_eq!(
            aak_adapters_sim::key_a_protection::read_volume_binding(&dir)
                .expect("binding")
                .1,
            mission.key_a_id.0
        );
        assert!(restore_volume_from_kit(
            &dir,
            mission.key_a_id,
            &aak_ports::hex_encode(&[0x43; 32]),
            new_passphrase,
            true,
        )
        .unwrap_err()
        .contains("WRONG_PASSPHRASE"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_missing_licence_cannot_restart_a_known_volume() {
        let dir = temp_dir("license_continuity");
        let audit = [0x11; 16];
        let registry = MissionRegistry::open(dir.clone()).expect("registry");
        registry
            .ensure_mission(audit, [0x42; 16], 1, None)
            .expect("mission");
        registry
            .set_license_id(audit, "LIC-001")
            .expect("license id");
        assert_eq!(
            require_license_continuity(&registry, None),
            Err("LICENSE_RECORD_MISSING".to_owned())
        );
        let record =
            crate::license::LicenseRecord::start("LIC-001", aak_ports::hex_encode(&audit), 1)
                .expect("record");
        assert_eq!(require_license_continuity(&registry, Some(&record)), Ok(()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pre_pr6_v1_mission_migrates_but_v2_without_envelope_is_refused() {
        let dir = temp_dir("protection_migrate");
        let mission = production_mission(&dir);
        let auth = aak_adapters_sim::VolumeAuthSecretAdapter::new(dir.clone());
        auth.provision_prepared_mission(mission.audit_id)
            .expect("v1 credential record");
        let migrated = unlock_or_initialize_with(b"Correct#Horse#Battery#9", &mission, false)
            .expect("migrate");
        assert!(migrated.is_some());
        assert!(dir.join("aak/key_protection.bin").exists());

        let sealed = temp_dir("protection_v2_orphan");
        let sealed_mission = production_mission(&sealed);
        let record = sealed.join(format!(
            "cred_{}.rec",
            aak_ports::hex_encode(&sealed_mission.audit_id.0)
        ));
        let mut bytes = vec![0u8; 156];
        bytes[..4].copy_from_slice(b"CRE2");
        fs::write(record, bytes).expect("orphan v2 record");
        assert_eq!(
            unlock_or_initialize_with(b"Correct#Horse#Battery#9", &sealed_mission, false)
                .unwrap_err(),
            "KEY_PROTECTION_ENVELOPE_MISSING"
        );
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&sealed);
    }

    #[test]
    fn raw_secret_body_parses_the_purpose_prefix() {
        assert_eq!(
            parse_secret_body(&InvokeBody::Raw(vec![1, b'a', b'b'])),
            Ok((SecretPurpose::DirectorCode, vec![b'a', b'b']))
        );
        assert_eq!(
            parse_secret_body(&InvokeBody::Raw(vec![2, b'1', b'2'])),
            Ok((SecretPurpose::AuditorCode, vec![b'1', b'2']))
        );
        assert_eq!(
            parse_secret_body(&InvokeBody::Raw(vec![4, b'p', b'w'])),
            Ok((SecretPurpose::KeyPassphrase, vec![b'p', b'w']))
        );
        assert_eq!(
            parse_secret_body(&InvokeBody::Raw(Vec::new())),
            Err("SECRET_PAYLOAD_EMPTY".to_owned())
        );
        assert_eq!(
            parse_secret_body(&InvokeBody::Raw(vec![11, b'x'])),
            Err("UNKNOWN_SECRET_PURPOSE".to_owned())
        );
    }

    #[test]
    fn json_secret_body_remains_supported_for_compatibility() {
        let body = InvokeBody::Json(serde_json::json!({
            "purpose": "EXPORT_SECRET",
            "bytes": [1, 2, 3]
        }));
        assert_eq!(
            parse_secret_body(&body),
            Ok((SecretPurpose::ExportSecret, vec![1, 2, 3]))
        );
    }
}

/// Opens the dedicated `SECRET_UI` window from Rust with a fixed label and URL.
///
/// The cockpit never receives webview-creation rights: it can only request one of the two
/// fixed secret windows, and that window alone holds the `read_*` permissions.
///
/// # Errors
/// Returns a message for an unknown kind or a webview creation failure.
#[command]
pub fn open_secret_window(
    app: tauri::AppHandle,
    kind: String,
    remaining_ms: Option<u64>,
    mode: Option<String>,
    purpose: Option<String>,
    request: Option<String>,
) -> Result<(), String> {
    use tauri::Manager;
    let input_mode = mode.as_deref() == Some("input");
    let (label, title, url) = if input_mode {
        let purpose = purpose.ok_or("SECRET_INPUT_PURPOSE_REQUIRED")?;
        if !matches!(
            purpose.as_str(),
            "DIRECTOR_CODE"
                | "AUDITOR_CODE"
                | "KEY_PASSPHRASE"
                | "BACKUP_PASSPHRASE"
                | "ORDER_PASSPHRASE"
                | "VOLUME_RECOVERY_CODE"
                | "VOLUME_NEW_PASSPHRASE"
                | "VOLUME_OLD_PASSPHRASE"
        ) {
            return Err("UNKNOWN_SECRET_PURPOSE".to_owned());
        }
        let request = request.ok_or("SECRET_INPUT_REQUEST_REQUIRED")?;
        if request.is_empty()
            || request.len() > 64
            || !request
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-')
        {
            return Err("SECRET_INPUT_REQUEST_INVALID".to_owned());
        }
        let title = match purpose.as_str() {
            "KEY_PASSPHRASE" => "Phrase de passe — Clé A",
            "BACKUP_PASSPHRASE" => "Phrase de passe — Backup B",
            "ORDER_PASSPHRASE" => "Mot de passe — commande",
            "VOLUME_RECOVERY_CODE" => "Code de récupération — Clé A",
            "VOLUME_NEW_PASSPHRASE" => "Nouvelle phrase — Clé A",
            "VOLUME_OLD_PASSPHRASE" => "Phrase actuelle — Clé A",
            _ => "Saisie du code",
        };
        (
            "secret-input",
            title,
            format!("secret.html?mode=input&purpose={purpose}&request={request}"),
        )
    } else {
        let (label, title) = match kind.as_str() {
            "handover" => ("secret-handover", "Code auditeur — remise séparée"),
            "export" => ("secret-export", "Secret d’export — 60 s"),
            "recovery" => ("secret-recovery", "Code de récupération — Clé A"),
            _ => return Err("UNKNOWN_SECRET_WINDOW".to_owned()),
        };
        let max_remaining = if kind == "recovery" { 600_000 } else { 60_000 };
        let remaining = remaining_ms.unwrap_or(max_remaining).min(max_remaining);
        (
            label,
            title,
            format!("secret.html?kind={kind}&remaining={remaining}"),
        )
    };
    if let Some(window) = app.get_webview_window(label) {
        // A stale input window must not keep the previous request identifier.
        let _ = window.destroy();
    }
    tauri::WebviewWindowBuilder::new(&app, label, tauri::WebviewUrl::App(url.into()))
        .title(title)
        .inner_size(520.0, 320.0)
        .min_inner_size(420.0, 260.0)
        .resizable(false)
        .always_on_top(true)
        .center()
        .build()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Opens the isolated internal report reader window.
///
/// The main cockpit can request the window, but only the `report-reader` capability grants
/// `read_internal_report`; the report bytes never cross into the main webview.
///
/// # Errors
/// Returns a message if the window cannot be created.
#[command]
pub fn open_report_reader(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    if let Some(window) = app.get_webview_window("report-reader") {
        window.set_focus().map_err(|error| error.to_string())?;
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(
        &app,
        "report-reader",
        tauri::WebviewUrl::App("report.html".into()),
    )
    .title("Alliance Audit Key — Rapport interne")
    .inner_size(900.0, 700.0)
    .min_inner_size(600.0, 420.0)
    .resizable(true)
    .center()
    .build()
    .map(|_| ())
    .map_err(|error| error.to_string())
}

/// Reads the issued Auditor code once for the Director handover.
///
/// # Errors
/// Returns a message if no Director session or pending code exists.
#[command]
pub fn read_handover_code(state: State<'_, AppState>) -> Result<Response, String> {
    with_orchestrator(&state, |orchestrator| {
        orchestrator
            .read_handover_code_once()
            .map(|mut bytes| Response::new(std::mem::take(&mut *bytes)))
            .map_err(|error| error_text(&error))
    })
}

/// Reads the one-time volume recovery code for `SECRET_UI`.
///
/// The handle is consumed and its slab slot is zeroized immediately after the read.
///
/// # Errors
/// Returns a message for an invalid or already consumed handle.
#[command]
pub fn read_volume_recovery_code(state: State<'_, AppState>) -> Result<Response, String> {
    let handle = state
        .volume_recovery_handle
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())?
        .take()
        .ok_or_else(|| "RECOVERY_CODE_ABSENT".to_owned())?;
    let mut slab = state
        .volume_recovery_code
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())?;
    let mut bytes = slab
        .read_secret_for_ui(handle)
        .map_err(|_| "RECOVERY_CODE_INVALID".to_owned())?;
    slab.zeroize_slot(handle.slot as usize)
        .map_err(|_| "RECOVERY_CODE_INVALID".to_owned())?;
    *state
        .volume_recovery_code_read
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())? = true;
    Ok(Response::new(std::mem::take(&mut *bytes)))
}

/// Restores a volume protection envelope from its recovery kit.
///
/// The recovery code and the new passphrase are read from the pre-mission slab and zeroized.
/// The recovered master key is unchanged, so the licence, `K_time` and organisation seed
/// remain valid.
///
/// # Errors
/// Returns a message for an invalid code, a missing/tampered kit, a mismatched binding, or a
/// refused replacement.
#[command]
pub fn restore_volume_recovery(
    state: State<'_, AppState>,
    request: RestoreVolumeRequest,
) -> Result<(), String> {
    let root = std::fs::canonicalize(&request.key_a_dir).map_err(|_| "KEY_A_DIR_INVALID")?;
    if !root.is_dir() {
        return Err("KEY_A_DIR_INVALID".to_owned());
    }
    {
        let guard = state
            .orchestrator
            .lock()
            .map_err(|_| "orchestrator state is poisoned".to_owned())?;
        if guard.as_ref().is_some_and(|orchestrator| {
            orchestrator.projection().phase != crate::orchestrator::MissionPhase::Closed
        }) {
            return Err("MISSION_ALREADY_OPEN".to_owned());
        }
    }
    let key_a_id = parse_key16(&request.key_a_id)?;
    let recovery_handle: aak_ports::SecretHandle = request.recovery_code.into();
    let passphrase_handle: aak_ports::SecretHandle = request.new_passphrase.into();
    let mut slab = state
        .restore_secrets
        .lock()
        .map_err(|_| "RESTORE_SECRET_STATE_POISONED".to_owned())?;
    let code_ascii = slab
        .read_secret_for_ui(recovery_handle)
        .map_err(|_| "RECOVERY_CODE_INVALID".to_owned())?;
    let passphrase = slab
        .read_secret_for_ui(passphrase_handle)
        .map_err(|_| "RECOVERY_PASSPHRASE_INVALID".to_owned())?;
    let _ = slab.zeroize_slot(0);
    let _ = slab.zeroize_slot(1);
    let _ = slab.zeroize_slot(2);
    drop(slab);
    let code_text = std::str::from_utf8(&code_ascii).map_err(|_| "RECOVERY_CODE_INVALID")?;
    restore_volume_from_kit(
        &root,
        key_a_id,
        code_text,
        &passphrase,
        request.confirm_replace,
    )
}

fn restore_volume_from_kit(
    root: &std::path::Path,
    key_a_id: aak_ports::OperationalKeyAId,
    recovery_code_hex: &str,
    passphrase: &[u8],
    confirm_replace: bool,
) -> Result<(), String> {
    let kit = read_recovery_kit(root).map_err(protection_error)?;
    let (kit_volume, kit_key) = recovery_kit_binding(&kit).map_err(protection_error)?;
    if kit_key != key_a_id {
        return Err("VOLUME_KEY_ID_MISMATCH".to_owned());
    }
    let volume_id = match read_volume_id(root) {
        Ok(volume_id) if volume_id == kit_volume => volume_id,
        Ok(_) => return Err("VOLUME_KEY_ID_MISMATCH".to_owned()),
        // Do not write the volume id before the kit is authenticated: a wrong kit must not
        // leave an unauthenticated volume_id that blocks the next legitimate restore.
        Err(KeyProtectionError::Absent) => kit_volume,
        Err(error) => return Err(protection_error(error)),
    };
    let code = Zeroizing::new(
        aak_ports::hex_decode(recovery_code_hex).map_err(|_| "RECOVERY_CODE_INVALID".to_owned())?,
    );
    if code.len() != aak_adapters_sim::key_a_protection::RECOVERY_CODE_LEN {
        return Err("RECOVERY_CODE_INVALID".to_owned());
    }
    let mk = open_recovery_kit(&kit, &code, volume_id, key_a_id).map_err(protection_error)?;
    ensure_volume_id(root, volume_id).map_err(protection_error)?;
    KeyProtectionStore::new_volume(root)
        .restore_volume_with_mk(
            passphrase,
            volume_id,
            key_a_id,
            &mk,
            MIN_PASSPHRASE_LENGTH,
            confirm_replace,
        )
        .map_err(protection_error)?;
    ensure_volume_id(root, volume_id).map_err(protection_error)?;
    ensure_volume_binding(root, volume_id, key_a_id).map_err(protection_error)?;
    Ok(())
}

/// Rotates the volume passphrase while preserving the master key.
///
/// # Errors
/// Returns a message for a wrong old passphrase, a weak new passphrase, or a storage failure.
#[command]
pub fn rotate_volume_passphrase(
    state: State<'_, AppState>,
    request: RotateVolumePassphraseRequest,
) -> Result<(), String> {
    let root = std::fs::canonicalize(&request.key_a_dir).map_err(|_| "KEY_A_DIR_INVALID")?;
    if !root.is_dir() {
        return Err("KEY_A_DIR_INVALID".to_owned());
    }
    {
        let guard = state
            .orchestrator
            .lock()
            .map_err(|_| "orchestrator state is poisoned".to_owned())?;
        if guard.as_ref().is_some_and(|orchestrator| {
            orchestrator.projection().phase != crate::orchestrator::MissionPhase::Closed
        }) {
            return Err("MISSION_ALREADY_OPEN".to_owned());
        }
    }
    let key_a_id = parse_key16(&request.key_a_id)?;
    let old_handle: aak_ports::SecretHandle = request.old_passphrase.into();
    let new_handle: aak_ports::SecretHandle = request.new_passphrase.into();
    let mut slab = state
        .restore_secrets
        .lock()
        .map_err(|_| "RESTORE_SECRET_STATE_POISONED".to_owned())?;
    let old_passphrase = slab
        .read_secret_for_ui(old_handle)
        .map_err(|_| "VOLUME_OLD_PASSPHRASE_INVALID".to_owned())?;
    let new_passphrase = slab
        .read_secret_for_ui(new_handle)
        .map_err(|_| "VOLUME_NEW_PASSPHRASE_INVALID".to_owned())?;
    let _ = slab.zeroize_slot(0);
    let _ = slab.zeroize_slot(1);
    let _ = slab.zeroize_slot(2);
    drop(slab);
    let volume_id = read_volume_id(&root).map_err(protection_error)?;
    KeyProtectionStore::new_volume(&root)
        .change_volume_passphrase(
            &old_passphrase,
            &new_passphrase,
            volume_id,
            key_a_id,
            MIN_PASSPHRASE_LENGTH,
        )
        .map_err(protection_error)?;
    ensure_volume_binding(&root, volume_id, key_a_id).map_err(protection_error)?;
    Ok(())
}

/// Returns whether the volume recovery code has been confirmed in `SECRET_UI`.
///
/// # Errors
/// Returns a message when no volume root is known or the state is poisoned.
#[command]
pub fn volume_recovery_status(state: State<'_, AppState>) -> Result<bool, String> {
    let root = state
        .volume_root
        .lock()
        .map_err(|_| "VOLUME_STATE_POISONED".to_owned())?
        .clone()
        .ok_or_else(|| "VOLUME_ROOT_UNAVAILABLE".to_owned())?;
    Ok(!recovery_pending_path(&root).exists())
}

/// Records that the operator saved the one-time volume recovery code.
///
/// # Errors
/// Returns a message if the state is poisoned.
#[command]
pub fn confirm_volume_recovery_saved(state: State<'_, AppState>) -> Result<(), String> {
    let read = *state
        .volume_recovery_code_read
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())?;
    if !read {
        return Err("RECOVERY_CODE_NOT_READ".to_owned());
    }
    let root = state
        .volume_root
        .lock()
        .map_err(|_| "VOLUME_STATE_POISONED".to_owned())?
        .clone()
        .or_else(|| {
            with_orchestrator(&state, |orchestrator| {
                Ok(orchestrator.root_dir().to_path_buf())
            })
            .ok()
        })
        .ok_or_else(|| "VOLUME_ROOT_UNAVAILABLE".to_owned())?;
    clear_recovery_pending(&root)?;
    *state
        .volume_recovery_confirmed
        .lock()
        .map_err(|_| "RECOVERY_CODE_STATE_POISONED".to_owned())? = true;
    Ok(())
}

/// Reads the ephemeral export secret once for `SECRET_UI`.
///
/// # Errors
/// Returns a message if no Auditor session or export secret exists.
#[command]
pub fn read_export_secret(state: State<'_, AppState>) -> Result<Response, String> {
    with_orchestrator(&state, |orchestrator| {
        orchestrator
            .read_export_secret_ui()
            .map(|mut bytes| Response::new(std::mem::take(&mut *bytes)))
            .map_err(|error| error_text(&error))
    })
}

/// Reads and decrypts the internal report package for the cockpit reader.
///
/// # Errors
/// Returns a message if the mission is not published, no actor is authenticated, or the
/// internal package cannot be verified.
#[command]
pub fn read_internal_report(state: State<'_, AppState>) -> Result<InternalReportDto, String> {
    with_orchestrator(&state, |orchestrator| {
        let opened = orchestrator
            .read_internal_report()
            .map_err(|error| error_text(&error))?;
        let mut json = None;
        let mut markdown = None;
        let mut entries = Vec::new();
        for entry in &opened.entries {
            entries.push(entry.relative_path.clone());
            match entry.category {
                aak_export::report_pkg::ReportEntryCategory::ReportJson => {
                    json = Some(entry.bytes.to_vec());
                }
                aak_export::report_pkg::ReportEntryCategory::ReportMd => {
                    markdown = Some(entry.bytes.to_vec());
                }
                aak_export::report_pkg::ReportEntryCategory::ReportPdf => {}
            }
        }
        let json = String::from_utf8(json.ok_or_else(|| "Rapport JSON absent.".to_owned())?)
            .map_err(|_| "Rapport JSON invalide.".to_owned())?;
        let markdown =
            String::from_utf8(markdown.ok_or_else(|| "Rapport Markdown absent.".to_owned())?)
                .map_err(|_| "Rapport Markdown invalide.".to_owned())?;
        Ok(InternalReportDto {
            json,
            markdown,
            report_digest: aak_ports::hex_encode(&opened.manifest.report_digest),
            entries,
        })
    })
}

/// Reads the one-time BitLocker Recovery key.
///
/// # Errors
/// Returns a message if no Auditor session or pending key exists, or the 60-second window expired.
#[command]
pub fn read_recovery_key(state: State<'_, AppState>) -> Result<Response, String> {
    with_orchestrator(&state, |orchestrator| {
        orchestrator
            .read_recovery_key_once()
            .map(|mut bytes| Response::new(std::mem::take(&mut *bytes)))
            .map_err(|error| error_text(&error))
    })
}

/// Returns the static Alfred explanation.
///
/// # Errors
/// Returns a message if the content is not approved.
#[command]
pub fn ask_alfred(
    state: State<'_, AppState>,
    request: AskAlfredRequest,
) -> Result<AlfredBlockDto, String> {
    let mode = parse_mode(&request.mode)?;
    with_orchestrator(&state, |orchestrator| {
        orchestrator
            .ask_alfred(&request.content_id, mode)
            .map(|block| AlfredBlockDto {
                content_id: block.content_id,
                mode: mode_label(block.mode).to_owned(),
                summary_fr: block.summary_fr,
                summary_en: block.summary_en,
                limits_reminder_fr: block.limits_reminder_fr,
                limits_reminder_en: block.limits_reminder_en,
            })
            .map_err(|error| error_text(&error))
    })
}

/// Injects a laboratory incident.
///
/// # Errors
/// Returns a message if the mission is not in `TEST` mode.
#[cfg(feature = "test-harness")]
#[command]
pub fn inject_lab_incident(
    state: State<'_, AppState>,
    incident: String,
) -> Result<UiProjectionDto, String> {
    let incident = parse_incident(&incident)?;
    with_orchestrator(&state, |orchestrator| {
        orchestrator
            .inject_lab_incident(incident)
            .map(UiProjectionDto::from)
            .map_err(|error| error_text(&error))
    })
}

/// Returns the `H01..H26` capability matrix.
///
/// # Errors
/// Returns a message if no mission exists.
#[command]
pub fn get_capability_manifest(
    state: State<'_, AppState>,
) -> Result<CapabilityManifestDto, String> {
    with_orchestrator(&state, |orchestrator| {
        Ok(orchestrator.capability_manifest().into())
    })
}

fn mode_label(mode: aak_ports::AccompanimentMode) -> &'static str {
    crate::ipc_dto::mode_label(mode)
}
