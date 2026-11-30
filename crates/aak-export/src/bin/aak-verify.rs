//! Portable T1.1 export verifier (macOS/Windows, no network, no `Clé A`).
//!
//! It verifies a `SECRET-SCRYPT-V1` package directory, the detached Ed25519 signature, and the
//! pinned trust-anchor package. The passphrase is read from an environment variable and never
//! printed or written.

use aak_export::{
    read_package_scrypt_t3, CiphertextDescriptor, ExportPackage, ReaderAxes, ReaderMode,
    ReaderRequest, SignedArtifact, SigningIdentity, TrustAnchor, TrustStore,
};
use aak_ports::{hex_decode, hex_encode, sha256_digest};
use std::path::PathBuf;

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
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    if dir.as_os_str().is_empty()
        || anchor_path.as_os_str().is_empty()
        || verifying_key_hex.is_empty()
        || now_utc_s == 0
    {
        return Err("usage: aak-verify --dir <package> --anchor <anchor.json> --verifying-key <64 hex> --now <utc> [--passphrase-env NAME]".into());
    }
    let passphrase = std::env::var(&passphrase_env)
        .map_err(|_| format!("passphrase environment variable {passphrase_env} is absent"))?;
    if passphrase.trim().is_empty() {
        return Err("passphrase is empty".into());
    }
    let anchor: TrustAnchor =
        serde_json::from_slice(&std::fs::read(&anchor_path).map_err(|_| "anchor file unreadable")?)
            .map_err(|_| "anchor file invalid")?;
    let mut trust = TrustStore::new();
    trust
        .install_anchor(anchor, now_utc_s)
        .map_err(|_| "anchor refused")?;
    let key_bytes: [u8; 32] = hex_decode(&verifying_key_hex)
        .map_err(|_| "verifying key must be 64 hex characters")?
        .try_into()
        .map_err(|_| "verifying key must be 64 hex characters")?;
    let verifying_key =
        ed25519_dalek::VerifyingKey::from_bytes(&key_bytes).map_err(|_| "verifying key invalid")?;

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
        &verifying_key,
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
            "integrity": axes.integrity,
            "identity": axes.identity,
            "trust": axes.trust,
            "time": axes.time,
            "freshness": axes.freshness,
            "disclosure": axes.disclosure,
            "recipientBinding": package.descriptor.recipient_binding,
            "osBuild": package.descriptor.os_build,
            "encryptionProfile": package.descriptor.profile,
            "verifyingKey": hex_encode(&key_bytes),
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
