//! Versioned G-01 rules registry loader and validator.
//!
//! The loader is pure: callers provide the TOML text. It never reads files, executes a rule, or
//! invents a predicate/priority. Missing predicates, inputs, or priority policies remain explicit.

use serde::Deserialize;

/// Three-state classification of a G-01 control entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
pub enum ControlKind {
    /// Partially documented rule (predicate or implicit expected state).
    #[serde(rename = "RULE")]
    Rule,
    /// Inventory/observation control with no unfavorable conclusion.
    #[serde(rename = "INFORMATIVE")]
    Informative,
    /// Rule, threshold, or input is missing; the engine must remain `Incertain`/`Unknown`.
    #[serde(rename = "POLICY_UNRESOLVED")]
    PolicyUnresolved,
    /// Control is a permanent product non-goal; it is never evaluated or counted in coverage.
    #[serde(rename = "OUT_OF_SCOPE_PRODUCT")]
    OutOfScopeProduct,
}

/// Documentation status of a G-01 control entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
pub enum ControlStatus {
    /// Predicate or implicit expected state documented, priority absent.
    #[serde(rename = "DOCUMENTED_PARTIAL")]
    DocumentedPartial,
    /// Inventory/observation only.
    #[serde(rename = "INFORMATIVE")]
    Informative,
    /// Blocked by a missing rule, threshold, or input.
    #[serde(rename = "POLICY_UNRESOLVED")]
    PolicyUnresolved,
    /// Permanent product non-goal; never evaluated or counted in coverage.
    #[serde(rename = "OUT_OF_SCOPE_PRODUCT")]
    OutOfScopeProduct,
}

/// One control entry in the G-01 registry.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct ControlRule {
    /// Canonical control identifier (`R-01..R-24`, `H-01..H-26`).
    pub id: String,
    /// Stable numeric rule identifier (`101..126` host, `201..224` network).
    pub rule_id: u16,
    /// Rule logic version.
    pub rule_version: u16,
    /// Human-readable label.
    pub label: String,
    /// Business domain (for example `Reseau`, `Poste`, `Identite`, `Sauvegarde`).
    pub domain: String,
    /// Rule/informative/unresolved classification.
    pub kind: ControlKind,
    /// Documentation status.
    pub status: ControlStatus,
    /// Platforms where the control is applicable.
    pub platforms: Vec<String>,
    /// Platforms where the control is explicitly not applicable.
    #[serde(default)]
    pub na_on: Vec<String>,
    /// Facts required before evaluation.
    pub facts_required: Vec<String>,
    /// Documented predicate or `NONE_DOCUMENTED`.
    pub predicate: String,
    /// Documented outcome shape (`NON_CONFORME_SI_EXPOSE`, `INFORMATIF_UNIQUEMENT`, etc.).
    pub outcome: String,
    /// Default priority level (`P1`..`P4`) from the arbitrated G-01 table.
    pub priority_default: String,
    /// Priority derivation. `SOURCE:G01-ARB-2026-11-10` for the arbitrated table.
    pub priority_derivation: String,
    /// Explicit threshold for threshold-dependent controls.
    #[serde(default)]
    pub threshold: Option<String>,
    /// Rationale and documented limitation.
    pub rationale: String,
    /// Corpus/source reference.
    pub source_ref: String,
    /// Missing rule/input that blocks an executable verdict.
    #[serde(default)]
    pub blocked_by: Option<String>,
    /// Whether the rule forbids a negative inference from missing observation.
    #[serde(default)]
    pub negative_inference_forbidden: bool,
}

impl ControlRule {
    /// Returns `true` when this control is explicitly not applicable on `platform`.
    #[must_use]
    pub fn is_na_on(&self, platform: &str) -> bool {
        self.na_on.iter().any(|candidate| candidate == platform)
    }
}

/// Engine defaults stored with the ruleset (no business threshold hidden in code).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct EngineDefaults {
    /// Minimum confidence required to confirm a finding (`INSUFFISANT`, `FAIBLE`, `MOYEN`, `ELEVE`).
    pub min_confidence: String,
    /// Expected compliant observation value.
    pub expected_compliant_value: u32,
    /// Whether a rule may use an obsolete fact unless it explicitly allows it.
    pub allows_obsolete_fact: bool,
}

/// Parsed G-01 ruleset.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct RuleSet {
    /// Ruleset schema/data version.
    pub ruleset_version: u16,
    /// Effective date (`YYYY-MM-DD`).
    pub effective_date: String,
    /// Corpus references used to build the registry.
    pub source_refs: Vec<String>,
    /// Engine defaults (confidence, compliant value, obsolete-fact policy).
    pub engine_defaults: EngineDefaults,
    /// 50 control entries.
    pub control: Vec<ControlRule>,
}

