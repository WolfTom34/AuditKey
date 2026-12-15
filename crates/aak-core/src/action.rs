//! E2 action plan: findings to actions, explicit confirmation, refusal/defer justification, and
//! director-only risk acceptance.
//!
//! The engine never executes a remediation. `EC` actions are refused while no qualified adapter is
//! available; `AM` actions remain manual and are never promoted to verified without independent
//! evidence.

use crate::rules_engine::{ActionBusinessState, ActionKind};
use aak_ports::sha256_digest;
use serde::{Deserialize, Serialize};

/// Maximum length of an action justification.
pub const ACTION_JUSTIFICATION_MAX_BYTES: usize = 512;
/// Maximum number of findings linked to one action (the host audit has 26 controls).
pub const MAX_ACTION_FINDINGS: usize = 26;
/// Maximum number of actions in one mission.
pub const MAX_ACTIONS_PER_MISSION: usize = 128;

/// Execution mode of an action.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActionExecutionMode {
    /// Manual action (never executed by the product).
    Am = 1,
    /// Executable remediation, requires a qualified adapter.
    Ec = 2,
    /// Out-of-V1 recommendation.
    Hv1 = 3,
}

/// One append-only decision event.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDecision {
    /// Actor code (`1 = Auditor`, `2 = Director`).
    pub actor: u8,
    /// Decision code (`1 = approve`, `2 = refuse`, `3 = defer`).
    pub decision: u8,
    /// SHA-256 of the justification, or zero when absent.
    pub justification_digest: [u8; 32],
    /// Decision timestamp.
    pub at_utc_s: u64,
}

/// One action in the mission action plan.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionRecord {
    /// Stable action identifier within the mission.
    pub action_id: u32,
    /// Mission audit identifier.
    pub audit_id: [u8; 16],
    /// G-01 rule identifiers the action addresses.
    pub finding_rule_ids: Vec<u16>,
    /// Host asset attributed to the action, when it concerns one host.
    #[serde(default)]
    pub host_asset_id: Option<[u8; 16]>,
    /// Action kind.
    pub kind: ActionKind,
    /// Execution mode.
    pub mode: ActionExecutionMode,
    /// Linked `EC` remediation code (`REMxx`), when this action is an EC outcome.
    #[serde(default)]
    pub remediation_id: Option<u8>,
    /// Lifecycle status.
    pub status: ActionBusinessState,
    /// Whether an explicit confirmation is required.
    pub requires_confirmation: bool,
    /// Optional justification supplied when the action was proposed.
    pub proposal_justification: Option<String>,
    /// Optional justification supplied for a refusal or deferral.
    pub decision_justification: Option<String>,
    /// Actor code (`1 = Auditor`, `2 = Director`) that created the action.
    pub created_by: u8,
    /// Actor code that confirmed the action, if any.
    pub confirmed_by: Option<u8>,
    /// Actor code that recorded the last decision, if any.
    #[serde(default)]
    pub decided_by: Option<u8>,
    /// Append-only decision history.
    #[serde(default)]
    pub decision_history: Vec<ActionDecision>,
    /// Creation timestamp in UTC seconds.
    pub created_at_utc_s: u64,
    /// Last update timestamp in UTC seconds.
    pub updated_at_utc_s: u64,
    /// Manual action declared done by the auditor (`AM` only), UTC seconds.
    #[serde(default)]
    pub manual_declared_at_utc_s: Option<u64>,
    /// Independent recontrol of a manual action, UTC seconds.
    #[serde(default)]
    pub manual_verified_at_utc_s: Option<u64>,
}

