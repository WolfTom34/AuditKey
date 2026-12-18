use super::closure::closure_timestamp;
use super::stage7::module_budget_exceeded;
use super::*;
use aak_core::{ActionBusinessState, AuditorDesignationKind, HandoverStatus, PerceivedRiskLevel};
use aak_ports::RemediationPort;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

/// Test adapter that generates a one-time recovery key after REM09.
struct RecoveryKeyAdapter {
    inner: SimNetworkHostRemediationAdapter,
    key: Option<zeroize::Zeroizing<Vec<u8>>>,
}

impl RecoveryKeyAdapter {
    fn new() -> Self {
        Self {
            inner: SimNetworkHostRemediationAdapter::new(
                EnvironmentMode::Test,
                aak_ports::TargetOs::Windows,
                0,
            ),
            key: Some(zeroize::Zeroizing::new(
                b"123456-789012-345678-901234-567890-123456-789012-345678".to_vec(),
            )),
        }
    }
}

impl RemediationPort for RecoveryKeyAdapter {
    fn remediation_support(
        &self,
        remediation: aak_ports::EcRemediationId,
        os: aak_ports::TargetOs,
    ) -> aak_ports::CapabilitySupport {
        self.inner.remediation_support(remediation, os)
    }

    fn execute_ec_remediation(
        &mut self,
        approval: &mut SingleUseEcApproval,
        target: &aak_ports::EcTargetParams,
        current_before_digest: [u8; 32],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<aak_ports::EvidenceRef, PortError> {
        self.inner
            .execute_ec_remediation(approval, target, current_before_digest, budget, cancel)
    }

    fn verify_remediation_independently(
        &self,
        remediation: aak_ports::EcRemediationId,
        target: &aak_ports::EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.inner
            .verify_remediation_independently(remediation, target, budget)
    }

    fn read_pre_state(
        &self,
        remediation: aak_ports::EcRemediationId,
        target: &aak_ports::EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<([u8; 32], Vec<u8>), PortError> {
        self.inner.read_pre_state(remediation, target, budget)
    }

    fn rollback_ec_remediation(
        &mut self,
        remediation: aak_ports::EcRemediationId,
        target: &aak_ports::EcTargetParams,
        before_state: &[u8],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.inner
            .rollback_ec_remediation(remediation, target, before_state, budget, cancel)
    }

    fn take_generated_secret(&mut self) -> Option<zeroize::Zeroizing<Vec<u8>>> {
        self.key.take()
    }
}

/// Test adapter whose execute fails after the approval is consumed.
struct FailingExecuteAdapter(SimNetworkHostRemediationAdapter);

impl RemediationPort for FailingExecuteAdapter {
    fn remediation_support(
        &self,
        remediation: aak_ports::EcRemediationId,
        os: aak_ports::TargetOs,
    ) -> aak_ports::CapabilitySupport {
        self.0.remediation_support(remediation, os)
    }

    fn execute_ec_remediation(
        &mut self,
        _approval: &mut SingleUseEcApproval,
        _target: &aak_ports::EcTargetParams,
        _current_before_digest: [u8; 32],
        _budget: ExecutionBudget,
        _cancel: &CancelToken,
    ) -> Result<aak_ports::EvidenceRef, PortError> {
        Err(PortError::BudgetExceeded)
    }

    fn verify_remediation_independently(
        &self,
        remediation: aak_ports::EcRemediationId,
        target: &aak_ports::EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.0
            .verify_remediation_independently(remediation, target, budget)
    }

    fn read_pre_state(
        &self,
        remediation: aak_ports::EcRemediationId,
        target: &aak_ports::EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<([u8; 32], Vec<u8>), PortError> {
        self.0.read_pre_state(remediation, target, budget)
    }

    fn rollback_ec_remediation(
        &mut self,
        remediation: aak_ports::EcRemediationId,
        target: &aak_ports::EcTargetParams,
        before_state: &[u8],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.0
            .rollback_ec_remediation(remediation, target, before_state, budget, cancel)
    }
}

/// Test adapter whose rollback readback always reports the pre-state as not restored.
struct FailingRollbackAdapter(SimNetworkHostRemediationAdapter);

impl RemediationPort for FailingRollbackAdapter {
    fn remediation_support(
        &self,
        remediation: aak_ports::EcRemediationId,
        os: aak_ports::TargetOs,
    ) -> aak_ports::CapabilitySupport {
        self.0.remediation_support(remediation, os)
    }

    fn execute_ec_remediation(
        &mut self,
        approval: &mut SingleUseEcApproval,
        target: &aak_ports::EcTargetParams,
        current_before_digest: [u8; 32],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<aak_ports::EvidenceRef, PortError> {
        self.0
            .execute_ec_remediation(approval, target, current_before_digest, budget, cancel)
    }

    fn verify_remediation_independently(
        &self,
        remediation: aak_ports::EcRemediationId,
        target: &aak_ports::EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.0
            .verify_remediation_independently(remediation, target, budget)
    }

    fn read_pre_state(
        &self,
        remediation: aak_ports::EcRemediationId,
        target: &aak_ports::EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<([u8; 32], Vec<u8>), PortError> {
        self.0.read_pre_state(remediation, target, budget)
    }

    fn rollback_ec_remediation(
        &mut self,
        remediation: aak_ports::EcRemediationId,
        target: &aak_ports::EcTargetParams,
        before_state: &[u8],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let mut output =
            self.0
                .rollback_ec_remediation(remediation, target, before_state, budget, cancel)?;
        output.observation_code = 0;
        Ok(output)
    }
}

static COUNTER: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "aak_tauri_test_{}_{}_{}",
        std::process::id(),
        id,
        label
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn has_activation_record(orchestrator: &MissionOrchestrator) -> bool {
    fs::read_dir(&orchestrator.config.key_a_dir)
        .expect("key A commits")
        .flatten()
        .any(|entry| {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                return false;
            };
            if !name.starts_with("commit_") || !name.ends_with(".rec") {
                return false;
            }
            fs::read(entry.path())
                .ok()
                .and_then(|bytes| bytes.get(4).copied())
                .is_some_and(|kind| kind == 6)
        })
}

fn config() -> MissionConfig {
    MissionConfig {
        audit_id: AuditId([0x11; 16]),
        key_a_id: OperationalKeyAId([0xA1; 16]),
        asset_id: AssetId([0x42; 16]),
        key_a_dir: temp_dir("key_a"),
        key_a_root: None,
        key_b_dir: temp_dir("key_b"),
        envelope_id_expected: "ENV-2026-001".into(),
        environment: EnvironmentMode::Test,
        target_os: aak_ports::TargetOs::MacOs,
        target_build: "TEST macOS".to_owned(),
        network_mode: NetworkMode::Simulated,
        collector_mode: CollectorMode::Simulated,
        free_bytes_available: 10 * 1024 * 1024,
        backup_b_real_test: false,
        closure_profile: ClosureProfile::Demo,
    }
}

#[test]
fn simulated_network_mode_is_refused_in_production() {
    let mut config = config();
    config.network_mode = NetworkMode::Simulated;
    config.environment = EnvironmentMode::Production;
    config.collector_mode = CollectorMode::Auto;
    assert!(matches!(
        MissionOrchestrator::new(config),
        Err(OrchestratorError::Workflow(
            "NETWORK_SIMULATED_IN_PRODUCTION"
        ))
    ));
}

fn encrypted_mission() -> (MissionConfig, aak_order_keygen::GeneratedOrderKey) {
    use aak_order_keygen::{encrypt_order_for_public_key, generate_order_key};

    let mission = config();
    let payload = fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/ALIGNMENT-V3/test-vectors/valid/commande.json"),
    )
    .expect("valid order");
    let key = generate_order_key().expect("key");
    let ciphertext = encrypt_order_for_public_key(&key.public_key, &payload).expect("encrypt");
    fs::create_dir_all(mission.key_a_dir.join("order")).expect("order dir");
    fs::write(mission.key_a_dir.join("order/commande.age"), ciphertext).expect("ciphertext");
    fs::write(
        mission.key_a_dir.join("order/order-identity.age"),
        &key.encrypted_identity,
    )
    .expect("identity");
    (mission, key)
}

fn unlock_with(
    orchestrator: &mut MissionOrchestrator,
    password: &[u8],
) -> Result<UiProjection, OrchestratorError> {
    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::OrderPassphrase, password)
        .expect("password handle");
    orchestrator.dispatch(UiEvent::Stage3UnlockOrder {
        order_passphrase: handle,
    })
}

#[test]
fn report_digest_binds_identity_parc_and_ec() {
    let base = MissionOrchestrator::new(config())
        .expect("base")
        .build_report_candidate()
        .expect("candidate")
        .digest();
    assert_eq!(
        base,
        MissionOrchestrator::new(config())
            .expect("fresh")
            .build_report_candidate()
            .expect("fresh candidate")
            .digest(),
        "binding digests must be deterministic"
    );

    let mut identity = MissionOrchestrator::new(config()).expect("identity");
    identity.order.recap = Some(crate::order::OrderRecap {
        order_id: "TEST-ORDER-0001".into(),
        company: "Menuiserie Durand SAS".into(),
        director: "Paul Durand".into(),
        contract_reference: "CTR-TEST-0001".into(),
        documents: 1,
        product: "AAK-V1".into(),
        license_days: 365,
    });
    assert_ne!(
        identity
            .build_report_candidate()
            .expect("identity candidate")
            .digest(),
        base
    );

    let mut parc = MissionOrchestrator::new(config()).expect("parc");
    parc.parc.add_room("Atelier").expect("room");
    assert_ne!(
        parc.build_report_candidate()
            .expect("parc candidate")
            .digest(),
        base
    );

    let mut hosts = MissionOrchestrator::new(config()).expect("hosts");
    hosts
        .host_sessions
        .include_host(&mut hosts.host_soa, AssetId([0x55; 16]), "Poste test", 1)
        .expect("host");
    assert_ne!(
        hosts
            .build_report_candidate()
            .expect("hosts candidate")
            .digest(),
        base
    );

    let mut ec = MissionOrchestrator::new(config()).expect("ec");
    ec.ec_outcomes.push(EcOutcome {
        remediation: aak_ports::EcRemediationId::Rem01EnableFirewall,
        status: aak_core::RemediationLifecycleStatus::VerifiedSuccess,
        verified: true,
        rolled_back: false,
        evidence_sha: [0x77; 32],
    });
    assert_ne!(
        ec.build_report_candidate().expect("ec candidate").digest(),
        base
    );
}

#[test]
fn report_key_is_stable_across_restart_and_mission_scoped() {
    let mission = config();
    let expected = {
        let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
        orchestrator.persist_snapshot().expect("snapshot");
        *orchestrator.report_key()
    };
    let mut orchestrator = MissionOrchestrator::open_existing(mission).expect("reopen");
    assert_eq!(*orchestrator.report_key(), expected);
    orchestrator.zeroize_report_key();
    assert_eq!(*orchestrator.report_key(), [0u8; 32]);

    let mut other = config();
    other.audit_id = AuditId([0x12; 16]);
    let other_key = {
        let orchestrator = MissionOrchestrator::new(other).expect("other mission");
        *orchestrator.report_key()
    };
    assert_ne!(other_key, expected);
}

#[test]
fn encrypted_order_is_unlocked_with_the_command_password() {
    let (mission, key) = encrypted_mission();

    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    assert_eq!(
        orchestrator.projection().order_status,
        "ORDER_PASSPHRASE_REQUIRED"
    );

    let wrong = orchestrator
        .submit_secret_ui(
            SecretPurpose::OrderPassphrase,
            b"wrong-password-0000000000000000000000000000",
        )
        .expect("wrong handle");
    assert_eq!(
        orchestrator
            .dispatch(UiEvent::Stage3UnlockOrder {
                order_passphrase: wrong
            })
            .expect("wrong attempt")
            .order_status,
        "ORDER_DECRYPT_FAILED"
    );
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage3UnlockOrder {
            order_passphrase: wrong
        }),
        Err(OrchestratorError::Port(PortError::InvalidSecretHandle))
    ));

    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::OrderPassphrase, key.password.as_bytes())
        .expect("password handle");
    let projection = orchestrator
        .dispatch(UiEvent::Stage3UnlockOrder {
            order_passphrase: handle,
        })
        .expect("unlock");
    assert_eq!(projection.order_status, "VERIFIED");
    assert_eq!(
        projection.order_recap.expect("recap").company,
        "Menuiserie Durand SAS"
    );

    drop(orchestrator);
    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    assert_eq!(
        reopened.projection().order_status,
        "ORDER_PASSPHRASE_REQUIRED",
        "the password must be requested again after a restart"
    );
    let projection = unlock_with(&mut reopened, key.password.as_bytes()).expect("re-unlock");
    assert_eq!(projection.order_status, "VERIFIED");

    let snapshot =
        String::from_utf8(reopened.snapshot_dto().to_json().expect("snapshot json")).expect("utf8");
    assert!(!snapshot.contains("Menuiserie Durand SAS"));
    assert!(!snapshot.contains(key.password.as_str()));
}

#[test]
fn encrypted_order_can_be_unlocked_after_activation_and_detects_changes() {
    use aak_order_keygen::encrypt_order_for_public_key;

    let (mission, key) = encrypted_mission();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    unlock_with(&mut orchestrator, key.password.as_bytes()).expect("unlock");
    orchestrator
        .dispatch(UiEvent::Activate {
            envelope_id: "ENV-2026-001".into(),
        })
        .expect("activation");
    assert!(orchestrator.order_digest_at_activation.is_some());
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission.clone()).expect("reopen");
    assert_eq!(
        reopened.projection().order_status,
        "ORDER_PASSPHRASE_REQUIRED"
    );
    assert_eq!(
        unlock_with(&mut reopened, key.password.as_bytes())
            .expect("unlock after restart")
            .order_status,
        "VERIFIED"
    );
    drop(reopened);

    let payload = fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/ALIGNMENT-V3/test-vectors/valid/commande.json"),
    )
    .expect("valid order");
    let modified = String::from_utf8(payload)
        .expect("utf8")
        .replace("Menuiserie Durand SAS", "Menuiserie Durand SARL");
    let ciphertext =
        encrypt_order_for_public_key(&key.public_key, modified.as_bytes()).expect("re-encrypt");
    fs::write(mission.key_a_dir.join("order/commande.age"), ciphertext).expect("tamper");

    let mut tampered = MissionOrchestrator::open_existing(mission).expect("reopen tampered");
    assert_eq!(
        unlock_with(&mut tampered, key.password.as_bytes())
            .expect("unlock tampered")
            .order_status,
        "ORDER_CHANGED_AFTER_ACTIVATION"
    );
}

#[test]
fn order_unlock_refuses_non_order_handles_and_plain_missions() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let passphrase = orchestrator
        .submit_secret_ui(
            SecretPurpose::OrderPassphrase,
            b"password-000000000000000000000000000000",
        )
        .expect("handle");
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage3UnlockOrder {
            order_passphrase: passphrase
        }),
        Err(OrchestratorError::Workflow("ORDER_UNLOCK_NOT_REQUIRED"))
    ));

    let director = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"12345678")
        .expect("director handle");
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage3UnlockOrder {
            order_passphrase: director
        }),
        Err(OrchestratorError::Unauthorized)
    ));
}

#[test]
fn secret_purpose_codes_and_slots_are_stable() {
    use SecretPurpose::{
        AuditorCode, BackupPassphrase, DirectorCode, ExportSecret, KeyPassphrase, OrderPassphrase,
        RecoveryKey,
    };
    for (purpose, code, slot, role) in [
        (DirectorCode, 1, 0, 1),
        (AuditorCode, 2, 1, 2),
        (ExportSecret, 3, 3, 2),
        (KeyPassphrase, 4, 3, 1),
        (BackupPassphrase, 5, 3, 1),
        (RecoveryKey, 6, 2, 2),
        (OrderPassphrase, 7, 3, 1),
    ] {
        assert_eq!(purpose.code(), code);
        assert_eq!(SecretPurpose::try_from(code).expect("code"), purpose);
        assert_eq!(purpose.slot(), slot);
        assert_eq!(purpose.role_tag(), role);
        assert_eq!(purpose.kind(), code);
    }
}

#[test]
fn declared_targets_are_imported_validated_and_refused_out_of_scope() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    assert_eq!(orchestrator.projection().phase, MissionPhase::Network);

    let content =
        b"version = 1\n\n[[asset]]\nlabel = \"NAS\"\nipv4 = \"192.168.50.30\"\nports = [445]\n";
    orchestrator.stage5.authorized_cidrs = [None; 16];
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ImportTargets {
            content: content.to_vec()
        }),
        Err(OrchestratorError::Workflow("TARGET_LIST_NO_DECLARED_SCOPE"))
    ));

    orchestrator
        .stage5
        .set_authorized_cidrs(&[aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")])
        .expect("declared scope");

    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ImportTargets {
            content: Vec::new()
        }),
        Err(OrchestratorError::Workflow("TARGET_LIST_EMPTY"))
    ));
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ImportTargets {
            content: vec![b'a'; aak_core::MAX_TARGET_FILE_BYTES + 1]
        }),
        Err(OrchestratorError::Workflow("TARGET_LIST_TOO_LARGE"))
    ));
    let projection = orchestrator
        .dispatch(UiEvent::Stage6ImportTargets {
            content: content.to_vec(),
        })
        .expect("import");
    assert_eq!(projection.network_targets, 1);
    assert!(projection.target_list_digest.is_some());
    let digest = aak_ports::sha256_digest(content);
    let copied = orchestrator
        .config
        .key_a_dir
        .join("imports")
        .join(format!("{}.toml", aak_ports::hex_encode(&digest)));
    assert_eq!(fs::read(&copied).expect("copied target list"), content);

    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ImportTargets {
            content: vec![0xff, 0xfe]
        }),
        Err(OrchestratorError::Workflow("TARGET_LIST_NOT_UTF8"))
    ));

    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ImportTargets {
            content: b"version = 1\n\n[[asset]]\nlabel = \"X\"\nipv4 = \"10.0.0.1\"\n".to_vec()
        }),
        Err(OrchestratorError::Workflow("TARGET_LIST_OUT_OF_SCOPE"))
    ));
    // A refused import never replaces the accepted list.
    assert_eq!(orchestrator.projection().network_targets, 1);
}

#[cfg(unix)]
#[test]
fn target_import_refuses_a_symlinked_imports_directory() {
    use std::os::unix::fs::symlink;
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .stage5
        .set_authorized_cidrs(&[aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")])
        .expect("declared scope");
    let imports = orchestrator.config.key_a_dir.join("imports");
    let target = temp_dir("imports_target");
    symlink(&target, &imports).expect("imports symlink");
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ImportTargets {
            content: b"version = 1\n\n[[asset]]\nlabel = \"NAS\"\nipv4 = \"192.168.50.30\"\n"
                .to_vec()
        }),
        Err(OrchestratorError::Workflow("TARGET_LIST_UNREADABLE"))
    ));
}

