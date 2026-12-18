//! Serde DTO boundary between the Tauri shell and the pure `aak-tauri` orchestrator.
//!
//! No DTO ever carries raw secret bytes. `SecretHandleDto` is an opaque capability descriptor.

use aak_core::{
    AuditorDesignationKind, BackupBState, ClosureGate, ExportState, GateStatus, GlobalHostCoverage,
    HandoverStatus, PerceivedRiskLevel, ReportState, Stage4Event, Stage4Section, Step8State,
};
use aak_ports::{AccompanimentMode, CapabilitySupport, EnvironmentMode, SecretHandle, TargetOs};
#[cfg(feature = "test-harness")]
use aak_test_doubles::LabIncidentKind;
use serde::{Deserialize, Serialize};

#[cfg(feature = "test-harness")]
use crate::f1_replay::ReplayReceipt;
use crate::h26::H26DeclarationInput;
use crate::mission_registry::MissionEntry;
use crate::orchestrator::{
    CapabilityManifest, HostSessionView, MissionConfig, OrchestratorError, OrderRecapView,
    ParcDeviceView, ParcRoomView, ParcView, ReportSectionView, SecretPurpose, UiEvent,
    UiProjection,
};

/// Opaque secret handle DTO (`slot`, generation, kind, role) — never the secret bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretHandleDto {
    /// Slab slot.
    pub slot: u32,
    /// Generational counter.
    pub generation: u32,
    /// Secret kind.
    pub kind: u8,
    /// Role tag.
    pub role_tag: u8,
}

impl From<SecretHandle> for SecretHandleDto {
    fn from(value: SecretHandle) -> Self {
        Self {
            slot: value.slot,
            generation: value.generation,
            kind: value.kind,
            role_tag: value.role_tag,
        }
    }
}

impl From<SecretHandleDto> for SecretHandle {
    fn from(value: SecretHandleDto) -> Self {
        Self {
            slot: value.slot,
            generation: value.generation,
            kind: value.kind,
            role_tag: value.role_tag,
            pad: [0u8; 6],
        }
    }
}

/// Request to rotate the volume passphrase without changing the master key.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RotateVolumePassphraseRequest {
    /// Mounted `Clé A` root.
    pub key_a_dir: String,
    /// Operational key `A` identifier, hex.
    pub key_a_id: String,
    /// Current passphrase handle staged through `SECRET_UI`.
    pub old_passphrase: SecretHandleDto,
    /// New passphrase handle staged through `SECRET_UI`.
    pub new_passphrase: SecretHandleDto,
}

/// Request to restore a volume protection envelope from its recovery kit.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreVolumeRequest {
    /// Mounted `Clé A` root.
    pub key_a_dir: String,
    /// Operational key `A` identifier, hex.
    pub key_a_id: String,
    /// Recovery code handle staged through `SECRET_UI`.
    pub recovery_code: SecretHandleDto,
    /// New volume passphrase handle staged through `SECRET_UI`.
    pub new_passphrase: SecretHandleDto,
    /// Explicitly replace an existing volume envelope.
    pub confirm_replace: bool,
}

/// Mission creation DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionConfigDto {
    /// 16-byte audit identifier in hex.
    pub audit_id: String,
    /// 16-byte operational key `A` identifier in hex.
    pub key_a_id: String,
    /// 16-byte host asset identifier in hex.
    pub asset_id: String,
    /// Mounted `Clé A` directory.
    pub key_a_dir: String,
    /// Mounted `Clé B` directory.
    pub key_b_dir: String,
    /// Expected DocuSign Envelope ID.
    pub envelope_id: String,
    /// `TEST` or `PRODUCTION`.
    pub environment: String,
    /// `MACOS`, `WINDOWS`, or `OTHER`.
    pub target_os: String,
    /// Exact reference build (optional in TEST, required for production export).
    #[serde(default)]
    pub target_build: Option<String>,
    /// `SIMULATED` (default) or `REAL` — real is `TEST` only.
    #[serde(default = "default_network_mode")]
    pub network_mode: String,
    /// `AUTO` (default), `SIMULATED`, or `REAL` host collectors.
    #[serde(default = "default_collector_mode")]
    pub collector_mode: String,
    /// Simulated free bytes on `Clé A`.
    pub free_bytes: u64,
    /// Execute the real `Backup B` package for laboratory TEST data.
    #[serde(default)]
    pub backup_b_real_test: bool,
    /// Closure profile: `DEMO` (default) or `COMPLETE`.
    #[serde(default)]
    pub closure_profile: aak_core::ClosureProfile,
    /// Previous audit identifier hex, for a follow-up mission.
    #[serde(default)]
    pub previous_audit_id: Option<String>,
}

impl MissionConfigDto {
    /// Converts the DTO into a [`MissionConfig`].
    ///
    /// # Errors
    /// Returns a human-readable message for an invalid hex identifier or unknown environment/OS.
    pub fn into_config(self) -> Result<MissionConfig, String> {
        let key_a_dir = std::path::PathBuf::from(&self.key_a_dir);
        let key_b_dir = std::path::PathBuf::from(&self.key_b_dir);
        if !key_a_dir.is_absolute() || !key_b_dir.is_absolute() {
            return Err("keyA and keyB directories must be absolute".to_owned());
        }
        if key_a_dir == key_b_dir {
            return Err("keyA and keyB directories must differ".to_owned());
        }
        let environment = parse_environment(&self.environment)?;
        let target_build = self
            .target_build
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "TEST_UNSPECIFIED".to_owned());
        if environment == EnvironmentMode::Production
            && (target_build == "TEST_UNSPECIFIED" || target_build.starts_with("TEST"))
        {
            return Err("TARGET_BUILD_REQUIRED".to_owned());
        }
        #[cfg(not(feature = "test-harness"))]
        {
            if self.environment != "PRODUCTION" {
                return Err("TEST_ENVIRONMENT_DISABLED".to_owned());
            }
            if self.network_mode != "REAL" {
                return Err("SIMULATED_NETWORK_DISABLED".to_owned());
            }
            if !matches!(self.collector_mode.as_str(), "AUTO" | "REAL") {
                return Err("SIMULATED_COLLECTORS_DISABLED".to_owned());
            }
            if self.backup_b_real_test {
                return Err("TEST_BACKUP_B_DISABLED".to_owned());
            }
        }
        Ok(MissionConfig {
            audit_id: parse_hex16(&self.audit_id).map_err(|error| format!("auditId: {error}"))?,
            key_a_id: parse_key16(&self.key_a_id).map_err(|error| format!("keyAId: {error}"))?,
            asset_id: parse_asset16(&self.asset_id).map_err(|error| format!("assetId: {error}"))?,
            key_a_dir,
            key_a_root: None,
            key_b_dir,
            envelope_id_expected: self.envelope_id,
            environment,
            target_os: parse_target_os(&self.target_os)?,
            target_build,
            network_mode: parse_network_mode(&self.network_mode)?,
            collector_mode: parse_collector_mode(&self.collector_mode)?,
            free_bytes_available: self.free_bytes,
            backup_b_real_test: self.backup_b_real_test,
            closure_profile: self.closure_profile,
        })
    }
}

/// Mission list request (mounted `Clé A` root).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionListRequest {
    /// Mounted `Clé A` root directory.
    pub key_a_dir: String,
}

/// Next audit due request (mounted `Clé A` root).
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextAuditDueRequest {
    /// Mounted `Clé A` root directory.
    pub key_a_dir: String,
    /// Audit identifier hex.
    pub audit_id: String,
    /// Next audit due date, UTC seconds.
    pub due_utc_s: u64,
}

/// Mission summary for the cockpit list.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MissionSummaryDto {
    /// Audit identifier hex.
    pub audit_id: String,
    /// Asset identifier hex.
    pub asset_id: String,
    /// `ACTIVE`, `ARCHIVED`, or `PURGED`.
    pub state: String,
    /// Creation UTC seconds.
    pub created_at_utc_s: u64,
    /// Last activity UTC seconds.
    pub last_activity_utc_s: u64,
    /// Closure UTC seconds when known.
    pub closed_at_utc_s: Option<u64>,
    /// Retention deadline (last activity + 12 calendar months).
    pub retention_deadline_utc_s: u64,
    /// Basis label (`LAST_ACTIVITY` in PR3; validated closure basis later).
    pub retention_basis: String,
    /// Optional display name.
    pub display_name: Option<String>,
    /// Monotone audit sequence (v3).
    pub audit_sequence: u32,
    /// Previous audit identifier hex (v3).
    pub previous_audit_id: Option<String>,
    /// License identifier (v3).
    pub license_id: Option<String>,
    /// Next audit due UTC seconds (v3).
    pub next_audit_due_utc_s: Option<u64>,
    /// Report digest hex (v3).
    pub report_digest: Option<String>,
    /// Closure profile (v3).
    pub closure_profile: Option<String>,
}

impl MissionSummaryDto {
    /// Builds a summary from a registry entry.
    #[must_use]
    pub fn from_entry(entry: &MissionEntry) -> Self {
        Self {
            audit_id: hex16(&entry.audit_id),
            asset_id: hex16(&entry.asset_id),
            state: entry.state.label().to_owned(),
            created_at_utc_s: entry.created_at_utc_s,
            last_activity_utc_s: entry.last_activity_utc_s,
            closed_at_utc_s: entry.closed_at_utc_s,
            retention_deadline_utc_s: aak_core::add_calendar_months_utc(
                entry.last_activity_utc_s,
                aak_core::RETENTION_MONTHS,
            ),
            retention_basis: "LAST_ACTIVITY".to_owned(),
            display_name: entry.display_name.clone(),
            audit_sequence: entry.audit_sequence,
            previous_audit_id: entry.previous_audit_id.map(|id| hex16(&id)),
            license_id: entry.license_id.clone(),
            next_audit_due_utc_s: entry.next_audit_due_utc_s,
            report_digest: entry
                .report_digest
                .map(|digest| aak_ports::hex_encode(&digest)),
            closure_profile: entry.closure_profile.clone(),
        }
    }
}

/// Archive request.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveMissionRequest {
    /// Mounted `Clé A` root directory.
    pub key_a_dir: String,
    /// Audit identifier hex.
    pub audit_id: String,
}

/// Purge request. The deletion plan is generated by the backend for the mission directory only.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurgeMissionRequest {
    /// Mounted `Clé A` root directory.
    pub key_a_dir: String,
    /// Audit identifier hex.
    pub audit_id: String,
    /// Director code handle staged through `SECRET_UI`.
    pub director_secret: SecretHandleDto,
    /// Explicit approval of the generated deletion plan.
    pub confirmed: bool,
}

/// Purge result.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurgeMissionDto {
    /// `PURGED`, `UNKNOWN`, or `REFUSED`.
    pub status: String,
    /// Plan digest hex.
    pub plan_digest: String,
    /// Verified locations.
    pub verified_locations: Vec<String>,
}

/// Nested Stage 4 event DTO.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Stage4EventDto {
    /// Next / back to synthesis.
    Next,
    /// Jump to a section.
    JumpToSection {
        /// `S01`..`S07`.
        section: String,
    },
    /// Anchored review from synthesis.
    ReviewFromSynthesis {
        /// `S01`..`S07`.
        section: String,
    },
    /// Select a draft mode.
    SelectModeDraft {
        /// `PAS_A_PAS`, `COMPRENDRE`, `DETAILS`.
        mode: String,
    },
    /// Confirm the selected mode.
    ConfirmMode,
    /// Pedagogical-only interaction.
    PedagogicalInteractionOnly,
    /// Request Stage 5 handoff.
    RequestStage5Handoff,
}

