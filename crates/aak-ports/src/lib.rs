//! `aak-ports` — Lot A common contracts and the 10 bounded port traits for Alliance Audit Key.
//!
//! All stages (3 to 8) share a single mission identity, transactional commit contract
//! ([`CommitOutcome`]), and strict separation of powers:
//! - **Alfred** ([`AlfredLocalPort`]) explains from static approved local content only.
//! - **Deterministic Rules** ([`CatalogRulesPort`]) qualify evidence into findings and priorities.
//! - **Authorized Actors** ([`AuthorityContext`]) confirm actions via typed UI events.
//! - **Bounded Components** ([`NetworkPort`], [`HostCollectorPort`], [`RemediationPort`]) execute
//!   under explicit budgets and cancellation tokens.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod capability;
pub mod crypto;
pub mod ids_and_outcomes;
pub mod origin;

pub use capability::{
    is_qualification_proof, CapabilityFunction, CapabilityManifestError, FunctionCapabilityEntry,
    FunctionCapabilityManifest, TargetArch, TargetOsVersion, HYP_BACKUP_SIMULATED,
    HYP_EC_SIMULATED, HYP_NETWORK_SIMULATED,
};
pub use crypto::sha256_digest;
pub use origin::{EventOrigin, OriginTaggedEvent, OriginViolation};

pub use ids_and_outcomes::{
    ArtifactKind, ArtifactRef, AssetId, AuditId, AuthorityContext, CommitGateState, CommitOutcome,
    CredentialEpoch, EnvironmentMode, EvidenceOrigin, EvidenceRef, HypothesisId, KeyId,
    OperationalKeyAId, OriginTag, PendingUncertainty, PolicyEvaluation, PolicyParamId, Revision,
    ScopeVersion, SecretHandle, UncertainOperationKind, UnknownCommitReason,
};

mod host_controls;
mod network;
mod ports;
mod remediation;

pub use host_controls::*;
pub use network::*;
pub use ports::*;
pub use remediation::*;

/// Target operating system for the first real slice (Windows & macOS per ADR/AGENTS.md).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetOs {
    /// Apple macOS (`darwin`).
    MacOs = 1,
    /// Microsoft Windows (`windows`).
    Windows = 2,
    /// Other/unsupported OS (explicitly marked `Unavailable` or `SpecifiedNotDelivered`).
    Other = 3,
}

/// Capability delivery & qualification status per function and OS (Note de cadrage §6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CapabilitySupport {
    /// Implemented and tested on the identified target configuration.
    AvailableVerified,
    /// Specified in the catalog (`supported_v1`) but not yet delivered in this build.
    SpecifiedNotDelivered,
    /// Implemented and executable, but not yet verified on the identified reference configuration.
    ImplementedUntested,
    /// Executed through an identified `TEST` double; never presented as real/available.
    SimulatedTestOnly,
    /// Declarative evidence supplied by an authorized actor, with no measurement or verdict.
    Declared,
    /// Unavailable on the current host or configuration (keeps control in denominator).
    Unavailable {
        /// Diagnostic reason code.
        reason_code: u16,
    },
    /// Justified non-applicability (e.g. `H15` UAC on macOS); excluded from Stage 8 denominator.
    NotApplicableWithReason {
        /// Justification reason code.
        reason_code: u16,
    },
}

/// Feasibility manifest classification for the Lot F reception report (Note de cadrage §6 & §10).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FunctionFeasibilityStatus {
    /// Specified in the corpus only.
    Specified,
    /// Executed through an identified `TEST` double.
    Simulated {
        /// Hypothesis backing the simulation.
        hypothesis_id: HypothesisId,
    },
    /// Implemented in code but not yet verified on target hardware/OS.
    ImplementedUntested,
    /// Supported by an attributed declaration, without a measurement or verdict.
    Declared,
    /// Tested and verified on the reference configuration.
    TestedOnIdentifiedConfig,
    /// Unavailable on the current environment.
    Unavailable {
        /// Diagnostic reason code.
        reason_code: u16,
    },
    /// Justified non-applicability (e.g. `H15` UAC on macOS), excluded from the denominator.
    NotApplicableWithReason {
        /// Justification reason code.
        reason_code: u16,
    },
    /// Blocked awaiting product/security arbitration of an open point.
    Blocked {
        /// Open point blocking real activation.
        policy_param: PolicyParamId,
    },
}