/// Action-plan validation failure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionError {
    /// No finding rule identifier.
    MissingFinding,
    /// A finding rule identifier does not exist in the candidate.
    FindingNotFound,
    /// Duplicate finding rule identifier.
    DuplicateFinding,
    /// An `EC` action has no qualified adapter (E1 absent).
    EcNotQualified,
    /// An `HV1` action is a recommendation outside V1 and cannot be executed.
    Hv1OutOfV1,
    /// A refusal/defer/failure requires a justification.
    JustificationRequired,
    /// The action is already closed.
    AlreadyClosed,
    /// The action is not in a state that allows the transition.
    InvalidTransition,
    /// The action identifier is unknown.
    UnknownAction,
    /// An empty or oversized field.
    InvalidField,
    /// The actor is not allowed to perform the transition.
    UnauthorizedActor,
}

impl ActionError {
    /// Stable workflow error code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::MissingFinding => "ACTION_FINDING_REQUIRED",
            Self::FindingNotFound => "ACTION_FINDING_NOT_FOUND",
            Self::DuplicateFinding => "ACTION_FINDING_DUPLICATE",
            Self::EcNotQualified => "ACTION_EC_NOT_QUALIFIED",
            Self::Hv1OutOfV1 => "ACTION_HV1_OUT_OF_V1",
            Self::JustificationRequired => "ACTION_JUSTIFICATION_REQUIRED",
            Self::AlreadyClosed => "ACTION_ALREADY_CLOSED",
            Self::InvalidTransition => "ACTION_INVALID_TRANSITION",
            Self::UnknownAction => "ACTION_UNKNOWN",
            Self::InvalidField => "ACTION_FIELD_INVALID",
            Self::UnauthorizedActor => "ACTION_UNAUTHORIZED",
        }
    }
}

impl ActionRecord {
    /// Creates a proposed action.
    ///
    /// # Errors
    /// Returns [`ActionError`] for an empty/duplicate finding, an invalid justification, an `EC`
    /// action without a qualified adapter, or an invalid field.
    #[allow(clippy::too_many_arguments)]
    pub fn propose(
        action_id: u32,
        audit_id: [u8; 16],
        finding_rule_ids: Vec<u16>,
        kind: ActionKind,
        mode: ActionExecutionMode,
        justification: Option<String>,
        actor_code: u8,
        now_utc_s: u64,
    ) -> Result<Self, ActionError> {
        if finding_rule_ids.is_empty() {
            return Err(ActionError::MissingFinding);
        }
        let original_len = finding_rule_ids.len();
        let mut unique = finding_rule_ids;
        unique.sort_unstable();
        unique.dedup();
        if unique.len() != original_len {
            return Err(ActionError::DuplicateFinding);
        }
        if unique.contains(&0) {
            return Err(ActionError::FindingNotFound);
        }
        if mode == ActionExecutionMode::Ec {
            return Err(ActionError::EcNotQualified);
        }
        if mode == ActionExecutionMode::Hv1 {
            return Err(ActionError::Hv1OutOfV1);
        }
        let justification = normalize_justification(justification)?;
        if matches!(kind, ActionKind::AcceptationDeRisque | ActionKind::Report)
            && justification.is_none()
        {
            return Err(ActionError::JustificationRequired);
        }
        Ok(Self {
            action_id,
            audit_id,
            finding_rule_ids: unique,
            host_asset_id: None,
            kind,
            mode,
            remediation_id: None,
            status: ActionBusinessState::Proposee,
            requires_confirmation: true,
            proposal_justification: justification,
            decision_justification: None,
            created_by: actor_code,
            confirmed_by: None,
            decided_by: None,
            decision_history: Vec::new(),
            created_at_utc_s: now_utc_s,
            updated_at_utc_s: now_utc_s,
            manual_declared_at_utc_s: None,
            manual_verified_at_utc_s: None,
        })
    }