/// Versioned manifest accompanying `g01.toml`.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct RulesetManifest {
    /// Ruleset version.
    pub ruleset_version: u16,
    /// Effective date.
    pub effective_date: String,
    /// Sources.
    pub source_refs: Vec<String>,
    /// SHA-256 of `g01.toml` in lowercase hexadecimal.
    pub sha256: String,
}

/// Registry validation failure.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RulesetError {
    /// TOML syntax or deserialization failure.
    Parse(String),
    /// Unsupported registry version.
    UnsupportedVersion(u16),
    /// The registry must contain exactly 50 controls.
    WrongControlCount(usize),
    /// Duplicate control identifier.
    DuplicateControl(String),
    /// A required control is missing.
    MissingControl(String),
    /// One entry is structurally invalid.
    InvalidEntry(String),
    /// Manifest SHA-256 does not match the ruleset bytes.
    HashMismatch {
        /// Expected digest from the manifest.
        expected: String,
        /// Actual digest of the ruleset.
        actual: String,
    },
    /// Engine defaults are malformed.
    InvalidEngineDefaults(String),
}

/// Parses a G-01 TOML registry without any I/O.
///
/// # Errors
/// Returns [`RulesetError::Parse`] for invalid TOML/deserialization.
pub fn parse_ruleset(text: &str) -> Result<RuleSet, RulesetError> {
    toml::from_str(text).map_err(|error| RulesetError::Parse(error.to_string()))
}

/// Verifies the ruleset against its manifest and `MANIFEST.sha256`, then parses and validates it.
///
/// # Errors
/// Returns [`RulesetError::HashMismatch`] for a digest mismatch, and parse/validation errors.
pub fn verify_and_parse(
    ruleset_text: &str,
    manifest_text: &str,
    manifest_sha_text: &str,
) -> Result<RuleSet, RulesetError> {
    let manifest = parse_manifest(manifest_text)?;
    let actual = hex_sha256(ruleset_text.as_bytes());
    if manifest.sha256 != actual {
        return Err(RulesetError::HashMismatch {
            expected: manifest.sha256,
            actual,
        });
    }
    let manifest_sha = manifest_sha_text
        .split_whitespace()
        .next()
        .unwrap_or_default();
    if manifest_sha != actual {
        return Err(RulesetError::HashMismatch {
            expected: manifest_sha.to_owned(),
            actual,
        });
    }
    let ruleset = parse_ruleset(ruleset_text)?;
    ruleset.validate()?;
    if ruleset.ruleset_version != manifest.ruleset_version
        || ruleset.effective_date != manifest.effective_date
    {
        return Err(RulesetError::InvalidEntry(
            "ruleset/manifest version or date mismatch".to_owned(),
        ));
    }
    Ok(ruleset)
}

fn hex_sha256(bytes: &[u8]) -> String {
    aak_ports::hex_encode(&aak_ports::sha256_digest(bytes))
}

/// Parses the ruleset manifest without any I/O.
///
/// # Errors
/// Returns [`RulesetError::Parse`] for invalid TOML/deserialization.
pub fn parse_manifest(text: &str) -> Result<RulesetManifest, RulesetError> {
    toml::from_str(text).map_err(|error| RulesetError::Parse(error.to_string()))
}

impl RuleSet {
    /// Schema version accepted by [`Self::validate`].
    pub const SCHEMA_VERSION: u16 = 1;

    /// Validates completeness, uniqueness, status/kind consistency, and priority honesty.
    ///
    /// # Errors
    /// Returns [`RulesetError`] for any structural or traceability violation.
    pub fn validate(&self) -> Result<(), RulesetError> {
        if self.ruleset_version != Self::SCHEMA_VERSION {
            return Err(RulesetError::UnsupportedVersion(self.ruleset_version));
        }
        if self.control.len() != 50 {
            return Err(RulesetError::WrongControlCount(self.control.len()));
        }
        if self.effective_date.is_empty() || self.source_refs.is_empty() {
            return Err(RulesetError::InvalidEntry(
                "effective_date/source_refs must be non-empty".to_owned(),
            ));
        }
        if !matches!(
            self.engine_defaults.min_confidence.as_str(),
            "INSUFFISANT" | "FAIBLE" | "MOYEN" | "ELEVE"
        ) {
            return Err(RulesetError::InvalidEngineDefaults(
                "min_confidence must be INSUFFISANT/FAIBLE/MOYEN/ELEVE".to_owned(),
            ));
        }

        let mut seen = std::collections::BTreeSet::new();
        let mut seen_rule_ids = std::collections::BTreeSet::new();
        for entry in &self.control {
            if !seen.insert(entry.id.clone()) {
                return Err(RulesetError::DuplicateControl(entry.id.clone()));
            }
            if entry.rule_id == 0 || !seen_rule_ids.insert(entry.rule_id) {
                return Err(RulesetError::InvalidEntry(format!(
                    "{}: rule_id must be non-zero and unique",
                    entry.id
                )));
            }
            Self::validate_entry(entry)?;
        }
        for index in 1..=24u8 {
            let id = format!("R-{index:02}");
            if !seen.contains(&id) {
                return Err(RulesetError::MissingControl(id));
            }
        }
        for index in 1..=26u8 {
            let id = format!("H-{index:02}");
            if !seen.contains(&id) {
                return Err(RulesetError::MissingControl(id));
            }
        }
        Ok(())
    }

