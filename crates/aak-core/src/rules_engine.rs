//! Deterministic Rules Engine (`docs/AAK_Moteur_de_Regles.md`) —
//! **Facts → Rules → Findings → Priorities → Actions** (+ Reservations, Phase Blocks & Human Review).
//!
//! Enforces every principle of `docs/AAK_Moteur_de_Regles.md`:
//! - Zero black box: every finding, priority, action, reservation, or phase block traces back to
//!   a versioned `rule_id`, normalized input facts (`fact_id`), persisted `EvidenceRef`, and confidence.
//! - Out-of-scope (`HorsPerimetre`), foreign-mission, or non-exploitable (`NonExploitable`) facts never
//!   feed findings or actions.
//! - Contradictory (`Contradictoire`) facts are never silently arbitrated; they produce an
//!   `AConfirmer` finding, preserve concurrent sources, and trigger a reservation / human review.
//! - Obsolete (`Obsolete`) facts are rejected unless the rule explicitly allows stale facts.
//! - Ambiguous/public/shared network produces a first-class `PhaseBlockOutput` business object with
//!   an explicit rule-declared reason and resolution procedure.
//! - Manual priority overrides preserve author, reason, previous priority, and justification (`HumanReviewRecord`).

use aak_ports::{AssetId, AuditId, EvidenceOrigin, EvidenceRef, FindingPriority};

/// Confidence level assigned to a normalized fact or rule evaluation (`Niveaux de confiance`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum ConfidenceLevel {
    /// Insufficient confidence: no firm conclusion; triggers block or supplementary check.
    Insuffisant = 0,
    /// Low confidence: human review, supplementary collection, or reservation preferred.
    Faible = 1,
    /// Medium confidence: finding presented with reservation or prioritized with caution.
    Moyen = 2,
    /// High confidence: finding can be confirmed if evidence threshold is met.
    Eleve = 3,
}

/// Validity state of a normalized fact (`États possibles d’un fait`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FactValidityState {
    /// Coherent, complete, and exploitable fact (`Valide`).
    Valide = 1,
    /// Partially filled or lacking sufficient context (`Incomplet`).
    Incomplet = 2,
    /// Incompatible with another reliable source; never silently arbitrated (`Contradictoire`).
    Contradictoire = 3,
    /// Exceeds admissible freshness window (`Obsolète`).
    Obsolete = 4,
    /// Collected or declared for an unauthorized asset/space (`Hors périmètre` — never feeds findings).
    HorsPerimetre = 5,
    /// Rejected due to collection error, missing integrity, or unknown source (`Non exploitable`).
    NonExploitable = 6,
}

/// Rule domain classification (`Structure attendue d’une règle`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuleDomain {
    /// Internal network discovery, segmentation, and service exposure (`Réseau`).
    Reseau = 1,
    /// Local host OS, updates, protections, encryption, and software (`Poste`).
    Poste = 2,
    /// Accounts, privileges, authentication, and asset identity (`Identité`).
    Identite = 3,
    /// Backup configuration and restoration proof (`Sauvegarde`).
    Sauvegarde = 4,
    /// Declarative governance, staff information, and scope (`Organisation`).
    Organisation = 5,
    /// Continuity and recovery readiness (`Continuité`).
    Continuite = 6,
}

/// Mission and session identity expected for an evaluation (`Facts → Normalisation`).
///
/// A fact collected for another mission or another closed session is out of scope even if its
/// `asset_id` belongs to the current mission.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MissionScope {
    /// Expected root mission identifier.
    pub audit_id: AuditId,
    /// Expected active execution session identifier.
    pub active_session_id: u32,
}

/// Normalized atomic fact (`Facts -> Normalisation`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NormalizedFact {
    /// Stable fact identifier (`fact_id`).
    pub fact_id: u64,
    /// Root mission identifier (`audit_id`).
    pub audit_id: AuditId,
    /// Execution session identifier (`session_id`).
    pub session_id: u32,
    /// Optional target asset identifier (`asset_id`).
    pub asset_id: Option<AssetId>,
    /// Numeric fact type code (`H01..H26`, `R01..R24`, `NET00..08`, or declarative code).
    pub fact_type: u16,
    /// Normalized observed state or value.
    pub observed_value: u32,
    /// Provenance (`Real` vs `Simulated`).
    pub source_origin: EvidenceOrigin,
    /// Observation timestamp in UTC seconds.
    pub timestamp_utc_s: u64,
    /// Supporting persisted evidence reference on `Clé A`.
    pub evidence_ref: EvidenceRef,
    /// Evaluated confidence level of this fact.
    pub confidence: ConfidenceLevel,
    /// Validity classification of this fact.
    pub validity: FactValidityState,
}

/// Preconditions required before a rule may execute (`Rules -> Préconditions`).
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RulePreconditions {
    /// Asset belongs to the authorized scope.
    pub asset_in_authorized_scope: bool,
    /// Asset type is compatible with the rule.
    pub compatible_asset_type: bool,
    /// Current audit phase is authorized.
    pub phase_authorized: bool,
    /// Actor/collector holds sufficient privileges.
    pub sufficient_rights: bool,
    /// Local or network context is compatible.
    pub compatible_context: bool,
    /// Host/asset identity is sufficiently reliable.
    pub reliable_asset_identity: bool,
}

