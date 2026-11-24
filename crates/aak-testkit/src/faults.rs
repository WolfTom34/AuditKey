//! Deterministic commit fault injection.

use aak_ports::{CommitOutcome, Revision, UnknownCommitReason};

/// Laboratory commit fault.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommitFault {
    /// `Clé A` disappears after the intent write.
    KeyRemovedMidWrite,
    /// Readback verification fails after `fsync`.
    ReadbackVerificationFailed,
    /// Explicit incident-console injection.
    InjectedLabFault,
}

impl CommitFault {
    /// Returns the corresponding unknown-commit reason.
    #[must_use]
    pub const fn reason(self) -> UnknownCommitReason {
        match self {
            Self::KeyRemovedMidWrite => UnknownCommitReason::KeyRemovedMidWrite,
            Self::ReadbackVerificationFailed => UnknownCommitReason::ReadbackVerificationFailed,
            Self::InjectedLabFault => UnknownCommitReason::InjectedLabFault,
        }
    }
}

/// Builds a `CommitOutcome::Unknown` without any replayable payload.
#[must_use]
pub fn unknown<T>(intent_id: u64, fault: CommitFault) -> CommitOutcome<T> {
    CommitOutcome::Unknown {
        intent_id,
        reason: fault.reason(),
    }
}

/// Builds a revision conflict.
#[must_use]
pub const fn conflict<T>(expected: Revision, actual: Revision) -> CommitOutcome<T> {
    CommitOutcome::Conflict { expected, actual }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_faults_preserve_the_reason_and_require_reconciliation() {
        let outcome: CommitOutcome<u8> = unknown(42, CommitFault::KeyRemovedMidWrite);
        assert!(outcome.requires_reconciliation());
        assert_eq!(
            outcome,
            CommitOutcome::Unknown {
                intent_id: 42,
                reason: UnknownCommitReason::KeyRemovedMidWrite
            }
        );
    }

    #[test]
    fn conflict_is_reconciliation_only() {
        let outcome: CommitOutcome<u8> = conflict(Revision(1), Revision(2));
        assert!(outcome.requires_reconciliation());
    }
}