impl FunctionFeasibilityStatus {
    /// Converts a function-level status into the host-matrix vocabulary when that conversion is
    /// unambiguous. Simulation and open-point blocking have no lossless host-matrix equivalent.
    #[must_use]
    pub const fn to_support(self) -> Option<CapabilitySupport> {
        match self {
            Self::Specified => Some(CapabilitySupport::SpecifiedNotDelivered),
            Self::ImplementedUntested => Some(CapabilitySupport::ImplementedUntested),
            Self::Declared => Some(CapabilitySupport::Declared),
            Self::TestedOnIdentifiedConfig => Some(CapabilitySupport::AvailableVerified),
            Self::Unavailable { reason_code } => {
                Some(CapabilitySupport::Unavailable { reason_code })
            }
            Self::NotApplicableWithReason { reason_code } => {
                Some(CapabilitySupport::NotApplicableWithReason { reason_code })
            }
            Self::Simulated { .. } => Some(CapabilitySupport::SimulatedTestOnly),
            Self::Blocked { .. } => None,
        }
    }
}

/// Typed error returned by bounded port operations.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PortError {
    /// Operational key `A` is absent, unmounted, or its binding check failed.
    KeyAAbsentOrInvalid,
    /// Client backup support `B` is absent or unsuitable.
    KeyBAbsentOrInvalid,
    /// Requested capability is not delivered or unavailable (`reason_code`).
    CapabilityUnavailable(u16),
    /// Operation exceeded its time or byte budget and was safely stopped.
    BudgetExceeded,
    /// Operation was preempted by a supervisor cancellation signal (e.g. `KEY_REMOVED`).
    CancelledBySupervisor,
    /// Open policy parameter is unresolved in production mode.
    PolicyUnresolved(PolicyParamId),
    /// Storage or integrity verification error on `Clé A` or `Clé B`.
    IntegrityOrStorageFailure,
    /// Invalid or expired [`SecretHandle`] passed to `AuthSecretPort`.
    InvalidSecretHandle,
}

/// Execution budget enforced on every collector, network probe, or remediation adapter.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ExecutionBudget {
    /// Maximum wall-clock execution duration in milliseconds.
    pub timeout_ms: u32,
    /// Maximum raw output size in bytes before safe truncation/rejection.
    pub max_output_bytes: u32,
}

/// Cooperative cancellation token shared with the supervisor.
///
/// Clones share the same atomic flag, so the supervisor can preempt a long operation without
/// taking the orchestrator mutex. Operations poll [`Self::is_cancelled`] at bounded checkpoints.
#[derive(Clone, Debug, Default)]
pub struct CancelToken {
    cancelled: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl CancelToken {
    /// Creates an un-cancelled token.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an already cancelled token (tests and supervisor preemption).
    #[must_use]
    pub fn cancelled() -> Self {
        let token = Self::default();
        token.cancel();
        token
    }

    /// Sets the shared cancellation flag.
    pub fn cancel(&self) {
        self.cancelled
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// Clears the shared cancellation flag after a controlled unlock/resume.
    pub fn reset(&self) {
        self.cancelled
            .store(false, std::sync::atomic::Ordering::SeqCst);
    }

    /// Returns whether cancellation was requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// Presence and integrity status of operational volume `Clé A`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyAStatus {
    /// Mounted key identifier read from the volume manifest.
    pub key_a_id: OperationalKeyAId,
    /// Whether application and bundle integrity checks passed.
    pub integrity_verified: bool,
    /// Provenance of the key recognition (`Real` hardware vs `Simulated` mounted volume).
    pub origin: EvidenceOrigin,
}

/// Presence status of client backup support `Clé B` (Stage 8 §12).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyBStatus {
    /// Whether a writable, distinct backup volume `B` is mounted.
    pub present_and_writable: bool,
    /// Provenance of the backup volume detection.
    pub origin: EvidenceOrigin,
}

/// Free space check on `Clé A` prior to adding evidence or generating deliverables.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CapacityCheck {
    /// Enough free bytes exist on `Clé A`.
    Sufficient,
    /// Insufficient space; never auto-delete or truncate valid evidence.
    Insufficient {
        /// Currently available bytes on `Clé A`.
        available: u64,
        /// Required bytes for the operation.
        required: u64,
    },
}

