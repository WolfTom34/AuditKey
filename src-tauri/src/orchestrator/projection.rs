//! Secret-free `UiProjection`, capability manifest, and view builders.

use super::*;

/// One host row exposed to the cockpit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HostSessionView {
    /// Slot in the mission.
    pub slot: u16,
    /// Host asset id.
    pub asset_id: [u8; 16],
    /// Display name.
    pub display_name: String,
    /// Lifecycle state label.
    pub state: &'static str,
    /// Host status label.
    pub status: &'static str,
    /// Number of recorded controls.
    pub record_len: u8,
    /// Reviewed module mask.
    pub review_mask: u8,
    /// Whether the physical host identity was confirmed.
    pub identity_verified: bool,
}

/// One room exposed to the cockpit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParcRoomView {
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

/// One device exposed to the cockpit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParcDeviceView {
    /// Device id.
    pub id: u32,
    /// Room id.
    pub room_id: u16,
    /// Display label.
    pub label: String,
    /// Declared device type label.
    pub device_type: &'static str,
    /// Host asset, when confirmed.
    pub asset_id: Option<[u8; 16]>,
    /// IPv4 bytes.
    pub ipv4: Option<[u8; 4]>,
    /// MAC bytes.
    pub mac: Option<[u8; 6]>,
    /// Serial number.
    pub serial: Option<String>,
    /// Source label.
    pub source: &'static str,
    /// State label.
    pub state: &'static str,
    /// Exclusion reason.
    pub exclusion_reason: Option<String>,
}

/// One `R20` approval exposed to the cockpit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct R20ApprovalView {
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

/// Parc projection.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ParcView {
    /// Rooms.
    pub rooms: Vec<ParcRoomView>,
    /// Devices.
    pub devices: Vec<ParcDeviceView>,
}

/// Secret-free UI projection.
/// Signed order recap exposed to the cockpit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OrderRecapView {
    /// Order id.
    pub order_id: String,
    /// Legal company name.
    pub company: String,
    /// Director name.
    pub director: String,
    /// Contract reference.
    pub contract_reference: String,
    /// Number of documents.
    pub documents: usize,
    /// Product.
    pub product: String,
    /// License days.
    pub license_days: u16,
}

/// One rescan change.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RescanChangeView {
    /// `nouveau`, `disparu`, or `modifie`.
    pub kind: &'static str,
    /// Device name.
    pub name: String,
    /// Human-readable detail.
    pub detail: String,
}

/// One exclusion inherited from the previous audit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RescanExclusionView {
    /// Previous device identifier.
    pub device_id: u32,
    /// Device name.
    pub name: String,
    /// Previous exclusion reason.
    pub reason: String,
    /// Whether a current device matches the previous one.
    pub matched: bool,
    /// `keep`, `lift`, or `None`.
    pub review: Option<&'static str>,
}

/// Comparison with the previous audit's parc.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct RescanView {
    /// Whether a previous audit snapshot was readable.
    pub available: bool,
    /// Changes.
    pub changes: Vec<RescanChangeView>,
    /// Previous exclusions.
    pub exclusions: Vec<RescanExclusionView>,
}

