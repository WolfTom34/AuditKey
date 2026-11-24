//! G-03: crash points are deterministic; no commit is lost and no interrupted write is replayed.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use aak_adapters_sim::MountedVolumeAdapter;
use aak_ports::{
    sha256_digest, ArtifactKind, AuditId, CommitOutcome, EvidenceOrigin, OperationalKeyAId,
    ReconciliationReport, Revision, StoreRecoveryPort,
};

static COUNTER: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "aak_g03_crash_{}_{}_{}",
        std::process::id(),
        id,
        label
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn new_store(key_a: &std::path::Path) -> MountedVolumeAdapter {
    MountedVolumeAdapter::new(
        key_a.to_path_buf(),
        None,
        OperationalKeyAId([0x91; 16]),
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store")
}

#[test]
fn intent_without_commit_resolves_no_effect_without_replay() {
    let key_a = temp_dir("intent");
    let audit_id = AuditId([0x92; 16]);
    let mut store = new_store(&key_a);
    store.incidents.force_next_commit_unknown = true;
    assert_eq!(
        store.commit_artifact(
            audit_id,
            Revision(0),
            ArtifactKind::HostEvidence,
            EvidenceOrigin::Real,
            [0x11; 32],
            1,
        ),
        CommitOutcome::Unknown {
            intent_id: 1,
            reason: aak_ports::UnknownCommitReason::InjectedLabFault,
        }
    );
    assert_eq!(
        store.reconcile_unknown_intent(audit_id, 1),
        Ok(ReconciliationReport::ResolvedNoEffect {
            verified_revision: Revision(0),
        })
    );
    assert_eq!(store.current_revision(), Revision(0));
    let _ = fs::remove_dir_all(&key_a);
}

#[test]
fn commit_without_slot_is_recovered_from_the_commit_file() {
    let key_a = temp_dir("commit_without_slot");
    let audit_id = AuditId([0x93; 16]);
    let mut store = new_store(&key_a);
    let CommitOutcome::Confirmed { value, .. } = store.commit_artifact(
        audit_id,
        Revision(0),
        ArtifactKind::HostEvidence,
        EvidenceOrigin::Real,
        [0x22; 32],
        1,
    ) else {
        panic!("commit must be confirmed");
    };
    fs::remove_file(key_a.join("journal_slot_1.rec")).expect("remove slot");
    drop(store);

    let mut reopened = new_store(&key_a);
    assert_eq!(reopened.current_revision(), Revision(1));
    assert_eq!(
        reopened.reconcile_unknown_intent(audit_id, 1),
        Ok(ReconciliationReport::ResolvedCommitted {
            verified_revision: Revision(1),
            artifact_ref: value,
        })
    );
    let _ = fs::remove_dir_all(&key_a);
}

#[test]
fn orphan_snapshot_is_never_opened_as_committed_state() {
    let key_a = temp_dir("orphan_snapshot");
    let audit_id = AuditId([0x94; 16]);
    let mut store = new_store(&key_a);
    let CommitOutcome::Confirmed { .. } = store.write_snapshot(audit_id, Revision(0), b"committed")
    else {
        panic!("snapshot commit");
    };
    let orphan_body = b"orphan";
    let orphan_digest = sha256_digest(orphan_body);
    let mut payload = Vec::new();
    payload.extend_from_slice(b"AAKSNAP1");
    payload.extend_from_slice(&orphan_digest);
    payload.extend_from_slice(orphan_body);
    fs::write(key_a.join("snapshot_00000002.bin"), payload).expect("orphan");

    let (revision, body) = store
        .latest_snapshot()
        .expect("latest")
        .expect("committed snapshot");
    assert_eq!(revision, Revision(1));
    assert_eq!(body, b"committed");
    let _ = fs::remove_dir_all(&key_a);
}
