//! Stages 3 to 5 activation, declarations, and resume events.

use super::*;

impl MissionOrchestrator {
    /// Decrypts an encrypted order with the command password staged by `SECRET_UI`.
    ///
    /// The password bytes are read once from the slab, used to decrypt the identity and the
    /// order in memory, then the slab slot is zeroized. The decrypted JSON is never persisted.
    pub(super) fn unlock_order(
        &mut self,
        handle: SecretHandle,
    ) -> Result<UiProjection, OrchestratorError> {
        self.ensure_commit_gate()?;
        if self.phase == MissionPhase::Closed {
            return Err(OrchestratorError::Stage8(
                Stage8Error::MissionAlreadyClosedReadOnly,
            ));
        }
        if handle.kind != SecretPurpose::OrderPassphrase.code() || handle.role_tag != 1 {
            return Err(OrchestratorError::Unauthorized);
        }
        if self.order.protection != crate::order::OrderProtectionMode::EncryptedAge {
            return Err(OrchestratorError::Workflow("ORDER_UNLOCK_NOT_REQUIRED"));
        }
        if self.order.status == crate::order::OrderStatus::Verified {
            return Err(OrchestratorError::Workflow("ORDER_ALREADY_UNLOCKED"));
        }
        let bytes = self
            .auth
            .slab
            .read_secret_for_ui(handle)
            .map_err(OrchestratorError::Port)?;
        let state = crate::order::load_encrypted_order(
            self.config.root_dir(),
            self.config.environment == EnvironmentMode::Production,
            self.config.audit_id.0,
            &self.config.envelope_id_expected,
            self.config.key_a_id.0,
            bytes.as_slice(),
        );
        self.auth
            .slab
            .zeroize_slot(handle.slot as usize)
            .map_err(OrchestratorError::Port)?;
        self.order = state;
        self.order
            .apply_activation_digest(self.order_digest_at_activation);
        Ok(self.projection())
    }

    /// Starts the volume-level license once, at activation.
    ///
    /// The license is authoritative only after a successful atomic write. A failure is surfaced
    /// as a notice and leaves the mission without a new-audit right; it never invents `ACTIVE`.
    fn ensure_license_started(&self, now_utc_s: u64) -> Result<bool, crate::license::LicenseError> {
        let root = self.config.root_dir();
        if crate::license::load(root)?.is_some() {
            return Ok(false);
        }
        let audit = aak_ports::hex_encode(&self.config.audit_id.0);
        let record =
            crate::license::LicenseRecord::start(format!("LIC-{audit}"), audit, now_utc_s)?;
        crate::license::save_for(
            root,
            &record,
            self.config.environment == EnvironmentMode::Production,
            self.license_key.as_deref(),
        )?;
        Ok(true)
    }

