//! Report candidate, action plan, Director validation, and Stage 8 steps.

use super::*;
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

fn keyed_digest(key: &[u8; 32], bytes: &[u8]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(key).expect("fixed HMAC key length");
    mac.update(bytes);
    let result = mac.finalize().into_bytes();
    let mut digest = [0u8; 32];
    digest.copy_from_slice(&result);
    digest
}

fn push_len_prefixed(bytes: &mut Vec<u8>, value: &[u8]) {
    bytes.extend_from_slice(&u32::try_from(value.len()).unwrap_or(u32::MAX).to_le_bytes());
    bytes.extend_from_slice(value);
}

fn push_opt_fixed<const N: usize>(bytes: &mut Vec<u8>, value: Option<[u8; N]>) {
    match value {
        Some(value) => {
            bytes.push(1);
            bytes.extend_from_slice(&value);
        }
        None => bytes.push(0),
    }
}

fn push_opt_text(bytes: &mut Vec<u8>, value: Option<&str>) {
    match value {
        Some(value) => {
            bytes.push(1);
            push_len_prefixed(bytes, value.as_bytes());
        }
        None => bytes.push(0),
    }
}

fn hash_identity(key: &[u8; 32], order: &crate::order::OrderState) -> [u8; 32] {
    let mut bytes = Zeroizing::new(Vec::with_capacity(512));
    bytes.extend_from_slice(b"AAK-IDENTITY-V1");
    match order.recap.as_ref() {
        Some(recap) => {
            bytes.push(1);
            push_len_prefixed(&mut bytes, recap.order_id.as_bytes());
            push_len_prefixed(&mut bytes, recap.company.as_bytes());
            push_len_prefixed(&mut bytes, recap.director.as_bytes());
            push_len_prefixed(&mut bytes, recap.contract_reference.as_bytes());
            bytes.extend_from_slice(&(recap.documents as u64).to_le_bytes());
            push_len_prefixed(&mut bytes, recap.product.as_bytes());
            bytes.extend_from_slice(&recap.license_days.to_le_bytes());
        }
        None => bytes.push(0),
    }
    keyed_digest(key, &bytes)
}

