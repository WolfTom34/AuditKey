//! Validation of the build-time EC qualification manifest.
//!
//! The same validator is used by `build.rs` and by unit tests. It never reads a file: the
//! caller supplies the exact bytes that will be hashed and compiled. It validates shape and
//! identity only; the release scripts additionally verify every evidence artifact hash.

use std::collections::BTreeSet;

use sha2::{Digest, Sha256};

/// Catalogue codes (`REMxx`) admitted in a qualification manifest.
pub const EC_CODES: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 9, 11, 12, 14, 16, 17, 19, 20, 21, 22];

/// Validated manifest digest and qualified catalogue codes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ValidatedManifest {
    /// SHA-256 of the exact manifest bytes.
    pub digest: [u8; 32],
    /// Catalogue codes with a valid `PASS` entry.
    pub qualified_codes: Vec<u8>,
}

/// Manifest validation failure.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ManifestError {
    /// The JSON is unreadable.
    InvalidJson,
    /// The `os` field does not match the target.
    WrongOs,
    /// The `build` field does not match the reference build.
    WrongBuild,
    /// The `actions` array is absent.
    NoActions,
    /// An action identifier is not `REMnn` or not a known EC.
    UnknownId {
        /// Zero-based action index.
        index: usize,
        /// Raw identifier.
        id: String,
    },
    /// The same action appears twice.
    DuplicateId {
        /// Duplicated identifier.
        id: String,
    },
    /// The result is not `PASS`, `FAIL`, or `SKIP`.
    UnknownResult {
        /// Action identifier.
        id: String,
        /// Raw result.
        result: String,
    },
    /// A `PASS` entry has no valid evidence digest.
    MissingEvidence {
        /// Action identifier.
        id: String,
    },
    /// A `PASS` entry has an unsafe artifact path.
    UnsafeArtifact {
        /// Action identifier.
        id: String,
    },
    /// A `FAIL`/`SKIP` entry has no reason.
    MissingReason {
        /// Action identifier.
        id: String,
    },
}

