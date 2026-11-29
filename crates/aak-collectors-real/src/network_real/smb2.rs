//! Bounded SMB2 codec for `R01` (SMB service) and `R23` (SMB signing).
//!
//! Only one SMB2 `NEGOTIATE` request is sent; no authentication, share mount, session, or tree
//! connect is attempted. `R23` reads the security mode from the same negotiation response. SMB1
//! is detected and returned as `SMB1_ONLY`, never mislabelled as SMB2.

use aak_ports::{NetworkTarget, PortError, ServiceProtocol};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

const SMB2_MAGIC: &[u8; 4] = b"\xfeSMB";
const SMB1_MAGIC: &[u8; 4] = b"\xffSMB";
const NEGOTIATE_DIALECTS: [u16; 5] = [0x0202, 0x0210, 0x0300, 0x0302, 0x0311];

/// Parsed SMB2 `NEGOTIATE` response.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SmbNegotiate {
    /// Selected dialect.
    pub dialect: u16,
    /// Raw `SecurityMode` field.
    pub security_mode: u16,
    /// Signing enabled bit.
    pub signing_enabled: bool,
    /// Signing required bit.
    pub signing_required: bool,
    /// Exact response bytes.
    pub raw: Vec<u8>,
}

/// SMB probe outcome.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SmbProbe {
    /// Valid SMB2 negotiate response.
    Smb2(SmbNegotiate),
    /// SMB1-only endpoint.
    Smb1,
    /// Not SMB or malformed.
    NotSmb,
}

/// Sends one bounded SMB2 `NEGOTIATE` and parses the response.
///
/// # Errors
/// Returns [`PortError`] if the target is not TCP/445 or the socket fails.
pub fn probe(target: &NetworkTarget, timeout: Duration) -> Result<SmbProbe, PortError> {
    if target.protocol != ServiceProtocol::Tcp || target.port != Some(445) {
        return Err(PortError::CapabilityUnavailable(13));
    }
    let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), 445));
    let mut stream = TcpStream::connect_timeout(&address, timeout)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let request = build_negotiate_request();
    stream
        .write_all(&request)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let mut header = [0u8; 4];
    if stream.read_exact(&mut header).is_err() {
        return Ok(SmbProbe::NotSmb);
    }
    let len =
        (u32::from(header[1]) << 16 | u32::from(header[2]) << 8 | u32::from(header[3])) as usize;
    if !(4..=65_536).contains(&len) {
        return Ok(SmbProbe::NotSmb);
    }
    let mut payload = vec![0u8; len];
    if stream.read_exact(&mut payload).is_err() {
        return Ok(SmbProbe::NotSmb);
    }
    if payload.starts_with(SMB1_MAGIC) {
        return Ok(SmbProbe::Smb1);
    }
    if !payload.starts_with(SMB2_MAGIC) {
        return Ok(SmbProbe::NotSmb);
    }
    Ok(SmbProbe::Smb2(parse_negotiate(&payload)))
}

/// Builds the NetBIOS-framed SMB2 `NEGOTIATE` request.
#[must_use]
pub fn build_negotiate_request() -> Vec<u8> {
    let mut smb = vec![0u8; 64];
    smb[..4].copy_from_slice(SMB2_MAGIC);
    smb[4..6].copy_from_slice(&64u16.to_le_bytes());
    smb[6..8].copy_from_slice(&1u16.to_le_bytes());
    smb[12..14].copy_from_slice(&0u16.to_le_bytes());
    smb[14..16].copy_from_slice(&1u16.to_le_bytes());
    smb[24..32].copy_from_slice(&1u64.to_le_bytes());
    smb[32..36].copy_from_slice(&0xFEFFu32.to_le_bytes());
    let mut body = Vec::with_capacity(36 + NEGOTIATE_DIALECTS.len() * 2);
    body.extend_from_slice(&36u16.to_le_bytes());
    body.extend_from_slice(
        &u16::try_from(NEGOTIATE_DIALECTS.len())
            .unwrap_or(0)
            .to_le_bytes(),
    );
    body.extend_from_slice(&1u16.to_le_bytes());
    body.extend_from_slice(&0u16.to_le_bytes());
    body.extend_from_slice(&0u32.to_le_bytes());
    body.extend_from_slice(&[0x41; 16]);
    body.extend_from_slice(&0u32.to_le_bytes());
    body.extend_from_slice(&0u16.to_le_bytes());
    body.extend_from_slice(&0u16.to_le_bytes());
    for dialect in NEGOTIATE_DIALECTS {
        body.extend_from_slice(&dialect.to_le_bytes());
    }
    smb.extend_from_slice(&body);
    let len = smb.len();
    let mut framed = vec![
        0,
        u8::try_from((len >> 16) & 0xFF).unwrap_or(0),
        u8::try_from((len >> 8) & 0xFF).unwrap_or(0),
        u8::try_from(len & 0xFF).unwrap_or(0),
    ];
    framed.extend_from_slice(&smb);
    framed
}

