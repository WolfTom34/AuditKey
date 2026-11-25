//! Tauri command layer. Every command is transport glue only: it converts DTOs, locks the
//! orchestrator, and returns a secret-free projection.

use std::sync::Mutex;

use tauri::ipc::{InvokeBody, Request, Response};
use tauri::State;

use tauri::command;
use zeroize::Zeroize;

#[cfg(debug_assertions)]
use crate::f1_replay::ReplayMode;
use crate::ipc_dto::{
    error_text, parse_incident, parse_mode, parse_secret_purpose, AlfredBlockDto, AskAlfredRequest,
    CapabilityManifestDto, ExportDeliveryDto, MissionConfigDto, ReaderAxesDto, SecretHandleDto,
    SecretSubmissionDto, UiEventDto, UiProjectionDto,
};
#[cfg(debug_assertions)]
use crate::ipc_dto::{F1ReplayDto, F1ReplayRequest};
use crate::orchestrator::MissionOrchestrator;
use crate::orchestrator::SecretPurpose;
use aak_ports::OriginTaggedEvent;

/// Shared Tauri application state.
#[derive(Default)]
pub struct AppState {
    /// Current mission orchestrator, if a mission was created.
    pub orchestrator: Mutex<Option<MissionOrchestrator>>,
    /// Supervisor cancellation token shared with the running orchestrator.
    pub cancel: aak_ports::CancelToken,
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
    let mission = config.into_config()?;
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
    let mission = config.into_config()?;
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
#[cfg(debug_assertions)]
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

/// Stages a raw secret in the opaque slab and returns an opaque handle.
///
/// # Errors
/// Returns a message if no mission exists or the secret is invalid.
#[command]
pub fn submit_secret_ui(
    state: State<'_, AppState>,
    request: Request<'_>,
) -> Result<SecretHandleDto, String> {
    let (purpose, mut secret) = match request.body() {
        InvokeBody::Raw(raw) => {
            let (&tag, rest) = raw.split_first().ok_or("SECRET_PAYLOAD_EMPTY")?;
            let purpose =
                SecretPurpose::try_from(tag).map_err(|()| "UNKNOWN_SECRET_PURPOSE".to_owned())?;
            (purpose, rest.to_vec())
        }
        InvokeBody::Json(value) => {
            let dto: SecretSubmissionDto =
                serde_json::from_value(value.clone()).map_err(|_| "SECRET_PAYLOAD_INVALID")?;
            (parse_secret_purpose(&dto.purpose)?, dto.bytes)
        }
    };
    let result = with_orchestrator(&state, |orchestrator| {
        orchestrator
            .submit_secret_ui(purpose, &secret)
            .map(SecretHandleDto::from)
            .map_err(|error| error_text(&error))
    });
    secret.zeroize();
    result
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
            .map(|bytes| Response::new(bytes.to_vec()))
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
            .map(|bytes| Response::new(bytes.to_vec()))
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
