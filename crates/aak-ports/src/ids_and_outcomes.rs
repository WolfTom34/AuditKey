//! Fixed-size Data-Oriented Design (DOD) identifiers, handles, transactional outcomes,
//! authority contexts, and open-points registry for Alliance Audit Key (AAK).
//!
//! Layout guarantees:
//! - [`SecretHandle`] is `#[repr(C)]` and exactly 16 bytes (8-byte aligned).
//! - [`ArtifactRef`] (aliased as [`EvidenceRef`]) is `#[repr(C)]` and exactly 40 bytes (8-byte aligned).

use core::fmt;

/// Unique 128-bit mission identifier (`audit_id` across Stages 3 to 8).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct AuditId(pub [u8; 16]);

/// Unique 128-bit identifier for the operational hardware/volume key `A` (`operational_key_A_id`).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct OperationalKeyAId(pub [u8; 16]);

/// Alias for [`OperationalKeyAId`] used in `PLAN.md` and stage headers.
pub type KeyId = OperationalKeyAId;

/// Unique 128-bit internal identifier for an audited or observed asset (`asset_id`).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct AssetId(pub [u8; 16]);

/// Monotonically increasing state revision counter on `Clé A` (`verified_revision`).
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Revision(pub u64);

impl Revision {
    /// Returns the next sequential revision using checked arithmetic.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}

/// Version identifier of the declared perimeter (`scope_version`).
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct ScopeVersion(pub u32);

/// Generation counter for the 72-hour auditor delegation (`credential_epoch`).
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct CredentialEpoch(pub u32);

/// Named test hypothesis identifier when running in [`EnvironmentMode::Test`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct HypothesisId(pub &'static str);

/// Execution environment mode (Stage 3 invariant 10 & Note de cadrage §6).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnvironmentMode {
    /// Production mode: rejects any [`EvidenceOrigin::Simulated`] or unresolved policy parameter.
    Production = 0,
    /// Test / laboratory mode: permits explicit [`EvidenceOrigin::Simulated`] with mandatory tagging.
    Test = 1,
}

/// Provenance tag attached to every control result, observation, and persisted artifact.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EvidenceOrigin {
    /// Collected or verified by a real underlying component.
    Real,
    /// Produced by an explicit `TEST` double under a named test hypothesis.
    Simulated {
        /// Identifier of the laboratory hypothesis backing this simulated evidence.
        hypothesis_id: HypothesisId,
    },
}

impl EvidenceOrigin {
    /// Checks whether this evidence origin is permitted in the given [`EnvironmentMode`].
    #[must_use]
    pub const fn is_allowed_in(self, mode: EnvironmentMode) -> bool {
        match (mode, self) {
            (EnvironmentMode::Production, Self::Simulated { .. }) => false,
            (EnvironmentMode::Production, Self::Real) | (EnvironmentMode::Test, _) => true,
        }
    }
}

/// Compact 1-byte origin tag stored inside fixed-layout [`ArtifactRef`] headers.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OriginTag {
    /// Real component provenance.
    Real = 0,
    /// Simulated (`TEST`) double provenance.
    Simulated = 1,
}

/// Kind of cold artifact referenced on `Clé A` or `Clé B`.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArtifactKind {
    /// Mission state checkpoint or stage snapshot.
    StateSnapshot = 1,
    /// Network discovery or control observation (`NET*` / `R01..R24`).
    NetworkEvidence = 2,
    /// Host baseline or post-remediation evidence (`H01..H26`).
    HostEvidence = 3,
    /// Intermediate Phase 1 report or Stage 8 working/validated report draft.
    ReportProjection = 4,
    /// Published deliverable bundle (PDF/JSON/Archive) or `Backup B` manifest.
    DeliverablePackage = 5,
    /// Stage 3 activation record (not a parseable mission snapshot).
    ActivationRecord = 6,
    /// Attributed H26 restore-test declaration (no verdict, no measured restore).
    Declaration = 7,
    /// Signed V1 closure record with gate results and reserves.
    ClosureRecord = 8,
}

