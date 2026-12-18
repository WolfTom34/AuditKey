//! Network probe parser and scope tests.

use super::*;

#[test]
fn macos_arp_fixture_parses() {
    let text = "? (192.168.50.1) at aa:bb:cc:dd:ee:ff on en7 ifscope [ethernet]\n";
    assert!(parse_arp_entries(text));
    assert!(!parse_arp_entries(
        "? (192.168.50.99) at (incomplete) on en7 [ethernet]\n"
    ));
}

#[test]
fn windows_neighbor_fixture_parses() {
    let text = r#"[{"IPAddress":"192.168.50.1","LinkLayerAddress":"AA-BB-CC-DD-EE-FF","State":"Reachable"}]"#;
    assert!(parse_windows_neighbors(text));
    assert!(!parse_windows_neighbors("[]"));
}

#[test]
fn gateway_fixtures_parse() {
    assert!(parse_macos_gateway(
        "route to: default\ngateway: 192.168.50.1\n"
    ));
    assert!(parse_windows_gateway("192.168.50.1\n"));
    assert!(!parse_windows_gateway("NONE"));
}

#[test]
fn smb_rtsp_nfs_fixtures_parse() {
    assert!(has_smb_share(
        "Share        Type       Comments\nAAK-TEST     Disk\n"
    ));
    assert!(!has_smb_share("smbutil: server connection failed\n"));
    assert!(is_rtsp_response("RTSP/1.0 200 OK\r\nCSeq: 1\r\n"));
    assert!(!is_rtsp_response("HTTP/1.1 200 OK\r\n"));
    assert!(has_nfs_export(
        "Export list for 192.168.50.30:\n/srv/aak *\n"
    ));
    assert!(!has_nfs_export("Export list for 192.168.50.30:\n"));
}

#[test]
fn tls_brief_fixture_is_detected() {
    assert!(tls_handshake_succeeded(
        "CONNECTION ESTABLISHED\nProtocol version: TLSv1.3\n"
    ));
    assert!(!tls_handshake_succeeded("connect:errno=61"));
}

#[test]
fn wave_four_probes_have_deterministic_fixtures() {
    assert!(is_ssdp_datagram(
        b"NOTIFY * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\n"
    ));
    assert!(is_ssdp_datagram(
        b"HTTP/1.1 200 OK\r\nST: upnp:rootdevice\r\n"
    ));
    assert!(!is_ssdp_datagram(b"M-SEARCH * HTTP/1.1\r\n"));
    assert_eq!(classify_port(9100), 1);
    assert_eq!(classify_port(445), 2);
    assert_eq!(classify_port(3389), 3);
    assert_eq!(classify_port(8080), 4);
    assert_eq!(classify_port(5355), 5);
    assert_eq!(classify_port(12_345), 0);
    let query = build_dns_query(7, "aak-ab12cd34").expect("query");
    assert_eq!(&query[..2], &[0, 7]);
    assert_eq!(&query[4..6], &[0, 1]);
    assert_eq!(query[12], 12);
    assert_eq!(&query[13..25], b"aak-ab12cd34");
    assert!(build_dns_query(1, "a..b").is_none());
    assert!(build_dns_query(1, "bad name").is_none());
    assert_eq!(
        dns_answer_count(&[0, 1, 0x81, 0x80, 0, 1, 0, 2, 0, 0, 0, 0]),
        Some(2)
    );
    assert_eq!(
        dns_answer_count(&[0, 1, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0]),
        None
    );
}

#[test]
fn active_identity_probes_require_a_matching_approval() {
    let mut adapter = RealNetworkAdapter::for_os(TargetOs::MacOs);
    let scope = NetworkScope {
        interface: "en7".into(),
        authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        scope_version: aak_ports::ScopeVersion(1),
    };
    let target = NetworkTarget {
        asset_id: aak_ports::AssetId([1; 16]),
        ipv4: [192, 168, 50, 53],
        port: Some(53),
        protocol: ServiceProtocol::Udp,
        database_protocol: None,
        hostname: None,
    };
    for one_based in [20u8, 21, 22] {
        let output = adapter
            .execute_network_control_on(
                &scope,
                &target,
                NetControlId::new(one_based).expect("control"),
                NETWORK_PROBE_BUDGET,
                &CancelToken::default(),
            )
            .expect("gate");
        assert!(matches!(
            output.support,
            CapabilitySupport::Unavailable { reason_code: 19 }
        ));
    }
    let stale = aak_ports::NetworkProbeApproval {
        approval_id: 1,
        audit_id: aak_ports::AuditId([0; 16]),
        scope_version: aak_ports::ScopeVersion(2),
        target_ipv4: target.ipv4,
        allow_identity_probe: true,
        allow_resolver_probe: true,
        allow_segmentation_probe: true,
    };
    let output = adapter
        .execute_network_control_approved_on(
            &scope,
            &target,
            NetControlId::new(21).expect("R21"),
            &stale,
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )
        .expect("stale");
    assert!(matches!(
        output.support,
        CapabilitySupport::Unavailable { reason_code: 19 }
    ));
    let r18 = adapter
        .execute_network_control_on(
            &scope,
            &target,
            NetControlId::new(18).expect("R18"),
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )
        .expect("R18");
    assert_eq!(r18.quality, DataQuality::Partial);
    assert_eq!(r18.observation_code, u32::from(classify_port(53)));
}

