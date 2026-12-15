//! `aak-core` — Pure deterministic Data-Oriented Design (DOD) state machines and guards
//! for Alliance Audit Key (Stages 3 to 8).
//!
//! Zero I/O, zero `async`, zero dynamic dispatch. All state headers use explicit `#[repr(C)]`
//! alignment for verifiable cache-line residency.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod action;
pub mod backup;
pub mod budget;
pub mod calendar;
pub mod closure;
pub mod code_strength;
pub mod commit;
pub mod deletion;
pub mod leak_scan;
pub mod parc;
pub mod report;
pub mod retention;
pub mod rules_engine;
pub mod rules_registry;
pub mod rules_runtime;
pub mod stage3_activation;
pub mod stage4_and_5;
pub mod stage6_network;
pub mod stage7_hosts;
pub mod stage7_sessions;
pub mod stage8_report_and_closure;
pub mod support;
pub mod target_list;
pub mod transition;

use aak_ports::{
    AccompanimentMode, AuditId, CommitGateState, CredentialEpoch, EnvironmentMode,
    OperationalKeyAId, Revision, ScopeVersion,
};

pub use action::{
    ActionError, ActionExecutionMode, ActionRecord, ACTION_JUSTIFICATION_MAX_BYTES,
    MAX_ACTIONS_PER_MISSION, MAX_ACTION_FINDINGS,
};
pub use backup::{
    build_manifest, build_package, parse_package, BackupEntry, BackupError, BackupManifest,
    BACKUP_MANIFEST_SCHEMA_VERSION, BACKUP_POINT_B_DEFERRED, BACKUP_PROTECTION_NONE_DECLARED,
    BACKUP_RESTORE_READBACK,
};
pub use budget::{
    can_publish_to_destination, can_start_export, destination_requirement_bytes,
    export_workspace_bytes, require_bounded_len, BudgetError, BudgetReservation, CollectionGate,
    VolumeBudget, COLLECTION_BLOCK_PERCENT, COLLECTION_WARN_PERCENT, DESTINATION_OVERHEAD_BYTES,
    EXPORT_WORKSPACE_OVERHEAD_BYTES, RESERVE_R_BYTES,
};
pub use calendar::add_calendar_months_utc;
pub use closure::{
    ClosureError, ClosureGate, ClosureGateResult, ClosureProfile, ClosureRecord, GateStatus,
    CLOSURE_RECORD_SCHEMA_VERSION,
};
pub use commit::{gate_after_reconciliation, is_blocked, require_ready, CommitBlock};
pub use deletion::{
    DeletionError, DeletionLocation, DeletionOutcome, DeletionPlan, DeletionRecord,
};
pub use parc::{
    Parc, ParcDevice, ParcDeviceState, ParcDeviceType, ParcError, ParcObservation,
    ParcReconcileSummary, ParcSource, Room, MAX_DEVICES, MAX_ROOMS,
};
pub use report::{
    R19Summary, ReportAction, ReportBindings, ReportCandidate, ReportDecision, ReportFinding,
    ReportReserve,
};
pub use retention::{
    evaluate_retention, simulate_purge, DossierKind, DossierRetentionInput, PurgePlan, PurgeReason,
    RetentionAction, RetentionBasis, RETENTION_MONTHS,
};
pub use rules_engine::{
    apply_human_priority_review, evaluate_fact_with_rule, ActionBusinessState, ActionKind,
    AuditReservation, ConfidenceLevel, FactValidityState, FindingStatus, HumanReviewRecord,
    MissionScope, NormalizedFact, PhaseBlockOutput, PhaseBlockReason, ReservationReason,
    ResolutionProcedure, RuleDefinition, RuleDomain, RuleEvaluationOutput, RuleOutcome,
    RulePreconditions,
};
pub use rules_registry::{
    parse_manifest, parse_ruleset, verify_and_parse, ControlKind, ControlRule, ControlStatus,
    EngineDefaults, RuleSet, RulesetError, RulesetManifest,
};
pub use rules_runtime::RuleCatalog;
pub use stage3_activation::{
    compare_envelope_id, evaluate_stage3_entry, reconcile_stage3, select_prepared_mission,
    ActivationState, EnvelopeComparison, InitialActivationEvaluation, PreparedMissionDescriptor,
    Stage3BlockReason, Stage3EntryMode, Stage3ExistingState, Stage3Outcome,
    Stage3ReconcileNextStep, Stage3ResumeTarget,
};
pub use stage4_and_5::{
    AuditorDesignationKind, HandoverStatus, PerceivedRiskLevel, Stage4Error, Stage4Event,
    Stage4NavMode, Stage4Section, Stage4State, Stage5Error, Stage5State,
};
pub use stage6_network::{
    evaluate_auto_link, evaluate_conservative_network_rule, AssetLinkStatus, AutoLinkDecision,
    DiscoveryPlan, NetworkAssetSoA, NetworkControlPlan, NetworkLaunchGuards, NetworkMode,
    NetworkRuleVerdict, ScopeGuard, Stage6ArtifactsState, Stage6Error, MAX_NETWORK_ASSETS,
};
pub use stage7_hosts::{
    classify_ec_verification, evaluate_host_post_summary, ActionMode, BaselineStatus,
    EcAdmissibilityGuards, HostCoverageSoA, HostPostStatus, RemediationLifecycleStatus,
    Stage7Error, ALL_26_HOST_CONTROLS_MASK, MAX_INCLUDED_HOSTS,
};
pub use stage7_sessions::{HostSessionRecord, HostSessionRegistry, HostSessionState};
pub use stage8_report_and_closure::{
    compute_global_host_coverage, BackupBOutcome, BackupBState, DirectorValidationDecision,
    ExportState, GlobalHostCoverage, PrepareReportOutcome, ReconcileOutcome, ReconciliationProof,
    ReportState, SecretEndReason, SecretTick, SingleUseApproval, Stage8Context, Stage8Error,
    Stage8View, Step8State, EXPORT_SECRET_INACTIVITY_MS, EXPORT_SECRET_REMITTANCE_WINDOW_MS,
    EXPORT_SECRET_REVEAL_WINDOW_MS, EXPORT_SECRET_TOTAL_LIFETIME_MS,
};
pub use support::{
    evaluate_support, lifecycle_finding, LifecycleFinding, SupportEntry, SupportStatus,
    SUPPORT_TABLE,
};
pub use target_list::{
    classify_targets, parse_target_list, ExpectedOs, ObservedPeer, ServiceKind, TargetEntry,
    TargetList, TargetListError, TargetObservation, TargetObservationStatus, TargetSource,
    MAX_TARGETS, MAX_TARGET_FILE_BYTES, TARGET_LIST_VERSION,
};
pub use transition::{
    next_phase, require_transition, MissionPhase, MissionTransitionEvent, TransitionError,
};

