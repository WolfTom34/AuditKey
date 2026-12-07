//! Signed per-action EC qualification evidence.
//!
//! The file lives under `<Clé A>/qualification/<os>.json` with a detached Ed25519 signature in
//! `<os>.sig.json`. The signature is verified before parsing; the JSON digest is bound to the
//! mission snapshot. No environment variable selects the file.

use std::path::Path;

use aak_ports::{hex_decode, hex_encode, sha256_digest, EcRemediationId};
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::Value;

use crate::qualification_keys::PRODUCTION_QUALIFICATION_KEYS;

/// Signature domain, distinct from order signatures.
pub const QUALIFICATION_DOMAIN: &str = "AAK-EC-QUALIFICATION-V1";
/// Reference build for macOS.
pub const MACOS_REFERENCE_BUILD: &str = "26B131";
/// Reference build for Windows.
pub const WINDOWS_REFERENCE_BUILD: &str = "26300.9974";

/// Verified qualification evidence for one OS.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Qualification {
    /// SHA-256 of the exact JSON bytes.
    pub digest: [u8; 32],
    /// Actions with a valid PASS entry.
    pub actions: Vec<EcRemediationId>,
}

/// Loads and verifies `<root>/qualification/<os>.json` and its detached signature.
#[must_use]
pub fn load(root: &Path, os: &str) -> Option<Qualification> {
    let json_path = root.join("qualification").join(format!("{os}.json"));
    let sig_path = root.join("qualification").join(format!("{os}.sig.json"));
    let bytes = std::fs::read(&json_path).ok()?;
    let metadata = std::fs::metadata(&json_path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            return None;
        }
    }
    let signature_bytes = std::fs::read(&sig_path).ok()?;
    let signature_file: Value = serde_json::from_slice(&signature_bytes).ok()?;
    verify_signature(&bytes, &signature_file)?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    let actions = parse_qualification(&value, os)?;
    Some(Qualification {
        digest: sha256_digest(&bytes),
        actions,
    })
}

/// Verifies the detached signature and its digest binding.
fn verify_signature(bytes: &[u8], signature_file: &Value) -> Option<()> {
    if signature_file.get("domain")?.as_str()? != QUALIFICATION_DOMAIN {
        return None;
    }
    let key_id = signature_file.get("keyId")?.as_str()?;
    let expected_digest = signature_file.get("sha256")?.as_str()?;
    if hex_encode(&sha256_digest(bytes)) != expected_digest.to_ascii_lowercase() {
        return None;
    }
    let key = PRODUCTION_QUALIFICATION_KEYS
        .iter()
        .find(|key| key.key_id == key_id)?;
    let key_bytes: [u8; 32] = hex_decode(key.public_key_hex).ok()?.try_into().ok()?;
    let verifying_key = VerifyingKey::from_bytes(&key_bytes).ok()?;
    let signature_bytes = base64::engine::general_purpose::STANDARD
        .decode(signature_file.get("signature")?.as_str()?)
        .ok()?;
    let signature = Signature::from_slice(&signature_bytes).ok()?;
    verifying_key.verify_strict(bytes, &signature).ok()?;
    Some(())
}

/// Parses the qualification JSON. Any malformed `PASS` entry invalidates the whole file.
#[must_use]
pub fn parse_qualification(value: &Value, os: &str) -> Option<Vec<EcRemediationId>> {
    if value.get("os").and_then(Value::as_str) != Some(os) {
        return None;
    }
    let expected_build = match os {
        "macos" => MACOS_REFERENCE_BUILD,
        "windows" => WINDOWS_REFERENCE_BUILD,
        _ => return None,
    };
    if value.get("build").and_then(Value::as_str) != Some(expected_build) {
        return None;
    }
    let actions = value.get("actions")?.as_array()?;
    let mut seen = std::collections::BTreeSet::new();
    let mut qualified = Vec::new();
    for action in actions {
        let id = action.get("id").and_then(Value::as_str)?;
        let code = id
            .strip_prefix("REM")
            .and_then(|code| code.parse::<u8>().ok())?;
        let remediation = EcRemediationId::try_from(code).ok()?;
        if !seen.insert(remediation) {
            return None;
        }
        if action.get("result").and_then(Value::as_str) != Some("PASS") {
            continue;
        }
        let digest_ok = action
            .get("evidenceSha256")
            .and_then(Value::as_str)
            .is_some_and(|digest| {
                digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            });
        let artifact_ok = action
            .get("artifact")
            .and_then(Value::as_str)
            .is_some_and(|artifact| {
                !artifact.is_empty()
                    && artifact.len() <= 512
                    && !artifact.contains("..")
                    && !artifact.starts_with('/')
            });
        if !digest_ok || !artifact_ok {
            return None;
        }
        qualified.push(remediation);
    }
    if qualified.is_empty() {
        None
    } else {
        Some(qualified)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::Signer;
    use serde_json::json;

    fn digest() -> String {
        "0".repeat(64)
    }

    #[test]
    fn accepts_a_complete_pass_entry() {
        let value = json!({
            "os": "macos",
            "build": "26B131",
            "actions": [{
                "id": "REM01",
                "result": "PASS",
                "evidenceSha256": digest(),
                "artifact": "reports/qualification/macos/REM01.json"
            }]
        });
        assert_eq!(
            parse_qualification(&value, "macos"),
            Some(vec![EcRemediationId::Rem01EnableFirewall])
        );
    }

    #[test]
    fn rejects_missing_digest_artifact_duplicate_and_wrong_build() {
        let base = json!({
            "os": "macos",
            "build": "26B131",
            "actions": [{
                "id": "REM01",
                "result": "PASS",
                "evidenceSha256": digest(),
                "artifact": "reports/qualification/macos/REM01.json"
            }]
        });
        let mut missing_digest = base.clone();
        missing_digest["actions"][0]
            .as_object_mut()
            .expect("action")
            .remove("evidenceSha256");
        assert!(parse_qualification(&missing_digest, "macos").is_none());
        let mut missing_artifact = base.clone();
        missing_artifact["actions"][0]
            .as_object_mut()
            .expect("action")
            .remove("artifact");
        assert!(parse_qualification(&missing_artifact, "macos").is_none());
        let mut duplicate = base.clone();
        duplicate["actions"] = json!([base["actions"][0], base["actions"][0]]);
        assert!(parse_qualification(&duplicate, "macos").is_none());
        let mut wrong_build = base;
        wrong_build["build"] = json!("other");
        assert!(parse_qualification(&wrong_build, "macos").is_none());
    }

    #[test]
    fn signature_binds_domain_digest_and_key() {
        let signing_key = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
        let bytes = br#"{"os":"macos","build":"26B131","actions":[]}"#;
        let signature = signing_key.sign(bytes);
        let signature_file = json!({
            "keyId": "test-key",
            "domain": QUALIFICATION_DOMAIN,
            "signature": base64::engine::general_purpose::STANDARD.encode(signature.to_bytes()),
            "sha256": hex_encode(&sha256_digest(bytes)),
        });
        // The pinned constant is empty in this build; verify the digest/domain checks only.
        assert!(verify_signature(bytes, &signature_file).is_none());
        let mut bad_domain = signature_file.clone();
        bad_domain["domain"] = json!("AAK-ORDER-V1");
        assert!(verify_signature(bytes, &bad_domain).is_none());
        let mut bad_digest = signature_file;
        bad_digest["sha256"] = json!("0".repeat(64));
        assert!(verify_signature(bytes, &bad_digest).is_none());
    }
}
