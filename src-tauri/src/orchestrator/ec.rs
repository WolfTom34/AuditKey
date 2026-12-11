//! `EC` proposal, single-use approval, execution, and rollback.

use super::*;

impl MissionOrchestrator {
    /// Refuses EC mutations once the report candidate is submitted or validated.
    ///
    /// In the Report phase, EC remains possible while the report is still being drafted or
    /// after a Director revision request. The moment the candidate is frozen for Director
    /// validation, host changes would invalidate the validated digest and are refused.
    fn ensure_ec_report_not_frozen(&self) -> Result<(), OrchestratorError> {
        if self.phase == MissionPhase::Hosts {
            return Ok(());
        }
        if self.phase != MissionPhase::Report {
            return Err(OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE"));
        }
        match self.stage8.view().report_state {
            ReportState::NotPrepared | ReportState::ReviewRequired | ReportState::DraftReady => {
                Ok(())
            }
            ReportState::AwaitingDirectorValidation | ReportState::Validated => {
                Err(OrchestratorError::Workflow("EC_REPORT_FROZEN"))
            }
        }
    }

    fn current_host_slot(&self) -> Option<u16> {
        self.host_sessions.active().or(self.host_slot)
    }

    pub(super) fn propose_ec(
        &mut self,
        remediation: u8,
        profile: Option<&str>,
        sid: Option<&str>,
        rule_name: Option<&str>,
        typed_target: Option<&crate::snapshot::EcTargetDto>,
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        self.ensure_ec_report_not_frozen()?;
        if self
            .ec_proposal
            .as_ref()
            .is_some_and(|proposal| proposal.applied)
        {
            return Err(OrchestratorError::Workflow(
                "EC_ROLLBACK_REQUIRED_BEFORE_NEW_PROPOSAL",
            ));
        }
        let Some(slot) = self.current_host_slot() else {
            return Err(OrchestratorError::Workflow("EC_BASELINE_NOT_CLOSED"));
        };
        if self.host_soa.baseline_state[usize::from(slot)]
            != aak_core::BaselineStatus::ClosedVerified
        {
            return Err(OrchestratorError::Workflow("EC_BASELINE_NOT_CLOSED"));
        }
        let remediation = aak_ports::EcRemediationId::try_from(remediation)
            .map_err(|_| OrchestratorError::Workflow("EC_NOT_EXECUTABLE"))?;
        if self.config.target_os == aak_ports::TargetOs::Windows
            && self.config.collector_mode == CollectorMode::Real
            && !super::projection::is_elevated()
        {
            return Err(OrchestratorError::Workflow("EC_ELEVATION_REQUIRED"));
        }
        let support = self
            .ec_backend
            .remediation_support(remediation, self.config.target_os);
        if !matches!(
            support,
            CapabilitySupport::AvailableVerified
                | CapabilitySupport::ImplementedUntested
                | CapabilitySupport::SimulatedTestOnly
        ) {
            return Err(OrchestratorError::Workflow("EC_NOT_EXECUTABLE"));
        }
        let target = if let Some(dto) = typed_target {
            if dto.kind == 19 {
                if !remediation.accepts_target_kind(19) {
                    return Err(OrchestratorError::Workflow("EC_INVALID_TARGET"));
                }
                let target_ref = dto
                    .target_ref
                    .clone()
                    .ok_or(OrchestratorError::Workflow("EC_BACKUP_REF_REQUIRED"))?;
                let target_path = super::ec_backup_targets::resolve(
                    self.config.root_dir(),
                    &target_ref,
                    self.config.target_os,
                )?;
                aak_ports::EcTargetParams::BackupJob {
                    target_ref,
                    target_path,
                }
            } else if dto.kind == 10 || dto.kind == 20 {
                if !remediation.accepts_target_kind(dto.kind) {
                    return Err(OrchestratorError::Workflow("EC_INVALID_TARGET"));
                }
                let package_ref = dto
                    .package_ref
                    .clone()
                    .ok_or(OrchestratorError::Workflow("EC_PACKAGE_REF_REQUIRED"))?;
                let kind = if dto.kind == 10 {
                    super::ec_packages::EcPackageKind::Update
                } else {
                    super::ec_packages::EcPackageKind::Av
                };
                let resolved = super::ec_packages::resolve(
                    self.config.root_dir(),
                    &package_ref,
                    self.config.target_os,
                    kind,
                )?;
                if dto.kind == 10 {
                    aak_ports::EcTargetParams::UpdatePackage {
                        package_ref,
                        package_path: resolved.package_path,
                        package_sha256: resolved.package_sha256,
                        target_version: resolved.target_version,
                        verify_kind: resolved.verify_kind,
                        verify_value: resolved.verify_value,
                        signer: resolved.signer,
                    }
                } else {
                    aak_ports::EcTargetParams::AvPackage {
                        package_ref,
                        package_path: resolved.package_path,
                        package_sha256: resolved.package_sha256,
                        target_version: resolved.target_version,
                        verify_kind: resolved.verify_kind,
                        verify_value: resolved.verify_value,
                        signer: resolved.signer,
                    }
                }
            } else {
                let target = super::lifecycle::ec_target_from_dto(dto)
                    .ok_or(OrchestratorError::Workflow("EC_INVALID_TARGET"))?;
                if !remediation.accepts_target_kind(target.kind()) {
                    return Err(OrchestratorError::Workflow("EC_INVALID_TARGET"));
                }
                target
            }
        } else {
            let macos = self.config.target_os == aak_ports::TargetOs::MacOs;
            match remediation {
                aak_ports::EcRemediationId::Rem01EnableFirewall => {
                    if macos {
                        aak_ports::EcTargetParams::MacOsFirewall
                    } else {
                        let profile = match profile {
                            Some("DOMAIN") => aak_ports::FirewallProfileId::Domain,
                            Some("PUBLIC") => aak_ports::FirewallProfileId::Public,
                            Some("PRIVATE") | None => aak_ports::FirewallProfileId::Private,
                            Some(_) => {
                                return Err(OrchestratorError::Workflow("EC_INVALID_PROFILE"));
                            }
                        };
                        aak_ports::EcTargetParams::FirewallProfile { profile }
                    }
                }
                aak_ports::EcRemediationId::Rem02EnableRealtimeAv => {
                    aak_ports::EcTargetParams::DefenderRealtime
                }
                aak_ports::EcRemediationId::Rem04DisableGuestAccount => {
                    if macos {
                        aak_ports::EcTargetParams::MacOsGuestAccount
                    } else {
                        let sid = sid.ok_or(OrchestratorError::Workflow("EC_SID_REQUIRED"))?;
                        aak_ports::EcTargetParams::GuestAccount { sid: sid.into() }
                    }
                }
                aak_ports::EcRemediationId::Rem06RestrictInboundRule => {
                    let rule_name =
                        rule_name.ok_or(OrchestratorError::Workflow("EC_RULE_REQUIRED"))?;
                    aak_ports::EcTargetParams::InboundRule {
                        rule_name: rule_name.into(),
                    }
                }
                aak_ports::EcRemediationId::Rem05DisableExposedService => {
                    if macos {
                        aak_ports::EcTargetParams::MacOsRemoteManagement
                    } else {
                        aak_ports::EcTargetParams::RdpDisable
                    }
                }
                aak_ports::EcRemediationId::Rem03SessionLockTimeout => {
                    return Err(OrchestratorError::Workflow("EC_TARGET_REQUIRED"));
                }
                // Every new EC requires the typed target variant: flat legacy parameters
                // cannot carry a package, volume, service, or firmware reference.
                aak_ports::EcRemediationId::Rem07InstallUpdates
                | aak_ports::EcRemediationId::Rem09DiskEncryption
                | aak_ports::EcRemediationId::Rem11LocalAdminAccount
                | aak_ports::EcRemediationId::Rem12SmbShare
                | aak_ports::EcRemediationId::Rem14ExposedService
                | aak_ports::EcRemediationId::Rem16DiscoveryProtocol
                | aak_ports::EcRemediationId::Rem17UpnpHost
                | aak_ports::EcRemediationId::Rem19UsbPolicy
                | aak_ports::EcRemediationId::Rem20BrowserExtension
                | aak_ports::EcRemediationId::Rem21Backup
                | aak_ports::EcRemediationId::Rem22AvInstall => {
                    return Err(OrchestratorError::Workflow("EC_TARGET_REQUIRED"));
                }
            }
        };
        if !target.is_valid() {
            return Err(OrchestratorError::Workflow("EC_INVALID_TARGET"));
        }
        let budget = ec_budget(remediation);
        let (before_digest, before_raw) =
            self.ec_backend
                .read_pre_state(remediation, &target, budget)?;
        if before_raw.is_empty() || before_raw.len() > 4 * 1024 {
            return Err(OrchestratorError::Workflow("EC_PRE_STATE_UNSUPPORTED"));
        }
        self.ec_proposal = Some(EcProposal {
            remediation,
            target,
            before_digest,
            before_raw,
            approval_id: 0,
            approved: false,
            consumed: false,
            applied: false,
            restored_from_snapshot: false,
            policy_conflict_attested: false,
            policy_conflict_source: None,
            policy_conflict_digest: None,
        });
        self.notices
            .push("Proposition EC enregistrée ; approbation explicite requise.".into());
        Ok(self.projection())
    }

    /// Records an explicit no-conflict attestation for the pending EC target.
    ///
    /// The attestation is only a bounded procedural control for offline production: the V1
    /// has no central MDM/GPO feed. It is bound to the exact target digest and must be
    /// captured before approval. Browser policy checks remain automated in their adapter.
    pub(super) fn attest_no_policy_conflict(
        &mut self,
        source_ref: &str,
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        self.ensure_ec_report_not_frozen()?;
        let source = source_ref.trim();
        if source.is_empty() || source.len() > 200 || source.chars().any(char::is_control) {
            return Err(OrchestratorError::Workflow("EC_POLICY_SOURCE_INVALID"));
        }
        let Some(proposal) = self.ec_proposal.as_mut() else {
            return Err(OrchestratorError::Workflow("EC_NO_PROPOSAL"));
        };
        if proposal.approved {
            return Err(OrchestratorError::Workflow("EC_ALREADY_APPROVED"));
        }
        if proposal.consumed {
            return Err(OrchestratorError::Workflow("EC_APPROVAL_CONSUMED"));
        }
        proposal.policy_conflict_attested = true;
        proposal.policy_conflict_source = Some(source.to_owned());
        proposal.policy_conflict_digest = Some(proposal.target.digest());
        self.notices.push(format!(
            "Attestation d'absence de conflit enregistrée (source : {source})."
        ));
        Ok(self.projection())
    }

    pub(super) fn approve_ec(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        self.ensure_ec_report_not_frozen()?;
        let production = self.config.environment == EnvironmentMode::Production;
        let next_id = self.next_action_id;
        let Some(proposal) = self.ec_proposal.as_mut() else {
            return Err(OrchestratorError::Workflow("EC_NO_PROPOSAL"));
        };
        if proposal.approved {
            return Err(OrchestratorError::Workflow("EC_ALREADY_APPROVED"));
        }
        if production
            && proposal.remediation != aak_ports::EcRemediationId::Rem20BrowserExtension
            && !proposal.policy_conflict_attested
        {
            return Err(OrchestratorError::Workflow("EC_POLICY_CONFLICT_UNVERIFIED"));
        }
        let source = proposal.policy_conflict_source.clone();
        proposal.approval_id = u64::from(next_id);
        proposal.approved = true;
        if !proposal.applied {
            proposal.consumed = false;
        }
        self.next_action_id = next_id.saturating_add(1);
        if let Some(source) = source {
            self.notices.push(format!(
                "Approbation EC à usage unique enregistrée (non-conflit : {source})."
            ));
        } else {
            self.notices
                .push("Approbation EC à usage unique enregistrée.".into());
        }
        Ok(self.projection())
    }
    pub(super) fn execute_ec(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        self.ensure_ec_report_not_frozen()?;
        let production = self.config.environment == EnvironmentMode::Production;
        if self.recovery_key_handle.is_some() {
            return Err(OrchestratorError::Workflow("RECOVERY_KEY_PENDING"));
        }
        let Some(proposal) = self.ec_proposal.as_ref() else {
            return Err(OrchestratorError::Workflow("EC_NO_PROPOSAL"));
        };
        if !proposal.approved {
            return Err(OrchestratorError::Workflow(
                if proposal.restored_from_snapshot {
                    "EC_APPROVAL_INVALIDATED_BY_RESTART"
                } else {
                    "EC_NOT_APPROVED"
                },
            ));
        }
        if proposal.consumed {
            return Err(OrchestratorError::Workflow("EC_APPROVAL_CONSUMED"));
        }
        let remediation = proposal.remediation;
        let target = proposal.target.clone();
        let before_digest = proposal.before_digest;
        let approval_id = proposal.approval_id;
        let target_digest = target.digest();
        let policy_conflict_ok = policy_conflict_ok(
            production,
            remediation,
            proposal.policy_conflict_attested,
            proposal.policy_conflict_digest,
            target_digest,
        );
        if !policy_conflict_ok {
            return Err(OrchestratorError::Workflow("EC_POLICY_CONFLICT_UNVERIFIED"));
        }
        let budget = ec_budget(remediation);
        let (fresh_digest, _) = self
            .ec_backend
            .read_pre_state(remediation, &target, budget)?;
        let integrity_ok = self
            .store
            .poll_key_a_status()
            .map(|status| status.integrity_verified)
            .unwrap_or(false);
        let Some(slot) = self.current_host_slot() else {
            return Err(OrchestratorError::Workflow("EC_BASELINE_NOT_CLOSED"));
        };
        let guards = EcAdmissibilityGuards {
            baseline_closed: self.host_soa.baseline_state[usize::from(slot)]
                == aak_core::BaselineStatus::ClosedVerified,
            baseline_persisted: self
                .baseline_deliverables
                .get(slot as usize)
                .is_some_and(Option::is_some),
            // The verified baseline deliverable is the evidence package bound to this host.
            required_evidence_present: self
                .baseline_deliverables
                .get(slot as usize)
                .is_some_and(Option::is_some),
            // `auditor()` at the top of execute_ec already authenticated the session.
            auditor_session_valid: true,
            asset_in_scope: self.host_sessions.session(slot).is_some(),
            integrity_verified: integrity_ok,
            // A qualified adapter declares `AvailableVerified` for this exact action and OS.
            adapter_qualified: matches!(
                self.ec_backend
                    .remediation_support(remediation, self.config.target_os),
                CapabilitySupport::AvailableVerified
            ),
            // V1 executes only on the local host; no remote resource is manipulated.
            local_resource_owned: true,
            // V1 has no central MDM/GPO feed; production requires an explicit bounded
            // attestation (or an automated browser policy check) before execution.
            no_central_policy_conflict: policy_conflict_ok,
            approval_exact_match: approval_id > 0,
            // `proposal.consumed` was checked before building this context.
            approval_unconsumed: true,
            before_state_unchanged: fresh_digest == before_digest,
            // V1 EC execution is synchronous; no worker may be left running.
            workers_quiescent: true,
            no_unknown_write: self.store.pending_unknown_intent().is_none()
                && !self.snapshot_pending_unknown,
        };
        let profile = if self.config.environment == EnvironmentMode::Test {
            EcExecutionProfile::LabUnqualified
        } else {
            EcExecutionProfile::ProductionQualified
        };
        if !guards.is_ec_executable_with_profile(ActionMode::EcExecutable, profile) {
            return Err(OrchestratorError::Workflow("EC_GUARD_REFUSED"));
        }
        let mut approval = SingleUseEcApproval {
            approval_id,
            audit_id: self.config.audit_id,
            asset_id: self.config.asset_id,
            remediation,
            target_digest: target.digest(),
            target_kind: target.kind(),
            before_state_digest: before_digest,
            consumed: false,
        };
        // Consume the single-use approval before any side effect: an executor or readback error
        // must require a new proposal, never a silent retry with the same approval.
        if let Some(proposal) = self.ec_proposal.as_mut() {
            proposal.consumed = true;
        }
        let cancel = self.cancel.clone();
        let evidence = match self.ec_backend.execute_ec_remediation(
            &mut approval,
            &target,
            before_digest,
            budget,
            &cancel,
        ) {
            Ok(evidence) => evidence,
            Err(error @ aak_ports::PortError::CapabilityUnavailable(code))
                if is_pre_effect_refusal(code) =>
            {
                return Err(error.into());
            }
            Err(
                error @ (aak_ports::PortError::KeyAAbsentOrInvalid
                | aak_ports::PortError::KeyBAbsentOrInvalid
                | aak_ports::PortError::PolicyUnresolved(_)
                | aak_ports::PortError::InvalidSecretHandle),
            ) => return Err(error.into()),
            Err(_) => {
                // The effect may have been launched before the failure: never claim a known
                // outcome and never allow a replay. The dispatch intent persists the block.
                self.ec_outcomes.push(EcOutcome {
                    remediation,
                    status: RemediationLifecycleStatus::CommandSucceededAwaitingVerification,
                    verified: false,
                    rolled_back: false,
                    evidence_sha: [0u8; 32],
                });
                return Err(OrchestratorError::ReconciliationRequired);
            }
        };
        if let Some(proposal) = self.ec_proposal.as_mut() {
            proposal.applied = true;
        }
        // Trace the accepted write before independent verification: a readback error must not
        // erase the fact that the executor accepted the side effect.
        self.ec_outcomes.push(EcOutcome {
            remediation,
            status: RemediationLifecycleStatus::CommandSucceededAwaitingVerification,
            verified: false,
            rolled_back: false,
            evidence_sha: evidence.sha256,
        });
        if let Some(secret) = self.ec_backend.take_generated_secret() {
            let handle = self
                .auth
                .slab
                .stage_secret(2, 6, 2, &secret)
                .map_err(OrchestratorError::Port)?;
            self.recovery_key_handle = Some(handle);
            self.recovery_key_staged_at = Some(std::time::Instant::now());
        }
        let verification =
            self.ec_backend
                .verify_remediation_independently(remediation, &target, budget)?;
        let deferred = verification.observation_code == 2;
        let verified = verification.observation_code == 1;
        let status = classify_ec_verification(true, true, verified, deferred);
        if let Some(outcome) = self.ec_outcomes.last_mut() {
            outcome.status = status;
            outcome.verified = verified;
        }
        if let Some(slot) = self.host_slot {
            self.host_soa
                .record_ec_verification_outcome(slot, remediation, status)
                .map_err(OrchestratorError::Stage7)?;
        }
        self.notices.push(if verified {
            "EC exécutée : relecture indépendante confirmée (SUCCESS_VERIFIED).".into()
        } else {
            "EC exécutée : relecture non concluante, aucun succès revendiqué.".into()
        });
        Ok(self.projection())
    }
    pub(super) fn rollback_ec(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        self.ensure_ec_report_not_frozen()?;
        let Some(proposal) = self.ec_proposal.as_ref() else {
            return Err(OrchestratorError::Workflow("EC_NO_PROPOSAL"));
        };
        if !proposal.applied {
            return Err(OrchestratorError::Workflow("EC_NOT_APPLIED"));
        }
        let remediation = proposal.remediation;
        let target = proposal.target.clone();
        let before_raw = proposal.before_raw.clone();
        let budget = ec_budget(remediation);
        let cancel = self.cancel.clone();
        let output = self.ec_backend.rollback_ec_remediation(
            remediation,
            &target,
            &before_raw,
            budget,
            &cancel,
        )?;
        let restored = output.observation_code == 1;
        let status = if restored {
            RemediationLifecycleStatus::RolledBack
        } else {
            RemediationLifecycleStatus::RollbackFailed
        };
        if let Some(slot) = self.host_slot {
            self.host_soa
                .record_ec_verification_outcome(slot, remediation, status)
                .map_err(OrchestratorError::Stage7)?;
        }
        if restored {
            self.ec_proposal = None;
        }
        self.ec_outcomes.push(EcOutcome {
            remediation,
            status,
            verified: restored,
            rolled_back: restored,
            evidence_sha: output.evidence_ref.sha256,
        });
        self.notices.push(if restored {
            "Retour arrière relu et confirmé : ne compte pas comme correction réussie.".into()
        } else {
            "Retour arrière non confirmé (ROLLBACK_FAILED) : le pré-état n'est pas prouvé.".into()
        });
        Ok(self.projection())
    }
}

/// Whether the policy-conflict precondition is satisfied.
///
/// TEST uses the laboratory profile. PRODUCTION accepts browser extensions because their
/// adapter performs the automated policy check, and otherwise requires an attestation bound
/// to the exact target digest.
fn policy_conflict_ok(
    production: bool,
    remediation: aak_ports::EcRemediationId,
    attested: bool,
    attested_digest: Option<[u8; 32]>,
    target_digest: [u8; 32],
) -> bool {
    if !production {
        return true;
    }
    if remediation == aak_ports::EcRemediationId::Rem20BrowserExtension {
        return true;
    }
    attested && attested_digest == Some(target_digest)
}

/// Whether a helper refusal is definitive and occurred before any side effect.
///
/// `140` (helper refused), `142` (timeout) and `145` (approval replay) are deliberately
/// excluded: they may follow an attempt that already ran and require reconciliation.
fn is_pre_effect_refusal(code: u16) -> bool {
    (130..=139).contains(&code)
        || code == 143
        || code == 144
        || code == 146
        || (147..=151).contains(&code)
}

/// Per-class execution budget: installers and encryption need more than 5 seconds.
fn ec_budget(remediation: aak_ports::EcRemediationId) -> ExecutionBudget {
    let timeout_ms = match remediation.risk_class() {
        aak_ports::EcRiskClass::Reversible => 30_000,
        aak_ports::EcRiskClass::Maintenance => 300_000,
        aak_ports::EcRiskClass::Irreversible => 900_000,
    };
    ExecutionBudget {
        timeout_ms,
        max_output_bytes: 65_536,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusal_classification_excludes_unknown_codes() {
        assert!(is_pre_effect_refusal(130));
        assert!(is_pre_effect_refusal(143));
        assert!(is_pre_effect_refusal(144));
        assert!(is_pre_effect_refusal(146));
        assert!(is_pre_effect_refusal(147));
        assert!(is_pre_effect_refusal(151));
        assert!(!is_pre_effect_refusal(140));
        assert!(!is_pre_effect_refusal(142));
        assert!(!is_pre_effect_refusal(145));
    }

    #[test]
    fn policy_conflict_is_fail_closed_in_production() {
        use aak_ports::EcRemediationId::{Rem01EnableFirewall, Rem20BrowserExtension};

        let target = [0x11; 32];
        assert!(policy_conflict_ok(
            false,
            Rem01EnableFirewall,
            false,
            None,
            target
        ));
        assert!(!policy_conflict_ok(
            true,
            Rem01EnableFirewall,
            false,
            None,
            target
        ));
        assert!(!policy_conflict_ok(
            true,
            Rem01EnableFirewall,
            true,
            Some([0x22; 32]),
            target
        ));
        assert!(policy_conflict_ok(
            true,
            Rem01EnableFirewall,
            true,
            Some(target),
            target
        ));
        assert!(policy_conflict_ok(
            true,
            Rem20BrowserExtension,
            false,
            None,
            target
        ));
    }
}
