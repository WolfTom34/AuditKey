//! AAK E7 / CV1-G — deletion plan and deletion record.
//!
//! The model never claims absolute erasure. A simulated purge is explicitly `Simulated`; only an
//! independently verified execution can be `Confirmed`. Experimentation data is never retained
//! behind an acceptance-evidence exception.

use serde::{Deserialize, Serialize};

/// One location covered by a deletion plan.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletionLocation {
    /// Support label (`KEY_A`, `KEY_B`, `HOST`, `UI_LOG`).
    pub support: String,
    /// Path or logical location.
    pub path: String,
    /// Optional SHA-256 of the content to delete.
    pub sha256: Option<[u8; 32]>,
    /// Optional size in bytes.
    pub size_bytes: Option<u64>,
    /// Whether the location is actually under the operator's control.
    pub controlled: bool,
}

/// Deletion plan bound to one experimentation campaign.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletionPlan {
    /// Campaign identifier.
    pub campaign_id: [u8; 16],
    /// Creation timestamp.
    pub created_at_utc_s: u64,
    /// Whether the plan covers experimentation data.
    pub includes_experimentation_data: bool,
    /// Whether an acceptance-evidence exception is requested.
    pub acceptance_evidence_exception: bool,
    /// Covered locations.
    pub locations: Vec<DeletionLocation>,
}

/// Deletion outcome. `Unknown` is never a success.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeletionOutcome {
    /// Simulated purge only; no erasure claimed.
    Simulated = 1,
    /// Execution and independent verification confirmed.
    Confirmed = 2,
    /// Outcome uncertain; reconciliation required.
    Unknown = 3,
    /// Conflicting observations.
    Conflict = 4,
}

impl DeletionOutcome {}

/// Deletion record.
#[non_exhaustive]
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletionRecord {
    /// SHA-256 of the approved plan.
    pub plan_digest: [u8; 32],
    /// Actor code (`1 = Auditor`, `2 = Director`).
    pub actor: u8,
    /// Execution timestamp.
    pub executed_at_utc_s: u64,
    /// Outcome.
    pub outcome: DeletionOutcome,
    /// Locations verified absent/unchanged.
    pub verified_locations: Vec<String>,
}

/// Deletion plan/record error.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeletionError {
    /// No location is covered.
    EmptyPlan,
    /// Acceptance evidence cannot shield experimentation data.
    AcceptanceExceptionForbidden,
    /// A location is outside the operator's control.
    UncontrolledLocation,
    /// The record references a different plan.
    PlanMismatch,
    /// An uncertain outcome was presented as success.
    UnknownNotSuccess,
}

impl DeletionError {
    /// Stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::EmptyPlan => "DELETION_PLAN_EMPTY",
            Self::AcceptanceExceptionForbidden => "DELETION_ACCEPTANCE_EXCEPTION_FORBIDDEN",
            Self::UncontrolledLocation => "DELETION_LOCATION_UNCONTROLLED",
            Self::PlanMismatch => "DELETION_PLAN_MISMATCH",
            Self::UnknownNotSuccess => "DELETION_UNKNOWN_NOT_SUCCESS",
        }
    }
}

impl DeletionPlan {
    /// Validates the plan before approval.
    ///
    /// # Errors
    /// Returns [`DeletionError`] for an empty, uncontrolled, or forbidden plan.
    pub fn validate(&self) -> Result<(), DeletionError> {
        if self.locations.is_empty() {
            return Err(DeletionError::EmptyPlan);
        }
        if self.acceptance_evidence_exception && self.includes_experimentation_data {
            return Err(DeletionError::AcceptanceExceptionForbidden);
        }
        if self.locations.iter().any(|location| !location.controlled) {
            return Err(DeletionError::UncontrolledLocation);
        }
        Ok(())
    }

    /// Canonical digest of the plan.
    ///
    /// # Errors
    /// Returns [`DeletionError`] if serialization fails.
    pub fn digest(&self) -> Result<[u8; 32], DeletionError> {
        let bytes = serde_json::to_vec(self).map_err(|_| DeletionError::PlanMismatch)?;
        Ok(aak_ports::sha256_digest(&bytes))
    }
}

impl DeletionRecord {
    /// Builds a simulated record. It never claims success.
    ///
    /// # Errors
    /// Returns [`DeletionError`] if the plan digest does not match.
    pub fn simulated(
        plan: &DeletionPlan,
        actor: u8,
        executed_at_utc_s: u64,
        verified_locations: Vec<String>,
    ) -> Result<Self, DeletionError> {
        plan.validate()?;
        let plan_digest = plan.digest()?;
        Ok(Self {
            plan_digest,
            actor,
            executed_at_utc_s,
            outcome: DeletionOutcome::Simulated,
            verified_locations,
        })
    }

