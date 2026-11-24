//! G-05 finalization/storage budget policy.
//!
//! Values come from `AAK_Export_v2.md` §9/T6: non-consumable reserve `R = 2 GiB`, export workspace
//! `W = 2*S + 256 MiB`, destination overhead `64 MiB + R`, and collection thresholds 70 %/90 %.
//! The functions are pure and return typed errors; they never truncate a requested size.

use core::fmt;

/// Non-consumable reserve for generation and collection (`R`, 2 GiB).
pub const RESERVE_R_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Export workspace overhead (`256 MiB`).
pub const EXPORT_WORKSPACE_OVERHEAD_BYTES: u64 = 256 * 1024 * 1024;
/// Destination descriptor/signature overhead (`64 MiB`).
pub const DESTINATION_OVERHEAD_BYTES: u64 = 64 * 1024 * 1024;
/// Warning threshold for managed volume usage (`70 %`).
pub const COLLECTION_WARN_PERCENT: u64 = 70;
/// Blocking threshold for new collection (`90 %`).
pub const COLLECTION_BLOCK_PERCENT: u64 = 90;

/// Budget policy failure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BudgetError {
    /// Arithmetic overflow while computing a requirement.
    Overflow,
    /// Volume capacity is zero; no ratio can be computed.
    InvalidCapacity,
    /// Requested reservation exceeds available bytes.
    InsufficientReserve {
        /// Requested bytes.
        requested: u64,
        /// Available bytes.
        available: u64,
    },
    /// A requested output exceeds its declared bound; truncation is forbidden.
    WouldTruncate {
        /// Requested bytes.
        requested: u64,
        /// Declared maximum bytes.
        maximum: u64,
    },
    /// New collection is blocked at/above the 90 % threshold.
    CollectionBlocked {
        /// Computed usage percent.
        used_percent: u64,
    },
}

impl fmt::Display for BudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => f.write_str("BUDGET_OVERFLOW"),
            Self::InvalidCapacity => f.write_str("BUDGET_INVALID_CAPACITY"),
            Self::InsufficientReserve { .. } => f.write_str("BUDGET_INSUFFICIENT_RESERVE"),
            Self::WouldTruncate { .. } => f.write_str("BUDGET_WOULD_TRUNCATE"),
            Self::CollectionBlocked { .. } => f.write_str("BUDGET_COLLECTION_BLOCKED"),
        }
    }
}

/// Gate for starting a new collection/export based on managed volume usage.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CollectionGate {
    /// Below 70 %.
    Allow,
    /// At/above 70 % and below 90 %.
    Warn,
    /// At/above 90 %; new collection is forbidden.
    Block,
}

/// Managed-volume accounting (`C`, `U`, `F`-style inputs).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VolumeBudget {
    /// Fixed volume capacity/committed budget `C`.
    pub capacity_bytes: u64,
    /// Managed folders + active reservations `U`.
    pub managed_bytes: u64,
}

impl VolumeBudget {
    /// Returns `(managed + reservations) * 100 / capacity`, rounded down.
    ///
    /// # Errors
    /// Returns [`BudgetError::InvalidCapacity`] for a zero capacity.
    pub fn used_percent(self, reservations_bytes: u64) -> Result<u64, BudgetError> {
        if self.capacity_bytes == 0 {
            return Err(BudgetError::InvalidCapacity);
        }
        let used = u128::from(self.managed_bytes) + u128::from(reservations_bytes);
        let percent = used
            .saturating_mul(100)
            .checked_div(u128::from(self.capacity_bytes))
            .unwrap_or(0);
        Ok(u64::try_from(percent).unwrap_or(u64::MAX))
    }

    /// Returns the collection gate (`70 %` warn, `90 %` block, inclusive).
    ///
    /// # Errors
    /// Returns [`BudgetError::InvalidCapacity`] for a zero capacity.
    pub fn gate(self, reservations_bytes: u64) -> Result<CollectionGate, BudgetError> {
        let percent = self.used_percent(reservations_bytes)?;
        if percent >= COLLECTION_BLOCK_PERCENT {
            Ok(CollectionGate::Block)
        } else if percent >= COLLECTION_WARN_PERCENT {
            Ok(CollectionGate::Warn)
        } else {
            Ok(CollectionGate::Allow)
        }
    }
}

/// Export workspace requirement `W = 2*S + 256 MiB` for a clear package upper bound `S`.
///
/// # Errors
/// Returns [`BudgetError::Overflow`] if the arithmetic overflows.
pub fn export_workspace_bytes(clear_tar_upper_bound: u64) -> Result<u64, BudgetError> {
    clear_tar_upper_bound
        .checked_mul(2)
        .and_then(|value| value.checked_add(EXPORT_WORKSPACE_OVERHEAD_BYTES))
        .ok_or(BudgetError::Overflow)
}

/// Checks `F - W >= R` on `Clé A` for an export of clear upper bound `S`.
///
/// # Errors
/// Returns [`BudgetError::Overflow`] if the requirement overflows.
pub fn can_start_export(free_bytes: u64, clear_tar_upper_bound: u64) -> Result<bool, BudgetError> {
    let workspace = export_workspace_bytes(clear_tar_upper_bound)?;
    let required = workspace
        .checked_add(RESERVE_R_BYTES)
        .ok_or(BudgetError::Overflow)?;
    Ok(free_bytes >= required)
}

