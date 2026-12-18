//! `MissionOrchestrator` — unified state across Stages 3 to 8, bounded adapters, supervisor
//! signals, and secret-safe UI projections.

use aak_adapters_sim::{
    sha256_digest, DeterministicCatalogRulesAdapter, MountedVolumeAdapter, PlatformTimeAdapter,
    RuntimeTimeAdapter, SimTimePolicyAdapter, StaticAlfredLocalAdapter, VolumeAuthSecretAdapter,
};
use aak_collectors_real::{
    detect_target_os, reason_codes as collector_reason_codes, write_and_verify_deliverable,
    ControlRecord, RealHostCollector, RealMacRemediationAdapter, RealNetworkAdapter,
    RealRemediationAdapter, UpdateAvailability, VerifiedDeliverable, UPDATE_CHECK_BUDGET,
};
#[allow(unused_imports)]
use aak_core::{
    classify_ec_verification, compute_global_host_coverage, evaluate_stage3_entry, require_ready,
    require_transition, ActionBusinessState, ActionExecutionMode, ActionKind, ActionMode,
    ActionRecord, ActivationState, AssetLinkStatus, AuditorDesignationKind, BackupBOutcome,
    BackupBState, ClosureGate, ClosureGateResult, ClosureProfile, ClosureRecord, CommitBlock,
    DirectorValidationDecision, DiscoveryPlan, EcAdmissibilityGuards, ExportState, GateStatus,
    GlobalHostCoverage, HandoverStatus, HostCoverageSoA, HostPostStatus, HostSessionRegistry,
    HostSessionState, InitialActivationEvaluation, LifecycleFinding, MissionHeaderHot,
    MissionTransitionEvent, NetworkAssetSoA, NetworkControlPlan, NetworkLaunchGuards, NetworkMode,
    Parc, PerceivedRiskLevel, PrepareReportOutcome, PreparedMissionDescriptor,
    RemediationLifecycleStatus, ReportAction, ReportCandidate, ReportFinding, ReportReserve,
    ReportState, ScopeGuard, Stage3BlockReason, Stage3ExistingState, Stage3Outcome,
    Stage3ResumeTarget, Stage4Error, Stage4Event, Stage4Section, Stage4State, Stage5Error,
    Stage5State, Stage6ArtifactsState, Stage6Error, Stage7Error, Stage8Context, Stage8Error,
    Stage8View, Step8State, SupportStatus, TargetList, TargetObservation,
};
use aak_export::{
    encode_passphrase, identity_from_seed, is_static_pdf, read_package_x25519_t3,
    render_report_pdf, BindingChannel, CiphertextDescriptor, ExportPackage, PdfSection, ReaderAxes,
    ReaderMode, ReaderRequest, RecipientIdentity, RecipientRole, RecipientStatus, SignedArtifact,
    SigningAuthority, SoftwareOrganizationSigningAuthority, SoftwareTestSigningAuthority,
    TrustAnchor, TrustError, TrustStore,
};
#[cfg(feature = "test-harness")]
use aak_test_doubles::{LabIncidentKind, SimNetworkHostRemediationAdapter};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use zeroize::Zeroizing;

use crate::h26::{H26Declaration, H26DeclarationInput};
use crate::snapshot::{phase_code, phase_from_code, SnapshotDto};

#[cfg(feature = "test-harness")]
use aak_ports::NetDiscoveryOp;
use aak_ports::{
    AccompanimentMode, ArtifactKind, ArtifactRef, AssetId, AuditId, AuthSecretPort,
    AuthorityContext, BoundedCollectorOutput, CancelToken, CapabilitySupport, CapacityCheck,
    CatalogRulesPort, CommitGateState, CommitOutcome, CredentialPresence, DataQuality,
    EcExecutionProfile, EnvironmentMode, EvidenceOrigin, ExecutionBudget, HostCollectorPort,
    HostControlId, HostModule, KeyPort, NetControlId, NetworkPort, NetworkProbeApproval,
    NetworkScope, NetworkTarget, OperationalKeyAId, OriginTag, PolicyParamId, PolicyPort,
    PortError, ReconciliationReport, RemediationPort, Revision, SecretHandle, SingleUseEcApproval,
    StoreRecoveryPort, TimePort,
};

pub mod missions;
pub use presentation::{ReportAudience, ReportPresentationView, ReportSectionView};
pub use projection::{
    CapabilityEntry, CapabilityManifest, EcQualificationView, HostSessionView, OrderRecapView,
    ParcDeviceView, ParcRoomView, ParcView, RescanView, UiProjection,
};

/// One single-use `R20` probe approval recorded before execution.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct R20ApprovalRecord {
    /// Unique approval identifier.
    pub approval_id: u64,
    /// Exact target IPv4 bound to the approval.
    pub target_ipv4: [u8; 4],
    /// Scope version at approval time.
    pub scope_version: aak_ports::ScopeVersion,
    /// Creation timestamp in UTC seconds.
    pub created_at_utc_s: u64,
    /// Consumption timestamp; set and persisted before the probe is emitted.
    pub consumed_at_utc_s: Option<u64>,
}

/// One completed `EC` outcome, kept for the report and the projection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct EcOutcome {
    remediation: aak_ports::EcRemediationId,
    status: aak_core::RemediationLifecycleStatus,
    verified: bool,
    rolled_back: bool,
    evidence_sha: [u8; 32],
}

/// Pending `EC` proposal awaiting approval or execution.
struct EcProposal {
    remediation: aak_ports::EcRemediationId,
    target: aak_ports::EcTargetParams,
    before_digest: [u8; 32],
    before_raw: Vec<u8>,
    approval_id: u64,
    approved: bool,
    consumed: bool,
    applied: bool,
    restored_from_snapshot: bool,
    /// Explicit no-conflict attestation captured before approval in production.
    policy_conflict_attested: bool,
    /// Source consulted for the attestation (GPO, MDM, EDR, internal procedure).
    policy_conflict_source: Option<String>,
    /// Target digest the attestation is bound to.
    policy_conflict_digest: Option<[u8; 32]>,
}

/// Exact `Backup B` write awaiting reconciliation after an `UNKNOWN` outcome.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct PendingBackupB {
    expected_revision: Revision,
    expected_sha256: [u8; 32],
    len_kb: u16,
    real: bool,
}

/// Host collector selection for the baseline.
///
/// `Auto` keeps the product behaviour: real collectors when the host OS matches the mission
/// target. `Simulated` forces the laboratory doubles and is refused in `PRODUCTION`. `Real`
/// forces the real collectors for laboratory qualification.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CollectorMode {
    /// Real collectors when the host OS matches the target OS.
    #[default]
    Auto = 0,
    /// Deterministic laboratory doubles (`TEST` only).
    Simulated = 1,
    /// Real collectors regardless of the host/target match.
    Real = 2,
}

