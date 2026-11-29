//! Bounded database pre-auth handshakes for `R03` (`OD-27`/`OD-28`).
//!
//! PostgreSQL sends `SSLRequest` and accepts any response byte (`S`/`N`) as a valid
//! PostgreSQL service handshake. MySQL reads the server greeting. MSSQL sends a minimal
//! `PRELOGIN` and accepts a tabular/prelogin response. No credentials, database name, query,
//! or post-auth packet is sent.

use aak_ports::{DatabaseProtocol, NetworkTarget, PortError, ServiceProtocol};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

/// Bounded database handshake result.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DbHandshake {
    /// Declared protocol.
    pub protocol: DatabaseProtocol,
    /// Raw response bytes (bounded by the caller's read buffer).
    pub raw: Vec<u8>,
}

/// Sends one protocol handshake and returns the first bounded response.
///
/// # Errors
/// Returns [`PortError::CapabilityUnavailable`] for an unsupported transport or connection
/// failure; a missing declared protocol is `R03_DB_PROTOCOL_UNSPECIFIED`.
pub fn probe(target: &NetworkTarget, timeout: Duration) -> Result<DbHandshake, PortError> {
    let Some(protocol) = target.database_protocol else {
        return Err(PortError::CapabilityUnavailable(
            R03_DB_PROTOCOL_UNSPECIFIED,
        ));
    };
    if target.protocol != ServiceProtocol::Tcp {
        return Err(PortError::CapabilityUnavailable(13));
    }
    let port = target.port.unwrap_or_else(|| protocol.default_port());
    let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), port));
    let mut stream = TcpStream::connect_timeout(&address, timeout)
        .map_err(|_| PortError::CapabilityUnavailable(13))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let mut raw = Vec::new();
    match protocol {
        DatabaseProtocol::Postgres => {
            stream
                .write_all(&[0, 0, 0, 8, 0x04, 0xd2, 0x16, 0x2f])
                .map_err(|_| PortError::CapabilityUnavailable(13))?;
            let mut byte = [0u8; 1];
            if stream
                .read(&mut byte)
                .map_err(|_| PortError::CapabilityUnavailable(13))?
                == 0
            {
                return Err(PortError::CapabilityUnavailable(13));
            }
            raw.push(byte[0]);
        }
        DatabaseProtocol::MySql => {
            let mut header = [0u8; 4];
            stream
                .read_exact(&mut header)
                .map_err(|_| PortError::CapabilityUnavailable(13))?;
            let len = u32::from(header[0]) | u32::from(header[1]) << 8 | u32::from(header[2]) << 16;
            if len == 0 || len > 65_536 {
                return Err(PortError::CapabilityUnavailable(13));
            }
            let mut body = vec![0u8; usize::try_from(len).unwrap_or(0)];
            stream
                .read_exact(&mut body)
                .map_err(|_| PortError::CapabilityUnavailable(13))?;
            raw.extend_from_slice(&header);
            raw.extend_from_slice(&body);
            if body.first().copied() != Some(10) {
                return Err(PortError::CapabilityUnavailable(13));
            }
        }
        DatabaseProtocol::MsSql => {
            let packet = build_mssql_prelogin();
            stream
                .write_all(&packet)
                .map_err(|_| PortError::CapabilityUnavailable(13))?;
            let mut header = [0u8; 8];
            stream
                .read_exact(&mut header)
                .map_err(|_| PortError::CapabilityUnavailable(13))?;
            let len = u16::from_be_bytes([header[2], header[3]]) as usize;
            if !(8..=65_536).contains(&len) {
                return Err(PortError::CapabilityUnavailable(13));
            }
            let mut body = vec![0u8; len.saturating_sub(8)];
            stream
                .read_exact(&mut body)
                .map_err(|_| PortError::CapabilityUnavailable(13))?;
            raw.extend_from_slice(&header);
            raw.extend_from_slice(&body);
            if !matches!(header[0], 0x04 | 0x12) {
                return Err(PortError::CapabilityUnavailable(13));
            }
        }
    }
    Ok(DbHandshake { protocol, raw })
}

/// Builds a minimal MSSQL `PRELOGIN` with VERSION and ENCRYPTION options.
#[must_use]
pub fn build_mssql_prelogin() -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&[0x00, 0x17, 0x00, 0x06, 0x00]);
    payload.extend_from_slice(&[0x01, 0x1d, 0x00, 0x01, 0x00]);
    payload.push(0xFF);
    payload.extend_from_slice(&[0x0f, 0x00, 0x07, 0xd0, 0x00, 0x00]);
    payload.push(0x00);
    let len = u16::try_from(8 + payload.len()).unwrap_or(u16::MAX);
    let mut packet = Vec::with_capacity(usize::from(len));
    packet.push(0x12);
    packet.push(0x01);
    packet.extend_from_slice(&len.to_be_bytes());
    packet.extend_from_slice(&[0x00, 0x00, 0x01, 0x00]);
    packet.extend_from_slice(&payload);
    packet
}

/// `R03` service without a declared database protocol.
pub const R03_DB_PROTOCOL_UNSPECIFIED: u16 = 27;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mssql_prelogin_is_bounded_and_typed() {
        let packet = build_mssql_prelogin();
        assert_eq!(packet[0], 0x12);
        assert_eq!(packet[1], 0x01);
        assert_eq!(
            packet.len(),
            usize::from(u16::from_be_bytes([packet[2], packet[3]]))
        );
        assert!(packet.contains(&0xFF));
    }

    #[test]
    fn missing_protocol_is_refused_before_any_connection() {
        let target = NetworkTarget {
            asset_id: aak_ports::AssetId([9; 16]),
            ipv4: [192, 0, 2, 20],
            port: Some(5432),
            protocol: ServiceProtocol::Tcp,
            database_protocol: None,
            hostname: None,
        };
        assert_eq!(
            probe(&target, Duration::from_millis(10)),
            Err(PortError::CapabilityUnavailable(
                R03_DB_PROTOCOL_UNSPECIFIED
            ))
        );
    }

    #[test]
    fn database_protocol_vocabulary_is_closed() {
        assert_eq!(
            DatabaseProtocol::parse("postgres"),
            Some(DatabaseProtocol::Postgres)
        );
        assert_eq!(
            DatabaseProtocol::parse("mysql"),
            Some(DatabaseProtocol::MySql)
        );
        assert_eq!(
            DatabaseProtocol::parse("mssql"),
            Some(DatabaseProtocol::MsSql)
        );
        assert_eq!(DatabaseProtocol::parse("oracle"), None);
        assert_eq!(DatabaseProtocol::Postgres.default_port(), 5432);
        assert_eq!(DatabaseProtocol::MySql.default_port(), 3306);
        assert_eq!(DatabaseProtocol::MsSql.default_port(), 1433);
    }
}
