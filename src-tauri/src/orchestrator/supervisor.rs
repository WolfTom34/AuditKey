//! Supervisor ticks, key removal, inactivity, and laboratory incidents.

use super::*;

impl MissionOrchestrator {
    /// Returns a clone of the shared cancellation token.
    #[must_use]
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }

    /// Cooperative checkpoint for long bounded operations.
    ///
    /// Runs the supervisor tick without releasing the orchestrator lock, then converts any
    /// preemption signal into a typed cancellation. Long operations call this before each pair,
    /// control, or socket iteration.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] with [`PortError::CancelledBySupervisor`] when the token
    /// was cancelled or the supervisor requests a safe stop.
    pub fn supervisor_checkpoint(&mut self) -> Result<(), OrchestratorError> {
        if self.cancel.is_cancelled() {
            return Err(OrchestratorError::Port(PortError::CancelledBySupervisor));
        }
        match self.supervisor_tick_now() {
            SupervisorSignal::None | SupervisorSignal::SecretMasked => Ok(()),
            _ => {
                self.cancel.cancel();
                Err(OrchestratorError::Port(PortError::CancelledBySupervisor))
            }
        }
    }

    /// Supervisor tick using the orchestrator's own clocks.
    ///
    /// UTC is only used for delegation expiry; if the qualified clock is unavailable, expiry is
    /// skipped rather than guessed.
    pub fn supervisor_tick_now(&mut self) -> SupervisorSignal {
        let now_mono_ms = self.time.monotonic_ms();
        let now_utc_s = self
            .time
            .observe_qualified_time()
            .ok()
            .filter(aak_ports::QualifiedTimestamp::is_usable)
            .map(|value| value.utc_seconds)
            .unwrap_or(u64::MAX);
        self.supervisor_tick(now_mono_ms, now_utc_s)
    }
    /// Supervisor tick: key presence, 60-second secret, 72-hour delegation, 10-minute lock.
    ///
    /// This method is idempotent and never launches a new operation.
    pub fn supervisor_tick(&mut self, now_mono_ms: u64, now_utc_s: u64) -> SupervisorSignal {
        let key_ok = self
            .store
            .poll_key_a_status()
            .map(|status| status.integrity_verified)
            .unwrap_or(false);
        if !key_ok {
            if self.key_removed_notified {
                return SupervisorSignal::None;
            }
            self.actor = None;
            self.director_actor = None;
            self.mask_secrets_and_forget_handles(aak_core::SecretEndReason::KeyRemoved);
            self.zeroize_report_key();
            self.header
                .set_commit_gate(aak_ports::CommitGateState::HaltedKeyRemoved);
            self.notices
                .push("KEY_REMOVED : opérations arrêtées, secrets masqués.".into());
            self.cancel.cancel();
            self.key_removed_notified = true;
            return SupervisorSignal::KeyARemoved;
        }
        match self.stage8.tick_secret(now_mono_ms) {
            aak_core::SecretTick::Masked => {
                self.secret_deadline_mono_ms = None;
                self.notices
                    .push("Secret masqué après 60 s ; la session de remise reste active.".into());
                return SupervisorSignal::SecretMasked;
            }
            aak_core::SecretTick::Ended(reason) => {
                let _ = self.auth.slab.zeroize_slot(3);
                self.export_handle = None;
                self.secret_deadline_mono_ms = None;
                self.notices.push(format!(
                    "Session de secret terminée ({reason:?}) ; buffer détruit."
                ));
                return SupervisorSignal::SecretMasked;
            }
            aak_core::SecretTick::None => {}
        }
        if let (Some(AuthorityContext::Auditor { .. }), Some(expires)) =
            (self.actor, self.auditor_expires_utc_s)
        {
            if now_utc_s >= expires {
                self.actor = None;
                self.director_actor = None;
                self.mask_secrets_and_forget_handles(aak_core::SecretEndReason::RoleChanged);
                self.notices
                    .push("Code auditeur expiré (72 h) : session terminée.".into());
                self.cancel.cancel();
                return SupervisorSignal::AuditorExpired;
            }
        }
        if self.header.inactivity_locked == 0
            && now_mono_ms.saturating_sub(self.last_activity_mono_ms) >= 600_000
        {
            self.header.inactivity_locked = 1;
            self.stage5.inactivity_locked = true;
            self.interrupted_actor = self.actor;
            let locked_at = if now_utc_s == u64::MAX { 0 } else { now_utc_s };
            if super::session_lock::write(
                &self.config.key_a_dir,
                self.config.audit_id,
                self.stage5.credential_epoch,
                locked_at,
                self.interrupted_actor,
                self.license_key.as_deref(),
                self.config.environment == EnvironmentMode::Production,
            )
            .is_err()
            {
                self.notices
                    .push("SESSION_LOCK_PERSIST_FAILED : verrou non enregistré.".into());
            }
            self.mask_secrets_and_forget_handles(aak_core::SecretEndReason::SessionLocked);
            self.notices
                .push("Verrou d'inactivité 10 min : session verrouillée.".into());
            self.cancel.cancel();
            return SupervisorSignal::InactivityLocked;
        }
        SupervisorSignal::None
    }
    /// Applies a laboratory incident.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Workflow`] if the incident is not applicable.
    #[cfg(feature = "test-harness")]
    pub fn inject_lab_incident(
        &mut self,
        incident: LabIncidentKind,
    ) -> Result<UiProjection, OrchestratorError> {
        if self.config.environment != EnvironmentMode::Test {
            return Err(OrchestratorError::Workflow("LAB_INCIDENTS_TEST_ONLY"));
        }
        self.notices.clear();
        match incident {
            LabIncidentKind::KeyRemoved => {
                self.store.incidents.key_removed = true;
                self.auth.key_removed = true;
                self.mask_secrets_and_forget_handles(aak_core::SecretEndReason::KeyRemoved);
                self.key_removed_notified = false;
                self.actor = None;
                self.director_actor = None;
                self.header
                    .set_commit_gate(aak_ports::CommitGateState::HaltedKeyRemoved);
                self.notices
                    .push("KEY_REMOVED : arrêt sûr, aucun repli hôte.".into());
            }
            LabIncidentKind::CommitUnknown => {
                self.store.incidents.force_next_commit_unknown = true;
                self.notices
                    .push("COMMIT_UNKNOWN armé pour la prochaine écriture.".into());
            }
            LabIncidentKind::Inactivity10m => {
                self.time.inject_inactivity_10m();
                self.interrupted_actor = self.actor;
                self.mask_secrets_and_forget_handles(aak_core::SecretEndReason::SessionLocked);
                self.stage5.inactivity_locked = true;
                self.header.inactivity_locked = 1;
                self.notices
                    .push("INACTIVITY_10M : session verrouillée.".into());
            }
            LabIncidentKind::NetworkRefused => {
                self.network.network_refused = true;
                self.notices
                    .push("NETWORK_REFUSED : découverte bloquée.".into());
            }
            LabIncidentKind::ElevationRefused => {
                self.network.elevation_refused = true;
                self.notices
                    .push("ELEVATION_REFUSED : élévation refusée.".into());
            }
            LabIncidentKind::BackupBFailed => {
                self.store.incidents.backup_b_failed = true;
                self.notices
                    .push("BACKUP_B_FAILED : sauvegarde B en échec.".into());
            }
        }
        Ok(self.projection())
    }
    fn mask_secrets_and_forget_handles(&mut self, reason: aak_core::SecretEndReason) {
        self.auth.mask_and_zeroize_all_secrets();
        self.director_handle = None;
        self.director_actor = None;
        self.auditor_display_handle = None;
        self.export_handle = None;
        self.secret_deadline_mono_ms = None;
        self.stage8.end_export_secret_session(reason);
    }
}
