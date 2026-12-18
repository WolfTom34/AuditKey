//! Constructors, restoration, snapshot persistence, and time/backend setup.

use super::*;

/// Derives the mission report key.
///
/// Production uses the `K_report` subkey from the unlocked Key A protection envelope.
/// TEST without an envelope uses a named deterministic hypothesis so restarts remain
/// reproducible; it is not a secret and never applies to PRODUCTION.
fn report_key_for(
    audit_id: AuditId,
    key_a_id: OperationalKeyAId,
    protection: Option<&aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
) -> Zeroizing<[u8; 32]> {
    match protection {
        Some(unlocked) => Zeroizing::new(*unlocked.k_report()),
        None => {
            let mut material = Zeroizing::new(Vec::with_capacity(64));
            material.extend_from_slice(b"AAK-REPORT-TEST-KEY-V1");
            material.extend_from_slice(&audit_id.0);
            material.extend_from_slice(&key_a_id.0);
            Zeroizing::new(aak_ports::sha256_digest(&material))
        }
    }
}

impl MissionOrchestrator {
    /// Creates a new orchestrator bound to mounted volumes `Clé A` and `Clé B`.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] if a volume is missing or `Clé A` binding fails.
    pub fn new(config: MissionConfig) -> Result<Self, OrchestratorError> {
        Self::new_with_cancel(config, CancelToken::new())
    }

    /// Creates a new orchestrator sharing a supervisor cancellation token.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] if a volume is missing or `Clé A` binding fails.
    pub fn new_with_cancel(
        config: MissionConfig,
        cancel: CancelToken,
    ) -> Result<Self, OrchestratorError> {
        Self::new_internal(config, cancel, None, None)
    }

    /// Creates a new orchestrator with an already unlocked `Clé A` protection envelope.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] if a volume is missing or `Clé A` binding fails.
    pub fn new_with_unlocked(
        config: MissionConfig,
        cancel: CancelToken,
        unlocked: &aak_adapters_sim::key_a_protection::UnlockedKeyProtection,
    ) -> Result<Self, OrchestratorError> {
        Self::new_internal(config, cancel, Some(unlocked), None)
    }

    /// Creates a new orchestrator with both the mission and volume protection envelopes.
    ///
    /// The volume envelope authenticates the licence and seals volume-level keys; the mission
    /// envelope keeps credentials, report, and export keys scoped to one audit.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] if a volume is missing or `Clé A` binding fails.
    pub fn new_with_volume_protection(
        config: MissionConfig,
        cancel: CancelToken,
        mission_unlocked: &aak_adapters_sim::key_a_protection::UnlockedKeyProtection,
        volume_unlocked: &aak_adapters_sim::key_a_protection::UnlockedKeyProtection,
    ) -> Result<Self, OrchestratorError> {
        Self::new_internal(
            config,
            cancel,
            Some(mission_unlocked),
            Some(volume_unlocked),
        )
    }

    fn new_internal(
        config: MissionConfig,
        cancel: CancelToken,
        unlocked: Option<&aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
        volume_unlocked: Option<&aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
    ) -> Result<Self, OrchestratorError> {
        validate_network_mode(&config)?;
        if !config.key_a_dir.is_dir() || !config.key_b_dir.is_dir() {
            return Err(OrchestratorError::Port(PortError::KeyAAbsentOrInvalid));
        }
        let origin = match config.environment {
            EnvironmentMode::Production => EvidenceOrigin::Real,
            EnvironmentMode::Test => EvidenceOrigin::Simulated {
                hypothesis_id: aak_adapters_sim::HYP_LOT_B_SIM,
            },
        };
        let mut store = MountedVolumeAdapter::new(
            config.key_a_dir.clone(),
            Some(config.key_b_dir.clone()),
            config.key_a_id,
            config.free_bytes_available,
            origin,
        )?;
        let protection = require_key_protection(&config, unlocked)?;
        let volume_protection = match (config.environment, volume_unlocked) {
            (EnvironmentMode::Production, None) => {
                return Err(OrchestratorError::Workflow("VOLUME_PROTECTION_REQUIRED"));
            }
            (_, keys) => keys,
        };
        if let Some(keys) = volume_protection {
            store = store.with_snapshot_key(*keys.k_snapshot());
        }
        let license_key = volume_protection.map(|keys| Zeroizing::new(*keys.k_mac()));
        let snapshot_key = volume_protection.map(|keys| Zeroizing::new(*keys.k_snapshot()));
        let report_key = report_key_for(config.audit_id, config.key_a_id, protection);
        let auth = match protection {
            Some(unlocked) => {
                VolumeAuthSecretAdapter::with_mac(config.key_a_dir.clone(), *unlocked.k_mac())
            }
            None => VolumeAuthSecretAdapter::new(config.key_a_dir.clone()),
        };
        let existing = auth.inspect_credentials(config.audit_id)?;
        let fresh = existing.director == CredentialPresence::Unknown
            && existing.auditor == CredentialPresence::Unknown;
        if !fresh {
            return Err(OrchestratorError::Workflow(
                "MISSION_ALREADY_PROVISIONED_ON_KEY_A",
            ));
        }
        if store.current_revision().0 > 0 {
            // A volume carrying commits but no credential record is an integrity inconsistency,
            // never a first use.
            return Err(OrchestratorError::Port(
                PortError::IntegrityOrStorageFailure,
            ));
        }
        auth.provision_prepared_mission(config.audit_id)?;
        let time = time_adapter(&config, volume_protection, protection)?;
        let setup_now = time
            .observe_qualified_time()
            .ok()
            .filter(aak_ports::QualifiedTimestamp::is_usable)
            .map(|value| value.utc_seconds)
            .unwrap_or(1);
        let (signing_authority, trust_store, recipient_identity) =
            signing_setup(&config, setup_now, volume_protection, protection)?;
        #[cfg(feature = "test-harness")]
        let network =
            SimNetworkHostRemediationAdapter::new(config.environment, config.target_os, 0);
        let compiled_actions = aak_ports::ec_qualification::qualified_actions();
        let persisted_digest = (config.environment == EnvironmentMode::Production
            && !compiled_actions.is_empty())
        .then_some(aak_ports::ec_qualification::QUALIFICATION_EVIDENCE_DIGEST);
        let qualified_actions = effective_qualified_actions(
            persisted_digest,
            &compiled_actions,
            config.environment,
            host_build_matches_reference(),
            config.target_os != aak_ports::TargetOs::MacOs || macos_helper_path().is_some(),
        );
        let ec_qualification_digest = persisted_digest;
        let remediation_backend = ec_backend(&config, &qualified_actions);
        let real_host = RealHostCollector::detect();
        let rules = DeterministicCatalogRulesAdapter::embedded_for_mission(
            config.audit_id,
            1,
            config.asset_id,
        )
        .map_err(|_| OrchestratorError::Workflow("RULESET_INVALID"))?;
        let last_activity_mono_ms = time.monotonic_ms();
        let order_state = crate::order::load_order(
            config.root_dir(),
            config.environment == EnvironmentMode::Production,
            config.audit_id.0,
            &config.envelope_id_expected,
            config.key_a_id.0,
        );
        Ok(Self {
            header: MissionHeaderHot::new(config.audit_id, config.key_a_id, config.environment),
            cancel,
            config,
            phase: MissionPhase::Activation,
            store,
            auth,
            report_key,
            license_key,
            snapshot_key,
            prepared_publication: None,
            time,
            #[cfg(feature = "test-harness")]
            network,
            real_host,
            rules,
            alfred: StaticAlfredLocalAdapter,
            stage4: Stage4State::new(),
            stage5: Stage5State::new_initial(),
            stage6_artifacts: Stage6ArtifactsState::default(),
            network_soa: NetworkAssetSoA::new(),
            targets: TargetList::default(),
            target_file_digest: None,
            observed_peers: Vec::new(),
            real_network: RealNetworkAdapter::detect(),
            network_pass: NetworkPassState::Idle,
            network_pass_index: 0,
            network_pass_started_mono_ms: 0,
            network_done_masks: Vec::new(),
            target_slots: Vec::new(),
            excluded_addresses: Vec::new(),
            network_findings: Vec::new(),
            network_discovery_done: false,
            safe_paused: false,
            r20_approvals: Vec::new(),
            next_r20_approval_id: 1,
            ec_backend: remediation_backend,
            ec_qualification_digest,
            host_only_path: false,
            ec_proposal: None,
            ec_outcomes: Vec::new(),
            pending_backup: None,
            host_soa: HostCoverageSoA::new(),
            stage8: Stage8Context::default(),
            signing_authority,
            trust_store,
            recipient_identity,
            actor: None,
            director_actor: None,
            director_handle: None,
            last_director_generation: 0,
            auditor_display_handle: None,
            export_handle: None,
            recovery_key_handle: None,
            recovery_key_staged_at: None,
            auth_revision: Revision(2),
            activation_ref: None,
            host_slot: None,
            host_sessions: aak_core::HostSessionRegistry::new(),
            parc: aak_core::Parc::new(),
            exclusion_reviews: std::collections::BTreeMap::new(),
            order: order_state,
            order_digest_at_activation: None,
            h26_declarations: Vec::new(),
            update_checks: Vec::new(),
            baseline_deliverables: Vec::new(),
            h26_declaration: None,
            update_check: None,
            support_status: SupportStatus::Unknown,
            lifecycle_finding: None,
            closure_record: None,
            run_id: 1,
            records: Vec::new(),
            actions: Vec::new(),
            next_action_id: 1,
            baseline_deliverable: None,
            network_plan_approved: false,
            network_plan_digest: None,
            key_removed_notified: false,
            snapshot_pending_unknown: false,
            interrupted_actor: None,
            secret_deadline_mono_ms: None,
            auditor_expires_utc_s: None,
            last_activity_mono_ms,
            notices: vec![
                "Intégrité locale (credentials/journal) : SHA-256 non clé, tamper-evident seulement ; authenticité production non revendiquée (OD-1).".into(),
            ],
        })
    }
    /// Opens an existing mission from its latest verified snapshot without provisioning `Clé A`.
    ///
    /// # Errors
    /// Returns [`OrchestratorError`] if a volume is missing, no snapshot exists, the snapshot is
    /// corrupt/incompatible, or the credential record is missing.
    pub fn open_existing(config: MissionConfig) -> Result<Self, OrchestratorError> {
        Self::open_existing_with_cancel(config, CancelToken::new())
    }

