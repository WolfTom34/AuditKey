//! `NetworkPort` implementation and scope-checked control routing.

use super::*;

impl NetworkPort for RealNetworkAdapter {
    fn read_local_network_context(&self) -> Result<LocalHostIdentity, PortError> {
        read_minimal_identity(
            self.target_os,
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )
    }

    fn execute_discovery_step(
        &mut self,
        op: NetDiscoveryOp,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        match op {
            NetDiscoveryOp::Net02NeighborCache => self.probe_net02(budget, cancel),
            NetDiscoveryOp::Net06GatewayObservation => self.probe_net06(budget, cancel),
            _ => Ok(Self::unavailable(10)),
        }
    }

    fn execute_network_control(
        &mut self,
        _control: NetControlId,
        _budget: ExecutionBudget,
        _cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        // Real R controls require an explicit target/scope contract.
        Ok(Self::unavailable(11))
    }

    fn execute_discovery_step_on(
        &mut self,
        scope: &NetworkScope,
        targets: &[NetworkTarget],
        op: NetDiscoveryOp,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        match op {
            NetDiscoveryOp::Net03SubnetSweep => self.ping_targets(scope, targets, budget, cancel),
            NetDiscoveryOp::Net05MulticastNameQuery => {
                self.probe_net05(scope, targets, budget, cancel)
            }
            NetDiscoveryOp::Net07PassiveBroadcastListen => self.probe_net07(scope, budget, cancel),
            NetDiscoveryOp::Net04LocalNameResolution => {
                if let Some(target) = targets.first() {
                    if !Self::target_in_scope(scope, target) {
                        return Err(Self::scope_error());
                    }
                    if let Some(hostname) = target.hostname.as_ref() {
                        let resolved = (hostname.as_str(), 0u16)
                            .to_socket_addrs()
                            .map(|mut iter| iter.next().is_some())
                            .unwrap_or(false);
                        if resolved {
                            return Ok(BoundedCollectorOutput {
                                evidence_ref: EvidenceRef {
                                    sha256: [0u8; 32],
                                    revision: 0,
                                    len_kb: 0,
                                    origin_tag: OriginTag::Real,
                                    kind: aak_ports::ArtifactKind::NetworkEvidence,
                                },
                                support: CapabilitySupport::AvailableVerified,
                                quality: DataQuality::Partial,
                                origin: EvidenceOrigin::Real,
                                observation_code: 1,
                            });
                        }
                    }
                }
                Ok(Self::unavailable(14))
            }
            NetDiscoveryOp::Net08ServiceEnrichment => {
                let Some(target) = targets.first() else {
                    return Ok(Self::unavailable(14));
                };
                if !Self::target_in_scope(scope, target) {
                    return Err(Self::scope_error());
                }
                let mut raw = Vec::new();
                Self::tcp_output(target, &mut raw)
            }
            _ => Ok(Self::unavailable(10)),
        }
    }

    fn execute_network_control_on(
        &mut self,
        scope: &NetworkScope,
        target: &NetworkTarget,
        control: NetControlId,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let mut raw = Vec::new();
        self.control_gated(
            ControlRequest {
                scope,
                target,
                control,
                approval: None,
            },
            budget,
            cancel,
            &mut raw,
        )
    }

    fn execute_network_control_approved_on(
        &mut self,
        scope: &NetworkScope,
        target: &NetworkTarget,
        control: NetControlId,
        approval: &NetworkProbeApproval,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let mut raw = Vec::new();
        self.control_gated(
            ControlRequest {
                scope,
                target,
                control,
                approval: Some(approval),
            },
            budget,
            cancel,
            &mut raw,
        )
    }

    fn execute_network_control_evidence_on(
        &mut self,
        scope: &NetworkScope,
        target: &NetworkTarget,
        control: NetControlId,
        approval: Option<&NetworkProbeApproval>,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<NetworkEvidence, PortError> {
        let mut raw = Vec::new();
        let output = self.control_gated(
            ControlRequest {
                scope,
                target,
                control,
                approval,
            },
            budget,
            cancel,
            &mut raw,
        )?;
        Ok(NetworkEvidence { output, raw })
    }
}

/// One scope-checked control request.
struct ControlRequest<'a> {
    scope: &'a NetworkScope,
    target: &'a NetworkTarget,
    control: NetControlId,
    approval: Option<&'a NetworkProbeApproval>,
}

impl RealNetworkAdapter {
    fn control_gated(
        &mut self,
        request: ControlRequest<'_>,
        budget: ExecutionBudget,
        cancel: &CancelToken,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let ControlRequest {
            scope,
            target,
            control,
            approval,
        } = request;
        if !Self::target_in_scope(scope, target) {
            return Err(Self::scope_error());
        }
        match control.index() {
            0 => return Self::smb2_output(target, raw, false),
            5 => return Self::protocol_output(target, raw, protocols::ftp_anonymous),
            6 => return Self::protocol_output(target, raw, protocols::vnc_security),
            7 => return Self::protocol_output(target, raw, protocols::snmp_public),
            8 => return Self::rtsp_output(target, raw),
            9 => return Self::printer_output(target, raw),
            10 => return self.nfs_output(target, raw),
            11 => return Self::protocol_output(target, raw, protocols::ssh_config),
            12 => return self.tls_output(target, raw),
            13 => return self.passive_ssdp(target, budget, cancel, raw),
            17 => return Ok(Self::classify_device_output(target)),
            18 => return Ok(Self::inventory_relation_output()),
            19 => return Self::identity_probe(target, scope, approval, budget, cancel, raw),
            20 => return Self::resolver_probe(target, scope, approval, budget, cancel, raw),
            21 => return Self::segmentation_probe(target, scope, approval, budget, cancel),
            1 => return Ok(Self::unavailable(17)), // R02 no authorized credential source
            16 => return Ok(Self::unavailable(25)), // R17 out of product
            22 => return Self::smb2_output(target, raw, true),
            23 => return self.probe_r24(scope, target, budget, cancel),
            _ => {}
        }
        if control.index() == 2 {
            return Self::db_output(target, raw);
        }
        if control.index() == 14 {
            return Self::http_output(target, raw);
        }
        match Self::control_port(control) {
            Some(0) => Self::tcp_output(target, raw),
            Some(expected) => {
                if target.port != Some(expected) {
                    return Ok(Self::unavailable(13));
                }
                Self::tcp_output(target, raw)
            }
            None => Ok(Self::unavailable(11)),
        }
    }
}
