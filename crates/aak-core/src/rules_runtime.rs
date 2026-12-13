//! Runtime rule catalog loaded from the verified G-01 registry.
//!
//! Business criteria stay in `rules/v1/g01.toml`; this module only maps a control entry to the
//! deterministic engine. `INFORMATIVE` controls count as covered when evidence is valid but never
//! produce an unfavorable finding. `POLICY_UNRESOLVED` controls stay uncovered/unknown.

use aak_ports::{
    AssetId, BoundedCollectorOutput, DataQuality, DeterministicFinding, FindingPriority,
    HostControlId, NetControlId, TargetOs,
};

use crate::rules_engine::{
    evaluate_fact_with_rule, ConfidenceLevel, FactValidityState, FindingStatus, MissionScope,
    NormalizedFact, RuleDefinition, RuleDomain, RuleOutcome, RulePreconditions,
};
use crate::rules_registry::{verify_and_parse, ControlKind, ControlRule, RuleSet, RulesetError};

const G01_TOML: &str = include_str!("../../../rules/v1/g01.toml");
const MANIFEST_TOML: &str = include_str!("../../../rules/v1/manifest.toml");
const MANIFEST_SHA: &str = include_str!("../../../rules/v1/MANIFEST.sha256");

/// Verified runtime catalog with O(1) host/network index lookup.
#[derive(Clone, Debug)]
pub struct RuleCatalog {
    ruleset: RuleSet,
    host_index: [Option<usize>; 26],
    net_index: [Option<usize>; 24],
}

impl RuleCatalog {
    /// Loads and verifies the embedded G-01 registry.
    ///
    /// # Errors
    /// Returns [`RulesetError`] if the embedded registry or its manifest is invalid.
    pub fn embedded() -> Result<Self, RulesetError> {
        Self::from_toml(G01_TOML, MANIFEST_TOML, MANIFEST_SHA)
    }

    /// Verifies the ruleset against its manifest and parses it.
    ///
    /// # Errors
    /// Returns [`RulesetError`] for a hash/version/structure mismatch.
    pub fn from_toml(
        ruleset_text: &str,
        manifest_text: &str,
        manifest_sha_text: &str,
    ) -> Result<Self, RulesetError> {
        let ruleset = verify_and_parse(ruleset_text, manifest_text, manifest_sha_text)?;
        let mut host_index = [None; 26];
        let mut net_index = [None; 24];
        for (index, entry) in ruleset.control.iter().enumerate() {
            if let Some(number) = control_number(&entry.id, "H-") {
                if (1..=26).contains(&number) {
                    host_index[number - 1] = Some(index);
                }
            } else if let Some(number) = control_number(&entry.id, "R-") {
                if (1..=24).contains(&number) {
                    net_index[number - 1] = Some(index);
                }
            }
        }
        Ok(Self {
            ruleset,
            host_index,
            net_index,
        })
    }

    /// Ruleset version exposed through `CatalogRulesPort`.
    #[must_use]
    pub fn version(&self) -> u32 {
        u32::from(self.ruleset.ruleset_version)
    }

    /// SHA-256 of the exact embedded G-01 TOML.
    #[must_use]
    pub fn ruleset_digest(&self) -> [u8; 32] {
        aak_ports::sha256_digest(G01_TOML.as_bytes())
    }

    /// Returns the registry entry for a host control, if present.
    #[must_use]
    pub fn host_rule(&self, control: HostControlId) -> Option<&ControlRule> {
        let index = self.host_index[control as usize]?;
        self.ruleset.control.get(index)
    }

    /// Returns the registry entry for a network control, if present.
    #[must_use]
    pub fn net_rule(&self, control: NetControlId) -> Option<&ControlRule> {
        let index = self.net_index[control.index() as usize]?;
        self.ruleset.control.get(index)
    }

