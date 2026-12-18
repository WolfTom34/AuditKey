//! Extracted unit tests.

use super::*;
use aak_ports::{
    ArtifactKind, ArtifactRef, AssetId, CredentialEpoch, OriginTag, Revision, ScopeVersion,
};

const CANDIDATE: [u8; 32] = [0x11; 32];
const VALIDATED_AT: u64 = 1_000_000;
const RETENTION_365D: u64 = 365 * 86_400;

fn artifact(tag: u8) -> ArtifactRef {
    ArtifactRef {
        sha256: [tag; 32],
        revision: 1,
        len_kb: 1,
        origin_tag: OriginTag::Real,
        kind: ArtifactKind::DeliverablePackage,
    }
}

fn auditor() -> AuthorityContext {
    AuthorityContext::Auditor {
        epoch: CredentialEpoch(1),
        scope_bound: ScopeVersion(1),
    }
}

fn director() -> AuthorityContext {
    AuthorityContext::Director {
        auth_revision: Revision(1),
    }
}

/// Builds a `HostCoverageSoA` at exactly `7/10` covered pairs (`70%`).
fn soa_at_threshold() -> HostCoverageSoA {
    let mut soa = HostCoverageSoA::new();
    let idx = soa
        .register_included_host(AssetId([1; 16]))
        .expect("host slot available") as usize;
    soa.applicable_mask[idx] = 0x03FF;
    soa.covered_mask[idx] = 0x007F;
    soa
}

fn validated_context() -> Stage8Context {
    let soa = soa_at_threshold();
    let mut ctx = Stage8Context::default();
    let outcome = ctx
        .prepare_report(auditor(), &soa, true, true, true, true, CANDIDATE)
        .expect("draft prepared");
    assert!(matches!(outcome, PrepareReportOutcome::DraftReady(_)));
    ctx.submit_candidate_to_director(auditor(), &soa)
        .expect("candidate submitted");
    ctx.decide_final_report_validation(
        director(),
        &soa,
        DirectorValidationDecision::Validate {
            presented_candidate_digest: CANDIDATE,
            validated_at_utc_s: VALIDATED_AT,
            retention_window_s: RETENTION_365D,
        },
    )
    .expect("director validated");
    ctx
}

fn confirm(ctx: &mut Stage8Context, plan: [u8; 32], expected: [u8; 32]) {
    ctx.prepare_and_confirm_deliverable_plan(auditor(), plan, plan, expected, 1)
        .expect("plan confirmed");
}

fn publish(
    ctx: &mut Stage8Context,
    plan: [u8; 32],
    observed: Option<[u8; 32]>,
    uses_secret: bool,
) -> Result<ExportState, Stage8Error> {
    let result =
        ctx.execute_and_verify_publication(auditor(), plan, plan, observed, uses_secret)?;
    if uses_secret {
        ctx.begin_export_secret_lifecycle(1_000)?;
    }
    Ok(result)
}

fn backup(
    ctx: &mut Stage8Context,
    includes_secret: bool,
    key_b_present: bool,
    outcome: BackupBOutcome,
) -> Result<BackupBState, Stage8Error> {
    ctx.execute_backup_b(
        auditor(),
        includes_secret,
        key_b_present,
        outcome,
        EnvironmentMode::Test,
    )
}

fn close(ctx: &mut Stage8Context) -> Result<(), Stage8Error> {
    ctx.close_step8(director())
}

#[test]
fn stage8_threshold_is_seventy_percent_and_zero_denominator_is_never_full_coverage() {
    let empty = compute_global_host_coverage(&HostCoverageSoA::new());
    assert_eq!(empty.denominator, 0);
    assert_eq!(empty.numerator, 0);
    assert!(
        !empty.threshold_met,
        "0/0 must never be assimilated to 100%"
    );
    assert!(empty.scope_integrity_valid);

    let at_threshold = compute_global_host_coverage(&soa_at_threshold());
    assert_eq!((at_threshold.numerator, at_threshold.denominator), (7, 10));
    assert!(at_threshold.threshold_met);

    let mut below = soa_at_threshold();
    below.covered_mask[0] = 0x003F;
    let below = compute_global_host_coverage(&below);
    assert_eq!((below.numerator, below.denominator), (6, 10));
    assert!(!below.threshold_met);

    let mut uncovered = HostCoverageSoA::new();
    uncovered
        .register_included_host(AssetId([2; 16]))
        .expect("host slot available");
    let uncovered = compute_global_host_coverage(&uncovered);
    assert_eq!((uncovered.numerator, uncovered.denominator), (0, 25));
    assert!(!uncovered.threshold_met);

    let mut proven = soa_at_threshold();
    proven.unfavorable_mask[0] = 0x0001;
    assert_eq!(
        compute_global_host_coverage(&proven).proven_unfavorable_count,
        1
    );
}