/// Reconciliation outcome after an interrupted write (`COMMIT_UNKNOWN`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReconciliationReport {
    /// Intent was never committed; state remains cleanly at `verified_revision`.
    ResolvedNoEffect {
        /// Authoritative revision verified on `Clé A`.
        verified_revision: Revision,
    },
    /// Intent had completed on disk and its SHA-256 digest matches; advanced to `verified_revision`.
    ResolvedCommitted {
        /// Authoritative revision verified on `Clé A`.
        verified_revision: Revision,
        /// Recovered artifact reference.
        artifact_ref: ArtifactRef,
    },
    /// Underlying files are inconsistent; mission must remain blocked for operator review.
    InconsistentBlocked,
}

/// State of the Director and Auditor credentials on `Clé A` (Stage 3 & Stage 5).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CredentialPresence {
    /// Verified absence (never created yet).
    AbsentVerified,
    /// Present and usable.
    PresentVerified,
    /// Blocked after 3 consecutive authentication failures (persisted across restarts).
    BlockedThreeStrikes,
    /// Expired or revoked (applies to 72-hour auditor credential).
    ExpiredOrRevoked,
    /// Indeterminate state (never treated as `AbsentVerified`).
    Unknown,
}

/// Summary of credential states on `Clé A`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodePresenceSummary {
    /// Director credential status.
    pub director: CredentialPresence,
    /// Auditor credential status.
    pub auditor: CredentialPresence,
    /// Current auditor delegation epoch.
    pub credential_epoch: CredentialEpoch,
    /// Consecutive failure count for the Director code (`0..=3`).
    pub director_failures: u8,
    /// Consecutive failure count for the Auditor code (`0..=3`).
    pub auditor_failures: u8,
    /// Auditor credential expiry in UTC seconds (`0` until the first successful D07).
    pub auditor_expires_utc_s: u64,
}

/// Outcome of verifying a Director or Auditor code via [`AuthSecretPort`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AuthVerification {
    /// Code matched; failure counter was reset to 0 and persisted before returning.
    Authenticated {
        /// Granted authority context.
        authority: AuthorityContext,
    },
    /// Code mismatched; persisted failure counter incremented (`remaining_attempts` in `0..=2`).
    Rejected {
        /// Attempts remaining before persistent lockout.
        remaining_attempts: u8,
    },
    /// Credential is now or was already locked after 3 consecutive failures.
    LockedThreeStrikes,
    /// Auditor credential is expired (72h window elapsed) or revoked by a newer epoch.
    ExpiredOrRevoked,
}

/// Metadata returned when issuing or renewing a 72-hour auditor code (`D06`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AuditorCodeIssuance {
    /// Newly activated delegation epoch (invalidates any previous auditor code).
    pub new_epoch: CredentialEpoch,
    /// Opaque handle allowing `SECRET_UI` to display/remit the code without exposing it to Alfred.
    pub display_handle: SecretHandle,
    /// Expiration timestamp in UTC seconds, or `0` while the 72-hour window has not started.
    ///
    /// The window starts on the first successful D07 authentication and is never extended by
    /// login, unlock, or handover.
    pub expires_at_utc_s: u64,
}

/// Ephemeral 60-second secret session for Stage 8 external deliverable remittance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EphemeralSecretSession {
    /// Opaque handle to the non-serializable export secret buffer.
    pub secret_handle: SecretHandle,
    /// Monotonic deadline (`now_mono_ms + 60_000`) at which the secret is automatically masked.
    pub mask_deadline_mono_ms: u64,
}

/// Confidence level of an offline timestamp observation (`DEP-TIME` / `RC-A-01-H1`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimeConfidence {
    /// Hardware authenticated time (`RC-A-01-H1` `VALID`) — historical, never required.
    AuthenticatedHardware = 1,
    /// Laboratory / host system clock tagged with explicit test provenance.
    LabSystemClock = 2,
    /// Degraded or uncertain clock (legacy; not accepted for production decisions).
    Uncertain = 3,
    /// Local UTC anchored on `A` with `K_time` continuity/anti-rollback.
    LocalAnchored = 4,
    /// No usable anchored time source; `TIME_REQUIRED` operations must be refused.
    Unavailable = 5,
}