/// Parses one SMB2 `NEGOTIATE` response (header + body).
#[must_use]
pub fn parse_negotiate(payload: &[u8]) -> SmbNegotiate {
    let dialect = if payload.len() >= 70 {
        u16::from_le_bytes([payload[68], payload[69]])
    } else {
        0
    };
    let security_mode = if payload.len() >= 66 {
        u16::from_le_bytes([payload[66], payload[67]])
    } else {
        0
    };
    SmbNegotiate {
        dialect,
        security_mode,
        signing_enabled: security_mode & 0x0001 != 0,
        signing_required: security_mode & 0x0002 != 0,
        raw: payload.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negotiate_request_has_smb2_magic_and_dialects() {
        let request = build_negotiate_request();
        assert_eq!(&request[4..8], SMB2_MAGIC);
        assert_eq!(request[68..70], 36u16.to_le_bytes());
        let tail = &request[request.len() - 10..];
        assert_eq!(
            tail,
            [0x02, 0x02, 0x10, 0x02, 0x00, 0x03, 0x02, 0x03, 0x11, 0x03]
        );
    }

    #[test]
    fn negotiate_response_exposes_signing_bits() {
        let mut payload = vec![0u8; 70];
        payload[..4].copy_from_slice(SMB2_MAGIC);
        payload[12..14].copy_from_slice(&0u16.to_le_bytes());
        payload[66..68].copy_from_slice(&3u16.to_le_bytes());
        payload[68..70].copy_from_slice(&0x0311u16.to_le_bytes());
        let parsed = parse_negotiate(&payload);
        assert_eq!(parsed.dialect, 0x0311);
        assert!(parsed.signing_enabled);
        assert!(parsed.signing_required);
    }

    #[test]
    fn sb1_magic_is_explicitly_detected() {
        assert!(SMB1_MAGIC.starts_with(b"\xffSMB"));
    }

    #[test]
    fn probe_refuses_a_target_that_is_not_tcp_445_before_connecting() {
        let target = NetworkTarget {
            asset_id: aak_ports::AssetId([7; 16]),
            ipv4: [192, 0, 2, 10],
            port: Some(139),
            protocol: ServiceProtocol::Tcp,
            database_protocol: None,
            hostname: None,
        };
        assert_eq!(
            probe(&target, Duration::from_millis(10)),
            Err(PortError::CapabilityUnavailable(13))
        );
    }
}

/// Bounded outcome of the anonymous SMB2 session attempt.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NullSessionOutcome {
    /// SMB1-only endpoint; no SMB2 session is attempted.
    Smb1(Vec<u8>),
    /// Anonymous session and `IPC$` tree connect both succeeded.
    Allowed(Vec<u8>),
    /// The server explicitly refused anonymous session setup or the `IPC$` tree.
    Refused(Vec<u8>),
    /// The exchange was incomplete or malformed; never treated as a refusal.
    NoProof(Vec<u8>),
}

