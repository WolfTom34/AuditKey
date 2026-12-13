//! Network probe output parsers and service/control helpers.

use super::*;

/// Parses macOS `arp -an` output. Returns false when no valid entry exists.
#[must_use]
pub fn parse_arp_entries(text: &str) -> bool {
    text.lines().any(|line| {
        line.contains('(')
            && line.contains(')')
            && line.contains(" at ")
            && !line.contains("incomplete")
    })
}

/// Parses Windows `Get-NetNeighbor` JSON.
#[must_use]
pub fn parse_windows_neighbors(text: &str) -> bool {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return false;
    };
    let Some(array) = value.as_array() else {
        return false;
    };
    array.iter().any(|entry| {
        entry
            .get("IPAddress")
            .and_then(Value::as_str)
            .is_some_and(|value| !value.is_empty())
    })
}

/// One neighbour observed in the local ARP/neighbour cache.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ObservedNeighbor {
    /// IPv4 address bytes.
    pub ipv4: [u8; 4],
    /// Link-layer address bytes.
    pub mac: [u8; 6],
}

pub use aak_ports::parse_mac_address;

/// Parses macOS `arp -an` output into explicit neighbours.
///
/// Incomplete entries and entries without a valid MAC are skipped, never guessed.
#[must_use]
pub fn parse_arp_neighbors(text: &str) -> Vec<ObservedNeighbor> {
    let mut neighbors = Vec::new();
    for line in text.lines() {
        if !line.contains(" at ") {
            continue;
        }
        let Some((_, rest)) = line.split_once('(') else {
            continue;
        };
        let Some((ipv4, rest)) = rest.split_once(')') else {
            continue;
        };
        let Ok(ipv4) = ipv4.parse::<Ipv4Addr>() else {
            continue;
        };
        let Some((_, at)) = rest.split_once(" at ") else {
            continue;
        };
        let Some((mac, _)) = at.split_once(' ') else {
            continue;
        };
        if let Some(mac) = parse_mac_address(mac) {
            neighbors.push(ObservedNeighbor {
                ipv4: ipv4.octets(),
                mac,
            });
        }
    }
    neighbors
}

/// Parses Windows `Get-NetNeighbor` JSON into explicit neighbours.
///
/// Rows without a routable IPv4 or a parseable link-layer address are skipped.
#[must_use]
pub fn parse_windows_neighbor_entries(text: &str) -> Vec<ObservedNeighbor> {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let Some(array) = value.as_array() else {
        return Vec::new();
    };
    let mut neighbors = Vec::new();
    for entry in array {
        let Some(ipv4) = entry
            .get("IPAddress")
            .and_then(Value::as_str)
            .and_then(|value| value.parse::<Ipv4Addr>().ok())
        else {
            continue;
        };
        let Some(mac) = entry
            .get("LinkLayerAddress")
            .and_then(Value::as_str)
            .and_then(parse_mac_address)
        else {
            continue;
        };
        neighbors.push(ObservedNeighbor {
            ipv4: ipv4.octets(),
            mac,
        });
    }
    neighbors
}

/// Parses a macOS default route gateway line.
#[must_use]
pub fn parse_macos_gateway(text: &str) -> bool {
    text.lines().any(|line| {
        line.trim_start().starts_with("gateway:")
            && line
                .split(':')
                .nth(1)
                .is_some_and(|value| !value.trim().is_empty())
    })
}

/// Parses a Windows default route next-hop value.
#[must_use]
pub fn parse_windows_gateway(text: &str) -> bool {
    let value = text.trim().trim_matches('"');
    !value.is_empty() && value.parse::<std::net::Ipv4Addr>().is_ok()
}

/// Whether SMB output lists a share or enumeration.
#[must_use]
pub fn has_smb_share(text: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty()
            && !trimmed.starts_with("Share")
            && !trimmed.starts_with("---")
            && !trimmed.contains("failed")
    })
}

/// Whether an RTSP response starts with a valid status line.
#[must_use]
pub fn is_rtsp_response(text: &str) -> bool {
    text.starts_with("RTSP/1.0 ")
}

/// Whether `showmount -e` lists an export.
#[must_use]
pub fn has_nfs_export(text: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("Export list")
    })
}

/// SMB1-only endpoint (SMB2 negotiation impossible).
pub const SMB1_ONLY: u16 = 28;