impl QualifiedTimestamp {
    /// Returns whether the timestamp may feed a `TIME_REQUIRED` production decision.
    #[must_use]
    pub fn is_usable(&self) -> bool {
        matches!(
            self.confidence,
            TimeConfidence::LocalAnchored
                | TimeConfidence::LabSystemClock
                | TimeConfidence::AuthenticatedHardware
        )
    }
}

/// Qualified offline timestamp returned by [`TimePort`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct QualifiedTimestamp {
    /// UTC timestamp in seconds.
    pub utc_seconds: u64,
    /// Bounded uncertainty in milliseconds (`uncertainty_ms`).
    pub uncertainty_ms: u32,
    /// Confidence classification.
    pub confidence: TimeConfidence,
    /// Provenance (`Real` vs `Simulated`).
    pub origin: EvidenceOrigin,
}

/// Accompaniment mode selected in Stage 4 (`S06`) and used by Alfred across Stages 4 to 8.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AccompanimentMode {
    /// No mode confirmed yet (`NONE`).
    #[default]
    None = 0,
    /// "Guide-moi pas à pas" (`PAS_A_PAS`).
    PasAPas = 1,
    /// "Je veux comprendre" (`COMPRENDRE`).
    Comprendre = 2,
    /// "Donne-moi les détails" (`DETAILS`).
    Details = 3,
}

/// Bounded output returned by a read-only host collector or network probe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BoundedCollectorOutput {
    /// Persisted evidence reference on `Clé A`.
    pub evidence_ref: EvidenceRef,
    /// Capability support status observed during collection.
    pub support: CapabilitySupport,
    /// Whether the collected data is complete (`Valid`), `Partial`, or `Unknown`.
    pub quality: DataQuality,
    /// Provenance of the collection (`Real` vs `Simulated`).
    pub origin: EvidenceOrigin,
    /// Normalized numeric or boolean observation code consumed by [`CatalogRulesPort`].
    pub observation_code: u32,
}

/// Data quality axis (separate from execution status and compliance conclusion).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DataQuality {
    /// Sufficient evidence for a precise deterministic conclusion.
    Valid = 1,
    /// Partial evidence (only counts as covered if sufficient for the specific rule).
    Partial = 2,
    /// Insufficient or ambiguous evidence (stays in denominator as uncovered).
    Unknown = 3,
}

/// Deterministic qualification result produced by [`CatalogRulesPort`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeterministicFinding {
    /// Deterministic rule code identifier.
    pub finding_code: u16,
    /// Whether the evidence is sufficient to count the `(host, control)` pair as covered.
    pub is_covered: bool,
    /// Whether the finding is unfavorable (non-compliant / vulnerable).
    pub is_unfavorable: bool,
    /// Calculated priority (`None` if no priority policy is defined for this condition).
    pub priority: Option<FindingPriority>,
    /// Whether the finding requires a license purchase (flagged `Important`, no repair during audit).
    pub requires_license_purchase: bool,
}

/// Finding priority derived strictly from versioned rules (never invented by Alfred).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum FindingPriority {
    /// Critical finding (triggers the "Aide Alfred" button before decision in Stage 7).
    Critique = 1,
    /// Important finding (includes OS/AV updates requiring license purchase).
    Importante = 2,
    /// Moderate / improvement finding.
    Moderee = 3,
}

/// Minimal local host identity read in `HST01` and Stage 6.3 physical confirmation tool.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LocalHostIdentity {
    /// Hash of the observed OS hostname.
    pub hostname_hash: u64,
    /// Hash of the hardware serial / UUID.
    pub hardware_id_hash: u64,
    /// Active non-virtual, non-VPN network interface MAC address (6 bytes).
    pub active_mac: [u8; 6],
    /// Active IPv4 address in network byte order.
    pub active_ipv4: [u8; 4],
    /// Active interface name bytes (ASCII, zero-padded; empty when unknown).
    pub active_interface: [u8; 16],
    /// Number of valid bytes in `active_interface`.
    pub active_interface_len: u8,
    /// Detected operating system family.
    pub os: TargetOs,
    /// Provenance of the identity read.
    pub origin: EvidenceOrigin,
}

