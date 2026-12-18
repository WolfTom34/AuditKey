//! Deterministic mission snapshot DTO and conversions.
//!
//! The snapshot contains no secret material: no codes, no handles, no export secret bytes.
//! It is serialized as JSON, then wrapped by the volume store in an `AAKSNAP1` envelope with a
//! SHA-256 trailer before journal commit.

use aak_collectors_real::{ControlRecord, VerifiedDeliverable};
use aak_core::{
    AuditorDesignationKind, BackupBState, ExportState, GlobalHostCoverage, HandoverStatus,
    HostCoverageSoA, HostPostStatus, HostSessionRecord, HostSessionState, MissionHeaderHot,
    NetworkAssetSoA, Parc, ParcDevice, ParcDeviceState, ParcDeviceType, ParcSource,
    PerceivedRiskLevel, ReportState, Room, SingleUseApproval, Stage4NavMode, Stage4Section,
    Stage4State, Stage5State, Stage6ArtifactsState, Stage8Context, Stage8View, Step8State,
    MAX_INCLUDED_HOSTS, MAX_NETWORK_ASSETS,
};
use aak_ports::{
    AccompanimentMode, ArtifactKind, ArtifactRef, AssetId, AuditId, CapabilitySupport,
    CredentialEpoch, CredentialPresence, DataQuality, DatabaseProtocol, EnvironmentMode,
    EvidenceOrigin, HostControlId, Ipv4Cidr, OperationalKeyAId, OriginTag, PendingUncertainty,
    Revision, ScopeVersion, UncertainOperationKind,
};
use serde::{Deserialize, Serialize};

use aak_core::{ExpectedOs, MissionPhase, ObservedPeer, TargetEntry, TargetList, TargetSource};

/// Snapshot schema version.
pub const SNAPSHOT_SCHEMA_VERSION: u16 = 13;
/// Oldest snapshot schema still accepted (the EC proposal is optional in v3).
pub const SNAPSHOT_SCHEMA_MIN: u16 = 3;

/// Artifact reference DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactRefDto {
    /// SHA-256.
    pub sha256: [u8; 32],
    /// Revision.
    pub revision: u32,
    /// Size in KiB.
    pub len_kb: u16,
    /// Origin tag (`0 = Real`, `1 = Simulated`).
    pub origin_tag: u8,
    /// Artifact kind (`1..=5`).
    pub kind: u8,
}

impl From<ArtifactRef> for ArtifactRefDto {
    fn from(value: ArtifactRef) -> Self {
        Self {
            sha256: value.sha256,
            revision: value.revision,
            len_kb: value.len_kb,
            origin_tag: match value.origin_tag {
                OriginTag::Real => 0,
                OriginTag::Simulated => 1,
            },
            kind: artifact_kind_code(value.kind),
        }
    }
}

impl ArtifactRefDto {
    /// Converts back to an artifact reference.
    ///
    /// # Errors
    /// Returns an error for an unknown kind or origin tag.
    pub fn into_artifact(self) -> Result<ArtifactRef, String> {
        Ok(ArtifactRef {
            sha256: self.sha256,
            revision: self.revision,
            len_kb: self.len_kb,
            origin_tag: match self.origin_tag {
                0 => OriginTag::Real,
                1 => OriginTag::Simulated,
                other => return Err(format!("unknown origin tag: {other}")),
            },
            kind: artifact_kind_from_code(self.kind)?,
        })
    }
}

fn secret_end_code(reason: aak_core::SecretEndReason) -> u8 {
    match reason {
        aak_core::SecretEndReason::RemittanceWindowElapsed => 1,
        aak_core::SecretEndReason::TotalLifetimeElapsed => 2,
        aak_core::SecretEndReason::InactivityElapsed => 3,
        aak_core::SecretEndReason::ClosedByActor => 4,
        aak_core::SecretEndReason::KeyRemoved => 5,
        aak_core::SecretEndReason::SessionLocked => 6,
        aak_core::SecretEndReason::RoleChanged => 7,
        aak_core::SecretEndReason::Restarted => 8,
        aak_core::SecretEndReason::PublicationInterrupted => 9,
    }
}

fn secret_end_from_code(code: u8) -> Result<aak_core::SecretEndReason, String> {
    match code {
        1 => Ok(aak_core::SecretEndReason::RemittanceWindowElapsed),
        2 => Ok(aak_core::SecretEndReason::TotalLifetimeElapsed),
        3 => Ok(aak_core::SecretEndReason::InactivityElapsed),
        4 => Ok(aak_core::SecretEndReason::ClosedByActor),
        5 => Ok(aak_core::SecretEndReason::KeyRemoved),
        6 => Ok(aak_core::SecretEndReason::SessionLocked),
        7 => Ok(aak_core::SecretEndReason::RoleChanged),
        8 => Ok(aak_core::SecretEndReason::Restarted),
        9 => Ok(aak_core::SecretEndReason::PublicationInterrupted),
        other => Err(format!("unknown secret end reason: {other}")),
    }
}

fn artifact_kind_code(kind: ArtifactKind) -> u8 {
    match kind {
        ArtifactKind::StateSnapshot => 1,
        ArtifactKind::NetworkEvidence => 2,
        ArtifactKind::HostEvidence => 3,
        ArtifactKind::ReportProjection => 4,
        ArtifactKind::DeliverablePackage => 5,
        ArtifactKind::ActivationRecord => 6,
        ArtifactKind::Declaration => 7,
        ArtifactKind::ClosureRecord => 8,
    }
}

fn artifact_kind_from_code(code: u8) -> Result<ArtifactKind, String> {
    match code {
        1 => Ok(ArtifactKind::StateSnapshot),
        2 => Ok(ArtifactKind::NetworkEvidence),
        3 => Ok(ArtifactKind::HostEvidence),
        4 => Ok(ArtifactKind::ReportProjection),
        5 => Ok(ArtifactKind::DeliverablePackage),
        6 => Ok(ArtifactKind::ActivationRecord),
        7 => Ok(ArtifactKind::Declaration),
        8 => Ok(ArtifactKind::ClosureRecord),
        other => Err(format!("unknown artifact kind: {other}")),
    }
}

/// Coverage DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotCoverage {
    /// Numerator.
    pub numerator: u32,
    /// Denominator.
    pub denominator: u32,
    /// Scope integrity.
    pub scope_integrity_valid: bool,
    /// Threshold.
    pub threshold_met: bool,
    /// Proven unfavorable.
    pub proven_unfavorable_count: u32,
}

impl From<GlobalHostCoverage> for SnapshotCoverage {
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

impl From<SnapshotCoverage> for GlobalHostCoverage {
    fn from(value: SnapshotCoverage) -> Self {
        Self {
            numerator: value.numerator,
            denominator: value.denominator,
            scope_integrity_valid: value.scope_integrity_valid,
            threshold_met: value.threshold_met,
            proven_unfavorable_count: value.proven_unfavorable_count,
        }
    }
}

/// Mission header DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeaderDto {
    /// Audit id.
    pub audit_id: [u8; 16],
    /// Key A id.
    pub key_a_id: [u8; 16],
    /// Revision.
    pub revision: u64,
    /// Pending intent id.
    pub pending_intent_id: u64,
    /// Scope version.
    pub scope_version: u32,
    /// Credential epoch.
    pub credential_epoch: u32,
    /// Route stage.
    pub route_stage: u8,
    /// Route substep.
    pub route_substep: u8,
    /// Environment (`0 = Production`, `1 = Test`).
    pub env_mode: u8,
    /// Accompaniment mode.
    pub accompaniment_mode: u8,
    /// Commit gate tag.
    pub commit_gate_tag: u8,
    /// Inactivity locked.
    pub inactivity_locked: u8,
    /// Director failures.
    pub director_failures: u8,
    /// Auditor failures.
    pub auditor_failures: u8,
}

impl From<MissionHeaderHot> for HeaderDto {
    fn from(value: MissionHeaderHot) -> Self {
        Self {
            audit_id: value.audit_id.0,
            key_a_id: value.key_a_id.0,
            revision: value.revision.0,
            pending_intent_id: value.pending_intent_id,
            scope_version: value.scope_version.0,
            credential_epoch: value.credential_epoch.0,
            route_stage: value.route_stage,
            route_substep: value.route_substep,
            env_mode: match value.env_mode {
                EnvironmentMode::Production => 0,
                EnvironmentMode::Test => 1,
            },
            accompaniment_mode: mode_code(value.accompaniment_mode),
            commit_gate_tag: value.commit_gate_tag,
            inactivity_locked: value.inactivity_locked,
            director_failures: value.director_failures,
            auditor_failures: value.auditor_failures,
        }
    }
}

impl HeaderDto {
    /// Rebuilds the header.
    ///
    /// # Errors
    /// Returns an error for an invalid environment or accompaniment mode.
    pub fn into_header(self) -> Result<MissionHeaderHot, String> {
        Ok(MissionHeaderHot {
            audit_id: AuditId(self.audit_id),
            key_a_id: OperationalKeyAId(self.key_a_id),
            revision: Revision(self.revision),
            pending_intent_id: self.pending_intent_id,
            scope_version: ScopeVersion(self.scope_version),
            credential_epoch: CredentialEpoch(self.credential_epoch),
            route_stage: self.route_stage,
            route_substep: self.route_substep,
            env_mode: match self.env_mode {
                0 => EnvironmentMode::Production,
                1 => EnvironmentMode::Test,
                other => return Err(format!("unknown environment: {other}")),
            },
            accompaniment_mode: mode_from_code(self.accompaniment_mode)?,
            commit_gate_tag: self.commit_gate_tag,
            inactivity_locked: self.inactivity_locked,
            director_failures: self.director_failures,
            auditor_failures: self.auditor_failures,
        })
    }
}

/// Stage 4 DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stage4Dto {
    /// Section code.
    pub section: u8,
    /// Navigation kind (`0 = Normal`, `1 = Review`).
    pub nav_kind: u8,
    /// Review anchor.
    pub nav_anchor: u8,
    /// Draft mode.
    pub selected_mode_draft: u8,
    /// Confirmed mode.
    pub confirmed_mode: u8,
    /// Opened mask.
    pub opened_sections_mask: u8,
    /// Checkpoint unknown.
    pub checkpoint_unknown: bool,
    /// Handoff completed.
    pub handoff_completed: bool,
}

