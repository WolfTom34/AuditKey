//! Tauri command layer. Every command is transport glue only: it converts DTOs, locks the
//! orchestrator, and returns a secret-free projection.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::ipc::{InvokeBody, Request, Response};
use tauri::State;

use tauri::command;
use zeroize::Zeroize;

#[cfg(feature = "test-harness")]
use crate::f1_replay::ReplayMode;
use crate::ipc_dto::{
    error_text, hex32, parse_hex16, parse_mode, parse_secret_purpose, AlfredBlockDto,
    ArchiveMissionRequest, AskAlfredRequest, CapabilityManifestDto, ExportDeliveryDto,
    MissionConfigDto, MissionListRequest, MissionSummaryDto, PurgeMissionDto, PurgeMissionRequest,
    ReaderAxesDto, SecretHandleDto, SecretSubmissionDto, UiEventDto, UiProjectionDto,
};
#[cfg(feature = "test-harness")]
use crate::ipc_dto::{parse_incident, F1ReplayDto, F1ReplayRequest};
use crate::mission_registry::MissionRegistry;
use crate::orchestrator::MissionOrchestrator;
use crate::orchestrator::SecretPurpose;
use aak_ports::OriginTaggedEvent;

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
    let mut mission = config.into_config()?;
    let root = mission.key_a_dir.clone();
    let registry = MissionRegistry::open(root.clone()).map_err(|error| error.code().to_owned())?;
    let mission_dir = registry
        .ensure_mission(mission.audit_id.0, mission.asset_id.0, registry_now(), None)
        .map_err(|error| error.code().to_owned())?;
    mission.key_a_root = Some(root);
    mission.key_a_dir = mission_dir;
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
    let orchestrator = MissionOrchestrator::new_with_cancel(mission, state.cancel.clone())
        .map_err(|error| error_text(&error))?;
    let projection = orchestrator.projection();
    *guard = Some(orchestrator);
    Ok(projection.into())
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
    let mut guard = state
        .orchestrator
        .lock()
        .map_err(|_| "orchestrator state is poisoned".to_owned())?;
    if guard.is_some() {
        return Err("MISSION_ALREADY_OPEN".to_owned());
    }
    state.cancel.reset();
    let orchestrator =
        MissionOrchestrator::open_existing_with_cancel(mission, state.cancel.clone())
            .map_err(|error| error_text(&error))?;
    let projection = orchestrator.projection();
    *guard = Some(orchestrator);
    Ok(projection.into())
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
    with_orchestrator(&state, |orchestrator| {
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
            let dto: SecretSubmissionDto =
                serde_json::from_value(value.clone()).map_err(|_| "SECRET_PAYLOAD_INVALID")?;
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
            parse_secret_body(&InvokeBody::Raw(Vec::new())),
            Err("SECRET_PAYLOAD_EMPTY".to_owned())
        );
        assert_eq!(
            parse_secret_body(&InvokeBody::Raw(vec![9, b'x'])),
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
        if !matches!(purpose.as_str(), "DIRECTOR_CODE" | "AUDITOR_CODE") {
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
        (
            "secret-input",
            "Saisie du code",
            format!("secret.html?mode=input&purpose={purpose}&request={request}"),
        )
    } else {
        let (label, title) = match kind.as_str() {
            "handover" => ("secret-handover", "Code auditeur — remise séparée"),
            "export" => ("secret-export", "Secret d’export — 60 s"),
            _ => return Err("UNKNOWN_SECRET_WINDOW".to_owned()),
        };
        let remaining = remaining_ms.unwrap_or(60_000).min(60_000);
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
