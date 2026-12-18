//! Stage 6 network pass, host-only path, labels, and MAC text.

use super::*;

/// Only `Valid` observations count as covered; `Partial` stays in the denominator.
const fn counts_as_covered(quality: DataQuality) -> bool {
    matches!(quality, DataQuality::Valid)
}

/// Actual host interface for local controls, or the declared-scope placeholder when unknown.
fn host_interface_name(identity: &aak_ports::LocalHostIdentity) -> String {
    let len = usize::from(identity.active_interface_len).min(identity.active_interface.len());
    if len == 0 {
        "declared-scope".to_owned()
    } else {
        String::from_utf8_lossy(&identity.active_interface[..len]).into_owned()
    }
}

/// Promotes an `R13` certificate-date observation only when local time is anchored.
fn apply_r13_time_policy(
    evidence: &mut aak_ports::NetworkEvidence,
    time_confidence: Option<aak_ports::TimeConfidence>,
) {
    if evidence.output.observation_code == 3
        && matches!(
            time_confidence,
            Some(aak_ports::TimeConfidence::LocalAnchored)
        )
    {
        evidence.output.quality = DataQuality::Valid;
        evidence.output.observation_code = 0;
    }
}

impl MissionOrchestrator {
    fn record_network_finding(
        &mut self,
        asset_id: AssetId,
        control: NetControlId,
        output: &BoundedCollectorOutput,
    ) {
        let finding = self.rules.evaluate_network_control(control, output);
        if !finding.is_covered && !finding.is_unfavorable {
            return;
        }
        let entry = ReportFinding {
            host_asset_id: Some(asset_id.0),
            rule_id: finding.finding_code,
            control_code: 201 + control.index(),
            priority_code: finding.priority.map_or(0, |priority| priority as u8),
            covered: finding.is_covered,
            unfavorable: finding.is_unfavorable,
        };
        if let Some(existing) = self.network_findings.iter_mut().find(|item| {
            item.host_asset_id == entry.host_asset_id && item.control_code == entry.control_code
        }) {
            *existing = entry;
        } else {
            self.network_findings.push(entry);
        }
    }

    fn ensure_network_target_slots(
        &mut self,
        identity: aak_ports::LocalHostIdentity,
    ) -> Result<(), OrchestratorError> {
        let entries = self.targets.entries().to_vec();
        if !self.target_slots.is_empty() {
            if self.target_slots.len() != entries.len() {
                return Err(OrchestratorError::Workflow("NETWORK_TARGET_SLOTS_STALE"));
            }
            return Ok(());
        }
        let host_existing = (0..usize::from(self.network_soa.count))
            .any(|index| self.network_soa.asset_ids[index] == self.config.asset_id);
        if !host_existing {
            let Some(slot) = self.network_soa.push_asset(
                self.config.asset_id,
                identity.hostname_hash,
                AssetLinkStatus::LinkedPhysical,
            ) else {
                return Err(OrchestratorError::Workflow("NETWORK_CAPACITY"));
            };
            self.network_soa
                .assign_nom_pc_v1(slot, "PC-01")
                .map_err(OrchestratorError::Stage6)?;
        }
        for entry in &entries {
            let mut bytes = [0u8; 16];
            bytes[..4].copy_from_slice(&entry.ipv4);
            if let Some(mac) = entry.mac {
                bytes[4..10].copy_from_slice(&mac);
            }
            let asset = AssetId(bytes);
            let existing = (0..usize::from(self.network_soa.count))
                .find(|index| self.network_soa.asset_ids[*index] == asset);
            let slot = if let Some(index) = existing {
                u16::try_from(index)
                    .map_err(|_| OrchestratorError::Workflow("NETWORK_TARGET_SLOT_INVALID"))?
            } else {
                self.network_soa
                    .push_asset(asset, 0, AssetLinkStatus::ToIdentify)
                    .ok_or(OrchestratorError::Workflow("NETWORK_CAPACITY"))?
            };
            self.target_slots.push(slot);
        }
        Ok(())
    }

    fn ensure_r20_phase(&self) -> Result<(), OrchestratorError> {
        if matches!(
            self.phase,
            MissionPhase::Network | MissionPhase::Hosts | MissionPhase::Report
        ) {
            Ok(())
        } else {
            Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"))
        }
    }

    fn r20_target_index(&self, octets: [u8; 4]) -> Result<usize, OrchestratorError> {
        let index = self
            .targets
            .entries()
            .iter()
            .position(|entry| entry.ipv4 == octets)
            .ok_or(OrchestratorError::Workflow("TARGET_NOT_DECLARED"))?;
        if self.excluded_addresses.contains(&octets) {
            return Err(OrchestratorError::Workflow("TARGET_EXCLUDED"));
        }
        Ok(index)
    }