/// Secret-free UI projection.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UiProjection {
    /// Current phase.
    pub phase: MissionPhase,
    /// Signed order status.
    pub order_status: &'static str,
    /// Signed order recap.
    pub order_recap: Option<OrderRecapView>,
    /// Full company profile for `AAK-ORDER-V2`, when available.
    pub company: Option<crate::order_v2::CompanyProfile>,
    /// Volume-level license record, if present.
    pub license: Option<crate::license::LicenseRecord>,
    /// Screen gates computed by the license policy.
    pub gates: Vec<crate::license::ScreenGateDto>,
    /// Global route stage number.
    pub route_stage: u8,
    /// Actor role label (`NONE`, `BOOTSTRAP`, `DIRECTOR`, `AUDITOR`).
    pub actor: &'static str,
    /// Confirmed accompaniment mode.
    pub accompaniment_mode: AccompanimentMode,
    /// Current Stage 4 section.
    pub stage4_section: Stage4Section,
    /// Confirmed Stage 4 mode.
    pub stage4_confirmed_mode: AccompanimentMode,
    /// Whether Stage 5 declarations are complete.
    pub stage5_completed: bool,
    /// `D01` recorded.
    pub stage5_d01_done: bool,
    /// `D02` recorded.
    pub stage5_d02_done: bool,
    /// Auditor designation (`SELF` or `OTHER`), if recorded.
    pub auditor_mode: Option<&'static str>,
    /// `D03` recorded.
    pub stage5_d03_done: bool,
    /// `D04` Director code created.
    pub stage5_d04_done: bool,
    /// `D05` information confirmed.
    pub stage5_d05_done: bool,
    /// `D06` Auditor code issued.
    pub stage5_d06_issued: bool,
    /// `D06` handover declared.
    pub stage5_d06_handed_over: bool,
    /// `D07` Auditor entry confirmed.
    pub stage5_d07_done: bool,
    /// Whether a Director session is authenticated (independently of the displayed actor).
    pub director_session_active: bool,
    /// Whether an Auditor session is authenticated in the current 72-hour window.
    pub auditor_session_active: bool,
    /// Whether the stored Auditor code can still be used to resume a session.
    pub auditor_resume_available: bool,
    /// Whether the Auditor code/window is expired or inconsistent.
    pub auditor_code_expired: bool,
    /// Whether the Director must issue a new Auditor code (expired or lost before handover).
    pub auditor_renewal_required: bool,
    /// Whether an interrupted side-effecting dispatch must be reconciled before any new event.
    pub recovery_required: bool,
    /// Durable intent identifier awaiting reconciliation, if any.
    pub recovery_intent_id: Option<u64>,
    /// Frozen candidate digest.
    pub candidate_digest: [u8; 32],
    /// Number of network assets in the current scope.
    pub network_assets: u16,
    /// Number of explicitly declared or confirmed targets.
    pub network_targets: u16,
    /// `R19` comparison rows between declared and observed assets.
    pub target_observations: Vec<TargetObservation>,
    /// Network backend (`SIMULATED` or `REAL`).
    pub network_mode: &'static str,
    /// Whether the current process has the administrator/root token.
    pub elevated: bool,
    /// Network pass state (OD-26).
    pub network_pass_state: &'static str,
    /// Current or last pass index.
    pub network_pass_index: u16,
    /// Executed `(target, control)` pairs.
    pub network_pairs_done: u16,
    /// Total `(target, control)` pairs for the current target list.
    pub network_pairs_total: u16,
    /// Whether the degraded host-only path was taken.
    pub host_only_path: bool,
    /// Whether an `EC` proposal is pending.
    pub ec_proposal_present: bool,
    /// Whether the pending `EC` proposal was explicitly approved.
    pub ec_proposal_approved: bool,
    /// Whether the pending `EC` proposal was already executed (approval consumed).
    pub ec_proposal_consumed: bool,
    /// Whether the `EC` executor accepted and applied the write (rollback becomes available).
    pub ec_proposal_applied: bool,
    /// Risk class of the pending proposal (`0` reversible, `1` maintenance, `2` irreversible).
    pub ec_proposal_risk_class: Option<u8>,
    /// Target kind code of the pending proposal (`1..=21`).
    pub ec_proposal_target_kind: Option<u8>,
    /// Exact non-secret target of the pending proposal.
    pub ec_proposal_target: Option<crate::snapshot::EcTargetDto>,
    /// Compiled EC qualification visible to the operator.
    pub ec_qualification: EcQualificationView,
    /// Number of `EC` remediations verified by independent readback.
    pub ec_verified_count: u16,
    /// Number of `EC` rollbacks executed.
    pub ec_rolled_back_count: u16,
    /// Persisted `EC` outcome history.
    pub ec_outcomes: Vec<EcOutcomeView>,
    /// Whether a one-time Recovery key is waiting for `SECRET_UI`.
    pub recovery_key_pending: bool,
    /// Canonical digest of the target list (`None` before import).
    pub target_list_digest: Option<[u8; 32]>,
    /// Number of included hosts.
    pub host_included: u16,
    /// Per-host sessions.
    pub host_sessions: Vec<HostSessionView>,
    /// Rooms and devices.
    pub parc: ParcView,
    /// Comparison with the previous audit's parc.
    pub rescan: RescanView,
    /// Nine report sections (shareable preview).
    pub report_sections: Vec<ReportSectionView>,
    /// Whether an attributed H26 declaration is recorded.
    pub h26_declaration_present: bool,
    /// Declared H26 restore-test date (UTC seconds).
    pub h26_declaration_test_date_utc_s: Option<u64>,
    /// H26 declaration record timestamp (UTC seconds).
    pub h26_declaration_declared_at_utc_s: Option<u64>,
    /// H26 declaration artifact digest.
    pub h26_declaration_digest: Option<[u8; 32]>,
    /// Current report findings.
    pub findings: Vec<ReportFinding>,
    /// Current action plan.
    pub actions: Vec<ActionRecord>,
    /// Global host coverage.
    pub host_coverage: GlobalHostCoverage,
    /// Report state.
    pub report_state: ReportState,
    /// Stage 8 workflow state.
    pub step8_state: Step8State,
    /// Deliverable export state.
    pub export_state: ExportState,
    /// `Backup B` state.
    pub backup_b_state: BackupBState,
    /// Whether an Auditor code awaits separate handover (no handle is exposed).
    pub handover_pending: bool,
    /// Active 60-second secret deadline (monotonic ms), if any.
    pub secret_deadline_mono_ms: Option<u64>,
    /// Remaining milliseconds in the active secret window.
    pub secret_remaining_ms: Option<u64>,
    /// Whether the export-secret session is still active.
    pub secret_session_active: bool,
    /// Remaining milliseconds before the export-secret session ends.
    pub secret_session_remaining_ms: Option<u64>,
    /// Whether the 10-minute inactivity lock is active.
    pub session_locked: bool,
    /// Human-readable notices (no secrets).
    pub notices: Vec<String>,
    /// Whether the run uses laboratory `TEST` doubles.
    pub simulated: bool,
    /// Whether at least one collected host record is `Real`.
    pub real_evidence: bool,
    /// Whether at least one collected host record is `Simulated`.
    pub simulated_evidence: bool,
    /// Whether the network plan was explicitly approved.
    pub network_plan_approved: bool,
    /// Whether the mission is in safe pause.
    pub safe_paused: bool,
    /// Single-use `R20` approvals.
    pub r20_approvals: Vec<R20ApprovalView>,
    /// Whether an ephemeral export secret is available for one-shot `SECRET_UI` read.
    pub export_secret_available: bool,
    /// Whether the M01 update availability check was performed.
    pub update_check_performed: bool,
    /// Update check status label.
    pub update_check_status: &'static str,
    /// Number of proposed updates.
    pub update_check_count: u16,
    /// Update check source label.
    pub update_check_source: &'static str,
    /// H02 support status label.
    pub support_status: &'static str,
    /// Lifecycle finding label, if any.
    pub lifecycle_finding: Option<&'static str>,
    /// Configured closure profile.
    pub closure_profile: ClosureProfile,
    /// Current closure checklist (or the persisted record once closed).
    pub closure_gates: Vec<ClosureGateResult>,
    /// Explicit reserve codes for deferred or reserved gates.
    pub closure_reserves: Vec<u16>,
    /// Whether a persisted closure record exists.
    pub closure_record_present: bool,
    /// Closure timestamp (UTC seconds), if recorded.
    pub closure_closed_at_utc_s: Option<u64>,
    /// Retention expiry (UTC seconds), if supplied by policy.
    pub closure_retention_expires_utc_s: Option<u64>,
}