    /// Declares a manual (`AM`) action as performed by a human operator.
    ///
    /// The action must be approved and manual. The declaration never marks the action verified.
    ///
    /// # Errors
    /// Returns [`ActionError::InvalidTransition`] when the action is not an approved `AM` action
    /// or was already declared.
    pub fn declare_manual_done(
        &mut self,
        actor_code: u8,
        now_utc_s: u64,
    ) -> Result<(), ActionError> {
        if self.mode != ActionExecutionMode::Am
            || self.status != ActionBusinessState::Approuvee
            || self.manual_declared_at_utc_s.is_some()
        {
            return Err(ActionError::InvalidTransition);
        }
        self.status = ActionBusinessState::Reussie;
        self.manual_declared_at_utc_s = Some(now_utc_s);
        self.decided_by = Some(actor_code);
        self.updated_at_utc_s = now_utc_s;
        self.decision_history.push(ActionDecision {
            actor: actor_code,
            decision: 6,
            justification_digest: [0; 32],
            at_utc_s: now_utc_s,
        });
        Ok(())
    }

    /// Recontrols a declared manual action from independent evidence.
    ///
    /// `verified == true` keeps the manual action distinct as `MANUAL_VERIFIED_DISTINCT`; a
    /// negative recontrol leaves it `MANUAL_DECLARED_UNVERIFIED`.
    ///
    /// # Errors
    /// Returns [`ActionError::InvalidTransition`] when the action is not a declared `AM` action
    /// or was already verified.
    pub fn recontrol_manual(
        &mut self,
        actor_code: u8,
        verified: bool,
        now_utc_s: u64,
    ) -> Result<(), ActionError> {
        if self.mode != ActionExecutionMode::Am
            || self.manual_declared_at_utc_s.is_none()
            || self.manual_verified_at_utc_s.is_some()
        {
            return Err(ActionError::InvalidTransition);
        }
        if verified {
            self.status = ActionBusinessState::Verifiee;
            self.manual_verified_at_utc_s = Some(now_utc_s);
        }
        self.decided_by = Some(actor_code);
        self.updated_at_utc_s = now_utc_s;
        self.decision_history.push(ActionDecision {
            actor: actor_code,
            decision: if verified { 7 } else { 8 },
            justification_digest: [0; 32],
            at_utc_s: now_utc_s,
        });
        Ok(())
    }

    /// Confirms the action.
    ///
    /// # Errors
    /// Returns [`ActionError`] if the action is closed, `EC` is not qualified, or the transition
    /// is invalid. Risk acceptance is allowed for an Auditor or a Director; the Director validates
    /// the final report and its reserves.
    pub fn confirm(&mut self, actor_code: u8, now_utc_s: u64) -> Result<(), ActionError> {
        if self.status == ActionBusinessState::Cloturee {
            return Err(ActionError::AlreadyClosed);
        }
        if self.mode == ActionExecutionMode::Ec {
            return Err(ActionError::EcNotQualified);
        }
        if self.mode == ActionExecutionMode::Hv1 {
            return Err(ActionError::Hv1OutOfV1);
        }
        if !matches!(
            self.status,
            ActionBusinessState::Proposee
                | ActionBusinessState::AConfirmer
                | ActionBusinessState::Differee
        ) {
            return Err(ActionError::InvalidTransition);
        }
        self.status = ActionBusinessState::Approuvee;
        self.decision_history.push(ActionDecision {
            actor: actor_code,
            decision: 1,
            justification_digest: self
                .proposal_justification
                .as_deref()
                .map_or([0; 32], |text| sha256_digest(text.as_bytes())),
            at_utc_s: now_utc_s,
        });
        if matches!(
            self.kind,
            ActionKind::AcceptationDeRisque | ActionKind::Report
        ) {
            self.decision_justification = self.proposal_justification.clone();
        } else {
            self.decision_justification = None;
        }
        self.confirmed_by = Some(actor_code);
        self.decided_by = Some(actor_code);
        self.updated_at_utc_s = now_utc_s;
        Ok(())
    }

