//! Deterministic JSON/Markdown host deliverable written to `Clé A` and verified by readback.
//!
//! The corpus does not specify a cryptographic signature algorithm or key-management contract for
//! V1 deliverables. This module therefore emits an explicit `SHA256-DIGEST-ONLY-V0` integrity
//! marker and records the signature policy as unresolved, instead of inventing a signature scheme.
//!
//! Deliverables are per host: the file stem binds the full `audit_id` and `asset_id`, so two hosts
//! of the same mission never overwrite each other. `ArtifactRef.revision == 0` means "written and
//! readback-verified on `Clé A` but not yet committed through `StoreRecoveryPort`"; Phase 7 replaces
//! it with the store-returned revision.

use aak_ports::{
    hex_encode, sha256_digest, ArtifactKind, ArtifactRef, AssetId, AuditId, CapabilitySupport,
    DataQuality, EnvironmentMode, EvidenceOrigin, HostControlId, KeyAStatus, OriginTag, PortError,
};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Versioned schema identifier of the host deliverable.
pub const DELIVERABLE_SCHEMA: &str = "AAK-HOST-DELIVERABLE-V1";

/// Error code returned when a simulated record is asked to be published in production.
pub const SIMULATED_FORBIDDEN_IN_PRODUCTION: u16 = 999;

/// One collected `(host, control)` record included in the deliverable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ControlRecord {
    /// Host asset identifier (Stage 7 coverage unit).
    pub asset_id: AssetId,
    /// Collection run identifier; an interrupted run never replaces a completed one.
    pub run_id: u64,
    /// Control identifier (`H01..H09` for `M01..M03`).
    pub control: HostControlId,
    /// Execution/capability status observed during collection.
    pub support: CapabilitySupport,
    /// Data quality axis (separate from compliance).
    pub quality: DataQuality,
    /// Normalized observation code consumed by the rules engine.
    pub observation_code: u32,
    /// Persisted evidence artifact reference (real revision after `StoreRecoveryPort` commit).
    pub evidence_ref: ArtifactRef,
    /// Provenance (`Real` vs `Simulated`).
    pub origin: EvidenceOrigin,
}

/// Result of a verified deliverable write on `Clé A`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VerifiedDeliverable {
    /// Verified JSON artifact reference.
    pub json_ref: ArtifactRef,
    /// Verified Markdown artifact reference.
    pub markdown_ref: ArtifactRef,
    /// Number of control records included.
    pub control_count: usize,
    /// Host asset identifier bound to the deliverable.
    pub asset_id: AssetId,
}

fn support_label(support: CapabilitySupport) -> &'static str {
    match support {
        CapabilitySupport::AvailableVerified => "AVAILABLE_VERIFIED",
        CapabilitySupport::SpecifiedNotDelivered => "SPECIFIED_NOT_DELIVERED",
        CapabilitySupport::ImplementedUntested => "IMPLEMENTED_UNTESTED",
        CapabilitySupport::SimulatedTestOnly => "SIMULATED_TEST_ONLY",
        CapabilitySupport::Declared => "DECLARED",
        CapabilitySupport::Unavailable { .. } => "UNAVAILABLE",
        CapabilitySupport::NotApplicableWithReason { .. } => "NOT_APPLICABLE_WITH_REASON",
    }
}

fn support_reason(support: CapabilitySupport) -> u16 {
    match support {
        CapabilitySupport::Unavailable { reason_code }
        | CapabilitySupport::NotApplicableWithReason { reason_code } => reason_code,
        CapabilitySupport::AvailableVerified
        | CapabilitySupport::SpecifiedNotDelivered
        | CapabilitySupport::ImplementedUntested
        | CapabilitySupport::SimulatedTestOnly
        | CapabilitySupport::Declared => 0,
    }
}

fn quality_label(quality: DataQuality) -> &'static str {
    match quality {
        DataQuality::Valid => "VALID",
        DataQuality::Partial => "PARTIAL",
        DataQuality::Unknown => "UNKNOWN",
    }
}

fn origin_label(origin: EvidenceOrigin) -> &'static str {
    match origin {
        EvidenceOrigin::Real => "REAL",
        EvidenceOrigin::Simulated { .. } => "SIMULATED",
    }
}

fn artifact_kind_label(kind: ArtifactKind) -> &'static str {
    match kind {
        ArtifactKind::StateSnapshot => "STATE_SNAPSHOT",
        ArtifactKind::NetworkEvidence => "NETWORK_EVIDENCE",
        ArtifactKind::HostEvidence => "HOST_EVIDENCE",
        ArtifactKind::ReportProjection => "REPORT_PROJECTION",
        ArtifactKind::DeliverablePackage => "DELIVERABLE_PACKAGE",
        ArtifactKind::ActivationRecord => "ACTIVATION_RECORD",
        ArtifactKind::Declaration => "DECLARATION",
        ArtifactKind::ClosureRecord => "CLOSURE_RECORD",
    }
}

fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out
}

fn control_code(control: HostControlId) -> String {
    format!("H{:02}", (control as u8) + 1)
}

