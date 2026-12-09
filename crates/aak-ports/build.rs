use std::path::{Path, PathBuf};

#[path = "src/ec_qualification_manifest.rs"]
mod manifest;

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

    let validated = manifest::validate(&bytes, os, expected_build).unwrap_or_else(|error| {
        panic!(
            "invalid EC qualification manifest {}: {error:?}",
            manifest_path.display()
        )
    });
    if require && validated.qualified_codes.is_empty() {
        panic!("EC qualification manifest contains no PASS action");
    }
    write_module(
        &output,
        os,
        expected_build,
        validated.digest,
        &validated.qualified_codes,
    );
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
