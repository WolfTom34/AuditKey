//! D2: NET07 is strictly passive; discovery plans that include active operations emit packets.

use aak_core::DiscoveryPlan;
use aak_ports::NetDiscoveryOp;

#[test]
fn net07_plan_is_zero_packet_and_other_ops_are_active() {
    let ops = [NetDiscoveryOp::Net07PassiveBroadcastListen];
    let plan = DiscoveryPlan {
        ops: &ops,
        approved: true,
    };
    assert!(plan.is_strictly_passive());
    assert!(!plan.emits_packets());
    assert!(NetDiscoveryOp::Net07PassiveBroadcastListen.is_passive());
    assert!(!NetDiscoveryOp::Net02NeighborCache.is_passive());

    let active = [NetDiscoveryOp::Net02NeighborCache];
    let active_plan = DiscoveryPlan {
        ops: &active,
        approved: true,
    };
    assert!(!active_plan.is_strictly_passive());
    assert!(active_plan.emits_packets());
}
