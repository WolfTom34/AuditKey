//! Declared target list: bounded, validated, never inferred.

use aak_core::{
    parse_target_list, ExpectedOs, ServiceKind, TargetEntry, TargetList, TargetListError,
    TargetSource,
};
use aak_ports::{DatabaseProtocol, Ipv4Cidr};

fn scope() -> Vec<Ipv4Cidr> {
    vec![Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")]
}

const VALID: &str = r#"
version = 1

[[asset]]
label = "NAS-SYNOLOGY"
ipv4 = "192.168.50.30"
mac = "00:11:32:AA:BB:CC"
ports = [2049, 445, 445, 139]
expected_os = "UNKNOWN"

[[asset]]
label = "IMPRIMANTE-1"
ipv4 = "192.168.50.51"
ports = [9100, 80]
"#;

#[test]
fn valid_list_is_parsed_sorted_and_declared() {
    let list = parse_target_list(VALID, &scope()).expect("valid list");
    assert_eq!(list.len(), 2);
    assert_eq!(list.entries()[0].ports, vec![139, 445, 2049]);
    assert_eq!(list.entries()[0].expected_os, ExpectedOs::Unknown);
    assert_eq!(list.entries()[1].expected_os, ExpectedOs::Unknown);
    assert_eq!(list.entries()[1].source, TargetSource::Declared);
    assert!(list.entries()[1].mac.is_none());
    assert!(list.contains([192, 168, 50, 30]));
    assert!(!list.contains([192, 168, 50, 99]));
}

#[test]
fn digest_is_independent_of_declaration_order() {
    let reversed = r#"
version = 1

[[asset]]
label = "IMPRIMANTE-1"
ipv4 = "192.168.50.51"
ports = [80, 9100]

[[asset]]
label = "NAS-SYNOLOGY"
ipv4 = "192.168.50.30"
mac = "00:11:32:AA:BB:CC"
ports = [139, 445, 2049]
"#;
    let first = parse_target_list(VALID, &scope()).expect("first");
    let second = parse_target_list(reversed, &scope()).expect("second");
    assert_eq!(first.digest(), second.digest());
}

#[test]
fn invalid_entries_are_refused_with_their_index() {
    let cases = [
        (
            r#"version = 1
[[asset]]
label = "A"
ipv4 = "10.0.0.1"
"#,
            "TARGET_LIST_OUT_OF_SCOPE",
        ),
        (
            r#"version = 1
[[asset]]
label = "A"
ipv4 = "192.168.50.10"
[[asset]]
label = "B"
ipv4 = "192.168.50.10"
"#,
            "TARGET_LIST_DUPLICATE_IPV4",
        ),
        (
            r#"version = 1
[[asset]]
label = "A"
ipv4 = "192.168.50.10"
ports = [0]
"#,
            "TARGET_LIST_INVALID_PORT",
        ),
        (
            r#"version = 1
[[asset]]
label = "A"
ipv4 = "192.168.50.10"
ports = [70000]
"#,
            "TARGET_LIST_INVALID_PORT",
        ),
        (
            r#"version = 1
[[asset]]
label = "A"
ipv4 = "192.168.50.10"
mac = "zz:bb:cc:dd:ee:ff"
"#,
            "TARGET_LIST_INVALID_MAC",
        ),
        (
            r#"version = 1
[[asset]]
label = "A"
ipv4 = "192.168.50.10"
expected_os = "LINUX"
"#,
            "TARGET_LIST_INVALID_EXPECTED_OS",
        ),
        (
            r#"version = 1
[[asset]]
label = ""
ipv4 = "192.168.50.10"
"#,
            "TARGET_LIST_INVALID_LABEL",
        ),
        ("version = 2\n", "TARGET_LIST_INVALID_VERSION"),
        ("version = 1\n", "TARGET_LIST_EMPTY"),
    ];
    for (text, expected) in cases {
        let error = parse_target_list(text, &scope()).expect_err(expected);
        assert_eq!(error.code(), expected);
    }
}

#[test]
fn no_declared_scope_and_too_many_entries_are_refused() {
    assert_eq!(
        parse_target_list(VALID, &[]).expect_err("scope"),
        TargetListError::NoDeclaredScope
    );

    let mut text = String::from("version = 1\n");
    for index in 0..=aak_core::MAX_TARGETS {
        let last = u8::try_from(index % 250).expect("octet");
        text.push_str(&format!(
            "\n[[asset]]\nlabel = \"A{index}\"\nipv4 = \"192.168.50.{last}\"\n"
        ));
    }
    match parse_target_list(&text, &scope()) {
        Err(TargetListError::TooManyEntries(count)) => assert_eq!(count, 129),
        other => panic!("expected TooManyEntries, got {other:?}"),
    }
}

#[test]
fn r19_compares_declared_and_observed_without_overclaiming() {
    use aak_core::{classify_targets, ObservedPeer, TargetObservationStatus};

    let declared = parse_target_list(
        r#"
version = 1

[[asset]]
label = "NAS"
ipv4 = "192.168.50.30"
mac = "00:11:32:AA:BB:CC"

[[asset]]
label = "SANS-MAC"
ipv4 = "192.168.50.31"

[[asset]]
label = "ABSENT"
ipv4 = "192.168.50.32"
"#,
        &scope(),
    )
    .expect("declared");

    let observed = [
        ObservedPeer {
            ipv4: [192, 168, 50, 30],
            mac: [0x00, 0x11, 0x32, 0xaa, 0xbb, 0xcc],
            confirmed: false,
        },
        ObservedPeer {
            ipv4: [192, 168, 50, 31],
            mac: [0x00, 0x11, 0x32, 0xaa, 0xbb, 0xdd],
            confirmed: false,
        },
        ObservedPeer {
            ipv4: [192, 168, 50, 40],
            mac: [0x00, 0x11, 0x32, 0xaa, 0xbb, 0xee],
            confirmed: true,
        },
        ObservedPeer {
            ipv4: [192, 168, 50, 41],
            mac: [0x00, 0x11, 0x32, 0xaa, 0xbb, 0xff],
            confirmed: false,
        },
    ];
    let rows = classify_targets(&declared, &observed, &[]);
    let status = |ip: [u8; 4]| rows.iter().find(|row| row.ipv4 == ip).map(|row| row.status);
    assert_eq!(
        status([192, 168, 50, 30]),
        Some(TargetObservationStatus::Confirmed)
    );
    // Declared without a MAC: the address is seen, the identity is not proven.
    assert_eq!(
        status([192, 168, 50, 31]),
        Some(TargetObservationStatus::ToQualify)
    );
    assert_eq!(
        status([192, 168, 50, 32]),
        Some(TargetObservationStatus::ToQualify)
    );
    assert_eq!(
        status([192, 168, 50, 40]),
        Some(TargetObservationStatus::ObservedConfirmed)
    );
    assert_eq!(
        status([192, 168, 50, 41]),
        Some(TargetObservationStatus::ToIdentify)
    );
    assert_eq!(rows.len(), 5);
    assert!(!declared.contains([192, 168, 50, 40]));

    // A different MAC for a declared address is a conflict, never an overwrite.
    let conflict = classify_targets(
        &declared,
        &[ObservedPeer {
            ipv4: [192, 168, 50, 30],
            mac: [0x00, 0x11, 0x32, 0x00, 0x00, 0x01],
            confirmed: false,
        }],
        &[],
    );
    assert_eq!(conflict[0].status, TargetObservationStatus::Conflict);
}

#[test]
fn exclusion_overrides_every_other_status_and_is_never_silent() {
    use aak_core::{classify_targets, ObservedPeer, TargetObservationStatus};

    let declared = parse_target_list(
        r#"
version = 1

[[asset]]
label = "NAS"
ipv4 = "192.168.50.30"
mac = "00:11:32:AA:BB:CC"
"#,
        &scope(),
    )
    .expect("declared");
    let observed = [ObservedPeer {
        ipv4: [192, 168, 50, 30],
        mac: [0x00, 0x11, 0x32, 0xaa, 0xbb, 0xcc],
        confirmed: true,
    }];
    let rows = classify_targets(&declared, &observed, &[[192, 168, 50, 30]]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, TargetObservationStatus::Excluded);
}

#[test]
fn services_are_validated_and_change_the_digest() {
    use aak_core::ServiceKind;

    let text_with = r#"
version = 1

[[asset]]
label = "NAS"
ipv4 = "192.168.50.30"
services = ["smb", "https", "smb"]
"#;
    let list = parse_target_list(text_with, &scope()).expect("services");
    assert_eq!(
        list.entries()[0].services,
        vec![ServiceKind::Smb, ServiceKind::Https]
    );

    let without = parse_target_list(
        r#"
version = 1

[[asset]]
label = "NAS"
ipv4 = "192.168.50.30"
"#,
        &scope(),
    )
    .expect("no services");
    assert_ne!(list.digest(), without.digest());

    let error = parse_target_list(
        r#"
version = 1

[[asset]]
label = "NAS"
ipv4 = "192.168.50.30"
services = ["gopher"]
"#,
        &scope(),
    )
    .expect_err("unknown service");
    assert_eq!(error.code(), "TARGET_LIST_INVALID_SERVICE");
    assert_eq!(error.entry_index(), Some(0));
}

#[test]
fn database_service_requires_a_closed_protocol() {
    let with_protocol = r#"
version = 1
[[asset]]
label = "DB"
ipv4 = "192.168.50.40"
ports = [5432]
services = ["database"]
database_protocol = "postgres"
"#;
    let list = parse_target_list(with_protocol, &scope()).expect("database target");
    assert_eq!(
        list.entries()[0].database_protocol,
        Some(aak_ports::DatabaseProtocol::Postgres)
    );

    let without_protocol = r#"
version = 1
[[asset]]
label = "DB"
ipv4 = "192.168.50.40"
ports = [5432]
services = ["database"]
"#;
    assert_eq!(
        parse_target_list(without_protocol, &scope()).err(),
        Some(TargetListError::InvalidDatabaseProtocol(0))
    );

    let unknown_protocol = r#"
version = 1
[[asset]]
label = "DB"
ipv4 = "192.168.50.40"
ports = [1521]
services = ["database"]
database_protocol = "oracle"
"#;
    assert_eq!(
        parse_target_list(unknown_protocol, &scope()).err(),
        Some(TargetListError::InvalidDatabaseProtocol(0))
    );
}

#[test]
fn from_entries_refuses_a_database_protocol_without_the_database_service() {
    let entry = TargetEntry {
        label: "DB".into(),
        ipv4: [192, 168, 50, 41],
        mac: None,
        ports: vec![5432],
        services: vec![ServiceKind::Https],
        database_protocol: Some(DatabaseProtocol::Postgres),
        expected_os: ExpectedOs::Unknown,
        source: TargetSource::Declared,
    };
    assert_eq!(
        TargetList::from_entries(vec![entry]).err(),
        Some(TargetListError::InvalidDatabaseProtocol(0))
    );
}
