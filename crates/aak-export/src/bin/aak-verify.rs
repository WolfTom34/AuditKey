//! Portable T1.1 export verifier (macOS/Windows, no network, no `Clé A`).
//!
//! Legacy mode verifies a `SECRET-SCRYPT-V1` package directory, the detached Ed25519 signature,
//! and the pinned trust-anchor package.
//!
//! `--report-package` mode verifies the U11 publication layout: descriptors, package hashes,
//! publication signature, and the semantic readback. It decrypts and verifies the **shareable**
//! package with the export secret (and can extract `report.pdf/json/md`). The internal package is
//! never opened by this CLI. The passphrase is read from an environment variable and never printed
//! or written.

use aak_export::publication::{verify_report_package_dir, REPORT_PUBLICATION_SIGNATURE_FILE};
use aak_export::report_pkg::ReportPackageLimits;
use aak_export::{
    read_package_scrypt_t3, CiphertextDescriptor, ExportPackage, ReaderAxes, ReaderMode,
    ReaderRequest, SignedArtifact, SigningIdentity, TrustAnchor, TrustStore,
};
use aak_ports::{hex_decode, hex_encode, sha256_digest};
use std::path::PathBuf;

fn parse_hex<const N: usize>(value: String, label: &str) -> Result<[u8; N], String> {
    let bytes = hex_decode(&value).map_err(|_| format!("{label} must be hex"))?;
    bytes
        .try_into()
        .map_err(|_| format!("{label} must be {N} bytes"))
}

