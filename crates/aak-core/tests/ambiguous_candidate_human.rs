//! D3: ambiguous/duplicate/contradictory candidates require human physical confirmation.

use aak_core::{evaluate_auto_link, AutoLinkDecision};

#[test]
fn multiple_or_contradictory_candidates_are_never_auto_linked() {
    assert_eq!(
        evaluate_auto_link(true, true, 2, false, true),
        AutoLinkDecision::HumanPhysicalReviewRequired
    );
    assert_eq!(
        evaluate_auto_link(true, true, 1, true, true),
        AutoLinkDecision::HumanPhysicalReviewRequired
    );
    assert_eq!(
        evaluate_auto_link(true, true, 1, false, false),
        AutoLinkDecision::HumanPhysicalReviewRequired
    );
}