fn combined_origin(records: &[ControlRecord]) -> &'static str {
    let real = records
        .iter()
        .any(|record| matches!(record.origin, EvidenceOrigin::Real));
    let simulated = records
        .iter()
        .any(|record| matches!(record.origin, EvidenceOrigin::Simulated { .. }));
    match (real, simulated) {
        (true, true) => "MIXED",
        (false, true) => "SIMULATED",
        (true, false) => "REAL",
        (false, false) => "UNKNOWN",
    }
}

/// Renders the canonical JSON deliverable (deterministic control ordering, no secrets).
#[must_use]
pub fn render_json(
    audit_id: AuditId,
    asset_id: AssetId,
    generated_at_utc_s: u64,
    records: &[ControlRecord],
) -> String {
    let mut sorted = records.to_vec();
    sorted.sort_by_key(|record| record.control as u8);
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str(&format!("  \"schema\": \"{DELIVERABLE_SCHEMA}\",\n"));
    out.push_str(&format!(
        "  \"audit_id\": \"{}\",\n",
        hex_encode(&audit_id.0)
    ));
    out.push_str(&format!(
        "  \"asset_id\": \"{}\",\n",
        hex_encode(&asset_id.0)
    ));
    out.push_str(&format!(
        "  \"generated_at_utc_s\": {generated_at_utc_s},\n"
    ));
    out.push_str(&format!(
        "  \"origin\": \"{}\",\n",
        combined_origin(records)
    ));
    out.push_str("  \"signature\": \"SHA256-DIGEST-ONLY-V0\",\n");
    out.push_str("  \"signature_policy\": \"UNRESOLVED_IN_CORPUS\",\n");
    out.push_str("  \"controls\": [\n");
    for (index, record) in sorted.iter().enumerate() {
        let comma = if index + 1 == sorted.len() { "" } else { "," };
        out.push_str(&format!(
            "    {{\"asset_id\":\"{}\",\"run_id\":{},\"control\":\"{}\",\"support\":\"{}\",\"reason_code\":{},\"quality\":\"{}\",\"observation_code\":{},\"origin\":\"{}\",\"evidence_sha256\":\"{}\",\"evidence_revision\":{},\"evidence_kind\":\"{}\",\"evidence_len_kb\":{}}}{}\n",
            hex_encode(&record.asset_id.0),
            record.run_id,
            control_code(record.control),
            support_label(record.support),
            support_reason(record.support),
            quality_label(record.quality),
            record.observation_code,
            origin_label(record.origin),
            hex_encode(&record.evidence_ref.sha256),
            record.evidence_ref.revision,
            artifact_kind_label(record.evidence_ref.kind),
            record.evidence_ref.len_kb,
            comma
        ));
    }
    out.push_str("  ]\n}\n");
    out
}

/// Renders the Markdown deliverable (same records, human-readable).
#[must_use]
pub fn render_markdown(
    audit_id: AuditId,
    asset_id: AssetId,
    generated_at_utc_s: u64,
    records: &[ControlRecord],
) -> String {
    let mut sorted = records.to_vec();
    sorted.sort_by_key(|record| record.control as u8);
    let mut out = String::new();
    out.push_str("# Alliance Audit Key — Relevé poste (M01–M03)\n\n");
    out.push_str(&format!(
        "- Mission : `{}`\n- Poste : `{}`\n- Généré (UTC) : `{}`\n- Schéma : `{DELIVERABLE_SCHEMA}`\n- Origine : `{}`\n- Intégrité : `SHA256-DIGEST-ONLY-V0` (politique de signature non arbitrée)\n\n",
        hex_encode(&audit_id.0),
        hex_encode(&asset_id.0),
        generated_at_utc_s,
        combined_origin(records)
    ));
    out.push_str(
        "| Contrôle | Run | Support | Motif | Qualité | Origine | Observation | Preuve SHA-256 | Rév. |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|---|---|\n");
    for record in &sorted {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | `{}` | {} |\n",
            control_code(record.control),
            record.run_id,
            support_label(record.support),
            support_reason(record.support),
            quality_label(record.quality),
            origin_label(record.origin),
            record.observation_code,
            hex_encode(&record.evidence_ref.sha256),
            record.evidence_ref.revision
        ));
    }
    out.push_str("\n> Limite : collecte locale en lecture seule, hors-ligne. Aucun secret, aucune clé de récupération, aucun contenu personnel.\n");
    out
}

fn tmp_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("deliverable");
    path.with_file_name(format!("{name}.tmp.{}", std::process::id()))
}

#[cfg(unix)]
fn sync_directory(dir: &Path) -> Result<(), PortError> {
    File::open(dir)
        .and_then(|handle| handle.sync_all())
        .map_err(|_| PortError::IntegrityOrStorageFailure)
}