fn main() {
    if let Err(error) = run() {
        eprintln!("AAK-VERIFY-REFUSED: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut dir = PathBuf::new();
    let mut passphrase_env = "AAK_EXPORT_PASSPHRASE".to_owned();
    let mut anchor_path = PathBuf::new();
    let mut verifying_key_hex = String::new();
    let mut now_utc_s = 0u64;
    let mut report_package = false;
    let mut extract: Option<PathBuf> = None;
    let mut expect_mode: Option<String> = None;
    let mut expected_audit: Option<[u8; 16]> = None;
    let mut expected_report: Option<[u8; 32]> = None;
    let mut expected_index: Option<[u8; 32]> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dir" => dir = PathBuf::from(args.next().ok_or("--dir requires a value")?),
            "--passphrase-env" => {
                passphrase_env = args.next().ok_or("--passphrase-env requires a value")?
            }
            "--anchor" => {
                anchor_path = PathBuf::from(args.next().ok_or("--anchor requires a value")?)
            }
            "--verifying-key" => {
                verifying_key_hex = args.next().ok_or("--verifying-key requires a value")?
            }
            "--now" => {
                now_utc_s = args
                    .next()
                    .ok_or("--now requires a value")?
                    .parse()
                    .map_err(|_| "--now must be UTC seconds")?
            }
            "--report-package" => report_package = true,
            "--expect" => {
                let value = args.next().ok_or("--expect requires both|shareable")?;
                if value != "both" && value != "shareable" {
                    return Err("--expect must be both|shareable".into());
                }
                expect_mode = Some(value);
            }
            "--expected-audit-id" => {
                expected_audit = Some(parse_hex(
                    args.next().ok_or("--expected-audit-id requires 32 hex")?,
                    "--expected-audit-id",
                )?)
            }
            "--expected-report-digest" => {
                expected_report = Some(parse_hex(
                    args.next()
                        .ok_or("--expected-report-digest requires 64 hex")?,
                    "--expected-report-digest",
                )?)
            }
            "--expected-index" => {
                expected_index = Some(parse_hex(
                    args.next().ok_or("--expected-index requires 64 hex")?,
                    "--expected-index",
                )?)
            }
            "--extract" => {
                extract = Some(PathBuf::from(
                    args.next().ok_or("--extract requires a value")?,
                ))
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    if dir.as_os_str().is_empty() || verifying_key_hex.is_empty() {
        return Err("usage: aak-verify --dir <package> --verifying-key <64 hex> [legacy: --anchor <anchor.json> --now <utc>] [--report-package [--extract <dir>]] [--passphrase-env NAME]".into());
    }
    let key_bytes: [u8; 32] = hex_decode(&verifying_key_hex)
        .map_err(|_| "verifying key must be 64 hex characters")?
        .try_into()
        .map_err(|_| "verifying key must be 64 hex characters")?;
    let verifying_key =
        ed25519_dalek::VerifyingKey::from_bytes(&key_bytes).map_err(|_| "verifying key invalid")?;
    if report_package {
        return verify_report_package(
            &dir,
            &anchor_path,
            &passphrase_env,
            &verifying_key,
            extract.as_deref(),
            (now_utc_s != 0).then_some(now_utc_s),
            expect_mode.as_deref(),
            expected_audit,
            expected_report,
            expected_index,
        );
    }
    if anchor_path.as_os_str().is_empty() || now_utc_s == 0 {
        return Err("legacy mode requires --anchor and --now".into());
    }
    verify_legacy_package(
        &dir,
        &anchor_path,
        &passphrase_env,
        &verifying_key,
        &key_bytes,
        now_utc_s,
    )
}

#[allow(clippy::too_many_arguments)] // CLI parser surface; grouped for readability.
fn verify_report_package(
    dir: &std::path::Path,
    anchor_path: &std::path::Path,
    passphrase_env: &str,
    verifying_key: &ed25519_dalek::VerifyingKey,
    extract: Option<&std::path::Path>,
    now_utc_s: Option<u64>,
    expect_mode: Option<&str>,
    expected_audit: Option<[u8; 16]>,
    expected_report: Option<[u8; 32]>,
    expected_index: Option<[u8; 32]>,
) -> Result<(), String> {
    let passphrase = zeroize::Zeroizing::new(
        std::env::var(passphrase_env)
            .map_err(|_| format!("passphrase environment variable {passphrase_env} is absent"))?,
    );
    if passphrase.trim().is_empty() {
        return Err("passphrase is empty".into());
    }
    let external_anchor = !anchor_path.as_os_str().is_empty();
    let anchor_file = if external_anchor {
        anchor_path.to_path_buf()
    } else {
        dir.join("trust-anchor.json")
    };
    let anchor: TrustAnchor =
        serde_json::from_slice(&std::fs::read(&anchor_file).map_err(|_| "anchor file unreadable")?)
            .map_err(|_| "anchor file invalid")?;
    if !anchor
        .authorities
        .contains(&aak_export::fingerprint(verifying_key))
        || anchor.subject_domain != aak_export::TrustDomain::ExportSigning
    {
        return Err("anchor does not match the verifying key".into());
    }
    let verified = verify_report_package_dir(
        dir,
        Some(passphrase.as_str()),
        verifying_key,
        ReportPackageLimits::V1,
        None,
        extract,
    )
    .map_err(|error| format!("report package verification failed: {error:?}"))?;
    match expect_mode {
        Some("both") if verified.shareable_only => {
            return Err("expected a full publication, found shareable-only".into());
        }
        Some("shareable") if !verified.shareable_only => {
            return Err("expected a shareable-only delivery, found a full publication".into());
        }
        _ => {}
    }
    if expected_audit.is_some_and(|expected| verified.readback.audit_id != expected) {
        return Err("expected audit id mismatch".into());
    }
    if expected_report.is_some_and(|expected| verified.readback.report_digest != expected) {
        return Err("expected report digest mismatch".into());
    }
    if expected_index.is_some_and(|expected| verified.artifact_index_digest != expected) {
        return Err("expected artifact index mismatch".into());
    }
    let (trust, time, freshness, archival, trust_pinned) =
        if let Some(now) = now_utc_s.filter(|_| external_anchor) {
            let mut store = TrustStore::new();
            store
                .install_anchor(anchor.clone(), now)
                .map_err(|_| "anchor refused")?;
            let assessment = store.assess_archival(&verified.signer, now);
            if !matches!(assessment.trust, "TRUSTED" | "TRUSTED_TEST" | "ARCHIVAL") {
                return Err(format!("trust rejected: {}", assessment.trust));
            }
            (
                assessment.trust,
                assessment.time,
                assessment.freshness,
                assessment.trust == "ARCHIVAL",
                true,
            )
        } else {
            (
                if external_anchor {
                    "ANCHOR_MATCHED"
                } else {
                    "SELF_ANCHORED"
                },
                "NOT_ASSESSED",
                "UNKNOWN",
                false,
                external_anchor,
            )
        };
    let readback = &verified.readback;
    let entries: Vec<&str> = readback
        .shareable
        .as_ref()
        .map(|package| {
            package
                .entries
                .iter()
                .map(|entry| entry.relative_path.as_str())
                .collect()
        })
        .unwrap_or_default();
    println!(
        "{}",
        serde_json::json!({
            "mode": "REPORT_PACKAGE",
            "integrity": "VERIFIED",
            "audience": if verified.shareable_only { "SHAREABLE" } else { "BOTH" },
            "trust": trust,
            "time": time,
            "freshness": freshness,
            "archival": archival,
            "trustPinned": trust_pinned,
            "disclosure": "ENCRYPTED_REPORT_PACKAGE",
            "planDigest": hex_encode(&readback.plan_digest),
            "previewDigest": hex_encode(&readback.preview_digest),
            "reportDigest": hex_encode(&readback.report_digest),
            "artifactIndexDigest": hex_encode(&verified.artifact_index_digest),
            "shareableArtifactIndexDigest": hex_encode(&readback.shareable_artifact_index_digest),
            "entries": entries,
            "internalOpened": false,
            "extracted": extract.is_some(),
            "verifyingKey": hex_encode(&verifying_key.to_bytes()),
            "signerFingerprint": hex_encode(&verified.signer.fingerprint),
            "publicationSignatureFile": REPORT_PUBLICATION_SIGNATURE_FILE,
        })
    );
    Ok(())
}

fn verify_legacy_package(
    dir: &std::path::Path,
    anchor_path: &std::path::Path,
    passphrase_env: &str,
    verifying_key: &ed25519_dalek::VerifyingKey,
    key_bytes: &[u8; 32],
    now_utc_s: u64,
) -> Result<(), String> {
    let passphrase = zeroize::Zeroizing::new(
        std::env::var(passphrase_env)
            .map_err(|_| format!("passphrase environment variable {passphrase_env} is absent"))?,
    );
    if passphrase.trim().is_empty() {
        return Err("passphrase is empty".into());
    }
    let anchor: TrustAnchor =
        serde_json::from_slice(&std::fs::read(anchor_path).map_err(|_| "anchor file unreadable")?)
            .map_err(|_| "anchor file invalid")?;
    let mut trust = TrustStore::new();
    trust
        .install_anchor(anchor, now_utc_s)
        .map_err(|_| "anchor refused")?;

    let descriptor: serde_json::Value = serde_json::from_slice(
        &std::fs::read(dir.join("descriptor.json")).map_err(|_| "descriptor unreadable")?,
    )
    .map_err(|_| "descriptor invalid")?;
    let signature_json: serde_json::Value = serde_json::from_slice(
        &std::fs::read(dir.join("manifest.sig.json")).map_err(|_| "signature unreadable")?,
    )
    .map_err(|_| "signature invalid")?;
    let ciphertext =
        std::fs::read(dir.join("ciphertext.bin")).map_err(|_| "ciphertext unreadable")?;
    if descriptor["ciphertext_sha256"].as_str().map(hex_decode)
        != Some(Ok(sha256_digest(&ciphertext).to_vec()))
    {
        return Err("ciphertext digest mismatch".into());
    }
    let manifest_digest = digest_field(&descriptor, "manifest_digest")?;
    let descriptor = CiphertextDescriptor {
        opaque_id: descriptor["opaque_id"]
            .as_str()
            .unwrap_or("export")
            .to_owned(),
        manifest_digest,
        profile: descriptor["profile"]
            .as_str()
            .ok_or("profile missing")?
            .to_owned(),
        ciphertext_sha256: digest_field(&descriptor, "ciphertext_sha256")?,
        size_bytes: u64::try_from(ciphertext.len()).map_err(|_| "size overflow")?,
        signing_fingerprint: digest_field(&descriptor, "signing_fingerprint")?,
        recipient_binding: descriptor["recipient_binding"]
            .as_str()
            .unwrap_or("UNBOUND")
            .to_owned(),
        os_build: descriptor["os_build"]
            .as_str()
            .unwrap_or("UNSPECIFIED")
            .to_owned(),
    };
    let package = ExportPackage {
        manifest_digest,
        signature: SignedArtifact {
            statement_json: signature_json["statement"]
                .as_str()
                .ok_or("statement missing")?
                .to_owned(),
            signature_hex: signature_json["signature"]
                .as_str()
                .ok_or("signature missing")?
                .to_owned(),
            fingerprint: digest_field(&signature_json, "fingerprint")?,
            identity: signature_json
                .get("identity")
                .filter(|value| !value.is_null())
                .cloned()
                .map(serde_json::from_value::<SigningIdentity>)
                .transpose()
                .map_err(|_| "identity invalid")?,
        },
        ciphertext,
        descriptor,
        recipient: None,
    };
    let axes: ReaderAxes = read_package_scrypt_t3(
        &package,
        verifying_key,
        &passphrase,
        &trust,
        now_utc_s,
        ReaderRequest {
            mode: ReaderMode::ExternalSecret,
            os_qualified: true,
            auditor_code_present: false,
        },
    )
    .map_err(|_| "package verification failed")?;
    println!(
        "{}",
        serde_json::json!({
            "mode": "LEGACY_PACKAGE",
            "integrity": axes.integrity,
            "identity": axes.identity,
            "trust": axes.trust,
            "time": axes.time,
            "freshness": axes.freshness,
            "disclosure": axes.disclosure,
            "recipientBinding": package.descriptor.recipient_binding,
            "osBuild": package.descriptor.os_build,
            "encryptionProfile": package.descriptor.profile,
            "verifyingKey": hex_encode(key_bytes),
        })
    );
    Ok(())
}

fn digest_field(value: &serde_json::Value, field: &str) -> Result<[u8; 32], String> {
    let bytes = hex_decode(
        value[field]
            .as_str()
            .ok_or_else(|| format!("{field} missing"))?,
    )
    .map_err(|_| format!("{field} invalid"))?;
    bytes
        .try_into()
        .map_err(|_| format!("{field} must be 32 bytes"))
}
