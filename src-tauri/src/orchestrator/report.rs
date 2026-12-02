//! Report candidate, action plan, Director validation, and Stage 8 steps.

use super::*;

impl MissionOrchestrator {
    pub(super) fn build_report_candidate(&self) -> Result<ReportCandidate, OrchestratorError> {
        let coverage = compute_global_host_coverage(&self.host_soa);
        let findings = self.current_findings();
        let mut reserves = vec![ReportReserve {
            code: 20,
            reason: 1,
        }];
        for record in &self.records {
            if matches!(record.control, HostControlId::H02 | HostControlId::H23) {
                reserves.push(ReportReserve {
                    code: if record.control == HostControlId::H02 {
                        102
                    } else {
                        123
                    },
                    reason: 1,
                });
            }
        }
        for action in &self.actions {
            let action_id = u16::try_from(action.action_id).unwrap_or(u16::MAX);
            let code = match (action.kind, action.status) {
                (ActionKind::AcceptationDeRisque, ActionBusinessState::Approuvee) => {
                    1000u16.saturating_add(action_id)
                }
                (ActionKind::Report, ActionBusinessState::Differee) => {
                    2000u16.saturating_add(action_id)
                }
                _ => continue,
            };
            reserves.push(ReportReserve { code, reason: 1 });
        }
        let mut r19 = aak_core::R19Summary {
            cache_partial: !self.targets.is_empty() && self.observed_peers.is_empty(),
            ..aak_core::R19Summary::default()
        };
        for row in aak_core::classify_targets(
            &self.targets,
            &self.observed_peers,
            &self.excluded_addresses,
        ) {
            match row.status {
                aak_core::TargetObservationStatus::Confirmed => r19.confirmed += 1,
                aak_core::TargetObservationStatus::Conflict => r19.conflict += 1,
                aak_core::TargetObservationStatus::ToQualify => r19.to_qualify += 1,
                aak_core::TargetObservationStatus::ObservedConfirmed => {
                    r19.observed_confirmed += 1;
                }
                aak_core::TargetObservationStatus::ToIdentify => r19.to_identify += 1,
                aak_core::TargetObservationStatus::Excluded => r19.excluded += 1,
            }
        }
        Ok(ReportCandidate::new(
            self.config.audit_id,
            self.rules.rules_catalog_version(),
            self.rules.ruleset_digest(),
            coverage,
            self.host_soa.included_count,
            self.network_soa.count,
            23,
            true,
            r19,
            findings,
            reserves,
            Vec::new(),
            self.actions.iter().map(ReportAction::from).collect(),
        ))
    }
    pub(super) fn actor_code(&self) -> Result<u8, OrchestratorError> {
        match self.actor {
            Some(AuthorityContext::Auditor { .. }) => Ok(1),
            Some(AuthorityContext::Director { .. }) => Ok(2),
            _ => Err(OrchestratorError::Unauthorized),
        }
    }
    pub(super) fn ensure_actions_mutable(&self) -> Result<(), OrchestratorError> {
        if self.phase != MissionPhase::Report {
            return Err(OrchestratorError::Workflow("STAGE8_NOT_CURRENT_PHASE"));
        }
        if matches!(
            self.stage8.view().report_state,
            ReportState::AwaitingDirectorValidation | ReportState::Validated
        ) {
            return Err(OrchestratorError::Workflow("ACTIONS_FROZEN"));
        }
        Ok(())
    }
    pub(super) fn record_action(
        &mut self,
        finding_rule_ids: Vec<u16>,
        kind: ActionKind,
        mode: ActionExecutionMode,
        justification: Option<String>,
    ) -> Result<UiProjection, OrchestratorError> {
        let actor_code = self.actor_code()?;
        if self.phase != MissionPhase::Report {
            return Err(OrchestratorError::Workflow("STAGE8_NOT_CURRENT_PHASE"));
        }
        self.ensure_actions_mutable()?;
        if self.actions.len() >= aak_core::MAX_ACTIONS_PER_MISSION {
            return Err(OrchestratorError::Workflow("ACTION_LIMIT_REACHED"));
        }
        if finding_rule_ids.is_empty() || finding_rule_ids.len() > aak_core::MAX_ACTION_FINDINGS {
            return Err(OrchestratorError::Workflow("ACTION_FINDING_LIMIT"));
        }
        let findings = self.current_findings();
        for rule_id in &finding_rule_ids {
            if !findings.iter().any(|finding| finding.rule_id == *rule_id) {
                return Err(OrchestratorError::Workflow("ACTION_FINDING_NOT_FOUND"));
            }
        }
        let now = self.now_utc()?;
        let next_action_id = self
            .next_action_id
            .checked_add(1)
            .ok_or(OrchestratorError::Workflow("ACTION_ID_EXHAUSTED"))?;
        let hosts: std::collections::BTreeSet<[u8; 16]> = findings
            .iter()
            .filter(|finding| finding_rule_ids.contains(&finding.rule_id))
            .filter_map(|finding| finding.host_asset_id)
            .collect();
        if hosts.len() > 1 {
            return Err(OrchestratorError::Workflow("ACTION_HOST_REQUIRED"));
        }
        let host_asset_id = hosts.into_iter().next();
        let mut action = ActionRecord::propose(
            self.next_action_id,
            self.config.audit_id.0,
            finding_rule_ids,
            kind,
            mode,
            justification,
            actor_code,
            now,
        )
        .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        action.host_asset_id = host_asset_id;
        self.actions.push(action);
        self.next_action_id = next_action_id;
        self.notices
            .push("Action proposée ; confirmation explicite requise.".into());
        Ok(self.projection())
    }
    fn action_index(&self, action_id: u32) -> Result<usize, OrchestratorError> {
        self.actions
            .iter()
            .position(|action| action.action_id == action_id)
            .ok_or(OrchestratorError::Workflow("ACTION_UNKNOWN"))
    }
    pub(super) fn confirm_action(
        &mut self,
        action_id: u32,
    ) -> Result<UiProjection, OrchestratorError> {
        self.ensure_actions_mutable()?;
        let actor_code = self.actor_code()?;
        let now = self.now_utc()?;
        let index = self.action_index(action_id)?;
        self.actions[index]
            .confirm(actor_code, now)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices.push("Action confirmée.".into());
        Ok(self.projection())
    }
    pub(super) fn director_confirm_action(
        &mut self,
        action_id: u32,
        director_secret: SecretHandle,
    ) -> Result<UiProjection, OrchestratorError> {
        self.ensure_actions_mutable()?;
        let now = self.now_utc()?;
        let index = self.action_index(action_id)?;
        // Validate the transition before consuming the one-shot Director code.
        self.actions[index]
            .clone()
            .confirm(2, now)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.verify_director_secret_once(director_secret)?;
        self.actions[index]
            .confirm(2, now)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices
            .push("Action confirmée par le dirigeant.".into());
        Ok(self.projection())
    }
    pub(super) fn refuse_action(
        &mut self,
        action_id: u32,
        justification: String,
    ) -> Result<UiProjection, OrchestratorError> {
        self.ensure_actions_mutable()?;
        let actor_code = self.actor_code()?;
        let now = self.now_utc()?;
        let index = self.action_index(action_id)?;
        self.actions[index]
            .refuse(actor_code, &justification, now)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices
            .push("Action refusée avec justification.".into());
        Ok(self.projection())
    }
    pub(super) fn defer_action(
        &mut self,
        action_id: u32,
        justification: String,
    ) -> Result<UiProjection, OrchestratorError> {
        self.ensure_actions_mutable()?;
        let actor_code = self.actor_code()?;
        let now = self.now_utc()?;
        let index = self.action_index(action_id)?;
        self.actions[index]
            .defer(actor_code, &justification, now)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices
            .push("Action différée avec justification.".into());
        Ok(self.projection())
    }
    pub(super) fn stage8_prepare(&mut self) -> Result<UiProjection, OrchestratorError> {
        let actor = self.auditor()?;
        if self.phase != MissionPhase::Report {
            return Err(OrchestratorError::Workflow("STAGE8_NOT_CURRENT_PHASE"));
        }
        self.stage8.ensure_ready()?;
        if matches!(
            self.stage8.view().report_state,
            ReportState::Validated | ReportState::AwaitingDirectorValidation
        ) {
            return Err(OrchestratorError::Workflow("REPORT_STATE_NOT_PREPARABLE"));
        }
        let host_status_ok = self.host_soa.included_count > 0
            && (0..self.host_soa.included_count as usize).all(|index| {
                self.host_soa.baseline_state[index] == aak_core::BaselineStatus::ClosedVerified
                    && self.host_soa.modules_disposition_mask[index] == 0xFF
            });
        let org_and_scope_validated = self.stage5.company_version > 0
            && self.stage5.scope_version.0 > 0
            && self.stage5.director_credential == CredentialPresence::PresentVerified;
        let declarations_closed = self.stage5.declarations_completed;
        let reservations_written = self.write_reservations()?;
        let report = self.build_report_candidate()?;
        let digest = report.digest();
        match self.stage8.prepare_report(
            actor,
            &self.host_soa,
            org_and_scope_validated,
            declarations_closed,
            host_status_ok,
            reservations_written,
            digest,
        )? {
            PrepareReportOutcome::DraftReady(_) => {
                self.notices.push("Brouillon de rapport prêt.".into());
                Ok(self.projection())
            }
            PrepareReportOutcome::ProgressOnlyView(_) => {
                self.notices
                    .push("Couverture < 70 % : vue de progression interne uniquement.".into());
                Ok(self.projection())
            }
        }
    }
    pub(super) fn stage8_submit(&mut self) -> Result<UiProjection, OrchestratorError> {
        let actor = self.auditor()?;
        if self.stage8.view().report_state != ReportState::DraftReady {
            return Err(OrchestratorError::Workflow("REPORT_CANDIDATE_NOT_READY"));
        }
        let report = self.build_report_candidate()?;
        if report.digest() != self.stage8.view().candidate_digest {
            return Err(OrchestratorError::Workflow("REPORT_CANDIDATE_CHANGED"));
        }
        self.stage8
            .submit_candidate_to_director(actor, &self.host_soa)?;
        self.notices
            .push("Candidat gelé et soumis à la validation du dirigeant.".into());
        Ok(self.projection())
    }
    pub(super) fn stage8_validate(
        &mut self,
        presented_candidate_digest: [u8; 32],
        director_secret: SecretHandle,
    ) -> Result<UiProjection, OrchestratorError> {
        if self.stage8.view().report_state != ReportState::AwaitingDirectorValidation {
            return Err(OrchestratorError::Workflow(
                "REPORT_NOT_AWAITING_DIRECTOR_VALIDATION",
            ));
        }
        let report = self.build_report_candidate()?;
        if report.digest() != self.stage8.view().candidate_digest {
            return Err(OrchestratorError::Workflow("REPORT_CANDIDATE_CHANGED"));
        }
        // Consume the one-shot Director code only after the workflow and candidate checks.
        self.verify_director_secret_once(director_secret)?;
        let director = self.director_actor.ok_or(OrchestratorError::Unauthorized)?;
        let retention_months = self.policy_u64(PolicyParamId::OpenRetention12MonthsCalendar)?;
        let now = self.now_utc()?;
        let retention_months = u32::try_from(retention_months)
            .map_err(|_| OrchestratorError::Workflow("RETENTION_MONTHS_INVALID"))?;
        let retention_expires = aak_core::add_calendar_months_utc(now, retention_months);
        let retention_window_s = retention_expires.saturating_sub(now);
        self.stage8.decide_final_report_validation(
            director,
            &self.host_soa,
            DirectorValidationDecision::Validate {
                presented_candidate_digest,
                validated_at_utc_s: now,
                retention_window_s,
            },
        )?;
        self.notices
            .push("Rapport validé par le dirigeant ; rétention POLICY démarrée.".into());
        Ok(self.projection())
    }
}
