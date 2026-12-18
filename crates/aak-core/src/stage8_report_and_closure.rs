//! Stage 8 / Phase 3 — Global coverage (`70%`), report validation, verified deliverables,
//! 60-second export secret remittance, `Backup B`, and V1 closure (`docs/AAK_Etape_8_Pseudocode_et_verification_edition_travail.md`).
//!
//! Enforces every invariant of `AAK_Etape_8`:
//! - Global host coverage threshold: `10 * numerator >= 7 * denominator` (`70%`) over applicable
//!   `(included_host, H01..H26)` pairs using branchless hardware `POPCNT` over `HostCoverageSoA`.
//! - Network coverage never compensates host coverage; zero denominator (`0/0`) is never assimilated to `100%`.
//! - Refusals, failures, unknowns, and missing collectors stay in the denominator; proven unfavorable
//!   findings count as covered (not compliant).
//! - Director report validation binds to the exact candidate digest and frozen coverage, and starts
//!   the policy-supplied retention window (the 12-month calendar conversion is an open `POLICY` point).
//! - Deliverable publication requires a traced single-use approval, consumes it before writing, and
//!   verifies the exact preview and destination readback (`PUBLISHED_VERIFIED`).
//! - Ephemeral export secret is revealed for at most 60 seconds, never serialized, and never included in `Backup B`.
//! - `Backup B` distinguishes proven failure from `UNKNOWN`; an unknown outcome blocks reconciliation.
//! - V1 closure requires `ReportState::Validated`, verified deliverables, verified `Backup B`, no
//!   unreconciled publication, and no blocking security incident.

use crate::stage7_hosts::HostCoverageSoA;
use aak_ports::{
    ArtifactRef, AuthorityContext, EnvironmentMode, OriginTag, PendingUncertainty,
    ReconciliationReport, UncertainOperationKind,
};

/// Contractual maximum reveal duration for the ephemeral export secret (`60 s`).
pub const EXPORT_SECRET_REVEAL_WINDOW_MS: u64 = 60_000;
/// Export v2 remittance window after publication (`600 s`).
pub const EXPORT_SECRET_REMITTANCE_WINDOW_MS: u64 = 600_000;
/// Export v2 total secret lifetime from creation (`4200 s`).
pub const EXPORT_SECRET_TOTAL_LIFETIME_MS: u64 = 4_200_000;
/// Export v2 user-inactivity bound (`600 s`).
pub const EXPORT_SECRET_INACTIVITY_MS: u64 = 600_000;

/// Why an export-secret session ended.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SecretEndReason {
    /// Remittance window elapsed after publication.
    RemittanceWindowElapsed = 1,
    /// Total lifetime elapsed from creation.
    TotalLifetimeElapsed = 2,
    /// User inactivity bound elapsed.
    InactivityElapsed = 3,
    /// Closed explicitly by the authorized actor.
    ClosedByActor = 4,
    /// Operational key A was removed.
    KeyRemoved = 5,
    /// The session was locked by inactivity policy.
    SessionLocked = 6,
    /// The role/session changed.
    RoleChanged = 7,
    /// The application restarted; no handle survives.
    Restarted = 8,
    /// Publication was interrupted or failed.
    PublicationInterrupted = 9,
}

/// Result of a secret-lifecycle supervisor tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SecretTick {
    /// Nothing changed.
    None,
    /// The 60-second reveal display was masked; the session remains active.
    Masked,
    /// The session ended and the buffer is destroyed.
    Ended(SecretEndReason),
}

/// Report lifecycle state (`ReportState` §1).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ReportState {
    /// Report not prepared yet (`NOT_PREPARED`).
    #[default]
    NotPrepared = 0,
    /// Requires review due to source conflict or director revision request (`REVIEW_REQUIRED`).
    ReviewRequired = 1,
    /// Working draft consolidated and ready (`DRAFT_READY`).
    DraftReady = 2,
    /// Candidate frozen and submitted to the Director (`AWAITING_DIRECTOR_VALIDATION`).
    AwaitingDirectorValidation = 3,
    /// Immutable final report validated by the Director (`VALIDATED`).
    Validated = 4,
}

/// Overall Stage 8 workflow state (`Step8State` §1).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Step8State {
    /// Initial consolidation preparation (`PREPARATION`).
    #[default]
    Preparation = 0,
    /// Reviewing priorities, actions, and working preview (`REPORT_REVIEW`).
    ReportReview = 1,
    /// Waiting for Director final validation decision (`DIRECTOR_DECISION`).
    DirectorDecision = 2,
    /// Preparing, approving, and publishing deliverables (`DELIVERABLES`).
    Deliverables = 3,
    /// Optional 60-second separate-channel secret remittance active (`SECRET_REMITTANCE_PENDING`).
    SecretRemittancePending = 4,
    /// Waiting for verified `Backup B` (`BACKUP_PENDING`).
    BackupPending = 5,
    /// Ready for V1 closure (`CLOSURE_PENDING`).
    ClosurePending = 6,
    /// Safely paused/suspended (`SUSPENDED`).
    Suspended = 7,
    /// Mission closed in V1 read-only mode (`CLOSED`).
    Closed = 8,
}

/// Deliverable export state (`ExportState` §1 & §9).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ExportState {
    /// No export plan prepared yet.
    #[default]
    None = 0,
    /// Exact preview ready, awaiting single-use confirmation (`AWAITING_CONFIRMATION`).
    AwaitingConfirmation = 1,
    /// Approved by single-use token, not yet executed (`APPROVED`).
    Approved = 2,
    /// Written to destination and verified by readback (`PUBLISHED_VERIFIED`).
    PublishedVerified = 3,
    /// Partial copy or readback mismatch; requires new plan and new approval (`FAILED`).
    FailedPartialOrUnknown = 4,
    /// Interrupted mid-publication; requires reconciliation (`INTERRUPTED_RECONCILIATION_REQUIRED`).
    InterruptedReconciliationRequired = 5,
}

/// Client support `Clé B` backup state (`BackupState` §1 & §12).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BackupBState {
    /// Backup not started (`NOT_STARTED`).
    #[default]
    NotStarted = 0,
    /// Waiting for client key `B` (`PENDING_CLIENT_KEY`).
    PendingClientKey = 1,
    /// Backup currently executing (`RUNNING`).
    Running = 2,
    /// Backup plan confirmed and verified on `Clé B` (`VERIFIED`).
    Verified = 3,
    /// Backup failed with a proven failure; verified exports are preserved (`FAILED`).
    Failed = 4,
    /// Backup outcome is indeterminate (`UNKNOWN`); requires explicit reconciliation.
    Unknown = 5,
    /// Backup ran through an identified `TEST` double; never presented as verified (`SIMULATED`).
    Simulated = 6,
}

/// Result of computing global host coverage (`ComputeReportCoverage` §3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GlobalHostCoverage {
    /// Number of applicable `(host, control)` pairs with sufficient evidence (`numerator`).
    pub numerator: u32,
    /// Total number of applicable `(host, control)` pairs in the frozen scope (`denominator`).
    pub denominator: u32,
    /// Whether the scope counters were internally coherent (`included_count <= 64`).
    pub scope_integrity_valid: bool,
    /// Whether `denominator > 0 && 10 * numerator >= 7 * denominator` (`70%` global threshold).
    pub threshold_met: bool,
    /// Number of proven unfavorable baseline findings across all included hosts.
    pub proven_unfavorable_count: u32,
}

