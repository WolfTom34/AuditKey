//! Simulated network, host, and remediation doubles (`test-harness` only).

use aak_ports::sha256_digest;
use aak_ports::{
    ArtifactKind, ArtifactRef, BoundedCollectorOutput, CancelToken, CapabilitySupport, DataQuality,
    EcRemediationId, EnvironmentMode, EvidenceOrigin, EvidenceRef, ExecutionBudget,
    HostCollectorPort, HostControlId, HypothesisId, LocalHostIdentity, NetControlId,
    NetDiscoveryOp, NetworkPort, OriginTag, PortError, RemediationPort, SingleUseEcApproval,
    TargetOs,
};

/// Hypothesis identifier attached to Lot B laboratory simulation doubles.
pub const HYP_LOT_B_SIM: HypothesisId = HypothesisId("HYP-LOT-B-SIM");

/// Laboratory `TEST` double for `NetworkPort`, `HostCollectorPort`, and `RemediationPort`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SimNetworkHostRemediationAdapter {
    mode: EnvironmentMode,
    target_os: TargetOs,
    /// Bitmask (`H01..H26`) of controls simulated as non-compliant (`observation_code = 0`).
    pub unfavorable_host_controls_mask: u32,
    /// Bitmask (`REM01..REM23`) of remediations already applied in this simulation session.
    pub remediated_ec_mask: u32,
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
            | EcRemediationId::Rem06RestrictInboundRule
            | EcRemediationId::Rem07InstallUpdates
            | EcRemediationId::Rem09DiskEncryption
            | EcRemediationId::Rem11LocalAdminAccount
            | EcRemediationId::Rem12SmbShare
            | EcRemediationId::Rem14ExposedService
            | EcRemediationId::Rem16DiscoveryProtocol
            | EcRemediationId::Rem17UpnpHost
            | EcRemediationId::Rem19UsbPolicy
            | EcRemediationId::Rem20BrowserExtension
            | EcRemediationId::Rem21Backup
            | EcRemediationId::Rem22AvInstall
            | EcRemediationId::Rem23FirmwareUpdate => CapabilitySupport::SimulatedTestOnly,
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
        _target: &aak_ports::EcTargetParams,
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
