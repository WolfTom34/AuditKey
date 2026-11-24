//! Explicit projection from a collected [`ControlRecord`] to the deterministic rules engine
//! (`aak_core::NormalizedFact`), so `M01..M03` evidence is consumable by `Facts → Rules`.

use crate::verified_deliverable::ControlRecord;
use aak_core::{ConfidenceLevel, FactValidityState, NormalizedFact};
use aak_ports::{sha256_digest, AuditId, CapabilitySupport, DataQuality};

/// Converts a collected host record into a normalized fact for `aak-core` rule evaluation.
///
/// Invariants:
/// - `audit_id` and `asset_id` come from the record/mission; a foreign mission never matches.
/// - `Unknown` quality yields `Incomplet` + `Insuffisant` (never a firm conclusion).
/// - Provenance is copied unchanged (`Simulated` stays `Simulated`).
#[must_use]
pub fn control_record_to_normalized_fact(
    record: &ControlRecord,
    audit_id: AuditId,
    session_id: u32,
    timestamp_utc_s: u64,
) -> NormalizedFact {
    let mut seed = Vec::with_capacity(53);
    seed.extend_from_slice(&audit_id.0);
    seed.extend_from_slice(&record.asset_id.0);
    seed.push(record.control as u8);
    seed.extend_from_slice(&session_id.to_le_bytes());
    seed.extend_from_slice(&record.evidence_ref.sha256);
    let digest = sha256_digest(&seed);
    let fact_id = u64::from_be_bytes([
        digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
    ]);
    let (validity, confidence) = match record.support {
        CapabilitySupport::NotApplicableWithReason { .. } => (
            FactValidityState::HorsPerimetre,
            ConfidenceLevel::Insuffisant,
        ),
        CapabilitySupport::Unavailable { .. } | CapabilitySupport::SpecifiedNotDelivered => (
            FactValidityState::NonExploitable,
            ConfidenceLevel::Insuffisant,
        ),
        CapabilitySupport::AvailableVerified
        | CapabilitySupport::ImplementedUntested
        | CapabilitySupport::SimulatedTestOnly => match record.quality {
            DataQuality::Valid => (FactValidityState::Valide, ConfidenceLevel::Eleve),
            DataQuality::Partial => (FactValidityState::Incomplet, ConfidenceLevel::Moyen),
            DataQuality::Unknown => (FactValidityState::Incomplet, ConfidenceLevel::Insuffisant),
        },
        // Declarative evidence is attributed but never elevated to a measured fact.
        CapabilitySupport::Declared => (FactValidityState::Incomplet, ConfidenceLevel::Moyen),
    };
    NormalizedFact {
        fact_id,
        audit_id,
        session_id,
        asset_id: Some(record.asset_id),
        fact_type: u16::from(record.control as u8) + 1,
        observed_value: record.observation_code,
        source_origin: record.origin,
        timestamp_utc_s,
        evidence_ref: record.evidence_ref,
        confidence,
        validity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::{
        ArtifactKind, ArtifactRef, AssetId, CapabilitySupport, EvidenceOrigin, HostControlId,
        OriginTag,
    };

    fn evidence_ref(sha256: [u8; 32]) -> ArtifactRef {
        ArtifactRef {
            sha256,
            revision: 1,
            len_kb: 1,
            origin_tag: OriginTag::Real,
            kind: ArtifactKind::HostEvidence,
        }
    }

    #[test]
    fn projection_preserves_identity_quality_and_simulated_origin() {
        let record = ControlRecord {
            asset_id: AssetId([0x42; 16]),
            run_id: 1,
            control: HostControlId::H05,
            support: CapabilitySupport::AvailableVerified,
            quality: DataQuality::Partial,
            observation_code: 0,
            evidence_ref: ArtifactRef {
                origin_tag: OriginTag::Simulated,
                ..evidence_ref([0xAB; 32])
            },
            origin: EvidenceOrigin::Simulated {
                hypothesis_id: aak_ports::HypothesisId("HYP-H05"),
            },
        };
        let fact = control_record_to_normalized_fact(&record, AuditId([7; 16]), 3, 1_700_000_000);
        assert_eq!(fact.audit_id, AuditId([7; 16]));
        assert_eq!(fact.session_id, 3);
        assert_eq!(fact.asset_id, Some(AssetId([0x42; 16])));
        assert_eq!(fact.fact_type, 5);
        assert_eq!(fact.validity, FactValidityState::Incomplet);
        assert_eq!(fact.confidence, ConfidenceLevel::Moyen);
        assert_eq!(fact.source_origin, record.origin);
        assert_eq!(fact.evidence_ref.origin_tag, OriginTag::Simulated);
        assert_ne!(fact.fact_id, 0);
    }

    #[test]
    fn projection_excludes_not_applicable_and_keeps_observations_distinct() {
        let base = ControlRecord {
            asset_id: AssetId([0x42; 16]),
            run_id: 1,
            control: HostControlId::H15,
            support: CapabilitySupport::NotApplicableWithReason { reason_code: 15 },
            quality: DataQuality::Unknown,
            observation_code: 0,
            evidence_ref: evidence_ref([0x01; 32]),
            origin: EvidenceOrigin::Real,
        };
        let na = control_record_to_normalized_fact(&base, AuditId([7; 16]), 1, 1);
        assert_eq!(na.validity, FactValidityState::HorsPerimetre);
        assert_eq!(na.confidence, ConfidenceLevel::Insuffisant);

        let first = ControlRecord {
            support: CapabilitySupport::AvailableVerified,
            quality: DataQuality::Valid,
            evidence_ref: evidence_ref([0x02; 32]),
            ..base
        };
        let second = ControlRecord {
            evidence_ref: evidence_ref([0x03; 32]),
            ..first
        };
        let fact1 = control_record_to_normalized_fact(&first, AuditId([7; 16]), 1, 1);
        let fact2 = control_record_to_normalized_fact(&second, AuditId([7; 16]), 1, 2);
        assert_ne!(fact1.fact_id, fact2.fact_id);
        assert_eq!(fact1.validity, FactValidityState::Valide);
    }
}