#[test]
fn observed_peers_are_only_included_after_explicit_confirmation() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .stage5
        .set_authorized_cidrs(&[aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")])
        .expect("declared scope");
    orchestrator.observed_peers = vec![
        aak_core::ObservedPeer {
            ipv4: [192, 168, 50, 20],
            mac: [0, 1, 2, 3, 4, 5],
            confirmed: false,
        },
        aak_core::ObservedPeer {
            ipv4: [192, 168, 50, 21],
            mac: [0, 1, 2, 3, 4, 6],
            confirmed: false,
        },
    ];
    let projection = orchestrator.projection();
    assert_eq!(projection.network_targets, 0, "observation never includes");
    assert!(projection
        .target_observations
        .iter()
        .all(|row| row.status == aak_core::TargetObservationStatus::ToIdentify));

    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ConfirmTargets {
            addresses: vec!["192.168.50.99".into()]
        }),
        Err(OrchestratorError::Workflow("TARGET_NOT_OBSERVED"))
    ));

    let projection = orchestrator
        .dispatch(UiEvent::Stage6ConfirmTargets {
            addresses: vec!["192.168.50.20".into()],
        })
        .expect("confirm");
    assert_eq!(projection.network_targets, 1);
    let confirmed = projection
        .target_observations
        .iter()
        .find(|row| row.ipv4 == [192, 168, 50, 20])
        .expect("confirmed row");
    assert_eq!(
        confirmed.status,
        aak_core::TargetObservationStatus::ObservedConfirmed
    );
    let untouched = projection
        .target_observations
        .iter()
        .find(|row| row.ipv4 == [192, 168, 50, 21])
        .expect("unconfirmed row");
    assert_eq!(
        untouched.status,
        aak_core::TargetObservationStatus::ToIdentify
    );
}

#[test]
fn observation_requires_the_real_network_mode() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ObserveTargets),
        Err(OrchestratorError::Workflow(
            "TARGET_OBSERVATION_REQUIRES_REAL"
        ))
    ));
}

#[test]
fn partial_network_close_advances_with_the_explicit_reserve() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("approve");
    let projection = orchestrator
        .dispatch(UiEvent::Stage6CloseNetworkPartial)
        .expect("partial close");
    assert_eq!(projection.phase, MissionPhase::Hosts);
    assert!(projection
        .notices
        .iter()
        .any(|notice| notice.contains("NETWORK_COVERAGE_PARTIAL")));
}

#[test]
fn real_network_run_requires_a_declared_target() {
    let mut real = config();
    real.network_mode = NetworkMode::Real;
    let mut orchestrator = MissionOrchestrator::new(real).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("approve");
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6RunNetwork),
        Err(OrchestratorError::Workflow("TARGET_LIST_EMPTY"))
    ));
}

#[test]
fn network_plan_is_bound_to_the_approved_target_digest() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("approve network plan");
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ConfirmTargets {
            addresses: vec!["192.168.50.10".into()],
        }),
        Err(OrchestratorError::Workflow("NETWORK_PLAN_LOCKED"))
    ));
    orchestrator.network_plan_digest = Some([0u8; 32]);
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6RunNetwork),
        Err(OrchestratorError::Workflow("NETWORK_PLAN_STALE"))
    ));
}

#[test]
fn network_evidence_uses_its_own_artifact_namespace() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let control = NetControlId::new(1).expect("R01");
    let first = orchestrator
        .store
        .persist_network_evidence(
            orchestrator.config.audit_id,
            orchestrator.config.asset_id,
            control,
            EvidenceOrigin::Real,
            b"HTTP/1.1 200 OK\r\n",
        )
        .expect("persist");
    let again = orchestrator
        .store
        .persist_network_evidence(
            orchestrator.config.audit_id,
            orchestrator.config.asset_id,
            control,
            EvidenceOrigin::Real,
            b"HTTP/1.1 200 OK\r\n",
        )
        .expect("idempotent");
    assert_eq!(first.sha256, again.sha256);
    assert_eq!(first.len_kb, 1);
    let names: Vec<String> = fs::read_dir(&orchestrator.config.key_a_dir)
        .expect("key dir")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| name.starts_with("evidence_"))
        .collect();
    assert!(names.iter().any(|name| name.contains("_80_")));
}

#[test]
fn network_pairs_follow_declared_services_or_the_catalogue() {
    let mut entry = aak_core::TargetEntry {
        label: "NAS".into(),
        ipv4: [192, 168, 50, 30],
        mac: None,
        ports: Vec::new(),
        services: Vec::new(),
        database_protocol: None,
        expected_os: aak_core::ExpectedOs::Unknown,
        source: aak_core::TargetSource::Declared,
    };
    assert_eq!(network_pairs(&entry).len(), REAL_NETWORK_CONTROLS.len());

    entry.services = vec![aak_core::ServiceKind::Https];
    assert_eq!(network_pairs(&entry), vec![(13, 443), (15, 443), (16, 443)]);
    entry.ports = vec![8443];
    assert_eq!(
        network_pairs(&entry),
        vec![(13, 8443), (15, 8443), (16, 8443)]
    );
    entry.services = vec![aak_core::ServiceKind::Smb, aak_core::ServiceKind::Https];
    assert_eq!(
        network_pairs(&entry),
        vec![(1, 445), (23, 445), (13, 8443), (15, 8443), (16, 8443)]
    );
    entry.services = vec![aak_core::ServiceKind::Database];
    entry.database_protocol = Some(aak_ports::DatabaseProtocol::Postgres);
    entry.ports = Vec::new();
    assert_eq!(network_pairs(&entry), vec![(3, 5432)]);
    entry.ports = vec![5433];
    assert_eq!(network_pairs(&entry), vec![(3, 5433)]);
}

#[test]
fn exclusion_and_conflict_resolution_are_explicit() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .stage5
        .set_authorized_cidrs(&[aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")])
        .expect("declared scope");
    orchestrator.targets = TargetList::from_entries(vec![aak_core::TargetEntry {
        label: "NAS".into(),
        ipv4: [192, 168, 50, 30],
        mac: Some([1, 2, 3, 4, 5, 6]),
        ports: Vec::new(),
        services: Vec::new(),
        database_protocol: None,
        expected_os: aak_core::ExpectedOs::Unknown,
        source: aak_core::TargetSource::Declared,
    }])
    .expect("target list");
    orchestrator.observed_peers = vec![aak_core::ObservedPeer {
        ipv4: [192, 168, 50, 30],
        mac: [1, 2, 3, 4, 5, 7],
        confirmed: false,
    }];
    assert_eq!(
        orchestrator.projection().target_observations[0].status,
        aak_core::TargetObservationStatus::Conflict
    );

    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ExcludeTargets {
            addresses: vec!["192.168.50.99".into()]
        }),
        Err(OrchestratorError::Workflow("TARGET_NOT_OBSERVED"))
    ));

    let projection = orchestrator
        .dispatch(UiEvent::Stage6ExcludeTargets {
            addresses: vec!["192.168.50.30".into()],
        })
        .expect("exclude");
    assert_eq!(
        projection.target_observations[0].status,
        aak_core::TargetObservationStatus::Excluded
    );

    orchestrator.excluded_addresses.clear();
    let projection = orchestrator
        .dispatch(UiEvent::Stage6ResolveMacConflict {
            address: "192.168.50.30".into(),
            adopt_observed: true,
        })
        .expect("adopt observed MAC");
    assert_eq!(
        projection.target_observations[0].status,
        aak_core::TargetObservationStatus::Confirmed
    );
    assert_eq!(
        orchestrator
            .targets
            .get([192, 168, 50, 30])
            .expect("target")
            .mac,
        Some([1, 2, 3, 4, 5, 7])
    );

    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ResolveMacConflict {
            address: "192.168.50.30".into(),
            adopt_observed: true,
        }),
        Err(OrchestratorError::Workflow("TARGET_NO_MAC_CONFLICT"))
    ));
}

#[test]
fn ec_proposal_runs_the_full_laboratory_cycle() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Report);

    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect_err("no proposal yet");
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 2,
            profile: None,
            sid: None,
            rule_name: None,
        })
        .expect("propose REM02");
    assert!(orchestrator.projection().ec_proposal_present);
    orchestrator
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect_err("approval required");
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve");
    orchestrator
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect("execute");
    assert_eq!(orchestrator.projection().ec_verified_count, 1);
    let history = orchestrator.projection().ec_outcomes;
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].remediation, "REM02");
    assert_eq!(history[0].status, "SUCCESS_VERIFIED");
    let slot = usize::from(orchestrator.host_slot.expect("host slot"));
    assert_ne!(orchestrator.host_soa.ec_verified_mask[slot] & 0b10, 0);
    orchestrator
        .dispatch(UiEvent::Stage7RollbackEc)
        .expect("rollback");
    assert_eq!(orchestrator.projection().ec_rolled_back_count, 1);
    let history = orchestrator.projection().ec_outcomes;
    assert_eq!(history.len(), 2);
    assert_eq!(history[1].status, "ROLLED_BACK");
    assert!(!orchestrator.projection().ec_proposal_present);
    assert_eq!(orchestrator.host_soa.ec_verified_mask[slot] & 0b10, 0);
}

#[test]
fn ec_policy_attestation_is_bound_and_required_before_approval() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 2,
            profile: None,
            sid: None,
            rule_name: None,
        })
        .expect("propose REM02");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage7AttestNoPolicyConflict {
            source_ref: "   ".into()
        }),
        Err(OrchestratorError::Workflow("EC_POLICY_SOURCE_INVALID"))
    );
    orchestrator
        .dispatch(UiEvent::Stage7AttestNoPolicyConflict {
            source_ref: "GPO-MDM".into(),
        })
        .expect("attest");
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage7AttestNoPolicyConflict {
            source_ref: "late".into()
        }),
        Err(OrchestratorError::Workflow("EC_ALREADY_APPROVED"))
    );
}

#[test]
fn failed_rollback_keeps_the_proposal_and_clears_the_verified_bit() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 2,
            profile: None,
            sid: None,
            rule_name: None,
        })
        .expect("propose REM02");
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve");
    orchestrator
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect("execute");
    let slot = usize::from(orchestrator.host_slot.expect("host slot"));
    assert_ne!(orchestrator.host_soa.ec_verified_mask[slot] & 0b10, 0);

    orchestrator.ec_backend = Box::new(FailingRollbackAdapter(
        SimNetworkHostRemediationAdapter::new(EnvironmentMode::Test, aak_ports::TargetOs::MacOs, 0),
    ));
    orchestrator
        .dispatch(UiEvent::Stage7RollbackEc)
        .expect("failed rollback is a recorded outcome");

    assert!(orchestrator.projection().ec_proposal_present);
    assert_eq!(orchestrator.projection().ec_verified_count, 0);
    assert_eq!(orchestrator.projection().ec_rolled_back_count, 0);
    assert_eq!(
        orchestrator
            .ec_outcomes
            .last()
            .expect("rollback outcome")
            .status,
        RemediationLifecycleStatus::RollbackFailed
    );
    assert_eq!(orchestrator.host_soa.ec_verified_mask[slot] & 0b10, 0);
}

#[test]
fn ec_refuses_rem03_and_unknown_codes_on_macos() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    for code in [3_u8, 8] {
        assert!(matches!(
            orchestrator.dispatch(UiEvent::Stage7ProposeEc {
                remediation: code,
                profile: None,
                sid: None,
                rule_name: None,
            }),
            Err(OrchestratorError::Workflow("EC_NOT_EXECUTABLE"))
        ));
    }
}

#[test]
fn new_ec_actions_require_a_typed_target() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7ProposeEc {
            remediation: 9,
            profile: None,
            sid: None,
            rule_name: None,
        }),
        Err(OrchestratorError::Workflow("EC_TARGET_REQUIRED"))
    ));
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEcTarget {
            remediation: 9,
            target: Box::new(crate::snapshot::EcTargetDto {
                kind: 11,
                volume_ref: Some("disk1s1".into()),
                ..Default::default()
            }),
        })
        .expect("typed REM09 target");
    let projection = orchestrator.projection();
    assert!(projection.ec_proposal_present);
    assert_eq!(projection.ec_proposal_risk_class, Some(2));
    assert_eq!(projection.ec_proposal_target_kind, Some(11));
}

#[test]
fn rem05_is_executable_on_macos_and_refused_on_windows() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 5,
            profile: None,
            sid: None,
            rule_name: None,
        })
        .expect("propose REM05 on macOS");
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve REM05");
    orchestrator
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect("execute REM05");
    assert!(orchestrator.projection().ec_proposal_applied);

    let mut windows = config();
    windows.target_os = aak_ports::TargetOs::Windows;
    let mut orchestrator = MissionOrchestrator::new(windows).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7ProposeEc {
            remediation: 5,
            profile: None,
            sid: None,
            rule_name: None,
        }),
        Err(OrchestratorError::Workflow("EC_NOT_EXECUTABLE"))
    ));
}

#[test]
fn ec_proposals_require_sid_and_rule_name_for_rem04_rem06() {
    let mut mission = config();
    mission.target_os = aak_ports::TargetOs::Windows;
    let mut orchestrator = MissionOrchestrator::new(mission).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");

    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7ProposeEc {
            remediation: 4,
            profile: None,
            sid: None,
            rule_name: None,
        }),
        Err(OrchestratorError::Workflow("EC_SID_REQUIRED"))
    ));
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7ProposeEc {
            remediation: 4,
            profile: None,
            sid: Some("invite".into()),
            rule_name: None,
        }),
        Err(OrchestratorError::Workflow("EC_INVALID_TARGET"))
    ));
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 4,
            profile: None,
            sid: Some("S-1-5-21-1-2-3-501".into()),
            rule_name: None,
        })
        .expect("propose REM04");
    assert!(orchestrator.projection().ec_proposal_present);
    assert!(!orchestrator.projection().ec_proposal_consumed);
    assert!(!orchestrator.projection().ec_proposal_applied);
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7RollbackEc),
        Err(OrchestratorError::Workflow("EC_NOT_APPLIED"))
    ));
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve REM04");
    orchestrator
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect("execute REM04");
    assert!(orchestrator.projection().ec_proposal_consumed);
    assert!(orchestrator.projection().ec_proposal_applied);
    orchestrator
        .dispatch(UiEvent::Stage7RollbackEc)
        .expect("rollback REM04");

    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7ProposeEc {
            remediation: 6,
            profile: None,
            sid: None,
            rule_name: None,
        }),
        Err(OrchestratorError::Workflow("EC_RULE_REQUIRED"))
    ));
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7ProposeEc {
            remediation: 6,
            profile: None,
            sid: None,
            rule_name: Some("bad'name".into()),
        }),
        Err(OrchestratorError::Workflow("EC_INVALID_TARGET"))
    ));
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 6,
            profile: None,
            sid: None,
            rule_name: Some("Pare-feu invite".into()),
        })
        .expect("propose REM06");
    assert!(orchestrator.projection().ec_proposal_present);
}

#[test]
fn host_only_path_requires_policy_and_records_the_reserve() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6DeclareHostOnly { reason_code: 1 }),
        Err(OrchestratorError::Workflow("NETWORK_PLAN_NOT_APPROVED"))
    ));
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("approve");
    let projection = orchestrator
        .dispatch(UiEvent::Stage6DeclareHostOnly { reason_code: 1 })
        .expect("host-only");
    assert!(projection.host_only_path);
    assert_eq!(projection.phase, MissionPhase::Hosts);
    assert!(projection
        .notices
        .iter()
        .any(|notice| notice.contains("réserve de couverture réseau")));
}

#[test]
fn simulated_collectors_are_refused_in_production() {
    let mut config = config();
    config.environment = EnvironmentMode::Production;
    config.network_mode = NetworkMode::Real;
    config.collector_mode = CollectorMode::Simulated;
    assert!(matches!(
        MissionOrchestrator::new(config),
        Err(OrchestratorError::Workflow(
            "COLLECTORS_SIMULATED_IN_PRODUCTION"
        ))
    ));
}

fn production_protection(
    mission: &MissionConfig,
) -> (
    aak_adapters_sim::key_a_protection::UnlockedKeyProtection,
    aak_adapters_sim::key_a_protection::UnlockedKeyProtection,
) {
    use aak_adapters_sim::key_a_protection::{
        read_or_create_volume_id, KeyProtectionParams, KeyProtectionStore,
    };

    let passphrase = b"Correct#Horse#Battery#9";
    let mission_store = KeyProtectionStore::new(mission.root_dir());
    mission_store
        .initialize_with_params(
            passphrase,
            mission.audit_id,
            mission.key_a_id,
            16,
            KeyProtectionParams::TEST,
        )
        .expect("initialize mission protection");
    let mission_keys = mission_store
        .unlock(passphrase, mission.audit_id, mission.key_a_id)
        .expect("unlock mission protection");
    let volume_id = read_or_create_volume_id(mission.root_dir()).expect("volume id");
    let volume_store = KeyProtectionStore::new_volume(mission.root_dir());
    volume_store
        .initialize_volume_with_params(
            passphrase,
            volume_id,
            mission.key_a_id,
            16,
            KeyProtectionParams::TEST,
        )
        .expect("initialize volume protection");
    let volume_keys = volume_store
        .unlock_volume(passphrase, volume_id, mission.key_a_id)
        .expect("unlock volume protection");
    (mission_keys, volume_keys)
}

fn run_to_declarations(orchestrator: &mut MissionOrchestrator) {
    orchestrator
        .dispatch(UiEvent::Activate {
            envelope_id: "ENV-2026-001".into(),
        })
        .expect("activation");
    for event in [
        Stage4Event::JumpToSection(Stage4Section::S06Accompaniment),
        Stage4Event::SelectModeDraft(AccompanimentMode::Comprendre),
        Stage4Event::ConfirmMode,
        Stage4Event::RequestStage5Handoff,
    ] {
        orchestrator
            .dispatch(UiEvent::Stage4(event))
            .expect("stage4");
    }
}

fn run_to_d07(orchestrator: &mut MissionOrchestrator) -> zeroize::Zeroizing<Vec<u8>> {
    run_to_declarations(orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        })
        .expect("d01");
    orchestrator
        .dispatch(UiEvent::Stage5D02 {
            kind: AuditorDesignationKind::OtherPerson,
        })
        .expect("d02");
    orchestrator
        .dispatch(UiEvent::Stage5D03 {
            has_contradiction: false,
            include_byod: false,
            authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        })
        .expect("d03");
    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("stage director secret");
    orchestrator
        .dispatch(UiEvent::Stage5D04 {
            director_secret: handle,
        })
        .expect("d04");
    orchestrator
        .dispatch(UiEvent::Stage5D05 { confirmed: true })
        .expect("d05");
    orchestrator
        .dispatch(UiEvent::Stage5D06IssueAuditor)
        .expect("d06 issue");
    orchestrator
        .dispatch(UiEvent::Stage5D06Handover {
            handover: HandoverStatus::DeclaredDelivered,
        })
        .expect("d06 handover");
    assert!(orchestrator.projection().handover_pending);
    let raw = orchestrator
        .read_handover_code_once()
        .expect("director reads the code once");
    assert!(!orchestrator.projection().handover_pending);
    let auditor_handle = orchestrator
        .submit_secret_ui(SecretPurpose::AuditorCode, &raw)
        .expect("auditor stages the received code");
    orchestrator
        .dispatch(UiEvent::Stage5D07AuditorEntry {
            auditor_secret: auditor_handle,
        })
        .expect("d07");
    raw
}

