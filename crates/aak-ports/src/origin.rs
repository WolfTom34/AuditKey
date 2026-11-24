//! Mandatory provenance for typed UI events and supervisor signals.
//!
//! Every event that can mutate state or trigger a bounded operation must carry an explicit
//! [`EventOrigin`]. A simulated event is accepted only in [`EnvironmentMode::Test`]; production
//! rejects it before any transition or side effect.

use crate::ids_and_outcomes::{EnvironmentMode, EvidenceOrigin, HypothesisId};

/// Provenance carried by a typed event, command, or supervisor signal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EventOrigin(EvidenceOrigin);

impl EventOrigin {
    /// Real operator/component event.
    #[must_use]
    pub const fn real() -> Self {
        Self(EvidenceOrigin::Real)
    }

    /// Simulated (`TEST`) event tied to a named laboratory hypothesis.
    #[must_use]
    pub const fn simulated(hypothesis_id: HypothesisId) -> Self {
        Self(EvidenceOrigin::Simulated { hypothesis_id })
    }

    /// Returns the underlying evidence provenance.
    #[must_use]
    pub const fn as_evidence(self) -> EvidenceOrigin {
        self.0
    }

    /// Returns `true` when this origin is accepted in `mode`.
    #[must_use]
    pub const fn is_allowed_in(self, mode: EnvironmentMode) -> bool {
        self.0.is_allowed_in(mode)
    }
}

/// Typed event with mandatory provenance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OriginTaggedEvent<T> {
    origin: EventOrigin,
    event: T,
}

impl<T> OriginTaggedEvent<T> {
    /// Creates a tagged event from an explicit origin.
    #[must_use]
    pub const fn new(origin: EventOrigin, event: T) -> Self {
        Self { origin, event }
    }

    /// Creates a real tagged event.
    #[must_use]
    pub const fn real(event: T) -> Self {
        Self::new(EventOrigin::real(), event)
    }

    /// Creates a simulated tagged event tied to `hypothesis_id`.
    #[must_use]
    pub const fn simulated(hypothesis_id: HypothesisId, event: T) -> Self {
        Self::new(EventOrigin::simulated(hypothesis_id), event)
    }

    /// Returns the event provenance.
    #[must_use]
    pub const fn origin(&self) -> EventOrigin {
        self.origin
    }

    /// Borrows the event payload without checking provenance.
    #[must_use]
    pub const fn event(&self) -> &T {
        &self.event
    }

    /// Returns the event payload if its origin is allowed in `mode`.
    ///
    /// # Errors
    /// Returns [`OriginViolation::SimulatedInProduction`] when a simulated event reaches production.
    pub fn require_allowed(&self, mode: EnvironmentMode) -> Result<&T, OriginViolation> {
        match self.origin.0 {
            EvidenceOrigin::Real => Ok(&self.event),
            EvidenceOrigin::Simulated { .. } if mode == EnvironmentMode::Test => Ok(&self.event),
            EvidenceOrigin::Simulated { hypothesis_id } => {
                Err(OriginViolation::SimulatedInProduction { hypothesis_id })
            }
        }
    }

    /// Consumes the tagged event after checking provenance.
    ///
    /// # Errors
    /// Returns [`OriginViolation::SimulatedInProduction`] when a simulated event reaches production.
    pub fn into_event(self, mode: EnvironmentMode) -> Result<T, OriginViolation> {
        match self.origin.0 {
            EvidenceOrigin::Real => Ok(self.event),
            EvidenceOrigin::Simulated { .. } if mode == EnvironmentMode::Test => Ok(self.event),
            EvidenceOrigin::Simulated { hypothesis_id } => {
                Err(OriginViolation::SimulatedInProduction { hypothesis_id })
            }
        }
    }
}

/// Provenance policy violation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OriginViolation {
    /// A simulated event was submitted while the mission runs in production mode.
    SimulatedInProduction {
        /// Hypothesis that produced the rejected event.
        hypothesis_id: HypothesisId,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_events_are_allowed_in_both_modes() {
        let event = OriginTaggedEvent::real("activate");
        assert_eq!(
            event.require_allowed(EnvironmentMode::Production),
            Ok(&"activate")
        );
        assert_eq!(
            event.require_allowed(EnvironmentMode::Test),
            Ok(&"activate")
        );
        assert_eq!(event.origin().as_evidence(), EvidenceOrigin::Real);
    }

    #[test]
    fn simulated_events_are_rejected_in_production() {
        let event = OriginTaggedEvent::simulated(HypothesisId("HYP-EVENT-SIM"), "activate");
        assert_eq!(
            event.require_allowed(EnvironmentMode::Production),
            Err(OriginViolation::SimulatedInProduction {
                hypothesis_id: HypothesisId("HYP-EVENT-SIM")
            })
        );
        assert!(event.require_allowed(EnvironmentMode::Test).is_ok());
        assert!(event.into_event(EnvironmentMode::Production).is_err());
    }
}