impl From<Stage4State> for Stage4Dto {
    fn from(value: Stage4State) -> Self {
        let (nav_kind, nav_anchor) = match value.nav_mode {
            Stage4NavMode::Normal => (0, 0),
            Stage4NavMode::Review { return_anchor } => (1, section_code(return_anchor)),
        };
        Self {
            section: section_code(value.current_section),
            nav_kind,
            nav_anchor,
            selected_mode_draft: mode_code(value.selected_mode_draft),
            confirmed_mode: mode_code(value.confirmed_mode),
            opened_sections_mask: value.opened_sections_mask,
            checkpoint_unknown: value.checkpoint_unknown,
            handoff_completed: value.handoff_completed,
        }
    }
}

impl Stage4Dto {
    /// Rebuilds Stage 4 state.
    ///
    /// # Errors
    /// Returns an error for an unknown section/mode/navigation.
    pub fn into_state(self) -> Result<Stage4State, String> {
        let nav_mode = match self.nav_kind {
            0 => Stage4NavMode::Normal,
            1 => Stage4NavMode::Review {
                return_anchor: section_from_code(self.nav_anchor)?,
            },
            other => return Err(format!("unknown nav mode: {other}")),
        };
        Ok(Stage4State {
            current_section: section_from_code(self.section)?,
            nav_mode,
            selected_mode_draft: mode_from_code(self.selected_mode_draft)?,
            confirmed_mode: mode_from_code(self.confirmed_mode)?,
            opened_sections_mask: self.opened_sections_mask,
            checkpoint_unknown: self.checkpoint_unknown,
            handoff_completed: self.handoff_completed,
        })
    }
}

/// Declared authorized IPv4 CIDR (`D03`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CidrDto {
    /// Network address bytes.
    pub network: [u8; 4],
    /// Prefix length (`0..=32`).
    pub prefix_len: u8,
}

/// One persisted `EC` outcome.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EcOutcomeDto {
    /// Remediation catalogue code (`REMxx`, e.g. `7`, `9`, `11`).
    pub remediation: u8,
    /// Lifecycle status code.
    pub status: u8,
    /// Whether the independent readback confirmed the condition.
    pub verified: bool,
    /// Whether a rollback was executed.
    pub rolled_back: bool,
    /// Evidence digest.
    pub evidence_sha: [u8; 32],
}

/// One persisted `EC` target (bounded, no raw secret).
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EcTargetDto {
    /// Target kind code (`1..=20`).
    pub kind: u8,
    /// Firewall profile code for `REM01`.
    #[serde(default)]
    pub profile: Option<u8>,
    /// Guest SID for `REM04`.
    #[serde(default)]
    pub sid: Option<String>,
    /// Inbound rule name for `REM06`.
    #[serde(default)]
    pub rule_name: Option<String>,
    /// Interactive account for `REM03`.
    #[serde(default)]
    pub account: Option<String>,
    /// Idle timeout for `REM03`.
    #[serde(default)]
    pub timeout_s: Option<u32>,
    /// Catalogued package reference for `REM07`/`REM22`.
    #[serde(default)]
    pub package_ref: Option<String>,
    /// Resolved absolute package path for `REM07`/`REM22`.
    #[serde(default)]
    pub package_path: Option<String>,
    /// Package SHA-256 as hex for `REM07`/`REM22`.
    #[serde(default)]
    pub package_sha256: Option<String>,
    /// Closed verification kind for `REM07`/`REM22`.
    #[serde(default)]
    pub verify_kind: Option<u8>,
    /// Verification probe value.
    #[serde(default)]
    pub verify_value: Option<String>,
    /// Expected package signer (Team ID or certificate thumbprint).
    #[serde(default)]
    pub signer: Option<String>,
    /// Volume reference for `REM09`.
    #[serde(default)]
    pub volume_ref: Option<String>,
    /// Account name for `REM11`.
    #[serde(default)]
    pub account_name: Option<String>,
    /// Share name for `REM12`.
    #[serde(default)]
    pub share_name: Option<String>,
    /// Service code for `REM14`.
    #[serde(default)]
    pub service: Option<u8>,
    /// Protocol code for `REM16`.
    #[serde(default)]
    pub protocol: Option<u8>,
    /// USB policy code for `REM19`.
    #[serde(default)]
    pub policy: Option<u8>,
    /// Browser code for `REM20`.
    #[serde(default)]
    pub browser: Option<u8>,
    /// Browser profile for `REM20`.
    #[serde(default)]
    pub browser_profile: Option<String>,
    /// Extension identifier for `REM20`.
    #[serde(default)]
    pub extension_id: Option<String>,
    /// Backup target reference for `REM21`.
    #[serde(default)]
    pub target_ref: Option<String>,
    /// Resolved backup volume path for `REM21`.
    #[serde(default)]
    pub backup_path: Option<String>,
    /// Target version (package `REM07`/`REM22`).
    #[serde(default)]
    pub target_version: Option<String>,
}

/// One persisted `EC` proposal and its pre-state (bounded to 4 KiB).
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EcProposalDto {
    /// Remediation catalogue code (`REMxx`).
    pub remediation: u8,
    /// Exact target.
    pub target: EcTargetDto,
    /// Pre-state digest.
    pub before_digest: [u8; 32],
    /// Bounded pre-state payload.
    pub before_raw: Vec<u8>,
    /// Single-use approval identifier.
    pub approval_id: u64,
    /// Whether the proposal was approved before the restart.
    pub approved: bool,
    /// Whether the approval was consumed.
    pub consumed: bool,
    /// Whether the executor accepted the side effect.
    pub applied: bool,
}

/// Exact `Backup B` write awaiting reconciliation after an `UNKNOWN` outcome.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingBackupBDto {
    /// Revision used to name the backup file (`expected_rev + 1`).
    pub expected_revision: u64,
    /// Expected package digest (or the 32-byte `TEST` label).
    pub expected_sha256: [u8; 32],
    /// Expected package length in KiB.
    pub len_kb: u16,
    /// Whether the `.aakb` package format was used instead of the `.pkg` test double.
    pub real: bool,
}

/// One persisted observed neighbour.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservedPeerDto {
    /// Observed IPv4 bytes.
    pub ipv4: [u8; 4],
    /// Observed MAC bytes.
    pub mac: [u8; 6],
    /// Whether the auditor confirmed it.
    #[serde(default)]
    pub confirmed: bool,
}

impl From<ObservedPeerDto> for ObservedPeer {
    fn from(value: ObservedPeerDto) -> Self {
        Self {
            ipv4: value.ipv4,
            mac: value.mac,
            confirmed: value.confirmed,
        }
    }
}

impl From<ObservedPeer> for ObservedPeerDto {
    fn from(value: ObservedPeer) -> Self {
        Self {
            ipv4: value.ipv4,
            mac: value.mac,
            confirmed: value.confirmed,
        }
    }
}

/// One persisted target entry.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetEntryDto {
    /// Operator-visible label.
    pub label: String,
    /// IPv4 bytes.
    pub ipv4: [u8; 4],
    /// Optional MAC bytes.
    pub mac: Option<[u8; 6]>,
    /// Declared ports.
    #[serde(default)]
    pub ports: Vec<u16>,
    /// Declared service codes.
    #[serde(default)]
    pub services: Vec<u8>,
    /// Database protocol code (`0` none, `1` postgres, `2` mysql, `3` mssql).
    #[serde(default)]
    pub database_protocol: u8,
    /// Expected OS code (`0` unknown, `1` macOS, `2` Windows).
    pub expected_os: u8,
    /// Source code (`1` declared, `2` observed-confirmed).
    pub source: u8,
}

/// Persisted declared/confirmed target list.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetListDto {
    /// Entries in declaration order.
    #[serde(default)]
    pub entries: Vec<TargetEntryDto>,
}

impl From<&TargetList> for TargetListDto {
    fn from(value: &TargetList) -> Self {
        Self {
            entries: value
                .entries()
                .iter()
                .map(|entry| TargetEntryDto {
                    label: entry.label.clone(),
                    ipv4: entry.ipv4,
                    mac: entry.mac,
                    ports: entry.ports.clone(),
                    services: entry
                        .services
                        .iter()
                        .map(|service| *service as u8)
                        .collect(),
                    database_protocol: entry.database_protocol.map_or(0, |protocol| protocol as u8),
                    expected_os: entry.expected_os as u8,
                    source: entry.source as u8,
                })
                .collect(),
        }
    }
}

impl TargetListDto {
    /// Rebuilds a validated target list.
    ///
    /// # Errors
    /// Returns a message for an invalid code, an empty list, or a duplicate address.
    pub fn into_state(self) -> Result<TargetList, String> {
        let mut entries = Vec::with_capacity(self.entries.len());
        for entry in self.entries {
            let expected_os = match entry.expected_os {
                0 => ExpectedOs::Unknown,
                1 => ExpectedOs::MacOs,
                2 => ExpectedOs::Windows,
                _ => return Err("targetList.expectedOs invalid".to_string()),
            };
            let source = match entry.source {
                1 => TargetSource::Declared,
                2 => TargetSource::ObservedConfirmed,
                _ => return Err("targetList.source invalid".to_string()),
            };
            let mut services = Vec::with_capacity(entry.services.len());
            for code in entry.services {
                services.push(
                    aak_core::ServiceKind::from_code(code)
                        .ok_or_else(|| "targetList.services invalid".to_string())?,
                );
            }
            let database_protocol = match entry.database_protocol {
                0 => None,
                code => Some(
                    DatabaseProtocol::from_code(code)
                        .ok_or_else(|| "targetList.databaseProtocol invalid".to_string())?,
                ),
            };
            entries.push(TargetEntry {
                label: entry.label,
                ipv4: entry.ipv4,
                mac: entry.mac,
                ports: entry.ports,
                services,
                database_protocol,
                expected_os,
                source,
            });
        }
        TargetList::from_entries(entries).map_err(|error| error.code().to_string())
    }
}

/// Stage 5 DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stage5Dto {
    /// Revision.
    pub revision: u64,
    /// Pending unknown.
    pub pending_write_unknown: bool,
    /// Inactivity lock.
    pub inactivity_locked: bool,
    /// Company version.
    pub company_version: u32,
    /// Perceived risk code.
    pub perceived_risk: Option<u8>,
    /// Designation version.
    pub designation_version: u32,
    /// Designation code.
    pub designation_kind: Option<u8>,
    /// Scope version.
    pub scope_version: u32,
    /// BYOD flag.
    pub byod_explicitly_authorized: bool,
    /// Declared authorized IPv4 CIDRs (`D03`); empty for pre-OD-18 snapshots.
    #[serde(default)]
    pub authorized_cidrs: Vec<CidrDto>,
    /// Director credential.
    pub director_credential: u8,
    /// Info confirmed scope.
    pub info_confirmed_scope: Option<u32>,
    /// Auditor credential.
    pub auditor_credential: u8,
    /// Credential epoch.
    pub credential_epoch: u32,
    /// Credential designation bound.
    pub credential_designation_bound: u32,
    /// Credential scope bound.
    pub credential_scope_bound: u32,
    /// Handover status.
    pub handover: u8,
    /// Auditor entry bound.
    pub auditor_entry_bound: Option<(u32, u32, u32)>,
    /// Declarations completed.
    pub declarations_completed: bool,
}