fn run_to_auditor_entry(orchestrator: &mut MissionOrchestrator) -> zeroize::Zeroizing<Vec<u8>> {
    let raw = run_to_d07(orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage5RequestNetworkPreparation)
        .expect("stage5 handoff");
    raw
}

#[test]
fn three_hosts_are_audited_sequentially_and_aggregate_coverage() {
    let mission = config();
    let local_asset = mission.asset_id.0;
    let mut orchestrator = MissionOrchestrator::new(mission).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network plan approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Hosts);

    for (asset_id, display_name) in [
        (local_asset, "Poste A"),
        ([0x77; 16], "Poste B"),
        ([0x88; 16], "Poste C"),
    ] {
        orchestrator
            .dispatch(UiEvent::Stage7IncludeHost {
                asset_id,
                display_name: display_name.to_owned(),
                hostname: format!("host-{}", aak_ports::hex_encode(&asset_id)),
                hardware_id: format!("hw-{}", aak_ports::hex_encode(&asset_id)),
            })
            .expect("include host");
    }

    for _ in 0..3 {
        orchestrator
            .dispatch(UiEvent::Stage7RunBaseline)
            .expect("host baseline");
    }

    let projection = orchestrator.projection();
    assert_eq!(projection.phase, MissionPhase::Report);
    assert_eq!(projection.host_included, 3);
    assert_eq!(projection.host_sessions.len(), 3);
    assert!(projection
        .host_sessions
        .iter()
        .all(|host| host.state == "CLOSED" && host.status == "UNDETERMINED"));
    assert!(projection.host_coverage.threshold_met);

    let dto = orchestrator.snapshot_dto();
    assert_eq!(dto.host_sessions.len(), 3);
    assert_eq!(dto.active_host, None);
    dto.validate_host_sessions().expect("valid v5 sessions");
    let json = dto.to_json().expect("snapshot json");
    let restored = crate::snapshot::SnapshotDto::from_json(
        &json,
        orchestrator.config.audit_id,
        orchestrator.config.key_a_id,
        orchestrator.config.asset_id,
    )
    .expect("v5 snapshot");
    assert_eq!(restored.host_sessions.len(), 3);
}

#[test]
fn parc_rooms_devices_and_sync_are_projected() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6AddRoom {
            name: "Salon".to_owned(),
        })
        .expect("room");
    orchestrator
        .dispatch(UiEvent::Stage6AddDeclaredDevice {
            room_id: 1,
            label: "TV".to_owned(),
            ipv4: Some("192.168.1.10".to_owned()),
            mac: None,
            serial: None,
            device_type: "UNKNOWN".to_owned(),
        })
        .expect("device");
    orchestrator
        .dispatch(UiEvent::Stage6SyncParc)
        .expect("sync");
    let projection = orchestrator.projection();
    assert_eq!(projection.parc.rooms.len(), 1);
    assert_eq!(projection.parc.devices.len(), 1);
    assert_eq!(projection.parc.devices[0].label, "TV");
}

#[test]
fn key_removal_between_hosts_blocks_the_next_baseline() {
    let mission = config();
    let local_asset = mission.asset_id.0;
    let mut orchestrator = MissionOrchestrator::new(mission).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network plan approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    for (asset_id, display_name) in [(local_asset, "Poste A"), ([0x99; 16], "Poste B")] {
        orchestrator
            .dispatch(UiEvent::Stage7IncludeHost {
                asset_id,
                display_name: display_name.to_owned(),
                hostname: format!("host-{}", aak_ports::hex_encode(&asset_id)),
                hardware_id: format!("hw-{}", aak_ports::hex_encode(&asset_id)),
            })
            .expect("include host");
    }
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("first host baseline");
    orchestrator
        .inject_lab_incident(LabIncidentKind::KeyRemoved)
        .expect("key removal");
    assert!(orchestrator.dispatch(UiEvent::Stage7RunBaseline).is_err());
}

#[test]
fn nominal_stage3_to_stage8_flow_is_secret_free_and_closes_v1() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    assert_eq!(orchestrator.projection().phase, MissionPhase::Network);

    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network plan approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Hosts);

    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("host baseline");
    let coverage = orchestrator.projection().host_coverage;
    assert!(coverage.threshold_met, "coverage {coverage:?}");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Report);

    orchestrator
        .dispatch(UiEvent::Stage8PrepareReport)
        .expect("report prepared");
    orchestrator
        .dispatch(UiEvent::Stage8SubmitCandidate)
        .expect("candidate submitted");
    let presented_candidate_digest = orchestrator.stage8_view().candidate_digest;
    let director_secret = director_handle(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8ValidateDirector {
            presented_candidate_digest,
            director_secret,
        })
        .expect("director validated");
    orchestrator
        .dispatch(UiEvent::Stage8Finalize)
        .expect("finalized");

    let projection = orchestrator.projection();
    assert_eq!(projection.phase, MissionPhase::Closed);
    assert_eq!(projection.report_state, ReportState::Validated);
    assert_eq!(projection.step8_state, Step8State::Closed);
    assert_eq!(projection.backup_b_state, BackupBState::Simulated);
    assert!(!format!("{projection:?}").contains("Dir#2026-Strong"));
    assert!(!format!("{projection:?}").contains("ENV-2026-001"));

    let export_dir = orchestrator
        .config
        .key_a_dir
        .join("export")
        .join("export-test-1");
    for name in [
        "report.internal.aakp",
        "report.shareable.aakp",
        "descriptor.internal.json",
        "descriptor.shareable.json",
        "publication.sig.json",
        "trust-anchor.json",
        "readback.json",
        "readback.sig.json",
    ] {
        assert!(export_dir.join(name).exists(), "missing {name}");
    }
    for name in [
        "report.pdf",
        "report.json",
        "report.md",
        "ciphertext.bin",
        "manifest.sig.json",
        "descriptor.json",
        "content-proof.json",
    ] {
        assert!(!export_dir.join(name).exists(), "clear sidecar {name}");
    }
    let readback: serde_json::Value =
        serde_json::from_slice(&fs::read(export_dir.join("readback.json")).expect("readback"))
            .expect("readback json");
    assert_eq!(readback["audience"], "BOTH");
    assert_eq!(readback["internal"]["audience"], "INTERNAL");
    assert_eq!(readback["shareable"]["audience"], "SHAREABLE");

    let axes = orchestrator.verify_export_package().expect("T1.1 reader");
    assert_eq!(axes.integrity, "VERIFIED");
    assert_eq!(axes.identity, "TEST_SOFTWARE");
    assert_eq!(orchestrator.deliver_export_package().expect("delivery"), 6);
    let delivery = orchestrator
        .config
        .key_a_dir
        .join("export_delivery/export-test-1");
    assert!(delivery.join("report.shareable.aakp").exists());
    assert!(delivery.join("descriptor.shareable.json").exists());
    assert!(delivery.join("publication.sig.json").exists());
    assert!(delivery.join("readback.json").exists());
    assert!(delivery.join("readback.sig.json").exists());
    let delivery_readback: serde_json::Value = serde_json::from_slice(
        &fs::read(delivery.join("readback.json")).expect("delivery readback"),
    )
    .expect("delivery readback json");
    assert_eq!(delivery_readback["audience"], "SHAREABLE");
    assert!(delivery_readback["internal"].is_null());
    assert!(!delivery.join("report.internal.aakp").exists());
    assert!(!delivery.join("descriptor.internal.json").exists());
    for name in [
        "report.pdf",
        "report.json",
        "report.md",
        "ciphertext.bin",
        "manifest.sig.json",
        "descriptor.json",
        "content-proof.json",
    ] {
        assert!(
            !delivery.join(name).exists(),
            "clear delivery sidecar {name}"
        );
    }
    assert!(matches!(
        orchestrator.read_internal_report(),
        Err(OrchestratorError::Workflow("REPORT_KEY_UNAVAILABLE"))
    ));
}

#[test]
fn export_manifest_entries_are_verified_against_delivered_bytes() {
    let dir = temp_dir("manifest_entries");
    let bytes = b"{\"ok\":true}";
    fs::write(dir.join("report.json"), bytes).expect("write report");
    let manifest = serde_json::json!({
        "entries": [{
            "relative_path": "report.json",
            "size_bytes": bytes.len() as u64,
            "sha256": aak_ports::hex_encode(&aak_ports::sha256_digest(bytes)),
        }]
    });
    let json = serde_json::to_vec(&manifest).expect("manifest json");
    MissionOrchestrator::verify_manifest_entries(&dir, &json).expect("valid manifest");
    fs::remove_file(dir.join("report.json")).expect("remove report");
    assert!(matches!(
        MissionOrchestrator::verify_manifest_entries(&dir, &json),
        Err(OrchestratorError::Port(
            PortError::IntegrityOrStorageFailure
        ))
    ));
}

#[cfg(unix)]
#[test]
fn delivery_refuses_a_symlinked_delivery_directory() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network plan approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("host baseline");
    orchestrator
        .dispatch(UiEvent::Stage8PrepareReport)
        .expect("report prepared");
    orchestrator
        .dispatch(UiEvent::Stage8SubmitCandidate)
        .expect("candidate submitted");
    let presented_candidate_digest = orchestrator.stage8_view().candidate_digest;
    let director_secret = director_handle(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8ValidateDirector {
            presented_candidate_digest,
            director_secret,
        })
        .expect("director validated");
    orchestrator
        .dispatch(UiEvent::Stage8Finalize)
        .expect("finalized");

    let outside = temp_dir("outside_delivery");
    std::os::unix::fs::symlink(
        &outside,
        orchestrator.config.key_a_dir.join("export_delivery"),
    )
    .expect("symlink");
    assert!(matches!(
        orchestrator.deliver_export_package(),
        Err(OrchestratorError::Workflow(
            "EXPORT_DELIVERY_SYMLINK_REFUSED"
        ))
    ));
}

fn run_to_validated_report(orchestrator: &mut MissionOrchestrator) {
    run_to_report(orchestrator);
    validate_prepared_report(orchestrator);
}

fn validate_prepared_report(orchestrator: &mut MissionOrchestrator) {
    orchestrator
        .dispatch(UiEvent::Stage8PrepareReport)
        .expect("report prepared");
    orchestrator
        .dispatch(UiEvent::Stage8SubmitCandidate)
        .expect("candidate submitted");
    let presented_candidate_digest = orchestrator.stage8_view().candidate_digest;
    let director_secret = director_handle(orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8ValidateDirector {
            presented_candidate_digest,
            director_secret,
        })
        .expect("director validated");
}

#[test]
fn publication_packages_are_encrypted_and_shareable_redacts_the_director() {
    use aak_export::report_pkg::{
        open_report_package_with_mission_key, open_report_package_with_secret, ReportEntryCategory,
        ReportPackageLimits,
    };

    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    orchestrator.order.recap = Some(crate::order::OrderRecap {
        order_id: "TEST-ORDER-0001".into(),
        company: "Menuiserie Durand SAS".into(),
        director: "Paul Durand".into(),
        contract_reference: "CTR-TEST-0001".into(),
        documents: 1,
        product: "AAK-V1".into(),
        license_days: 365,
    });
    validate_prepared_report(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("published");

    let export_dir = orchestrator.export_dir();
    let verifying_key = orchestrator
        .signing_authority
        .verifying_key()
        .expect("verifying key");
    let internal = open_report_package_with_mission_key(
        &fs::read(export_dir.join("report.internal.aakp")).expect("internal pkg"),
        orchestrator.report_key(),
        &orchestrator.config.audit_id.0,
        &orchestrator.config.key_a_id.0,
        &verifying_key,
        ReportPackageLimits::TEST,
    )
    .expect("open internal");
    assert_eq!(
        internal.manifest.audience,
        aak_export::report_pkg::ReportAudience::Internal
    );
    let internal_json = internal
        .entries
        .iter()
        .find(|entry| entry.category == ReportEntryCategory::ReportJson)
        .expect("internal json");
    let internal_text = String::from_utf8_lossy(&internal_json.bytes);
    assert!(internal_text.contains("Paul Durand"));
    let reader = orchestrator
        .read_internal_report()
        .expect("internal report reader");
    assert_eq!(
        reader.manifest.audience,
        aak_export::report_pkg::ReportAudience::Internal
    );

    orchestrator
        .dispatch(UiEvent::Stage8RevealExportSecret)
        .expect("revealed");
    let secret = orchestrator
        .read_export_secret_ui()
        .expect("export secret read");
    let secret = String::from_utf8(secret.to_vec()).expect("ascii passphrase");
    let shareable = open_report_package_with_secret(
        &fs::read(export_dir.join("report.shareable.aakp")).expect("shareable pkg"),
        &secret,
        &verifying_key,
        ReportPackageLimits::TEST,
    )
    .expect("open shareable");
    assert_eq!(
        shareable.manifest.audience,
        aak_export::report_pkg::ReportAudience::Shareable
    );
    for entry in &shareable.entries {
        let text = String::from_utf8_lossy(&entry.bytes);
        assert!(
            !text.contains("Paul Durand"),
            "director name in {}",
            entry.relative_path
        );
        assert!(
            !text.contains("TEST-ORDER-0001"),
            "order id in {}",
            entry.relative_path
        );
        assert!(
            !text.contains("11".repeat(16).as_str()),
            "mission id in {}",
            entry.relative_path
        );
    }
    let shareable_json = shareable
        .entries
        .iter()
        .find(|entry| entry.category == ReportEntryCategory::ReportJson)
        .expect("shareable json");
    assert!(String::from_utf8_lossy(&shareable_json.bytes).contains("Menuiserie Durand SAS"));

    let expected = orchestrator
        .stage8_view()
        .expected_published_artifacts_digest
        .expect("approval artifact index");
    let readback: serde_json::Value =
        serde_json::from_slice(&fs::read(export_dir.join("readback.json")).expect("readback"))
            .expect("readback json");
    assert_eq!(
        readback["artifactIndexDigest"].as_str(),
        Some(aak_ports::hex_encode(&expected).as_str())
    );
    assert_eq!(readback["internal"]["audience"], "INTERNAL");
    assert_eq!(readback["shareable"]["audience"], "SHAREABLE");
}

#[test]
fn publication_tampering_is_refused_for_each_artifact() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("published");
    let export_dir = orchestrator.export_dir();
    for name in [
        "report.internal.aakp",
        "report.shareable.aakp",
        "descriptor.internal.json",
        "descriptor.shareable.json",
        "publication.sig.json",
        "readback.json",
        "readback.sig.json",
    ] {
        let original = fs::read(export_dir.join(name)).expect("original artifact");
        let mut tampered = original.clone();
        tampered.push(0x00);
        fs::write(export_dir.join(name), &tampered).expect("tamper");
        assert!(
            orchestrator.verify_export_package().is_err(),
            "tampered {name} must be refused"
        );
        fs::write(export_dir.join(name), &original).expect("restore");
        orchestrator
            .verify_export_package()
            .expect("restored publication verifies");
    }
    let internal_package =
        fs::read(export_dir.join("report.internal.aakp")).expect("internal package");
    let internal_descriptor =
        fs::read(export_dir.join("descriptor.internal.json")).expect("internal descriptor");
    fs::remove_file(export_dir.join("report.internal.aakp")).expect("remove internal package");
    fs::remove_file(export_dir.join("descriptor.internal.json"))
        .expect("remove internal descriptor");
    assert!(
        orchestrator.verify_export_package().is_err(),
        "a full Key A publication must never degrade to shareable-only"
    );
    fs::write(export_dir.join("report.internal.aakp"), internal_package)
        .expect("restore internal package");
    fs::write(
        export_dir.join("descriptor.internal.json"),
        internal_descriptor,
    )
    .expect("restore internal descriptor");
    orchestrator
        .verify_export_package()
        .expect("restored full publication verifies");
}

#[test]
fn production_report_package_limits_are_v1() {
    let mut mission = config();
    mission.environment = EnvironmentMode::Production;
    mission.network_mode = NetworkMode::Real;
    mission.collector_mode = CollectorMode::Auto;
    let (unlocked, volume) = production_protection(&mission);
    let orchestrator = MissionOrchestrator::new_with_volume_protection(
        mission,
        aak_ports::CancelToken::new(),
        &unlocked,
        &volume,
    )
    .expect("production orchestrator");
    assert_eq!(
        orchestrator.report_package_limits().expect("limits"),
        aak_export::report_pkg::ReportPackageLimits::V1
    );
}

#[test]
fn production_loads_the_volume_licence_with_k_mac() {
    use aak_adapters_sim::key_a_protection::{
        read_or_create_volume_id, KeyProtectionParams, KeyProtectionStore,
    };

    let passphrase = b"Correct#Horse#Battery#9";
    let mut mission = config();
    mission.environment = EnvironmentMode::Production;
    mission.network_mode = NetworkMode::Real;
    mission.collector_mode = CollectorMode::Auto;
    let root = mission.key_a_dir.clone();
    let volume_id = read_or_create_volume_id(&root).expect("volume id");
    let volume_store = KeyProtectionStore::new_volume(&root);
    volume_store
        .initialize_volume_with_params(
            passphrase,
            volume_id,
            mission.key_a_id,
            16,
            KeyProtectionParams::TEST,
        )
        .expect("volume envelope");
    let volume = volume_store
        .unlock_volume(passphrase, volume_id, mission.key_a_id)
        .expect("volume unlock");

    let time = aak_adapters_sim::PlatformTimeAdapter::new_protected(
        root.clone(),
        aak_ports::EnvironmentMode::Production,
        &volume,
        None,
    )
    .expect("time adapter");
    time.observe_qualified_time().expect("qualified time");

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    let audit = aak_ports::hex_encode(&mission.audit_id.0);
    let record =
        crate::license::LicenseRecord::start("LIC-VOLUME-01", &audit, now).expect("license record");
    crate::license::save_for(&root, &record, true, Some(volume.k_mac()))
        .expect("protected license");

    let mission_dir = root
        .join("aak/missions")
        .join(aak_ports::hex_encode(&mission.audit_id.0));
    fs::create_dir_all(&mission_dir).expect("mission dir");
    let mission_store = KeyProtectionStore::new(&mission_dir);
    mission_store
        .initialize_with_params(
            passphrase,
            mission.audit_id,
            mission.key_a_id,
            16,
            KeyProtectionParams::TEST,
        )
        .expect("mission envelope");
    let mission_keys = mission_store
        .unlock(passphrase, mission.audit_id, mission.key_a_id)
        .expect("mission unlock");
    mission.key_a_root = Some(root);
    mission.key_a_dir = mission_dir;
    let orchestrator = MissionOrchestrator::new_with_volume_protection(
        mission,
        CancelToken::new(),
        &mission_keys,
        &volume,
    )
    .expect("production orchestrator");
    let license = orchestrator.projection().license.expect("license loaded");
    assert_eq!(license.protection, crate::license::LICENSE_PROTECTION_K_MAC);
    assert_eq!(license.status, crate::license::LicenseState::Active);
}

