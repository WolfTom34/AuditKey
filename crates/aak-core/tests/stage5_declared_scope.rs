//! D03 declared scope: authorized CIDRs are explicit, bounded, and never inferred.

use aak_core::{Stage5Error, Stage5State};
use aak_ports::Ipv4Cidr;

#[test]
fn declared_scope_cidrs_are_bounded_and_never_derived() {
    let mut state = Stage5State::new_initial();
    assert!(state.declared_cidrs().is_empty());

    let cidr = Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr");
    state.set_authorized_cidrs(&[cidr]).expect("declare");
    assert_eq!(state.declared_cidrs(), vec![cidr]);

    assert_eq!(
        state.set_authorized_cidrs(&[]),
        Err(Stage5Error::ScopeCidrInvalid)
    );
    let oversized = vec![cidr; 17];
    assert_eq!(
        state.set_authorized_cidrs(&oversized),
        Err(Stage5Error::ScopeCidrInvalid)
    );
    // A refused declaration never erases the previously accepted one.
    assert_eq!(state.declared_cidrs(), vec![cidr]);

    let second = Ipv4Cidr::new([10, 0, 0, 0], 8).expect("cidr");
    state
        .set_authorized_cidrs(&[cidr, second])
        .expect("replace");
    assert_eq!(state.declared_cidrs(), vec![cidr, second]);
}