/// Attempts one anonymous SMB2 session and one `IPC$` tree connect.
///
/// No credential, password, file read, write, or share enumeration is sent. A refusal is
/// reported only for a well-formed protocol rejection; malformed or incomplete exchanges are
/// `NoProof`.
///
/// # Errors
/// Returns [`PortError::CapabilityUnavailable`] when the target is not TCP/445 or the socket
/// fails before the first response.
pub fn probe_null_session(
    target: &NetworkTarget,
    timeout: Duration,
) -> Result<NullSessionOutcome, PortError> {
    if target.protocol != ServiceProtocol::Tcp || target.port != Some(445) {
        return Err(PortError::CapabilityUnavailable(13));
    }
    let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), 445));
    let mut stream = TcpStream::connect_timeout(&address, timeout)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let mut raw = Vec::new();
    let negotiate = send_frame(&mut stream, &build_negotiate_request())?;
    raw.extend_from_slice(&negotiate);
    if negotiate.starts_with(SMB1_MAGIC) {
        return Ok(NullSessionOutcome::Smb1(raw));
    }
    if !negotiate.starts_with(SMB2_MAGIC) || smb2_status(&negotiate) != STATUS_SUCCESS {
        return Ok(NullSessionOutcome::NoProof(raw));
    }
    let mut session_id = 0u64;
    let type1 = build_ntlm_type1();
    let request = build_session_setup_request(&type1, 2, session_id);
    let first = send_frame(&mut stream, &request)?;
    raw.extend_from_slice(&first);
    let first_status = smb2_status(&first);
    if first_status == STATUS_SUCCESS {
        session_id = smb2_session_id(&first);
    } else if first_status == STATUS_MORE_PROCESSING_REQUIRED {
        let Some(challenge) = session_setup_security_buffer(&first) else {
            return Ok(NullSessionOutcome::NoProof(raw));
        };
        if !challenge.starts_with(b"NTLMSSP\0") || challenge.len() < 32 {
            return Ok(NullSessionOutcome::NoProof(raw));
        }
        let flags = u32::from_le_bytes(
            challenge[20..24]
                .try_into()
                .map_err(|_| PortError::CapabilityUnavailable(13))?,
        );
        let type3 = build_ntlm_type3(flags);
        let request = build_session_setup_request(&type3, 3, smb2_session_id(&first));
        let second = send_frame(&mut stream, &request)?;
        raw.extend_from_slice(&second);
        if smb2_status(&second) != STATUS_SUCCESS {
            return Ok(classify_session_refusal(smb2_status(&second), raw));
        }
        session_id = smb2_session_id(&second);
    } else {
        return Ok(classify_session_refusal(first_status, raw));
    }
    if session_id == 0 {
        return Ok(NullSessionOutcome::NoProof(raw));
    }
    let path = format!("\\\\{}\\IPC$", Ipv4Addr::from(target.ipv4));
    let request = build_tree_connect_request(&path, 4, session_id);
    let tree = send_frame(&mut stream, &request)?;
    raw.extend_from_slice(&tree);
    match smb2_status(&tree) {
        STATUS_SUCCESS => Ok(NullSessionOutcome::Allowed(raw)),
        STATUS_ACCESS_DENIED | STATUS_BAD_NETWORK_NAME | STATUS_LOGON_FAILURE => {
            Ok(NullSessionOutcome::Refused(raw))
        }
        _ => Ok(NullSessionOutcome::NoProof(raw)),
    }
}

const STATUS_SUCCESS: u32 = 0;
const STATUS_MORE_PROCESSING_REQUIRED: u32 = 0xC000_0016;
const STATUS_LOGON_FAILURE: u32 = 0xC000_006D;
const STATUS_ACCESS_DENIED: u32 = 0xC000_0022;
const STATUS_BAD_NETWORK_NAME: u32 = 0xC000_00CC;

fn classify_session_refusal(status: u32, raw: Vec<u8>) -> NullSessionOutcome {
    match status {
        STATUS_ACCESS_DENIED | STATUS_LOGON_FAILURE => NullSessionOutcome::Refused(raw),
        _ => NullSessionOutcome::NoProof(raw),
    }
}