impl RulePreconditions {
    /// Returns `true` if all 6 rule execution preconditions hold.
    #[must_use]
    pub const fn all_met(&self) -> bool {
        self.asset_in_authorized_scope
            && self.compatible_asset_type
            && self.phase_authorized
            && self.sufficient_rights
            && self.compatible_context
            && self.reliable_asset_identity
    }

    /// Returns a bitmask of unmet preconditions (`bit 0` = scope … `bit 5` = identity).
    ///
    /// This mask is persisted in a [`PhaseBlockOutput`] so a blocked phase explains which
    /// criteria are missing instead of asserting a constant.
    #[must_use]
    pub const fn missing_criteria_mask(&self) -> u16 {
        let mut mask = 0u16;
        if !self.asset_in_authorized_scope {
            mask |= 1 << 0;
        }
        if !self.compatible_asset_type {
            mask |= 1 << 1;
        }
        if !self.phase_authorized {
            mask |= 1 << 2;
        }
        if !self.sufficient_rights {
            mask |= 1 << 3;
        }
        if !self.compatible_context {
            mask |= 1 << 4;
        }
        if !self.reliable_asset_identity {
            mask |= 1 << 5;
        }
        mask
    }
}

/// Declared reason why a rule blocks its phase (`Réseau ambigu` specific case).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PhaseBlockReason {
    /// Detected network is public (`PublicNetwork`).
    PublicNetwork = 1,
    /// Detected network is shared with untrusted third parties (`SharedNetwork`).
    SharedNetwork = 2,
    /// Multiple interfaces produce an ambiguous local context (`AmbiguousMultiInterface`).
    AmbiguousMultiInterface = 3,
    /// Local network context is not qualified (`UnqualifiedScope`).
    UnqualifiedScope = 4,
}

/// Declared resolution procedure for a phase block.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResolutionProcedure {
    /// Switch to an authorized private LAN (`SwitchToAuthorizedPrivateLan`).
    SwitchToAuthorizedPrivateLan = 1,
    /// Explicitly authorize the degraded `HOST_ONLY` path with recorded reserves.
    AuthorizeDegradedHostOnlyWithReserves = 2,
}

/// Versioned deterministic rule definition (`Rules -> Structure attendue d’une règle`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RuleDefinition {
    /// Stable rule identifier (`rule_id`).
    pub rule_id: u16,
    /// Rule logic version (`rule_version`).
    pub rule_version: u16,
    /// Rule domain.
    pub domain: RuleDomain,
    /// Minimum confidence level required to confirm a finding (`Confirmé`).
    pub min_confidence: ConfidenceLevel,
    /// Whether this rule explicitly permits using an [`FactValidityState::Obsolete`] fact.
    pub allows_obsolete_fact: bool,
    /// Expected compliant value for deterministic comparison (`observed_value == expected_value`).
    pub expected_compliant_value: u32,
    /// Whether non-compliance on this rule blocks the current phase (e.g. ambiguous network).
    pub is_phase_blocking_on_violation: bool,
    /// Declared blocking reason (`None` yields code `0 = unspecified`, never an invented reason).
    pub phase_block_reason: Option<PhaseBlockReason>,
    /// Declared resolution procedure (`None` yields code `0 = unspecified`).
    pub phase_block_resolution: Option<ResolutionProcedure>,
    /// Base severity input (`1..=10`) reserved for the G-01 priority policy; no formula is
    /// applied in V1.
    pub base_severity: u8,
    /// Whether fixing this non-compliance requires purchasing an OS or security license.
    pub requires_license_purchase: bool,
}

/// Possible logical outcome of executing a rule (`Rules -> Résultats possibles`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuleOutcome {
    /// Expected conditions are satisfied (`Conforme`).
    Conforme = 1,
    /// Expected conditions are not satisfied (`Non conforme`).
    NonConforme = 2,
    /// Available facts do not allow a sufficiently certain conclusion (`Incertain`).
    Incertain = 3,
    /// Rule does not apply to this asset or OS context (`Non applicable`).
    NonApplicable = 4,
    /// Rule detected a condition preventing phase continuation (`Bloquant`).
    Bloquant = 5,
}

/// Business status of a qualified finding (`Findings -> États métier du constat`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FindingStatus {
    /// Finding still undergoing qualification (`Brouillon`).
    Brouillon = 1,
    /// Sufficient evidence and acceptable confidence (`Confirmé`).
    Confirme = 2,
    /// Insufficient, ambiguous, or contradictory data (`À confirmer`).
    AConfirmer = 3,
    /// Useful compliant or contextual point, non-prioritizable (`Informatif`).
    Informatif = 4,
    /// Ultimately rejected result (`Écarté`).
    Ecarte = 5,
    /// Known risk accepted by human decision (`Accepté`).
    Accepte = 6,
    /// Addressed by a validated corrective action or compensatory measure (`Traité`).
    Traite = 7,
}