/// Computes global Stage 8 host coverage via hardware `POPCNT` over [`HostCoverageSoA`] (§3).
///
/// Invariants:
/// - `denominator == 0` yields `threshold_met = false` (never assimilated to 100%).
/// - An incoherent `included_count` (`> 64`) fails closed instead of silently truncating hosts.
/// - Refusals, failures, unknowns, and missing collectors stay in `applicable_mask` (denominator).
/// - Proven unfavorable findings (`unfavorable_mask`) are set in `covered_mask` (numerator).
/// - Network coverage is never added to `numerator` or `denominator`.
#[must_use]
pub fn compute_global_host_coverage(soa: &HostCoverageSoA) -> GlobalHostCoverage {
    let raw_count = soa.included_count as usize;
    let scope_integrity_valid = raw_count <= crate::stage7_hosts::MAX_INCLUDED_HOSTS;
    let n = raw_count.min(crate::stage7_hosts::MAX_INCLUDED_HOSTS);
    let mut numerator = 0u32;
    let mut denominator = 0u32;
    let mut proven_unfavorable_count = 0u32;

    for i in 0..n {
        let app = soa.applicable_mask[i] & !crate::stage7_hosts::EXCLUDED_PRODUCT_CONTROLS_MASK;
        let cov = app & soa.covered_mask[i];
        let unfav = cov & soa.unfavorable_mask[i];
        denominator += app.count_ones();
        numerator += cov.count_ones();
        proven_unfavorable_count += unfav.count_ones();
    }

    let threshold_met = scope_integrity_valid
        && denominator > 0
        && (10 * u64::from(numerator) >= 7 * u64::from(denominator));
    GlobalHostCoverage {
        numerator,
        denominator,
        scope_integrity_valid,
        threshold_met,
        proven_unfavorable_count,
    }
}

/// Outcome of `prepare_report` (`PrepareReport` §3 & §4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PrepareReportOutcome {
    /// Global host coverage is `< 70%`; only an internal progress view is allowed (`ProgressOnly`).
    ProgressOnlyView(GlobalHostCoverage),
    /// Global host coverage is `>= 70%`; working draft is ready for review (`DraftReady`).
    DraftReady(GlobalHostCoverage),
}

/// Director decision on the frozen validation candidate (`DecideFinalReportValidation` §6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DirectorValidationDecision {
    /// Request revision (`REQUEST_REVISION` -> returns to `ReviewRequired`).
    RequestRevision,
    /// Defer decision (`DEFER` -> stays in `AwaitingDirectorValidation`).
    Defer,
    /// Validate final report bound to exact `candidate_digest` and frozen coverage (`VALIDATE`).
    Validate {
        /// Digest of the candidate presented to the Director.
        presented_candidate_digest: [u8; 32],
        /// Qualified UTC timestamp in seconds (starts the retention window).
        validated_at_utc_s: u64,
        /// Retention duration supplied by `POLICY` (never invented by the engine).
        retention_window_s: u64,
    },
}

/// Traced single-use approval for one exact deliverable preview (`NewSingleUseApproval` §8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SingleUseApproval {
    /// Actor reference that confirmed the exact preview (`1 = Auditor`).
    pub actor_id: u8,
    /// Digest of the approved export plan.
    pub plan_digest: [u8; 32],
    /// Digest of the exact preview content shown before confirmation.
    pub preview_content_digest: [u8; 32],
    /// UTC timestamp of the confirmation.
    pub issued_at_utc_s: u64,
    /// Whether the approval was already consumed by a publication attempt.
    pub consumed: bool,
}

/// Outcome of a `Backup B` execution (`PrepareAndRunBackupB` §12).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BackupBOutcome {
    /// Backup written and verified by readback on `Clé B`.
    Verified(ArtifactRef),
    /// Backup produced by an identified `TEST` double; closure must stay explicitly simulated.
    Simulated(ArtifactRef),
    /// Proven failure preserving verified exports.
    Failed {
        /// Bounded diagnostic reason code.
        reason_code: u16,
    },
    /// Indeterminate outcome; must be reconciled before any further mutation.
    Unknown {
        /// Identifier of the unconfirmed backup intent.
        intent_id: u64,
    },
}

/// Explicit proof supplied when reconciling a non-publication commit (`ReconcileStep8` §11).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReconciliationProof {
    /// The committed record exists and proves the operation completed.
    CommittedRecord {
        /// Persisted artifact reference proving the commit.
        artifact: ArtifactRef,
    },
    /// The committed record proves the operation never took effect.
    NoEffectProven {
        /// Persisted artifact reference proving the absence of effect.
        artifact: ArtifactRef,
    },
}

/// Result of `reconcile_step8` (`ReconcileStep8` §11).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReconcileOutcome {
    /// Committed record proved the operation had no effect.
    ResolvedNoEffect,
    /// Committed record proved the operation completed.
    ResolvedCommitted,
    /// Existing destination objects exactly match the stored expected hashes.
    PublicationVerified,
    /// Destination objects are partial, missing, or unknown; a new plan is required.
    PublicationPartialOrMissing,
}

/// Stage 8 blocking and refusal errors (`AAK_Etape_8` §1–§15).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage8Error {
    /// Pending `COMMIT_UNKNOWN` write or interrupted publication requires `reconcile_step8` first.
    ReconciliationRequired,
    /// Reconciliation was attempted without an exact pending intent or committed-record proof.
    ReconciliationProofRequired,
    /// Mission is already `Closed` (read-only consultation only).
    MissionAlreadyClosedReadOnly,
    /// Actor lacks authority for the requested Stage 8 operation.
    UnauthorizedActor,
    /// Prerequisite eligibility or workflow state is not met.
    InvalidWorkflowState(&'static str),
    /// Candidate report changed between presentation and Director decision (`CandidateStillMatchesPresentedVersion`).
    CandidateDigestMismatch,
    /// Applicable `(host, control)` coverage changed after the candidate was frozen.
    CandidateCoverageChanged,
    /// Realized publication content differs from the exact approved preview.
    PreviewDigestMismatch,
    /// Validated report is immutable; revisions require an explicit new version/supplement contract.
    ValidatedReportImmutableRequiresSupplement,
    /// Single-use export approval is missing, already consumed, or bound to a different plan digest.
    InvalidOrConsumedExportApproval,
    /// Active 60-second secret session or running operation blocks `Backup B` or `CloseStep8`.
    ActiveSecretSessionOrOperationBlocksAction,
    /// Secret buffer was already destroyed; cannot reveal again or recover from `Backup B`.
    SecretAlreadyDestroyedNotRecoverableFromB,
    /// The contractual 60-second reveal window elapsed; the secret is permanently masked.
    SecretSessionExpired,
    /// `Backup B` plan illegally attempted to include the external export remittance secret.
    ExportSecretForbiddenInBackupB,
    /// A declared blocking security incident forbids mission closure.
    BlockingSecurityIncident,
}

