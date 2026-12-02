//! Host baseline, `H26` declaration, `H04-A` update check, and helpers.

use super::*;

impl MissionOrchestrator {
    /// Records the attributed H26 restore-test declaration before the baseline closes.
    ///
    /// The declaration is stored on `Clé A` with readback and remains declarative: it does not
    /// launch a restore, does not produce a compliance verdict, and is not counted in `TEST`.
    pub(super) fn submit_h26_declaration(
        &mut self,
        input: H26DeclarationInput,
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.phase != MissionPhase::Hosts {
            return Err(OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE"));
        }
        if self.host_sessions.active().is_some() {
            return Err(OrchestratorError::Workflow(
                "H26_DECLARATION_BASELINE_STARTED",
            ));
        }
        let slot = self.ensure_host_for_stage7()?;
        if self.h26_declarations[slot as usize].is_some() {
            return Err(OrchestratorError::Workflow(
                "H26_DECLARATION_ALREADY_RECORDED",
            ));
        }
        let host_asset = self
            .host_sessions
            .session(slot)
            .map_or(self.config.asset_id, |session| session.asset_id);
        input.validate().map_err(OrchestratorError::Workflow)?;
        let (declared_at_utc_s, time_confidence) = match self.time.observe_qualified_time() {
            Ok(timestamp) if timestamp.is_usable() => (
                timestamp.utc_seconds,
                match timestamp.confidence {
                    aak_ports::TimeConfidence::LocalAnchored
                    | aak_ports::TimeConfidence::AuthenticatedHardware => 1,
                    aak_ports::TimeConfidence::LabSystemClock => 2,
                    aak_ports::TimeConfidence::Uncertain
                    | aak_ports::TimeConfidence::Unavailable => 3,
                },
            ),
            Ok(_) | Err(_) => (0, 3),
        };
        let declaration = H26Declaration::from_input(
            &input,
            host_asset.0,
            self.stage5.credential_epoch.0,
            self.auth_revision.0,
            declared_at_utc_s,
            time_confidence,
        )
        .map_err(OrchestratorError::Workflow)?;
        let body = declaration
            .to_canonical_json()
            .map_err(OrchestratorError::Workflow)?;
        let reference = self
            .store
            .persist_declaration(self.config.audit_id, host_asset, &body)?;
        self.h26_declarations[slot as usize] = Some((declaration.clone(), reference));
        self.h26_declaration = Some((declaration, reference));
        self.notices.push(
            "Déclaration H26 enregistrée (DECLARATIF_SANS_VERDICT) ; aucune restauration lancée."
                .into(),
        );
        Ok(self.projection())
    }
    fn refresh_lifecycle_finding(&mut self) {
        self.lifecycle_finding = None;
        if self.support_status != SupportStatus::SupportEnded {
            return;
        }
        let Some(update) = self.update_check.as_ref() else {
            return;
        };
        self.lifecycle_finding = match update.status {
            aak_collectors_real::UpdateCheckStatus::UpdatesAvailable => {
                Some(LifecycleFinding::SupportEndedUpgradeAvailable)
            }
            aak_collectors_real::UpdateCheckStatus::NoUpdatesFound => {
                Some(LifecycleFinding::SupportEndedNoUpgradePath)
            }
            _ => None,
        };
    }
    pub(super) fn stage7_check_updates(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.phase != MissionPhase::Hosts {
            return Err(OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE"));
        }
        let slot = self.ensure_host_for_stage7()?;
        if self.update_checks[slot as usize].is_some() {
            return Err(OrchestratorError::Workflow(
                "UPDATE_CHECK_ALREADY_PERFORMED",
            ));
        }
        let host_asset = self
            .host_sessions
            .session(slot)
            .map_or(self.config.asset_id, |session| session.asset_id);
        self.ensure_key_a_space(1_048_576)?;
        let cancel = self.cancel.clone();
        let check = self
            .real_host
            .check_update_availability(UPDATE_CHECK_BUDGET, &cancel)?;
        if !check.raw.is_empty() {
            let _ = self.store.persist_evidence(
                self.config.audit_id,
                host_asset,
                HostControlId::H04,
                EvidenceOrigin::Real,
                &check.raw,
            )?;
        }
        self.notices.push(format!(
            "M01 H04-A : {} · {} mise(s) à jour · source {}.",
            check.status.label(),
            check.count(),
            check.source
        ));
        self.update_checks[slot as usize] = Some(check.clone());
        self.update_check = Some(check);
        self.refresh_lifecycle_finding();
        Ok(self.projection())
    }
    fn target_host_slot(&self) -> Option<u16> {
        self.host_sessions.active().or_else(|| {
            self.host_sessions
                .sessions()
                .iter()
                .find(|session| {
                    self.host_sessions.state(session.slot) == Some(HostSessionState::Included)
                })
                .map(|session| session.slot)
        })
    }

    fn ensure_host_for_stage7(&mut self) -> Result<u16, OrchestratorError> {
        if let Some(slot) = self.target_host_slot() {
            return Ok(slot);
        }
        let now = self.now_utc()?;
        let slot = self.host_sessions.include_host(
            &mut self.host_soa,
            self.config.asset_id,
            "Poste local",
            now,
        )?;
        self.h26_declarations.push(None);
        self.update_checks.push(None);
        self.baseline_deliverables.push(None);
        Ok(slot)
    }

    pub(super) fn stage7_include_host(
        &mut self,
        asset_id: [u8; 16],
        display_name: &str,
        hostname: &str,
        hardware_id: &str,
    ) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.phase != MissionPhase::Hosts {
            return Err(OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE"));
        }
        if self.host_sessions.active().is_some() {
            return Err(OrchestratorError::Workflow("BASELINE_ALREADY_STARTED"));
        }
        let now = self.now_utc()?;
        let slot = self.host_sessions.include_host_with_identity(
            &mut self.host_soa,
            AssetId(asset_id),
            display_name,
            hostname,
            hardware_id,
            now,
            false,
        )?;
        self.h26_declarations.push(None);
        self.update_checks.push(None);
        self.baseline_deliverables.push(None);
        self.notices
            .push(format!("Poste inclus dans le périmètre : {display_name}."));
        let _ = slot;
        Ok(self.projection())
    }

    pub(super) fn run_host_baseline(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.phase != MissionPhase::Hosts {
            return Err(OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE"));
        }
        if self.host_sessions.active().is_some() {
            return Err(OrchestratorError::Workflow("BASELINE_ALREADY_STARTED"));
        }
        #[cfg(feature = "test-harness")]
        if self.network.elevation_refused {
            return Err(OrchestratorError::Workflow("ELEVATION_REFUSED"));
        }
        let now = self.now_utc()?;
        let slot = if self.host_sessions.sessions().is_empty() {
            let slot = self.host_sessions.include_host(
                &mut self.host_soa,
                self.config.asset_id,
                "Poste local",
                now,
            )?;
            self.h26_declarations.push(None);
            self.update_checks.push(None);
            self.baseline_deliverables.push(None);
            slot
        } else {
            self.host_sessions
                .sessions()
                .iter()
                .find(|session| {
                    self.host_sessions.state(session.slot) == Some(HostSessionState::Included)
                })
                .map(|session| session.slot)
                .ok_or(OrchestratorError::Workflow("NO_HOST_TO_AUDIT"))?
        };
        if self.config.environment == EnvironmentMode::Production {
            let budget = ExecutionBudget {
                timeout_ms: 5_000,
                max_output_bytes: 65_536,
            };
            let identity = self
                .real_host
                .read_minimal_local_identity(budget)
                .map_err(OrchestratorError::Port)?;
            let session = self
                .host_sessions
                .session(slot)
                .ok_or(OrchestratorError::Workflow("HOST_UNKNOWN"))?;
            if aak_collectors_real::stable_hash64(&session.hostname) != identity.hostname_hash
                || aak_collectors_real::stable_hash64(&session.hardware_id)
                    != identity.hardware_id_hash
            {
                return Err(OrchestratorError::Workflow("HOST_IDENTITY_MISMATCH"));
            }
            self.host_sessions
                .mark_identity_verified(slot)
                .map_err(OrchestratorError::Stage7)?;
        }
        self.host_sessions.open_baseline(slot)?;
        self.host_slot = Some(slot);
        let host_asset = self
            .host_sessions
            .session(slot)
            .map_or(self.config.asset_id, |session| session.asset_id);
        let use_real = match self.config.collector_mode {
            CollectorMode::Simulated => false,
            CollectorMode::Real => true,
            CollectorMode::Auto => detect_target_os() == self.config.target_os,
        };
        let budget = ExecutionBudget {
            timeout_ms: 5_000,
            max_output_bytes: 65_536,
        };
        let cancel = self.cancel.clone();
        let mut module = HostModule::from_control(HostControlId::H01);
        let mut module_started_ms = self.time.monotonic_ms();
        let mut module_bytes = 0u64;
        for index in 0..26u8 {
            self.supervisor_checkpoint()?;
            let control = HostControlId::from_index(index)
                .ok_or(OrchestratorError::Workflow("INVALID_HOST_CONTROL"))?;
            let control_module = HostModule::from_control(control);
            if control_module != module {
                module = control_module;
                module_started_ms = self.time.monotonic_ms();
                module_bytes = 0;
            }
            let module_budget_exceeded = module_budget_exceeded(
                self.time.monotonic_ms().saturating_sub(module_started_ms),
                module_bytes,
            );
            // V1 limitée: H01..H09 are real, H10..H26 keep the identified TEST double. V1
            // complète (PRODUCTION): H10..H26 use the real collector or its declared status,
            // never a simulated result.
            let use_real_control =
                use_real && (index < 9 || self.config.environment == EnvironmentMode::Production);
            let output = if module_budget_exceeded {
                unavailable_output(collector_reason_codes::PROBE_BUDGET_EXCEEDED)
            } else if control == HostControlId::H26
                && self.config.environment == EnvironmentMode::Production
            {
                declaration_output(self.h26_declarations[slot as usize].as_ref())
            } else if use_real_control {
                match self
                    .real_host
                    .collect_host_control_raw(control, false, budget, &cancel)
                {
                    Ok(raw) => {
                        let evidence_ref = if raw.raw.is_empty() {
                            unavailable_output(1).evidence_ref
                        } else {
                            self.store.persist_evidence(
                                self.config.audit_id,
                                host_asset,
                                control,
                                raw.origin,
                                &raw.raw,
                            )?
                        };
                        BoundedCollectorOutput {
                            evidence_ref,
                            support: raw.support,
                            quality: raw.quality,
                            origin: raw.origin,
                            observation_code: raw.observation_code,
                        }
                    }
                    Err(PortError::CapabilityUnavailable(reason_code)) => {
                        unavailable_output(reason_code)
                    }
                    Err(PortError::BudgetExceeded) => {
                        unavailable_output(collector_reason_codes::PROBE_BUDGET_EXCEEDED)
                    }
                    Err(error) => return Err(OrchestratorError::Port(error)),
                }
            } else {
                #[cfg(feature = "test-harness")]
                {
                    self.network
                        .collect_host_control(control, false, budget, &cancel)?
                }
                #[cfg(not(feature = "test-harness"))]
                {
                    let _ = (control, budget, &cancel);
                    unavailable_output(collector_reason_codes::UNSUPPORTED_CONTROL)
                }
            };
            module_bytes = module_bytes
                .saturating_add(u64::from(output.evidence_ref.len_kb).saturating_mul(1024));
            let finding = self
                .rules
                .evaluate_host_control(control, self.config.target_os, &output);
            self.host_soa.record_baseline_control(
                slot,
                control,
                output.support,
                output.quality,
                output.origin,
                finding,
            )?;
            let start = self.records.len();
            self.host_sessions.note_control_record(slot, start)?;
            self.records.push(ControlRecord {
                asset_id: host_asset,
                run_id: self.run_id,
                control,
                support: output.support,
                quality: output.quality,
                observation_code: output.observation_code,
                evidence_ref: output.evidence_ref,
                origin: output.origin,
            });
        }
        self.support_status = self
            .records
            .iter()
            .filter(|record| record.asset_id == host_asset)
            .find(|record| record.control == HostControlId::H02)
            .map_or(SupportStatus::Unknown, |record| {
                SupportStatus::from_code(record.observation_code)
            });
        self.refresh_lifecycle_finding();
        for module in 0..8u8 {
            self.host_soa.mark_module_disposition(slot, module)?;
        }
        let (record_start, record_len) = self
            .host_sessions
            .record_span(slot)
            .ok_or(OrchestratorError::Workflow("HOST_RECORD_SPAN_MISMATCH"))?;
        if record_len != 26
            || usize::from(record_start) + usize::from(record_len) != self.records.len()
        {
            return Err(OrchestratorError::Workflow("HOST_RECORD_SPAN_MISMATCH"));
        }
        self.ensure_key_a_space(65_536)?;
        let key_a_status = self.store.poll_key_a_status()?;
        let deliverable = write_and_verify_deliverable(
            &self.config.key_a_dir,
            key_a_status,
            self.config.environment,
            self.config.audit_id,
            host_asset,
            now,
            {
                let (start, len) = self.host_sessions.record_span(slot).unwrap_or((0, 0));
                let start = usize::from(start);
                &self.records[start..start + usize::from(len)]
            },
        )?;
        self.baseline_deliverables[slot as usize] = Some(deliverable);
        self.baseline_deliverable = Some(deliverable);
        self.host_sessions
            .close_baseline(&mut self.host_soa, slot, 0, false, true)?;
        self.host_sessions.begin_modules(slot)?;
        let _status = self
            .host_sessions
            .finish_host(&self.host_soa, slot, false, false, now)?;
        let coverage = compute_global_host_coverage(&self.host_soa);
        let all_closed = self.host_sessions.sessions().iter().all(|session| {
            self.host_sessions.state(session.slot) == Some(HostSessionState::Closed)
        });
        if all_closed {
            self.advance_phase(MissionTransitionEvent::HostsCompleted)?;
        } else {
            self.notices
                .push("Poste terminé. Sélectionnez le poste suivant à auditer.".into());
        }
        self.notices.push(if coverage.threshold_met {
            format!(
                "Baseline poste close : couverture {}/{} (seuil 70 % atteint).",
                coverage.numerator, coverage.denominator
            )
        } else {
            format!(
                "Baseline poste close : couverture {}/{} sous le seuil 70 % — rapport en vue de progression uniquement.",
                coverage.numerator, coverage.denominator
            )
        });
        Ok(self.projection())
    }
}

fn declaration_output(
    declaration: Option<&(H26Declaration, ArtifactRef)>,
) -> BoundedCollectorOutput {
    match declaration {
        Some((_, reference)) => BoundedCollectorOutput {
            evidence_ref: *reference,
            support: CapabilitySupport::Declared,
            quality: DataQuality::Valid,
            origin: EvidenceOrigin::Real,
            observation_code: 1,
        },
        None => BoundedCollectorOutput {
            evidence_ref: ArtifactRef {
                sha256: [0u8; 32],
                revision: 0,
                len_kb: 0,
                origin_tag: OriginTag::Real,
                kind: ArtifactKind::Declaration,
            },
            support: CapabilitySupport::Declared,
            quality: DataQuality::Unknown,
            origin: EvidenceOrigin::Real,
            observation_code: 0,
        },
    }
}
pub(super) fn module_budget_exceeded(elapsed_ms: u64, bytes: u64) -> bool {
    elapsed_ms >= MODULE_BUDGET_MS || bytes >= MODULE_BUDGET_BYTES
}
fn unavailable_output(reason_code: u16) -> BoundedCollectorOutput {
    BoundedCollectorOutput {
        evidence_ref: ArtifactRef {
            sha256: [0u8; 32],
            revision: 0,
            len_kb: 0,
            origin_tag: OriginTag::Real,
            kind: ArtifactKind::HostEvidence,
        },
        support: CapabilitySupport::Unavailable { reason_code },
        quality: DataQuality::Unknown,
        origin: EvidenceOrigin::Real,
        observation_code: 0,
    }
}