/// Hot 64-byte (single CPU cache line) mission state header (`#[repr(C, align(64))]`).
///
/// Layout:
/// - `audit_id` (16 B) + `key_a_id` (16 B) = 32 B
/// - `revision` (8 B) + `pending_intent_id` (8 B) = 16 B (total 48 B)
/// - `scope_version` (4 B) + `credential_epoch` (4 B) = 8 B (total 56 B)
/// - 8 single-byte status tags (`route_stage`, `route_substep`, `env_mode`, `accompaniment_mode`,
///   `commit_gate_tag`, `inactivity_locked`, `director_failures`, `auditor_failures`) = 8 B (total 64 B).
#[repr(C, align(64))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MissionHeaderHot {
    /// Unique mission identifier (`audit_id`).
    pub audit_id: AuditId,
    /// Bound operational key `A` identifier (`operational_key_A_id`).
    pub key_a_id: OperationalKeyAId,
    /// Authoritative committed state revision on `Clé A`.
    pub revision: Revision,
    /// Pending intent identifier when `commit_gate_tag != 0` (`COMMIT_UNKNOWN`).
    pub pending_intent_id: u64,
    /// Current verified perimeter version (`scope_version`).
    pub scope_version: ScopeVersion,
    /// Current 72-hour auditor credential epoch (`credential_epoch`).
    pub credential_epoch: CredentialEpoch,
    /// Current global stage number (`3..=9`, including read-only closure).
    pub route_stage: u8,
    /// Current stage-internal substep index.
    pub route_substep: u8,
    /// Execution environment (`Production` vs `Test`).
    pub env_mode: EnvironmentMode,
    /// Confirmed Alfred accompaniment mode.
    pub accompaniment_mode: AccompanimentMode,
    /// Compact tag for [`CommitGateState`] (`0 = Ready`, `1 = BlockedUnknown`, `2 = HaltedKeyRemoved`).
    pub commit_gate_tag: u8,
    /// Session inactivity lock flag (`0 = Unlocked`, `1 = LockedInactivity10m`).
    pub inactivity_locked: u8,
    /// Persisted consecutive failure count for the Director code (`0..=3`).
    pub director_failures: u8,
    /// Persisted consecutive failure count for the Auditor code (`0..=3`).
    pub auditor_failures: u8,
}