/// Compact 40-byte cold-storage descriptor (`#[repr(C)]`, 8-byte aligned).
///
/// Layout: `sha256` (32 B) + `revision` (4 B) + `len_kb` (2 B) + `origin_tag` (1 B) + `kind` (1 B) = 40 B.
#[repr(C, align(8))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArtifactRef {
    /// SHA-256 digest of the canonical cold payload on `Clé A`.
    pub sha256: [u8; 32],
    /// State revision at which this artifact was committed (`u32` saturating/checked).
    pub revision: u32,
    /// Payload size in kibibytes (rounded up, bounded).
    pub len_kb: u16,
    /// Compact provenance tag (`Real` vs `Simulated`).
    pub origin_tag: OriginTag,
    /// Discriminant of the referenced cold object.
    pub kind: ArtifactKind,
}

/// Alias used by Stage 6, 7, and 8 pseudocodes for persisted evidence references.
pub type EvidenceRef = ArtifactRef;

/// Generational opaque token (`16 bytes`, `#[repr(C)]`) representing a secret in `SECRET_UI`.
///
/// Raw PINs, codes, and export secrets never enter `aak-core`, logs, or Alfred's context.
#[repr(C, align(8))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SecretHandle {
    /// Index into the fixed 4-slot secret slab inside `AuthSecretPort`.
    pub slot: u32,
    /// Monotonic generation counter preventing use-after-zeroize.
    pub generation: u32,
    /// Secret category (`1 = DirectorCode`, `2 = AuditorCode`, `3 = ExportSecret60s`).
    pub kind: u8,
    /// Target role bound to this handle (`1 = Director`, `2 = Auditor`).
    pub role_tag: u8,
    /// Explicit zero padding to 16 bytes.
    pub pad: [u8; 6],
}

/// Reason why a transactional write returned [`CommitOutcome::Unknown`].
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnknownCommitReason {
    /// `Clé A` was removed or became unreachable after the intent record was written.
    KeyRemovedMidWrite = 1,
    /// Readback verification after `fsync` failed or mismatched the expected SHA-256 digest.
    ReadbackVerificationFailed = 2,
    /// Fault injected deliberately by the laboratory incident console.
    InjectedLabFault = 3,
}

/// Nature of a commit whose outcome is still uncertain (`ReconcileStep8` §11).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UncertainOperationKind {
    /// Consolidated draft commit on `Clé A`.
    DraftCommit = 1,
    /// Director validation commit on `Clé A`.
    ValidationCommit = 2,
    /// Single-use approval commit on `Clé A`.
    ApprovalCommit = 3,
    /// `Backup B` commit on `Clé B`.
    BackupCommit = 4,
    /// Mission closure commit on `Clé A`.
    ClosureCommit = 5,
    /// Deliverable publication to the external destination.
    ExportPublication = 6,
}

/// Identity and nature of an operation awaiting explicit reconciliation.
///
/// Invariant: this value is cleared only after a proven resolution (committed-record
/// readback or read-only destination inspection), never by assumption.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PendingUncertainty {
    /// Identifier of the unconfirmed intent (`CommitOutcome::Unknown::intent_id`).
    pub intent_id: u64,
    /// Kind of operation that produced the uncertainty.
    pub kind: UncertainOperationKind,
}