/// Mission configuration for the V0 demonstrator.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MissionConfig {
    /// Mission identifier.
    pub audit_id: AuditId,
    /// Bound operational key `A` identifier.
    pub key_a_id: OperationalKeyAId,
    /// Host asset identifier for the local audit.
    pub asset_id: AssetId,
    /// Mission-scoped `Clé A` directory (`aak/missions/<audit>` in layout v2).
    pub key_a_dir: std::path::PathBuf,
    /// Mounted `Clé A` root when `key_a_dir` is a mission subdirectory.
    pub key_a_root: Option<std::path::PathBuf>,
    /// Mounted `Clé B` directory.
    pub key_b_dir: std::path::PathBuf,
    /// Expected DocuSign Envelope ID reference.
    pub envelope_id_expected: String,
    /// Execution environment.
    pub environment: EnvironmentMode,
    /// Target OS for collectors and capability matrix.
    pub target_os: aak_ports::TargetOs,
    /// Exact reference build for the target OS (production export requires it).
    pub target_build: String,
    /// Network backend: laboratory double (default) or real bounded adapter (`TEST` only).
    pub network_mode: NetworkMode,
    /// Host collector selection: auto, simulated, or real.
    pub collector_mode: CollectorMode,
    /// Simulated free space on `Clé A`.
    pub free_bytes_available: u64,
    /// Execute the real `Backup B` package for laboratory `TEST` data (OD-12).
    pub backup_b_real_test: bool,
    /// Closure profile: demo with explicit reserves, or complete with every gate passed.
    pub closure_profile: ClosureProfile,
}

impl MissionConfig {
    /// Root directory of volume `A` (mission directory or legacy flat root).
    #[must_use]
    pub fn root_dir(&self) -> &std::path::Path {
        self.key_a_root.as_deref().unwrap_or(&self.key_a_dir)
    }
}

pub use aak_core::MissionPhase;

/// Controls executable on a confirmed target with a fixed catalogue port.
const REAL_NETWORK_CONTROLS: [(u8, u16); 10] = [
    (1, 445),   // R01 SMB
    (4, 3389),  // R04 RDP
    (5, 23),    // R05 Telnet
    (6, 21),    // R06 FTP
    (7, 5900),  // R07 VNC
    (8, 161),   // R08 SNMP
    (9, 554),   // R09 RTSP
    (10, 9100), // R10 printing
    (11, 2049), // R11 NFS
    (12, 22),   // R12 SSH configuration
];

/// Pairs executed for one target: declared services, or the fixed catalogue fallback.
fn network_pairs(entry: &aak_core::TargetEntry) -> Vec<(u8, u16)> {
    if entry.services.is_empty() {
        return REAL_NETWORK_CONTROLS.to_vec();
    }
    let mut pairs: Vec<(u8, u16)> = Vec::new();
    for service in &entry.services {
        if *service == aak_core::ServiceKind::Database {
            let port = entry
                .ports
                .first()
                .copied()
                .or_else(|| {
                    entry
                        .database_protocol
                        .map(|protocol| protocol.default_port())
                })
                .unwrap_or(0);
            if port != 0 && !pairs.iter().any(|existing| existing.0 == 3) {
                pairs.push((3, port));
            }
            continue;
        }
        for pair in aak_collectors_real::service_controls(*service, &entry.ports) {
            if !pairs.iter().any(|existing| existing.0 == pair.0) {
                pairs.push(pair);
            }
        }
    }
    pairs
}

/// One bounded network pass lasts at most ten minutes (OD-26).
const NETWORK_PASS_DEADLINE_MS: u64 = 600_000;

/// Pairs executed per dispatch, so the UI stays responsive during a pass.
const NETWORK_BATCH_PAIRS: u16 = 16;

/// Network pass state (OD-26).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum NetworkPassState {
    /// No pass started.
    #[default]
    Idle,
    /// A pass is in progress.
    Running,
    /// Deadline reached; the auditor must choose.
    PausedAwaitingDecision,
    /// Every pair was processed.
    Completed,
}

impl NetworkPassState {
    const fn label(self) -> &'static str {
        match self {
            Self::Idle => "IDLE",
            Self::Running => "RUNNING",
            Self::PausedAwaitingDecision => "PAUSED_AWAITING_DECISION",
            Self::Completed => "COMPLETED",
        }
    }
}

/// Informational closure checklist (not yet validated or persisted).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ClosureChecklist {
    /// Configured profile.
    pub profile: ClosureProfile,
    /// Gate results, including `Missing` gates that are simply not done yet.
    pub gates: Vec<ClosureGateResult>,
    /// Explicit reserve codes.
    pub reserves: Vec<u16>,
}

/// Supervisor signal returned by [`MissionOrchestrator::supervisor_tick`].
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SupervisorSignal {
    /// Nothing to report.
    #[default]
    None = 0,
    /// `Clé A` disappeared; all operations are safely stopped.
    KeyARemoved = 1,
    /// 10-minute inactivity lock engaged.
    InactivityLocked = 2,
    /// The 60-second export secret window elapsed and the buffer was destroyed.
    SecretMasked = 3,
    /// The 72-hour Auditor credential expired.
    AuditorExpired = 4,
}

/// Secret purpose accepted by `SECRET_UI` and never serialized in projections.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SecretPurpose {
    /// Director code input/creation (`slot 0`).
    DirectorCode = 1,
    /// Auditor code input (`slot 1`).
    AuditorCode = 2,
    /// Ephemeral export secret (`slot 3`).
    ExportSecret = 3,
    /// `Clé A` passphrase, staged in the dedicated pre-mission slab.
    KeyPassphrase = 4,
    /// `Backup B` passphrase for the standalone v2 package.
    BackupPassphrase = 5,
    /// One-time BitLocker recovery key generated by REM09.
    RecoveryKey = 6,
    /// Command password for `order/commande.age`.
    OrderPassphrase = 7,
    /// Volume recovery code entered during restoration.
    VolumeRecoveryCode = 8,
    /// New volume passphrase entered during restoration.
    VolumeNewPassphrase = 9,
    /// Current volume passphrase entered during rotation.
    VolumeOldPassphrase = 10,
}

impl SecretPurpose {
    /// Stable code used by `SECRET_UI` and the IPC DTOs.
    #[must_use]
    pub const fn code(self) -> u8 {
        self as u8
    }