impl MissionHeaderHot {
    /// Creates a new 64-byte hot mission header initialized at Stage 3.
    #[must_use]
    pub const fn new(
        audit_id: AuditId,
        key_a_id: OperationalKeyAId,
        env_mode: EnvironmentMode,
    ) -> Self {
        Self {
            audit_id,
            key_a_id,
            revision: Revision(0),
            pending_intent_id: 0,
            scope_version: ScopeVersion(0),
            credential_epoch: CredentialEpoch(0),
            route_stage: 3,
            route_substep: 0,
            env_mode,
            accompaniment_mode: AccompanimentMode::None,
            commit_gate_tag: 0,
            inactivity_locked: 0,
            director_failures: 0,
            auditor_failures: 0,
        }
    }

    /// Decodes the current [`CommitGateState`] from the hot header without heap allocation.
    #[must_use]
    pub const fn commit_gate(&self) -> CommitGateState {
        match self.commit_gate_tag {
            0 => CommitGateState::Ready,
            1 => CommitGateState::BlockedUnknown {
                intent_id: self.pending_intent_id,
            },
            _ => CommitGateState::HaltedKeyRemoved,
        }
    }

    /// Updates the [`CommitGateState`] inside the hot header.
    pub fn set_commit_gate(&mut self, gate: CommitGateState) {
        match gate {
            CommitGateState::Ready => {
                self.commit_gate_tag = 0;
                self.pending_intent_id = 0;
            }
            CommitGateState::BlockedUnknown { intent_id } => {
                self.commit_gate_tag = 1;
                self.pending_intent_id = intent_id;
            }
            CommitGateState::HaltedKeyRemoved => {
                self.commit_gate_tag = 2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::{
        ArtifactKind, ArtifactRef, AuthorityContext, CommitOutcome, CredentialPresence,
        EvidenceOrigin, HypothesisId, OriginTag, QualifiedTimestamp, ReconciliationReport,
        TimeConfidence, UnknownCommitReason,
    };
    use core::mem::{align_of, size_of};

    const SAMPLE_AUDIT_ID: AuditId = AuditId([0xAA; 16]);
    const SAMPLE_KEY_A_ID: OperationalKeyAId = OperationalKeyAId([0xBB; 16]);
    const SAMPLE_ARTIFACT: ArtifactRef = ArtifactRef {
        sha256: [0x11; 32],
        revision: 1,
        len_kb: 4,
        origin_tag: OriginTag::Real,
        kind: ArtifactKind::StateSnapshot,
    };

    fn sample_mission() -> PreparedMissionDescriptor<'static> {
        PreparedMissionDescriptor {
            audit_id: SAMPLE_AUDIT_ID,
            operational_key_a_id: SAMPLE_KEY_A_ID,
            envelope_id_expected: "docusign-env-1234-abcd",
            verified_revision: Revision(1),
            integrity_verified: true,
            mandatory_fields_present: true,
        }
    }

    fn sample_initial_eval() -> InitialActivationEvaluation<'static> {
        InitialActivationEvaluation {
            environment: EnvironmentMode::Production,
            boot_origin: Some(EvidenceOrigin::Real),
            right_origin: Some(EvidenceOrigin::Real),
            supplied_envelope_id: Some("  DOCUSIGN-ENV-1234-ABCD  "),
            time_observation: Some(QualifiedTimestamp {
                utc_seconds: 1_700_000_000,
                uncertainty_ms: 100,
                confidence: TimeConfidence::LocalAnchored,
                origin: EvidenceOrigin::Real,
            }),
            prewrite_guards_ok: true,
            postwrite_entry_still_allowed: true,
            storage_outcome: CommitOutcome::Confirmed {
                new_revision: Revision(2),
                value: SAMPLE_ARTIFACT,
            },
        }
    }

    #[test]
    fn stage3_mission_header_hot_is_one_64_byte_cache_line_and_roundtrips_commit_gate() {
        assert_eq!(size_of::<MissionHeaderHot>(), 64);
        assert_eq!(align_of::<MissionHeaderHot>(), 64);

        let mut hdr = MissionHeaderHot::new(
            SAMPLE_AUDIT_ID,
            SAMPLE_KEY_A_ID,
            EnvironmentMode::Production,
        );
        assert_eq!(hdr.commit_gate(), CommitGateState::Ready);

        hdr.set_commit_gate(CommitGateState::BlockedUnknown { intent_id: 42 });
        assert_eq!(hdr.commit_gate_tag, 1);
        assert_eq!(hdr.pending_intent_id, 42);
        assert_eq!(
            hdr.commit_gate(),
            CommitGateState::BlockedUnknown { intent_id: 42 }
        );

        hdr.set_commit_gate(CommitGateState::HaltedKeyRemoved);
        assert_eq!(hdr.commit_gate_tag, 2);
        assert_eq!(hdr.commit_gate(), CommitGateState::HaltedKeyRemoved);

        hdr.set_commit_gate(CommitGateState::Ready);
        assert_eq!(hdr.commit_gate_tag, 0);
        assert_eq!(hdr.pending_intent_id, 0);
        assert_eq!(hdr.commit_gate(), CommitGateState::Ready);
    }

    #[test]
    fn stage3_envelope_id_normalization_obeys_q015_rules() {
        let exp = "Env-9876-XYZ";
        assert_eq!(
            compare_envelope_id("env-9876-xyz", exp),
            EnvelopeComparison::Match
        );
        assert_eq!(
            compare_envelope_id("   ENV-9876-XYZ  ", exp),
            EnvelopeComparison::Match
        );
        // Internal space, tab, or dash change must not be repaired (E3-T09)
        assert_eq!(
            compare_envelope_id("\tenv-9876-xyz", exp),
            EnvelopeComparison::Mismatch
        );
        assert_eq!(
            compare_envelope_id("env-9876 -xyz", exp),
            EnvelopeComparison::Mismatch
        );
        assert_eq!(
            compare_envelope_id("   ", exp),
            EnvelopeComparison::InputRequired
        );
        assert_eq!(
            compare_envelope_id("env-9876-xyz", "   "),
            EnvelopeComparison::ConfigurationError
        );
    }

    #[test]
    fn stage3_mission_selection_enforces_single_verified_mission_bound_to_key_a() {
        let m = sample_mission();
        assert_eq!(
            select_prepared_mission(&[], SAMPLE_KEY_A_ID),
            Err(Stage3BlockReason::NoPreparedMission)
        );
        assert_eq!(
            select_prepared_mission(&[m, m], SAMPLE_KEY_A_ID),
            Err(Stage3BlockReason::MultipleCurrentMissions)
        );
        assert_eq!(
            select_prepared_mission(&[m], OperationalKeyAId([0xFF; 16])),
            Err(Stage3BlockReason::MissionKeyMismatch)
        );
        let mut unverified = m;
        unverified.integrity_verified = false;
        assert_eq!(
            select_prepared_mission(&[unverified], SAMPLE_KEY_A_ID),
            Err(Stage3BlockReason::MissionNotVerified)
        );
        let mut incomplete = m;
        incomplete.mandatory_fields_present = false;
        assert_eq!(
            select_prepared_mission(&[incomplete], SAMPLE_KEY_A_ID),
            Err(Stage3BlockReason::MissionIncomplete)
        );
        let mut bad_ref = m;
        bad_ref.envelope_id_expected = "   ";
        assert_eq!(
            select_prepared_mission(&[bad_ref], SAMPLE_KEY_A_ID),
            Err(Stage3BlockReason::ContractReferenceInvalid)
        );
        assert_eq!(select_prepared_mission(&[m], SAMPLE_KEY_A_ID), Ok(m));
    }

    #[test]
    fn stage3_initial_activation_and_resume_branches_enforce_q017_and_q018() {
        let m = sample_mission();
        let eval = sample_initial_eval();
        let existing_never = Stage3ExistingState {
            audit_id: SAMPLE_AUDIT_ID,
            state_integrity_verified: true,
            activation_state: ActivationState::NeverActivated,
            director_credential: CredentialPresence::AbsentVerified,
            saved_resume_target: Stage3ResumeTarget::Presentation,
        };

        // Nominal first activation -> Ready(InitialSetup, Presentation, BootstrapOnboardingOnly)
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_never, &eval, None),
            Stage3Outcome::Ready {
                audit_id: SAMPLE_AUDIT_ID,
                activation_ref: SAMPLE_ARTIFACT,
                entry_mode: Stage3EntryMode::InitialSetup,
                target: Stage3ResumeTarget::Presentation,
                authority: AuthorityContext::BootstrapOnboardingOnly,
            }
        );