/// Unified transactional persistence outcome across Stages 3 to 8 (`COMMIT_REQUIRED`).
///
/// Invariant: [`CommitOutcome::Unknown`] is neither success nor absence of effect; it blocks
/// all subsequent mutations until explicit reconciliation via `StoreRecoveryPort::reconcile_unknown_intent`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommitOutcome<T> {
    /// Mutation durable and verified by readback at `new_revision`.
    Confirmed {
        /// New authoritative state revision on `Clé A`.
        new_revision: Revision,
        /// Verified payload or receipt.
        value: T,
    },
    /// Idempotent request already committed at `revision` (no duplicate side effect).
    AlreadyConfirmed {
        /// Existing authoritative revision.
        revision: Revision,
        /// Existing verified payload or receipt.
        value: T,
    },
    /// Precondition or guard rejected the write cleanly before any side effect occurred.
    NoEffect {
        /// Unchanged revision on `Clé A`.
        current_revision: Revision,
    },
    /// Write outcome is indeterminate; workflow must halt for reconciliation without auto-replay.
    Unknown {
        /// Identifier of the unconfirmed intent record on `Clé A`.
        intent_id: u64,
        /// Cause of the indeterminate write outcome.
        reason: UnknownCommitReason,
    },
    /// Concurrent or stale revision mismatch detected prior to mutation.
    Conflict {
        /// Revision expected by the caller.
        expected: Revision,
        /// Authoritative revision found on `Clé A`.
        actual: Revision,
    },
}

impl<T> CommitOutcome<T> {
    /// Returns `true` if the commit requires mandatory reconciliation before any further write.
    #[must_use]
    pub const fn requires_reconciliation(&self) -> bool {
        matches!(self, Self::Unknown { .. } | Self::Conflict { .. })
    }
}

/// Global commit gate state enforced before any state mutation or active execution.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CommitGateState {
    /// Normal operation: commits and bounded operations are permitted.
    #[default]
    Ready,
    /// Halted due to an unconfirmed write (`COMMIT_UNKNOWN`); requires reconciliation.
    BlockedUnknown {
        /// Pending intent identifier awaiting reconciliation.
        intent_id: u64,
    },
    /// Halted because `Clé A` was removed or lost; no host fallback copy is permitted.
    HaltedKeyRemoved,
}

/// Active authority context of the current session (Stages 3 to 8).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AuthorityContext {
    /// No active session.
    #[default]
    None,
    /// Limited pre-code bootstrap authority (allowed only in Stages 3, 4, and Stage 5 `D01..D04`).
    BootstrapOnboardingOnly,
    /// Authenticated Director session (`D05`, `D06`, session unlock, Stage 8 final validation; zero scan rights).
    Director {
        /// Revision at which the Director authenticated.
        auth_revision: Revision,
    },
    /// Authenticated Auditor session bound to a specific delegation epoch and scope version.
    Auditor {
        /// Active 72-hour delegation epoch.
        epoch: CredentialEpoch,
        /// Exact scope version bound at auditor entry confirmation (`D07`).
        scope_bound: ScopeVersion,
    },
}

impl AuthorityContext {
    /// Stable role code used by report actions (`1 = Auditor`, `2 = Director`).
    #[must_use]
    pub const fn role_code(self) -> Option<u8> {
        match self {
            Self::Auditor { .. } => Some(1),
            Self::Director { .. } => Some(2),
            Self::None | Self::BootstrapOnboardingOnly => None,
        }
    }

    /// Stable role label for externally delivered reports.
    #[must_use]
    pub const fn role_label(code: u8) -> &'static str {
        match code {
            1 => "AUDITOR",
            2 => "DIRECTOR",
            _ => "rôle non attribué",
        }
    }
}