    /// Slab slot used when the secret is staged through `submit_secret_ui`.
    #[must_use]
    pub const fn slot(self) -> usize {
        match self {
            Self::DirectorCode | Self::VolumeRecoveryCode => 0,
            Self::AuditorCode | Self::VolumeNewPassphrase => 1,
            Self::RecoveryKey | Self::VolumeOldPassphrase => 2,
            Self::ExportSecret
            | Self::KeyPassphrase
            | Self::BackupPassphrase
            | Self::OrderPassphrase => 3,
        }
    }

    /// Secret kind stored in the slab.
    #[must_use]
    pub const fn kind(self) -> u8 {
        self.code()
    }

    /// Target role bound to the handle.
    #[must_use]
    pub const fn role_tag(self) -> u8 {
        match self {
            Self::DirectorCode
            | Self::KeyPassphrase
            | Self::BackupPassphrase
            | Self::OrderPassphrase => 1,
            Self::AuditorCode | Self::ExportSecret | Self::RecoveryKey => 2,
            Self::VolumeRecoveryCode | Self::VolumeNewPassphrase | Self::VolumeOldPassphrase => 3,
        }
    }
}

impl TryFrom<u8> for SecretPurpose {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::DirectorCode),
            2 => Ok(Self::AuditorCode),
            3 => Ok(Self::ExportSecret),
            4 => Ok(Self::KeyPassphrase),
            5 => Ok(Self::BackupPassphrase),
            6 => Ok(Self::RecoveryKey),
            7 => Ok(Self::OrderPassphrase),
            8 => Ok(Self::VolumeRecoveryCode),
            9 => Ok(Self::VolumeNewPassphrase),
            10 => Ok(Self::VolumeOldPassphrase),
            _ => Err(()),
        }
    }
}

/// Review decision for a previous audit exclusion.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExclusionReview {
    /// Keep the previous exclusion.
    Keep,
    /// Lift the previous exclusion.
    Lift,
}

