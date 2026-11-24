//! E7 closure gates and `ClosureRecord`.
//!
//! A demo closure accepts explicit deferred gates (F1, G-08, deletion plan) and records them as
//! reserves. A complete closure requires every gate to be passed with evidence.

use serde::{Deserialize, Serialize};

/// Schema version of the closure record.
pub const CLOSURE_RECORD_SCHEMA_VERSION: u16 = 1;

/// Closure profile.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClosureProfile {
    /// Limited V1 demonstration closure with explicit reserves.
    #[default]
    Demo = 1,
    /// Complete V1 closure; every gate must pass.
    Complete = 2,
}

/// One closure gate.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClosureGate {
    /// Report validated by the Director.
    ReportValidated = 1,
    /// Mandatory deliverables published and verified by readback.
    DeliverablesPublishedVerified = 2,
    /// Export secret buffer destroyed.
    SecretDestroyed = 3,
    /// Backup B verified, or explicitly simulated in demo mode.
    BackupVerified = 4,
    /// No pending uncertainty.
    NoPendingUncertainty = 5,
    /// No blocking security incident.
    NoBlockingIncident = 6,
    /// Capability manifest complete and validated.
    CapabilityManifestComplete = 7,
    /// F1 macOS replay passed.
    F1MacOsPassed = 8,
    /// F1 Windows replay passed.
    F1WindowsPassed = 9,
    /// F2 incident matrix covered.
    F2IncidentsCovered = 10,
    /// F3 feasibility report signed.
    F3BilanSigned = 11,
    /// Retention policy applied.
    RetentionApplied = 12,
    /// Deletion plan recorded.
    DeletionPlanRecorded = 13,
    /// G-08 qualification campaigns executed.
    QualificationComplete = 14,
}

impl ClosureGate {
    /// Every closure gate, in canonical order.
    pub const ALL: [Self; 14] = [
        Self::ReportValidated,
        Self::DeliverablesPublishedVerified,
        Self::SecretDestroyed,
        Self::BackupVerified,
        Self::NoPendingUncertainty,
        Self::NoBlockingIncident,
        Self::CapabilityManifestComplete,
        Self::F1MacOsPassed,
        Self::F1WindowsPassed,
        Self::F2IncidentsCovered,
        Self::F3BilanSigned,
        Self::RetentionApplied,
        Self::DeletionPlanRecorded,
        Self::QualificationComplete,
    ];
}

/// Gate status.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GateStatus {
    /// Passed with evidence.
    Passed = 1,
    /// Passed but with an explicit reserve.
    PassedWithReserve = 2,
    /// Deferred to a later campaign.
    Deferred = 3,
    /// Missing.
    Missing = 4,
    /// Failed.
    Failed = 5,
    /// Not applicable.
    NotApplicable = 6,
}

/// One gate result.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClosureGateResult {
    /// Gate.
    pub gate: ClosureGate,
    /// Status.
    pub status: GateStatus,
    /// Stable detail/reserve code.
    pub detail_code: u16,
}

/// Closure validation failure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClosureError {
    /// A complete closure has a gate that is not passed.
    GateNotPassed(ClosureGate),
    /// A gate appears more than once.
    DuplicateGate(ClosureGate),
    /// A required gate is absent.
    MissingGate(ClosureGate),
    /// No gate at all.
    Empty,
    /// Unsupported schema.
    UnsupportedSchema,
    /// A deferred or reserved gate has no matching reserve code.
    MissingReserve(ClosureGate),
}

impl ClosureError {
    /// Stable workflow code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::GateNotPassed(_) => "CLOSURE_GATE_NOT_PASSED",
            Self::DuplicateGate(_) => "CLOSURE_GATE_DUPLICATE",
            Self::MissingGate(_) => "CLOSURE_GATE_MISSING",
            Self::Empty => "CLOSURE_GATE_EMPTY",
            Self::UnsupportedSchema => "CLOSURE_SCHEMA_UNSUPPORTED",
            Self::MissingReserve(_) => "CLOSURE_RESERVE_MISSING",
        }
    }
}

/// Persisted closure record.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClosureRecord {
    /// Schema version.
    pub schema_version: u16,
    /// Mission identifier.
    pub audit_id: [u8; 16],
    /// Closure timestamp.
    pub closed_at_utc_s: u64,
    /// Closure profile.
    pub profile: ClosureProfile,
    /// Gate results sorted by gate.
    pub gates: Vec<ClosureGateResult>,
    /// Explicit reserve codes.
    pub reserves: Vec<u16>,
    /// Signatory actor code (`1 = Auditor`, `2 = Director`).
    pub signatory: u8,
    /// Retention expiry, if policy supplied it.
    pub retention_expires_utc_s: Option<u64>,
}