/// Read-only projection of [`Stage8Context`] for UI/IPC layers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stage8View {
    /// Current report state.
    pub report_state: ReportState,
    /// Current Stage 8 workflow state.
    pub step8_state: Step8State,
    /// Current deliverable export state.
    pub export_state: ExportState,
    /// Current `Backup B` state.
    pub backup_b_state: BackupBState,
    /// Pending uncertainty awaiting explicit reconciliation.
    pub pending_uncertainty: Option<PendingUncertainty>,
    /// Whether a blocking security incident forbids closure.
    pub blocking_security_incident: bool,
    /// Digest of the current working draft / frozen validation candidate.
    pub candidate_digest: [u8; 32],
    /// Coverage frozen with the candidate at submission time.
    pub candidate_coverage: Option<GlobalHostCoverage>,
    /// Digest of the immutable Director-validated report.
    pub validated_report_digest: Option<[u8; 32]>,
    /// Coverage frozen with the validated report.
    pub validated_coverage: Option<GlobalHostCoverage>,
    /// UTC timestamp when the policy-supplied retention window expires.
    pub retention_expires_utc_s: Option<u64>,
    /// Currently pending single-use approval, if any.
    pub approval: Option<SingleUseApproval>,
    /// Expected SHA-256 digest of the published deliverable artifacts on destination.
    pub expected_published_artifacts_digest: Option<[u8; 32]>,
    /// Whether mandatory deliverables have reached `PUBLISHED_VERIFIED`.
    pub mandatory_deliverables_verified: bool,
    /// Whether a 60-second ephemeral secret session is currently open.
    pub secret_session_active: bool,
    /// Whether the ephemeral secret buffer has been permanently destroyed.
    pub secret_buffer_destroyed: bool,
    /// Monotonic deadline of the current ephemeral secret session.
    pub secret_deadline_mono_ms: Option<u64>,
    /// Monotonic creation time of the current secret.
    pub secret_created_mono_ms: Option<u64>,
    /// Monotonic publication time of the current secret.
    pub secret_published_mono_ms: Option<u64>,
    /// Monotonic last user-activity time for the current secret.
    pub secret_last_activity_mono_ms: Option<u64>,
    /// Why the current secret session ended, if it ended.
    pub secret_end_reason: Option<SecretEndReason>,
    /// Verified `Backup B` artifact reference on `Clé B`.
    pub backup_b_ref: Option<ArtifactRef>,
    /// Last proven `Backup B` failure reason code.
    pub backup_b_failure_reason: Option<u16>,
}

/// Deterministic Stage 8 context and state machine (`Step8Context` §1–§13).
///
/// Fields are private: every transition must go through a guarded method, so a consumer cannot
/// bypass eligibility, approval, or reconciliation checks by writing state directly.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Stage8Context {
    report_state: ReportState,
    step8_state: Step8State,
    export_state: ExportState,
    backup_b_state: BackupBState,
    pending_uncertainty: Option<PendingUncertainty>,
    blocking_security_incident: bool,
    candidate_digest: [u8; 32],
    candidate_coverage: Option<GlobalHostCoverage>,
    validated_report_digest: Option<[u8; 32]>,
    validated_coverage: Option<GlobalHostCoverage>,
    retention_expires_utc_s: Option<u64>,
    approval: Option<SingleUseApproval>,
    prepared_plan_digest: Option<[u8; 32]>,
    prepared_preview_digest: Option<[u8; 32]>,
    prepared_from_partial: bool,
    expected_published_artifacts_digest: Option<[u8; 32]>,
    mandatory_deliverables_verified: bool,
    secret_session_active: bool,
    secret_buffer_destroyed: bool,
    secret_deadline_mono_ms: Option<u64>,
    secret_created_mono_ms: Option<u64>,
    secret_published_mono_ms: Option<u64>,
    secret_last_activity_mono_ms: Option<u64>,
    secret_end_reason: Option<SecretEndReason>,
    backup_b_ref: Option<ArtifactRef>,
    backup_b_failure_reason: Option<u16>,
}

impl Stage8Context {
    /// Rebuilds a context from a previously captured [`Stage8View`].
    ///
    /// The view is secret-free (no codes, no export secret bytes); it is intended for deterministic
    /// mission snapshots and read-only projections.
    #[must_use]
    pub const fn restore(view: Stage8View) -> Self {
        Self {
            report_state: view.report_state,
            step8_state: view.step8_state,
            export_state: if matches!(view.export_state, ExportState::AwaitingConfirmation) {
                ExportState::None
            } else {
                view.export_state
            },
            backup_b_state: view.backup_b_state,
            pending_uncertainty: view.pending_uncertainty,
            blocking_security_incident: view.blocking_security_incident,
            candidate_digest: view.candidate_digest,
            candidate_coverage: view.candidate_coverage,
            validated_report_digest: view.validated_report_digest,
            validated_coverage: view.validated_coverage,
            retention_expires_utc_s: view.retention_expires_utc_s,
            approval: view.approval,
            prepared_plan_digest: None,
            prepared_preview_digest: None,
            prepared_from_partial: false,
            expected_published_artifacts_digest: view.expected_published_artifacts_digest,
            mandatory_deliverables_verified: view.mandatory_deliverables_verified,
            secret_session_active: view.secret_session_active,
            secret_buffer_destroyed: view.secret_buffer_destroyed,
            secret_deadline_mono_ms: view.secret_deadline_mono_ms,
            secret_created_mono_ms: view.secret_created_mono_ms,
            secret_published_mono_ms: view.secret_published_mono_ms,
            secret_last_activity_mono_ms: view.secret_last_activity_mono_ms,
            secret_end_reason: view.secret_end_reason,
            backup_b_ref: view.backup_b_ref,
            backup_b_failure_reason: view.backup_b_failure_reason,
        }
    }

    /// Returns a read-only projection of the whole state.
    #[must_use]
    pub const fn view(&self) -> Stage8View {
        Stage8View {
            report_state: self.report_state,
            step8_state: self.step8_state,
            export_state: self.export_state,
            backup_b_state: self.backup_b_state,
            pending_uncertainty: self.pending_uncertainty,
            blocking_security_incident: self.blocking_security_incident,
            candidate_digest: self.candidate_digest,
            candidate_coverage: self.candidate_coverage,
            validated_report_digest: self.validated_report_digest,
            validated_coverage: self.validated_coverage,
            retention_expires_utc_s: self.retention_expires_utc_s,
            approval: self.approval,
            expected_published_artifacts_digest: self.expected_published_artifacts_digest,
            mandatory_deliverables_verified: self.mandatory_deliverables_verified,
            secret_session_active: self.secret_session_active,
            secret_buffer_destroyed: self.secret_buffer_destroyed,
            secret_deadline_mono_ms: self.secret_deadline_mono_ms,
            secret_created_mono_ms: self.secret_created_mono_ms,
            secret_published_mono_ms: self.secret_published_mono_ms,
            secret_last_activity_mono_ms: self.secret_last_activity_mono_ms,
            secret_end_reason: self.secret_end_reason,
            backup_b_ref: self.backup_b_ref,
            backup_b_failure_reason: self.backup_b_failure_reason,
        }
    }

    const fn require_auditor(actor: AuthorityContext) -> Result<(), Stage8Error> {
        if matches!(actor, AuthorityContext::Auditor { .. }) {
            Ok(())
        } else {
            Err(Stage8Error::UnauthorizedActor)
        }
    }

    const fn require_director(actor: AuthorityContext) -> Result<(), Stage8Error> {
        if matches!(actor, AuthorityContext::Director { .. }) {
            Ok(())
        } else {
            Err(Stage8Error::UnauthorizedActor)
        }
    }

    const fn require_unlocked_session(actor: AuthorityContext) -> Result<(), Stage8Error> {
        if matches!(
            actor,
            AuthorityContext::Auditor { .. } | AuthorityContext::Director { .. }
        ) {
            Ok(())
        } else {
            Err(Stage8Error::UnauthorizedActor)
        }
    }

