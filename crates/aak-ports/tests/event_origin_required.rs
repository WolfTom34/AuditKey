//! P0: every typed event must carry an explicit origin and simulated events cannot reach production.

use aak_ports::{EnvironmentMode, EventOrigin, EvidenceOrigin, HypothesisId, OriginTaggedEvent};

#[test]
fn real_event_is_accepted_in_production_and_test() {
    let event = OriginTaggedEvent::real("Stage6ApproveNetworkPlan");
    assert_eq!(
        event.require_allowed(EnvironmentMode::Production),
        Ok(&"Stage6ApproveNetworkPlan")
    );
    assert_eq!(
        event.require_allowed(EnvironmentMode::Test),
        Ok(&"Stage6ApproveNetworkPlan")
    );
    assert_eq!(event.origin().as_evidence(), EvidenceOrigin::Real);
}

#[test]
fn simulated_event_is_rejected_before_any_transition_in_production() {
    let event = OriginTaggedEvent::simulated(HypothesisId("HYP-INCIDENT-SIM"), "Stage7RunBaseline");
    let result = event.require_allowed(EnvironmentMode::Production);
    assert!(result.is_err());
    assert_eq!(
        event.origin().as_evidence(),
        EvidenceOrigin::Simulated {
            hypothesis_id: HypothesisId("HYP-INCIDENT-SIM")
        }
    );
    assert!(event.require_allowed(EnvironmentMode::Test).is_ok());
}

#[test]
fn explicit_event_origin_is_the_only_constructor_path() {
    let origin = EventOrigin::simulated(HypothesisId("HYP-UI-SIM"));
    let tagged = OriginTaggedEvent::new(origin, 42u8);
    assert_eq!(*tagged.event(), 42);
    assert!(tagged.origin().is_allowed_in(EnvironmentMode::Test));
    assert!(!tagged.origin().is_allowed_in(EnvironmentMode::Production));
}
