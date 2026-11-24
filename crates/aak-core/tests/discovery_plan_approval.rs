//! D2: no discovery operation runs without an explicit, non-empty approved plan.

use aak_core::{DiscoveryPlan, Stage6Error};
use aak_ports::NetDiscoveryOp;

#[test]
fn discovery_plan_requires_non_empty_approval() {
    let ops = [NetDiscoveryOp::Net02NeighborCache];
    let unapproved = DiscoveryPlan {
        ops: &ops,
        approved: false,
    };
    assert_eq!(unapproved.validate(), Err(Stage6Error::LaunchGuardFailed));
    let approved = DiscoveryPlan {
        ops: &ops,
        approved: true,
    };
    assert_eq!(approved.validate(), Ok(()));
    let empty = DiscoveryPlan {
        ops: &[],
        approved: true,
    };
    assert_eq!(empty.validate(), Err(Stage6Error::LaunchGuardFailed));
}