/// One capability matrix row for `HostControlId`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CapabilityEntry {
    /// Control identifier.
    pub control: HostControlId,
    /// macOS support status.
    pub macos: CapabilitySupport,
    /// Windows support status.
    pub windows: CapabilitySupport,
}

/// Feasibility manifest exposed to the UI.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CapabilityManifest {
    /// One entry per `H01..H26`.
    pub entries: Vec<CapabilityEntry>,
    /// Whether the manifest contains simulated sources.
    pub simulated: bool,
}

/// Compiled EC qualification shown to the operator.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EcQualificationView {
    /// Target OS of the compiled manifest.
    pub os: &'static str,
    /// Reference OS build compiled into the candidate.
    pub build: &'static str,
    /// Persisted evidence digest of the mission, if the mission was opened under a qualified build.
    pub evidence_digest: Option<[u8; 32]>,
    /// Qualified action labels (`REMxx`).
    pub actions: Vec<String>,
    /// Whether the running host build matches the reference build.
    pub host_build_matches: bool,
    /// Whether the privileged macOS helper is available (always true off macOS).
    pub helper_available: bool,
}

/// One `EC` outcome exposed to the cockpit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EcOutcomeView {
    /// Stable remediation label (`REMxx`).
    pub remediation: String,
    /// Stable lifecycle status label.
    pub status: &'static str,
    /// Whether independent verification succeeded.
    pub verified: bool,
    /// Whether a rollback was recorded.
    pub rolled_back: bool,
    /// Evidence digest (hex).
    pub evidence_sha: String,
}