/// Typed UI events accepted by the orchestrator.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum UiEvent {
    /// Stage 3 activation with the contract reference.
    Activate {
        /// User-supplied DocuSign Envelope ID.
        envelope_id: String,
    },
    /// Unlock an encrypted order with the command password staged by `SECRET_UI`.
    Stage3UnlockOrder {
        /// Opaque handle of the command password.
        order_passphrase: SecretHandle,
    },
    /// Stage 4 pedagogical navigation event.
    Stage4(Stage4Event),
    /// `D01` company and perceived risk.
    Stage5D01 {
        /// Declared perceived risk before technical restitution.
        risk: PerceivedRiskLevel,
    },
    /// `D02` auditor designation.
    Stage5D02 {
        /// `SELF` or `OTHER` auditor designation.
        kind: AuditorDesignationKind,
    },
    /// `D03` scope declaration.
    Stage5D03 {
        /// Whether the declaration contains contradictions.
        has_contradiction: bool,
        /// Whether BYOD devices are explicitly included.
        include_byod: bool,
        /// Declared private/link-local IPv4 CIDRs.
        authorized_cidrs: Vec<aak_ports::Ipv4Cidr>,
    },
    /// `D04` initial Director code creation from a staged secret.
    Stage5D04 {
        /// Opaque staged Director code handle.
        director_secret: SecretHandle,
    },
    /// `D05` staff information confirmation.
    Stage5D05 {
        /// Whether the Director confirms staff information.
        confirmed: bool,
    },
    /// `D06` issue the 72-hour Auditor code.
    Stage5D06IssueAuditor,
    /// `D06` separate handover declaration.
    Stage5D06Handover {
        /// Declared handover mode.
        handover: HandoverStatus,
    },
    /// `D07` Auditor entry confirmation with the code entered by the Auditor.
    Stage5D07AuditorEntry {
        /// Opaque handle of the Auditor code staged by `SECRET_UI`.
        auditor_secret: SecretHandle,
    },
    /// Review of an exclusion inherited from the previous audit.
    Stage6ReviewExclusion {
        /// Previous device identifier.
        device_id: u32,
        /// Keep or lift the exclusion.
        review: ExclusionReview,
    },
    /// Re-authenticate an existing Director session after reopening a mission.
    ResumeDirector {
        /// Opaque handle of the Director code staged by `SECRET_UI`.
        director_secret: SecretHandle,
    },
    /// Re-authenticate an existing Auditor session after reopening a mission.
    ResumeAuditor {
        /// Opaque handle of the Auditor code staged by `SECRET_UI`.
        auditor_secret: SecretHandle,
    },
    /// Reconcile a durable dispatch intent left by an interrupted side-effecting event.
    ReconcileDispatch,
    /// Unlock a 10-minute inactivity lock with the Director code.
    UnlockSession {
        /// Opaque staged Director code handle.
        director_secret: SecretHandle,
    },
    /// Leave Stage 5 for network preparation.
    Stage5RequestNetworkPreparation,
    /// Approve the exact network discovery/control plan before any active packet.
    Stage6ApproveNetworkPlan,
    /// Import the declared TOML target list before any network execution.
    Stage6ImportTargets {
        /// Selected file bytes, copied under `Clé A/imports` before parsing.
        content: Vec<u8>,
    },
    /// Observe the local neighbour cache and compare it with the declared targets.
    Stage6ObserveTargets,
    /// Confirm observed neighbours as targets.
    Stage6ConfirmTargets {
        /// Observed IPv4 addresses chosen by the auditor.
        addresses: Vec<String>,
    },
    /// Run one bounded network pass (or continue after a pause).
    Stage6RunNetwork,
    /// Exclude observed or declared assets from the operational perimeter.
    Stage6ExcludeTargets {
        /// IPv4 addresses chosen by the auditor.
        addresses: Vec<String>,
    },
    /// Resolve a declared/observed MAC conflict.
    Stage6ResolveMacConflict {
        /// IPv4 address of the conflicting target.
        address: String,
        /// `true` adopts the observed MAC, `false` excludes the asset.
        adopt_observed: bool,
    },
    /// Approve and run one separate `R20` identity probe for a declared target.
    Stage6ApproveR20Probe {
        /// Target IPv4 address.
        address: String,
    },
    /// Execute one single-use `R20` approval.
    Stage6ExecuteR20Probe {
        /// Approval identifier returned by `Stage6ApproveR20Probe`.
        approval_id: u64,
    },
    /// Close the network phase with explicit partial coverage.
    Stage6CloseNetworkPartial,
    /// Continue in host-only mode when the network phase is blocked (policy-gated).
    Stage6DeclareHostOnly {
        /// Reason code recorded with the reserve.
        reason_code: u16,
    },
    /// Add a room to the parc.
    Stage6AddRoom {
        /// Room display name.
        name: String,
    },
    /// Set optional room layout metadata for the map.
    Stage6SetRoomLayout {
        /// Room identifier.
        room_id: u16,
        /// Plan X coordinate.
        x: Option<u16>,
        /// Plan Y coordinate.
        y: Option<u16>,
        /// Floor number.
        floor: Option<i8>,
        /// Display tone (`1 = ok`, `2 = warn`, `3 = risk`).
        tone: Option<u8>,
        /// Declared alert count.
        alert_count: Option<u16>,
    },
    /// Declare a device in a room.
    Stage6AddDeclaredDevice {
        /// Room identifier.
        room_id: u16,
        /// Device label.
        label: String,
        /// IPv4 address text, when known.
        ipv4: Option<String>,
        /// MAC address text, when known.
        mac: Option<String>,
        /// Serial number, when known.
        serial: Option<String>,
        /// Device type code (`UNKNOWN` for "Je ne sais pas").
        device_type: String,
    },
    /// Confirm a parc device.
    Stage6ConfirmParcDevice {
        /// Device identifier.
        device_id: u32,
        /// Host asset hex, when the device is an audited host.
        asset_id: Option<String>,
    },
    /// Move a device to another room.
    Stage6MoveParcDevice {
        /// Device identifier.
        device_id: u32,
        /// Target room identifier.
        room_id: u16,
    },
    /// Rename a device.
    Stage6RenameParcDevice {
        /// Device identifier.
        device_id: u32,
        /// New label.
        label: String,
    },
    /// Exclude a device with a reason.
    Stage6ExcludeParcDevice {
        /// Device identifier.
        device_id: u32,
        /// Exclusion reason.
        reason: String,
    },
    /// Reconcile the parc with the current R19 observations.
    Stage6SyncParc,
    /// Include a host in the multi-host scope before its baseline.
    Stage7IncludeHost {
        /// Host asset identifier.
        asset_id: [u8; 16],
        /// Cockpit display name.
        display_name: String,
        /// Observed hostname.
        hostname: String,
        /// Observed hardware identifier.
        hardware_id: String,
    },
    /// Submit the attributed H26 restore-test declaration before the host baseline.
    Stage7SubmitH26Declaration {
        /// Declared fields, validated and attributed by the orchestrator.
        declaration: H26DeclarationInput,
    },
    /// Run the read-only M01 update availability check (`H04-A`).
    Stage7CheckUpdates,
    /// Run the local host baseline `M01..M08`.
    Stage7RunBaseline,
    /// Mark one host module as reviewed.
    Stage7ReviewModule {
        /// Host slot.
        slot: u16,
        /// Module index (`0..=7`).
        module: u8,
    },
    /// Record a per-host module decision (`FIX_NOW`, `LATER`, `DO_NOT_FIX`).
    Stage7RecordDecision {
        /// Host slot.
        slot: u16,
        /// G-01 rule identifier.
        rule_id: u16,
        /// Decision token.
        decision: String,
        /// Mandatory justification for `LATER` / `DO_NOT_FIX`.
        justification: Option<String>,
    },
    /// Propose one `EC` remediation and read its pre-state.
    Stage7ProposeEc {
        /// Remediation code (`1`, `2`, `4`, `6`).
        remediation: u8,
        /// Firewall profile for `REM01`.
        profile: Option<String>,
        /// Guest SID for `REM04`.
        sid: Option<String>,
        /// Inbound rule name for `REM06`.
        rule_name: Option<String>,
    },
    /// Propose one `EC` remediation with a fully typed target.
    Stage7ProposeEcTarget {
        /// Remediation catalogue code.
        remediation: u8,
        /// Exact typed target.
        target: Box<crate::snapshot::EcTargetDto>,
    },
    /// Approve the pending `EC` proposal.
    Stage7ApproveEc,
    /// Attest that no company policy conflicts with the pending `EC` target.
    Stage7AttestNoPolicyConflict {
        /// Source consulted for the attestation.
        source_ref: String,
    },
    /// Execute the approved `EC` remediation.
    Stage7ExecuteEc,
    /// Roll back the last `EC` remediation.
    Stage7RollbackEc,
    /// Enter safe pause: block mutations and cancel running operations.
    PauseSafe,
    /// Leave safe pause and reset the cancellation token.
    ResumeSafe,
    /// Declare an approved manual (`AM`) action as performed by a human operator.
    Stage7DeclareManualAction {
        /// Action identifier.
        action_id: u32,
    },
    /// Recontrol a declared manual (`AM`) action from current independent evidence.
    Stage7RecontrolManualAction {
        /// Action identifier.
        action_id: u32,
    },
    /// Stage 8 prepare the report and check 70% coverage.
    Stage8PrepareReport,
    /// Record a proposed action bound to an existing finding.
    Stage8RecordAction {
        /// G-01 rule identifiers addressed by the action.
        finding_rule_ids: Vec<u16>,
        /// Action kind.
        kind: ActionKind,
        /// Execution mode.
        mode: ActionExecutionMode,
        /// Optional proposal justification.
        justification: Option<String>,
    },
    /// Confirm a proposed action.
    Stage8ConfirmAction {
        /// Action identifier.
        action_id: u32,
    },
    /// Confirm a risk-acceptance action with the authenticated Director session.
    Stage8DirectorConfirmAction {
        /// Action identifier.
        action_id: u32,
        /// Fresh Director code handle used to authorize this decision.
        director_secret: SecretHandle,
    },
    /// Refuse an action with a mandatory justification.
    Stage8RefuseAction {
        /// Action identifier.
        action_id: u32,
        /// Mandatory refusal justification.
        justification: String,
    },
    /// Defer an action with a mandatory justification.
    Stage8DeferAction {
        /// Action identifier.
        action_id: u32,
        /// Mandatory deferral justification.
        justification: String,
    },
    /// Stage 8 submit the frozen candidate to the Director.
    Stage8SubmitCandidate,
    /// Stage 8 Director validation with policy retention and the exact digest presented.
    Stage8ValidateDirector {
        /// Digest of the candidate actually presented to the Director.
        presented_candidate_digest: [u8; 32],
        /// Fresh Director code handle used to authorize this decision.
        director_secret: SecretHandle,
    },
    /// Stage 8 prepare the exact deliverable plan and preview digests.
    Stage8PrepareDeliverables,
    /// Stage 8 confirm the prepared plan and publish with an ephemeral secret window.
    Stage8PublishDeliverables,
    /// Stage 8 reveal the ephemeral export secret for at most 60 seconds.
    Stage8RevealExportSecret,
    /// Stage 8 close and destroy the ephemeral export secret.
    Stage8CloseExportSecret,
    /// Stage 8 execute verified `Backup B` and close V1.
    Stage8BackupAndClose,
    /// Stage 8 standalone v2 Backup B with a staged passphrase, then close V1.
    Stage8BackupAndCloseWithPassphrase {
        /// Staged Backup B passphrase handle.
        backup_passphrase: SecretHandle,
    },
    /// Stage 8 convenience path: publish, reveal, close secret, backup, and close.
    Stage8Finalize,
}

