//! D4: the embedded G-01 registry is hash-verified before use.

use aak_core::{verify_and_parse, RuleCatalog, RulesetError};

const G01: &str = include_str!("../../../rules/v1/g01.toml");
const MANIFEST: &str = include_str!("../../../rules/v1/manifest.toml");
const MANIFEST_SHA: &str = include_str!("../../../rules/v1/MANIFEST.sha256");

#[test]
fn verified_registry_loads_and_exposes_its_version() {
    let ruleset = verify_and_parse(G01, MANIFEST, MANIFEST_SHA).expect("verified ruleset");
    assert_eq!(ruleset.ruleset_version, 1);
    assert_eq!(ruleset.control.len(), 50);
    let catalog = RuleCatalog::from_toml(G01, MANIFEST, MANIFEST_SHA).expect("catalog");
    assert_eq!(catalog.version(), 1);
}

#[test]
fn tampered_ruleset_is_rejected_before_parsing() {
    let tampered = G01.replace("id = \"H-01\"", "id = \"H-99\"");
    assert!(matches!(
        verify_and_parse(&tampered, MANIFEST, MANIFEST_SHA),
        Err(RulesetError::HashMismatch { .. })
    ));
}

#[test]
fn embedded_catalog_is_valid() {
    let catalog = RuleCatalog::embedded().expect("embedded catalog");
    assert_eq!(catalog.version(), 1);
}
