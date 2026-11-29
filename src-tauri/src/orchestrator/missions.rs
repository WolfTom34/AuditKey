//! Multi-mission purge authorization.
//!
//! Deletion is split in two steps so the command layer can drop the volume lock before removing
//! the mission directory:
//! 1. the orchestrator verifies Director authentication, anchored time, and confinement, then
//!    returns a signed-by-digest `DeletionPlan`;
//! 2. the command removes only the mission directory, verifies absence, writes the
//!    `DeletionRecord` outside that directory, and marks the registry entry `PURGED`.

use super::*;

impl MissionOrchestrator {
    /// Authorizes a purge plan for the current mission directory after Director/time checks.
    ///
    /// # Errors
    /// Returns [`OrchestratorError`] if the plan is not approved, time is unavailable, the
    /// Director code is invalid, or the mission directory is not confined under `aak/missions`.
    pub fn authorize_purge(
        &mut self,
        director_secret: SecretHandle,
        confirmed: bool,
    ) -> Result<aak_core::DeletionPlan, OrchestratorError> {
        if !confirmed {
            return Err(OrchestratorError::Workflow("PURGE_PLAN_NOT_APPROVED"));
        }
        let now_utc_s = self.now_utc()?;
        let _authority = self.verify_director_secret(director_secret)?;
        let mission_dir = self.config.key_a_dir.clone();
        let confined_root = self.config.root_dir().join("aak").join("missions");
        if !mission_dir.starts_with(&confined_root) {
            return Err(OrchestratorError::Workflow("PURGE_CONFINEMENT_VIOLATION"));
        }
        let plan = aak_core::DeletionPlan {
            campaign_id: self.config.audit_id.0,
            created_at_utc_s: now_utc_s,
            includes_experimentation_data: true,
            acceptance_evidence_exception: false,
            locations: vec![aak_core::DeletionLocation {
                support: "KEY_A".into(),
                path: mission_dir.to_string_lossy().into_owned(),
                sha256: None,
                size_bytes: None,
                controlled: true,
            }],
        };
        plan.validate()
            .map_err(|error| OrchestratorError::Workflow(error.code()))?;
        Ok(plan)
    }
}
