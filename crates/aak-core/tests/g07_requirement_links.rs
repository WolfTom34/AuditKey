//! G-07: every requirement has a documentation/code/test link; statuses are honest.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::Deserialize;

const TRACE: &str = include_str!("../../../docs/aak/g07/traceability.toml");

#[derive(Deserialize)]
struct Matrix {
    version: u16,
    requirement: Vec<Requirement>,
}

#[derive(Deserialize)]
struct Requirement {
    id: String,
    title: String,
    status: String,
    #[serde(default)]
    docs: Vec<String>,
    #[serde(default)]
    code: Vec<String>,
    #[serde(default)]
    tests: Vec<String>,
    #[serde(default)]
    notes: String,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("repo root")
        .to_path_buf()
}

fn require_all(ids: &BTreeSet<&str>, expected: impl IntoIterator<Item = String>) -> Vec<String> {
    expected
        .into_iter()
        .filter(|id| !ids.contains(id.as_str()))
        .collect()
}

#[test]
fn every_required_family_is_present_and_unique() {
    let matrix: Matrix = toml::from_str(TRACE).expect("traceability TOML");
    assert_eq!(matrix.version, 1);
    assert_eq!(matrix.requirement.len(), 161);
    let ids: BTreeSet<&str> = matrix
        .requirement
        .iter()
        .map(|requirement| requirement.id.as_str())
        .collect();
    assert_eq!(ids.len(), matrix.requirement.len(), "duplicate IDs");

    let mut expected = Vec::new();
    expected.extend((1..=11).map(|i| format!("Q{i}")));
    expected.extend((1..=16).map(|i| format!("OD-{i}")));
    expected.extend((1..=9).map(|i| format!("V{i}")));
    expected.extend((1..=7).map(|i| format!("A{i}")));
    expected.extend((1..=7).map(|i| format!("1A-{i:02}")));
    expected.extend((1..=7).map(|i| format!("G-{i:02}")));
    expected.push("AP-01".to_string());
    expected.extend((0..=52).map(|i| format!("P{i}")));
    expected.extend((1..=26).map(|i| format!("H-{i:02}")));
    expected.extend((1..=24).map(|i| format!("R-{i:02}")));
    let missing = require_all(&ids, expected);
    assert!(missing.is_empty(), "missing requirements: {missing:?}");
}

#[test]
fn every_link_target_exists() {
    let matrix: Matrix = toml::from_str(TRACE).expect("traceability TOML");
    let root = repo_root();
    for requirement in &matrix.requirement {
        assert!(
            !requirement.docs.is_empty()
                || !requirement.code.is_empty()
                || !requirement.tests.is_empty(),
            "{} has no link",
            requirement.id
        );
        for path in requirement.docs.iter().chain(&requirement.code) {
            assert!(
                root.join(path).exists(),
                "{} references missing path {path}",
                requirement.id
            );
        }
        for test in &requirement.tests {
            if test.starts_with("cargo ") {
                continue;
            }
            assert!(
                root.join(test).exists(),
                "{} references missing test {test}",
                requirement.id
            );
        }
    }
}

#[test]
fn statuses_have_the_required_evidence() {
    let matrix: Matrix = toml::from_str(TRACE).expect("traceability TOML");
    for requirement in &matrix.requirement {
        match requirement.status.as_str() {
            "IMPLEMENTED" => {
                assert!(!requirement.code.is_empty(), "{}", requirement.id);
                assert!(!requirement.tests.is_empty(), "{}", requirement.id);
            }
            "PARTIAL" => {
                assert!(!requirement.code.is_empty(), "{}", requirement.id);
                assert!(!requirement.tests.is_empty(), "{}", requirement.id);
            }
            "DECIDED" => assert!(!requirement.docs.is_empty(), "{}", requirement.id),
            "DEFERRED" | "OPEN" => assert!(
                !requirement.notes.is_empty(),
                "{} must explain its deferral",
                requirement.id
            ),
            other => panic!("{} has unknown status {other}", requirement.id),
        }
        assert!(!requirement.title.is_empty(), "{}", requirement.id);
    }
}

#[test]
fn g01_controls_are_linked_to_the_registry_and_tests() {
    let matrix: Matrix = toml::from_str(TRACE).expect("traceability TOML");
    let g01 = matrix
        .requirement
        .iter()
        .find(|requirement| requirement.id == "G-01")
        .expect("G-01");
    assert!(g01
        .docs
        .iter()
        .any(|path| path.contains("AAK_G01_Registre")));
    assert!(g01.code.iter().any(|path| path == "rules/v1/g01.toml"));
    assert!(g01
        .tests
        .iter()
        .any(|path| path.contains("g01_every_control_has_rule_or_na")));
}