/// Orchestrator failures, all secret-free.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum OrchestratorError {
    /// Wrong phase or prerequisite for the requested event.
    Workflow(&'static str),
    /// Stage 3 blocked by a deterministic guard.
    ActivationBlocked(Stage3BlockReason),
    /// Stage 3 requires new Envelope ID input.
    ActivationInputRequired(aak_core::EnvelopeComparison),
    /// Stage 3 cancelled.
    ActivationCancelled,
    /// Pending `COMMIT_UNKNOWN` or recovery required.
    ReconciliationRequired,
    /// Stage 4 guard rejected the event.
    Stage4(Stage4Error),
    /// Stage 5 guard rejected the declaration.
    Stage5(Stage5Error),
    /// Stage 6 guard rejected the network action.
    Stage6(Stage6Error),
    /// Stage 7 guard rejected the host action.
    Stage7(Stage7Error),
    /// Stage 8 guard rejected the finalization action.
    Stage8(Stage8Error),
    /// Bounded port failure.
    Port(PortError),
    /// Missing or wrong actor role.
    Unauthorized,
    /// Open policy parameter unresolved.
    PolicyUnresolved(PolicyParamId),
}

impl From<PortError> for OrchestratorError {
    fn from(value: PortError) -> Self {
        Self::Port(value)
    }
}

impl From<Stage4Error> for OrchestratorError {
    fn from(value: Stage4Error) -> Self {
        Self::Stage4(value)
    }
}

impl From<Stage5Error> for OrchestratorError {
    fn from(value: Stage5Error) -> Self {
        Self::Stage5(value)
    }
}

impl From<Stage6Error> for OrchestratorError {
    fn from(value: Stage6Error) -> Self {
        Self::Stage6(value)
    }
}

impl From<Stage7Error> for OrchestratorError {
    fn from(value: Stage7Error) -> Self {
        Self::Stage7(value)
    }
}

impl From<Stage8Error> for OrchestratorError {
    fn from(value: Stage8Error) -> Self {
        Self::Stage8(value)
    }
}

/// Unified mission orchestrator for the V0 demonstrator.
///
/// Not `Clone`: cloning would duplicate raw secrets held by the opaque slab outside supervisor reach.
pub struct MissionOrchestrator {
    config: MissionConfig,
    phase: MissionPhase,
    header: MissionHeaderHot,
    cancel: CancelToken,
    store: MountedVolumeAdapter,
    auth: VolumeAuthSecretAdapter,
    /// Mission-scoped `K_report` for internal report packages.
    #[allow(dead_code)] // Consumed by the U11 report pipeline in P1/P2.
    report_key: Zeroizing<[u8; 32]>,
    /// Volume-level `K_mac` used to authenticate `aak/license.json`.
    license_key: Option<Zeroizing<[u8; 32]>>,
    /// Volume-level `K_snapshot` used to authenticate mission snapshots.
    snapshot_key: Option<Zeroizing<[u8; 32]>>,
    /// Prepared deliverable bytes awaiting Auditor confirmation (session-local).
    prepared_publication: Option<export::PublicationPlan>,
    time: RuntimeTimeAdapter,
    #[cfg(feature = "test-harness")]
    network: SimNetworkHostRemediationAdapter,
    real_host: RealHostCollector,
    rules: DeterministicCatalogRulesAdapter,
    alfred: StaticAlfredLocalAdapter,
    stage4: Stage4State,
    stage5: Stage5State,
    stage6_artifacts: Stage6ArtifactsState,
    network_soa: NetworkAssetSoA,
    targets: TargetList,
    target_file_digest: Option<[u8; 32]>,
    observed_peers: Vec<aak_core::ObservedPeer>,
    real_network: RealNetworkAdapter,
    network_pass: NetworkPassState,
    network_pass_index: u16,
    network_pass_started_mono_ms: u64,
    network_done_masks: Vec<u32>,
    target_slots: Vec<u16>,
    excluded_addresses: Vec<[u8; 4]>,
    /// Network findings derived from persisted `Rxx` evidence (`control_code` 201..=224).
    network_findings: Vec<ReportFinding>,
    /// Whether the real `NET02..NET08` discovery plan ran for this mission.
    network_discovery_done: bool,
    /// Whether the mission is in safe pause.
    safe_paused: bool,
    /// Persisted single-use `R20` approvals.
    r20_approvals: Vec<R20ApprovalRecord>,
    /// Next monotone `R20` approval identifier.
    next_r20_approval_id: u64,
    ec_backend: Box<dyn RemediationPort + Send>,
    ec_qualification_digest: Option<[u8; 32]>,
    host_only_path: bool,
    ec_proposal: Option<EcProposal>,
    ec_outcomes: Vec<EcOutcome>,
    pending_backup: Option<PendingBackupB>,
    host_soa: HostCoverageSoA,
    stage8: Stage8Context,
    signing_authority: Box<dyn SigningAuthority>,
    trust_store: TrustStore,
    recipient_identity: RecipientIdentity,
    actor: Option<AuthorityContext>,
    director_actor: Option<AuthorityContext>,
    director_handle: Option<SecretHandle>,
    /// Last Director-code generation consumed by a sensitive decision.
    last_director_generation: u32,
    auditor_display_handle: Option<SecretHandle>,
    export_handle: Option<SecretHandle>,
    recovery_key_handle: Option<SecretHandle>,
    recovery_key_staged_at: Option<std::time::Instant>,
    auth_revision: Revision,
    activation_ref: Option<ArtifactRef>,
    host_slot: Option<u16>,
    host_sessions: HostSessionRegistry,
    parc: Parc,
    exclusion_reviews: std::collections::BTreeMap<u32, ExclusionReview>,
    order: crate::order::OrderState,
    order_digest_at_activation: Option<[u8; 32]>,
    h26_declarations: Vec<Option<(H26Declaration, ArtifactRef)>>,
    update_checks: Vec<Option<UpdateAvailability>>,
    baseline_deliverables: Vec<Option<VerifiedDeliverable>>,
    h26_declaration: Option<(H26Declaration, ArtifactRef)>,
    update_check: Option<UpdateAvailability>,
    support_status: SupportStatus,
    lifecycle_finding: Option<LifecycleFinding>,
    closure_record: Option<ClosureRecord>,
    run_id: u64,
    records: Vec<ControlRecord>,
    actions: Vec<ActionRecord>,
    next_action_id: u32,
    baseline_deliverable: Option<VerifiedDeliverable>,
    network_plan_approved: bool,
    network_plan_digest: Option<[u8; 32]>,
    key_removed_notified: bool,
    snapshot_pending_unknown: bool,
    interrupted_actor: Option<AuthorityContext>,
    secret_deadline_mono_ms: Option<u64>,
    auditor_expires_utc_s: Option<u64>,
    last_activity_mono_ms: u64,
    notices: Vec<String>,
}

