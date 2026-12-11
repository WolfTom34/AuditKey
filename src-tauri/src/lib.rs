//! `aak-tauri` — mission orchestrator, typed IPC surface, and Tauri 2 desktop shell.
//!
//! The orchestrator is transport-agnostic; the Tauri command layer in [`commands`] is a thin
//! serde boundary. No raw code, PIN, or export secret is serialized in a projection; the only
//! secret-bearing commands are the isolated `SECRET_UI` one-shot reads.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod commands;
#[cfg(feature = "test-harness")]
pub mod f1_replay;
pub mod h26;
pub mod ipc_dto;
pub mod license;
pub mod mission_registry;
pub mod orchestrator;
pub mod order;
pub mod order_keys;
pub mod order_v2;
pub mod snapshot;

use tauri::{Emitter, Manager};

pub use orchestrator::{
    CapabilityEntry, CapabilityManifest, MissionConfig, MissionOrchestrator, MissionPhase,
    OrchestratorError, SecretPurpose, SupervisorSignal, UiEvent, UiProjection,
};

/// Runs the Tauri desktop shell.
///
/// # Errors
/// Returns a [`tauri::Error`] if the webview or application loop cannot start.
pub fn run() -> Result<(), tauri::Error> {
    tauri::Builder::default()
        .manage(commands::AppState::default())
        .setup(|app| {
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_millis(500));
                let state = handle.state::<commands::AppState>();
                let cancel = state.cancel.clone();
                let mut guard = match state.orchestrator.try_lock() {
                    Ok(guard) => guard,
                    Err(std::sync::TryLockError::WouldBlock) => continue,
                    Err(std::sync::TryLockError::Poisoned(_)) => break,
                };
                let Some(orchestrator) = guard.as_mut() else {
                    continue;
                };
                let signal = orchestrator.supervisor_tick_now();
                if signal != orchestrator::SupervisorSignal::None {
                    if matches!(
                        signal,
                        orchestrator::SupervisorSignal::KeyARemoved
                            | orchestrator::SupervisorSignal::AuditorExpired
                            | orchestrator::SupervisorSignal::InactivityLocked
                    ) {
                        cancel.cancel();
                    }
                    let projection = ipc_dto::UiProjectionDto::from(orchestrator.projection());
                    let _ = handle.emit("projection-changed", projection);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::create_mission,
            commands::open_mission,
            commands::list_missions,
            commands::set_next_audit_due,
            commands::archive_mission,
            commands::purge_mission,
            commands::get_projection,
            commands::dispatch_ui_event,
            commands::submit_secret_ui,
            commands::submit_key_passphrase,
            commands::submit_pre_mission_secret,
            commands::open_secret_window,
            commands::read_handover_code,
            commands::read_export_secret,
            commands::read_recovery_key,
            commands::read_volume_recovery_code,
            commands::confirm_volume_recovery_saved,
            commands::volume_recovery_status,
            commands::restore_volume_recovery,
            commands::rotate_volume_passphrase,
            commands::read_internal_report,
            commands::open_report_reader,
            commands::ask_alfred,
            commands::runtime_profile,
            #[cfg(feature = "test-harness")]
            commands::inject_lab_incident,
            commands::get_capability_manifest,
            commands::verify_export_axes,
            commands::deliver_export_package,
            #[cfg(feature = "test-harness")]
            commands::run_f1_replay,
        ])
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    #[test]
    fn compiled_qualification_codes_are_valid_and_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for code in aak_ports::ec_qualification::QUALIFIED_CODES {
            assert!(seen.insert(*code), "duplicate compiled EC code {code}");
            assert!(
                aak_ports::EcRemediationId::try_from(*code).is_ok(),
                "unknown compiled EC code {code}"
            );
        }
        assert_eq!(
            aak_ports::ec_qualification::qualified_actions().len(),
            aak_ports::ec_qualification::QUALIFIED_CODES.len()
        );
    }
}
