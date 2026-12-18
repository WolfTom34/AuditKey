//! Export package writing, publication, verified reread, and ephemeral secret.

use super::*;
use aak_export::publication as report_publication;
use aak_export::report_pkg::{
    open_report_package_with_mission_key, ReportPackageEntry, ReportPackageLimits,
    ReportPackageMetadata,
};

pub(super) struct AudiencePlan {
    json: Vec<u8>,
    markdown: Vec<u8>,
    pdf: Vec<u8>,
    presentation_digest: [u8; 32],
}

impl AudiencePlan {
    fn artifacts(&self) -> report_publication::ReportAudienceArtifacts<'_> {
        report_publication::ReportAudienceArtifacts {
            json: &self.json,
            markdown: &self.markdown,
            pdf: &self.pdf,
        }
    }

    fn entries(&self) -> [ReportPackageEntry<'_>; 3] {
        self.artifacts().entries()
    }
}

pub(super) struct PublicationPlan {
    internal: AudiencePlan,
    shareable: AudiencePlan,
    report_digest: [u8; 32],
    ruleset_version: u32,
    ruleset_digest: [u8; 32],
    plan_digest: [u8; 32],
    preview_digest: [u8; 32],
}

impl MissionOrchestrator {
    fn build_publication_plan(&self) -> Result<PublicationPlan, OrchestratorError> {
        let report = self.build_report_candidate()?;
        if self.stage8_view().validated_report_digest != Some(report.digest()) {
            return Err(OrchestratorError::Workflow(
                "REPORT_DIGEST_CHANGED_SINCE_VALIDATION",
            ));
        }
        let internal = self.build_audience_plan(
            self.report_presentation(ReportAudience::Internal),
            ReportAudience::Internal,
        )?;
        let shareable = self.build_audience_plan(
            self.report_presentation(ReportAudience::Shareable),
            ReportAudience::Shareable,
        )?;
        let preview_bytes = shareable
            .json
            .len()
            .saturating_add(shareable.markdown.len())
            .saturating_add(shareable.pdf.len());
        if u64::try_from(preview_bytes).unwrap_or(u64::MAX)
            > ReportPackageLimits::V1.max_total_bytes
        {
            return Err(OrchestratorError::Workflow("EXPORT_PREVIEW_TOO_LARGE"));
        }
        let internal_entries = internal.entries();
        let shareable_entries = shareable.entries();
        let plan_digest = report_publication::publication_plan_digest(
            report.digest(),
            report.ruleset_version,
            report.ruleset_digest,
            &internal_entries,
            &shareable_entries,
        );
        let preview_digest = report_publication::publication_preview_digest(
            &internal.artifacts(),
            &shareable.artifacts(),
        );
        Ok(PublicationPlan {
            internal,
            shareable,
            report_digest: report.digest(),
            ruleset_version: report.ruleset_version,
            ruleset_digest: report.ruleset_digest,
            plan_digest,
            preview_digest,
        })
    }

