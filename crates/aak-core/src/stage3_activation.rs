//! Stage 3 — Activation and mission resume deterministic state machine (`E3-01` to `E3-06`).
//!
//! Enforces decisions `Q-013` through `Q-019` and `PG-030` from `docs/AAK_Etape_3_Activation_Pseudocode_et_Verification.md`:
//! - Single current prepared mission on `Clé A` (`0` or `> 1` blocks nominal entry).
//! - `DocuSign Envelope ID` normalization strips only outer ASCII `U+0020` spaces and folds ASCII case.
//! - Initial activation is unique; concurrency (`AlreadyConfirmed`) routes to existing mission resume.
//! - Once the Director code is `PresentVerified`, `Envelope ID` never bypasses authentication.

use aak_ports::{
    ArtifactRef, AuditId, AuthorityContext, CommitOutcome, CredentialPresence, EnvironmentMode,
    EvidenceOrigin, OperationalKeyAId, QualifiedTimestamp, ReconciliationReport, Revision,
    TimeConfidence,
};

/// Result of comparing a user-supplied `Envelope ID` against the mission's expected reference (`E3-03`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnvelopeComparison {
    /// Both references match after outer `U+0020` trimming and ASCII case-folding.
    Match,
    /// Supplied reference is non-empty after trimming but does not match expected.
    Mismatch,
    /// Supplied reference is empty (or contains only ASCII `U+0020` spaces).
    InputRequired,
    /// Expected reference on the prepared mission is empty after trimming.
    ConfigurationError,
}

/// Normalizes and compares `supplied` and `expected` DocuSign Envelope IDs (`Q-014`, `Q-015`).
///
/// Rules (`E3-03`):
/// - Strips only leading and trailing ASCII `U+0020` (`b' '`).
/// - Ignores ASCII uppercase/lowercase differences (`A..=Z` folded to `a..=z`).
/// - Never strips tabs (`\t`), newlines, non-breaking spaces, or internal spaces.
/// - Never alters dashes, punctuation, or non-ASCII characters.
#[must_use]
pub fn compare_envelope_id(supplied: &str, expected: &str) -> EnvelopeComparison {
    let exp_trimmed = trim_ascii_u0020(expected.as_bytes());
    if exp_trimmed.is_empty() {
        return EnvelopeComparison::ConfigurationError;
    }
    let sup_trimmed = trim_ascii_u0020(supplied.as_bytes());
    if sup_trimmed.is_empty() {
        return EnvelopeComparison::InputRequired;
    }
    if sup_trimmed.eq_ignore_ascii_case(exp_trimmed) {
        EnvelopeComparison::Match
    } else {
        EnvelopeComparison::Mismatch
    }
}

const fn trim_ascii_u0020(mut bytes: &[u8]) -> &[u8] {
    while let [b' ', rest @ ..] = bytes {
        bytes = rest;
    }
    while let [rest @ .., b' '] = bytes {
        bytes = rest;
    }
    bytes
}

/// Prepared mission descriptor read from `Clé A` (`E3-02`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PreparedMissionDescriptor<'a> {
    /// Mission identifier (`audit_id`).
    pub audit_id: AuditId,
    /// Bound operational key identifier (`operational_key_A_id`).
    pub operational_key_a_id: OperationalKeyAId,
    /// Expected DocuSign Envelope ID reference.
    pub envelope_id_expected: &'a str,
    /// Verified revision of the mission package.
    pub verified_revision: Revision,
    /// Whether the mission package cryptographic integrity check succeeded.
    pub integrity_verified: bool,
    /// Whether all mandatory display/organization metadata fields are present.
    pub mandatory_fields_present: bool,
}

