//! D3: R20 requires a separate approval; all 24 network controls are in G-01.

use aak_core::{NetworkControlPlan, RuleCatalog, Stage6Error};
use aak_ports::NetControlId;

#[test]
fn r20_requires_separate_approval() {
    let mut plan = NetworkControlPlan::new();
    plan.enable(NetControlId::new(19).expect("R19"));
    assert_eq!(plan.validate(), Ok(()));
    plan.enable(NetControlId::new(20).expect("R20"));
    assert_eq!(plan.count(), 2);
    assert_eq!(plan.validate(), Err(Stage6Error::LaunchGuardFailed));
    plan.r20_approved_separately = true;
    assert_eq!(plan.validate(), Ok(()));
}

#[test]
fn every_r01_r24_control_is_registered_in_g01() {
    let catalog = RuleCatalog::embedded().expect("G-01 catalog");
    for index in 1..=24u8 {
        let control = NetControlId::new(index).expect("network control");
        assert!(
            catalog.net_rule(control).is_some(),
            "R{index:02} missing from G-01"
        );
    }
}