/// Action category in the action plan (`Actions -> Types d’actions`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActionKind {
    /// Technical system or host modification (`Correction technique`).
    CorrectionTechnique = 1,
    /// Practice, control, or procedure change (`Mesure organisationnelle`).
    MesureOrganisationnelle = 2,
    /// Investigation to lift a reservation or confirm a finding (`Contrôle complémentaire`).
    ControleComplementaire = 3,
    /// Acknowledge gap without immediate fix (`Acceptation de risque`).
    AcceptationDeRisque = 4,
    /// Defer action with justification (`Report`).
    Report = 5,
    /// Post-action verification check (`Vérification de suivi`).
    VerificationDeSuivi = 6,
}

/// Business lifecycle state of an action (`Actions -> États métier de l’action`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActionBusinessState {
    /// Calculated by the engine but not yet arbitrated (`Proposée`).
    Proposee = 1,
    /// Executable action awaiting explicit confirmation (`À confirmer`).
    AConfirmer = 2,
    /// Validated for execution or scheduling (`Approuvée`).
    Approuvee = 3,
    /// Rejected by human decision (`Refusée`).
    Refusee = 4,
    /// Postponed with justification (`Différée`).
    Differee = 5,
    /// Currently running (`En cours`).
    EnCours = 6,
    /// Technical execution succeeded (`Réussie` — awaits post-action verification).
    Reussie = 7,
    /// Launched but failed (`Échouée`).
    Echouee = 8,
    /// Independent post-action check completed (`Vérifiée`).
    Verifiee = 9,
    /// Completed and frozen (`Clôturée`).
    Cloturee = 10,
}

/// Exhaustive reason for an [`AuditReservation`] (`Findings → Réserves`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReservationReason {
    /// Required fact is missing (`MissingFact`).
    MissingFact = 1,
    /// Reliable sources contradict each other (`ContradictorySources`).
    ContradictorySources = 2,
    /// Evidence exists but confidence is insufficient (`InsufficientConfidence`).
    InsufficientConfidence = 3,
    /// Asset identity is not reliable enough (`UnidentifiedAsset`).
    UnidentifiedAsset = 4,
    /// Evidence was rejected for integrity, collection, or provenance reasons (`RejectedEvidence`).
    RejectedEvidence = 5,
    /// Fact is stale and the rule does not allow obsolete facts (`StaleFactRejected`).
    StaleFactRejected = 6,
}

/// Explicit reservation generated when a fact is missing, incomplete, contradictory, or low-confidence.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AuditReservation {
    /// Rule identifier that produced the reservation.
    pub rule_id: u16,
    /// Optional asset affected.
    pub asset_id: Option<AssetId>,
    /// Exhaustive reason code.
    pub reason_code: ReservationReason,
    /// Whether this reservation lowers coverage or restricts the conclusion.
    pub lowers_coverage: bool,
}

/// First-class business output when a phase is blocked (e.g. ambiguous/public/shared network in Phase 1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PhaseBlockOutput {
    /// Rule that triggered the block.
    pub rule_id: u16,
    /// Rule version.
    pub rule_version: u16,
    /// Declared blocking reason (`0 = unspecified`).
    pub block_reason_code: u8,
    /// Associated operational/security risk code (`0 = not specified by the corpus`).
    pub associated_risk_code: u8,
    /// Mask of genuinely unmet preconditions (`0` when all were met).
    pub missing_criteria_mask: u16,
    /// Declared resolution procedure (`0 = unspecified`).
    pub resolution_procedure_id: u8,
}

/// Complete 10-question explainability & traceability record (`Traçabilité et explicabilité` §1–10).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RuleEvaluationOutput {
    /// 1. Applied `rule_id` and `rule_version`.
    pub rule_id: u16,
    /// 1b. Applied `rule_version`.
    pub rule_version: u16,
    /// 2. Primary input `fact_id` used (`0` if fact missing).
    pub primary_fact_id: u64,
    /// 2b. Secondary conflicting `fact_id` preserved when sources contradict (`Contradictoire`).
    pub conflicting_fact_id: Option<u64>,
    /// 3. Supporting persisted `EvidenceRef` on `Clé A`.
    pub evidence_ref: Option<EvidenceRef>,
    /// 4. Whether rule preconditions were satisfied.
    pub preconditions_met: bool,
    /// 5. Logical `RuleOutcome` obtained (`Conforme`, `NonConforme`, `Incertain`, `NonApplicable`, `Bloquant`).
    pub rule_outcome: RuleOutcome,
    /// 6. Retained `ConfidenceLevel`.
    pub retained_confidence: ConfidenceLevel,
    /// 7. Qualified `FindingStatus` (`None` if `NonApplicable`, `HorsPerimetre`, or `NonExploitable`).
    pub finding_status: Option<FindingStatus>,
    /// 8. Calculated `FindingPriority` and relative score (`0..=100`).
    pub priority: Option<(FindingPriority, u8)>,
    /// 8b. Whether the priority is provisional because proof is below `rule.min_confidence`.
    pub priority_is_provisional: bool,
    /// 9. Proposed `(ActionKind, ActionBusinessState)`.
    pub proposed_action: Option<(ActionKind, ActionBusinessState)>,
    /// Reservation emitted if evidence is incomplete, contradictory, or low-confidence.
    pub reservation: Option<AuditReservation>,
    /// Phase block emitted if `rule_outcome == RuleOutcome::Bloquant`.
    pub phase_block: Option<PhaseBlockOutput>,
    /// Whether this evaluation counts as covered in the Stage 8 numerator.
    pub counts_as_covered: bool,
    /// Fact provenance, propagated unchanged so `SIMULATED (TEST)` markings reach deliverables.
    pub origin: Option<EvidenceOrigin>,
}