/// Explicit blocking reasons for Stage 3 (`E3-01`..`E3-06`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage3BlockReason {
    /// Boot or application/key integrity check failed (`BOOT_NOT_ESTABLISHED`).
    BootNotEstablished,
    /// Zero prepared missions found on `Clé A` (`NO_PREPARED_MISSION`).
    NoPreparedMission,
    /// More than one current mission found on `Clé A` (`MULTIPLE_CURRENT_MISSIONS`).
    MultipleCurrentMissions,
    /// Mission package integrity not verified (`MISSION_NOT_VERIFIED`).
    MissionNotVerified,
    /// Mandatory mission field missing (`MISSION_INCOMPLETE`).
    MissionIncomplete,
    /// Mission is bound to a different operational key `A` (`MISSION_KEY_MISMATCH`).
    MissionKeyMismatch,
    /// Activation state on `Clé A` is corrupted (`ACTIVATION_STATE_INCONSISTENT`).
    ActivationStateInconsistent,
    /// Initial or existing entry right check was denied or simulated in production.
    EntryRightNotEstablished,
    /// Expected `Envelope ID` in the mission package is invalid (`CONTRACT_REFERENCE_INVALID`).
    ContractReferenceInvalid,
    /// Offline activation timestamp provenance is incomplete (`ACTIVATION_TIME_PROVENANCE_INCOMPLETE`).
    ActivationTimeProvenanceIncomplete,
    /// Pre-write guard revalidation failed before commit (`PREWRITE_REVALIDATION_FAILED`).
    PrewriteRevalidationFailed,
    /// Storage returned `NO_EFFECT` when attempting initial activation (`ACTIVATION_NOT_RECORDED`).
    ActivationNotRecorded,
    /// Activation succeeded on disk, but post-write guard revoked entry (`ACTIVATED_BUT_ENTRY_NO_LONGER_ALLOWED`).
    ActivatedButEntryNoLongerAllowed,
    /// Existing activation record does not match the current mission or `Clé A`.
    ExistingActivationMismatch,
    /// Pre-code bootstrap resume attempted when mission is already past onboarding (`BOOTSTRAP_STATE_INCONSISTENT`).
    BootstrapStateInconsistent,
    /// Existing Director/Auditor authentication failed or delegation is invalid.
    ExistingAuthenticationNotEstablished,
    /// Operational key `A` was removed during input or write (`KEY_REMOVED`).
    KeyRemoved,
}

/// Selects the unique prepared mission on `Clé A` (`E3-02` `SelectPreparedMission`).
///
/// # Errors
/// Returns [`Stage3BlockReason`] if 0 or >1 missions exist, integrity fails, or `key_a_id` mismatches.
pub fn select_prepared_mission<'a>(
    missions: &[PreparedMissionDescriptor<'a>],
    key_a_id: OperationalKeyAId,
) -> Result<PreparedMissionDescriptor<'a>, Stage3BlockReason> {
    let m = match missions {
        [] => return Err(Stage3BlockReason::NoPreparedMission),
        [single] => *single,
        _ => return Err(Stage3BlockReason::MultipleCurrentMissions),
    };
    if !m.integrity_verified {
        return Err(Stage3BlockReason::MissionNotVerified);
    }
    if !m.mandatory_fields_present {
        return Err(Stage3BlockReason::MissionIncomplete);
    }
    if m.operational_key_a_id != key_a_id {
        return Err(Stage3BlockReason::MissionKeyMismatch);
    }
    if compare_envelope_id("probe", m.envelope_id_expected)
        == EnvelopeComparison::ConfigurationError
    {
        return Err(Stage3BlockReason::ContractReferenceInvalid);
    }
    Ok(m)
}

/// Authoritative activation state read from `Clé A` (`ExistingState.activation_state`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActivationState {
    /// Verified first-use state (`NEVER_ACTIVATED`).
    NeverActivated,
    /// Mission was already activated (`ACTIVATED`).
    Activated {
        /// Mission ID recorded in the existing activation.
        recorded_audit_id: AuditId,
        /// Key ID recorded in the existing activation.
        recorded_key_a_id: OperationalKeyAId,
        /// Durable confirmation reference of the initial activation.
        activation_ref: ArtifactRef,
    },
    /// Previous write was interrupted (`UNCERTAIN` -> requires reconciliation).
    Uncertain,
    /// Corrupted activation state (`INCONSISTENT`).
    Inconsistent,
}

/// Target route authorized upon leaving Stage 3 (`EntryResult.target_optional`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage3ResumeTarget {
    /// Stage 4 Presentation (`PRESENTATION`).
    Presentation,
    /// Stage 5 Declarations (`DECLARATIONS`).
    Declarations,
    /// Stage 6 Network Audit (`NETWORK_PHASE`).
    NetworkPhase,
    /// Stage 7 Host Audit (`HOST_PHASE`).
    HostPhase,
    /// Stage 8 Report & Finalization (`REPORT_PHASE`).
    ReportPhase,
}

