//! Laboratory `TEST` doubles for `TimePort`, `PolicyPort`, `CatalogRulesPort`, `NetworkPort`,
//! `HostCollectorPort`, `RemediationPort`, and offline static `AlfredLocalPort`.
//!
//! Invariants enforced:
//! - Every simulated observation or artifact carries `EvidenceOrigin::Simulated { hypothesis_id }`.
//! - In `EnvironmentMode::Production`, simulated adapters refuse execution (`PortError::CapabilityUnavailable`)
//!   and unresolved open parameters return `PolicyEvaluation::PolicyUnresolved`.
//! - `AlfredLocalPort` is purely static, offline, read-only, with zero shell, network, or secret access.

use aak_core::{MissionScope, RuleCatalog};
use aak_ports::sha256_digest;
use aak_ports::{
    AccompanimentMode, AlfredLocalPort, ApprovedPedagogicalBlock, ArtifactKind, ArtifactRef,
    AssetId, AuditId, BoundedCollectorOutput, CancelToken, CapabilitySupport, CatalogRulesPort,
    DataQuality, DeterministicFinding, EcRemediationId, EnvironmentMode, EvidenceOrigin,
    EvidenceRef, ExecutionBudget, HostCollectorPort, HostControlId, HypothesisId,
    LocalHostIdentity, NetControlId, NetDiscoveryOp, NetworkPort, OriginTag, PolicyEvaluation,
    PolicyParamId, PolicyPort, PortError, QualifiedTimestamp, RemediationPort, SingleUseEcApproval,
    TargetOs, TimeConfidence, TimePort,
};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Hypothesis identifier attached to Lot B laboratory simulation doubles.
pub const HYP_LOT_B_SIM: HypothesisId = HypothesisId("HYP-LOT-B-SIM");

/// Simulated offline clock and open-points policy resolver (`TimePort` + `PolicyPort`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SimTimePolicyAdapter {
    mode: EnvironmentMode,
    mono_ms: u64,
    utc_seconds: u64,
    host_start: Option<Instant>,
}

impl SimTimePolicyAdapter {
    /// Creates a new time and policy adapter for `mode`.
    #[must_use]
    pub const fn new(mode: EnvironmentMode, initial_utc_s: u64) -> Self {
        Self {
            mode,
            mono_ms: 1_000,
            utc_seconds: initial_utc_s,
            host_start: None,
        }
    }

    /// Creates an adapter backed by the host monotonic/UTC clocks (production path).
    ///
    /// The host clock is marked `TimeConfidence::Unavailable` without the `K_time` anchor; it is
    /// never treated as a hardware authenticated time source.
    #[must_use]
    pub fn new_host_clock(mode: EnvironmentMode, initial_utc_s: u64) -> Self {
        Self {
            mode,
            mono_ms: 0,
            utc_seconds: initial_utc_s,
            host_start: Some(Instant::now()),
        }
    }

    /// Returns true when the host clock backs this adapter.
    #[must_use]
    pub const fn uses_host_clock(&self) -> bool {
        self.host_start.is_some()
    }

    /// Advances the monotonic and UTC clocks by `delta_ms` milliseconds.
    pub fn advance_ms(&mut self, delta_ms: u64) {
        self.mono_ms = self.mono_ms.saturating_add(delta_ms);
        self.utc_seconds = self.utc_seconds.saturating_add(delta_ms / 1_000);
    }

    /// Injects the `INACTIVITY_10M` laboratory incident (`+600_000 ms`).
    pub fn inject_inactivity_10m(&mut self) {
        self.advance_ms(600_000);
    }
}

impl TimePort for SimTimePolicyAdapter {
    fn monotonic_ms(&self) -> u64 {
        self.host_start
            .map_or(self.mono_ms, |start| start.elapsed().as_millis() as u64)
    }

