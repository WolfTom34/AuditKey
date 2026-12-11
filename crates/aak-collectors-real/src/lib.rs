//! `aak-collectors-real` — read-only, bounded macOS/Windows host collectors (`HST01`, `M01..M08`
//! `H01..H26`), deterministic rules projection, and verified JSON/Markdown deliverables.
//!
//! No shell, no network, no update installation, no reboot, no secret read, and no OS mutation.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod ec_dispatch;
pub mod ec_exec;
pub mod local_identity;
pub mod m01_to_m03_collectors;
mod m04_identity_collectors;
mod m05_exposure_collectors;
mod m06_peripherals_collectors;
mod m07_software_collectors;
mod m08_backup_collectors;
#[cfg(target_os = "macos")]
pub mod macos_helper;
#[cfg(not(target_os = "macos"))]
#[path = "macos_helper_stub.rs"]
pub mod macos_helper;
pub mod network_real;
mod probe;
pub mod reason_codes;
pub mod remediation_macos;
#[cfg(target_os = "macos")]
pub use macos_helper::{MacHelperClient, MacHelperOutput};
pub mod remediation_macos_backup;
pub mod remediation_macos_browser;
pub mod remediation_macos_identity;
pub mod remediation_macos_maintenance;
pub mod remediation_macos_network;
pub mod remediation_macos_services;
pub mod remediation_macos_session;
pub mod remediation_macos_shares;
mod remediation_real;
pub mod remediation_windows_browser;
pub mod remediation_windows_encryption;
pub mod remediation_windows_identity;
pub mod remediation_windows_maintenance;
pub mod remediation_windows_network;
pub mod remediation_windows_services;
pub mod remediation_windows_session;
pub mod remediation_windows_shares;
pub mod remediation_windows_usb;
pub mod rules_bridge;
pub mod support_check;
pub mod update_check;
pub mod verified_deliverable;

