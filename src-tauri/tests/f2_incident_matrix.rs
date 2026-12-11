//! F2: the incident matrix is complete and laboratory incidents are TEST-only.

use aak_ports::{AssetId, AuditId, EnvironmentMode, OperationalKeyAId, TargetOs};
use aak_tauri::{MissionConfig, MissionOrchestrator};
use aak_test_doubles::LabIncidentKind;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("aak_f2_{}_{}_{}", std::process::id(), id, label));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn config(environment: EnvironmentMode) -> MissionConfig {
    MissionConfig {
        audit_id: AuditId([0x11; 16]),
        key_a_id: OperationalKeyAId([0xA1; 16]),
        asset_id: AssetId([0x42; 16]),
        key_a_dir: temp_dir("key_a"),
        key_a_root: None,
        key_b_dir: temp_dir("key_b"),
        envelope_id_expected: "ENV-2026-001".into(),
        environment,
        target_os: TargetOs::MacOs,
        target_build: "TEST macOS".to_owned(),
        network_mode: if environment == EnvironmentMode::Test {
            aak_core::NetworkMode::Simulated
        } else {
            aak_core::NetworkMode::Real
        },
        collector_mode: if environment == EnvironmentMode::Test {
            aak_tauri::orchestrator::CollectorMode::Simulated
        } else {
            aak_tauri::orchestrator::CollectorMode::Auto
        },
        free_bytes_available: 10 * 1024 * 1024,
        backup_b_real_test: false,
        closure_profile: aak_core::ClosureProfile::Demo,
    }
}

#[test]
fn incident_matrix_document_lists_every_required_case() {
    let matrix = include_str!("../../docs/aak/f2/AAK_F2_Incidents_v1.md");
    for code in [
        "F2-01", "F2-02", "F2-03", "F2-04", "F2-05", "F2-06", "F2-07", "F2-08", "F2-09", "F2-10",
        "F2-11", "F2-12", "F2-13",
    ] {
        assert!(matrix.contains(code), "missing incident row: {code}");
    }
    for marker in [
        "faux succès",
        "rejoué",
        "réconcili",
        "LAB_INCIDENTS_TEST_ONLY",
    ] {
        assert!(matrix.contains(marker), "missing rule: {marker}");
    }
}

#[test]
fn laboratory_incidents_are_refused_in_production() {
    let mission = config(EnvironmentMode::Production);
    let store = aak_adapters_sim::key_a_protection::KeyProtectionStore::new(mission.root_dir());
    store
        .initialize_with_params(
            b"Correct#Horse#Battery#9",
            mission.audit_id,
            mission.key_a_id,
            16,
            aak_adapters_sim::key_a_protection::KeyProtectionParams::TEST,
        )
        .expect("initialize key protection");
    let unlocked = store
        .unlock(
            b"Correct#Horse#Battery#9",
            mission.audit_id,
            mission.key_a_id,
        )
        .expect("unlock key protection");
    let volume_root = mission.root_dir().to_path_buf();
    let volume_id = aak_adapters_sim::key_a_protection::read_or_create_volume_id(&volume_root)
        .expect("volume id");
    let volume_store =
        aak_adapters_sim::key_a_protection::KeyProtectionStore::new_volume(&volume_root);
    volume_store
        .initialize_volume_with_params(
            b"Correct#Horse#Battery#9",
            volume_id,
            mission.key_a_id,
            16,
            aak_adapters_sim::key_a_protection::KeyProtectionParams::TEST,
        )
        .expect("initialize volume protection");
    let volume = volume_store
        .unlock_volume(b"Correct#Horse#Battery#9", volume_id, mission.key_a_id)
        .expect("unlock volume protection");
    let mut orchestrator = MissionOrchestrator::new_with_volume_protection(
        mission,
        aak_ports::CancelToken::new(),
        &unlocked,
        &volume,
    )
    .expect("orchestrator");
    assert_eq!(
        orchestrator.inject_lab_incident(LabIncidentKind::KeyRemoved),
        Err(aak_tauri::OrchestratorError::Workflow(
            "LAB_INCIDENTS_TEST_ONLY"
        ))
    );
}
