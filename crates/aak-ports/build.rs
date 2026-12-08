use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

const EC_CODES: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 9, 11, 12, 14, 16, 17, 19, 20, 21, 22];

fn main() {
    println!("cargo:rerun-if-env-changed=AAK_REQUIRE_EC_QUALIFICATION");
    build_ec_qualification();
}

/// Compiles the signed-off EC qualification manifest into the candidate.
///
/// The manifest is a build input, not a runtime file. A missing manifest yields an empty
/// allowlist (all EC refused in PRODUCTION) unless `AAK_REQUIRE_EC_QUALIFICATION=1`, in which
/// case the release build fails. A malformed manifest always fails the build.
fn build_ec_qualification() {
    let manifest_dir = PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by cargo"),
    );
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let (os, expected_build) = match target_os.as_str() {
        "macos" => ("macos", "26B131"),
        "windows" => ("windows", "26300.9974"),
        _ => ("other", ""),
    };
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let output = out_dir.join("ec_qualification.rs");
    let require = std::env::var("AAK_REQUIRE_EC_QUALIFICATION").as_deref() == Ok("1");

    if os == "other" {
        write_module(&output, os, expected_build, [0u8; 32], &[]);
        return;
    }

    let repository_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("crates/aak-ports has a repository root");
    let manifest_path = repository_root
        .join("qualification")
        .join(format!("{os}.json"));
    if manifest_path.exists() {
        println!("cargo:rerun-if-changed={}", manifest_path.display());
    }
    println!(
        "cargo:rerun-if-changed={}",
        manifest_path.parent().unwrap_or(Path::new(".")).display()
    );

    let Ok(bytes) = std::fs::read(&manifest_path) else {
        if require {
            panic!(
                "EC qualification manifest is required but missing: {}",
                manifest_path.display()
            );
        }
        write_module(&output, os, expected_build, [0u8; 32], &[]);
        return;
    };

    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        panic!(
            "invalid EC qualification manifest {}: {error}",
            manifest_path.display()
        )
    });
    if value.get("os").and_then(serde_json::Value::as_str) != Some(os) {
        panic!(
            "EC qualification manifest {} targets a different OS",
            manifest_path.display()
        );
    }
    if value.get("build").and_then(serde_json::Value::as_str) != Some(expected_build) {
        panic!(
            "EC qualification manifest {} targets a different OS build",
            manifest_path.display()
        );
    }
    let actions = value
        .get("actions")
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| {
            panic!(
                "EC qualification manifest {} has no actions array",
                manifest_path.display()
            )
        });

    let mut qualified = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for action in actions {
        let id = action
            .get("id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_else(|| panic!("qualification action without id"));
        let code = id
            .strip_prefix("REM")
            .filter(|digits| digits.len() == 2 && digits.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|digits| digits.parse::<u8>().ok())
            .filter(|code| EC_CODES.contains(code))
            .unwrap_or_else(|| panic!("unknown EC identifier in qualification manifest: {id}"));
        if !seen.insert(code) {
            panic!("duplicate EC identifier in qualification manifest: {id}");
        }
        let result = action
            .get("result")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_else(|| panic!("qualification action {id} has no result"));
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
                    panic!("qualification action {id} has no valid evidence digest");
                }
                if !artifact_ok {
                    panic!("qualification action {id} has no safe artifact");
                }
                qualified.push(code);
            }
            "FAIL" | "SKIP" => {
                let reason_ok = action
                    .get("reason")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|reason| !reason.trim().is_empty());
                if !reason_ok {
                    panic!("qualification action {id} {result} requires a reason");
                }
            }
            other => panic!("unknown qualification result for {id}: {other}"),
        }
    }

    if require && qualified.is_empty() {
        panic!("EC qualification manifest contains no PASS action");
    }

    let digest: [u8; 32] = Sha256::digest(&bytes).into();
    write_module(&output, os, expected_build, digest, &qualified);
}

fn write_module(output: &Path, os: &str, build: &str, digest: [u8; 32], qualified: &[u8]) {
    let digest = digest
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let codes = qualified
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let module = format!(
        r#"/// Target OS of the compiled qualification manifest.
pub const QUALIFICATION_OS: &str = {os:?};
/// Reference OS build of the compiled qualification manifest.
pub const QUALIFICATION_BUILD: &str = {build:?};
/// SHA-256 of the exact qualification manifest bytes compiled into this candidate.
pub const QUALIFICATION_EVIDENCE_DIGEST: [u8; 32] = [{digest}];
/// Catalogue codes (`REMxx`) qualified for PRODUCTION execution.
pub const QUALIFIED_CODES: &[u8] = &[{codes}];
/// Returns whether `code` is qualified in this candidate.
#[must_use]
pub fn is_qualified(code: u8) -> bool {{
    QUALIFIED_CODES.contains(&code)
}}
/// Returns the typed qualified actions.
#[must_use]
pub fn qualified_actions() -> Vec<crate::EcRemediationId> {{
    QUALIFIED_CODES
        .iter()
        .filter_map(|code| crate::EcRemediationId::try_from(*code).ok())
        .collect()
}}
"#
    );
    std::fs::write(output, module).expect("write generated EC qualification module");
}
