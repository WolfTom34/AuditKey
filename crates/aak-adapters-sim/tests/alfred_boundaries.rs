//! AL-2: Alfred remains offline, deterministic, bilingual, and non-authoritative.

use aak_adapters_sim::StaticAlfredLocalAdapter;
use aak_ports::{AccompanimentMode, AlfredLocalPort, PortError};

const SECTIONS: &[&str] = &[
    "E3-ACT", "S01", "S02", "S03", "S04", "S05", "S06", "S07", "D01", "D02", "D03", "D04", "D05",
    "D06", "D07", "N01", "N02", "N03", "N04", "N05", "N06", "N07", "N08", "N09", "N10", "HST01",
    "HST02", "HST03", "HST04", "HST05", "HST06", "HST07", "HST08", "E8-RPT", "E8-BKP", "E8-CLS",
];

#[test]
fn all_content_ids_are_bilingual_and_keep_limits_visible() {
    let alfred = StaticAlfredLocalAdapter;
    for section in SECTIONS {
        for mode in [
            AccompanimentMode::PasAPas,
            AccompanimentMode::Comprendre,
            AccompanimentMode::Details,
        ] {
            let block = alfred
                .explain_section(section, mode)
                .unwrap_or_else(|error| panic!("{section}/{mode:?}: {error:?}"));
            assert!(!block.summary_fr.is_empty(), "{section}");
            assert!(!block.summary_en.is_empty(), "{section}");
            assert!(!block.limits_reminder_fr.is_empty(), "{section}");
            assert!(!block.limits_reminder_en.is_empty(), "{section}");
            assert!(block.limits_reminder_fr.contains("hors-ligne"));
            assert!(block.limits_reminder_en.contains("offline"));
        }
    }
}

#[test]
fn unknown_content_and_out_of_range_findings_are_refused() {
    let alfred = StaticAlfredLocalAdapter;
    assert_eq!(
        alfred.explain_section("UNKNOWN", AccompanimentMode::Comprendre),
        Err(PortError::CapabilityUnavailable(404))
    );
    assert_eq!(
        alfred.explain_critical_finding(100, AccompanimentMode::Comprendre),
        Err(PortError::CapabilityUnavailable(405))
    );
    assert_eq!(
        alfred.explain_critical_finding(127, AccompanimentMode::Comprendre),
        Err(PortError::CapabilityUnavailable(405))
    );
}

#[test]
fn critical_help_is_bilingual_and_never_authorizes_execution() {
    let alfred = StaticAlfredLocalAdapter;
    let block = alfred
        .explain_critical_finding(105, AccompanimentMode::Details)
        .expect("critical help");
    assert!(block.summary_fr.contains("Aide Alfred"));
    assert!(block.summary_en.contains("Alfred help"));
    for text in [block.summary_fr, block.summary_en] {
        let lower = text.to_ascii_lowercase();
        assert!(!lower.contains("authorize"));
        assert!(!lower.contains("execute"));
        assert!(!lower.contains("secret"));
    }
}

#[test]
fn alfred_source_has_no_shell_network_or_secret_access() {
    let source = include_str!("../src/sim_ports_and_alfred.rs");
    for forbidden in [
        "std::process",
        "std::net",
        "Command::new",
        "reqwest",
        "ureq",
        "TcpStream",
        "SecretHandle",
    ] {
        assert!(
            !source.contains(forbidden),
            "forbidden Alfred dependency: {forbidden}"
        );
    }
}