/// Controls and ports activated by one declared service.
///
/// Only one port per control is returned: the first declared port, or the standard one. A target
/// that needs several ports for the same control is not supported by this increment.
#[must_use]
pub fn service_controls(service: ServiceKind, declared_ports: &[u16]) -> Vec<(u8, u16)> {
    let web_port = |default: u16| declared_ports.first().copied().unwrap_or(default);
    match service {
        ServiceKind::Smb => vec![(1, 445), (23, 445)],
        ServiceKind::Ssh => vec![(12, 22)],
        ServiceKind::Rdp => vec![(4, 3389)],
        ServiceKind::Telnet => vec![(5, 23)],
        ServiceKind::Ftp => vec![(6, 21)],
        ServiceKind::Vnc => vec![(7, 5900)],
        ServiceKind::Rtsp => vec![(9, 554)],
        ServiceKind::Nfs => vec![(11, 2049)],
        ServiceKind::Printing => vec![(10, 9100)],
        ServiceKind::Snmp => vec![(8, 161)],
        ServiceKind::Http => {
            let port = web_port(80);
            vec![(15, port), (16, port)]
        }
        ServiceKind::Https => {
            let port = web_port(443);
            vec![(13, port), (15, port), (16, port)]
        }
        ServiceKind::Database => Vec::new(),
    }
}

/// Whether `openssl s_client -brief` reports a completed handshake.
#[must_use]
pub fn tls_handshake_succeeded(text: &str) -> bool {
    text.contains("Protocol version:") || text.contains("Protocol:")
}

/// Whether a UDP payload is an SSDP announcement or search response.
#[must_use]
pub fn is_ssdp_datagram(payload: &[u8]) -> bool {
    let text = String::from_utf8_lossy(payload);
    text.starts_with("NOTIFY * HTTP/1.1") || text.starts_with("HTTP/1.1 200")
}

/// Probable device family inferred from one observed service port (`R18`, low confidence).
///
/// `0` means no family is recognised; the result is a probable type, never an identity.
#[must_use]
pub fn classify_port(port: u16) -> u8 {
    match port {
        9100 | 631 | 515 => 1,       // printing
        445 | 139 | 2049 => 2,       // file service
        3389 | 5900 | 22 => 3,       // remote administration
        80 | 443 | 8080 | 8443 => 4, // web administration
        53 | 5353 | 5355 => 5,       // name service
        _ => 0,
    }
}

/// Builds a minimal single-question DNS query for an ASCII name.
///
/// Returns `None` when a label is empty, longer than 63 bytes, or not ASCII alphanumeric/hyphen.
#[must_use]
pub fn build_dns_query(id: u16, name: &str) -> Option<Vec<u8>> {
    let mut packet = Vec::with_capacity(32 + name.len());
    packet.extend_from_slice(&id.to_be_bytes());
    packet.extend_from_slice(&[0x00, 0x00]); // standard query
    packet.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT
    packet.extend_from_slice(&0u16.to_be_bytes()); // ANCOUNT
    packet.extend_from_slice(&0u16.to_be_bytes()); // NSCOUNT
    packet.extend_from_slice(&0u16.to_be_bytes()); // ARCOUNT
    for label in name.split('.') {
        if label.is_empty()
            || label.len() > 63
            || !label
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-')
        {
            return None;
        }
        packet.push(u8::try_from(label.len()).ok()?);
        packet.extend_from_slice(label.as_bytes());
    }
    packet.push(0);
    packet.extend_from_slice(&1u16.to_be_bytes()); // TYPE A
    packet.extend_from_slice(&1u16.to_be_bytes()); // CLASS IN
    Some(packet)
}

/// Returns the answer count of a DNS response, or `None` when the payload is not a response.
#[must_use]
pub fn dns_answer_count(packet: &[u8]) -> Option<u16> {
    if packet.len() < 12 || packet[2] & 0x80 == 0 {
        return None;
    }
    Some(u16::from_be_bytes([packet[6], packet[7]]))
}

/// Non-secret identifier for one random-name probe.
#[must_use]
pub fn random_query_id() -> u16 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.subsec_nanos())
        .unwrap_or_default();
    let mixed = nanos ^ (std::process::id().rotate_left(7));
    u16::try_from(mixed & 0xFFFF).unwrap_or(1)
}

/// Builds a minimal NBT-NS name query for `R20` (one random name, no answer).
#[must_use]
pub fn build_nbt_ns_query(id: u16, name: &str) -> Option<Vec<u8>> {
    let mut padded = [b' '; 16];
    let upper = name.to_ascii_uppercase();
    if upper.is_empty() || upper.len() > 15 {
        return None;
    }
    padded[..upper.len()].copy_from_slice(upper.as_bytes());
    let mut encoded = Vec::with_capacity(32);
    for byte in padded {
        encoded.push(b'A' + (byte >> 4));
        encoded.push(b'A' + (byte & 0x0F));
    }
    let mut packet = Vec::with_capacity(12 + 34 + 4);
    packet.extend_from_slice(&id.to_be_bytes());
    packet.extend_from_slice(&0x0110u16.to_be_bytes());
    packet.extend_from_slice(&1u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.push(32);
    packet.extend_from_slice(&encoded);
    packet.push(0);
    packet.extend_from_slice(&0x0020u16.to_be_bytes());
    packet.extend_from_slice(&0x0001u16.to_be_bytes());
    Some(packet)
}

/// Parsed TLS observation used by `R13`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TlsObservation {
    /// Negotiated protocol version.
    pub protocol: String,
    /// Negotiated cipher suite or cipher algorithm.
    pub cipher: String,
    /// Hash algorithm when exposed by the native probe.
    pub hash: String,
    /// Certificate is expired.
    pub expired: bool,
    /// Certificate is not yet valid.
    pub not_yet_valid: bool,
    /// Certificate hostname does not match the target.
    pub name_mismatch: bool,
    /// Chain/self-signed verification error.
    pub chain_error: bool,
}

