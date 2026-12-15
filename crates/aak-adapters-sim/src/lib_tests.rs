//! Extracted unit tests.

use super::*;
use aak_ports::{
    AccompanimentMode, AlfredLocalPort, ArtifactKind, AssetId, AuditId, AuthSecretPort,
    AuthVerification, CancelToken, CapabilitySupport, CapacityCheck, CatalogRulesPort,
    CommitOutcome, CredentialEpoch, CredentialPresence, DataQuality, EcRemediationId,
    EnvironmentMode, EvidenceOrigin, ExecutionBudget, FindingPriority, HostCollectorPort,
    HostControlId, HypothesisId, KeyPort, NetControlId, NetDiscoveryOp, NetworkPort,
    OperationalKeyAId, OriginTag, PolicyEvaluation, PolicyParamId, PolicyPort, PortError,
    ReconciliationReport, RemediationPort, Revision, ScopeVersion, SingleUseEcApproval,
    StoreRecoveryPort, TargetOs, TimeConfidence, TimePort, UnknownCommitReason,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

fn temp_vol_dir(label: &str) -> PathBuf {
    let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "aak_sim_test_{}_{}_{}",
        std::process::id(),
        id,
        label
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp volume dir");
    dir
}

#[cfg(unix)]
#[test]
fn record_writes_refuse_symlinks_and_use_private_permissions() {
    use std::os::unix::fs::{symlink, PermissionsExt};

    let dir = temp_vol_dir("symlink_records");
    let target = dir.join("target.bin");
    fs::write(&target, b"unchanged").expect("target");
    let link = dir.join("record.rec");
    symlink(&target, &link).expect("symlink");

    assert!(crate::volume_store_and_key::write_fsync_and_verify(&link, b"overwrite").is_err());
    assert_eq!(fs::read(&target).expect("target intact"), b"unchanged");

    let regular = dir.join("regular.rec");
    crate::volume_store_and_key::write_fsync_and_verify(&regular, b"ok").expect("regular write");
    assert_eq!(
        fs::metadata(&regular)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
}

#[cfg(windows)]
#[test]
fn windows_file_symlink_writes_are_refused_without_truncating_the_target() {
    use std::os::windows::fs::symlink_file;

    let dir = temp_vol_dir("windows_reparse");
    let target = dir.join("target.bin");
    fs::write(&target, b"unchanged").expect("target");
    let link = dir.join("record.rec");
    match symlink_file(&target, &link) {
        Ok(()) => {}
        Err(error) if error.raw_os_error() == Some(1314) => {
            eprintln!("WINDOWS_REPARSE=NOT_EXERCISED_PRIVILEGE");
            return;
        }
        Err(error) => panic!("symlink_file: {error}"),
    }
    assert!(
        crate::volume_store_and_key::write_fsync_and_verify(&link, b"overwrite").is_err(),
        "a reparse-point record must be refused"
    );
    assert_eq!(fs::read(&target).expect("target intact"), b"unchanged");
}

#[test]
fn active_secret_scan_checks_raw_and_hex_encodings_without_exposing_bytes() {
    let mut slab = crate::auth_and_secrets::SecretSlab4::new();
    let handle = slab
        .stage_secret(0, 1, 1, b"Dir#2026-Strong")
        .expect("director secret");
    assert!(slab.contains_active_secret_in(b"prefix Dir#2026-Strong suffix"));
    let lower = aak_ports::hex_encode(b"Dir#2026-Strong");
    assert!(slab.contains_active_secret_in(lower.as_bytes()));
    assert!(slab.contains_active_secret_in(lower.to_ascii_uppercase().as_bytes()));
    slab.zeroize_slot(0).expect("zeroize");
    assert!(!slab.contains_active_secret_in(b"prefix Dir#2026-Strong suffix"));
    assert_eq!(
        slab.secret_len(handle),
        Err(aak_ports::PortError::InvalidSecretHandle)
    );
}

#[test]
fn secret_length_and_uniformity_checks_reject_stale_handles() {
    let mut slab = crate::auth_and_secrets::SecretSlab4::new();
    let handle = slab
        .stage_secret(0, 1, 1, b"Dir#2026-Strong")
        .expect("director secret");
    assert_eq!(slab.secret_len(handle), Ok(15));
    assert_eq!(slab.secret_is_uniform(handle), Ok(false));

    let uniform = slab
        .stage_secret(0, 1, 1, b"aaaaaaaaaaaa")
        .expect("uniform secret");
    assert_eq!(slab.secret_is_uniform(uniform), Ok(true));

    slab.zeroize_slot(0).expect("zeroize");
    assert_eq!(
        slab.secret_len(handle),
        Err(aak_ports::PortError::InvalidSecretHandle)
    );
    let out_of_range = aak_ports::SecretHandle {
        slot: 9,
        generation: 1,
        kind: 1,
        role_tag: 1,
        pad: [0; 6],
    };
    assert_eq!(
        slab.secret_len(out_of_range),
        Err(aak_ports::PortError::InvalidSecretHandle)
    );
}

#[test]
fn sha256_matches_nist_fips_180_4_vectors() {
    let abc = sha256_digest(b"abc");
    let expected_abc: [u8; 32] = [
        0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22,
        0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00,
        0x15, 0xad,
    ];
    assert_eq!(abc, expected_abc);

    let multi_block = [0x61u8; 1000];
    let d1 = sha256_digest(&multi_block);
    let d2 = sha256_digest(&multi_block);
    assert_eq!(d1, d2);
}

#[test]
fn simulated_collector_never_claims_available_verified() {
    let sim = SimNetworkHostRemediationAdapter::new(EnvironmentMode::Test, TargetOs::MacOs, 0);
    assert_eq!(
        sim.capability_support(HostControlId::H01, TargetOs::MacOs),
        CapabilitySupport::SimulatedTestOnly
    );
    assert_eq!(
        sim.capability_support(HostControlId::H02, TargetOs::MacOs),
        CapabilitySupport::SpecifiedNotDelivered
    );
    assert_eq!(
        sim.capability_support(HostControlId::H03, TargetOs::MacOs),
        CapabilitySupport::Unavailable { reason_code: 30 }
    );
    assert_eq!(
        sim.capability_support(HostControlId::H15, TargetOs::MacOs),
        CapabilitySupport::NotApplicableWithReason { reason_code: 15 }
    );
    assert!(!matches!(
        sim.capability_support(HostControlId::H16, TargetOs::Windows),
        CapabilitySupport::AvailableVerified
    ));
}

#[cfg(unix)]
#[test]
fn key_b_symlink_alias_to_key_a_is_refused() {
    use std::os::unix::fs::symlink;

    let key_a = temp_vol_dir("alias_key_a");
    let alias = key_a.with_file_name(format!(
        "{}_{}_alias",
        key_a.file_name().unwrap().to_string_lossy(),
        std::process::id()
    ));
    let _ = fs::remove_file(&alias);
    symlink(&key_a, &alias).expect("symlink");
    let store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(alias.clone()),
        OperationalKeyAId([0xE9; 16]),
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store");
    assert_eq!(
        store.poll_key_b_status(),
        Err(PortError::KeyBAbsentOrInvalid)
    );
    let _ = fs::remove_file(&alias);
    let _ = fs::remove_dir_all(&key_a);
}

#[test]
fn credential_record_integrity_limitation_is_explicit_and_tamper_evident() {
    let key_a = temp_vol_dir("credential_integrity_limitation");
    let auth = VolumeAuthSecretAdapter::new(key_a.clone());
    let audit_id = AuditId([0xCC; 16]);
    auth.provision_prepared_mission(audit_id)
        .expect("provision credential record");
    assert_eq!(
        auth.credential_record_integrity_status(),
        CREDENTIAL_RECORD_INTEGRITY
    );

    let path = auth.cred_record_path(audit_id);
    let mut bytes = fs::read(&path).expect("read credential record");
    bytes[21] ^= 0x01;
    fs::write(&path, &bytes).expect("tamper credential record");
    assert_eq!(
        auth.inspect_credentials(audit_id),
        Err(PortError::IntegrityOrStorageFailure)
    );

    let _ = fs::remove_dir_all(&key_a);
}

#[test]
fn volume_store_commits_two_phase_journal_and_reconciles_unknown_without_replay() {
    let key_a = temp_vol_dir("key_a");
    let key_b = temp_vol_dir("key_b");
    let key_a_id = OperationalKeyAId([0xA1; 16]);
    let audit_id = AuditId([0x11; 16]);

    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        key_a_id,
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("mounted store");

    assert_eq!(
        store.poll_key_a_status().expect("key A ok").key_a_id,
        key_a_id
    );
    assert!(
        store
            .poll_key_b_status()
            .expect("key B ok")
            .present_and_writable
    );
    assert_eq!(
        store.check_key_a_free_bytes(4096).expect("space check"),
        CapacityCheck::Sufficient
    );

    // Normal commit at rev 1
    let c1 = store.commit_artifact(
        audit_id,
        Revision(0),
        ArtifactKind::ActivationRecord,
        EvidenceOrigin::Real,
        [0x22; 32],
        4,
    );
    let CommitOutcome::Confirmed {
        new_revision,
        value: art1,
    } = c1
    else {
        panic!("expected Confirmed, got {c1:?}");
    };
    assert_eq!(new_revision, Revision(1));
    assert_eq!(art1.revision, 1);
    let slot1 = fs::read(key_a.join("journal_slot_1.rec")).expect("slot 1");
    assert_eq!(slot1.len(), 160);

    // Idempotent replay at rev 0 -> AlreadyConfirmed at rev 1
    let c1_again = store.commit_artifact(
        audit_id,
        Revision(0),
        ArtifactKind::ActivationRecord,
        EvidenceOrigin::Real,
        [0x22; 32],
        4,
    );
    assert_eq!(
        c1_again,
        CommitOutcome::AlreadyConfirmed {
            revision: Revision(1),
            value: art1,
        }
    );

    // Stale revision with different payload -> Conflict
    let conflict = store.commit_artifact(
        audit_id,
        Revision(0),
        ArtifactKind::HostEvidence,
        EvidenceOrigin::Real,
        [0x33; 32],
        4,
    );
    assert_eq!(
        conflict,
        CommitOutcome::Conflict {
            expected: Revision(0),
            actual: Revision(1),
        }
    );

    // Inject COMMIT_UNKNOWN at rev 2: writes intent_00000002.rec then halts before commit!
    store.incidents.force_next_commit_unknown = true;
    let unknown = store.commit_artifact(
        audit_id,
        Revision(1),
        ArtifactKind::HostEvidence,
        EvidenceOrigin::Real,
        [0x44; 32],
        8,
    );
    assert_eq!(
        unknown,
        CommitOutcome::Unknown {
            intent_id: 2,
            reason: UnknownCommitReason::InjectedLabFault,
        }
    );

    // Reconcile intent 2: since commit_00000002.rec was never written, resolves to NoEffect at rev 1!
    let rec = store
        .reconcile_unknown_intent(audit_id, 2)
        .expect("reconcile ok");
    assert_eq!(
        rec,
        ReconciliationReport::ResolvedNoEffect {
            verified_revision: Revision(1),
        }
    );

    // Now commit rev 2 and verify reconcile_unknown_intent returns ResolvedCommitted when commit exists on disk
    let c2 = store.commit_artifact(
        audit_id,
        Revision(1),
        ArtifactKind::HostEvidence,
        EvidenceOrigin::Real,
        [0x44; 32],
        8,
    );
    let CommitOutcome::Confirmed { value: art2, .. } = c2 else {
        panic!("expected Confirmed");
    };
    let rec_committed = store
        .reconcile_unknown_intent(audit_id, 2)
        .expect("reconcile committed");
    assert_eq!(
        rec_committed,
        ReconciliationReport::ResolvedCommitted {
            verified_revision: Revision(2),
            artifact_ref: art2,
        }
    );

    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn slot_journal_recovers_a_commit_without_the_legacy_commit_file() {
    let key_a = temp_vol_dir("slot_recovery_key_a");
    let key_b = temp_vol_dir("slot_recovery_key_b");
    let key_a_id = OperationalKeyAId([0xE3; 16]);
    let audit_id = AuditId([0xE4; 16]);
    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        key_a_id,
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store");
    let CommitOutcome::Confirmed { value: art1, .. } = store.commit_artifact(
        audit_id,
        Revision(0),
        ArtifactKind::HostEvidence,
        EvidenceOrigin::Real,
        [0x77; 32],
        2,
    ) else {
        panic!("expected slot commit");
    };
    fs::remove_file(key_a.join("commit_00000001.rec")).expect("remove legacy commit");
    drop(store);

    let mut reopened = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        key_a_id,
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("reopen");
    assert_eq!(reopened.current_revision(), Revision(1));
    assert_eq!(
        reopened.reconcile_unknown_intent(audit_id, 1),
        Ok(ReconciliationReport::ResolvedCommitted {
            verified_revision: Revision(1),
            artifact_ref: art1,
        })
    );

    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn corrupt_slot_is_ignored_and_the_commit_file_remains_authoritative() {
    let key_a = temp_vol_dir("corrupt_slot_key_a");
    let key_b = temp_vol_dir("corrupt_slot_key_b");
    let key_a_id = OperationalKeyAId([0xE5; 16]);
    let audit_id = AuditId([0xE6; 16]);
    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        key_a_id,
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store");
    assert!(matches!(
        store.commit_artifact(
            audit_id,
            Revision(0),
            ArtifactKind::HostEvidence,
            EvidenceOrigin::Real,
            [0x88; 32],
            2,
        ),
        CommitOutcome::Confirmed { .. }
    ));
    fs::write(key_a.join("journal_slot_1.rec"), b"corrupt").expect("corrupt slot");
    drop(store);

    let mut reopened = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        key_a_id,
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("reopen");
    assert_eq!(reopened.current_revision(), Revision(1));
    assert_eq!(reopened.pending_unknown_intent(), None);
    assert!(matches!(
        reopened.commit_artifact(
            audit_id,
            Revision(1),
            ArtifactKind::HostEvidence,
            EvidenceOrigin::Real,
            [0x99; 32],
            2,
        ),
        CommitOutcome::Confirmed {
            new_revision: Revision(2),
            ..
        }
    ));

    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn authenticated_snapshots_round_trip_and_refuse_tampering() {
    let key_a = temp_vol_dir("auth_snapshot_key_a");
    let audit = AuditId([0x11; 16]);
    let store = MountedVolumeAdapter::new(
        key_a.clone(),
        None,
        OperationalKeyAId([0xA1; 16]),
        10_000_000,
        EvidenceOrigin::Real,
    )
    .expect("store");
    let mut store = store.with_snapshot_key([0x55; 32]);
    assert!(matches!(
        store.write_snapshot(audit, Revision(0), b"authenticated body"),
        CommitOutcome::Confirmed { .. }
    ));
    let (_, body) = store.latest_snapshot().expect("read").expect("snapshot");
    assert_eq!(body, b"authenticated body");

    let path = key_a.join("snapshot_00000001.bin");
    let mut mac_tampered = fs::read(&path).expect("snapshot");
    let last = mac_tampered.len() - 1;
    mac_tampered[last] ^= 0x01;
    let updated_digest = sha256_digest(&mac_tampered[72..]);
    mac_tampered[8..40].copy_from_slice(&updated_digest);
    fs::write(&path, mac_tampered).expect("mac tamper");
    assert_eq!(
        store.latest_snapshot().err(),
        Some(PortError::IntegrityOrStorageFailure)
    );

    let mut bytes = fs::read(&path).expect("snapshot");
    let last = bytes.len() - 1;
    bytes[last] ^= 0x01;
    fs::write(&path, bytes).expect("tamper");
    assert_eq!(
        store.latest_snapshot().err(),
        Some(PortError::IntegrityOrStorageFailure)
    );

    let legacy_dir = temp_vol_dir("legacy_snapshot_key_a");
    let legacy_store = MountedVolumeAdapter::new(
        legacy_dir.clone(),
        None,
        OperationalKeyAId([0xA1; 16]),
        10_000_000,
        EvidenceOrigin::Real,
    )
    .expect("legacy store");
    let mut legacy_store = legacy_store;
    assert!(matches!(
        legacy_store.write_snapshot(audit, Revision(0), b"legacy body"),
        CommitOutcome::Confirmed { .. }
    ));
    drop(legacy_store);
    let authenticated = MountedVolumeAdapter::new(
        legacy_dir,
        None,
        OperationalKeyAId([0xA1; 16]),
        10_000_000,
        EvidenceOrigin::Real,
    )
    .expect("authenticated store")
    .with_snapshot_key([0x55; 32]);
    assert_eq!(
        authenticated.latest_snapshot().err(),
        Some(PortError::IntegrityOrStorageFailure)
    );
}

#[test]
fn latest_snapshot_ignores_an_uncommitted_orphan() {
    let key_a = temp_vol_dir("orphan_snapshot_key_a");
    let key_b = temp_vol_dir("orphan_snapshot_key_b");
    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        OperationalKeyAId([0xE2; 16]),
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store");
    let audit_id = AuditId([0xEF; 16]);
    let CommitOutcome::Confirmed { .. } = store.write_snapshot(audit_id, Revision(0), b"committed")
    else {
        panic!("snapshot must commit");
    };

    // Simulate a crash between the snapshot file write and the journal commit.
    let orphan_body = b"orphan";
    let orphan_digest = sha256_digest(orphan_body);
    let mut orphan_payload = Vec::new();
    orphan_payload.extend_from_slice(b"AAKSNAP1");
    orphan_payload.extend_from_slice(&orphan_digest);
    orphan_payload.extend_from_slice(orphan_body);
    fs::write(key_a.join("snapshot_00000002.bin"), &orphan_payload).expect("write orphan");

    let (revision, body) = store
        .latest_snapshot()
        .expect("latest snapshot")
        .expect("committed snapshot");
    assert_eq!(revision, Revision(1));
    assert_eq!(body, b"committed");

    // With only an orphan left, there is no committed mission to open.
    fs::remove_file(key_a.join("commit_00000001.rec")).expect("remove commit");
    assert_eq!(
        store.latest_snapshot().expect("no committed snapshot"),
        None
    );

    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn auditor_issuance_propagates_an_unknown_director_verification() {
    let key_a = temp_vol_dir("issue_unknown_key_a");
    let key_b = temp_vol_dir("issue_unknown_key_b");
    let audit_id = AuditId([0xE7; 16]);
    let mut auth = VolumeAuthSecretAdapter::new(key_a.clone());
    auth.provision_prepared_mission(audit_id)
        .expect("provision credentials");
    let director = auth
        .stage_director_secret(b"Dir#2026")
        .expect("director secret");
    assert!(matches!(
        auth.create_director_code(audit_id, Revision(2), director),
        CommitOutcome::Confirmed {
            new_revision: Revision(3),
            ..
        }
    ));

    auth.key_removed = true;
    assert!(matches!(
        auth.issue_auditor_code_72h(audit_id, Revision(3), director, 1_000_000),
        CommitOutcome::Unknown {
            reason: UnknownCommitReason::KeyRemovedMidWrite,
            ..
        }
    ));

    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn evidence_persistence_returns_a_real_revision_and_readback_file() {
    let key_a = temp_vol_dir("evidence_key_a");
    let key_b = temp_vol_dir("evidence_key_b");
    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        OperationalKeyAId([0xE1; 16]),
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store");
    let audit_id = AuditId([0xEE; 16]);
    let asset_id = AssetId([0x42; 16]);
    let reference = store
        .persist_evidence(
            audit_id,
            asset_id,
            HostControlId::H01,
            EvidenceOrigin::Real,
            b"bounded raw evidence",
        )
        .expect("persist evidence");
    assert_eq!(reference.kind, ArtifactKind::HostEvidence);
    assert_eq!(reference.revision, 1);
    assert_ne!(reference.sha256, [0u8; 32]);
    let entries: Vec<_> = fs::read_dir(&key_a)
        .expect("read key A")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(entries.iter().any(|name| name.starts_with("evidence_")));
    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn declaration_persistence_uses_the_declaration_kind() {
    let key_a = temp_vol_dir("declaration_key_a");
    let key_b = temp_vol_dir("declaration_key_b");
    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        OperationalKeyAId([0xE2; 16]),
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store");
    let audit_id = AuditId([0xEF; 16]);
    let asset_id = AssetId([0x43; 16]);
    let payload = br#"{"schemaVersion":1,"result":"declared"}"#;
    let first = store
        .persist_declaration(audit_id, asset_id, payload)
        .expect("persist declaration");
    assert_eq!(first.kind, ArtifactKind::Declaration);
    assert_eq!(first.revision, 1);
    let second = store
        .persist_declaration(audit_id, asset_id, payload)
        .expect("second declaration commit");
    assert_eq!(second.sha256, first.sha256);
    assert_eq!(second.kind, ArtifactKind::Declaration);
    let entries: Vec<_> = fs::read_dir(&key_a)
        .expect("read key A")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(entries.iter().any(|name| name.starts_with("declaration_")));
    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn real_backup_package_is_written_to_b_and_committed() {
    let key_a = temp_vol_dir("backup_pkg_key_a");
    let key_b = temp_vol_dir("backup_pkg_key_b");
    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        OperationalKeyAId([0xE3; 16]),
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("store");
    let manifest = aak_core::build_manifest(
        [0xEE; 16],
        1_700_000_000,
        1,
        [0x11; 32],
        [0x22; 32],
        &[("report.json", b"{}")],
    )
    .expect("manifest");
    let package = aak_core::build_package(&manifest, &[("report.json", b"{}")]).expect("package");
    let audit_id = AuditId([0xEE; 16]);
    let outcome =
        store.execute_and_verify_backup_b_package(audit_id, store.current_revision(), &package);
    let artifact = match outcome {
        CommitOutcome::Confirmed { value, .. } => value,
        other => panic!("unexpected backup outcome: {other:?}"),
    };
    assert_eq!(artifact.kind, ArtifactKind::DeliverablePackage);
    assert_eq!(artifact.origin_tag, OriginTag::Real);
    let entries: Vec<_> = fs::read_dir(&key_b)
        .expect("key B")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(entries.iter().any(|name| name.starts_with("backup_b_")));
    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn auth_secret_slab_enforces_persistent_three_strikes_72h_epoch_and_60s_secret() {
    let key_a = temp_vol_dir("auth_key_a");
    let audit_id = AuditId([0x55; 16]);
    let mut auth = VolumeAuthSecretAdapter::new(key_a.clone());

    assert_eq!(format!("{:?}", auth.slab), "<REDACTED_SECRET_SLAB>");

    // Missing file on disk is NEVER assumed AbsentVerified; returns Unknown until provisioned.
    let unprovisioned = auth.inspect_credentials(audit_id).expect("inspect missing");
    assert_eq!(unprovisioned.director, CredentialPresence::Unknown);
    assert_eq!(unprovisioned.auditor, CredentialPresence::Unknown);

    auth.provision_prepared_mission(audit_id)
        .expect("provision prepared mission");
    let summary0 = auth.inspect_credentials(audit_id).expect("inspect");
    assert_eq!(summary0.director, CredentialPresence::AbsentVerified);
    assert_eq!(summary0.auditor, CredentialPresence::AbsentVerified);

    // Create Director code (`D04`)
    let dir_h = auth
        .stage_director_secret(b"DirSecret#2026")
        .expect("stage director");
    assert_eq!(
        auth.create_director_code(audit_id, Revision(1), dir_h),
        CommitOutcome::Confirmed {
            new_revision: Revision(2),
            value: (),
        }
    );

    // Verify 2 wrong attempts persist across adapter restart, and 3rd locks persistently!
    for expected_rem in [2u8, 1u8] {
        let wrong_h = auth.stage_director_secret(b"WrongPin").expect("stage");
        assert_eq!(
            auth.verify_director_code(audit_id, Revision(2), wrong_h),
            CommitOutcome::Confirmed {
                new_revision: Revision(3),
                value: AuthVerification::Rejected {
                    remaining_attempts: expected_rem,
                },
            }
        );
    }

    // Reload adapter from Clé A disk to prove failure count survived process restart!
    let mut auth_reloaded = VolumeAuthSecretAdapter::new(key_a.clone());
    let summary_reloaded = auth_reloaded
        .inspect_credentials(audit_id)
        .expect("inspect reloaded");
    assert_eq!(summary_reloaded.director_failures, 2);

    // Correct Director code resets failure counter to 0
    let right_h = auth_reloaded
        .stage_director_secret(b"DirSecret#2026")
        .expect("stage right");
    assert!(matches!(
        auth_reloaded.verify_director_code(audit_id, Revision(3), right_h),
        CommitOutcome::Confirmed {
            value: AuthVerification::Authenticated { .. },
            ..
        }
    ));
    assert_eq!(
        auth_reloaded
            .inspect_credentials(audit_id)
            .expect("inspect")
            .director_failures,
        0
    );

    // Issue 72h Auditor code (`D06`) at t = 1_000_000
    let right_h = auth_reloaded
        .stage_director_secret(b"DirSecret#2026")
        .expect("stage right");
    let CommitOutcome::Confirmed {
        value: issuance1, ..
    } = auth_reloaded.issue_auditor_code_72h(audit_id, Revision(4), right_h, 1_000_000)
    else {
        panic!("expected auditor code issuance");
    };
    assert_eq!(issuance1.new_epoch, CredentialEpoch(1));
    assert_eq!(issuance1.expires_at_utc_s, 0);

    // Verify auditor code before 72h expiry succeeds; at exact 72h expiry fails (`ExpiredOrRevoked`)
    let aud_bytes_1 = auth_reloaded
        .slab
        .read_secret_for_ui(issuance1.display_handle)
        .expect("read issued auditor code");
    assert_eq!(aud_bytes_1.len(), 12);
    let aud_h1 = auth_reloaded
        .stage_auditor_secret(&aud_bytes_1)
        .expect("stage auditor");
    assert!(matches!(
        auth_reloaded.verify_auditor_code(
            audit_id,
            Revision(5),
            aud_h1,
            ScopeVersion(1),
            1_000_000,
        ),
        CommitOutcome::Confirmed {
            value: AuthVerification::Authenticated { .. },
            ..
        }
    ));
    assert_eq!(
        auth_reloaded.verify_auditor_code(
            audit_id,
            Revision(6),
            aud_h1,
            ScopeVersion(1),
            1_000_000 + AUDITOR_VALIDITY_72H_SECONDS,
        ),
        CommitOutcome::Confirmed {
            new_revision: Revision(7),
            value: AuthVerification::ExpiredOrRevoked,
        }
    );

    // Renewing auditor code (`epoch = 2`) immediately invalidates `epoch = 1` code
    let right_h = auth_reloaded
        .stage_director_secret(b"DirSecret#2026")
        .expect("stage right");
    let _ = auth_reloaded.issue_auditor_code_72h(audit_id, Revision(7), right_h, 1_000_100);
    assert!(matches!(
        auth_reloaded.verify_auditor_code(
            audit_id,
            Revision(8),
            aud_h1,
            ScopeVersion(1),
            1_000_200,
        ),
        CommitOutcome::Confirmed {
            value: AuthVerification::Rejected { .. },
            ..
        }
    ));

    // 3 consecutive failures lock the auditor code persistently
    let _ = auth_reloaded.verify_auditor_code(
        audit_id,
        Revision(9),
        aud_h1,
        ScopeVersion(1),
        1_000_200,
    );
    let third = auth_reloaded.verify_auditor_code(
        audit_id,
        Revision(10),
        aud_h1,
        ScopeVersion(1),
        1_000_200,
    );
    assert_eq!(
        third,
        CommitOutcome::Confirmed {
            new_revision: Revision(11),
            value: AuthVerification::LockedThreeStrikes,
        }
    );

    // Zeroizing secrets invalidates existing handles immediately
    auth_reloaded.mask_and_zeroize_all_secrets();
    assert_eq!(
        auth_reloaded.verify_director_code(audit_id, Revision(11), right_h),
        CommitOutcome::NoEffect {
            current_revision: Revision(11),
        }
    );

    let _ = fs::remove_dir_all(&key_a);
}

#[test]
fn simulated_ports_enforce_production_refusal_macos_h15_na_and_ec_remediation_readback() {
    let mut time_pol_test = SimTimePolicyAdapter::new(EnvironmentMode::Test, 1_700_000_000);
    assert!(matches!(
        time_pol_test.evaluate_param(PolicyParamId::Open72hExpirationStartAnchor),
        PolicyEvaluation::TestHypothesis {
            hypothesis_id: HypothesisId("HYP-72H-FIRST-D07"),
            value: 259_200,
        }
    ));
    let m0 = time_pol_test.monotonic_ms();
    time_pol_test.inject_inactivity_10m();
    assert_eq!(time_pol_test.monotonic_ms(), m0 + 600_000);

    assert!(matches!(
        time_pol_test.evaluate_param(PolicyParamId::OpenDirectorCodeMinimumLength),
        PolicyEvaluation::TestHypothesis { value: 12, .. }
    ));
    let time_pol_prod = SimTimePolicyAdapter::new(EnvironmentMode::Production, 1_700_000_000);
    assert_eq!(
        time_pol_prod.evaluate_param(PolicyParamId::OpenDirectorCodeMinimumLength),
        PolicyEvaluation::ProductionResolved(12)
    );
    assert_eq!(
        time_pol_prod.evaluate_param(PolicyParamId::Open72hExpirationStartAnchor),
        PolicyEvaluation::ProductionResolved(259_200)
    );
    assert_eq!(
        time_pol_prod.evaluate_param(PolicyParamId::OpenRetention12MonthsCalendar),
        PolicyEvaluation::ProductionResolved(12)
    );
    assert_eq!(
        time_pol_prod.observe_qualified_time(),
        Err(PortError::PolicyUnresolved(
            PolicyParamId::Q012SecureHardwareComponent
        ))
    );
    let host_clock =
        SimTimePolicyAdapter::new_host_clock(EnvironmentMode::Production, 1_700_000_000);
    let host_time = host_clock.observe_qualified_time().expect("host time");
    assert_eq!(host_time.confidence, TimeConfidence::Unavailable);
    assert!(!host_time.is_usable());
    assert!(host_clock.uses_host_clock());

    // Production mode refuses simulated collectors/network/remediations
    let sim_prod =
        SimNetworkHostRemediationAdapter::new(EnvironmentMode::Production, TargetOs::MacOs, 0);
    let budget = ExecutionBudget {
        timeout_ms: 1_000,
        max_output_bytes: 4096,
    };
    assert_eq!(
        sim_prod.read_minimal_local_identity(budget),
        Err(PortError::CapabilityUnavailable(999))
    );

    // Test mode: H15 on macOS is NotApplicableWithReason; H05 unfavorable -> EC REM01 -> verified
    let mut sim_test = SimNetworkHostRemediationAdapter::new(
        EnvironmentMode::Test,
        TargetOs::MacOs,
        HostControlId::H05.bit() | HostControlId::H04.bit(),
    );
    let rules = DeterministicCatalogRulesAdapter::embedded_for_mission(
        AuditId([0u8; 16]),
        1,
        AssetId([0u8; 16]),
    )
    .expect("embedded G-01 ruleset");

    let h15_out = sim_test
        .collect_host_control(HostControlId::H15, false, budget, &CancelToken::default())
        .expect("collect H15");
    assert_eq!(
        h15_out.support,
        CapabilitySupport::NotApplicableWithReason { reason_code: 15 }
    );
    let h15_finding = rules.evaluate_host_control(HostControlId::H15, TargetOs::MacOs, &h15_out);
    assert!(!h15_finding.is_covered);

    let h05_out = sim_test
        .collect_host_control(HostControlId::H05, false, budget, &CancelToken::default())
        .expect("collect H05");
    let h05_finding = rules.evaluate_host_control(HostControlId::H05, TargetOs::MacOs, &h05_out);
    assert!(h05_finding.is_covered);
    assert!(h05_finding.is_unfavorable);
    assert_eq!(
        h05_finding.priority,
        Some(FindingPriority::Critique),
        "H-05 P1 priority comes from the arbitrated G-01 table"
    );

    // Partial evidence never yields a firm compliance or unfavorable conclusion.
    let mut partial = h05_out;
    partial.quality = DataQuality::Partial;
    let partial_finding =
        rules.evaluate_host_control(HostControlId::H05, TargetOs::MacOs, &partial);
    assert!(!partial_finding.is_covered);
    assert!(!partial_finding.is_unfavorable);
    assert!(partial_finding.priority.is_none());

    // Execute REM01 and perform independent verification
    let target = aak_ports::EcTargetParams::FirewallProfile {
        profile: aak_ports::FirewallProfileId::Private,
    };
    let mut approval = SingleUseEcApproval {
        approval_id: 1,
        audit_id: AuditId([1; 16]),
        asset_id: AssetId([2; 16]),
        remediation: EcRemediationId::Rem01EnableFirewall,
        target_digest: target.digest(),
        target_kind: target.kind(),
        before_state_digest: [0xAB; 32],
        consumed: false,
    };
    let _ = sim_test
        .execute_ec_remediation(
            &mut approval,
            &target,
            [0xAB; 32],
            budget,
            &CancelToken::default(),
        )
        .expect("rem01 executed");
    let post_check = sim_test
        .verify_remediation_independently(EcRemediationId::Rem01EnableFirewall, &target, budget)
        .expect("post check");
    assert_eq!(post_check.observation_code, 1);

    // Discovery & Network control
    let net07 = sim_test
        .execute_discovery_step(
            NetDiscoveryOp::Net07PassiveBroadcastListen,
            budget,
            &CancelToken::default(),
        )
        .expect("net07");
    assert_eq!(net07.observation_code, 1);
    let r01 = sim_test
        .execute_network_control(
            NetControlId::new(1).expect("R01"),
            budget,
            &CancelToken::default(),
        )
        .expect("r01");
    assert!(
        rules
            .evaluate_network_control(NetControlId::new(1).expect("R01"), &r01)
            .is_covered
    );

    // Static Alfred local explanations
    let alfred = StaticAlfredLocalAdapter;
    for section in ["E3-ACT", "S01", "D04", "N03", "HST05", "E8-RPT"] {
        let block = alfred
            .explain_section(section, AccompanimentMode::Comprendre)
            .expect("alfred section");
        assert!(!block.summary_fr.is_empty());
        assert!(!block.summary_en.is_empty());
        assert!(block.limits_reminder_fr.contains("hors-ligne"));
        assert!(block.limits_reminder_en.contains("offline"));
    }
    let crit = alfred
        .explain_critical_finding(105, AccompanimentMode::Details)
        .expect("crit help");
    assert!(crit.summary_fr.contains("Aide Alfred"));
    assert!(crit.summary_en.contains("Alfred help"));
}

#[test]
fn should_block_all_writes_while_pending_unknown_intent_and_recover_state_on_reopen() {
    let key_a = temp_vol_dir("key_a_reopen");
    let key_b = temp_vol_dir("key_b_reopen");
    let key_a_id = OperationalKeyAId([0xB1; 16]);
    let audit_id = AuditId([0x21; 16]);

    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        key_a_id,
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("mounted store");

    let c1 = store.commit_artifact(
        audit_id,
        Revision(0),
        ArtifactKind::ActivationRecord,
        EvidenceOrigin::Real,
        [0x10; 32],
        4,
    );
    assert!(matches!(
        c1,
        CommitOutcome::Confirmed {
            new_revision: Revision(1),
            ..
        }
    ));

    // Inject COMMIT_UNKNOWN on rev 2: writes intent_00000002.rec and halts before commit.
    store.incidents.force_next_commit_unknown = true;
    let u2 = store.commit_artifact(
        audit_id,
        Revision(1),
        ArtifactKind::HostEvidence,
        EvidenceOrigin::Real,
        [0x20; 32],
        4,
    );
    assert_eq!(
        u2,
        CommitOutcome::Unknown {
            intent_id: 2,
            reason: UnknownCommitReason::InjectedLabFault,
        }
    );
    assert_eq!(store.current_revision(), Revision(1));
    assert_eq!(store.pending_unknown_intent(), Some(2));

    // All subsequent mutations (commit, deliverable, backup B) are blocked until reconciliation.
    assert_eq!(
        store.commit_artifact(
            audit_id,
            Revision(1),
            ArtifactKind::HostEvidence,
            EvidenceOrigin::Real,
            [0x30; 32],
            4,
        ),
        CommitOutcome::Unknown {
            intent_id: 2,
            reason: UnknownCommitReason::InjectedLabFault,
        }
    );
    assert_eq!(
        store.publish_and_verify_deliverable(audit_id, Revision(1), [0x40; 32], [0x41; 32], 4),
        CommitOutcome::Unknown {
            intent_id: 2,
            reason: UnknownCommitReason::InjectedLabFault,
        }
    );
    assert_eq!(
        store.execute_and_verify_backup_b(audit_id, Revision(1), [0x50; 32], 4),
        CommitOutcome::Unknown {
            intent_id: 2,
            reason: UnknownCommitReason::InjectedLabFault,
        }
    );

    // Reopening MountedVolumeAdapter recovers both current_revision(1) and pending_unknown_intent(Some(2)).
    drop(store);
    let mut reopened = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        key_a_id,
        1024 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("reopen store");
    assert_eq!(reopened.current_revision(), Revision(1));
    assert_eq!(reopened.pending_unknown_intent(), Some(2));

    // Writes remain blocked after reopen until explicit reconciliation is performed.
    assert_eq!(
        reopened.commit_artifact(
            audit_id,
            Revision(1),
            ArtifactKind::HostEvidence,
            EvidenceOrigin::Real,
            [0x30; 32],
            4,
        ),
        CommitOutcome::Unknown {
            intent_id: 2,
            reason: UnknownCommitReason::InjectedLabFault,
        }
    );

    // Reconciling intent 2 clears the pending lock and allows new commits.
    let report = reopened
        .reconcile_unknown_intent(audit_id, 2)
        .expect("reconcile");
    assert_eq!(
        report,
        ReconciliationReport::ResolvedNoEffect {
            verified_revision: Revision(1),
        }
    );
    assert_eq!(reopened.pending_unknown_intent(), None);
    assert!(matches!(
        reopened.commit_artifact(
            audit_id,
            Revision(1),
            ArtifactKind::HostEvidence,
            EvidenceOrigin::Real,
            [0x30; 32],
            4,
        ),
        CommitOutcome::Confirmed {
            new_revision: Revision(2),
            ..
        }
    ));

    // Mismatched OperationalKeyAId on reopen is rejected.
    drop(reopened);
    assert_eq!(
        MountedVolumeAdapter::new(
            key_a.clone(),
            None,
            OperationalKeyAId([0xFF; 16]),
            1024 * 1024,
            EvidenceOrigin::Real,
        )
        .unwrap_err(),
        PortError::KeyAAbsentOrInvalid
    );

    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn should_reject_non_distinct_or_failed_key_b_and_refuse_low_space_writes_without_data_loss() {
    let key_a = temp_vol_dir("key_a_cap");
    let key_b = temp_vol_dir("key_b_cap");
    let key_a_id = OperationalKeyAId([0xC2; 16]);
    let audit_id = AuditId([0x32; 16]);

    // Non-distinct Clé B (`key_b_dir == key_a_dir`) is rejected by poll_key_b_status and backup B.
    let mut same_vol_store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_a.clone()),
        key_a_id,
        64 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("mounted store with same dir for B");
    assert_eq!(
        same_vol_store.poll_key_b_status(),
        Err(PortError::KeyBAbsentOrInvalid)
    );
    assert_eq!(
        same_vol_store.execute_and_verify_backup_b(audit_id, Revision(0), [0xAA; 32], 4),
        CommitOutcome::NoEffect {
            current_revision: Revision(0),
        }
    );

    // Distinct Clé B: commit baseline artifact at rev 1, then test BACKUP_B_FAILED and low space.
    drop(same_vol_store);
    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        Some(key_b.clone()),
        key_a_id,
        8 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("mounted store with distinct B");

    let c1 = store.commit_artifact(
        audit_id,
        Revision(0),
        ArtifactKind::HostEvidence,
        EvidenceOrigin::Real,
        [0x11; 32],
        4,
    );
    assert!(matches!(
        c1,
        CommitOutcome::Confirmed {
            new_revision: Revision(1),
            ..
        }
    ));
    let commit_1_path = key_a.join("commit_00000001.rec");
    let commit_1_before = fs::read(&commit_1_path).expect("read commit 1");
    assert_eq!(commit_1_before.len(), 96);

    // Inject BACKUP_B_FAILED: backup B returns NoEffect and resets the one-shot fault flag.
    store.incidents.backup_b_failed = true;
    assert_eq!(
        store.execute_and_verify_backup_b(audit_id, Revision(1), [0xBB; 32], 2),
        CommitOutcome::NoEffect {
            current_revision: Revision(1),
        }
    );
    assert!(!store.incidents.backup_b_failed);

    // Reduce available space on Clé A below required bytes: write is refused without touching rev 1.
    store.set_free_bytes_available(1024);
    assert_eq!(
        store.check_key_a_free_bytes(4096).expect("capacity check"),
        CapacityCheck::Insufficient {
            available: 1024,
            required: 4096,
        }
    );
    assert_eq!(
        store.commit_artifact(
            audit_id,
            Revision(1),
            ArtifactKind::HostEvidence,
            EvidenceOrigin::Real,
            [0x22; 32],
            4,
        ),
        CommitOutcome::NoEffect {
            current_revision: Revision(1),
        }
    );
    assert_eq!(store.current_revision(), Revision(1));
    assert_eq!(store.pending_unknown_intent(), None);
    let commit_1_after = fs::read(&commit_1_path).expect("commit 1 still intact");
    assert_eq!(commit_1_before, commit_1_after);
    assert!(!key_a.join("commit_00000002.rec").exists());

    // Restore free space and verify publish_and_verify_deliverable + execute_and_verify_backup_b succeed.
    store.set_free_bytes_available(64 * 1024);
    assert!(matches!(
        store.publish_and_verify_deliverable(audit_id, Revision(1), [0xCC; 32], [0xDD; 32], 4),
        CommitOutcome::Confirmed {
            new_revision: Revision(2),
            ..
        }
    ));
    assert!(matches!(
        store.execute_and_verify_backup_b(audit_id, Revision(2), [0xEE; 32], 4),
        CommitOutcome::Confirmed {
            new_revision: Revision(3),
            ..
        }
    ));
    assert!(key_b.join("backup_b_00000003.pkg").exists());

    let _ = fs::remove_dir_all(&key_a);
    let _ = fs::remove_dir_all(&key_b);
}

#[test]
fn should_handle_lab_incidents_cancellation_budgets_and_60s_export_secret_session() {
    let key_a = temp_vol_dir("key_a_incidents");
    let key_a_id = OperationalKeyAId([0xD3; 16]);
    let audit_id = AuditId([0x43; 16]);

    let mut store = MountedVolumeAdapter::new(
        key_a.clone(),
        None,
        key_a_id,
        64 * 1024,
        EvidenceOrigin::Real,
    )
    .expect("mounted store");

    // Incident KEY_REMOVED on MountedVolumeAdapter
    store.incidents.key_removed = true;
    assert_eq!(
        store.poll_key_a_status(),
        Err(PortError::KeyAAbsentOrInvalid)
    );
    assert_eq!(
        store.check_key_a_free_bytes(1024),
        Err(PortError::KeyAAbsentOrInvalid)
    );
    assert_eq!(
        store.commit_artifact(
            audit_id,
            Revision(0),
            ArtifactKind::ActivationRecord,
            EvidenceOrigin::Real,
            [0x01; 32],
            1,
        ),
        CommitOutcome::Unknown {
            intent_id: 1,
            reason: UnknownCommitReason::KeyRemovedMidWrite,
        }
    );
    assert_eq!(
        store.reconcile_unknown_intent(audit_id, 1),
        Err(PortError::KeyAAbsentOrInvalid)
    );
    store.incidents.key_removed = false;
    let _ = store
        .reconcile_unknown_intent(audit_id, 1)
        .expect("reconcile after key A reinsertion");

    // Ephemeral 60s export secret session and KEY_REMOVED on VolumeAuthSecretAdapter
    let CommitOutcome::Confirmed {
        value: deliverable_ref,
        ..
    } = store.publish_and_verify_deliverable(audit_id, Revision(0), [0xAA; 32], [0xBB; 32], 2)
    else {
        panic!("expected deliverable package commit");
    };

    let mut auth = VolumeAuthSecretAdapter::new(key_a.clone());
    let session = auth
        .open_export_secret_session_60s(deliverable_ref, 25_000)
        .expect("60s export secret session");
    assert_eq!(session.secret_handle.slot, 3);
    assert_eq!(session.mask_deadline_mono_ms, 25_000 + EXPORT_SECRET_60S_MS);

    // Non-deliverable artifact kind is rejected for 60s export secret session
    let mut non_deliverable = deliverable_ref;
    non_deliverable.kind = ArtifactKind::ReportProjection;
    assert_eq!(
        auth.open_export_secret_session_60s(non_deliverable, 25_000),
        Err(PortError::CapabilityUnavailable(810))
    );

    // KEY_REMOVED on VolumeAuthSecretAdapter blocks credential inspection and 60s secret session
    auth.key_removed = true;
    assert_eq!(
        auth.inspect_credentials(audit_id),
        Err(PortError::KeyAAbsentOrInvalid)
    );
    assert_eq!(
        auth.open_export_secret_session_60s(deliverable_ref, 30_000),
        Err(PortError::CapabilityUnavailable(810))
    );

    // Incidents NETWORK_REFUSED, ELEVATION_REFUSED, CancelToken::cancelled, and ExecutionBudget exceeded
    let mut sim =
        SimNetworkHostRemediationAdapter::new(EnvironmentMode::Test, TargetOs::Windows, 0);
    let ok_budget = ExecutionBudget {
        timeout_ms: 2_000,
        max_output_bytes: 4096,
    };
    let active_cancel = CancelToken::cancelled();
    let zero_timeout = ExecutionBudget {
        timeout_ms: 0,
        max_output_bytes: 4096,
    };
    let zero_bytes = ExecutionBudget {
        timeout_ms: 2_000,
        max_output_bytes: 0,
    };

    // CancelToken::cancelled
    assert_eq!(
        sim.execute_discovery_step(
            NetDiscoveryOp::Net07PassiveBroadcastListen,
            ok_budget,
            &active_cancel
        ),
        Err(PortError::CancelledBySupervisor)
    );
    assert_eq!(
        sim.execute_network_control(
            NetControlId::new(1).expect("R01"),
            ok_budget,
            &active_cancel
        ),
        Err(PortError::CancelledBySupervisor)
    );
    assert_eq!(
        sim.collect_host_control(HostControlId::H01, false, ok_budget, &active_cancel),
        Err(PortError::CancelledBySupervisor)
    );

    // ExecutionBudget exceeded
    assert_eq!(
        sim.read_minimal_local_identity(zero_timeout),
        Err(PortError::BudgetExceeded)
    );
    assert_eq!(
        sim.execute_discovery_step(
            NetDiscoveryOp::Net07PassiveBroadcastListen,
            zero_bytes,
            &CancelToken::default()
        ),
        Err(PortError::BudgetExceeded)
    );
    assert_eq!(
        sim.collect_host_control(
            HostControlId::H01,
            false,
            zero_timeout,
            &CancelToken::default()
        ),
        Err(PortError::BudgetExceeded)
    );
    assert_eq!(
        sim.verify_remediation_independently(
            EcRemediationId::Rem01EnableFirewall,
            &aak_ports::EcTargetParams::FirewallProfile {
                profile: aak_ports::FirewallProfileId::Private,
            },
            zero_bytes
        ),
        Err(PortError::BudgetExceeded)
    );

    // NETWORK_REFUSED
    sim.network_refused = true;
    assert_eq!(
        sim.read_local_network_context(),
        Err(PortError::CapabilityUnavailable(601))
    );
    assert_eq!(
        sim.execute_discovery_step(
            NetDiscoveryOp::Net07PassiveBroadcastListen,
            ok_budget,
            &CancelToken::default()
        ),
        Err(PortError::CapabilityUnavailable(602))
    );
    assert_eq!(
        sim.execute_network_control(
            NetControlId::new(1).expect("R01"),
            ok_budget,
            &CancelToken::default()
        ),
        Err(PortError::CapabilityUnavailable(603))
    );

    // ELEVATION_REFUSED
    sim.elevation_refused = true;
    assert_eq!(
        sim.collect_host_control(HostControlId::H05, true, ok_budget, &CancelToken::default()),
        Err(PortError::CapabilityUnavailable(701))
    );
    assert!(sim
        .collect_host_control(
            HostControlId::H05,
            false,
            ok_budget,
            &CancelToken::default()
        )
        .is_ok());
    let target = aak_ports::EcTargetParams::FirewallProfile {
        profile: aak_ports::FirewallProfileId::Private,
    };
    let mut approval = SingleUseEcApproval {
        approval_id: 9,
        audit_id,
        asset_id: AssetId([9; 16]),
        remediation: EcRemediationId::Rem01EnableFirewall,
        target_digest: target.digest(),
        target_kind: target.kind(),
        before_state_digest: [0x77; 32],
        consumed: false,
    };
    assert_eq!(
        sim.execute_ec_remediation(
            &mut approval,
            &target,
            [0x77; 32],
            ok_budget,
            &CancelToken::default()
        ),
        Err(PortError::CapabilityUnavailable(702))
    );

    // Pre-state digest mismatch or already-consumed approval is refused (703)
    sim.elevation_refused = false;
    assert_eq!(
        sim.execute_ec_remediation(
            &mut approval,
            &target,
            [0x88; 32],
            ok_budget,
            &CancelToken::default()
        ),
        Err(PortError::CapabilityUnavailable(703))
    );

    let _ = fs::remove_dir_all(&key_a);
}

#[test]
fn keyed_credential_records_are_v2_and_reject_tampering() {
    let key_a = temp_vol_dir("credential_v2_tamper");
    let audit_id = AuditId([0xD1; 16]);
    let auth = VolumeAuthSecretAdapter::with_mac(key_a.clone(), [0x5A; 32]);
    auth.provision_prepared_mission(audit_id)
        .expect("provision v2 record");
    assert!(auth.uses_keyed_records());
    assert_eq!(
        auth.credential_record_integrity_status(),
        CREDENTIAL_RECORD_INTEGRITY_V2
    );
    let path = auth.cred_record_path(audit_id);
    let bytes = fs::read(&path).expect("read v2 record");
    assert_eq!(&bytes[0..4], b"CRE2");
    assert_eq!(
        auth.inspect_credentials(audit_id)
            .expect("inspect v2")
            .director,
        CredentialPresence::AbsentVerified
    );

    let mut tampered = bytes;
    tampered[21] ^= 0x01;
    fs::write(&path, &tampered).expect("tamper v2 record");
    assert_eq!(
        auth.inspect_credentials(audit_id),
        Err(PortError::IntegrityOrStorageFailure)
    );
    let _ = fs::remove_dir_all(&key_a);
}

#[test]
fn a_v1_record_is_migrated_once_and_then_requires_the_key() {
    let key_a = temp_vol_dir("credential_v1_migration");
    let audit_id = AuditId([0xD2; 16]);
    let legacy = VolumeAuthSecretAdapter::new(key_a.clone());
    legacy
        .provision_prepared_mission(audit_id)
        .expect("provision v1 record");
    assert_eq!(
        fs::read(legacy.cred_record_path(audit_id)).expect("v1")[0..4],
        *b"CRED"
    );

    let keyed = VolumeAuthSecretAdapter::with_mac(key_a.clone(), [0x6B; 32]);
    assert_eq!(
        keyed
            .inspect_credentials(audit_id)
            .expect("migrate on read")
            .director,
        CredentialPresence::AbsentVerified
    );
    assert_eq!(
        fs::read(keyed.cred_record_path(audit_id)).expect("v2")[0..4],
        *b"CRE2"
    );
    assert_eq!(
        keyed
            .inspect_credentials(audit_id)
            .expect("v2 read")
            .auditor,
        CredentialPresence::AbsentVerified
    );

    let wrong_key = VolumeAuthSecretAdapter::with_mac(key_a.clone(), [0x7C; 32]);
    assert_eq!(
        wrong_key.inspect_credentials(audit_id),
        Err(PortError::IntegrityOrStorageFailure)
    );
    let _ = fs::remove_dir_all(&key_a);
}

#[test]
fn production_resolves_decided_parameters_and_keeps_open_ones_unresolved() {
    let policy = SimTimePolicyAdapter::new(EnvironmentMode::Production, 0);
    assert_eq!(
        policy.evaluate_param(PolicyParamId::OpenDirectorCodeMinimumLength),
        PolicyEvaluation::ProductionResolved(12)
    );
    assert_eq!(
        policy.evaluate_param(PolicyParamId::Open72hExpirationStartAnchor),
        PolicyEvaluation::ProductionResolved(259_200)
    );
    assert_eq!(
        policy.evaluate_param(PolicyParamId::OpenRetention12MonthsCalendar),
        PolicyEvaluation::ProductionResolved(12)
    );
    assert_eq!(
        policy.evaluate_param(PolicyParamId::Q012SecureHardwareComponent),
        PolicyEvaluation::PolicyUnresolved {
            param: PolicyParamId::Q012SecureHardwareComponent
        }
    );
}
