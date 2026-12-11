//! PR0: the production acceptance replaces G-08 and keeps the coverage arithmetic explicit.

use std::path::PathBuf;

const ACCEPTANCE: &str = include_str!("../../../docs/ACCEPTANCE-PRODUCTION.md");
const SCOPE: &str = include_str!("../../../docs/PRODUCTION-SCOPE.md");
const PLAN: &str = include_str!("../../../docs/PRODUCTION-PLAN.md");

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("repo root")
        .to_path_buf()
}

#[test]
fn acceptance_covers_all_host_and_network_controls() {
    for index in 1..=26 {
        assert!(
            ACCEPTANCE.contains(&format!("H{index:02}")),
            "missing H{index:02}"
        );
    }
    for index in 1..=24 {
        assert!(
            ACCEPTANCE.contains(&format!("R{index:02}")),
            "missing R{index:02}"
        );
    }
    for index in 1..=6 {
        assert!(
            ACCEPTANCE.contains(&format!("REM{index:02}")),
            "missing REM{index:02}"
        );
    }
}

#[test]
fn coverage_arithmetic_is_explicit_for_both_os() {
    assert!(ACCEPTANCE.contains("22"), "macOS denominator missing");
    assert!(ACCEPTANCE.contains("16/22"), "macOS target missing");
    assert!(ACCEPTANCE.contains("72,7"), "macOS rate missing");
    assert!(ACCEPTANCE.contains("25"), "Windows denominator missing");
    assert!(ACCEPTANCE.contains("18/25"), "Windows target missing");
    assert!(ACCEPTANCE.contains("72,0"), "Windows rate missing");
    assert!(ACCEPTANCE.contains("No-Go"), "No-Go rule missing");
}

#[test]
fn windows_host_coverage_arithmetic_matches_manifest() {
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../capabilities/v1/manifest.json"))
            .expect("manifest json");
    let entries = manifest["entries"].as_array().expect("entries");
    let rows: Vec<&serde_json::Value> = entries
        .iter()
        .filter(|entry| {
            entry["function"]
                .as_str()
                .is_some_and(|name| name.starts_with('H'))
                && entry["os"] == "WINDOWS"
                && entry["osVersion"] == "WINDOWS_11_26H2"
        })
        .collect();
    assert_eq!(rows.len(), 26, "Windows host catalogue");
    let unavailable: Vec<&str> = rows
        .iter()
        .filter(|entry| entry["status"] == "UNAVAILABLE")
        .filter_map(|entry| entry["function"].as_str())
        .collect();
    assert_eq!(unavailable, vec!["H23"], "only H23 is out of product");
    let denominator = rows.len() - unavailable.len();
    let candidates = rows
        .iter()
        .filter(|entry| entry["status"] == "IMPLEMENTED_UNTESTED")
        .count();
    assert_eq!(denominator, 25);
    assert_eq!(candidates, 23);
    let target = (denominator * 7).div_ceil(10);
    assert_eq!(target, 18, "70 % rounded up");
}

#[test]
fn g08_is_retired_and_replaced_by_acceptance() {
    assert!(ACCEPTANCE.contains("G-08 est retiré"));
    assert!(
        !ACCEPTANCE.contains("QUALIFICATION-STATUS.md"),
        "legacy status referenced"
    );
    assert!(SCOPE.contains("G-08"));
    assert!(PLAN.contains("Validated"));
}

#[test]
fn production_documents_exist() {
    let root = repo_root();
    for path in [
        "docs/PRODUCTION-PLAN.md",
        "docs/PRODUCTION-SCOPE.md",
        "docs/ACCEPTANCE-PRODUCTION.md",
        "docs/DECISIONS.md",
    ] {
        assert!(root.join(path).exists(), "missing {path}");
    }
}