#[allow(clippy::too_many_arguments)]
fn base_output(rule: &RuleDefinition) -> RuleEvaluationOutput {
    RuleEvaluationOutput {
        rule_id: rule.rule_id,
        rule_version: rule.rule_version,
        primary_fact_id: 0,
        conflicting_fact_id: None,
        evidence_ref: None,
        preconditions_met: false,
        rule_outcome: RuleOutcome::Incertain,
        retained_confidence: ConfidenceLevel::Insuffisant,
        finding_status: None,
        priority: None,
        priority_is_provisional: false,
        proposed_action: None,
        reservation: None,
        phase_block: None,
        counts_as_covered: false,
        origin: None,
    }
}

fn with_fact(mut output: RuleEvaluationOutput, fact: &NormalizedFact) -> RuleEvaluationOutput {
    output.primary_fact_id = fact.fact_id;
    output.evidence_ref = Some(fact.evidence_ref);
    output.retained_confidence = fact.confidence;
    output.origin = Some(fact.source_origin);
    output
}

fn reservation(
    rule: &RuleDefinition,
    reason: ReservationReason,
    asset_id: Option<AssetId>,
) -> AuditReservation {
    AuditReservation {
        rule_id: rule.rule_id,
        asset_id,
        reason_code: reason,
        lowers_coverage: true,
    }
}

/// Evaluates a normalized fact through the deterministic 5-stage chain:
/// **Facts → Rules → Findings → Priorities → Actions** (`docs/AAK_Moteur_de_Regles.md`).
///
/// A fact whose `audit_id` or `session_id` differs from `scope` never feeds a finding or action.
#[must_use]
pub fn evaluate_fact_with_rule(
    rule: &RuleDefinition,
    preconditions: &RulePreconditions,
    scope: &MissionScope,
    fact: Option<&NormalizedFact>,
    conflicting_fact_id: Option<u64>,
    _asset_criticality: u8,
    _exposure_weight: u8,
) -> RuleEvaluationOutput {
    let Some(f) = fact else {
        let mut out = base_output(rule);
        out.preconditions_met = preconditions.all_met();
        out.finding_status = Some(FindingStatus::AConfirmer);
        out.proposed_action = Some((
            ActionKind::ControleComplementaire,
            ActionBusinessState::Proposee,
        ));
        out.reservation = Some(reservation(rule, ReservationReason::MissingFact, None));
        return out;
    };

    let mut out = with_fact(base_output(rule), f);

    // Foreign mission/session fact: never exploitable, exactly like an out-of-scope fact.
    if f.audit_id != scope.audit_id || f.session_id != scope.active_session_id {
        return out;
    }

    // Out-of-scope (`HorsPerimetre`) or non-exploitable (`NonExploitable`) facts NEVER feed a finding or action!
    if matches!(
        f.validity,
        FactValidityState::HorsPerimetre | FactValidityState::NonExploitable
    ) {
        if f.validity == FactValidityState::NonExploitable {
            out.reservation = Some(reservation(
                rule,
                ReservationReason::RejectedEvidence,
                f.asset_id,
            ));
        }
        return out;
    }

    // If asset type is incompatible, the rule is NonApplicable.
    if !preconditions.compatible_asset_type {
        out.rule_outcome = RuleOutcome::NonApplicable;
        return out;
    }

    let stale_rejected = f.validity == FactValidityState::Obsolete && !rule.allows_obsolete_fact;
    if !preconditions.all_met()
        || stale_rejected
        || matches!(
            f.validity,
            FactValidityState::Incomplet | FactValidityState::Contradictoire
        )
        || conflicting_fact_id.is_some()
        || f.confidence == ConfidenceLevel::Insuffisant
    {
        let reason =
            if f.validity == FactValidityState::Contradictoire || conflicting_fact_id.is_some() {
                ReservationReason::ContradictorySources
            } else if !preconditions.reliable_asset_identity {
                ReservationReason::UnidentifiedAsset
            } else if stale_rejected {
                ReservationReason::StaleFactRejected
            } else {
                ReservationReason::InsufficientConfidence
            };
        out.preconditions_met = preconditions.all_met();
        out.conflicting_fact_id = conflicting_fact_id;
        out.finding_status = Some(FindingStatus::AConfirmer);
        out.proposed_action = Some((
            ActionKind::ControleComplementaire,
            ActionBusinessState::Proposee,
        ));
        out.reservation = Some(reservation(rule, reason, f.asset_id));
        return out;
    }

    out.preconditions_met = true;

    // Valid fact with satisfied preconditions: evaluate the logical expression.
    if f.observed_value == rule.expected_compliant_value {
        out.rule_outcome = RuleOutcome::Conforme;
        out.finding_status = Some(FindingStatus::Informatif);
        out.counts_as_covered = f.confidence >= rule.min_confidence;
        return out;
    }

    // Phase-blocking violation (e.g. public/shared/ambiguous network in Stage 6).
    if rule.is_phase_blocking_on_violation {
        out.rule_outcome = RuleOutcome::Bloquant;
        out.finding_status = Some(FindingStatus::Confirme);
        out.proposed_action = Some((
            ActionKind::MesureOrganisationnelle,
            ActionBusinessState::AConfirmer,
        ));
        out.phase_block = Some(PhaseBlockOutput {
            rule_id: rule.rule_id,
            rule_version: rule.rule_version,
            block_reason_code: rule.phase_block_reason.map_or(0, |reason| reason as u8),
            associated_risk_code: 0,
            missing_criteria_mask: preconditions.missing_criteria_mask(),
            resolution_procedure_id: rule
                .phase_block_resolution
                .map_or(0, |procedure| procedure as u8),
        });
        return out;
    }

    // NonConforme: check whether confidence meets `rule.min_confidence`.
    let sufficient_proof = f.confidence >= rule.min_confidence;
    out.rule_outcome = RuleOutcome::NonConforme;
    out.finding_status = Some(if sufficient_proof {
        FindingStatus::Confirme
    } else {
        FindingStatus::AConfirmer
    });
    out.priority_is_provisional = !sufficient_proof;
    out.proposed_action = Some(if rule.requires_license_purchase {
        (
            ActionKind::MesureOrganisationnelle,
            ActionBusinessState::Proposee,
        )
    } else if sufficient_proof {
        (
            ActionKind::CorrectionTechnique,
            ActionBusinessState::AConfirmer,
        )
    } else {
        (
            ActionKind::ControleComplementaire,
            ActionBusinessState::Proposee,
        )
    });

    // Priority calculation is intentionally unresolved until G-01 supplies a sourced policy.
    // The engine must not invent a level or score from base severity/asset/exposure inputs (1A-06).
    out.priority = None;
    if !sufficient_proof {
        out.reservation = Some(reservation(
            rule,
            ReservationReason::InsufficientConfidence,
            f.asset_id,
        ));
    }
    out.counts_as_covered = sufficient_proof;
    out
}

