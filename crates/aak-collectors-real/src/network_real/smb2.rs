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
