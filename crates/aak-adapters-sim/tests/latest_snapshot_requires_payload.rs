//! 1A-01: a committed `StateSnapshot` without its payload is never accepted.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use aak_adapters_sim::MountedVolumeAdapter;
use aak_ports::{
    AuditId, CommitOutcome, EvidenceOrigin, OperationalKeyAId, PortError, ReconciliationReport,
    Revision, StoreRecoveryPort,
};

static COUNTER: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "aak_snapshot_payload_{}_{}_{}",
        std::process::id(),
        id,
        label
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn latest_snapshot_and_reconciliation_refuse_a_missing_payload() {
    let key_a = temp_dir("key_a");
    let key_b = temp_dir("key_b");
    let audit_id = AuditId([0xD3; 16]);
    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        OperationalKeyAId([0xD4; 16]),
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store");

    assert!(matches!(
        store.write_snapshot(audit_id, Revision(0), b"snapshot-body"),
        CommitOutcome::Confirmed { .. }
    ));
    let payload = key_a.join("snapshot_00000001.bin");
    assert!(payload.exists());
    fs::remove_file(&payload).expect("remove snapshot payload");

    assert_eq!(
        store.latest_snapshot(),
        Err(PortError::IntegrityOrStorageFailure)
    );
    assert_eq!(
        store.reconcile_unknown_intent(audit_id, 1),
        Ok(ReconciliationReport::InconsistentBlocked)
    );

    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}