/// Approved static pedagogical block returned by [`AlfredLocalPort`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ApprovedPedagogicalBlock {
    /// Content catalog identifier (e.g. `"S01"`, `"D04"`, `"N03"`, `"CRIT-H08"`).
    pub content_id: &'static str,
    /// Accompaniment mode used to select the phrasing.
    pub mode: AccompanimentMode,
    /// Approved French explanation text.
    pub summary_fr: &'static str,
    /// Approved English explanation text.
    pub summary_en: &'static str,
    /// Explicit French limitations reminder (invariant I06: important limits remain visible in all modes).
    pub limits_reminder_fr: &'static str,
    /// Explicit English limitations reminder.
    pub limits_reminder_en: &'static str,
}

/// Parses a MAC address written with `:` or `-` separators.
///
/// Returns `None` for any malformed input; no separator is inferred and no byte is defaulted.
#[must_use]
pub fn parse_mac_address(text: &str) -> Option<[u8; 6]> {
    let mut octets = [0u8; 6];
    let mut count = 0;
    for part in text.split([':', '-']) {
        if part.len() != 2 || count == 6 {
            return None;
        }
        octets[count] = u8::from_str_radix(part, 16).ok()?;
        count += 1;
    }
    (count == 6).then_some(octets)
}

/// Error returned by [`hex_decode`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HexDecodeError {
    /// The input has an odd number of characters.
    OddLength,
    /// The input contains a byte outside `0-9`, `a-f`, or `A-F`.
    InvalidByte(u8),
}

/// Encodes bytes as lowercase hexadecimal.
#[must_use]
pub fn hex_encode(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0F)]));
    }
    out
}

/// Decodes lowercase or uppercase hexadecimal bytes.
///
/// The input is not trimmed; callers that accept surrounding whitespace must trim explicitly.
///
/// # Errors
/// Returns [`HexDecodeError::OddLength`] or [`HexDecodeError::InvalidByte`].
pub fn hex_decode(value: &str) -> Result<Vec<u8>, HexDecodeError> {
    let bytes = value.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err(HexDecodeError::OddLength);
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        out.push((hex_nibble(pair[0])? << 4) | hex_nibble(pair[1])?);
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Result<u8, HexDecodeError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        other => Err(HexDecodeError::InvalidByte(other)),
    }
}

