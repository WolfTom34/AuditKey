//! E3: coverage is frozen with the candidate; a later change blocks Director validation.

use aak_core::{HostCoverageSoA, PrepareReportOutcome, Stage8Context, Stage8Error};
use aak_ports::{
    AssetId, AuthorityContext, CapabilitySupport, CredentialEpoch, DataQuality,
    DeterministicFinding, EvidenceOrigin, HostControlId, Revision, ScopeVersion,
};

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

fn finding(covered: bool, code: u16) -> DeterministicFinding {
    DeterministicFinding {
        finding_code: code,
        is_covered: covered,
        is_unfavorable: false,
        priority: None,
        requires_license_purchase: false,
    }
}

fn soa_with_26() -> HostCoverageSoA {
    let mut soa = HostCoverageSoA::new();
    let slot = soa
        .register_included_host(AssetId([1; 16]))
        .expect("host slot");
    for index in 0..26 {
        let control = HostControlId::from_index(index).expect("control");
        soa.record_baseline_control(
            slot,
            control,
            CapabilitySupport::AvailableVerified,
            DataQuality::Valid,
            EvidenceOrigin::Real,
            finding(index < 19, 100 + u16::from(index)),
        )
        .expect("record");
    }
    soa
}

#[test]
fn changed_coverage_after_candidate_freeze_is_refused() {
    let mut soa = soa_with_26();
    let mut stage8 = Stage8Context::default();
    assert!(matches!(
        stage8
            .prepare_report(auditor(), &soa, true, true, true, true, [0xAA; 32])
            .expect("prepare"),
        PrepareReportOutcome::DraftReady(_)
    ));
    stage8
        .submit_candidate_to_director(auditor(), &soa)
        .expect("submit");

    let slot = 0u16;
    let extra = HostControlId::from_index(19).expect("H20");
    soa.record_baseline_control(
        slot,
        extra,
        CapabilitySupport::AvailableVerified,
        DataQuality::Valid,
        EvidenceOrigin::Real,
        finding(true, 120),
    )
    .expect("extra covered control");

    assert_eq!(
        stage8.decide_final_report_validation(
            director(),
            &soa,
            aak_core::DirectorValidationDecision::Validate {
                presented_candidate_digest: [0xAA; 32],
                validated_at_utc_s: 1_700_000_000,
                retention_window_s: 31_536_000,
            },
        ),
        Err(Stage8Error::CandidateCoverageChanged)
    );
}