        // Simulated control in Production must be refused (E3-T23)
        let mut sim_in_prod = eval;
        sim_in_prod.right_origin = Some(EvidenceOrigin::Simulated {
            hypothesis_id: HypothesisId("HYP-TEST"),
        });
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_never, &sim_in_prod, None),
            Stage3Outcome::Blocked(Stage3BlockReason::EntryRightNotEstablished)
        );

        // Uncertain storage outcome -> RecoveryRequired (E3-T16)
        let mut uncertain_write = eval;
        uncertain_write.storage_outcome = CommitOutcome::Unknown {
            intent_id: 7,
            reason: UnknownCommitReason::KeyRemovedMidWrite,
        };
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_never, &uncertain_write, None),
            Stage3Outcome::RecoveryRequired
        );

        // Existing activation with Director code PRESENT refuses Envelope ID fallback (E3-T19)
        let existing_post_code = Stage3ExistingState {
            audit_id: SAMPLE_AUDIT_ID,
            state_integrity_verified: true,
            activation_state: ActivationState::Activated {
                recorded_audit_id: SAMPLE_AUDIT_ID,
                recorded_key_a_id: SAMPLE_KEY_A_ID,
                activation_ref: SAMPLE_ARTIFACT,
            },
            director_credential: CredentialPresence::PresentVerified,
            saved_resume_target: Stage3ResumeTarget::NetworkPhase,
        };
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_post_code, &eval, None),
            Stage3Outcome::Blocked(Stage3BlockReason::ExistingAuthenticationNotEstablished)
        );

        // Authenticated Auditor resumes at saved target (E3-05)
        let auditor = AuthorityContext::Auditor {
            epoch: CredentialEpoch(1),
            scope_bound: ScopeVersion(1),
        };
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_post_code, &eval, Some(auditor)),
            Stage3Outcome::Ready {
                audit_id: SAMPLE_AUDIT_ID,
                activation_ref: SAMPLE_ARTIFACT,
                entry_mode: Stage3EntryMode::AuditorResume,
                target: Stage3ResumeTarget::NetworkPhase,
                authority: auditor,
            }
        );

        // Reconciliation routing (E3-06)
        assert_eq!(
            reconcile_stage3(ReconciliationReport::ResolvedCommitted {
                verified_revision: Revision(2),
                artifact_ref: SAMPLE_ARTIFACT,
            }),
            Stage3ReconcileNextStep::RestartWithVerifiedExistingState(SAMPLE_ARTIFACT)
        );
    }

    #[test]
    fn stage4_navigation_mode_draft_and_anchored_review_preserve_invariants() {
        let mut s4 = Stage4State::new();
        for _ in 0..5 {
            assert!(s4.apply_event(Stage4Event::Next).is_ok());
        }
        assert_eq!(s4.current_section, Stage4Section::S06Accompaniment);

        // Cannot advance from S06 without confirming a mode
        assert_eq!(
            s4.apply_event(Stage4Event::Next),
            Err(Stage4Error::AccompanimentModeRequired)
        );

        // Draft mode alone does not set confirmed_mode; jumping away clears draft
        assert!(s4
            .apply_event(Stage4Event::SelectModeDraft(AccompanimentMode::Details))
            .is_ok());
        assert_eq!(s4.confirmed_mode, AccompanimentMode::None);
        assert!(s4
            .apply_event(Stage4Event::JumpToSection(Stage4Section::S07Synthesis))
            .is_ok());
        assert_eq!(s4.selected_mode_draft, AccompanimentMode::None);
        assert_eq!(
            s4.apply_event(Stage4Event::RequestStage5Handoff),
            Err(Stage4Error::AccompanimentModeRequired)
        );

        // Confirming mode from S06 transitions to S07
        assert!(s4
            .apply_event(Stage4Event::ReviewFromSynthesis(
                Stage4Section::S06Accompaniment
            ))
            .is_ok());
        assert!(s4
            .apply_event(Stage4Event::SelectModeDraft(AccompanimentMode::Comprendre))
            .is_ok());
        assert!(s4.apply_event(Stage4Event::ConfirmMode).is_ok());
        assert_eq!(s4.current_section, Stage4Section::S07Synthesis);
        assert_eq!(s4.confirmed_mode, AccompanimentMode::Comprendre);

        // Reviewing S02 from S07 returns directly to S07 on Next without repeating S03..S06
        assert!(s4
            .apply_event(Stage4Event::ReviewFromSynthesis(Stage4Section::S02Roles))
            .is_ok());
        assert_eq!(s4.current_section, Stage4Section::S02Roles);
        assert!(s4.apply_event(Stage4Event::Next).is_ok());
        assert_eq!(s4.current_section, Stage4Section::S07Synthesis);

        // Handoff to Stage 5 succeeds once on S07 with confirmed_mode
        assert!(s4.apply_event(Stage4Event::RequestStage5Handoff).is_ok());
        assert!(s4.handoff_completed);
    }

    #[test]
    fn stage5_declarations_enforce_order_roles_inactivity_lock_and_invalidations() {
        let mut s5 = Stage5State::new_initial();
        let bootstrap = AuthorityContext::BootstrapOnboardingOnly;
        let director = AuthorityContext::Director {
            auth_revision: Revision(4),
        };

        // Precondition chain: cannot skip D01
        assert_eq!(
            s5.record_d02_designation(bootstrap, AuditorDesignationKind::SelfDirectorIsAuditor),
            Err(Stage5Error::PreconditionMissing("D01_COMPANY"))
        );

        // Nominal D01 -> D02 -> D03 -> D04 under Bootstrap
        assert!(s5
            .record_d01_company(bootstrap, PerceivedRiskLevel::NeSaitPas)
            .is_ok());
        assert!(s5
            .record_d02_designation(bootstrap, AuditorDesignationKind::SelfDirectorIsAuditor)
            .is_ok());
        assert!(s5.record_d03_scope(bootstrap, false, false, false).is_ok());
        assert!(s5.record_d04_create_director_code(bootstrap).is_ok());

        // Second D04 creation must fail (IT11/IT13)
        assert_eq!(
            s5.record_d04_create_director_code(bootstrap),
            Err(Stage5Error::DirectorCodeAlreadyExists)
        );

        // Bootstrap can no longer mutate once Director code exists
        assert_eq!(
            s5.record_d01_company(bootstrap, PerceivedRiskLevel::Eleve),
            Err(Stage5Error::UnauthorizedActor)
        );

        // D05 -> D06 -> Handover under Director
        assert!(s5.record_d05_confirm_information(director, true).is_ok());
        let epoch = s5.record_d06_issue_auditor_code(director, true);
        assert_eq!(epoch, Ok(CredentialEpoch(1)));
        assert!(s5
            .record_d06_handover(director, HandoverStatus::SelfAccessPrepared)
            .is_ok());

        // Even in SELF mode, Director role cannot confirm D07 Auditor entry (IT05)
        assert_eq!(
            s5.record_d07_auditor_entry(director),
            Err(Stage5Error::UnauthorizedActor)
        );

        let auditor_v1 = AuthorityContext::Auditor {
            epoch: CredentialEpoch(1),
            scope_bound: ScopeVersion(1),
        };
        assert!(s5.record_d07_auditor_entry(auditor_v1).is_ok());

        // 10-minute inactivity lock: Auditor code cannot unlock, only Director code (IT27)
        s5.inactivity_locked = true;
        assert_eq!(
            s5.unlock_inactivity(auditor_v1),
            Err(Stage5Error::UnauthorizedActor)
        );
        assert!(s5.unlock_inactivity(director).is_ok());

        // Modifying scope (D03) invalidates D05 and D07, blocking exit until re-confirmed (IT15/IT31)
        assert!(s5.record_d03_scope(director, false, false, false).is_ok());
        assert_eq!(s5.scope_version, ScopeVersion(2));
        assert_eq!(
            s5.request_network_preparation(auditor_v1),
            Err(Stage5Error::PreconditionMissing("STAGE5_INCOMPLETE"))
        );

        // Re-confirm D05, renew D06 (epoch 2), handover, and D07 for scope v2
        assert!(s5.record_d05_confirm_information(director, true).is_ok());
        assert_eq!(
            s5.record_d06_issue_auditor_code(director, true),
            Ok(CredentialEpoch(2))
        );
        assert!(s5
            .record_d06_handover(director, HandoverStatus::SelfAccessPrepared)
            .is_ok());
        // Old epoch 1 must be rejected
        assert_eq!(
            s5.record_d07_auditor_entry(auditor_v1),
            Err(Stage5Error::VersionOrEpochMismatch)
        );
        let auditor_v2 = AuthorityContext::Auditor {
            epoch: CredentialEpoch(2),
            scope_bound: ScopeVersion(2),
        };
        assert!(s5.record_d07_auditor_entry(auditor_v2).is_ok());
        assert!(s5.request_network_preparation(auditor_v2).is_ok());
        assert!(s5.declarations_completed);
    }

    #[test]
    fn stage3_already_confirmed_race_and_bootstrap_resume_guardrails() {
        let m = sample_mission();
        let mut eval = sample_initial_eval();
        eval.storage_outcome = CommitOutcome::AlreadyConfirmed {
            revision: Revision(2),
            value: SAMPLE_ARTIFACT,
        };

        // E3-T14: AlreadyConfirmed on first activation when director_credential == PresentVerified
        // must route through resume_existing_mission and require authentication rather than InitialSetup.
        let existing_present = Stage3ExistingState {
            audit_id: SAMPLE_AUDIT_ID,
            state_integrity_verified: true,
            activation_state: ActivationState::NeverActivated,
            director_credential: CredentialPresence::PresentVerified,
            saved_resume_target: Stage3ResumeTarget::Declarations,
        };
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_present, &eval, None),
            Stage3Outcome::Blocked(Stage3BlockReason::ExistingAuthenticationNotEstablished)
        );
        let director = AuthorityContext::Director {
            auth_revision: Revision(2),
        };
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_present, &eval, Some(director)),
            Stage3Outcome::Ready {
                audit_id: SAMPLE_AUDIT_ID,
                activation_ref: SAMPLE_ARTIFACT,
                entry_mode: Stage3EntryMode::DirectorResume,
                target: Stage3ResumeTarget::Declarations,
                authority: director,
            }
        );

        // E3-T18: BootstrapResume allowed for Declarations when AbsentVerified, but rejected for NetworkPhase
        let mut existing_absent = Stage3ExistingState {
            audit_id: SAMPLE_AUDIT_ID,
            state_integrity_verified: true,
            activation_state: ActivationState::Activated {
                recorded_audit_id: SAMPLE_AUDIT_ID,
                recorded_key_a_id: SAMPLE_KEY_A_ID,
                activation_ref: SAMPLE_ARTIFACT,
            },
            director_credential: CredentialPresence::AbsentVerified,
            saved_resume_target: Stage3ResumeTarget::Declarations,
        };
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_absent, &eval, None),
            Stage3Outcome::Ready {
                audit_id: SAMPLE_AUDIT_ID,
                activation_ref: SAMPLE_ARTIFACT,
                entry_mode: Stage3EntryMode::BootstrapResume,
                target: Stage3ResumeTarget::Declarations,
                authority: AuthorityContext::BootstrapOnboardingOnly,
            }
        );
        existing_absent.saved_resume_target = Stage3ResumeTarget::NetworkPhase;
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_absent, &eval, None),
            Stage3Outcome::Blocked(Stage3BlockReason::BootstrapStateInconsistent)
        );
    }

    #[test]
    fn stage3_postwrite_guard_and_reconciliation_variants() {
        let m = sample_mission();
        let existing_never = Stage3ExistingState {
            audit_id: SAMPLE_AUDIT_ID,
            state_integrity_verified: true,
            activation_state: ActivationState::NeverActivated,
            director_credential: CredentialPresence::AbsentVerified,
            saved_resume_target: Stage3ResumeTarget::Presentation,
        };
        let mut eval = sample_initial_eval();
        eval.postwrite_entry_still_allowed = false;
        assert_eq!(
            evaluate_stage3_entry(&m, &existing_never, &eval, None),
            Stage3Outcome::Blocked(Stage3BlockReason::ActivatedButEntryNoLongerAllowed)
        );

        assert_eq!(
            reconcile_stage3(ReconciliationReport::ResolvedNoEffect {
                verified_revision: Revision(1),
            }),
            Stage3ReconcileNextStep::RestartInitialEntryWithFreshControls
        );
        assert_eq!(
            reconcile_stage3(ReconciliationReport::InconsistentBlocked),
            Stage3ReconcileNextStep::BlockedInconsistent
        );
    }

    #[test]
    fn stage4_checkpoint_unknown_pedagogical_and_invalid_mode_draft_guards() {
        let mut s4 = Stage4State::new();
        let snapshot_before = s4;
        assert!(s4
            .apply_event(Stage4Event::PedagogicalInteractionOnly)
            .is_ok());
        assert_eq!(s4, snapshot_before);

        assert_eq!(
            s4.apply_event(Stage4Event::SelectModeDraft(AccompanimentMode::None)),
            Err(Stage4Error::InvalidAccompanimentMode)
        );
        assert_eq!(
            s4.apply_event(Stage4Event::ReviewFromSynthesis(Stage4Section::S02Roles)),
            Err(Stage4Error::NotOnSynthesisSection)
        );

        s4.checkpoint_unknown = true;
        for ev in [
            Stage4Event::Next,
            Stage4Event::JumpToSection(Stage4Section::S03Flow),
            Stage4Event::ReviewFromSynthesis(Stage4Section::S02Roles),
            Stage4Event::SelectModeDraft(AccompanimentMode::PasAPas),
            Stage4Event::ConfirmMode,
            Stage4Event::PedagogicalInteractionOnly,
            Stage4Event::RequestStage5Handoff,
        ] {
            assert_eq!(s4.apply_event(ev), Err(Stage4Error::ReconciliationRequired));
        }
    }

    #[test]
    fn stage5_byod_policy_negative_d05_and_unresolved_72h_policy_guards() {
        let mut s5 = Stage5State::new_initial();
        let bootstrap = AuthorityContext::BootstrapOnboardingOnly;
        let director = AuthorityContext::Director {
            auth_revision: Revision(5),
        };
        assert!(s5
            .record_d01_company(bootstrap, PerceivedRiskLevel::Modere)
            .is_ok());
        assert!(s5
            .record_d02_designation(bootstrap, AuditorDesignationKind::OtherPerson)
            .is_ok());

        // IT08: BYOD inclusion rejected when byod_policy_resolved == false, accepted when true
        assert_eq!(
            s5.record_d03_scope(bootstrap, false, true, false),
            Err(Stage5Error::ContradictoryOrUnauthorizedScope)
        );
        assert!(s5.record_d03_scope(bootstrap, false, true, true).is_ok());
        assert!(s5.byod_explicitly_authorized);
        assert!(s5.record_d04_create_director_code(bootstrap).is_ok());

        // IT14: D05 negative confirmation returns InformationNotConfirmed and blocks D06
        assert_eq!(
            s5.record_d05_confirm_information(director, false),
            Err(Stage5Error::InformationNotConfirmed)
        );
        assert_eq!(
            s5.record_d06_issue_auditor_code(director, true),
            Err(Stage5Error::PreconditionMissing(
                "D05_INFORMATION_CURRENT_SCOPE"
            ))
        );

        // IT18: D06 with policy_72h_resolved == false returns PolicyUnresolved
        assert!(s5.record_d05_confirm_information(director, true).is_ok());
        assert_eq!(
            s5.record_d06_issue_auditor_code(director, false),
            Err(Stage5Error::PolicyUnresolved)
        );
    }

    #[test]
    fn stage5_d02_designation_change_cascade_and_pending_write_unknown_lockout() {
        let mut s5 = Stage5State::new_initial();
        let bootstrap = AuthorityContext::BootstrapOnboardingOnly;
        let director = AuthorityContext::Director {
            auth_revision: Revision(6),
        };
        assert!(s5
            .record_d01_company(bootstrap, PerceivedRiskLevel::Faible)
            .is_ok());
        assert!(s5
            .record_d02_designation(bootstrap, AuditorDesignationKind::OtherPerson)
            .is_ok());
        assert!(s5.record_d03_scope(bootstrap, false, false, false).is_ok());
        assert!(s5.record_d04_create_director_code(bootstrap).is_ok());
        assert!(s5.record_d05_confirm_information(director, true).is_ok());
        assert_eq!(
            s5.record_d06_issue_auditor_code(director, true),
            Ok(CredentialEpoch(1))
        );
        assert!(s5
            .record_d06_handover(director, HandoverStatus::DeclaredDelivered)
            .is_ok());
        let auditor = AuthorityContext::Auditor {
            epoch: CredentialEpoch(1),
            scope_bound: ScopeVersion(1),
        };
        assert!(s5.record_d07_auditor_entry(auditor).is_ok());
        assert!(s5.request_network_preparation(auditor).is_ok());

        // IT06: Changing D02 designation revokes auditor credential, clears handover, D07, and completion
        assert!(s5
            .record_d02_designation(director, AuditorDesignationKind::SelfDirectorIsAuditor)
            .is_ok());
        assert_eq!(s5.auditor_credential, CredentialPresence::ExpiredOrRevoked);
        assert_eq!(s5.handover, HandoverStatus::NotHandled);
        assert_eq!(s5.auditor_entry_bound, None);
        assert!(!s5.declarations_completed);

        // IT30: pending_write_unknown == true blocks all mutations including unlock_inactivity
        s5.pending_write_unknown = true;
        s5.inactivity_locked = true;
        assert_eq!(
            s5.unlock_inactivity(director),
            Err(Stage5Error::ReconciliationRequired)
        );
        assert_eq!(
            s5.record_d01_company(director, PerceivedRiskLevel::Eleve),
            Err(Stage5Error::ReconciliationRequired)
        );
        assert_eq!(
            s5.record_d05_confirm_information(director, true),
            Err(Stage5Error::ReconciliationRequired)
        );
    }
}