impl Stage3ResumeTarget {
    /// Returns `true` if this target is reachable under pre-code `BOOTSTRAP_RESUME` (`E3-05`).
    #[must_use]
    pub const fn is_unfinished_onboarding(self) -> bool {
        matches!(self, Self::Presentation | Self::Declarations)
    }
}

/// Entry mode granted upon completing Stage 3 (`EntryResult.entry_mode_optional`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage3EntryMode {
    /// First-time activation (`INITIAL_SETUP`, restricted to `ONBOARDING_ONLY`).
    InitialSetup,
    /// Pre-code resume via `Envelope ID` (`BOOTSTRAP_RESUME`, restricted to `ONBOARDING_ONLY`).
    BootstrapResume,
    /// Authenticated Director resume (`DIRECTOR_RESUME`).
    DirectorResume,
    /// Authenticated Auditor resume (`AUDITOR_RESUME`).
    AuditorResume,
}

/// Outcome of Stage 3 orchestration (`EntryResult`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage3Outcome {
    /// Session ready to enter the target stage with bounded authority.
    Ready {
        /// Mission identifier.
        audit_id: AuditId,
        /// Verified activation reference on `Clé A`.
        activation_ref: ArtifactRef,
        /// Granted entry mode.
        entry_mode: Stage3EntryMode,
        /// Authorized navigation target.
        target: Stage3ResumeTarget,
        /// Granted authority context (`BootstrapOnboardingOnly`, `Director`, or `Auditor`).
        authority: AuthorityContext,
    },
    /// Waiting for user input or retry on `Envelope ID` mismatch (`WAIT_INPUT`).
    WaitInput {
        /// Field error code (`InputRequired` vs `Mismatch`).
        comparison: EnvelopeComparison,
    },
    /// User cancelled the activation prompt (`CANCELLED`).
    Cancelled,
    /// Indeterminate state requiring reconciliation before any new write (`RECOVERY_REQUIRED`).
    RecoveryRequired,
    /// Entry blocked due to a failed security or integrity guard (`BLOCKED`).
    Blocked(Stage3BlockReason),
}

/// Snapshot of existing mission state passed to Stage 3 (`ExistingState`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stage3ExistingState {
    /// Mission identifier of the state record.
    pub audit_id: AuditId,
    /// Whether the state record's integrity check passed.
    pub state_integrity_verified: bool,
    /// Current activation state.
    pub activation_state: ActivationState,
    /// Presence state of the Director credential (`ABSENT` | `PRESENT` | `UNKNOWN`).
    pub director_credential: CredentialPresence,
    /// Saved resume target on `Clé A`.
    pub saved_resume_target: Stage3ResumeTarget,
}

/// Inputs required to evaluate initial activation (`E3-01` / `E3-04`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InitialActivationEvaluation<'a> {
    /// Current environment mode (`Production` vs `Test`).
    pub environment: EnvironmentMode,
    /// Boot and key integrity check origin (`None` if denied/unavailable).
    pub boot_origin: Option<EvidenceOrigin>,
    /// Right check origin (`None` if denied/unavailable).
    pub right_origin: Option<EvidenceOrigin>,
    /// Supplied `Envelope ID` string (`None` if user cancelled).
    pub supplied_envelope_id: Option<&'a str>,
    /// Qualified offline timestamp observation (`None` if incomplete).
    pub time_observation: Option<QualifiedTimestamp>,
    /// Whether pre-write guard revalidation succeeded right before storage write.
    pub prewrite_guards_ok: bool,
    /// Whether post-write entry guard is still valid after storage commit.
    pub postwrite_entry_still_allowed: bool,
    /// Outcome of the transactional activation write on `Clé A`.
    pub storage_outcome: CommitOutcome<ArtifactRef>,
}