    /// Refuses the action with a mandatory justification.
    ///
    /// # Errors
    /// Returns [`ActionError`] if the justification is empty, the action was already approved, or
    /// the actor is not allowed.
    pub fn refuse(
        &mut self,
        actor_code: u8,
        justification: &str,
        now_utc_s: u64,
    ) -> Result<(), ActionError> {
        self.ensure_decidable()?;
        let justification = normalize_justification(Some(justification.to_owned()))?
            .ok_or(ActionError::JustificationRequired)?;
        self.status = ActionBusinessState::Refusee;
        self.decision_history.push(ActionDecision {
            actor: actor_code,
            decision: 2,
            justification_digest: sha256_digest(justification.as_bytes()),
            at_utc_s: now_utc_s,
        });
        self.decision_justification = Some(justification);
        self.confirmed_by = None;
        self.decided_by = Some(actor_code);
        self.updated_at_utc_s = now_utc_s;
        Ok(())
    }

    /// Defers the action with a mandatory justification.
    ///
    /// # Errors
    /// Returns [`ActionError`] if the justification is empty, the action was already approved, or
    /// the actor is not allowed.
    pub fn defer(
        &mut self,
        actor_code: u8,
        justification: &str,
        now_utc_s: u64,
    ) -> Result<(), ActionError> {
        self.ensure_decidable()?;
        let justification = normalize_justification(Some(justification.to_owned()))?
            .ok_or(ActionError::JustificationRequired)?;
        self.status = ActionBusinessState::Differee;
        self.decision_history.push(ActionDecision {
            actor: actor_code,
            decision: 3,
            justification_digest: sha256_digest(justification.as_bytes()),
            at_utc_s: now_utc_s,
        });
        self.decision_justification = Some(justification);
        self.confirmed_by = None;
        self.decided_by = Some(actor_code);
        self.updated_at_utc_s = now_utc_s;
        Ok(())
    }

    /// Returns a stable digest of the proposal justification (or zero when absent).
    #[must_use]
    pub fn proposal_justification_digest(&self) -> [u8; 32] {
        self.proposal_justification
            .as_deref()
            .map_or([0u8; 32], |text| sha256_digest(text.as_bytes()))
    }

    /// Returns a stable digest of the decision justification (or zero when absent).
    #[must_use]
    pub fn decision_justification_digest(&self) -> [u8; 32] {
        self.decision_justification
            .as_deref()
            .map_or([0u8; 32], |text| sha256_digest(text.as_bytes()))
    }

    /// Validates a restored action against structural invariants.
    ///
    /// # Errors
    /// Returns [`ActionError`] for an empty/duplicate/oversized finding list, an invalid field, or
    /// an inconsistent confirmation state.
    pub fn validate(&self) -> Result<(), ActionError> {
        if self.mode == ActionExecutionMode::Ec {
            return Err(ActionError::EcNotQualified);
        }
        if self.mode == ActionExecutionMode::Hv1 {
            return Err(ActionError::Hv1OutOfV1);
        }
        if self.finding_rule_ids.is_empty() || self.finding_rule_ids.len() > MAX_ACTION_FINDINGS {
            return Err(ActionError::MissingFinding);
        }
        if self
            .finding_rule_ids
            .windows(2)
            .any(|pair| pair[0] >= pair[1])
        {
            return Err(ActionError::DuplicateFinding);
        }
        for text in [
            self.proposal_justification.as_deref(),
            self.decision_justification.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            if text.len() > ACTION_JUSTIFICATION_MAX_BYTES
                || text.chars().any(is_disallowed_format_char)
            {
                return Err(ActionError::InvalidField);
            }
        }
        if !matches!(self.created_by, 1 | 2)
            || self
                .confirmed_by
                .is_some_and(|actor| !matches!(actor, 1 | 2))
            || self.decided_by.is_some_and(|actor| !matches!(actor, 1 | 2))
        {
            return Err(ActionError::UnauthorizedActor);
        }
        if self.decision_history.iter().any(|decision| {
            !matches!(decision.actor, 1 | 2) || !(1..=3).contains(&decision.decision)
        }) {
            return Err(ActionError::UnauthorizedActor);
        }
        match self.status {
            ActionBusinessState::Approuvee => {
                if self.confirmed_by.is_none() || self.decided_by != self.confirmed_by {
                    return Err(ActionError::InvalidTransition);
                }
            }
            ActionBusinessState::Refusee | ActionBusinessState::Differee => {
                if self.confirmed_by.is_some() || self.decided_by.is_none() {
                    return Err(ActionError::InvalidTransition);
                }
            }
            ActionBusinessState::Proposee | ActionBusinessState::AConfirmer
                if self.confirmed_by.is_some() || self.decided_by.is_some() =>
            {
                return Err(ActionError::InvalidTransition);
            }
            ActionBusinessState::Proposee | ActionBusinessState::AConfirmer => {}
            _ => {}
        }
        if self.status != ActionBusinessState::Proposee
            && self.status != ActionBusinessState::AConfirmer
            && self
                .decision_history
                .last()
                .is_none_or(|decision| decision.actor != self.decided_by.unwrap_or(0))
        {
            return Err(ActionError::InvalidTransition);
        }
        Ok(())
    }