#[test]
fn stage8_incoherent_scope_counters_fail_closed() {
    let mut soa = soa_at_threshold();
    soa.included_count = 65;
    let coverage = compute_global_host_coverage(&soa);
    assert!(!coverage.scope_integrity_valid);
    assert!(!coverage.threshold_met);
}

#[test]
fn stage8_unfavorable_proven_findings_count_as_covered_without_network_compensation() {
    let soa = soa_at_threshold();
    assert_eq!(
        compute_global_host_coverage(&soa).numerator,
        soa.covered_mask[0].count_ones()
    );
    let mut host_only = HostCoverageSoA::new();
    host_only
        .register_included_host(AssetId([3; 16]))
        .expect("host slot available");
    assert!(!compute_global_host_coverage(&host_only).threshold_met);
}

#[test]
fn stage8_director_validation_binds_digest_freezes_coverage_and_starts_retention() {
    let soa = soa_at_threshold();
    let mut ctx = Stage8Context::default();
    assert!(matches!(
        ctx.prepare_report(auditor(), &soa, true, true, true, true, CANDIDATE),
        Ok(PrepareReportOutcome::DraftReady(_))
    ));
    assert!(matches!(
        ctx.prepare_report(auditor(), &soa, false, true, true, true, CANDIDATE),
        Err(Stage8Error::InvalidWorkflowState(_))
    ));
    ctx.submit_candidate_to_director(auditor(), &soa)
        .expect("submitted");
    assert_eq!(
        ctx.decide_final_report_validation(
            auditor(),
            &soa,
            DirectorValidationDecision::Validate {
                presented_candidate_digest: CANDIDATE,
                validated_at_utc_s: VALIDATED_AT,
                retention_window_s: RETENTION_365D,
            },
        ),
        Err(Stage8Error::UnauthorizedActor)
    );
    assert_eq!(
        ctx.decide_final_report_validation(
            director(),
            &soa,
            DirectorValidationDecision::Validate {
                presented_candidate_digest: [0x22; 32],
                validated_at_utc_s: VALIDATED_AT,
                retention_window_s: RETENTION_365D,
            },
        ),
        Err(Stage8Error::CandidateDigestMismatch)
    );
    ctx.decide_final_report_validation(
        director(),
        &soa,
        DirectorValidationDecision::Validate {
            presented_candidate_digest: CANDIDATE,
            validated_at_utc_s: VALIDATED_AT,
            retention_window_s: RETENTION_365D,
        },
    )
    .expect("validated");
    let view = ctx.view();
    assert_eq!(view.report_state, ReportState::Validated);
    assert_eq!(view.validated_report_digest, Some(CANDIDATE));
    assert_eq!(
        view.retention_expires_utc_s,
        Some(VALIDATED_AT + RETENTION_365D)
    );
    assert!(view.validated_coverage.is_some());
    assert_eq!(
        ctx.request_report_revision(auditor(), [0x33; 32]),
        Err(Stage8Error::ValidatedReportImmutableRequiresSupplement)
    );
    assert!(matches!(
        ctx.prepare_report(auditor(), &soa, true, true, true, true, [0x33; 32]),
        Err(Stage8Error::ValidatedReportImmutableRequiresSupplement)
    ));
}

