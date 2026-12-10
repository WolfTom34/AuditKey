//! E3 report candidate: frozen coverage, ruleset binding, findings, reserves, and decisions.
//!
//! The digest is canonical and deterministic: sorted findings/reserves/decisions, fixed-width
//! fields, and the ruleset version/digest included. Any ruleset or coverage change changes it.

use aak_ports::{sha256_digest, AuditId};

use crate::action::ActionRecord;
use crate::stage8_report_and_closure::GlobalHostCoverage;

/// One finding attached to the report candidate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReportFinding {
    /// Host asset attributed to the finding, when known.
    pub host_asset_id: Option<[u8; 16]>,
    /// Stable G-01 rule identifier.
    pub rule_id: u16,
    /// Host control code (`1..=26`).
    pub control_code: u8,
    /// Priority code (`0 = none`, `1 = P1`, `2 = P2`, `3 = P3`).
    pub priority_code: u8,
    /// Whether the finding is covered by sufficient evidence.
    pub covered: bool,
    /// Whether the finding is unfavorable and proven.
    pub unfavorable: bool,
}

/// One reserve recorded in the report candidate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReportReserve {
    /// Stable reserve/rule code.
    pub code: u16,
    /// Reason code.
    pub reason: u16,
}

/// One human decision recorded in the report candidate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReportDecision {
    /// Decision/action code.
    pub code: u16,
    /// Actor code (`1 = Auditor`, `2 = Director`).
    pub actor: u8,
    /// Justification reason code.
    pub reason: u16,
}

/// Frozen action summary bound to the report candidate.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReportAction {
    /// Action identifier.
    pub action_id: u32,
    /// Host asset attributed to the action, when it concerns one host.
    pub host_asset_id: Option<[u8; 16]>,
    /// G-01 rule identifiers addressed by the action.
    pub finding_rule_ids: Vec<u16>,
    /// Action kind code.
    pub kind: u8,
    /// Execution mode code.
    pub mode: u8,
    /// Lifecycle status code.
    pub status: u8,
    /// Whether explicit confirmation was required.
    pub requires_confirmation: bool,
    /// Whether the action was confirmed.
    pub confirmed: bool,
    /// Actor code that created the action.
    pub created_by: u8,
    /// Actor code that confirmed the action, if any.
    pub confirmed_by: Option<u8>,
    /// Actor code that recorded the last decision, if any.
    pub decided_by: Option<u8>,
    /// Creation timestamp.
    pub created_at_utc_s: u64,
    /// Last update timestamp.
    pub updated_at_utc_s: u64,
    /// SHA-256 of the proposal justification (zero when absent).
    pub proposal_justification_digest: [u8; 32],
    /// SHA-256 of the decision justification (zero when absent).
    pub decision_justification_digest: [u8; 32],
    /// SHA-256 of the append-only decision history.
    pub decision_history_digest: [u8; 32],
}

impl From<&ActionRecord> for ReportAction {
    fn from(action: &ActionRecord) -> Self {
        let mut rule_ids = action.finding_rule_ids.clone();
        rule_ids.sort_unstable();
        rule_ids.dedup();
        Self {
            action_id: action.action_id,
            host_asset_id: action.host_asset_id,
            finding_rule_ids: rule_ids,
            kind: action.kind as u8,
            mode: action.mode as u8,
            status: action.status as u8,
            requires_confirmation: action.requires_confirmation,
            confirmed: action.confirmed_by.is_some(),
            created_by: action.created_by,
            confirmed_by: action.confirmed_by,
            decided_by: action.decided_by,
            created_at_utc_s: action.created_at_utc_s,
            updated_at_utc_s: action.updated_at_utc_s,
            proposal_justification_digest: action.proposal_justification_digest(),
            decision_justification_digest: action.decision_justification_digest(),
            decision_history_digest: action.decision_history_digest(),
        }
    }
}