/// Evaluates Stage 3 entry and initial activation (`E3-01`, `E3-04`, `E3-05`).
#[must_use]
pub fn evaluate_stage3_entry(
    mission: &PreparedMissionDescriptor<'_>,
    existing: &Stage3ExistingState,
    eval: &InitialActivationEvaluation<'_>,
    authenticated_actor: Option<AuthorityContext>,
) -> Stage3Outcome {
    let Some(boot_orig) = eval.boot_origin else {
        return Stage3Outcome::Blocked(Stage3BlockReason::BootNotEstablished);
    };
    if !boot_orig.is_allowed_in(eval.environment) {
        return Stage3Outcome::Blocked(Stage3BlockReason::BootNotEstablished);
    }
    if !existing.state_integrity_verified || existing.audit_id != mission.audit_id {
        return Stage3Outcome::RecoveryRequired;
    }

    match existing.activation_state {
        ActivationState::Uncertain => Stage3Outcome::RecoveryRequired,
        ActivationState::Inconsistent => {
            Stage3Outcome::Blocked(Stage3BlockReason::ActivationStateInconsistent)
        }
        ActivationState::Activated {
            recorded_audit_id,
            recorded_key_a_id,
            activation_ref,
        } => resume_existing_mission(
            mission,
            existing,
            recorded_audit_id,
            recorded_key_a_id,
            activation_ref,
            eval,
            authenticated_actor,
        ),
        ActivationState::NeverActivated => {
            evaluate_first_activation(mission, existing, eval, authenticated_actor)
        }
    }
}

fn evaluate_first_activation(
    mission: &PreparedMissionDescriptor<'_>,
    existing: &Stage3ExistingState,
    eval: &InitialActivationEvaluation<'_>,
    authenticated_actor: Option<AuthorityContext>,
) -> Stage3Outcome {
    let Some(right_orig) = eval.right_origin else {
        return Stage3Outcome::Blocked(Stage3BlockReason::EntryRightNotEstablished);
    };
    if !right_orig.is_allowed_in(eval.environment) {
        return Stage3Outcome::Blocked(Stage3BlockReason::EntryRightNotEstablished);
    }
    let Some(supplied) = eval.supplied_envelope_id else {
        return Stage3Outcome::Cancelled;
    };
    match compare_envelope_id(supplied, mission.envelope_id_expected) {
        EnvelopeComparison::Match => {}
        EnvelopeComparison::ConfigurationError => {
            return Stage3Outcome::Blocked(Stage3BlockReason::ContractReferenceInvalid)
        }
        other => return Stage3Outcome::WaitInput { comparison: other },
    }
    let Some(ts) = eval.time_observation else {
        return Stage3Outcome::Blocked(Stage3BlockReason::ActivationTimeProvenanceIncomplete);
    };
    if !ts.origin.is_allowed_in(eval.environment) {
        return Stage3Outcome::Blocked(Stage3BlockReason::ActivationTimeProvenanceIncomplete);
    }
    if eval.environment == EnvironmentMode::Production
        && !matches!(
            ts.confidence,
            TimeConfidence::LocalAnchored | TimeConfidence::AuthenticatedHardware
        )
    {
        return Stage3Outcome::Blocked(Stage3BlockReason::ActivationTimeProvenanceIncomplete);
    }
    if !eval.prewrite_guards_ok {
        return Stage3Outcome::Blocked(Stage3BlockReason::PrewriteRevalidationFailed);
    }

    match eval.storage_outcome {
        CommitOutcome::Confirmed {
            value: activation_ref,
            ..
        } => {
            if !eval.postwrite_entry_still_allowed {
                return Stage3Outcome::Blocked(Stage3BlockReason::ActivatedButEntryNoLongerAllowed);
            }
            Stage3Outcome::Ready {
                audit_id: mission.audit_id,
                activation_ref,
                entry_mode: Stage3EntryMode::InitialSetup,
                target: Stage3ResumeTarget::Presentation,
                authority: AuthorityContext::BootstrapOnboardingOnly,
            }
        }
        CommitOutcome::AlreadyConfirmed {
            value: activation_ref,
            ..
        } => resume_existing_mission(
            mission,
            existing,
            mission.audit_id,
            mission.operational_key_a_id,
            activation_ref,
            eval,
            authenticated_actor,
        ),
        CommitOutcome::NoEffect { .. } => {
            Stage3Outcome::Blocked(Stage3BlockReason::ActivationNotRecorded)
        }
        CommitOutcome::Unknown { .. } | CommitOutcome::Conflict { .. } => {
            Stage3Outcome::RecoveryRequired
        }
    }
}