    fn build_audience_plan(
        &self,
        presentation: ReportPresentationView,
        audience: ReportAudience,
    ) -> Result<AudiencePlan, OrchestratorError> {
        let json = serde_json::to_vec_pretty(&serde_json::json!({
            "schema": "AAK-REPORT-PRESENTATION-V1",
            "audience": presentation.audience,
            "sections": presentation.sections.iter().map(|section| serde_json::json!({
                "id": section.id,
                "title": section.title,
                "lines": section.lines,
            })).collect::<Vec<_>>(),
        }))
        .map_err(|_| OrchestratorError::Workflow("EXPORT_REPORT_JSON_INVALID"))?;
        let markdown = presentation
            .sections
            .iter()
            .map(|section| format!("## {}\n\n{}", section.title, section.lines.join("\n\n")))
            .collect::<Vec<_>>()
            .join("\n\n")
            .into_bytes();
        let sections = presentation
            .sections
            .into_iter()
            .map(|section| PdfSection {
                title: section.title.to_owned(),
                lines: section.lines,
            })
            .collect::<Vec<_>>();
        let json_sha256 = sha256_digest(&json);
        let pdf = render_report_pdf(
            "Alliance Audit Key — Rapport d'audit",
            &sections,
            &json_sha256,
        );
        if !is_static_pdf(&pdf) {
            return Err(OrchestratorError::Workflow("EXPORT_PDF_NOT_STATIC"));
        }
        for (label, bytes) in [
            ("EXPORT_REPORT_JSON_LEAK_DETECTED", json.as_slice()),
            ("EXPORT_REPORT_MARKDOWN_LEAK_DETECTED", markdown.as_slice()),
            ("EXPORT_REPORT_PDF_LEAK_DETECTED", pdf.as_slice()),
        ] {
            let text = String::from_utf8_lossy(bytes);
            if aak_core::leak_scan::scan_text(&text, &[]).is_some()
                || self.auth.slab.contains_active_secret_in(bytes)
            {
                return Err(OrchestratorError::Workflow(label));
            }
        }
        if audience == ReportAudience::Shareable {
            if let Some(recap) = self.order.recap.as_ref() {
                let director = recap.director.trim();
                if !director.is_empty() {
                    let needle = director.to_lowercase();
                    for (label, bytes) in [
                        ("JSON", json.as_slice()),
                        ("MARKDOWN", markdown.as_slice()),
                        ("PDF", pdf.as_slice()),
                    ] {
                        let text = String::from_utf8_lossy(bytes).to_lowercase();
                        if text.contains(&needle) {
                            let code = match label {
                                "JSON" => "EXPORT_SHAREABLE_DIRECTOR_NAME_JSON",
                                "MARKDOWN" => "EXPORT_SHAREABLE_DIRECTOR_NAME_MARKDOWN",
                                _ => "EXPORT_SHAREABLE_DIRECTOR_NAME_PDF",
                            };
                            return Err(OrchestratorError::Workflow(code));
                        }
                    }
                }
            }
        }
        let artifacts = report_publication::ReportAudienceArtifacts {
            json: &json,
            markdown: &markdown,
            pdf: &pdf,
        };
        Ok(AudiencePlan {
            presentation_digest: report_publication::report_presentation_digest(&artifacts),
            json,
            markdown,
            pdf,
        })
    }

    pub(super) fn report_package_limits(&self) -> Result<ReportPackageLimits, OrchestratorError> {
        Ok(ReportPackageLimits::V1)
    }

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

