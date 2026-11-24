//! G-03: one writer per `Clé A`; a second adapter is refused while the lock is held.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use aak_adapters_sim::MountedVolumeAdapter;
use aak_ports::{EvidenceOrigin, OperationalKeyAId, PortError};

static COUNTER: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "aak_g03_concurrency_{}_{}_{}",
        std::process::id(),
        id,
        label
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn second_adapter_is_refused_until_the_first_is_dropped() {
    let key_a = temp_dir("key_a");
    let key_a_id = OperationalKeyAId([0x90; 16]);
    let first = MountedVolumeAdapter::new(
        key_a.clone(),
        None,
        key_a_id,
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("first adapter");
    assert_eq!(
        MountedVolumeAdapter::new(
            key_a.clone(),
            None,
            key_a_id,
            1024 * 1024,
            EvidenceOrigin::Real
        )
        .err(),
        Some(PortError::IntegrityOrStorageFailure)
    );
    drop(first);
    assert!(
        MountedVolumeAdapter::new(
            key_a.clone(),
            None,
            key_a_id,
            1024 * 1024,
            EvidenceOrigin::Real
        )
        .is_ok(),
        "the lock must be released when the adapter is dropped"
    );
    let _ = fs::remove_dir_all(&key_a);
}