fn map_trust_error(error: TrustError) -> OrchestratorError {
    OrchestratorError::Workflow(error.code())
}

impl MissionOrchestrator {
    /// Audit identifier of the current mission.
    #[must_use]
    pub const fn audit_id(&self) -> AuditId {
        self.config.audit_id
    }

    /// Root directory of the mounted `Clé A` volume.
    #[must_use]
    pub fn root_dir(&self) -> &std::path::Path {
        self.config.root_dir()
    }

    /// Mission-scoped `K_report` used to open internal report packages.
    #[must_use]
    #[allow(dead_code)] // Consumed by the U11 report pipeline in P1/P2.
    pub(super) fn report_key(&self) -> &[u8; 32] {
        &self.report_key
    }

    /// Zeroizes the mission report key on Key A removal or mission closure.
    pub(super) fn zeroize_report_key(&mut self) {
        use zeroize::Zeroize;
        self.report_key.zeroize();
    }

    /// Execution environment of the current mission.
    #[must_use]
    pub const fn environment(&self) -> EnvironmentMode {
        self.config.environment
    }

    /// Network backend selected for the mission.
    #[cfg(feature = "test-harness")]
    #[must_use]
    pub(crate) const fn network_mode(&self) -> NetworkMode {
        self.config.network_mode
    }

    /// Host collector selection for the mission.
    #[cfg(feature = "test-harness")]
    #[must_use]
    pub(crate) const fn collector_mode(&self) -> CollectorMode {
        self.config.collector_mode
    }

    /// Returns whether the mission has no committed state and no activation record.
    #[cfg(feature = "test-harness")]
    #[must_use]
    pub(crate) fn is_fresh_mission(&self) -> bool {
        self.activation_ref.is_none() && self.store.current_revision().0 == 0
    }

    /// Stages a raw secret in the opaque slab for `SECRET_UI`.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] if the slot/secret is invalid.
    pub fn submit_secret_ui(
        &mut self,
        purpose: SecretPurpose,
        raw: &[u8],
    ) -> Result<SecretHandle, OrchestratorError> {
        if purpose == SecretPurpose::KeyPassphrase {
            return Err(OrchestratorError::Workflow(
                "KEY_PASSPHRASE_REQUIRES_DEDICATED_COMMAND",
            ));
        }
        if purpose == SecretPurpose::RecoveryKey {
            return Err(OrchestratorError::Workflow("RECOVERY_KEY_OUTPUT_ONLY"));
        }
        self.ensure_commit_gate()?;
        if purpose == SecretPurpose::ExportSecret && self.export_handle.is_some() {
            return Err(OrchestratorError::Workflow(
                "EXPORT_SECRET_HANDLE_ALREADY_ACTIVE",
            ));
        }
        if purpose == SecretPurpose::BackupPassphrase
            && (self.export_handle.is_some() || self.stage8_view().secret_session_active)
        {
            return Err(OrchestratorError::Workflow(
                "BACKUP_PASSPHRASE_EXPORT_ACTIVE",
            ));
        }
        let (slot, kind, role) = (purpose.slot(), purpose.kind(), purpose.role_tag());
        let handle = self
            .auth
            .slab
            .stage_secret(slot, kind, role, raw)
            .map_err(OrchestratorError::Port)?;
        if purpose == SecretPurpose::ExportSecret {
            self.export_handle = Some(handle);
        }
        Ok(handle)
    }

    /// Reads the issued Auditor code once for the Director's separate handover.
    ///
    /// The slot is zeroized immediately and the display handle is cleared, so the code cannot be
    /// re-read or replayed from the projection. Requires an authenticated Director session.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Unauthorized`] if no Director is active or no code is pending,
    /// or [`OrchestratorError::Port`] if the display slot is stale.
    pub fn read_handover_code_once(&mut self) -> Result<Zeroizing<Vec<u8>>, OrchestratorError> {
        self.ensure_commit_gate()?;
        if !matches!(self.actor, Some(AuthorityContext::Director { .. })) {
            return Err(OrchestratorError::Unauthorized);
        }
        let handle = self
            .auditor_display_handle
            .ok_or(OrchestratorError::Unauthorized)?;
        let bytes = self
            .auth
            .slab
            .read_secret_for_ui(handle)
            .map_err(OrchestratorError::Port)?;
        self.auth
            .slab
            .zeroize_slot(handle.slot as usize)
            .map_err(OrchestratorError::Port)?;
        self.auditor_display_handle = None;
        Ok(bytes)
    }

    /// Reads the ephemeral export secret once for `SECRET_UI` (never serialized elsewhere).
    ///
    /// The slot is zeroized immediately and the handle is cleared, so a second read is refused.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Unauthorized`] if no Auditor is active or no export secret
    /// exists, or [`OrchestratorError::Port`] if the slot is stale.
    pub fn read_export_secret_ui(&mut self) -> Result<Zeroizing<Vec<u8>>, OrchestratorError> {
        self.auditor()?;
        let handle = self.export_handle.ok_or(OrchestratorError::Workflow(
            "EXPORT_SECRET_ALREADY_REVEALED",
        ))?;
        let deadline = self
            .secret_deadline_mono_ms
            .ok_or(OrchestratorError::Workflow("EXPORT_SECRET_NOT_REVEALED"))?;
        if self.time.monotonic_ms() >= deadline {
            return Err(OrchestratorError::Workflow("EXPORT_SECRET_WINDOW_EXPIRED"));
        }
        let bytes = self
            .auth
            .slab
            .read_secret_for_ui(handle)
            .map_err(OrchestratorError::Port)?;
        self.auth
            .slab
            .zeroize_slot(handle.slot as usize)
            .map_err(OrchestratorError::Port)?;
        self.export_handle = None;
        self.stage8.note_secret_activity(self.time.monotonic_ms());
        // One-shot reveal ends the remittance session: the secret is either displayed now or lost.
        self.stage8
            .end_export_secret_session(aak_core::SecretEndReason::ClosedByActor);
        self.secret_deadline_mono_ms = None;
        Ok(bytes)
    }