#[test]
fn follow_up_mission_reopens_volume_licence_time_and_org_seed() {
    use aak_adapters_sim::key_a_protection::{
        read_or_create_volume_id, KeyProtectionParams, KeyProtectionStore,
    };

    let passphrase = b"Correct#Horse#Battery#9";
    let base = config();
    let root = base.key_a_dir.clone();
    let volume_id = read_or_create_volume_id(&root).expect("volume id");
    let volume_store = KeyProtectionStore::new_volume(&root);
    volume_store
        .initialize_volume_with_params(
            passphrase,
            volume_id,
            base.key_a_id,
            16,
            KeyProtectionParams::TEST,
        )
        .expect("volume envelope");
    let volume = volume_store
        .unlock_volume(passphrase, volume_id, base.key_a_id)
        .expect("volume unlock");
    let time = aak_adapters_sim::PlatformTimeAdapter::new_protected(
        root.clone(),
        aak_ports::EnvironmentMode::Production,
        &volume,
        None,
    )
    .expect("time adapter");
    time.observe_qualified_time().expect("qualified time");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    let audit = aak_ports::hex_encode(&base.audit_id.0);
    let record =
        crate::license::LicenseRecord::start("LIC-FOLLOWUP-01", &audit, now).expect("license");
    crate::license::save_for(&root, &record, true, Some(volume.k_mac()))
        .expect("protected license");

    let mut first = base.clone();
    first.environment = EnvironmentMode::Production;
    first.network_mode = NetworkMode::Real;
    first.collector_mode = CollectorMode::Auto;
    first.key_a_root = Some(root.clone());
    first.key_a_dir = root
        .join("aak/missions")
        .join(aak_ports::hex_encode(&first.audit_id.0));
    fs::create_dir_all(&first.key_a_dir).expect("mission 1 dir");
    let first_store = KeyProtectionStore::new(&first.key_a_dir);
    first_store
        .initialize_with_params(
            passphrase,
            first.audit_id,
            first.key_a_id,
            16,
            KeyProtectionParams::TEST,
        )
        .expect("mission 1 envelope");
    let first_keys = first_store
        .unlock(passphrase, first.audit_id, first.key_a_id)
        .expect("mission 1 unlock");
    let first_orchestrator = MissionOrchestrator::new_with_volume_protection(
        first,
        CancelToken::new(),
        &first_keys,
        &volume,
    )
    .expect("mission 1");
    assert_eq!(
        first_orchestrator
            .projection()
            .license
            .expect("licence")
            .protection,
        crate::license::LICENSE_PROTECTION_K_MAC
    );
    drop(first_orchestrator);

    let mut second = base;
    second.audit_id = AuditId([0x22; 16]);
    second.asset_id = aak_ports::AssetId([0x43; 16]);
    second.environment = EnvironmentMode::Production;
    second.network_mode = NetworkMode::Real;
    second.collector_mode = CollectorMode::Auto;
    second.key_a_root = Some(root.clone());
    second.key_a_dir = root
        .join("aak/missions")
        .join(aak_ports::hex_encode(&second.audit_id.0));
    fs::create_dir_all(&second.key_a_dir).expect("mission 2 dir");
    let second_store = KeyProtectionStore::new(&second.key_a_dir);
    second_store
        .initialize_with_params(
            passphrase,
            second.audit_id,
            second.key_a_id,
            16,
            KeyProtectionParams::TEST,
        )
        .expect("mission 2 envelope");
    let second_keys = second_store
        .unlock(passphrase, second.audit_id, second.key_a_id)
        .expect("mission 2 unlock");
    let second_orchestrator = MissionOrchestrator::new_with_volume_protection(
        second,
        CancelToken::new(),
        &second_keys,
        &volume,
    )
    .expect("follow-up mission reopens time and org seed");
    let projection = second_orchestrator.projection();
    let licence = projection.license.expect("licence on follow-up");
    assert_eq!(licence.protection, crate::license::LICENSE_PROTECTION_K_MAC);
    assert_eq!(licence.status, crate::license::LicenseState::Active);
    assert!(root.join("aak/org_signing.seed").exists());
}

#[test]
fn closure_checklist_is_explicit_and_demo_closure_persists_a_record() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_validated_report(&mut orchestrator);

    let checklist = orchestrator.closure_checklist();
    assert_eq!(checklist.profile, ClosureProfile::Demo);
    assert!(checklist
        .gates
        .iter()
        .any(|gate| gate.gate == ClosureGate::F1MacOsPassed
            && gate.status == GateStatus::Deferred
            && gate.detail_code == 801));
    assert!(checklist
        .gates
        .iter()
        .any(|gate| gate.gate == ClosureGate::QualificationComplete
            && gate.status == GateStatus::Deferred
            && gate.detail_code == 807));
    assert!(checklist.reserves.contains(&802));

    orchestrator
        .dispatch(UiEvent::Stage8Finalize)
        .expect("demo closure");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Closed);
    let record = orchestrator.closure_record().expect("closure record");
    assert_eq!(record.profile, ClosureProfile::Demo);
    assert!(record.reserves.contains(&801));
    assert!(orchestrator.projection().closure_record_present);
    let path = orchestrator.config.key_a_dir.join(format!(
        "closure_{}_{}.json",
        hex_prefix(&orchestrator.config.audit_id.0),
        hex_prefix(&orchestrator.config.asset_id.0)
    ));
    assert!(path.exists(), "closure record must be persisted on Clé A");
}

#[test]
fn complete_closure_is_refused_before_backup_when_a_gate_is_deferred() {
    let mut config = config();
    config.closure_profile = ClosureProfile::Complete;
    let mut orchestrator = MissionOrchestrator::new(config.clone()).expect("orchestrator");
    run_to_validated_report(&mut orchestrator);
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8Finalize),
        Err(OrchestratorError::Workflow("CLOSURE_GATE_NOT_PASSED"))
    );
    assert_ne!(orchestrator.projection().phase, MissionPhase::Closed);
    assert!(orchestrator.closure_record().is_none());
    assert!(!orchestrator
        .config
        .key_a_dir
        .join(format!(
            "closure_{}_{}.json",
            hex_prefix(&config.audit_id.0),
            hex_prefix(&config.asset_id.0)
        ))
        .exists());
}

#[test]
fn reopened_closed_mission_requires_a_valid_closure_record() {
    let config = config();
    let mut orchestrator = MissionOrchestrator::new(config.clone()).expect("orchestrator");
    run_to_validated_report(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8Finalize)
        .expect("demo closure");
    drop(orchestrator);
    let reopened = MissionOrchestrator::open_existing(config.clone()).expect("reopen");
    assert_eq!(reopened.projection().phase, MissionPhase::Closed);
    assert!(reopened.closure_record().is_some());

    let path = config.key_a_dir.join(format!(
        "closure_{}_{}.json",
        hex_prefix(&config.audit_id.0),
        hex_prefix(&config.asset_id.0)
    ));
    fs::remove_file(&path).expect("remove closure record");
    drop(reopened);
    assert!(matches!(
        MissionOrchestrator::open_existing(config),
        Err(OrchestratorError::Workflow("CLOSURE_RECORD_MISSING"))
    ));
}

#[test]
fn tampered_closure_record_is_refused_on_reopen() {
    let config = config();
    let mut orchestrator = MissionOrchestrator::new(config.clone()).expect("orchestrator");
    run_to_validated_report(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8Finalize)
        .expect("demo closure");
    drop(orchestrator);

    let path = config.key_a_dir.join(format!(
        "closure_{}_{}.json",
        hex_prefix(&config.audit_id.0),
        hex_prefix(&config.asset_id.0)
    ));
    let mut record: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).expect("closure file")).expect("closure json");
    let closed_at = record["closedAtUtcS"].as_u64().expect("closedAtUtcS");
    record["closedAtUtcS"] = serde_json::Value::from(closed_at.saturating_add(1));
    fs::write(&path, serde_json::to_vec(&record).expect("tampered json"))
        .expect("write tampered closure");

    assert!(matches!(
        MissionOrchestrator::open_existing(config),
        Err(OrchestratorError::Workflow("CLOSURE_INTEGRITY_MISMATCH"))
    ));
}

#[test]
fn closure_timestamp_is_never_invented_in_production() {
    assert_eq!(
        closure_timestamp(EnvironmentMode::Production, None),
        Err(OrchestratorError::Workflow("CLOSURE_TIME_UNAVAILABLE"))
    );
    assert_eq!(closure_timestamp(EnvironmentMode::Test, None), Ok(0));
    assert_eq!(
        closure_timestamp(EnvironmentMode::Production, Some(1_700_000_000)),
        Ok(1_700_000_000)
    );
}

#[test]
fn projection_exposes_closure_reserves_before_closure() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_validated_report(&mut orchestrator);
    let projection = orchestrator.projection();
    assert!(projection.closure_reserves.contains(&801));
    assert!(projection.closure_reserves.contains(&807));
    assert!(!projection.closure_record_present);
}

#[test]
fn delivery_allows_the_unbound_scrypt_recipient() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_validated_report(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8Finalize)
        .expect("finalize");
    assert!(orchestrator.verify_export_package().is_ok());
    orchestrator.recipient_identity.channel = aak_export::BindingChannel::ImportedFile;
    assert_eq!(
        orchestrator
            .deliver_export_package()
            .expect("scrypt delivery"),
        6
    );
}

#[test]
fn run_id_is_persisted_in_records_snapshot_and_reopen() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    assert_eq!(orchestrator.run_id, 1);
    assert!(orchestrator.records.iter().all(|record| record.run_id == 1));
    assert_eq!(orchestrator.snapshot_dto().run_id, 1);
    drop(orchestrator);
    let reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    assert_eq!(reopened.run_id, 1);
    assert!(reopened.records.iter().all(|record| record.run_id == 1));
}

#[test]
fn module_budget_uses_the_30s_and_1mib_bounds() {
    assert!(!module_budget_exceeded(29_999, 1_048_575));
    assert!(module_budget_exceeded(30_000, 0));
    assert!(module_budget_exceeded(0, 1_048_576));
    assert!(module_budget_exceeded(31_000, 2_000_000));
}

fn hex_prefix(bytes: &[u8; 16]) -> String {
    aak_ports::hex_encode(&bytes[..4])
}

fn director_handle(orchestrator: &mut MissionOrchestrator) -> aak_ports::SecretHandle {
    orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director handle")
}

fn run_to_hosts(orchestrator: &mut MissionOrchestrator) {
    run_to_auditor_entry(orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network plan approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Hosts);
}

fn h26_input() -> crate::h26::H26DeclarationInput {
    crate::h26::H26DeclarationInput {
        backup_ref: "Backup TEST".into(),
        test_date_utc_s: 1_700_000_000,
        evidence_ref: Some("sha256:proof".into()),
        result: "Succès déclaré".into(),
        scope: "Jeu de données TEST".into(),
    }
}

fn real_backup_config() -> MissionConfig {
    let mut config = config();
    config.backup_b_real_test = true;
    config
}

fn run_to_report(orchestrator: &mut MissionOrchestrator) {
    run_to_hosts(orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Report);
}

fn first_finding_rule(orchestrator: &MissionOrchestrator) -> u16 {
    orchestrator
        .projection()
        .findings
        .first()
        .expect("at least one finding")
        .rule_id
}

#[test]
fn actions_require_existing_findings_and_explicit_confirmation() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let rule_id = first_finding_rule(&orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rule_id],
            kind: ActionKind::CorrectionTechnique,
            mode: ActionExecutionMode::Am,
            justification: None,
        })
        .expect("action recorded");
    let action = orchestrator.projection().actions[0].clone();
    assert_eq!(action.status, ActionBusinessState::Proposee);
    assert!(!action.confirmed_by.is_some());

    orchestrator
        .dispatch(UiEvent::Stage8ConfirmAction {
            action_id: action.action_id,
        })
        .expect("action confirmed");
    let confirmed = orchestrator.projection().actions[0].clone();
    assert_eq!(confirmed.status, ActionBusinessState::Approuvee);
    assert_eq!(confirmed.confirmed_by, Some(1));

    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8RefuseAction {
            action_id: confirmed.action_id,
            justification: "   ".into(),
        }),
        Err(OrchestratorError::Workflow("ACTION_INVALID_TRANSITION"))
    );
}

#[test]
fn report_distinguishes_ec_verified_am_declared_and_refused() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 2,
            profile: None,
            sid: None,
            rule_name: None,
        })
        .expect("propose REM02");
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve REM02");
    orchestrator
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect("execute REM02");
    let rules: Vec<u16> = orchestrator
        .projection()
        .findings
        .iter()
        .map(|finding| finding.rule_id)
        .collect();
    assert!(rules.len() >= 2, "two findings required");
    orchestrator
        .dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rules[0]],
            kind: ActionKind::CorrectionTechnique,
            mode: ActionExecutionMode::Am,
            justification: Some("procédure manuelle".into()),
        })
        .expect("AM action");
    orchestrator
        .dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rules[1]],
            kind: ActionKind::CorrectionTechnique,
            mode: ActionExecutionMode::Am,
            justification: Some("à refuser".into()),
        })
        .expect("refused action");
    let refused_id = orchestrator
        .projection()
        .actions
        .last()
        .expect("refused action id")
        .action_id;
    orchestrator
        .dispatch(UiEvent::Stage8RefuseAction {
            action_id: refused_id,
            justification: "risque accepté par le dirigeant".into(),
        })
        .expect("refuse action");

    let sections = orchestrator.projection().report_sections;
    let actions = sections
        .iter()
        .find(|section| section.id == "actions")
        .expect("actions section");
    assert!(actions
        .lines
        .iter()
        .any(|line| line.contains("EC vérifiée")));
    assert!(actions
        .lines
        .iter()
        .any(|line| line.contains("AM déclarée")));
    assert!(actions
        .lines
        .iter()
        .any(|line| line.contains("non retenue")));
}

#[test]
fn action_plan_is_restored_from_the_snapshot() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let rule_id = first_finding_rule(&orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rule_id],
            kind: ActionKind::CorrectionTechnique,
            mode: ActionExecutionMode::Am,
            justification: Some("mesure manuelle".into()),
        })
        .expect("action recorded");
    drop(orchestrator);

    let reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    let actions = reopened.projection().actions;
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].finding_rule_ids, vec![rule_id]);
    assert_eq!(actions[0].status, ActionBusinessState::Proposee);
}

#[test]
fn actions_refuse_ec_without_adapter_and_unknown_findings() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let rule_id = first_finding_rule(&orchestrator);
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rule_id],
            kind: ActionKind::CorrectionTechnique,
            mode: ActionExecutionMode::Ec,
            justification: None,
        }),
        Err(OrchestratorError::Workflow("ACTION_EC_NOT_QUALIFIED"))
    );
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![9999],
            kind: ActionKind::CorrectionTechnique,
            mode: ActionExecutionMode::Am,
            justification: None,
        }),
        Err(OrchestratorError::Workflow("ACTION_FINDING_NOT_FOUND"))
    );
}

#[test]
fn host_decision_is_attributed_to_the_host() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let slot = orchestrator.host_sessions.sessions()[0].slot;
    let asset = orchestrator.host_sessions.sessions()[0].asset_id;
    let rule_id = first_finding_rule(&orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RecordDecision {
            slot,
            rule_id,
            decision: "FIX_NOW".to_owned(),
            justification: None,
        })
        .expect("decision");
    let action = orchestrator
        .projection()
        .actions
        .last()
        .expect("action")
        .clone();
    assert_eq!(action.host_asset_id, Some(asset.0));
    assert_eq!(action.status, ActionBusinessState::Approuvee);
}

#[test]
fn host_module_review_is_projected_and_snapshotted() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let slot = orchestrator.host_sessions.sessions()[0].slot;
    orchestrator
        .dispatch(UiEvent::Stage7ReviewModule { slot, module: 0 })
        .expect("review module");
    let projection = orchestrator.projection();
    assert_eq!(projection.host_sessions[0].review_mask & 1, 1);

    let dto = orchestrator.snapshot_dto();
    assert_eq!(dto.host_sessions[0].review_mask & 1, 1);
    let json = dto.to_json().expect("json");
    let restored = crate::snapshot::SnapshotDto::from_json(
        &json,
        orchestrator.config.audit_id,
        orchestrator.config.key_a_id,
        orchestrator.config.asset_id,
    )
    .expect("snapshot");
    assert_eq!(restored.host_sessions[0].review_mask & 1, 1);
}

#[test]
fn host_do_not_fix_requires_justification() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let slot = orchestrator.host_sessions.sessions()[0].slot;
    let rule_id = first_finding_rule(&orchestrator);
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage7RecordDecision {
            slot,
            rule_id,
            decision: "DO_NOT_FIX".to_owned(),
            justification: None,
        }),
        Err(OrchestratorError::Workflow("ACTION_JUSTIFICATION_REQUIRED"))
    );
}

#[test]
fn report_presentation_has_nine_sections_and_a_shareable_variant() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let presentation = orchestrator.report_presentation(ReportAudience::Shareable);
    assert_eq!(presentation.sections.len(), 9);
    assert_eq!(presentation.audience, "SHAREABLE");
    assert_eq!(
        presentation.sections[0].title,
        "Synthèse et écart de perception"
    );
    assert_eq!(
        presentation.sections[8].title,
        "Preuves, journal et validation"
    );
    assert!(presentation
        .sections
        .iter()
        .all(|section| !section.lines.iter().any(|line| line.contains("/Volumes/"))));
    assert!(presentation.sections.iter().any(|section| section
        .lines
        .iter()
        .any(|line| line.contains("Qualification EC"))));
}

#[test]
fn risk_acceptance_allows_the_auditor() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let rule_id = first_finding_rule(&orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rule_id],
            kind: ActionKind::AcceptationDeRisque,
            mode: ActionExecutionMode::Am,
            justification: Some("risque accepté".to_owned()),
        })
        .expect("risk action recorded");
    let action_id = orchestrator.projection().actions[0].action_id;
    orchestrator
        .dispatch(UiEvent::Stage8ConfirmAction { action_id })
        .expect("auditor confirms risk acceptance");
    assert_eq!(orchestrator.projection().actions[0].confirmed_by, Some(1));
    orchestrator
        .dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rule_id],
            kind: ActionKind::AcceptationDeRisque,
            mode: ActionExecutionMode::Am,
            justification: Some("risque accepté".to_owned()),
        })
        .expect("second risk action recorded");
    let second_id = orchestrator.projection().actions[1].action_id;
    let director_secret = director_handle(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8DirectorConfirmAction {
            action_id: second_id,
            director_secret,
        })
        .expect("director confirms");
    assert_eq!(orchestrator.projection().actions[1].confirmed_by, Some(2));
}

#[test]
fn publication_refuses_a_report_changed_after_director_validation() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let rule_id = first_finding_rule(&orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rule_id],
            kind: ActionKind::CorrectionTechnique,
            mode: ActionExecutionMode::Am,
            justification: None,
        })
        .expect("action recorded");
    orchestrator
        .dispatch(UiEvent::Stage8PrepareReport)
        .expect("prepared");
    orchestrator
        .dispatch(UiEvent::Stage8SubmitCandidate)
        .expect("submitted");
    let digest = orchestrator.stage8_view().candidate_digest;
    let director_secret = director_handle(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8ValidateDirector {
            presented_candidate_digest: digest,
            director_secret,
        })
        .expect("validated");
    prepare_deliverables(&mut orchestrator);

    // Simulate a forged/restored state change after validation: the publication must refuse it.
    orchestrator.actions[0].status = ActionBusinessState::Refusee;
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8PublishDeliverables),
        Err(OrchestratorError::Workflow(
            "REPORT_DIGEST_CHANGED_SINCE_VALIDATION"
        ))
    );
}

