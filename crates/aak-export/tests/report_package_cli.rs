//! U11 portable reader: verifies the shareable report package layout and extracts its entries.

use aak_export::publication::{
    artifact_index_digest, build_report_publication, publication_plan_digest,
    publication_preview_digest, redaction_policy_id, ReportAudienceArtifacts,
};
use aak_export::report_pkg::{ReportAudience, ReportPackageLimits, ReportPackageMetadata};
use aak_export::{SoftwareTestSigningAuthority, TrustAnchor};
use aak_ports::hex_encode;
use std::process::Command;

const SECRET: &str = "Correct#Report#Passphrase#9";

fn publication() -> aak_export::publication::ReportPublicationArtifacts {
    let internal = (
        b"{\"audience\":\"INTERNAL\",\"director\":\"Paul Durand\"}".to_vec(),
        b"# Rapport interne\n\nPaul Durand".to_vec(),
        b"%PDF-1.7\nPaul Durand\n%%EOF\n".to_vec(),
    );
    let shareable = (
        b"{\"audience\":\"SHAREABLE\",\"directorRole\":\"DIRECTOR\"}".to_vec(),
        b"# Rapport shareable\n\nO7 minimal".to_vec(),
        b"%PDF-1.7\nO7 minimal\n%%EOF\n".to_vec(),
    );
    let internal_artifacts = ReportAudienceArtifacts {
        json: &internal.0,
        markdown: &internal.1,
        pdf: &internal.2,
    };
    let shareable_artifacts = ReportAudienceArtifacts {
        json: &shareable.0,
        markdown: &shareable.1,
        pdf: &shareable.2,
    };
    let plan = publication_plan_digest(
        [0x33; 32],
        1,
        [0x22; 32],
        &internal_artifacts.entries(),
        &shareable_artifacts.entries(),
    );
    let preview = publication_preview_digest(&internal_artifacts, &shareable_artifacts);
    let internal_metadata = ReportPackageMetadata {
        audit_id: [0x11; 16],
        key_a_id: [0xA1; 16],
        ruleset_version: 1,
        ruleset_digest: [0x22; 32],
        report_digest: [0x33; 32],
        presentation_digest: aak_export::publication::report_presentation_digest(
            &internal_artifacts,
        ),
        redaction_policy_id: redaction_policy_id(ReportAudience::Internal).to_owned(),
        generated_at_utc_s: 1_700_000_000,
    };
    let shareable_metadata = ReportPackageMetadata {
        presentation_digest: aak_export::publication::report_presentation_digest(
            &shareable_artifacts,
        ),
        redaction_policy_id: redaction_policy_id(ReportAudience::Shareable).to_owned(),
        ..internal_metadata.clone()
    };
    build_report_publication(
        &SoftwareTestSigningAuthority::new(&[0x77; 32], 1_700_000_000, 1),
        &internal_metadata,
        &internal_artifacts.entries(),
        &shareable_metadata,
        &shareable_artifacts.entries(),
        ReportPackageLimits::TEST,
        &[0x42; 32],
        SECRET,
        plan,
        preview,
        1_700_000_100,
        "macOS 27.2.1 (26B131)",
    )
    .expect("publication")
}

#[test]
fn report_package_mode_verifies_and_extracts_the_shareable_entries() {
    let publication = publication();
    let dir = std::env::temp_dir().join(format!("aak_report_cli_{}", std::process::id()));
    let extract = dir.with_extension("extract");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&extract);
    std::fs::create_dir_all(&dir).expect("dir");
    for (name, bytes) in publication.files() {
        std::fs::write(dir.join(name), bytes).expect("file");
    }
    let authority = SoftwareTestSigningAuthority::new(&[0x77; 32], 1_700_000_000, 1);
    assert!(dir.join("trust-anchor.json").exists());
    let _anchor: TrustAnchor =
        serde_json::from_slice(&std::fs::read(dir.join("trust-anchor.json")).expect("anchor"))
            .expect("anchor json");
    let run = |passphrase: &str, extract: Option<&std::path::Path>| {
        let mut args = vec![
            "--report-package".to_owned(),
            "--dir".to_owned(),
            dir.to_str().expect("dir utf8").to_owned(),
            "--verifying-key".to_owned(),
            hex_encode(&authority.verifying_key().to_bytes()),
            "--passphrase-env".to_owned(),
            "AAK_TEST_REPORT_PASSPHRASE".to_owned(),
        ];
        if let Some(extract) = extract {
            args.push("--extract".to_owned());
            args.push(extract.to_str().expect("extract utf8").to_owned());
        }
        Command::new(env!("CARGO_BIN_EXE_aak-verify"))
            .args(args)
            .env("AAK_TEST_REPORT_PASSPHRASE", passphrase)
            .output()
            .expect("run reader")
    };
    let ok = run(SECRET, Some(&extract));
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let stdout = String::from_utf8_lossy(&ok.stdout);
    assert!(stdout.contains("\"mode\":\"REPORT_PACKAGE\""), "{stdout}");
    assert!(stdout.contains("\"integrity\":\"VERIFIED\""), "{stdout}");
    assert!(stdout.contains("\"internalOpened\":false"), "{stdout}");
    let extracted = std::fs::read_to_string(extract.join("report.json")).expect("extracted json");
    assert!(extracted.contains("SHAREABLE"));
    assert!(!extracted.contains("Paul Durand"));
    assert!(!extract.join("report.internal.aakp").exists());

    let tampered = {
        let mut bytes = std::fs::read(dir.join("report.shareable.aakp")).expect("package");
        bytes.push(0);
        bytes
    };
    std::fs::write(dir.join("report.shareable.aakp"), tampered).expect("tamper");
    let refused = run(SECRET, None);
    assert!(!refused.status.success());
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&extract);
}

#[test]
fn publication_readback_index_is_stable() {
    let first = ("a".to_owned(), [0x11u8; 32], 1u64);
    let second = ("b".to_owned(), [0x22u8; 32], 2u64);
    let forward = artifact_index_digest(&[first.clone(), second.clone()]);
    let reverse = artifact_index_digest(&[second, first]);
    assert_eq!(forward, reverse);
}