#[test]
fn stage8_coverage_must_still_match_the_candidate_frozen_at_submission() {
    let soa = soa_at_threshold();
    let mut ctx = Stage8Context::default();
    ctx.prepare_report(auditor(), &soa, true, true, true, true, CANDIDATE)
        .expect("draft prepared");
    ctx.submit_candidate_to_director(auditor(), &soa)
        .expect("submitted");
    let mut changed = soa;
    changed.applicable_mask[0] = 0x03FF;
    changed.covered_mask[0] = 0x00FF;
    assert_eq!(
        ctx.decide_final_report_validation(
            director(),
            &changed,
            DirectorValidationDecision::Validate {
                presented_candidate_digest: CANDIDATE,
                validated_at_utc_s: VALIDATED_AT,
                retention_window_s: RETENTION_365D,
            },
        ),
        Err(Stage8Error::CandidateCoverageChanged)
    );
}

#[test]
fn stage8_retention_window_is_supplied_by_policy_and_never_defaulted() {
    let soa = soa_at_threshold();
    let mut ctx = Stage8Context::default();
    ctx.prepare_report(auditor(), &soa, true, true, true, true, CANDIDATE)
        .expect("draft prepared");
    ctx.submit_candidate_to_director(auditor(), &soa)
        .expect("submitted");
    assert_eq!(
        ctx.decide_final_report_validation(
            director(),
            &soa,
            DirectorValidationDecision::Validate {
                presented_candidate_digest: CANDIDATE,
                validated_at_utc_s: VALIDATED_AT,
                retention_window_s: 0,
            },
        ),
        Err(Stage8Error::InvalidWorkflowState(
            "RETENTION_WINDOW_UNRESOLVED"
        ))
    );
}

#[test]
fn stage8_single_use_approval_is_traced_consumed_before_write_and_partial_copy_fails() {
    let mut ctx = validated_context();
    let plan = [0x44; 32];
    let expected = [0x55; 32];
    assert_eq!(
        publish(&mut ctx, plan, Some(expected), false),
        Err(Stage8Error::InvalidOrConsumedExportApproval)
    );
    confirm(&mut ctx, plan, expected);
    let view = ctx.view();
    assert_eq!(view.export_state, ExportState::Approved);
    assert_eq!(view.approval.map(|a| a.actor_id), Some(1));
    assert_eq!(view.approval.map(|a| a.preview_content_digest), Some(plan));
    assert_eq!(view.approval.map(|a| a.consumed), Some(false));

    // A different plan digest must not consume the approval.
    assert_eq!(
        ctx.execute_and_verify_publication(
            auditor(),
            [0x66; 32],
            [0x66; 32],
            Some(expected),
            false
        ),
        Err(Stage8Error::InvalidOrConsumedExportApproval)
    );
    assert_eq!(ctx.view().approval.map(|a| a.consumed), Some(false));

    // A realized content different from the exact preview is refused before writing.
    assert_eq!(
        ctx.execute_and_verify_publication(auditor(), plan, [0x67; 32], Some(expected), false),
        Err(Stage8Error::PreviewDigestMismatch)
    );
    assert_eq!(ctx.view().approval.map(|a| a.consumed), Some(false));

    assert_eq!(
        publish(&mut ctx, plan, Some([0x77; 32]), false),
        Ok(ExportState::FailedPartialOrUnknown)
    );
    assert_eq!(ctx.view().approval.map(|a| a.consumed), Some(true));
    assert!(!ctx.view().mandatory_deliverables_verified);
    assert_eq!(
        publish(&mut ctx, plan, Some(expected), false),
        Err(Stage8Error::InvalidOrConsumedExportApproval),
        "failure must never allow replaying the consumed approval"
    );

    confirm(&mut ctx, plan, expected);
    assert_eq!(
        publish(&mut ctx, plan, Some(expected), false),
        Ok(ExportState::PublishedVerified)
    );
    assert!(ctx.view().mandatory_deliverables_verified);
    assert_eq!(ctx.view().step8_state, Step8State::BackupPending);
}