    /// Evaluates a host control using its G-01 entry and the versioned engine defaults.
    #[must_use]
    pub fn evaluate_host_control(
        &self,
        control: HostControlId,
        os: TargetOs,
        output: &BoundedCollectorOutput,
        scope: MissionScope,
        asset_id: AssetId,
        timestamp_utc_s: u64,
    ) -> DeterministicFinding {
        let Some(entry) = self.host_rule(control) else {
            return unresolved(100 + u16::from(control as u8) + 1);
        };
        if entry.is_na_on("macos") && os == TargetOs::MacOs {
            return no_finding(entry.rule_id);
        }
        self.evaluate_entry(
            entry,
            output,
            scope,
            asset_id,
            timestamp_utc_s,
            u16::from(control as u8) + 1,
        )
    }

    /// Evaluates a network control using its G-01 entry.
    #[must_use]
    pub fn evaluate_network_control(
        &self,
        control: NetControlId,
        output: &BoundedCollectorOutput,
        scope: MissionScope,
        asset_id: AssetId,
        timestamp_utc_s: u64,
    ) -> DeterministicFinding {
        let Some(entry) = self.net_rule(control) else {
            return unresolved(201 + u16::from(control.index()));
        };
        self.evaluate_entry(
            entry,
            output,
            scope,
            asset_id,
            timestamp_utc_s,
            201 + u16::from(control.index()),
        )
    }

    fn evaluate_entry(
        &self,
        entry: &ControlRule,
        output: &BoundedCollectorOutput,
        scope: MissionScope,
        asset_id: AssetId,
        timestamp_utc_s: u64,
        fallback_code: u16,
    ) -> DeterministicFinding {
        if entry.kind == ControlKind::OutOfScopeProduct {
            return DeterministicFinding {
                finding_code: entry.rule_id,
                is_covered: false,
                is_unfavorable: false,
                priority: None,
                requires_license_purchase: false,
            };
        }
        if entry.outcome == "NON_CONFORME_SI_HORS_SUPPORT" {
            return match output.observation_code {
                0 => DeterministicFinding {
                    finding_code: entry.rule_id,
                    is_covered: true,
                    is_unfavorable: true,
                    priority: priority_for(entry),
                    requires_license_purchase: false,
                },
                1 => DeterministicFinding {
                    finding_code: entry.rule_id,
                    is_covered: true,
                    is_unfavorable: false,
                    priority: None,
                    requires_license_purchase: false,
                },
                _ => DeterministicFinding {
                    finding_code: entry.rule_id,
                    is_covered: false,
                    is_unfavorable: false,
                    priority: None,
                    requires_license_purchase: false,
                },
            };
        }
        if entry.kind == ControlKind::PolicyUnresolved {
            return unresolved(entry.rule_id);
        }
        if entry.kind == ControlKind::Informative || entry.outcome == "DECLARATIF_SANS_VERDICT" {
            // Informative/declarative controls are covered when the observation is usable
            // (Valid or Partial); they never produce an unfavorable finding.
            return DeterministicFinding {
                finding_code: entry.rule_id,
                is_covered: output.quality != DataQuality::Unknown,
                is_unfavorable: false,
                priority: None,
                requires_license_purchase: false,
            };
        }
        let fact = normalized_fact(
            entry.rule_id,
            output,
            scope,
            asset_id,
            timestamp_utc_s,
            fallback_code,
        );
        let rule = self.rule_definition(entry);
        let preconditions = RulePreconditions {
            asset_in_authorized_scope: true,
            compatible_asset_type: true,
            phase_authorized: true,
            sufficient_rights: true,
            compatible_context: true,
            reliable_asset_identity: true,
        };
        let evaluation =
            evaluate_fact_with_rule(&rule, &preconditions, &scope, Some(&fact), None, 0, 0);
        let unfavorable = evaluation.rule_outcome == RuleOutcome::NonConforme
            && evaluation.finding_status == Some(FindingStatus::Confirme);
        DeterministicFinding {
            finding_code: entry.rule_id,
            is_covered: evaluation.counts_as_covered,
            is_unfavorable: unfavorable,
            priority: if unfavorable {
                priority_for(entry)
            } else {
                None
            },
            requires_license_purchase: false,
        }
    }

