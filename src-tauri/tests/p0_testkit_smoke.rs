//! P0: the dev-only testkit is consumed by integration tests, not orphaned.

use aak_ports::CommitOutcome;
use aak_testkit::{golden_header, golden_manifest, unknown, CommitFault};

#[test]
fn testkit_builders_are_usable_from_integration_tests() {
    let header = golden_header();
    assert_eq!(header.route_stage, 6);
    let manifest = golden_manifest();
    assert_eq!(manifest.validate(), Ok(()));
    let outcome: CommitOutcome<u8> = unknown(11, CommitFault::InjectedLabFault);
    assert!(outcome.requires_reconciliation());
}
