//! G-01: every one of the 50 controls is registered, with an explicit rule, informative status,
//! or motivated `POLICY_UNRESOLVED` entry.

use std::collections::BTreeSet;

use aak_core::{parse_ruleset, ControlKind, ControlStatus, RuleSet};

const G01: &str = include_str!("../../../rules/v1/g01.toml");

#[test]
fn all_50_controls_have_an_explicit_registry_entry() {
    let ruleset: RuleSet = parse_ruleset(G01).expect("parse g01");
    assert_eq!(ruleset.validate(), Ok(()));
    assert_eq!(ruleset.control.len(), 50);

    let ids: BTreeSet<&str> = ruleset
        .control
        .iter()
        .map(|entry| entry.id.as_str())
        .collect();
    for index in 1..=24u8 {
        assert!(ids.contains(format!("R-{index:02}").as_str()));
    }
    for index in 1..=26u8 {
        assert!(ids.contains(format!("H-{index:02}").as_str()));
    }

    for entry in &ruleset.control {
        assert!(!entry.source_ref.is_empty(), "{} source", entry.id);
        assert!(!entry.rationale.is_empty(), "{} rationale", entry.id);
        if entry.kind != ControlKind::OutOfScopeProduct {
            assert!(!entry.facts_required.is_empty(), "{} facts", entry.id);
        }
        match entry.kind {
            ControlKind::Rule => assert_eq!(entry.status, ControlStatus::DocumentedPartial),
            ControlKind::Informative => assert_eq!(entry.status, ControlStatus::Informative),
            ControlKind::PolicyUnresolved => {
                assert_eq!(entry.status, ControlStatus::PolicyUnresolved);
                assert!(
                    entry
                        .blocked_by
                        .as_deref()
                        .is_some_and(|reason| !reason.is_empty()),
                    "{} must explain why it is unresolved",
                    entry.id
                );
            }
            ControlKind::OutOfScopeProduct => {
                assert_eq!(entry.status, ControlStatus::OutOfScopeProduct);
                assert_eq!(entry.outcome, "OUT_OF_SCOPE_PRODUCT");
            }
        }
    }
}

#[test]
fn h15_is_the_explicit_macos_not_applicable_case() {
    let ruleset = parse_ruleset(G01).expect("parse g01");
    let h15 = ruleset
        .control
        .iter()
        .find(|entry| entry.id == "H-15")
        .expect("H-15");
    assert!(h15.is_na_on("macos"));
    assert!(!h15.is_na_on("windows"));
}