    /// Builds a confirmed record only when every planned location has an independent
    /// verification receipt.
    ///
    /// # Errors
    /// Returns [`DeletionError`] if the plan is invalid, the plan digest fails, or the verified
    /// locations do not exactly match the planned locations.
    pub fn confirmed(
        plan: &DeletionPlan,
        actor: u8,
        executed_at_utc_s: u64,
        verified_locations: Vec<String>,
    ) -> Result<Self, DeletionError> {
        plan.validate()?;
        let plan_digest = plan.digest()?;
        let planned: std::collections::BTreeSet<&str> = plan
            .locations
            .iter()
            .map(|location| location.path.as_str())
            .collect();
        let verified: std::collections::BTreeSet<&str> =
            verified_locations.iter().map(String::as_str).collect();
        if planned != verified {
            return Err(DeletionError::PlanMismatch);
        }
        Ok(Self {
            plan_digest,
            actor,
            executed_at_utc_s,
            outcome: DeletionOutcome::Confirmed,
            verified_locations,
        })
    }

    /// Builds an `Unknown` record for an interrupted/uncertain purge. It is never a success.
    ///
    /// # Errors
    /// Returns [`DeletionError`] if the plan is invalid or its digest fails.
    pub fn unknown(
        plan: &DeletionPlan,
        actor: u8,
        executed_at_utc_s: u64,
    ) -> Result<Self, DeletionError> {
        plan.validate()?;
        Ok(Self {
            plan_digest: plan.digest()?,
            actor,
            executed_at_utc_s,
            outcome: DeletionOutcome::Unknown,
            verified_locations: Vec::new(),
        })
    }

    /// Returns success only for a confirmed execution.
    ///
    /// # Errors
    /// Returns [`DeletionError::UnknownNotSuccess`] for `Unknown`/`Conflict`.
    pub fn success(&self) -> Result<bool, DeletionError> {
        match self.outcome {
            DeletionOutcome::Confirmed => Ok(true),
            DeletionOutcome::Simulated => Ok(false),
            DeletionOutcome::Unknown | DeletionOutcome::Conflict => {
                Err(DeletionError::UnknownNotSuccess)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> DeletionPlan {
        DeletionPlan {
            campaign_id: [0x11; 16],
            created_at_utc_s: 1_700_000_000,
            includes_experimentation_data: true,
            acceptance_evidence_exception: false,
            locations: vec![
                DeletionLocation {
                    support: "KEY_A".into(),
                    path: "mission/".into(),
                    sha256: None,
                    size_bytes: Some(4096),
                    controlled: true,
                },
                DeletionLocation {
                    support: "KEY_B".into(),
                    path: "backup/".into(),
                    sha256: Some([0x22; 32]),
                    size_bytes: None,
                    controlled: true,
                },
            ],
        }
    }

    #[test]
    fn plan_covers_all_locations_and_rejects_acceptance_exception_for_experimentation() {
        assert!(plan().validate().is_ok());
        let mut forbidden = plan();
        forbidden.acceptance_evidence_exception = true;
        assert_eq!(
            forbidden.validate(),
            Err(DeletionError::AcceptanceExceptionForbidden)
        );
    }

    #[test]
    fn empty_or_uncontrolled_plans_are_refused() {
        let mut empty = plan();
        empty.locations.clear();
        assert_eq!(empty.validate(), Err(DeletionError::EmptyPlan));

        let mut uncontrolled = plan();
        uncontrolled.locations[0].controlled = false;
        assert_eq!(
            uncontrolled.validate(),
            Err(DeletionError::UncontrolledLocation)
        );
    }

    #[test]
    fn confirmed_requires_an_exact_verified_location_set() {
        let plan = plan();
        assert_eq!(
            DeletionRecord::confirmed(&plan, 2, 1_700_000_100, vec!["mission/".into()]),
            Err(DeletionError::PlanMismatch)
        );
        let record = DeletionRecord::confirmed(
            &plan,
            2,
            1_700_000_100,
            vec!["mission/".into(), "backup/".into()],
        )
        .expect("confirmed");
        assert_eq!(record.outcome, DeletionOutcome::Confirmed);
        assert_eq!(record.success(), Ok(true));
    }

    #[test]
    fn simulated_record_never_claims_success_and_unknown_is_explicit() {
        let plan = plan();
        let record = DeletionRecord::simulated(&plan, 2, 1_700_000_100, vec!["mission/".into()])
            .expect("record");
        assert_eq!(record.outcome, DeletionOutcome::Simulated);
        assert_eq!(record.success(), Ok(false));

        let mut unknown = record.clone();
        unknown.outcome = DeletionOutcome::Unknown;
        assert_eq!(unknown.success(), Err(DeletionError::UnknownNotSuccess));
    }
}