    /// Opens an existing mission with a shared supervisor cancellation token.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] if a volume is missing or the snapshot is invalid.
    pub fn open_existing_with_cancel(
        config: MissionConfig,
        cancel: CancelToken,
    ) -> Result<Self, OrchestratorError> {
        Self::open_existing_internal(config, cancel, None, None)
    }

    /// Opens an existing mission with an already unlocked `Clé A` protection envelope.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] if a volume is missing or the snapshot is invalid.
    pub fn open_existing_with_unlocked(
        config: MissionConfig,
        cancel: CancelToken,
        unlocked: &aak_adapters_sim::key_a_protection::UnlockedKeyProtection,
    ) -> Result<Self, OrchestratorError> {
        Self::open_existing_internal(config, cancel, Some(unlocked), None)
    }

    /// Opens an existing mission with both protection envelopes unlocked.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] if a volume is missing or the snapshot is invalid.
    pub fn open_existing_with_volume_protection(
        config: MissionConfig,
        cancel: CancelToken,
        mission_unlocked: &aak_adapters_sim::key_a_protection::UnlockedKeyProtection,
        volume_unlocked: &aak_adapters_sim::key_a_protection::UnlockedKeyProtection,
    ) -> Result<Self, OrchestratorError> {
        Self::open_existing_internal(
            config,
            cancel,
            Some(mission_unlocked),
            Some(volume_unlocked),
        )
    }