impl From<Stage5State> for Stage5Dto {
    fn from(value: Stage5State) -> Self {
        Self {
            revision: value.revision.0,
            pending_write_unknown: value.pending_write_unknown,
            inactivity_locked: value.inactivity_locked,
            company_version: value.company_version,
            perceived_risk: value.perceived_risk.map(risk_code),
            designation_version: value.designation_version,
            designation_kind: value.designation_kind.map(designation_code),
            scope_version: value.scope_version.0,
            byod_explicitly_authorized: value.byod_explicitly_authorized,
            authorized_cidrs: value
                .authorized_cidrs
                .iter()
                .flatten()
                .map(|cidr| CidrDto {
                    network: cidr.network,
                    prefix_len: cidr.prefix_len,
                })
                .collect(),
            director_credential: credential_code(value.director_credential),
            info_confirmed_scope: value.info_confirmed_scope.map(|scope| scope.0),
            auditor_credential: credential_code(value.auditor_credential),
            credential_epoch: value.credential_epoch.0,
            credential_designation_bound: value.credential_designation_bound,
            credential_scope_bound: value.credential_scope_bound.0,
            handover: handover_code(value.handover),
            auditor_entry_bound: value
                .auditor_entry_bound
                .map(|(scope, designation, epoch)| (scope.0, designation, epoch.0)),
            declarations_completed: value.declarations_completed,
        }
    }
}

impl Stage5Dto {
    /// Rebuilds Stage 5 state.
    ///
    /// # Errors
    /// Returns an error for an unknown enum code.
    pub fn into_state(self) -> Result<Stage5State, String> {
        Ok(Stage5State {
            revision: Revision(self.revision),
            pending_write_unknown: self.pending_write_unknown,
            inactivity_locked: self.inactivity_locked,
            company_version: self.company_version,
            perceived_risk: self.perceived_risk.map(risk_from_code).transpose()?,
            designation_version: self.designation_version,
            designation_kind: self
                .designation_kind
                .map(designation_from_code)
                .transpose()?,
            scope_version: ScopeVersion(self.scope_version),
            byod_explicitly_authorized: self.byod_explicitly_authorized,
            authorized_cidrs: {
                if self.authorized_cidrs.len() > 16 {
                    return Err("stage5.authorized_cidrs exceeds 16 entries".to_string());
                }
                let mut slots = [None; 16];
                for (slot, cidr) in slots.iter_mut().zip(self.authorized_cidrs.iter()) {
                    *slot = Some(
                        Ipv4Cidr::new(cidr.network, cidr.prefix_len)
                            .ok_or_else(|| "stage5.authorized_cidrs invalid prefix".to_string())?,
                    );
                }
                slots
            },
            director_credential: credential_from_code(self.director_credential)?,
            info_confirmed_scope: self.info_confirmed_scope.map(ScopeVersion),
            auditor_credential: credential_from_code(self.auditor_credential)?,
            credential_epoch: CredentialEpoch(self.credential_epoch),
            credential_designation_bound: self.credential_designation_bound,
            credential_scope_bound: ScopeVersion(self.credential_scope_bound),
            handover: handover_from_code(self.handover)?,
            auditor_entry_bound: self.auditor_entry_bound.map(|(scope, designation, epoch)| {
                (ScopeVersion(scope), designation, CredentialEpoch(epoch))
            }),
            declarations_completed: self.declarations_completed,
        })
    }
}

/// Stage 6 artifacts DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stage6Dto {
    /// Phase blocked.
    pub phase_blocked: bool,
    /// Blocked record verified.
    pub blocked_record_verified: bool,
    /// Closure confirmed.
    pub closure_confirmed: bool,
    /// Coverage ready.
    pub coverage_ready: bool,
    /// Intermediate report verified.
    pub intermediate_report_verified: bool,
    /// Host preparation routed.
    pub host_preparation_routed: bool,
    /// Pending unknown.
    pub pending_unknown: bool,
}

impl From<Stage6ArtifactsState> for Stage6Dto {
    fn from(value: Stage6ArtifactsState) -> Self {
        Self {
            phase_blocked: value.phase_blocked,
            blocked_record_verified: value.blocked_record_verified,
            closure_confirmed: value.closure_confirmed,
            coverage_ready: value.coverage_ready,
            intermediate_report_verified: value.intermediate_report_verified,
            host_preparation_routed: value.host_preparation_routed,
            pending_unknown: value.pending_unknown,
        }
    }
}

impl From<Stage6Dto> for Stage6ArtifactsState {
    fn from(value: Stage6Dto) -> Self {
        Self {
            phase_blocked: value.phase_blocked,
            blocked_record_verified: value.blocked_record_verified,
            closure_confirmed: value.closure_confirmed,
            coverage_ready: value.coverage_ready,
            intermediate_report_verified: value.intermediate_report_verified,
            host_preparation_routed: value.host_preparation_routed,
            pending_unknown: value.pending_unknown,
        }
    }
}

/// Single-use approval DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApprovalDto {
    /// Actor.
    pub actor_id: u8,
    /// Plan digest.
    pub plan_digest: [u8; 32],
    /// Preview digest.
    pub preview_content_digest: [u8; 32],
    /// Issued at.
    pub issued_at_utc_s: u64,
    /// Consumed.
    pub consumed: bool,
}

impl From<SingleUseApproval> for ApprovalDto {
    fn from(value: SingleUseApproval) -> Self {
        Self {
            actor_id: value.actor_id,
            plan_digest: value.plan_digest,
            preview_content_digest: value.preview_content_digest,
            issued_at_utc_s: value.issued_at_utc_s,
            consumed: value.consumed,
        }
    }
}

impl From<ApprovalDto> for SingleUseApproval {
    fn from(value: ApprovalDto) -> Self {
        Self {
            actor_id: value.actor_id,
            plan_digest: value.plan_digest,
            preview_content_digest: value.preview_content_digest,
            issued_at_utc_s: value.issued_at_utc_s,
            consumed: value.consumed,
        }
    }
}

/// Stage 8 DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stage8Dto {
    /// Report state.
    pub report_state: u8,
    /// Step 8 state.
    pub step8_state: u8,
    /// Export state.
    pub export_state: u8,
    /// Backup state.
    pub backup_b_state: u8,
    /// Pending uncertainty.
    pub pending_uncertainty: Option<(u64, u8)>,
    /// Blocking incident.
    pub blocking_security_incident: bool,
    /// Candidate digest.
    pub candidate_digest: [u8; 32],
    /// Candidate coverage.
    pub candidate_coverage: Option<SnapshotCoverage>,
    /// Validated digest.
    pub validated_report_digest: Option<[u8; 32]>,
    /// Validated coverage.
    pub validated_coverage: Option<SnapshotCoverage>,
    /// Retention expiry.
    pub retention_expires_utc_s: Option<u64>,
    /// Approval.
    pub approval: Option<ApprovalDto>,
    /// Expected artifacts digest.
    pub expected_published_artifacts_digest: Option<[u8; 32]>,
    /// Mandatory deliverables verified.
    pub mandatory_deliverables_verified: bool,
    /// Secret session active.
    pub secret_session_active: bool,
    /// Secret buffer destroyed.
    pub secret_buffer_destroyed: bool,
    /// Secret deadline.
    pub secret_deadline_mono_ms: Option<u64>,
    /// Secret creation monotonic time.
    #[serde(default)]
    pub secret_created_mono_ms: Option<u64>,
    /// Secret publication monotonic time.
    #[serde(default)]
    pub secret_published_mono_ms: Option<u64>,
    /// Secret last-activity monotonic time.
    #[serde(default)]
    pub secret_last_activity_mono_ms: Option<u64>,
    /// Secret end reason code.
    #[serde(default)]
    pub secret_end_reason: Option<u8>,
    /// Backup B ref.
    pub backup_b_ref: Option<ArtifactRefDto>,
    /// Backup failure reason.
    pub backup_b_failure_reason: Option<u16>,
}

impl From<Stage8View> for Stage8Dto {
    fn from(value: Stage8View) -> Self {
        Self {
            report_state: report_code(value.report_state),
            step8_state: step8_code(value.step8_state),
            export_state: export_code(value.export_state),
            backup_b_state: backup_code(value.backup_b_state),
            pending_uncertainty: value
                .pending_uncertainty
                .map(|pending| (pending.intent_id, uncertainty_code(pending.kind))),
            blocking_security_incident: value.blocking_security_incident,
            candidate_digest: value.candidate_digest,
            candidate_coverage: value.candidate_coverage.map(Into::into),
            validated_report_digest: value.validated_report_digest,
            validated_coverage: value.validated_coverage.map(Into::into),
            retention_expires_utc_s: value.retention_expires_utc_s,
            approval: value.approval.map(Into::into),
            expected_published_artifacts_digest: value.expected_published_artifacts_digest,
            mandatory_deliverables_verified: value.mandatory_deliverables_verified,
            secret_session_active: value.secret_session_active,
            secret_buffer_destroyed: value.secret_buffer_destroyed,
            secret_deadline_mono_ms: value.secret_deadline_mono_ms,
            secret_created_mono_ms: value.secret_created_mono_ms,
            secret_published_mono_ms: value.secret_published_mono_ms,
            secret_last_activity_mono_ms: value.secret_last_activity_mono_ms,
            secret_end_reason: value.secret_end_reason.map(secret_end_code),
            backup_b_ref: value.backup_b_ref.map(Into::into),
            backup_b_failure_reason: value.backup_b_failure_reason,
        }
    }
}

