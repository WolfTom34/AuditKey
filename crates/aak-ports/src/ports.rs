//! Shared bounded port traits for storage, authentication, time, policy, rules, and Alfred.

use crate::*;

// ============================================================================
// The 10 Bounded Port Traits (Lot A Shared Interfaces)
// ============================================================================

/// 1. `DEP-KEY`: Presence, binding, and free-capacity check for volumes `Clé A` and `Clé B`.
pub trait KeyPort {
    /// Checks whether `Clé A` is present, bound to the mission, and integrity-verified.
    ///
    /// # Errors
    /// Returns [`PortError::KeyAAbsentOrInvalid`] if `Clé A` is missing or fails verification.
    fn poll_key_a_status(&self) -> Result<KeyAStatus, PortError>;

    /// Checks whether client backup volume `Clé B` is present and writable (Stage 8 §12).
    ///
    /// # Errors
    /// Returns [`PortError::KeyBAbsentOrInvalid`] if `Clé B` is unavailable.
    fn poll_key_b_status(&self) -> Result<KeyBStatus, PortError>;

    /// Verifies that `Clé A` has at least `required_bytes` of free space before writing.
    ///
    /// # Errors
    /// Returns [`PortError`] if `Clé A` cannot be queried.
    fn check_key_a_free_bytes(&self, required_bytes: u64) -> Result<CapacityCheck, PortError>;
}

/// 2. `DEP-STORE` / `RECOVERY`: Conditional transactional persistence on `Clé A` and backup on `Clé B`.
pub trait StoreRecoveryPort {
    /// Commits a state/artifact mutation at `expected_rev + 1` with readback verification.
    fn commit_artifact(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        kind: ArtifactKind,
        origin: EvidenceOrigin,
        payload_sha256: [u8; 32],
        len_kb: u16,
    ) -> CommitOutcome<ArtifactRef>;

    /// Reconciles an indeterminate write (`COMMIT_UNKNOWN`) without automatic replay.
    ///
    /// # Errors
    /// Returns [`PortError`] if `Clé A` is unreachable during reconciliation.
    fn reconcile_unknown_intent(
        &mut self,
        audit_id: AuditId,
        intent_id: u64,
    ) -> Result<ReconciliationReport, PortError>;

    /// Writes a Stage 8 deliverable package and performs mandatory readback verification (`PUBLISHED_VERIFIED`).
    fn publish_and_verify_deliverable(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        plan_digest: [u8; 32],
        package_sha256: [u8; 32],
        len_kb: u16,
    ) -> CommitOutcome<ArtifactRef>;

    /// Executes and verifies `Backup B` on the client key `Clé B` (without any export remittance secret).
    fn execute_and_verify_backup_b(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        backup_sha256: [u8; 32],
        len_kb: u16,
    ) -> CommitOutcome<ArtifactRef>;
}

/// 3. `AUTH` / `SECRET_UI`: Protected verifiers, 3-strike persistent lockout, 72h auditor code, 60s secret.
pub trait AuthSecretPort {
    /// Reads the authoritative presence and failure counters of Director and Auditor credentials.
    ///
    /// # Errors
    /// Returns [`PortError`] if the credential store on `Clé A` cannot be read.
    fn inspect_credentials(&self, audit_id: AuditId) -> Result<CodePresenceSummary, PortError>;

    /// Creates the initial Director code (`D04`) if and only if its state is `AbsentVerified`.
    fn create_director_code(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        secret: SecretHandle,
    ) -> CommitOutcome<()>;

    /// Verifies the Director code (`D05`, `D06`, 10m inactivity unlock, Stage 8 report validation).
    fn verify_director_code(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        secret: SecretHandle,
    ) -> CommitOutcome<AuthVerification>;

    /// Generates or renews the 72-hour Auditor code (`D06`), invalidating any prior epoch.
    fn issue_auditor_code_72h(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        director_secret: SecretHandle,
        issued_at_utc_s: u64,
    ) -> CommitOutcome<AuditorCodeIssuance>;

