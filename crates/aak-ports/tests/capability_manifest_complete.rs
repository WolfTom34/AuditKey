//! P0: the V1 capability manifest is complete and never claims qualification without evidence.

use std::collections::BTreeSet;

use aak_ports::{
    CapabilityFunction, FunctionCapabilityManifest, FunctionFeasibilityStatus, HostControlId,
    NetControlId, NetDiscoveryOp, TargetArch, TargetOs, TargetOsVersion,
};

const MANIFEST_JSON: &str = include_str!("../../../capabilities/v1/manifest.json");

fn os_tag(os: TargetOs) -> &'static str {
    match os {
        TargetOs::MacOs => "MACOS",
        TargetOs::Windows => "WINDOWS",
        TargetOs::Other => "OTHER",
    }
}

fn status_tag(status: FunctionFeasibilityStatus) -> String {
    match status {
        FunctionFeasibilityStatus::Specified => "SPECIFIED".to_owned(),
        FunctionFeasibilityStatus::Simulated { hypothesis_id } => {
            format!("SIMULATED:{}", hypothesis_id.0)
        }
        FunctionFeasibilityStatus::ImplementedUntested => "IMPLEMENTED_UNTESTED".to_owned(),
        FunctionFeasibilityStatus::Declared => "DECLARED".to_owned(),
        FunctionFeasibilityStatus::TestedOnIdentifiedConfig => {
            "TESTED_ON_IDENTIFIED_CONFIG".to_owned()
        }
        FunctionFeasibilityStatus::Unavailable { reason_code } => {
            format!("UNAVAILABLE:{reason_code}")
        }
        FunctionFeasibilityStatus::NotApplicableWithReason { reason_code } => {
            format!("NOT_APPLICABLE_WITH_REASON:{reason_code}")
        }
        FunctionFeasibilityStatus::Blocked { policy_param } => {
            format!("BLOCKED:{policy_param}")
        }
    }
}

fn rust_tuple(
    function: CapabilityFunction,
    os: TargetOs,
    os_version: TargetOsVersion,
    arch: TargetArch,
    status: FunctionFeasibilityStatus,
) -> String {
    format!(
        "{}|{}|{}|{}|{}",
        function,
        os_tag(os),
        os_version,
        arch,
        status_tag(status)
    )
}

fn json_tuple(entry: &serde_json::Value) -> String {
    let function = entry["function"].as_str().expect("function");
    let os = entry["os"].as_str().expect("os");
    let os_version = entry["osVersion"].as_str().expect("osVersion");
    let arch = entry["arch"].as_str().expect("arch");
    let status = entry["status"].as_str().expect("status");
    let suffix = if let Some(hypothesis) = entry.get("hypothesisId").and_then(|v| v.as_str()) {
        format!(":{hypothesis}")
    } else if let Some(reason) = entry.get("reasonCode").and_then(|v| v.as_u64()) {
        format!(":{reason}")
    } else {
        String::new()
    };
    format!("{function}|{os}|{os_version}|{arch}|{status}{suffix}")
}

#[test]
fn code_skeleton_is_complete_and_honest() {
    let manifest = FunctionCapabilityManifest::v1_skeleton();
    assert_eq!(manifest.validate(), Ok(()));
    assert!(manifest.is_v1_complete());
    let expected_entries = 2 * (26 + 24 + 1 + 7 + 18 + 4);
    assert_eq!(manifest.entries.len(), expected_entries);
    assert!(manifest.entries.iter().all(|entry| {
        !matches!(
            entry.status,
            FunctionFeasibilityStatus::TestedOnIdentifiedConfig
        )
    }));
}

#[test]
fn json_manifest_matches_the_rust_skeleton_exactly() {
    let value: serde_json::Value =
        serde_json::from_str(MANIFEST_JSON).expect("manifest must be valid JSON");
    assert_eq!(value["schemaVersion"], 1);
    let entries = value["entries"].as_array().expect("entries array");
    let expected_entries = 2 * (26 + 24 + 1 + 7 + 18 + 4);
    assert_eq!(entries.len(), expected_entries);

    let json_set: BTreeSet<String> = entries.iter().map(json_tuple).collect();
    assert_eq!(json_set.len(), entries.len(), "JSON tuples must be unique");

    let rust_set: BTreeSet<String> = FunctionCapabilityManifest::v1_skeleton()
        .entries
        .into_iter()
        .map(|entry| {
            rust_tuple(
                entry.function,
                entry.os,
                entry.os_version,
                entry.arch,
                entry.status,
            )
        })
        .collect();
    assert_eq!(rust_set, json_set);
}

#[test]
fn json_manifest_covers_all_50_controls_and_cross_cutting_functions() {
    let value: serde_json::Value =
        serde_json::from_str(MANIFEST_JSON).expect("manifest must be valid JSON");
    let entries = value["entries"].as_array().expect("entries array");
    let tuples: BTreeSet<String> = entries
        .iter()
        .map(|entry| {
            format!(
                "{}|{}|{}",
                entry["function"].as_str().unwrap_or_default(),
                entry["os"].as_str().unwrap_or_default(),
                entry["arch"].as_str().unwrap_or_default()
            )
        })
        .collect();

    for control in 0..26u8 {
        assert!(HostControlId::from_index(control).is_some());
        let code = format!("H{:02}", control + 1);
        for os in ["MACOS", "WINDOWS"] {
            assert!(
                tuples.contains(&format!("{code}|{os}|AARCH64"))
                    || tuples.contains(&format!("{code}|{os}|X86_64"))
            );
        }
    }
    for index in 1..=24u8 {
        let id = NetControlId::new(index).expect("network control");
        let code = format!("R{:02}", id.index() + 1);
        for os in ["MACOS", "WINDOWS"] {
            assert!(
                tuples.contains(&format!("{code}|{os}|AARCH64"))
                    || tuples.contains(&format!("{code}|{os}|X86_64"))
            );
        }
    }
    for code in [
        "NET00_NET01",
        "NET02",
        "NET03",
        "NET04",
        "NET05",
        "NET06",
        "NET07",
        "NET08",
    ] {
        for os in ["MACOS", "WINDOWS"] {
            assert!(
                tuples.contains(&format!("{code}|{os}|AARCH64"))
                    || tuples.contains(&format!("{code}|{os}|X86_64"))
            );
        }
    }
    for code in [
        1u8, 2, 3, 4, 5, 6, 7, 9, 11, 12, 14, 16, 17, 19, 20, 21, 22, 23,
    ] {
        let code = format!("REM{code:02}");
        assert!(tuples.contains(&format!("{code}|WINDOWS|X86_64")));
        assert!(tuples.contains(&format!("{code}|MACOS|AARCH64")));
    }
    for code in ["EXPORT", "BACKUP_B", "ALFRED", "READER_T11"] {
        assert!(tuples.contains(&format!("{code}|MACOS|AARCH64")));
        assert!(tuples.contains(&format!("{code}|WINDOWS|X86_64")));
    }
}

#[test]
fn capability_function_codes_are_canonical() {
    let host = CapabilityFunction::HostControl(HostControlId::H01);
    let network = CapabilityFunction::NetworkControl(NetControlId::new(24).expect("R24"));
    assert_eq!(host.to_string(), "H01");
    assert_eq!(network.to_string(), "R24");
    assert_eq!(CapabilityFunction::ReaderT11.to_string(), "READER_T11");
    assert_eq!(
        CapabilityFunction::NetworkDiscovery(NetDiscoveryOp::Net07PassiveBroadcastListen)
            .to_string(),
        "NET07"
    );
}
