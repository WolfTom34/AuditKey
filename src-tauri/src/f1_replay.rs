//! F1 replay harness: deterministic `parcours 3 → 8` driven by the same typed `UiEvent`s as the UI.
//!
//! The harness never edits a file to unblock the flow, never bypasses a guard, and refuses to run
//! outside `TEST`. It produces a secret-free, machine-readable trace that the lab report can cite.
//!
//! Scope: this is the replay scaffold. A real F1 gate also requires the identified builds
//! (macOS 27.2.1 / Windows 11 26H2) and the real adapters, which the `Real` mode selects.

use crate::orchestrator::{
    CollectorMode, MissionOrchestrator, MissionPhase, OrchestratorError, UiEvent,
};
use crate::SecretPurpose;
use aak_core::{
    AuditorDesignationKind, HandoverStatus, NetworkMode, PerceivedRiskLevel, Stage4Event,
    Stage4Section,
};
use aak_ports::{AccompanimentMode, EnvironmentMode};

/// Director code used by the replay. It never leaves the harness.
const REPLAY_DIRECTOR_CODE: &[u8] = b"Dir#2026-Strong";

/// Stable schema identifier of the replay trace.
pub const F1_REPLAY_SCHEMA: &str = "AAK-F1-REPLAY-V1";

/// Replay mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReplayMode {
    /// Laboratory doubles for network and remediations.
    Simulated,
    /// Real bounded adapters; requires an imported target list.
    Real,
}

impl ReplayMode {
    /// Stable label used in the trace.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Simulated => "SIMULATED",
            Self::Real => "REAL",
        }
    }
}

/// One traced step.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReplayStep {
    /// Stable step label (e.g. `ACTIVATE`, `D04`, `STAGE6_RUN`).
    pub label: &'static str,
    /// Phase observed after the step.
    pub phase: MissionPhase,
    /// Actor observed after the step.
    pub actor: &'static str,
}

/// Secret-free replay trace.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReplayTrace {
    /// Replay mode.
    pub mode: ReplayMode,
    /// Ordered steps.
    pub steps: Vec<ReplayStep>,
    /// Final phase.
    pub final_phase: MissionPhase,
    /// Final actor label.
    pub final_actor: &'static str,
}