/// Validates a manifest against the expected OS and reference build.
///
/// # Errors
/// Returns [`ManifestError`] for any structural, identity, digest, artifact, or reason failure.
pub fn validate(
    bytes: &[u8],
    expected_os: &str,
    expected_build: &str,
) -> Result<ValidatedManifest, ManifestError> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| ManifestError::InvalidJson)?;
    if value.get("os").and_then(serde_json::Value::as_str) != Some(expected_os) {
        return Err(ManifestError::WrongOs);
    }
    if value.get("build").and_then(serde_json::Value::as_str) != Some(expected_build) {
        return Err(ManifestError::WrongBuild);
    }
    let actions = value
        .get("actions")
        .and_then(serde_json::Value::as_array)
        .ok_or(ManifestError::NoActions)?;

    let mut qualified = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, action) in actions.iter().enumerate() {
        let id = action
            .get("id")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| ManifestError::UnknownId {
                index,
                id: "<missing>".to_owned(),
            })?;
        let code = id
            .strip_prefix("REM")
            .filter(|digits| digits.len() == 2 && digits.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|digits| digits.parse::<u8>().ok())
            .filter(|code| EC_CODES.contains(code))
            .ok_or_else(|| ManifestError::UnknownId {
                index,
                id: id.to_owned(),
            })?;
        if !seen.insert(code) {
            return Err(ManifestError::DuplicateId { id: id.to_owned() });
        }
        let result = action
            .get("result")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| ManifestError::UnknownResult {
                id: id.to_owned(),
                result: "<missing>".to_owned(),
            })?;
        match result {
            "PASS" => {
                let digest_ok = action
                    .get("evidenceSha256")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|digest| {
                        digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
                    });
                let artifact_ok = action
                    .get("artifact")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|artifact| {
                        !artifact.is_empty()
                            && artifact.len() <= 512
                            && !artifact.contains("..")
                            && !artifact.starts_with('/')
                    });
                if !digest_ok {
                    return Err(ManifestError::MissingEvidence { id: id.to_owned() });
                }
                if !artifact_ok {
                    return Err(ManifestError::UnsafeArtifact { id: id.to_owned() });
                }
                qualified.push(code);
            }
            "FAIL" | "SKIP" => {
                let reason_ok = action
                    .get("reason")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|reason| !reason.trim().is_empty());
                if !reason_ok {
                    return Err(ManifestError::MissingReason { id: id.to_owned() });
                }
            }
            _ => {
                return Err(ManifestError::UnknownResult {
                    id: id.to_owned(),
                    result: result.to_owned(),
                });
            }
        }
    }

    let digest: [u8; 32] = Sha256::digest(bytes).into();
    Ok(ValidatedManifest {
        digest,
        qualified_codes: qualified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(actions: &str) -> String {
        format!(r#"{{"os":"macos","build":"26B131","actions":[{actions}]}}"#)
    }

    const PASS: &str = r#"{"id":"REM16","result":"PASS","evidenceSha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","artifact":"reports/qualification/macos/REM16.json"}"#;

    #[test]
    fn accepts_a_valid_manifest() {
        let validated = validate(manifest(PASS).as_bytes(), "macos", "26B131").expect("valid");
        assert_eq!(validated.qualified_codes, vec![16]);
        assert_eq!(validated.digest.len(), 32);
    }

    #[test]
    fn refuses_os_build_and_shape_errors() {
        assert_eq!(
            validate(manifest(PASS).as_bytes(), "windows", "26B131"),
            Err(ManifestError::WrongOs)
        );
        assert_eq!(
            validate(manifest(PASS).as_bytes(), "macos", "26B132"),
            Err(ManifestError::WrongBuild)
        );
        assert_eq!(
            validate(b"not json", "macos", "26B131"),
            Err(ManifestError::InvalidJson)
        );
        assert_eq!(
            validate(br#"{"os":"macos","build":"26B131"}"#, "macos", "26B131"),
            Err(ManifestError::NoActions)
        );
    }

    #[test]
    fn refuses_bad_ids_results_and_evidence() {
        assert_eq!(
            validate(
                manifest(r#"{"id":"REM08","result":"PASS"}"#).as_bytes(),
                "macos",
                "26B131"
            ),
            Err(ManifestError::UnknownId {
                index: 0,
                id: "REM08".into()
            })
        );
        assert_eq!(
            validate(
                manifest(r#"{"id":"REM1","result":"PASS"}"#).as_bytes(),
                "macos",
                "26B131"
            ),
            Err(ManifestError::UnknownId {
                index: 0,
                id: "REM1".into()
            })
        );
        assert_eq!(
            validate(
                manifest(&format!("{PASS},{PASS}")).as_bytes(),
                "macos",
                "26B131"
            ),
            Err(ManifestError::DuplicateId { id: "REM16".into() })
        );
        assert_eq!(
            validate(
                manifest(r#"{"id":"REM16","result":"MAYBE"}"#).as_bytes(),
                "macos",
                "26B131"
            ),
            Err(ManifestError::UnknownResult {
                id: "REM16".into(),
                result: "MAYBE".into()
            })
        );
        assert_eq!(
            validate(
                manifest(r#"{"id":"REM16","result":"PASS"}"#).as_bytes(),
                "macos",
                "26B131"
            ),
            Err(ManifestError::MissingEvidence { id: "REM16".into() })
        );
        assert_eq!(
            validate(
                manifest(r#"{"id":"REM16","result":"PASS","evidenceSha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","artifact":"../x"}"#)
                    .as_bytes(),
                "macos",
                "26B131"
            ),
            Err(ManifestError::UnsafeArtifact { id: "REM16".into() })
        );
        assert_eq!(
            validate(
                manifest(r#"{"id":"REM16","result":"SKIP"}"#).as_bytes(),
                "macos",
                "26B131"
            ),
            Err(ManifestError::MissingReason { id: "REM16".into() })
        );
    }
}
