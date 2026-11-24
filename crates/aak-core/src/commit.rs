//! Commit-gate rules shared by every mutation and bounded operation.
//!
//! A `COMMIT_UNKNOWN` result is never treated as success or absence of effect. The gate stays
//! blocked until reconciliation proves the on-disk state; a key removal halts all operations.

use aak_ports::{is_qualification_proof, CommitGateState, ReconciliationReport};

/// Reason why a mutation or bounded operation is refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommitBlock {
    /// A prior write is unconfirmed; reconciliation is mandatory before any new mutation.
    ReconciliationRequired {
        /// Pending intent identifier.
        intent_id: u64,
    },
    /// Operational key `A` is absent; no host fallback is allowed.
    KeyARemoved,
    /// Reconciliation found inconsistent files; operator review is required.
    InconsistentState,
}

/// Requires a ready commit gate.
///
/// # Errors
/// Returns [`CommitBlock`] when the gate is blocked by an unknown write or by key removal.
pub const fn require_ready(gate: CommitGateState) -> Result<(), CommitBlock> {
    match gate {
        CommitGateState::Ready => Ok(()),
        CommitGateState::BlockedUnknown { intent_id } => {
            Err(CommitBlock::ReconciliationRequired { intent_id })
        }
        CommitGateState::HaltedKeyRemoved => Err(CommitBlock::KeyARemoved),
    }
}

/// Returns `true` when mutations and bounded operations must be refused.
#[must_use]
pub const fn is_blocked(gate: CommitGateState) -> bool {
    !matches!(gate, CommitGateState::Ready)
}

/// Computes the gate state after an explicit reconciliation.
///
/// # Errors
/// Returns [`CommitBlock::InconsistentState`] when the on-disk state cannot be proven.
pub fn gate_after_reconciliation(
    report: ReconciliationReport,
) -> Result<CommitGateState, CommitBlock> {
    match report {
        ReconciliationReport::ResolvedNoEffect { .. } => Ok(CommitGateState::Ready),
        ReconciliationReport::ResolvedCommitted { artifact_ref, .. }
            if is_qualification_proof(&artifact_ref) =>
        {
            Ok(CommitGateState::Ready)
        }
        ReconciliationReport::ResolvedCommitted { .. }
        | ReconciliationReport::InconsistentBlocked => Err(CommitBlock::InconsistentState),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::{ArtifactKind, ArtifactRef, OriginTag, Revision};

    fn artifact() -> ArtifactRef {
        ArtifactRef {
            sha256: [0x11; 32],
            revision: 2,
            len_kb: 4,
            origin_tag: OriginTag::Real,
            kind: ArtifactKind::StateSnapshot,
        }
    }

    #[test]
    fn blocked_gate_refuses_mutation_with_the_pending_intent() {
        assert_eq!(require_ready(CommitGateState::Ready), Ok(()));
        assert_eq!(
            require_ready(CommitGateState::BlockedUnknown { intent_id: 7 }),
            Err(CommitBlock::ReconciliationRequired { intent_id: 7 })
        );
        assert_eq!(
            require_ready(CommitGateState::HaltedKeyRemoved),
            Err(CommitBlock::KeyARemoved)
        );
        assert!(is_blocked(CommitGateState::BlockedUnknown { intent_id: 7 }));
        assert!(!is_blocked(CommitGateState::Ready));
    }

    #[test]
    fn reconciliation_with_an_empty_artifact_stays_blocked() {
        let empty = ArtifactRef {
            sha256: [0u8; 32],
            revision: 0,
            len_kb: 0,
            origin_tag: OriginTag::Real,
            kind: ArtifactKind::StateSnapshot,
        };
        assert_eq!(
            gate_after_reconciliation(ReconciliationReport::ResolvedCommitted {
                verified_revision: Revision(2),
                artifact_ref: empty,
            }),
            Err(CommitBlock::InconsistentState)
        );
    }

    #[test]
    fn proven_reconciliation_reopens_the_gate_except_when_inconsistent() {
        assert_eq!(
            gate_after_reconciliation(ReconciliationReport::ResolvedNoEffect {
                verified_revision: Revision(1)
            }),
            Ok(CommitGateState::Ready)
        );
        assert_eq!(
            gate_after_reconciliation(ReconciliationReport::ResolvedCommitted {
                verified_revision: Revision(2),
                artifact_ref: artifact()
            }),
            Ok(CommitGateState::Ready)
        );
        assert_eq!(
            gate_after_reconciliation(ReconciliationReport::InconsistentBlocked),
            Err(CommitBlock::InconsistentState)
        );
    }
}