impl ReplayTrace {
    /// Renders the trace as a single-line JSON object.
    #[must_use]
    pub fn to_json(&self) -> String {
        let steps = self
            .steps
            .iter()
            .map(|step| {
                format!(
                    "{{\"step\":\"{}\",\"phase\":\"{}\",\"actor\":\"{}\"}}",
                    step.label, step.phase, step.actor
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"schema\":\"{}\",\"environment\":\"TEST\",\"qualification\":\"NONE\",\"mode\":\"{}\",\"steps\":[{}],\"final_phase\":\"{}\",\"final_actor\":\"{}\"}}\n",
            F1_REPLAY_SCHEMA,
            self.mode.label(),
            steps,
            self.final_phase,
            self.final_actor
        )
    }
}

/// Replay result with its verified proof on `Clé A`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReplayReceipt {
    /// Secret-free trace.
    pub trace: ReplayTrace,
    /// Proof file name inside `Clé A`.
    pub proof_file: String,
    /// SHA-256 of the exact proof bytes.
    pub proof_sha256: [u8; 32],
}

/// Refuses any non-`TEST` environment before touching the mission.
///
/// # Errors
/// Returns [`OrchestratorError::Workflow`] with `F1_REPLAY_TEST_ONLY`.
pub fn ensure_replay_allowed(environment: EnvironmentMode) -> Result<(), OrchestratorError> {
    if environment != EnvironmentMode::Test {
        return Err(OrchestratorError::Workflow("F1_REPLAY_TEST_ONLY"));
    }
    Ok(())
}

fn step(
    trace: &mut ReplayTrace,
    orchestrator: &MissionOrchestrator,
    label: &'static str,
    expected: MissionPhase,
) -> Result<(), OrchestratorError> {
    let projection = orchestrator.projection();
    if projection.phase != expected {
        return Err(OrchestratorError::Workflow("F1_REPLAY_UNEXPECTED_PHASE"));
    }
    trace.steps.push(ReplayStep {
        label,
        phase: projection.phase,
        actor: projection.actor,
    });
    Ok(())
}

/// Replays the nominal `parcours 3 → 8` through the orchestrator.
///
/// `targets_path` is required in [`ReplayMode::Real`] and must point to a declared TOML target
/// list (OD-25); it is ignored in simulated mode.
///
/// # Errors
/// Returns [`OrchestratorError`] when a guard rejects a step, when the environment is not `TEST`,
/// or when `Real` mode is requested without a target list.
pub fn run_parcours_3_8(
    orchestrator: &mut MissionOrchestrator,
    mode: ReplayMode,
    targets_path: Option<&str>,
) -> Result<ReplayTrace, OrchestratorError> {
    ensure_replay_allowed(orchestrator.environment())?;

    let mut trace = ReplayTrace {
        mode,
        steps: Vec::new(),
        final_phase: MissionPhase::Activation,
        final_actor: "NONE",
    };

    orchestrator.dispatch(UiEvent::Activate {
        envelope_id: "ENV-2026-001".into(),
    })?;
    step(
        &mut trace,
        orchestrator,
        "ACTIVATE",
        MissionPhase::Presentation,
    )?;

    for event in [
        Stage4Event::JumpToSection(Stage4Section::S06Accompaniment),
        Stage4Event::SelectModeDraft(AccompanimentMode::Comprendre),
        Stage4Event::ConfirmMode,
        Stage4Event::RequestStage5Handoff,
    ] {
        orchestrator.dispatch(UiEvent::Stage4(event))?;
    }
    step(
        &mut trace,
        orchestrator,
        "STAGE4_HANDOFF",
        MissionPhase::Declarations,
    )?;

    orchestrator.dispatch(UiEvent::Stage5D01 {
        risk: PerceivedRiskLevel::Modere,
    })?;
    orchestrator.dispatch(UiEvent::Stage5D02 {
        kind: AuditorDesignationKind::OtherPerson,
    })?;
    orchestrator.dispatch(UiEvent::Stage5D03 {
        has_contradiction: false,
        include_byod: false,
        authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
    })?;
    let director =
        orchestrator.submit_secret_ui(SecretPurpose::DirectorCode, REPLAY_DIRECTOR_CODE)?;
    orchestrator.dispatch(UiEvent::Stage5D04 {
        director_secret: director,
    })?;
    orchestrator.dispatch(UiEvent::Stage5D05 { confirmed: true })?;
    orchestrator.dispatch(UiEvent::Stage5D06IssueAuditor)?;
    orchestrator.dispatch(UiEvent::Stage5D06Handover {
        handover: HandoverStatus::DeclaredDelivered,
    })?;
    let mut auditor_code = orchestrator.read_handover_code_once()?;
    let auditor = orchestrator.submit_secret_ui(SecretPurpose::AuditorCode, &auditor_code)?;
    auditor_code.fill(0);
    orchestrator.dispatch(UiEvent::Stage5D07AuditorEntry {
        auditor_secret: auditor,
    })?;
    step(
        &mut trace,
        orchestrator,
        "D01_D07",
        MissionPhase::Declarations,
    )?;

    orchestrator.dispatch(UiEvent::Stage5RequestNetworkPreparation)?;
    step(
        &mut trace,
        orchestrator,
        "STAGE5_HANDOFF",
        MissionPhase::Network,
    )?;

    if mode == ReplayMode::Real {
        let path = targets_path.ok_or(OrchestratorError::Workflow("F1_REPLAY_TARGETS_REQUIRED"))?;
        let content = std::fs::read(path)
            .map_err(|_| OrchestratorError::Workflow("F1_REPLAY_TARGETS_REQUIRED"))?;
        orchestrator.dispatch(UiEvent::Stage6ImportTargets { content })?;
    }

    orchestrator.dispatch(UiEvent::Stage6ApproveNetworkPlan)?;
    orchestrator.dispatch(UiEvent::Stage6RunNetwork)?;
    // A real pass can pause at the ten-minute deadline; the replay then closes partially so the
    // flow stays deterministic and never hangs a campaign.
    if mode == ReplayMode::Real && orchestrator.projection().phase == MissionPhase::Network {
        orchestrator.dispatch(UiEvent::Stage6CloseNetworkPartial)?;
    }
    step(
        &mut trace,
        orchestrator,
        "STAGE6_NETWORK",
        MissionPhase::Hosts,
    )?;

    orchestrator.dispatch(UiEvent::Stage7RunBaseline)?;
    step(
        &mut trace,
        orchestrator,
        "STAGE7_BASELINE",
        MissionPhase::Report,
    )?;

    orchestrator.dispatch(UiEvent::Stage8PrepareReport)?;
    orchestrator.dispatch(UiEvent::Stage8SubmitCandidate)?;
    let candidate = orchestrator.projection().candidate_digest;
    let director =
        orchestrator.submit_secret_ui(SecretPurpose::DirectorCode, REPLAY_DIRECTOR_CODE)?;
    orchestrator.dispatch(UiEvent::Stage8ValidateDirector {
        presented_candidate_digest: candidate,
        director_secret: director,
    })?;
    orchestrator.dispatch(UiEvent::Stage8Finalize)?;
    step(
        &mut trace,
        orchestrator,
        "STAGE8_FINALIZE",
        MissionPhase::Closed,
    )?;

    let projection = orchestrator.projection();
    trace.final_phase = projection.phase;
    trace.final_actor = projection.actor;
    if format!("{projection:?}").contains(&*String::from_utf8_lossy(REPLAY_DIRECTOR_CODE)) {
        return Err(OrchestratorError::Workflow("F1_REPLAY_SECRET_LEAK"));
    }
    Ok(trace)
}

/// Runs the replay on a fresh mission and persists its verified trace on `Clé A`.
///
/// The Tauri command layer calls this function; [`run_parcours_3_8`] stays available to tests and
/// to future laboratory campaigns that need a trace without a persisted proof.
///
/// # Errors
/// Returns [`OrchestratorError`] when the environment is not `TEST`, the mission is not freshly
/// created (`ACTIVATION`), `Real` mode is requested without a real network backend or a target
/// list, or a replay guard rejects a step.
pub fn run_replay_with_proof(
    orchestrator: &mut MissionOrchestrator,
    mode: ReplayMode,
    targets_path: Option<&str>,
) -> Result<ReplayReceipt, OrchestratorError> {
    ensure_replay_allowed(orchestrator.environment())?;
    if orchestrator.projection().phase != MissionPhase::Activation {
        return Err(OrchestratorError::Workflow("F1_REPLAY_REQUIRES_ACTIVATION"));
    }
    if !orchestrator.is_fresh_mission() {
        return Err(OrchestratorError::Workflow(
            "F1_REPLAY_REQUIRES_FRESH_MISSION",
        ));
    }
    if mode == ReplayMode::Simulated {
        if orchestrator.network_mode() != NetworkMode::Simulated {
            return Err(OrchestratorError::Workflow(
                "F1_REPLAY_SIMULATED_MODE_REQUIRES_SIMULATED_NETWORK",
            ));
        }
        if orchestrator.collector_mode() != CollectorMode::Simulated {
            return Err(OrchestratorError::Workflow(
                "F1_REPLAY_SIMULATED_MODE_REQUIRES_SIMULATED_COLLECTORS",
            ));
        }
    }
    if mode == ReplayMode::Real {
        if orchestrator.network_mode() != NetworkMode::Real {
            return Err(OrchestratorError::Workflow(
                "F1_REPLAY_REAL_MODE_REQUIRES_REAL_NETWORK",
            ));
        }
        if targets_path.map(str::trim).is_none_or(str::is_empty) {
            return Err(OrchestratorError::Workflow("F1_REPLAY_TARGETS_REQUIRED"));
        }
    }
    let trace = run_parcours_3_8(orchestrator, mode, targets_path)?;
    let (proof_file, proof_sha256) = orchestrator.persist_f1_replay_trace(&trace.to_json())?;
    Ok(ReplayReceipt {
        trace,
        proof_file,
        proof_sha256,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::orchestrator::{CollectorMode, MissionConfig};
    use aak_core::ClosureProfile;
    use aak_ports::{sha256_digest, AssetId, AuditId, OperationalKeyAId};
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("aak_f1_{}_{}_{}", std::process::id(), id, label));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn config() -> MissionConfig {
        MissionConfig {
            audit_id: AuditId([0x11; 16]),
            key_a_id: OperationalKeyAId([0xA1; 16]),
            asset_id: AssetId([0x42; 16]),
            key_a_dir: temp_dir("key_a"),
            key_a_root: None,
            key_b_dir: temp_dir("key_b"),
            envelope_id_expected: "ENV-2026-001".into(),
            environment: EnvironmentMode::Test,
            target_os: aak_ports::TargetOs::MacOs,
            target_build: "TEST macOS".to_owned(),
            network_mode: aak_core::NetworkMode::Simulated,
            collector_mode: CollectorMode::Simulated,
            free_bytes_available: 10 * 1024 * 1024,
            backup_b_real_test: false,
            closure_profile: ClosureProfile::Demo,
        }
    }

    #[test]
    fn simulated_replay_reaches_closure_and_stays_secret_free() {
        let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
        let trace =
            run_parcours_3_8(&mut orchestrator, ReplayMode::Simulated, None).expect("replay");
        assert_eq!(trace.final_phase, MissionPhase::Closed);
        let labels: Vec<&str> = trace.steps.iter().map(|step| step.label).collect();
        assert_eq!(
            labels,
            vec![
                "ACTIVATE",
                "STAGE4_HANDOFF",
                "D01_D07",
                "STAGE5_HANDOFF",
                "STAGE6_NETWORK",
                "STAGE7_BASELINE",
                "STAGE8_FINALIZE",
            ]
        );
        let json = trace.to_json();
        assert!(json.contains("\"schema\":\"AAK-F1-REPLAY-V1\""));
        assert!(json.contains("\"final_phase\":\"CLOSED\""));
        assert!(!json.contains("Dir#2026-Strong"));
    }

    #[test]
    fn replay_refuses_production_and_real_mode_without_targets() {
        assert!(matches!(
            ensure_replay_allowed(EnvironmentMode::Production),
            Err(OrchestratorError::Workflow("F1_REPLAY_TEST_ONLY"))
        ));
        assert!(ensure_replay_allowed(EnvironmentMode::Test).is_ok());

        let mut real = config();
        real.network_mode = aak_core::NetworkMode::Real;
        let mut orchestrator = MissionOrchestrator::new(real).expect("orchestrator");
        assert!(matches!(
            run_parcours_3_8(&mut orchestrator, ReplayMode::Real, None),
            Err(OrchestratorError::Workflow("F1_REPLAY_TARGETS_REQUIRED"))
        ));
    }

    fn f1_proof_files(dir: &std::path::Path) -> Vec<String> {
        fs::read_dir(dir)
            .expect("read key A")
            .filter_map(|entry| {
                let name = entry.ok()?.file_name().to_string_lossy().into_owned();
                name.starts_with("f1_replay_").then_some(name)
            })
            .collect()
    }

    #[test]
    fn replay_with_proof_writes_a_verified_secret_free_trace_on_key_a() {
        let config = config();
        let key_a = config.key_a_dir.clone();
        let mut orchestrator = MissionOrchestrator::new(config).expect("orchestrator");
        let receipt =
            run_replay_with_proof(&mut orchestrator, ReplayMode::Simulated, None).expect("replay");
        assert_eq!(receipt.trace.final_phase, MissionPhase::Closed);
        assert_eq!(
            receipt.proof_file,
            format!("f1_replay_{}.json", "11".repeat(16))
        );

        let proof = fs::read_to_string(key_a.join(&receipt.proof_file)).expect("proof");
        assert!(proof.contains(&format!("\"schema\":\"{F1_REPLAY_SCHEMA}\"")));
        assert!(proof.contains("\"environment\":\"TEST\""));
        assert!(proof.contains("\"qualification\":\"NONE\""));
        assert_eq!(proof, receipt.trace.to_json());
        assert_eq!(sha256_digest(proof.as_bytes()), receipt.proof_sha256);
        assert!(!proof.contains("Dir#2026-Strong"));
        assert_eq!(f1_proof_files(&key_a), vec![receipt.proof_file]);
    }

    #[test]
    fn replay_with_proof_refuses_production_without_writing_any_proof() {
        let mut production = config();
        production.environment = EnvironmentMode::Production;
        production.network_mode = aak_core::NetworkMode::Real;
        production.collector_mode = CollectorMode::Auto;
        let key_a = production.key_a_dir.clone();
        let store =
            aak_adapters_sim::key_a_protection::KeyProtectionStore::new(production.root_dir());
        store
            .initialize_with_params(
                b"Correct#Horse#Battery#9",
                production.audit_id,
                production.key_a_id,
                16,
                aak_adapters_sim::key_a_protection::KeyProtectionParams::TEST,
            )
            .expect("initialize key protection");
        let unlocked = store
            .unlock(
                b"Correct#Horse#Battery#9",
                production.audit_id,
                production.key_a_id,
            )
            .expect("unlock key protection");
        let volume_root = production.root_dir().to_path_buf();
        let volume_id = aak_adapters_sim::key_a_protection::read_or_create_volume_id(&volume_root)
            .expect("volume id");
        let volume_store =
            aak_adapters_sim::key_a_protection::KeyProtectionStore::new_volume(&volume_root);
        volume_store
            .initialize_volume_with_params(
                b"Correct#Horse#Battery#9",
                volume_id,
                production.key_a_id,
                16,
                aak_adapters_sim::key_a_protection::KeyProtectionParams::TEST,
            )
            .expect("initialize volume protection");
        let volume = volume_store
            .unlock_volume(b"Correct#Horse#Battery#9", volume_id, production.key_a_id)
            .expect("unlock volume protection");
        let mut orchestrator = MissionOrchestrator::new_with_volume_protection(
            production,
            aak_ports::CancelToken::new(),
            &unlocked,
            &volume,
        )
        .expect("production");

        assert!(matches!(
            run_replay_with_proof(&mut orchestrator, ReplayMode::Simulated, None),
            Err(OrchestratorError::Workflow("F1_REPLAY_TEST_ONLY"))
        ));
        assert!(f1_proof_files(&key_a).is_empty());
    }

    #[test]
    fn replay_with_proof_requires_a_fresh_activation_phase() {
        let config = config();
        let key_a = config.key_a_dir.clone();
        let mut orchestrator = MissionOrchestrator::new(config).expect("orchestrator");
        let first =
            run_replay_with_proof(&mut orchestrator, ReplayMode::Simulated, None).expect("replay");
        let proof_before = fs::read(key_a.join(&first.proof_file)).expect("proof");

        assert!(matches!(
            run_replay_with_proof(&mut orchestrator, ReplayMode::Simulated, None),
            Err(OrchestratorError::Workflow("F1_REPLAY_REQUIRES_ACTIVATION"))
        ));
        assert_eq!(
            fs::read(key_a.join(&first.proof_file)).expect("proof"),
            proof_before
        );
    }

    #[test]
    fn replay_with_proof_refuses_simulated_mode_on_real_backends() {
        let mut real_network = config();
        real_network.network_mode = aak_core::NetworkMode::Real;
        real_network.collector_mode = CollectorMode::Real;
        let mut orchestrator = MissionOrchestrator::new(real_network).expect("orchestrator");
        assert!(matches!(
            run_replay_with_proof(&mut orchestrator, ReplayMode::Simulated, None),
            Err(OrchestratorError::Workflow(
                "F1_REPLAY_SIMULATED_MODE_REQUIRES_SIMULATED_NETWORK"
            ))
        ));

        let mut real_collectors = config();
        real_collectors.collector_mode = CollectorMode::Real;
        let mut orchestrator = MissionOrchestrator::new(real_collectors).expect("orchestrator");
        assert!(matches!(
            run_replay_with_proof(&mut orchestrator, ReplayMode::Simulated, None),
            Err(OrchestratorError::Workflow(
                "F1_REPLAY_SIMULATED_MODE_REQUIRES_SIMULATED_COLLECTORS"
            ))
        ));
    }

    #[test]
    fn replay_with_proof_refuses_real_mode_on_a_simulated_network() {
        let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
        assert!(matches!(
            run_replay_with_proof(
                &mut orchestrator,
                ReplayMode::Real,
                Some("/tmp/targets.toml")
            ),
            Err(OrchestratorError::Workflow(
                "F1_REPLAY_REAL_MODE_REQUIRES_REAL_NETWORK"
            ))
        ));
    }
}