#[test]
fn neighbour_parsers_return_explicit_addresses_never_guesses() {
    let macos = "? (192.168.50.1) at aa:bb:cc:dd:ee:ff on en7 ifscope [ethernet]\n? (192.168.50.99) at (incomplete) on en7 [ethernet]\n";
    let entries = parse_arp_neighbors(macos);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].ipv4, [192, 168, 50, 1]);
    assert_eq!(entries[0].mac, [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]);
    assert_eq!(
        parse_mac_address("AA-BB-CC-DD-EE-FF"),
        Some([0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff])
    );
    assert_eq!(parse_mac_address("aa:bb:cc"), None);
    assert_eq!(parse_mac_address("zz:bb:cc:dd:ee:ff"), None);

    let windows = r#"[{"IPAddress":"192.168.50.1","LinkLayerAddress":"AA-BB-CC-DD-EE-FF","State":"Reachable"},{"IPAddress":"ff02::1","LinkLayerAddress":""}]"#;
    let entries = parse_windows_neighbor_entries(windows);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].ipv4, [192, 168, 50, 1]);
    assert!(parse_windows_neighbor_entries("[]").is_empty());
}

#[test]
fn evidence_variant_keeps_the_structured_output_and_never_fabricates_raw() {
    let mut adapter = RealNetworkAdapter::for_os(TargetOs::MacOs);
    let scope = NetworkScope {
        interface: "en7".into(),
        authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        scope_version: aak_ports::ScopeVersion(1),
    };
    let target = NetworkTarget {
        asset_id: aak_ports::AssetId([1; 16]),
        ipv4: [192, 168, 50, 20],
        port: Some(445),
        protocol: ServiceProtocol::Tcp,
        database_protocol: None,
        hostname: None,
    };
    let evidence = adapter
        .execute_network_control_evidence_on(
            &scope,
            &target,
            NetControlId::new(2).expect("R02"),
            None,
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )
        .expect("R02 evidence");
    assert!(matches!(
        evidence.output.support,
        CapabilitySupport::Unavailable { reason_code: 17 }
    ));
    assert!(evidence.raw.is_empty());

    let outside = NetworkTarget {
        ipv4: [192, 168, 51, 20],
        ..target
    };
    assert_eq!(
        adapter.execute_network_control_evidence_on(
            &scope,
            &outside,
            NetControlId::new(2).expect("R02"),
            None,
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        ),
        Err(PortError::CapabilityUnavailable(12))
    );
}

#[test]
fn hostname_interpolation_is_restricted() {
    assert!(RealNetworkAdapter::is_safe_hostname("pc-01.example.local"));
    assert!(!RealNetworkAdapter::is_safe_hostname("a; Remove-Item C:\\"));
    assert!(!RealNetworkAdapter::is_safe_hostname("pc$(whoami)"));
    assert!(!RealNetworkAdapter::is_safe_hostname(""));
    assert!(!RealNetworkAdapter::is_safe_hostname("-ResolveDnsName"));
    assert!(!RealNetworkAdapter::is_safe_hostname("pc\r\nHost: evil"));
}