    fn remove_legacy_sidecars(&self, dir: &std::path::Path) -> Result<(), OrchestratorError> {
        for name in [
            "report.pdf",
            "report.json",
            "report.md",
            "ciphertext.bin",
            "manifest.sig.json",
            "descriptor.json",
            "content-proof.json",
        ] {
            let path = dir.join(name);
            if path.exists() {
                fs::remove_file(path)
                    .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
            }
        }
        Ok(())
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

    /// Opens the internal report package for the authenticated Director or Auditor.
    ///
    /// The report bytes are returned in memory only; they are never written by this method.
    ///
    /// # Errors
    /// Returns [`OrchestratorError`] if the mission is not published, the report key is
    /// unavailable, or the package cannot be verified.
    pub fn read_internal_report(
        &mut self,
    ) -> Result<aak_export::report_pkg::OpenedReportPackage, OrchestratorError> {
        if !matches!(self.phase, MissionPhase::Report | MissionPhase::Closed) {
            return Err(OrchestratorError::Workflow("EXPORT_WRONG_PHASE"));
        }
        self.actor.ok_or(OrchestratorError::Unauthorized)?;
        self.ensure_commit_gate()?;
        if self.stage8.view().export_state != ExportState::PublishedVerified {
            return Err(OrchestratorError::Workflow("EXPORT_DELIVERY_NOT_PUBLISHED"));
        }
        if self.report_key().iter().all(|byte| *byte == 0) {
            return Err(OrchestratorError::Workflow("REPORT_KEY_UNAVAILABLE"));
        }
        let dir = self.export_dir();
        self.verify_publication_layout(&dir, None, false)?;
        let package = fs::read(dir.join(report_publication::REPORT_INTERNAL_PACKAGE_FILE))
            .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
        let verifying_key = self
            .signing_authority
            .verifying_key()
            .map_err(map_trust_error)?;
        let opened = aak_export::report_pkg::open_report_package_with_mission_key(
            &package,
            self.report_key(),
            &self.config.audit_id.0,
            &self.config.key_a_id.0,
            &verifying_key,
            self.report_package_limits()?,
        )
        .map_err(|_| OrchestratorError::Workflow("EXPORT_PACKAGE_INVALID"))?;
        if self.stage8_view().validated_report_digest != Some(opened.manifest.report_digest) {
            return Err(OrchestratorError::Workflow("EXPORT_READBACK_INVALID"));
        }
        self.notices
            .push("Rapport interne ouvert en mémoire ; aucune copie disque.".into());
        Ok(opened)
    }

    pub(super) fn verify_export_package_at(
        &self,
        dir: &std::path::Path,
    ) -> Result<ReaderAxes, OrchestratorError> {
        if dir
            .join(report_publication::REPORT_PUBLICATION_SIGNATURE_FILE)
            .exists()
            || dir
                .join(report_publication::REPORT_SHAREABLE_DESCRIPTOR_FILE)
                .exists()
        {
            let delivery_root = fs::canonicalize(self.config.key_a_dir.join("export_delivery"))
                .unwrap_or_else(|_| self.config.key_a_dir.join("export_delivery"));
            let allow_shareable_only = dir.starts_with(&delivery_root);
            self.verify_publication_layout(dir, None, allow_shareable_only)
                .map(|(axes, _)| axes)
        } else {
            self.verify_legacy_export_package_at(dir)
        }
    }

    fn verify_publication_layout(
        &self,
        dir: &std::path::Path,
        secret: Option<&str>,
        allow_shareable_only: bool,
    ) -> Result<(ReaderAxes, [u8; 32]), OrchestratorError> {
        let verifying_key = self
            .signing_authority
            .verifying_key()
            .map_err(map_trust_error)?;
        let limits = self.report_package_limits()?;
        let expected = if allow_shareable_only {
            None
        } else {
            self.stage8_view().expected_published_artifacts_digest
        };
        let verified = report_publication::verify_report_package_dir(
            dir,
            secret,
            &verifying_key,
            limits,
            expected,
            None,
        )
        .map_err(|error| OrchestratorError::Workflow(Self::publication_error_code(error)))?;
        if !allow_shareable_only && verified.shareable_only {
            return Err(OrchestratorError::Workflow("EXPORT_PACKAGE_MISSING"));
        }
        let now = self.now_utc()?;
        let mut assessment = self.trust_store.assess(&verified.signer, now);
        if matches!(assessment.trust, "TRUST_OUTDATED" | "IDENTITY_EXPIRED") {
            assessment = self.trust_store.assess_archival(&verified.signer, now);
        }
        if !matches!(assessment.trust, "TRUSTED_TEST" | "TRUSTED" | "ARCHIVAL") {
            return Err(OrchestratorError::Workflow("EXPORT_TRUST_REJECTED"));
        }
        if !verified.shareable_only && self.report_key().iter().any(|byte| *byte != 0) {
            let internal_bytes =
                fs::read(dir.join(report_publication::REPORT_INTERNAL_PACKAGE_FILE))
                    .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
            let opened = open_report_package_with_mission_key(
                &internal_bytes,
                self.report_key(),
                &self.config.audit_id.0,
                &self.config.key_a_id.0,
                &verifying_key,
                limits,
            )
            .map_err(|_| OrchestratorError::Workflow("EXPORT_PACKAGE_INVALID"))?;
            let readback = verified
                .readback
                .internal
                .as_ref()
                .ok_or(OrchestratorError::Workflow("EXPORT_READBACK_INVALID"))?;
            if opened.manifest.audience != aak_export::report_pkg::ReportAudience::Internal
                || opened.manifest.report_digest != verified.readback.report_digest
                || opened.manifest.redaction_policy_id != "INTERNAL"
                || opened.entries.len() != readback.entries.len()
                || report_publication::opened_presentation_digest(&opened)
                    .map_err(|_| OrchestratorError::Workflow("EXPORT_READBACK_INVALID"))?
                    != opened.manifest.presentation_digest
            {
                return Err(OrchestratorError::Workflow("EXPORT_READBACK_INVALID"));
            }
            for (actual, expected) in opened.entries.iter().zip(readback.entries.iter()) {
                if actual.relative_path != expected.relative_path
                    || u64::try_from(actual.bytes.len()).ok() != Some(expected.size_bytes)
                    || sha256_digest(&actual.bytes) != expected.sha256
                {
                    return Err(OrchestratorError::Workflow("EXPORT_READBACK_INVALID"));
                }
            }
        }
        let shareable_descriptor: report_publication::ReportPackageDescriptor =
            serde_json::from_slice(
                &fs::read(dir.join(report_publication::REPORT_SHAREABLE_DESCRIPTOR_FILE))
                    .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?,
            )
            .map_err(|_| OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?;
        Ok((
            ReaderAxes {
                integrity: "VERIFIED",
                identity: assessment.identity,
                trust: assessment.trust,
                time: assessment.time,
                freshness: assessment.freshness,
                disclosure: "ENCRYPTED_REPORT_PACKAGE",
                recipient_binding: "UNBOUND".to_owned(),
                os_build: shareable_descriptor.os_build.clone(),
                encryption_profile: aak_export::report_pkg::REPORT_PACKAGE_SCRYPT_PROFILE
                    .to_owned(),
            },
            verified.artifact_index_digest,
        ))
    }

    fn publication_error_code(error: report_publication::ReportPublicationError) -> &'static str {
        use report_publication::ReportPublicationError;
        match error {
            ReportPublicationError::MissingArtifact => "EXPORT_PACKAGE_MISSING",
            ReportPublicationError::ClearSidecarPresent => "EXPORT_CLEAR_SIDECAR_PRESENT",
            ReportPublicationError::UnexpectedArtifact => "EXPORT_UNEXPECTED_FILE",
            ReportPublicationError::InvalidDescriptor => "EXPORT_DESCRIPTOR_INVALID",
            ReportPublicationError::InvalidPublication
            | ReportPublicationError::SignatureInvalid => "EXPORT_SIGNATURE_INVALID",
            ReportPublicationError::HashMismatch => "EXPORT_PACKAGE_INVALID",
            ReportPublicationError::InvalidReadback | ReportPublicationError::ReadbackMismatch => {
                "EXPORT_READBACK_INVALID"
            }
            ReportPublicationError::IndexMismatch => "EXPORT_ARTIFACT_INDEX_MISMATCH",
            ReportPublicationError::InvalidEntry => "EXPORT_PACKAGE_INVALID",
            ReportPublicationError::AnchorMismatch => "EXPORT_TRUST_REJECTED",
            ReportPublicationError::SecretRequired => "EXPORT_SECRET_REQUIRED",
            ReportPublicationError::WrongKeyOrCorrupt => "EXPORT_CONTENT_UNVERIFIED",
            ReportPublicationError::ExtractionRefused => "EXPORT_EXTRACTION_REFUSED",
        }
    }

    fn verify_legacy_export_package_at(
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
        let new_layout = source
            .join(report_publication::REPORT_PUBLICATION_SIGNATURE_FILE)
            .exists();
        if new_layout {
            self.verify_publication_layout(&source, None, false)?;
            let descriptor: report_publication::ReportPackageDescriptor = serde_json::from_slice(
                &fs::read(source.join(report_publication::REPORT_SHAREABLE_DESCRIPTOR_FILE))
                    .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?,
            )
            .map_err(|_| OrchestratorError::Workflow("EXPORT_DESCRIPTOR_INVALID"))?;
            if descriptor.profile != aak_export::report_pkg::REPORT_PACKAGE_SCRYPT_PROFILE {
                self.recipient_identity
                    .validate_binding()
                    .map_err(map_trust_error)?;
            }
        } else {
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
        let names: &[&str] = if new_layout {
            &[
                report_publication::REPORT_SHAREABLE_PACKAGE_FILE,
                report_publication::REPORT_SHAREABLE_DESCRIPTOR_FILE,
                report_publication::REPORT_PUBLICATION_SIGNATURE_FILE,
                report_publication::REPORT_TRUST_ANCHOR_FILE,
                report_publication::REPORT_READBACK_FILE,
                report_publication::REPORT_READBACK_SIGNATURE_FILE,
            ]
        } else {
            &[
                "report.pdf",
                "report.json",
                "report.md",
                "ciphertext.bin",
                "manifest.sig.json",
                "descriptor.json",
                "content-proof.json",
                "trust-anchor.json",
            ]
        };
        let mut copied = 0;
        let mut delivery_readback_bytes: Option<Vec<u8>> = None;
        for name in names {
            let bytes = if new_layout && *name == report_publication::REPORT_READBACK_FILE {
                let readback_bytes = fs::read(source.join(name))
                    .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?;
                let readback: report_publication::ReportReadback =
                    serde_json::from_slice(&readback_bytes)
                        .map_err(|_| OrchestratorError::Workflow("EXPORT_READBACK_INVALID"))?;
                let base_owned: Vec<(&str, Vec<u8>)> = vec![
                    (
                        report_publication::REPORT_SHAREABLE_PACKAGE_FILE,
                        fs::read(source.join(report_publication::REPORT_SHAREABLE_PACKAGE_FILE))
                            .map_err(|_| {
                                OrchestratorError::Port(PortError::IntegrityOrStorageFailure)
                            })?,
                    ),
                    (
                        report_publication::REPORT_SHAREABLE_DESCRIPTOR_FILE,
                        fs::read(source.join(report_publication::REPORT_SHAREABLE_DESCRIPTOR_FILE))
                            .map_err(|_| {
                                OrchestratorError::Port(PortError::IntegrityOrStorageFailure)
                            })?,
                    ),
                    (
                        report_publication::REPORT_PUBLICATION_SIGNATURE_FILE,
                        fs::read(
                            source.join(report_publication::REPORT_PUBLICATION_SIGNATURE_FILE),
                        )
                        .map_err(|_| {
                            OrchestratorError::Port(PortError::IntegrityOrStorageFailure)
                        })?,
                    ),
                    (
                        report_publication::REPORT_TRUST_ANCHOR_FILE,
                        fs::read(source.join(report_publication::REPORT_TRUST_ANCHOR_FILE))
                            .map_err(|_| {
                                OrchestratorError::Port(PortError::IntegrityOrStorageFailure)
                            })?,
                    ),
                ];
                let base_refs: Vec<(&str, &[u8])> = base_owned
                    .iter()
                    .map(|(file, bytes)| (*file, bytes.as_slice()))
                    .collect();
                let delivery = readback
                    .for_delivery(&base_refs)
                    .map_err(|_| OrchestratorError::Workflow("EXPORT_READBACK_INVALID"))?;
                let bytes = serde_json::to_vec(&delivery)
                    .map_err(|_| OrchestratorError::Workflow("EXPORT_READBACK_INVALID"))?;
                delivery_readback_bytes = Some(bytes.clone());
                bytes
            } else if new_layout && *name == report_publication::REPORT_READBACK_SIGNATURE_FILE {
                let readback = delivery_readback_bytes
                    .as_ref()
                    .ok_or(OrchestratorError::Workflow("EXPORT_READBACK_INVALID"))?;
                report_publication::sign_delivery_readback(
                    readback,
                    self.signing_authority.as_ref(),
                )
                .map_err(|_| OrchestratorError::Workflow("EXPORT_SIGNATURE_INVALID"))?
            } else {
                fs::read(source.join(name))
                    .map_err(|_| OrchestratorError::Port(PortError::IntegrityOrStorageFailure))?
            };
            self.write_new_export_file(&destination_root.join(name), &bytes)?;
            copied += 1;
        }
        self.verify_export_package_at(&destination_root)
            .map_err(|_| OrchestratorError::Workflow("EXPORT_DELIVERY_UNVERIFIED"))?;
        Ok(copied)
    }

    pub(super) fn stage8_prepare_plan(&mut self) -> Result<UiProjection, OrchestratorError> {
        let auditor = self.auditor()?;
        if self.phase != MissionPhase::Report {
            return Err(OrchestratorError::Workflow("STAGE8_NOT_CURRENT_PHASE"));
        }
        self.stage8.ensure_ready()?;
        if self.stage8_view().secret_session_active {
            return Err(OrchestratorError::Workflow("SECRET_SESSION_ALREADY_OPEN"));
        }
        let plan = self.build_publication_plan()?;
        let now = self.now_utc()?;
        self.stage8.prepare_deliverable_plan(
            auditor,
            plan.plan_digest,
            plan.preview_digest,
            now,
        )?;
        self.prepared_publication = Some(plan);
        self.notices.push(
            "Plan de livrables préparé : vérifiez les deux aperçus (interne et shareable) puis confirmez la publication."
                .into(),
        );
        Ok(self.projection())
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
        let limits = self.report_package_limits()?;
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
        let Some(plan) = self.prepared_publication.take() else {
            return Err(OrchestratorError::Workflow("EXPORT_PLAN_NOT_PREPARED"));
        };
        let current_report = self.build_report_candidate()?;
        if self.stage8_view().validated_report_digest != Some(current_report.digest())
            || current_report.digest() != plan.report_digest
        {
            return Err(OrchestratorError::Workflow(
                "REPORT_DIGEST_CHANGED_SINCE_VALIDATION",
            ));
        }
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
        let passphrase = zeroize::Zeroizing::new(encode_passphrase(&export_secret));
        let internal_metadata = ReportPackageMetadata {
            audit_id: self.config.audit_id.0,
            key_a_id: self.config.key_a_id.0,
            ruleset_version: plan.ruleset_version,
            ruleset_digest: plan.ruleset_digest,
            report_digest: plan.report_digest,
            presentation_digest: plan.internal.presentation_digest,
            redaction_policy_id: report_publication::REDACTION_INTERNAL.to_owned(),
            generated_at_utc_s: now,
        };
        let shareable_metadata = ReportPackageMetadata {
            audit_id: self.config.audit_id.0,
            key_a_id: self.config.key_a_id.0,
            ruleset_version: plan.ruleset_version,
            ruleset_digest: plan.ruleset_digest,
            report_digest: plan.report_digest,
            presentation_digest: plan.shareable.presentation_digest,
            redaction_policy_id: report_publication::REDACTION_O7_MINIMAL.to_owned(),
            generated_at_utc_s: now,
        };
        let internal_entries = plan.internal.entries();
        let shareable_entries = plan.shareable.entries();
        let bundle = report_publication::build_report_publication(
            self.signing_authority.as_ref(),
            &internal_metadata,
            &internal_entries,
            &shareable_metadata,
            &shareable_entries,
            limits,
            self.report_key(),
            &passphrase,
            plan.plan_digest,
            plan.preview_digest,
            now,
            &self.config.target_build,
        )
        .map_err(|_| OrchestratorError::Workflow("EXPORT_PACKAGE_FAILED"))?;
        if let Err(error) = self.ensure_key_a_space(bundle.total_bytes().saturating_add(4_096)) {
            self.prepared_publication = Some(plan);
            return Err(error);
        }
        let expected = bundle.artifact_index_digest;
        let publication_intent = u64::from_le_bytes(
            expected
                .get(..8)
                .and_then(|bytes| bytes.try_into().ok())
                .unwrap_or([0u8; 8]),
        );
        let export_dir = self.export_dir();
        let recovering_partial = matches!(
            self.stage8_view().export_state,
            ExportState::FailedPartialOrUnknown
        ) || self.stage8.prepared_from_partial();
        if export_dir.exists() && !recovering_partial {
            return Err(OrchestratorError::Workflow("EXPORT_ALREADY_PUBLISHED"));
        }
        self.stage8.confirm_prepared_deliverable_plan(
            auditor,
            plan.plan_digest,
            plan.preview_digest,
            expected,
            now,
        )?;
        // The single-use approval is consumed before the first publication byte.
        self.stage8
            .consume_export_approval(auditor, plan.plan_digest, plan.preview_digest)?;
        self.stage8.begin_publication(publication_intent);
        self.persist_snapshot()?;
        let publication = (|| -> Result<[u8; 32], OrchestratorError> {
            if recovering_partial {
                self.remove_legacy_sidecars(&export_dir)?;
            }
            for (name, bytes) in bundle.files() {
                self.write_publication_file(&export_dir.join(name), bytes, publication_intent)?;
            }
            let (_, observed) =
                self.verify_publication_layout(&export_dir, Some(passphrase.as_str()), false)?;
            Ok(observed)
        })();
        let observed = match publication {
            Ok(observed) => observed,
            Err(error) => {
                self.stage8.mark_publication_interrupted(publication_intent);
                let _ = self.persist_snapshot();
                return Err(error);
            }
        };
        let export_state =
            self.stage8
                .verify_published_publication(auditor, Some(observed), true)?;
        if export_state != ExportState::PublishedVerified {
            return Err(OrchestratorError::Workflow("PUBLICATION_UNVERIFIED"));
        }
        let now_mono_ms = self.time.monotonic_ms();
        self.stage8.begin_export_secret_lifecycle(now_mono_ms)?;
        let session = self
            .auth
            .open_export_secret_session_60s_with(
                passphrase.as_bytes(),
                deliverable.json_ref,
                now_mono_ms,
            )
            .inspect_err(|_| {
                self.stage8
                    .end_export_secret_session(aak_core::SecretEndReason::PublicationInterrupted);
            })?;
        self.export_handle = Some(session.secret_handle);
        self.notices.push(
            "Livrables chiffrés publiés et vérifiés par relecture ; fenêtre de secret prête."
                .into(),
        );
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
    /// The package set is accepted only when every artifact hash matches the approved artifact
    /// index **and** the internal package decrypts to the recorded readback. Anything else is
    /// recorded as partial and requires a new publication plan; no artifact is rewritten here.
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
        let new_layout = dir
            .join(report_publication::REPORT_PUBLICATION_SIGNATURE_FILE)
            .exists();
        let proof = if new_layout {
            self.verify_publication_layout(&dir, None, false)
                .ok()
                .map(|(_, index)| index)
        } else {
            let observed = fs::read(dir.join("ciphertext.bin"))
                .ok()
                .map(|bytes| sha256_digest(&bytes));
            observed.filter(|_| self.verify_legacy_export_package_at(&dir).is_ok())
        };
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