#[cfg(not(unix))]
fn sync_directory(_dir: &Path) -> Result<(), PortError> {
    // Windows does not expose directory fsync through `std`; file `sync_all` before rename plus
    // SHA-256 readback remains the durability contract for this V0 adapter.
    Ok(())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<[u8; 32], PortError> {
    let expected = sha256_digest(bytes);
    let tmp = tmp_path(path);
    let _ = std::fs::remove_file(&tmp);
    let mut renamed = false;
    let result = (|| -> Result<(), PortError> {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp)
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
        drop(file);
        std::fs::rename(&tmp, path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        renamed = true;
        sync_directory(path.parent().ok_or(PortError::IntegrityOrStorageFailure)?)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
        if renamed {
            // Never leave an unproven artifact under its canonical name.
            let _ = std::fs::remove_file(path);
        }
        return result.map(|()| expected);
    }
    // Mandatory readback verification after the atomic rename.
    let mut readback = Vec::with_capacity(bytes.len());
    let verified = File::open(path)
        .and_then(|mut handle| handle.read_to_end(&mut readback))
        .map(|_| readback.len() == bytes.len() && sha256_digest(&readback) == expected)
        .unwrap_or(false);
    if !verified {
        let _ = std::fs::remove_file(path);
        return Err(PortError::IntegrityOrStorageFailure);
    }
    Ok(expected)
}

fn artifact_ref(sha256: [u8; 32], len: usize, origin_tag: OriginTag) -> ArtifactRef {
    ArtifactRef {
        sha256,
        revision: 0,
        len_kb: u16::try_from(len.saturating_add(1023) / 1024).unwrap_or(u16::MAX),
        origin_tag,
        kind: ArtifactKind::DeliverablePackage,
    }
}

fn deliverable_stem(audit_id: AuditId, asset_id: AssetId) -> String {
    format!(
        "audit_{}_{}",
        hex_encode(&audit_id.0),
        hex_encode(&asset_id.0)
    )
}

/// Writes the JSON and Markdown deliverables to `key_a_dir` and verifies both by SHA-256 readback.
///
/// Invariants:
/// - `key_a_status.integrity_verified` must be true (a bare existing directory is not `Clé A`).
/// - In `EnvironmentMode::Production`, any `Simulated` record is refused.
/// - Files are written as `.tmp` with `create_new`, `fsync`, atomic `rename`, directory `fsync`,
///   then readback-verified. The file stem binds the full `audit_id` and `asset_id`.
///
/// # Errors
/// Returns [`PortError::KeyAAbsentOrInvalid`] if `Clé A` is not verified, or
/// [`PortError::IntegrityOrStorageFailure`] if a write or readback verification fails.
pub fn write_and_verify_deliverable(
    key_a_dir: &Path,
    key_a_status: KeyAStatus,
    mode: EnvironmentMode,
    audit_id: AuditId,
    asset_id: AssetId,
    generated_at_utc_s: u64,
    records: &[ControlRecord],
) -> Result<VerifiedDeliverable, PortError> {
    if !key_a_status.integrity_verified || !key_a_dir.is_dir() {
        return Err(PortError::KeyAAbsentOrInvalid);
    }
    if !key_a_status.origin.is_allowed_in(mode) {
        return Err(PortError::KeyAAbsentOrInvalid);
    }
    if mode == EnvironmentMode::Production
        && records
            .iter()
            .any(|record| matches!(record.origin, EvidenceOrigin::Simulated { .. }))
    {
        return Err(PortError::CapabilityUnavailable(
            SIMULATED_FORBIDDEN_IN_PRODUCTION,
        ));
    }
    if records.iter().any(|record| record.asset_id != asset_id) {
        return Err(PortError::IntegrityOrStorageFailure);
    }
    let mut keys: Vec<(AssetId, u8)> = records
        .iter()
        .map(|record| (record.asset_id, record.control as u8))
        .collect();
    keys.sort();
    if keys.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(PortError::IntegrityOrStorageFailure);
    }
    let stem = deliverable_stem(audit_id, asset_id);
    let json_path = key_a_dir.join(format!("{stem}.json"));
    let markdown_path = key_a_dir.join(format!("{stem}.md"));
    let json = render_json(audit_id, asset_id, generated_at_utc_s, records);
    let markdown = render_markdown(audit_id, asset_id, generated_at_utc_s, records);

    let json_sha = write_atomic(&json_path, json.as_bytes())?;
    let markdown_sha = match write_atomic(&markdown_path, markdown.as_bytes()) {
        Ok(sha) => sha,
        Err(error) => {
            let _ = std::fs::remove_file(&json_path);
            return Err(error);
        }
    };

    let origin_tag = if records
        .iter()
        .all(|record| matches!(record.origin, EvidenceOrigin::Real))
    {
        OriginTag::Real
    } else {
        OriginTag::Simulated
    };
    Ok(VerifiedDeliverable {
        json_ref: artifact_ref(json_sha, json.len(), origin_tag),
        markdown_ref: artifact_ref(markdown_sha, markdown.len(), origin_tag),
        control_count: records.len(),
        asset_id,
    })
}

/// Returns the expected JSON path for an audit and asset identifier.
#[must_use]
pub fn deliverable_json_path(key_a_dir: &Path, audit_id: AuditId, asset_id: AssetId) -> PathBuf {
    key_a_dir.join(format!("{}.json", deliverable_stem(audit_id, asset_id)))
}

/// Exposes the JSON escape helper for tests and future text fields.
#[must_use]
pub fn escape_json_text(value: &str) -> String {
    json_escape(value)
}