    /// Reads the one-time Recovery key generated by REM09.
    ///
    /// The slot is zeroized immediately and the handle is cleared. After 60 seconds the key is
    /// refused and zeroized; it is never serialized into a snapshot, report, or log.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Unauthorized`] if no Auditor is active, or a workflow error
    /// when no key is pending or the 60-second window has expired.
    pub fn read_recovery_key_once(&mut self) -> Result<Zeroizing<Vec<u8>>, OrchestratorError> {
        self.auditor()?;
        let handle = self
            .recovery_key_handle
            .ok_or(OrchestratorError::Workflow("RECOVERY_KEY_ABSENT"))?;
        let staged = self
            .recovery_key_staged_at
            .ok_or(OrchestratorError::Workflow("RECOVERY_KEY_ABSENT"))?;
        if staged.elapsed() > std::time::Duration::from_secs(60) {
            let _ = self.auth.slab.zeroize_slot(handle.slot as usize);
            self.recovery_key_handle = None;
            self.recovery_key_staged_at = None;
            return Err(OrchestratorError::Workflow("RECOVERY_KEY_EXPIRED"));
        }
        let bytes = self
            .auth
            .slab
            .read_secret_for_ui(handle)
            .map_err(OrchestratorError::Port)?;
        self.auth
            .slab
            .zeroize_slot(handle.slot as usize)
            .map_err(OrchestratorError::Port)?;
        self.recovery_key_handle = None;
        self.recovery_key_staged_at = None;
        Ok(bytes)
    }

    /// Returns the static Alfred explanation for a section.
    ///
    /// # Errors
    /// Returns [`OrchestratorError::Port`] if the content is not in the approved catalog.
    pub fn ask_alfred(
        &self,
        content_id: &str,
        mode: AccompanimentMode,
    ) -> Result<aak_ports::ApprovedPedagogicalBlock, OrchestratorError> {
        use aak_ports::AlfredLocalPort;
        self.alfred
            .explain_section(content_id, mode)
            .map_err(Into::into)
    }

    fn advance_phase(&mut self, event: MissionTransitionEvent) -> Result<(), OrchestratorError> {
        let next = require_transition(self.phase, event)
            .map_err(|_| OrchestratorError::Workflow("INVALID_PHASE_TRANSITION"))?;
        self.phase = next;
        self.header.route_stage = next.stage_number();
        Ok(())
    }

    fn ensure_commit_gate(&self) -> Result<(), OrchestratorError> {
        require_ready(self.header.commit_gate()).map_err(map_commit_block)
    }

    fn actor(&self) -> Result<AuthorityContext, OrchestratorError> {
        self.actor.ok_or(OrchestratorError::Unauthorized)
    }

    fn auditor(&self) -> Result<AuthorityContext, OrchestratorError> {
        match self.actor {
            Some(actor @ AuthorityContext::Auditor { .. }) => Ok(actor),
            _ => Err(OrchestratorError::Unauthorized),
        }
    }

    fn validate_director_code_policy(
        &self,
        director_secret: SecretHandle,
    ) -> Result<u8, OrchestratorError> {
        let minimum = self.policy_u64(PolicyParamId::OpenDirectorCodeMinimumLength)?;
        let length = self
            .auth
            .slab
            .secret_len(director_secret)
            .map_err(OrchestratorError::Port)?;
        if u64::try_from(length).unwrap_or(u64::MAX) < minimum {
            return Err(OrchestratorError::Workflow("DIRECTOR_CODE_TOO_SHORT"));
        }
        let strength = self
            .auth
            .slab
            .secret_strength(director_secret)
            .map_err(OrchestratorError::Port)?;
        if !strength.accepted() {
            return Err(OrchestratorError::Workflow("DIRECTOR_CODE_TOO_WEAK"));
        }
        Ok(strength.score)
    }

    fn is_director_handle(handle: SecretHandle) -> bool {
        handle.slot == 0 && handle.kind == 1 && handle.role_tag == 1
    }

    fn verify_director_secret(
        &mut self,
        director_secret: SecretHandle,
    ) -> Result<AuthorityContext, OrchestratorError> {
        if !Self::is_director_handle(director_secret) {
            return Err(OrchestratorError::Unauthorized);
        }
        if director_secret.generation <= self.last_director_generation {
            return Err(OrchestratorError::Workflow("DIRECTOR_CODE_REPLAYED"));
        }
        let authority = match self.auth.verify_director_code(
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
                self.director_handle = Some(director_secret);
                Ok(authority)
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
        }?;
        self.last_director_generation = director_secret.generation;
        Ok(authority)
    }

    fn verify_director_secret_once(
        &mut self,
        director_secret: SecretHandle,
    ) -> Result<AuthorityContext, OrchestratorError> {
        let authority = self.verify_director_secret(director_secret)?;
        self.clear_director_secret(director_secret);
        Ok(authority)
    }

    fn clear_director_secret(&mut self, handle: SecretHandle) {
        let _ = self.auth.slab.zeroize_slot(handle.slot as usize);
        self.director_handle = None;
    }

    fn now_utc(&self) -> Result<u64, OrchestratorError> {
        use aak_ports::TimePort;
        let timestamp = self.time.observe_qualified_time()?;
        if !timestamp.is_usable() {
            return Err(OrchestratorError::Workflow("TIME_UNAVAILABLE"));
        }
        Ok(timestamp.utc_seconds)
    }

    fn pause_safe(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.actor()?;
        if !self.safe_paused {
            self.safe_paused = true;
            self.cancel.cancel();
            self.notices.push(
                "Pause sûre activée : nouvelles opérations bloquées, opérations en cours annulées."
                    .into(),
            );
        }
        Ok(self.projection())
    }

    fn resume_safe(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.actor()?;
        if self.safe_paused {
            self.safe_paused = false;
            self.cancel.reset();
            self.notices.push("Pause sûre levée.".into());
        }
        Ok(self.projection())
    }

    fn policy_u64(&self, param: PolicyParamId) -> Result<u64, OrchestratorError> {
        self.time
            .evaluate_param(param)
            .require_for_mode(self.config.environment, param)
            .map(|(value, _)| value)
            .map_err(|_| OrchestratorError::PolicyUnresolved(param))
    }

    fn ensure_key_a_space(&self, required_bytes: u64) -> Result<(), OrchestratorError> {
        match self
            .store
            .check_key_a_free_bytes(required_bytes)
            .map_err(OrchestratorError::from)?
        {
            CapacityCheck::Sufficient => Ok(()),
            CapacityCheck::Insufficient { .. } => {
                Err(OrchestratorError::Workflow("KEY_A_STORAGE_FULL"))
            }
        }
    }