    /// Verifies the Auditor code (`D07`, Stage 6, Stage 7, Stage 8) against the 72-hour window.
    fn verify_auditor_code(
        &mut self,
        audit_id: AuditId,
        expected_rev: Revision,
        secret: SecretHandle,
        scope_bound: ScopeVersion,
        now_utc_s: u64,
    ) -> CommitOutcome<AuthVerification>;

    /// Opens a 60-second non-serializable export secret reveal session (Stage 8 §10).
    ///
    /// # Errors
    /// Returns [`PortError`] if the deliverable was not `PUBLISHED_VERIFIED` or session is unauthorized.
    fn open_export_secret_session_60s(
        &mut self,
        published_ref: ArtifactRef,
        now_mono_ms: u64,
    ) -> Result<EphemeralSecretSession, PortError>;

    /// Masks and zeroizes all active secret buffers immediately (on `KEY_REMOVED`, lock, or 60s expiry).
    fn mask_and_zeroize_all_secrets(&mut self);
}

/// 4. `DEP-TIME`: Qualified offline timestamp and monotonic clock.
pub trait TimePort {
    /// Monotonic milliseconds elapsed since launch (used for 10m inactivity and 60s secret reveal).
    fn monotonic_ms(&self) -> u64;

    /// Returns a qualified UTC timestamp with source and uncertainty bounds (`RC-A-01-H1` or Lab).
    ///
    /// # Errors
    /// Returns [`PortError`] if no time source is available or clock rollback is detected.
    fn observe_qualified_time(&self) -> Result<QualifiedTimestamp, PortError>;
}

/// 5. `POLICY`: Open points and environment mode resolution without silent invention.
pub trait PolicyPort {
    /// Current execution environment (`Production` vs `Test`).
    fn environment_mode(&self) -> EnvironmentMode;

    /// Checks whether an open parameter is resolved in production or backed by a named test hypothesis.
    fn evaluate_param(&self, param: PolicyParamId) -> PolicyEvaluation<u64>;
}

/// 6. `CATALOG` / `RULES`: Deterministic versioned rules engine (`AAK_Moteur_de_Regles` interface).
pub trait CatalogRulesPort {
    /// Version identifier of the deterministic rules catalog.
    fn rules_catalog_version(&self) -> u32;

    /// Evaluates a collected host control output (`H01`–`H26`) into a [`DeterministicFinding`].
    fn evaluate_host_control(
        &self,
        control: HostControlId,
        os: TargetOs,
        output: &BoundedCollectorOutput,
    ) -> DeterministicFinding;

    /// Evaluates a collected network control output (`R01`–`R24`) into a [`DeterministicFinding`].
    fn evaluate_network_control(
        &self,
        control: NetControlId,
        output: &BoundedCollectorOutput,
    ) -> DeterministicFinding;
}

/// 10. `ALFRED_LOCAL`: Offline static pedagogical explanations (zero shell, zero network, zero secrets).
pub trait AlfredLocalPort {
    /// Returns the approved explanation block for a stage/section and accompaniment mode.
    ///
    /// # Errors
    /// Returns [`PortError::CapabilityUnavailable`] if `content_id` is not in the approved catalog.
    fn explain_section(
        &self,
        content_id: &str,
        mode: AccompanimentMode,
    ) -> Result<ApprovedPedagogicalBlock, PortError>;

    /// Returns the dedicated "Aide Alfred" explanation for a critical finding before decision (`HST05`).
    ///
    /// # Errors
    /// Returns [`PortError::CapabilityUnavailable`] if `finding_code` has no approved help block.
    fn explain_critical_finding(
        &self,
        finding_code: u16,
        mode: AccompanimentMode,
    ) -> Result<ApprovedPedagogicalBlock, PortError>;
}