fn resume_existing_mission(
    mission: &PreparedMissionDescriptor<'_>,
    existing: &Stage3ExistingState,
    recorded_audit_id: AuditId,
    recorded_key_a_id: OperationalKeyAId,
    activation_ref: ArtifactRef,
    eval: &InitialActivationEvaluation<'_>,
    authenticated_actor: Option<AuthorityContext>,
) -> Stage3Outcome {
    if recorded_audit_id != mission.audit_id || recorded_key_a_id != mission.operational_key_a_id {
        return Stage3Outcome::Blocked(Stage3BlockReason::ExistingActivationMismatch);
    }
    let Some(right_orig) = eval.right_origin else {
        return Stage3Outcome::Blocked(Stage3BlockReason::EntryRightNotEstablished);
    };
    if !right_orig.is_allowed_in(eval.environment) || !eval.postwrite_entry_still_allowed {
        return Stage3Outcome::Blocked(Stage3BlockReason::EntryRightNotEstablished);
    }

    match existing.director_credential {
        CredentialPresence::AbsentVerified => {
            if !existing.saved_resume_target.is_unfinished_onboarding() {
                return Stage3Outcome::Blocked(Stage3BlockReason::BootstrapStateInconsistent);
            }
            let Some(supplied) = eval.supplied_envelope_id else {
                return Stage3Outcome::Cancelled;
            };
            match compare_envelope_id(supplied, mission.envelope_id_expected) {
                EnvelopeComparison::Match => Stage3Outcome::Ready {
                    audit_id: mission.audit_id,
                    activation_ref,
                    entry_mode: Stage3EntryMode::BootstrapResume,
                    target: existing.saved_resume_target,
                    authority: AuthorityContext::BootstrapOnboardingOnly,
                },
                EnvelopeComparison::ConfigurationError => {
                    Stage3Outcome::Blocked(Stage3BlockReason::ContractReferenceInvalid)
                }
                other => Stage3Outcome::WaitInput { comparison: other },
            }
        }
        CredentialPresence::PresentVerified => match authenticated_actor {
            Some(AuthorityContext::Director { auth_revision }) => Stage3Outcome::Ready {
                audit_id: mission.audit_id,
                activation_ref,
                entry_mode: Stage3EntryMode::DirectorResume,
                target: existing.saved_resume_target,
                authority: AuthorityContext::Director { auth_revision },
            },
            Some(AuthorityContext::Auditor { epoch, scope_bound }) => Stage3Outcome::Ready {
                audit_id: mission.audit_id,
                activation_ref,
                entry_mode: Stage3EntryMode::AuditorResume,
                target: existing.saved_resume_target,
                authority: AuthorityContext::Auditor { epoch, scope_bound },
            },
            _ => Stage3Outcome::Blocked(Stage3BlockReason::ExistingAuthenticationNotEstablished),
        },
        CredentialPresence::BlockedThreeStrikes | CredentialPresence::ExpiredOrRevoked => {
            Stage3Outcome::Blocked(Stage3BlockReason::ExistingAuthenticationNotEstablished)
        }
        CredentialPresence::Unknown => Stage3Outcome::RecoveryRequired,
    }
}

/// Resolves Stage 3 reconciliation without automatic replay (`E3-06` `ReconcileStage3`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage3ReconcileNextStep {
    /// Activation was durable on disk; restart entry along the existing-mission resume branch.
    RestartWithVerifiedExistingState(ArtifactRef),
    /// Activation write had no effect; initial activation may restart with fresh controls.
    RestartInitialEntryWithFreshControls,
    /// Storage is corrupted; block entry.
    BlockedInconsistent,
}

/// Maps a [`ReconciliationReport`] to the Stage 3 recovery route (`E3-06`).
#[must_use]
pub const fn reconcile_stage3(report: ReconciliationReport) -> Stage3ReconcileNextStep {
    match report {
        ReconciliationReport::ResolvedCommitted { artifact_ref, .. } => {
            Stage3ReconcileNextStep::RestartWithVerifiedExistingState(artifact_ref)
        }
        ReconciliationReport::ResolvedNoEffect { .. } => {
            Stage3ReconcileNextStep::RestartInitialEntryWithFreshControls
        }
        ReconciliationReport::InconsistentBlocked => Stage3ReconcileNextStep::BlockedInconsistent,
    }
}