impl Stage4EventDto {
    /// Converts to the core event.
    ///
    /// # Errors
    /// Returns a message for an unknown section or mode.
    pub fn into_event(self) -> Result<Stage4Event, String> {
        Ok(match self {
            Self::Next => Stage4Event::Next,
            Self::JumpToSection { section } => Stage4Event::JumpToSection(parse_section(&section)?),
            Self::ReviewFromSynthesis { section } => {
                Stage4Event::ReviewFromSynthesis(parse_section(&section)?)
            }
            Self::SelectModeDraft { mode } => Stage4Event::SelectModeDraft(parse_mode(&mode)?),
            Self::ConfirmMode => Stage4Event::ConfirmMode,
            Self::PedagogicalInteractionOnly => Stage4Event::PedagogicalInteractionOnly,
            Self::RequestStage5Handoff => Stage4Event::RequestStage5Handoff,
        })
    }
}

/// Typed UI event DTO.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum UiEventDto {
    /// Activate the mission.
    Activate {
        /// Envelope ID.
        envelope_id: String,
    },
    /// Unlock an encrypted order with the command password handle.
    Stage3UnlockOrder {
        /// Opaque command password handle.
        order_passphrase: SecretHandleDto,
    },
    /// Stage 4 event.
    Stage4 {
        /// Nested event.
        event: Stage4EventDto,
    },
    /// D01.
    Stage5D01 {
        /// `FAIBLE`, `MODERE`, `ELEVE`, `TRES_ELEVE`, `NE_SAIT_PAS`.
        risk: String,
    },
    /// D02.
    Stage5D02 {
        /// `SELF` or `OTHER`.
        designation: String,
    },
    /// D03.
    Stage5D03 {
        /// Contradiction flag.
        has_contradiction: bool,
        /// BYOD inclusion flag.
        include_byod: bool,
        /// Declared private/link-local IPv4 CIDRs.
        #[serde(default)]
        authorized_cidrs: Vec<String>,
    },
    /// D04.
    Stage5D04 {
        /// Staged Director code handle.
        director_secret: SecretHandleDto,
    },
    /// D05.
    Stage5D05 {
        /// Confirmation flag.
        confirmed: bool,
    },
    /// D06 issue.
    Stage5D06IssueAuditor,
    /// D06 handover.
    Stage5D06Handover {
        /// `DECLARED_DELIVERED` or `SELF_ACCESS_PREPARED`.
        handover: String,
    },
    /// D07.
    Stage5D07AuditorEntry {
        /// Staged Auditor code handle.
        auditor_secret: SecretHandleDto,
    },
    /// Re-authenticate an existing Director session after reopening a mission.
    ResumeDirector {
        /// Staged Director code handle.
        director_secret: SecretHandleDto,
    },
    /// Re-authenticate an existing Auditor session after reopening a mission.
    ResumeAuditor {
        /// Staged Auditor code handle.
        auditor_secret: SecretHandleDto,
    },
    /// Reconcile an interrupted side-effecting dispatch.
    ReconcileDispatch,
    /// Director unlock.
    UnlockSession {
        /// Staged Director code handle.
        director_secret: SecretHandleDto,
    },
    /// Request network preparation.
    Stage5RequestNetworkPreparation,
    /// Approve the network plan.
    Stage6ApproveNetworkPlan,
    /// Import the declared TOML target list selected through the native file picker.
    Stage6ImportTargets {
        /// Selected file bytes (bounded by `MAX_TARGET_FILE_BYTES`).
        content: Vec<u8>,
    },
    /// Observe the local neighbour cache and compare it with declared targets.
    Stage6ObserveTargets,
    /// Confirm observed targets selected by the auditor.
    Stage6ConfirmTargets {
        /// Target IPv4 addresses to confirm.
        addresses: Vec<String>,
    },
    /// Run network discovery and controls.
    Stage6RunNetwork,
    /// Approve and run one separate `R20` identity probe for a declared target.
    Stage6ApproveR20Probe {
        /// Target IPv4 address.
        address: String,
    },
    /// Execute one single-use `R20` approval.
    Stage6ExecuteR20Probe {
        /// Approval identifier.
        approval_id: u64,
    },
    /// Exclude assets from the operational perimeter.
    Stage6ExcludeTargets {
        /// IPv4 addresses chosen by the auditor.
        addresses: Vec<String>,
    },
    /// Resolve a MAC conflict.
    Stage6ResolveMacConflict {
        /// IPv4 address.
        address: String,
        /// Adopt the observed MAC (`true`) or exclude the asset (`false`).
        adopt_observed: bool,
    },
    /// Close with explicit partial coverage.
    Stage6CloseNetworkPartial,
    /// Continue in host-only mode when the network phase is blocked.
    Stage6DeclareHostOnly {
        /// Reason code recorded with the reserve.
        reason_code: u16,
    },
    /// Review an exclusion inherited from the previous audit.
    Stage6ReviewExclusion {
        /// Previous device identifier.
        device_id: u32,
        /// `keep` or `lift`.
        review: String,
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
    /// Add a declared device to a room.
    Stage6AddDeclaredDevice {
        /// Room identifier.
        room_id: u16,
        /// Display label.
        label: String,
        /// Optional IPv4 address.
        ipv4: Option<String>,
        /// Optional MAC address.
        mac: Option<String>,
        /// Optional serial number.
        serial: Option<String>,
        /// Device type code (`UNKNOWN` for "Je ne sais pas").
        #[serde(default)]
        device_type: String,
    },
    /// Confirm a parc device as an audited host.
    Stage6ConfirmParcDevice {
        /// Device identifier.
        device_id: u32,
        /// Optional host asset identifier (32 hex characters).
        asset_id: Option<String>,
    },
    /// Move a parc device to another room.
    Stage6MoveParcDevice {
        /// Device identifier.
        device_id: u32,
        /// Target room identifier.
        room_id: u16,
    },
    /// Rename a parc device.
    Stage6RenameParcDevice {
        /// Device identifier.
        device_id: u32,
        /// New display label.
        label: String,
    },
    /// Exclude a parc device with a mandatory reason.
    Stage6ExcludeParcDevice {
        /// Device identifier.
        device_id: u32,
        /// Exclusion reason.
        reason: String,
    },
    /// Reconcile the parc with the current R19 observations.
    Stage6SyncParc,
    /// Include a local host in the audit perimeter.
    Stage7IncludeHost {
        /// Host asset identifier (32 hex characters).
        asset_id: String,
        /// Display name.
        display_name: String,
        /// Observed hostname.
        hostname: String,
        /// Observed hardware identifier.
        hardware_id: String,
    },
    /// Mark a host module as reviewed.
    Stage7ReviewModule {
        /// Host slot.
        slot: u16,
        /// Module index (`0..=7`).
        module: u8,
    },
    /// Record a per-host module decision.
    Stage7RecordDecision {
        /// Host slot.
        slot: u16,
        /// G-01 rule identifier.
        rule_id: u16,
        /// `FIX_NOW`, `LATER`, or `DO_NOT_FIX`.
        decision: String,
        /// Optional mandatory justification for `LATER` / `DO_NOT_FIX`.
        justification: Option<String>,
    },
    /// Submit the attributed H26 restore-test declaration.
    Stage7SubmitH26Declaration {
        /// Declared backup reference.
        backup_ref: String,
        /// Declared restore-test date (UTC seconds).
        test_date_utc_s: u64,
        /// Optional local proof reference.
        evidence_ref: Option<String>,
        /// Declared result text.
        result: String,
        /// Declared restore scope text.
        scope: String,
    },
    /// Run the read-only M01 update availability check.
    Stage7CheckUpdates,
    /// Run host baseline.
    Stage7RunBaseline,
    /// Propose one `EC` remediation.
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
    /// Enter safe pause.
    PauseSafe,
    /// Leave safe pause.
    ResumeSafe,
    /// Declare an approved manual (`AM`) action as performed.
    Stage7DeclareManualAction {
        /// Action identifier.
        action_id: u32,
    },
    /// Recontrol a declared manual (`AM`) action.
    Stage7RecontrolManualAction {
        /// Action identifier.
        action_id: u32,
    },
    /// Prepare report.
    Stage8PrepareReport,
    /// Record a proposed action.
    Stage8RecordAction {
        /// G-01 rule identifiers.
        finding_rule_ids: Vec<u16>,
        /// `CORRECTION_TECHNIQUE`, `MESURE_ORGANISATIONNELLE`, ...
        kind: String,
        /// `AM`, `EC`, or `HV1`.
        mode: String,
        /// Optional proposal justification.
        justification: Option<String>,
    },
    /// Confirm an action.
    Stage8ConfirmAction {
        /// Action identifier.
        action_id: u32,
    },
    /// Confirm a risk-acceptance action as Director.
    Stage8DirectorConfirmAction {
        /// Action identifier.
        action_id: u32,
        /// Fresh Director code handle.
        director_secret: SecretHandleDto,
    },
    /// Refuse an action.
    Stage8RefuseAction {
        /// Action identifier.
        action_id: u32,
        /// Mandatory justification.
        justification: String,
    },
    /// Defer an action.
    Stage8DeferAction {
        /// Action identifier.
        action_id: u32,
        /// Mandatory justification.
        justification: String,
    },
    /// Submit candidate.
    Stage8SubmitCandidate,
    /// Director validation.
    Stage8ValidateDirector {
        /// Candidate digest in hex.
        presented_candidate_digest: String,
        /// Fresh Director code handle.
        director_secret: SecretHandleDto,
    },
    /// Prepare deliverables.
    Stage8PrepareDeliverables,
    /// Publish deliverables.
    Stage8PublishDeliverables,
    /// Reveal export secret.
    Stage8RevealExportSecret,
    /// Close export secret.
    Stage8CloseExportSecret,
    /// Backup B and close.
    Stage8BackupAndClose,
    /// Standalone v2 Backup B with a staged passphrase.
    Stage8BackupAndCloseWithPassphrase {
        /// Staged Backup B passphrase handle.
        backup_passphrase: SecretHandleDto,
    },
}

