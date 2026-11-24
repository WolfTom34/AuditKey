//! D2: ScopeGuard refuses public, shared/ambiguous, unauthorized, or stale network scopes.

use aak_core::{ScopeGuard, Stage6Error};

fn guard() -> ScopeGuard {
    ScopeGuard {
        private_network: true,
        authorized_org: true,
        unambiguous_interface: true,
        scope_current: true,
    }
}

#[test]
fn nominal_private_scope_is_authorized() {
    assert_eq!(guard().authorize(), Ok(()));
}

#[test]
fn public_ambiguous_unauthorized_or_stale_scope_is_refused() {
    let mut public = guard();
    public.private_network = false;
    assert_eq!(public.authorize(), Err(Stage6Error::LaunchGuardFailed));

    let mut ambiguous = guard();
    ambiguous.unambiguous_interface = false;
    assert_eq!(ambiguous.authorize(), Err(Stage6Error::LaunchGuardFailed));

    let mut unauthorized = guard();
    unauthorized.authorized_org = false;
    assert_eq!(
        unauthorized.authorize(),
        Err(Stage6Error::LaunchGuardFailed)
    );

    let mut stale = guard();
    stale.scope_current = false;
    assert_eq!(stale.authorize(), Err(Stage6Error::LaunchGuardFailed));
}