impl Stage8Dto {
    /// Rebuilds Stage 8 state.
    ///
    /// # Errors
    /// Returns an error for an unknown enum code.
    pub fn into_context(self) -> Result<Stage8Context, String> {
        Ok(Stage8Context::restore(Stage8View {
            report_state: report_from_code(self.report_state)?,
            step8_state: step8_from_code(self.step8_state)?,
            export_state: export_from_code(self.export_state)?,
            backup_b_state: backup_from_code(self.backup_b_state)?,
            pending_uncertainty: match self.pending_uncertainty {
                Some((intent_id, kind)) => Some(PendingUncertainty {
                    intent_id,
                    kind: uncertainty_from_code(kind)?,
                }),
                None => None,
            },
            blocking_security_incident: self.blocking_security_incident,
            candidate_digest: self.candidate_digest,
            candidate_coverage: self.candidate_coverage.map(Into::into),
            validated_report_digest: self.validated_report_digest,
            validated_coverage: self.validated_coverage.map(Into::into),
            retention_expires_utc_s: self.retention_expires_utc_s,
            approval: self.approval.map(Into::into),
            expected_published_artifacts_digest: self.expected_published_artifacts_digest,
            mandatory_deliverables_verified: self.mandatory_deliverables_verified,
            secret_session_active: self.secret_session_active,
            secret_buffer_destroyed: self.secret_buffer_destroyed,
            secret_deadline_mono_ms: self.secret_deadline_mono_ms,
            secret_created_mono_ms: self.secret_created_mono_ms,
            secret_published_mono_ms: self.secret_published_mono_ms,
            secret_last_activity_mono_ms: self.secret_last_activity_mono_ms,
            secret_end_reason: match self.secret_end_reason {
                Some(code) => Some(secret_end_from_code(code)?),
                None => None,
            },
            backup_b_ref: self
                .backup_b_ref
                .map(ArtifactRefDto::into_artifact)
                .transpose()?,
            backup_b_failure_reason: self.backup_b_failure_reason,
        }))
    }
}

/// Host coverage SoA DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostSoaDto {
    /// Asset ids.
    pub asset_ids: Vec<[u8; 16]>,
    /// Applicable masks.
    pub applicable_mask: Vec<u32>,
    /// Covered masks.
    pub covered_mask: Vec<u32>,
    /// Unknown/fail masks.
    pub unknown_fail_mask: Vec<u32>,
    /// Unfavorable masks.
    pub unfavorable_mask: Vec<u32>,
    /// Simulated origin masks.
    pub origin_sim_mask: Vec<u32>,
    /// Baseline states.
    pub baseline_state: Vec<u8>,
    /// Module dispositions.
    pub modules_disposition_mask: Vec<u8>,
    /// EC verified masks.
    pub ec_verified_mask: Vec<u32>,
    /// Included count.
    pub included_count: u16,
}

impl From<HostCoverageSoA> for HostSoaDto {
    fn from(value: HostCoverageSoA) -> Self {
        Self {
            asset_ids: value.asset_ids.iter().map(|asset| asset.0).collect(),
            applicable_mask: value.applicable_mask.to_vec(),
            covered_mask: value.covered_mask.to_vec(),
            unknown_fail_mask: value.unknown_fail_mask.to_vec(),
            unfavorable_mask: value.unfavorable_mask.to_vec(),
            origin_sim_mask: value.origin_sim_mask.to_vec(),
            baseline_state: value
                .baseline_state
                .iter()
                .map(|state| match state {
                    aak_core::BaselineStatus::Open => 0,
                    aak_core::BaselineStatus::ClosedVerified => 1,
                })
                .collect(),
            modules_disposition_mask: value.modules_disposition_mask.to_vec(),
            ec_verified_mask: value.ec_verified_mask.to_vec(),
            included_count: value.included_count,
        }
    }
}

impl HostSoaDto {
    /// Rebuilds the host SoA.
    ///
    /// # Errors
    /// Returns an error if an array has the wrong length or an unknown baseline code.
    pub fn into_state(self) -> Result<HostCoverageSoA, String> {
        if self.asset_ids.len() != MAX_INCLUDED_HOSTS
            || self.applicable_mask.len() != MAX_INCLUDED_HOSTS
            || self.covered_mask.len() != MAX_INCLUDED_HOSTS
            || self.unknown_fail_mask.len() != MAX_INCLUDED_HOSTS
            || self.unfavorable_mask.len() != MAX_INCLUDED_HOSTS
            || self.origin_sim_mask.len() != MAX_INCLUDED_HOSTS
            || self.baseline_state.len() != MAX_INCLUDED_HOSTS
            || self.modules_disposition_mask.len() != MAX_INCLUDED_HOSTS
            || self.ec_verified_mask.len() != MAX_INCLUDED_HOSTS
        {
            return Err("host SoA array length mismatch".to_owned());
        }
        if self.included_count as usize > MAX_INCLUDED_HOSTS {
            return Err("host included_count exceeds capacity".to_owned());
        }
        let mut soa = HostCoverageSoA::new();
        for (index, asset) in self.asset_ids.iter().enumerate() {
            soa.asset_ids[index] = AssetId(*asset);
            soa.applicable_mask[index] = self.applicable_mask[index];
            soa.covered_mask[index] = self.covered_mask[index];
            soa.unknown_fail_mask[index] = self.unknown_fail_mask[index];
            soa.unfavorable_mask[index] = self.unfavorable_mask[index];
            soa.origin_sim_mask[index] = self.origin_sim_mask[index];
            soa.baseline_state[index] = match self.baseline_state[index] {
                0 => aak_core::BaselineStatus::Open,
                1 => aak_core::BaselineStatus::ClosedVerified,
                other => return Err(format!("unknown baseline state: {other}")),
            };
            soa.modules_disposition_mask[index] = self.modules_disposition_mask[index];
            soa.ec_verified_mask[index] = self.ec_verified_mask[index];
        }
        soa.included_count = self.included_count;
        Ok(soa)
    }
}

/// R2 — per-host session DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostSessionDto {
    /// Host asset id.
    pub asset_id: [u8; 16],
    /// Slot in the coverage SoA and registry.
    pub slot: u16,
    /// Cockpit display name.
    pub display_name: String,
    /// Observed hostname.
    #[serde(default)]
    pub hostname: String,
    /// Observed hardware identifier.
    #[serde(default)]
    pub hardware_id: String,
    /// Whether identity was explicitly verified.
    #[serde(default)]
    pub identity_verified: bool,
    /// Inclusion timestamp (UTC seconds).
    pub included_at_utc_s: u64,
    /// Closure timestamp (UTC seconds), when closed.
    pub closed_at_utc_s: Option<u64>,
    /// Host status code (`0 = Undetermined`, `1 = ATerminer`, `2 = Complet`).
    pub status: u8,
    /// Session state code (`0 = Included` … `4 = Closed`).
    pub state: u8,
    /// First flat control record index.
    pub record_start: u16,
    /// Number of flat control records (`0..=26`).
    pub record_len: u8,
    /// Reviewed module mask (`M01..M08`).
    #[serde(default)]
    pub review_mask: u8,
    /// Attributed H26 declaration, when present.
    #[serde(default)]
    pub h26_declaration: Option<crate::h26::H26Declaration>,
    /// Persisted H26 declaration reference, when present.
    #[serde(default)]
    pub h26_declaration_ref: Option<ArtifactRefDto>,
    /// Verified baseline deliverable, when present.
    #[serde(default)]
    pub baseline_deliverable: Option<DeliverableDto>,
    /// Last H04-A update check summary, when persisted.
    #[serde(default)]
    pub update_check: Option<HostUpdateCheckDto>,
}

/// R2 — bounded H04-A update check summary.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostUpdateCheckDto {
    /// `UpdateCheckStatus` code (`1..=5`).
    pub status: u8,
    /// Source label.
    pub source: String,
    /// Number of proposed updates.
    pub update_count: u16,
    /// Normalized observation code.
    pub observation_code: u32,
}

impl HostSessionDto {
    /// Builds a DTO from a restored session record and lifecycle state.
    #[must_use]
    pub fn from_parts(
        record: HostSessionRecord,
        state: HostSessionState,
        record_start: u16,
        record_len: u8,
    ) -> Self {
        Self {
            asset_id: record.asset_id.0,
            slot: record.slot,
            display_name: record.display_name,
            hostname: record.hostname,
            hardware_id: record.hardware_id,
            identity_verified: record.identity_verified,
            included_at_utc_s: record.included_at_utc_s,
            closed_at_utc_s: record.closed_at_utc_s,
            status: match record.status {
                HostPostStatus::Undetermined => 0,
                HostPostStatus::ATerminer => 1,
                HostPostStatus::Complet => 2,
            },
            state: state_code(state),
            record_start,
            record_len,
            review_mask: 0,
            h26_declaration: None,
            h26_declaration_ref: None,
            baseline_deliverable: None,
            update_check: None,
        }
    }

    /// Converts the DTO into the core session record, state and span.
    ///
    /// # Errors
    /// Returns a message for an unknown status/state code or an incoherent closure timestamp.
    pub fn into_parts(self) -> Result<(HostSessionRecord, HostSessionState, u16, u8), String> {
        let status = match self.status {
            0 => HostPostStatus::Undetermined,
            1 => HostPostStatus::ATerminer,
            2 => HostPostStatus::Complet,
            other => return Err(format!("unknown host status: {other}")),
        };
        let state = match self.state {
            0 => HostSessionState::Included,
            1 => HostSessionState::BaselineOpen,
            2 => HostSessionState::BaselineClosed,
            3 => HostSessionState::ModulesOpen,
            4 => HostSessionState::Closed,
            other => return Err(format!("unknown host state: {other}")),
        };
        if matches!(state, HostSessionState::Closed) != self.closed_at_utc_s.is_some() {
            return Err("host closure timestamp/state mismatch".to_owned());
        }
        Ok((
            HostSessionRecord {
                asset_id: AssetId(self.asset_id),
                slot: self.slot,
                display_name: self.display_name,
                hostname: self.hostname,
                hardware_id: self.hardware_id,
                identity_verified: self.identity_verified,
                included_at_utc_s: self.included_at_utc_s,
                closed_at_utc_s: self.closed_at_utc_s,
                status,
            },
            state,
            self.record_start,
            self.record_len,
        ))
    }
}

