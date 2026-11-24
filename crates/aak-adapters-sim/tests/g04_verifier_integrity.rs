//! G-04: software-key profile, Argon2id verifier storage, and tamper evidence.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use aak_adapters_sim::{
    VolumeAuthSecretAdapter, CREDENTIAL_RECORD_INTEGRITY, KEY_A_ATTESTATION_STATUS,
    KEY_A_HARDWARE_STATUS, KEY_A_PROTECTION_PROFILE,
};
use aak_ports::{AuditId, AuthSecretPort, CommitOutcome, CredentialPresence, PortError, Revision};

static COUNTER: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "aak_g04_crypto_{}_{}_{}",
        std::process::id(),
        id,
        label
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn software_profile_is_explicit_and_hardware_is_not_claimed() {
    assert_eq!(KEY_A_PROTECTION_PROFILE, "SOFTWARE_KEYSTORE_ONLY");
    assert_eq!(KEY_A_HARDWARE_STATUS, "SPECIFIED_NOT_DELIVERED");
    assert_eq!(KEY_A_ATTESTATION_STATUS, "NOT_CLAIMED");
    assert_eq!(
        CREDENTIAL_RECORD_INTEGRITY,
        "SHA256_UNKEYED_TAMPER_EVIDENT_ONLY"
    );
}

#[test]
fn director_verifier_is_stored_without_the_raw_code_and_detects_tampering() {
    let key_a = temp_dir("key_a");
    let audit_id = AuditId([0xD5; 16]);
    let mut auth = VolumeAuthSecretAdapter::new(key_a.clone());
    auth.provision_prepared_mission(audit_id)
        .expect("provision credential record");

    let code = b"Dir#2026";
    let handle = auth
        .stage_director_secret(code)
        .expect("stage director code");
    assert!(matches!(
        auth.create_director_code(audit_id, Revision(2), handle),
        CommitOutcome::Confirmed { .. }
    ));
    let summary = auth.inspect_credentials(audit_id).expect("inspect");
    assert_eq!(summary.director, CredentialPresence::PresentVerified);
    assert_eq!(
        auth.credential_record_integrity_status(),
        CREDENTIAL_RECORD_INTEGRITY
    );

    let path = auth.cred_record_path(audit_id);
    let record = fs::read(&path).expect("record");
    assert_eq!(record.len(), 156);
    assert!(
        !record.windows(code.len()).any(|window| window == code),
        "the raw Director code must never appear in the verifier record"
    );

    let mut tampered = record;
    tampered[21] ^= 0x01;
    fs::write(&path, &tampered).expect("tamper");
    assert_eq!(
        auth.inspect_credentials(audit_id),
        Err(PortError::IntegrityOrStorageFailure)
    );

    let _ = fs::remove_dir_all(&key_a);
}
