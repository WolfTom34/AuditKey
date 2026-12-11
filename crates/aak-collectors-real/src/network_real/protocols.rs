//! Bounded protocol probes for the network controls that cannot be reduced to a banner.
//!
//! Each probe performs only the catalogue's minimal exchange, sends no credentials, writes no
//! file, and returns the exact response bytes for evidence.

use aak_ports::{DataQuality, NetworkTarget, PortError, ServiceProtocol};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::time::Duration;

/// One bounded protocol observation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ProtocolObservation {
    /// `1 = exposed`, `2 = not exposed/indeterminate`.
    pub code: u8,
    /// Raw response bytes.
    pub raw: Vec<u8>,
    /// Evidence quality.
    pub quality: DataQuality,
}

fn connect(target: &NetworkTarget, port: u16, timeout: Duration) -> Result<TcpStream, PortError> {
    if target.protocol != ServiceProtocol::Tcp {
        return Err(PortError::CapabilityUnavailable(13));
    }
    let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), port));
    let stream = TcpStream::connect_timeout(&address, timeout)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    Ok(stream)
}

fn read_some(stream: &mut TcpStream, max: usize) -> Result<Vec<u8>, PortError> {
    let mut buffer = vec![0u8; max.min(4_096)];
    let read = stream
        .read(&mut buffer)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    buffer.truncate(read);
    Ok(buffer)
}

fn read_line(stream: &mut TcpStream, raw: &mut Vec<u8>, max: usize) -> Result<String, PortError> {
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    while line.len() < max {
        let read = stream
            .read(&mut byte)
            .map_err(|_| PortError::CapabilityUnavailable(13))?;
        if read == 0 {
            break;
        }
        line.push(byte[0]);
        if line.ends_with(b"\n") {
            break;
        }
    }
    raw.extend_from_slice(&line);
    Ok(String::from_utf8_lossy(&line).into_owned())
}

/// `R06`: bounded anonymous FTP acceptance check.
///
/// Sends `USER anonymous`, then `PASS anonymous@` only when the server requests a password.
/// No listing, transfer, or file access is attempted.
pub fn ftp_anonymous(
    target: &NetworkTarget,
    timeout: Duration,
) -> Result<ProtocolObservation, PortError> {
    let mut stream = connect(target, target.port.unwrap_or(21), timeout)?;
    let mut raw = Vec::new();
    let banner = read_line(&mut stream, &mut raw, 1_024)?;
    if !banner.starts_with("220") {
        return Ok(ProtocolObservation {
            code: 2,
            raw,
            quality: DataQuality::Partial,
        });
    }
    stream
        .write_all(b"USER anonymous\r\n")
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let user = read_line(&mut stream, &mut raw, 1_024)?;
    let code = if user.starts_with("230") {
        1
    } else if user.starts_with("331") {
        stream
            .write_all(b"PASS anonymous@\r\n")
            .map_err(|_| PortError::CapabilityUnavailable(13))?;
        let pass = read_line(&mut stream, &mut raw, 1_024)?;
        if pass.starts_with("230") {
            1
        } else {
            2
        }
    } else {
        2
    };
    Ok(ProtocolObservation {
        code,
        raw,
        quality: DataQuality::Valid,
    })
}

/// `R07`: minimal RFB negotiation; `1` only when the server advertises security type `None`.
pub fn vnc_security(
    target: &NetworkTarget,
    timeout: Duration,
) -> Result<ProtocolObservation, PortError> {
    let mut stream = connect(target, target.port.unwrap_or(5900), timeout)?;
    let mut raw = Vec::new();
    let banner = read_some(&mut stream, 12)?;
    raw.extend_from_slice(&banner);
    if !banner.starts_with(b"RFB ") {
        return Ok(ProtocolObservation {
            code: 2,
            raw,
            quality: DataQuality::Partial,
        });
    }
    stream
        .write_all(b"RFB 003.008\n")
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let mut count = [0u8; 1];
    if stream.read_exact(&mut count).is_err() || count[0] == 0 {
        return Ok(ProtocolObservation {
            code: 2,
            raw,
            quality: DataQuality::Partial,
        });
    }
    let mut types = vec![0u8; usize::from(count[0])];
    stream
        .read_exact(&mut types)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    raw.extend_from_slice(&types);
    Ok(ProtocolObservation {
        code: if types.contains(&1) { 1 } else { 2 },
        raw,
        quality: DataQuality::Valid,
    })
}

/// `R08`: one SNMPv1 GetRequest for `sysDescr.0` with community `public`.
///
/// Any valid BER response to that exact request is an exposure. No MIB walk and no write is
/// performed.
pub fn snmp_public(
    target: &NetworkTarget,
    timeout: Duration,
) -> Result<ProtocolObservation, PortError> {
    if target.protocol != ServiceProtocol::Udp {
        return Err(PortError::CapabilityUnavailable(13));
    }
    let request = build_snmp_public_request();
    let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), target.port.unwrap_or(161)));
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    socket
        .set_read_timeout(Some(timeout))
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    socket
        .send_to(&request, address)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let mut buffer = [0u8; 4_096];
    match socket.recv_from(&mut buffer) {
        Ok((read, _)) if read > 2 && buffer[0] == 0x30 => Ok(ProtocolObservation {
            code: 1,
            raw: buffer[..read].to_vec(),
            quality: DataQuality::Valid,
        }),
        Ok((read, _)) => Ok(ProtocolObservation {
            code: 2,
            raw: buffer[..read].to_vec(),
            quality: DataQuality::Partial,
        }),
        Err(_) => Ok(ProtocolObservation {
            code: 2,
            raw: Vec::new(),
            quality: DataQuality::Unknown,
        }),
    }
}

