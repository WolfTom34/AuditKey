//! G-02: parser fixtures are explicit; unknown formats are refused, never guessed.

use aak_collectors_real::{
    parse_bde_protection, parse_filevault_status, parse_netsh_firewall, parse_socketfilter_state,
};

#[test]
fn macos_firewall_and_filevault_fixtures_are_parsed() {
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
    assert_eq!(parse_filevault_status("FileVault is On."), Some(true));
    assert_eq!(parse_filevault_status("FileVault is Off."), Some(false));
    assert_eq!(parse_filevault_status("non reconnu"), None);
}

#[test]
fn windows_firewall_and_bitlocker_fixtures_are_parsed() {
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
}