#[cfg(target_os = "macos")]
#[test]
fn arp_probe_is_executable_on_macos() {
    let output = crate::probe::run_probe(
        "arp",
        &["-an"],
        NETWORK_PROBE_BUDGET,
        &CancelToken::default(),
    )
    .expect("arp probe");
    assert!(
        output.is_some(),
        "arp must resolve; the program allowlist regressed"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn read_neighbors_returns_explicit_entries_or_an_empty_list() {
    let adapter = RealNetworkAdapter::detect();
    let entries = adapter
        .read_neighbors(NETWORK_PROBE_BUDGET)
        .expect("neighbour cache read");
    for entry in entries {
        assert_ne!(entry.mac, [0u8; 6]);
        assert_ne!(entry.ipv4, [0u8; 4]);
    }
}

#[test]
fn declared_services_select_the_matching_controls() {
    assert_eq!(
        service_controls(ServiceKind::Smb, &[]),
        vec![(1, 445), (23, 445)]
    );
    assert_eq!(service_controls(ServiceKind::Ssh, &[]), vec![(12, 22)]);
    assert_eq!(service_controls(ServiceKind::Snmp, &[]), vec![(8, 161)]);
    assert_eq!(
        service_controls(ServiceKind::Https, &[]),
        vec![(13, 443), (15, 443), (16, 443)]
    );
    assert_eq!(
        service_controls(ServiceKind::Http, &[8080]),
        vec![(15, 8080), (16, 8080)]
    );
    assert_eq!(
        service_controls(ServiceKind::Printing, &[]),
        vec![(10, 9100)]
    );
}

#[test]
fn r03_without_protocol_is_unavailable_not_http() {
    let mut adapter = RealNetworkAdapter::for_os(TargetOs::MacOs);
    let scope = NetworkScope {
        interface: "en7".into(),
        authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        scope_version: aak_ports::ScopeVersion(1),
    };
    let target = NetworkTarget {
        asset_id: aak_ports::AssetId([1; 16]),
        ipv4: [192, 168, 50, 20],
        port: Some(3306),
        protocol: ServiceProtocol::Tcp,
        database_protocol: None,
        hostname: None,
    };
    let output = adapter
        .execute_network_control_on(
            &scope,
            &target,
            NetControlId::new(3).expect("R03"),
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )
        .expect("R03");
    assert!(matches!(
        output.support,
        CapabilitySupport::Unavailable { reason_code: 27 }
    ));
}

#[test]
fn net07_uses_native_passive_sockets_on_windows() {
    let mut adapter = RealNetworkAdapter::for_os(TargetOs::Windows);
    let scope = NetworkScope {
        interface: "Ethernet".into(),
        authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        scope_version: aak_ports::ScopeVersion(1),
    };
    let output = adapter
        .execute_discovery_step_on(
            &scope,
            &[],
            NetDiscoveryOp::Net07PassiveBroadcastListen,
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )
        .expect("unavailable");
    assert!(matches!(
        output.support,
        CapabilitySupport::ImplementedUntested | CapabilitySupport::Unavailable { reason_code: 29 }
    ));
}

#[test]
fn net05_without_hostname_is_not_a_positive_observation() {
    let mut adapter = RealNetworkAdapter::for_os(TargetOs::MacOs);
    let scope = NetworkScope {
        interface: "en7".into(),
        authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        scope_version: aak_ports::ScopeVersion(1),
    };
    let target = NetworkTarget {
        asset_id: aak_ports::AssetId([1; 16]),
        ipv4: [192, 168, 50, 20],
        port: None,
        protocol: ServiceProtocol::Tcp,
        database_protocol: None,
        hostname: None,
    };
    let output = adapter
        .execute_discovery_step_on(
            &scope,
            &[target],
            NetDiscoveryOp::Net05MulticastNameQuery,
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )
        .expect("unavailable");
    assert!(matches!(
        output.support,
        CapabilitySupport::Unavailable { reason_code: 14 }
    ));
}

#[test]
fn scope_rejects_a_target_outside_the_authorized_cidr() {
    let mut adapter = RealNetworkAdapter::for_os(TargetOs::MacOs);
    let scope = NetworkScope {
        interface: "en7".into(),
        authorized_cidrs: vec![aak_ports::Ipv4Cidr::new([192, 168, 50, 0], 24).expect("cidr")],
        scope_version: aak_ports::ScopeVersion(1),
    };
    let target = NetworkTarget {
        asset_id: aak_ports::AssetId([1; 16]),
        ipv4: [192, 168, 51, 20],
        port: Some(445),
        protocol: ServiceProtocol::Tcp,
        database_protocol: None,
        hostname: None,
    };
    assert_eq!(
        adapter.execute_network_control_on(
            &scope,
            &target,
            NetControlId::new(1).expect("R01"),
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        ),
        Err(PortError::CapabilityUnavailable(12))
    );
}

#[test]
fn unsupported_discovery_is_explicit() {
    let mut adapter = RealNetworkAdapter::for_os(TargetOs::MacOs);
    let output = adapter
        .execute_discovery_step(
            NetDiscoveryOp::Net03SubnetSweep,
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )
        .expect("unavailable");
    assert!(matches!(
        output.support,
        CapabilitySupport::Unavailable { reason_code: 10 }
    ));
}

#[test]
fn r13_tls_brief_fixtures_apply_the_f3_policy() {
    let valid = crate::network_real::parsers::parse_openssl_tls_brief(
        "CONNECTION ESTABLISHED\nProtocol version: TLSv1.3\nCiphersuite: TLS_AES_256_GCM_SHA384\nVerification: OK\n",
    )
    .expect("valid");
    assert_eq!(
        crate::network_real::parsers::classify_tls(&valid),
        (DataQuality::Valid, 1)
    );

    let weak_protocol = crate::network_real::parsers::parse_openssl_tls_brief(
        "CONNECTION ESTABLISHED\nProtocol version: TLSv1\nCiphersuite: AES128-SHA\nVerification: OK\n",
    )
    .expect("weak protocol");
    assert_eq!(
        crate::network_real::parsers::classify_tls(&weak_protocol),
        (DataQuality::Valid, 0)
    );

    let expired = crate::network_real::parsers::parse_openssl_tls_brief(
        "CONNECTION ESTABLISHED\nProtocol version: TLSv1.2\nCiphersuite: ECDHE-RSA-AES256-GCM-SHA384\nVerification error: certificate has expired\n",
    )
    .expect("expired");
    assert_eq!(
        crate::network_real::parsers::classify_tls(&expired),
        (DataQuality::Partial, 3)
    );

    let weak_cipher = crate::network_real::parsers::parse_openssl_tls_brief(
        "CONNECTION ESTABLISHED\nProtocol version: TLSv1.2\nCiphersuite: DES-CBC3-SHA\nVerification: OK\n",
    )
    .expect("weak cipher");
    assert_eq!(
        crate::network_real::parsers::classify_tls(&weak_cipher),
        (DataQuality::Partial, 2)
    );

    let hostname = crate::network_real::parsers::parse_openssl_tls_brief(
        "CONNECTION ESTABLISHED\nProtocol version: TLSv1.2\nCiphersuite: ECDHE-RSA-AES256-GCM-SHA384\nVerification error: Hostname mismatch\n",
    )
    .expect("hostname");
    assert_eq!(
        crate::network_real::parsers::classify_tls(&hostname),
        (DataQuality::Partial, 2)
    );

    let self_signed = crate::network_real::parsers::parse_openssl_tls_brief(
        "CONNECTION ESTABLISHED\nProtocol version: TLSv1.2\nCiphersuite: ECDHE-RSA-AES256-GCM-SHA384\nVerification error: self-signed certificate\n",
    )
    .expect("self signed");
    assert_eq!(
        crate::network_real::parsers::classify_tls(&self_signed),
        (DataQuality::Partial, 2)
    );

    assert!(crate::network_real::parsers::parse_openssl_tls_brief("connect:errno=61\n").is_none());
}

#[test]
fn r13_windows_tls_json_fixtures_apply_the_f3_policy() {
    let valid = crate::network_real::parsers::parse_windows_tls_json(
        r#"{"protocol":"Tls13","cipher":"Aes256","hash":"Sha384","expired":false,"notYetValid":false,"nameMismatch":false,"chainErrors":false}"#,
    )
    .expect("valid");
    assert_eq!(
        crate::network_real::parsers::classify_tls(&valid),
        (DataQuality::Valid, 1)
    );

    let expired = crate::network_real::parsers::parse_windows_tls_json(
        r#"{"protocol":"Tls12","cipher":"Aes256","hash":"Sha384","expired":true,"notYetValid":false,"nameMismatch":false,"chainErrors":false}"#,
    )
    .expect("expired");
    assert_eq!(
        crate::network_real::parsers::classify_tls(&expired),
        (DataQuality::Partial, 3)
    );

    let name_mismatch = crate::network_real::parsers::parse_windows_tls_json(
        r#"{"protocol":"Tls12","cipher":"Aes256","hash":"Sha384","expired":false,"notYetValid":false,"nameMismatch":true,"chainErrors":false}"#,
    )
    .expect("name mismatch");
    assert_eq!(
        crate::network_real::parsers::classify_tls(&name_mismatch),
        (DataQuality::Partial, 2)
    );

    assert!(crate::network_real::parsers::parse_windows_tls_json(
        r#"{"error":"TLS_PROBE_FAILED"}"#
    )
    .is_none());
}