#[test]
fn stage8_ephemeral_secret_60s_is_bounded_not_extendable_and_never_in_backup_b() {
    let mut ctx = validated_context();
    let plan = [0x44; 32];
    let expected = [0x55; 32];
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some(expected), true).expect("published with secret");
    assert_eq!(ctx.view().step8_state, Step8State::SecretRemittancePending);
    let deadline = ctx.reveal_export_secret_60s(1_000).expect("revealed");
    assert_eq!(deadline, 1_000 + EXPORT_SECRET_REVEAL_WINDOW_MS);
    // A second reveal inside the window returns the same deadline, never extends it.
    assert_eq!(
        ctx.reveal_export_secret_60s(30_000).expect("still inside"),
        deadline
    );
    assert_eq!(
        backup(&mut ctx, false, true, BackupBOutcome::Verified(artifact(7))),
        Err(Stage8Error::ActiveSecretSessionOrOperationBlocksAction)
    );
    // The 60-second display is masked, but the 600-second remittance session stays active.
    assert_eq!(ctx.tick_secret(deadline), SecretTick::Masked);
    assert!(ctx.view().secret_session_active);
    assert!(!ctx.view().secret_buffer_destroyed);
    let second_deadline = ctx
        .reveal_export_secret_60s(deadline + 1)
        .expect("re-revealed while session active");
    assert_eq!(
        second_deadline,
        deadline + 1 + EXPORT_SECRET_REVEAL_WINDOW_MS
    );
    // The remittance window ends at publication + 600 s.
    assert_eq!(
        ctx.tick_secret(1_000 + EXPORT_SECRET_REMITTANCE_WINDOW_MS),
        SecretTick::Ended(SecretEndReason::RemittanceWindowElapsed)
    );
    assert!(ctx.view().secret_buffer_destroyed);
    assert_eq!(
        ctx.reveal_export_secret_60s(1_000 + EXPORT_SECRET_REMITTANCE_WINDOW_MS + 1),
        Err(Stage8Error::SecretAlreadyDestroyedNotRecoverableFromB)
    );

    assert_eq!(
        backup(&mut ctx, false, true, BackupBOutcome::Verified(artifact(7))),
        Ok(BackupBState::Verified)
    );
    assert_eq!(ctx.view().step8_state, Step8State::ClosurePending);
    close(&mut ctx).expect("closure allowed");
    assert_eq!(ctx.view().step8_state, Step8State::Closed);
    assert!(matches!(
        ctx.prepare_report(
            auditor(),
            &soa_at_threshold(),
            true,
            true,
            true,
            true,
            CANDIDATE
        ),
        Err(Stage8Error::MissionAlreadyClosedReadOnly)
    ));
}

#[test]
fn stage8_simulated_backup_is_labeled_and_only_demo_closure_accepts_it() {
    let mut ctx = validated_context();
    let plan = [0x44; 32];
    let expected = [0x55; 32];
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some(expected), false).expect("published");

    assert_eq!(
        backup(
            &mut ctx,
            false,
            true,
            BackupBOutcome::Simulated(artifact(8))
        ),
        Ok(BackupBState::Simulated)
    );
    assert_eq!(ctx.view().backup_b_state, BackupBState::Simulated);
    assert_eq!(
        close(&mut ctx),
        Err(Stage8Error::InvalidWorkflowState(
            "CLOSURE_PREREQUISITES_INCOMPLETE"
        )),
        "a simulated backup must never satisfy the verified closure gate"
    );
    ctx.close_step8_allow_simulated_backup(director(), EnvironmentMode::Test)
        .expect("limited V1 demo closure with explicit reserve");
    assert_eq!(ctx.view().backup_b_state, BackupBState::Simulated);
    assert_eq!(ctx.view().step8_state, Step8State::Closed);
}