impl UiEventDto {
    /// Converts to the orchestrator event.
    ///
    /// # Errors
    /// Returns a message for an invalid enum string or digest.
    pub fn into_event(self) -> Result<UiEvent, String> {
        Ok(match self {
            Self::Activate { envelope_id } => UiEvent::Activate { envelope_id },
            Self::Stage3UnlockOrder { order_passphrase } => UiEvent::Stage3UnlockOrder {
                order_passphrase: order_passphrase.into(),
            },
            Self::Stage4 { event } => UiEvent::Stage4(event.into_event()?),
            Self::Stage5D01 { risk } => UiEvent::Stage5D01 {
                risk: parse_risk(&risk)?,
            },
            Self::Stage5D02 { designation } => UiEvent::Stage5D02 {
                kind: parse_designation(&designation)?,
            },
            Self::Stage5D03 {
                has_contradiction,
                include_byod,
                authorized_cidrs,
            } => UiEvent::Stage5D03 {
                has_contradiction,
                include_byod,
                authorized_cidrs: authorized_cidrs
                    .iter()
                    .map(|value| parse_cidr(value))
                    .collect::<Result<Vec<_>, _>>()?,
            },
            Self::Stage5D04 { director_secret } => UiEvent::Stage5D04 {
                director_secret: director_secret.into(),
            },
            Self::Stage5D05 { confirmed } => UiEvent::Stage5D05 { confirmed },
            Self::Stage5D06IssueAuditor => UiEvent::Stage5D06IssueAuditor,
            Self::Stage5D06Handover { handover } => UiEvent::Stage5D06Handover {
                handover: parse_handover(&handover)?,
            },
            Self::Stage5D07AuditorEntry { auditor_secret } => UiEvent::Stage5D07AuditorEntry {
                auditor_secret: auditor_secret.into(),
            },
            Self::ResumeDirector { director_secret } => UiEvent::ResumeDirector {
                director_secret: director_secret.into(),
            },
            Self::ResumeAuditor { auditor_secret } => UiEvent::ResumeAuditor {
                auditor_secret: auditor_secret.into(),
            },
            Self::ReconcileDispatch => UiEvent::ReconcileDispatch,
            Self::UnlockSession { director_secret } => UiEvent::UnlockSession {
                director_secret: director_secret.into(),
            },
            Self::Stage5RequestNetworkPreparation => UiEvent::Stage5RequestNetworkPreparation,
            Self::Stage6ApproveNetworkPlan => UiEvent::Stage6ApproveNetworkPlan,
            Self::Stage6ImportTargets { content } => UiEvent::Stage6ImportTargets { content },
            Self::Stage6ObserveTargets => UiEvent::Stage6ObserveTargets,
            Self::Stage6ConfirmTargets { addresses } => UiEvent::Stage6ConfirmTargets { addresses },
            Self::Stage6RunNetwork => UiEvent::Stage6RunNetwork,
            Self::Stage6ApproveR20Probe { address } => UiEvent::Stage6ApproveR20Probe { address },
            Self::Stage6ExecuteR20Probe { approval_id } => {
                UiEvent::Stage6ExecuteR20Probe { approval_id }
            }
            Self::Stage6ExcludeTargets { addresses } => UiEvent::Stage6ExcludeTargets { addresses },
            Self::Stage6ResolveMacConflict {
                address,
                adopt_observed,
            } => UiEvent::Stage6ResolveMacConflict {
                address,
                adopt_observed,
            },
            Self::Stage6CloseNetworkPartial => UiEvent::Stage6CloseNetworkPartial,
            Self::Stage6DeclareHostOnly { reason_code } => {
                UiEvent::Stage6DeclareHostOnly { reason_code }
            }
            Self::Stage6ReviewExclusion { device_id, review } => {
                let review = match review.as_str() {
                    "keep" => crate::orchestrator::ExclusionReview::Keep,
                    "lift" => crate::orchestrator::ExclusionReview::Lift,
                    other => return Err(format!("unknown exclusion review: {other}")),
                };
                UiEvent::Stage6ReviewExclusion { device_id, review }
            }
            Self::Stage6AddRoom { name } => UiEvent::Stage6AddRoom { name },
            Self::Stage6SetRoomLayout {
                room_id,
                x,
                y,
                floor,
                tone,
                alert_count,
            } => UiEvent::Stage6SetRoomLayout {
                room_id,
                x,
                y,
                floor,
                tone,
                alert_count,
            },
            Self::Stage6AddDeclaredDevice {
                room_id,
                label,
                ipv4,
                mac,
                serial,
                device_type,
            } => UiEvent::Stage6AddDeclaredDevice {
                room_id,
                label,
                ipv4,
                mac,
                serial,
                device_type: if device_type.is_empty() {
                    "UNKNOWN".to_owned()
                } else {
                    device_type
                },
            },
            Self::Stage6ConfirmParcDevice {
                device_id,
                asset_id,
            } => UiEvent::Stage6ConfirmParcDevice {
                device_id,
                asset_id,
            },
            Self::Stage6MoveParcDevice { device_id, room_id } => {
                UiEvent::Stage6MoveParcDevice { device_id, room_id }
            }
            Self::Stage6RenameParcDevice { device_id, label } => {
                UiEvent::Stage6RenameParcDevice { device_id, label }
            }
            Self::Stage6ExcludeParcDevice { device_id, reason } => {
                UiEvent::Stage6ExcludeParcDevice { device_id, reason }
            }
            Self::Stage6SyncParc => UiEvent::Stage6SyncParc,
            Self::Stage7IncludeHost {
                asset_id,
                display_name,
                hostname,
                hardware_id,
            } => UiEvent::Stage7IncludeHost {
                asset_id: parse_hex16(&asset_id)?.0,
                display_name,
                hostname,
                hardware_id,
            },
            Self::Stage7ReviewModule { slot, module } => {
                UiEvent::Stage7ReviewModule { slot, module }
            }
            Self::Stage7RecordDecision {
                slot,
                rule_id,
                decision,
                justification,
            } => UiEvent::Stage7RecordDecision {
                slot,
                rule_id,
                decision,
                justification,
            },
            Self::Stage7SubmitH26Declaration {
                backup_ref,
                test_date_utc_s,
                evidence_ref,
                result,
                scope,
            } => UiEvent::Stage7SubmitH26Declaration {
                declaration: H26DeclarationInput {
                    backup_ref,
                    test_date_utc_s,
                    evidence_ref,
                    result,
                    scope,
                },
            },
            Self::Stage7CheckUpdates => UiEvent::Stage7CheckUpdates,
            Self::Stage7RunBaseline => UiEvent::Stage7RunBaseline,
            Self::Stage7ProposeEc {
                remediation,
                profile,
                sid,
                rule_name,
            } => UiEvent::Stage7ProposeEc {
                remediation,
                profile,
                sid,
                rule_name,
            },
            Self::Stage7ProposeEcTarget {
                remediation,
                target,
            } => UiEvent::Stage7ProposeEcTarget {
                remediation,
                target,
            },
            Self::Stage7ApproveEc => UiEvent::Stage7ApproveEc,
            Self::Stage7AttestNoPolicyConflict { source_ref } => {
                UiEvent::Stage7AttestNoPolicyConflict { source_ref }
            }
            Self::Stage7ExecuteEc => UiEvent::Stage7ExecuteEc,
            Self::Stage7RollbackEc => UiEvent::Stage7RollbackEc,
            Self::PauseSafe => UiEvent::PauseSafe,
            Self::ResumeSafe => UiEvent::ResumeSafe,
            Self::Stage7DeclareManualAction { action_id } => {
                UiEvent::Stage7DeclareManualAction { action_id }
            }
            Self::Stage7RecontrolManualAction { action_id } => {
                UiEvent::Stage7RecontrolManualAction { action_id }
            }
            Self::Stage8PrepareReport => UiEvent::Stage8PrepareReport,
            Self::Stage8RecordAction {
                finding_rule_ids,
                kind,
                mode,
                justification,
            } => UiEvent::Stage8RecordAction {
                finding_rule_ids,
                kind: parse_action_kind(&kind)?,
                mode: parse_action_mode(&mode)?,
                justification,
            },
            Self::Stage8ConfirmAction { action_id } => UiEvent::Stage8ConfirmAction { action_id },
            Self::Stage8DirectorConfirmAction {
                action_id,
                director_secret,
            } => UiEvent::Stage8DirectorConfirmAction {
                action_id,
                director_secret: director_secret.into(),
            },
            Self::Stage8RefuseAction {
                action_id,
                justification,
            } => UiEvent::Stage8RefuseAction {
                action_id,
                justification,
            },
            Self::Stage8DeferAction {
                action_id,
                justification,
            } => UiEvent::Stage8DeferAction {
                action_id,
                justification,
            },
            Self::Stage8SubmitCandidate => UiEvent::Stage8SubmitCandidate,
            Self::Stage8ValidateDirector {
                presented_candidate_digest,
                director_secret,
            } => UiEvent::Stage8ValidateDirector {
                presented_candidate_digest: parse_hex32(&presented_candidate_digest)
                    .map_err(|error| format!("presentedCandidateDigest: {error}"))?,
                director_secret: director_secret.into(),
            },
            Self::Stage8PrepareDeliverables => UiEvent::Stage8PrepareDeliverables,
            Self::Stage8PublishDeliverables => UiEvent::Stage8PublishDeliverables,
            Self::Stage8RevealExportSecret => UiEvent::Stage8RevealExportSecret,
            Self::Stage8CloseExportSecret => UiEvent::Stage8CloseExportSecret,
            Self::Stage8BackupAndClose => UiEvent::Stage8BackupAndClose,
            Self::Stage8BackupAndCloseWithPassphrase { backup_passphrase } => {
                UiEvent::Stage8BackupAndCloseWithPassphrase {
                    backup_passphrase: backup_passphrase.into(),
                }
            }
        })
    }
}

/// Coverage DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageDto {
    /// Numerator.
    pub numerator: u32,
    /// Denominator.
    pub denominator: u32,
    /// Scope integrity.
    pub scope_integrity_valid: bool,
    /// 70% threshold.
    pub threshold_met: bool,
    /// Proven unfavorable count.
    pub proven_unfavorable_count: u32,
}

impl From<GlobalHostCoverage> for CoverageDto {
    fn from(value: GlobalHostCoverage) -> Self {
        Self {
            numerator: value.numerator,
            denominator: value.denominator,
            scope_integrity_valid: value.scope_integrity_valid,
            threshold_met: value.threshold_met,
            proven_unfavorable_count: value.proven_unfavorable_count,
        }
    }
}

/// One report finding exposed to the action-plan UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FindingDto {
    /// Host asset attributed to the finding, as hex.
    pub host_asset_id: Option<String>,
    /// G-01 rule identifier.
    pub rule_id: u16,
    /// Host module (`1..=8`), or `0` for a network finding.
    pub module: u8,
    /// Control family (`HOST` or `NETWORK`).
    pub family: String,
    /// Host control code (`1..=26`) or network control code (`201..=224`).
    pub control_code: u8,
    /// Priority code.
    pub priority_code: u8,
    /// Covered.
    pub covered: bool,
    /// Unfavorable.
    pub unfavorable: bool,
}

impl From<aak_core::ReportFinding> for FindingDto {
    fn from(value: aak_core::ReportFinding) -> Self {
        let network = value.control_code >= 201;
        let module = if network {
            0
        } else {
            aak_ports::HostControlId::from_index(value.control_code.saturating_sub(1))
                .map_or(0, |control| {
                    aak_ports::HostModule::from_control(control) as u8
                })
        };
        Self {
            host_asset_id: value.host_asset_id.map(|host| aak_ports::hex_encode(&host)),
            rule_id: value.rule_id,
            module,
            family: if network { "NETWORK" } else { "HOST" }.to_owned(),
            control_code: value.control_code,
            priority_code: value.priority_code,
            covered: value.covered,
            unfavorable: value.unfavorable,
        }
    }
}

/// One action-plan record exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDto {
    /// Action identifier.
    pub action_id: u32,
    /// G-01 rule identifiers.
    pub finding_rule_ids: Vec<u16>,
    /// Stable action kind code.
    pub kind_code: u8,
    /// Action kind label (display only).
    pub kind: String,
    /// Stable execution mode code.
    pub mode_code: u8,
    /// Execution mode label (display only).
    pub mode: String,
    /// Stable status code.
    pub status_code: u8,
    /// Status label (display only).
    pub status: String,
    /// Proposal justification, if any.
    pub proposal_justification: Option<String>,
    /// Decision justification, if any.
    pub decision_justification: Option<String>,
    /// Actor code that confirmed the action, if any.
    pub confirmed_by: Option<u8>,
    /// Actor code that recorded the last decision, if any.
    pub decided_by: Option<u8>,
    /// Host asset attributed to the action, if any.
    pub host_asset_id: Option<String>,
    /// Whether the action is confirmed.
    pub confirmed: bool,
    /// Creation timestamp.
    pub created_at_utc_s: u64,
    /// Last update timestamp.
    pub updated_at_utc_s: u64,
    /// Manual declaration timestamp, if declared done by a human.
    pub manual_declared_at_utc_s: Option<u64>,
    /// Independent recontrol timestamp, if manually verified.
    pub manual_verified_at_utc_s: Option<u64>,
}