/// Migrates a legacy mono-host snapshot into the v5 session list.
///
/// # Errors
/// Returns a message for an invalid SoA shape, a slot outside included hosts, a record span
/// above 26, or a H26/deliverable mismatch.
pub fn migrate_v4_host_sessions(
    host: &HostSoaDto,
    host_slot: Option<u16>,
    records_len: usize,
    h26: Option<crate::h26::H26Declaration>,
    h26_ref: Option<ArtifactRefDto>,
    deliverable: Option<DeliverableDto>,
) -> Result<(Vec<HostSessionDto>, Option<u16>), String> {
    if host.asset_ids.len() != MAX_INCLUDED_HOSTS || host.baseline_state.len() != MAX_INCLUDED_HOSTS
    {
        return Err("host SoA array length mismatch".to_owned());
    }
    if host.included_count == 0 {
        return Ok((Vec::new(), None));
    }
    if host.included_count > 1 {
        return Err("legacy multi-host snapshot without sessions".to_owned());
    }
    let slot = host_slot.unwrap_or(0);
    let index = slot as usize;
    if index >= host.included_count as usize {
        return Err("legacy host slot outside included hosts".to_owned());
    }
    if h26.is_some() != h26_ref.is_some() {
        return Err("legacy H26 declaration/reference mismatch".to_owned());
    }
    if deliverable
        .as_ref()
        .is_some_and(|item| item.asset_id != host.asset_ids[index])
    {
        return Err("legacy deliverable asset mismatch".to_owned());
    }
    let state = if host.baseline_state[index] == 1 {
        HostSessionState::BaselineClosed
    } else if host_slot.is_some() {
        HostSessionState::BaselineOpen
    } else {
        HostSessionState::Included
    };
    let record_len =
        u8::try_from(records_len).map_err(|_| "legacy record span exceeds u8".to_owned())?;
    if record_len > 26 {
        return Err("legacy record span exceeds 26 controls".to_owned());
    }
    let record = HostSessionRecord {
        asset_id: AssetId(host.asset_ids[index]),
        slot,
        display_name: "Poste local".to_owned(),
        hostname: "Poste local".to_owned(),
        hardware_id: aak_ports::hex_encode(&host.asset_ids[index]),
        identity_verified: false,
        included_at_utc_s: 0,
        closed_at_utc_s: None,
        status: HostPostStatus::Undetermined,
    };
    let mut session = HostSessionDto::from_parts(record, state, 0, record_len);
    session.h26_declaration = h26;
    session.h26_declaration_ref = h26_ref;
    session.baseline_deliverable = deliverable;
    let active = if state == HostSessionState::BaselineOpen {
        Some(slot)
    } else {
        None
    };
    Ok((vec![session], active))
}

/// Validates the v5 host sessions against the SoA and the flat control records.
///
/// # Errors
/// Returns a message on slot/asset drift, invalid span, closure mismatch, ambiguous active
/// host, or a H26 declaration/reference mismatch.
pub fn validate_host_session_parts(
    host: &HostSoaDto,
    sessions: &[HostSessionDto],
    active: Option<u16>,
    records_len: usize,
) -> Result<(), String> {
    if sessions.len() != host.included_count as usize {
        return Err("host sessions/included count mismatch".to_owned());
    }
    if sessions.len() > MAX_INCLUDED_HOSTS {
        return Err("host sessions exceed capacity".to_owned());
    }
    let mut open_slot = None;
    let mut identities = std::collections::BTreeSet::new();
    for (index, session) in sessions.iter().enumerate() {
        if session.hostname.trim().is_empty() || session.hardware_id.trim().is_empty() {
            return Err("host identity missing".to_owned());
        }
        if !identities.insert((
            session.hostname.to_ascii_lowercase(),
            session.hardware_id.clone(),
        )) {
            return Err("duplicate host identity".to_owned());
        }
        if session.slot as usize != index {
            return Err("host session slot order mismatch".to_owned());
        }
        if session.asset_id != host.asset_ids[index] {
            return Err("host session asset mismatch".to_owned());
        }
        let span_end = usize::from(session.record_start) + usize::from(session.record_len);
        if session.record_len > 26 || span_end > records_len {
            return Err("host session record span invalid".to_owned());
        }
        if session.h26_declaration.is_some() != session.h26_declaration_ref.is_some() {
            return Err("host H26 declaration/reference mismatch".to_owned());
        }
        if let Some(deliverable) = session.baseline_deliverable.as_ref() {
            if deliverable.asset_id != session.asset_id {
                return Err("host deliverable asset mismatch".to_owned());
            }
        }
        if session.state > 4 || session.status > 2 {
            return Err("unknown host state/status code".to_owned());
        }
        if (session.state == 4) != session.closed_at_utc_s.is_some() {
            return Err("host closure timestamp/state mismatch".to_owned());
        }
        if session.state == 1 {
            if open_slot.is_some() {
                return Err("multiple open host baselines".to_owned());
            }
            open_slot = Some(session.slot);
        }
    }
    if open_slot != active {
        return Err("active host/baseline mismatch".to_owned());
    }
    Ok(())
}

/// R3 — one room DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomDto {
    /// Room id.
    pub id: u16,
    /// Display name.
    pub name: String,
    /// Display order.
    pub order: u16,
    /// Plan X coordinate.
    #[serde(default)]
    pub x: Option<u16>,
    /// Plan Y coordinate.
    #[serde(default)]
    pub y: Option<u16>,
    /// Floor number.
    #[serde(default)]
    pub floor: Option<i8>,
    /// Display tone (`1 = ok`, `2 = warn`, `3 = risk`).
    #[serde(default)]
    pub tone: Option<u8>,
    /// Declared alert count.
    #[serde(default)]
    pub alert_count: Option<u16>,
}

/// R3 — one parc device DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcDeviceDto {
    /// Device id.
    pub id: u32,
    /// Room id.
    pub room_id: u16,
    /// Display label.
    pub label: String,
    /// Declared device type code (`0 = UNKNOWN`).
    #[serde(default)]
    pub device_type: u8,
    /// Host asset, when confirmed.
    pub asset_id: Option<[u8; 16]>,
    /// IPv4 address.
    pub ipv4: Option<[u8; 4]>,
    /// MAC address.
    pub mac: Option<[u8; 6]>,
    /// Serial number.
    pub serial: Option<String>,
    /// Source code (`1 = Declared`, `2 = Observed`, `3 = Confirmed`).
    pub source: u8,
    /// State code (`0 = Declared` … `5 = Excluded`).
    pub state: u8,
    /// Observation timestamp.
    pub observed_at_utc_s: Option<u64>,
    /// Exclusion reason.
    pub exclusion_reason: Option<String>,
}

/// R3 — parc DTO.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcDto {
    /// Rooms.
    pub rooms: Vec<RoomDto>,
    /// Devices.
    pub devices: Vec<ParcDeviceDto>,
}

impl From<&Parc> for ParcDto {
    fn from(value: &Parc) -> Self {
        Self {
            rooms: value
                .rooms()
                .iter()
                .map(|room| RoomDto {
                    id: room.id,
                    name: room.name.clone(),
                    order: room.order,
                    x: room.x,
                    y: room.y,
                    floor: room.floor,
                    tone: room.tone,
                    alert_count: room.alert_count,
                })
                .collect(),
            devices: value
                .devices()
                .iter()
                .map(|device| ParcDeviceDto {
                    id: device.id,
                    room_id: device.room_id,
                    label: device.label.clone(),
                    device_type: device.device_type.as_u8(),
                    asset_id: device.asset_id.map(|asset| asset.0),
                    ipv4: device.ipv4,
                    mac: device.mac,
                    serial: device.serial.clone(),
                    source: device.source as u8,
                    state: device.state as u8,
                    observed_at_utc_s: device.observed_at_utc_s,
                    exclusion_reason: device.exclusion_reason.clone(),
                })
                .collect(),
        }
    }
}

