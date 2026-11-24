//! E3: a report candidate cannot be submitted below the 70% host coverage gate.

use aak_core::{HostCoverageSoA, PrepareReportOutcome, Stage8Context, Stage8Error};
use aak_ports::{
    AssetId, AuthorityContext, CapabilitySupport, CredentialEpoch, DataQuality,
    DeterministicFinding, EvidenceOrigin, HostControlId, ScopeVersion,
};

fn auditor() -> AuthorityContext {
    AuthorityContext::Auditor {
        epoch: CredentialEpoch(1),
        scope_bound: ScopeVersion(1),
    }
}

fn soa(covered: usize, total: usize) -> HostCoverageSoA {
    let mut soa = HostCoverageSoA::new();
    let slot = soa
        .register_included_host(AssetId([1; 16]))
        .expect("host slot");
    for index in 0..total {
        let control =
            HostControlId::from_index(u8::try_from(index).expect("index")).expect("control");
        soa.record_baseline_control(
            slot,
            control,
            CapabilitySupport::AvailableVerified,
            DataQuality::Valid,
            EvidenceOrigin::Real,
            DeterministicFinding {
                finding_code: 100 + u16::try_from(index).unwrap_or(0),
                is_covered: index < covered,
                is_unfavorable: false,
                priority: None,
                requires_license_purchase: false,
            },
        )
        .expect("record");
    }
    soa
}

#[test]
fn below_seventy_percent_is_progress_only_and_cannot_be_submitted() {
    let soa = soa(17, 26);
    let mut stage8 = Stage8Context::default();
    assert!(matches!(
        stage8
            .prepare_report(auditor(), &soa, true, true, true, true, [0xAA; 32])
            .expect("prepare"),
        PrepareReportOutcome::ProgressOnlyView(_)
    ));
    assert_eq!(
        stage8.submit_candidate_to_director(auditor(), &soa),
        Err(Stage8Error::InvalidWorkflowState("DRAFT_NOT_READY"))
    );
}