/// Destination requirement: ciphertext + descriptor + signature + 64 MiB + R.
///
/// # Errors
/// Returns [`BudgetError::Overflow`] if the arithmetic overflows.
pub fn destination_requirement_bytes(
    ciphertext_bytes: u64,
    descriptor_bytes: u64,
    signature_bytes: u64,
) -> Result<u64, BudgetError> {
    ciphertext_bytes
        .checked_add(descriptor_bytes)
        .and_then(|value| value.checked_add(signature_bytes))
        .and_then(|value| value.checked_add(DESTINATION_OVERHEAD_BYTES))
        .and_then(|value| value.checked_add(RESERVE_R_BYTES))
        .ok_or(BudgetError::Overflow)
}

/// Checks destination free space against [`destination_requirement_bytes`].
///
/// # Errors
/// Returns [`BudgetError::Overflow`] if the requirement overflows.
pub fn can_publish_to_destination(
    free_bytes: u64,
    ciphertext_bytes: u64,
    descriptor_bytes: u64,
    signature_bytes: u64,
) -> Result<bool, BudgetError> {
    Ok(free_bytes
        >= destination_requirement_bytes(ciphertext_bytes, descriptor_bytes, signature_bytes)?)
}

/// Atomic logical reservation; creation either succeeds fully or fails, never partially.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BudgetReservation {
    bytes: u64,
    active: bool,
}

impl BudgetReservation {
    /// Reserves `requested` bytes against `free_bytes`.
    ///
    /// # Errors
    /// Returns [`BudgetError::InsufficientReserve`] if the reservation cannot be complete.
    pub fn try_reserve(free_bytes: u64, requested: u64) -> Result<Self, BudgetError> {
        if requested > free_bytes {
            return Err(BudgetError::InsufficientReserve {
                requested,
                available: free_bytes,
            });
        }
        Ok(Self {
            bytes: requested,
            active: true,
        })
    }

    /// Reserved bytes.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        self.bytes
    }

    /// Whether the reservation is still active.
    #[must_use]
    pub const fn is_active(self) -> bool {
        self.active
    }

    /// Releases the reservation (idempotent).
    pub const fn release(&mut self) {
        self.active = false;
    }
}

/// Requires `requested <= maximum`, returning the requested size unchanged.
///
/// This is the explicit anti-truncation helper: callers must fail rather than shorten data.
///
/// # Errors
/// Returns [`BudgetError::WouldTruncate`] when the bound is exceeded.
pub const fn require_bounded_len(requested: u64, maximum: u64) -> Result<u64, BudgetError> {
    if requested > maximum {
        Err(BudgetError::WouldTruncate { requested, maximum })
    } else {
        Ok(requested)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_and_reserve_boundaries_are_exact() {
        assert_eq!(
            export_workspace_bytes(0),
            Ok(EXPORT_WORKSPACE_OVERHEAD_BYTES)
        );
        assert_eq!(
            can_start_export(EXPORT_WORKSPACE_OVERHEAD_BYTES + RESERVE_R_BYTES, 0),
            Ok(true)
        );
        assert_eq!(
            can_start_export(EXPORT_WORKSPACE_OVERHEAD_BYTES + RESERVE_R_BYTES - 1, 0),
            Ok(false)
        );
        assert_eq!(
            can_start_export(u64::MAX, u64::MAX),
            Err(BudgetError::Overflow)
        );
    }

    #[test]
    fn volume_thresholds_are_inclusive_and_zero_capacity_is_refused() {
        let budget = VolumeBudget {
            capacity_bytes: 100,
            managed_bytes: 69,
        };
        assert_eq!(budget.gate(0), Ok(CollectionGate::Allow));
        assert_eq!(budget.gate(1), Ok(CollectionGate::Warn));
        let budget = VolumeBudget {
            capacity_bytes: 100,
            managed_bytes: 89,
        };
        assert_eq!(budget.gate(0), Ok(CollectionGate::Warn));
        assert_eq!(budget.gate(1), Ok(CollectionGate::Block));
        assert_eq!(
            VolumeBudget {
                capacity_bytes: 0,
                managed_bytes: 0
            }
            .gate(0),
            Err(BudgetError::InvalidCapacity)
        );
    }

    #[test]
    fn reservations_are_atomic_and_release_is_idempotent() {
        assert_eq!(
            BudgetReservation::try_reserve(10, 11),
            Err(BudgetError::InsufficientReserve {
                requested: 11,
                available: 10
            })
        );
        let mut reservation = BudgetReservation::try_reserve(10, 10).expect("reserve");
        assert_eq!(reservation.bytes(), 10);
        assert!(reservation.is_active());
        reservation.release();
        reservation.release();
        assert!(!reservation.is_active());
    }

    #[test]
    fn oversized_output_fails_instead_of_truncating() {
        assert_eq!(require_bounded_len(10, 10), Ok(10));
        assert_eq!(
            require_bounded_len(11, 10),
            Err(BudgetError::WouldTruncate {
                requested: 11,
                maximum: 10
            })
        );
    }
}
