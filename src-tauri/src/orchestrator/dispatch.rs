//! Typed UI event router, durable intent, reconciliation, and commit gate.

use super::*;

impl MissionOrchestrator {
    /// Dispatches a typed UI event with mandatory provenance.
    ///
    /// # Errors
    /// Returns [`OrchestratorError`] if provenance is refused or a guard rejects the transition.
    pub fn dispatch_tagged(
        &mut self,
        tagged: aak_ports::OriginTaggedEvent<UiEvent>,
    ) -> Result<UiProjection, OrchestratorError> {
        let event = tagged
            .into_event(self.config.environment)
            .map_err(|_| OrchestratorError::Workflow("SIMULATED_EVENT_IN_PRODUCTION"))?;
        self.dispatch(event)
    }
    /// Dispatches a typed UI event. Callers outside this crate must use [`Self::dispatch_tagged`].
    ///
    /// # Errors
    /// Returns [`OrchestratorError`] if a guard rejects the transition.
    pub(crate) fn dispatch(&mut self, event: UiEvent) -> Result<UiProjection, OrchestratorError> {
        if matches!(event, UiEvent::ReconcileDispatch) {
            return self.reconcile_dispatch();
        }
        if self.safe_paused && !matches!(event, UiEvent::ResumeSafe) {
            return Err(OrchestratorError::Workflow("MISSION_SAFE_PAUSED"));
        }
        if self.snapshot_pending_unknown {
            return Err(OrchestratorError::ReconciliationRequired);
        }
        self.ensure_commit_gate()?;
        let intent_id = if dispatch_requires_intent(&event) {
            Some(self.persist_dispatch_intent()?)
        } else {
            None
        };
        let result = self.dispatch_inner(event);
        match result {
            Ok(_) => {
                if intent_id.is_some() {
                    self.header.set_commit_gate(CommitGateState::Ready);
                }
                if let Err(error) = self.persist_snapshot() {
                    self.snapshot_pending_unknown = true;
                    if intent_id.is_some() {
                        // Capture the post-event state in a blocked snapshot. Its own revision is
                        // the recovery intent, so a restart can clear the gate without replay.
                        let blocked_id = self.store.current_revision().0.saturating_add(1);
                        self.header
                            .set_commit_gate(CommitGateState::BlockedUnknown {
                                intent_id: blocked_id,
                            });
                        let _ = self.persist_snapshot();
                    }
                    return Err(error);
                }
                Ok(self.projection())
            }
            Err(error) => {
                if intent_id.is_some() {
                    if matches!(error, OrchestratorError::ReconciliationRequired) {
                        self.snapshot_pending_unknown = true;
                        // The durable intent snapshot remains the latest confirmed state.
                    } else {
                        self.header.set_commit_gate(CommitGateState::Ready);
                        if let Err(persist_error) = self.persist_snapshot() {
                            self.snapshot_pending_unknown = true;
                            return Err(persist_error);
                        }
                    }
                }
                Err(error)
            }
        }
    }
    /// Writes a durable intent snapshot before a side-effecting event.
    ///
    /// The intent id is the revision of the intent snapshot itself. If the process crashes before
    /// the final snapshot, `open_existing` reopens with `BlockedUnknown` and no event is replayed.
    pub(super) fn persist_dispatch_intent(&mut self) -> Result<u64, OrchestratorError> {
        let intent_id = self.store.current_revision().0.saturating_add(1);
        self.header
            .set_commit_gate(CommitGateState::BlockedUnknown { intent_id });
        if let Err(error) = self.persist_snapshot() {
            if matches!(error, OrchestratorError::Workflow("SNAPSHOT_NOT_RECORDED")) {
                // Proven `NoEffect`: no intent reached `Clé A`, so no side effect may run and the
                // operator can retry after freeing space.
                self.header.set_commit_gate(CommitGateState::Ready);
            } else {
                self.snapshot_pending_unknown = true;
            }
            return Err(error);
        }
        Ok(intent_id)
    }
    /// Reconciles a durable dispatch intent without replaying the interrupted event.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::ReconciliationRequired`] if a store intent is inconsistent, or
    /// [`OrchestratorError::Workflow`] if side-effect commits occurred after the intent and a
    /// manual review is required.
    fn reconcile_dispatch(&mut self) -> Result<UiProjection, OrchestratorError> {
        let gate = self.header.commit_gate();
        let gate_intent = match gate {
            CommitGateState::BlockedUnknown { intent_id } => Some(intent_id),
            CommitGateState::HaltedKeyRemoved | CommitGateState::Ready => None,
        };
        if let Err(block) = require_ready(gate) {
            if gate_intent.is_none() {
                return Err(map_commit_block(block));
            }
        }
        let store_intent = self.store.pending_unknown_intent();
        let mut store_resolved_no_effect = false;
        if let Some(intent_id) = store_intent {
            let report = self
                .store
                .reconcile_unknown_intent(self.config.audit_id, intent_id)?;
            match report {
                ReconciliationReport::ResolvedCommitted { .. } => {
                    if gate_intent.is_none() {
                        return Err(OrchestratorError::Workflow(
                            "RECOVERY_REQUIRES_MANUAL_REVIEW",
                        ));
                    }
                }
                ReconciliationReport::ResolvedNoEffect { .. } => {
                    store_resolved_no_effect = true;
                }
                ReconciliationReport::InconsistentBlocked => {
                    return Err(OrchestratorError::ReconciliationRequired);
                }
            }
        }
        if let Some(intent_id) = gate_intent {
            let current = self.store.current_revision().0;
            if current > intent_id {
                return Err(OrchestratorError::Workflow(
                    "RECOVERY_REQUIRES_MANUAL_REVIEW",
                ));
            }
            if current < intent_id && !store_resolved_no_effect {
                return Err(OrchestratorError::Workflow("RECOVERY_STATE_INCONSISTENT"));
            }
        }
        self.header.set_commit_gate(CommitGateState::Ready);
        self.snapshot_pending_unknown = false;
        if matches!(
            self.stage8_view()
                .pending_uncertainty
                .map(|pending| pending.kind),
            Some(aak_ports::UncertainOperationKind::BackupCommit)
        ) {
            return self.reconcile_backup_b();
        }
        if matches!(
            self.stage8_view()
                .pending_uncertainty
                .map(|pending| pending.kind),
            Some(aak_ports::UncertainOperationKind::ExportPublication)
        ) {
            return self.reconcile_publication();
        }
        if let Err(error) = self.persist_snapshot() {
            self.snapshot_pending_unknown = true;
            return Err(error);
        }
        self.notices
            .push("Interruption réconciliée ; l'événement interrompu n'a pas été rejoué.".into());
        Ok(self.projection())
    }
    pub(super) fn dispatch_inner(
        &mut self,
        event: UiEvent,
    ) -> Result<UiProjection, OrchestratorError> {
        if self.phase == MissionPhase::Closed {
            return Err(OrchestratorError::Stage8(
                Stage8Error::MissionAlreadyClosedReadOnly,
            ));
        }
        use aak_ports::TimePort;
        self.last_activity_mono_ms = self.time.monotonic_ms();
        if self.header.inactivity_locked != 0 && !matches!(&event, UiEvent::UnlockSession { .. }) {
            return Err(OrchestratorError::Workflow("SESSION_LOCKED_INACTIVITY"));
        }
        self.notices.clear();
        match event {
            UiEvent::PauseSafe => self.pause_safe(),
            UiEvent::ResumeSafe => self.resume_safe(),
            UiEvent::Activate { envelope_id } => self.activate(&envelope_id),
            UiEvent::Stage3UnlockOrder { order_passphrase } => self.unlock_order(order_passphrase),
            UiEvent::Stage4(event) => self.stage4_event(event),
            UiEvent::Stage5D01 { risk } => {
                let actor = self.actor()?;
                self.stage5.record_d01_company(actor, risk)?;
                self.notices
                    .push("D01 enregistré avant toute restitution technique.".into());
                Ok(self.projection())
            }
            UiEvent::Stage5D02 { kind } => {
                let actor = self.actor()?;
                self.stage5.record_d02_designation(actor, kind)?;
                Ok(self.projection())
            }
            UiEvent::Stage5D03 {
                has_contradiction,
                include_byod,
                authorized_cidrs,
            } => {
                let actor = self.actor()?;
                let byod_policy = self.config.environment == EnvironmentMode::Test;
                self.stage5.record_d03_scope_with_cidrs(
                    actor,
                    has_contradiction,
                    include_byod,
                    byod_policy,
                    &authorized_cidrs,
                )?;
                Ok(self.projection())
            }
            UiEvent::Stage5D04 { director_secret } => self.stage5_d04(director_secret),
            UiEvent::Stage5D05 { confirmed } => {
                let actor = self.actor()?;
                self.stage5
                    .record_d05_confirm_information(actor, confirmed)?;
                Ok(self.projection())
            }
            UiEvent::Stage5D06IssueAuditor => self.stage5_d06_issue(),
            UiEvent::Stage5D06Handover { handover } => {
                if !matches!(
                    self.phase,
                    MissionPhase::Declarations
                        | MissionPhase::Network
                        | MissionPhase::Hosts
                        | MissionPhase::Report
                ) {
                    return Err(OrchestratorError::Workflow("STAGE5_NOT_CURRENT_PHASE"));
                }
                let director = self.director_actor.ok_or(OrchestratorError::Unauthorized)?;
                self.stage5.record_d06_handover(director, handover)?;
                Ok(self.projection())
            }
            UiEvent::Stage5D07AuditorEntry { auditor_secret } => self.stage5_d07(auditor_secret),
            UiEvent::Stage6ReviewExclusion { device_id, review } => {
                self.actor()?;
                if !matches!(
                    self.phase,
                    MissionPhase::Network | MissionPhase::Hosts | MissionPhase::Report
                ) {
                    return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
                }
                if self.exclusion_reviews.len() >= 256
                    && !self.exclusion_reviews.contains_key(&device_id)
                {
                    return Err(OrchestratorError::Workflow("EXCLUSION_REVIEW_CAPACITY"));
                }
                self.exclusion_reviews.insert(device_id, review);
                Ok(self.projection())
            }
            UiEvent::ResumeDirector { director_secret } => self.resume_director(director_secret),
            UiEvent::ResumeAuditor { auditor_secret } => self.resume_auditor(auditor_secret),
            UiEvent::UnlockSession { director_secret } => {
                if !Self::is_director_handle(director_secret) {
                    return Err(OrchestratorError::Unauthorized);
                }
                match self.auth.verify_director_code(
                    self.config.audit_id,
                    self.auth_revision,
                    director_secret,
                ) {
                    CommitOutcome::Confirmed {
                        new_revision,
                        value: aak_ports::AuthVerification::Authenticated { authority },
                    } => {
                        self.auth_revision = new_revision;
                        self.stage5.unlock_inactivity(authority)?;
                        self.header.inactivity_locked = 0;
                        if super::session_lock::clear(&self.config.key_a_dir).is_err() {
                            self.notices.push(
                                "SESSION_LOCK_CLEAR_FAILED : le verrou persistant n'a pas pu être supprimé."
                                    .into(),
                            );
                        }
                        self.director_handle = Some(director_secret);
                        self.director_actor = Some(authority);
                        let now = self.now_utc()?;
                        let restored =
                            self.interrupted_actor
                                .take()
                                .filter(|context| match context {
                                    AuthorityContext::Auditor { epoch, .. } => {
                                        *epoch == self.stage5.credential_epoch
                                            && self
                                                .auditor_expires_utc_s
                                                .is_some_and(|expires| now < expires)
                                    }
                                    AuthorityContext::Director { .. } => true,
                                    _ => false,
                                });
                        self.actor = restored.or(Some(authority));
                        self.cancel.reset();
                        self.notices
                            .push("Session déverrouillée par le code dirigeant.".into());
                        Ok(self.projection())
                    }
                    CommitOutcome::Unknown { .. }
                    | CommitOutcome::Conflict { .. }
                    | CommitOutcome::AlreadyConfirmed { .. } => {
                        Err(OrchestratorError::ReconciliationRequired)
                    }
                    CommitOutcome::NoEffect { .. }
                    | CommitOutcome::Confirmed {
                        value:
                            aak_ports::AuthVerification::Rejected { .. }
                            | aak_ports::AuthVerification::LockedThreeStrikes
                            | aak_ports::AuthVerification::ExpiredOrRevoked,
                        ..
                    } => Err(OrchestratorError::Unauthorized),
                }
            }
            UiEvent::Stage5RequestNetworkPreparation => {
                if self.phase != MissionPhase::Declarations {
                    return Err(OrchestratorError::Workflow("STAGE5_NOT_CURRENT_PHASE"));
                }
                let actor = self.actor()?;
                self.stage5.request_network_preparation(actor)?;
                self.advance_phase(MissionTransitionEvent::DeclarationsCompleted)?;
                Ok(self.projection())
            }
            UiEvent::Stage6ApproveNetworkPlan => {
                if self.phase != MissionPhase::Network {
                    return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
                }
                self.auditor()?;
                self.network_plan_approved = true;
                self.network_plan_digest = Some(self.targets.digest());
                self.notices
                    .push("Plan réseau approuvé par l'auditeur pour cette exécution.".into());
                Ok(self.projection())
            }
            UiEvent::Stage6ImportTargets { content } => self.import_targets(&content),
            UiEvent::Stage6ObserveTargets => self.observe_targets(),
            UiEvent::Stage6ConfirmTargets { addresses } => self.confirm_targets(&addresses),
            UiEvent::Stage6RunNetwork => {
                if self.config.network_mode == NetworkMode::Real {
                    self.run_network_real()
                } else {
                    #[cfg(feature = "test-harness")]
                    {
                        self.run_network()
                    }
                    #[cfg(not(feature = "test-harness"))]
                    {
                        Err(OrchestratorError::Workflow(
                            "NETWORK_SIMULATED_FEATURE_REQUIRED",
                        ))
                    }
                }
            }
            UiEvent::Stage6ApproveR20Probe { address } => self.approve_r20_probe(&address),
            UiEvent::Stage6ExecuteR20Probe { approval_id } => self.execute_r20_probe(approval_id),
            UiEvent::Stage6ExcludeTargets { addresses } => self.exclude_targets(&addresses),
            UiEvent::Stage6ResolveMacConflict {
                address,
                adopt_observed,
            } => self.resolve_mac_conflict(&address, adopt_observed),
            UiEvent::Stage6CloseNetworkPartial => self.close_network_partial(),
            UiEvent::Stage6DeclareHostOnly { reason_code } => self.declare_host_only(reason_code),
            UiEvent::Stage7SubmitH26Declaration { declaration } => {
                self.submit_h26_declaration(declaration)
            }
            UiEvent::Stage6AddRoom { name } => self.stage6_add_room(&name),
            UiEvent::Stage6SetRoomLayout {
                room_id,
                x,
                y,
                floor,
                tone,
                alert_count,
            } => self.stage6_set_room_layout(room_id, x, y, floor, tone, alert_count),
            UiEvent::Stage6AddDeclaredDevice {
                room_id,
                label,
                ipv4,
                mac,
                serial,
                device_type,
            } => {
                let device_type = aak_core::ParcDeviceType::parse(&device_type)
                    .ok_or(OrchestratorError::Workflow("PARC_DEVICE_TYPE_INVALID"))?;
                self.stage6_add_declared_device(
                    room_id,
                    &label,
                    ipv4.as_deref(),
                    mac.as_deref(),
                    serial.as_deref(),
                    device_type,
                )
            }
            UiEvent::Stage6ConfirmParcDevice {
                device_id,
                asset_id,
            } => self.stage6_confirm_parc_device(device_id, asset_id.as_deref()),
            UiEvent::Stage6MoveParcDevice { device_id, room_id } => {
                self.stage6_move_parc_device(device_id, room_id)
            }
            UiEvent::Stage6RenameParcDevice { device_id, label } => {
                self.stage6_rename_parc_device(device_id, &label)
            }
            UiEvent::Stage6ExcludeParcDevice { device_id, reason } => {
                self.stage6_exclude_parc_device(device_id, &reason)
            }
            UiEvent::Stage6SyncParc => self.stage6_sync_parc(),
            UiEvent::Stage7IncludeHost {
                asset_id,
                display_name,
                hostname,
                hardware_id,
            } => self.stage7_include_host(asset_id, &display_name, &hostname, &hardware_id),
            UiEvent::Stage7CheckUpdates => self.stage7_check_updates(),
            UiEvent::Stage7RunBaseline => self.run_host_baseline(),
            UiEvent::Stage7ReviewModule { slot, module } => self.review_host_module(slot, module),
            UiEvent::Stage7RecordDecision {
                slot,
                rule_id,
                decision,
                justification,
            } => self.record_host_decision(slot, rule_id, &decision, justification.as_deref()),
            UiEvent::Stage7ProposeEc {
                remediation,
                profile,
                sid,
                rule_name,
            } => self.propose_ec(
                remediation,
                profile.as_deref(),
                sid.as_deref(),
                rule_name.as_deref(),
                None,
            ),
            UiEvent::Stage7ProposeEcTarget {
                remediation,
                target,
            } => self.propose_ec(remediation, None, None, None, Some(target.as_ref())),
            UiEvent::Stage7ApproveEc => self.approve_ec(),
            UiEvent::Stage7AttestNoPolicyConflict { source_ref } => {
                self.attest_no_policy_conflict(&source_ref)
            }
            UiEvent::Stage7ExecuteEc => self.execute_ec(),
            UiEvent::Stage7RollbackEc => self.rollback_ec(),
            UiEvent::Stage7DeclareManualAction { action_id } => {
                self.declare_manual_action(action_id)
            }
            UiEvent::Stage7RecontrolManualAction { action_id } => {
                self.recontrol_manual_action(action_id)
            }
            UiEvent::Stage8PrepareReport => self.stage8_prepare(),
            UiEvent::Stage8RecordAction {
                finding_rule_ids,
                kind,
                mode,
                justification,
            } => self.record_action(finding_rule_ids, kind, mode, justification),
            UiEvent::Stage8ConfirmAction { action_id } => self.confirm_action(action_id),
            UiEvent::Stage8DirectorConfirmAction {
                action_id,
                director_secret,
            } => self.director_confirm_action(action_id, director_secret),
            UiEvent::Stage8RefuseAction {
                action_id,
                justification,
            } => self.refuse_action(action_id, justification),
            UiEvent::Stage8DeferAction {
                action_id,
                justification,
            } => self.defer_action(action_id, justification),
            UiEvent::Stage8SubmitCandidate => self.stage8_submit(),
            UiEvent::Stage8ValidateDirector {
                presented_candidate_digest,
                director_secret,
            } => self.stage8_validate(presented_candidate_digest, director_secret),
            UiEvent::Stage8PrepareDeliverables => self.stage8_prepare_plan(),
            UiEvent::Stage8PublishDeliverables => self.stage8_publish(),
            UiEvent::Stage8RevealExportSecret => self.stage8_reveal_secret(),
            UiEvent::Stage8CloseExportSecret => self.stage8_close_secret(),
            UiEvent::Stage8BackupAndClose => self.stage8_backup_and_close(None),
            UiEvent::Stage8BackupAndCloseWithPassphrase { backup_passphrase } => {
                self.stage8_backup_and_close(Some(backup_passphrase))
            }
            UiEvent::Stage8Finalize => self.stage8_finalize(),
            UiEvent::ReconcileDispatch => {
                Err(OrchestratorError::Workflow("RECOVERY_HANDLED_BY_DISPATCH"))
            }
        }
    }
}

fn dispatch_requires_intent(event: &UiEvent) -> bool {
    matches!(
        event,
        UiEvent::Activate { .. }
            | UiEvent::Stage5D04 { .. }
            | UiEvent::Stage5D06IssueAuditor
            | UiEvent::Stage5D07AuditorEntry { .. }
            | UiEvent::ResumeDirector { .. }
            | UiEvent::ResumeAuditor { .. }
            | UiEvent::UnlockSession { .. }
            | UiEvent::Stage6RunNetwork
            | UiEvent::Stage7SubmitH26Declaration { .. }
            | UiEvent::Stage7RunBaseline
            | UiEvent::Stage7ExecuteEc
            | UiEvent::Stage7RollbackEc
            | UiEvent::Stage8ValidateDirector { .. }
            | UiEvent::Stage8PublishDeliverables
            | UiEvent::Stage8BackupAndClose
            | UiEvent::Stage8Finalize
    )
}