#[test]
fn actions_change_the_candidate_digest_and_freeze_after_validation() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_report(&mut orchestrator);
    let rule_id = first_finding_rule(&orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PrepareReport)
        .expect("report prepared");
    let prepared = orchestrator.stage8_view().candidate_digest;

    orchestrator
        .dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rule_id],
            kind: ActionKind::CorrectionTechnique,
            mode: ActionExecutionMode::Am,
            justification: None,
        })
        .expect("action recorded after draft");
    orchestrator
        .dispatch(UiEvent::Stage8PrepareReport)
        .expect("report re-prepared");
    assert_ne!(orchestrator.stage8_view().candidate_digest, prepared);

    orchestrator
        .dispatch(UiEvent::Stage8SubmitCandidate)
        .expect("candidate submitted");
    let digest = orchestrator.stage8_view().candidate_digest;
    let director_secret = director_handle(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8ValidateDirector {
            presented_candidate_digest: digest,
            director_secret,
        })
        .expect("validated");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8RecordAction {
            finding_rule_ids: vec![rule_id],
            kind: ActionKind::CorrectionTechnique,
            mode: ActionExecutionMode::Am,
            justification: None,
        }),
        Err(OrchestratorError::Workflow("ACTIONS_FROZEN"))
    );
}

#[test]
fn h26_declaration_is_persisted_projected_and_restored() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    let projection = orchestrator
        .dispatch(UiEvent::Stage7SubmitH26Declaration {
            declaration: h26_input(),
        })
        .expect("H26 declaration");
    assert!(projection.h26_declaration_present);
    assert_eq!(
        projection.h26_declaration_test_date_utc_s,
        Some(1_700_000_000)
    );
    assert_eq!(
        projection.h26_declaration_digest.map(|digest| digest.len()),
        Some(32)
    );
    assert!(projection
        .notices
        .iter()
        .any(|notice| notice.contains("DECLARATIF_SANS_VERDICT")));
    let declarations = fs::read_dir(&orchestrator.config.key_a_dir)
        .expect("key A")
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("declaration_")
        })
        .count();
    assert_eq!(declarations, 1);

    let config = orchestrator.config.clone();
    drop(orchestrator);
    let reopened = MissionOrchestrator::open_existing(config).expect("reopen");
    let projection = reopened.projection();
    assert!(projection.h26_declaration_present);
    assert_eq!(
        projection.h26_declaration_test_date_utc_s,
        Some(1_700_000_000)
    );
}

#[test]
fn h26_declaration_is_not_counted_in_the_test_baseline() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7SubmitH26Declaration {
            declaration: h26_input(),
        })
        .expect("H26 declaration");
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    let h26 = orchestrator
        .records
        .iter()
        .find(|record| record.control == HostControlId::H26)
        .expect("H26 record");
    assert_eq!(h26.support, CapabilitySupport::SimulatedTestOnly);
    assert!(matches!(h26.origin, EvidenceOrigin::Simulated { .. }));
    assert!(orchestrator.projection().h26_declaration_present);
}

#[test]
fn h26_declaration_is_refused_after_the_baseline() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    let error = orchestrator
        .dispatch(UiEvent::Stage7SubmitH26Declaration {
            declaration: h26_input(),
        })
        .expect_err("declaration after baseline must be refused");
    assert_eq!(
        error,
        OrchestratorError::Workflow("STAGE7_NOT_CURRENT_PHASE")
    );
}

#[test]
fn h26_declaration_rejects_incomplete_fields() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    let mut input = h26_input();
    input.backup_ref = "   ".into();
    let error = orchestrator
        .dispatch(UiEvent::Stage7SubmitH26Declaration { declaration: input })
        .expect_err("empty backup ref must be refused");
    assert_eq!(error, OrchestratorError::Workflow("H26_BACKUP_REF_INVALID"));
}

#[test]
fn real_backup_b_requires_a_passphrase_and_never_writes_a_v1_package() {
    let mut orchestrator = MissionOrchestrator::new(real_backup_config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("published");
    orchestrator
        .dispatch(UiEvent::Stage8RevealExportSecret)
        .expect("revealed");
    orchestrator
        .dispatch(UiEvent::Stage8CloseExportSecret)
        .expect("secret closed");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8BackupAndClose),
        Err(OrchestratorError::Workflow("BACKUP_B_PASSPHRASE_REQUIRED"))
    );
    assert_eq!(
        orchestrator.projection().backup_b_state,
        BackupBState::NotStarted
    );
    let packages = fs::read_dir(&orchestrator.config.key_b_dir)
        .expect("key B")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("backup_b_"))
        .count();
    assert_eq!(packages, 0, "a real backup must never be AAKB1 v1");
}

#[test]
fn real_backup_b_v2_writes_an_encrypted_signed_package_and_closes() {
    use aak_export::backup_v2::{open_backup_v2, BACKUP_V2_MAGIC};

    let mut orchestrator = MissionOrchestrator::new(real_backup_config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("published");
    orchestrator
        .dispatch(UiEvent::Stage8RevealExportSecret)
        .expect("revealed");
    orchestrator
        .dispatch(UiEvent::Stage8CloseExportSecret)
        .expect("secret closed");
    let handle = orchestrator
        .submit_secret_ui(
            SecretPurpose::BackupPassphrase,
            b"Correct#Backup#Passphrase#9",
        )
        .expect("backup passphrase");
    orchestrator
        .dispatch(UiEvent::Stage8BackupAndCloseWithPassphrase {
            backup_passphrase: handle,
        })
        .expect("v2 backup and close");
    assert_eq!(
        orchestrator.projection().backup_b_state,
        BackupBState::Verified
    );
    assert_eq!(orchestrator.projection().phase, MissionPhase::Closed);
    let package_path = fs::read_dir(&orchestrator.config.key_b_dir)
        .expect("key B")
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.to_string_lossy().contains("backup_b_"))
        .expect("backup package");
    let package = fs::read(&package_path).expect("package bytes");
    assert_eq!(&package[..8], BACKUP_V2_MAGIC);
    let opened = open_backup_v2(
        &package,
        "Correct#Backup#Passphrase#9",
        &orchestrator
            .signing_authority
            .verifying_key()
            .expect("verifying key"),
        &orchestrator.trust_store,
        orchestrator.now_utc().expect("now"),
        aak_export::trust::TrustMode::Current,
    )
    .expect("open v2 backup");
    for name in [
        "report.json",
        "report.md",
        "report.pdf",
        "report.shareable.aakp",
        "descriptor.shareable.json",
        "publication.sig.json",
        "trust-anchor.json",
        "readback.json",
        "readback.sig.json",
    ] {
        assert!(
            opened.files.iter().any(|(entry, _)| entry == name),
            "missing {name}"
        );
    }
    assert!(!opened
        .files
        .iter()
        .any(|(entry, _)| entry == "ciphertext.bin" || entry == "content-proof.json"));
    assert!(!opened
        .files
        .iter()
        .any(|(entry, _)| entry.to_ascii_lowercase().contains("secret")));
    assert!(opened.manifest.secret_excluded);
    assert_eq!(
        opened.manifest.report_digest,
        orchestrator
            .stage8_view()
            .validated_report_digest
            .expect("validated")
    );
    assert!(open_backup_v2(
        &package,
        "Wrong#Backup#Passphrase#9",
        &orchestrator
            .signing_authority
            .verifying_key()
            .expect("verifying key"),
        &orchestrator.trust_store,
        orchestrator.now_utc().expect("now"),
        aak_export::trust::TrustMode::Current,
    )
    .is_err());
}

#[test]
fn runtime_capability_matrix_matches_the_p0_skeleton_for_host_controls() {
    use aak_ports::{CapabilityFunction, FunctionCapabilityManifest, TargetOs};

    let orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let runtime = orchestrator.capability_manifest();
    let skeleton = FunctionCapabilityManifest::v1_skeleton();
    assert_eq!(runtime.entries.len(), 26);
    for entry in runtime.entries {
        let function = CapabilityFunction::HostControl(entry.control);
        for (os, actual) in [
            (TargetOs::MacOs, entry.macos),
            (TargetOs::Windows, entry.windows),
        ] {
            let expected = skeleton
                .entries
                .iter()
                .find(|candidate| candidate.function == function && candidate.os == os)
                .and_then(|candidate| candidate.status.to_support())
                .expect("host capability must have an unambiguous support mapping");
            assert_eq!(actual, expected, "{:?} on {:?}", entry.control, os);
        }
    }
}

#[test]
fn capability_manifest_exposes_h02_and_macos_h03_without_secrets() {
    let orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let manifest = orchestrator.capability_manifest();
    assert_eq!(manifest.entries.len(), 26);
    let h02 = manifest
        .entries
        .iter()
        .find(|entry| entry.control == HostControlId::H02)
        .expect("H02");
    assert_eq!(h02.macos, CapabilitySupport::ImplementedUntested);
    assert_eq!(h02.windows, CapabilitySupport::ImplementedUntested);
    let h03 = manifest
        .entries
        .iter()
        .find(|entry| entry.control == HostControlId::H03)
        .expect("H03");
    assert_eq!(
        h03.macos,
        CapabilitySupport::Unavailable { reason_code: 30 }
    );
    assert_eq!(h03.windows, CapabilitySupport::ImplementedUntested);
}

#[test]
fn commit_unknown_forces_reconciliation_and_blocks_activation() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    orchestrator
        .inject_lab_incident(LabIncidentKind::CommitUnknown)
        .expect("incident");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Activate {
            envelope_id: "ENV-2026-001".into(),
        }),
        Err(OrchestratorError::ReconciliationRequired)
    );
}

#[test]
fn inactivity_lock_blocks_mutations_until_the_director_unlocks() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        })
        .expect("d01");
    orchestrator
        .dispatch(UiEvent::Stage5D02 {
            kind: AuditorDesignationKind::OtherPerson,
        })
        .expect("d02");
    orchestrator
        .dispatch(UiEvent::Stage5D03 {
            has_contradiction: false,
            include_byod: false,
            authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        })
        .expect("d03");
    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret");
    orchestrator
        .dispatch(UiEvent::Stage5D04 {
            director_secret: handle,
        })
        .expect("d04");
    orchestrator
        .inject_lab_incident(LabIncidentKind::Inactivity10m)
        .expect("incident");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D05 { confirmed: true }),
        Err(OrchestratorError::Workflow("SESSION_LOCKED_INACTIVITY"))
    );
    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret again");
    orchestrator
        .dispatch(UiEvent::UnlockSession {
            director_secret: handle,
        })
        .expect("unlock");
    orchestrator
        .dispatch(UiEvent::Stage5D05 { confirmed: true })
        .expect("d05 after unlock");
}

#[test]
fn inactivity_lock_survives_reopen_and_requires_the_director_code() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    let auditor_code = run_to_auditor_entry(&mut orchestrator);
    let locked_at = orchestrator.last_activity_mono_ms.saturating_add(600_000);
    assert_eq!(
        orchestrator.supervisor_tick(locked_at, 1_700_000_000),
        SupervisorSignal::InactivityLocked
    );
    assert!(
        orchestrator
            .config
            .key_a_dir
            .join("session_lock.json")
            .exists(),
        "the supervisor must persist the lock before returning"
    );
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    assert_ne!(reopened.header().inactivity_locked, 0);
    assert_eq!(
        reopened.dispatch(UiEvent::Stage6ApproveNetworkPlan),
        Err(OrchestratorError::Workflow("SESSION_LOCKED_INACTIVITY"))
    );

    // The Auditor code is not a session-unlock code.
    let forged = reopened
        .submit_secret_ui(SecretPurpose::DirectorCode, auditor_code.as_slice())
        .expect("stage auditor code");
    assert_eq!(
        reopened.dispatch(UiEvent::UnlockSession {
            director_secret: forged
        }),
        Err(OrchestratorError::Unauthorized)
    );
    assert_ne!(reopened.header().inactivity_locked, 0);

    let director = reopened
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("stage director code");
    let projection = reopened
        .dispatch(UiEvent::UnlockSession {
            director_secret: director,
        })
        .expect("director unlock");
    assert_eq!(projection.actor, "AUDITOR");
    assert_eq!(reopened.header().inactivity_locked, 0);
    assert!(
        !reopened.config.key_a_dir.join("session_lock.json").exists(),
        "a successful director unlock clears the persistent lock"
    );
}

#[test]
fn ec_is_frozen_once_the_report_candidate_is_submitted() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let _auditor = run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network plan approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("host baseline");
    orchestrator
        .dispatch(UiEvent::Stage8PrepareReport)
        .expect("report prepared");
    orchestrator
        .dispatch(UiEvent::Stage8SubmitCandidate)
        .expect("candidate submitted");
    assert_eq!(
        orchestrator.stage8_view().report_state,
        ReportState::AwaitingDirectorValidation
    );

    for event in [
        UiEvent::Stage7ProposeEc {
            remediation: 1,
            profile: None,
            sid: None,
            rule_name: None,
        },
        UiEvent::Stage7ApproveEc,
        UiEvent::Stage7ExecuteEc,
        UiEvent::Stage7RollbackEc,
    ] {
        assert_eq!(
            orchestrator.dispatch(event),
            Err(OrchestratorError::Workflow("EC_REPORT_FROZEN"))
        );
    }
}

#[test]
fn supervisor_detects_key_removal_and_auditor_expiry() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    orchestrator
        .inject_lab_incident(LabIncidentKind::KeyRemoved)
        .expect("incident");
    assert_eq!(
        orchestrator.supervisor_tick(1_000, 1_700_000_000),
        SupervisorSignal::KeyARemoved
    );
    assert_eq!(orchestrator.projection().actor, "NONE");

    let mut expired = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut expired);
    assert_eq!(
        expired.supervisor_tick(2_000, 1_700_000_000 + 72 * 3_600),
        SupervisorSignal::AuditorExpired
    );
    assert_eq!(expired.projection().actor, "NONE");
}

/// Drives Stage 3 to the Stage 8 director validation, leaving the candidate frozen.
fn prepare_deliverables(orchestrator: &mut MissionOrchestrator) {
    orchestrator
        .dispatch(UiEvent::Stage8PrepareDeliverables)
        .expect("prepared deliverables");
}

fn run_to_director_validation(
    orchestrator: &mut MissionOrchestrator,
) -> zeroize::Zeroizing<Vec<u8>> {
    let auditor_code = run_to_auditor_entry(orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network plan approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("host baseline");
    orchestrator
        .dispatch(UiEvent::Stage8PrepareReport)
        .expect("report prepared");
    orchestrator
        .dispatch(UiEvent::Stage8SubmitCandidate)
        .expect("candidate submitted");
    let presented_candidate_digest = orchestrator.stage8_view().candidate_digest;
    let director_secret = director_handle(orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8ValidateDirector {
            presented_candidate_digest,
            director_secret,
        })
        .expect("director validated");
    auditor_code
}

// Test-only access to the intermediate state "publication verified, 60-second secret window
// open": production `UiEvent::Stage8Finalize` closes and destroys the window in the same call,
// so the supervisor masking path is otherwise unreachable from the typed event surface.
impl MissionOrchestrator {
    fn open_export_secret_window_for_test(&mut self) -> Result<u64, OrchestratorError> {
        use aak_ports::TimePort;
        let auditor = self.auditor()?;
        let key_a_status = self.store.poll_key_a_status()?;
        let now = self.now_utc()?;
        let deliverable = write_and_verify_deliverable(
            &self.config.key_a_dir,
            key_a_status,
            self.config.environment,
            self.config.audit_id,
            self.config.asset_id,
            now,
            &self.records,
        )?;
        let plan = self.digest_label("deliverable-plan");
        let expected = deliverable.json_ref.sha256;
        self.stage8
            .prepare_and_confirm_deliverable_plan(auditor, plan, plan, expected, now)?;
        self.stage8
            .execute_and_verify_publication(auditor, plan, plan, Some(expected), true)?;
        let now_mono_ms = self.time.monotonic_ms();
        self.stage8.begin_export_secret_lifecycle(now_mono_ms)?;
        let deadline = self.stage8.reveal_export_secret(now_mono_ms)?;
        self.secret_deadline_mono_ms = Some(deadline);
        Ok(deadline)
    }
}

#[test]
fn supervisor_masks_the_export_secret_when_the_60s_deadline_is_reached() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    orchestrator
        .submit_secret_ui(SecretPurpose::ExportSecret, b"EXP-SECRET-9f3c1a")
        .expect("export secret staged");

    let deadline = orchestrator
        .open_export_secret_window_for_test()
        .expect("secret revealed");
    let opened_at = orchestrator.time.monotonic_ms();
    assert_eq!(
        deadline,
        opened_at + 60_000,
        "the remittance window must be exactly 60 seconds"
    );
    assert_eq!(
        orchestrator.projection().secret_deadline_mono_ms,
        Some(deadline)
    );
    assert_eq!(
        orchestrator.stage8_view().step8_state,
        Step8State::SecretRemittancePending
    );

    // One millisecond before the deadline: nothing happens, the window stays open.
    assert_eq!(
        orchestrator.supervisor_tick(deadline - 1, 1_700_000_000),
        SupervisorSignal::None
    );
    assert!(orchestrator.stage8_view().secret_session_active);

    // At the reveal deadline: the display is masked, but the 600 s session stays active.
    assert_eq!(
        orchestrator.supervisor_tick(deadline, 1_700_000_000),
        SupervisorSignal::SecretMasked
    );
    let view = orchestrator.stage8_view();
    assert!(view.secret_session_active);
    assert!(!view.secret_buffer_destroyed);
    assert_eq!(view.secret_deadline_mono_ms, None);
    let projection = orchestrator.projection();
    assert_eq!(projection.secret_deadline_mono_ms, None);
    assert!(
        projection
            .notices
            .iter()
            .any(|notice| notice.contains("masqué")),
        "notices must state the secret was masked: {:?}",
        projection.notices
    );
    assert!(!format!("{projection:?}").contains("EXP-SECRET-9f3c1a"));

    // The mask signal is idempotent for the same reveal.
    assert_eq!(
        orchestrator.supervisor_tick(deadline + 1, 1_700_000_000),
        SupervisorSignal::None
    );

    // At the 600 s remittance bound the session ends and the buffer is destroyed.
    let published = orchestrator
        .stage8_view()
        .secret_published_mono_ms
        .expect("publication time");
    assert_eq!(
        orchestrator.supervisor_tick(
            published + aak_core::EXPORT_SECRET_REMITTANCE_WINDOW_MS,
            1_700_000_000
        ),
        SupervisorSignal::SecretMasked
    );
    assert!(!orchestrator.stage8_view().secret_session_active);
    assert!(orchestrator.stage8_view().secret_buffer_destroyed);
}