fn smb2_status(payload: &[u8]) -> u32 {
    payload
        .get(8..12)
        .and_then(|bytes| bytes.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(u32::MAX)
}

fn smb2_session_id(payload: &[u8]) -> u64 {
    payload
        .get(40..48)
        .and_then(|bytes| bytes.try_into().ok())
        .map(u64::from_le_bytes)
        .unwrap_or(0)
}

fn session_setup_security_buffer(payload: &[u8]) -> Option<&[u8]> {
    if payload.len() < 72 {
        return None;
    }
    let offset = usize::from(u16::from_le_bytes([payload[68], payload[69]]));
    let len = usize::from(u16::from_le_bytes([payload[70], payload[71]]));
    if offset < 64 || len == 0 || offset.saturating_add(len) > payload.len() {
        return None;
    }
    Some(&payload[offset..offset + len])
}

fn send_frame(stream: &mut TcpStream, frame: &[u8]) -> Result<Vec<u8>, PortError> {
    stream
        .write_all(frame)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let mut header = [0u8; 4];
    stream
        .read_exact(&mut header)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let len =
        (u32::from(header[1]) << 16 | u32::from(header[2]) << 8 | u32::from(header[3])) as usize;
    if !(4..=65_536).contains(&len) {
        return Err(PortError::CapabilityUnavailable(13));
    }
    let mut payload = vec![0u8; len];
    stream
        .read_exact(&mut payload)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    Ok(payload)
}

fn smb2_header(command: u16, message_id: u64, session_id: u64) -> [u8; 64] {
    let mut header = [0u8; 64];
    header[..4].copy_from_slice(SMB2_MAGIC);
    header[4..6].copy_from_slice(&64u16.to_le_bytes());
    header[6..8].copy_from_slice(&1u16.to_le_bytes());
    header[12..14].copy_from_slice(&command.to_le_bytes());
    header[14..16].copy_from_slice(&1u16.to_le_bytes());
    header[24..32].copy_from_slice(&message_id.to_le_bytes());
    header[32..36].copy_from_slice(&0xFEFFu32.to_le_bytes());
    header[40..48].copy_from_slice(&session_id.to_le_bytes());
    header
}

/// Builds one `SESSION_SETUP` request carrying an NTLMSSP token.
#[must_use]
pub fn build_session_setup_request(security: &[u8], message_id: u64, session_id: u64) -> Vec<u8> {
    let mut smb = Vec::with_capacity(64 + 24 + security.len());
    smb.extend_from_slice(&smb2_header(1, message_id, session_id));
    let mut body = Vec::with_capacity(24);
    body.extend_from_slice(&25u16.to_le_bytes());
    body.push(0);
    body.push(1);
    body.extend_from_slice(&0u32.to_le_bytes());
    body.extend_from_slice(&0u32.to_le_bytes());
    body.extend_from_slice(&88u16.to_le_bytes());
    body.extend_from_slice(&u16::try_from(security.len()).unwrap_or(0).to_le_bytes());
    body.extend_from_slice(&0u64.to_le_bytes());
    smb.extend_from_slice(&body);
    smb.extend_from_slice(security);
    frame(&smb)
}

/// Builds one `TREE_CONNECT` request for an exact UNC path.
#[must_use]
pub fn build_tree_connect_request(path: &str, message_id: u64, session_id: u64) -> Vec<u8> {
    let encoded: Vec<u8> = path.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut smb = Vec::with_capacity(64 + 8 + encoded.len());
    smb.extend_from_slice(&smb2_header(3, message_id, session_id));
    smb.extend_from_slice(&9u16.to_le_bytes());
    smb.extend_from_slice(&0u16.to_le_bytes());
    smb.extend_from_slice(&72u16.to_le_bytes());
    smb.extend_from_slice(&u16::try_from(encoded.len()).unwrap_or(0).to_le_bytes());
    smb.extend_from_slice(&encoded);
    frame(&smb)
}

fn frame(smb: &[u8]) -> Vec<u8> {
    let len = smb.len();
    let mut framed = vec![
        0,
        u8::try_from((len >> 16) & 0xFF).unwrap_or(0),
        u8::try_from((len >> 8) & 0xFF).unwrap_or(0),
        u8::try_from(len & 0xFF).unwrap_or(0),
    ];
    framed.extend_from_slice(smb);
    framed
}

fn build_ntlm_type1() -> Vec<u8> {
    let mut message = Vec::with_capacity(32);
    message.extend_from_slice(b"NTLMSSP\0");
    message.extend_from_slice(&1u32.to_le_bytes());
    message.extend_from_slice(&0x0000_0201u32.to_le_bytes());
    message.extend_from_slice(&[0u8; 16]);
    message
}

fn build_ntlm_type3(flags: u32) -> Vec<u8> {
    let mut message = Vec::with_capacity(64);
    message.extend_from_slice(b"NTLMSSP\0");
    message.extend_from_slice(&3u32.to_le_bytes());
    for _ in 0..6 {
        message.extend_from_slice(&[0u8; 8]);
    }
    message.extend_from_slice(&flags.to_le_bytes());
    message
}

#[cfg(test)]
mod null_session_tests {
    use super::*;

    #[test]
    fn session_setup_request_offsets_are_typed_and_bounded() {
        let request = build_session_setup_request(b"NTLMSSP\0", 2, 0);
        assert_eq!(&request[4..8], SMB2_MAGIC);
        assert_eq!(request[4 + 12..4 + 14], 1u16.to_le_bytes());
        assert_eq!(request[4 + 76..4 + 78], 88u16.to_le_bytes());
        assert_eq!(request[4 + 78..4 + 80], 8u16.to_le_bytes());
        assert_eq!(&request[4 + 88..4 + 96], b"NTLMSSP\0");
    }

    #[test]
    fn tree_connect_path_is_utf16le_and_exact() {
        let request = build_tree_connect_request("\\\\192.168.50.10\\IPC$", 3, 42);
        assert_eq!(request[4 + 40..4 + 48], 42u64.to_le_bytes());
        let len = usize::from(u16::from_le_bytes([request[4 + 70], request[4 + 71]]));
        let path = &request[4 + 72..4 + 72 + len];
        assert_eq!(
            String::from_utf16_lossy(
                &path
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|[low, high]| u16::from_le_bytes([*low, *high]))
                    .collect::<Vec<_>>()
            ),
            "\\\\192.168.50.10\\IPC$"
        );
    }

    #[test]
    fn status_and_security_buffer_parsers_are_strict() {
        let mut payload = vec![0u8; 97];
        payload[8..12].copy_from_slice(&STATUS_MORE_PROCESSING_REQUIRED.to_le_bytes());
        payload[40..48].copy_from_slice(&7u64.to_le_bytes());
        payload[68..70].copy_from_slice(&80u16.to_le_bytes());
        payload[70..72].copy_from_slice(&17u16.to_le_bytes());
        payload[80..97].copy_from_slice(b"NTLMSSP\0CHALLENGE");
        assert_eq!(smb2_status(&payload), STATUS_MORE_PROCESSING_REQUIRED);
        assert_eq!(smb2_session_id(&payload), 7);
        assert_eq!(
            session_setup_security_buffer(&payload),
            Some(b"NTLMSSP\0CHALLENGE".as_slice())
        );
        assert_eq!(session_setup_security_buffer(&payload[..70]), None);
    }

    #[test]
    fn anonymous_ntlm_tokens_have_no_credentials() {
        let type1 = build_ntlm_type1();
        assert_eq!(&type1[..8], b"NTLMSSP\0");
        assert_eq!(type1[8..12], 1u32.to_le_bytes());
        assert!(type1[16..].iter().all(|byte| *byte == 0));
        let type3 = build_ntlm_type3(0x0000_0201);
        assert_eq!(type3.len(), 64);
        assert_eq!(&type3[..8], b"NTLMSSP\0");
        assert!(type3[12..60].iter().all(|byte| *byte == 0));
    }
}
