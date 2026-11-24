//! 1A-06: priority levels are not invented from severity/asset/exposure inputs before G-01.

use aak_core::{
    evaluate_fact_with_rule, ConfidenceLevel, FactValidityState, MissionScope, NormalizedFact,
    RuleDefinition, RuleDomain, RuleEvaluationOutput, RuleOutcome, RulePreconditions,
};
use aak_ports::{ArtifactKind, AssetId, AuditId, EvidenceOrigin, EvidenceRef, OriginTag};

fn rule() -> RuleDefinition {
    RuleDefinition {
        rule_id: 7,
        rule_version: 1,
        domain: RuleDomain::Poste,
        min_confidence: ConfidenceLevel::Moyen,
        allows_obsolete_fact: false,
        expected_compliant_value: 1,
        is_phase_blocking_on_violation: false,
        phase_block_reason: None,
        phase_block_resolution: None,
        base_severity: 10,
        requires_license_purchase: false,
    }
}

fn fact() -> NormalizedFact {
    NormalizedFact {
        fact_id: 7,
        audit_id: AuditId([7; 16]),
        session_id: 1,
        asset_id: Some(AssetId([7; 16])),
        fact_type: 7,
        observed_value: 0,
        source_origin: EvidenceOrigin::Real,
        timestamp_utc_s: 1_700_000_000,
        evidence_ref: EvidenceRef {
            sha256: [0x11; 32],
            revision: 1,
            len_kb: 1,
            origin_tag: OriginTag::Real,
            kind: ArtifactKind::HostEvidence,
        },
        confidence: ConfidenceLevel::Eleve,
        validity: FactValidityState::Valide,
    }
}

#[test]
fn high_severity_and_exposure_do_not_produce_a_priority_without_g01() {
    let out: RuleEvaluationOutput = evaluate_fact_with_rule(
        &rule(),
        &RulePreconditions {
            asset_in_authorized_scope: true,
            compatible_asset_type: true,
            phase_authorized: true,
            sufficient_rights: true,
            compatible_context: true,
            reliable_asset_identity: true,
        },
        &MissionScope {
            audit_id: AuditId([7; 16]),
            active_session_id: 1,
        },
        Some(&fact()),
        None,
        10,
        10,
    );
    assert_eq!(out.rule_outcome, RuleOutcome::NonConforme);
    assert!(
        out.priority.is_none(),
        "1A-06 forbids an invented priority formula before G-01"
    );
}