impl From<&aak_core::ActionRecord> for ActionDto {
    fn from(value: &aak_core::ActionRecord) -> Self {
        let manual_status = if value.mode == aak_core::ActionExecutionMode::Am
            && value.manual_declared_at_utc_s.is_some()
        {
            if value.manual_verified_at_utc_s.is_some() {
                Some("MANUAL_VERIFIED_DISTINCT")
            } else {
                Some("MANUAL_DECLARED_UNVERIFIED")
            }
        } else {
            None
        };
        Self {
            action_id: value.action_id,
            finding_rule_ids: value.finding_rule_ids.clone(),
            kind_code: value.kind as u8,
            kind: format!("{:?}", value.kind),
            mode_code: value.mode as u8,
            mode: format!("{:?}", value.mode),
            status_code: value.status as u8,
            status: manual_status.map_or_else(|| format!("{:?}", value.status), ToOwned::to_owned),
            proposal_justification: value.proposal_justification.clone(),
            decision_justification: value.decision_justification.clone(),
            confirmed_by: value.confirmed_by,
            decided_by: value.decided_by,
            host_asset_id: value.host_asset_id.map(|host| aak_ports::hex_encode(&host)),
            confirmed: value.confirmed_by.is_some(),
            created_at_utc_s: value.created_at_utc_s,
            updated_at_utc_s: value.updated_at_utc_s,
            manual_declared_at_utc_s: value.manual_declared_at_utc_s,
            manual_verified_at_utc_s: value.manual_verified_at_utc_s,
        }
    }
}

const fn closure_gate_label(gate: ClosureGate) -> &'static str {
    match gate {
        ClosureGate::ReportValidated => "REPORT_VALIDATED",
        ClosureGate::DeliverablesPublishedVerified => "DELIVERABLES_PUBLISHED_VERIFIED",
        ClosureGate::SecretDestroyed => "SECRET_DESTROYED",
        ClosureGate::BackupVerified => "BACKUP_VERIFIED",
        ClosureGate::NoPendingUncertainty => "NO_PENDING_UNCERTAINTY",
        ClosureGate::NoBlockingIncident => "NO_BLOCKING_INCIDENT",
        ClosureGate::CapabilityManifestComplete => "CAPABILITY_MANIFEST_COMPLETE",
        ClosureGate::F1MacOsPassed => "F1_MAC_OS_PASSED",
        ClosureGate::F1WindowsPassed => "F1_WINDOWS_PASSED",
        ClosureGate::F2IncidentsCovered => "F2_INCIDENTS_COVERED",
        ClosureGate::F3BilanSigned => "F3_BILAN_SIGNED",
        ClosureGate::RetentionApplied => "RETENTION_APPLIED",
        ClosureGate::DeletionPlanRecorded => "DELETION_PLAN_RECORDED",
        ClosureGate::QualificationComplete => "QUALIFICATION_COMPLETE",
    }
}

const fn closure_status_label(status: GateStatus) -> &'static str {
    match status {
        GateStatus::Passed => "PASSED",
        GateStatus::PassedWithReserve => "PASSED_WITH_RESERVE",
        GateStatus::Deferred => "DEFERRED",
        GateStatus::Missing => "MISSING",
        GateStatus::Failed => "FAILED",
        GateStatus::NotApplicable => "NOT_APPLICABLE",
    }
}

/// One `R19` comparison row exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetObservationDto {
    /// IPv4 address.
    pub ipv4: String,
    /// Observed MAC, if any.
    pub mac: Option<String>,
    /// `CONFIRMED`, `CONFLICT`, `TO_QUALIFY`, `OBSERVED_CONFIRMED`, or `TO_IDENTIFY`.
    pub status: String,
}

/// One host session exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostSessionViewDto {
    /// Slot.
    pub slot: u16,
    /// Asset id hex.
    pub asset_id: String,
    /// Display name.
    pub display_name: String,
    /// Lifecycle state label.
    pub state: String,
    /// Host status label.
    pub status: String,
    /// Recorded control count.
    pub record_len: u8,
    /// Reviewed module mask.
    pub review_mask: u8,
    /// Whether the physical host identity was confirmed.
    pub identity_verified: bool,
}

impl From<HostSessionView> for HostSessionViewDto {
    fn from(value: HostSessionView) -> Self {
        Self {
            slot: value.slot,
            asset_id: aak_ports::hex_encode(&value.asset_id),
            display_name: value.display_name,
            state: value.state.to_owned(),
            status: value.status.to_owned(),
            record_len: value.record_len,
            review_mask: value.review_mask,
            identity_verified: value.identity_verified,
        }
    }
}

/// One parc room exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcRoomViewDto {
    /// Room id.
    pub id: u16,
    /// Display name.
    pub name: String,
    /// Display order.
    pub order: u16,
    /// Plan X coordinate.
    pub x: Option<u16>,
    /// Plan Y coordinate.
    pub y: Option<u16>,
    /// Floor number.
    pub floor: Option<i8>,
    /// Display tone.
    pub tone: Option<u8>,
    /// Declared alert count.
    pub alert_count: Option<u16>,
}

/// One parc device exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcDeviceViewDto {
    /// Device id.
    pub id: u32,
    /// Room id.
    pub room_id: u16,
    /// Display label.
    pub label: String,
    /// Declared device type code.
    pub device_type: String,
    /// Asset id hex, when confirmed.
    pub asset_id: Option<String>,
    /// IPv4 text.
    pub ipv4: Option<String>,
    /// MAC text.
    pub mac: Option<String>,
    /// Serial number.
    pub serial: Option<String>,
    /// Source label.
    pub source: String,
    /// State label.
    pub state: String,
    /// Exclusion reason.
    pub exclusion_reason: Option<String>,
}

/// Parc view exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcViewDto {
    /// Rooms.
    pub rooms: Vec<ParcRoomViewDto>,
    /// Devices.
    pub devices: Vec<ParcDeviceViewDto>,
}

/// One rescan change exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RescanChangeDto {
    /// `nouveau`, `disparu`, or `modifie`.
    pub kind: String,
    /// Device name.
    pub name: String,
    /// Human-readable detail.
    pub detail: String,
}

/// One exclusion inherited from the previous audit.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RescanExclusionDto {
    /// Previous device id.
    pub device_id: u32,
    /// Device name.
    pub name: String,
    /// Previous exclusion reason.
    pub reason: String,
    /// Whether a current device matches it.
    pub matched: bool,
    /// `keep`, `lift`, or `null`.
    pub review: Option<String>,
}

/// Rescan comparison exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RescanDto {
    /// Whether a previous audit snapshot was readable.
    pub available: bool,
    /// Changes.
    pub changes: Vec<RescanChangeDto>,
    /// Previous exclusions.
    pub exclusions: Vec<RescanExclusionDto>,
}

impl From<ParcView> for ParcViewDto {
    fn from(value: ParcView) -> Self {
        Self {
            rooms: value
                .rooms
                .into_iter()
                .map(|room: ParcRoomView| ParcRoomViewDto {
                    id: room.id,
                    name: room.name,
                    order: room.order,
                    x: room.x,
                    y: room.y,
                    floor: room.floor,
                    tone: room.tone,
                    alert_count: room.alert_count,
                })
                .collect(),
            devices: value
                .devices
                .into_iter()
                .map(|device: ParcDeviceView| ParcDeviceViewDto {
                    id: device.id,
                    room_id: device.room_id,
                    label: device.label,
                    device_type: device.device_type.to_owned(),
                    asset_id: device
                        .asset_id
                        .map(|asset| aak_ports::hex_encode(asset.as_slice())),
                    ipv4: device
                        .ipv4
                        .map(|ipv4| std::net::Ipv4Addr::from(ipv4).to_string()),
                    mac: device.mac.map(|mac| aak_ports::hex_encode(mac.as_slice())),
                    serial: device.serial,
                    source: device.source.to_owned(),
                    state: device.state.to_owned(),
                    exclusion_reason: device.exclusion_reason,
                })
                .collect(),
        }
    }
}

/// One report section exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportSectionViewDto {
    /// Stable id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Lines.
    pub lines: Vec<String>,
}

impl From<ReportSectionView> for ReportSectionViewDto {
    fn from(value: ReportSectionView) -> Self {
        Self {
            id: value.id.to_owned(),
            title: value.title.to_owned(),
            lines: value.lines,
        }
    }
}

/// Signed order recap exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderRecapDto {
    /// Order id.
    pub order_id: String,
    /// Company.
    pub company: String,
    /// Director.
    pub director: String,
    /// Contract reference.
    pub contract_reference: String,
    /// Document count.
    pub documents: usize,
    /// Product.
    pub product: String,
    /// License days.
    pub license_days: u16,
}

impl From<OrderRecapView> for OrderRecapDto {
    fn from(value: OrderRecapView) -> Self {
        Self {
            order_id: value.order_id,
            company: value.company,
            director: value.director,
            contract_reference: value.contract_reference,
            documents: value.documents,
            product: value.product,
            license_days: value.license_days,
        }
    }
}

impl From<aak_core::TargetObservation> for TargetObservationDto {
    fn from(value: aak_core::TargetObservation) -> Self {
        let status = match value.status {
            aak_core::TargetObservationStatus::Confirmed => "CONFIRMED",
            aak_core::TargetObservationStatus::Conflict => "CONFLICT",
            aak_core::TargetObservationStatus::ToQualify => "TO_QUALIFY",
            aak_core::TargetObservationStatus::ObservedConfirmed => "OBSERVED_CONFIRMED",
            aak_core::TargetObservationStatus::ToIdentify => "TO_IDENTIFY",
            aak_core::TargetObservationStatus::Excluded => "EXCLUDED",
        };
        Self {
            ipv4: std::net::Ipv4Addr::from(value.ipv4).to_string(),
            mac: value.mac.map(aak_ports::format_mac_address),
            status: status.to_string(),
        }
    }
}

/// Secret-free compiled EC qualification DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcQualificationDto {
    /// Target OS of the compiled manifest.
    pub os: String,
    /// Reference build compiled into the candidate.
    pub build: String,
    /// Persisted evidence digest, if the mission was opened under a qualified build.
    pub evidence_digest: Option<String>,
    /// Qualified `REMxx` labels.
    pub actions: Vec<String>,
    /// Whether the running host build matches the reference build.
    pub host_build_matches: bool,
    /// Whether the privileged macOS helper is available.
    pub helper_available: bool,
}

/// One `EC` outcome exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcOutcomeViewDto {
    /// `REMxx` label.
    pub remediation: String,
    /// Lifecycle status label.
    pub status: String,
    /// Independent verification succeeded.
    pub verified: bool,
    /// Rollback recorded.
    pub rolled_back: bool,
    /// Evidence digest hex.
    pub evidence_sha: String,
}

/// One `R20` approval exposed to the cockpit.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct R20ApprovalViewDto {
    /// Unique approval identifier.
    pub approval_id: u64,
    /// Target IPv4 text.
    pub target_ipv4: String,
    /// Scope version.
    pub scope_version: u32,
    /// Creation UTC seconds.
    pub created_at_utc_s: u64,
    /// Consumption UTC seconds, if used.
    pub consumed_at_utc_s: Option<u64>,
}