#[test]
fn stage8_backup_b_refuses_export_secret_and_distinguishes_failure_from_unknown() {
    let mut ctx = validated_context();
    assert_eq!(
        close(&mut ctx),
        Err(Stage8Error::InvalidWorkflowState(
            "CLOSURE_PREREQUISITES_INCOMPLETE"
        ))
    );
    assert_eq!(
        backup(&mut ctx, true, true, BackupBOutcome::Verified(artifact(8))),
        Err(Stage8Error::ExportSecretForbiddenInBackupB)
    );
    assert_eq!(
        backup(&mut ctx, false, true, BackupBOutcome::Verified(artifact(8))),
        Err(Stage8Error::InvalidWorkflowState(
            "REPORT_AND_DELIVERABLES_REQUIRED_BEFORE_BACKUP_B"
        ))
    );

    let plan = [0x44; 32];
    let expected = [0x55; 32];
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some(expected), false).expect("published");

    let mut invalid = artifact(8);
    invalid.len_kb = 0;
    assert_eq!(
        backup(&mut ctx, false, true, BackupBOutcome::Verified(invalid)),
        Err(Stage8Error::InvalidWorkflowState(
            "BACKUP_B_INVALID_ARTIFACT"
        ))
    );
    assert_eq!(
        backup(
            &mut ctx,
            false,
            false,
            BackupBOutcome::Verified(artifact(8))
        ),
        Ok(BackupBState::PendingClientKey)
    );
    assert_eq!(
        backup(
            &mut ctx,
            false,
            true,
            BackupBOutcome::Failed { reason_code: 7 }
        ),
        Ok(BackupBState::Failed)
    );
    assert!(ctx.view().mandatory_deliverables_verified);
    assert!(ctx.view().backup_b_ref.is_none());
    assert_eq!(ctx.view().backup_b_failure_reason, Some(7));
    assert_eq!(
        close(&mut ctx),
        Err(Stage8Error::InvalidWorkflowState(
            "CLOSURE_PREREQUISITES_INCOMPLETE"
        ))
    );

    assert_eq!(
        backup(
            &mut ctx,
            false,
            true,
            BackupBOutcome::Unknown { intent_id: 55 }
        ),
        Ok(BackupBState::Unknown)
    );
    assert!(ctx.view().backup_b_ref.is_none());
    assert_eq!(ctx.view().backup_b_state, BackupBState::Unknown);
    assert_eq!(
        ctx.view().pending_uncertainty,
        Some(PendingUncertainty {
            intent_id: 55,
            kind: UncertainOperationKind::BackupCommit,
        })
    );
    assert_eq!(
        backup(&mut ctx, false, true, BackupBOutcome::Verified(artifact(9))),
        Err(Stage8Error::ReconciliationRequired)
    );

    assert_eq!(
        ctx.reconcile_step8(
            auditor(),
            PendingUncertainty {
                intent_id: 55,
                kind: UncertainOperationKind::BackupCommit,
            },
            None,
            None,
        ),
        Err(Stage8Error::ReconciliationProofRequired)
    );
    assert!(ctx.view().pending_uncertainty.is_some());
    assert_eq!(
        ctx.reconcile_step8(
            auditor(),
            PendingUncertainty {
                intent_id: 55,
                kind: UncertainOperationKind::BackupCommit,
            },
            None,
            Some(ReconciliationProof::CommittedRecord {
                artifact: artifact(1)
            }),
        ),
        Ok(ReconcileOutcome::ResolvedCommitted)
    );
    assert!(ctx.view().pending_uncertainty.is_none());

    assert_eq!(
        backup(&mut ctx, false, true, BackupBOutcome::Verified(artifact(9))),
        Ok(BackupBState::Verified)
    );
    close(&mut ctx).expect("closure after a verified retry");
}

#[test]
fn stage8_closure_refuses_partial_publication_and_blocking_incident() {
    let mut ctx = validated_context();
    let plan = [0x44; 32];
    let expected = [0x55; 32];
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some(expected), false).expect("verified publication");
    backup(&mut ctx, false, true, BackupBOutcome::Verified(artifact(8))).expect("backup verified");

    // A subsequent partial attempt must not be closable without reconciliation/new plan.
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some([0x00; 32]), false).expect("partial copy recorded");
    assert_eq!(
        close(&mut ctx),
        Err(Stage8Error::InvalidWorkflowState(
            "UNRECONCILED_PUBLICATION_OUTCOME"
        ))
    );

    ctx.record_blocking_security_incident();
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some(expected), false).expect("recovered publication");
    assert_eq!(close(&mut ctx), Err(Stage8Error::BlockingSecurityIncident));
    ctx.clear_blocking_security_incident();
    close(&mut ctx).expect("closure after arbitration");
}