    fn rule_definition(&self, entry: &ControlRule) -> RuleDefinition {
        RuleDefinition {
            rule_id: entry.rule_id,
            rule_version: entry.rule_version,
            domain: domain_for(&entry.domain),
            min_confidence: confidence_for(&self.ruleset.engine_defaults.min_confidence),
            allows_obsolete_fact: self.ruleset.engine_defaults.allows_obsolete_fact,
            expected_compliant_value: self.ruleset.engine_defaults.expected_compliant_value,
            is_phase_blocking_on_violation: false,
            phase_block_reason: None,
            phase_block_resolution: None,
            base_severity: severity_for(entry),
            requires_license_purchase: false,
        }
    }
}

fn unresolved(finding_code: u16) -> DeterministicFinding {
    DeterministicFinding {
        finding_code,
        is_covered: false,
        is_unfavorable: false,
        priority: None,
        requires_license_purchase: false,
    }
}

fn no_finding(finding_code: u16) -> DeterministicFinding {
    DeterministicFinding {
        finding_code,
        is_covered: false,
        is_unfavorable: false,
        priority: None,
        requires_license_purchase: false,
    }
}

fn control_number(id: &str, prefix: &str) -> Option<usize> {
    id.strip_prefix(prefix)?.parse().ok()
}

fn domain_for(domain: &str) -> RuleDomain {
    match domain {
        "Reseau" => RuleDomain::Reseau,
        "Identite" => RuleDomain::Identite,
        "Sauvegarde" => RuleDomain::Sauvegarde,
        "Organisation" => RuleDomain::Organisation,
        "Continuite" => RuleDomain::Continuite,
        _ => RuleDomain::Poste,
    }
}

fn confidence_for(value: &str) -> ConfidenceLevel {
    match value {
        "INSUFFISANT" => ConfidenceLevel::Insuffisant,
        "FAIBLE" => ConfidenceLevel::Faible,
        "ELEVE" => ConfidenceLevel::Eleve,
        _ => ConfidenceLevel::Moyen,
    }
}

fn priority_for(entry: &ControlRule) -> Option<FindingPriority> {
    match entry.priority_default.as_str() {
        "P1" => Some(FindingPriority::Critique),
        "P2" => Some(FindingPriority::Importante),
        "P3" => Some(FindingPriority::Moderee),
        _ => None,
    }
}

fn severity_for(entry: &ControlRule) -> u8 {
    match entry.priority_default.as_str() {
        "P1" => 10,
        "P2" => 8,
        "P3" => 5,
        _ => 1,
    }
}

