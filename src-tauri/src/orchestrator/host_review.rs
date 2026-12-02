//! R4 — per-host module decisions.

use super::*;

impl MissionOrchestrator {
    pub(super) fn review_host_module(
        &mut self,
        slot: u16,
        module: u8,
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if !matches!(self.phase, MissionPhase::Hosts | MissionPhase::Report) {
            return Err(OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE"));
        }
        self.host_sessions
            .mark_module_reviewed(slot, module)
            .map_err(|_| OrchestratorError::Workflow("HOST_MODULE_REVIEW_REFUSED"))?;
        self.notices.push(format!(
            "Module {} du poste #{slot} marqué revu.",
            module + 1
        ));
        Ok(self.projection())
    }

    pub(super) fn record_host_decision(
        &mut self,
        slot: u16,
        rule_id: u16,
        decision: &str,
        justification: Option<&str>,
    ) -> Result<UiProjection, OrchestratorError> {
        let actor_code = self.actor_code()?;
        if !matches!(self.phase, MissionPhase::Hosts | MissionPhase::Report) {
            return Err(OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE"));
        }
        if self.phase == MissionPhase::Report {
            self.ensure_actions_mutable()?;
        }
        if self.actions.len() >= aak_core::MAX_ACTIONS_PER_MISSION {
            return Err(OrchestratorError::Workflow("ACTION_LIMIT_REACHED"));
        }
        let session = self
            .host_sessions
            .session(slot)
            .ok_or(OrchestratorError::Workflow("HOST_UNKNOWN"))?;
        let host_asset = session.asset_id;
        if !self.current_findings().iter().any(|finding| {
            finding.rule_id == rule_id && finding.host_asset_id == Some(host_asset.0)
        }) {
            return Err(OrchestratorError::Workflow("ACTION_FINDING_NOT_FOUND"));
        }
        if self.actions.iter().any(|action| {
            action.host_asset_id == Some(host_asset.0) && action.finding_rule_ids.contains(&rule_id)
        }) {
            return Err(OrchestratorError::Workflow("ACTION_DUPLICATE"));
        }
        let justification = justification
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned);
        let (kind, mode) = match decision {
            "FIX_NOW" => (ActionKind::CorrectionTechnique, ActionExecutionMode::Am),
            "LATER" => (ActionKind::Report, ActionExecutionMode::Am),
            "DO_NOT_FIX" => (ActionKind::AcceptationDeRisque, ActionExecutionMode::Am),
            _ => return Err(OrchestratorError::Workflow("DECISION_INVALID")),
        };
        if matches!(kind, ActionKind::Report | ActionKind::AcceptationDeRisque)
            && justification.is_none()
        {
            return Err(OrchestratorError::Workflow("ACTION_JUSTIFICATION_REQUIRED"));
        }
        let now = self.now_utc()?;
        let next_action_id = self
            .next_action_id
            .checked_add(1)
            .ok_or(OrchestratorError::Workflow("ACTION_ID_EXHAUSTED"))?;
        let mut action = ActionRecord::propose(
            self.next_action_id,
            self.config.audit_id.0,
            vec![rule_id],
            kind,
            mode,
            justification.clone(),
            actor_code,
            now,
        )
        .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        action.host_asset_id = Some(host_asset.0);
        match decision {
            "FIX_NOW" | "DO_NOT_FIX" => action
                .confirm(actor_code, now)
                .map_err(|error| OrchestratorError::Workflow(error.code()))?,
            "LATER" => action
                .defer(
                    actor_code,
                    justification.as_deref().unwrap_or("report"),
                    now,
                )
                .map_err(|error| OrchestratorError::Workflow(error.code()))?,
            _ => {}
        }
        action
            .validate()
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.actions.push(action);
        self.next_action_id = next_action_id;
        self.notices.push(format!(
            "Décision {} enregistrée pour le constat {rule_id}.",
            match decision {
                "FIX_NOW" => "corriger",
                "LATER" => "plus tard",
                _ => "ne pas corriger",
            }
        ));
        Ok(self.projection())
    }
}