/// Formats a MAC address as lowercase colon-separated octets.
#[must_use]
pub fn format_mac_address(mac: [u8; 6]) -> String {
    let hex = hex_encode(&mac);
    let mut out = String::with_capacity(17);
    for (index, chunk) in hex.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        if index > 0 {
            out.push(':');
        }
        out.push(char::from(chunk[0]));
        out.push(char::from(chunk[1]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn dod_fixed_handle_sizes_and_alignments_match_design() {
        assert_eq!(size_of::<AuditId>(), 16);
        assert_eq!(size_of::<OperationalKeyAId>(), 16);
        assert_eq!(size_of::<AssetId>(), 16);
        assert_eq!(size_of::<Revision>(), 8);
        assert_eq!(size_of::<ScopeVersion>(), 4);
        assert_eq!(size_of::<CredentialEpoch>(), 4);
        assert_eq!(size_of::<SecretHandle>(), 16);
        assert_eq!(align_of::<SecretHandle>(), 8);
        assert_eq!(size_of::<ArtifactRef>(), 40);
        assert_eq!(align_of::<ArtifactRef>(), 8);
        assert_eq!(size_of::<ExecutionBudget>(), 8);
    }

    #[test]
    fn host_modules_follow_the_stage7_h01_h26_mapping() {
        let expected = [
            (HostControlId::H01, HostModule::M01),
            (HostControlId::H04, HostModule::M01),
            (HostControlId::H05, HostModule::M02),
            (HostControlId::H07, HostModule::M02),
            (HostControlId::H08, HostModule::M03),
            (HostControlId::H09, HostModule::M03),
            (HostControlId::H10, HostModule::M04),
            (HostControlId::H15, HostModule::M04),
            (HostControlId::H16, HostModule::M05),
            (HostControlId::H18, HostModule::M05),
            (HostControlId::H19, HostModule::M06),
            (HostControlId::H21, HostModule::M06),
            (HostControlId::H22, HostModule::M07),
            (HostControlId::H24, HostModule::M07),
            (HostControlId::H25, HostModule::M08),
            (HostControlId::H26, HostModule::M08),
        ];
        for (control, module) in expected {
            assert_eq!(HostModule::from_control(control), module);
        }
    }

    #[test]
    fn should_increment_revision_and_return_none_on_u64_max_overflow() {
        assert_eq!(Revision::default(), Revision(0));
        assert_eq!(Revision(0).next(), Some(Revision(1)));
        assert_eq!(Revision(u64::MAX - 1).next(), Some(Revision(u64::MAX)));
        assert_eq!(Revision(u64::MAX).next(), None);
    }

    #[test]
    fn should_format_all_twelve_policy_param_ids_with_canonical_codes() {
        let cases = [
            (PolicyParamId::Q012SecureHardwareComponent, "Q-012"),
            (PolicyParamId::Q019FlashPowerLossJournal, "Q-019"),
            (
                PolicyParamId::OpenBootstrapPreCodeContract,
                "OPEN-BOOTSTRAP",
            ),
            (PolicyParamId::Open72hExpirationStartAnchor, "OPEN-72H"),
            (PolicyParamId::OpenDeliverySeparateChannel, "OPEN-DELIVERY"),
            (PolicyParamId::OpenHostOnlyFallbackPolicy, "OPEN-HOST-ONLY"),
            (PolicyParamId::O08NomPcV1Normalization, "E6-O08"),
            (PolicyParamId::O05HostCompletenessProfile, "E7-O05"),
            (PolicyParamId::CollectorExecutionBudgets, "EXEC-BUDGETS"),
            (
                PolicyParamId::OpenRetention12MonthsCalendar,
                "OPEN-RETENTION-12M",
            ),
            (
                PolicyParamId::OpenNetworkCoverageProfileO09,
                "OPEN-NET-COVERAGE-O09",
            ),
            (
                PolicyParamId::OpenDirectorCodeMinimumLength,
                "OPEN-DIRECTOR-CODE-LENGTH",
            ),
        ];
        for (param, expected_code) in cases {
            assert_eq!(param.to_string(), expected_code);
        }
    }

    #[test]
    fn should_enforce_evidence_origin_and_policy_evaluation_across_all_modes() {
        let hyp_id = HypothesisId("HYP-72H-AT-GEN");
        let sim = EvidenceOrigin::Simulated {
            hypothesis_id: hyp_id,
        };
        let real = EvidenceOrigin::Real;

        assert!(!sim.is_allowed_in(EnvironmentMode::Production));
        assert!(sim.is_allowed_in(EnvironmentMode::Test));
        assert!(real.is_allowed_in(EnvironmentMode::Production));
        assert!(real.is_allowed_in(EnvironmentMode::Test));

        let param = PolicyParamId::Open72hExpirationStartAnchor;
        let prod_val: PolicyEvaluation<u64> = PolicyEvaluation::ProductionResolved(259_200);
        let test_hyp: PolicyEvaluation<u64> = PolicyEvaluation::TestHypothesis {
            hypothesis_id: hyp_id,
            value: 259_200,
        };
        let unresolved: PolicyEvaluation<u64> = PolicyEvaluation::PolicyUnresolved { param };

        assert_eq!(
            prod_val.require_for_mode(EnvironmentMode::Production, param),
            Ok((259_200, EvidenceOrigin::Real))
        );
        assert_eq!(
            prod_val.require_for_mode(EnvironmentMode::Test, param),
            Ok((259_200, EvidenceOrigin::Real))
        );
        assert_eq!(
            test_hyp.require_for_mode(EnvironmentMode::Production, param),
            Err(param)
        );
        assert_eq!(
            test_hyp.require_for_mode(EnvironmentMode::Test, param),
            Ok((259_200, sim))
        );
        assert_eq!(
            unresolved.require_for_mode(EnvironmentMode::Production, param),
            Err(param)
        );
        assert_eq!(
            unresolved.require_for_mode(EnvironmentMode::Test, param),
            Err(param)
        );
    }

    #[test]
    fn should_require_reconciliation_only_for_unknown_and_conflict_outcomes() {
        let confirmed: CommitOutcome<u8> = CommitOutcome::Confirmed {
            new_revision: Revision(1),
            value: 7,
        };
        let already: CommitOutcome<u8> = CommitOutcome::AlreadyConfirmed {
            revision: Revision(1),
            value: 7,
        };
        let no_effect: CommitOutcome<u8> = CommitOutcome::NoEffect {
            current_revision: Revision(1),
        };
        let unknown_key: CommitOutcome<u8> = CommitOutcome::Unknown {
            intent_id: 42,
            reason: UnknownCommitReason::KeyRemovedMidWrite,
        };
        let unknown_readback: CommitOutcome<u8> = CommitOutcome::Unknown {
            intent_id: 43,
            reason: UnknownCommitReason::ReadbackVerificationFailed,
        };
        let unknown_fault: CommitOutcome<u8> = CommitOutcome::Unknown {
            intent_id: 44,
            reason: UnknownCommitReason::InjectedLabFault,
        };
        let conflict: CommitOutcome<u8> = CommitOutcome::Conflict {
            expected: Revision(1),
            actual: Revision(2),
        };

        assert!(!confirmed.requires_reconciliation());
        assert!(!already.requires_reconciliation());
        assert!(!no_effect.requires_reconciliation());
        assert!(unknown_key.requires_reconciliation());
        assert!(unknown_readback.requires_reconciliation());
        assert!(unknown_fault.requires_reconciliation());
        assert!(conflict.requires_reconciliation());
    }

    #[test]
    fn should_cover_exact_bitmasks_for_all_host_network_and_remediation_controls() {
        let all_hosts = [
            HostControlId::H01,
            HostControlId::H02,
            HostControlId::H03,
            HostControlId::H04,
            HostControlId::H05,
            HostControlId::H06,
            HostControlId::H07,
            HostControlId::H08,
            HostControlId::H09,
            HostControlId::H10,
            HostControlId::H11,
            HostControlId::H12,
            HostControlId::H13,
            HostControlId::H14,
            HostControlId::H15,
            HostControlId::H16,
            HostControlId::H17,
            HostControlId::H18,
            HostControlId::H19,
            HostControlId::H20,
            HostControlId::H21,
            HostControlId::H22,
            HostControlId::H23,
            HostControlId::H24,
            HostControlId::H25,
            HostControlId::H26,
        ];
        let host_mask = all_hosts.iter().fold(0u32, |acc, c| acc | c.bit());
        assert_eq!(host_mask, 0x03FF_FFFF);
        assert_eq!(host_mask.count_ones(), 26);

        assert!(NetControlId::new(0).is_none());
        assert!(NetControlId::new(25).is_none());
        assert!(NetControlId::new(u8::MAX).is_none());
        let mut net_mask = 0u32;
        for idx in 1..=24 {
            let ctrl = NetControlId::new(idx);
            assert!(ctrl.is_some());
            if let Some(c) = ctrl {
                net_mask |= c.bit();
            }
        }
        assert_eq!(net_mask, 0x00FF_FFFF);
        assert_eq!(net_mask.count_ones(), 24);

        let all_rems = [
            EcRemediationId::Rem01EnableFirewall,
            EcRemediationId::Rem02EnableRealtimeAv,
            EcRemediationId::Rem03SessionLockTimeout,
            EcRemediationId::Rem04DisableGuestAccount,
            EcRemediationId::Rem05DisableExposedService,
            EcRemediationId::Rem06RestrictInboundRule,
            EcRemediationId::Rem07InstallUpdates,
            EcRemediationId::Rem09DiskEncryption,
            EcRemediationId::Rem11LocalAdminAccount,
            EcRemediationId::Rem12SmbShare,
            EcRemediationId::Rem14ExposedService,
            EcRemediationId::Rem16DiscoveryProtocol,
            EcRemediationId::Rem17UpnpHost,
            EcRemediationId::Rem19UsbPolicy,
            EcRemediationId::Rem20BrowserExtension,
            EcRemediationId::Rem21Backup,
            EcRemediationId::Rem22AvInstall,
            EcRemediationId::Rem23FirmwareUpdate,
        ];
        let rem_mask = all_rems.iter().fold(0u32, |acc, r| acc | r.bit());
        assert_eq!(rem_mask, 0x0003_FFFF);
        assert_eq!(rem_mask.count_ones(), 18);
    }

    #[test]
    fn ec_targets_reject_unsafe_tokens_and_non_guest_sids() {
        assert!(EcTargetParams::FirewallProfile {
            profile: FirewallProfileId::Private
        }
        .is_valid());
        assert!(EcTargetParams::DefenderRealtime.is_valid());
        assert!(EcTargetParams::GuestAccount {
            sid: "S-1-5-21-1-2-3-501".into()
        }
        .is_valid());
        assert!(!EcTargetParams::GuestAccount {
            sid: "S-1-5-21-1-2-3-500".into()
        }
        .is_valid());
        assert!(!EcTargetParams::GuestAccount {
            sid: "S-1-5-21-1-2-3-501 -ErrorAction Stop".into()
        }
        .is_valid());
        assert!(EcTargetParams::InboundRule {
            rule_name: "Pare-feu invite".into()
        }
        .is_valid());
        assert!(!EcTargetParams::InboundRule {
            rule_name: "bad'name".into()
        }
        .is_valid());
        assert!(!EcTargetParams::InboundRule {
            rule_name: "Pare-feu ".into()
        }
        .is_valid());
        assert!(!EcTargetParams::InboundRule {
            rule_name: "   ".into()
        }
        .is_valid());
    }

    #[test]
    fn hex_codec_and_mac_formatter_round_trip() {
        assert_eq!(hex_encode(&[0x00, 0x0f, 0xa5, 0xff]), "000fa5ff");
        assert_eq!(hex_decode("000FA5ff"), Ok(vec![0x00, 0x0f, 0xa5, 0xff]));
        assert_eq!(hex_decode("0"), Err(HexDecodeError::OddLength));
        assert_eq!(hex_decode("0g"), Err(HexDecodeError::InvalidByte(b'g')));
        assert!(hex_decode("").expect("empty").is_empty());
        assert_eq!(
            format_mac_address([0xaa, 0xbb, 0xcc, 0x00, 0x11, 0x22]),
            "aa:bb:cc:00:11:22"
        );
    }

    #[test]
    fn ec_remediation_codes_are_a_total_bijection() {
        for (code, remediation) in [
            (1, EcRemediationId::Rem01EnableFirewall),
            (2, EcRemediationId::Rem02EnableRealtimeAv),
            (3, EcRemediationId::Rem03SessionLockTimeout),
            (4, EcRemediationId::Rem04DisableGuestAccount),
            (5, EcRemediationId::Rem05DisableExposedService),
            (6, EcRemediationId::Rem06RestrictInboundRule),
            (7, EcRemediationId::Rem07InstallUpdates),
            (9, EcRemediationId::Rem09DiskEncryption),
            (11, EcRemediationId::Rem11LocalAdminAccount),
            (12, EcRemediationId::Rem12SmbShare),
            (14, EcRemediationId::Rem14ExposedService),
            (16, EcRemediationId::Rem16DiscoveryProtocol),
            (17, EcRemediationId::Rem17UpnpHost),
            (19, EcRemediationId::Rem19UsbPolicy),
            (20, EcRemediationId::Rem20BrowserExtension),
            (21, EcRemediationId::Rem21Backup),
            (22, EcRemediationId::Rem22AvInstall),
            (23, EcRemediationId::Rem23FirmwareUpdate),
        ] {
            assert_eq!(u8::from(remediation), code);
            assert_eq!(EcRemediationId::try_from(code), Ok(remediation));
        }
        assert_eq!(EcRemediationId::try_from(0), Err(0));
        for am_code in [8, 10, 13, 15, 18, 24, 25, 26, 27] {
            assert_eq!(EcRemediationId::try_from(am_code), Err(am_code));
        }
    }

    #[test]
    fn cancellation_token_is_shared_across_clones() {
        let supervisor = CancelToken::new();
        let probe = supervisor.clone();
        assert!(!probe.is_cancelled());
        supervisor.cancel();
        assert!(probe.is_cancelled());
        probe.reset();
        assert!(!supervisor.is_cancelled());
        assert!(CancelToken::cancelled().is_cancelled());
    }
}