impl MissionOrchestrator {
    /// Returns the current secret-free projection.
    pub fn projection(&self) -> UiProjection {
        let view = self.stage8.view();
        let recovery_intent_id = match self.header.commit_gate() {
            aak_ports::CommitGateState::BlockedUnknown { intent_id } => Some(intent_id),
            _ => self
                .store
                .pending_unknown_intent()
                .or_else(|| view.pending_uncertainty.map(|pending| pending.intent_id)),
        };
        let recovery_required = self.snapshot_pending_unknown
            || matches!(
                self.header.commit_gate(),
                aak_ports::CommitGateState::BlockedUnknown { .. }
            )
            || view.pending_uncertainty.is_some();
        let time_observation = self.time.observe_qualified_time().ok();
        let now_utc = time_observation
            .as_ref()
            .filter(|timestamp| timestamp.is_usable())
            .map(|timestamp| timestamp.utc_seconds);
        let mut notices = self.notices.clone();
        match time_observation
            .as_ref()
            .map(|timestamp| timestamp.confidence)
        {
            Some(aak_ports::TimeConfidence::LocalAnchored) => {
                notices.push("Horloge : UTC local ancré (K_time), anti-rollback.".into());
            }
            Some(aak_ports::TimeConfidence::Unavailable) => {
                notices.push("Horloge indisponible : opérations TIME_REQUIRED bloquées.".into());
            }
            _ => {}
        }
        let auditor_entry = self.stage5.auditor_entry_bound.is_some();
        let auditor_expired = auditor_entry
            && self
                .auditor_expires_utc_s
                .is_none_or(|expires| now_utc.is_none_or(|now| now >= expires));
        let auditor_resume_available = auditor_entry
            && self
                .auditor_expires_utc_s
                .is_some_and(|expires| now_utc.is_some_and(|now| now < expires));
        let auditor_code_lost = self.stage5.auditor_credential
            == CredentialPresence::PresentVerified
            && !auditor_entry
            && self.stage5.handover == HandoverStatus::NotHandled
            && self.auditor_display_handle.is_none();
        let auditor_missing = !matches!(
            self.phase,
            MissionPhase::Activation | MissionPhase::Presentation | MissionPhase::Declarations
        ) && self.stage5.auditor_credential
            != CredentialPresence::PresentVerified;
        let auditor_renewal_required = auditor_expired || auditor_code_lost || auditor_missing;
        let mut latest_ec = std::collections::BTreeMap::new();
        for outcome in &self.ec_outcomes {
            latest_ec.insert(outcome.remediation, *outcome);
        }
        let time_available = time_observation
            .as_ref()
            .is_some_and(|timestamp| timestamp.is_usable());
        let license_load = crate::license::load_for(
            self.config.root_dir(),
            self.config.environment == aak_ports::EnvironmentMode::Production,
            self.license_key.as_deref(),
        );
        if license_load.is_err() {
            notices.push("Licence illisible : nouvel audit bloqué jusqu'à réconciliation.".into());
        }
        let license = license_load.ok().flatten();
        let mut license_view = license.clone();
        if let Some(record) = license_view.as_mut() {
            record.status = record.state_at(now_utc.unwrap_or(0), time_available);
        }
        let gates = crate::license::screen_gates(
            license.as_ref(),
            crate::license::GateInputs {
                now_utc_s: now_utc.unwrap_or(0),
                time_available,
                previous_audit_closed: self.phase == MissionPhase::Closed
                    || self.closure_record.is_some(),
                next_sequence_available: self.next_sequence_available(),
                report_validated: matches!(view.report_state, ReportState::Validated),
                u11_available: matches!(view.export_state, ExportState::PublishedVerified),
            },
        );
        UiProjection {
            phase: self.phase,
            order_status: self.order.status.label(),
            order_recap: self.order.recap.as_ref().map(|recap| OrderRecapView {
                order_id: recap.order_id.clone(),
                company: recap.company.clone(),
                director: recap.director.clone(),
                contract_reference: recap.contract_reference.clone(),
                documents: recap.documents,
                product: recap.product.clone(),
                license_days: recap.license_days,
            }),
            company: self.order.company.clone(),
            license: license_view,
            gates,
            route_stage: self.header.route_stage,
            actor: actor_label(self.actor),
            accompaniment_mode: self.header.accompaniment_mode,
            stage4_section: self.stage4.current_section,
            stage4_confirmed_mode: self.stage4.confirmed_mode,
            stage5_completed: self.stage5.declarations_completed,
            stage5_d01_done: self.stage5.company_version > 0,
            stage5_d02_done: self.stage5.designation_version > 0,
            auditor_mode: self.stage5.designation_kind.map(|kind| match kind {
                aak_core::AuditorDesignationKind::SelfDirectorIsAuditor => "SELF",
                aak_core::AuditorDesignationKind::OtherPerson => "OTHER",
            }),
            stage5_d03_done: self.stage5.scope_version.0 > 0,
            stage5_d04_done: self.stage5.director_credential == CredentialPresence::PresentVerified,
            stage5_d05_done: self.stage5.info_confirmed_scope == Some(self.stage5.scope_version),
            stage5_d06_issued: self.stage5.auditor_credential
                == CredentialPresence::PresentVerified,
            stage5_d06_handed_over: self.stage5.handover != HandoverStatus::NotHandled,
            stage5_d07_done: self.stage5.auditor_entry_bound.is_some(),
            director_session_active: self.director_actor.is_some(),
            auditor_session_active: matches!(self.actor, Some(AuthorityContext::Auditor { .. })),
            auditor_resume_available,
            auditor_code_expired: auditor_expired,
            auditor_renewal_required,
            recovery_required,
            recovery_intent_id,
            candidate_digest: view.candidate_digest,
            network_assets: self.network_soa.count,
            network_targets: u16::try_from(self.targets.len()).unwrap_or(u16::MAX),
            target_observations: aak_core::classify_targets(
                &self.targets,
                &self.observed_peers,
                &self.excluded_addresses,
            ),
            network_mode: if self.config.network_mode == NetworkMode::Real {
                "REAL"
            } else {
                "SIMULATED"
            },
            elevated: is_elevated(),
            host_only_path: self.host_only_path,
            ec_proposal_present: self.ec_proposal.is_some(),
            ec_proposal_approved: self
                .ec_proposal
                .as_ref()
                .is_some_and(|proposal| proposal.approved),
            ec_proposal_consumed: self
                .ec_proposal
                .as_ref()
                .is_some_and(|proposal| proposal.consumed),
            ec_proposal_applied: self
                .ec_proposal
                .as_ref()
                .is_some_and(|proposal| proposal.applied),
            ec_proposal_risk_class: self
                .ec_proposal
                .as_ref()
                .map(|proposal| proposal.remediation.risk_class() as u8),
            ec_proposal_target_kind: self
                .ec_proposal
                .as_ref()
                .map(|proposal| proposal.target.kind()),
            ec_proposal_target: self
                .ec_proposal
                .as_ref()
                .map(|proposal| super::lifecycle::ec_target_to_dto(&proposal.target)),
            ec_qualification: EcQualificationView {
                os: aak_ports::ec_qualification::QUALIFICATION_OS,
                build: aak_ports::ec_qualification::QUALIFICATION_BUILD,
                evidence_digest: self.ec_qualification_digest,
                actions: aak_ports::ec_qualification::QUALIFIED_CODES
                    .iter()
                    .map(|code| format!("REM{code:02}"))
                    .collect(),
                host_build_matches: super::lifecycle::host_build_matches_reference(),
                helper_available: if self.config.target_os == aak_ports::TargetOs::MacOs {
                    super::lifecycle::macos_helper_path().is_some()
                } else {
                    true
                },
            },
            ec_verified_count: u16::try_from(
                (0..usize::from(self.host_soa.included_count))
                    .map(|index| self.host_soa.ec_verified_mask[index].count_ones() as usize)
                    .sum::<usize>(),
            )
            .unwrap_or(u16::MAX),
            ec_rolled_back_count: u16::try_from(
                latest_ec
                    .values()
                    .filter(|outcome| outcome.rolled_back)
                    .count(),
            )
            .unwrap_or(u16::MAX),
            ec_outcomes: self
                .ec_outcomes
                .iter()
                .map(|outcome| EcOutcomeView {
                    remediation: format!("REM{:02}", u8::from(outcome.remediation)),
                    status: match u8::from(outcome.status) {
                        1 => "COMMAND_SUCCEEDED_AWAITING_VERIFICATION",
                        2 => "SUCCESS_VERIFIED",
                        3 => "ALREADY_COMPLIANT",
                        4 => "MANUAL_DECLARED_UNVERIFIED",
                        5 => "MANUAL_VERIFIED_DISTINCT",
                        6 => "ROLLED_BACK",
                        7 => "DEFERRED",
                        8 => "REFUSED",
                        9 => "VERIFICATION_DEFERRED_REBOOT_REQUIRED",
                        10 => "HV1_RECOMMENDATION_ONLY",
                        11 => "ROLLBACK_FAILED",
                        _ => "UNKNOWN",
                    },
                    verified: outcome.verified,
                    rolled_back: outcome.rolled_back,
                    evidence_sha: aak_ports::hex_encode(&outcome.evidence_sha),
                })
                .collect(),
            recovery_key_pending: self.recovery_key_handle.is_some(),
            network_pass_state: self.network_pass.label(),
            network_pass_index: self.network_pass_index,
            network_pairs_done: {
                let (done, _) = self.network_progress();
                u16::try_from(done).unwrap_or(u16::MAX)
            },
            network_pairs_total: {
                let (_, total) = self.network_progress();
                u16::try_from(total).unwrap_or(u16::MAX)
            },
            target_list_digest: (!self.targets.is_empty()).then(|| self.targets.digest()),
            host_included: self.host_soa.included_count,
            report_sections: self.report_presentation(ReportAudience::Shareable).sections,
            parc: ParcView {
                rooms: self
                    .parc
                    .rooms()
                    .iter()
                    .map(|room| ParcRoomView {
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
                devices: self
                    .parc
                    .devices()
                    .iter()
                    .map(|device| ParcDeviceView {
                        id: device.id,
                        room_id: device.room_id,
                        label: device.label.clone(),
                        device_type: device.device_type.code(),
                        asset_id: device.asset_id.map(|asset| asset.0),
                        ipv4: device.ipv4,
                        mac: device.mac,
                        serial: device.serial.clone(),
                        source: match device.source {
                            aak_core::ParcSource::Declared => "DECLARED",
                            aak_core::ParcSource::Observed => "OBSERVED",
                            aak_core::ParcSource::Confirmed => "CONFIRMED",
                        },
                        state: match device.state {
                            aak_core::ParcDeviceState::Declared => "DECLARED",
                            aak_core::ParcDeviceState::Observed => "OBSERVED",
                            aak_core::ParcDeviceState::Confirmed => "CONFIRMED",
                            aak_core::ParcDeviceState::ToIdentify => "TO_IDENTIFY",
                            aak_core::ParcDeviceState::ToQualify => "TO_QUALIFY",
                            aak_core::ParcDeviceState::Excluded => "EXCLUDED",
                        },
                        exclusion_reason: device.exclusion_reason.clone(),
                    })
                    .collect(),
            },
            rescan: self.rescan_view(),
            host_sessions: self
                .host_sessions
                .sessions()
                .iter()
                .map(|session| {
                    let state = match self.host_sessions.state(session.slot) {
                        Some(HostSessionState::Included) => "INCLUDED",
                        Some(HostSessionState::BaselineOpen) => "BASELINE_OPEN",
                        Some(HostSessionState::BaselineClosed) => "BASELINE_CLOSED",
                        Some(HostSessionState::ModulesOpen) => "MODULES_OPEN",
                        Some(HostSessionState::Closed) => "CLOSED",
                        None => "UNKNOWN",
                    };
                    let status = match session.status {
                        HostPostStatus::Undetermined => "UNDETERMINED",
                        HostPostStatus::ATerminer => "A_TERMINER",
                        HostPostStatus::Complet => "COMPLET",
                    };
                    HostSessionView {
                        slot: session.slot,
                        asset_id: session.asset_id.0,
                        display_name: session.display_name.clone(),
                        state,
                        status,
                        record_len: self
                            .host_sessions
                            .record_span(session.slot)
                            .map_or(0, |(_, len)| len),
                        review_mask: self
                            .host_sessions
                            .reviewed_modules(session.slot)
                            .unwrap_or(0),
                        identity_verified: session.identity_verified,
                    }
                })
                .collect(),
            h26_declaration_present: self.h26_declaration.is_some(),
            h26_declaration_test_date_utc_s: self
                .h26_declaration
                .as_ref()
                .map(|(declaration, _)| declaration.test_date_utc_s),
            h26_declaration_declared_at_utc_s: self
                .h26_declaration
                .as_ref()
                .map(|(declaration, _)| declaration.declared_at_utc_s),
            h26_declaration_digest: self
                .h26_declaration
                .as_ref()
                .map(|(_, reference)| reference.sha256),
            findings: self.current_findings(),
            actions: self.actions.clone(),
            host_coverage: compute_global_host_coverage(&self.host_soa),
            report_state: view.report_state,
            step8_state: view.step8_state,
            export_state: view.export_state,
            backup_b_state: view.backup_b_state,
            handover_pending: self.auditor_display_handle.is_some(),
            secret_deadline_mono_ms: self.secret_deadline_mono_ms,
            secret_remaining_ms: self
                .secret_deadline_mono_ms
                .map(|deadline| deadline.saturating_sub(self.time.monotonic_ms())),
            secret_session_active: view.secret_session_active,
            secret_session_remaining_ms: self
                .stage8
                .secret_session_remaining_ms(self.time.monotonic_ms()),
            session_locked: self.header.inactivity_locked != 0,
            notices,
            simulated: self.config.environment == EnvironmentMode::Test,
            real_evidence: self
                .records
                .iter()
                .any(|record| matches!(record.origin, EvidenceOrigin::Real)),
            simulated_evidence: self
                .records
                .iter()
                .any(|record| matches!(record.origin, EvidenceOrigin::Simulated { .. })),
            network_plan_approved: self.network_plan_approved,
            safe_paused: self.safe_paused,
            r20_approvals: self
                .r20_approvals
                .iter()
                .map(|approval| R20ApprovalView {
                    approval_id: approval.approval_id,
                    target_ipv4: std::net::Ipv4Addr::from(approval.target_ipv4).to_string(),
                    scope_version: approval.scope_version.0,
                    created_at_utc_s: approval.created_at_utc_s,
                    consumed_at_utc_s: approval.consumed_at_utc_s,
                })
                .collect(),
            export_secret_available: self.export_handle.is_some(),
            closure_profile: self.config.closure_profile,
            closure_gates: self
                .closure_record
                .as_ref()
                .map(|record| record.gates.clone())
                .unwrap_or_else(|| self.closure_checklist().gates),
            closure_reserves: self
                .closure_record
                .as_ref()
                .map(|record| record.reserves.clone())
                .unwrap_or_else(|| self.closure_checklist().reserves),
            closure_record_present: self.closure_record.is_some(),
            closure_closed_at_utc_s: self
                .closure_record
                .as_ref()
                .map(|record| record.closed_at_utc_s),
            closure_retention_expires_utc_s: self
                .closure_record
                .as_ref()
                .and_then(|record| record.retention_expires_utc_s),
            update_check_performed: self.update_check.is_some(),
            update_check_status: self
                .update_check
                .as_ref()
                .map_or("NOT_CHECKED", |check| check.status.label()),
            update_check_count: self
                .update_check
                .as_ref()
                .map_or(0, |check| u16::try_from(check.count()).unwrap_or(u16::MAX)),
            update_check_source: self
                .update_check
                .as_ref()
                .map_or("NONE", |check| check.source),
            support_status: self.support_status.label(),
            lifecycle_finding: self.lifecycle_finding.map(LifecycleFinding::code),
        }
    }
    /// Returns the Stage 8 read-only view.
    #[must_use]
    pub fn stage8_view(&self) -> Stage8View {
        self.stage8.view()
    }
    /// Returns the current mission header.
    #[must_use]
    pub fn header(&self) -> MissionHeaderHot {
        self.header
    }
    /// Returns the capability matrix for `H01..H26` on macOS and Windows.
    #[must_use]
    pub fn capability_manifest(&self) -> CapabilityManifest {
        let mac = RealHostCollector::for_os(aak_ports::TargetOs::MacOs);
        let win = RealHostCollector::for_os(aak_ports::TargetOs::Windows);
        let mut entries = Vec::with_capacity(26);
        for index in 0..26u8 {
            let Some(control) = HostControlId::from_index(index) else {
                continue;
            };
            entries.push(CapabilityEntry {
                control,
                macos: mac.capability_support(control, aak_ports::TargetOs::MacOs),
                windows: win.capability_support(control, aak_ports::TargetOs::Windows),
            });
        }
        CapabilityManifest {
            entries,
            simulated: self.config.environment == EnvironmentMode::Test,
        }
    }

    /// Whether the registry can still assign a monotone audit sequence.
    fn next_sequence_available(&self) -> bool {
        let Some(root) = self.config.key_a_root.as_ref() else {
            return true;
        };
        if !root.join("aak/index.json").exists() {
            return true;
        }
        let Ok(registry) = crate::mission_registry::MissionRegistry::open(root.clone()) else {
            return false;
        };
        let Ok(entries) = registry.list() else {
            return false;
        };
        entries
            .iter()
            .map(|entry| entry.audit_sequence)
            .max()
            .unwrap_or(0)
            < u32::MAX
    }

    /// Compares the current parc with the previous audit's parc, when linked.
    fn rescan_view(&self) -> RescanView {
        let Some(root) = self.config.key_a_root.as_ref() else {
            return RescanView::default();
        };
        if !root.join("aak/index.json").exists() {
            return RescanView::default();
        }
        let Ok(registry) = crate::mission_registry::MissionRegistry::open(root.clone()) else {
            return RescanView::default();
        };
        let Ok(entry) = registry.entry(self.config.audit_id.0) else {
            return RescanView::default();
        };
        let Some(previous_id) = entry.previous_audit_id else {
            return RescanView::default();
        };
        let previous_dir = registry.mission_dir(previous_id);
        if !previous_dir.join("key_a_manifest.bin").exists() {
            return RescanView::default();
        }
        const MAX_SNAPSHOT_BYTES: u64 = 64 * 1024 * 1024;
        if let Ok(entries) = std::fs::read_dir(&previous_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name.starts_with("snapshot_") && name.ends_with(".bin") {
                    let too_large = entry
                        .metadata()
                        .map(|metadata| metadata.len() > MAX_SNAPSHOT_BYTES)
                        .unwrap_or(true);
                    if too_large {
                        return RescanView::default();
                    }
                }
            }
        }
        let origin = match self.config.environment {
            aak_ports::EnvironmentMode::Test => aak_ports::EvidenceOrigin::Simulated {
                hypothesis_id: aak_adapters_sim::HYP_LOT_B_SIM,
            },
            aak_ports::EnvironmentMode::Production => aak_ports::EvidenceOrigin::Real,
        };
        let Ok(mut store) = aak_adapters_sim::MountedVolumeAdapter::new(
            registry.mission_dir(previous_id),
            None,
            self.config.key_a_id,
            0,
            origin,
        ) else {
            return RescanView::default();
        };
        if let Some(key) = &self.snapshot_key {
            store = store.with_snapshot_key(**key);
        }
        let Ok(Some((_, bytes))) = store.latest_snapshot() else {
            return RescanView::default();
        };
        let Ok(dto) = serde_json::from_slice::<crate::snapshot::SnapshotDto>(&bytes) else {
            return RescanView::default();
        };
        if dto.audit_id != previous_id || dto.key_a_id != self.config.key_a_id.0 {
            return RescanView::default();
        }
        let Ok(previous) = dto.parc.into_parc() else {
            return RescanView::default();
        };
        let current = self.parc.devices();
        let previous_devices = previous.devices();
        let mut changes = Vec::new();
        let mut matched_previous = std::collections::BTreeSet::new();
        for device in current {
            if let Some(previous_device) = previous_devices
                .iter()
                .find(|candidate| same_device(device, candidate))
            {
                matched_previous.insert(previous_device.id);
                let mut details = Vec::new();
                if device.label != previous_device.label {
                    details.push("libellé");
                }
                if device.ipv4 != previous_device.ipv4 {
                    details.push("IPv4");
                }
                if device.mac != previous_device.mac {
                    details.push("MAC");
                }
                if device.room_id != previous_device.room_id {
                    details.push("pièce");
                }
                if !details.is_empty() {
                    changes.push(RescanChangeView {
                        kind: "modifie",
                        name: device.label.clone(),
                        detail: details.join(", "),
                    });
                }
            } else {
                changes.push(RescanChangeView {
                    kind: "nouveau",
                    name: device.label.clone(),
                    detail: "Absent de l'audit précédent".to_owned(),
                });
            }
        }
        for previous_device in previous_devices {
            if !matched_previous.contains(&previous_device.id) {
                changes.push(RescanChangeView {
                    kind: "disparu",
                    name: previous_device.label.clone(),
                    detail: "Absent du nouveau parc".to_owned(),
                });
            }
        }
        changes.sort_by(|left, right| {
            left.kind
                .cmp(right.kind)
                .then_with(|| left.name.cmp(&right.name))
        });
        let exclusions = previous_devices
            .iter()
            .filter_map(|device| {
                let reason = device.exclusion_reason.clone()?;
                let matched = current
                    .iter()
                    .any(|candidate| same_device(candidate, device));
                let review = self
                    .exclusion_reviews
                    .get(&device.id)
                    .map(|review| match review {
                        ExclusionReview::Keep => "keep",
                        ExclusionReview::Lift => "lift",
                    });
                Some(RescanExclusionView {
                    device_id: device.id,
                    name: device.label.clone(),
                    reason,
                    matched,
                    review,
                })
            })
            .collect();
        RescanView {
            available: true,
            changes,
            exclusions,
        }
    }
}

fn same_device(current: &aak_core::ParcDevice, previous: &aak_core::ParcDevice) -> bool {
    if let (Some(left), Some(right)) = (current.asset_id, previous.asset_id) {
        return left == right;
    }
    if let (Some(left), Some(right)) = (current.mac, previous.mac) {
        return left == right;
    }
    if let (Some(left), Some(right)) = (current.ipv4, previous.ipv4) {
        return left == right;
    }
    current.label.eq_ignore_ascii_case(&previous.label)
}

/// Whether the current process runs with the administrator/root token.
pub(super) fn is_elevated() -> bool {
    static ELEVATED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ELEVATED.get_or_init(|| {
        #[cfg(windows)]
        let elevated = std::process::Command::new("net")
            .args(["session"])
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);
        #[cfg(target_os = "macos")]
        let elevated = std::process::Command::new("id")
            .arg("-u")
            .output()
            .ok()
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .is_some_and(|uid| uid.trim() == "0");
        #[cfg(not(any(windows, target_os = "macos")))]
        let elevated = false;
        elevated
    })
}