    const fn check_ready(&self) -> Result<(), Stage8Error> {
        if self.pending_uncertainty.is_some()
            || matches!(
                self.export_state,
                ExportState::InterruptedReconciliationRequired
            )
        {
            return Err(Stage8Error::ReconciliationRequired);
        }
        if matches!(self.step8_state, Step8State::Closed) {
            return Err(Stage8Error::MissionAlreadyClosedReadOnly);
        }
        Ok(())
    }

    /// Returns `Ok(())` only when no `COMMIT_UNKNOWN`/interrupted publication is pending and the
    /// mission is not already closed. Consumers that write external artifacts before calling a
    /// guarded transition must call this first.
    ///
    /// # Errors
    /// Returns [`Stage8Error::ReconciliationRequired`] or [`Stage8Error::MissionAlreadyClosedReadOnly`].
    pub const fn ensure_ready(&self) -> Result<(), Stage8Error> {
        self.check_ready()
    }

    /// Consolidates sources and checks the 70% global host coverage gate (`PrepareReport` §3 & §4).
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the actor is not the Auditor, a candidate is already awaiting the
    /// Director, the report is already `Validated`, or the workflow is `UNKNOWN`.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare_report(
        &mut self,
        actor: AuthorityContext,
        soa: &HostCoverageSoA,
        org_and_scope_validated: bool,
        declarations_closed: bool,
        every_host_has_explicit_status: bool,
        critical_uncovered_have_reservations: bool,
        draft_digest: [u8; 32],
    ) -> Result<PrepareReportOutcome, Stage8Error> {
        self.check_ready()?;
        Self::require_auditor(actor)?;
        if matches!(self.report_state, ReportState::Validated) {
            return Err(Stage8Error::ValidatedReportImmutableRequiresSupplement);
        }
        if matches!(self.report_state, ReportState::AwaitingDirectorValidation) {
            return Err(Stage8Error::InvalidWorkflowState(
                "CANDIDATE_AWAITING_DIRECTOR_DECISION",
            ));
        }
        if !org_and_scope_validated
            || !declarations_closed
            || !every_host_has_explicit_status
            || !critical_uncovered_have_reservations
        {
            return Err(Stage8Error::InvalidWorkflowState(
                "REPORT_ELIGIBILITY_PREREQUISITES",
            ));
        }
        let cov = compute_global_host_coverage(soa);
        if !cov.threshold_met {
            return Ok(PrepareReportOutcome::ProgressOnlyView(cov));
        }
        self.candidate_digest = draft_digest;
        self.candidate_coverage = None;
        self.report_state = ReportState::DraftReady;
        self.step8_state = Step8State::ReportReview;
        Ok(PrepareReportOutcome::DraftReady(cov))
    }

    /// Requests a revision before final validation (`RequestReportRevision` §5).
    ///
    /// Invariants: requires the Auditor, invalidates any pending approval/export plan, and never
    /// fabricates a consolidated candidate (`candidate_coverage` is cleared with the digest).
    ///
    /// # Errors
    /// Returns [`Stage8Error::ValidatedReportImmutableRequiresSupplement`] if already validated.
    pub fn request_report_revision(
        &mut self,
        actor: AuthorityContext,
        new_draft_digest: [u8; 32],
    ) -> Result<(), Stage8Error> {
        self.check_ready()?;
        Self::require_auditor(actor)?;
        if matches!(self.report_state, ReportState::Validated) {
            return Err(Stage8Error::ValidatedReportImmutableRequiresSupplement);
        }
        self.candidate_digest = new_draft_digest;
        self.candidate_coverage = None;
        self.approval = None;
        self.expected_published_artifacts_digest = None;
        self.export_state = ExportState::None;
        self.report_state = ReportState::ReviewRequired;
        self.step8_state = Step8State::Preparation;
        Ok(())
    }

    /// Freezes the validation candidate and submits it to the Director (`PrepareDirectorDecision` §6).
    ///
    /// The exact coverage counters are frozen with the candidate; the Director decision later
    /// requires the live applicable pairs to still match that frozen coverage.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the actor is not the Auditor, the draft is not ready, or coverage is `< 70%`.
    pub fn submit_candidate_to_director(
        &mut self,
        actor: AuthorityContext,
        soa: &HostCoverageSoA,
    ) -> Result<(), Stage8Error> {
        self.check_ready()?;
        Self::require_auditor(actor)?;
        if !matches!(self.report_state, ReportState::DraftReady) {
            return Err(Stage8Error::InvalidWorkflowState("DRAFT_NOT_READY"));
        }
        let cov = compute_global_host_coverage(soa);
        if !cov.threshold_met {
            return Err(Stage8Error::InvalidWorkflowState(
                "COVERAGE_BELOW_70_PERCENT",
            ));
        }
        self.candidate_coverage = Some(cov);
        self.report_state = ReportState::AwaitingDirectorValidation;
        self.step8_state = Step8State::DirectorDecision;
        Ok(())
    }

    /// Records the Director's final report validation decision (`DecideFinalReportValidation` §6).
    ///
    /// Invariants:
    /// - Requires `AuthorityContext::Director`.
    /// - Refuses validation if the candidate digest or frozen coverage no longer matches.
    /// - Starts the `POLICY`-supplied retention window and keeps closure separate.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the actor is not Director, the candidate changed, or state is invalid.
    pub fn decide_final_report_validation(
        &mut self,
        actor: AuthorityContext,
        soa: &HostCoverageSoA,
        decision: DirectorValidationDecision,
    ) -> Result<(), Stage8Error> {
        self.check_ready()?;
        Self::require_director(actor)?;
        if !matches!(self.report_state, ReportState::AwaitingDirectorValidation) {
            return Err(Stage8Error::InvalidWorkflowState(
                "NOT_AWAITING_DIRECTOR_VALIDATION",
            ));
        }
        match decision {
            DirectorValidationDecision::RequestRevision => {
                self.report_state = ReportState::ReviewRequired;
                self.step8_state = Step8State::ReportReview;
                self.candidate_coverage = None;
                self.approval = None;
                self.export_state = ExportState::None;
                Ok(())
            }
            DirectorValidationDecision::Defer => Ok(()),
            DirectorValidationDecision::Validate {
                presented_candidate_digest,
                validated_at_utc_s,
                retention_window_s,
            } => {
                if presented_candidate_digest != self.candidate_digest {
                    return Err(Stage8Error::CandidateDigestMismatch);
                }
                let cov = compute_global_host_coverage(soa);
                if !cov.threshold_met {
                    return Err(Stage8Error::InvalidWorkflowState(
                        "COVERAGE_BELOW_70_PERCENT",
                    ));
                }
                if self.candidate_coverage != Some(cov) {
                    return Err(Stage8Error::CandidateCoverageChanged);
                }
                if retention_window_s == 0 {
                    return Err(Stage8Error::InvalidWorkflowState(
                        "RETENTION_WINDOW_UNRESOLVED",
                    ));
                }
                self.validated_report_digest = Some(self.candidate_digest);
                self.validated_coverage = Some(cov);
                self.retention_expires_utc_s =
                    Some(validated_at_utc_s.saturating_add(retention_window_s));
                self.report_state = ReportState::Validated;
                self.step8_state = Step8State::Deliverables;
                Ok(())
            }
        }
    }

    /// Records the exact preview and plan selected by the Auditor.
    ///
    /// No approval is issued yet; the step is a distinct human confirmation gate. The
    /// prepared digests are session-local and must be re-prepared after a restart.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the report is not validated, an approval is pending, or
    /// the context is not ready.
    pub fn prepare_deliverable_plan(
        &mut self,
        actor: AuthorityContext,
        plan_digest: [u8; 32],
        preview_content_digest: [u8; 32],
        _issued_at_utc_s: u64,
    ) -> Result<(), Stage8Error> {
        self.check_ready()?;
        Self::require_auditor(actor)?;
        if !matches!(self.report_state, ReportState::Validated) {
            return Err(Stage8Error::InvalidWorkflowState("REPORT_NOT_VALIDATED"));
        }
        if matches!(self.export_state, ExportState::PublishedVerified) {
            return Err(Stage8Error::InvalidWorkflowState(
                "EXPORT_ALREADY_PUBLISHED",
            ));
        }
        if let Some(approval) = self.approval {
            if !approval.consumed {
                return Err(Stage8Error::InvalidWorkflowState(
                    "APPROVAL_ALREADY_PENDING",
                ));
            }
        }
        self.prepared_from_partial =
            matches!(self.export_state, ExportState::FailedPartialOrUnknown);
        self.prepared_plan_digest = Some(plan_digest);
        self.prepared_preview_digest = Some(preview_content_digest);
        self.export_state = ExportState::AwaitingConfirmation;
        Ok(())
    }

    /// Confirms a previously prepared plan and issues the single-use approval.
    ///
    /// # Errors
    /// Returns [`Stage8Error::PreviewDigestMismatch`] when the realized plan or preview
    /// differs from the prepared one.
    pub fn confirm_prepared_deliverable_plan(
        &mut self,
        actor: AuthorityContext,
        plan_digest: [u8; 32],
        preview_content_digest: [u8; 32],
        expected_artifacts_digest: [u8; 32],
        issued_at_utc_s: u64,
    ) -> Result<(), Stage8Error> {
        if self.prepared_plan_digest != Some(plan_digest)
            || self.prepared_preview_digest != Some(preview_content_digest)
        {
            return Err(Stage8Error::PreviewDigestMismatch);
        }
        self.prepare_and_confirm_deliverable_plan(
            actor,
            plan_digest,
            preview_content_digest,
            expected_artifacts_digest,
            issued_at_utc_s,
        )?;
        self.prepared_plan_digest = None;
        self.prepared_preview_digest = None;
        Ok(())
    }

    /// Whether the current prepared plan retries a partial publication.
    #[must_use]
    pub const fn prepared_from_partial(&self) -> bool {
        self.prepared_from_partial
    }

    /// Marks a publication as in progress before the first byte is written.
    ///
    /// The pending uncertainty is persisted by the caller so a crash leaves a reconcilable
    /// `ExportPublication` marker instead of an orphaned directory.
    pub fn begin_publication(&mut self, intent_id: u64) {
        self.pending_uncertainty = Some(PendingUncertainty {
            intent_id,
            kind: UncertainOperationKind::ExportPublication,
        });
        self.export_state = ExportState::InterruptedReconciliationRequired;
        self.prepared_from_partial = false;
    }

    /// Prepares an exact deliverable export plan and issues a traced single-use approval (§7 & §8).
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the actor is not the Auditor, the report is not `Validated`, or
    /// another approval is still pending.
    pub fn prepare_and_confirm_deliverable_plan(
        &mut self,
        actor: AuthorityContext,
        plan_digest: [u8; 32],
        preview_content_digest: [u8; 32],
        expected_artifacts_digest: [u8; 32],
        issued_at_utc_s: u64,
    ) -> Result<(), Stage8Error> {
        self.check_ready()?;
        Self::require_auditor(actor)?;
        if !matches!(self.report_state, ReportState::Validated) {
            return Err(Stage8Error::InvalidWorkflowState("REPORT_NOT_VALIDATED"));
        }
        if let Some(approval) = self.approval {
            if !approval.consumed {
                return Err(Stage8Error::InvalidWorkflowState(
                    "APPROVAL_ALREADY_PENDING",
                ));
            }
        }
        self.approval = Some(SingleUseApproval {
            actor_id: 1,
            plan_digest,
            preview_content_digest,
            issued_at_utc_s,
            consumed: false,
        });
        self.expected_published_artifacts_digest = Some(expected_artifacts_digest);
        self.export_state = ExportState::Approved;
        self.step8_state = Step8State::Deliverables;
        Ok(())
    }

    /// Consumes the single-use export approval before any artifact is written.
    ///
    /// The realized content must match the exact approved preview. A consumed approval cannot
    /// be replayed after a failed or partial publication.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the approval is missing/consumed or digests differ.
    pub fn consume_export_approval(
        &mut self,
        actor: AuthorityContext,
        plan_digest: [u8; 32],
        realized_content_digest: [u8; 32],
    ) -> Result<(), Stage8Error> {
        self.check_ready()?;
        Self::require_auditor(actor)?;
        if !matches!(self.report_state, ReportState::Validated) {
            return Err(Stage8Error::InvalidWorkflowState("REPORT_NOT_VALIDATED"));
        }
        let approval = self
            .approval
            .ok_or(Stage8Error::InvalidOrConsumedExportApproval)?;
        if approval.consumed || approval.plan_digest != plan_digest {
            return Err(Stage8Error::InvalidOrConsumedExportApproval);
        }
        if approval.preview_content_digest != realized_content_digest {
            return Err(Stage8Error::PreviewDigestMismatch);
        }
        if let Some(pending) = self.approval.as_mut() {
            pending.consumed = true;
        }
        Ok(())
    }

    /// Verifies an already consumed approval against the observed published artifacts.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the approval is not consumed or the secret is no longer usable.
    pub fn verify_published_publication(
        &mut self,
        actor: AuthorityContext,
        observed_destination_digest: Option<[u8; 32]>,
        uses_ephemeral_secret: bool,
    ) -> Result<ExportState, Stage8Error> {
        if matches!(self.step8_state, Step8State::Closed) {
            return Err(Stage8Error::MissionAlreadyClosedReadOnly);
        }
        if let Some(pending) = self.pending_uncertainty {
            if pending.kind != UncertainOperationKind::ExportPublication {
                return Err(Stage8Error::ReconciliationRequired);
            }
        }
        Self::require_auditor(actor)?;
        if !matches!(self.report_state, ReportState::Validated) {
            return Err(Stage8Error::InvalidWorkflowState("REPORT_NOT_VALIDATED"));
        }
        let approval = self
            .approval
            .ok_or(Stage8Error::InvalidOrConsumedExportApproval)?;
        if !approval.consumed {
            return Err(Stage8Error::InvalidOrConsumedExportApproval);
        }

        let Some(expected) = self.expected_published_artifacts_digest else {
            self.pending_uncertainty = None;
            self.export_state = ExportState::FailedPartialOrUnknown;
            return Ok(self.export_state);
        };
        if observed_destination_digest != Some(expected) {
            self.pending_uncertainty = None;
            self.export_state = ExportState::FailedPartialOrUnknown;
            return Ok(self.export_state);
        }
        self.pending_uncertainty = None;
        if uses_ephemeral_secret
            && self.secret_buffer_destroyed
            && self.expected_published_artifacts_digest == Some(expected)
        {
            return Err(Stage8Error::SecretAlreadyDestroyedNotRecoverableFromB);
        }

        self.export_state = ExportState::PublishedVerified;
        self.mandatory_deliverables_verified = true;
        if uses_ephemeral_secret {
            self.secret_session_active = true;
            self.secret_buffer_destroyed = false;
            self.secret_deadline_mono_ms = None;
            self.secret_created_mono_ms = None;
            self.secret_published_mono_ms = None;
            self.secret_last_activity_mono_ms = None;
            self.secret_end_reason = None;
            self.step8_state = Step8State::SecretRemittancePending;
        } else {
            self.step8_state = Step8State::BackupPending;
        }
        Ok(ExportState::PublishedVerified)
    }

    /// Consumes the approval and verifies written deliverable objects (`GenerateVerifyPublish` §9).
    ///
    /// Invariants:
    /// - Requires the Auditor and a locally `Validated` report.
    /// - Consumes the approval *before* publication (cannot be replayed on failure!).
    /// - The realized content must match the exact approved preview.
    /// - Partial copy or readback mismatch never yields `PublishedVerified`.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if approval is missing/consumed, digests mismatch, or state is `UNKNOWN`.
    pub fn execute_and_verify_publication(
        &mut self,
        actor: AuthorityContext,
        plan_digest: [u8; 32],
        realized_content_digest: [u8; 32],
        observed_destination_digest: Option<[u8; 32]>,
        uses_ephemeral_secret: bool,
    ) -> Result<ExportState, Stage8Error> {
        self.consume_export_approval(actor, plan_digest, realized_content_digest)?;
        self.verify_published_publication(actor, observed_destination_digest, uses_ephemeral_secret)
    }

    /// Marks a publication as interrupted by a supervisor signal (`CATCH interruption` §9).
    ///
    /// No approval is restituted and no artifact is rewritten; the next step is reconciliation.
    pub fn mark_publication_interrupted(&mut self, intent_id: u64) {
        self.export_state = ExportState::InterruptedReconciliationRequired;
        self.pending_uncertainty = Some(PendingUncertainty {
            intent_id,
            kind: UncertainOperationKind::ExportPublication,
        });
        if let Some(approval) = self.approval.as_mut() {
            approval.consumed = true;
        }
        self.secret_session_active = false;
        self.secret_deadline_mono_ms = None;
        self.secret_end_reason = Some(SecretEndReason::PublicationInterrupted);
    }

    /// Starts the ephemeral secret lifecycle at publication time.
    ///
    /// The 600-second remittance window and the 4200-second total lifetime both start here. The
    /// secret is still masked by default; a separate reveal starts the 60-second display window.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if publication is not verified or no secret session is active.
    pub fn begin_export_secret_lifecycle(&mut self, now_mono_ms: u64) -> Result<(), Stage8Error> {
        self.check_ready()?;
        if !self.mandatory_deliverables_verified || !self.secret_session_active {
            return Err(Stage8Error::InvalidWorkflowState(
                "SECRET_SESSION_NOT_ACTIVE",
            ));
        }
        self.secret_created_mono_ms = Some(now_mono_ms);
        self.secret_published_mono_ms = Some(now_mono_ms);
        self.secret_last_activity_mono_ms = Some(now_mono_ms);
        self.secret_end_reason = None;
        Ok(())
    }

    /// Returns the earliest monotonic end bound of the active secret session.
    #[must_use]
    pub fn secret_end_mono_ms(&self) -> Option<u64> {
        let created = self.secret_created_mono_ms?;
        let published = self
            .secret_published_mono_ms
            .unwrap_or(created)
            .saturating_add(EXPORT_SECRET_REMITTANCE_WINDOW_MS);
        let lifetime = created.saturating_add(EXPORT_SECRET_TOTAL_LIFETIME_MS);
        let activity = self
            .secret_last_activity_mono_ms
            .unwrap_or(created)
            .saturating_add(EXPORT_SECRET_INACTIVITY_MS);
        Some(published.min(lifetime).min(activity))
    }

    /// Returns the remaining milliseconds before the session end, if active.
    #[must_use]
    pub fn secret_session_remaining_ms(&self, now_mono_ms: u64) -> Option<u64> {
        self.secret_end_mono_ms()
            .map(|end| end.saturating_sub(now_mono_ms))
    }

    /// Records an explicit user action without extending the current 60-second reveal.
    pub fn note_secret_activity(&mut self, now_mono_ms: u64) {
        if self.secret_session_active {
            self.secret_last_activity_mono_ms = Some(now_mono_ms);
        }
    }

    /// Reveals the ephemeral export secret for at most 60 seconds.
    ///
    /// Repeated calls inside the same 60-second window return the same absolute deadline until the
    /// caller reads and destroys the buffer. After the display deadline, the secret is masked but
    /// the session remains active until the 600-second window, the 4200-second lifetime,
    /// inactivity, or an explicit end event.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the secret was destroyed, publication is not verified, the
    /// lifecycle was not started, or the session already ended.
    pub fn reveal_export_secret(&mut self, now_mono_ms: u64) -> Result<u64, Stage8Error> {
        self.check_ready()?;
        if self.secret_buffer_destroyed {
            return Err(Stage8Error::SecretAlreadyDestroyedNotRecoverableFromB);
        }
        if !self.mandatory_deliverables_verified || !self.secret_session_active {
            return Err(Stage8Error::InvalidWorkflowState(
                "SECRET_SESSION_NOT_ACTIVE",
            ));
        }
        let Some(end) = self.secret_end_mono_ms() else {
            return Err(Stage8Error::InvalidWorkflowState(
                "SECRET_LIFECYCLE_NOT_STARTED",
            ));
        };
        if now_mono_ms >= end {
            let reason = self.secret_end_reason_at();
            self.end_export_secret_session(reason);
            return Err(Stage8Error::SecretSessionExpired);
        }
        self.secret_last_activity_mono_ms = Some(now_mono_ms);
        if let Some(deadline) = self.secret_deadline_mono_ms {
            if now_mono_ms < deadline {
                return Ok(deadline);
            }
        }
        let deadline = now_mono_ms
            .saturating_add(EXPORT_SECRET_REVEAL_WINDOW_MS)
            .min(end);
        self.secret_deadline_mono_ms = Some(deadline);
        Ok(deadline)
    }

    /// Compatibility wrapper for callers that use the historical 60-second API.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] under the same conditions as [`Self::reveal_export_secret`].
    pub fn reveal_export_secret_60s(&mut self, now_mono_ms: u64) -> Result<u64, Stage8Error> {
        self.reveal_export_secret(now_mono_ms)
    }

    /// Advances the secret lifecycle without launching any new operation.
    ///
    /// A 60-second display expiry masks the secret but keeps the session alive. Only the 600-second
    /// window, 4200-second lifetime, inactivity, or an explicit end event destroys the buffer.
    pub fn tick_secret(&mut self, now_mono_ms: u64) -> SecretTick {
        if !self.secret_session_active {
            return SecretTick::None;
        }
        let Some(end) = self.secret_end_mono_ms() else {
            return SecretTick::None;
        };
        if now_mono_ms >= end {
            let reason = self.secret_end_reason_at();
            self.end_export_secret_session(reason);
            return SecretTick::Ended(reason);
        }
        if let Some(deadline) = self.secret_deadline_mono_ms {
            if now_mono_ms >= deadline {
                self.secret_deadline_mono_ms = None;
                return SecretTick::Masked;
            }
        }
        SecretTick::None
    }

    /// Compatibility wrapper: returns `true` when the display was masked or the session ended.
    pub fn mask_secret_on_deadline(&mut self, now_mono_ms: u64) -> bool {
        matches!(
            self.tick_secret(now_mono_ms),
            SecretTick::Masked | SecretTick::Ended(_)
        )
    }

    /// Ends the secret session and destroys the buffer with an explicit reason.
    pub fn end_export_secret_session(&mut self, reason: SecretEndReason) {
        if self.secret_session_active || self.secret_deadline_mono_ms.is_some() {
            self.secret_session_active = false;
            self.secret_buffer_destroyed = true;
            self.secret_deadline_mono_ms = None;
            self.secret_end_reason = Some(reason);
        }
        if self.mandatory_deliverables_verified && self.backup_b_state != BackupBState::Verified {
            self.step8_state = Step8State::BackupPending;
        }
    }

    /// Closes the ephemeral secret session and permanently destroys the secret buffer (§10).
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if state is `UNKNOWN`.
    pub fn close_and_destroy_secret_session(&mut self) -> Result<(), Stage8Error> {
        self.check_ready()?;
        self.end_export_secret_session(SecretEndReason::ClosedByActor);
        Ok(())
    }

    fn secret_end_reason_at(&self) -> SecretEndReason {
        let created = self.secret_created_mono_ms.unwrap_or(0);
        let published = self.secret_published_mono_ms.unwrap_or(created);
        let activity = self.secret_last_activity_mono_ms.unwrap_or(created);
        let window_end = published.saturating_add(EXPORT_SECRET_REMITTANCE_WINDOW_MS);
        let lifetime_end = created.saturating_add(EXPORT_SECRET_TOTAL_LIFETIME_MS);
        let activity_end = activity.saturating_add(EXPORT_SECRET_INACTIVITY_MS);
        let end = window_end.min(lifetime_end).min(activity_end);
        if end == window_end {
            SecretEndReason::RemittanceWindowElapsed
        } else if end == lifetime_end {
            SecretEndReason::TotalLifetimeElapsed
        } else {
            SecretEndReason::InactivityElapsed
        }
    }

    /// Checks the Stage 8 preconditions required before any `Backup B` write.
    ///
    /// Invariant: callers that write to `Clé B` before invoking a guarded transition must call
    /// this first (report validated, deliverables verified, no active secret session).
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if reconciliation is pending or the report/deliverables are not ready.
    pub fn ensure_backup_b_ready(&self) -> Result<(), Stage8Error> {
        self.check_ready()?;
        if self.secret_session_active {
            return Err(Stage8Error::ActiveSecretSessionOrOperationBlocksAction);
        }
        if !matches!(self.report_state, ReportState::Validated)
            || !self.mandatory_deliverables_verified
        {
            return Err(Stage8Error::InvalidWorkflowState(
                "REPORT_AND_DELIVERABLES_REQUIRED_BEFORE_BACKUP_B",
            ));
        }
        Ok(())
    }

    /// Executes and verifies `Backup B` on client support `Clé B` (`PrepareAndRunBackupB` §12).
    ///
    /// Invariants:
    /// - Requires the Auditor and rejects any backup plan that includes the export secret.
    /// - Requires `ReportState::Validated`, `mandatory_deliverables_verified`, and no active secret session.
    /// - A proven failure clears `backup_b_ref` and preserves verified exports.
    /// - An `UNKNOWN` outcome clears `backup_b_ref`, records a `BackupCommit` uncertainty, and blocks closure.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if preconditions fail or the export secret is included.
    pub fn execute_backup_b(
        &mut self,
        actor: AuthorityContext,
        includes_export_secret: bool,
        client_key_b_present: bool,
        outcome: BackupBOutcome,
        environment: EnvironmentMode,
    ) -> Result<BackupBState, Stage8Error> {
        self.check_ready()?;
        Self::require_auditor(actor)?;
        if includes_export_secret {
            return Err(Stage8Error::ExportSecretForbiddenInBackupB);
        }
        self.ensure_backup_b_ready()?;
        if matches!(outcome, BackupBOutcome::Simulated(_)) && environment != EnvironmentMode::Test {
            return Err(Stage8Error::InvalidWorkflowState(
                "BACKUP_B_SIMULATED_PRODUCTION",
            ));
        }
        if !client_key_b_present {
            self.backup_b_ref = None;
            self.backup_b_failure_reason = None;
            self.backup_b_state = BackupBState::PendingClientKey;
            self.step8_state = Step8State::BackupPending;
            return Ok(BackupBState::PendingClientKey);
        }
        match outcome {
            BackupBOutcome::Verified(artifact) => {
                if artifact.kind != aak_ports::ArtifactKind::DeliverablePackage
                    || artifact.len_kb == 0
                    || artifact.revision == 0
                {
                    return Err(Stage8Error::InvalidWorkflowState(
                        "BACKUP_B_INVALID_ARTIFACT",
                    ));
                }
                self.backup_b_ref = Some(artifact);
                self.backup_b_failure_reason = None;
                self.backup_b_state = BackupBState::Verified;
                self.step8_state = Step8State::ClosurePending;
                Ok(BackupBState::Verified)
            }
            BackupBOutcome::Simulated(artifact) => {
                self.backup_b_ref = Some(artifact);
                self.backup_b_failure_reason = None;
                self.backup_b_state = BackupBState::Simulated;
                self.step8_state = Step8State::ClosurePending;
                Ok(BackupBState::Simulated)
            }
            BackupBOutcome::Failed { reason_code } => {
                self.backup_b_ref = None;
                self.backup_b_failure_reason = Some(reason_code);
                self.backup_b_state = BackupBState::Failed;
                self.step8_state = Step8State::BackupPending;
                Ok(BackupBState::Failed)
            }
            BackupBOutcome::Unknown { intent_id } => {
                self.backup_b_ref = None;
                self.backup_b_failure_reason = None;
                self.backup_b_state = BackupBState::Unknown;
                self.pending_uncertainty = Some(PendingUncertainty {
                    intent_id,
                    kind: UncertainOperationKind::BackupCommit,
                });
                self.step8_state = Step8State::BackupPending;
                Ok(BackupBState::Unknown)
            }
        }
    }

    /// Records a blocking security incident that forbids ordinary V1 closure (§13).
    pub const fn record_blocking_security_incident(&mut self) {
        self.blocking_security_incident = true;
    }

    /// Clears a previously recorded blocking security incident after documented arbitration.
    pub const fn clear_blocking_security_incident(&mut self) {
        self.blocking_security_incident = false;
    }

    /// Closes the mission in V1 (`CloseStep8` §13).
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the actor is not the Director, a blocking security incident exists,
    /// report/deliverables/`Backup B` are not verified, a publication outcome is unreconciled, or a
    /// secret session is still active.
    pub fn close_step8(&mut self, actor: AuthorityContext) -> Result<(), Stage8Error> {
        self.close_step8_with_simulated(actor, false)
    }

    /// Closes the limited V1 demonstration with an explicitly `SIMULATED` `Backup B`.
    ///
    /// This never grants a verified-backup claim: the resulting view keeps
    /// [`BackupBState::Simulated`] and the UI/report must display the reserve. It is reserved for
    /// `TEST`/limited V1 closure; production must use [`Self::close_step8`].
    ///
    /// # Errors
    /// Same preconditions as [`Self::close_step8`].
    pub fn close_step8_allow_simulated_backup(
        &mut self,
        actor: AuthorityContext,
        environment: EnvironmentMode,
    ) -> Result<(), Stage8Error> {
        if environment != EnvironmentMode::Test {
            return Err(Stage8Error::InvalidWorkflowState(
                "BACKUP_B_SIMULATED_PRODUCTION",
            ));
        }
        self.close_step8_with_simulated(actor, true)
    }

    fn close_step8_with_simulated(
        &mut self,
        actor: AuthorityContext,
        allow_simulated_backup: bool,
    ) -> Result<(), Stage8Error> {
        self.check_ready()?;
        Self::require_director(actor)?;
        if self.blocking_security_incident {
            return Err(Stage8Error::BlockingSecurityIncident);
        }
        let backup_ok = self.backup_b_state == BackupBState::Verified
            || (allow_simulated_backup && self.backup_b_state == BackupBState::Simulated);
        if !matches!(self.report_state, ReportState::Validated)
            || !self.mandatory_deliverables_verified
            || !backup_ok
        {
            return Err(Stage8Error::InvalidWorkflowState(
                "CLOSURE_PREREQUISITES_INCOMPLETE",
            ));
        }
        if matches!(
            self.export_state,
            ExportState::FailedPartialOrUnknown | ExportState::InterruptedReconciliationRequired
        ) {
            return Err(Stage8Error::InvalidWorkflowState(
                "UNRECONCILED_PUBLICATION_OUTCOME",
            ));
        }
        if self.approval.is_some_and(|approval| !approval.consumed) {
            return Err(Stage8Error::InvalidWorkflowState("PENDING_APPROVAL"));
        }
        if self.secret_session_active {
            return Err(Stage8Error::ActiveSecretSessionOrOperationBlocksAction);
        }
        self.step8_state = Step8State::Closed;
        Ok(())
    }

    /// Reconciles a `Backup B` uncertainty from the store's read-only verification report.
    ///
    /// The caller never supplies an artifact reference: `ResolvedCommitted` carries the reference
    /// recovered from `Clé B`, and `InconsistentBlocked` keeps the mission blocked.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the actor is unauthorized, the pending uncertainty does not match,
    /// the operation is not a `BackupCommit`, or the recovered artifact is invalid.
    pub fn reconcile_backup_from_store(
        &mut self,
        actor: AuthorityContext,
        uncertainty: PendingUncertainty,
        report: ReconciliationReport,
    ) -> Result<ReconcileOutcome, Stage8Error> {
        if matches!(self.step8_state, Step8State::Closed) {
            return Err(Stage8Error::MissionAlreadyClosedReadOnly);
        }
        Self::require_unlocked_session(actor)?;
        if self.pending_uncertainty != Some(uncertainty)
            || uncertainty.kind != UncertainOperationKind::BackupCommit
        {
            return Err(Stage8Error::ReconciliationProofRequired);
        }
        match report {
            ReconciliationReport::ResolvedCommitted { artifact_ref, .. } => {
                if artifact_ref.kind != aak_ports::ArtifactKind::DeliverablePackage
                    || artifact_ref.len_kb == 0
                    || artifact_ref.revision == 0
                {
                    return Err(Stage8Error::InvalidWorkflowState(
                        "BACKUP_B_INVALID_ARTIFACT",
                    ));
                }
                self.backup_b_ref = Some(artifact_ref);
                self.backup_b_failure_reason = None;
                self.backup_b_state = if artifact_ref.origin_tag == OriginTag::Simulated {
                    BackupBState::Simulated
                } else {
                    BackupBState::Verified
                };
                self.pending_uncertainty = None;
                self.step8_state = Step8State::ClosurePending;
                Ok(ReconcileOutcome::ResolvedCommitted)
            }
            ReconciliationReport::ResolvedNoEffect { .. } => {
                self.backup_b_ref = None;
                self.backup_b_failure_reason = Some(1);
                self.backup_b_state = BackupBState::Failed;
                self.pending_uncertainty = None;
                self.step8_state = Step8State::BackupPending;
                Ok(ReconcileOutcome::ResolvedNoEffect)
            }
            ReconciliationReport::InconsistentBlocked => {
                Err(Stage8Error::InvalidWorkflowState("BACKUP_B_INCONSISTENT"))
            }
        }
    }

    /// Reconciles exactly one pending uncertainty without automatic replay (`ReconcileStep8` §11).
    ///
    /// `ExportPublication` is the production path used by the orchestrator (destination readback).
    /// For `BackupCommit`, production uses [`Self::reconcile_backup_from_store`]; the proof argument
    /// is retained for the historical/test API and must not be used as a production shortcut.
    ///
    /// # Errors
    /// Returns [`Stage8Error`] if the actor is unauthorized, the declared uncertainty does not match
    /// the pending one, or the required proof is missing.
    pub fn reconcile_step8(
        &mut self,
        actor: AuthorityContext,
        uncertainty: PendingUncertainty,
        observed_destination_digest: Option<[u8; 32]>,
        proof: Option<ReconciliationProof>,
    ) -> Result<ReconcileOutcome, Stage8Error> {
        if matches!(self.step8_state, Step8State::Closed) {
            return Err(Stage8Error::MissionAlreadyClosedReadOnly);
        }
        Self::require_unlocked_session(actor)?;
        if self.pending_uncertainty != Some(uncertainty) {
            return Err(Stage8Error::ReconciliationProofRequired);
        }
        if uncertainty.kind == UncertainOperationKind::ExportPublication {
            if !matches!(
                self.export_state,
                ExportState::InterruptedReconciliationRequired
            ) {
                return Err(Stage8Error::ReconciliationProofRequired);
            }
            let exact_match = self
                .expected_published_artifacts_digest
                .is_some_and(|expected| observed_destination_digest == Some(expected));
            if exact_match {
                self.export_state = ExportState::PublishedVerified;
                self.mandatory_deliverables_verified = true;
                self.pending_uncertainty = None;
                if self.secret_session_active {
                    self.step8_state = Step8State::SecretRemittancePending;
                } else {
                    self.step8_state = Step8State::BackupPending;
                }
                return Ok(ReconcileOutcome::PublicationVerified);
            }
            self.export_state = ExportState::FailedPartialOrUnknown;
            self.pending_uncertainty = None;
            if let Some(approval) = self.approval.as_mut() {
                approval.consumed = true;
            }
            self.step8_state = Step8State::Deliverables;
            return Ok(ReconcileOutcome::PublicationPartialOrMissing);
        }

        let Some(proof) = proof else {
            return Err(Stage8Error::ReconciliationProofRequired);
        };
        let artifact = match &proof {
            ReconciliationProof::CommittedRecord { artifact }
            | ReconciliationProof::NoEffectProven { artifact } => artifact,
        };
        if artifact.sha256 == [0u8; 32] || artifact.revision == 0 || artifact.len_kb == 0 {
            return Err(Stage8Error::ReconciliationProofRequired);
        }
        self.pending_uncertainty = None;
        Ok(match proof {
            ReconciliationProof::CommittedRecord { .. } => ReconcileOutcome::ResolvedCommitted,
            ReconciliationProof::NoEffectProven { .. } => ReconcileOutcome::ResolvedNoEffect,
        })
    }
}

#[cfg(test)]
#[path = "stage8_report_and_closure_tests.rs"]
mod tests;