    fn observe_qualified_time(&self) -> Result<QualifiedTimestamp, PortError> {
        match self.mode {
            EnvironmentMode::Production if self.host_start.is_some() => {
                let utc_seconds = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_secs())
                    .map_err(|_| {
                        PortError::PolicyUnresolved(PolicyParamId::Q012SecureHardwareComponent)
                    })?;
                Ok(QualifiedTimestamp {
                    utc_seconds,
                    uncertainty_ms: u32::MAX,
                    confidence: TimeConfidence::Unavailable,
                    origin: EvidenceOrigin::Real,
                })
            }
            EnvironmentMode::Production => Err(PortError::PolicyUnresolved(
                PolicyParamId::Q012SecureHardwareComponent,
            )),
            EnvironmentMode::Test => Ok(QualifiedTimestamp {
                utc_seconds: self.utc_seconds,
                uncertainty_ms: 50,
                confidence: TimeConfidence::LabSystemClock,
                origin: EvidenceOrigin::Simulated {
                    hypothesis_id: HypothesisId("HYP-Q012-LAB-CLOCK"),
                },
            }),
        }
    }
}

impl PolicyPort for SimTimePolicyAdapter {
    fn environment_mode(&self) -> EnvironmentMode {
        self.mode
    }

    fn evaluate_param(&self, param: PolicyParamId) -> PolicyEvaluation<u64> {
        if self.mode == EnvironmentMode::Production {
            // `OPEN-CREDENTIALS` fixes 12 characters for generated credentials; the Director
            // code minimum is the same production minimum, still assessed by
            // `CODE_STRENGTH_V1` for classes, sequences, and weak words.
            return match param {
                PolicyParamId::OpenDirectorCodeMinimumLength => {
                    PolicyEvaluation::ProductionResolved(12)
                }
                _ => PolicyEvaluation::PolicyUnresolved { param },
            };
        }
        let (hyp, val) = match param {
            PolicyParamId::Q012SecureHardwareComponent => ("HYP-Q012-HOST-CLOCK", 1),
            PolicyParamId::Q019FlashPowerLossJournal => ("HYP-Q019-DOUBLE-SLOT", 1),
            PolicyParamId::OpenBootstrapPreCodeContract => ("HYP-BOOTSTRAP-ONBOARDING", 1),
            PolicyParamId::Open72hExpirationStartAnchor => ("HYP-72H-FIRST-D07", 259_200),
            PolicyParamId::OpenDeliverySeparateChannel => ("HYP-DELIVERY-LOCAL-UI", 60),
            PolicyParamId::OpenHostOnlyFallbackPolicy => ("HYP-HOST-ONLY-ALLOWED", 1),
            PolicyParamId::O08NomPcV1Normalization => ("HYP-O08-NOM-PC-64", 64),
            PolicyParamId::O05HostCompletenessProfile => ("HYP-O05-M01-M08-CLOSED", 1),
            PolicyParamId::CollectorExecutionBudgets => ("HYP-EXEC-BUDGET-5S", 5_000),
            PolicyParamId::OpenRetention12MonthsCalendar => ("HYP-RETENTION-CALENDAR-12M", 12),
            PolicyParamId::OpenNetworkCoverageProfileO09 => ("HYP-NET-COVERAGE-O09", 1),
            PolicyParamId::OpenDirectorCodeMinimumLength => ("HYP-DIRECTOR-CODE-MIN-12", 12),
        };
        PolicyEvaluation::TestHypothesis {
            hypothesis_id: HypothesisId(hyp),
            value: val,
        }
    }
}

/// Versioned deterministic rules catalog adapter bridging `CatalogRulesPort` to the G-01 registry.
#[derive(Clone, Debug)]
pub struct DeterministicCatalogRulesAdapter {
    catalog: RuleCatalog,
    audit_id: AuditId,
    active_session_id: u32,
    asset_id: AssetId,
    timestamp_utc_s: u64,
}

impl DeterministicCatalogRulesAdapter {
    /// Loads the embedded, hash-verified G-01 registry and binds it to a mission.
    ///
    /// # Errors
    /// Returns [`aak_core::RulesetError`] if the embedded registry is invalid or tampered.
    pub fn embedded_for_mission(
        audit_id: AuditId,
        active_session_id: u32,
        asset_id: AssetId,
    ) -> Result<Self, aak_core::RulesetError> {
        Ok(Self {
            catalog: RuleCatalog::embedded()?,
            audit_id,
            active_session_id,
            asset_id,
            timestamp_utc_s: 1_700_000_000,
        })
    }

    /// SHA-256 of the exact verified G-01 ruleset.
    #[must_use]
    pub fn ruleset_digest(&self) -> [u8; 32] {
        self.catalog.ruleset_digest()
    }

