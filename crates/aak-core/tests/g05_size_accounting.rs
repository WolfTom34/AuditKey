//! G-05: storage accounting, reservations, and the anti-truncation rule.

use aak_core::{
    can_publish_to_destination, can_start_export, destination_requirement_bytes,
    export_workspace_bytes, require_bounded_len, BudgetError, BudgetReservation, CollectionGate,
    VolumeBudget, COLLECTION_BLOCK_PERCENT, COLLECTION_WARN_PERCENT, DESTINATION_OVERHEAD_BYTES,
    EXPORT_WORKSPACE_OVERHEAD_BYTES, RESERVE_R_BYTES,
};

#[test]
fn workspace_is_two_s_plus_256_mib_and_keeps_the_two_gib_reserve() {
    let s = 100 * 1024 * 1024;
    let w = export_workspace_bytes(s).expect("workspace");
    assert_eq!(w, 2 * s + EXPORT_WORKSPACE_OVERHEAD_BYTES);
    assert_eq!(can_start_export(w + RESERVE_R_BYTES, s), Ok(true));
    assert_eq!(can_start_export(w + RESERVE_R_BYTES - 1, s), Ok(false));
    assert_eq!(COLLECTION_WARN_PERCENT, 70);
    assert_eq!(COLLECTION_BLOCK_PERCENT, 90);
}

#[test]
fn volume_gate_warns_at_70_and_blocks_at_90() {
    let at_69 = VolumeBudget {
        capacity_bytes: 100,
        managed_bytes: 69,
    };
    assert_eq!(at_69.gate(0), Ok(CollectionGate::Allow));
    assert_eq!(at_69.gate(1), Ok(CollectionGate::Warn));
    let at_89 = VolumeBudget {
        capacity_bytes: 100,
        managed_bytes: 89,
    };
    assert_eq!(at_89.gate(0), Ok(CollectionGate::Warn));
    assert_eq!(at_89.gate(1), Ok(CollectionGate::Block));
}

#[test]
fn destination_requirement_includes_ciphertext_descriptor_signature_64_mib_and_reserve() {
    let requirement = destination_requirement_bytes(10, 2, 3).expect("destination");
    assert_eq!(
        requirement,
        10 + 2 + 3 + DESTINATION_OVERHEAD_BYTES + RESERVE_R_BYTES
    );
    assert_eq!(can_publish_to_destination(requirement, 10, 2, 3), Ok(true));
    assert_eq!(
        can_publish_to_destination(requirement - 1, 10, 2, 3),
        Ok(false)
    );
}

#[test]
fn exceeding_a_bound_fails_instead_of_truncating() {
    assert_eq!(require_bounded_len(10, 10), Ok(10));
    assert_eq!(
        require_bounded_len(11, 10),
        Err(BudgetError::WouldTruncate {
            requested: 11,
            maximum: 10
        })
    );
}

#[test]
fn reservation_is_atomic_and_release_is_idempotent() {
    assert_eq!(
        BudgetReservation::try_reserve(5, 6),
        Err(BudgetError::InsufficientReserve {
            requested: 6,
            available: 5
        })
    );
    let mut reservation = BudgetReservation::try_reserve(5, 5).expect("reservation");
    assert!(reservation.is_active());
    reservation.release();
    reservation.release();
    assert!(!reservation.is_active());
}