impl ParcDto {
    /// Rebuilds the parc.
    ///
    /// # Errors
    /// Returns a message for unknown codes or invalid persisted state.
    pub fn into_parc(self) -> Result<Parc, String> {
        let rooms = self
            .rooms
            .into_iter()
            .map(|room| Room {
                id: room.id,
                name: room.name,
                order: room.order,
                x: room.x,
                y: room.y,
                floor: room.floor,
                tone: room.tone,
                alert_count: room.alert_count,
            })
            .collect();
        let devices = self
            .devices
            .into_iter()
            .map(|device| {
                let source = match device.source {
                    1 => ParcSource::Declared,
                    2 => ParcSource::Observed,
                    3 => ParcSource::Confirmed,
                    other => return Err(format!("unknown parc source: {other}")),
                };
                let state = match device.state {
                    0 => ParcDeviceState::Declared,
                    1 => ParcDeviceState::Observed,
                    2 => ParcDeviceState::Confirmed,
                    3 => ParcDeviceState::ToIdentify,
                    4 => ParcDeviceState::ToQualify,
                    5 => ParcDeviceState::Excluded,
                    other => return Err(format!("unknown parc state: {other}")),
                };
                let device_type = ParcDeviceType::from_u8(device.device_type)
                    .ok_or_else(|| format!("unknown parc device type: {}", device.device_type))?;
                Ok(ParcDevice {
                    id: device.id,
                    room_id: device.room_id,
                    label: device.label,
                    device_type,
                    asset_id: device.asset_id.map(AssetId),
                    ipv4: device.ipv4,
                    mac: device.mac,
                    serial: device.serial,
                    source,
                    state,
                    observed_at_utc_s: device.observed_at_utc_s,
                    exclusion_reason: device.exclusion_reason,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Parc::from_parts(rooms, devices).map_err(|error| error.code().to_owned())
    }
}

/// Network SoA DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSoaDto {
    /// Asset ids.
    pub asset_ids: Vec<[u8; 16]>,
    /// Hostname hashes.
    pub hostname_hashes: Vec<u64>,
    /// Display name hashes.
    pub display_name_hashes: Vec<u64>,
    /// Applicable R masks.
    pub r_applicable_mask: Vec<u32>,
    /// Covered R masks.
    pub r_covered_mask: Vec<u32>,
    /// Link statuses.
    pub link_status: Vec<u8>,
    /// Count.
    pub count: u16,
}

impl From<NetworkAssetSoA> for NetworkSoaDto {
    fn from(value: NetworkAssetSoA) -> Self {
        Self {
            asset_ids: value.asset_ids.iter().map(|asset| asset.0).collect(),
            hostname_hashes: value.hostname_hashes.to_vec(),
            display_name_hashes: value.display_name_hashes.to_vec(),
            r_applicable_mask: value.r_applicable_mask.to_vec(),
            r_covered_mask: value.r_covered_mask.to_vec(),
            link_status: value
                .link_status
                .iter()
                .map(|status| match status {
                    aak_core::AssetLinkStatus::ToIdentify => 0,
                    aak_core::AssetLinkStatus::LinkedAuto => 1,
                    aak_core::AssetLinkStatus::LinkedPhysical => 2,
                })
                .collect(),
            count: value.count,
        }
    }
}

impl NetworkSoaDto {
    /// Rebuilds the network SoA.
    ///
    /// # Errors
    /// Returns an error if an array has the wrong length or an unknown link code.
    pub fn into_state(self) -> Result<NetworkAssetSoA, String> {
        if self.asset_ids.len() != MAX_NETWORK_ASSETS
            || self.hostname_hashes.len() != MAX_NETWORK_ASSETS
            || self.display_name_hashes.len() != MAX_NETWORK_ASSETS
            || self.r_applicable_mask.len() != MAX_NETWORK_ASSETS
            || self.r_covered_mask.len() != MAX_NETWORK_ASSETS
            || self.link_status.len() != MAX_NETWORK_ASSETS
        {
            return Err("network SoA array length mismatch".to_owned());
        }
        let mut soa = NetworkAssetSoA::new();
        for (index, asset) in self.asset_ids.iter().enumerate() {
            soa.asset_ids[index] = AssetId(*asset);
            soa.hostname_hashes[index] = self.hostname_hashes[index];
            soa.display_name_hashes[index] = self.display_name_hashes[index];
            soa.r_applicable_mask[index] = self.r_applicable_mask[index];
            soa.r_covered_mask[index] = self.r_covered_mask[index];
            soa.link_status[index] = match self.link_status[index] {
                0 => aak_core::AssetLinkStatus::ToIdentify,
                1 => aak_core::AssetLinkStatus::LinkedAuto,
                2 => aak_core::AssetLinkStatus::LinkedPhysical,
                other => return Err(format!("unknown link status: {other}")),
            };
        }
        soa.count = self.count;
        Ok(soa)
    }
}

/// Control record DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordDto {
    /// Asset id.
    pub asset_id: [u8; 16],
    /// Collection run id.
    pub run_id: u64,
    /// Control index (`0..=25`).
    pub control: u8,
    /// Support tag.
    pub support_tag: u8,
    /// Support reason.
    pub support_reason: u16,
    /// Quality.
    pub quality: u8,
    /// Observation code.
    pub observation_code: u32,
    /// Persisted evidence artifact reference.
    pub evidence_ref: ArtifactRefDto,
    /// Simulated origin.
    pub origin_simulated: bool,
}

impl From<ControlRecord> for RecordDto {
    fn from(value: ControlRecord) -> Self {
        let (support_tag, support_reason) = match value.support {
            CapabilitySupport::AvailableVerified => (1, 0),
            CapabilitySupport::SpecifiedNotDelivered => (2, 0),
            CapabilitySupport::Unavailable { reason_code } => (3, reason_code),
            CapabilitySupport::NotApplicableWithReason { reason_code } => (4, reason_code),
            CapabilitySupport::ImplementedUntested => (5, 0),
            CapabilitySupport::SimulatedTestOnly => (6, 0),
            CapabilitySupport::Declared => (7, 0),
        };
        Self {
            asset_id: value.asset_id.0,
            run_id: value.run_id,
            control: value.control as u8,
            support_tag,
            support_reason,
            quality: match value.quality {
                DataQuality::Valid => 1,
                DataQuality::Partial => 2,
                DataQuality::Unknown => 3,
            },
            observation_code: value.observation_code,
            evidence_ref: value.evidence_ref.into(),
            origin_simulated: matches!(value.origin, EvidenceOrigin::Simulated { .. }),
        }
    }
}

impl RecordDto {
    /// Rebuilds a control record.
    ///
    /// # Errors
    /// Returns an error for an unknown control/support/quality code.
    pub fn into_record(self) -> Result<ControlRecord, String> {
        Ok(ControlRecord {
            asset_id: AssetId(self.asset_id),
            run_id: self.run_id,
            control: HostControlId::from_index(self.control)
                .ok_or_else(|| "invalid control index".to_owned())?,
            support: match self.support_tag {
                1 => CapabilitySupport::AvailableVerified,
                2 => CapabilitySupport::SpecifiedNotDelivered,
                3 => CapabilitySupport::Unavailable {
                    reason_code: self.support_reason,
                },
                4 => CapabilitySupport::NotApplicableWithReason {
                    reason_code: self.support_reason,
                },
                5 => CapabilitySupport::ImplementedUntested,
                6 => CapabilitySupport::SimulatedTestOnly,
                7 => CapabilitySupport::Declared,
                other => return Err(format!("unknown support tag: {other}")),
            },
            quality: match self.quality {
                1 => DataQuality::Valid,
                2 => DataQuality::Partial,
                3 => DataQuality::Unknown,
                other => return Err(format!("unknown quality: {other}")),
            },
            observation_code: self.observation_code,
            evidence_ref: self.evidence_ref.into_artifact()?,
            origin: if self.origin_simulated {
                EvidenceOrigin::Simulated {
                    hypothesis_id: aak_adapters_sim::HYP_LOT_B_SIM,
                }
            } else {
                EvidenceOrigin::Real
            },
        })
    }
}

/// Verified deliverable DTO.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliverableDto {
    /// JSON ref.
    pub json_ref: ArtifactRefDto,
    /// Markdown ref.
    pub markdown_ref: ArtifactRefDto,
    /// Control count.
    pub control_count: usize,
    /// Asset id.
    pub asset_id: [u8; 16],
}

impl From<VerifiedDeliverable> for DeliverableDto {
    fn from(value: VerifiedDeliverable) -> Self {
        Self {
            json_ref: value.json_ref.into(),
            markdown_ref: value.markdown_ref.into(),
            control_count: value.control_count,
            asset_id: value.asset_id.0,
        }
    }
}

impl DeliverableDto {
    /// Rebuilds a verified deliverable.
    ///
    /// # Errors
    /// Returns an error for an invalid artifact reference.
    pub fn into_deliverable(self) -> Result<VerifiedDeliverable, String> {
        Ok(VerifiedDeliverable {
            json_ref: self.json_ref.into_artifact()?,
            markdown_ref: self.markdown_ref.into_artifact()?,
            control_count: self.control_count,
            asset_id: AssetId(self.asset_id),
        })
    }
}

/// One exclusion review inherited from the previous audit.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExclusionReviewDto {
    /// Previous device id.
    pub device_id: u32,
    /// `1` keep, `2` lift.
    pub review: u8,
}

/// One persisted single-use `R20` approval.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct R20ApprovalDto {
    /// Unique approval identifier.
    pub approval_id: u64,
    /// Bound target IPv4.
    pub target_ipv4: [u8; 4],
    /// Scope version at approval time.
    pub scope_version: u32,
    /// Creation UTC seconds.
    pub created_at_utc_s: u64,
    /// Consumption UTC seconds, when used.
    pub consumed_at_utc_s: Option<u64>,
}

/// One network finding persisted from `Rxx` evidence.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkFindingDto {
    /// Network asset identifier.
    pub asset_id: [u8; 16],
    /// G-01 rule identifier.
    pub rule_id: u16,
    /// Encoded control code (`201..=224` for `R01..R24`).
    pub control_code: u8,
    /// Priority code.
    pub priority_code: u8,
    /// Covered.
    pub covered: bool,
    /// Unfavorable.
    pub unfavorable: bool,
}

/// Complete mission snapshot DTO.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotDto {
    /// Schema version.
    pub schema: u16,
    /// Audit id.
    pub audit_id: [u8; 16],
    /// Key A id.
    pub key_a_id: [u8; 16],
    /// Asset id.
    pub asset_id: [u8; 16],
    /// Active collection run id.
    pub run_id: u64,
    /// Header.
    pub header: HeaderDto,
    /// Phase.
    pub phase: u8,
    /// Activation ref.
    pub activation_ref: Option<ArtifactRefDto>,
    /// Stage 4.
    pub stage4: Stage4Dto,
    /// Stage 5.
    pub stage5: Stage5Dto,
    /// Stage 6.
    pub stage6: Stage6Dto,
    /// Stage 8.
    pub stage8: Stage8Dto,
    /// Host SoA.
    pub host: HostSoaDto,
    /// R2 — per-host sessions.
    #[serde(default)]
    pub host_sessions: Vec<HostSessionDto>,
    /// R2 — active baseline slot.
    #[serde(default)]
    pub active_host: Option<u16>,
    /// R3 — rooms and devices.
    #[serde(default)]
    pub parc: ParcDto,
    /// R3 — exclusion reviews inherited from the previous audit.
    #[serde(default)]
    pub exclusion_reviews: Vec<ExclusionReviewDto>,
    /// Order digest captured at activation.
    #[serde(default)]
    pub order_digest_at_activation: Option<[u8; 32]>,
    /// Network SoA.
    pub network: NetworkSoaDto,
    /// Declared/confirmed network targets.
    #[serde(default)]
    pub target_list: TargetListDto,
    /// Observed neighbours (`R19` input).
    #[serde(default)]
    pub observed_peers: Vec<ObservedPeerDto>,
    /// Per-target executed control masks (`R01..R24` bits).
    #[serde(default)]
    pub network_done_masks: Vec<u32>,
    /// Last network pass index.
    #[serde(default)]
    pub network_pass_index: u16,
    /// Addresses explicitly excluded by the auditor.
    #[serde(default)]
    pub excluded_addresses: Vec<[u8; 4]>,
    /// Network findings derived from persisted `Rxx` evidence.
    #[serde(default)]
    pub network_findings: Vec<NetworkFindingDto>,
    /// Whether the real `NET02..NET08` discovery plan already ran.
    #[serde(default)]
    pub network_discovery_done: bool,
    /// Whether the mission is in safe pause.
    #[serde(default)]
    pub safe_paused: bool,
    /// Single-use `R20` approvals.
    #[serde(default)]
    pub r20_approvals: Vec<R20ApprovalDto>,
    /// Monotone next `R20` approval identifier.
    #[serde(default)]
    pub next_r20_approval_id: u64,
    /// Whether the degraded host-only path was taken.
    #[serde(default)]
    pub host_only_path: bool,
    /// Completed `EC` outcomes.
    #[serde(default)]
    pub ec_outcomes: Vec<EcOutcomeDto>,
    /// Pending `EC` proposal, if any.
    #[serde(default)]
    pub ec_proposal: Option<EcProposalDto>,
    /// SHA-256 of the compiled EC qualification manifest bound to this mission.
    #[serde(default)]
    pub ec_qualification_digest: Option<[u8; 32]>,
    /// Pending `Backup B` write, if any.
    #[serde(default)]
    pub pending_backup: Option<PendingBackupBDto>,
    /// Raw SHA-256 of the imported target file.
    #[serde(default)]
    pub target_file_digest: Option<[u8; 32]>,
    /// Records.
    pub records: Vec<RecordDto>,
    /// Baseline deliverable.
    pub baseline_deliverable: Option<DeliverableDto>,
    /// Network plan approved.
    pub network_plan_approved: bool,
    /// Exact target-list digest bound to the approved plan.
    #[serde(default)]
    pub network_plan_digest: Option<[u8; 32]>,
    /// Auth revision.
    pub auth_revision: u64,
    /// Auditor credential expiry (UTC seconds).
    pub auditor_expires_utc_s: Option<u64>,
    /// Host slot.
    pub host_slot: Option<u16>,
    /// Attributed H26 declaration, if recorded.
    #[serde(default)]
    pub h26_declaration: Option<crate::h26::H26Declaration>,
    /// Persisted H26 declaration artifact reference.
    #[serde(default)]
    pub h26_declaration_ref: Option<ArtifactRefDto>,
    /// Action plan records.
    #[serde(default)]
    pub actions: Vec<aak_core::ActionRecord>,
}