/// Secret-free UI projection DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiProjectionDto {
    /// Phase.
    pub phase: String,
    /// Signed order status.
    pub order_status: String,
    /// Signed order recap.
    pub order_recap: Option<OrderRecapDto>,
    /// Full company profile for `AAK-ORDER-V2`, when available.
    pub company: Option<crate::order_v2::CompanyProfile>,
    /// Volume-level license record, if present.
    pub license: Option<crate::license::LicenseRecord>,
    /// Screen gates computed by the license policy.
    pub gates: Vec<crate::license::ScreenGateDto>,
    /// Route stage.
    pub route_stage: u8,
    /// Actor.
    pub actor: String,
    /// Accompaniment mode.
    pub accompaniment_mode: String,
    /// Stage 4 section.
    pub stage4_section: String,
    /// Confirmed Stage 4 mode.
    pub stage4_confirmed_mode: String,
    /// Stage 5 completed.
    pub stage5_completed: bool,
    /// D01 done.
    pub stage5_d01_done: bool,
    /// D02 done.
    pub stage5_d02_done: bool,
    /// Auditor designation (`SELF` or `OTHER`), if recorded.
    pub auditor_mode: Option<String>,
    /// D03 done.
    pub stage5_d03_done: bool,
    /// D04 done.
    pub stage5_d04_done: bool,
    /// D05 done.
    pub stage5_d05_done: bool,
    /// D06 issued.
    pub stage5_d06_issued: bool,
    /// D06 handover.
    pub stage5_d06_handed_over: bool,
    /// D07 done.
    pub stage5_d07_done: bool,
    /// Director session authenticated.
    pub director_session_active: bool,
    /// Auditor session authenticated.
    pub auditor_session_active: bool,
    /// Auditor resume available.
    pub auditor_resume_available: bool,
    /// Auditor code expired.
    pub auditor_code_expired: bool,
    /// Auditor renewal required.
    pub auditor_renewal_required: bool,
    /// Recovery required.
    pub recovery_required: bool,
    /// Recovery intent id.
    pub recovery_intent_id: Option<u64>,
    /// Candidate digest hex.
    pub candidate_digest: String,
    /// Network assets.
    pub network_assets: u16,
    /// Declared or confirmed targets.
    pub network_targets: u16,
    /// `R19` comparison rows.
    pub target_observations: Vec<TargetObservationDto>,
    /// `SIMULATED` or `REAL`.
    pub network_mode: String,
    /// Whether the process has the administrator/root token.
    pub elevated: bool,
    /// `IDLE`, `RUNNING`, `PAUSED_AWAITING_DECISION`, or `COMPLETED`.
    pub network_pass_state: String,
    /// Current or last pass index.
    pub network_pass_index: u16,
    /// Executed pairs.
    pub network_pairs_done: u16,
    /// Total pairs.
    pub network_pairs_total: u16,
    /// Whether the degraded host-only path was taken.
    pub host_only_path: bool,
    /// Whether an `EC` proposal is pending.
    pub ec_proposal_present: bool,
    /// Whether the pending `EC` proposal was explicitly approved.
    pub ec_proposal_approved: bool,
    /// Whether the pending `EC` proposal was already executed (approval consumed).
    pub ec_proposal_consumed: bool,
    /// Whether the `EC` executor accepted and applied the write.
    pub ec_proposal_applied: bool,
    /// Risk class of the pending proposal.
    pub ec_proposal_risk_class: Option<u8>,
    /// Target kind code of the pending proposal.
    pub ec_proposal_target_kind: Option<u8>,
    /// Exact non-secret target of the pending proposal.
    pub ec_proposal_target: Option<crate::snapshot::EcTargetDto>,
    /// Compiled EC qualification.
    pub ec_qualification: EcQualificationDto,
    /// Verified `EC` count.
    pub ec_verified_count: u16,
    /// Rolled-back `EC` count.
    pub ec_rolled_back_count: u16,
    /// Persisted `EC` outcome history.
    pub ec_outcomes: Vec<EcOutcomeViewDto>,
    /// Whether a one-time Recovery key is pending.
    pub recovery_key_pending: bool,
    /// Canonical target list digest, if imported.
    pub target_list_digest: Option<String>,
    /// Included hosts.
    pub host_included: u16,
    /// Per-host sessions.
    pub host_sessions: Vec<HostSessionViewDto>,
    /// Rooms and devices.
    pub parc: ParcViewDto,
    /// Rescan comparison with the previous audit.
    pub rescan: RescanDto,
    /// Nine report sections.
    pub report_sections: Vec<ReportSectionViewDto>,
    /// H26 declaration present.
    pub h26_declaration_present: bool,
    /// H26 declared test date.
    pub h26_declaration_test_date_utc_s: Option<u64>,
    /// H26 declaration record date.
    pub h26_declaration_declared_at_utc_s: Option<u64>,
    /// H26 declaration digest hex.
    pub h26_declaration_digest: Option<String>,
    /// Report findings available for an action.
    pub findings: Vec<FindingDto>,
    /// Action plan.
    pub actions: Vec<ActionDto>,
    /// Coverage.
    pub host_coverage: CoverageDto,
    /// Report state.
    pub report_state: String,
    /// Stage 8 state.
    pub step8_state: String,
    /// Export state.
    pub export_state: String,
    /// Backup B state.
    pub backup_b_state: String,
    /// Secret deadline.
    pub secret_deadline_mono_ms: Option<u64>,
    /// Secret remaining milliseconds.
    pub secret_remaining_ms: Option<u64>,
    /// Export-secret session active.
    pub secret_session_active: bool,
    /// Export-secret session remaining milliseconds.
    pub secret_session_remaining_ms: Option<u64>,
    /// Session locked.
    pub session_locked: bool,
    /// One-time volume recovery code handle, present only when a kit was just created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_recovery_handle: Option<SecretHandleDto>,
    /// Notices.
    pub notices: Vec<String>,
    /// Test mode.
    pub simulated: bool,
    /// Real evidence present.
    pub real_evidence: bool,
    /// Simulated evidence present.
    pub simulated_evidence: bool,
    /// Network plan approved.
    pub network_plan_approved: bool,
    /// Whether the mission is in safe pause.
    pub safe_paused: bool,
    /// Single-use `R20` approvals.
    pub r20_approvals: Vec<R20ApprovalViewDto>,
    /// Export secret available.
    pub export_secret_available: bool,
    /// Auditor handover pending.
    pub handover_pending: bool,
    /// Configured closure profile.
    pub closure_profile: String,
    /// Closure checklist or persisted record gates.
    pub closure_gates: Vec<ClosureGateDto>,
    /// Explicit reserve codes.
    pub closure_reserves: Vec<u16>,
    /// Whether a closure record is persisted.
    pub closure_record_present: bool,
    /// Closure timestamp (UTC seconds).
    pub closure_closed_at_utc_s: Option<u64>,
    /// Retention expiry (UTC seconds), if supplied by policy.
    pub closure_retention_expires_utc_s: Option<u64>,
    /// Whether the M01 update availability check was performed.
    pub update_check_performed: bool,
    /// Update check status label.
    pub update_check_status: String,
    /// Number of proposed updates.
    pub update_check_count: u16,
    /// Update check source label.
    pub update_check_source: String,
    /// H02 support status label.
    pub support_status: String,
    /// Lifecycle finding label, if any.
    pub lifecycle_finding: Option<String>,
}

/// One closure gate exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClosureGateDto {
    /// Gate code.
    pub gate: String,
    /// Gate status.
    pub status: String,
    /// Reserve/detail code.
    pub detail_code: u16,
}

impl From<UiProjection> for UiProjectionDto {
    fn from(value: UiProjection) -> Self {
        Self {
            phase: value.phase.to_string(),
            order_status: value.order_status.to_owned(),
            order_recap: value.order_recap.map(Into::into),
            company: value.company,
            license: value.license,
            gates: value.gates,
            route_stage: value.route_stage,
            actor: value.actor.to_owned(),
            accompaniment_mode: mode_label(value.accompaniment_mode).to_owned(),
            stage4_section: section_label(value.stage4_section).to_owned(),
            stage4_confirmed_mode: mode_label(value.stage4_confirmed_mode).to_owned(),
            stage5_completed: value.stage5_completed,
            stage5_d01_done: value.stage5_d01_done,
            stage5_d02_done: value.stage5_d02_done,
            auditor_mode: value.auditor_mode.map(str::to_owned),
            stage5_d03_done: value.stage5_d03_done,
            stage5_d04_done: value.stage5_d04_done,
            stage5_d05_done: value.stage5_d05_done,
            stage5_d06_issued: value.stage5_d06_issued,
            stage5_d06_handed_over: value.stage5_d06_handed_over,
            stage5_d07_done: value.stage5_d07_done,
            director_session_active: value.director_session_active,
            auditor_session_active: value.auditor_session_active,
            auditor_resume_available: value.auditor_resume_available,
            auditor_code_expired: value.auditor_code_expired,
            auditor_renewal_required: value.auditor_renewal_required,
            recovery_required: value.recovery_required,
            recovery_intent_id: value.recovery_intent_id,
            candidate_digest: hex32(&value.candidate_digest),
            network_assets: value.network_assets,
            network_targets: value.network_targets,
            target_observations: value
                .target_observations
                .into_iter()
                .map(TargetObservationDto::from)
                .collect(),
            network_mode: value.network_mode.to_owned(),
            elevated: value.elevated,
            network_pass_state: value.network_pass_state.to_owned(),
            network_pass_index: value.network_pass_index,
            network_pairs_done: value.network_pairs_done,
            network_pairs_total: value.network_pairs_total,
            host_only_path: value.host_only_path,
            ec_proposal_present: value.ec_proposal_present,
            ec_proposal_approved: value.ec_proposal_approved,
            ec_proposal_consumed: value.ec_proposal_consumed,
            ec_proposal_applied: value.ec_proposal_applied,
            ec_proposal_risk_class: value.ec_proposal_risk_class,
            ec_proposal_target_kind: value.ec_proposal_target_kind,
            ec_proposal_target: value.ec_proposal_target,
            ec_qualification: EcQualificationDto {
                os: value.ec_qualification.os.to_owned(),
                build: value.ec_qualification.build.to_owned(),
                evidence_digest: value
                    .ec_qualification
                    .evidence_digest
                    .map(|digest| hex32(&digest)),
                actions: value.ec_qualification.actions,
                host_build_matches: value.ec_qualification.host_build_matches,
                helper_available: value.ec_qualification.helper_available,
            },
            ec_verified_count: value.ec_verified_count,
            ec_rolled_back_count: value.ec_rolled_back_count,
            ec_outcomes: value
                .ec_outcomes
                .into_iter()
                .map(|outcome| EcOutcomeViewDto {
                    remediation: outcome.remediation,
                    status: outcome.status.to_owned(),
                    verified: outcome.verified,
                    rolled_back: outcome.rolled_back,
                    evidence_sha: outcome.evidence_sha,
                })
                .collect(),
            recovery_key_pending: value.recovery_key_pending,
            target_list_digest: value.target_list_digest.map(|digest| hex32(&digest)),
            host_included: value.host_included,
            host_sessions: value.host_sessions.into_iter().map(Into::into).collect(),
            parc: value.parc.into(),
            rescan: RescanDto {
                available: value.rescan.available,
                changes: value
                    .rescan
                    .changes
                    .into_iter()
                    .map(|change| RescanChangeDto {
                        kind: change.kind.to_owned(),
                        name: change.name,
                        detail: change.detail,
                    })
                    .collect(),
                exclusions: value
                    .rescan
                    .exclusions
                    .into_iter()
                    .map(|exclusion| RescanExclusionDto {
                        device_id: exclusion.device_id,
                        name: exclusion.name,
                        reason: exclusion.reason,
                        matched: exclusion.matched,
                        review: exclusion.review.map(str::to_owned),
                    })
                    .collect(),
            },
            report_sections: value.report_sections.into_iter().map(Into::into).collect(),
            h26_declaration_present: value.h26_declaration_present,
            h26_declaration_test_date_utc_s: value.h26_declaration_test_date_utc_s,
            h26_declaration_declared_at_utc_s: value.h26_declaration_declared_at_utc_s,
            h26_declaration_digest: value.h26_declaration_digest.map(|digest| hex32(&digest)),
            findings: value.findings.into_iter().map(FindingDto::from).collect(),
            actions: value.actions.iter().map(ActionDto::from).collect(),
            host_coverage: value.host_coverage.into(),
            report_state: report_label(value.report_state).to_owned(),
            step8_state: step8_label(value.step8_state).to_owned(),
            export_state: export_label(value.export_state).to_owned(),
            backup_b_state: backup_label(value.backup_b_state).to_owned(),
            secret_deadline_mono_ms: value.secret_deadline_mono_ms,
            secret_remaining_ms: value.secret_remaining_ms,
            secret_session_active: value.secret_session_active,
            secret_session_remaining_ms: value.secret_session_remaining_ms,
            session_locked: value.session_locked,
            volume_recovery_handle: None,
            notices: value.notices,
            simulated: value.simulated,
            real_evidence: value.real_evidence,
            simulated_evidence: value.simulated_evidence,
            network_plan_approved: value.network_plan_approved,
            safe_paused: value.safe_paused,
            r20_approvals: value
                .r20_approvals
                .into_iter()
                .map(|approval| R20ApprovalViewDto {
                    approval_id: approval.approval_id,
                    target_ipv4: approval.target_ipv4,
                    scope_version: approval.scope_version,
                    created_at_utc_s: approval.created_at_utc_s,
                    consumed_at_utc_s: approval.consumed_at_utc_s,
                })
                .collect(),
            export_secret_available: value.export_secret_available,
            handover_pending: value.handover_pending,
            closure_profile: format!("{:?}", value.closure_profile).to_uppercase(),
            closure_gates: value
                .closure_gates
                .into_iter()
                .map(|gate| ClosureGateDto {
                    gate: closure_gate_label(gate.gate).to_owned(),
                    status: closure_status_label(gate.status).to_owned(),
                    detail_code: gate.detail_code,
                })
                .collect(),
            closure_reserves: value.closure_reserves,
            closure_record_present: value.closure_record_present,
            closure_closed_at_utc_s: value.closure_closed_at_utc_s,
            closure_retention_expires_utc_s: value.closure_retention_expires_utc_s,
            update_check_performed: value.update_check_performed,
            update_check_status: value.update_check_status.to_owned(),
            update_check_count: value.update_check_count,
            update_check_source: value.update_check_source.to_owned(),
            support_status: value.support_status.to_owned(),
            lifecycle_finding: value.lifecycle_finding.map(ToOwned::to_owned),
        }
    }
}

