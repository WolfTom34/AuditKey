//! G-01: the P1–P4 default table is arbitrated and traceable; no numeric formula is invented.

use std::collections::BTreeMap;

use aak_core::{parse_ruleset, ControlKind};

const G01: &str = include_str!("../../../rules/v1/g01.toml");

#[test]
fn every_control_has_a_traceable_default_priority() {
    let ruleset = parse_ruleset(G01).expect("parse g01");
    assert_eq!(ruleset.control.len(), 50);
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in &ruleset.control {
        assert!(
            matches!(entry.priority_default.as_str(), "P1" | "P2" | "P3" | "P4"),
            "{}",
            entry.id
        );
        assert!(
            entry.priority_derivation == "SOURCE:G01-ARB-2026-11-10"
                || entry.priority_derivation == "SOURCE:OD-17-2026-11-17",
            "{} must reference a traceable priority source",
            entry.id
        );
        *counts.entry(entry.priority_default.as_str()).or_default() += 1;
    }
    assert_eq!(counts.get("P1"), Some(&18));
    assert_eq!(counts.get("P2"), Some(&11));
    assert_eq!(counts.get("P3"), Some(&12));
    assert_eq!(counts.get("P4"), Some(&9));
}

#[test]
fn unresolved_controls_keep_their_motivated_blockers() {
    let ruleset = parse_ruleset(G01).expect("parse g01");
    let unresolved: Vec<_> = ruleset
        .control
        .iter()
        .filter(|entry| entry.kind == ControlKind::PolicyUnresolved)
        .map(|entry| entry.id.as_str())
        .collect();
    assert_eq!(
        unresolved,
        ["R-02", "R-10", "R-12", "R-13", "R-15", "R-21", "R-22", "H-11"]
    );
    for entry in ruleset
        .control
        .iter()
        .filter(|entry| entry.kind == ControlKind::PolicyUnresolved)
    {
        assert!(entry.blocked_by.is_some(), "{}", entry.id);
    }
}

#[test]
fn arbitrated_thresholds_are_explicit_for_the_seven_controls() {
    let ruleset = parse_ruleset(G01).expect("parse g01");
    for id in ["R-01", "R-03", "R-12", "R-13", "H-07", "H-12", "H-14"] {
        let entry = ruleset
            .control
            .iter()
            .find(|entry| entry.id == id)
            .expect("control");
        assert!(
            entry
                .threshold
                .as_deref()
                .is_some_and(|value| !value.is_empty()),
            "{id} must carry its arbitrated threshold"
        );
    }
}