    /// Synthesizes a history entry for a legacy restored action.
    pub fn backfill_history(&mut self) {
        if !self.decision_history.is_empty() {
            return;
        }
        let decision = match self.status {
            ActionBusinessState::Approuvee => 1,
            ActionBusinessState::Refusee => 2,
            ActionBusinessState::Differee => 3,
            _ => return,
        };
        self.decision_history.push(ActionDecision {
            actor: self
                .decided_by
                .or(self.confirmed_by)
                .unwrap_or(self.created_by),
            decision,
            justification_digest: self.decision_justification_digest(),
            at_utc_s: self.updated_at_utc_s,
        });
    }

    /// SHA-256 of the append-only decision history.
    #[must_use]
    pub fn decision_history_digest(&self) -> [u8; 32] {
        let mut bytes = Vec::with_capacity(self.decision_history.len() * 42);
        for decision in &self.decision_history {
            bytes.push(decision.actor);
            bytes.push(decision.decision);
            bytes.extend_from_slice(&decision.justification_digest);
            bytes.extend_from_slice(&decision.at_utc_s.to_le_bytes());
        }
        sha256_digest(&bytes)
    }

    fn ensure_decidable(&self) -> Result<(), ActionError> {
        if self.status == ActionBusinessState::Cloturee {
            return Err(ActionError::AlreadyClosed);
        }
        if !matches!(
            self.status,
            ActionBusinessState::Proposee
                | ActionBusinessState::AConfirmer
                | ActionBusinessState::Differee
        ) {
            return Err(ActionError::InvalidTransition);
        }
        Ok(())
    }
}

fn is_disallowed_format_char(character: char) -> bool {
    character.is_control()
        || matches!(
            character as u32,
            0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2069 | 0xFEFF
        )
}

