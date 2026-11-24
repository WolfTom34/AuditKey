//! P0: the global route is a closed table and every stage boundary is explicit.

use aak_core::{
    next_phase, require_transition, MissionPhase, MissionTransitionEvent, TransitionError,
};

#[test]
fn nominal_route_walks_stages_three_to_nine() {
    let route = [
        (
            MissionPhase::Activation,
            MissionTransitionEvent::ActivationCompleted,
            MissionPhase::Presentation,
        ),
        (
            MissionPhase::Presentation,
            MissionTransitionEvent::PresentationCompleted,
            MissionPhase::Declarations,
        ),
        (
            MissionPhase::Declarations,
            MissionTransitionEvent::DeclarationsCompleted,
            MissionPhase::Network,
        ),
        (
            MissionPhase::Network,
            MissionTransitionEvent::NetworkCompleted,
            MissionPhase::Hosts,
        ),
        (
            MissionPhase::Hosts,
            MissionTransitionEvent::HostsCompleted,
            MissionPhase::Report,
        ),
        (
            MissionPhase::Report,
            MissionTransitionEvent::ReportClosed,
            MissionPhase::Closed,
        ),
    ];

    let mut phase = MissionPhase::Activation;
    for (from, event, expected) in route {
        assert_eq!(phase, from);
        assert_eq!(next_phase(phase, event), Some(expected));
        phase = require_transition(phase, event).expect("allowed transition");
        assert_eq!(phase, expected);
    }
    assert!(phase.is_closed());
    assert_eq!(phase.stage_number(), 9);
}

#[test]
fn skipped_backward_and_cross_stage_events_are_refused() {
    let refused = [
        (
            MissionPhase::Activation,
            MissionTransitionEvent::PresentationCompleted,
        ),
        (
            MissionPhase::Activation,
            MissionTransitionEvent::ReportClosed,
        ),
        (
            MissionPhase::Network,
            MissionTransitionEvent::HostsCompleted,
        ),
        (
            MissionPhase::Closed,
            MissionTransitionEvent::ActivationCompleted,
        ),
    ];
    for (from, event) in refused {
        assert_eq!(next_phase(from, event), None);
        assert_eq!(
            require_transition(from, event),
            Err(TransitionError::NotAllowed { from, event })
        );
    }
}

#[test]
fn every_phase_has_a_stable_numeric_code_and_label() {
    let cases = [
        (MissionPhase::Activation, 3, "ACTIVATION"),
        (MissionPhase::Presentation, 4, "PRESENTATION"),
        (MissionPhase::Declarations, 5, "DECLARATIONS"),
        (MissionPhase::Network, 6, "NETWORK"),
        (MissionPhase::Hosts, 7, "HOSTS"),
        (MissionPhase::Report, 8, "REPORT"),
        (MissionPhase::Closed, 9, "CLOSED"),
    ];
    for (phase, code, label) in cases {
        assert_eq!(phase.stage_number(), code);
        assert_eq!(MissionPhase::from_stage_number(code), Some(phase));
        assert_eq!(phase.to_string(), label);
    }
    assert_eq!(MissionPhase::from_stage_number(0), None);
    assert_eq!(MissionPhase::from_stage_number(10), None);
}