    fn open_existing_internal(
        config: MissionConfig,
        cancel: CancelToken,
        unlocked: Option<&aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
        volume_unlocked: Option<&aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
    ) -> Result<Self, OrchestratorError> {
        validate_network_mode(&config)?;
        if !config.key_a_dir.is_dir() || !config.key_b_dir.is_dir() {
            return Err(OrchestratorError::Port(PortError::KeyAAbsentOrInvalid));
        }
        let origin = match config.environment {
            EnvironmentMode::Production => EvidenceOrigin::Real,
            EnvironmentMode::Test => EvidenceOrigin::Simulated {
                hypothesis_id: aak_adapters_sim::HYP_LOT_B_SIM,
            },
        };
        let protection = require_key_protection(&config, unlocked)?;
        let volume_protection = match (config.environment, volume_unlocked) {
            (EnvironmentMode::Production, None) => {
                return Err(OrchestratorError::Workflow("VOLUME_PROTECTION_REQUIRED"));
            }
            (_, keys) => keys,
        };
        let mut store = MountedVolumeAdapter::new(
            config.key_a_dir.clone(),
            Some(config.key_b_dir.clone()),
            config.key_a_id,
            config.free_bytes_available,
            origin,
        )?;
        if let Some(keys) = volume_protection {
            store = store.with_snapshot_key(*keys.k_snapshot());
        }
        let Some((snapshot_revision, body)) = store.latest_snapshot()? else {
            return Err(OrchestratorError::Workflow("NO_MISSION_SNAPSHOT"));
        };
        let dto = SnapshotDto::from_json(&body, config.audit_id, config.key_a_id, config.asset_id)
            .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        let license_key = volume_protection.map(|keys| Zeroizing::new(*keys.k_mac()));
        let snapshot_key = volume_protection.map(|keys| Zeroizing::new(*keys.k_snapshot()));
        let report_key = report_key_for(config.audit_id, config.key_a_id, protection);
        let auth = match protection {
            Some(unlocked) => {
                VolumeAuthSecretAdapter::with_mac(config.key_a_dir.clone(), *unlocked.k_mac())
            }
            None => VolumeAuthSecretAdapter::new(config.key_a_dir.clone()),
        };
        let credentials = auth.inspect_credentials(config.audit_id)?;
        if credentials.director == CredentialPresence::Unknown
            || credentials.auditor == CredentialPresence::Unknown
        {
            return Err(OrchestratorError::Workflow("MISSION_CREDENTIALS_MISSING"));
        }
        let time = time_adapter(&config, volume_protection, protection)?;
        let setup_now = time
            .observe_qualified_time()
            .ok()
            .filter(aak_ports::QualifiedTimestamp::is_usable)
            .map(|value| value.utc_seconds)
            .unwrap_or(1);
        let (signing_authority, trust_store, recipient_identity) =
            signing_setup(&config, setup_now, volume_protection, protection)?;
        #[cfg(feature = "test-harness")]
        let network =
            SimNetworkHostRemediationAdapter::new(config.environment, config.target_os, 0);
        let compiled_actions = aak_ports::ec_qualification::qualified_actions();
        let manifest_matches = dto.ec_qualification_digest
            == Some(aak_ports::ec_qualification::QUALIFICATION_EVIDENCE_DIGEST);
        // Write-once provenance: reopening never rewrites the qualification binding. A later
        // build or host build only changes runtime eligibility, never the recorded digest.
        let qualified_actions = effective_qualified_actions(
            dto.ec_qualification_digest,
            &compiled_actions,
            config.environment,
            host_build_matches_reference(),
            config.target_os != aak_ports::TargetOs::MacOs || macos_helper_path().is_some(),
        );
        let ec_qualification_digest = dto.ec_qualification_digest;
        let remediation_backend = ec_backend(&config, &qualified_actions);
        let real_host = RealHostCollector::detect();
        let phase = phase_from_code(dto.phase)
            .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        let mut auditor_expires_utc_s = if credentials.auditor_expires_utc_s != 0 {
            Some(credentials.auditor_expires_utc_s)
        } else {
            dto.auditor_expires_utc_s
        };
        let stage4 = dto
            .stage4
            .into_state()
            .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        let mut stage5 = dto
            .stage5
            .into_state()
            .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        let stage6_artifacts = dto.stage6.into();
        let host_soa = dto
            .host
            .into_state()
            .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        let mut host_sessions = aak_core::HostSessionRegistry::new();
        let mut h26_declarations = Vec::new();
        let update_checks = Vec::new();
        let mut baseline_deliverables = Vec::new();
        let records_len = dto.records.len();
        for session in dto.host_sessions.clone() {
            let h26 = match (session.h26_declaration.clone(), session.h26_declaration_ref) {
                (Some(declaration), Some(reference)) => Some((
                    declaration,
                    reference
                        .into_artifact()
                        .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?,
                )),
                (None, None) => None,
                _ => return Err(OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT")),
            };
            let deliverable = match session.baseline_deliverable {
                Some(item) => Some(
                    item.into_deliverable()
                        .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?,
                ),
                None => None,
            };
            let review_mask = session.review_mask;
            let slot = session.slot;
            let (record, state, start, len) = session
                .into_parts()
                .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
            host_sessions
                .restore_session(record, state, start, len, records_len)
                .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
            host_sessions
                .restore_review_mask(slot, review_mask)
                .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
            h26_declarations.push(h26);
            baseline_deliverables.push(deliverable);
        }
        if let Some(active) = dto.active_host {
            host_sessions
                .restore_active(active)
                .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        }
        host_sessions
            .validate_lockstep(&host_soa)
            .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        let restored_host_slot = dto
            .active_host
            .or_else(|| host_sessions.sessions().last().map(|session| session.slot))
            .or(dto.host_slot);
        let network_soa = dto
            .network
            .into_state()
            .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        let targets = if dto.target_list.entries.is_empty() {
            TargetList::default()
        } else {
            dto.target_list
                .into_state()
                .map_err(|_| OrchestratorError::Workflow("INVALID_TARGET_LIST"))?
        };
        let mut stage8 = dto
            .stage8
            .into_context()
            .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        if stage8.view().secret_session_active || stage8.view().secret_deadline_mono_ms.is_some() {
            // Secret handles are never persisted; a reopened session must not pretend the buffer
            // is still readable.
            stage8.end_export_secret_session(aak_core::SecretEndReason::Restarted);
        }
        let secret_deadline_mono_ms = stage8.view().secret_deadline_mono_ms;
        let mut records = Vec::with_capacity(dto.records.len());
        for record in dto.records {
            records.push(
                record
                    .into_record()
                    .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?,
            );
        }
        let baseline_deliverable = match dto.baseline_deliverable {
            Some(deliverable) => Some(
                deliverable
                    .into_deliverable()
                    .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?,
            ),
            None => None,
        };
        let h26_declaration = match (dto.h26_declaration, dto.h26_declaration_ref) {
            (Some(declaration), Some(reference)) => Some((
                declaration,
                reference
                    .into_artifact()
                    .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?,
            )),
            (None, None) => None,
            _ => return Err(OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT")),
        };
        let closure_record = if phase == MissionPhase::Closed {
            let Some(body) = store.read_closure_record(config.audit_id, config.asset_id)? else {
                return Err(OrchestratorError::Workflow("CLOSURE_RECORD_MISSING"));
            };
            let record: ClosureRecord = serde_json::from_slice(&body)
                .map_err(|_| OrchestratorError::Workflow("INVALID_CLOSURE_RECORD"))?;
            if record.audit_id != config.audit_id.0 || record.validate().is_err() {
                return Err(OrchestratorError::Workflow("INVALID_CLOSURE_RECORD"));
            }
            if !store.closure_record_is_committed(config.audit_id, &body)? {
                return Err(OrchestratorError::Workflow("CLOSURE_INTEGRITY_MISMATCH"));
            }
            Some(record)
        } else {
            None
        };
        let mut actions = dto.actions;
        for action in &mut actions {
            action.backfill_history();
        }
        let run_id = dto.run_id;
        let next_action_id = actions
            .iter()
            .map(|action| action.action_id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        let last_activity_mono_ms = time.monotonic_ms();
        let mut header = dto
            .header
            .into_header()
            .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
        if header.env_mode != config.environment {
            return Err(OrchestratorError::Workflow("SNAPSHOT_ENVIRONMENT_MISMATCH"));
        }
        if header.audit_id != config.audit_id || header.key_a_id != config.key_a_id {
            return Err(OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"));
        }
        if header.route_stage != phase.stage_number() {
            return Err(OrchestratorError::Workflow("SNAPSHOT_ROUTE_MISMATCH"));
        }
        // The credential record on `Clé A` is authoritative. A snapshot that claims a code is
        // absent while the record still holds it must not grant the pre-code bootstrap path.
        if stage5.director_credential != CredentialPresence::AbsentVerified
            && credentials.director == CredentialPresence::AbsentVerified
        {
            return Err(OrchestratorError::Workflow("SNAPSHOT_CREDENTIAL_MISMATCH"));
        }
        if stage5.auditor_credential != CredentialPresence::AbsentVerified
            && credentials.auditor == CredentialPresence::AbsentVerified
        {
            return Err(OrchestratorError::Workflow("SNAPSHOT_CREDENTIAL_MISMATCH"));
        }
        // A renewal may have committed the authoritative credential record before the snapshot.
        // Reconcile to the record, invalidate the stale D07 binding, and require a fresh renewal
        // instead of dead-ending on a stale epoch.
        if credentials.credential_epoch.0 < stage5.credential_epoch.0
            && stage5.credential_epoch.0 != 0
        {
            return Err(OrchestratorError::Workflow("SNAPSHOT_CREDENTIAL_MISMATCH"));
        }
        let epoch_changed = credentials.credential_epoch.0 > stage5.credential_epoch.0;
        if epoch_changed {
            stage5.credential_epoch = credentials.credential_epoch;
            stage5.auditor_credential = credentials.auditor;
            stage5.handover = HandoverStatus::NotHandled;
            stage5.auditor_entry_bound = None;
            stage5.declarations_completed = false;
            auditor_expires_utc_s = None;
        }
        if stage5.director_credential == CredentialPresence::AbsentVerified
            || matches!(
                credentials.director,
                CredentialPresence::BlockedThreeStrikes | CredentialPresence::ExpiredOrRevoked
            )
        {
            stage5.director_credential = credentials.director;
        }
        if stage5.auditor_credential == CredentialPresence::AbsentVerified
            || matches!(
                credentials.auditor,
                CredentialPresence::BlockedThreeStrikes | CredentialPresence::ExpiredOrRevoked
            )
        {
            stage5.auditor_credential = credentials.auditor;
        }
        stage5.credential_epoch = credentials.credential_epoch;
        header.director_failures = credentials.director_failures;
        header.auditor_failures = credentials.auditor_failures;
        header.credential_epoch = credentials.credential_epoch;
        let activation_ref = match dto.activation_ref {
            Some(reference) => Some(
                reference
                    .into_artifact()
                    .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?,
            ),
            None => None,
        };
        match activation_ref {
            Some(reference) => {
                if sha256_digest(config.envelope_id_expected.as_bytes()) != reference.sha256 {
                    return Err(OrchestratorError::Workflow("ENVELOPE_ID_MISMATCH"));
                }
            }
            None if phase != MissionPhase::Activation => {
                return Err(OrchestratorError::Workflow("MISSION_NOT_ACTIVATED"));
            }
            None => {}
        }
        let bootstrap_resume = matches!(
            phase,
            MissionPhase::Presentation | MissionPhase::Declarations
        ) && stage5.director_credential
            == CredentialPresence::AbsentVerified;
        if bootstrap_resume {
            // Pre-code resume has no code to type: possession of `Clé A` plus the contractual
            // Envelope ID is the bootstrap factor. A stale session lock would be a dead end.
            stage5.inactivity_locked = false;
            header.inactivity_locked = 0;
        }
        let recovery_intent_id = match header.commit_gate() {
            CommitGateState::BlockedUnknown { intent_id } => Some(intent_id),
            _ => store.pending_unknown_intent().map(|_| snapshot_revision.0),
        };
        let recovery_required = recovery_intent_id.is_some();
        if let Some(intent_id) = recovery_intent_id {
            header.set_commit_gate(CommitGateState::BlockedUnknown { intent_id });
        }
        let rules = DeterministicCatalogRulesAdapter::embedded_for_mission(
            config.audit_id,
            1,
            config.asset_id,
        )
        .map_err(|_| OrchestratorError::Workflow("RULESET_INVALID"))?;
        let mut ec_outcomes = Vec::with_capacity(dto.ec_outcomes.len());
        for outcome in dto.ec_outcomes {
            let remediation = aak_ports::EcRemediationId::try_from(outcome.remediation)
                .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
            let status = aak_core::RemediationLifecycleStatus::try_from(outcome.status)
                .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
            ec_outcomes.push(EcOutcome {
                remediation,
                status,
                verified: outcome.verified,
                rolled_back: outcome.rolled_back,
                evidence_sha: outcome.evidence_sha,
            });
        }
        let proposal_was_present = dto.ec_proposal.is_some();
        let ec_proposal = match dto.ec_proposal {
            Some(proposal) => restore_ec_proposal(proposal),
            None => None,
        };
        let proposal_restore_failed = proposal_was_present && ec_proposal.is_none();
        let mut order_state = crate::order::load_order(
            config.root_dir(),
            config.environment == EnvironmentMode::Production,
            config.audit_id.0,
            &config.envelope_id_expected,
            config.key_a_id.0,
        );
        order_state.apply_activation_digest(dto.order_digest_at_activation);
        let qualification_notice = if dto.ec_qualification_digest.is_some() {
            if !manifest_matches {
                Some(
                    "Qualification EC différente de celle de la mission : EC refusées jusqu'à réouverture avec le binaire d'origine."
                        .to_owned(),
                )
            } else if qualified_actions.is_empty() {
                Some(
                    "Qualification EC non applicable sur ce poste (build OS ou helper) : EC refusées."
                        .to_owned(),
                )
            } else {
                None
            }
        } else {
            None
        };
        let mut restoration_notices = vec![
            "Mission ouverte depuis le dernier snapshot vérifié.".into(),
            "Intégrité locale (credentials/journal) : SHA-256 non clé, tamper-evident seulement ; authenticité production non revendiquée (OD-1).".into(),
        ];
        if let Some(notice) = qualification_notice {
            restoration_notices.push(notice);
        }
        if proposal_restore_failed {
            restoration_notices.push("Proposition EC non restaurable : à reformuler.".to_owned());
        }
        let mut restored_interrupted_actor = None;
        if !bootstrap_resume {
            match super::session_lock::read(
                &config.key_a_dir,
                config.audit_id,
                license_key.as_deref(),
                config.environment == EnvironmentMode::Production,
            ) {
                super::session_lock::SessionLockState::Absent => {}
                super::session_lock::SessionLockState::Locked(record) => {
                    header.inactivity_locked = 1;
                    stage5.inactivity_locked = true;
                    restored_interrupted_actor = record.interrupted_authority();
                }
                super::session_lock::SessionLockState::Unverified => {
                    header.inactivity_locked = 1;
                    stage5.inactivity_locked = true;
                    restoration_notices.push(
                        "SESSION_LOCK_UNVERIFIED : verrou persistant illisible, déverrouillage dirigeant requis."
                            .into(),
                    );
                }
            }
        }
        let restored = Self {
            config,
            phase,
            header,
            cancel,
            store,
            auth,
            report_key,
            license_key,
            snapshot_key,
            prepared_publication: None,
            time,
            #[cfg(feature = "test-harness")]
            network,
            real_host,
            rules,
            alfred: StaticAlfredLocalAdapter,
            stage4,
            stage5,
            stage6_artifacts,
            network_soa,
            targets,
            target_file_digest: dto.target_file_digest,
            observed_peers: dto.observed_peers.into_iter().map(Into::into).collect(),
            real_network: RealNetworkAdapter::detect(),
            network_pass: NetworkPassState::Idle,
            network_pass_index: dto.network_pass_index,
            network_pass_started_mono_ms: 0,
            network_done_masks: dto.network_done_masks,
            target_slots: Vec::new(),
            excluded_addresses: dto.excluded_addresses,
            network_findings: dto
                .network_findings
                .into_iter()
                .map(|finding| aak_core::ReportFinding {
                    host_asset_id: Some(finding.asset_id),
                    rule_id: finding.rule_id,
                    control_code: finding.control_code,
                    priority_code: finding.priority_code,
                    covered: finding.covered,
                    unfavorable: finding.unfavorable,
                })
                .collect(),
            network_discovery_done: dto.network_discovery_done,
            safe_paused: dto.safe_paused,
            r20_approvals: dto
                .r20_approvals
                .into_iter()
                .map(|approval| R20ApprovalRecord {
                    approval_id: approval.approval_id,
                    target_ipv4: approval.target_ipv4,
                    scope_version: aak_ports::ScopeVersion(approval.scope_version),
                    created_at_utc_s: approval.created_at_utc_s,
                    consumed_at_utc_s: approval.consumed_at_utc_s,
                })
                .collect(),
            next_r20_approval_id: dto.next_r20_approval_id.max(1),
            ec_backend: remediation_backend,
            ec_qualification_digest,
            host_only_path: dto.host_only_path,
            ec_proposal,
            ec_outcomes,
            pending_backup: dto.pending_backup.map(|pending| PendingBackupB {
                expected_revision: Revision(pending.expected_revision),
                expected_sha256: pending.expected_sha256,
                len_kb: pending.len_kb,
                real: pending.real,
            }),
            host_soa,
            stage8,
            signing_authority,
            trust_store,
            recipient_identity,
            actor: if bootstrap_resume {
                Some(AuthorityContext::BootstrapOnboardingOnly)
            } else {
                None
            },
            director_actor: None,
            director_handle: None,
            last_director_generation: 0,
            auditor_display_handle: None,
            export_handle: None,
            recovery_key_handle: None,
            recovery_key_staged_at: None,
            auth_revision: Revision(dto.auth_revision),
            auditor_expires_utc_s,
            last_activity_mono_ms,
            activation_ref,
            host_slot: restored_host_slot,
            host_sessions,
            parc: dto
                .parc
                .into_parc()
                .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?,
            exclusion_reviews: dto
                .exclusion_reviews
                .into_iter()
                .filter_map(|entry| match entry.review {
                    1 => Some((entry.device_id, ExclusionReview::Keep)),
                    2 => Some((entry.device_id, ExclusionReview::Lift)),
                    _ => None,
                })
                .collect(),
            order: order_state,
            order_digest_at_activation: dto.order_digest_at_activation,
            h26_declarations,
            update_checks,
            baseline_deliverables,
            h26_declaration,
            update_check: None,
            support_status: SupportStatus::Unknown,
            lifecycle_finding: None,
            closure_record,
            run_id,
            records,
            actions,
            next_action_id,
            baseline_deliverable,
            network_plan_approved: dto.network_plan_approved,
            network_plan_digest: dto.network_plan_digest,
            key_removed_notified: false,
            snapshot_pending_unknown: recovery_required,
            interrupted_actor: restored_interrupted_actor,
            secret_deadline_mono_ms,
            notices: restoration_notices,
        };
        restored.validate_restored_actions()?;
        Ok(restored)
    }
    /// Re-validates the restored action plan before it enters a new report digest.
    fn validate_restored_actions(&self) -> Result<(), OrchestratorError> {
        if self.actions.len() > aak_core::MAX_ACTIONS_PER_MISSION {
            return Err(OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"));
        }
        let findings = self.current_findings();
        let mut action_ids = std::collections::BTreeSet::new();
        for action in &self.actions {
            if action.audit_id != self.config.audit_id.0 || !action_ids.insert(action.action_id) {
                return Err(OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"));
            }
            action
                .validate()
                .map_err(|_| OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))?;
            if action
                .finding_rule_ids
                .iter()
                .any(|rule_id| !findings.iter().any(|finding| finding.rule_id == *rule_id))
            {
                return Err(OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"));
            }
            if let Some(host) = action.host_asset_id {
                if !self
                    .host_sessions
                    .sessions()
                    .iter()
                    .any(|session| session.asset_id.0 == host)
                {
                    return Err(OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"));
                }
            }
        }
        Ok(())
    }
    fn host_sessions_dto(&self) -> Vec<crate::snapshot::HostSessionDto> {
        self.host_sessions
            .sessions()
            .iter()
            .map(|session| {
                let state = self
                    .host_sessions
                    .state(session.slot)
                    .unwrap_or(aak_core::HostSessionState::Included);
                let (start, len) = self
                    .host_sessions
                    .record_span(session.slot)
                    .unwrap_or((0, 0));
                let mut dto =
                    crate::snapshot::HostSessionDto::from_parts(session.clone(), state, start, len);
                dto.review_mask = self
                    .host_sessions
                    .reviewed_modules(session.slot)
                    .unwrap_or(0);
                if let Some((declaration, reference)) = self
                    .h26_declarations
                    .get(session.slot as usize)
                    .and_then(|entry| entry.as_ref())
                {
                    dto.h26_declaration = Some(declaration.clone());
                    dto.h26_declaration_ref = Some((*reference).into());
                }
                dto.baseline_deliverable = self
                    .baseline_deliverables
                    .get(session.slot as usize)
                    .and_then(|entry| *entry)
                    .map(Into::into);
                dto.update_check = self
                    .update_checks
                    .get(session.slot as usize)
                    .and_then(|entry| entry.as_ref())
                    .map(|update| crate::snapshot::HostUpdateCheckDto {
                        status: update.status as u8,
                        source: update.source.to_owned(),
                        update_count: u16::try_from(update.count()).unwrap_or(u16::MAX),
                        observation_code: update.observation_code,
                    });
                dto
            })
            .collect()
    }

    /// Captures the current mission state as a secret-free snapshot DTO.
    pub(super) fn snapshot_dto(&self) -> SnapshotDto {
        SnapshotDto {
            schema: crate::snapshot::SNAPSHOT_SCHEMA_VERSION,
            audit_id: self.config.audit_id.0,
            key_a_id: self.config.key_a_id.0,
            asset_id: self.config.asset_id.0,
            run_id: self.run_id,
            header: self.header.into(),
            phase: phase_code(self.phase),
            activation_ref: self.activation_ref.map(Into::into),
            stage4: self.stage4.into(),
            stage5: self.stage5.into(),
            stage6: self.stage6_artifacts.into(),
            stage8: self.stage8.view().into(),
            host: self.host_soa.into(),
            host_sessions: self.host_sessions_dto(),
            active_host: self.host_sessions.active(),
            parc: (&self.parc).into(),
            exclusion_reviews: self
                .exclusion_reviews
                .iter()
                .map(|(device_id, review)| crate::snapshot::ExclusionReviewDto {
                    device_id: *device_id,
                    review: match review {
                        ExclusionReview::Keep => 1,
                        ExclusionReview::Lift => 2,
                    },
                })
                .collect(),
            order_digest_at_activation: self.order_digest_at_activation,
            network: self.network_soa.into(),
            target_list: (&self.targets).into(),
            target_file_digest: self.target_file_digest,
            observed_peers: self
                .observed_peers
                .iter()
                .map(|peer| (*peer).into())
                .collect(),
            network_done_masks: self.network_done_masks.clone(),
            network_pass_index: self.network_pass_index,
            excluded_addresses: self.excluded_addresses.clone(),
            network_findings: self
                .network_findings
                .iter()
                .map(|finding| crate::snapshot::NetworkFindingDto {
                    asset_id: finding.host_asset_id.unwrap_or([0; 16]),
                    rule_id: finding.rule_id,
                    control_code: finding.control_code,
                    priority_code: finding.priority_code,
                    covered: finding.covered,
                    unfavorable: finding.unfavorable,
                })
                .collect(),
            network_discovery_done: self.network_discovery_done,
            safe_paused: self.safe_paused,
            r20_approvals: self
                .r20_approvals
                .iter()
                .map(|approval| crate::snapshot::R20ApprovalDto {
                    approval_id: approval.approval_id,
                    target_ipv4: approval.target_ipv4,
                    scope_version: approval.scope_version.0,
                    created_at_utc_s: approval.created_at_utc_s,
                    consumed_at_utc_s: approval.consumed_at_utc_s,
                })
                .collect(),
            next_r20_approval_id: self.next_r20_approval_id,
            host_only_path: self.host_only_path,
            ec_outcomes: self
                .ec_outcomes
                .iter()
                .map(|outcome| crate::snapshot::EcOutcomeDto {
                    remediation: u8::from(outcome.remediation),
                    status: u8::from(outcome.status),
                    verified: outcome.verified,
                    rolled_back: outcome.rolled_back,
                    evidence_sha: outcome.evidence_sha,
                })
                .collect(),
            ec_proposal: self.ec_proposal.as_ref().map(Into::into),
            ec_qualification_digest: self.ec_qualification_digest,
            pending_backup: self
                .pending_backup
                .map(|pending| crate::snapshot::PendingBackupBDto {
                    expected_revision: pending.expected_revision.0,
                    expected_sha256: pending.expected_sha256,
                    len_kb: pending.len_kb,
                    real: pending.real,
                }),
            records: self.records.iter().map(|record| (*record).into()).collect(),
            baseline_deliverable: self.baseline_deliverable.map(Into::into),
            network_plan_approved: self.network_plan_approved,
            network_plan_digest: self.network_plan_digest,
            auth_revision: self.auth_revision.0,
            auditor_expires_utc_s: self.auditor_expires_utc_s,
            host_slot: self.host_slot,
            h26_declaration: self
                .h26_declaration
                .as_ref()
                .map(|(declaration, _)| declaration.clone()),
            h26_declaration_ref: self
                .h26_declaration
                .as_ref()
                .map(|(_, reference)| (*reference).into()),
            actions: self.actions.clone(),
        }
    }
    /// Persists a verified snapshot after a successful transition.
    pub(super) fn persist_snapshot(&mut self) -> Result<(), OrchestratorError> {
        let dto = self.snapshot_dto();
        let body = dto
            .to_json()
            .map_err(|_| OrchestratorError::Workflow("SNAPSHOT_SERIALIZATION_FAILED"))?;
        let current = self.store.current_revision();
        match self
            .store
            .write_snapshot(self.config.audit_id, current, &body)
        {
            CommitOutcome::Confirmed { .. } | CommitOutcome::AlreadyConfirmed { .. } => Ok(()),
            CommitOutcome::Unknown { .. } | CommitOutcome::Conflict { .. } => {
                Err(OrchestratorError::ReconciliationRequired)
            }
            CommitOutcome::NoEffect { .. } => {
                Err(OrchestratorError::Workflow("SNAPSHOT_NOT_RECORDED"))
            }
        }
    }
}

/// Returns the actions executable at runtime for a persisted qualification binding.
///
/// The persisted digest is write-once provenance. A different compiled manifest, host build, or
/// missing helper only removes runtime eligibility; it never rewrites the recorded digest.
pub(super) fn effective_qualified_actions(
    persisted_digest: Option<[u8; 32]>,
    compiled_actions: &[aak_ports::EcRemediationId],
    environment: EnvironmentMode,
    host_matches: bool,
    helper_available: bool,
) -> Vec<aak_ports::EcRemediationId> {
    if persisted_digest != Some(aak_ports::ec_qualification::QUALIFICATION_EVIDENCE_DIGEST) {
        return Vec::new();
    }
    if environment == EnvironmentMode::Production && (!host_matches || !helper_available) {
        return Vec::new();
    }
    compiled_actions.to_vec()
}

/// Whether the running host matches the reference build compiled into the qualification.
pub(super) fn host_build_matches_reference() -> bool {
    static HOST_BUILD: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    HOST_BUILD.get_or_init(host_os_build).as_deref()
        == Some(aak_ports::ec_qualification::QUALIFICATION_BUILD)
}

/// Reads the running host build (`26B131` on macOS, `26300.9974` on Windows).
fn host_os_build() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("sw_vers")
            .arg("-buildVersion")
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        String::from_utf8(output.stdout)
            .ok()
            .map(|build| build.trim().to_owned())
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let output = std::process::Command::new("cmd")
            .args(["/C", "ver"])
            .creation_flags(0x0800_0000)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let open = text.find('[')?;
        let rest = &text[open + 1..];
        let close = rest.find(']')?;
        let version = rest[..close].split_whitespace().last()?;
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() < 2 {
            return None;
        }
        Some(format!(
            "{}.{}",
            parts[parts.len() - 2],
            parts[parts.len() - 1]
        ))
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        None
    }
}

/// Returns the bundled macOS helper if it is a regular file that the current app can trust.
///
/// A symlink, a group/other-writable file, or a file owned by neither the app user nor root is
/// refused. This is not a code-signature check; the helper remains a signed-app trust boundary.
pub(super) fn macos_helper_path() -> Option<std::path::PathBuf> {
    let executable = std::env::current_exe().ok()?;
    let path = executable.parent()?.join("aak-ec-helper");
    let metadata = std::fs::symlink_metadata(&path).ok()?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let app_uid = std::fs::metadata(&executable).ok()?.uid();
        if metadata.uid() != 0 && metadata.uid() != app_uid {
            return None;
        }
        if metadata.mode() & 0o022 != 0 {
            return None;
        }
    }
    Some(path)
}

/// Selects the remediation backend: simulated by default in `TEST`, real macOS or Windows
/// lab adapters only when `CollectorMode::Real` is explicit.
fn ec_backend(
    config: &MissionConfig,
    qualified_actions: &[aak_ports::EcRemediationId],
) -> Box<dyn RemediationPort + Send> {
    let simulated =
        config.environment == EnvironmentMode::Test && config.collector_mode != CollectorMode::Real;
    if simulated {
        #[cfg(feature = "test-harness")]
        return Box::new(SimNetworkHostRemediationAdapter::new(
            config.environment,
            config.target_os,
            0,
        ));
    }
    if config.target_os == aak_ports::TargetOs::MacOs {
        if config.environment == EnvironmentMode::Test {
            Box::new(
                RealMacRemediationAdapter::lab_unqualified()
                    .with_environment(EnvironmentMode::Test),
            )
        } else if !qualified_actions.is_empty() {
            let adapter = RealMacRemediationAdapter::qualified(qualified_actions.iter().copied())
                .with_environment(EnvironmentMode::Production);
            match macos_helper_path() {
                Some(path) => Box::new(adapter.with_helper_path(path)),
                None => Box::new(
                    RealMacRemediationAdapter::for_os(config.target_os)
                        .with_environment(EnvironmentMode::Production),
                ),
            }
        } else {
            Box::new(
                RealMacRemediationAdapter::for_os(config.target_os)
                    .with_environment(EnvironmentMode::Production),
            )
        }
    } else if config.environment == EnvironmentMode::Test {
        Box::new(RealRemediationAdapter::lab_unqualified().with_environment(EnvironmentMode::Test))
    } else if !qualified_actions.is_empty() {
        Box::new(
            RealRemediationAdapter::qualified(qualified_actions.iter().copied())
                .with_environment(EnvironmentMode::Production),
        )
    } else {
        Box::new(
            RealRemediationAdapter::for_os(config.target_os)
                .with_environment(EnvironmentMode::Production),
        )
    }
}

/// Rejects simulated backends in `PRODUCTION`; real backends are the production path.
fn validate_network_mode(config: &MissionConfig) -> Result<(), OrchestratorError> {
    if config.network_mode == NetworkMode::Simulated
        && config.environment == EnvironmentMode::Production
    {
        return Err(OrchestratorError::Workflow(
            "NETWORK_SIMULATED_IN_PRODUCTION",
        ));
    }
    if config.collector_mode == CollectorMode::Simulated
        && config.environment == EnvironmentMode::Production
    {
        return Err(OrchestratorError::Workflow(
            "COLLECTORS_SIMULATED_IN_PRODUCTION",
        ));
    }
    Ok(())
}
fn signing_setup(
    config: &MissionConfig,
    now_utc_s: u64,
    primary: Option<&aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
    legacy: Option<&aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
) -> Result<(Box<dyn SigningAuthority>, TrustStore, RecipientIdentity), OrchestratorError> {
    if config.environment == EnvironmentMode::Test {
        let seed = sha256_digest(&[config.audit_id.0.as_slice(), b"export-signing-test"].concat());
        let authority = SoftwareTestSigningAuthority::new(&seed, now_utc_s.max(1), 1);
        let identity = authority.identity().map_err(map_trust_error)?.clone();
        let mut trust_store = TrustStore::new();
        trust_store
            .install_anchor(TrustAnchor::from_identity(&identity), now_utc_s.max(1))
            .map_err(map_trust_error)?;
        let recipient_fingerprint =
            sha256_digest(&[config.audit_id.0.as_slice(), b"export-recipient-test"].concat());
        let recipient = RecipientIdentity {
            fingerprint: recipient_fingerprint,
            role: RecipientRole::ExternalAuditor,
            binding_proof_ref: "TEST-INDEPENDENT-CHANNEL".into(),
            bound_at_utc_s: now_utc_s,
            channel: BindingChannel::IndependentVerified,
            status: RecipientStatus::Active,
        };
        Ok((Box::new(authority), trust_store, recipient))
    } else {
        let primary = primary.ok_or(OrchestratorError::Workflow("KEY_PROTECTION_REQUIRED"))?;
        let seed = aak_adapters_sim::OrganizationKeyVault::new(config.root_dir())
            .load_or_create_with_fallback(primary, legacy)
            .map_err(|_| OrchestratorError::Workflow("ORG_SIGNING_KEY_UNAVAILABLE"))?;
        let authority = SoftwareOrganizationSigningAuthority::new(&seed, now_utc_s.max(1), 1);
        let identity = authority.identity().map_err(map_trust_error)?.clone();
        let mut trust_store = TrustStore::new();
        trust_store
            .install_anchor(TrustAnchor::from_identity(&identity), now_utc_s.max(1))
            .map_err(map_trust_error)?;
        let recipient = RecipientIdentity {
            fingerprint: [0u8; 32],
            role: RecipientRole::ExternalAuditor,
            binding_proof_ref: String::new(),
            bound_at_utc_s: 0,
            channel: BindingChannel::ImportedFile,
            status: RecipientStatus::Revoked,
        };
        Ok((Box::new(authority), trust_store, recipient))
    }
}
fn require_key_protection<'a>(
    config: &MissionConfig,
    unlocked: Option<&'a aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
) -> Result<Option<&'a aak_adapters_sim::key_a_protection::UnlockedKeyProtection>, OrchestratorError>
{
    match (config.environment, unlocked) {
        (EnvironmentMode::Production, None) => {
            Err(OrchestratorError::Workflow("KEY_PROTECTION_REQUIRED"))
        }
        (_, unlocked) => Ok(unlocked),
    }
}

fn time_adapter(
    config: &MissionConfig,
    primary: Option<&aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
    legacy: Option<&aak_adapters_sim::key_a_protection::UnlockedKeyProtection>,
) -> Result<RuntimeTimeAdapter, OrchestratorError> {
    if config.environment == EnvironmentMode::Test {
        Ok(RuntimeTimeAdapter::Test(SimTimePolicyAdapter::new(
            EnvironmentMode::Test,
            1_700_000_000,
        )))
    } else {
        let primary = primary.ok_or(OrchestratorError::Workflow("KEY_PROTECTION_REQUIRED"))?;
        PlatformTimeAdapter::new_protected(
            config.root_dir().to_path_buf(),
            EnvironmentMode::Production,
            primary,
            legacy,
        )
        .map(RuntimeTimeAdapter::Platform)
        .map_err(Into::into)
    }
}

pub(super) fn ec_target_to_dto(target: &aak_ports::EcTargetParams) -> crate::snapshot::EcTargetDto {
    use aak_ports::EcTargetParams;
    let mut dto = crate::snapshot::EcTargetDto {
        kind: target.kind(),
        profile: None,
        sid: None,
        rule_name: None,
        account: None,
        timeout_s: None,
        package_ref: None,
        package_path: None,
        package_sha256: None,
        verify_kind: None,
        verify_value: None,
        signer: None,
        volume_ref: None,
        account_name: None,
        share_name: None,
        service: None,
        protocol: None,
        policy: None,
        browser: None,
        browser_profile: None,
        extension_id: None,
        target_ref: None,
        backup_path: None,
        target_version: None,
    };
    match target {
        EcTargetParams::FirewallProfile { profile } => dto.profile = Some(*profile as u8),
        EcTargetParams::DefenderRealtime
        | EcTargetParams::RdpDisable
        | EcTargetParams::MacOsFirewall
        | EcTargetParams::MacOsGuestAccount
        | EcTargetParams::MacOsRemoteManagement
        | EcTargetParams::UpnpHost => {}
        EcTargetParams::GuestAccount { sid } => dto.sid = Some(sid.clone()),
        EcTargetParams::InboundRule { rule_name } => dto.rule_name = Some(rule_name.clone()),
        EcTargetParams::SessionLock { account, timeout_s } => {
            dto.account = Some(account.clone());
            dto.timeout_s = Some(*timeout_s);
        }
        EcTargetParams::UpdatePackage {
            package_ref,
            package_path,
            package_sha256,
            target_version,
            verify_kind,
            verify_value,
            signer,
        }
        | EcTargetParams::AvPackage {
            package_ref,
            package_path,
            package_sha256,
            target_version,
            verify_kind,
            verify_value,
            signer,
        } => {
            dto.package_ref = Some(package_ref.clone());
            dto.package_path = Some(package_path.clone());
            dto.package_sha256 = Some(aak_ports::hex_encode(package_sha256));
            dto.target_version = Some(target_version.clone());
            dto.verify_kind = Some(*verify_kind as u8);
            dto.verify_value = Some(verify_value.clone());
            dto.signer = Some(signer.clone());
        }
        EcTargetParams::DiskEncryption { volume_ref } => {
            dto.volume_ref = Some(volume_ref.clone());
        }
        EcTargetParams::LocalAdminAccount { account_name } => {
            dto.account_name = Some(account_name.clone());
        }
        EcTargetParams::SmbShare { share_name } => dto.share_name = Some(share_name.clone()),
        EcTargetParams::ExposedService { service } => dto.service = Some(*service as u8),
        EcTargetParams::DiscoveryProtocol { protocol } => dto.protocol = Some(*protocol as u8),
        EcTargetParams::UsbPolicy { policy } => dto.policy = Some(*policy as u8),
        EcTargetParams::BrowserExtension {
            browser,
            profile,
            extension_id,
        } => {
            dto.browser = Some(*browser as u8);
            dto.browser_profile = Some(profile.clone());
            dto.extension_id = Some(extension_id.clone());
        }
        EcTargetParams::BackupJob {
            target_ref,
            target_path,
        } => {
            dto.target_ref = Some(target_ref.clone());
            dto.backup_path = Some(target_path.clone());
        }
    }
    dto
}

fn package_fields_from_dto(
    dto: &crate::snapshot::EcTargetDto,
) -> Option<(
    String,
    [u8; 32],
    String,
    aak_ports::EcPackageVerifyKind,
    String,
    String,
)> {
    use aak_ports::EcPackageVerifyKind;
    let package_path = dto.package_path.clone()?;
    let sha = aak_ports::hex_decode(dto.package_sha256.as_deref()?).ok()?;
    let package_sha256: [u8; 32] = sha.try_into().ok()?;
    let target_version = dto.target_version.clone()?;
    let verify_kind = match dto.verify_kind? {
        1 => EcPackageVerifyKind::KbInstalled,
        2 => EcPackageVerifyKind::ServiceRunning,
        3 => EcPackageVerifyKind::PkgReceipt,
        4 => EcPackageVerifyKind::ProcessRunning,
        _ => return None,
    };
    let verify_value = dto.verify_value.clone()?;
    let signer = dto.signer.clone()?;
    Some((
        package_path,
        package_sha256,
        target_version,
        verify_kind,
        verify_value,
        signer,
    ))
}

pub(super) fn ec_target_from_dto(
    dto: &crate::snapshot::EcTargetDto,
) -> Option<aak_ports::EcTargetParams> {
    use aak_ports::{
        BrowserId, DiscoveryProtocolId, EcTargetParams, ExposedServiceId, FirewallProfileId,
        UsbPolicyId,
    };
    let target = match dto.kind {
        1 => EcTargetParams::FirewallProfile {
            profile: match dto.profile? {
                1 => FirewallProfileId::Domain,
                2 => FirewallProfileId::Private,
                3 => FirewallProfileId::Public,
                _ => return None,
            },
        },
        2 => EcTargetParams::DefenderRealtime,
        3 => EcTargetParams::GuestAccount {
            sid: dto.sid.clone()?,
        },
        4 => EcTargetParams::InboundRule {
            rule_name: dto.rule_name.clone()?,
        },
        5 => EcTargetParams::SessionLock {
            account: dto.account.clone()?,
            timeout_s: dto.timeout_s?,
        },
        6 => EcTargetParams::RdpDisable,
        7 => EcTargetParams::MacOsFirewall,
        8 => EcTargetParams::MacOsGuestAccount,
        9 => EcTargetParams::MacOsRemoteManagement,
        10 => {
            let (package_path, package_sha256, target_version, verify_kind, verify_value, signer) =
                package_fields_from_dto(dto)?;
            EcTargetParams::UpdatePackage {
                package_ref: dto.package_ref.clone()?,
                package_path,
                package_sha256,
                target_version,
                verify_kind,
                verify_value,
                signer,
            }
        }
        11 => EcTargetParams::DiskEncryption {
            volume_ref: dto.volume_ref.clone()?,
        },
        12 => EcTargetParams::LocalAdminAccount {
            account_name: dto.account_name.clone()?,
        },
        13 => EcTargetParams::SmbShare {
            share_name: dto.share_name.clone()?,
        },
        14 => EcTargetParams::ExposedService {
            service: match dto.service? {
                1 => ExposedServiceId::SmbV1,
                2 => ExposedServiceId::Telnet,
                3 => ExposedServiceId::Ftp,
                4 => ExposedServiceId::Vnc,
                5 => ExposedServiceId::Snmp,
                6 => ExposedServiceId::Rtsp,
                7 => ExposedServiceId::Printing,
                _ => return None,
            },
        },
        15 => EcTargetParams::DiscoveryProtocol {
            protocol: match dto.protocol? {
                1 => DiscoveryProtocolId::Llmnr,
                2 => DiscoveryProtocolId::NbtNs,
                3 => DiscoveryProtocolId::Mdns,
                4 => DiscoveryProtocolId::SmbSigning,
                _ => return None,
            },
        },
        16 => EcTargetParams::UpnpHost,
        17 => EcTargetParams::UsbPolicy {
            policy: match dto.policy? {
                1 => UsbPolicyId::Block,
                2 => UsbPolicyId::ReadOnly,
                _ => return None,
            },
        },
        18 => EcTargetParams::BrowserExtension {
            browser: match dto.browser? {
                1 => BrowserId::Chrome,
                2 => BrowserId::Edge,
                3 => BrowserId::Firefox,
                _ => return None,
            },
            profile: dto.browser_profile.clone()?,
            extension_id: dto.extension_id.clone()?,
        },
        19 => EcTargetParams::BackupJob {
            target_ref: dto.target_ref.clone()?,
            target_path: dto.backup_path.clone()?,
        },
        20 => {
            let (package_path, package_sha256, target_version, verify_kind, verify_value, signer) =
                package_fields_from_dto(dto)?;
            EcTargetParams::AvPackage {
                package_ref: dto.package_ref.clone()?,
                package_path,
                package_sha256,
                target_version,
                verify_kind,
                verify_value,
                signer,
            }
        }
        _ => return None,
    };
    target.is_valid().then_some(target)
}

impl From<&EcProposal> for crate::snapshot::EcProposalDto {
    fn from(proposal: &EcProposal) -> Self {
        Self {
            remediation: u8::from(proposal.remediation),
            target: ec_target_to_dto(&proposal.target),
            before_digest: proposal.before_digest,
            before_raw: proposal.before_raw.clone(),
            approval_id: proposal.approval_id,
            approved: proposal.approved,
            consumed: proposal.consumed,
            applied: proposal.applied,
        }
    }
}

fn restore_ec_proposal(dto: crate::snapshot::EcProposalDto) -> Option<EcProposal> {
    const MAX_BEFORE_RAW_BYTES: usize = 4 * 1024;
    if dto.before_raw.is_empty()
        || dto.before_raw.len() > MAX_BEFORE_RAW_BYTES
        || sha256_digest(&dto.before_raw) != dto.before_digest
    {
        return None;
    }
    let remediation = aak_ports::EcRemediationId::try_from(dto.remediation).ok()?;
    let target = ec_target_from_dto(&dto.target)?;
    if !remediation.accepts_target_kind(target.kind()) {
        return None;
    }
    // Package and backup targets are resolved from the mission catalogues at proposal time.
    // A restored path/digest must not be trusted; the operator re-proposes.
    if matches!(
        target,
        aak_ports::EcTargetParams::UpdatePackage { .. }
            | aak_ports::EcTargetParams::AvPackage { .. }
            | aak_ports::EcTargetParams::BackupJob { .. }
    ) {
        return None;
    }
    // A restored proposal never reuses a pre-restart approval; a new pre-state read and a new
    // single-use approval are mandatory. An applied proposal stays consumed so it cannot re-execute.
    Some(EcProposal {
        remediation,
        target,
        before_digest: dto.before_digest,
        before_raw: dto.before_raw,
        approval_id: dto.approval_id,
        approved: false,
        consumed: dto.applied,
        applied: dto.applied,
        restored_from_snapshot: true,
        policy_conflict_attested: false,
        policy_conflict_source: None,
        policy_conflict_digest: None,
    })
}
