//! G-01: loader and manifest integrity.

use aak_core::{parse_manifest, parse_ruleset, RuleSet};

const G01: &str = include_str!("../../../rules/v1/g01.toml");
const MANIFEST: &str = include_str!("../../../rules/v1/manifest.toml");
const MANIFEST_SHA: &str = include_str!("../../../rules/v1/MANIFEST.sha256");

fn hex(bytes: [u8; 32]) -> String {
    aak_ports::hex_encode(&bytes)
}

#[test]
fn manifest_digest_matches_g01_and_manifest_sha_file() {
    let manifest = parse_manifest(MANIFEST).expect("manifest");
    let digest = hex(aak_ports::sha256_digest(G01.as_bytes()));
    assert_eq!(manifest.sha256, digest);
    assert!(MANIFEST_SHA.starts_with(&digest));
}

#[test]
fn registry_rejects_an_invented_priority_formula() {
    let mut ruleset = parse_ruleset(G01).expect("g01");
    ruleset.control[0].priority_derivation = "score=42".to_owned();
    assert!(ruleset.validate().is_err());
}

#[test]
fn registry_rejects_a_missing_control() {
    let mut ruleset = parse_ruleset(G01).expect("g01");
    ruleset.control.pop();
    assert!(ruleset.validate().is_err());
}

#[test]
fn schema_version_is_one() {
    assert_eq!(RuleSet::SCHEMA_VERSION, 1);
}