/// `R19` classification counts carried by the report, without any verdict.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct R19Summary {
    /// Declared and observed with the same MAC.
    pub confirmed: u16,
    /// Declared and observed with a different MAC.
    pub conflict: u16,
    /// Declared but not observed, or declared without MAC.
    pub to_qualify: u16,
    /// Added by explicit confirmation.
    pub observed_confirmed: u16,
    /// Observed but not confirmed.
    pub to_identify: u16,
    /// Explicitly excluded.
    pub excluded: u16,
    /// Whether the neighbour cache was empty while targets exist.
    pub cache_partial: bool,
}

/// Opaque digests binding the report to non-candidate mission context.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReportBindings {
    /// Company/director/order recap digest (PII never stored, only hashed).
    pub identity_digest: [u8; 32],
    /// Parc rooms and devices digest.
    pub parc_digest: [u8; 32],
    /// Host display/hostname/hardware identity digest.
    pub host_names_digest: [u8; 32],
    /// `EC` outcomes digest.
    pub ec_digest: [u8; 32],
}

impl ReportBindings {
    /// Explicit unbound value for TEST-constructed candidates only.
    ///
    /// The orchestrator always populates keyed digests; this constant must never be used
    /// for a PRODUCTION report.
    pub const UNBOUND_TEST: Self = Self {
        identity_digest: [0; 32],
        parc_digest: [0; 32],
        host_names_digest: [0; 32],
        ec_digest: [0; 32],
    };
}

/// Frozen report candidate presented to the Director.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReportCandidate {
    /// Mission identifier.
    pub audit_id: AuditId,
    /// G-01 ruleset version.
    pub ruleset_version: u32,
    /// SHA-256 of the exact ruleset TOML.
    pub ruleset_digest: [u8; 32],
    /// Opaque mission context bindings.
    pub bindings: ReportBindings,
    /// Frozen host coverage.
    pub coverage: GlobalHostCoverage,
    /// Number of included hosts.
    pub host_included: u16,
    /// Number of observed network assets.
    pub network_assets: u16,
    /// Number of network controls executed.
    pub network_controls_executed: u8,
    /// Whether R20 was skipped for lack of separate approval.
    pub r20_skipped: bool,
    /// `R19` classification summary (informative, no verdict).
    pub r19: R19Summary,
    /// Host findings.
    pub findings: Vec<ReportFinding>,
    /// Explicit reserves.
    pub reserves: Vec<ReportReserve>,
    /// Human decisions.
    pub decisions: Vec<ReportDecision>,
    /// Frozen action plan.
    pub actions: Vec<ReportAction>,
}