    fn validate_entry(entry: &ControlRule) -> Result<(), RulesetError> {
        if entry.id.is_empty()
            || entry.label.is_empty()
            || entry.domain.is_empty()
            || entry.source_ref.is_empty()
            || entry.rationale.is_empty()
        {
            return Err(RulesetError::InvalidEntry(format!(
                "{}: identity/source/rationale must be non-empty",
                entry.id
            )));
        }
        if entry.platforms.is_empty()
            || (entry.facts_required.is_empty() && entry.kind != ControlKind::OutOfScopeProduct)
        {
            return Err(RulesetError::InvalidEntry(format!(
                "{}: platforms/facts_required must be non-empty",
                entry.id
            )));
        }
        let status_matches_kind = matches!(
            (entry.kind, entry.status),
            (ControlKind::Rule, ControlStatus::DocumentedPartial)
                | (ControlKind::Informative, ControlStatus::Informative)
                | (
                    ControlKind::PolicyUnresolved,
                    ControlStatus::PolicyUnresolved
                )
                | (
                    ControlKind::OutOfScopeProduct,
                    ControlStatus::OutOfScopeProduct
                )
        );
        if !status_matches_kind {
            return Err(RulesetError::InvalidEntry(format!(
                "{}: kind/status mismatch",
                entry.id
            )));
        }
        match entry.kind {
            ControlKind::Informative => {
                if entry.predicate != "NONE_DOCUMENTED" {
                    return Err(RulesetError::InvalidEntry(format!(
                        "{}: informative controls must not invent a predicate",
                        entry.id
                    )));
                }
            }
            ControlKind::Rule => {
                if entry.predicate == "NONE_DOCUMENTED" || entry.outcome == "POLICY_UNRESOLVED" {
                    return Err(RulesetError::InvalidEntry(format!(
                        "{}: rule entry lacks a documented predicate/outcome",
                        entry.id
                    )));
                }
            }
            ControlKind::PolicyUnresolved => {
                if entry.blocked_by.as_deref().unwrap_or("").is_empty() {
                    return Err(RulesetError::InvalidEntry(format!(
                        "{}: POLICY_UNRESOLVED requires blocked_by",
                        entry.id
                    )));
                }
            }
            ControlKind::OutOfScopeProduct => {
                if entry.predicate != "NONE_DOCUMENTED" || entry.outcome != "OUT_OF_SCOPE_PRODUCT" {
                    return Err(RulesetError::InvalidEntry(format!(
                        "{}: out-of-scope controls must not invent a predicate/outcome",
                        entry.id
                    )));
                }
            }
        }
        if !matches!(entry.priority_default.as_str(), "P1" | "P2" | "P3" | "P4") {
            return Err(RulesetError::InvalidEntry(format!(
                "{}: priority_default must be P1..P4",
                entry.id
            )));
        }
        if entry.priority_derivation != "POLICY_UNRESOLVED"
            && !entry.priority_derivation.starts_with("SOURCE:")
        {
            return Err(RulesetError::InvalidEntry(format!(
                "{}: priority must be POLICY_UNRESOLVED or SOURCE:<ref>, never a formula",
                entry.id
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G01: &str = include_str!("../../../rules/v1/g01.toml");
    const MANIFEST: &str = include_str!("../../../rules/v1/manifest.toml");

    #[test]
    fn g01_registry_parses_and_validates() {
        let ruleset = parse_ruleset(G01).expect("parse g01");
        assert_eq!(ruleset.validate(), Ok(()));
        assert_eq!(ruleset.control.len(), 50);
        assert_eq!(
            ruleset
                .control
                .iter()
                .filter(|entry| entry.kind == ControlKind::PolicyUnresolved)
                .count(),
            8
        );
        assert_eq!(
            ruleset
                .control
                .iter()
                .filter(|entry| entry.kind == ControlKind::OutOfScopeProduct)
                .count(),
            2
        );
    }

    #[test]
    fn manifest_parses_and_matches_version() {
        let manifest = parse_manifest(MANIFEST).expect("parse manifest");
        assert_eq!(manifest.ruleset_version, RuleSet::SCHEMA_VERSION);
        assert_eq!(manifest.sha256.len(), 64);
        assert!(manifest.sha256.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