    pub(super) fn activate(
        &mut self,
        envelope_id: &str,
    ) -> Result<UiProjection, OrchestratorError> {
        if self.phase != MissionPhase::Activation {
            return Err(OrchestratorError::Workflow("ACTIVATION_NOT_CURRENT_PHASE"));
        }
        match aak_core::compare_envelope_id(envelope_id, &self.config.envelope_id_expected) {
            aak_core::EnvelopeComparison::Match => {}
            aak_core::EnvelopeComparison::ConfigurationError => {
                return Err(OrchestratorError::ActivationBlocked(
                    Stage3BlockReason::ContractReferenceInvalid,
                ));
            }
            other => return Err(OrchestratorError::ActivationInputRequired(other)),
        }
        self.ensure_key_a_space(4_096)?;
        let expected_rev = self.store.current_revision();

        // 1A-07: prove time/key/guards before the activation commit.
        use aak_ports::TimePort;
        let time_observation = self.time.observe_qualified_time().map_err(|_| {
            OrchestratorError::ActivationBlocked(
                Stage3BlockReason::ActivationTimeProvenanceIncomplete,
            )
        })?;
        let activation_now = time_observation.utc_seconds;
        let key_status = self.store.poll_key_a_status()?;
        let capacity = self.store.check_key_a_free_bytes(4_096)?;
        let prewrite_guards_ok =
            key_status.integrity_verified && matches!(capacity, CapacityCheck::Sufficient);
        let origin = match self.config.environment {
            EnvironmentMode::Test => EvidenceOrigin::Simulated {
                hypothesis_id: aak_adapters_sim::HYP_LOT_B_SIM,
            },
            EnvironmentMode::Production => EvidenceOrigin::Real,
        };
        let mission = PreparedMissionDescriptor {
            audit_id: self.config.audit_id,
            operational_key_a_id: self.config.key_a_id,
            envelope_id_expected: &self.config.envelope_id_expected,
            verified_revision: expected_rev,
            integrity_verified: key_status.integrity_verified,
            mandatory_fields_present: true,
        };
        let summary = self.auth.inspect_credentials(self.config.audit_id)?;
        let activation_state = match self.activation_ref {
            Some(activation_ref) => ActivationState::Activated {
                recorded_audit_id: self.config.audit_id,
                recorded_key_a_id: self.config.key_a_id,
                activation_ref,
            },
            None => ActivationState::NeverActivated,
        };
        let existing = Stage3ExistingState {
            audit_id: self.config.audit_id,
            state_integrity_verified: key_status.integrity_verified,
            activation_state,
            director_credential: summary.director,
            saved_resume_target: Stage3ResumeTarget::Presentation,
        };
        let preflight = InitialActivationEvaluation {
            environment: self.config.environment,
            boot_origin: Some(origin),
            right_origin: Some(origin),
            supplied_envelope_id: Some(envelope_id),
            time_observation: Some(time_observation),
            prewrite_guards_ok,
            postwrite_entry_still_allowed: true,
            storage_outcome: CommitOutcome::NoEffect {
                current_revision: expected_rev,
            },
        };
        match evaluate_stage3_entry(&mission, &existing, &preflight, self.actor) {
            // The only expected preflight result before the write is "not recorded yet".
            Stage3Outcome::Blocked(Stage3BlockReason::ActivationNotRecorded) => {}
            // Defensive: an already-recorded activation is handled by the final evaluation.
            Stage3Outcome::Ready { .. } => {}
            Stage3Outcome::WaitInput { comparison } => {
                return Err(OrchestratorError::ActivationInputRequired(comparison));
            }
            Stage3Outcome::Cancelled => return Err(OrchestratorError::ActivationCancelled),
            Stage3Outcome::RecoveryRequired => {
                return Err(OrchestratorError::ReconciliationRequired);
            }
            Stage3Outcome::Blocked(reason) => {
                return Err(OrchestratorError::ActivationBlocked(reason));
            }
        }

        if !self
            .order
            .status
            .activation_allowed(self.config.environment == EnvironmentMode::Production)
        {
            let reason = match self.order.status {
                crate::order::OrderStatus::Absent => "ORDER_FILE_ABSENT",
                crate::order::OrderStatus::Incomplete => "ORDER_FILE_INCOMPLETE",
                crate::order::OrderStatus::InvalidSignature => "ORDER_FILE_SIGNATURE_INVALID",
                crate::order::OrderStatus::InvalidSchema => "ORDER_FILE_SCHEMA_INVALID",
                crate::order::OrderStatus::Mismatch => "ORDER_FILE_MISMATCH",
                crate::order::OrderStatus::Unreadable => "ORDER_FILE_UNREADABLE",
                crate::order::OrderStatus::UnknownKey => "ORDER_FILE_UNKNOWN_KEY",
                crate::order::OrderStatus::ProductionKeyMissing => {
                    "ORDER_FILE_PRODUCTION_KEY_MISSING"
                }
                crate::order::OrderStatus::TestKeyInProduction => {
                    "ORDER_FILE_TEST_KEY_IN_PRODUCTION"
                }
                crate::order::OrderStatus::Changed => "ORDER_CHANGED_AFTER_ACTIVATION",
                crate::order::OrderStatus::PassphraseRequired => "ORDER_PASSPHRASE_REQUIRED",
                crate::order::OrderStatus::IdentityMissing => "ORDER_IDENTITY_MISSING",
                crate::order::OrderStatus::DecryptFailed => "ORDER_DECRYPT_FAILED",
                crate::order::OrderStatus::PlaintextRefused => "ORDER_PLAINTEXT_REFUSED",
                crate::order::OrderStatus::V1RefusedInProduction => {
                    "ORDER_V1_REFUSED_IN_PRODUCTION"
                }
                crate::order::OrderStatus::Verified => "ORDER_FILE_VERIFIED",
            };
            return Err(OrchestratorError::Workflow(reason));
        }
        let storage_outcome = self.store.commit_artifact(
            self.config.audit_id,
            expected_rev,
            ArtifactKind::ActivationRecord,
            EvidenceOrigin::Real,
            // Commit the contractual reference, not the raw typed string: the Envelope ID is
            // normalized for comparison, so the same mission must reopen regardless of outer
            // spaces or ASCII case in the user input.
            sha256_digest(self.config.envelope_id_expected.as_bytes()),
            1,
        );
        let evaluation = InitialActivationEvaluation {
            environment: self.config.environment,
            boot_origin: Some(origin),
            right_origin: Some(origin),
            supplied_envelope_id: Some(envelope_id),
            time_observation: Some(time_observation),
            prewrite_guards_ok,
            postwrite_entry_still_allowed: true,
            storage_outcome,
        };
        match evaluate_stage3_entry(&mission, &existing, &evaluation, self.actor) {
            Stage3Outcome::Ready {
                activation_ref,
                authority,
                target,
                ..
            } => {
                if target != Stage3ResumeTarget::Presentation {
                    return Err(OrchestratorError::Workflow("UNEXPECTED_STAGE3_TARGET"));
                }
                self.activation_ref = Some(activation_ref);
                self.actor = Some(authority);
                self.header.revision = Revision(u64::from(activation_ref.revision));
                self.advance_phase(MissionTransitionEvent::ActivationCompleted)?;
                self.order_digest_at_activation = self.order.digest;
                match self.ensure_license_started(activation_now) {
                    Ok(true) => self
                        .notices
                        .push("Licence démarrée à l'activation (365 j + 15 j).".into()),
                    Ok(false) => {}
                    Err(error) => self
                        .notices
                        .push(format!("Licence non enregistrée : {}.", error.code())),
                }
                self.notices.push("Activation confirmée sur Clé A.".into());
                Ok(self.projection())
            }
            Stage3Outcome::WaitInput { comparison } => {
                Err(OrchestratorError::ActivationInputRequired(comparison))
            }
            Stage3Outcome::Cancelled => Err(OrchestratorError::ActivationCancelled),
            Stage3Outcome::RecoveryRequired => Err(OrchestratorError::ReconciliationRequired),
            Stage3Outcome::Blocked(reason) => Err(OrchestratorError::ActivationBlocked(reason)),
        }
    }
    pub(super) fn stage4_event(
        &mut self,
        event: Stage4Event,
    ) -> Result<UiProjection, OrchestratorError> {
        if self.phase != MissionPhase::Presentation {
            return Err(OrchestratorError::Workflow("STAGE4_NOT_CURRENT_PHASE"));
        }
        self.stage4.apply_event(event)?;
        self.header.accompaniment_mode = self.stage4.confirmed_mode;
        if matches!(event, Stage4Event::RequestStage5Handoff) && self.stage4.handoff_completed {
            self.advance_phase(MissionTransitionEvent::PresentationCompleted)?;
        }
        Ok(self.projection())
    }
    pub(super) fn stage5_d04(
        &mut self,
        director_secret: SecretHandle,
    ) -> Result<UiProjection, OrchestratorError> {
        if self.phase != MissionPhase::Declarations {
            return Err(OrchestratorError::Workflow("STAGE5_NOT_CURRENT_PHASE"));
        }
        let actor = self.actor()?;
        let strength_score = self.validate_director_code_policy(director_secret)?;
        match self.auth.create_director_code(
            self.config.audit_id,
            self.auth_revision,
            director_secret,
        ) {
            CommitOutcome::Confirmed { new_revision, .. }
            | CommitOutcome::AlreadyConfirmed {
                revision: new_revision,
                ..
            } => {
                self.auth_revision = new_revision;
                self.stage5.record_d04_create_director_code(actor)?;
            }
            CommitOutcome::NoEffect { .. } => {
                return Err(OrchestratorError::Unauthorized);
            }
            CommitOutcome::Unknown { .. } | CommitOutcome::Conflict { .. } => {
                return Err(OrchestratorError::ReconciliationRequired);
            }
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
                self.director_actor = Some(authority);
                self.actor = Some(authority);
                self.director_handle = Some(director_secret);
                self.notices.push(format!(
                    "Code dirigeant créé et session dirigeant ouverte ; force estimée {strength_score}/100 (consultative)."
                ));
                Ok(self.projection())
            }
            _ => Err(OrchestratorError::Unauthorized),
        }
    }
    pub(super) fn stage5_d06_issue(&mut self) -> Result<UiProjection, OrchestratorError> {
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
        let handle = self
            .director_handle
            .ok_or(OrchestratorError::Unauthorized)?;
        self.verify_director_secret(handle)?;
        let now = self.now_utc()?;
        self.policy_u64(PolicyParamId::Open72hExpirationStartAnchor)?;
        match self.auth.issue_auditor_code_72h(
            self.config.audit_id,
            self.auth_revision,
            handle,
            now,
        ) {
            CommitOutcome::Confirmed {
                new_revision,
                value: issuance,
            } => {
                self.auth_revision = new_revision;
                let epoch = self.stage5.record_d06_issue_auditor_code(director, true)?;
                if epoch != issuance.new_epoch {
                    return Err(OrchestratorError::Workflow("AUDITOR_EPOCH_MISMATCH"));
                }
                self.auditor_expires_utc_s = None;
                self.auditor_display_handle = Some(issuance.display_handle);
                self.clear_director_secret(handle);
                self.notices.push(
                    "Code auditeur 72 h généré ; remise séparée obligatoire avant D07.".into(),
                );
                Ok(self.projection())
            }
            CommitOutcome::Unknown { .. }
            | CommitOutcome::Conflict { .. }
            | CommitOutcome::AlreadyConfirmed { .. } => {
                self.clear_director_secret(handle);
                Err(OrchestratorError::ReconciliationRequired)
            }
            CommitOutcome::NoEffect { .. } => {
                self.clear_director_secret(handle);
                Err(OrchestratorError::Unauthorized)
            }
        }
    }
    pub(super) fn resume_director(
        &mut self,
        director_secret: SecretHandle,
    ) -> Result<UiProjection, OrchestratorError> {
        if matches!(self.phase, MissionPhase::Activation | MissionPhase::Closed) {
            return Err(OrchestratorError::Workflow(
                "RESUME_DIRECTOR_NOT_ALLOWED_IN_THIS_PHASE",
            ));
        }
        if self.stage5.director_credential != CredentialPresence::PresentVerified {
            return Err(OrchestratorError::Workflow("DIRECTOR_CODE_NOT_CREATED"));
        }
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
                self.director_actor = Some(authority);
                self.actor = Some(authority);
                self.director_handle = Some(director_secret);
                self.cancel.reset();
                self.notices
                    .push("Session dirigeant reprise après ouverture de la mission.".into());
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
    pub(super) fn resume_auditor(
        &mut self,
        auditor_secret: SecretHandle,
    ) -> Result<UiProjection, OrchestratorError> {
        if !matches!(
            self.phase,
            MissionPhase::Declarations
                | MissionPhase::Network
                | MissionPhase::Hosts
                | MissionPhase::Report
        ) {
            return Err(OrchestratorError::Workflow(
                "RESUME_AUDITOR_NOT_ALLOWED_IN_THIS_PHASE",
            ));
        }
        let Some((bound_scope, bound_designation, bound_epoch)) = self.stage5.auditor_entry_bound
        else {
            return Err(OrchestratorError::Workflow("AUDITOR_ENTRY_NOT_CONFIRMED"));
        };
        if bound_scope != self.stage5.scope_version
            || bound_designation != self.stage5.designation_version
            || bound_epoch.0 != self.header.credential_epoch.0
        {
            return Err(OrchestratorError::Workflow("AUDITOR_ENTRY_BINDING_STALE"));
        }
        if auditor_secret.slot != 1 || auditor_secret.kind != 2 || auditor_secret.role_tag != 2 {
            return Err(OrchestratorError::Unauthorized);
        }
        let scope = self.stage5.scope_version;
        let now = self.now_utc()?;
        match self.auth.verify_auditor_code(
            self.config.audit_id,
            self.auth_revision,
            auditor_secret,
            scope,
            now,
        ) {
            CommitOutcome::Confirmed {
                new_revision,
                value: aak_ports::AuthVerification::Authenticated { authority },
            } => {
                self.auth_revision = new_revision;
                let _ = self.auth.slab.zeroize_slot(1);
                self.actor = Some(authority);
                self.header.scope_version = scope;
                self.header.credential_epoch = match authority {
                    AuthorityContext::Auditor { epoch, .. } => epoch,
                    _ => self.header.credential_epoch,
                };
                self.cancel.reset();
                self.notices
                    .push("Session auditeur reprise sur la version exacte du périmètre.".into());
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
    pub(super) fn stage5_d07(
        &mut self,
        auditor_secret: SecretHandle,
    ) -> Result<UiProjection, OrchestratorError> {
        if !matches!(
            self.phase,
            MissionPhase::Declarations
                | MissionPhase::Network
                | MissionPhase::Hosts
                | MissionPhase::Report
        ) {
            return Err(OrchestratorError::Workflow("STAGE5_NOT_CURRENT_PHASE"));
        }
        if auditor_secret.slot != 1 || auditor_secret.kind != 2 || auditor_secret.role_tag != 2 {
            return Err(OrchestratorError::Unauthorized);
        }
        let scope = self.stage5.scope_version;
        let now = self.now_utc()?;
        match self.auth.verify_auditor_code(
            self.config.audit_id,
            self.auth_revision,
            auditor_secret,
            scope,
            now,
        ) {
            CommitOutcome::Confirmed {
                new_revision,
                value: aak_ports::AuthVerification::Authenticated { authority },
            } => {
                self.auth_revision = new_revision;
                self.stage5.record_d07_auditor_entry(authority)?;
                // Never extend an existing window: D07 replay is idempotent. A renewed code
                // resets this field to `None` in `stage5_d06_issue`.
                if self.auditor_expires_utc_s.is_none() {
                    self.auditor_expires_utc_s =
                        Some(now.saturating_add(aak_adapters_sim::AUDITOR_VALIDITY_72H_SECONDS));
                }
                self.cancel.reset();
                if self.phase != MissionPhase::Declarations {
                    // A renewal after Stage 5 keeps the mission routed; D06 reset the completion
                    // flag, so restore it once the new D07 binding is confirmed.
                    self.stage5.declarations_completed = true;
                }
                // The typed Auditor code is no longer needed once the authority context exists.
                let _ = self.auth.slab.zeroize_slot(1);
                let _ = self.auth.slab.zeroize_slot(2);
                self.auditor_display_handle = None;
                self.actor = Some(authority);
                self.header.scope_version = self.stage5.scope_version;
                self.header.credential_epoch = match authority {
                    AuthorityContext::Auditor { epoch, .. } => epoch,
                    _ => self.header.credential_epoch,
                };
                self.notices
                    .push("Entrée auditeur confirmée sur la version exacte du périmètre.".into());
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
}