fn hash_parc(key: &[u8; 32], parc: &aak_core::Parc) -> [u8; 32] {
    let mut bytes = Zeroizing::new(Vec::with_capacity(512));
    bytes.extend_from_slice(b"AAK-PARC-V1");
    bytes.extend_from_slice(
        &u32::try_from(parc.rooms().len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for room in parc.rooms() {
        bytes.extend_from_slice(&room.id.to_le_bytes());
        bytes.extend_from_slice(&room.order.to_le_bytes());
        push_len_prefixed(&mut bytes, room.name.as_bytes());
    }
    bytes.extend_from_slice(
        &u32::try_from(parc.devices().len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for device in parc.devices() {
        bytes.extend_from_slice(&device.id.to_le_bytes());
        bytes.extend_from_slice(&device.room_id.to_le_bytes());
        push_len_prefixed(&mut bytes, device.label.as_bytes());
        push_opt_fixed(&mut bytes, device.asset_id.map(|asset| asset.0));
        push_opt_fixed(&mut bytes, device.ipv4);
        push_opt_fixed(&mut bytes, device.mac);
        push_opt_text(&mut bytes, device.serial.as_deref());
        bytes.push(device.source as u8);
        bytes.push(device.state as u8);
        match device.observed_at_utc_s {
            Some(value) => {
                bytes.push(1);
                bytes.extend_from_slice(&value.to_le_bytes());
            }
            None => bytes.push(0),
        }
        push_opt_text(&mut bytes, device.exclusion_reason.as_deref());
    }
    keyed_digest(key, &bytes)
}

fn hash_host_names(key: &[u8; 32], registry: &aak_core::HostSessionRegistry) -> [u8; 32] {
    let mut bytes = Zeroizing::new(Vec::with_capacity(512));
    bytes.extend_from_slice(b"AAK-HOSTNAMES-V1");
    bytes.extend_from_slice(
        &u32::try_from(registry.sessions().len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for session in registry.sessions() {
        bytes.extend_from_slice(&session.slot.to_le_bytes());
        bytes.extend_from_slice(&session.asset_id.0);
        push_len_prefixed(&mut bytes, session.display_name.as_bytes());
        push_len_prefixed(&mut bytes, session.hostname.as_bytes());
        push_len_prefixed(&mut bytes, session.hardware_id.as_bytes());
        bytes.push(u8::from(session.identity_verified));
    }
    keyed_digest(key, &bytes)
}

fn hash_ec(key: &[u8; 32], outcomes: &[EcOutcome]) -> [u8; 32] {
    let mut bytes = Zeroizing::new(Vec::with_capacity(512));
    bytes.extend_from_slice(b"AAK-EC-V1");
    bytes.extend_from_slice(
        &u32::try_from(outcomes.len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for outcome in outcomes {
        bytes.push(outcome.remediation as u8);
        bytes.push(outcome.status as u8);
        bytes.push(u8::from(outcome.verified));
        bytes.push(u8::from(outcome.rolled_back));
        bytes.extend_from_slice(&outcome.evidence_sha);
    }
    keyed_digest(key, &bytes)
}

impl MissionOrchestrator {
    pub(super) fn build_report_candidate(&self) -> Result<ReportCandidate, OrchestratorError> {
        if self.config.environment == EnvironmentMode::Production && self.order.recap.is_none() {
            return Err(OrchestratorError::Workflow("REPORT_ORDER_UNLOCK_REQUIRED"));
        }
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
            aak_core::ReportBindings {
                identity_digest: hash_identity(self.report_key(), &self.order),
                parc_digest: hash_parc(self.report_key(), &self.parc),
                host_names_digest: hash_host_names(self.report_key(), &self.host_sessions),
                ec_digest: hash_ec(self.report_key(), &self.ec_outcomes),
            },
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
        self.actor
            .and_then(AuthorityContext::role_code)
            .ok_or(OrchestratorError::Unauthorized)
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
    pub(super) fn declare_manual_action(
        &mut self,
        action_id: u32,
    ) -> Result<UiProjection, OrchestratorError> {
        let actor_code = self.actor_code()?;
        if !matches!(self.phase, MissionPhase::Hosts | MissionPhase::Report) {
            return Err(OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE"));
        }
        if self.phase == MissionPhase::Report {
            self.ensure_actions_mutable()?;
        }
        let now = self.now_utc()?;
        let index = self.action_index(action_id)?;
        self.actions[index]
            .declare_manual_done(actor_code, now)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices
            .push("Action manuelle déclarée faite ; recontrôle indépendant requis.".into());
        Ok(self.projection())
    }

    pub(super) fn recontrol_manual_action(
        &mut self,
        action_id: u32,
    ) -> Result<UiProjection, OrchestratorError> {
        let actor_code = self.actor_code()?;
        if !matches!(self.phase, MissionPhase::Hosts | MissionPhase::Report) {
            return Err(OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE"));
        }
        if self.phase == MissionPhase::Report {
            self.ensure_actions_mutable()?;
        }
        let now = self.now_utc()?;
        let index = self.action_index(action_id)?;
        let action = &self.actions[index];
        if action.mode != aak_core::ActionExecutionMode::Am
            || action.manual_declared_at_utc_s.is_none()
        {
            return Err(OrchestratorError::Workflow("ACTION_INVALID_TRANSITION"));
        }
        let rules = action.finding_rule_ids.clone();
        let findings = self.current_findings();
        let verified = !rules.is_empty()
            && rules.iter().all(|rule_id| {
                findings.iter().any(|finding| {
                    finding.rule_id == *rule_id && finding.covered && !finding.unfavorable
                })
            });
        self.actions[index]
            .recontrol_manual(actor_code, verified, now)
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.notices.push(if verified {
            "Recontrôle indépendant confirmé : action manuelle vérifiée distinctement.".into()
        } else {
            "Recontrôle non concluant : l'action manuelle reste déclarée non vérifiée.".into()
        });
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
