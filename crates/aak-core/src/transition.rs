//! Single mission-phase transition table shared by every stage.
//!
//! The table is deliberately closed: any `(phase, event)` pair that is not listed is refused.
//! Stage 5 and Stage 8 retain their internal substate machines; this module only owns the global
//! route between stages 3 and 9.

use core::fmt;

/// High-level mission route phase.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum MissionPhase {
    /// Stage 3 activation.
    #[default]
    Activation = 3,
    /// Stage 4 presentation.
    Presentation = 4,
    /// Stage 5 declarations.
    Declarations = 5,
    /// Stage 6 network audit.
    Network = 6,
    /// Stage 7 host audit.
    Hosts = 7,
    /// Stage 8 report, deliverables, backup, and closure.
    Report = 8,
    /// V1 closed.
    Closed = 9,
}

impl MissionPhase {
    /// Returns the numeric stage (`3..=9`).
    #[must_use]
    pub const fn stage_number(self) -> u8 {
        self as u8
    }

    /// Decodes a stage number from a snapshot.
    #[must_use]
    pub const fn from_stage_number(stage: u8) -> Option<Self> {
        match stage {
            3 => Some(Self::Activation),
            4 => Some(Self::Presentation),
            5 => Some(Self::Declarations),
            6 => Some(Self::Network),
            7 => Some(Self::Hosts),
            8 => Some(Self::Report),
            9 => Some(Self::Closed),
            _ => None,
        }
    }

    /// Returns `true` when the mission is closed in read-only V1 mode.
    #[must_use]
    pub const fn is_closed(self) -> bool {
        matches!(self, Self::Closed)
    }
}

impl fmt::Display for MissionPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Activation => "ACTIVATION",
            Self::Presentation => "PRESENTATION",
            Self::Declarations => "DECLARATIONS",
            Self::Network => "NETWORK",
            Self::Hosts => "HOSTS",
            Self::Report => "REPORT",
            Self::Closed => "CLOSED",
        })
    }
}

/// Global phase-transition events. Stage-internal events stay in their stage modules.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MissionTransitionEvent {
    /// Stage 3 activation committed and entry to presentation is allowed.
    ActivationCompleted = 1,
    /// Stage 4 handoff to declarations completed.
    PresentationCompleted = 2,
    /// Stage 5 declarations completed and network preparation requested.
    DeclarationsCompleted = 3,
    /// Stage 6 network phase closed and host preparation requested.
    NetworkCompleted = 4,
    /// Stage 7 baseline closed and report preparation requested.
    HostsCompleted = 5,
    /// Stage 8 report, deliverables, backup, and closure completed.
    ReportClosed = 6,
}

/// Refusal returned when a transition is not in the closed table.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransitionError {
    /// The `(from, event)` pair is not allowed.
    NotAllowed {
        /// Current phase.
        from: MissionPhase,
        /// Requested transition event.
        event: MissionTransitionEvent,
    },
}

/// Returns the next phase for an allowed transition, or `None` if the pair is refused.
#[must_use]
pub const fn next_phase(from: MissionPhase, event: MissionTransitionEvent) -> Option<MissionPhase> {
    match (from, event) {
        (MissionPhase::Activation, MissionTransitionEvent::ActivationCompleted) => {
            Some(MissionPhase::Presentation)
        }
        (MissionPhase::Presentation, MissionTransitionEvent::PresentationCompleted) => {
            Some(MissionPhase::Declarations)
        }
        (MissionPhase::Declarations, MissionTransitionEvent::DeclarationsCompleted) => {
            Some(MissionPhase::Network)
        }
        (MissionPhase::Network, MissionTransitionEvent::NetworkCompleted) => {
            Some(MissionPhase::Hosts)
        }
        (MissionPhase::Hosts, MissionTransitionEvent::HostsCompleted) => Some(MissionPhase::Report),
        (MissionPhase::Report, MissionTransitionEvent::ReportClosed) => Some(MissionPhase::Closed),
        _ => None,
    }
}

/// Requires an allowed transition.
///
/// # Errors
/// Returns [`TransitionError::NotAllowed`] for any pair missing from the closed table.
pub fn require_transition(
    from: MissionPhase,
    event: MissionTransitionEvent,
) -> Result<MissionPhase, TransitionError> {
    next_phase(from, event).ok_or(TransitionError::NotAllowed { from, event })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nominal_route_is_the_only_forward_path() {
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
        for (from, event, expected) in route {
            assert_eq!(require_transition(from, event), Ok(expected));
        }
    }

    #[test]
    fn skipped_or_backward_transitions_are_refused() {
        assert!(require_transition(
            MissionPhase::Activation,
            MissionTransitionEvent::NetworkCompleted
        )
        .is_err());
        assert!(
            require_transition(MissionPhase::Closed, MissionTransitionEvent::ReportClosed).is_err()
        );
    }

    #[test]
    fn stage_numbers_roundtrip_and_labels_are_stable() {
        for stage in 3..=9 {
            let phase = MissionPhase::from_stage_number(stage).expect("phase");
            assert_eq!(phase.stage_number(), stage);
        }
        assert_eq!(MissionPhase::from_stage_number(2), None);
        assert_eq!(MissionPhase::from_stage_number(10), None);
        assert_eq!(MissionPhase::Closed.to_string(), "CLOSED");
    }
}