fn normalized_fact(
    fact_type: u16,
    output: &BoundedCollectorOutput,
    scope: MissionScope,
    asset_id: AssetId,
    timestamp_utc_s: u64,
    fallback_fact_type: u16,
) -> NormalizedFact {
    let (validity, confidence) = match output.quality {
        DataQuality::Valid => (FactValidityState::Valide, ConfidenceLevel::Eleve),
        DataQuality::Partial => (FactValidityState::Incomplet, ConfidenceLevel::Moyen),
        DataQuality::Unknown => (FactValidityState::Incomplet, ConfidenceLevel::Insuffisant),
    };
    NormalizedFact {
        fact_id: u64::from(fact_type),
        audit_id: scope.audit_id,
        session_id: scope.active_session_id,
        asset_id: Some(asset_id),
        fact_type: if fact_type == 0 {
            fallback_fact_type
        } else {
            fact_type
        },
        observed_value: output.observation_code,
        source_origin: output.origin,
        timestamp_utc_s,
        evidence_ref: output.evidence_ref,
        confidence,
        validity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::{
        ArtifactKind, ArtifactRef, AuditId, CapabilitySupport, DataQuality, EvidenceOrigin,
        OriginTag,
    };

    fn output(quality: DataQuality, observation_code: u32) -> BoundedCollectorOutput {
        BoundedCollectorOutput {
            evidence_ref: ArtifactRef {
                sha256: [0x11; 32],
                revision: 1,
                len_kb: 1,
                origin_tag: OriginTag::Real,
                kind: ArtifactKind::HostEvidence,
            },
            support: CapabilitySupport::AvailableVerified,
            quality,
            origin: EvidenceOrigin::Real,
            observation_code,
        }
    }

    fn scope() -> MissionScope {
        MissionScope {
            audit_id: AuditId([7; 16]),
            active_session_id: 1,
        }
    }

    #[test]
    fn g01_rules_drive_unfavorable_findings_and_priority() {
        let catalog = RuleCatalog::embedded().expect("catalog");
        let h05 = catalog.evaluate_host_control(
            HostControlId::H05,
            TargetOs::MacOs,
            &output(DataQuality::Valid, 0),
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(h05.is_covered);
        assert!(h05.is_unfavorable);
        assert_eq!(h05.priority, Some(FindingPriority::Critique));

        let r01 = catalog.evaluate_network_control(
            NetControlId::new(1).expect("network control"),
            &output(DataQuality::Valid, 0),
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(r01.is_unfavorable);
        assert_eq!(r01.priority, Some(FindingPriority::Critique));
    }

    #[test]
    fn unresolved_and_informative_controls_are_not_invented() {
        let catalog = RuleCatalog::embedded().expect("catalog");
        let h11 = catalog.evaluate_host_control(
            HostControlId::H11,
            TargetOs::MacOs,
            &output(DataQuality::Valid, 0),
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(h11.is_covered);
        assert!(h11.is_unfavorable);
        assert_eq!(h11.priority, Some(FindingPriority::Critique));

        let h11_compliant = catalog.evaluate_host_control(
            HostControlId::H11,
            TargetOs::MacOs,
            &output(DataQuality::Valid, 1),
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(h11_compliant.is_covered);
        assert!(!h11_compliant.is_unfavorable);

        let h01 = catalog.evaluate_host_control(
            HostControlId::H01,
            TargetOs::MacOs,
            &output(DataQuality::Valid, 1),
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(h01.is_covered);
        assert!(!h01.is_unfavorable);
        assert!(h01.priority.is_none());

        let h04 = catalog.evaluate_host_control(
            HostControlId::H04,
            TargetOs::MacOs,
            &output(DataQuality::Partial, 2),
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(
            h04.is_covered,
            "a usable partial inventory observation counts"
        );
        assert!(!h04.is_unfavorable);
    }

    #[test]
    fn h26_declared_support_is_covered_but_never_unfavorable() {
        let catalog = RuleCatalog::embedded().expect("catalog");
        let mut declared = output(DataQuality::Valid, 1);
        declared.support = CapabilitySupport::Declared;
        declared.evidence_ref.kind = ArtifactKind::Declaration;
        let finding = catalog.evaluate_host_control(
            HostControlId::H26,
            TargetOs::MacOs,
            &declared,
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(finding.is_covered);
        assert!(!finding.is_unfavorable);
        assert!(finding.priority.is_none());

        let mut absent = declared;
        absent.quality = DataQuality::Unknown;
        absent.observation_code = 0;
        let finding = catalog.evaluate_host_control(
            HostControlId::H26,
            TargetOs::MacOs,
            &absent,
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(!finding.is_covered);
        assert!(!finding.is_unfavorable);
    }

    #[test]
    fn h02_support_codes_are_not_all_conformity() {
        let catalog = RuleCatalog::embedded().expect("catalog");
        for (code, covered, unfavorable) in [
            (0, true, true),
            (1, true, false),
            (2, false, false),
            (3, false, false),
        ] {
            let finding = catalog.evaluate_host_control(
                HostControlId::H02,
                TargetOs::MacOs,
                &output(DataQuality::Valid, code),
                scope(),
                AssetId([7; 16]),
                1_700_000_000,
            );
            assert_eq!(finding.is_covered, covered, "code {code}");
            assert_eq!(finding.is_unfavorable, unfavorable, "code {code}");
        }
    }

    #[test]
    fn h15_is_not_applicable_on_macos_and_h26_is_declarative() {
        let catalog = RuleCatalog::embedded().expect("catalog");
        let h15 = catalog.evaluate_host_control(
            HostControlId::H15,
            TargetOs::MacOs,
            &output(DataQuality::Valid, 0),
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(!h15.is_covered);
        assert!(!h15.is_unfavorable);

        let h26 = catalog.evaluate_host_control(
            HostControlId::H26,
            TargetOs::MacOs,
            &output(DataQuality::Valid, 1),
            scope(),
            AssetId([7; 16]),
            1_700_000_000,
        );
        assert!(h26.is_covered);
        assert!(!h26.is_unfavorable);
        assert!(h26.priority.is_none());
    }
}
