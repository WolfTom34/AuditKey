//! E4 export pipeline: T1–T7, TEST signature, encryption, redaction, PDF guard, reader axes.

use aak_export::{
    build_package, build_package_x25519_t3, fingerprint, identity_from_seed, is_static_pdf,
    read_package, read_package_x25519_t3, render_report_pdf, verify_manifest_signature,
    verify_package, verify_preview, verify_reread, BindingChannel, DeliveryMode, ExportCategory,
    ExportError, ExportManifest, PdfSection, ReaderMode, ReaderRequest, RecipientIdentity,
    RecipientRole, RecipientStatus, SigningAuthority, SoftwareTestSigningAuthority, TrustAnchor,
    TrustStore, ENCRYPTION_PROFILE, SIGNATURE_PROFILE,
};
use ed25519_dalek::SigningKey;

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

fn encryption_key() -> [u8; 32] {
    [9u8; 32]
}

fn nonce() -> [u8; 12] {
    [1u8; 12]
}

fn manifest() -> ExportManifest {
    let mut manifest = ExportManifest::new(1, [0xAA; 32], [0xBB; 32]);
    manifest
        .add_file(
            "report.pdf",
            "application/pdf",
            ExportCategory::ReportPdf,
            b"%PDF-1.4\nBT (AAK) Tj ET\n%%EOF\n",
        )
        .expect("pdf");
    manifest
        .add_file(
            "report.json",
            "application/json",
            ExportCategory::ReportJson,
            b"{\"schema\":\"AAK-REPORT-V1\"}",
        )
        .expect("json");
    manifest
}

fn package() -> aak_export::ExportPackage {
    build_package(
        &manifest(),
        &signing_key(),
        &encryption_key(),
        &nonce(),
        DeliveryMode::Encrypted,
    )
    .expect("package")
}

#[test]
fn t1_t7_manifest_covers_all_required_categories() {
    let mut manifest = manifest();
    for (path, category) in [
        ("report.sig.json", ExportCategory::ReportSignature),
        ("attestation.json", ExportCategory::PublicAttestation),
        (
            "attestation.sig.json",
            ExportCategory::PublicAttestationSignature,
        ),
        ("evidence.json", ExportCategory::Evidence),
        ("facts.json", ExportCategory::Facts),
        ("audit.log", ExportCategory::AuditLog),
        ("annex.md", ExportCategory::Annex),
        ("content-manifest.json", ExportCategory::ContentManifest),
        (
            "content-manifest.sig.json",
            ExportCategory::ContentManifestSignature,
        ),
    ] {
        manifest
            .add_file(path, "application/octet-stream", category, b"x")
            .expect("category");
        assert!(manifest.contains(category));
    }
    assert!(manifest.json().contains("AAK-EXPORT-T1-T7-V1"));
    assert_eq!(manifest.digest(), manifest.digest());
}

#[test]
fn preview_equals_published_and_reread_are_exact() {
    assert_eq!(verify_preview([1; 32], [1; 32]), Ok(()));
    assert_eq!(
        verify_preview([1; 32], [2; 32]),
        Err(ExportError::PreviewMismatch)
    );
    assert_eq!(verify_reread([1; 32], [1; 32]), Ok(()));
    assert_eq!(
        verify_reread([1; 32], [2; 32]),
        Err(ExportError::HashMismatch)
    );
}

#[test]
fn redaction_refuses_secret_markers_and_invalid_paths() {
    let mut manifest = manifest();
    assert_eq!(
        manifest.add_file("leak.txt", "text/plain", ExportCategory::Annex, b"Dir#2026"),
        Err(ExportError::ForbiddenSecret)
    );
    assert_eq!(
        manifest.add_file("../escape.txt", "text/plain", ExportCategory::Annex, b"x"),
        Err(ExportError::InvalidPath)
    );
}

#[test]
fn signature_is_test_only_and_verifies() {
    assert!(SIGNATURE_PROFILE.contains("TEST"));
    let package = package();
    assert!(package.signature.statement_json.contains(SIGNATURE_PROFILE));
    assert_eq!(
        package.signature.fingerprint,
        fingerprint(&signing_key().verifying_key())
    );
    assert_eq!(
        verify_manifest_signature(
            &manifest().json().into_bytes(),
            &package.signature,
            &signing_key().verifying_key()
        ),
        Ok(())
    );
}

#[test]
fn external_delivery_is_always_encrypted_and_never_clear() {
    assert_eq!(
        build_package(
            &manifest(),
            &signing_key(),
            &encryption_key(),
            &nonce(),
            DeliveryMode::Clear
        ),
        Err(ExportError::ClearFallback)
    );
    let package = package();
    assert_eq!(package.descriptor.profile, ENCRYPTION_PROFILE);
    assert!(!package.ciphertext.windows(9).any(|w| w == b"report.pdf"));
}

#[test]
fn clear_fallback_is_refused_at_readback() {
    let mut package = package();
    package.descriptor.profile = "CLEAR".to_owned();
    assert_eq!(
        verify_package(
            &package,
            &signing_key().verifying_key(),
            &encryption_key(),
            &nonce()
        ),
        Err(ExportError::ClearFallback)
    );
}

#[test]
fn static_pdf_guard_rejects_active_content() {
    assert!(is_static_pdf(b"%PDF-1.4\nBT (AAK) Tj ET\n%%EOF\n"));
    assert!(!is_static_pdf(b"%PDF-1.4\n/JavaScript (alert(1))\n%%EOF\n"));
    assert!(!is_static_pdf(b"not a pdf"));
}