#[test]
fn auditor_code_never_unlocks_the_inactivity_lock() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let auditor_code = run_to_auditor_entry(&mut orchestrator);
    let issuance_epoch = orchestrator.stage5.credential_epoch;
    assert_eq!(
        orchestrator.header().credential_epoch,
        issuance_epoch,
        "the header epoch must track the issued auditor delegation epoch"
    );
    orchestrator
        .inject_lab_incident(LabIncidentKind::Inactivity10m)
        .expect("incident");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D05 { confirmed: true }),
        Err(OrchestratorError::Workflow("SESSION_LOCKED_INACTIVITY"))
    );

    // Typing the Auditor code in the Director field must not unlock the session.
    let forged = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, &auditor_code)
        .expect("auditor code staged");
    assert_eq!(
        orchestrator.dispatch(UiEvent::UnlockSession {
            director_secret: forged
        }),
        Err(OrchestratorError::Unauthorized)
    );
    assert_ne!(orchestrator.header().inactivity_locked, 0);
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D05 { confirmed: true }),
        Err(OrchestratorError::Workflow("SESSION_LOCKED_INACTIVITY"))
    );

    // The Director code remains the only way out.
    let director = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director code staged");
    let projection = orchestrator
        .dispatch(UiEvent::UnlockSession {
            director_secret: director,
        })
        .expect("director unlock");
    assert_eq!(projection.actor, "AUDITOR");
    assert_eq!(orchestrator.header().inactivity_locked, 0);
}

#[test]
fn supervisor_tick_does_not_rearm_the_lock_right_after_a_director_unlock() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .inject_lab_incident(LabIncidentKind::Inactivity10m)
        .expect("incident");

    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director code staged");
    orchestrator
        .dispatch(UiEvent::UnlockSession {
            director_secret: handle,
        })
        .expect("director unlock");
    let unlocked_at = orchestrator.last_activity_mono_ms;

    // 9 min 59,999 s of idleness after the unlock: still unlocked.
    assert_eq!(
        orchestrator.supervisor_tick(unlocked_at + 599_999, 1_700_000_000),
        SupervisorSignal::None
    );
    assert_eq!(orchestrator.header().inactivity_locked, 0);
    assert_eq!(orchestrator.projection().actor, "AUDITOR");

    // A fresh full 10-minute window locks again (the lock is re-armed, not disabled).
    assert_eq!(
        orchestrator.supervisor_tick(unlocked_at + 600_000, 1_700_000_000),
        SupervisorSignal::InactivityLocked
    );
    assert_ne!(orchestrator.header().inactivity_locked, 0);
}

#[test]
fn network_refusal_fails_the_stage6_run_before_any_asset_is_included() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    assert_eq!(orchestrator.projection().phase, MissionPhase::Network);

    orchestrator
        .inject_lab_incident(LabIncidentKind::NetworkRefused)
        .expect("incident");
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network plan approval");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage6RunNetwork),
        Err(OrchestratorError::Workflow("NETWORK_LAUNCH_GUARD_FAILED"))
    );
    let projection = orchestrator.projection();
    assert_eq!(projection.phase, MissionPhase::Network);
    assert_eq!(
        projection.network_assets, 0,
        "a refused scope must not leave a half-included asset"
    );
}

#[test]
fn backup_b_failure_is_proven_and_blocks_the_v1_closure() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);

    orchestrator
        .inject_lab_incident(LabIncidentKind::BackupBFailed)
        .expect("incident");
    let error = orchestrator
        .dispatch(UiEvent::Stage8Finalize)
        .expect_err("closure must be refused");
    assert_eq!(
        error,
        OrchestratorError::Stage8(Stage8Error::InvalidWorkflowState(
            "CLOSURE_PREREQUISITES_INCOMPLETE"
        ))
    );

    let projection = orchestrator.projection();
    assert_eq!(projection.backup_b_state, BackupBState::Failed);
    assert_eq!(projection.step8_state, Step8State::BackupPending);
    assert_eq!(
        projection.phase,
        MissionPhase::Report,
        "a failed Backup B must never close the mission"
    );
    assert_eq!(
        projection.export_state,
        ExportState::PublishedVerified,
        "a proven Backup B failure preserves verified exports"
    );
    assert!(orchestrator.stage8_view().backup_b_ref.is_none());
}

#[test]
fn backup_b_unknown_outcome_blocks_closure_and_is_never_replayed_automatically() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("published");
    orchestrator
        .dispatch(UiEvent::Stage8RevealExportSecret)
        .expect("revealed");
    orchestrator
        .dispatch(UiEvent::Stage8CloseExportSecret)
        .expect("secret closed");

    // Simulate an interruption during the side effect: the durable intent is written first,
    // then the Backup B commit itself returns UNKNOWN.
    orchestrator
        .persist_dispatch_intent()
        .expect("durable intent");
    orchestrator
        .inject_lab_incident(LabIncidentKind::CommitUnknown)
        .expect("incident");
    let error = orchestrator
        .dispatch_inner(UiEvent::Stage8BackupAndClose)
        .expect_err("an UNKNOWN outcome must block the closure");
    assert_eq!(error, OrchestratorError::ReconciliationRequired);
    let projection = orchestrator.projection();
    assert!(projection.recovery_required);
    assert_eq!(projection.backup_b_state, BackupBState::Unknown);
    assert_eq!(projection.step8_state, Step8State::BackupPending);
    assert_eq!(projection.phase, MissionPhase::Report);

    // Zero automatic replay: the same event is refused, the uncertainty stays pending.
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8BackupAndClose),
        Err(OrchestratorError::ReconciliationRequired)
    );
    assert_eq!(
        orchestrator.projection().backup_b_state,
        BackupBState::Unknown
    );
    assert_eq!(orchestrator.projection().phase, MissionPhase::Report);
}

#[test]
fn capability_manifest_covers_h01_to_h26_without_any_secret_field() {
    let orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let manifest = orchestrator.capability_manifest();
    let controls: Vec<HostControlId> = manifest.entries.iter().map(|entry| entry.control).collect();
    let expected: Vec<HostControlId> = (0..26u8).filter_map(HostControlId::from_index).collect();
    assert_eq!(controls, expected, "H01..H26, each exactly once, in order");
    assert!(manifest.simulated);

    let dump = format!("{manifest:?}").to_lowercase();
    for forbidden in [
        "secret",
        "handle",
        "verifier",
        "password",
        "token",
        "env-2026-001",
    ] {
        assert!(
            !dump.contains(forbidden),
            "manifest must not expose `{forbidden}`: {dump}"
        );
    }
}

#[test]
fn ui_projection_after_finalize_leaks_no_envelope_id_code_or_export_secret() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let auditor_code = run_to_director_validation(&mut orchestrator);
    let auditor_code = std::str::from_utf8(&auditor_code).expect("ascii digits");
    orchestrator
        .submit_secret_ui(SecretPurpose::ExportSecret, b"EXP-SECRET-9f3c1a")
        .expect("export secret staged");

    let projection = orchestrator
        .dispatch(UiEvent::Stage8Finalize)
        .expect("finalized");
    assert_eq!(projection.phase, MissionPhase::Closed);
    assert_eq!(projection.step8_state, Step8State::Closed);
    assert_eq!(projection.backup_b_state, BackupBState::Simulated);

    let dump = format!("{projection:?}");
    for forbidden in [
        "ENV-2026-001",
        "Dir#2026-Strong",
        auditor_code,
        "EXP-SECRET-9f3c1a",
    ] {
        assert!(
            !dump.contains(forbidden),
            "projection must not expose `{forbidden}`"
        );
    }
    assert!(projection.secret_deadline_mono_ms.is_none());
}

#[test]
fn submit_secret_ui_rejects_empty_and_oversized_secrets() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let invalid = Err(OrchestratorError::Port(PortError::InvalidSecretHandle));

    assert_eq!(
        orchestrator.submit_secret_ui(SecretPurpose::DirectorCode, b""),
        invalid
    );
    assert_eq!(
        orchestrator.submit_secret_ui(SecretPurpose::AuditorCode, &[b'x'; 65]),
        invalid
    );
    assert_eq!(
        orchestrator.submit_secret_ui(SecretPurpose::ExportSecret, &[b'x'; 65]),
        invalid
    );

    // 64 bytes is the inclusive upper bound, and each purpose keeps its own slab slot.
    let mut long_director = [b'd'; 64];
    long_director[0] = b'D';
    let director = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, &long_director)
        .expect("64-byte director code");
    assert_eq!((director.slot, director.kind, director.role_tag), (0, 1, 1));
    let auditor = orchestrator
        .submit_secret_ui(SecretPurpose::AuditorCode, b"Aud#2026")
        .expect("auditor code");
    assert_eq!((auditor.slot, auditor.kind, auditor.role_tag), (1, 2, 2));
    let export = orchestrator
        .submit_secret_ui(SecretPurpose::ExportSecret, b"Exp#2026")
        .expect("export secret");
    assert_eq!((export.slot, export.kind, export.role_tag), (3, 3, 2));
}

#[test]
fn rejected_secret_staging_does_not_destroy_the_previously_staged_code() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        })
        .expect("d01");
    orchestrator
        .dispatch(UiEvent::Stage5D02 {
            kind: AuditorDesignationKind::OtherPerson,
        })
        .expect("d02");
    orchestrator
        .dispatch(UiEvent::Stage5D03 {
            has_contradiction: false,
            include_byod: false,
            authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        })
        .expect("d03");
    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director code staged");

    // A pasted value that is too long is rejected without touching slot 0.
    assert_eq!(
        orchestrator.submit_secret_ui(SecretPurpose::DirectorCode, &[b'z'; 65]),
        Err(OrchestratorError::Port(PortError::InvalidSecretHandle))
    );
    orchestrator
        .dispatch(UiEvent::Stage5D04 {
            director_secret: handle,
        })
        .expect("the original director code must still authenticate");
    assert_eq!(orchestrator.projection().actor, "DIRECTOR");
}

#[test]
fn granular_publish_reveal_is_one_shot_and_destroys_the_secret_session() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("published");
    let opened = orchestrator.projection();
    assert_eq!(opened.step8_state, Step8State::SecretRemittancePending);
    assert!(opened.secret_deadline_mono_ms.is_none());
    assert_eq!(
        orchestrator.read_export_secret_ui(),
        Err(OrchestratorError::Workflow("EXPORT_SECRET_NOT_REVEALED"))
    );

    orchestrator
        .dispatch(UiEvent::Stage8RevealExportSecret)
        .expect("revealed");
    let deadline = orchestrator
        .projection()
        .secret_deadline_mono_ms
        .expect("deadline");
    let secret = orchestrator
        .read_export_secret_ui()
        .expect("export secret read");
    assert!(!secret.is_empty());
    // The 60-second window does not make the secret re-readable: the slot is destroyed on read.
    assert_eq!(
        orchestrator.read_export_secret_ui(),
        Err(OrchestratorError::Workflow(
            "EXPORT_SECRET_ALREADY_REVEALED"
        ))
    );
    assert!(orchestrator.stage8_view().secret_buffer_destroyed);
    assert!(!orchestrator.stage8_view().secret_session_active);
    assert_eq!(
        orchestrator.supervisor_tick(deadline, 1_700_000_000),
        SupervisorSignal::None
    );
    assert!(orchestrator.projection().secret_deadline_mono_ms.is_none());
    assert!(!orchestrator.projection().export_secret_available);
}

#[test]
fn interrupted_publication_is_reconciled_after_restart() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    let auditor_code = run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("published");
    orchestrator.stage8.mark_publication_interrupted(42);
    orchestrator
        .persist_snapshot()
        .expect("persist interrupted publication");
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    let auditor = reopened
        .submit_secret_ui(SecretPurpose::AuditorCode, &auditor_code)
        .expect("auditor secret");
    reopened
        .dispatch(UiEvent::ResumeAuditor {
            auditor_secret: auditor,
        })
        .expect("auditor resume");
    let reconciled = reopened
        .dispatch(UiEvent::ReconcileDispatch)
        .expect("publication reconciliation");
    assert_eq!(reconciled.step8_state, Step8State::BackupPending);
    assert!(matches!(
        reopened.stage8_view().export_state,
        ExportState::PublishedVerified
    ));
    assert!(reopened.stage8_view().pending_uncertainty.is_none());
    assert!(!reconciled.export_secret_available);
    assert_eq!(
        reopened.dispatch(UiEvent::Stage8PrepareDeliverables),
        Err(OrchestratorError::Stage8(
            Stage8Error::InvalidWorkflowState("EXPORT_ALREADY_PUBLISHED")
        ))
    );
}

#[cfg(unix)]
#[test]
fn unknown_backup_b_is_reconciled_from_the_read_only_file() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("published");
    orchestrator
        .dispatch(UiEvent::Stage8RevealExportSecret)
        .expect("revealed");
    orchestrator
        .dispatch(UiEvent::Stage8CloseExportSecret)
        .expect("secret closed");
    let expected_sha = orchestrator.digest_label("backup-b");
    // The dispatch wrapper persists one intent snapshot before the backup, so the backup file
    // uses `current + 2` (intent revision + backup revision).
    let revision = orchestrator.store.current_revision().0.saturating_add(2);
    let backup_path = orchestrator
        .config
        .key_b_dir
        .join(format!("backup_b_{revision:08}.pkg"));
    fs::create_dir(&backup_path).expect("block the backup path with a directory");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8BackupAndClose),
        Err(OrchestratorError::Workflow(
            "BACKUP_B_UNKNOWN_RECONCILIATION_REQUIRED"
        ))
    );
    assert!(matches!(
        orchestrator.stage8_view().backup_b_state,
        BackupBState::Unknown
    ));
    assert!(matches!(
        orchestrator.stage8_view().pending_uncertainty,
        Some(aak_ports::PendingUncertainty {
            kind: aak_ports::UncertainOperationKind::BackupCommit,
            ..
        })
    ));

    fs::remove_dir(&backup_path).expect("remove blocking directory");
    fs::write(&backup_path, expected_sha).expect("write expected test backup");
    orchestrator
        .dispatch(UiEvent::ReconcileDispatch)
        .expect("backup reconciliation");
    assert!(orchestrator.stage8_view().pending_uncertainty.is_none());
    assert!(matches!(
        orchestrator.stage8_view().backup_b_state,
        BackupBState::Simulated
    ));

    orchestrator
        .dispatch(UiEvent::Stage8BackupAndClose)
        .expect("close after reconciliation");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Closed);
}

#[cfg(unix)]
#[test]
fn a_publication_write_failure_marks_the_pending_uncertainty() {
    use std::os::unix::fs::PermissionsExt;
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    let export_root = orchestrator
        .export_dir()
        .parent()
        .expect("export root")
        .to_path_buf();
    fs::create_dir_all(&export_root).expect("export root dir");
    fs::set_permissions(&export_root, fs::Permissions::from_mode(0o500))
        .expect("read-only export root");

    assert!(orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .is_err());
    let projection = orchestrator.projection();
    assert!(matches!(
        projection.step8_state,
        Step8State::Deliverables | Step8State::SecretRemittancePending
    ));
    let pending = orchestrator
        .stage8_view()
        .pending_uncertainty
        .expect("publication pending");
    assert_eq!(
        pending.kind,
        aak_ports::UncertainOperationKind::ExportPublication
    );
    fs::set_permissions(&export_root, fs::Permissions::from_mode(0o700)).expect("restore mode");
}

#[test]
fn partial_publication_requires_a_new_plan_and_can_retry() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    let export_dir = orchestrator.export_dir();
    fs::create_dir_all(&export_dir).expect("partial export dir");
    fs::write(export_dir.join("ciphertext.bin"), b"partial").expect("partial ciphertext");
    orchestrator.stage8.mark_publication_interrupted(43);

    let reconciled = orchestrator
        .dispatch(UiEvent::ReconcileDispatch)
        .expect("partial reconciliation");
    assert_eq!(reconciled.step8_state, Step8State::Deliverables);
    assert!(matches!(
        orchestrator.stage8_view().export_state,
        ExportState::FailedPartialOrUnknown
    ));

    prepare_deliverables(&mut orchestrator);
    let republished = orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("new plan after partial publication");
    assert_eq!(republished.step8_state, Step8State::SecretRemittancePending);
    assert!(matches!(
        orchestrator.stage8_view().export_state,
        ExportState::PublishedVerified
    ));
    assert!(
        !orchestrator.export_dir().join("ciphertext.bin").exists(),
        "the retry must remove the stale legacy sidecar"
    );
}

#[test]
fn elevation_refusal_blocks_the_host_baseline() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network plan approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    orchestrator
        .inject_lab_incident(LabIncidentKind::ElevationRefused)
        .expect("incident");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage7RunBaseline),
        Err(OrchestratorError::Workflow("ELEVATION_REFUSED"))
    );
}

#[test]
fn inactivity_projection_exposes_the_lock_state() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    orchestrator
        .inject_lab_incident(LabIncidentKind::Inactivity10m)
        .expect("incident");
    assert!(orchestrator.projection().session_locked);
}

#[test]
fn lock_unlock_then_d06_and_d07_uses_the_fresh_director_handle() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        })
        .expect("d01");
    orchestrator
        .dispatch(UiEvent::Stage5D02 {
            kind: AuditorDesignationKind::OtherPerson,
        })
        .expect("d02");
    orchestrator
        .dispatch(UiEvent::Stage5D03 {
            has_contradiction: false,
            include_byod: false,
            authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        })
        .expect("d03");
    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret");
    orchestrator
        .dispatch(UiEvent::Stage5D04 {
            director_secret: handle,
        })
        .expect("d04");
    orchestrator
        .dispatch(UiEvent::Stage5D05 { confirmed: true })
        .expect("d05");

    orchestrator
        .inject_lab_incident(LabIncidentKind::Inactivity10m)
        .expect("lock");
    let fresh = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("fresh director secret");
    orchestrator
        .dispatch(UiEvent::UnlockSession {
            director_secret: fresh,
        })
        .expect("unlock");
    orchestrator
        .dispatch(UiEvent::Stage5D06IssueAuditor)
        .expect("d06 issue after unlock");
    let code = orchestrator
        .read_handover_code_once()
        .expect("handover code");
    let auditor = orchestrator
        .submit_secret_ui(SecretPurpose::AuditorCode, &code)
        .expect("auditor code staged");
    orchestrator
        .dispatch(UiEvent::Stage5D06Handover {
            handover: HandoverStatus::DeclaredDelivered,
        })
        .expect("handover");
    orchestrator
        .dispatch(UiEvent::Stage5D07AuditorEntry {
            auditor_secret: auditor,
        })
        .expect("d07 after unlock");
}

#[test]
fn publication_requires_a_prepared_plan() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8PublishDeliverables),
        Err(OrchestratorError::Workflow("EXPORT_PLAN_NOT_PREPARED"))
    );
}

#[test]
fn inactivity_after_publication_destroys_the_secret_and_allows_backup() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("published");
    assert_eq!(
        orchestrator.projection().step8_state,
        Step8State::SecretRemittancePending
    );

    orchestrator
        .inject_lab_incident(LabIncidentKind::Inactivity10m)
        .expect("lock");
    let locked = orchestrator.projection();
    assert!(locked.session_locked);
    assert_eq!(locked.step8_state, Step8State::BackupPending);
    assert!(!locked.export_secret_available);
    assert!(locked.secret_deadline_mono_ms.is_none());

    let director = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret");
    orchestrator
        .dispatch(UiEvent::UnlockSession {
            director_secret: director,
        })
        .expect("unlock");
    orchestrator
        .dispatch(UiEvent::Stage8BackupAndClose)
        .expect("backup and close");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Closed);
}