#[test]
fn stage8_interrupted_publication_is_marked_and_reconciled_without_replay() {
    let mut ctx = validated_context();
    let plan = [0x44; 32];
    let expected = [0x55; 32];
    confirm(&mut ctx, plan, expected);
    ctx.mark_publication_interrupted(77);
    assert_eq!(
        ctx.view().export_state,
        ExportState::InterruptedReconciliationRequired
    );
    assert_eq!(
        ctx.view().approval.map(|a| a.consumed),
        Some(true),
        "an interrupted attempt must not restitute its approval"
    );
    assert_eq!(
        ctx.prepare_and_confirm_deliverable_plan(auditor(), plan, plan, expected, 1),
        Err(Stage8Error::ReconciliationRequired)
    );
    assert_eq!(
        ctx.reconcile_step8(
            auditor(),
            PendingUncertainty {
                intent_id: 76,
                kind: UncertainOperationKind::ExportPublication,
            },
            Some(expected),
            None,
        ),
        Err(Stage8Error::ReconciliationProofRequired),
        "must reconcile exactly the declared intent"
    );
    assert_eq!(
        ctx.reconcile_step8(
            auditor(),
            PendingUncertainty {
                intent_id: 77,
                kind: UncertainOperationKind::ExportPublication,
            },
            Some([0x00; 32]),
            None,
        ),
        Ok(ReconcileOutcome::PublicationPartialOrMissing)
    );
    assert_eq!(ctx.view().export_state, ExportState::FailedPartialOrUnknown);
    assert!(ctx.view().pending_uncertainty.is_none());
    assert_eq!(
        publish(&mut ctx, plan, Some(expected), false),
        Err(Stage8Error::InvalidOrConsumedExportApproval),
        "reconciliation must not synthesize a new approval"
    );
}

#[test]
fn stage8_recovered_publication_requires_exact_destination_match() {
    let mut ctx = validated_context();
    let plan = [0x44; 32];
    let expected = [0x55; 32];
    ctx.prepare_and_confirm_deliverable_plan(auditor(), plan, plan, expected, 1)
        .expect("approved");
    ctx.mark_publication_interrupted(88);
    assert_eq!(
        ctx.reconcile_step8(
            auditor(),
            PendingUncertainty {
                intent_id: 88,
                kind: UncertainOperationKind::ExportPublication,
            },
            Some(expected),
            None,
        ),
        Ok(ReconcileOutcome::PublicationVerified)
    );
    assert_eq!(ctx.view().export_state, ExportState::PublishedVerified);
    assert!(ctx.view().mandatory_deliverables_verified);
    assert!(ctx.view().pending_uncertainty.is_none());
}

#[test]
fn stage8_every_mutating_finalization_step_requires_its_authority() {
    let mut ctx = validated_context();
    assert_eq!(
        ctx.request_report_revision(director(), [0x33; 32]),
        Err(Stage8Error::UnauthorizedActor)
    );
    assert_eq!(
        ctx.prepare_and_confirm_deliverable_plan(director(), [1; 32], [1; 32], [1; 32], 1),
        Err(Stage8Error::UnauthorizedActor)
    );
    assert_eq!(
        ctx.execute_and_verify_publication(director(), [1; 32], [1; 32], Some([1; 32]), false),
        Err(Stage8Error::UnauthorizedActor)
    );
    assert_eq!(
        ctx.execute_backup_b(
            director(),
            false,
            true,
            BackupBOutcome::Verified(artifact(1)),
            EnvironmentMode::Test
        ),
        Err(Stage8Error::UnauthorizedActor)
    );
    assert_eq!(
        ctx.close_step8(auditor()),
        Err(Stage8Error::UnauthorizedActor)
    );
    assert_eq!(
        ctx.reconcile_step8(
            AuthorityContext::None,
            PendingUncertainty {
                intent_id: 1,
                kind: UncertainOperationKind::DraftCommit,
            },
            None,
            Some(ReconciliationProof::CommittedRecord {
                artifact: artifact(1)
            }),
        ),
        Err(Stage8Error::UnauthorizedActor)
    );
}