impl ReportCandidate {
    /// Creates a report candidate.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        audit_id: AuditId,
        ruleset_version: u32,
        ruleset_digest: [u8; 32],
        bindings: ReportBindings,
        coverage: GlobalHostCoverage,
        host_included: u16,
        network_assets: u16,
        network_controls_executed: u8,
        r20_skipped: bool,
        r19: R19Summary,
        mut findings: Vec<ReportFinding>,
        mut reserves: Vec<ReportReserve>,
        mut decisions: Vec<ReportDecision>,
        mut actions: Vec<ReportAction>,
    ) -> Self {
        findings.sort_unstable_by_key(|finding| {
            (finding.rule_id, finding.control_code, finding.host_asset_id)
        });
        reserves.sort_unstable_by_key(|reserve| (reserve.code, reserve.reason));
        decisions.sort_unstable_by_key(|decision| (decision.code, decision.actor, decision.reason));
        actions.sort_unstable_by_key(|action| action.action_id);
        Self {
            audit_id,
            ruleset_version,
            ruleset_digest,
            bindings,
            coverage,
            host_included,
            network_assets,
            network_controls_executed,
            r20_skipped,
            r19,
            findings,
            reserves,
            decisions,
            actions,
        }
    }

    /// Computes the canonical SHA-256 report digest.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        let mut bytes = Vec::with_capacity(256);
        bytes.extend_from_slice(b"AAKREPORT6");
        bytes.extend_from_slice(&self.audit_id.0);
        bytes.extend_from_slice(&self.bindings.identity_digest);
        bytes.extend_from_slice(&self.bindings.parc_digest);
        bytes.extend_from_slice(&self.bindings.host_names_digest);
        bytes.extend_from_slice(&self.bindings.ec_digest);
        bytes.extend_from_slice(&self.ruleset_version.to_le_bytes());
        bytes.extend_from_slice(&self.ruleset_digest);
        push_u32(&mut bytes, self.coverage.numerator);
        push_u32(&mut bytes, self.coverage.denominator);
        push_u32(&mut bytes, self.coverage.proven_unfavorable_count);
        bytes.push(u8::from(self.coverage.scope_integrity_valid));
        bytes.push(u8::from(self.coverage.threshold_met));
        push_u16(&mut bytes, self.host_included);
        push_u16(&mut bytes, self.network_assets);
        bytes.push(self.network_controls_executed);
        bytes.push(u8::from(self.r20_skipped));
        push_u16(&mut bytes, self.r19.confirmed);
        push_u16(&mut bytes, self.r19.conflict);
        push_u16(&mut bytes, self.r19.to_qualify);
        push_u16(&mut bytes, self.r19.observed_confirmed);
        push_u16(&mut bytes, self.r19.to_identify);
        push_u16(&mut bytes, self.r19.excluded);
        bytes.push(u8::from(self.r19.cache_partial));
        push_u32(
            &mut bytes,
            u32::try_from(self.findings.len()).unwrap_or(u32::MAX),
        );
        for finding in &self.findings {
            bytes.extend_from_slice(&finding.host_asset_id.unwrap_or([0; 16]));
            push_u16(&mut bytes, finding.rule_id);
            bytes.push(finding.control_code);
            bytes.push(finding.priority_code);
            bytes.push(u8::from(finding.covered));
            bytes.push(u8::from(finding.unfavorable));
        }
        push_u32(
            &mut bytes,
            u32::try_from(self.reserves.len()).unwrap_or(u32::MAX),
        );
        for reserve in &self.reserves {
            push_u16(&mut bytes, reserve.code);
            push_u16(&mut bytes, reserve.reason);
        }
        push_u32(
            &mut bytes,
            u32::try_from(self.decisions.len()).unwrap_or(u32::MAX),
        );
        for decision in &self.decisions {
            push_u16(&mut bytes, decision.code);
            bytes.push(decision.actor);
            push_u16(&mut bytes, decision.reason);
        }
        push_u32(
            &mut bytes,
            u32::try_from(self.actions.len()).unwrap_or(u32::MAX),
        );
        for action in &self.actions {
            push_u32(&mut bytes, action.action_id);
            bytes.extend_from_slice(&action.host_asset_id.unwrap_or([0; 16]));
            push_u32(
                &mut bytes,
                u32::try_from(action.finding_rule_ids.len()).unwrap_or(u32::MAX),
            );
            for rule_id in &action.finding_rule_ids {
                push_u16(&mut bytes, *rule_id);
            }
            bytes.push(action.kind);
            bytes.push(action.mode);
            bytes.push(action.status);
            bytes.push(u8::from(action.requires_confirmation));
            bytes.push(u8::from(action.confirmed));
            bytes.push(action.created_by);
            bytes.push(action.confirmed_by.unwrap_or(0));
            bytes.push(action.decided_by.unwrap_or(0));
            push_u64(&mut bytes, action.created_at_utc_s);
            push_u64(&mut bytes, action.updated_at_utc_s);
            bytes.extend_from_slice(&action.proposal_justification_digest);
            bytes.extend_from_slice(&action.decision_justification_digest);
            bytes.extend_from_slice(&action.decision_history_digest);
        }
        sha256_digest(&bytes)
    }
}

