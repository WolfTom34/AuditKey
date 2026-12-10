//! E3: the report digest binds the exact ruleset version and digest.

use aak_core::{GlobalHostCoverage, ReportCandidate, ReportFinding, ReportReserve, RuleCatalog};
use aak_ports::AuditId;

fn coverage() -> GlobalHostCoverage {
    GlobalHostCoverage {
        numerator: 7,
        denominator: 10,
        scope_integrity_valid: true,
        threshold_met: true,
        proven_unfavorable_count: 1,
    }
}

fn report(version: u32, digest: [u8; 32]) -> ReportCandidate {
    ReportCandidate::new(
        AuditId([7; 16]),
        version,
        digest,
        aak_core::ReportBindings::UNBOUND_TEST,
        coverage(),
        1,
        2,
        23,
        true,
        aak_core::R19Summary::default(),
        vec![ReportFinding {
            host_asset_id: None,
            rule_id: 105,
            control_code: 5,
            priority_code: 1,
            covered: true,
            unfavorable: true,
        }],
        vec![ReportReserve {
            code: 20,
            reason: 1,
        }],
        vec![],
        vec![],
    )
}

#[test]
fn ruleset_version_and_digest_change_the_report_digest() {
    let catalog = RuleCatalog::embedded().expect("catalog");
    let base = report(catalog.version(), catalog.ruleset_digest());
    assert_ne!(
        base.digest(),
        report(catalog.version() + 1, catalog.ruleset_digest()).digest()
    );
    assert_ne!(
        base.digest(),
        report(catalog.version(), [0xBB; 32]).digest()
    );
    assert_eq!(
        base.digest(),
        report(catalog.version(), catalog.ruleset_digest()).digest()
    );
}

#[test]
fn r19_summary_is_bound_to_the_report_digest() {
    let catalog = RuleCatalog::embedded().expect("catalog");
    let base = report(catalog.version(), catalog.ruleset_digest());
    let mut informed = base.clone();
    informed.r19.confirmed = 3;
    informed.r19.to_identify = 2;
    informed.r19.cache_partial = true;
    assert_ne!(base.digest(), informed.digest());
    assert_eq!(informed.r19.confirmed, 3);
}
