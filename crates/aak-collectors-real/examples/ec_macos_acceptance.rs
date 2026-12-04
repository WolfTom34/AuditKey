//! Manual macOS EC acceptance kit (run only on the disposable reference Mac).
//!
//! Usage:
//!   cargo run -p aak-collectors-real --example ec_macos_acceptance -- pre-state
//!   cargo run -p aak-collectors-real --example ec_macos_acceptance -- apply
//!
//! `apply` performs REM01, REM04, and REM05 with the real bounded adapter, reads the
//! independent post-condition, then restores the captured pre-state. It never leaves the
//! machine modified when rollback succeeds.

use aak_collectors_real::RealMacRemediationAdapter;
use aak_ports::{
    hex_encode, ArtifactRef, AssetId, AuditId, CancelToken, EcRemediationId, EcTargetParams,
    ExecutionBudget, RemediationPort, SingleUseEcApproval, TargetOs,
};
use std::process::Command;

const AUDIT: AuditId = AuditId([0xEC; 16]);
const ASSET: AssetId = AssetId([0xEC; 16]);
const BUDGET: ExecutionBudget = ExecutionBudget {
    timeout_ms: 30_000,
    max_output_bytes: 65_536,
};

fn main() {
    let mode = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "pre-state".into());
    if mode != "pre-state" && mode != "apply" {
        eprintln!("usage: ec_macos_acceptance [pre-state|apply]");
        std::process::exit(2);
    }
    require_reference_host();
    let mut adapter = RealMacRemediationAdapter::lab_unqualified();
    for (remediation, target) in targets() {
        let (before_digest, before_raw) = adapter
            .read_pre_state(remediation, &target, BUDGET)
            .unwrap_or_else(|error| fail(&format!("{remediation:?} pre-state: {error:?}")));
        let before = String::from_utf8_lossy(&before_raw).trim().to_owned();
        if mode == "pre-state" {
            println!(
                "{}",
                serde_json::json!({
                    "remediation": format!("{remediation:?}"),
                    "before": before,
                    "beforeSha256": hex_encode(&before_digest),
                })
            );
            continue;
        }
        let mut approval = SingleUseEcApproval {
            approval_id: 1,
            audit_id: AUDIT,
            asset_id: ASSET,
            remediation,
            target_digest: target.digest(),
            target_kind: target.kind(),
            before_state_digest: before_digest,
            consumed: false,
        };
        let evidence: ArtifactRef = adapter
            .execute_ec_remediation(
                &mut approval,
                &target,
                before_digest,
                BUDGET,
                &CancelToken::new(),
            )
            .unwrap_or_else(|error| fail(&format!("{remediation:?} execute: {error:?}")));
        let verification = adapter
            .verify_remediation_independently(remediation, &target, BUDGET)
            .unwrap_or_else(|error| fail(&format!("{remediation:?} verify: {error:?}")));
        let rollback = adapter
            .rollback_ec_remediation(
                remediation,
                &target,
                &before_raw,
                BUDGET,
                &CancelToken::new(),
            )
            .unwrap_or_else(|error| fail(&format!("{remediation:?} rollback: {error:?}")));
        println!(
            "{}",
            serde_json::json!({
                "remediation": format!("{remediation:?}"),
                "before": before,
                "beforeSha256": hex_encode(&before_digest),
                "verificationObservation": verification.observation_code,
                "rollbackObservation": rollback.observation_code,
                "evidenceSha256": hex_encode(&evidence.sha256),
            })
        );
    }
}

fn targets() -> [(EcRemediationId, EcTargetParams); 3] {
    [
        (
            EcRemediationId::Rem01EnableFirewall,
            EcTargetParams::MacOsFirewall,
        ),
        (
            EcRemediationId::Rem04DisableGuestAccount,
            EcTargetParams::MacOsGuestAccount,
        ),
        (
            EcRemediationId::Rem05DisableExposedService,
            EcTargetParams::MacOsRemoteManagement,
        ),
    ]
}

fn require_reference_host() {
    let build = command("sw_vers", &["-buildVersion"]);
    let version = command("sw_vers", &["-productVersion"]);
    let model = command("sysctl", &["-n", "hw.model"]);
    if version.trim() != "27.2.1" || build.trim() != "26B131" || model.trim() != "Mac15,6" {
        fail(&format!(
            "reference mismatch: macOS {version}/{build}, model {model}"
        ));
    }
    if !cfg!(target_os = "macos") {
        fail("macOS is required");
    }
    let _ = TargetOs::MacOs;
}

fn command(program: &str, args: &[&str]) -> String {
    let output = Command::new(program).args(args).output();
    match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().to_owned()
        }
        _ => fail(&format!("cannot read {program} {args:?}")),
    }
}

fn fail(message: &str) -> ! {
    eprintln!("EC_ACCEPTANCE_REFUSED: {message}");
    std::process::exit(1);
}