    /// Binds an already verified catalog to a mission.
    #[must_use]
    pub const fn for_mission(
        catalog: RuleCatalog,
        audit_id: AuditId,
        active_session_id: u32,
        asset_id: AssetId,
    ) -> Self {
        Self {
            catalog,
            audit_id,
            active_session_id,
            asset_id,
            timestamp_utc_s: 1_700_000_000,
        }
    }
}

impl CatalogRulesPort for DeterministicCatalogRulesAdapter {
    fn rules_catalog_version(&self) -> u32 {
        self.catalog.version()
    }

    fn evaluate_host_control(
        &self,
        control: HostControlId,
        os: TargetOs,
        output: &BoundedCollectorOutput,
    ) -> DeterministicFinding {
        self.catalog.evaluate_host_control(
            control,
            os,
            output,
            MissionScope {
                audit_id: self.audit_id,
                active_session_id: self.active_session_id,
            },
            self.asset_id,
            self.timestamp_utc_s,
        )
    }

    fn evaluate_network_control(
        &self,
        control: NetControlId,
        output: &BoundedCollectorOutput,
    ) -> DeterministicFinding {
        self.catalog.evaluate_network_control(
            control,
            output,
            MissionScope {
                audit_id: self.audit_id,
                active_session_id: self.active_session_id,
            },
            self.asset_id,
            self.timestamp_utc_s,
        )
    }
}

/// Laboratory `TEST` double for `NetworkPort`, `HostCollectorPort`, and `RemediationPort`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SimNetworkHostRemediationAdapter {
    mode: EnvironmentMode,
    target_os: TargetOs,
    /// Bitmask (`H01..H26`) of controls simulated as non-compliant (`observation_code = 0`).
    pub unfavorable_host_controls_mask: u32,
    /// Bitmask (`REM01..REM06`) of remediations already applied in this simulation session.
    pub remediated_ec_mask: u8,
    /// Fault flag: refuses local network context or discovery (`NETWORK_REFUSED`).
    pub network_refused: bool,
    /// Fault flag: refuses elevated host controls (`ELEVATION_REFUSED`).
    pub elevation_refused: bool,
    /// Simulated private-network qualification (`NET00`).
    pub private_network: bool,
    /// Simulated authorized-organization attachment.
    pub authorized_org: bool,
    /// Simulated unambiguous single-interface context.
    pub unambiguous_network: bool,
}

impl SimNetworkHostRemediationAdapter {
    /// Creates a new simulated adapter for `mode` and `target_os`.
    #[must_use]
    pub const fn new(
        mode: EnvironmentMode,
        target_os: TargetOs,
        unfavorable_host_controls_mask: u32,
    ) -> Self {
        Self {
            mode,
            target_os,
            unfavorable_host_controls_mask,
            remediated_ec_mask: 0,
            network_refused: false,
            elevation_refused: false,
            private_network: true,
            authorized_org: true,
            unambiguous_network: true,
        }
    }

    fn check_sim_allowed(
        &self,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<(), PortError> {
        if self.mode == EnvironmentMode::Production {
            return Err(PortError::CapabilityUnavailable(999));
        }
        if cancel.is_cancelled() {
            return Err(PortError::CancelledBySupervisor);
        }
        if budget.timeout_ms == 0 || budget.max_output_bytes == 0 {
            return Err(PortError::BudgetExceeded);
        }
        Ok(())
    }

    fn sim_evidence(tag: u8, code: u8, kind: ArtifactKind) -> EvidenceRef {
        let digest = sha256_digest(&[tag, code]);
        ArtifactRef {
            sha256: digest,
            revision: 1,
            len_kb: 1,
            origin_tag: OriginTag::Simulated,
            kind,
        }
    }
}

impl NetworkPort for SimNetworkHostRemediationAdapter {
    fn read_local_network_context(&self) -> Result<LocalHostIdentity, PortError> {
        if self.mode == EnvironmentMode::Production {
            return Err(PortError::CapabilityUnavailable(999));
        }
        if self.network_refused {
            return Err(PortError::CapabilityUnavailable(601));
        }
        Ok(LocalHostIdentity {
            hostname_hash: 0xAA01_BB02_CC03_DD04,
            hardware_id_hash: 0x1122_3344_5566_7788,
            active_mac: [0x02, 0xAA, 0x00, 0x00, 0x00, 0x01],
            active_ipv4: [192, 168, 10, 15],
            active_interface: [0u8; 16],
            active_interface_len: 0,
            os: self.target_os,
            origin: EvidenceOrigin::Simulated {
                hypothesis_id: HYP_LOT_B_SIM,
            },
        })
    }