#[cfg(test)]
mod tests {
    use super::same_device;
    use aak_core::{ParcDevice, ParcDeviceState, ParcDeviceType, ParcSource};
    use aak_ports::AssetId;

    fn device(label: &str) -> ParcDevice {
        ParcDevice {
            id: 1,
            room_id: 1,
            label: label.to_owned(),
            device_type: ParcDeviceType::Unknown,
            asset_id: None,
            ipv4: None,
            mac: None,
            serial: None,
            source: ParcSource::Declared,
            state: ParcDeviceState::Declared,
            observed_at_utc_s: None,
            exclusion_reason: None,
        }
    }

    #[test]
    fn rescan_conflicting_asset_is_not_a_label_match() {
        let mut current = device("PC-COMPTA");
        let mut previous = device("PC-COMPTA");
        current.asset_id = Some(AssetId([1; 16]));
        previous.asset_id = Some(AssetId([2; 16]));
        assert!(!same_device(&current, &previous));
        previous.asset_id = Some(AssetId([1; 16]));
        assert!(same_device(&current, &previous));
    }

    #[test]
    fn rescan_conflicting_mac_is_not_a_label_match() {
        let mut current = device("PC-COMPTA");
        let mut previous = device("PC-COMPTA");
        current.mac = Some([1; 6]);
        previous.mac = Some([2; 6]);
        assert!(!same_device(&current, &previous));
        previous.mac = Some([1; 6]);
        assert!(same_device(&current, &previous));
    }

    #[test]
    fn rescan_label_fallback_only_without_strong_ids() {
        let mut current = device("PC-COMPTA");
        let mut previous = device("PC-COMPTA");
        current.ipv4 = Some([192, 168, 1, 10]);
        previous.ipv4 = Some([192, 168, 1, 11]);
        assert!(!same_device(&current, &previous));
        previous.ipv4 = Some([192, 168, 1, 10]);
        assert!(same_device(&current, &previous));
        current.ipv4 = None;
        previous.ipv4 = None;
        assert!(same_device(&current, &previous));
    }
}