    fn ensure_network_plan_current(&self) -> Result<(), OrchestratorError> {
        if !self.network_plan_approved {
            return Err(OrchestratorError::Workflow("NETWORK_PLAN_NOT_APPROVED"));
        }
        if self.network_plan_digest != Some(self.targets.digest()) {
            return Err(OrchestratorError::Workflow("NETWORK_PLAN_STALE"));
        }
        Ok(())
    }

    /// Runs one bounded network pass over the confirmed targets (`OD-26`).
    ///
    /// Each dispatch processes at most [`NETWORK_BATCH_PAIRS`] pairs so the UI stays responsive;
    /// the ten-minute pass deadline is enforced across dispatches. A pair already processed is
    /// never replayed.
    ///
    /// # Errors
    /// Returns an error outside the Network phase, without an approved plan, without targets, or
    /// when the key/scope integrity is not established.
    pub(super) fn run_network_real(&mut self) -> Result<UiProjection, OrchestratorError> {
        let actor = self.auditor()?;
        if self.phase != MissionPhase::Network {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        self.ensure_network_plan_current()?;
        if self.network_pass == NetworkPassState::Completed {
            return Err(OrchestratorError::Workflow("NETWORK_PASS_COMPLETED"));
        }
        if self.targets.is_empty() {
            return Err(OrchestratorError::Workflow("TARGET_LIST_EMPTY"));
        }
        let cidrs = self.stage5.declared_cidrs();
        if cidrs.is_empty() {
            return Err(OrchestratorError::Workflow("TARGET_LIST_NO_DECLARED_SCOPE"));
        }
        if cidrs.iter().any(|cidr| !cidr.is_private_or_link_local()) {
            return Err(OrchestratorError::Stage6(
                aak_core::Stage6Error::LaunchGuardFailed,
            ));
        }
        let local_identity = self.real_network.read_local_network_context()?;
        let local_private = aak_ports::Ipv4Cidr::new(local_identity.active_ipv4, 32)
            .is_some_and(|cidr| cidr.is_private_or_link_local());
        let scope_guard = aak_core::ScopeGuard {
            private_network: local_private,
            authorized_org: true,
            unambiguous_interface: local_identity.active_mac.iter().any(|byte| *byte != 0),
            scope_current: self.header.scope_version == self.stage5.scope_version
                && self.stage5.scope_version.0 > 0,
        };
        scope_guard.authorize().map_err(OrchestratorError::Stage6)?;
        let key_status = self.store.poll_key_a_status()?;
        if !key_status.integrity_verified {
            return Err(OrchestratorError::Port(PortError::KeyAAbsentOrInvalid));
        }
        if self.header.scope_version != self.stage5.scope_version {
            return Err(OrchestratorError::Workflow("SCOPE_VERSION_STALE"));
        }

        let entries: Vec<aak_core::TargetEntry> = self.targets.entries().to_vec();
        if !self.target_slots.is_empty() && self.target_slots.len() != entries.len() {
            return Err(OrchestratorError::Workflow("NETWORK_TARGET_SLOTS_STALE"));
        }
        if self.network_done_masks.len() < entries.len() {
            self.network_done_masks.resize(entries.len(), 0);
        }
        let mut host_identity: Option<aak_ports::LocalHostIdentity> = None;
        if self.target_slots.is_empty() {
            host_identity = Some(local_identity);
            self.ensure_network_target_slots(local_identity)?;
        }

        if self.network_pass != NetworkPassState::Running {
            self.network_pass_index = self.network_pass_index.saturating_add(1);
            self.network_pass_started_mono_ms = self.time.monotonic_ms();
        }
        self.network_pass = NetworkPassState::Running;

        // `R24` is bound to the local Wi-Fi context, not to a remote target. It runs once
        // on the host asset slot (`PC-01`), before the target batches.
        let r24_bit = 1_u32 << 23;
        let r24_pending = self
            .network_soa
            .r_applicable_mask
            .first()
            .copied()
            .unwrap_or(0)
            & r24_bit
            == 0;
        if r24_pending && host_identity.is_none() {
            host_identity = Some(self.real_network.read_local_network_context()?);
        }
        let scope_interface = host_identity.map_or_else(
            || "declared-scope".to_owned(),
            |identity| host_interface_name(&identity),
        );
        let scope = NetworkScope {
            interface: scope_interface,
            authorized_cidrs: cidrs,
            scope_version: self.stage5.scope_version,
        };
        let budget = ExecutionBudget {
            timeout_ms: 5_000,
            max_output_bytes: 65_536,
        };
        let cancel = self.cancel.clone();
        if !self.network_discovery_done {
            let discovery_ops = [
                aak_ports::NetDiscoveryOp::Net02NeighborCache,
                aak_ports::NetDiscoveryOp::Net03SubnetSweep,
                aak_ports::NetDiscoveryOp::Net04LocalNameResolution,
                aak_ports::NetDiscoveryOp::Net05MulticastNameQuery,
                aak_ports::NetDiscoveryOp::Net06GatewayObservation,
                aak_ports::NetDiscoveryOp::Net07PassiveBroadcastListen,
                aak_ports::NetDiscoveryOp::Net08ServiceEnrichment,
            ];
            let plan = DiscoveryPlan {
                ops: &discovery_ops,
                approved: self.network_plan_approved,
            };
            plan.validate().map_err(OrchestratorError::Stage6)?;
            let mut discovery_targets = Vec::with_capacity(entries.len());
            for entry in &entries {
                if self.excluded_addresses.contains(&entry.ipv4) {
                    continue;
                }
                let mut bytes = [0u8; 16];
                bytes[..4].copy_from_slice(&entry.ipv4);
                if let Some(mac) = entry.mac {
                    bytes[4..10].copy_from_slice(&mac);
                }
                discovery_targets.push(NetworkTarget {
                    asset_id: AssetId(bytes),
                    ipv4: entry.ipv4,
                    port: None,
                    protocol: aak_ports::ServiceProtocol::Tcp,
                    database_protocol: None,
                    hostname: None,
                });
            }
            for op in discovery_ops {
                match op {
                    aak_ports::NetDiscoveryOp::Net02NeighborCache
                    | aak_ports::NetDiscoveryOp::Net06GatewayObservation => {
                        let _output = self
                            .real_network
                            .execute_discovery_step(op, budget, &cancel)?;
                    }
                    _ => {
                        let _output = self.real_network.execute_discovery_step_on(
                            &scope,
                            &discovery_targets,
                            op,
                            budget,
                            &cancel,
                        )?;
                    }
                }
            }
            self.network_discovery_done = true;
            self.notices
                .push("Découverte réseau réelle exécutée (NET02–NET08).".into());
        }
        if r24_pending {
            let identity = match host_identity {
                Some(identity) => identity,
                None => self.real_network.read_local_network_context()?,
            };
            let host_target = NetworkTarget {
                asset_id: self.config.asset_id,
                ipv4: identity.active_ipv4,
                port: None,
                protocol: aak_ports::ServiceProtocol::Tcp,
                database_protocol: None,
                hostname: None,
            };
            let control =
                NetControlId::new(24).ok_or(OrchestratorError::Workflow("INVALID_NET_CONTROL"))?;
            let evidence = self.real_network.execute_network_control_evidence_on(
                &scope,
                &host_target,
                control,
                None,
                budget,
                &cancel,
            )?;
            self.record_network_finding(self.config.asset_id, control, &evidence.output);
            if !evidence.raw.is_empty() {
                self.store.persist_network_evidence(
                    self.config.audit_id,
                    self.config.asset_id,
                    control,
                    evidence.output.origin,
                    &evidence.raw,
                )?;
            }
            if let Some(mask) = self.network_soa.r_applicable_mask.first_mut() {
                *mask |= r24_bit;
            }
            if counts_as_covered(evidence.output.quality) {
                if let Some(mask) = self.network_soa.r_covered_mask.first_mut() {
                    *mask |= r24_bit;
                }
            }
        }
        let time_confidence = self
            .time
            .observe_qualified_time()
            .ok()
            .map(|value| value.confidence);
        let mut processed = 0_u16;
        let mut deadline_reached = false;

        'outer: for (index, entry) in entries.iter().enumerate() {
            if self.excluded_addresses.contains(&entry.ipv4) {
                continue;
            }
            let mut bytes = [0u8; 16];
            bytes[..4].copy_from_slice(&entry.ipv4);
            if let Some(mac) = entry.mac {
                bytes[4..10].copy_from_slice(&mac);
            }
            let asset_id = AssetId(bytes);
            for (control_index, port) in network_pairs(entry) {
                let bit = 1_u32 << (control_index - 1);
                if self.network_done_masks[index] & bit != 0 {
                    continue;
                }
                if processed >= NETWORK_BATCH_PAIRS {
                    break 'outer;
                }
                if self
                    .time
                    .monotonic_ms()
                    .saturating_sub(self.network_pass_started_mono_ms)
                    >= NETWORK_PASS_DEADLINE_MS
                {
                    deadline_reached = true;
                    break 'outer;
                }
                self.supervisor_checkpoint()?;
                let control = NetControlId::new(control_index)
                    .ok_or(OrchestratorError::Workflow("INVALID_NET_CONTROL"))?;
                let target = NetworkTarget {
                    asset_id,
                    ipv4: entry.ipv4,
                    port: Some(port),
                    protocol: if control_index == 8 {
                        aak_ports::ServiceProtocol::Udp
                    } else {
                        aak_ports::ServiceProtocol::Tcp
                    },
                    database_protocol: entry.database_protocol,
                    hostname: None,
                };
                let mut evidence = self.real_network.execute_network_control_evidence_on(
                    &scope, &target, control, None, budget, &cancel,
                )?;
                if control.index() == 12 {
                    apply_r13_time_policy(&mut evidence, time_confidence);
                }
                self.record_network_finding(asset_id, control, &evidence.output);
                if !evidence.raw.is_empty() {
                    self.store.persist_network_evidence(
                        self.config.audit_id,
                        asset_id,
                        control,
                        evidence.output.origin,
                        &evidence.raw,
                    )?;
                }
                self.network_done_masks[index] |= bit;
                let slot = *self
                    .target_slots
                    .get(index)
                    .ok_or(OrchestratorError::Workflow("NETWORK_TARGET_SLOT_MISSING"))?;
                let slot_index = usize::from(slot);
                *self
                    .network_soa
                    .r_applicable_mask
                    .get_mut(slot_index)
                    .ok_or(OrchestratorError::Workflow("NETWORK_TARGET_SLOT_INVALID"))? |= bit;
                if counts_as_covered(evidence.output.quality) {
                    if let Some(mask) = self.network_soa.r_covered_mask.get_mut(slot_index) {
                        *mask |= bit;
                    }
                }
                processed += 1;
            }
        }

        let done: u16 = self
            .network_done_masks
            .iter()
            .take(entries.len())
            .map(|mask| u16::try_from(mask.count_ones()).unwrap_or(u16::MAX))
            .sum();

        if deadline_reached {
            self.network_pass = NetworkPassState::PausedAwaitingDecision;
            self.notices.push(format!(
                "Passe réseau {} en pause après {} contrôle(s). Poursuivre ou clôturer avec couverture partielle.",
                self.network_pass_index, done
            ));
            return Ok(self.projection());
        }
        if processed >= NETWORK_BATCH_PAIRS {
            self.notices.push(format!(
                "Passe réseau {} : {} contrôle(s) traité(s), poursuite disponible.",
                self.network_pass_index, done
            ));
            return Ok(self.projection());
        }
        self.network_pass = NetworkPassState::Completed;
        self.finish_network_real(actor, false)
    }
    /// Closes the network phase with an explicit partial-coverage reserve.
    ///
    /// # Errors
    /// Returns an error outside the Network phase or when the closure guards fail.
    /// Continues in host-only mode when the network phase is blocked (`HOST_ONLY`).
    ///
    /// The policy must explicitly authorize the degraded path; the reserve is recorded and the
    /// network coverage is never claimed.
    ///
    /// # Errors
    /// Returns an error outside the Network phase, without plan approval, or when the policy is
    /// unresolved or refuses the path.
    pub(super) fn declare_host_only(
        &mut self,
        reason_code: u16,
    ) -> Result<UiProjection, OrchestratorError> {
        let actor = self.auditor()?;
        if self.phase != MissionPhase::Network {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        self.ensure_network_plan_current()?;
        let allowed = self.policy_u64(PolicyParamId::OpenHostOnlyFallbackPolicy)? != 0;
        if !allowed {
            return Err(OrchestratorError::Workflow("HOST_ONLY_POLICY_REFUSED"));
        }
        self.stage6_artifacts.phase_blocked = true;
        self.stage6_artifacts
            .authorize_degraded_host_only_path(actor, true)
            .map_err(OrchestratorError::Stage6)?;
        self.stage6_artifacts
            .request_host_preparation(actor, 0)
            .map_err(OrchestratorError::Stage6)?;
        self.host_only_path = true;
        self.notices.push(format!(
            "Phase réseau bloquée (motif {reason_code}) : voie poste seul autorisée avec réserve de couverture réseau."
        ));
        self.advance_phase(MissionTransitionEvent::NetworkCompleted)?;
        Ok(self.projection())
    }

    /// Creates a single-use R20 probe approval without emitting any packet.
    pub(super) fn approve_r20_probe(
        &mut self,
        address: &str,
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        self.ensure_r20_phase()?;
        self.ensure_network_plan_current()?;
        if self.config.network_mode != NetworkMode::Real {
            return Err(OrchestratorError::Workflow("NETWORK_REAL_REQUIRED"));
        }
        let ipv4: std::net::Ipv4Addr = address
            .parse()
            .map_err(|_| OrchestratorError::Workflow("INVALID_TARGET_ADDRESS"))?;
        let octets = ipv4.octets();
        self.r20_target_index(octets)?;
        if let Some(existing) = self.r20_approvals.iter().find(|approval| {
            approval.consumed_at_utc_s.is_none()
                && approval.target_ipv4 == octets
                && approval.scope_version == self.stage5.scope_version
        }) {
            self.notices.push(format!(
                "Accord R20 #{} déjà en attente pour {}.",
                existing.approval_id, ipv4
            ));
            return Ok(self.projection());
        }
        let now = self.now_utc()?;
        let approval_id = self.next_r20_approval_id.max(1);
        self.next_r20_approval_id = approval_id
            .checked_add(1)
            .ok_or(OrchestratorError::Workflow("R20_APPROVAL_ID_EXHAUSTED"))?;
        self.r20_approvals.push(R20ApprovalRecord {
            approval_id,
            target_ipv4: octets,
            scope_version: self.stage5.scope_version,
            created_at_utc_s: now,
            consumed_at_utc_s: None,
        });
        self.notices.push(format!(
            "Accord R20 #{approval_id} créé pour {} : aucune sonde émise avant exécution.",
            ipv4
        ));
        Ok(self.projection())
    }

    pub(super) fn consume_r20_approval(
        &mut self,
        approval_id: u64,
    ) -> Result<(R20ApprovalRecord, aak_core::TargetEntry, u16), OrchestratorError> {
        self.auditor()?;
        self.ensure_r20_phase()?;
        self.ensure_network_plan_current()?;
        if self.config.network_mode != NetworkMode::Real {
            return Err(OrchestratorError::Workflow("NETWORK_REAL_REQUIRED"));
        }
        let approval_index = self
            .r20_approvals
            .iter()
            .position(|approval| approval.approval_id == approval_id)
            .ok_or(OrchestratorError::Workflow("R20_APPROVAL_UNKNOWN"))?;
        let record = self.r20_approvals[approval_index];
        if record.consumed_at_utc_s.is_some() {
            return Err(OrchestratorError::Workflow("R20_APPROVAL_CONSUMED"));
        }
        if record.scope_version != self.stage5.scope_version {
            return Err(OrchestratorError::Workflow("R20_APPROVAL_STALE"));
        }
        let octets = record.target_ipv4;
        let target_index = self.r20_target_index(octets)?;
        let entry = self
            .targets
            .entries()
            .get(target_index)
            .ok_or(OrchestratorError::Workflow("TARGET_NOT_DECLARED"))?
            .clone();
        let identity = self.real_network.read_local_network_context()?;
        self.ensure_network_target_slots(identity)?;
        let slot = *self
            .target_slots
            .get(target_index)
            .ok_or(OrchestratorError::Workflow("NETWORK_TARGET_SLOT_MISSING"))?;
        let now = self.now_utc()?;
        self.r20_approvals[approval_index].consumed_at_utc_s = Some(now);
        if let Err(error) = self.persist_snapshot() {
            self.r20_approvals[approval_index].consumed_at_utc_s = None;
            return Err(error);
        }
        Ok((record, entry, slot))
    }

    /// Consumes one R20 approval before emitting its single target-bound probe.
    pub(super) fn execute_r20_probe(
        &mut self,
        approval_id: u64,
    ) -> Result<UiProjection, OrchestratorError> {
        let (record, entry, slot) = self.consume_r20_approval(approval_id)?;
        let octets = record.target_ipv4;
        let ipv4 = std::net::Ipv4Addr::from(octets);
        let mut asset_bytes = [0u8; 16];
        asset_bytes[..4].copy_from_slice(&entry.ipv4);
        if let Some(mac) = entry.mac {
            asset_bytes[4..10].copy_from_slice(&mac);
        }
        let scope = NetworkScope {
            interface: "declared-scope".into(),
            authorized_cidrs: self.stage5.declared_cidrs(),
            scope_version: self.stage5.scope_version,
        };
        let target = NetworkTarget {
            asset_id: AssetId(asset_bytes),
            ipv4: entry.ipv4,
            port: None,
            protocol: aak_ports::ServiceProtocol::Udp,
            database_protocol: None,
            hostname: None,
        };
        let approval = NetworkProbeApproval {
            approval_id,
            audit_id: self.config.audit_id,
            scope_version: self.stage5.scope_version,
            target_ipv4: octets,
            allow_identity_probe: true,
            allow_resolver_probe: false,
            allow_segmentation_probe: false,
        };
        let control =
            NetControlId::new(20).ok_or(OrchestratorError::Workflow("INVALID_NET_CONTROL"))?;
        let budget = ExecutionBudget {
            timeout_ms: 5_000,
            max_output_bytes: 65_536,
        };
        let cancel = self.cancel.clone();
        let evidence = self.real_network.execute_network_control_evidence_on(
            &scope,
            &target,
            control,
            Some(&approval),
            budget,
            &cancel,
        )?;
        self.record_network_finding(target.asset_id, control, &evidence.output);
        if !evidence.raw.is_empty() {
            self.store.persist_network_evidence(
                self.config.audit_id,
                target.asset_id,
                control,
                evidence.output.origin,
                &evidence.raw,
            )?;
        }
        let bit = 1_u32 << 19;
        let slot_index = usize::from(slot);
        *self
            .network_soa
            .r_applicable_mask
            .get_mut(slot_index)
            .ok_or(OrchestratorError::Workflow("NETWORK_TARGET_SLOT_INVALID"))? |= bit;
        if counts_as_covered(evidence.output.quality) {
            if let Some(mask) = self.network_soa.r_covered_mask.get_mut(slot_index) {
                *mask |= bit;
            }
        }
        self.notices.push(format!(
            "Accord R20 #{approval_id} consommé pour {} : relecture bornée, aucune réponse ne vaut pas conformité.",
            ipv4
        ));
        Ok(self.projection())
    }

    pub(super) fn close_network_partial(&mut self) -> Result<UiProjection, OrchestratorError> {
        let actor = self.auditor()?;
        if self.phase != MissionPhase::Network {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        self.ensure_network_plan_current()?;
        self.network_pass = NetworkPassState::Completed;
        self.finish_network_real(actor, true)
    }
    fn finish_network_real(
        &mut self,
        actor: AuthorityContext,
        partial: bool,
    ) -> Result<UiProjection, OrchestratorError> {
        let integrity_ok = self
            .store
            .poll_key_a_status()
            .map(|status| status.integrity_verified)
            .unwrap_or(false);
        let version_current = self.header.scope_version == self.stage5.scope_version;
        self.stage6_artifacts
            .confirm_closure(actor, 0, 0, integrity_ok, version_current)?;
        let profile_resolved = self
            .policy_u64(PolicyParamId::OpenNetworkCoverageProfileO09)
            .is_ok();
        self.stage6_artifacts.compute_coverage(profile_resolved)?;
        let entries = self.targets.len();
        let (done, total) = self.network_progress();
        let (origin_label, evidence_origin) = match self.config.network_mode {
            NetworkMode::Real => ("REAL", EvidenceOrigin::Real),
            NetworkMode::Simulated => (
                "SIMULATED",
                EvidenceOrigin::Simulated {
                    hypothesis_id: aak_adapters_sim::HYP_LOT_B_SIM,
                },
            ),
        };
        let rows = aak_core::classify_targets(
            &self.targets,
            &self.observed_peers,
            &self.excluded_addresses,
        );
        let mut counts = [0_u32; 7];
        for row in &rows {
            let index = row.status as usize;
            if index < counts.len() {
                counts[index] += 1;
            }
        }
        for entry in self.targets.entries() {
            let Some(row) = rows.iter().find(|row| row.ipv4 == entry.ipv4) else {
                continue;
            };
            let json = format!(
                "{{\"schema\":\"AAK-R19-V1\",\"ipv4\":\"{}\",\"declared_mac\":\"{}\",\"observed_mac\":\"{}\",\"status\":\"{}\"}}\n",
                std::net::Ipv4Addr::from(entry.ipv4),
                entry.mac.map(aak_ports::format_mac_address).unwrap_or_default(),
                row.mac.map(aak_ports::format_mac_address).unwrap_or_default(),
                r19_label(row.status)
            );
            let mut bytes = [0u8; 16];
            bytes[..4].copy_from_slice(&entry.ipv4);
            if let Some(mac) = entry.mac {
                bytes[4..10].copy_from_slice(&mac);
            }
            self.store.persist_network_evidence(
                self.config.audit_id,
                AssetId(bytes),
                NetControlId::new(19).ok_or(OrchestratorError::Workflow("INVALID_NET_CONTROL"))?,
                evidence_origin,
                json.as_bytes(),
            )?;
        }
        if !self.target_slots.is_empty() {
            let bit = 1_u32 << 18;
            for slot in &self.target_slots {
                let index = usize::from(*slot);
                *self
                    .network_soa
                    .r_applicable_mask
                    .get_mut(index)
                    .ok_or(OrchestratorError::Workflow("NETWORK_TARGET_SLOT_INVALID"))? |= bit;
                // R19 is an informational local classification; it is applicable but is not
                // counted as covered without an independent observation.
            }
        }
        let cache_partial = !self.targets.is_empty() && self.observed_peers.is_empty();
        let report = format!(
            "{{\"schema\":\"AAK-NETWORK-REPORT-V1\",\"assets\":{},\"targets\":{},\"passes\":{},\"completed_pairs\":{},\"total_pairs\":{},\"partial\":{},\"reserve\":\"{}\",\"origin\":\"{}\",\"informative\":[\"R18\",\"R19\"],\"r19\":{{\"confirmed\":{},\"conflict\":{},\"to_qualify\":{},\"observed_confirmed\":{},\"to_identify\":{},\"excluded\":{}}},\"r19_reserve\":\"{}\"}}\n",
            self.network_soa.count,
            entries,
            self.network_pass_index,
            done,
            total,
            partial,
            if partial { "NETWORK_COVERAGE_PARTIAL" } else { "NONE" },
            origin_label,
            counts[1],
            counts[2],
            counts[3],
            counts[4],
            counts[5],
            counts[6],
            if cache_partial { "R19_CACHE_PARTIAL" } else { "NONE" }
        );
        self.write_verified_summary(&self.summary_name("network_report"), &report)?;
        self.stage6_artifacts
            .record_verified_intermediate_report()?;
        self.stage6_artifacts.request_host_preparation(actor, 0)?;
        self.advance_phase(MissionTransitionEvent::NetworkCompleted)?;
        if partial {
            self.notices.push(
                "Phase réseau clôturée en couverture partielle : réserve NETWORK_COVERAGE_PARTIAL."
                    .into(),
            );
        } else {
            self.notices
                .push("Phase réseau clôturée ; couverture réseau consignée séparément.".into());
        }
        Ok(self.projection())
    }
    #[cfg(feature = "test-harness")]
    pub(super) fn run_network(&mut self) -> Result<UiProjection, OrchestratorError> {
        let actor = self.auditor()?;
        if self.phase != MissionPhase::Network {
            return Err(OrchestratorError::Workflow("STAGE6_NOT_CURRENT_PHASE"));
        }
        self.ensure_network_plan_current()?;
        if self.network_soa.count > 0 {
            return Err(OrchestratorError::Workflow("NETWORK_ALREADY_STARTED"));
        }
        let key_status = self.store.poll_key_a_status()?;
        if self.network.network_refused {
            return Err(OrchestratorError::Workflow("NETWORK_LAUNCH_GUARD_FAILED"));
        }
        let identity = self.network.read_local_network_context()?;
        let scope_guard = ScopeGuard {
            private_network: self.network.private_network,
            authorized_org: self.network.authorized_org,
            unambiguous_interface: self.network.unambiguous_network
                && !self.network.network_refused,
            scope_current: self.header.scope_version == self.stage5.scope_version
                && self.header.scope_version.0 > 0,
        };
        scope_guard.authorize().map_err(OrchestratorError::Stage6)?;
        let guards = NetworkLaunchGuards {
            access_valid: true,
            key_present: key_status.integrity_verified,
            integrity_ok: key_status.integrity_verified,
            private_network: self.network.private_network,
            authorized_org: self.network.authorized_org,
            unambiguous_not_shared: self.network.unambiguous_network
                && !self.network.network_refused,
            scope_current: self.header.scope_version == self.stage5.scope_version
                && self.header.scope_version.0 > 0,
            context_current: true,
            journal_confirmed: self.store.pending_unknown_intent().is_none(),
            approval_current: self.network_plan_approved,
            budgets_defined: self
                .policy_u64(PolicyParamId::CollectorExecutionBudgets)
                .is_ok(),
            capability_available: self.config.environment == EnvironmentMode::Test,
            no_unknown_write: self.store.pending_unknown_intent().is_none()
                && self.stage8.view().pending_uncertainty.is_none(),
        };
        if !guards.all_satisfied() {
            return Err(OrchestratorError::Workflow("NETWORK_LAUNCH_GUARD_FAILED"));
        }
        let Some(slot) = self.network_soa.push_asset(
            self.config.asset_id,
            identity.hostname_hash,
            aak_core::AssetLinkStatus::LinkedPhysical,
        ) else {
            return Err(OrchestratorError::Workflow("NETWORK_CAPACITY"));
        };
        self.network_soa
            .assign_nom_pc_v1(slot, "PC-01")
            .map_err(OrchestratorError::Stage6)?;
        let budget = ExecutionBudget {
            timeout_ms: 5_000,
            max_output_bytes: 65_536,
        };
        let cancel = self.cancel.clone();
        let discovery_ops = [
            NetDiscoveryOp::Net02NeighborCache,
            NetDiscoveryOp::Net03SubnetSweep,
            NetDiscoveryOp::Net04LocalNameResolution,
            NetDiscoveryOp::Net05MulticastNameQuery,
            NetDiscoveryOp::Net06GatewayObservation,
            NetDiscoveryOp::Net07PassiveBroadcastListen,
            NetDiscoveryOp::Net08ServiceEnrichment,
        ];
        let discovery_plan = DiscoveryPlan {
            ops: &discovery_ops,
            approved: self.network_plan_approved,
        };
        discovery_plan
            .validate()
            .map_err(OrchestratorError::Stage6)?;
        for op in discovery_ops {
            self.network.execute_discovery_step(op, budget, &cancel)?;
        }

        let mut control_plan = NetworkControlPlan::new();
        for index in 1..=24u8 {
            if index == 20 {
                // R20 requires its own approval; it is not bundled with discovery/controls.
                continue;
            }
            let control = NetControlId::new(index)
                .ok_or(OrchestratorError::Workflow("INVALID_NET_CONTROL"))?;
            control_plan.enable(control);
        }
        control_plan.validate().map_err(OrchestratorError::Stage6)?;
        for (index, enabled) in control_plan.controls.iter().enumerate() {
            if !enabled {
                continue;
            }
            let control = NetControlId::new(u8::try_from(index + 1).unwrap_or(24))
                .ok_or(OrchestratorError::Workflow("INVALID_NET_CONTROL"))?;
            self.network
                .execute_network_control(control, budget, &cancel)?;
        }
        let integrity_ok = self
            .store
            .poll_key_a_status()
            .map(|status| status.integrity_verified)
            .unwrap_or(false);
        let version_current = self.header.scope_version == self.stage5.scope_version;
        self.stage6_artifacts
            .confirm_closure(actor, 0, 0, integrity_ok, version_current)?;
        let profile_resolved = self
            .policy_u64(PolicyParamId::OpenNetworkCoverageProfileO09)
            .is_ok();
        self.stage6_artifacts.compute_coverage(profile_resolved)?;
        let report = format!(
            "{{\"schema\":\"AAK-NETWORK-REPORT-V1\",\"assets\":{},\"discovery_ops\":7,\"controls\":{},\"r20_skipped\":true,\"origin\":\"{}\"}}\n",
            self.network_soa.count,
            control_plan.count(),
            if self.config.environment == EnvironmentMode::Test {
                "SIMULATED"
            } else {
                "REAL"
            }
        );
        self.write_verified_summary(&self.summary_name("network_report"), &report)?;
        self.stage6_artifacts
            .record_verified_intermediate_report()?;
        self.stage6_artifacts.request_host_preparation(actor, 0)?;
        self.advance_phase(MissionTransitionEvent::NetworkCompleted)?;
        self.notices
            .push("Phase réseau clôturée ; couverture réseau consignée séparément.".into());
        Ok(self.projection())
    }
}

#[cfg(test)]
mod quality_tests {
    use super::*;

    #[test]
    fn only_valid_network_observations_count_as_covered() {
        assert!(counts_as_covered(DataQuality::Valid));
        assert!(!counts_as_covered(DataQuality::Partial));
        assert!(!counts_as_covered(DataQuality::Unknown));
    }

    fn r13_evidence(code: u32, quality: DataQuality) -> aak_ports::NetworkEvidence {
        aak_ports::NetworkEvidence {
            output: aak_ports::BoundedCollectorOutput {
                evidence_ref: aak_ports::EvidenceRef {
                    sha256: [0; 32],
                    revision: 0,
                    len_kb: 0,
                    origin_tag: aak_ports::OriginTag::Real,
                    kind: aak_ports::ArtifactKind::NetworkEvidence,
                },
                support: aak_ports::CapabilitySupport::ImplementedUntested,
                quality,
                origin: aak_ports::EvidenceOrigin::Real,
                observation_code: code,
            },
            raw: Vec::new(),
        }
    }

    #[test]
    fn r13_certificate_date_is_promoted_only_with_anchored_time() {
        let mut anchored = r13_evidence(3, DataQuality::Partial);
        apply_r13_time_policy(
            &mut anchored,
            Some(aak_ports::TimeConfidence::LocalAnchored),
        );
        assert_eq!(anchored.output.quality, DataQuality::Valid);
        assert_eq!(anchored.output.observation_code, 0);

        let mut uncertain = r13_evidence(3, DataQuality::Partial);
        apply_r13_time_policy(&mut uncertain, Some(aak_ports::TimeConfidence::Uncertain));
        assert_eq!(uncertain.output.quality, DataQuality::Partial);
        assert_eq!(uncertain.output.observation_code, 3);

        let mut unrelated = r13_evidence(2, DataQuality::Partial);
        apply_r13_time_policy(
            &mut unrelated,
            Some(aak_ports::TimeConfidence::LocalAnchored),
        );
        assert_eq!(unrelated.output.quality, DataQuality::Partial);
        assert_eq!(unrelated.output.observation_code, 2);
    }
}