    fn execute_discovery_step(
        &mut self,
        op: NetDiscoveryOp,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.check_sim_allowed(budget, cancel)?;
        if self.network_refused {
            return Err(PortError::CapabilityUnavailable(602));
        }
        Ok(BoundedCollectorOutput {
            evidence_ref: Self::sim_evidence(0xD0, op as u8, ArtifactKind::NetworkEvidence),
            support: CapabilitySupport::SimulatedTestOnly,
            quality: DataQuality::Valid,
            origin: EvidenceOrigin::Simulated {
                hypothesis_id: HYP_LOT_B_SIM,
            },
            observation_code: 1,
        })
    }

    fn execute_network_control(
        &mut self,
        control: NetControlId,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.check_sim_allowed(budget, cancel)?;
        if self.network_refused {
            return Err(PortError::CapabilityUnavailable(603));
        }
        Ok(BoundedCollectorOutput {
            evidence_ref: Self::sim_evidence(0xE0, control.index(), ArtifactKind::NetworkEvidence),
            support: CapabilitySupport::SimulatedTestOnly,
            quality: DataQuality::Valid,
            origin: EvidenceOrigin::Simulated {
                hypothesis_id: HYP_LOT_B_SIM,
            },
            observation_code: 1,
        })
    }
}

impl HostCollectorPort for SimNetworkHostRemediationAdapter {
    fn capability_support(&self, control: HostControlId, os: TargetOs) -> CapabilitySupport {
        match (control, os) {
            (HostControlId::H02, _) => CapabilitySupport::SpecifiedNotDelivered,
            (HostControlId::H03, TargetOs::MacOs) => {
                CapabilitySupport::Unavailable { reason_code: 30 }
            }
            (HostControlId::H09, TargetOs::MacOs) => CapabilitySupport::SpecifiedNotDelivered,
            (HostControlId::H15, TargetOs::MacOs) => {
                CapabilitySupport::NotApplicableWithReason { reason_code: 15 }
            }
            _ => CapabilitySupport::SimulatedTestOnly,
        }
    }

    fn read_minimal_local_identity(
        &self,
        budget: ExecutionBudget,
    ) -> Result<LocalHostIdentity, PortError> {
        self.check_sim_allowed(budget, &CancelToken::default())?;
        Ok(LocalHostIdentity {
            hostname_hash: 0xAA01_BB02_CC03_DD04,
            hardware_id_hash: 0x1122_3344_5566_7788,
            active_mac: [0x02, 0xAA, 0x00, 0x00, 0x00, 0x01],
            active_ipv4: [192, 168, 10, 15],
            active_interface: [0u8; 16],
            active_interface_len: 0,
            os: self.target_os,
            origin: EvidenceOrigin::Simulated {
                hypothesis_id: HYP_LOT_B_SIM,
            },
        })
    }

    fn collect_host_control(
        &self,
        control: HostControlId,
        elevated: bool,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.check_sim_allowed(budget, cancel)?;
        if elevated && self.elevation_refused {
            return Err(PortError::CapabilityUnavailable(701));
        }
        let support = self.capability_support(control, self.target_os);
        let is_unfavorable = (self.unfavorable_host_controls_mask & control.bit()) != 0;
        Ok(BoundedCollectorOutput {
            evidence_ref: Self::sim_evidence(0xC0, control as u8, ArtifactKind::HostEvidence),
            support,
            quality: DataQuality::Valid,
            origin: EvidenceOrigin::Simulated {
                hypothesis_id: HYP_LOT_B_SIM,
            },
            observation_code: u32::from(!is_unfavorable),
        })
    }
}

impl RemediationPort for SimNetworkHostRemediationAdapter {
    fn remediation_support(&self, remediation: EcRemediationId, os: TargetOs) -> CapabilitySupport {
        if os == TargetOs::Other {
            return CapabilitySupport::Unavailable { reason_code: 799 };
        }
        match remediation {
            EcRemediationId::Rem03SessionLockTimeout => CapabilitySupport::SpecifiedNotDelivered,
            EcRemediationId::Rem05DisableExposedService if os != TargetOs::MacOs => {
                CapabilitySupport::SpecifiedNotDelivered
            }
            EcRemediationId::Rem01EnableFirewall
            | EcRemediationId::Rem02EnableRealtimeAv
            | EcRemediationId::Rem04DisableGuestAccount
            | EcRemediationId::Rem05DisableExposedService
            | EcRemediationId::Rem06RestrictInboundRule => CapabilitySupport::SimulatedTestOnly,
        }
    }

