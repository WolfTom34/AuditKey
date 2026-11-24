//! G-08: the qualification plan is complete and honest; no unexecuted campaign is marked PASS.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::Deserialize;

const PLAN: &str = include_str!("../../../reports/v1/acceptance/qualification-plan.toml");

#[derive(Deserialize)]
struct QualificationPlan {
    version: u16,
    status: String,
    od3: Od3,
    od4: Od4,
    campaign: Vec<Campaign>,
}

#[derive(Deserialize)]
struct Od3 {
    macos_version: String,
    macos_arch: String,
    macos_build: String,
    macos_hardware: String,
    windows_version: String,
    windows_edition: String,
    windows_build: String,
    windows_hardware: String,
    status: String,
}

#[derive(Deserialize)]
struct Od4 {
    environment: String,
    internet: String,
    snapshots: bool,
    rollback: bool,
    signer: String,
    status: String,
}

#[derive(Deserialize)]
struct Campaign {
    id: String,
    domain: String,
    description: String,
    status: String,
    evidence: String,
    #[serde(default)]
    blocked_by: Option<String>,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("repo root")
        .to_path_buf()
}

#[test]
fn plan_is_prepared_not_executed_and_configurations_are_explicit() {
    let plan: QualificationPlan = toml::from_str(PLAN).expect("qualification plan");
    assert_eq!(plan.version, 1);
    assert_eq!(plan.status, "PREPARED_NOT_EXECUTED");
    assert_eq!(plan.od3.status, "BLOCKED");
    assert_eq!(plan.od3.macos_version, "27.2");
    assert_eq!(plan.od3.macos_arch, "Apple Silicon");
    assert_eq!(plan.od3.windows_version, "11 26H2");
    assert_eq!(plan.od3.windows_edition, "Pro x64");
    assert!(!plan.od3.macos_build.is_empty());
    assert!(!plan.od3.macos_hardware.is_empty());
    assert!(!plan.od3.windows_build.is_empty());
    assert!(!plan.od3.windows_hardware.is_empty());
    assert_eq!(plan.od4.status, "DECIDED");
    assert_eq!(plan.od4.environment, "ISOLATED_LAB");
    assert_eq!(plan.od4.internet, "NONE");
    assert!(plan.od4.snapshots);
    assert!(plan.od4.rollback);
    assert_eq!(plan.od4.signer, "PRODUCT_OWNER");
}

#[test]
fn all_required_campaigns_are_present_and_none_claims_execution() {
    let plan: QualificationPlan = toml::from_str(PLAN).expect("qualification plan");
    let ids: BTreeSet<&str> = plan
        .campaign
        .iter()
        .map(|campaign| campaign.id.as_str())
        .collect();
    for id in [
        "C-HOST-MACOS",
        "C-HOST-WINDOWS",
        "C-NETWORK",
        "C-EC",
        "C-EXPORT",
        "C-BACKUP",
        "C-CRYPTO",
        "C-RETENTION",
        "C-OFFLINE",
        "C-AUDIT",
    ] {
        assert!(ids.contains(id), "missing campaign {id}");
    }
    let domains: BTreeSet<&str> = plan
        .campaign
        .iter()
        .map(|campaign| campaign.domain.as_str())
        .collect();
    for domain in [
        "host",
        "network",
        "ec",
        "export",
        "backup",
        "crypto",
        "retention",
        "transverse",
    ] {
        assert!(domains.contains(domain), "missing domain {domain}");
    }
    let root = repo_root();
    for campaign in &plan.campaign {
        assert!(!campaign.description.is_empty(), "{}", campaign.id);
        assert!(!campaign.evidence.is_empty(), "{}", campaign.id);
        assert!(
            matches!(campaign.status.as_str(), "TO_RUN" | "PARTIAL" | "BLOCKED"),
            "{} must not claim an unexecuted PASS/QUALIFIED",
            campaign.id
        );
        if campaign.status == "QUALIFIED" {
            assert!(
                root.join(&campaign.evidence).exists(),
                "{} must provide evidence",
                campaign.id
            );
        }
    }
    let ec = plan
        .campaign
        .iter()
        .find(|campaign| campaign.id == "C-EC")
        .expect("C-EC");
    assert_eq!(ec.status, "PARTIAL");
    assert!(ec
        .blocked_by
        .as_deref()
        .is_some_and(|reason| !reason.is_empty()));
}