/// Human review record preserving manual priority override or risk acceptance (`Revue humaine et escalade`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HumanReviewRecord {
    /// Target `rule_id` / finding reviewed.
    pub rule_id: u16,
    /// Actor identifier (`1 = Auditor`, `2 = Director`).
    pub actor_id: u8,
    /// Justification reason code (`!= 0` required).
    pub reason_code: u16,
    /// Previous priority before manual review.
    pub previous_priority: FindingPriority,
    /// New priority after manual review.
    pub new_priority: FindingPriority,
    /// Previous finding status.
    pub previous_status: FindingStatus,
    /// New finding status (e.g. `Accepte` for formal risk acceptance).
    pub new_status: FindingStatus,
    /// UTC timestamp of the human review decision.
    pub timestamp_utc_s: u64,
}

/// Applies a traced human review override to a finding's priority or status (`Priorities -> Revue humaine`).
///
/// Invariants:
/// - Never overwrites without recording `actor_id`, `reason_code != 0`, and `previous_priority`.
/// - An auditor cannot unilaterally accept a risk (`Accepte` requires the Director).
/// - A no-op review (same priority and same status) is rejected as a misleading trace.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn apply_human_priority_review(
    rule_id: u16,
    actor_id: u8,
    reason_code: u16,
    previous_priority: FindingPriority,
    new_priority: FindingPriority,
    previous_status: FindingStatus,
    new_status: FindingStatus,
    timestamp_utc_s: u64,
) -> Option<HumanReviewRecord> {
    if actor_id == 0 || reason_code == 0 {
        return None;
    }
    if actor_id == 1 && matches!(new_status, FindingStatus::Accepte) {
        return None;
    }
    if new_priority == previous_priority && new_status == previous_status {
        return None;
    }
    Some(HumanReviewRecord {
        rule_id,
        actor_id,
        reason_code,
        previous_priority,
        new_priority,
        previous_status,
        new_status,
        timestamp_utc_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::{ArtifactKind, ArtifactRef, AuditId, OriginTag};

    const SCOPE: MissionScope = MissionScope {
        audit_id: AuditId([7; 16]),
        active_session_id: 1,
    };

    fn evidence(tag: u8) -> EvidenceRef {
        ArtifactRef {
            sha256: [tag; 32],
            revision: 1,
            len_kb: 1,
            origin_tag: OriginTag::Real,
            kind: ArtifactKind::HostEvidence,
        }
    }

    fn fact(
        observed_value: u32,
        validity: FactValidityState,
        confidence: ConfidenceLevel,
    ) -> NormalizedFact {
        NormalizedFact {
            fact_id: 42,
            audit_id: SCOPE.audit_id,
            session_id: SCOPE.active_session_id,
            asset_id: Some(AssetId([9; 16])),
            fact_type: 3,
            observed_value,
            source_origin: EvidenceOrigin::Real,
            timestamp_utc_s: 1_700_000_000,
            evidence_ref: evidence(3),
            confidence,
            validity,
        }
    }

    fn rule() -> RuleDefinition {
        RuleDefinition {
            rule_id: 7,
            rule_version: 2,
            domain: RuleDomain::Poste,
            min_confidence: ConfidenceLevel::Moyen,
            allows_obsolete_fact: false,
            expected_compliant_value: 1,
            is_phase_blocking_on_violation: false,
            phase_block_reason: None,
            phase_block_resolution: None,
            base_severity: 8,
            requires_license_purchase: false,
        }
    }

    const PRE: RulePreconditions = RulePreconditions {
        asset_in_authorized_scope: true,
        compatible_asset_type: true,
        phase_authorized: true,
        sufficient_rights: true,
        compatible_context: true,
        reliable_asset_identity: true,
    };

    fn eval(
        rule: &RuleDefinition,
        preconditions: &RulePreconditions,
        fact: Option<&NormalizedFact>,
        conflicting_fact_id: Option<u64>,
        asset_criticality: u8,
        exposure_weight: u8,
    ) -> RuleEvaluationOutput {
        evaluate_fact_with_rule(
            rule,
            preconditions,
            &SCOPE,
            fact,
            conflicting_fact_id,
            asset_criticality,
            exposure_weight,
        )
    }

    #[test]
    fn rules_missing_fact_reserves_and_lowers_coverage() {
        let out = eval(&rule(), &PRE, None, None, 5, 5);
        assert_eq!(out.rule_outcome, RuleOutcome::Incertain);
        assert_eq!(out.finding_status, Some(FindingStatus::AConfirmer));
        let reservation = out.reservation.expect("missing fact must reserve");
        assert_eq!(reservation.reason_code, ReservationReason::MissingFact);
        assert!(reservation.lowers_coverage);
        assert!(!out.counts_as_covered);
        assert_eq!(
            out.proposed_action,
            Some((
                ActionKind::ControleComplementaire,
                ActionBusinessState::Proposee
            ))
        );
    }

    #[test]
    fn rules_out_of_scope_and_non_exploitable_facts_never_feed_findings_or_actions() {
        for validity in [
            FactValidityState::HorsPerimetre,
            FactValidityState::NonExploitable,
        ] {
            let out = eval(
                &rule(),
                &PRE,
                Some(&fact(0, validity, ConfidenceLevel::Eleve)),
                None,
                5,
                5,
            );
            assert!(
                out.finding_status.is_none(),
                "{validity:?} must not produce a finding"
            );
            assert!(
                out.proposed_action.is_none(),
                "{validity:?} must not propose an action"
            );
            assert!(!out.counts_as_covered);
            assert!(!out.preconditions_met);
        }
        let non_exploitable = eval(
            &rule(),
            &PRE,
            Some(&fact(
                0,
                FactValidityState::NonExploitable,
                ConfidenceLevel::Faible,
            )),
            None,
            0,
            0,
        );
        assert_eq!(
            non_exploitable.reservation.map(|r| r.reason_code),
            Some(ReservationReason::RejectedEvidence)
        );
    }

    #[test]
    fn rules_foreign_mission_or_session_facts_are_never_exploited() {
        let mut foreign_mission = fact(0, FactValidityState::Valide, ConfidenceLevel::Eleve);
        foreign_mission.audit_id = AuditId([8; 16]);
        let out = eval(&rule(), &PRE, Some(&foreign_mission), None, 9, 9);
        assert!(out.finding_status.is_none());
        assert!(out.proposed_action.is_none());
        assert!(!out.counts_as_covered);

        let mut foreign_session = fact(0, FactValidityState::Valide, ConfidenceLevel::Eleve);
        foreign_session.session_id = 99;
        let out = eval(&rule(), &PRE, Some(&foreign_session), None, 9, 9);
        assert!(out.finding_status.is_none());
        assert!(out.proposed_action.is_none());
        assert!(!out.counts_as_covered);
    }

    #[test]
    fn rules_contradictory_facts_are_never_silently_arbitrated() {
        let out = eval(
            &rule(),
            &PRE,
            Some(&fact(
                0,
                FactValidityState::Contradictoire,
                ConfidenceLevel::Eleve,
            )),
            Some(99),
            5,
            5,
        );
        assert_eq!(out.rule_outcome, RuleOutcome::Incertain);
        assert_eq!(out.finding_status, Some(FindingStatus::AConfirmer));
        assert_eq!(out.primary_fact_id, 42);
        assert_eq!(out.conflicting_fact_id, Some(99));
        let reservation = out.reservation.expect("contradiction must reserve");
        assert_eq!(
            reservation.reason_code,
            ReservationReason::ContradictorySources
        );
        assert!(reservation.lowers_coverage);
        assert!(out.priority.is_none());
        assert!(!out.counts_as_covered);
    }

    #[test]
    fn rules_obsolete_facts_require_explicit_rule_permission() {
        let obsolete = fact(1, FactValidityState::Obsolete, ConfidenceLevel::Eleve);
        let rejected = eval(&rule(), &PRE, Some(&obsolete), None, 0, 0);
        assert_eq!(rejected.rule_outcome, RuleOutcome::Incertain);
        assert_eq!(rejected.finding_status, Some(FindingStatus::AConfirmer));
        assert_eq!(
            rejected.reservation.map(|r| r.reason_code),
            Some(ReservationReason::StaleFactRejected)
        );
        assert!(!rejected.counts_as_covered);

        let mut tolerant = rule();
        tolerant.allows_obsolete_fact = true;
        let accepted = eval(&tolerant, &PRE, Some(&obsolete), None, 0, 0);
        assert_eq!(accepted.rule_outcome, RuleOutcome::Conforme);
        assert!(accepted.counts_as_covered);
    }

    #[test]
    fn rules_incompatible_asset_and_unreliable_identity_are_not_findings() {
        let mut incompatible = PRE;
        incompatible.compatible_asset_type = false;
        let out = eval(
            &rule(),
            &incompatible,
            Some(&fact(0, FactValidityState::Valide, ConfidenceLevel::Eleve)),
            None,
            5,
            5,
        );
        assert_eq!(out.rule_outcome, RuleOutcome::NonApplicable);
        assert!(out.finding_status.is_none());
        assert!(out.proposed_action.is_none());

        let mut unreliable = PRE;
        unreliable.reliable_asset_identity = false;
        let out = eval(
            &rule(),
            &unreliable,
            Some(&fact(0, FactValidityState::Valide, ConfidenceLevel::Eleve)),
            None,
            5,
            5,
        );
        assert_eq!(out.rule_outcome, RuleOutcome::Incertain);
        assert_eq!(
            out.reservation.map(|r| r.reason_code),
            Some(ReservationReason::UnidentifiedAsset)
        );
    }

    #[test]
    fn rules_ambiguous_network_violation_yields_declared_bloquant_phase_block() {
        let mut blocking = rule();
        blocking.domain = RuleDomain::Reseau;
        blocking.is_phase_blocking_on_violation = true;
        blocking.phase_block_reason = Some(PhaseBlockReason::SharedNetwork);
        blocking.phase_block_resolution = Some(ResolutionProcedure::SwitchToAuthorizedPrivateLan);
        blocking.expected_compliant_value = 0;
        let out = eval(
            &blocking,
            &PRE,
            Some(&fact(2, FactValidityState::Valide, ConfidenceLevel::Eleve)),
            None,
            5,
            5,
        );
        assert_eq!(out.rule_outcome, RuleOutcome::Bloquant);
        assert_eq!(out.finding_status, Some(FindingStatus::Confirme));
        assert!(out.priority.is_none());
        assert!(!out.priority_is_provisional);
        let block = out.phase_block.expect("ambiguity must block the phase");
        assert_eq!(block.rule_id, blocking.rule_id);
        assert_eq!(block.rule_version, blocking.rule_version);
        assert_eq!(
            block.block_reason_code,
            PhaseBlockReason::SharedNetwork as u8
        );
        assert_eq!(
            block.resolution_procedure_id,
            ResolutionProcedure::SwitchToAuthorizedPrivateLan as u8
        );
        assert_eq!(block.missing_criteria_mask, 0);
        assert!(!out.counts_as_covered);
    }

    #[test]
    fn rules_blocked_phase_reports_only_genuinely_missing_criteria() {
        let mut blocking = rule();
        blocking.is_phase_blocking_on_violation = true;
        blocking.expected_compliant_value = 0;
        let mut pre = PRE;
        pre.asset_in_authorized_scope = false;
        pre.reliable_asset_identity = false;
        let out = eval(
            &blocking,
            &pre,
            Some(&fact(2, FactValidityState::Valide, ConfidenceLevel::Eleve)),
            None,
            5,
            5,
        );
        // Unmet preconditions take precedence over the blocking branch: no invented block.
        assert_eq!(out.rule_outcome, RuleOutcome::Incertain);
        assert!(out.phase_block.is_none());
        assert_eq!(pre.missing_criteria_mask(), 0b10_0001);
    }

    #[test]
    fn rules_conforme_and_non_conforme_outcomes_track_confidence_and_license() {
        let conforme = eval(
            &rule(),
            &PRE,
            Some(&fact(1, FactValidityState::Valide, ConfidenceLevel::Eleve)),
            None,
            5,
            5,
        );
        assert_eq!(conforme.rule_outcome, RuleOutcome::Conforme);
        assert_eq!(conforme.finding_status, Some(FindingStatus::Informatif));
        assert!(conforme.priority.is_none());
        assert!(conforme.counts_as_covered);

        let non_conforme = eval(
            &rule(),
            &PRE,
            Some(&fact(0, FactValidityState::Valide, ConfidenceLevel::Eleve)),
            None,
            8,
            5,
        );
        assert_eq!(non_conforme.rule_outcome, RuleOutcome::NonConforme);
        assert_eq!(non_conforme.finding_status, Some(FindingStatus::Confirme));
        assert!(non_conforme.priority.is_none());
        assert!(!non_conforme.priority_is_provisional);
        assert_eq!(
            non_conforme.proposed_action,
            Some((
                ActionKind::CorrectionTechnique,
                ActionBusinessState::AConfirmer
            ))
        );
        assert!(non_conforme.counts_as_covered);

        let mut weak_rule = rule();
        weak_rule.min_confidence = ConfidenceLevel::Eleve;
        let weak = eval(
            &weak_rule,
            &PRE,
            Some(&fact(0, FactValidityState::Valide, ConfidenceLevel::Moyen)),
            None,
            9,
            9,
        );
        assert_eq!(weak.finding_status, Some(FindingStatus::AConfirmer));
        assert_eq!(
            weak.reservation.map(|r| r.reason_code),
            Some(ReservationReason::InsufficientConfidence)
        );
        assert!(!weak.counts_as_covered);
        assert!(weak.priority_is_provisional);
        assert!(weak.priority.is_none());

        let mut licensed = rule();
        licensed.requires_license_purchase = true;
        let out = eval(
            &licensed,
            &PRE,
            Some(&fact(0, FactValidityState::Valide, ConfidenceLevel::Eleve)),
            None,
            5,
            5,
        );
        assert!(out.priority.is_none());
        assert_eq!(
            out.proposed_action,
            Some((
                ActionKind::MesureOrganisationnelle,
                ActionBusinessState::Proposee
            ))
        );
    }

    #[test]
    fn rules_simulated_origin_and_hypothesis_survive_the_engine() {
        use aak_ports::HypothesisId;
        let mut simulated = fact(0, FactValidityState::Valide, ConfidenceLevel::Eleve);
        simulated.source_origin = EvidenceOrigin::Simulated {
            hypothesis_id: HypothesisId("HYP-HOST-M01"),
        };
        let out = eval(&rule(), &PRE, Some(&simulated), None, 5, 5);
        assert_eq!(out.origin, Some(simulated.source_origin));
        assert!(matches!(
            out.origin,
            Some(EvidenceOrigin::Simulated { hypothesis_id }) if hypothesis_id.0 == "HYP-HOST-M01"
        ));
    }

    #[test]
    fn rules_human_review_requires_actor_reason_real_transition_and_director_for_risk_acceptance() {
        let record = apply_human_priority_review(
            7,
            2,
            11,
            FindingPriority::Moderee,
            FindingPriority::Critique,
            FindingStatus::Confirme,
            FindingStatus::Accepte,
            1_700_000_500,
        );
        let record = record.expect("valid review must be traced");
        assert_eq!(record.rule_id, 7);
        assert_eq!(record.actor_id, 2);
        assert_eq!(record.reason_code, 11);
        assert_eq!(record.previous_priority, FindingPriority::Moderee);
        assert_eq!(record.new_priority, FindingPriority::Critique);
        assert_eq!(record.previous_status, FindingStatus::Confirme);
        assert_eq!(record.new_status, FindingStatus::Accepte);
        assert_eq!(record.timestamp_utc_s, 1_700_000_500);

        assert!(apply_human_priority_review(
            7,
            1,
            0,
            FindingPriority::Moderee,
            FindingPriority::Critique,
            FindingStatus::Confirme,
            FindingStatus::Accepte,
            0,
        )
        .is_none());
        assert!(apply_human_priority_review(
            7,
            0,
            9,
            FindingPriority::Moderee,
            FindingPriority::Critique,
            FindingStatus::Confirme,
            FindingStatus::Accepte,
            0,
        )
        .is_none());
        assert!(apply_human_priority_review(
            7,
            1,
            9,
            FindingPriority::Moderee,
            FindingPriority::Critique,
            FindingStatus::Confirme,
            FindingStatus::Accepte,
            0,
        )
        .is_none());
        assert!(apply_human_priority_review(
            7,
            2,
            9,
            FindingPriority::Critique,
            FindingPriority::Critique,
            FindingStatus::Confirme,
            FindingStatus::Confirme,
            0,
        )
        .is_none());
    }

    #[test]
    fn rules_confidence_ordering_matches_minimum_threshold_semantics() {
        assert!(ConfidenceLevel::Insuffisant < ConfidenceLevel::Faible);
        assert!(ConfidenceLevel::Faible < ConfidenceLevel::Moyen);
        assert!(ConfidenceLevel::Moyen < ConfidenceLevel::Eleve);
    }

    #[test]
    fn rules_priority_remains_unresolved_until_g01() {
        let out = eval(
            &rule(),
            &PRE,
            Some(&fact(0, FactValidityState::Valide, ConfidenceLevel::Eleve)),
            None,
            10,
            10,
        );
        assert_eq!(out.rule_outcome, RuleOutcome::NonConforme);
        assert!(out.priority.is_none());
        assert!(!out.priority_is_provisional);
    }
}