fn normalize_justification(justification: Option<String>) -> Result<Option<String>, ActionError> {
    let Some(value) = justification else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.len() > ACTION_JUSTIFICATION_MAX_BYTES
        || trimmed.chars().any(is_disallowed_format_char)
    {
        return Err(ActionError::InvalidField);
    }
    Ok(Some(trimmed.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action() -> ActionRecord {
        ActionRecord::propose(
            1,
            [0x42; 16],
            vec![105],
            ActionKind::CorrectionTechnique,
            ActionExecutionMode::Am,
            None,
            1,
            1_700_000_000,
        )
        .expect("action")
    }

    #[test]
    fn ec_is_refused_without_a_qualified_adapter() {
        assert_eq!(
            ActionRecord::propose(
                1,
                [0x42; 16],
                vec![105],
                ActionKind::CorrectionTechnique,
                ActionExecutionMode::Ec,
                None,
                1,
                1_700_000_000,
            ),
            Err(ActionError::EcNotQualified)
        );
    }

    #[test]
    fn hv1_is_not_executable_or_confirmable() {
        assert_eq!(
            ActionRecord::propose(
                1,
                [0x42; 16],
                vec![105],
                ActionKind::CorrectionTechnique,
                ActionExecutionMode::Hv1,
                None,
                1,
                1_700_000_000,
            ),
            Err(ActionError::Hv1OutOfV1)
        );
    }

    #[test]
    fn confirmed_action_validates_with_history() {
        let mut action = action();
        action.confirm(1, 1_700_000_001).expect("confirm");
        assert!(action.validate().is_ok());
        assert_eq!(action.decision_history.len(), 1);
        assert_eq!(action.decision_history[0].decision, 1);
    }

    #[test]
    fn confirmation_and_risk_acceptance_are_guarded() {
        let mut action = action();
        action.confirm(1, 1_700_000_001).expect("auditor confirms");
        assert_eq!(action.status, ActionBusinessState::Approuvee);
        assert_eq!(action.confirmed_by, Some(1));

        let mut risk = ActionRecord::propose(
            2,
            [0x42; 16],
            vec![105],
            ActionKind::AcceptationDeRisque,
            ActionExecutionMode::Am,
            Some("risque accepté".to_owned()),
            1,
            1_700_000_000,
        )
        .expect("risk action");
        risk.confirm(1, 1_700_000_001)
            .expect("auditor confirms risk acceptance");
        assert_eq!(risk.confirmed_by, Some(1));

        let mut director_risk = ActionRecord::propose(
            3,
            [0x42; 16],
            vec![105],
            ActionKind::AcceptationDeRisque,
            ActionExecutionMode::Am,
            Some("risque accepté".to_owned()),
            2,
            1_700_000_000,
        )
        .expect("risk action");
        director_risk
            .confirm(2, 1_700_000_002)
            .expect("director confirms");
    }

    #[test]
    fn manual_action_requires_declaration_then_independent_recontrol() {
        let mut action = action();
        action
            .confirm(1, 1_700_000_010)
            .expect("manual action approved");
        assert_eq!(
            action.recontrol_manual(1, true, 1_700_000_011),
            Err(ActionError::InvalidTransition)
        );
        action
            .declare_manual_done(1, 1_700_000_012)
            .expect("declared manually");
        assert_eq!(action.status, ActionBusinessState::Reussie);
        assert_eq!(action.manual_declared_at_utc_s, Some(1_700_000_012));
        action
            .recontrol_manual(1, true, 1_700_000_013)
            .expect("recontrolled");
        assert_eq!(action.status, ActionBusinessState::Verifiee);
        assert_eq!(action.manual_verified_at_utc_s, Some(1_700_000_013));
    }

    #[test]
    fn restored_actions_reject_forged_confirmation_unsorted_findings_and_format_chars() {
        let mut forged = action();
        forged.confirmed_by = Some(2);
        assert_eq!(forged.validate(), Err(ActionError::InvalidTransition));

        let mut unsorted = action();
        unsorted.finding_rule_ids = vec![105, 100];
        assert_eq!(unsorted.validate(), Err(ActionError::DuplicateFinding));

        let mut formatted = action();
        formatted.proposal_justification = Some("accepted\u{202E}".into());
        assert_eq!(formatted.validate(), Err(ActionError::InvalidField));

        let mut too_many = action();
        too_many.finding_rule_ids = (1..=27).collect();
        assert_eq!(too_many.validate(), Err(ActionError::MissingFinding));
    }

    #[test]
    fn refusal_and_defer_require_a_justification() {
        let mut action = action();
        assert_eq!(
            action.refuse(1, "   ", 1_700_000_001),
            Err(ActionError::JustificationRequired)
        );
        action
            .refuse(1, "non applicable", 1_700_000_002)
            .expect("refused");
        assert_eq!(action.status, ActionBusinessState::Refusee);

        let mut deferred = self::tests::action();
        deferred
            .defer(1, "campagne ultérieure", 1_700_000_003)
            .expect("deferred");
        assert_eq!(deferred.status, ActionBusinessState::Differee);

        // An approved action cannot be silently flipped to refused/deferred.
        let mut approved = self::tests::action();
        approved.confirm(1, 1_700_000_004).expect("approved");
        assert_eq!(
            approved.refuse(1, "retrait", 1_700_000_005),
            Err(ActionError::InvalidTransition)
        );
    }
}
