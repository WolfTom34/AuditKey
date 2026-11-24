//! D3: auto-attachment requires hostname + hardware id, unique candidate, no contradiction.

use aak_core::{evaluate_auto_link, AutoLinkDecision};

#[test]
fn both_identifiers_and_one_candidate_are_required() {
    assert_eq!(
        evaluate_auto_link(true, true, 1, false, true),
        AutoLinkDecision::AutoLinkedUniqueCandidate
    );
    assert_eq!(
        evaluate_auto_link(false, true, 1, false, true),
        AutoLinkDecision::HumanPhysicalReviewRequired
    );
    assert_eq!(
        evaluate_auto_link(true, false, 1, false, true),
        AutoLinkDecision::HumanPhysicalReviewRequired
    );
    assert_eq!(
        evaluate_auto_link(true, true, 0, false, true),
        AutoLinkDecision::HumanPhysicalReviewRequired
    );
}
