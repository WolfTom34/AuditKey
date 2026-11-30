//! T1.1 portable reader: verifies a SECRET-SCRYPT-V1 package directory end to end.

use aak_export::{
    build_package_scrypt_t3, ExportCategory, ExportManifest, SigningAuthority,
    SoftwareTestSigningAuthority, TrustAnchor,
};
use aak_ports::hex_encode;
use std::process::Command;

#[test]
fn portable_reader_verifies_a_scrypt_package_and_rejects_a_wrong_secret() {
    let authority = SoftwareTestSigningAuthority::new(&[0x44; 32], 1_700_000_000, 1);
    let identity = authority.identity().expect("identity").clone();
    let anchor = TrustAnchor::from_identity(&identity);
    let mut manifest = ExportManifest::new(1, [0xAA; 32], [0xBB; 32]);
    manifest
        .add_file(
            "report.json",
            "application/json",
            ExportCategory::ReportJson,
            b"{\"schema\":\"AAK-REPORT-V1\"}",
        )
        .expect("entry");
    let package = build_package_scrypt_t3(
        &manifest,
        &authority,
        "Correct#Export#Passphrase#9",
        "macOS 27.2.1 (26B131)",
    )
    .expect("package");

    let dir = std::env::temp_dir().join(format!("aak_t11_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    std::fs::write(dir.join("ciphertext.bin"), &package.ciphertext).expect("ciphertext");
    std::fs::write(
        dir.join("descriptor.json"),
        serde_json::json!({
            "opaque_id": package.descriptor.opaque_id,
            "manifest_digest": hex_encode(&package.descriptor.manifest_digest),
            "profile": package.descriptor.profile,
            "ciphertext_sha256": hex_encode(&package.descriptor.ciphertext_sha256),
            "size_bytes": package.descriptor.size_bytes,
            "signing_fingerprint": hex_encode(&package.descriptor.signing_fingerprint),
            "recipient_binding": package.descriptor.recipient_binding,
            "os_build": package.descriptor.os_build,
        })
        .to_string(),
    )
    .expect("descriptor");
    std::fs::write(
        dir.join("manifest.sig.json"),
        serde_json::json!({
            "statement": package.signature.statement_json,
            "signature": package.signature.signature_hex,
            "fingerprint": hex_encode(&package.signature.fingerprint),
            "identity": package.signature.identity,
        })
        .to_string(),
    )
    .expect("signature");
    let anchor_path = dir.join("anchor.json");
    std::fs::write(&anchor_path, serde_json::to_vec(&anchor).expect("anchor")).expect("anchor");
    // A package-local anchor must never be trusted implicitly. Write a hostile self-anchor;
    // the reader must still use the externally supplied `--anchor`.
    let attacker = SoftwareTestSigningAuthority::new(&[0x55; 32], 1_700_000_000, 1);
    let attacker_anchor = TrustAnchor::from_identity(attacker.identity().expect("attacker"));
    std::fs::write(
        dir.join("trust-anchor.json"),
        serde_json::to_vec(&attacker_anchor).expect("attacker anchor"),
    )
    .expect("package anchor");

    let run = |passphrase: &str| {
        Command::new(env!("CARGO_BIN_EXE_aak-verify"))
            .args([
                "--dir",
                dir.to_str().expect("dir utf8"),
                "--anchor",
                anchor_path.to_str().expect("anchor utf8"),
                "--verifying-key",
                &hex_encode(&authority.verifying_key().to_bytes()),
                "--now",
                "1700000100",
                "--passphrase-env",
                "AAK_TEST_EXPORT_PASSPHRASE",
            ])
            .env("AAK_TEST_EXPORT_PASSPHRASE", passphrase)
            .output()
            .expect("run reader")
    };
    let ok = run("Correct#Export#Passphrase#9");
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let stdout = String::from_utf8_lossy(&ok.stdout);
    assert!(stdout.contains("\"integrity\":\"VERIFIED\""), "{stdout}");
    assert!(
        stdout.contains("\"disclosure\":\"ENCRYPTED_SECRET\""),
        "{stdout}"
    );
    let wrong = run("Wrong#Export#Passphrase#9");
    assert!(!wrong.status.success());
    // Supplying the attacker anchor must fail: the package is signed by the real authority.
    let attacker_anchor_path = dir.join("attacker-anchor.json");
    std::fs::write(
        &attacker_anchor_path,
        serde_json::to_vec(&attacker_anchor).expect("attacker anchor"),
    )
    .expect("attacker anchor");
    let rejected = Command::new(env!("CARGO_BIN_EXE_aak-verify"))
        .args([
            "--dir",
            dir.to_str().expect("dir utf8"),
            "--anchor",
            attacker_anchor_path.to_str().expect("attacker utf8"),
            "--verifying-key",
            &hex_encode(&authority.verifying_key().to_bytes()),
            "--now",
            "1700000100",
            "--passphrase-env",
            "AAK_TEST_EXPORT_PASSPHRASE",
        ])
        .env("AAK_TEST_EXPORT_PASSPHRASE", "Correct#Export#Passphrase#9")
        .output()
        .expect("run attacker reader");
    assert!(!rejected.status.success());
    let _ = std::fs::remove_dir_all(&dir);
}