    fn execute_ec_remediation(
        &mut self,
        approval: &mut SingleUseEcApproval,
        target: &aak_ports::EcTargetParams,
        current_before_digest: [u8; 32],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<EvidenceRef, PortError> {
        self.check_sim_allowed(budget, cancel)?;
        if self.elevation_refused {
            return Err(PortError::CapabilityUnavailable(702));
        }
        if target.digest() != approval.target_digest || target.kind() != approval.target_kind {
            return Err(PortError::CapabilityUnavailable(704));
        }
        if approval.consumed || approval.before_state_digest != current_before_digest {
            return Err(PortError::CapabilityUnavailable(703));
        }
        approval.consumed = true;
        self.remediated_ec_mask |= approval.remediation.bit();
        Ok(Self::sim_evidence(
            0xB0,
            approval.remediation as u8,
            ArtifactKind::HostEvidence,
        ))
    }

    fn verify_remediation_independently(
        &self,
        remediation: EcRemediationId,
        budget: ExecutionBudget,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.check_sim_allowed(budget, &CancelToken::default())?;
        let fixed = (self.remediated_ec_mask & remediation.bit()) != 0;
        Ok(BoundedCollectorOutput {
            evidence_ref: Self::sim_evidence(0xB1, remediation as u8, ArtifactKind::HostEvidence),
            support: CapabilitySupport::AvailableVerified,
            quality: DataQuality::Valid,
            origin: EvidenceOrigin::Simulated {
                hypothesis_id: HYP_LOT_B_SIM,
            },
            observation_code: u32::from(fixed),
        })
    }

    fn read_pre_state(
        &self,
        remediation: EcRemediationId,
        target: &aak_ports::EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<([u8; 32], Vec<u8>), PortError> {
        self.check_sim_allowed(budget, &CancelToken::default())?;
        let payload = format!(
            "SIMULATED-PRESTATE:{}:{:02x?}",
            remediation as u8,
            target.digest()
        )
        .into_bytes();
        Ok((sha256_digest(&payload), payload))
    }

    fn rollback_ec_remediation(
        &mut self,
        remediation: EcRemediationId,
        _target: &aak_ports::EcTargetParams,
        _before_state: &[u8],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.check_sim_allowed(budget, cancel)?;
        self.remediated_ec_mask &= !remediation.bit();
        Ok(BoundedCollectorOutput {
            evidence_ref: Self::sim_evidence(0xB2, remediation as u8, ArtifactKind::HostEvidence),
            support: CapabilitySupport::AvailableVerified,
            quality: DataQuality::Valid,
            origin: EvidenceOrigin::Simulated {
                hypothesis_id: HYP_LOT_B_SIM,
            },
            observation_code: 1,
        })
    }
}

/// Offline static pedagogical catalog for Alfred (`AlfredLocalPort`).
///
/// Invariant: Alfred has zero access to shell, network, or secrets, and never mutates state.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StaticAlfredLocalAdapter;

const LIMITS_REMINDER_FR: &str = "Limite importante : cet audit V1 est hors-ligne, borné au périmètre déclaré, et Alfred explique uniquement sans pouvoir d'autorisation ni d'exécution.";
const LIMITS_REMINDER_EN: &str = "Important limit: this V1 audit is offline, bounded to the declared scope, and Alfred only explains without any authorization or execution power.";

impl AlfredLocalPort for StaticAlfredLocalAdapter {
    fn explain_section(
        &self,
        content_id: &str,
        mode: AccompanimentMode,
    ) -> Result<ApprovedPedagogicalBlock, PortError> {
        let (pas, comp, det, pas_en, comp_en, det_en, cid) = match content_id {
            "E3-ACT" => (
                "Étape 3 : Nous vérifions la Clé A et rapprochons votre Envelope ID contractuel.",
                "Étape 3 : L'activation lie la mission à la Clé A hors-ligne sans authentifier le dirigeant par l'Envelope ID.",
                "Étape 3 : Normalisation U+0020/minuscule ASCII, contrôle d'unicité de mission sur Clé A et aiguillage initial vs reprise.",
                "Step 3: We check Key A and match your contractual Envelope ID.",
                "Step 3: Activation binds the mission to Key A offline without authenticating the Director through the Envelope ID.",
                "Step 3: U+0020/ASCII lowercase normalization, mission uniqueness on Key A, and initial-vs-resume routing.",
                "E3-ACT",
            ),
            "S01" | "S02" | "S03" | "S04" | "S05" | "S06" | "S07" => (
                "Étape 4 : Parcourez la présentation à votre rythme et choisissez votre mode d'accompagnement.",
                "Étape 4 : Ce parcours pédagogique présente le déroulement et les limites de l'audit avant toute déclaration.",
                "Étape 4 : Séquencement S01..S07 sans mutation métier hors progression et confirmation de mode à S07.",
                "Step 4: Browse the presentation at your own pace and choose your accompaniment mode.",
                "Step 4: This pedagogical path presents the audit flow and limits before any declaration.",
                "Step 4: S01..S07 sequencing without business mutation outside progression, with mode confirmation at S07.",
                "S01",
            ),
            "D01" | "D02" | "D03" | "D04" | "D05" | "D06" | "D07" => (
                "Étape 5 : Complétez les déclarations dans l'ordre, créez le code dirigeant puis remettez le code auditeur 72 h.",
                "Étape 5 : Les déclarations fixent le périmètre (BYOD exclu par défaut) et séparent les rôles Dirigeant et Auditeur.",
                "Étape 5 : Enchaînement strict D01..D07, blocage à 3 échecs persisté, verrou 10 min Dirigeant seul et délégation 72 h.",
                "Step 5: Complete declarations in order, create the Director code, then hand over the 72-hour Auditor code.",
                "Step 5: Declarations freeze the scope (BYOD excluded by default) and keep Director and Auditor roles separate.",
                "Step 5: Strict D01..D07 sequence, persisted three-strike lockout, 10-minute Director-only unlock, and 72-hour delegation.",
                "D01",
            ),
            "N01" | "N02" | "N03" | "N04" | "N05" | "N06" | "N07" | "N08" | "N09" | "N10" => (
                "Étape 6 : Nous vérifions que le réseau est privé avant toute découverte ou contrôle actif.",
                "Étape 6 : Le verrou réseau bloque tout réseau public, partagé ou ambigu ; le rattachement d'un poste exige une preuve fiable.",
                "Étape 6 : Qualification NET00/01, plans séparés NET02..08 (NET07 passif) et R01..24, nommage NOM-PC-V1 sans renommer l'OS.",
                "Step 6: We verify that the network is private before any discovery or active control.",
                "Step 6: The network guard blocks public, shared, or ambiguous networks; host attachment requires reliable evidence.",
                "Step 6: NET00/01 qualification, separate NET02..08 (NET07 passive) and R01..24 plans, NOM-PC-V1 naming without renaming the OS.",
                "N01",
            ),
            "HST01" | "HST02" | "HST03" | "HST04" | "HST05" | "HST06" | "HST07" | "HST08" => (
                "Étape 7 : Nous collectons d'abord l'état initial complet du poste avant toute correction.",
                "Étape 7 : Les 8 modules M01..M08 figent la baseline immuable (P1/P2) avant toute remédiation EC vérifiée séparément (P3).",
                "Étape 7 : 26 contrôles H01..H26 bornés en lecture seule, 6 actions EC avec approbation à usage unique et relecture indépendante.",
                "Step 7: We first collect the complete initial host state before any correction.",
                "Step 7: The 8 modules M01..M08 freeze the immutable baseline (P1/P2) before any separately verified EC remediation (P3).",
                "Step 7: 26 read-only H01..H26 controls, 6 EC actions with single-use approval and independent reread.",
                "HST01",
            ),
            "E8-RPT" | "E8-BKP" | "E8-CLS" => (
                "Étape 8 : Le dirigeant valide le rapport si la couverture atteint 70 %, puis nous publions et sauvegardons sur Clé B.",
                "Étape 8 : Le seuil global de 70 % porte sur les couples (poste inclus, contrôle applicable) sans compensation réseau.",
                "Étape 8 : Validation dirigeant (rétention 12 mois), publication PUBLISHED_VERIFIED, secret 60 s hors Clé B et clôture V1.",
                "Step 8: The Director validates the report when coverage reaches 70%, then we publish and back up to Key B.",
                "Step 8: The global 70% threshold applies to (included host, applicable control) pairs without network compensation.",
                "Step 8: Director validation (12-month retention), PUBLISHED_VERIFIED publication, 60-second secret outside Key B, and V1 closure.",
                "E8-RPT",
            ),
            _ => return Err(PortError::CapabilityUnavailable(404)),
        };
        let (summary_fr, summary_en) = match mode {
            AccompanimentMode::PasAPas | AccompanimentMode::None => (pas, pas_en),
            AccompanimentMode::Comprendre => (comp, comp_en),
            AccompanimentMode::Details => (det, det_en),
        };
        Ok(ApprovedPedagogicalBlock {
            content_id: cid,
            mode,
            summary_fr,
            summary_en,
            limits_reminder_fr: LIMITS_REMINDER_FR,
            limits_reminder_en: LIMITS_REMINDER_EN,
        })
    }

    fn explain_critical_finding(
        &self,
        finding_code: u16,
        mode: AccompanimentMode,
    ) -> Result<ApprovedPedagogicalBlock, PortError> {
        if !(101..=126).contains(&finding_code) {
            return Err(PortError::CapabilityUnavailable(405));
        }
        let (summary_fr, summary_en) = match mode {
            AccompanimentMode::PasAPas | AccompanimentMode::None => (
                "Aide Alfred : Ce constat critique nécessite une décision explicite avant de poursuivre sur ce poste.",
                "Alfred help: This critical finding requires an explicit decision before continuing on this host.",
            ),
            AccompanimentMode::Comprendre => (
                "Aide Alfred : Une protection essentielle du poste (pare-feu, antivirus, chiffrement ou sauvegarde) est absente ou inactive.",
                "Alfred help: An essential host protection (firewall, antivirus, encryption, or backup) is missing or inactive.",
            ),
            AccompanimentMode::Details => (
                "Aide Alfred : Constat critique qualifié par règle déterministe ; toute action EC requiert baseline close (P1) et relecture indépendante (P3).",
                "Alfred help: Critical finding qualified by a deterministic rule; any EC action requires a closed baseline (P1) and independent reread (P3).",
            ),
        };
        Ok(ApprovedPedagogicalBlock {
            content_id: "CRIT-HELP",
            mode,
            summary_fr,
            summary_en,
            limits_reminder_fr: LIMITS_REMINDER_FR,
            limits_reminder_en: LIMITS_REMINDER_EN,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::EcTargetParams;

    const BUDGET: ExecutionBudget = ExecutionBudget {
        timeout_ms: 5_000,
        max_output_bytes: 65_536,
    };

    #[test]
    fn simulated_pre_state_is_deterministic_and_rollback_clears_the_mask() {
        let mut adapter =
            SimNetworkHostRemediationAdapter::new(EnvironmentMode::Test, TargetOs::Windows, 0);
        let target = EcTargetParams::DefenderRealtime;
        let remediation = EcRemediationId::Rem02EnableRealtimeAv;
        let (first, payload) = adapter
            .read_pre_state(remediation, &target, BUDGET)
            .expect("first pre-state");
        let (second, repeated) = adapter
            .read_pre_state(remediation, &target, BUDGET)
            .expect("second pre-state");
        assert_eq!(first, second);
        assert_eq!(payload, repeated);
        assert!(!payload.is_empty());

        adapter.remediated_ec_mask = remediation.bit();
        let output = adapter
            .rollback_ec_remediation(
                remediation,
                &target,
                &payload,
                BUDGET,
                &CancelToken::default(),
            )
            .expect("rollback");
        assert_eq!(output.observation_code, 1);
        assert_eq!(adapter.remediated_ec_mask & remediation.bit(), 0);
    }
}