/// Open business/technical parameters from the corpus (`Q-012`, `Q-019`, `OPEN-*`, `O08`, `O05`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum PolicyParamId {
    /// `Q-012`: Hardware secure element `RC-A-01` and autonomous clock `H1`.
    Q012SecureHardwareComponent = 1,
    /// `Q-019`: Power-loss-resilient transactional storage protocol on `Clé A`.
    Q019FlashPowerLossJournal = 2,
    /// `OPEN-BOOTSTRAP`: Pre-code bootstrap decryption factors and pre-code inactivity resume.
    OpenBootstrapPreCodeContract = 3,
    /// `OPEN-72H`: Exact start anchor of the 72-hour auditor credential validity window.
    Open72hExpirationStartAnchor = 4,
    /// `OPEN-DELIVERY`: Delivery/re-display channel for auditor code and 60s export secret.
    OpenDeliverySeparateChannel = 5,
    /// Stage 6 degraded `HOST_ONLY` fallback authorization when network phase is blocked.
    OpenHostOnlyFallbackPolicy = 6,
    /// Stage 6 `O08`: `NOM-PC-V1` length bounds and character normalization rules.
    O08NomPcV1Normalization = 7,
    /// Stage 7 `O05`: Exact predicate for host status `Complet` vs `À terminer`.
    O05HostCompletenessProfile = 8,
    /// Bounded collector timeout and output byte limits.
    CollectorExecutionBudgets = 9,
    /// Stage 8: calendar conversion of the 12-month report retention window.
    OpenRetention12MonthsCalendar = 10,
    /// Stage 6: network coverage profile `O09` used by Phase 1 coverage.
    OpenNetworkCoverageProfileO09 = 11,
    /// Stage 5: minimum length/strength policy for the Director code.
    OpenDirectorCodeMinimumLength = 12,
}

impl fmt::Display for PolicyParamId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = match self {
            Self::Q012SecureHardwareComponent => "Q-012",
            Self::Q019FlashPowerLossJournal => "Q-019",
            Self::OpenBootstrapPreCodeContract => "OPEN-BOOTSTRAP",
            Self::Open72hExpirationStartAnchor => "OPEN-72H",
            Self::OpenDeliverySeparateChannel => "OPEN-DELIVERY",
            Self::OpenHostOnlyFallbackPolicy => "OPEN-HOST-ONLY",
            Self::O08NomPcV1Normalization => "E6-O08",
            Self::O05HostCompletenessProfile => "E7-O05",
            Self::CollectorExecutionBudgets => "EXEC-BUDGETS",
            Self::OpenRetention12MonthsCalendar => "OPEN-RETENTION-12M",
            Self::OpenNetworkCoverageProfileO09 => "OPEN-NET-COVERAGE-O09",
            Self::OpenDirectorCodeMinimumLength => "OPEN-DIRECTOR-CODE-LENGTH",
        };
        f.write_str(code)
    }
}

/// Outcome of resolving a policy parameter through [`super::PolicyPort`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PolicyEvaluation<T> {
    /// Parameter is officially resolved for production use.
    ProductionResolved(T),
    /// Parameter is provided by a named laboratory test hypothesis (valid only in `Test` mode).
    TestHypothesis {
        /// Identifier of the named test hypothesis.
        hypothesis_id: HypothesisId,
        /// Hypothesis value used for the feasibility demonstration.
        value: T,
    },
    /// Parameter is unresolved; the dependent operation must remain blocked in production.
    PolicyUnresolved {
        /// Identifier of the blocking open parameter.
        param: PolicyParamId,
    },
}

impl<T: Copy> PolicyEvaluation<T> {
    /// Extracts the usable value for the given [`EnvironmentMode`], or returns the blocking [`PolicyParamId`].
    ///
    /// # Errors
    /// Returns `Err(param)` if the parameter is unresolved or if a test hypothesis is used in `Production`.
    pub const fn require_for_mode(
        self,
        mode: EnvironmentMode,
        param: PolicyParamId,
    ) -> Result<(T, EvidenceOrigin), PolicyParamId> {
        match (mode, self) {
            (_, Self::ProductionResolved(v)) => Ok((v, EvidenceOrigin::Real)),
            (
                EnvironmentMode::Test,
                Self::TestHypothesis {
                    hypothesis_id,
                    value,
                },
            ) => Ok((value, EvidenceOrigin::Simulated { hypothesis_id })),
            (EnvironmentMode::Production, Self::TestHypothesis { .. })
            | (_, Self::PolicyUnresolved { .. }) => Err(param),
        }
    }
}
