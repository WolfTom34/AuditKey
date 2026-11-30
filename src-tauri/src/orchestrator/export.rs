//! Export package writing, publication, verified reread, and ephemeral secret.

use super::*;

impl MissionOrchestrator {
    fn write_export_file(
        &self,
        path: &std::path::Path,
        bytes: &[u8],
    ) -> Result<[u8; 32], OrchestratorError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let expected = sha256_digest(bytes);
        if self.read_file_sha256(path)? != expected {
            return Err(OrchestratorError::Port(
                PortError::IntegrityOrStorageFailure,
            ));
        }
        Ok(expected)
    }

    fn write_publication_file(
        &mut self,
        path: &std::path::Path,
        bytes: &[u8],
        publication_intent: u64,
    ) -> Result<[u8; 32], OrchestratorError> {
        match self.write_export_file(path, bytes) {
            Ok(digest) => Ok(digest),
            Err(error) => {
                self.stage8.mark_publication_interrupted(publication_intent);
                let _ = self.persist_snapshot();
                Err(error)
            }
        }
    }

    fn write_new_export_file(
        &self,
        path: &std::path::Path,
        bytes: &[u8],
    ) -> Result<[u8; 32], OrchestratorError> {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(path)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let expected = sha256_digest(bytes);
        if self.read_file_sha256(path)? != expected {
            return Err(OrchestratorError::Port(
                PortError::IntegrityOrStorageFailure,
            ));
        }
        Ok(expected)
    }

    fn export_test_identity(&self) -> Result<aak_export::x25519::Identity, OrchestratorError> {
        let seed = sha256_digest(
            &[
                self.config.audit_id.0.as_slice(),
                b"export-x25519-test".as_slice(),
            ]
            .concat(),
        );
        identity_from_seed(&seed).map_err(|_| OrchestratorError::Workflow("EXPORT_KEY_INVALID"))
    }
    pub(super) fn export_dir(&self) -> std::path::PathBuf {
        self.config.key_a_dir.join("export").join("export-test-1")
    }
    fn decode_hex_bytes(value: &str) -> Option<[u8; 32]> {
        aak_ports::hex_decode(value).ok()?.try_into().ok()
    }
    pub(crate) fn verify_export_package(&self) -> Result<ReaderAxes, OrchestratorError> {
        self.auditor()?;
        if !matches!(self.phase, MissionPhase::Report | MissionPhase::Closed) {
            return Err(OrchestratorError::Workflow("EXPORT_WRONG_PHASE"));
        }
        self.ensure_commit_gate()?;
        self.verify_export_package_at(&self.export_dir())
    }

    pub(super) fn verify_export_package_at(
        &self,
        dir: &std::path::Path,
    ) -> Result<ReaderAxes, OrchestratorError> {
        let descriptor: serde_json::Value = serde_json::from_slice(
            &fs::read(dir.join("descriptor.json"))
                .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?,
        )
        .map_err(|_| OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?;
        let signature_json: serde_json::Value = serde_json::from_slice(
            &fs::read(dir.join("manifest.sig.json"))
                .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?,
        )
        .map_err(|_| OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?;
        let ciphertext = fs::read(dir.join("ciphertext.bin"))
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let manifest_digest = Self::decode_hex_bytes(
            descriptor["manifest_digest"]
                .as_str()
                .ok_or(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?,
        )
        .ok_or(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?;
        let ciphertext_sha256 = Self::decode_hex_bytes(
            descriptor["ciphertext_sha256"]
                .as_str()
                .ok_or(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?,
        )
        .ok_or(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?;
        let signing_fingerprint = Self::decode_hex_bytes(
            descriptor["signing_fingerprint"]
                .as_str()
                .ok_or(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?,
        )
        .ok_or(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?;
        let recipient = match descriptor.get("recipient") {
            None | Some(serde_json::Value::Null) => None,
            Some(value) => Some(
                serde_json::from_value(value.clone())
                    .map_err(|_| OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?,
            ),
        };
        let signing_identity = match signature_json.get("identity") {
            None | Some(serde_json::Value::Null) => None,
            Some(value) => Some(
                serde_json::from_value(value.clone())
                    .map_err(|_| OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?,
            ),
        };
        let package = ExportPackage {
            manifest_digest,
            signature: SignedArtifact {
                statement_json: signature_json["statement"]
                    .as_str()
                    .ok_or(OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?
                    .to_owned(),
                signature_hex: signature_json["signature"]
                    .as_str()
                    .ok_or(OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?
                    .to_owned(),
                fingerprint: Self::decode_hex_bytes(
                    signature_json["fingerprint"]
                        .as_str()
                        .ok_or(OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?,
                )
                .ok_or(OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?,
                identity: signing_identity,
            },
            ciphertext,
            recipient,
            descriptor: CiphertextDescriptor {
                opaque_id: descriptor["opaque_id"]
                    .as_str()
                    .ok_or(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?
                    .to_owned(),
                manifest_digest,
                profile: descriptor["profile"]
                    .as_str()
                    .ok_or(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?
                    .to_owned(),
                ciphertext_sha256,
                size_bytes: descriptor["size_bytes"]
                    .as_u64()
                    .ok_or(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?,
                signing_fingerprint,
                recipient_binding: descriptor
                    .get("recipient_binding")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("UNBOUND")
                    .to_owned(),
                os_build: descriptor
                    .get("os_build")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("UNSPECIFIED")
                    .to_owned(),
            },
        };
        let verifying_key = self
            .signing_authority
            .verifying_key()
            .map_err(map_trust_error)?;
        if package.descriptor.profile == aak_export::SCRYPT_PROFILE {
            aak_export::verify_signed_statement(&package.signature, &verifying_key)
                .map_err(|_| OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?;
            let statement: serde_json::Value =
                serde_json::from_str(&package.signature.statement_json)
                    .map_err(|_| OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?;
            if statement["object_sha256"].as_str()
                != Some(aak_ports::hex_encode(&manifest_digest).as_str())
                || package.descriptor.ciphertext_sha256 != sha256_digest(&package.ciphertext)
            {
                return Err(OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"));
            }
            let proof: serde_json::Value = serde_json::from_slice(
                &fs::read(dir.join("content-proof.json"))
                    .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?,
            )
            .map_err(|_| OrchestratorError::Workflow("EXPORT_CONTENT_PROOF_INVALID"))?;
            if proof["content_verified"].as_bool() != Some(true)
                || proof["entries_verified"].as_bool() != Some(true)
                || proof["manifest_digest"].as_str()
                    != Some(aak_ports::hex_encode(&manifest_digest).as_str())
                || proof["ciphertext_sha256"].as_str()
                    != Some(aak_ports::hex_encode(&package.descriptor.ciphertext_sha256).as_str())
            {
                return Err(OrchestratorError::Workflow("EXPORT_CONTENT_PROOF_INVALID"));
            }
            let signer = package
                .signature
                .identity
                .as_ref()
                .ok_or(OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?;
            let assessment = self.trust_store.assess(signer, self.now_utc()?);
            if !matches!(assessment.trust, "TRUSTED_TEST" | "TRUSTED") {
                return Err(OrchestratorError::Workflow("EXPORT_TRUST_REJECTED"));
            }
            return Ok(ReaderAxes {
                integrity: "VERIFIED",
                identity: assessment.identity,
                trust: assessment.trust,
                time: assessment.time,
                freshness: assessment.freshness,
                disclosure: "ENCRYPTED_SECRET",
                recipient_binding: package.descriptor.recipient_binding.clone(),
                os_build: package.descriptor.os_build.clone(),
                encryption_profile: package.descriptor.profile.clone(),
            });
        }
        let recipient_x25519 = self.export_test_identity()?;
        let manifest_bytes =
            aak_export::verify_package_x25519(&package, &verifying_key, &recipient_x25519)
                .map_err(|_| OrchestratorError::Workflow("EXPORT_PACKAGE_INVALID"))?;
        Self::verify_manifest_entries(dir, &manifest_bytes)?;
        let now = self.now_utc()?;
        read_package_x25519_t3(
            &package,
            &verifying_key,
            &recipient_x25519,
            &self.trust_store,
            now,
            ReaderRequest {
                mode: ReaderMode::ExternalSecret,
                os_qualified: true,
                auditor_code_present: false,
            },
        )
        .map_err(|_| OrchestratorError::Workflow("EXPORT_PACKAGE_INVALID"))
    }
    pub(super) fn verify_manifest_entries(
        dir: &std::path::Path,
        manifest_bytes: &[u8],
    ) -> Result<(), OrchestratorError> {
        let manifest: serde_json::Value = serde_json::from_slice(manifest_bytes)
            .map_err(|_| OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"))?;
        let entries = manifest["entries"]
            .as_array()
            .ok_or(OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"))?;
        if entries.is_empty() {
            return Err(OrchestratorError::Workflow("EXPORT_MANIFEST_EMPTY"));
        }
        let mut expected = std::collections::BTreeSet::new();
        for entry in entries {
            let path = entry["relative_path"]
                .as_str()
                .ok_or(OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"))?;
            if path.is_empty() || path.starts_with('/') || path.split('/').any(|part| part == "..")
            {
                return Err(OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"));
            }
            if !expected.insert(path.to_owned()) {
                return Err(OrchestratorError::Workflow("EXPORT_MANIFEST_DUPLICATE"));
            }
            let bytes = fs::read(dir.join(path))
                .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
            let size = entry["size_bytes"]
                .as_u64()
                .ok_or(OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"))?;
            if u64::try_from(bytes.len()).ok() != Some(size) {
                return Err(OrchestratorError::Workflow("EXPORT_MANIFEST_SIZE_MISMATCH"));
            }
            let expected_sha = Self::decode_hex_bytes(
                entry["sha256"]
                    .as_str()
                    .ok_or(OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"))?,
            )
            .ok_or(OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"))?;
            if sha256_digest(&bytes) != expected_sha {
                return Err(OrchestratorError::Workflow("EXPORT_MANIFEST_HASH_MISMATCH"));
            }
        }
        for entry in fs::read_dir(dir)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?
        {
            let entry =
                entry.map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !expected.contains(&name)
                && !matches!(
                    name.as_str(),
                    "ciphertext.bin"
                        | "manifest.sig.json"
                        | "descriptor.json"
                        | "content-proof.json"
                )
            {
                return Err(OrchestratorError::Workflow("EXPORT_UNEXPECTED_FILE"));
            }
        }
        Ok(())
    }

    pub(crate) fn deliver_export_package(&self) -> Result<usize, OrchestratorError> {
        self.auditor()?;
        if !matches!(self.phase, MissionPhase::Report | MissionPhase::Closed) {
            return Err(OrchestratorError::Workflow("EXPORT_DELIVERY_WRONG_PHASE"));
        }
        self.ensure_commit_gate()?;
        if self.stage8.view().export_state != ExportState::PublishedVerified {
            return Err(OrchestratorError::Workflow("EXPORT_DELIVERY_NOT_PUBLISHED"));
        }
        let source = self.export_dir();
        let descriptor: serde_json::Value = serde_json::from_slice(
            &fs::read(source.join("descriptor.json"))
                .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?,
        )
        .map_err(|_| OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?;
        if descriptor["profile"].as_str() != Some(aak_export::SCRYPT_PROFILE) {
            self.recipient_identity
                .validate_binding()
                .map_err(map_trust_error)?;
        }
        let base = self.config.key_a_dir.join("export_delivery");
        if base.exists() {
            let metadata = fs::symlink_metadata(&base)
                .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
            if metadata.file_type().is_symlink() {
                return Err(OrchestratorError::Workflow(
                    "EXPORT_DELIVERY_SYMLINK_REFUSED",
                ));
            }
        }
        fs::create_dir_all(&base)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let key_a_root = fs::canonicalize(&self.config.key_a_dir)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let base_root = fs::canonicalize(&base)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        if !base_root.starts_with(&key_a_root) {
            return Err(OrchestratorError::Workflow("EXPORT_DELIVERY_OUTSIDE_KEY_A"));
        }
        let destination = base_root.join("export-test-1");
        if destination.exists() {
            return Err(OrchestratorError::Workflow(
                "EXPORT_DELIVERY_ALREADY_EXISTS",
            ));
        }
        fs::create_dir(&destination)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let destination_root = fs::canonicalize(&destination)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        if !destination_root.starts_with(&key_a_root) {
            return Err(OrchestratorError::Workflow("EXPORT_DELIVERY_OUTSIDE_KEY_A"));
        }
        let mut copied = 0;
        for name in [
            "report.pdf",
            "report.json",
            "report.md",
            "ciphertext.bin",
            "manifest.sig.json",
            "descriptor.json",
            "content-proof.json",
            "trust-anchor.json",
        ] {
            let bytes = fs::read(source.join(name))
                .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
            self.write_new_export_file(&destination_root.join(name), &bytes)?;
            copied += 1;
        }
        self.verify_export_package_at(&destination_root)
            .map_err(|_| OrchestratorError::Workflow("EXPORT_DELIVERY_UNVERIFIED"))?;
        Ok(copied)
    }
    pub(super) fn stage8_publish(&mut self) -> Result<UiProjection, OrchestratorError> {
        let auditor = self.auditor()?;
        if self.phase != MissionPhase::Report {
            return Err(OrchestratorError::Workflow("STAGE8_NOT_CURRENT_PHASE"));
        }
        // Refuse to write any external artifact while an uncertain commit/publication is pending.
        self.stage8.ensure_ready()?;
        if self.stage8_view().secret_session_active {
            return Err(OrchestratorError::Workflow("SECRET_SESSION_ALREADY_OPEN"));
        }
        self.ensure_key_a_space(65_536)?;
        let now = self.now_utc()?;
        let deliverable = if let Some(deliverable) = self.baseline_deliverable {
            deliverable
        } else {
            let key_a_status = self.store.poll_key_a_status()?;
            write_and_verify_deliverable(
                &self.config.key_a_dir,
                key_a_status,
                self.config.environment,
                self.config.audit_id,
                self.config.asset_id,
                now,
                &self.records,
            )?
        };
        let report = self.build_report_candidate()?;
        if self.stage8_view().validated_report_digest != Some(report.digest()) {
            return Err(OrchestratorError::Workflow(
                "REPORT_DIGEST_CHANGED_SINCE_VALIDATION",
            ));
        }
        let json_path = aak_collectors_real::deliverable_json_path(
            &self.config.key_a_dir,
            self.config.audit_id,
            self.config.asset_id,
        );
        let json = fs::read(&json_path)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let markdown_path = json_path.with_extension("md");
        let markdown = fs::read(&markdown_path)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        for (label, bytes) in [
            ("report.json", json.as_slice()),
            ("report.md", markdown.as_slice()),
        ] {
            let text = String::from_utf8_lossy(bytes);
            if aak_core::leak_scan::scan_text(&text, &[]).is_some()
                || self.auth.slab.contains_active_secret_in(bytes)
            {
                return Err(OrchestratorError::Workflow(match label {
                    "report.json" => "EXPORT_REPORT_JSON_LEAK_DETECTED",
                    _ => "EXPORT_REPORT_MARKDOWN_LEAK_DETECTED",
                }));
            }
        }
        let json_sha256 = sha256_digest(&json);
        let findings = report
            .findings
            .iter()
            .map(|finding| {
                format!(
                    "H{:02} · règle {} · priorité P{} · couvert={} · défavorable={}",
                    finding.control_code,
                    finding.rule_id,
                    finding.priority_code,
                    finding.covered,
                    finding.unfavorable
                )
            })
            .collect::<Vec<_>>();
        let actions = report
            .actions
            .iter()
            .map(|action| {
                format!(
                    "#{} · type {} · mode {} · statut {} · confirmé={} · confirmé_par={}",
                    action.action_id,
                    action.kind,
                    action.mode,
                    action.status,
                    action.confirmed,
                    action.confirmed_by.unwrap_or(0)
                )
            })
            .collect::<Vec<_>>();
        let reserves = report
            .reserves
            .iter()
            .map(|reserve| format!("réserve {} · motif {}", reserve.code, reserve.reason))
            .collect::<Vec<_>>();
        let sections = vec![
            PdfSection {
                title: "Périmètre et méthode".into(),
                lines: vec![
                    format!("Mission: {}", aak_ports::hex_encode(&self.config.audit_id.0)),
                    format!("Ruleset: v{} · digest {}", report.ruleset_version, aak_ports::hex_encode(&report.ruleset_digest)),
                    format!("Candidat: {}", aak_ports::hex_encode(&report.digest())),
                    format!("Exécution: run {}", self.run_id),
                    match self.update_check.as_ref() {
                        Some(check) => format!(
                            "M01 H04-A: {} · {} mise(s) · source {}",
                            check.status.label(),
                            check.count(),
                            check.source
                        ),
                        None => "M01 H04-A: NOT_CHECKED".to_owned(),
                    },
                    format!(
                        "H02: {} · lifecycle {}",
                        self.support_status.label(),
                        self.lifecycle_finding
                            .map(LifecycleFinding::code)
                            .unwrap_or("NONE")
                    ),
                    "Méthode: collecte locale en lecture seule, règles G-01 versionnées, rapport figé.".into(),
                ],
            },
            PdfSection {
                title: "Couverture".into(),
                lines: vec![
                    format!(
                        "Couverture hôte: {}/{} · seuil atteint={} · défavorables prouvés={}",
                        report.coverage.numerator,
                        report.coverage.denominator,
                        report.coverage.threshold_met,
                        report.coverage.proven_unfavorable_count
                    ),
                    format!("Postes inclus: {} · actifs réseau observés: {}", report.host_included, report.network_assets),
                    "La couverture réseau est calculée séparément et ne compense jamais l'hôte.".into(),
                ],
            },
            PdfSection {
                title: "Inventaire réseau (R19)".into(),
                lines: vec![
                    format!(
                        "Confirmés: {} · conflits: {} · à qualifier: {} · confirmés par observation: {} · à identifier: {} · exclus: {}",
                        report.r19.confirmed,
                        report.r19.conflict,
                        report.r19.to_qualify,
                        report.r19.observed_confirmed,
                        report.r19.to_identify,
                        report.r19.excluded
                    ),
                    format!(
                        "Réserve: {}",
                        if report.r19.cache_partial { "R19_CACHE_PARTIAL" } else { "aucune" }
                    ),
                    "R18/R19 restent informatifs (P3), hors numérateur, et ne produisent aucun verdict de conformité.".into(),
                ],
            },
            PdfSection {
                title: "Constats".into(),
                lines: if findings.is_empty() { vec!["Aucun constat exploitable.".into()] } else { findings },
            },
            PdfSection {
                title: "Plan d'action".into(),
                lines: if actions.is_empty() { vec!["Aucune action enregistrée.".into()] } else { actions },
            },
            PdfSection {
                title: "Réserves".into(),
                lines: if reserves.is_empty() { vec!["Aucune réserve explicite.".into()] } else { reserves },
            },
            PdfSection {
                title: "Limites".into(),
                lines: vec![
                    "Aucune qualification de production n'est revendiquée.".into(),
                    "Backup B: TEST uniquement, point B différé, protection non déclarée.".into(),
                    "Les actions EC ne sont pas exécutées par ce rapport.".into(),
                ],
            },
        ];
        let pdf_text = sections
            .iter()
            .flat_map(|section| section.lines.iter())
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        if aak_core::leak_scan::scan_text(&pdf_text, &[]).is_some()
            || self
                .auth
                .slab
                .contains_active_secret_in(pdf_text.as_bytes())
        {
            return Err(OrchestratorError::Workflow(
                "EXPORT_REPORT_PDF_LEAK_DETECTED",
            ));
        }
        let pdf = render_report_pdf(
            "Alliance Audit Key — Rapport d'audit",
            &sections,
            &json_sha256,
        );
        if !is_static_pdf(&pdf) {
            return Err(OrchestratorError::Workflow("EXPORT_PDF_NOT_STATIC"));
        }
        let mut manifest = ExportManifest::new(
            report.ruleset_version,
            report.ruleset_digest,
            report.digest(),
        );
        manifest
            .add_file(
                "report.pdf",
                "application/pdf",
                ExportCategory::ReportPdf,
                &pdf,
            )
            .map_err(|_| OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"))?;
        manifest
            .add_file(
                "report.json",
                "application/json",
                ExportCategory::ReportJson,
                &json,
            )
            .map_err(|_| OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"))?;
        manifest
            .add_file(
                "report.md",
                "text/markdown",
                ExportCategory::Annex,
                &markdown,
            )
            .map_err(|_| OrchestratorError::Workflow("EXPORT_MANIFEST_INVALID"))?;
        let now = self.now_utc()?;
        self.trust_store
            .authorize_signing(
                self.signing_authority.identity().map_err(map_trust_error)?,
                now,
            )
            .map_err(map_trust_error)?;
        let mut export_secret = zeroize::Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *export_secret)
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let passphrase = encode_passphrase(&export_secret);
        let os_build = format!("{} {} (TEST)", std::env::consts::OS, std::env::consts::ARCH);
        let package = build_package_scrypt_t3(
            &manifest,
            self.signing_authority.as_ref(),
            &passphrase,
            &os_build,
        )
        .map_err(|_| OrchestratorError::Workflow("EXPORT_PACKAGE_FAILED"))?;
        let publication_intent = u64::from_le_bytes(
            package
                .manifest_digest
                .get(..8)
                .and_then(|bytes| bytes.try_into().ok())
                .unwrap_or([0u8; 8]),
        );
        let export_dir = self
            .config
            .key_a_dir
            .join("export")
            .join(&package.descriptor.opaque_id);
        let recovering_partial = matches!(
            self.stage8_view().export_state,
            ExportState::FailedPartialOrUnknown
        );
        if export_dir.exists() && !recovering_partial {
            return Err(OrchestratorError::Workflow("EXPORT_ALREADY_PUBLISHED"));
        }
        let pdf_path = export_dir.join("report.pdf");
        self.write_publication_file(&pdf_path, &pdf, publication_intent)?;
        self.write_publication_file(&export_dir.join("report.json"), &json, publication_intent)?;
        self.write_publication_file(&export_dir.join("report.md"), &markdown, publication_intent)?;
        let ciphertext_path = export_dir.join("ciphertext.bin");
        let observed =
            self.write_publication_file(&ciphertext_path, &package.ciphertext, publication_intent)?;
        let statement = serde_json::to_string(&package.signature.statement_json)
            .map_err(|_| OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?;
        let identity_json = match package.signature.identity.as_ref() {
            Some(identity) => serde_json::to_string(identity)
                .map_err(|_| OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?,
            None => "null".to_owned(),
        };
        let signature_json = format!(
            "{{\"statement\":{},\"signature\":\"{}\",\"fingerprint\":\"{}\",\"identity\":{}}}\n",
            statement,
            package.signature.signature_hex,
            aak_ports::hex_encode(&package.signature.fingerprint),
            identity_json
        );
        self.write_publication_file(
            &export_dir.join("manifest.sig.json"),
            signature_json.as_bytes(),
            publication_intent,
        )?;
        let recipient_json = match package.recipient.as_ref() {
            Some(recipient) => serde_json::to_string(recipient)
                .map_err(|_| OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?,
            None => "null".to_owned(),
        };
        let descriptor_json = format!(
            "{{\"schema\":\"AAK-CIPHERTEXT-DESCRIPTOR-V1\",\"opaque_id\":\"{}\",\"manifest_digest\":\"{}\",\"profile\":\"{}\",\"ciphertext_sha256\":\"{}\",\"size_bytes\":{},\"signing_fingerprint\":\"{}\",\"recipient_binding\":\"{}\",\"os_build\":\"{}\",\"recipient\":{}}}\n",
            package.descriptor.opaque_id,
            aak_ports::hex_encode(&package.descriptor.manifest_digest),
            package.descriptor.profile,
            aak_ports::hex_encode(&package.descriptor.ciphertext_sha256),
            package.descriptor.size_bytes,
            aak_ports::hex_encode(&package.descriptor.signing_fingerprint),
            package.descriptor.recipient_binding,
            package.descriptor.os_build,
            recipient_json
        );
        self.write_publication_file(
            &export_dir.join("descriptor.json"),
            descriptor_json.as_bytes(),
            publication_intent,
        )?;
        // Content proof is produced before the secret is masked: decrypt in RAM, verify every
        // entry, then persist only the digests. The secret is never written.
        let verifying_key = self
            .signing_authority
            .verifying_key()
            .map_err(map_trust_error)?;
        let manifest_bytes = verify_package_scrypt(&package, &verifying_key, &passphrase)
            .map_err(|_| OrchestratorError::Workflow("EXPORT_CONTENT_UNVERIFIED"))?;
        Self::verify_manifest_entries(&export_dir, &manifest_bytes)?;
        let content_proof = format!(
            "{{\"schema\":\"AAK-EXPORT-CONTENT-PROOF-V1\",\"manifest_digest\":\"{}\",\"ciphertext_sha256\":\"{}\",\"content_verified\":true,\"entries_verified\":true,\"verified_at_utc_s\":{}}}\n",
            aak_ports::hex_encode(&package.manifest_digest),
            aak_ports::hex_encode(&sha256_digest(&package.ciphertext)),
            now
        );
        self.write_publication_file(
            &export_dir.join("content-proof.json"),
            content_proof.as_bytes(),
            publication_intent,
        )?;
        let anchor = aak_export::TrustAnchor::from_identity(
            self.signing_authority.identity().map_err(map_trust_error)?,
        );
        let anchor_json = serde_json::to_vec(&anchor)
            .map_err(|_| OrchestratorError::Workflow("EXPORT_ANCHOR_INVALID"))?;
        self.write_publication_file(
            &export_dir.join("trust-anchor.json"),
            &anchor_json,
            publication_intent,
        )?;
        let plan = package.manifest_digest;
        let preview = package.manifest_digest;
        let expected = package.descriptor.ciphertext_sha256;
        self.stage8
            .prepare_and_confirm_deliverable_plan(auditor, plan, preview, expected, now)?;
        let export_state = self.stage8.execute_and_verify_publication(
            auditor,
            plan,
            preview,
            Some(observed),
            true,
        )?;
        if export_state != ExportState::PublishedVerified {
            return Err(OrchestratorError::Workflow("PUBLICATION_UNVERIFIED"));
        }
        let now_mono_ms = self.time.monotonic_ms();
        self.stage8.begin_export_secret_lifecycle(now_mono_ms)?;
        let session = self
            .auth
            .open_export_secret_session_60s_with(&export_secret, deliverable.json_ref, now_mono_ms)
            .inspect_err(|_| {
                self.stage8
                    .end_export_secret_session(aak_core::SecretEndReason::PublicationInterrupted);
            })?;
        self.export_handle = Some(session.secret_handle);
        self.notices
            .push("Livrables publiés et vérifiés par relecture ; fenêtre de secret prête.".into());
        Ok(self.projection())
    }
    pub(super) fn stage8_reveal_secret(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        if self.export_handle.is_none() {
            return Err(OrchestratorError::Workflow("EXPORT_SECRET_NOT_STAGED"));
        }
        let deadline = self
            .stage8
            .reveal_export_secret(self.time.monotonic_ms())
            .inspect_err(|_| {
                let _ = self.auth.slab.zeroize_slot(3);
                self.secret_deadline_mono_ms = None;
                self.export_handle = None;
            })?;
        self.secret_deadline_mono_ms = Some(deadline);
        self.notices.push(
            "Secret d'export révélé pour 60 s maximum ; session active jusqu'à la borne de remise."
                .into(),
        );
        Ok(self.projection())
    }
    /// Reconciles an interrupted publication from the read-only destination.
    ///
    /// The package is accepted only when the ciphertext digest matches the approved plan **and**
    /// every manifest entry is present with the expected size/SHA-256. Anything else is recorded
    /// as partial and requires a new publication plan; no artifact is rewritten here.
    ///
    /// # Errors
    /// Returns [`OrchestratorError`] if no publication is pending, the actor is not the Auditor,
    /// the destination is ambiguous, or the Stage 8 transition is refused.
    pub(super) fn reconcile_publication(&mut self) -> Result<UiProjection, OrchestratorError> {
        let actor = self.auditor()?;
        let pending = self
            .stage8_view()
            .pending_uncertainty
            .ok_or(OrchestratorError::Workflow("RECONCILIATION_NOT_REQUIRED"))?;
        if pending.kind != aak_ports::UncertainOperationKind::ExportPublication {
            return Err(OrchestratorError::Workflow(
                "RECONCILIATION_NOT_A_PUBLICATION",
            ));
        }
        let dir = self.export_dir();
        let observed = fs::read(dir.join("ciphertext.bin"))
            .ok()
            .map(|bytes| sha256_digest(&bytes));
        let verified_copy = observed.is_some() && self.verify_export_package_at(&dir).is_ok();
        let proof = if verified_copy { observed } else { None };
        let outcome = self
            .stage8
            .reconcile_step8(actor, pending, proof, None)
            .map_err(OrchestratorError::Stage8)?;
        // A publication interruption never keeps a secret handle alive across reconciliation.
        let _ = self.auth.slab.zeroize_slot(3);
        self.export_handle = None;
        self.secret_deadline_mono_ms = None;
        self.persist_snapshot()?;
        self.notices.push(
            match outcome {
                aak_core::ReconcileOutcome::PublicationVerified => {
                    "Publication interrompue réconciliée : copie complète vérifiée."
                }
                aak_core::ReconcileOutcome::PublicationPartialOrMissing => {
                    "Publication interrompue partielle : un nouveau plan est requis."
                }
                _ => "Réconciliation de publication enregistrée.",
            }
            .into(),
        );
        Ok(self.projection())
    }

    pub(super) fn stage8_close_secret(&mut self) -> Result<UiProjection, OrchestratorError> {
        self.auditor()?;
        self.stage8
            .close_and_destroy_secret_session()
            .inspect_err(|_| {
                let _ = self.auth.slab.zeroize_slot(3);
            })?;
        let _ = self.auth.slab.zeroize_slot(3);
        self.secret_deadline_mono_ms = None;
        self.export_handle = None;
        self.notices.push("Secret d'export détruit.".into());
        Ok(self.projection())
    }
}
