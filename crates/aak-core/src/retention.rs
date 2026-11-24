//! G-06 retention policy for validated/unvalidated dossiers.
//!
//! Rules:
//! - validated dossier: 12 calendar months after final validation (Q8/OPEN-RETENTION-12M);
//! - unvalidated dossier: 12 calendar months after last activity (Q8/G-06);
//! - acceptance-evidence exception: only an unvalidated **product** dossier, without
//!   experimentation data (OD-10) — it requires manual review, no invented duration;
//! - experimentation data is never retained after the campaign ends (Q7).
//!
//! Purge is simulated only; this module never deletes a file or invents an erasure guarantee.

use crate::calendar::add_calendar_months_utc;

/// Retention window for validated/unvalidated dossiers (calendar months).
pub const RETENTION_MONTHS: u32 = 12;

/// Dossier category.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DossierKind {
    /// Product/reception dossier.
    Product,
    /// Experimentation/laboratory dossier.
    Experimentation,
    /// Other dossier.
    Other,
}

/// Inputs for one retention evaluation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DossierRetentionInput {
    /// Dossier category.
    pub kind: DossierKind,
    /// Whether the report/dossier was finally validated.
    pub validated: bool,
    /// Validation timestamp when `validated == true`.
    pub validated_at_utc_s: Option<u64>,
    /// Last activity timestamp.
    pub last_activity_utc_s: u64,
    /// Whether acceptance evidence is present.
    pub contains_acceptance_evidence: bool,
    /// Whether experimentation data is present.
    pub contains_experimentation_data: bool,
    /// Whether the experimentation campaign is ended.
    pub campaign_ended: bool,
}

/// Basis of a retention deadline.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RetentionBasis {
    /// Validation timestamp.
    ValidatedAt,
    /// Last activity timestamp.
    LastActivity,
}

/// Retention action for one dossier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RetentionAction {
    /// Keep the dossier until the deadline.
    Retain {
        /// Absolute deadline in UTC seconds.
        deadline_utc_s: u64,
        /// Deadline basis.
        basis: RetentionBasis,
    },
    /// Deadline reached; a simulated purge is allowed.
    PurgeDue {
        /// Absolute deadline in UTC seconds.
        deadline_utc_s: u64,
        /// Deadline basis.
        basis: RetentionBasis,
    },
    /// Acceptance-evidence exception: manual review, no automatic deadline invented.
    RetainAcceptanceException,
    /// Experimentation data must be purged after the campaign; no retention exception.
    PurgeExperimentationData,
    /// Missing/inconsistent input (for example validated without a date).
    Inconsistent,
}

/// Simulated purge reason.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PurgeReason {
    /// Retention deadline reached.
    RetentionExpired,
    /// Campaign ended and experimentation data is present.
    ExperimentationCampaignEnded,
}

/// Simulated purge plan (never a real deletion).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PurgePlan {
    /// Reason for the simulated purge.
    pub reason: PurgeReason,
    /// Retention deadline when applicable.
    pub deadline_utc_s: Option<u64>,
    /// Always `true`: this is a simulation, not physical erasure.
    pub simulated: bool,
}

/// Evaluates the retention action for a dossier at `now_utc_s`.
#[must_use]
pub fn evaluate_retention(input: DossierRetentionInput, now_utc_s: u64) -> RetentionAction {
    if input.contains_experimentation_data && input.campaign_ended {
        return RetentionAction::PurgeExperimentationData;
    }
    if input.validated {
        let Some(validated_at) = input.validated_at_utc_s else {
            return RetentionAction::Inconsistent;
        };
        let deadline = add_calendar_months_utc(validated_at, RETENTION_MONTHS);
        return if now_utc_s >= deadline {
            RetentionAction::PurgeDue {
                deadline_utc_s: deadline,
                basis: RetentionBasis::ValidatedAt,
            }
        } else {
            RetentionAction::Retain {
                deadline_utc_s: deadline,
                basis: RetentionBasis::ValidatedAt,
            }
        };
    }

    if input.kind == DossierKind::Product && input.contains_acceptance_evidence {
        return RetentionAction::RetainAcceptanceException;
    }

    let deadline = add_calendar_months_utc(input.last_activity_utc_s, RETENTION_MONTHS);
    if now_utc_s >= deadline {
        RetentionAction::PurgeDue {
            deadline_utc_s: deadline,
            basis: RetentionBasis::LastActivity,
        }
    } else {
        RetentionAction::Retain {
            deadline_utc_s: deadline,
            basis: RetentionBasis::LastActivity,
        }
    }
}

/// Converts a purge action into a simulated purge plan, or `None` when no purge is due.
#[must_use]
pub fn simulate_purge(action: RetentionAction) -> Option<PurgePlan> {
    match action {
        RetentionAction::PurgeDue { deadline_utc_s, .. } => Some(PurgePlan {
            reason: PurgeReason::RetentionExpired,
            deadline_utc_s: Some(deadline_utc_s),
            simulated: true,
        }),
        RetentionAction::PurgeExperimentationData => Some(PurgePlan {
            reason: PurgeReason::ExperimentationCampaignEnded,
            deadline_utc_s: None,
            simulated: true,
        }),
        RetentionAction::Retain { .. }
        | RetentionAction::RetainAcceptanceException
        | RetentionAction::Inconsistent => None,
    }
}