pub use aak_ports::EcTargetParams;
pub use ec_dispatch::macos_rollback_script;
pub use local_identity::{
    detect_target_os, parse_first_ipv4, parse_first_mac, parse_physical_interface,
    parse_quoted_value, parse_windows_adapter_pair, read_minimal_identity, stable_hash64,
    stdout_text, CommandOutput,
};
pub use m01_to_m03_collectors::{
    parse_bde_protection, parse_filevault_status, parse_netsh_firewall, parse_socketfilter_state,
    RawCollectorOutput, RealHostCollector,
};
pub use network_real::db_handshake::R03_DB_PROTOCOL_UNSPECIFIED;
pub use network_real::{
    build_dns_query, classify_port, dns_answer_count, is_ssdp_datagram, parse_arp_entries,
    parse_arp_neighbors, parse_mac_address, parse_macos_gateway, parse_windows_gateway,
    parse_windows_neighbor_entries, parse_windows_neighbors, service_controls, ObservedNeighbor,
    RealNetworkAdapter, NETWORK_PROBE_BUDGET, SMB1_ONLY,
};
pub use remediation_macos::{plan_for_macos, MacEcCommandPlan, RealMacRemediationAdapter};
pub use remediation_real::{plan_for, EcCommandPlan, RealRemediationAdapter};
pub use rules_bridge::control_record_to_normalized_fact;
pub use support_check::{check_os_support, SupportObservation};
pub use update_check::{
    check_update_availability, parse_macos_list, parse_windows_json, UpdateAvailability,
    UpdateCheckStatus, UpdateItem, UPDATE_CHECK_BUDGET,
};
pub use verified_deliverable::{
    deliverable_json_path, escape_json_text, render_json, render_markdown,
    write_and_verify_deliverable, ControlRecord, VerifiedDeliverable, DELIVERABLE_SCHEMA,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local_identity::run_bounded_command;
    use aak_ports::{
        sha256_digest, ArtifactKind, ArtifactRef, AssetId, AuditId, CancelToken, CapabilitySupport,
        DataQuality, EnvironmentMode, EvidenceOrigin, ExecutionBudget, HostCollectorPort,
        HostControlId, KeyAStatus, OperationalKeyAId, OriginTag, PortError, TargetOs,
    };
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "aak_collectors_test_{}_{}_{}",
            std::process::id(),
            id,
            label
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn verified_key_a() -> KeyAStatus {
        KeyAStatus {
            key_a_id: OperationalKeyAId([0xA1; 16]),
            integrity_verified: true,
            origin: EvidenceOrigin::Real,
        }
    }

    const BUDGET: ExecutionBudget = ExecutionBudget {
        timeout_ms: 5_000,
        max_output_bytes: 65_536,
    };

    const ASSET: AssetId = AssetId([0x42; 16]);

    fn evidence_ref(sha256: [u8; 32]) -> ArtifactRef {
        ArtifactRef {
            sha256,
            revision: 1,
            len_kb: 1,
            origin_tag: OriginTag::Real,
            kind: ArtifactKind::HostEvidence,
        }
    }

    fn record(control: HostControlId, quality: DataQuality, code: u32) -> ControlRecord {
        ControlRecord {
            asset_id: ASSET,
            run_id: 1,
            control,
            support: CapabilitySupport::AvailableVerified,
            quality,
            observation_code: code,
            evidence_ref: evidence_ref(sha256_digest(&[control as u8])),
            origin: EvidenceOrigin::Real,
        }
    }

    #[test]
    fn parsers_extract_mac_ipv4_uuid_and_physical_interface_strictly() {
        let ifconfig = "utun3: flags=8051<UP,POINTOPOINT,RUNNING>\n\tinet 10.8.0.2 --> 10.8.0.1\nen0: flags=8863<UP,BROADCAST,SMART,RUNNING,SIMPLEX,MULTICAST> mtu 1500\n\tether 02:1a:2b:3c:4d:5e\n\tinet 192.168.1.42 netmask 0xffffff00\n";
        assert_eq!(
            parse_first_mac(ifconfig),
            Some([0x02, 0x1a, 0x2b, 0x3c, 0x4d, 0x5e])
        );
        assert_eq!(parse_first_ipv4(ifconfig), Some([10, 8, 0, 2]));
        let (name, mac, ip) = parse_physical_interface(ifconfig).expect("en0");
        assert_eq!(name, "en0");
        assert_eq!(mac, [0x02, 0x1a, 0x2b, 0x3c, 0x4d, 0x5e]);
        assert_eq!(ip, Some([192, 168, 1, 42]));

        assert_eq!(
            parse_first_mac("\"02-1A-2B-3C-4D-5E\",\"\\Device\\Tcpip_{GUID}\",\"N/A\""),
            Some([0x02, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E])
        );
        assert_eq!(
            parse_first_ipv4("   IPv4 Address. . . . . . . . . . . : 10.0.0.15(Preferred)\n"),
            Some([10, 0, 0, 15])
        );
        assert_eq!(
            parse_first_ipv4("inet 169.254.10.20 netmask 0xffff0000"),
            None
        );
        assert_eq!(parse_first_ipv4("inet 127.0.0.1 netmask 0xff000000"), None);

        let ioreg = "  \"IOPlatformUUID\" = \"12345678-ABCD-EF01-2345-6789ABCDEF01\"\n";
        assert_eq!(
            parse_quoted_value(ioreg, "IOPlatformUUID").as_deref(),
            Some("12345678-ABCD-EF01-2345-6789ABCDEF01")
        );
        assert_eq!(
            parse_quoted_value("header IOPlatformUUID\n", "IOPlatformUUID"),
            None
        );
    }

    #[test]
    fn windows_fixtures_are_parsed_or_refused_never_guessed() {
        assert_eq!(
            parse_netsh_firewall(
                "Profile Domain\nState ON\n\nProfile Private\nState ON\n\nProfile Public\nState ON\n"
            ),
            Some(true)
        );
        assert_eq!(
            parse_netsh_firewall(
                "Profile Domain\nState ON\n\nProfile Private\nState OFF\n\nProfile Public\nState ON\n"
            ),
            Some(false)
        );
        assert_eq!(
            parse_netsh_firewall("Pare-feu Domaine\nÉtat Activé\n"),
            None
        );
        assert_eq!(parse_bde_protection("Protection On"), Some(true));
        assert_eq!(parse_bde_protection("Protection Off"), Some(false));
        assert_eq!(parse_bde_protection("Protection désactivée"), None);
        assert_eq!(parse_filevault_status("FileVault is On."), Some(true));
        assert_eq!(parse_filevault_status("FileVault is Off."), Some(false));
        assert_eq!(parse_filevault_status("non reconnu"), None);
        assert_eq!(
            parse_socketfilter_state("Firewall is enabled. (State = 1)"),
            Some(true)
        );
        assert_eq!(
            parse_socketfilter_state("Firewall is disabled. (State = 0)"),
            Some(false)
        );
        assert_eq!(
            parse_socketfilter_state("Firewall is enabled. Stealth mode: disabled."),
            None
        );
    }

    #[test]
    fn capability_matrix_is_explicit_per_os_and_never_invents_h02_or_macos_h03() {
        let mac = RealHostCollector::for_os(TargetOs::MacOs);
        assert_eq!(
            mac.capability_support(HostControlId::H01, TargetOs::MacOs),
            CapabilitySupport::ImplementedUntested
        );
        assert_eq!(
            mac.capability_support(HostControlId::H02, TargetOs::MacOs),
            CapabilitySupport::ImplementedUntested
        );
        assert_eq!(
            mac.capability_support(HostControlId::H03, TargetOs::MacOs),
            CapabilitySupport::Unavailable {
                reason_code: reason_codes::H03_MACOS_UNKNOWN
            }
        );
        assert_eq!(
            mac.capability_support(HostControlId::H15, TargetOs::MacOs),
            CapabilitySupport::NotApplicableWithReason { reason_code: 15 }
        );
        assert_eq!(
            mac.capability_support(HostControlId::H16, TargetOs::MacOs),
            CapabilitySupport::ImplementedUntested
        );

        let win = RealHostCollector::for_os(TargetOs::Windows);
        assert_eq!(
            win.capability_support(HostControlId::H03, TargetOs::Windows),
            CapabilitySupport::ImplementedUntested
        );
        assert_eq!(
            win.capability_support(HostControlId::H01, TargetOs::Other),
            CapabilitySupport::Unavailable {
                reason_code: reason_codes::UNSUPPORTED_OS
            }
        );
    }

    #[test]
    fn collectors_enforce_cancel_budget_and_unavailable_programs_without_shell() {
        let collector = RealHostCollector::for_os(TargetOs::MacOs);
        let cancelled = CancelToken::cancelled();
        assert_eq!(
            collector.collect_host_control(HostControlId::H01, false, BUDGET, &cancelled),
            Err(PortError::CancelledBySupervisor)
        );
        let zero_budget = ExecutionBudget {
            timeout_ms: 0,
            max_output_bytes: 0,
        };
        assert_eq!(
            collector.collect_host_control(
                HostControlId::H01,
                false,
                zero_budget,
                &CancelToken::default()
            ),
            Err(PortError::BudgetExceeded)
        );
        assert_eq!(
            run_bounded_command(
                "aak-nonexistent-command",
                &[],
                BUDGET,
                &CancelToken::default()
            ),
            Err(PortError::CapabilityUnavailable(7))
        );
        assert_eq!(
            run_bounded_command("hostname", &[], zero_budget, &CancelToken::default()),
            Err(PortError::BudgetExceeded)
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn h02_and_macos_h03_are_unknown_or_unavailable_never_compliant() {
        let mac = RealHostCollector::for_os(TargetOs::MacOs);
        let h02 = mac
            .collect_host_control(HostControlId::H02, false, BUDGET, &CancelToken::default())
            .expect("H02 probe");
        assert_eq!(h02.support, CapabilitySupport::ImplementedUntested);
        assert_eq!(h02.quality, DataQuality::Unknown);
        assert!(matches!(h02.observation_code, 2 | 3));
        assert_eq!(h02.origin, EvidenceOrigin::Real);

        let h03 = mac
            .collect_host_control(HostControlId::H03, false, BUDGET, &CancelToken::default())
            .expect("H03 probe");
        assert_eq!(
            h03.support,
            CapabilitySupport::Unavailable {
                reason_code: reason_codes::H03_MACOS_UNKNOWN
            }
        );
        assert_eq!(h03.quality, DataQuality::Unknown);
        assert_eq!(h03.observation_code, 0);

        // A control whose policy is unresolved shares the declared status instead of a
        // contradictory observation.
        let h11 = mac
            .collect_host_control(HostControlId::H11, false, BUDGET, &CancelToken::default())
            .expect("H11 probe");
        assert_eq!(
            h11.support,
            mac.capability_support(HostControlId::H11, TargetOs::MacOs)
        );
        assert_eq!(h11.quality, DataQuality::Unknown);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_real_collectors_read_identity_and_h01_without_mutation() {
        let collector = RealHostCollector::detect();
        assert_eq!(collector.target_os(), TargetOs::MacOs);
        let identity = collector
            .read_minimal_local_identity(BUDGET)
            .expect("real HST01");
        assert_ne!(identity.hostname_hash, 0);
        assert_ne!(identity.hardware_id_hash, 0);
        assert_ne!(identity.active_mac, [0u8; 6]);
        assert!(identity.active_interface_len >= 2);
        assert_eq!(&identity.active_interface[..2], b"en");
        assert_eq!(identity.os, TargetOs::MacOs);
        assert_eq!(identity.origin, EvidenceOrigin::Real);

        let h01 = collector
            .collect_host_control(HostControlId::H01, false, BUDGET, &CancelToken::default())
            .expect("real H01");
        assert_eq!(h01.support, CapabilitySupport::ImplementedUntested);
        assert_eq!(h01.quality, DataQuality::Valid);
        assert_eq!(h01.observation_code, 1);
        assert_eq!(h01.origin, EvidenceOrigin::Real);
        assert!(h01.evidence_ref.len_kb > 0);
    }

    #[test]
    fn verified_deliverable_writes_per_host_json_and_markdown_with_readback_sha256() {
        let dir = temp_dir("deliverable");
        let audit_id = AuditId([0xAB; 16]);
        let records = [
            record(HostControlId::H01, DataQuality::Valid, 1),
            ControlRecord {
                support: CapabilitySupport::SpecifiedNotDelivered,
                evidence_ref: evidence_ref([0u8; 32]),
                ..record(HostControlId::H02, DataQuality::Unknown, 0)
            },
            ControlRecord {
                quality: DataQuality::Partial,
                ..record(HostControlId::H09, DataQuality::Partial, 0)
            },
        ];
        let deliverable = write_and_verify_deliverable(
            &dir,
            verified_key_a(),
            EnvironmentMode::Production,
            audit_id,
            ASSET,
            1_700_000_000,
            &records,
        )
        .expect("write");
        assert_eq!(deliverable.control_count, 3);
        assert_eq!(deliverable.asset_id, ASSET);
        assert_eq!(
            deliverable.json_ref.kind,
            aak_ports::ArtifactKind::DeliverablePackage
        );
        assert_eq!(deliverable.json_ref.origin_tag, aak_ports::OriginTag::Real);

        let json_path = deliverable_json_path(&dir, audit_id, ASSET);
        let json = fs::read_to_string(&json_path).expect("read json");
        assert!(json.contains(DELIVERABLE_SCHEMA));
        assert!(json.contains(&"ab".repeat(16)));
        assert!(json.contains(&"42".repeat(16)));
        assert!(json.contains("\"control\":\"H01\""));
        assert!(json.contains("\"control\":\"H09\""));
        assert!(json.contains("UNRESOLVED_IN_CORPUS"));
        assert!(json.contains("\"evidence_revision\":1"));
        assert!(json.contains("\"evidence_kind\":\"HOST_EVIDENCE\""));
        assert_eq!(sha256_digest(json.as_bytes()), deliverable.json_ref.sha256);
        assert!(!json.to_ascii_lowercase().contains("secret"));

        let markdown_path = dir.join(format!("audit_{}_{}.md", "ab".repeat(16), "42".repeat(16)));
        let markdown = fs::read_to_string(markdown_path).expect("read markdown");
        assert!(markdown.contains("| H01 | 1 | AVAILABLE_VERIFIED |"));
        assert!(markdown.contains("| H02 | 1 | SPECIFIED_NOT_DELIVERED |"));
        assert_eq!(
            sha256_digest(markdown.as_bytes()),
            deliverable.markdown_ref.sha256
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn deliverable_refuses_unverified_key_a_missing_directory_and_simulated_records_in_production()
    {
        let missing = std::env::temp_dir().join("aak_collectors_missing_dir_xyz");
        let _ = fs::remove_dir_all(&missing);
        assert_eq!(
            write_and_verify_deliverable(
                &missing,
                verified_key_a(),
                EnvironmentMode::Test,
                AuditId([0; 16]),
                ASSET,
                0,
                &[],
            ),
            Err(PortError::KeyAAbsentOrInvalid)
        );

        let dir = temp_dir("deliverable_guard");
        let mut unverified = verified_key_a();
        unverified.integrity_verified = false;
        assert_eq!(
            write_and_verify_deliverable(
                &dir,
                unverified,
                EnvironmentMode::Test,
                AuditId([0; 16]),
                ASSET,
                0,
                &[],
            ),
            Err(PortError::KeyAAbsentOrInvalid)
        );

        let simulated = ControlRecord {
            origin: EvidenceOrigin::Simulated {
                hypothesis_id: aak_ports::HypothesisId("HYP-H01"),
            },
            ..record(HostControlId::H01, DataQuality::Valid, 1)
        };
        assert_eq!(
            write_and_verify_deliverable(
                &dir,
                verified_key_a(),
                EnvironmentMode::Production,
                AuditId([0; 16]),
                ASSET,
                0,
                &[simulated],
            ),
            Err(PortError::CapabilityUnavailable(999))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn renderers_are_deterministic_sorted_and_escape_text() {
        let audit_id = AuditId([1; 16]);
        let empty_json = render_json(audit_id, ASSET, 0, &[]);
        assert!(empty_json.contains("\"controls\": [\n  ]"));
        let empty_markdown = render_markdown(audit_id, ASSET, 0, &[]);
        assert!(!empty_markdown.contains("| H01 |"));

        let reversed = [
            record(HostControlId::H09, DataQuality::Partial, 0),
            record(HostControlId::H03, DataQuality::Unknown, 0),
            record(HostControlId::H01, DataQuality::Valid, 1),
        ];
        let mut sorted = reversed;
        sorted.sort_by_key(|entry| entry.control as u8);
        assert_eq!(
            render_json(audit_id, ASSET, 1_700_000_000, &reversed),
            render_json(audit_id, ASSET, 1_700_000_000, &sorted)
        );
        assert_eq!(
            render_markdown(audit_id, ASSET, 1_700_000_000, &reversed),
            render_markdown(audit_id, ASSET, 1_700_000_000, &sorted)
        );
        let json = render_json(audit_id, ASSET, 1, &reversed);
        let h01_pos = json.find("\"control\":\"H01\"").expect("H01");
        let h09_pos = json.find("\"control\":\"H09\"").expect("H09");
        assert!(h01_pos < h09_pos);
        assert_eq!(escape_json_text("a\"b\\c\n"), "a\\\"b\\\\c\\n");
    }
}