/// Parses `openssl s_client -brief` output.
#[must_use]
pub fn parse_openssl_tls_brief(text: &str) -> Option<TlsObservation> {
    let mut protocol = None;
    let mut cipher = None;
    let mut hash = String::new();
    let mut verification = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(value) = trimmed
            .strip_prefix("Protocol version:")
            .or_else(|| trimmed.strip_prefix("Protocol:"))
        {
            protocol = Some(value.trim().to_owned());
        } else if let Some(value) = trimmed
            .strip_prefix("Ciphersuite:")
            .or_else(|| trimmed.strip_prefix("Cipher:"))
        {
            cipher = Some(value.trim().to_owned());
        } else if let Some(value) = trimmed.strip_prefix("Hash used:") {
            hash = value.trim().to_owned();
        } else if let Some(value) = trimmed.strip_prefix("Verification error:") {
            verification = value.trim().to_owned();
        } else if let Some(value) = trimmed.strip_prefix("Verification:") {
            verification = value.trim().to_owned();
        }
    }
    let protocol = protocol?;
    let cipher = cipher?;
    let lower = verification.to_ascii_lowercase();
    Some(TlsObservation {
        protocol,
        cipher,
        hash,
        expired: lower.contains("expired"),
        not_yet_valid: lower.contains("not yet valid"),
        name_mismatch: lower.contains("hostname mismatch") || lower.contains("name mismatch"),
        chain_error: lower.contains("self-signed")
            || lower.contains("unable to get")
            || lower.contains("unable to verify")
            || lower.contains("unknown ca")
            || lower.contains("certificate verify failed"),
    })
}

/// Parses the JSON emitted by the Windows `SslStream` probe.
#[must_use]
pub fn parse_windows_tls_json(text: &str) -> Option<TlsObservation> {
    let value: Value = serde_json::from_str(text.trim()).ok()?;
    let protocol = value.get("protocol")?.as_str()?.to_owned();
    let cipher = value.get("cipher")?.as_str()?.to_owned();
    let hash = value
        .get("hash")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    Some(TlsObservation {
        protocol,
        cipher,
        hash,
        expired: value.get("expired")?.as_bool()?,
        not_yet_valid: value.get("notYetValid")?.as_bool()?,
        name_mismatch: value.get("nameMismatch")?.as_bool()?,
        chain_error: value.get("chainErrors")?.as_bool()?,
    })
}

/// Ranks a TLS protocol version; `None` keeps the observation uncertain.
#[must_use]
pub fn tls_protocol_rank(protocol: &str) -> Option<u8> {
    match protocol.trim().to_ascii_lowercase().as_str() {
        "tlsv1.3" | "tls1.3" | "tls13" => Some(4),
        "tlsv1.2" | "tls1.2" | "tls12" => Some(3),
        "tlsv1.1" | "tls1.1" | "tls11" => Some(2),
        "tlsv1" | "tls1" | "tls" => Some(1),
        "sslv3" | "ssl3" => Some(0),
        _ => None,
    }
}

fn is_weak_cipher(cipher: &str) -> bool {
    let upper = cipher.to_ascii_uppercase();
    ["DES", "RC4", "RC2", "NULL"]
        .iter()
        .any(|needle| upper.contains(needle))
}

fn is_weak_hash(hash: &str) -> bool {
    let upper = hash.to_ascii_uppercase();
    upper.contains("MD5") || upper.contains("SHA1")
}

/// Applies the F3 R13 policy to a parsed observation.
///
/// Returns `(quality, observation_code)`. Code `1` is compliant, `0` is a confirmed
/// non-compliance (protocol below TLS 1.2), `2` is uncertain (name/chain/cipher), and `3`
/// is a certificate-date issue that the orchestrator promotes only with `LocalAnchored`
/// time.
#[must_use]
pub fn classify_tls(observation: &TlsObservation) -> (DataQuality, u32) {
    let Some(rank) = tls_protocol_rank(&observation.protocol) else {
        return (DataQuality::Partial, 2);
    };
    if rank < 3 {
        return (DataQuality::Valid, 0);
    }
    if observation.expired || observation.not_yet_valid {
        return (DataQuality::Partial, 3);
    }
    if observation.name_mismatch || observation.chain_error {
        return (DataQuality::Partial, 2);
    }
    if is_weak_cipher(&observation.cipher) || is_weak_hash(&observation.hash) {
        return (DataQuality::Partial, 2);
    }
    (DataQuality::Valid, 1)
}
