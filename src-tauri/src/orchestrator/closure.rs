//! Closure gates, `Backup B` packaging, and final V1 closure.

use super::*;

impl MissionOrchestrator {
    /// Returns the persisted closure record, if the mission is closed.
    #[must_use]
    pub fn closure_record(&self) -> Option<&ClosureRecord> {
        self.closure_record.as_ref()
    }
    /// Builds the informational closure checklist without validating or persisting it.
    ///
    /// `Missing` means "not done yet"; validation only happens when the mission is closed.
    #[must_use]
    pub fn closure_checklist(&self) -> ClosureChecklist {
        let (gates, reserves) = self.closure_gate_results(None);
        ClosureChecklist {
            profile: self.config.closure_profile,
            gates,
            reserves,
        }
    }
    fn build_closure_record(
        &self,
        backup_override: Option<GateStatus>,
    ) -> Result<ClosureRecord, OrchestratorError> {
        let (gates, reserves) = self.closure_gate_results(backup_override);
        let closed_at_utc_s = closure_timestamp(
            self.config.environment,
            self.time
                .observe_qualified_time()
                .ok()
                .filter(aak_ports::QualifiedTimestamp::is_usable)
                .map(|value| value.utc_seconds),
        )?;
        ClosureRecord::new(
            self.config.audit_id.0,
            closed_at_utc_s,
            self.config.closure_profile,
            gates,
            reserves,
            2,
            self.stage8.view().retention_expires_utc_s,
        )
        .map_err(|error| OrchestratorError::Workflow(error.code()))
    }
    fn closure_gate_results(
        &self,
        backup_override: Option<GateStatus>,
    ) -> (Vec<ClosureGateResult>, Vec<u16>) {
        let view = self.stage8.view();
        let mut gates = Vec::with_capacity(14);
        let mut gate = |gate: ClosureGate, status: GateStatus, detail_code: u16| {
            gates.push(ClosureGateResult {
                gate,
                status,
                detail_code,
            });
        };
        gate(
            ClosureGate::ReportValidated,
            if view.validated_report_digest.is_some() {
                GateStatus::Passed
            } else {
                GateStatus::Missing
            },
            0,
        );
        gate(
            ClosureGate::DeliverablesPublishedVerified,
            if view.mandatory_deliverables_verified
                && view.export_state == ExportState::PublishedVerified
            {
                GateStatus::Passed
            } else {
                GateStatus::Missing
            },
            0,
        );
        gate(
            ClosureGate::SecretDestroyed,
            if view.secret_buffer_destroyed {
                GateStatus::Passed
            } else {
                GateStatus::Missing
            },
            0,
        );
        let backup_status = backup_override.unwrap_or(match view.backup_b_state {
            BackupBState::Verified => GateStatus::Passed,
            BackupBState::Simulated if self.config.environment == EnvironmentMode::Test => {
                GateStatus::PassedWithReserve
            }
            BackupBState::Simulated => GateStatus::Failed,
            BackupBState::Failed | BackupBState::Unknown => GateStatus::Failed,
            _ => GateStatus::Deferred,
        });
        let backup_detail = match backup_status {
            GateStatus::PassedWithReserve => 806,
            GateStatus::Deferred => 808,
            _ => 0,
        };
        gate(ClosureGate::BackupVerified, backup_status, backup_detail);
        gate(
            ClosureGate::NoPendingUncertainty,
            if view.pending_uncertainty.is_none() && !self.snapshot_pending_unknown {
                GateStatus::Passed
            } else {
                GateStatus::Failed
            },
            0,
        );
        gate(
            ClosureGate::NoBlockingIncident,
            if view.blocking_security_incident {
                GateStatus::Failed
            } else {
                GateStatus::Passed
            },
            0,
        );
        gate(
            ClosureGate::CapabilityManifestComplete,
            if aak_ports::FunctionCapabilityManifest::v1_skeleton()
                .validate()
                .is_ok()
            {
                GateStatus::Passed
            } else {
                GateStatus::Failed
            },
            0,
        );
        // F1/F2/F3 and G-08 are never claimed as passed without executed campaigns.
        gate(ClosureGate::F1MacOsPassed, GateStatus::Deferred, 801);
        gate(ClosureGate::F1WindowsPassed, GateStatus::Deferred, 801);
        gate(
            ClosureGate::F2IncidentsCovered,
            GateStatus::PassedWithReserve,
            802,
        );
        gate(
            ClosureGate::F3BilanSigned,
            GateStatus::PassedWithReserve,
            803,
        );
        gate(
            ClosureGate::RetentionApplied,
            if view.retention_expires_utc_s.is_some() {
                GateStatus::Passed
            } else {
                GateStatus::Deferred
            },
            804,
        );
        gate(
            ClosureGate::DeletionPlanRecorded,
            GateStatus::PassedWithReserve,
            805,
        );
        gate(
            ClosureGate::QualificationComplete,
            GateStatus::Deferred,
            807,
        );

        let reserves = gates
            .iter()
            .filter(|gate| {
                matches!(
                    gate.status,
                    GateStatus::Deferred | GateStatus::PassedWithReserve
                )
            })
            .map(|gate| gate.detail_code)
            .collect();
        (gates, reserves)
    }
    fn build_backup_b_v2_package(
        &self,
        passphrase: aak_ports::SecretHandle,
    ) -> Result<Vec<u8>, OrchestratorError> {
        if passphrase.slot != 3 || passphrase.kind != 5 || passphrase.role_tag != 1 {
            return Err(OrchestratorError::Workflow("BACKUP_PASSPHRASE_INVALID"));
        }
        let bytes = self
            .auth
            .slab
            .read_secret_for_ui(passphrase)
            .map_err(OrchestratorError::Port)?;
        if bytes.len() < 16 || !aak_core::code_strength::assess_code(&bytes).accepted() {
            return Err(OrchestratorError::Workflow("BACKUP_PASSPHRASE_TOO_WEAK"));
        }
        let passphrase_text = zeroize::Zeroizing::new(
            String::from_utf8(bytes.to_vec())
                .map_err(|_| OrchestratorError::Workflow("BACKUP_PASSPHRASE_INVALID"))?,
        );
        let report = self.build_report_candidate()?;
        let export_dir = self.export_dir();
        self.verify_export_package_at(&export_dir)?;
        let limits = self.report_package_limits()?;
        let verifying_key = self
            .signing_authority
            .verifying_key()
            .map_err(map_trust_error)?;
        let internal_package =
            fs::read(export_dir.join(aak_export::publication::REPORT_INTERNAL_PACKAGE_FILE))
                .map_err(|_| OrchestratorError::Workflow("BACKUP_B_REPORT_MISSING"))?;
        let opened = aak_export::report_pkg::open_report_package_with_mission_key(
            &internal_package,
            self.report_key(),
            &self.config.audit_id.0,
            &self.config.key_a_id.0,
            &verifying_key,
            limits,
        )
        .map_err(|_| OrchestratorError::Workflow("BACKUP_B_REPORT_MISSING"))?;
        use aak_export::report_pkg::ReportEntryCategory;
        let mut json = None;
        let mut markdown = None;
        let mut pdf = None;
        for entry in opened.entries {
            match entry.category {
                ReportEntryCategory::ReportJson => {
                    json = Some(zeroize::Zeroizing::new(entry.bytes.to_vec()));
                }
                ReportEntryCategory::ReportMd => {
                    markdown = Some(zeroize::Zeroizing::new(entry.bytes.to_vec()));
                }
                ReportEntryCategory::ReportPdf => {
                    pdf = Some(zeroize::Zeroizing::new(entry.bytes.to_vec()));
                }
            }
        }
        let json = json.ok_or(OrchestratorError::Workflow("BACKUP_B_REPORT_MISSING"))?;
        let markdown = markdown.ok_or(OrchestratorError::Workflow("BACKUP_B_REPORT_MISSING"))?;
        let pdf = pdf.ok_or(OrchestratorError::Workflow("BACKUP_B_REPORT_MISSING"))?;
        let shareable =
            fs::read(export_dir.join(aak_export::publication::REPORT_SHAREABLE_PACKAGE_FILE))
                .map_err(|_| OrchestratorError::Workflow("BACKUP_B_EXPORT_MISSING"))?;
        let shareable_descriptor =
            fs::read(export_dir.join(aak_export::publication::REPORT_SHAREABLE_DESCRIPTOR_FILE))
                .map_err(|_| OrchestratorError::Workflow("BACKUP_B_EXPORT_MISSING"))?;
        let publication_signature =
            fs::read(export_dir.join(aak_export::publication::REPORT_PUBLICATION_SIGNATURE_FILE))
                .map_err(|_| OrchestratorError::Workflow("BACKUP_B_EXPORT_MISSING"))?;
        let trust_anchor =
            fs::read(export_dir.join(aak_export::publication::REPORT_TRUST_ANCHOR_FILE))
                .map_err(|_| OrchestratorError::Workflow("BACKUP_B_EXPORT_MISSING"))?;
        let readback = fs::read(export_dir.join(aak_export::publication::REPORT_READBACK_FILE))
            .map_err(|_| OrchestratorError::Workflow("BACKUP_B_EXPORT_MISSING"))?;
        let readback_signature =
            fs::read(export_dir.join(aak_export::publication::REPORT_READBACK_SIGNATURE_FILE))
                .map_err(|_| OrchestratorError::Workflow("BACKUP_B_EXPORT_MISSING"))?;
        let mut snapshot_dto = self.snapshot_dto();
        for action in &mut snapshot_dto.actions {
            action.proposal_justification = None;
            action.decision_justification = None;
        }
        let snapshot = snapshot_dto
            .to_json()
            .map_err(|_| OrchestratorError::Workflow("BACKUP_B_SNAPSHOT_INVALID"))?;
        let mut files: Vec<(&str, &[u8])> = vec![
            ("report.json", json.as_slice()),
            ("report.md", markdown.as_slice()),
            ("report.pdf", pdf.as_slice()),
            (
                aak_export::publication::REPORT_SHAREABLE_PACKAGE_FILE,
                &shareable,
            ),
            (
                aak_export::publication::REPORT_SHAREABLE_DESCRIPTOR_FILE,
                &shareable_descriptor,
            ),
            (
                aak_export::publication::REPORT_PUBLICATION_SIGNATURE_FILE,
                &publication_signature,
            ),
            (
                aak_export::publication::REPORT_TRUST_ANCHOR_FILE,
                &trust_anchor,
            ),
        ];
        files.push((
            aak_export::publication::REPORT_READBACK_FILE,
            readback.as_slice(),
        ));
        files.push((
            aak_export::publication::REPORT_READBACK_SIGNATURE_FILE,
            readback_signature.as_slice(),
        ));
        if !snapshot.is_empty() {
            files.push(("mission-snapshot.json", &snapshot));
        }
        let manifest = aak_export::backup_v2::new_manifest(
            self.config.audit_id.0,
            self.now_utc()?,
            report.ruleset_version,
            report.ruleset_digest,
            report.digest(),
        );
        aak_export::backup_v2::build_backup_v2(
            manifest,
            &files,
            self.signing_authority.as_ref(),
            &passphrase_text,
        )
        .map_err(|_| OrchestratorError::Workflow("BACKUP_B_V2_INVALID"))
    }
    pub(super) fn stage8_backup_and_close(
        &mut self,
        backup_passphrase: Option<aak_ports::SecretHandle>,
    ) -> Result<UiProjection, OrchestratorError> {
        let had_passphrase = backup_passphrase.is_some();
        let result = self.stage8_backup_and_close_inner(backup_passphrase);
        if had_passphrase {
            let _ = self.auth.slab.zeroize_slot(3);
        }
        result
    }