#[test]
fn stage8_prepare_refuses_to_write_reservations_after_validation() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8PrepareReport),
        Err(OrchestratorError::Workflow("REPORT_STATE_NOT_PREPARABLE"))
    );
}

#[test]
fn snapshot_reopens_the_same_mission_without_reprovisioning() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    let before = orchestrator.projection();
    assert_eq!(before.phase, MissionPhase::Declarations);
    drop(orchestrator);

    let reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    let after = reopened.projection();
    assert_eq!(after.phase, MissionPhase::Declarations);
    assert_eq!(after.stage4_section, before.stage4_section);
    assert_eq!(after.stage4_confirmed_mode, before.stage4_confirmed_mode);
    // No Director code exists yet: the pre-code bootstrap authority is restored explicitly
    // and remains limited to D01-D04.
    assert_eq!(after.actor, "BOOTSTRAP");
    assert_eq!(after.stage5_completed, before.stage5_completed);
}

#[test]
fn snapshot_v3_without_an_ec_proposal_still_loads() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    let json = orchestrator
        .snapshot_dto()
        .to_json()
        .expect("snapshot json");
    let mut value: serde_json::Value = serde_json::from_slice(&json).expect("json value");
    value["schema"] = serde_json::Value::from(3);
    value
        .as_object_mut()
        .expect("snapshot object")
        .remove("ecProposal");
    let bytes = serde_json::to_vec(&value).expect("v3 json");
    let dto = crate::snapshot::SnapshotDto::from_json(
        &bytes,
        mission.audit_id,
        mission.key_a_id,
        mission.asset_id,
    )
    .expect("v3 snapshot accepted");
    assert!(dto.ec_proposal.is_none());
}

#[test]
fn a_restored_unapplied_ec_proposal_requires_a_fresh_approval() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    let auditor_code = run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 2,
            profile: None,
            sid: None,
            rule_name: None,
        })
        .expect("propose REM02");
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    let projection = reopened.projection();
    assert!(projection.ec_proposal_present);
    assert!(!projection.ec_proposal_approved);
    assert!(!projection.ec_proposal_consumed);
    let auditor = reopened
        .submit_secret_ui(SecretPurpose::AuditorCode, &auditor_code)
        .expect("auditor secret");
    reopened
        .dispatch(UiEvent::ResumeAuditor {
            auditor_secret: auditor,
        })
        .expect("auditor resume");
    reopened
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("fresh approval");
    reopened
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect("execute after fresh approval");
    assert_eq!(reopened.projection().ec_verified_count, 1);
}

#[test]
fn an_applied_ec_proposal_survives_reopen_and_can_be_rolled_back() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    let auditor_code = run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("network approval");
    orchestrator
        .dispatch(UiEvent::Stage6RunNetwork)
        .expect("network");
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 2,
            profile: None,
            sid: None,
            rule_name: None,
        })
        .expect("propose REM02");
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve");
    orchestrator
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect("execute");
    assert!(orchestrator.projection().ec_proposal_applied);
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    let projection = reopened.projection();
    assert!(projection.ec_proposal_present);
    assert!(projection.ec_proposal_applied);
    assert!(!projection.ec_proposal_approved);
    assert!(projection.ec_proposal_consumed);
    let json = String::from_utf8(reopened.snapshot_dto().to_json().expect("snapshot json"))
        .expect("utf8 snapshot");
    assert!(!json.contains("Dir#"));
    assert!(!json.contains(std::str::from_utf8(&auditor_code).expect("ascii code")));

    let auditor = reopened
        .submit_secret_ui(SecretPurpose::AuditorCode, &auditor_code)
        .expect("auditor secret");
    reopened
        .dispatch(UiEvent::ResumeAuditor {
            auditor_secret: auditor,
        })
        .expect("auditor resume");
    assert_eq!(
        reopened.dispatch(UiEvent::Stage7ExecuteEc),
        Err(OrchestratorError::Workflow(
            "EC_APPROVAL_INVALIDATED_BY_RESTART"
        ))
    );
    reopened
        .dispatch(UiEvent::Stage7RollbackEc)
        .expect("rollback after reopen");
    assert_eq!(reopened.projection().ec_rolled_back_count, 1);
    assert!(!reopened.projection().ec_proposal_present);
}

#[test]
fn bitlocker_recovery_key_is_revealed_once_and_never_serialized() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    orchestrator.ec_backend = Box::new(RecoveryKeyAdapter::new());
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEcTarget {
            remediation: 9,
            target: Box::new(crate::snapshot::EcTargetDto {
                kind: 11,
                volume_ref: Some("C:".into()),
                ..Default::default()
            }),
        })
        .expect("propose REM09");
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve REM09");
    orchestrator
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect("execute REM09");
    assert!(orchestrator.projection().recovery_key_pending);

    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7ProposeEc {
            remediation: 2,
            profile: None,
            sid: None,
            rule_name: None,
        }),
        Err(OrchestratorError::Workflow(
            "EC_ROLLBACK_REQUIRED_BEFORE_NEW_PROPOSAL"
        ))
    ));
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7ExecuteEc),
        Err(OrchestratorError::Workflow("RECOVERY_KEY_PENDING"))
    ));

    let key = orchestrator
        .read_recovery_key_once()
        .expect("recovery key once");
    assert_eq!(
        &*key,
        b"123456-789012-345678-901234-567890-123456-789012-345678"
    );
    assert!(!orchestrator.projection().recovery_key_pending);
    assert!(matches!(
        orchestrator.read_recovery_key_once(),
        Err(OrchestratorError::Workflow("RECOVERY_KEY_ABSENT"))
    ));
    let json = String::from_utf8(
        orchestrator
            .snapshot_dto()
            .to_json()
            .expect("snapshot json"),
    )
    .expect("utf8");
    assert!(!json.contains("123456-789012"));
}

#[test]
fn failed_ec_effect_blocks_until_reconciliation() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 2,
            profile: None,
            sid: None,
            rule_name: None,
        })
        .expect("propose REM02");
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve");
    orchestrator.ec_backend = Box::new(FailingExecuteAdapter(
        SimNetworkHostRemediationAdapter::new(EnvironmentMode::Test, aak_ports::TargetOs::MacOs, 0),
    ));
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage7ExecuteEc),
        Err(OrchestratorError::ReconciliationRequired)
    ));
    assert!(orchestrator.projection().recovery_required);
    drop(orchestrator);

    let reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    assert!(reopened.projection().recovery_required);
}

#[test]
fn a_rem05_outcome_survives_reopen() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_hosts(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage7RunBaseline)
        .expect("baseline");
    orchestrator
        .dispatch(UiEvent::Stage7ProposeEc {
            remediation: 5,
            profile: None,
            sid: None,
            rule_name: None,
        })
        .expect("propose REM05");
    orchestrator
        .dispatch(UiEvent::Stage7ApproveEc)
        .expect("approve REM05");
    orchestrator
        .dispatch(UiEvent::Stage7ExecuteEc)
        .expect("execute REM05");
    assert!(orchestrator.projection().ec_proposal_applied);
    drop(orchestrator);

    let reopened = MissionOrchestrator::open_existing(mission).expect("reopen REM05 outcome");
    assert_eq!(reopened.projection().ec_verified_count, 1);
}

#[test]
fn reopened_mission_has_no_director_handle_or_replayable_decision() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    drop(orchestrator);

    let reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    assert!(reopened.director_handle.is_none());
    assert_eq!(reopened.last_director_generation, 0);
    assert!(matches!(
        reopened.actor,
        Some(AuthorityContext::BootstrapOnboardingOnly)
    ));
}

#[test]
fn a_closed_mission_reopens_read_only_and_refuses_mutations() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8Finalize)
        .expect("finalized");
    assert_eq!(orchestrator.projection().phase, MissionPhase::Closed);
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen closed");
    assert_eq!(reopened.projection().phase, MissionPhase::Closed);
    assert_eq!(
        reopened.dispatch(UiEvent::Stage5D05 { confirmed: true }),
        Err(OrchestratorError::Stage8(
            Stage8Error::MissionAlreadyClosedReadOnly
        ))
    );
}

#[test]
fn open_existing_refuses_a_legacy_test_snapshot_in_production() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    drop(orchestrator);

    let mut production = mission;
    production.environment = EnvironmentMode::Production;
    production.network_mode = NetworkMode::Real;
    production.collector_mode = CollectorMode::Auto;
    let (unlocked, volume) = production_protection(&production);
    assert_eq!(
        MissionOrchestrator::open_existing_with_volume_protection(
            production,
            CancelToken::new(),
            &unlocked,
            &volume,
        )
        .err(),
        Some(OrchestratorError::Port(
            PortError::IntegrityOrStorageFailure
        ))
    );
}

#[test]
fn a_failed_snapshot_blocks_further_mutations_until_reopen() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    orchestrator.store.set_free_bytes_available(0);

    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        }),
        Err(OrchestratorError::Workflow("SNAPSHOT_NOT_RECORDED"))
    );
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D02 {
            kind: AuditorDesignationKind::OtherPerson,
        }),
        Err(OrchestratorError::ReconciliationRequired)
    );
}

#[test]
fn production_requires_unlocked_key_protection_and_writes_v2_records() {
    let mut mission = config();
    mission.environment = EnvironmentMode::Production;
    mission.network_mode = NetworkMode::Real;
    mission.collector_mode = CollectorMode::Auto;
    assert_eq!(
        MissionOrchestrator::new(mission.clone()).err(),
        Some(OrchestratorError::Workflow("KEY_PROTECTION_REQUIRED"))
    );
    let (unlocked, volume) = production_protection(&mission);
    let orchestrator = MissionOrchestrator::new_with_volume_protection(
        mission.clone(),
        CancelToken::new(),
        &unlocked,
        &volume,
    )
    .expect("unlocked production orchestrator");
    assert!(mission.key_a_dir.join("aak/time_key.sealed").exists());
    assert!(!mission.key_a_dir.join("aak/time.key").exists());
    let record =
        fs::read(orchestrator.auth.cred_record_path(mission.audit_id)).expect("credential record");
    assert_eq!(&record[0..4], b"CRE2");
}

#[test]
fn production_activation_is_blocked_when_time_anchor_is_tampered() {
    let mut mission = config();
    mission.environment = EnvironmentMode::Production;
    mission.network_mode = NetworkMode::Real;
    mission.collector_mode = CollectorMode::Auto;
    let key_a = mission.key_a_dir.clone();
    let (unlocked, volume) = production_protection(&mission);
    let mut orchestrator = MissionOrchestrator::new_with_volume_protection(
        mission,
        CancelToken::new(),
        &unlocked,
        &volume,
    )
    .expect("orchestrator");
    fs::write(key_a.join("aak/time_anchor.bin"), b"tampered").expect("tamper");
    orchestrator.time = RuntimeTimeAdapter::Platform(
        PlatformTimeAdapter::new(key_a, EnvironmentMode::Production).expect("time adapter"),
    );
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Activate {
            envelope_id: "ENV-2026-001".into(),
        }),
        Err(OrchestratorError::ActivationBlocked(
            Stage3BlockReason::ActivationTimeProvenanceIncomplete
        ))
    ));
    assert!(
        !has_activation_record(&orchestrator),
        "1A-07: a blocked activation must not write an activation record"
    );
}

#[test]
fn purge_plan_requires_explicit_confirmation() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let bogus = SecretHandle {
        slot: 0,
        generation: 1,
        kind: 1,
        role_tag: 1,
        pad: [0u8; 6],
    };
    assert!(matches!(
        orchestrator.authorize_purge(bogus, false),
        Err(OrchestratorError::Workflow("PURGE_PLAN_NOT_APPROVED"))
    ));
}

#[test]
fn purge_plan_requires_usable_time() {
    let mut mission = config();
    mission.environment = EnvironmentMode::Production;
    mission.network_mode = NetworkMode::Real;
    mission.collector_mode = CollectorMode::Auto;
    let key_a = mission.key_a_dir.clone();
    let (unlocked, volume) = production_protection(&mission);
    let mut orchestrator = MissionOrchestrator::new_with_volume_protection(
        mission,
        CancelToken::new(),
        &unlocked,
        &volume,
    )
    .expect("orchestrator");
    fs::write(key_a.join("aak/time_anchor.bin"), b"tampered").expect("tamper");
    orchestrator.time = RuntimeTimeAdapter::Platform(
        PlatformTimeAdapter::new(key_a, EnvironmentMode::Production).expect("time adapter"),
    );
    let bogus = SecretHandle {
        slot: 0,
        generation: 1,
        kind: 1,
        role_tag: 1,
        pad: [0u8; 6],
    };
    assert!(matches!(
        orchestrator.authorize_purge(bogus, true),
        Err(OrchestratorError::Workflow("TIME_UNAVAILABLE"))
    ));
}

#[test]
fn activation_guards_before_commit_refuse_any_write() {
    let mut mission = config();
    mission.environment = EnvironmentMode::Production;
    mission.network_mode = NetworkMode::Real;
    mission.collector_mode = CollectorMode::Auto;
    let (unlocked, volume) = production_protection(&mission);
    let mut orchestrator = MissionOrchestrator::new_with_volume_protection(
        mission,
        CancelToken::new(),
        &unlocked,
        &volume,
    )
    .expect("orchestrator");
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Activate {
            envelope_id: "WRONG-ENVELOPE".into(),
        }),
        Err(OrchestratorError::ActivationInputRequired(_))
    ));
    assert!(!has_activation_record(&orchestrator));
}

#[test]
fn export_secret_staging_cannot_overwrite_the_core_generated_handle() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let _ = run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("publish");
    assert!(
        orchestrator.projection().export_secret_available,
        "publish must open the core-generated export secret handle"
    );
    assert_eq!(
        orchestrator.submit_secret_ui(SecretPurpose::ExportSecret, b"attacker-secret"),
        Err(OrchestratorError::Workflow(
            "EXPORT_SECRET_HANDLE_ALREADY_ACTIVE"
        ))
    );
    assert!(orchestrator.projection().export_secret_available);
}

#[test]
fn mission_snapshot_never_contains_codes_or_export_secret() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let auditor_code = run_to_director_validation(&mut orchestrator);
    prepare_deliverables(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("publish");
    orchestrator
        .dispatch(UiEvent::Stage8RevealExportSecret)
        .expect("reveal");
    let export_secret = orchestrator.read_export_secret_ui().expect("export secret");
    let snapshot = orchestrator
        .snapshot_dto()
        .to_json()
        .expect("snapshot json");
    let contains = |needle: &[u8]| {
        snapshot
            .windows(needle.len())
            .any(|window| window == needle)
    };
    assert!(!contains(b"Dir#2026-Strong"));
    assert!(!contains(&auditor_code));
    assert!(!contains(&export_secret));
}

#[test]
fn a_failed_intent_snapshot_prevents_the_network_side_effect() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("approve network plan");
    orchestrator
        .inject_lab_incident(LabIncidentKind::CommitUnknown)
        .expect("incident");

    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage6RunNetwork),
        Err(OrchestratorError::ReconciliationRequired)
    );
    assert_eq!(orchestrator.projection().network_assets, 0);
    assert!(orchestrator.projection().recovery_required);

    orchestrator
        .dispatch(UiEvent::ReconcileDispatch)
        .expect("failed intent reconciles as no effect");
    assert!(!orchestrator.projection().recovery_required);
    assert_eq!(orchestrator.projection().network_assets, 0);
}

#[test]
fn interrupted_dispatch_reopens_blocked_and_reconciles_without_replay() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    let intent_id = orchestrator
        .persist_dispatch_intent()
        .expect("durable intent");
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    let blocked = reopened.projection();
    assert!(blocked.recovery_required);
    assert_eq!(blocked.recovery_intent_id, Some(intent_id));
    assert_eq!(
        reopened.dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        }),
        Err(OrchestratorError::ReconciliationRequired)
    );

    reopened
        .dispatch(UiEvent::ReconcileDispatch)
        .expect("reconcile");
    let reconciled = reopened.projection();
    assert!(!reconciled.recovery_required);
    assert_eq!(reconciled.recovery_intent_id, None);

    reopened
        .dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        })
        .expect("normal event after recovery");
}

#[test]
fn open_existing_detects_a_store_intent_left_without_a_gate() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    orchestrator.store.incidents.force_next_commit_unknown = true;
    let outcome = orchestrator.store.commit_artifact(
        orchestrator.config.audit_id,
        orchestrator.store.current_revision(),
        ArtifactKind::HostEvidence,
        EvidenceOrigin::Real,
        [0xA5; 32],
        1,
    );
    assert!(matches!(outcome, CommitOutcome::Unknown { .. }));
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    let blocked = reopened.projection();
    assert!(blocked.recovery_required);
    assert!(blocked.recovery_intent_id.is_some());
    assert_eq!(
        reopened.dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        }),
        Err(OrchestratorError::ReconciliationRequired)
    );
    reopened
        .dispatch(UiEvent::ReconcileDispatch)
        .expect("store intent reconciles as no effect");
    assert!(!reopened.projection().recovery_required);
}

#[test]
fn open_existing_restores_bootstrap_before_the_director_code_exists() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    orchestrator
        .inject_lab_incident(LabIncidentKind::Inactivity10m)
        .expect("lock");
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    let projection = reopened.projection();
    assert_eq!(projection.actor, "BOOTSTRAP");
    assert!(!projection.session_locked);
    reopened
        .dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        })
        .expect("D01 after bootstrap resume");
}

#[test]
fn resume_director_after_reopen_requires_the_director_code() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    let _auditor_code = run_to_auditor_entry(&mut orchestrator);
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    assert_eq!(reopened.projection().actor, "NONE");
    let wrong = reopened
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Wrong#2026-Strong")
        .expect("wrong director secret");
    assert_eq!(
        reopened.dispatch(UiEvent::ResumeDirector {
            director_secret: wrong,
        }),
        Err(OrchestratorError::Unauthorized)
    );
    let good = reopened
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret");
    reopened
        .dispatch(UiEvent::ResumeDirector {
            director_secret: good,
        })
        .expect("director resume");
    assert_eq!(reopened.projection().actor, "DIRECTOR");
}

#[test]
fn resume_auditor_after_reopen_authenticates_within_the_72h_window() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    let auditor_code = run_to_auditor_entry(&mut orchestrator);
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    let handle = reopened
        .submit_secret_ui(SecretPurpose::AuditorCode, &auditor_code)
        .expect("auditor secret");
    reopened
        .dispatch(UiEvent::ResumeAuditor {
            auditor_secret: handle,
        })
        .expect("auditor resume");
    assert_eq!(reopened.projection().actor, "AUDITOR");
    reopened
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("auditor authority is effective");
}

#[test]
fn open_existing_accepts_a_normalized_envelope_id_input() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    orchestrator
        .dispatch(UiEvent::Activate {
            envelope_id: "  env-2026-001  ".into(),
        })
        .expect("normalized activation");
    drop(orchestrator);

    let reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    assert_eq!(reopened.projection().phase, MissionPhase::Presentation);
}