    fn read_file_sha256(&self, path: &std::path::Path) -> Result<[u8; 32], OrchestratorError> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .and_then(|mut handle| handle.read_to_end(&mut bytes))
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        Ok(sha256_digest(&bytes))
    }

    fn summary_name(&self, label: &str) -> String {
        format!(
            "{label}_{}.json",
            aak_ports::hex_encode(&self.config.audit_id.0)
        )
    }

    fn write_verified_summary(
        &self,
        filename: &str,
        content: &str,
    ) -> Result<[u8; 32], OrchestratorError> {
        let path = self.config.key_a_dir.join(filename);
        let tmp = path.with_extension("tmp");
        let _ = std::fs::remove_file(&tmp);
        let mut file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        file.write_all(content.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        drop(file);
        std::fs::rename(&tmp, &path)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let mut readback = Vec::new();
        std::fs::File::open(&path)
            .and_then(|mut handle| handle.read_to_end(&mut readback))
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let expected = sha256_digest(content.as_bytes());
        if sha256_digest(&readback) != expected {
            let _ = std::fs::remove_file(&path);
            return Err(OrchestratorError::Port(
                PortError::IntegrityOrStorageFailure,
            ));
        }
        Ok(expected)
    }

    /// Persists a secret-free F1 replay trace on `Clé A` and returns its file name and digest.
    ///
    /// This is a laboratory diagnostic artifact, not a mission-journal commit: it is written after
    /// the replay reached `CLOSED` and does not mutate the closed mission state.
    #[cfg(feature = "test-harness")]
    pub(crate) fn persist_f1_replay_trace(
        &self,
        trace_json: &str,
    ) -> Result<(String, [u8; 32]), OrchestratorError> {
        let filename = self.summary_name("f1_replay");
        if self.config.key_a_dir.join(&filename).exists() {
            return Err(OrchestratorError::Workflow("F1_REPLAY_PROOF_EXISTS"));
        }
        let digest = self.write_verified_summary(&filename, trace_json)?;
        Ok((filename, digest))
    }

    fn write_reservations(&self) -> Result<bool, OrchestratorError> {
        let mut uncovered = Vec::new();
        for index in 0..self.host_soa.included_count as usize {
            let mut bits =
                self.host_soa.applicable_mask[index] & !self.host_soa.covered_mask[index];
            while bits != 0 {
                let control_index = bits.trailing_zeros() as u8;
                if let Some(control) = HostControlId::from_index(control_index) {
                    uncovered.push(format!("H{:02}", control as u8 + 1));
                }
                bits &= bits - 1;
            }
        }
        if uncovered.is_empty() {
            return Ok(true);
        }
        let audit_hex = aak_ports::hex_encode(&self.config.audit_id.0);
        let content = format!(
            "{{\"schema\":\"AAK-RESERVATIONS-V1\",\"audit_id\":\"{}\",\"uncovered\":[{}]}}\n",
            audit_hex,
            uncovered
                .iter()
                .map(|control| format!("\"{control}\""))
                .collect::<Vec<_>>()
                .join(",")
        );
        self.write_verified_summary(&self.summary_name("reservations"), &content)?;
        Ok(true)
    }

    fn digest_label(&self, label: &str) -> [u8; 32] {
        let mut buffer = Vec::with_capacity(16 + label.len());
        buffer.extend_from_slice(&self.config.audit_id.0);
        buffer.extend_from_slice(label.as_bytes());
        sha256_digest(&buffer)
    }

    fn network_progress(&self) -> (u32, u32) {
        let mut done = 0_u32;
        let mut total = 0_u32;
        for (index, entry) in self.targets.entries().iter().enumerate() {
            if self.excluded_addresses.contains(&entry.ipv4) {
                continue;
            }
            total = total.saturating_add(u32::try_from(network_pairs(entry).len()).unwrap_or(0));
            if let Some(mask) = self.network_done_masks.get(index) {
                done = done.saturating_add(mask.count_ones());
            }
        }
        (done, total)
    }

    fn current_findings(&self) -> Vec<ReportFinding> {
        let mut findings = Vec::with_capacity(self.records.len() + self.network_findings.len());
        for record in &self.records {
            let output = BoundedCollectorOutput {
                evidence_ref: record.evidence_ref,
                support: record.support,
                quality: record.quality,
                origin: record.origin,
                observation_code: record.observation_code,
            };
            let finding =
                self.rules
                    .evaluate_host_control(record.control, self.config.target_os, &output);
            if finding.is_covered || finding.is_unfavorable {
                findings.push(ReportFinding {
                    host_asset_id: Some(record.asset_id.0),
                    rule_id: finding.finding_code,
                    control_code: record.control as u8 + 1,
                    priority_code: finding.priority.map_or(0, |priority| priority as u8),
                    covered: finding.is_covered,
                    unfavorable: finding.is_unfavorable,
                });
            }
        }
        findings.extend(self.network_findings.iter().copied());
        findings
    }
}

fn map_commit_block(block: CommitBlock) -> OrchestratorError {
    match block {
        CommitBlock::KeyARemoved => OrchestratorError::Workflow("OPERATIONS_HALTED_KEY_REMOVED"),
        CommitBlock::ReconciliationRequired { .. } | CommitBlock::InconsistentState => {
            OrchestratorError::ReconciliationRequired
        }
    }
}

const fn r19_label(status: aak_core::TargetObservationStatus) -> &'static str {
    match status {
        aak_core::TargetObservationStatus::Confirmed => "CONFIRMED",
        aak_core::TargetObservationStatus::Conflict => "CONFLICT",
        aak_core::TargetObservationStatus::ToQualify => "TO_QUALIFY",
        aak_core::TargetObservationStatus::ObservedConfirmed => "OBSERVED_CONFIRMED",
        aak_core::TargetObservationStatus::ToIdentify => "TO_IDENTIFY",
        aak_core::TargetObservationStatus::Excluded => "EXCLUDED",
    }
}

fn actor_label(actor: Option<AuthorityContext>) -> &'static str {
    match actor {
        None => "NONE",
        Some(AuthorityContext::BootstrapOnboardingOnly) => "BOOTSTRAP",
        Some(AuthorityContext::Director { .. }) => "DIRECTOR",
        Some(AuthorityContext::Auditor { .. }) => "AUDITOR",
        Some(AuthorityContext::None) => "NONE",
    }
}

const MODULE_BUDGET_MS: u64 = 30_000;
const MODULE_BUDGET_BYTES: u64 = 1_048_576;

mod closure;

mod export;

mod ec;
mod ec_backup_targets;
mod ec_packages;

mod host_review;
mod parc;
mod presentation;
mod stage7;

mod targets;

mod report;

mod network;

mod stages;

mod session_lock;
mod supervisor;

mod dispatch;

mod projection;

mod lifecycle;

#[cfg(test)]
mod tests;