    fn stage8_backup_and_close_inner(
        &mut self,
        backup_passphrase: Option<aak_ports::SecretHandle>,
    ) -> Result<UiProjection, OrchestratorError> {
        if self.phase != MissionPhase::Report {
            return Err(OrchestratorError::Workflow("STAGE8_NOT_CURRENT_PHASE"));
        }
        let auditor = self.auditor()?;
        let director = self.director_actor.ok_or(OrchestratorError::Unauthorized)?;
        self.stage8.ensure_ready()?;
        self.stage8.ensure_backup_b_ready()?;
        if self.config.environment != EnvironmentMode::Test {
            let current = self.stage8_view().backup_b_state;
            if matches!(current, BackupBState::Simulated)
                || (!self.config.backup_b_real_test && !matches!(current, BackupBState::Verified))
            {
                return Err(OrchestratorError::Workflow("BACKUP_B_SIMULATED_PRODUCTION"));
            }
        }
        if self.config.backup_b_real_test && backup_passphrase.is_none() {
            return Err(OrchestratorError::Workflow("BACKUP_B_PASSPHRASE_REQUIRED"));
        }
        let validated_report = self.build_report_candidate()?;
        if self.stage8_view().validated_report_digest != Some(validated_report.digest()) {
            return Err(OrchestratorError::Workflow(
                "REPORT_DIGEST_CHANGED_SINCE_VALIDATION",
            ));
        }
        if self.config.closure_profile == ClosureProfile::Complete {
            // Fail before consuming the approval or touching `Clé B` when a complete closure is
            // already impossible. The backup gate is provisionally passed because this command is
            // the one that will execute it.
            self.build_closure_record(Some(GateStatus::Passed))?;
        }
        self.ensure_key_a_space(4_096)?;
        let key_b_present = self
            .store
            .poll_key_b_status()
            .map(|status| status.present_and_writable)
            .unwrap_or(false);
        let revision = self.store.current_revision();
        let already_backed_up = matches!(
            self.stage8_view().backup_b_state,
            BackupBState::Verified | BackupBState::Simulated
        );
        let backup_state = if already_backed_up {
            // A reconciled Backup B is not replayed; the second call only closes the mission.
            self.stage8_view().backup_b_state
        } else {
            let backup_outcome = if !key_b_present {
                BackupBOutcome::Failed { reason_code: 1 }
            } else if self.config.backup_b_real_test {
                if self.config.environment != EnvironmentMode::Test {
                    return Err(OrchestratorError::Workflow("BACKUP_B_REAL_TEST_ONLY"));
                }
                let handle = backup_passphrase
                    .ok_or(OrchestratorError::Workflow("BACKUP_B_PASSPHRASE_REQUIRED"))?;
                let package = self.build_backup_b_v2_package(handle);
                let _ = self.auth.slab.zeroize_slot(3);
                let package = package?;
                let package_sha = sha256_digest(&package);
                let len_kb = u16::try_from(package.len().saturating_add(1023) / 1024)
                    .unwrap_or(u16::MAX)
                    .max(1);
                self.pending_backup = Some(PendingBackupB {
                    expected_revision: revision,
                    expected_sha256: package_sha,
                    len_kb,
                    real: true,
                });
                match self.store.execute_and_verify_backup_b_package(
                    self.config.audit_id,
                    revision,
                    &package,
                ) {
                    CommitOutcome::Confirmed { value, .. }
                    | CommitOutcome::AlreadyConfirmed { value, .. } => {
                        BackupBOutcome::Verified(value)
                    }
                    CommitOutcome::Unknown { intent_id, .. } => {
                        BackupBOutcome::Unknown { intent_id }
                    }
                    CommitOutcome::NoEffect { .. } | CommitOutcome::Conflict { .. } => {
                        BackupBOutcome::Failed { reason_code: 1 }
                    }
                }
            } else {
                let backup_sha = self.digest_label("backup-b");
                self.pending_backup = Some(PendingBackupB {
                    expected_revision: revision,
                    expected_sha256: backup_sha,
                    len_kb: 1,
                    real: false,
                });
                match self.store.execute_and_verify_backup_b(
                    self.config.audit_id,
                    revision,
                    backup_sha,
                    1,
                ) {
                    CommitOutcome::Confirmed { value, .. }
                    | CommitOutcome::AlreadyConfirmed { value, .. } => {
                        // V1 limitée keeps the explicit SIMULATED marker; E6 real B is opt-in.
                        BackupBOutcome::Simulated(value)
                    }
                    CommitOutcome::Unknown { intent_id, .. } => {
                        BackupBOutcome::Unknown { intent_id }
                    }
                    CommitOutcome::NoEffect { .. } | CommitOutcome::Conflict { .. } => {
                        BackupBOutcome::Failed { reason_code: 1 }
                    }
                }
            };
            let state = self.stage8.execute_backup_b(
                auditor,
                false,
                key_b_present,
                backup_outcome,
                self.config.environment,
            )?;
            if state == BackupBState::Unknown {
                // Persist the exact intent before returning: a crash must not lose the only
                // information needed to reconcile the Clé B write.
                self.persist_snapshot()?;
                return Err(OrchestratorError::Workflow(
                    "BACKUP_B_UNKNOWN_RECONCILIATION_REQUIRED",
                ));
            }
            self.pending_backup = None;
            state
        };
        if backup_state == BackupBState::Simulated {
            if !matches!(self.config.environment, EnvironmentMode::Test) {
                return Err(OrchestratorError::Workflow("BACKUP_B_SIMULATED_PRODUCTION"));
            }
            self.stage8
                .close_step8_allow_simulated_backup(director, self.config.environment)?;
        } else {
            self.stage8.close_step8(director)?;
        }
        let closure = self.build_closure_record(None)?;
        let closure_body = closure
            .to_json()
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        self.store.persist_closure_record(
            self.config.audit_id,
            self.config.asset_id,
            &closure_body,
        )?;
        self.closure_record = Some(closure);
        self.zeroize_report_key();
        self.advance_phase(MissionTransitionEvent::ReportClosed)?;
        let notice = if backup_state == BackupBState::Simulated {
            "Backup B SIMULÉE (V1 limitée) : clôture V1 avec réserve, aucune vérification réelle revendiquée."
        } else {
            "Backup B vérifiée et mission close en lecture seule V1."
        };
        self.notices.push(notice.into());
        Ok(self.projection())
    }
    /// Reconciles an unknown `Backup B` write from a read-only verification on `Clé B`.
    ///
    /// # Errors
    /// Returns [`OrchestratorError`] if no `BackupCommit` is pending, the persisted backup intent
    /// is missing, the actor is not the Auditor, or the recovered file is inconsistent.
    pub(super) fn reconcile_backup_b(&mut self) -> Result<UiProjection, OrchestratorError> {
        let actor = self.auditor()?;
        let pending = self
            .stage8_view()
            .pending_uncertainty
            .ok_or(OrchestratorError::Workflow("RECONCILIATION_NOT_REQUIRED"))?;
        if pending.kind != aak_ports::UncertainOperationKind::BackupCommit {
            return Err(OrchestratorError::Workflow("RECONCILIATION_NOT_A_BACKUP"));
        }
        let intent = self.pending_backup.ok_or(OrchestratorError::Workflow(
            "BACKUP_RECONCILIATION_STATE_MISSING",
        ))?;
        let report = match self.store.reconcile_backup_b(
            intent.expected_revision,
            intent.expected_sha256,
            intent.len_kb,
            intent.real,
        ) {
            aak_adapters_sim::BackupBVerification::Confirmed(artifact) => {
                aak_ports::ReconciliationReport::ResolvedCommitted {
                    verified_revision: Revision(u64::from(artifact.revision)),
                    artifact_ref: artifact,
                }
            }
            aak_adapters_sim::BackupBVerification::NoEffect => {
                aak_ports::ReconciliationReport::ResolvedNoEffect {
                    verified_revision: self.store.current_revision(),
                }
            }
            aak_adapters_sim::BackupBVerification::Inconsistent => {
                aak_ports::ReconciliationReport::InconsistentBlocked
            }
        };
        let outcome = self
            .stage8
            .reconcile_backup_from_store(actor, pending, report)
            .map_err(OrchestratorError::Stage8)?;
        self.pending_backup = None;
        self.persist_snapshot()?;
        self.notices.push(
            match outcome {
                aak_core::ReconcileOutcome::ResolvedCommitted => {
                    "Sauvegarde B interrompue réconciliée : fichier relu et vérifié."
                }
                aak_core::ReconcileOutcome::ResolvedNoEffect => {
                    "Sauvegarde B interrompue sans effet prouvé ; une nouvelle sauvegarde est requise."
                }
                _ => "Réconciliation de sauvegarde B enregistrée.",
            }
            .into(),
        );
        Ok(self.projection())
    }

    pub(super) fn stage8_finalize(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.stage8_prepare_plan()?;
        self.stage8_publish()?;
        self.stage8_reveal_secret()?;
        self.stage8_close_secret()?;
        self.stage8_backup_and_close(None)
    }
}

pub(super) fn closure_timestamp(
    environment: EnvironmentMode,
    observed_utc_s: Option<u64>,
) -> Result<u64, OrchestratorError> {
    match observed_utc_s {
        Some(value) => Ok(value),
        None if environment == EnvironmentMode::Test => Ok(0),
        None => Err(OrchestratorError::Workflow("CLOSURE_TIME_UNAVAILABLE")),
    }
}