impl ClosureRecord {
    /// Builds and validates a closure record.
    ///
    /// # Errors
    /// Returns [`ClosureError`] if gates are empty, duplicated, or a complete profile has a
    /// non-passed gate.
    pub fn new(
        audit_id: [u8; 16],
        closed_at_utc_s: u64,
        profile: ClosureProfile,
        mut gates: Vec<ClosureGateResult>,
        mut reserves: Vec<u16>,
        signatory: u8,
        retention_expires_utc_s: Option<u64>,
    ) -> Result<Self, ClosureError> {
        if gates.is_empty() {
            return Err(ClosureError::Empty);
        }
        gates.sort_unstable_by_key(|gate| gate.gate);
        for pair in gates.windows(2) {
            if pair[0].gate == pair[1].gate {
                return Err(ClosureError::DuplicateGate(pair[0].gate));
            }
        }
        reserves.sort_unstable();
        reserves.dedup();
        let record = Self {
            schema_version: CLOSURE_RECORD_SCHEMA_VERSION,
            audit_id,
            closed_at_utc_s,
            profile,
            gates,
            reserves,
            signatory,
            retention_expires_utc_s,
        };
        record.validate()?;
        Ok(record)
    }

    /// Validates the record against its profile.
    ///
    /// # Errors
    /// Returns [`ClosureError::GateNotPassed`] for a complete closure with a deferred/missing gate.
    pub fn validate(&self) -> Result<(), ClosureError> {
        if self.schema_version != CLOSURE_RECORD_SCHEMA_VERSION {
            return Err(ClosureError::UnsupportedSchema);
        }
        if self.gates.is_empty() {
            return Err(ClosureError::Empty);
        }
        let mut seen = [false; ClosureGate::ALL.len()];
        for gate in &self.gates {
            let index = gate.gate as usize - 1;
            if seen[index] {
                return Err(ClosureError::DuplicateGate(gate.gate));
            }
            seen[index] = true;
        }
        for gate in ClosureGate::ALL {
            if !seen[gate as usize - 1] {
                return Err(ClosureError::MissingGate(gate));
            }
        }
        if self.profile == ClosureProfile::Complete {
            for gate in &self.gates {
                if gate.status != GateStatus::Passed {
                    return Err(ClosureError::GateNotPassed(gate.gate));
                }
            }
        } else {
            for gate in &self.gates {
                if matches!(gate.status, GateStatus::Missing | GateStatus::Failed) {
                    return Err(ClosureError::GateNotPassed(gate.gate));
                }
                if matches!(
                    gate.status,
                    GateStatus::Deferred
                        | GateStatus::PassedWithReserve
                        | GateStatus::NotApplicable
                ) && !self.reserves.contains(&gate.detail_code)
                {
                    return Err(ClosureError::MissingReserve(gate.gate));
                }
            }
        }
        Ok(())
    }

    /// Serializes the record to canonical JSON.
    ///
    /// # Errors
    /// Returns [`ClosureError::UnsupportedSchema`] if serialization fails.
    pub fn to_json(&self) -> Result<Vec<u8>, ClosureError> {
        serde_json::to_vec(self).map_err(|_| ClosureError::UnsupportedSchema)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gates() -> Vec<ClosureGateResult> {
        ClosureGate::ALL
            .iter()
            .map(|&gate| ClosureGateResult {
                gate,
                status: if gate == ClosureGate::F1MacOsPassed {
                    GateStatus::Deferred
                } else {
                    GateStatus::Passed
                },
                detail_code: if gate == ClosureGate::F1MacOsPassed {
                    801
                } else {
                    0
                },
            })
            .collect()
    }

    #[test]
    fn demo_accepts_deferred_gates_and_complete_refuses_them() {
        let demo = ClosureRecord::new(
            [0x42; 16],
            1_700_000_000,
            ClosureProfile::Demo,
            gates(),
            vec![801],
            2,
            Some(1_700_000_000),
        )
        .expect("demo closure");
        assert_eq!(demo.profile, ClosureProfile::Demo);
        assert!(demo.validate().is_ok());

        let complete = ClosureRecord::new(
            [0x42; 16],
            1_700_000_000,
            ClosureProfile::Complete,
            gates(),
            vec![],
            2,
            Some(1_700_000_000),
        );
        assert_eq!(
            complete,
            Err(ClosureError::GateNotPassed(ClosureGate::F1MacOsPassed))
        );
    }

    #[test]
    fn truncated_gate_sets_are_refused() {
        let truncated = vec![ClosureGateResult {
            gate: ClosureGate::ReportValidated,
            status: GateStatus::Passed,
            detail_code: 0,
        }];
        assert_eq!(
            ClosureRecord::new(
                [0x42; 16],
                1_700_000_000,
                ClosureProfile::Complete,
                truncated,
                vec![],
                2,
                None,
            ),
            Err(ClosureError::MissingGate(
                ClosureGate::DeliverablesPublishedVerified
            ))
        );
    }

    #[test]
    fn duplicate_gates_are_refused() {
        let mut duplicate = gates();
        duplicate.push(duplicate[0]);
        assert_eq!(
            ClosureRecord::new(
                [0x42; 16],
                1_700_000_000,
                ClosureProfile::Demo,
                duplicate,
                vec![],
                2,
                None,
            ),
            Err(ClosureError::DuplicateGate(ClosureGate::ReportValidated))
        );
    }
}