impl SnapshotDto {
    /// Migrates a v3/v4 snapshot to the v5 per-host session layout and validates it.
    ///
    /// # Errors
    /// Returns a message for an unsupported multi-host v4 snapshot, an invalid SoA shape,
    /// an invalid span, or an incoherent active/closed host.
    pub fn normalize_host_sessions(&mut self) -> Result<(), String> {
        if self.host.asset_ids.len() != MAX_INCLUDED_HOSTS
            || self.host.baseline_state.len() != MAX_INCLUDED_HOSTS
            || self.host.modules_disposition_mask.len() != MAX_INCLUDED_HOSTS
        {
            return Err("host SoA array length mismatch".to_owned());
        }
        if self.host.included_count as usize > MAX_INCLUDED_HOSTS {
            return Err("host included_count exceeds capacity".to_owned());
        }
        if self.host_sessions.is_empty() && self.host.included_count > 0 {
            if self.host.included_count > 1 {
                return Err("legacy multi-host snapshot without sessions".to_owned());
            }
            let (sessions, active) = migrate_v4_host_sessions(
                &self.host,
                self.host_slot,
                self.records.len(),
                self.h26_declaration.clone(),
                self.h26_declaration_ref,
                self.baseline_deliverable,
            )?;
            self.host_sessions = sessions;
            self.active_host = active;
        }
        for session in &mut self.host_sessions {
            if session.hostname.is_empty() {
                session.hostname = session.display_name.clone();
            }
            if session.hardware_id.is_empty() {
                session.hardware_id = aak_ports::hex_encode(&session.asset_id);
            }
        }
        self.schema = SNAPSHOT_SCHEMA_VERSION;
        self.validate_host_sessions()
    }

    /// Validates the v5 host sessions against the SoA and the flat control records.
    ///
    /// # Errors
    /// Returns a message on slot/asset drift, invalid span, closure mismatch, ambiguous active
    /// host, or a H26 declaration/reference mismatch.
    pub fn validate_host_sessions(&self) -> Result<(), String> {
        validate_host_session_parts(
            &self.host,
            &self.host_sessions,
            self.active_host,
            self.records.len(),
        )
    }

    /// Serializes the snapshot to JSON.
    ///
    /// # Errors
    /// Returns a message if serialization fails.
    pub fn to_json(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|error| error.to_string())
    }

    /// Parses and validates a snapshot.
    ///
    /// # Errors
    /// Returns a message if the JSON is invalid, the schema is unknown, or identifiers are invalid.
    pub fn from_json(
        bytes: &[u8],
        audit_id: AuditId,
        key_a_id: OperationalKeyAId,
        asset_id: AssetId,
    ) -> Result<Self, String> {
        let dto: Self = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
        if dto.schema < SNAPSHOT_SCHEMA_MIN || dto.schema > SNAPSHOT_SCHEMA_VERSION {
            return Err(format!("unsupported snapshot schema: {}", dto.schema));
        }
        if dto.audit_id != audit_id.0 || dto.key_a_id != key_a_id.0 || dto.asset_id != asset_id.0 {
            return Err("snapshot identifiers do not match the mission".to_owned());
        }
        let mut dto = dto;
        dto.normalize_host_sessions()?;
        Ok(dto)
    }
}

// --- enum code helpers -----------------------------------------------------

fn state_code(state: HostSessionState) -> u8 {
    match state {
        HostSessionState::Included => 0,
        HostSessionState::BaselineOpen => 1,
        HostSessionState::BaselineClosed => 2,
        HostSessionState::ModulesOpen => 3,
        HostSessionState::Closed => 4,
    }
}

fn mode_code(mode: AccompanimentMode) -> u8 {
    match mode {
        AccompanimentMode::None => 0,
        AccompanimentMode::PasAPas => 1,
        AccompanimentMode::Comprendre => 2,
        AccompanimentMode::Details => 3,
    }
}

fn mode_from_code(code: u8) -> Result<AccompanimentMode, String> {
    match code {
        0 => Ok(AccompanimentMode::None),
        1 => Ok(AccompanimentMode::PasAPas),
        2 => Ok(AccompanimentMode::Comprendre),
        3 => Ok(AccompanimentMode::Details),
        other => Err(format!("unknown accompaniment mode: {other}")),
    }
}

fn section_code(section: Stage4Section) -> u8 {
    match section {
        Stage4Section::S01Cockpit => 1,
        Stage4Section::S02Roles => 2,
        Stage4Section::S03Flow => 3,
        Stage4Section::S04InformationNature => 4,
        Stage4Section::S05CoverageLimits => 5,
        Stage4Section::S06Accompaniment => 6,
        Stage4Section::S07Synthesis => 7,
    }
}

fn section_from_code(code: u8) -> Result<Stage4Section, String> {
    match code {
        1 => Ok(Stage4Section::S01Cockpit),
        2 => Ok(Stage4Section::S02Roles),
        3 => Ok(Stage4Section::S03Flow),
        4 => Ok(Stage4Section::S04InformationNature),
        5 => Ok(Stage4Section::S05CoverageLimits),
        6 => Ok(Stage4Section::S06Accompaniment),
        7 => Ok(Stage4Section::S07Synthesis),
        other => Err(format!("unknown section: {other}")),
    }
}

fn risk_code(value: PerceivedRiskLevel) -> u8 {
    match value {
        PerceivedRiskLevel::Faible => 1,
        PerceivedRiskLevel::Modere => 2,
        PerceivedRiskLevel::Eleve => 3,
        PerceivedRiskLevel::TresEleve => 4,
        PerceivedRiskLevel::NeSaitPas => 5,
    }
}

fn risk_from_code(code: u8) -> Result<PerceivedRiskLevel, String> {
    match code {
        1 => Ok(PerceivedRiskLevel::Faible),
        2 => Ok(PerceivedRiskLevel::Modere),
        3 => Ok(PerceivedRiskLevel::Eleve),
        4 => Ok(PerceivedRiskLevel::TresEleve),
        5 => Ok(PerceivedRiskLevel::NeSaitPas),
        other => Err(format!("unknown risk: {other}")),
    }
}

fn designation_code(value: AuditorDesignationKind) -> u8 {
    match value {
        AuditorDesignationKind::SelfDirectorIsAuditor => 1,
        AuditorDesignationKind::OtherPerson => 2,
    }
}

fn designation_from_code(code: u8) -> Result<AuditorDesignationKind, String> {
    match code {
        1 => Ok(AuditorDesignationKind::SelfDirectorIsAuditor),
        2 => Ok(AuditorDesignationKind::OtherPerson),
        other => Err(format!("unknown designation: {other}")),
    }
}

fn credential_code(value: CredentialPresence) -> u8 {
    match value {
        CredentialPresence::AbsentVerified => 0,
        CredentialPresence::PresentVerified => 1,
        CredentialPresence::BlockedThreeStrikes => 2,
        CredentialPresence::ExpiredOrRevoked => 3,
        CredentialPresence::Unknown => 4,
    }
}

fn credential_from_code(code: u8) -> Result<CredentialPresence, String> {
    match code {
        0 => Ok(CredentialPresence::AbsentVerified),
        1 => Ok(CredentialPresence::PresentVerified),
        2 => Ok(CredentialPresence::BlockedThreeStrikes),
        3 => Ok(CredentialPresence::ExpiredOrRevoked),
        4 => Ok(CredentialPresence::Unknown),
        other => Err(format!("unknown credential state: {other}")),
    }
}

fn handover_code(value: HandoverStatus) -> u8 {
    match value {
        HandoverStatus::NotHandled => 0,
        HandoverStatus::DeclaredDelivered => 1,
        HandoverStatus::SelfAccessPrepared => 2,
    }
}

fn handover_from_code(code: u8) -> Result<HandoverStatus, String> {
    match code {
        0 => Ok(HandoverStatus::NotHandled),
        1 => Ok(HandoverStatus::DeclaredDelivered),
        2 => Ok(HandoverStatus::SelfAccessPrepared),
        other => Err(format!("unknown handover: {other}")),
    }
}

fn report_code(value: ReportState) -> u8 {
    match value {
        ReportState::NotPrepared => 0,
        ReportState::ReviewRequired => 1,
        ReportState::DraftReady => 2,
        ReportState::AwaitingDirectorValidation => 3,
        ReportState::Validated => 4,
    }
}

fn report_from_code(code: u8) -> Result<ReportState, String> {
    match code {
        0 => Ok(ReportState::NotPrepared),
        1 => Ok(ReportState::ReviewRequired),
        2 => Ok(ReportState::DraftReady),
        3 => Ok(ReportState::AwaitingDirectorValidation),
        4 => Ok(ReportState::Validated),
        other => Err(format!("unknown report state: {other}")),
    }
}

fn step8_code(value: Step8State) -> u8 {
    match value {
        Step8State::Preparation => 0,
        Step8State::ReportReview => 1,
        Step8State::DirectorDecision => 2,
        Step8State::Deliverables => 3,
        Step8State::SecretRemittancePending => 4,
        Step8State::BackupPending => 5,
        Step8State::ClosurePending => 6,
        Step8State::Suspended => 7,
        Step8State::Closed => 8,
    }
}