#[test]
fn reader_displays_axes_separately() {
    let axes = read_package(
        &package(),
        &signing_key().verifying_key(),
        &encryption_key(),
        &nonce(),
        ReaderRequest {
            mode: ReaderMode::ExternalSecret,
            os_qualified: true,
            auditor_code_present: false,
        },
    )
    .expect("reader");
    assert_eq!(axes.integrity, "VERIFIED");
    assert_eq!(axes.identity, "TEST_SOFTWARE");
    assert_eq!(axes.trust, "NOT_QUALIFIED");
    assert_eq!(axes.time, "NOT_VERIFIED");
    assert_eq!(axes.freshness, "UNKNOWN");
    assert_eq!(axes.disclosure, "CLEAR_REPORT");
}

#[test]
fn reader_never_requests_an_auditor_code() {
    assert_eq!(
        read_package(
            &package(),
            &signing_key().verifying_key(),
            &encryption_key(),
            &nonce(),
            ReaderRequest {
                mode: ReaderMode::ExternalSecret,
                os_qualified: true,
                auditor_code_present: true,
            },
        ),
        Err(ExportError::AuditorCodeForbidden)
    );
}

#[test]
fn portable_reader_is_assisted_or_deferred_never_installed() {
    assert_eq!(
        read_package(
            &package(),
            &signing_key().verifying_key(),
            &encryption_key(),
            &nonce(),
            ReaderRequest {
                mode: ReaderMode::Portable,
                os_qualified: true,
                auditor_code_present: false,
            },
        ),
        Err(ExportError::PortableInstallForbidden)
    );
}

#[test]
fn unqualified_os_is_unavailable() {
    assert_eq!(
        read_package(
            &package(),
            &signing_key().verifying_key(),
            &encryption_key(),
            &nonce(),
            ReaderRequest {
                mode: ReaderMode::ExternalSecret,
                os_qualified: false,
                auditor_code_present: false,
            },
        ),
        Err(ExportError::UnqualifiedOs)
    );
}

#[test]
fn full_report_pdf_is_static_multipage_and_binds_the_json_digest() {
    let sections = vec![
        PdfSection {
            title: "Couverture".into(),
            lines: vec!["Couverture hôte: 18/25 · seuil atteint=true".into()],
        },
        PdfSection {
            title: "Constats".into(),
            lines: (1..=60)
                .map(|index| format!("H{:02} · constat de démonstration", index % 26 + 1))
                .collect(),
        },
    ];
    let digest = [0xAB; 32];
    let pdf = render_report_pdf("Rapport AAK", &sections, &digest);
    assert!(is_static_pdf(&pdf));
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.starts_with("%PDF-1.7"));
    assert!(text.contains("Empreinte SHA-256 du JSON"));
    assert!(text.contains("abababab"));
    assert!(text.matches("/Type /Page ").count() >= 2);
}

#[test]
fn t3_identity_bound_package_exposes_separate_trust_axes_and_recipient_binding() {
    let now = 1_700_000_000;
    let authority = SoftwareTestSigningAuthority::new(&[7u8; 32], now, 1);
    let identity = authority.identity().expect("identity").clone();
    let mut store = TrustStore::new();
    store
        .install_anchor(TrustAnchor::from_identity(&identity), now)
        .expect("anchor");
    let recipient_key = identity_from_seed(&[9u8; 32]).expect("recipient");
    let recipient = RecipientIdentity {
        fingerprint: [0x33; 32],
        role: RecipientRole::ExternalAuditor,
        binding_proof_ref: "independent-proof".into(),
        bound_at_utc_s: now,
        channel: BindingChannel::IndependentVerified,
        status: RecipientStatus::Active,
    };
    let package = build_package_x25519_t3(
        &manifest(),
        &authority,
        &recipient_key.to_public(),
        Some(&recipient),
    )
    .expect("t3 package");
    assert!(package.signature.identity.is_some());
    assert!(package.recipient.is_some());

    let axes = read_package_x25519_t3(
        &package,
        &authority.verifying_key(),
        &recipient_key,
        &store,
        now,
        ReaderRequest {
            mode: ReaderMode::ExternalSecret,
            os_qualified: true,
            auditor_code_present: false,
        },
    )
    .expect("t3 read");
    assert_eq!(axes.integrity, "VERIFIED");
    assert_eq!(axes.identity, "TEST_SOFTWARE");
    assert_eq!(axes.trust, "TRUSTED_TEST");
    assert_eq!(axes.time, "TIME_VERIFIED");
    assert_eq!(axes.freshness, "168H");

    let outdated = read_package_x25519_t3(
        &package,
        &authority.verifying_key(),
        &recipient_key,
        &store,
        identity.trust_until_utc_s,
        ReaderRequest {
            mode: ReaderMode::ExternalSecret,
            os_qualified: true,
            auditor_code_present: false,
        },
    )
    .expect("historical read");
    assert_eq!(outdated.trust, "TRUST_OUTDATED");
    assert_eq!(outdated.freshness, "OUTDATED");

    let mut unbound = recipient;
    unbound.channel = BindingChannel::ImportedFile;
    let refused = build_package_x25519_t3(
        &manifest(),
        &authority,
        &recipient_key.to_public(),
        Some(&unbound),
    );
    assert_eq!(refused, Err(ExportError::TrustRejected));
}