fn push_u64(bytes: &mut Vec<u8>, value: u64) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coverage() -> GlobalHostCoverage {
        GlobalHostCoverage {
            numerator: 7,
            denominator: 10,
            scope_integrity_valid: true,
            threshold_met: true,
            proven_unfavorable_count: 1,
        }
    }

    fn report() -> ReportCandidate {
        ReportCandidate::new(
            AuditId([7; 16]),
            1,
            [0xAA; 32],
            ReportBindings::UNBOUND_TEST,
            coverage(),
            1,
            2,
            23,
            true,
            R19Summary::default(),
            vec![ReportFinding {
                host_asset_id: None,
                rule_id: 105,
                control_code: 5,
                priority_code: 1,
                covered: true,
                unfavorable: true,
            }],
            vec![ReportReserve {
                code: 20,
                reason: 1,
            }],
            vec![],
            vec![],
        )
    }

    fn report_with_findings(findings: Vec<ReportFinding>) -> ReportCandidate {
        ReportCandidate::new(
            AuditId([7; 16]),
            1,
            [0xAA; 32],
            ReportBindings::UNBOUND_TEST,
            coverage(),
            1,
            2,
            23,
            true,
            R19Summary::default(),
            findings,
            vec![ReportReserve {
                code: 20,
                reason: 1,
            }],
            vec![],
            vec![],
        )
    }

    #[test]
    fn digest_is_stable_and_ruleset_bound() {
        let first = report();
        assert_eq!(first.digest(), report().digest());
        let mut second = report();
        second.ruleset_version = 2;
        assert_ne!(first.digest(), second.digest());
        let mut third = report();
        third.ruleset_digest = [0xBB; 32];
        assert_ne!(first.digest(), third.digest());
    }

    #[test]
    fn digest_binds_opaque_context() {
        let base = report();
        let mut identity = report();
        identity.bindings.identity_digest = [0x11; 32];
        assert_ne!(base.digest(), identity.digest());
        let mut parc = report();
        parc.bindings.parc_digest = [0x22; 32];
        assert_ne!(base.digest(), parc.digest());
        let mut hosts = report();
        hosts.bindings.host_names_digest = [0x33; 32];
        assert_ne!(base.digest(), hosts.digest());
        let mut ec = report();
        ec.bindings.ec_digest = [0x44; 32];
        assert_ne!(base.digest(), ec.digest());
    }

    #[test]
    fn report_digest_is_a_frozen_known_vector() {
        let digest = report().digest();
        let hex = aak_ports::hex_encode(&digest);
        assert_eq!(
            hex, "c3bd9bacdb2d41f4bf9594e58bc434ec4a71a129d25231f366f86552be492ef1",
            "AAKREPORT6 layout changed: bump the domain prefix and document the migration"
        );
    }

    #[test]
    fn digest_is_stable_under_host_order_permutation() {
        let finding = |host: [u8; 16]| ReportFinding {
            host_asset_id: Some(host),
            rule_id: 105,
            control_code: 5,
            priority_code: 1,
            covered: true,
            unfavorable: true,
        };
        let first = report_with_findings(vec![finding([0xAA; 16]), finding([0xBB; 16])]);
        let second = report_with_findings(vec![finding([0xBB; 16]), finding([0xAA; 16])]);
        assert_eq!(first.digest(), second.digest());
    }

    #[test]
    fn digest_binds_the_host_attribution() {
        let first = report();
        let mut with_host = report();
        with_host.findings[0].host_asset_id = Some([0xAA; 16]);
        assert_ne!(first.digest(), with_host.digest());
    }

    #[test]
    fn digest_changes_with_the_action_plan() {
        let first = report();
        let mut with_action = report();
        with_action.actions.push(ReportAction {
            action_id: 1,
            host_asset_id: None,
            finding_rule_ids: vec![105],
            kind: 1,
            mode: 1,
            status: 3,
            requires_confirmation: true,
            confirmed: true,
            created_by: 1,
            confirmed_by: Some(2),
            decided_by: Some(2),
            created_at_utc_s: 1_700_000_000,
            updated_at_utc_s: 1_700_000_001,
            proposal_justification_digest: [0x33; 32],
            decision_justification_digest: [0x44; 32],
            decision_history_digest: [0x55; 32],
        });
        assert_ne!(first.digest(), with_action.digest());
        with_action.actions[0].decision_justification_digest = [0x55; 32];
        assert_ne!(first.digest(), with_action.digest());
    }

    #[test]
    fn digest_changes_with_coverage_and_findings() {
        let first = report();
        let mut changed = report();
        changed.coverage.numerator = 8;
        assert_ne!(first.digest(), changed.digest());
        let mut finding_changed = report();
        finding_changed.findings[0].priority_code = 2;
        assert_ne!(first.digest(), finding_changed.digest());
    }
}