#[test]
fn stage8_report_preparation_requires_auditor_and_never_overwrites_a_pending_candidate() {
    let soa = soa_at_threshold();
    let mut ctx = Stage8Context::default();
    assert_eq!(
        ctx.prepare_report(director(), &soa, true, true, true, true, CANDIDATE),
        Err(Stage8Error::UnauthorizedActor)
    );
    ctx.prepare_report(auditor(), &soa, true, true, true, true, CANDIDATE)
        .expect("draft prepared");
    ctx.submit_candidate_to_director(auditor(), &soa)
        .expect("submitted");
    assert_eq!(
        ctx.prepare_report(auditor(), &soa, true, true, true, true, [0x22; 32]),
        Err(Stage8Error::InvalidWorkflowState(
            "CANDIDATE_AWAITING_DIRECTOR_DECISION"
        ))
    );
}

#[test]
fn stage8_progress_only_view_never_advances_the_workflow() {
    let mut soa = soa_at_threshold();
    soa.covered_mask[0] = 0x003F;
    let mut ctx = Stage8Context::default();
    let outcome = ctx
        .prepare_report(auditor(), &soa, true, true, true, true, CANDIDATE)
        .expect("coverage computed");
    assert!(matches!(outcome, PrepareReportOutcome::ProgressOnlyView(_)));
    assert_eq!(ctx.view().report_state, ReportState::NotPrepared);
    assert_eq!(ctx.view().step8_state, Step8State::Preparation);
    assert_eq!(
        ctx.submit_candidate_to_director(auditor(), &soa),
        Err(Stage8Error::InvalidWorkflowState("DRAFT_NOT_READY"))
    );
}

#[test]
fn stage8_closure_refuses_a_pending_unconsumed_approval_and_honors_no_effect_proof() {
    let mut ctx = validated_context();
    let plan = [0x44; 32];
    let expected = [0x55; 32];
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some(expected), false).expect("published");
    backup(&mut ctx, false, true, BackupBOutcome::Verified(artifact(8))).expect("backup");
    confirm(&mut ctx, plan, expected);
    assert_eq!(
        close(&mut ctx),
        Err(Stage8Error::InvalidWorkflowState("PENDING_APPROVAL"))
    );
}

#[test]
fn stage8_reconciliation_can_prove_a_non_publication_commit_had_no_effect() {
    let mut ctx = validated_context();
    ctx.pending_uncertainty = Some(PendingUncertainty {
        intent_id: 91,
        kind: UncertainOperationKind::ValidationCommit,
    });
    assert_eq!(
        ctx.reconcile_step8(
            director(),
            PendingUncertainty {
                intent_id: 91,
                kind: UncertainOperationKind::ValidationCommit,
            },
            None,
            None,
        ),
        Err(Stage8Error::ReconciliationProofRequired)
    );
    assert!(ctx.view().pending_uncertainty.is_some());
    assert_eq!(
        ctx.reconcile_step8(
            director(),
            PendingUncertainty {
                intent_id: 91,
                kind: UncertainOperationKind::ValidationCommit,
            },
            None,
            Some(ReconciliationProof::NoEffectProven {
                artifact: artifact(1)
            }),
        ),
        Ok(ReconcileOutcome::ResolvedNoEffect)
    );
    assert!(ctx.view().pending_uncertainty.is_none());
    assert_eq!(ctx.view().report_state, ReportState::Validated);
}

#[test]
fn stage8_secret_session_restart_destroys_the_buffer_and_keeps_an_explicit_reason() {
    let mut ctx = validated_context();
    let plan = [0x44; 32];
    let expected = [0x55; 32];
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some(expected), true).expect("published with secret");
    let deadline = ctx.reveal_export_secret_60s(1_000).expect("revealed");
    assert_eq!(deadline, 61_000);
    assert_eq!(ctx.secret_session_remaining_ms(30_000), Some(571_000));
    ctx.end_export_secret_session(SecretEndReason::Restarted);
    assert!(!ctx.view().secret_session_active);
    assert!(ctx.view().secret_buffer_destroyed);
    assert_eq!(
        ctx.view().secret_end_reason,
        Some(SecretEndReason::Restarted)
    );
    assert_eq!(
        ctx.reveal_export_secret_60s(1_001),
        Err(Stage8Error::SecretAlreadyDestroyedNotRecoverableFromB)
    );
}

