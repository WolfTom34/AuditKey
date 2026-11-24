//! 1A-06: partial evidence is `Incomplet`, never silently promoted to `Valide`.

use aak_adapters_sim::DeterministicCatalogRulesAdapter;
use aak_ports::{
    ArtifactKind, ArtifactRef, AssetId, AuditId, BoundedCollectorOutput, CapabilitySupport,
    CatalogRulesPort, DataQuality, EvidenceOrigin, HostControlId, OriginTag, TargetOs,
};

fn output(quality: DataQuality) -> BoundedCollectorOutput {
    BoundedCollectorOutput {
        evidence_ref: ArtifactRef {
            sha256: [0x11; 32],
            revision: 1,
            len_kb: 1,
            origin_tag: OriginTag::Real,
            kind: ArtifactKind::HostEvidence,
        },
        support: CapabilitySupport::AvailableVerified,
        quality,
        origin: EvidenceOrigin::Real,
        observation_code: 0,
    }
}

#[test]
fn partial_host_evidence_is_not_covered_and_has_no_priority() {
    let rules = DeterministicCatalogRulesAdapter::embedded_for_mission(
        AuditId([0u8; 16]),
        1,
        AssetId([0u8; 16]),
    )
    .expect("embedded G-01 ruleset");
    let finding = rules.evaluate_host_control(
        HostControlId::H05,
        TargetOs::MacOs,
        &output(DataQuality::Partial),
    );
    assert!(!finding.is_covered);
    assert!(!finding.is_unfavorable);
    assert!(finding.priority.is_none());
}