fn step8_from_code(code: u8) -> Result<Step8State, String> {
    match code {
        0 => Ok(Step8State::Preparation),
        1 => Ok(Step8State::ReportReview),
        2 => Ok(Step8State::DirectorDecision),
        3 => Ok(Step8State::Deliverables),
        4 => Ok(Step8State::SecretRemittancePending),
        5 => Ok(Step8State::BackupPending),
        6 => Ok(Step8State::ClosurePending),
        7 => Ok(Step8State::Suspended),
        8 => Ok(Step8State::Closed),
        other => Err(format!("unknown step8 state: {other}")),
    }
}

fn export_code(value: ExportState) -> u8 {
    match value {
        ExportState::None => 0,
        ExportState::AwaitingConfirmation => 1,
        ExportState::Approved => 2,
        ExportState::PublishedVerified => 3,
        ExportState::FailedPartialOrUnknown => 4,
        ExportState::InterruptedReconciliationRequired => 5,
    }
}

fn export_from_code(code: u8) -> Result<ExportState, String> {
    match code {
        0 => Ok(ExportState::None),
        1 => Ok(ExportState::AwaitingConfirmation),
        2 => Ok(ExportState::Approved),
        3 => Ok(ExportState::PublishedVerified),
        4 => Ok(ExportState::FailedPartialOrUnknown),
        5 => Ok(ExportState::InterruptedReconciliationRequired),
        other => Err(format!("unknown export state: {other}")),
    }
}

fn backup_code(value: BackupBState) -> u8 {
    match value {
        BackupBState::NotStarted => 0,
        BackupBState::PendingClientKey => 1,
        BackupBState::Running => 2,
        BackupBState::Verified => 3,
        BackupBState::Failed => 4,
        BackupBState::Unknown => 5,
        BackupBState::Simulated => 6,
    }
}

fn backup_from_code(code: u8) -> Result<BackupBState, String> {
    match code {
        0 => Ok(BackupBState::NotStarted),
        1 => Ok(BackupBState::PendingClientKey),
        2 => Ok(BackupBState::Running),
        3 => Ok(BackupBState::Verified),
        4 => Ok(BackupBState::Failed),
        5 => Ok(BackupBState::Unknown),
        6 => Ok(BackupBState::Simulated),
        other => Err(format!("unknown backup state: {other}")),
    }
}

fn uncertainty_code(kind: UncertainOperationKind) -> u8 {
    match kind {
        UncertainOperationKind::DraftCommit => 1,
        UncertainOperationKind::ValidationCommit => 2,
        UncertainOperationKind::ApprovalCommit => 3,
        UncertainOperationKind::BackupCommit => 4,
        UncertainOperationKind::ClosureCommit => 5,
        UncertainOperationKind::ExportPublication => 6,
    }
}

fn uncertainty_from_code(code: u8) -> Result<UncertainOperationKind, String> {
    match code {
        1 => Ok(UncertainOperationKind::DraftCommit),
        2 => Ok(UncertainOperationKind::ValidationCommit),
        3 => Ok(UncertainOperationKind::ApprovalCommit),
        4 => Ok(UncertainOperationKind::BackupCommit),
        5 => Ok(UncertainOperationKind::ClosureCommit),
        6 => Ok(UncertainOperationKind::ExportPublication),
        other => Err(format!("unknown uncertainty kind: {other}")),
    }
}

/// Phase code helper for the orchestrator.
pub(crate) fn phase_code(phase: MissionPhase) -> u8 {
    phase.stage_number()
}

/// Phase parser helper for the orchestrator.
pub(crate) fn phase_from_code(code: u8) -> Result<MissionPhase, String> {
    MissionPhase::from_stage_number(code).ok_or_else(|| format!("unknown phase: {code}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> TargetEntry {
        TargetEntry {
            label: "NAS-SYNOLOGY".into(),
            ipv4: [192, 168, 50, 30],
            mac: Some([0x00, 0x11, 0x32, 0xaa, 0xbb, 0xcc]),
            ports: vec![139, 445, 2049],
            services: vec![aak_core::ServiceKind::Smb, aak_core::ServiceKind::Nfs],
            database_protocol: None,
            expected_os: ExpectedOs::Unknown,
            source: TargetSource::Declared,
        }
    }

    #[test]
    fn target_list_dto_round_trips_with_a_stable_digest() {
        let list = TargetList::from_entries(vec![entry()]).expect("list");
        let json = serde_json::to_string(&TargetListDto::from(&list)).expect("json");
        let restored: TargetListDto = serde_json::from_str(&json).expect("dto");
        let restored = restored.into_state().expect("state");
        assert_eq!(restored, list);
        assert_eq!(restored.digest(), list.digest());
    }

    #[test]
    fn target_list_dto_round_trips_a_database_protocol() {
        let mut database = entry();
        database.services = vec![aak_core::ServiceKind::Database];
        database.ports = vec![5432];
        database.database_protocol = Some(DatabaseProtocol::Postgres);
        let list = TargetList::from_entries(vec![database]).expect("list");
        let json = serde_json::to_string(&TargetListDto::from(&list)).expect("json");
        let restored: TargetListDto = serde_json::from_str(&json).expect("dto");
        let restored = restored.into_state().expect("state");
        assert_eq!(restored, list);

        let mut dto = TargetListDto::from(&list);
        dto.entries[0].database_protocol = 9;
        assert!(dto.into_state().is_err());
    }

    fn empty_host_soa() -> HostSoaDto {
        HostSoaDto {
            asset_ids: vec![[0u8; 16]; MAX_INCLUDED_HOSTS],
            applicable_mask: vec![0u32; MAX_INCLUDED_HOSTS],
            covered_mask: vec![0u32; MAX_INCLUDED_HOSTS],
            unknown_fail_mask: vec![0u32; MAX_INCLUDED_HOSTS],
            unfavorable_mask: vec![0u32; MAX_INCLUDED_HOSTS],
            origin_sim_mask: vec![0u32; MAX_INCLUDED_HOSTS],
            baseline_state: vec![0u8; MAX_INCLUDED_HOSTS],
            modules_disposition_mask: vec![0u8; MAX_INCLUDED_HOSTS],
            ec_verified_mask: vec![0u32; MAX_INCLUDED_HOSTS],
            included_count: 0,
        }
    }

    #[test]
    fn snapshot_v6_parc_dto_roundtrip() {
        let mut parc = Parc::new();
        let room = parc.add_room("Salon").expect("room");
        parc.set_room_layout(room, Some(10), Some(20), Some(1), Some(2), Some(3))
            .expect("layout");
        let device = parc
            .add_declared_device(room, "TV", Some([192, 168, 1, 10]), None, None)
            .expect("device");
        let dto = ParcDto::from(&parc);
        let restored = dto.into_parc().expect("parc");
        assert_eq!(restored.rooms().len(), 1);
        assert_eq!(restored.devices().len(), 1);
        assert_eq!(restored.device(device).expect("device").label, "TV");
        let restored_room = &restored.rooms()[0];
        assert_eq!(
            (
                restored_room.x,
                restored_room.y,
                restored_room.floor,
                restored_room.tone,
                restored_room.alert_count
            ),
            (Some(10), Some(20), Some(1), Some(2), Some(3))
        );
    }

    #[test]
    fn snapshot_v13_is_the_current_schema() {
        assert_eq!(SNAPSHOT_SCHEMA_VERSION, 13);
    }

    #[test]
    fn snapshot_v5_migrates_a_closed_legacy_host() {
        let mut host = empty_host_soa();
        host.included_count = 1;
        host.asset_ids[0] = [0xAA; 16];
        host.baseline_state[0] = 1;

        let (sessions, active) =
            migrate_v4_host_sessions(&host, Some(0), 26, None, None, None).expect("migrate");
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].state, 2);
        assert_eq!(sessions[0].status, 0);
        assert_eq!(sessions[0].record_len, 26);
        assert_eq!(active, None);
        validate_host_session_parts(&host, &sessions, active, 26).expect("valid");
    }

    #[test]
    fn snapshot_v5_migrates_an_open_legacy_host() {
        let mut host = empty_host_soa();
        host.included_count = 1;
        host.asset_ids[0] = [0xBB; 16];

        let (sessions, active) =
            migrate_v4_host_sessions(&host, Some(0), 3, None, None, None).expect("migrate");
        assert_eq!(sessions[0].state, 1);
        assert_eq!(active, Some(0));
        validate_host_session_parts(&host, &sessions, active, 3).expect("valid");
    }

    #[test]
    fn snapshot_v5_rejects_invalid_legacy_spans_and_multi_host() {
        let mut host = empty_host_soa();
        host.included_count = 1;
        assert!(migrate_v4_host_sessions(&host, Some(0), 27, None, None, None).is_err());

        host.included_count = 2;
        assert!(migrate_v4_host_sessions(&host, Some(0), 1, None, None, None).is_err());
    }

    #[test]
    fn snapshot_v5_validates_active_and_asset_alignment() {
        let mut host = empty_host_soa();
        host.included_count = 1;
        host.asset_ids[0] = [0xCC; 16];
        let (mut sessions, active) =
            migrate_v4_host_sessions(&host, Some(0), 0, None, None, None).expect("migrate");
        assert_eq!(active, Some(0));
        assert!(validate_host_session_parts(&host, &sessions, None, 0).is_err());

        sessions[0].asset_id = [0xDD; 16];
        assert!(validate_host_session_parts(&host, &sessions, active, 0).is_err());
    }

    #[test]
    fn snapshot_v5_rejects_unknown_codes_and_overflow() {
        let mut dto = HostSessionDto::from_parts(
            HostSessionRecord {
                asset_id: AssetId([0xEE; 16]),
                slot: 0,
                display_name: "Poste".to_owned(),
                hostname: "poste".to_owned(),
                hardware_id: "hw".to_owned(),
                identity_verified: false,
                included_at_utc_s: 1,
                closed_at_utc_s: None,
                status: HostPostStatus::Undetermined,
            },
            HostSessionState::Included,
            0,
            0,
        );
        dto.state = 9;
        assert!(dto.into_parts().is_err());

        let mut host = empty_host_soa();
        host.included_count = 65;
        assert!(host.into_state().is_err());
    }

    #[test]
    fn target_list_dto_refuses_unknown_codes_and_duplicates() {
        let mut dto = TargetListDto::from(&TargetList::from_entries(vec![entry()]).expect("list"));
        dto.entries[0].source = 9;
        assert!(dto.into_state().is_err());

        let mut dto = TargetListDto::from(&TargetList::from_entries(vec![entry()]).expect("list"));
        dto.entries.push(dto.entries[0].clone());
        assert!(dto.into_state().is_err());
    }
}