#[test]
fn stage8_supervisor_mask_deadline_manual_secret_close_and_director_defer_revision_paths() {
    let soa = soa_at_threshold();
    let mut ctx = Stage8Context::default();
    ctx.prepare_report(auditor(), &soa, true, true, true, true, CANDIDATE)
        .expect("draft prepared");
    ctx.submit_candidate_to_director(auditor(), &soa)
        .expect("submitted");

    // Defer leaves the candidate awaiting Director validation without starting retention.
    ctx.decide_final_report_validation(director(), &soa, DirectorValidationDecision::Defer)
        .expect("deferred");
    assert_eq!(
        ctx.view().report_state,
        ReportState::AwaitingDirectorValidation
    );
    assert!(ctx.view().retention_expires_utc_s.is_none());

    // RequestRevision returns to ReviewRequired and clears frozen candidate coverage.
    ctx.decide_final_report_validation(
        director(),
        &soa,
        DirectorValidationDecision::RequestRevision,
    )
    .expect("revision requested by director");
    assert_eq!(ctx.view().report_state, ReportState::ReviewRequired);
    assert!(ctx.view().candidate_coverage.is_none());

    // Auditor requests another revision and re-prepares.
    ctx.request_report_revision(auditor(), CANDIDATE)
        .expect("auditor revision");
    ctx.prepare_report(auditor(), &soa, true, true, true, true, CANDIDATE)
        .expect("re-prepared");
    ctx.submit_candidate_to_director(auditor(), &soa)
        .expect("re-submitted");
    ctx.decide_final_report_validation(
        director(),
        &soa,
        DirectorValidationDecision::Validate {
            presented_candidate_digest: CANDIDATE,
            validated_at_utc_s: VALIDATED_AT,
            retention_window_s: RETENTION_365D,
        },
    )
    .expect("validated");

    let plan = [0x44; 32];
    let expected = [0x55; 32];
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some(expected), true).expect("published with secret");
    assert!(!ctx.mask_secret_on_deadline(500));
    let deadline = ctx.reveal_export_secret_60s(1_000).expect("revealed");
    assert!(!ctx.mask_secret_on_deadline(deadline - 1));
    assert!(ctx.mask_secret_on_deadline(deadline));
    assert!(!ctx.mask_secret_on_deadline(deadline + 1));
    ctx.close_and_destroy_secret_session()
        .expect("idempotent close");
    assert_eq!(ctx.view().step8_state, Step8State::BackupPending);
}

#[test]
fn stage8_each_report_eligibility_prerequisite_is_mandatory() {
    let soa = soa_at_threshold();
    for (org, decl, status, reservations) in [
        (false, true, true, true),
        (true, false, true, true),
        (true, true, false, true),
        (true, true, true, false),
    ] {
        let mut ctx = Stage8Context::default();
        assert_eq!(
            ctx.prepare_report(auditor(), &soa, org, decl, status, reservations, CANDIDATE),
            Err(Stage8Error::InvalidWorkflowState(
                "REPORT_ELIGIBILITY_PREREQUISITES"
            ))
        );
    }
}

#[test]
fn production_refuses_simulated_backup_without_mutating_state() {
    let mut ctx = validated_context();
    let plan = [0x44; 32];
    let expected = [0x55; 32];
    confirm(&mut ctx, plan, expected);
    publish(&mut ctx, plan, Some(expected), false).expect("published");
    let before = ctx.view();
    assert_eq!(
        ctx.execute_backup_b(
            auditor(),
            false,
            true,
            BackupBOutcome::Simulated(artifact(8)),
            EnvironmentMode::Production,
        ),
        Err(Stage8Error::InvalidWorkflowState(
            "BACKUP_B_SIMULATED_PRODUCTION"
        ))
    );
    assert_eq!(ctx.view().backup_b_state, before.backup_b_state);
    assert_eq!(
        ctx.close_step8_allow_simulated_backup(director(), EnvironmentMode::Production),
        Err(Stage8Error::InvalidWorkflowState(
            "BACKUP_B_SIMULATED_PRODUCTION"
        ))
    );
}