/// Capability entry DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityEntryDto {
    /// Control code (`H01`..`H26`).
    pub control: String,
    /// macOS label.
    pub macos: String,
    /// macOS reason code.
    pub macos_reason: Option<u16>,
    /// Windows label.
    pub windows: String,
    /// Windows reason code.
    pub windows_reason: Option<u16>,
}

/// Capability manifest DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityManifestDto {
    /// Entries.
    pub entries: Vec<CapabilityEntryDto>,
    /// Test mode.
    pub simulated: bool,
}

impl From<CapabilityManifest> for CapabilityManifestDto {
    fn from(value: CapabilityManifest) -> Self {
        Self {
            entries: value
                .entries
                .into_iter()
                .map(|entry| CapabilityEntryDto {
                    control: control_label(entry.control),
                    macos: support_label(entry.macos).to_owned(),
                    macos_reason: support_reason(entry.macos),
                    windows: support_label(entry.windows).to_owned(),
                    windows_reason: support_reason(entry.windows),
                })
                .collect(),
            simulated: value.simulated,
        }
    }
}

/// Secret submission request DTO.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretSubmissionDto {
    /// `DIRECTOR_CODE`, `AUDITOR_CODE`, or `EXPORT_SECRET`.
    pub purpose: String,
    /// Raw bytes staged directly into the opaque slab.
    pub bytes: Vec<u8>,
}

/// T1.1 reader axes DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderAxesDto {
    /// Integrity result.
    pub integrity: &'static str,
    /// Signature identity.
    pub identity: &'static str,
    /// Trust status.
    pub trust: &'static str,
    /// Time status.
    pub time: &'static str,
    /// Freshness status.
    pub freshness: &'static str,
    /// Disclosure profile.
    pub disclosure: &'static str,
    /// Recipient binding.
    pub recipient_binding: String,
    /// Exact producer OS/build.
    pub os_build: String,
    /// Encryption profile.
    pub encryption_profile: String,
}

/// Internal report content returned to the cockpit reader.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InternalReportDto {
    /// Canonical report JSON.
    pub json: String,
    /// Markdown rendering.
    pub markdown: String,
    /// Frozen report digest.
    pub report_digest: String,
    /// Entry names.
    pub entries: Vec<String>,
}

impl From<aak_export::ReaderAxes> for ReaderAxesDto {
    fn from(value: aak_export::ReaderAxes) -> Self {
        Self {
            integrity: value.integrity,
            identity: value.identity,
            trust: value.trust,
            time: value.time,
            freshness: value.freshness,
            disclosure: value.disclosure,
            recipient_binding: value.recipient_binding,
            os_build: value.os_build,
            encryption_profile: value.encryption_profile,
        }
    }
}

/// Local TEST delivery result.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDeliveryDto {
    /// Delivery status.
    pub status: &'static str,
    /// Number of copied files.
    pub copied_files: usize,
}

/// Alfred request DTO.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AskAlfredRequest {
    /// Approved content identifier.
    pub content_id: String,
    /// `PAS_A_PAS`, `COMPRENDRE`, or `DETAILS`.
    pub mode: String,
}

/// Alfred block DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlfredBlockDto {
    /// Content id.
    pub content_id: &'static str,
    /// Mode.
    pub mode: String,
    /// French summary.
    pub summary_fr: &'static str,
    /// English summary.
    pub summary_en: &'static str,
    /// French limits.
    pub limits_reminder_fr: &'static str,
    /// English limits.
    pub limits_reminder_en: &'static str,
}

pub(crate) fn support_label(support: CapabilitySupport) -> &'static str {
    match support {
        CapabilitySupport::AvailableVerified => "AVAILABLE_VERIFIED",
        CapabilitySupport::SpecifiedNotDelivered => "SPECIFIED_NOT_DELIVERED",
        CapabilitySupport::ImplementedUntested => "IMPLEMENTED_UNTESTED",
        CapabilitySupport::SimulatedTestOnly => "SIMULATED_TEST_ONLY",
        CapabilitySupport::Declared => "DECLARED",
        CapabilitySupport::Unavailable { .. } => "UNAVAILABLE",
        CapabilitySupport::NotApplicableWithReason { .. } => "NOT_APPLICABLE_WITH_REASON",
    }
}

pub(crate) fn support_reason(support: CapabilitySupport) -> Option<u16> {
    match support {
        CapabilitySupport::Unavailable { reason_code }
        | CapabilitySupport::NotApplicableWithReason { reason_code } => Some(reason_code),
        CapabilitySupport::AvailableVerified
        | CapabilitySupport::SpecifiedNotDelivered
        | CapabilitySupport::ImplementedUntested
        | CapabilitySupport::SimulatedTestOnly
        | CapabilitySupport::Declared => None,
    }
}

pub(crate) fn mode_label(mode: AccompanimentMode) -> &'static str {
    match mode {
        AccompanimentMode::None => "NONE",
        AccompanimentMode::PasAPas => "PAS_A_PAS",
        AccompanimentMode::Comprendre => "COMPRENDRE",
        AccompanimentMode::Details => "DETAILS",
    }
}

pub(crate) fn section_label(section: Stage4Section) -> &'static str {
    match section {
        Stage4Section::S01Cockpit => "S01",
        Stage4Section::S02Roles => "S02",
        Stage4Section::S03Flow => "S03",
        Stage4Section::S04InformationNature => "S04",
        Stage4Section::S05CoverageLimits => "S05",
        Stage4Section::S06Accompaniment => "S06",
        Stage4Section::S07Synthesis => "S07",
    }
}

pub(crate) fn report_label(state: ReportState) -> &'static str {
    match state {
        ReportState::NotPrepared => "NOT_PREPARED",
        ReportState::ReviewRequired => "REVIEW_REQUIRED",
        ReportState::DraftReady => "DRAFT_READY",
        ReportState::AwaitingDirectorValidation => "AWAITING_DIRECTOR_VALIDATION",
        ReportState::Validated => "VALIDATED",
    }
}

pub(crate) fn step8_label(state: Step8State) -> &'static str {
    match state {
        Step8State::Preparation => "PREPARATION",
        Step8State::ReportReview => "REPORT_REVIEW",
        Step8State::DirectorDecision => "DIRECTOR_DECISION",
        Step8State::Deliverables => "DELIVERABLES",
        Step8State::SecretRemittancePending => "SECRET_REMITTANCE_PENDING",
        Step8State::BackupPending => "BACKUP_PENDING",
        Step8State::ClosurePending => "CLOSURE_PENDING",
        Step8State::Suspended => "SUSPENDED",
        Step8State::Closed => "CLOSED",
    }
}

pub(crate) fn export_label(state: ExportState) -> &'static str {
    match state {
        ExportState::None => "NONE",
        ExportState::AwaitingConfirmation => "AWAITING_CONFIRMATION",
        ExportState::Approved => "APPROVED",
        ExportState::PublishedVerified => "PUBLISHED_VERIFIED",
        ExportState::FailedPartialOrUnknown => "FAILED_PARTIAL_OR_UNKNOWN",
        ExportState::InterruptedReconciliationRequired => "INTERRUPTED_RECONCILIATION_REQUIRED",
    }
}

pub(crate) fn backup_label(state: BackupBState) -> &'static str {
    match state {
        BackupBState::NotStarted => "NOT_STARTED",
        BackupBState::PendingClientKey => "PENDING_CLIENT_KEY",
        BackupBState::Running => "RUNNING",
        BackupBState::Verified => "VERIFIED",
        BackupBState::Simulated => "SIMULATED",
        BackupBState::Failed => "FAILED",
        BackupBState::Unknown => "UNKNOWN",
    }
}

pub(crate) fn control_label(control: aak_ports::HostControlId) -> String {
    format!("H{:02}", (control as u8) + 1)
}

pub(crate) fn parse_secret_purpose(value: &str) -> Result<SecretPurpose, String> {
    match value {
        "DIRECTOR_CODE" => Ok(SecretPurpose::DirectorCode),
        "AUDITOR_CODE" => Ok(SecretPurpose::AuditorCode),
        "EXPORT_SECRET" => Ok(SecretPurpose::ExportSecret),
        "KEY_PASSPHRASE" => Ok(SecretPurpose::KeyPassphrase),
        "BACKUP_PASSPHRASE" => Ok(SecretPurpose::BackupPassphrase),
        "ORDER_PASSPHRASE" => Ok(SecretPurpose::OrderPassphrase),
        "VOLUME_RECOVERY_CODE" => Ok(SecretPurpose::VolumeRecoveryCode),
        "VOLUME_NEW_PASSPHRASE" => Ok(SecretPurpose::VolumeNewPassphrase),
        "VOLUME_OLD_PASSPHRASE" => Ok(SecretPurpose::VolumeOldPassphrase),
        other => Err(format!("unknown secret purpose: {other}")),
    }
}

#[cfg(feature = "test-harness")]
pub(crate) fn parse_incident(value: &str) -> Result<LabIncidentKind, String> {
    match value {
        "KEY_REMOVED" => Ok(LabIncidentKind::KeyRemoved),
        "COMMIT_UNKNOWN" => Ok(LabIncidentKind::CommitUnknown),
        "INACTIVITY_10M" => Ok(LabIncidentKind::Inactivity10m),
        "NETWORK_REFUSED" => Ok(LabIncidentKind::NetworkRefused),
        "ELEVATION_REFUSED" => Ok(LabIncidentKind::ElevationRefused),
        "BACKUP_B_FAILED" => Ok(LabIncidentKind::BackupBFailed),
        other => Err(format!("unknown incident: {other}")),
    }
}