#[test]
fn expired_auditor_code_can_be_renewed_after_network() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let _ = run_to_auditor_entry(&mut orchestrator);
    assert_eq!(orchestrator.projection().phase, MissionPhase::Network);

    orchestrator.time.advance_ms(72 * 3_600 * 1_000);
    assert_eq!(
        orchestrator.supervisor_tick_now(),
        SupervisorSignal::AuditorExpired
    );
    let expired = orchestrator.projection();
    assert!(expired.auditor_code_expired);
    assert!(!expired.auditor_resume_available);
    assert!(expired.auditor_renewal_required);

    let director = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret");
    orchestrator
        .dispatch(UiEvent::ResumeDirector {
            director_secret: director,
        })
        .expect("director resume");
    orchestrator
        .dispatch(UiEvent::Stage5D06IssueAuditor)
        .expect("renew auditor code in network phase");
    let renewed = orchestrator.projection();
    assert!(renewed.handover_pending);
    assert!(!renewed.auditor_renewal_required);

    let new_code = orchestrator
        .read_handover_code_once()
        .expect("read renewed code");
    orchestrator
        .dispatch(UiEvent::Stage5D06Handover {
            handover: HandoverStatus::DeclaredDelivered,
        })
        .expect("renewed handover");
    let auditor = orchestrator
        .submit_secret_ui(SecretPurpose::AuditorCode, &new_code)
        .expect("auditor secret");
    orchestrator
        .dispatch(UiEvent::Stage5D07AuditorEntry {
            auditor_secret: auditor,
        })
        .expect("renewed D07");

    let projection = orchestrator.projection();
    assert_eq!(projection.phase, MissionPhase::Network);
    assert_eq!(projection.actor, "AUDITOR");
    assert!(projection.auditor_resume_available);
    assert!(!projection.auditor_renewal_required);
}

#[test]
fn d07_replay_does_not_extend_the_72h_window() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let auditor_code = run_to_d07(&mut orchestrator);
    let first_expiry = orchestrator.auditor_expires_utc_s.expect("first expiry");
    orchestrator.time.advance_ms(3_600_000);

    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::AuditorCode, &auditor_code)
        .expect("auditor secret");
    orchestrator
        .dispatch(UiEvent::Stage5D07AuditorEntry {
            auditor_secret: handle,
        })
        .expect("D07 replay");

    assert_eq!(orchestrator.auditor_expires_utc_s, Some(first_expiry));
}

#[test]
fn report_reopens_and_both_roles_can_finish_publication() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    let auditor_code = run_to_director_validation(&mut orchestrator);
    drop(orchestrator);

    let mut reopened = MissionOrchestrator::open_existing(mission).expect("reopen");
    assert_eq!(reopened.projection().phase, MissionPhase::Report);
    assert_eq!(reopened.projection().actor, "NONE");

    let director = reopened
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret");
    reopened
        .dispatch(UiEvent::ResumeDirector {
            director_secret: director,
        })
        .expect("director resume");
    assert!(reopened.projection().director_session_active);

    let auditor = reopened
        .submit_secret_ui(SecretPurpose::AuditorCode, &auditor_code)
        .expect("auditor secret");
    reopened
        .dispatch(UiEvent::ResumeAuditor {
            auditor_secret: auditor,
        })
        .expect("auditor resume");
    assert!(reopened.projection().auditor_session_active);

    prepare_deliverables(&mut reopened);
    reopened
        .dispatch(UiEvent::Stage8PublishDeliverables)
        .expect("publish after dual resume");
}

#[test]
fn open_existing_rejects_a_different_envelope_id() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    drop(orchestrator);

    let mut wrong = mission;
    wrong.envelope_id_expected = "ENV-2026-999".into();
    assert_eq!(
        MissionOrchestrator::open_existing(wrong).err(),
        Some(OrchestratorError::Workflow("ENVELOPE_ID_MISMATCH"))
    );
}

#[test]
fn open_existing_rejects_a_corrupt_snapshot() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    drop(orchestrator);

    let mut snapshots = Vec::new();
    for entry in fs::read_dir(&mission.key_a_dir)
        .expect("read key A")
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(rev) = name
            .strip_prefix("snapshot_")
            .and_then(|value| value.strip_suffix(".bin"))
            .and_then(|value| value.parse::<u64>().ok())
        {
            snapshots.push((rev, entry.path()));
        }
    }
    snapshots.sort_unstable_by_key(|(rev, _)| *rev);
    let path = snapshots.pop().expect("snapshot file").1;
    let mut bytes = fs::read(&path).expect("read snapshot");
    let last = bytes.last_mut().expect("snapshot body");
    *last ^= 0xFF;
    fs::write(&path, bytes).expect("corrupt snapshot");

    assert_eq!(
        MissionOrchestrator::open_existing(mission).err(),
        Some(OrchestratorError::Port(
            PortError::IntegrityOrStorageFailure
        ))
    );
}

#[test]
fn open_existing_rejects_an_unknown_snapshot_schema() {
    let mission = config();
    let mut orchestrator = MissionOrchestrator::new(mission.clone()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    drop(orchestrator);

    let mut store = MountedVolumeAdapter::new(
        mission.key_a_dir.clone(),
        Some(mission.key_b_dir.clone()),
        mission.key_a_id,
        mission.free_bytes_available,
        EvidenceOrigin::Real,
    )
    .expect("store");
    let (_, body) = store
        .latest_snapshot()
        .expect("latest snapshot")
        .expect("snapshot");
    let mut value: serde_json::Value = serde_json::from_slice(&body).expect("json snapshot");
    value["schema"] = serde_json::Value::from(99);
    let rewritten = serde_json::to_vec(&value).expect("rewrite");
    let current = store.current_revision();
    assert!(matches!(
        store.write_snapshot(mission.audit_id, current, &rewritten),
        CommitOutcome::Confirmed { .. }
    ));
    drop(store);

    assert_eq!(
        MissionOrchestrator::open_existing(mission).err(),
        Some(OrchestratorError::Workflow("INVALID_MISSION_SNAPSHOT"))
    );
}

#[test]
fn open_existing_refuses_a_volume_without_snapshot() {
    let mission = config();
    let error = match MissionOrchestrator::open_existing(mission) {
        Ok(_) => panic!("a fresh volume must not open as an existing mission"),
        Err(error) => error,
    };
    assert_eq!(error, OrchestratorError::Workflow("NO_MISSION_SNAPSHOT"));
}

#[test]
fn a_second_mission_cannot_reprovision_the_same_key_a() {
    let mission = config();
    let first = MissionOrchestrator::new(mission.clone()).expect("first mission");
    drop(first);
    let error = match MissionOrchestrator::new(mission) {
        Ok(_) => panic!("a second mission must not reprovision Clé A"),
        Err(error) => error,
    };
    assert_eq!(
        error,
        OrchestratorError::Workflow("MISSION_ALREADY_PROVISIONED_ON_KEY_A")
    );
}

#[test]
fn key_removed_blocks_dispatch_and_secret_staging_until_explicit_recovery() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    orchestrator
        .inject_lab_incident(LabIncidentKind::KeyRemoved)
        .expect("incident");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D05 { confirmed: true }),
        Err(OrchestratorError::Workflow("OPERATIONS_HALTED_KEY_REMOVED"))
    );
    assert_eq!(
        orchestrator.submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong"),
        Err(OrchestratorError::Workflow("OPERATIONS_HALTED_KEY_REMOVED"))
    );
}

#[test]
fn d07_rejects_a_handle_that_was_not_staged_in_the_auditor_input_slot() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    let director_handle = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D07AuditorEntry {
            auditor_secret: director_handle,
        }),
        Err(OrchestratorError::Unauthorized)
    );
}

#[test]
fn unlock_session_rejects_a_handle_not_staged_as_a_director_code() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let _ = run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .inject_lab_incident(LabIncidentKind::Inactivity10m)
        .expect("lock");
    let auditor = orchestrator
        .submit_secret_ui(SecretPurpose::AuditorCode, b"12345678")
        .expect("auditor handle");
    assert_eq!(
        orchestrator.dispatch(UiEvent::UnlockSession {
            director_secret: auditor,
        }),
        Err(OrchestratorError::Unauthorized)
    );
    assert_eq!(orchestrator.header.director_failures, 0);
}

#[test]
fn d06_renewal_outside_declarations_requires_an_authenticated_director() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator.director_actor = None;
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D06IssueAuditor),
        Err(OrchestratorError::Unauthorized)
    );

    let director = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret");
    orchestrator
        .dispatch(UiEvent::ResumeDirector {
            director_secret: director,
        })
        .expect("director resume");
    orchestrator
        .dispatch(UiEvent::Stage5D06IssueAuditor)
        .expect("Director can renew the Auditor code after D07");
    assert!(orchestrator.projection().handover_pending);
}

#[test]
fn director_validation_checks_the_report_state_before_consuming_the_code() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_director_validation(&mut orchestrator);
    let digest = orchestrator.stage8_view().candidate_digest;
    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("fresh director secret");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage8ValidateDirector {
            presented_candidate_digest: digest,
            director_secret: handle,
        }),
        Err(OrchestratorError::Workflow(
            "REPORT_NOT_AWAITING_DIRECTOR_VALIDATION"
        ))
    );
    // The rejected state did not burn the one-shot code: it is still active and verifiable.
    assert!(orchestrator.verify_director_secret(handle).is_ok());
}

#[test]
fn d06_cannot_be_replayed_without_a_fresh_director_code() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let _ = run_to_d07(&mut orchestrator);
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D06IssueAuditor),
        Err(OrchestratorError::Unauthorized)
    );
    let fresh = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("fresh director secret");
    orchestrator
        .dispatch(UiEvent::ResumeDirector {
            director_secret: fresh,
        })
        .expect("director resume");
    orchestrator
        .dispatch(UiEvent::Stage5D06IssueAuditor)
        .expect("renewal with a fresh code");
}

#[test]
fn director_code_policy_rejects_short_and_repeated_codes() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_declarations(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage5D01 {
            risk: PerceivedRiskLevel::Modere,
        })
        .expect("d01");
    orchestrator
        .dispatch(UiEvent::Stage5D02 {
            kind: AuditorDesignationKind::OtherPerson,
        })
        .expect("d02");
    orchestrator
        .dispatch(UiEvent::Stage5D03 {
            has_contradiction: false,
            include_byod: false,
            authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        })
        .expect("d03");

    let short = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"short")
        .expect("stage short");
    assert_eq!(
        orchestrator.dispatch(UiEvent::Stage5D04 {
            director_secret: short,
        }),
        Err(OrchestratorError::Workflow("DIRECTOR_CODE_TOO_SHORT"))
    );
    for weak_code in [b"aaaaaaaaaaaa".as_slice(), b"123456789012", b"password1234"] {
        let weak = orchestrator
            .submit_secret_ui(SecretPurpose::DirectorCode, weak_code)
            .expect("stage weak");
        assert_eq!(
            orchestrator.dispatch(UiEvent::Stage5D04 {
                director_secret: weak,
            }),
            Err(OrchestratorError::Workflow("DIRECTOR_CODE_TOO_WEAK")),
            "{weak_code:?}"
        );
    }
    let good = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("stage good");
    orchestrator
        .dispatch(UiEvent::Stage5D04 {
            director_secret: good,
        })
        .expect("valid director code");
}

#[test]
fn a_consumed_director_handle_cannot_be_replayed() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let _ = run_to_auditor_entry(&mut orchestrator);
    let handle = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("director secret");
    assert!(orchestrator.verify_director_secret(handle).is_ok());
    assert_eq!(
        orchestrator.verify_director_secret(handle),
        Err(OrchestratorError::Workflow("DIRECTOR_CODE_REPLAYED"))
    );
    let fresh = orchestrator
        .submit_secret_ui(SecretPurpose::DirectorCode, b"Dir#2026-Strong")
        .expect("fresh director secret");
    assert!(orchestrator.verify_director_secret(fresh).is_ok());
}

#[test]
fn supervisor_checkpoint_cancels_the_shared_token_on_key_removal() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let _ = run_to_auditor_entry(&mut orchestrator);
    let token = orchestrator.cancel_token();
    assert!(!token.is_cancelled());
    orchestrator
        .inject_lab_incident(LabIncidentKind::KeyRemoved)
        .expect("key removed incident");
    assert_eq!(
        orchestrator.supervisor_checkpoint(),
        Err(OrchestratorError::Port(PortError::CancelledBySupervisor))
    );
    assert!(token.is_cancelled());
}

#[test]
fn ask_alfred_is_static_offline_and_never_needs_a_secret() {
    let orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let block = orchestrator
        .ask_alfred("D04", AccompanimentMode::Comprendre)
        .expect("alfred");
    assert!(!block.summary_fr.is_empty());
    assert!(!block.summary_en.is_empty());
    assert!(block.limits_reminder_fr.contains("hors-ligne"));
    assert!(block.limits_reminder_en.contains("offline"));
}

#[test]
fn qualification_runtime_matrix_is_write_once() {
    let digest = aak_ports::ec_qualification::QUALIFICATION_EVIDENCE_DIGEST;
    let actions = vec![aak_ports::EcRemediationId::Rem01EnableFirewall];
    let run = |persisted, environment, host, helper| {
        super::lifecycle::effective_qualified_actions(
            persisted,
            &actions,
            environment,
            host,
            helper,
        )
    };
    assert_eq!(
        run(Some(digest), EnvironmentMode::Production, true, true),
        actions
    );
    assert!(run(None, EnvironmentMode::Production, true, true).is_empty());
    assert!(run(Some([1u8; 32]), EnvironmentMode::Production, true, true).is_empty());
    assert!(run(Some(digest), EnvironmentMode::Production, false, true).is_empty());
    assert!(run(Some(digest), EnvironmentMode::Production, true, false).is_empty());
    assert_eq!(
        run(Some(digest), EnvironmentMode::Test, false, false),
        actions
    );
}

#[test]
fn safe_pause_blocks_mutations_until_resumed() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    let paused = orchestrator
        .dispatch(UiEvent::PauseSafe)
        .expect("safe pause");
    assert!(paused.safe_paused);
    assert!(matches!(
        orchestrator.dispatch(UiEvent::Stage6ApproveNetworkPlan),
        Err(OrchestratorError::Workflow("MISSION_SAFE_PAUSED"))
    ));
    let resumed = orchestrator
        .dispatch(UiEvent::ResumeSafe)
        .expect("safe resume");
    assert!(!resumed.safe_paused);
    assert!(orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .is_ok());
}

#[test]
fn network_progress_excludes_excluded_targets_from_done_and_total() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    let entry = |last: u8| aak_core::TargetEntry {
        label: format!("PC-{last}"),
        ipv4: [192, 168, 50, last],
        mac: None,
        ports: Vec::new(),
        services: Vec::new(),
        database_protocol: None,
        expected_os: aak_core::ExpectedOs::Unknown,
        source: aak_core::TargetSource::Declared,
    };
    orchestrator.targets =
        TargetList::from_entries(vec![entry(10), entry(20)]).expect("target list");
    let one_target = u16::try_from(network_pairs(&entry(10)).len()).expect("pairs");
    orchestrator.network_done_masks = vec![0b111, 0b11111];
    let projection = orchestrator.projection();
    assert_eq!(projection.network_pairs_total, one_target * 2);
    assert_eq!(projection.network_pairs_done, 8);

    orchestrator.excluded_addresses = vec![[192, 168, 50, 20]];
    let projection = orchestrator.projection();
    assert_eq!(projection.network_pairs_total, one_target);
    assert_eq!(projection.network_pairs_done, 3);
}

#[test]
fn r20_approval_is_single_use_target_bound_and_available_after_scan() {
    let mut cfg = config();
    cfg.network_mode = NetworkMode::Real;
    let mut orchestrator = MissionOrchestrator::new(cfg).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator.targets = TargetList::from_entries(vec![aak_core::TargetEntry {
        label: "NAS".into(),
        ipv4: [192, 168, 50, 30],
        mac: Some([1, 2, 3, 4, 5, 6]),
        ports: Vec::new(),
        services: Vec::new(),
        database_protocol: None,
        expected_os: aak_core::ExpectedOs::Unknown,
        source: aak_core::TargetSource::Declared,
    }])
    .expect("targets");
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("plan approved");

    let pending = orchestrator
        .approve_r20_probe("192.168.50.30")
        .expect("approval");
    assert_eq!(pending.r20_approvals.len(), 1);
    assert_eq!(pending.r20_approvals[0].approval_id, 1);
    assert!(pending.r20_approvals[0].consumed_at_utc_s.is_none());
    assert_eq!(
        pending.network_assets, 0,
        "approval must not emit or allocate"
    );
    assert_eq!(
        orchestrator
            .approve_r20_probe("192.168.50.30")
            .expect("idempotent pending approval")
            .r20_approvals
            .len(),
        1
    );

    let (record, entry, _slot) = orchestrator
        .consume_r20_approval(1)
        .expect("consume approval");
    assert_eq!(record.approval_id, 1);
    assert_eq!(entry.ipv4, [192, 168, 50, 30]);
    let consumed = orchestrator.projection();
    assert!(consumed.r20_approvals[0].consumed_at_utc_s.is_some());
    assert!(!orchestrator.target_slots.is_empty());
    assert!(orchestrator.snapshot_dto().r20_approvals[0]
        .consumed_at_utc_s
        .is_some());
    assert!(matches!(
        orchestrator.consume_r20_approval(1),
        Err(OrchestratorError::Workflow("R20_APPROVAL_CONSUMED"))
    ));
    assert!(matches!(
        orchestrator.execute_r20_probe(99),
        Err(OrchestratorError::Workflow("R20_APPROVAL_UNKNOWN"))
    ));

    orchestrator.phase = MissionPhase::Hosts;
    let after_scan = orchestrator
        .approve_r20_probe("192.168.50.30")
        .expect("approval after scan");
    assert_eq!(after_scan.r20_approvals.len(), 2);
    assert_eq!(after_scan.r20_approvals[1].approval_id, 2);
    orchestrator.stage5.scope_version =
        aak_ports::ScopeVersion(orchestrator.stage5.scope_version.0.saturating_add(1));
    assert!(matches!(
        orchestrator.consume_r20_approval(2),
        Err(OrchestratorError::Workflow("R20_APPROVAL_STALE"))
    ));
}

#[test]
fn simulated_network_partial_report_uses_simulated_origin() {
    let mut orchestrator = MissionOrchestrator::new(config()).expect("orchestrator");
    run_to_auditor_entry(&mut orchestrator);
    orchestrator
        .dispatch(UiEvent::Stage6ApproveNetworkPlan)
        .expect("plan approved");
    orchestrator
        .dispatch(UiEvent::Stage6CloseNetworkPartial)
        .expect("partial close");
    let report_path = orchestrator
        .config
        .key_a_dir
        .join(orchestrator.summary_name("network_report"));
    let report = fs::read_to_string(report_path).expect("network report");
    assert!(report.contains("\"origin\":\"SIMULATED\""), "{report}");
    assert!(report.contains("\"total_pairs\":0"), "{report}");
}