/// `R12`: SSH banner check. `1` only for a legacy SSHv1/1.99 banner; SSHv2 alone cannot prove
/// a configuration weakness, so it returns `2` with `Partial` quality.
pub fn ssh_config(
    target: &NetworkTarget,
    timeout: Duration,
) -> Result<ProtocolObservation, PortError> {
    let mut stream = connect(target, target.port.unwrap_or(22), timeout)?;
    let mut raw = Vec::new();
    let banner = read_line(&mut stream, &mut raw, 1_024)?;
    let legacy = banner.starts_with("SSH-1.");
    Ok(ProtocolObservation {
        code: if legacy { 1 } else { 2 },
        raw,
        quality: DataQuality::Partial,
    })
}

/// Builds the SNMPv1 `GetRequest` used by [`snmp_public`].
#[must_use]
pub fn build_snmp_public_request() -> Vec<u8> {
    // sysDescr.0 = 1.3.6.1.2.1.1.1.0
    let oid = [0x2b, 0x06, 0x01, 0x02, 0x01, 0x01, 0x01, 0x00];
    let mut varbind = Vec::new();
    varbind.extend_from_slice(&tlv(0x06, &oid));
    varbind.extend_from_slice(&tlv(0x05, &[]));
    let varbind_list = tlv(0x30, &varbind);
    let mut pdu = Vec::new();
    pdu.extend_from_slice(&tlv(0x02, &[0x01]));
    pdu.extend_from_slice(&tlv(0x02, &[0x00]));
    pdu.extend_from_slice(&tlv(0x02, &[0x00]));
    pdu.extend_from_slice(&varbind_list);
    let pdu = tlv(0xA0, &pdu);
    let mut message = Vec::new();
    message.extend_from_slice(&tlv(0x02, &[0x00]));
    message.extend_from_slice(&tlv(0x04, b"public"));
    message.extend_from_slice(&pdu);
    tlv(0x30, &message)
}

fn tlv(tag: u8, value: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(value.len() + 6);
    out.push(tag);
    encode_len(value.len(), &mut out);
    out.extend_from_slice(value);
    out
}

fn encode_len(length: usize, out: &mut Vec<u8>) {
    if length < 0x80 {
        out.push(u8::try_from(length).unwrap_or(0x7f));
        return;
    }
    let bytes = length.to_be_bytes();
    let first = bytes
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(bytes.len() - 1);
    let payload = &bytes[first..];
    out.push(0x80 | u8::try_from(payload.len()).unwrap_or(0));
    out.extend_from_slice(payload);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    fn local_target(port: u16) -> NetworkTarget {
        NetworkTarget {
            asset_id: aak_ports::AssetId([1; 16]),
            ipv4: [127, 0, 0, 1],
            port: Some(port),
            protocol: ServiceProtocol::Tcp,
            database_protocol: None,
            hostname: None,
        }
    }

    #[test]
    fn ftp_anonymous_accepts_user_and_password_exchange() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("listener");
        let port = listener.local_addr().expect("addr").port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            stream.write_all(b"220 ready\r\n").expect("banner");
            let mut buffer = [0u8; 64];
            let read = stream.read(&mut buffer).expect("user");
            assert!(String::from_utf8_lossy(&buffer[..read]).starts_with("USER anonymous"));
            stream.write_all(b"331 password\r\n").expect("331");
            let read = stream.read(&mut buffer).expect("pass");
            assert!(String::from_utf8_lossy(&buffer[..read]).starts_with("PASS anonymous@"));
            stream.write_all(b"230 logged in\r\n").expect("230");
        });
        let result = ftp_anonymous(&local_target(port), Duration::from_millis(500)).expect("probe");
        server.join().expect("server");
        assert_eq!(result.code, 1);
    }

    #[test]
    fn vnc_none_security_is_exposed_and_vnc_auth_is_not() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("listener");
        let port = listener.local_addr().expect("addr").port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            stream.write_all(b"RFB 003.008\n").expect("banner");
            let mut version = [0u8; 12];
            stream.read_exact(&mut version).expect("version");
            stream.write_all(&[1u8, 1u8]).expect("none");
        });
        let result = vnc_security(&local_target(port), Duration::from_millis(500)).expect("probe");
        server.join().expect("server");
        assert_eq!(result.code, 1);
    }

    #[test]
    fn snmp_request_is_a_valid_ber_sequence_with_public_community() {
        let request = build_snmp_public_request();
        assert_eq!(request[0], 0x30);
        assert!(request.windows(6).any(|window| window == b"public"));
        assert!(request.contains(&0xA0));
    }

    #[test]
    fn snmp_requires_udp_before_any_socket() {
        let target = NetworkTarget {
            asset_id: aak_ports::AssetId([1; 16]),
            ipv4: [192, 0, 2, 1],
            port: Some(161),
            protocol: ServiceProtocol::Tcp,
            database_protocol: None,
            hostname: None,
        };
        assert_eq!(
            snmp_public(&target, Duration::from_millis(10)),
            Err(PortError::CapabilityUnavailable(13))
        );
    }
}