fn parse_action_kind(value: &str) -> Result<aak_core::ActionKind, String> {
    match value {
        "CORRECTION_TECHNIQUE" => Ok(aak_core::ActionKind::CorrectionTechnique),
        "MESURE_ORGANISATIONNELLE" => Ok(aak_core::ActionKind::MesureOrganisationnelle),
        "CONTROLE_COMPLEMENTAIRE" => Ok(aak_core::ActionKind::ControleComplementaire),
        "ACCEPTATION_DE_RISQUE" => Ok(aak_core::ActionKind::AcceptationDeRisque),
        "REPORT" => Ok(aak_core::ActionKind::Report),
        "VERIFICATION_DE_SUIVI" => Ok(aak_core::ActionKind::VerificationDeSuivi),
        other => Err(format!("unknown action kind: {other}")),
    }
}

fn parse_action_mode(value: &str) -> Result<aak_core::ActionExecutionMode, String> {
    match value {
        "AM" => Ok(aak_core::ActionExecutionMode::Am),
        "EC" => Ok(aak_core::ActionExecutionMode::Ec),
        "HV1" => Ok(aak_core::ActionExecutionMode::Hv1),
        other => Err(format!("unknown action mode: {other}")),
    }
}

pub(crate) fn parse_mode(value: &str) -> Result<AccompanimentMode, String> {
    match value {
        "PAS_A_PAS" => Ok(AccompanimentMode::PasAPas),
        "COMPRENDRE" => Ok(AccompanimentMode::Comprendre),
        "DETAILS" => Ok(AccompanimentMode::Details),
        other => Err(format!("unknown accompaniment mode: {other}")),
    }
}

pub(crate) fn parse_section(value: &str) -> Result<Stage4Section, String> {
    match value {
        "S01" => Ok(Stage4Section::S01Cockpit),
        "S02" => Ok(Stage4Section::S02Roles),
        "S03" => Ok(Stage4Section::S03Flow),
        "S04" => Ok(Stage4Section::S04InformationNature),
        "S05" => Ok(Stage4Section::S05CoverageLimits),
        "S06" => Ok(Stage4Section::S06Accompaniment),
        "S07" => Ok(Stage4Section::S07Synthesis),
        other => Err(format!("unknown section: {other}")),
    }
}

pub(crate) fn parse_risk(value: &str) -> Result<PerceivedRiskLevel, String> {
    match value {
        "FAIBLE" => Ok(PerceivedRiskLevel::Faible),
        "MODERE" => Ok(PerceivedRiskLevel::Modere),
        "ELEVE" => Ok(PerceivedRiskLevel::Eleve),
        "TRES_ELEVE" => Ok(PerceivedRiskLevel::TresEleve),
        "NE_SAIT_PAS" => Ok(PerceivedRiskLevel::NeSaitPas),
        other => Err(format!("unknown risk: {other}")),
    }
}

pub(crate) fn parse_designation(value: &str) -> Result<AuditorDesignationKind, String> {
    match value {
        "SELF" => Ok(AuditorDesignationKind::SelfDirectorIsAuditor),
        "OTHER" => Ok(AuditorDesignationKind::OtherPerson),
        other => Err(format!("unknown designation: {other}")),
    }
}

pub(crate) fn parse_handover(value: &str) -> Result<HandoverStatus, String> {
    match value {
        "DECLARED_DELIVERED" => Ok(HandoverStatus::DeclaredDelivered),
        "SELF_ACCESS_PREPARED" => Ok(HandoverStatus::SelfAccessPrepared),
        other => Err(format!("unknown handover: {other}")),
    }
}

fn default_network_mode() -> String {
    "SIMULATED".to_string()
}

fn default_collector_mode() -> String {
    "AUTO".to_string()
}

pub(crate) fn parse_collector_mode(
    value: &str,
) -> Result<crate::orchestrator::CollectorMode, String> {
    match value {
        "AUTO" => Ok(crate::orchestrator::CollectorMode::Auto),
        "SIMULATED" => Ok(crate::orchestrator::CollectorMode::Simulated),
        "REAL" => Ok(crate::orchestrator::CollectorMode::Real),
        other => Err(format!("unknown collector mode: {other}")),
    }
}

pub(crate) fn parse_network_mode(value: &str) -> Result<aak_core::NetworkMode, String> {
    match value {
        "SIMULATED" => Ok(aak_core::NetworkMode::Simulated),
        "REAL" => Ok(aak_core::NetworkMode::Real),
        other => Err(format!("unknown network mode: {other}")),
    }
}

pub(crate) fn parse_environment(value: &str) -> Result<EnvironmentMode, String> {
    match value {
        "TEST" => Ok(EnvironmentMode::Test),
        "PRODUCTION" => Ok(EnvironmentMode::Production),
        other => Err(format!("unknown environment: {other}")),
    }
}

/// Debug-only F1 replay request.
#[cfg(feature = "test-harness")]
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct F1ReplayRequest {
    /// `SIMULATED` (default); `REAL` is reserved to in-process laboratory campaigns.
    pub mode: Option<String>,
}

/// One traced F1 replay step.
#[cfg(feature = "test-harness")]
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct F1ReplayStepDto {
    /// Stable step label.
    pub step: String,
    /// Phase observed after the step.
    pub phase: String,
    /// Actor observed after the step.
    pub actor: String,
}

/// Debug-only F1 replay response with its verified proof on `Clé A`.
#[cfg(feature = "test-harness")]
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct F1ReplayDto {
    /// Trace schema.
    pub schema: String,
    /// Replay mode.
    pub mode: String,
    /// Ordered steps.
    pub steps: Vec<F1ReplayStepDto>,
    /// Final phase.
    pub final_phase: String,
    /// Final actor.
    pub final_actor: String,
    /// Proof file name on `Clé A`.
    pub proof_file: String,
    /// SHA-256 of the exact proof bytes.
    pub proof_sha256: String,
}

#[cfg(feature = "test-harness")]
impl From<&ReplayReceipt> for F1ReplayDto {
    fn from(value: &ReplayReceipt) -> Self {
        Self {
            schema: crate::f1_replay::F1_REPLAY_SCHEMA.to_owned(),
            mode: value.trace.mode.label().to_owned(),
            steps: value
                .trace
                .steps
                .iter()
                .map(|step| F1ReplayStepDto {
                    step: step.label.to_owned(),
                    phase: step.phase.to_string(),
                    actor: step.actor.to_owned(),
                })
                .collect(),
            final_phase: value.trace.final_phase.to_string(),
            final_actor: value.trace.final_actor.to_owned(),
            proof_file: value.proof_file.clone(),
            proof_sha256: hex32(&value.proof_sha256),
        }
    }
}

pub(crate) fn parse_target_os(value: &str) -> Result<TargetOs, String> {
    match value {
        "MACOS" => Ok(TargetOs::MacOs),
        "WINDOWS" => Ok(TargetOs::Windows),
        "OTHER" => Ok(TargetOs::Other),
        other => Err(format!("unknown target OS: {other}")),
    }
}

pub(crate) fn parse_cidr(value: &str) -> Result<aak_ports::Ipv4Cidr, String> {
    let cidr = aak_ports::Ipv4Cidr::parse(value).ok_or_else(|| "INVALID_CIDR".to_owned())?;
    if !cidr.is_private_or_link_local() {
        return Err("CIDR_NOT_PRIVATE".to_owned());
    }
    Ok(cidr)
}

pub(crate) fn parse_hex16(value: &str) -> Result<aak_ports::AuditId, String> {
    let bytes = parse_hex(value, 16)?;
    let mut out = [0u8; 16];
    out.copy_from_slice(&bytes);
    Ok(aak_ports::AuditId(out))
}

pub(crate) fn parse_key16(value: &str) -> Result<aak_ports::OperationalKeyAId, String> {
    let bytes = parse_hex(value, 16)?;
    let mut out = [0u8; 16];
    out.copy_from_slice(&bytes);
    Ok(aak_ports::OperationalKeyAId(out))
}

pub(crate) fn parse_asset16(value: &str) -> Result<aak_ports::AssetId, String> {
    let bytes = parse_hex(value, 16)?;
    let mut out = [0u8; 16];
    out.copy_from_slice(&bytes);
    Ok(aak_ports::AssetId(out))
}

pub(crate) fn parse_hex32(value: &str) -> Result<[u8; 32], String> {
    let bytes = parse_hex(value, 32)?;
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    Ok(out)
}

fn parse_hex(value: &str, expected_len: usize) -> Result<Vec<u8>, String> {
    let trimmed = value.trim();
    if trimmed.len() != expected_len * 2 {
        return Err(format!(
            "expected {} hex characters, got {}",
            expected_len * 2,
            trimmed.len()
        ));
    }
    aak_ports::hex_decode(trimmed).map_err(|error| match error {
        aak_ports::HexDecodeError::InvalidByte(byte) => {
            format!("invalid hex character: {}", char::from(byte))
        }
        aak_ports::HexDecodeError::OddLength => "invalid hex length".to_owned(),
    })
}

pub(crate) fn hex16(value: &[u8; 16]) -> String {
    aak_ports::hex_encode(value)
}

pub(crate) fn hex32(value: &[u8; 32]) -> String {
    aak_ports::hex_encode(value)
}

fn variant_code(debug: &str) -> String {
    let name = debug
        .split(['(', '{', ' ', '}', ')'])
        .next()
        .unwrap_or("UNKNOWN");
    let mut out = String::new();
    let mut previous_lower_or_digit = false;
    for (index, character) in name.chars().enumerate() {
        if character.is_uppercase() && index > 0 && previous_lower_or_digit {
            out.push('_');
        }
        out.push(character.to_ascii_uppercase());
        previous_lower_or_digit = character.is_lowercase() || character.is_ascii_digit();
    }
    if out.is_empty() {
        "UNKNOWN".to_owned()
    } else {
        out
    }
}

