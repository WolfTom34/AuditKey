//! 1A-01: an `UNKNOWN` snapshot commit preserves the payload for reconciliation.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use aak_adapters_sim::MountedVolumeAdapter;
use aak_ports::{
    AuditId, CommitOutcome, EvidenceOrigin, OperationalKeyAId, ReconciliationReport, Revision,
    StoreRecoveryPort,
};

static COUNTER: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "aak_snapshot_preserved_{}_{}_{}",
        std::process::id(),
        id,
        label
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn unknown_snapshot_keeps_its_payload_until_reconciliation() {
    let key_a = temp_dir("key_a");
    let key_b = temp_dir("key_b");
    let audit_id = AuditId([0xD1; 16]);
    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        OperationalKeyAId([0xD2; 16]),
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store");

    store.incidents.force_next_commit_unknown = true;
    let outcome = store.write_snapshot(audit_id, Revision(0), b"snapshot-body");
    assert_eq!(
        outcome,
        CommitOutcome::Unknown {
            intent_id: 1,
            reason: aak_ports::UnknownCommitReason::InjectedLabFault,
        }
    );

    let payload = key_a.join("snapshot_00000001.bin");
    assert!(
        payload.exists(),
        "an UNKNOWN snapshot must keep its payload for reconciliation"
    );
    assert_eq!(
        store.reconcile_unknown_intent(audit_id, 1),
        Ok(ReconciliationReport::ResolvedNoEffect {
            verified_revision: Revision(0),
        })
    );
    assert!(
        payload.exists(),
        "reconciliation must not silently delete the preserved payload"
    );

    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}