/// Returns a stable, secret-free error code for the UI.
///
/// The frontend maps these codes to localized messages; Rust `Debug` output is never exposed.
pub(crate) fn error_text(error: &OrchestratorError) -> String {
    match error {
        OrchestratorError::Workflow(code) => (*code).to_owned(),
        OrchestratorError::ActivationBlocked(reason) => {
            format!(
                "ACTIVATION_BLOCKED:{}",
                variant_code(&format!("{reason:?}"))
            )
        }
        OrchestratorError::ActivationInputRequired(_) => "ACTIVATION_INPUT_REQUIRED".to_owned(),
        OrchestratorError::ActivationCancelled => "ACTIVATION_CANCELLED".to_owned(),
        OrchestratorError::ReconciliationRequired => "RECONCILIATION_REQUIRED".to_owned(),
        OrchestratorError::Stage4(inner) => {
            format!("STAGE4_{}", variant_code(&format!("{inner:?}")))
        }
        OrchestratorError::Stage5(inner) => {
            format!("STAGE5_{}", variant_code(&format!("{inner:?}")))
        }
        OrchestratorError::Stage6(inner) => {
            format!("STAGE6_{}", variant_code(&format!("{inner:?}")))
        }
        OrchestratorError::Stage7(inner) => {
            format!("STAGE7_{}", variant_code(&format!("{inner:?}")))
        }
        OrchestratorError::Stage8(inner) => {
            format!("STAGE8_{}", variant_code(&format!("{inner:?}")))
        }
        OrchestratorError::Port(port) => match port {
            aak_ports::PortError::KeyAAbsentOrInvalid => "KEY_A_ABSENT_OR_INVALID".to_owned(),
            aak_ports::PortError::KeyBAbsentOrInvalid => "KEY_B_ABSENT_OR_INVALID".to_owned(),
            aak_ports::PortError::CapabilityUnavailable(reason) => {
                format!("CAPABILITY_UNAVAILABLE:{reason}")
            }
            aak_ports::PortError::BudgetExceeded => "BUDGET_EXCEEDED".to_owned(),
            aak_ports::PortError::CancelledBySupervisor => "CANCELLED_BY_SUPERVISOR".to_owned(),
            aak_ports::PortError::PolicyUnresolved(param) => {
                format!("POLICY_UNRESOLVED:{param}")
            }
            aak_ports::PortError::IntegrityOrStorageFailure => {
                "INTEGRITY_OR_STORAGE_FAILURE".to_owned()
            }
            aak_ports::PortError::InvalidSecretHandle => "INVALID_SECRET_HANDLE".to_owned(),
        },
        OrchestratorError::Unauthorized => "UNAUTHORIZED".to_owned(),
        OrchestratorError::PolicyUnresolved(param) => format!("POLICY_UNRESOLVED:{param}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_event_dto_covers_every_typescript_event() {
        let source = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../src-ui/src/types.ts"
        ))
        .expect("read types.ts");
        let start = source
            .find("export type UiEventDto")
            .expect("UiEventDto in types.ts");
        let rest = &source[start + "export type UiEventDto".len()..];
        let end = rest.find("\nexport type ").map_or(source.len(), |offset| {
            start + "export type UiEventDto".len() + offset
        });
        let block = &source[start..end];
        let mut names = Vec::new();
        let mut cursor = block;
        while let Some(position) = cursor.find("type: \"") {
            let after = &cursor[position + "type: \"".len()..];
            let Some(quote) = after.find('"') else { break };
            names.push(after[..quote].to_owned());
            cursor = &after[quote..];
        }
        assert!(names.len() >= 50, "extracted {} event names", names.len());
        for name in names {
            let value = serde_json::json!({ "type": name });
            if let Err(error) = serde_json::from_value::<UiEventDto>(value) {
                let text = error.to_string();
                assert!(
                    !text.contains("unknown variant"),
                    "UiEventDto is missing TS event {name}: {text}"
                );
            }
        }
    }

    #[test]
    fn secret_purpose_names_match_the_raw_codes() {
        assert_eq!(
            parse_secret_purpose("DIRECTOR_CODE").expect("director") as u8,
            1
        );
        assert_eq!(
            parse_secret_purpose("BACKUP_PASSPHRASE").expect("backup") as u8,
            5
        );
        assert_eq!(
            parse_secret_purpose("ORDER_PASSPHRASE").expect("order") as u8,
            7
        );
        assert!(parse_secret_purpose("UNKNOWN").is_err());
    }

    #[test]
    fn network_mode_defaults_to_simulated_and_parses_real() {
        let base = serde_json::json!({
            "auditId": "11".repeat(16),
            "keyAId": "a1".repeat(16),
            "assetId": "42".repeat(16),
            "keyADir": std::env::temp_dir().join("aak-a").to_string_lossy(),
            "keyBDir": std::env::temp_dir().join("aak-b").to_string_lossy(),
            "envelopeId": "ENV-2026-001",
            "environment": "TEST",
            "targetOs": "MACOS",
            "freeBytes": 1024,
            "backupBRealTest": false
        });
        let config: MissionConfigDto = serde_json::from_value(base.clone()).expect("default");
        assert_eq!(config.network_mode, "SIMULATED");
        assert_eq!(
            config.into_config().expect("config").network_mode,
            aak_core::NetworkMode::Simulated
        );

        let mut real = base;
        real["networkMode"] = serde_json::json!("REAL");
        let config: MissionConfigDto = serde_json::from_value(real).expect("real");
        assert_eq!(
            config.into_config().expect("config").network_mode,
            aak_core::NetworkMode::Real
        );
        assert!(parse_network_mode("BOTH").is_err());
    }

    #[test]
    fn ui_event_dto_accepts_the_exact_typescript_payloads() {
        let payloads = [
            serde_json::json!({"type": "activate", "envelopeId": "ENV-2026-001"}),
            serde_json::json!({
                "type": "stage4",
                "event": {"type": "jumpToSection", "section": "S06"}
            }),
            serde_json::json!({"type": "stage5D01", "risk": "MODERE"}),
            serde_json::json!({"type": "stage5D02", "designation": "OTHER"}),
            serde_json::json!({
                "type": "stage5D03",
                "hasContradiction": false,
                "includeByod": false
            }),
            serde_json::json!({
                "type": "stage5D04",
                "directorSecret": {"slot": 0, "generation": 1, "kind": 1, "roleTag": 1}
            }),
            serde_json::json!({"type": "stage5D05", "confirmed": true}),
            serde_json::json!({"type": "stage5D06IssueAuditor"}),
            serde_json::json!({
                "type": "stage5D06Handover",
                "handover": "DECLARED_DELIVERED"
            }),
            serde_json::json!({
                "type": "stage5D07AuditorEntry",
                "auditorSecret": {"slot": 1, "generation": 1, "kind": 2, "roleTag": 2}
            }),
            serde_json::json!({
                "type": "resumeDirector",
                "directorSecret": {"slot": 0, "generation": 1, "kind": 1, "roleTag": 1}
            }),
            serde_json::json!({
                "type": "resumeAuditor",
                "auditorSecret": {"slot": 1, "generation": 1, "kind": 2, "roleTag": 2}
            }),
            serde_json::json!({"type": "reconcileDispatch"}),
            serde_json::json!({
                "type": "unlockSession",
                "directorSecret": {"slot": 0, "generation": 1, "kind": 1, "roleTag": 1}
            }),
            serde_json::json!({
                "type": "stage8ValidateDirector",
                "presentedCandidateDigest": "ab".repeat(32),
                "directorSecret": {"slot": 0, "generation": 1, "kind": 1, "roleTag": 1}
            }),
        ];
        for payload in payloads {
            let dto: UiEventDto = serde_json::from_value(payload.clone())
                .unwrap_or_else(|error| panic!("{payload}: {error}"));
            assert!(dto.into_event().is_ok(), "{payload}");
        }
    }

    #[test]
    fn projection_dto_is_serializable_and_secret_free() {
        let projection = UiProjection {
            phase: aak_core::MissionPhase::Activation,
            order_status: "ABSENT",
            order_recap: None,
            company: None,
            license: None,
            gates: Vec::new(),
            route_stage: 3,
            actor: "NONE",
            accompaniment_mode: aak_ports::AccompanimentMode::None,
            stage4_section: aak_core::Stage4Section::S01Cockpit,
            stage4_confirmed_mode: aak_ports::AccompanimentMode::None,
            stage5_completed: false,
            stage5_d01_done: false,
            stage5_d02_done: false,
            auditor_mode: None,
            stage5_d03_done: false,
            stage5_d04_done: false,
            stage5_d05_done: false,
            stage5_d06_issued: false,
            stage5_d06_handed_over: false,
            stage5_d07_done: false,
            director_session_active: false,
            auditor_session_active: false,
            auditor_resume_available: false,
            auditor_code_expired: false,
            auditor_renewal_required: false,
            recovery_required: false,
            recovery_intent_id: None,
            candidate_digest: [0u8; 32],
            network_assets: 0,
            network_targets: 0,
            target_observations: Vec::new(),
            network_mode: "SIMULATED",
            elevated: false,
            network_pass_state: "IDLE",
            network_pass_index: 0,
            network_pairs_done: 0,
            network_pairs_total: 0,
            host_only_path: false,
            ec_proposal_present: false,
            ec_proposal_approved: false,
            ec_proposal_consumed: false,
            ec_proposal_applied: false,
            ec_proposal_risk_class: None,
            ec_proposal_target_kind: None,
            ec_proposal_target: None,
            ec_qualification: crate::orchestrator::EcQualificationView {
                os: "other",
                build: "",
                evidence_digest: None,
                actions: Vec::new(),
                host_build_matches: false,
                helper_available: false,
            },
            ec_verified_count: 0,
            ec_rolled_back_count: 0,
            ec_outcomes: Vec::new(),
            recovery_key_pending: false,
            target_list_digest: None,
            host_included: 0,
            host_sessions: Vec::new(),
            parc: crate::orchestrator::ParcView::default(),
            rescan: crate::orchestrator::RescanView::default(),
            report_sections: Vec::new(),
            h26_declaration_present: false,
            h26_declaration_test_date_utc_s: None,
            h26_declaration_declared_at_utc_s: None,
            h26_declaration_digest: None,
            findings: Vec::new(),
            actions: Vec::new(),
            host_coverage: GlobalHostCoverage {
                numerator: 0,
                denominator: 0,
                scope_integrity_valid: true,
                threshold_met: false,
                proven_unfavorable_count: 0,
            },
            report_state: ReportState::NotPrepared,
            step8_state: Step8State::Preparation,
            export_state: ExportState::None,
            backup_b_state: BackupBState::NotStarted,
            secret_deadline_mono_ms: None,
            secret_remaining_ms: None,
            secret_session_active: false,
            secret_session_remaining_ms: None,
            session_locked: false,
            notices: Vec::new(),
            simulated: true,
            real_evidence: false,
            simulated_evidence: false,
            export_secret_available: false,
            handover_pending: false,
            network_plan_approved: false,
            safe_paused: false,
            r20_approvals: Vec::new(),
            closure_profile: aak_core::ClosureProfile::Demo,
            closure_gates: Vec::new(),
            closure_reserves: Vec::new(),
            closure_record_present: false,
            closure_closed_at_utc_s: None,
            closure_retention_expires_utc_s: None,
            update_check_performed: false,
            update_check_status: "NOT_CHECKED",
            update_check_count: 0,
            update_check_source: "NONE",
            support_status: "UNKNOWN",
            lifecycle_finding: None,
        };
        let dto: UiProjectionDto = projection.into();
        let json = serde_json::to_string(&dto).expect("serialize projection");
        assert!(!json.contains("Dir#"));
        assert!(!json.contains("secret_value"));
        assert!(!json.contains("ENV-2026-001"));
    }

    #[test]
    fn closure_gate_labels_are_upper_snake_case() {
        assert_eq!(
            closure_gate_label(ClosureGate::ReportValidated),
            "REPORT_VALIDATED"
        );
        assert_eq!(closure_status_label(GateStatus::Passed), "PASSED");
        assert_eq!(
            closure_status_label(GateStatus::PassedWithReserve),
            "PASSED_WITH_RESERVE"
        );
        assert_eq!(
            closure_gate_label(ClosureGate::F1WindowsPassed),
            "F1_WINDOWS_PASSED"
        );
    }
    #[test]
    fn production_requires_exact_target_build() {
        let base = serde_json::json!({
            "auditId": "11".repeat(16),
            "keyAId": "a1".repeat(16),
            "assetId": "42".repeat(16),
            "keyADir": std::env::temp_dir().join("aak-a").to_string_lossy(),
            "keyBDir": std::env::temp_dir().join("aak-b").to_string_lossy(),
            "envelopeId": "ENV-2026-001",
            "environment": "PRODUCTION",
            "targetOs": "MACOS",
            "networkMode": "REAL",
            "freeBytes": 1024,
            "backupBRealTest": false
        });
        let missing: MissionConfigDto = serde_json::from_value(base.clone()).expect("config");
        assert_eq!(missing.into_config().unwrap_err(), "TARGET_BUILD_REQUIRED");
        let mut test_build = base.clone();
        test_build["targetBuild"] = serde_json::json!("TEST_UNSPECIFIED");
        let test_build: MissionConfigDto = serde_json::from_value(test_build).expect("config");
        assert_eq!(
            test_build.into_config().unwrap_err(),
            "TARGET_BUILD_REQUIRED"
        );
        let mut exact = base;
        exact["targetBuild"] = serde_json::json!("macOS 27.2.1 (26B131)");
        let exact: MissionConfigDto = serde_json::from_value(exact).expect("config");
        assert_eq!(
            exact.into_config().expect("config").target_build,
            "macOS 27.2.1 (26B131)"
        );
    }
}
