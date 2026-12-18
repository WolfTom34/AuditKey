//! Bounded real network adapter slice (NET00/NET01 context, NET02 neighbor cache, NET06 gateway).
//!
//! This is the first real-network slice. It never emits active discovery packets, never scans a
//! target, and reports all other `NET*`/`R*` operations as explicitly unavailable until their
//! target/scope contracts are implemented.

use crate::local_identity::read_minimal_identity;
use crate::probe::run_probe;
use aak_core::ServiceKind;
use aak_ports::{
    BoundedCollectorOutput, CancelToken, CapabilitySupport, DataQuality, EvidenceOrigin,
    EvidenceRef, ExecutionBudget, LocalHostIdentity, NetControlId, NetDiscoveryOp, NetworkEvidence,
    NetworkPort, NetworkProbeApproval, NetworkScope, NetworkTarget, OriginTag, PortError,
    ServiceProtocol, TargetOs,
};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

pub mod db_handshake;
pub mod protocols;
pub mod smb2;

/// Budget for NET02/NET06 probes.
pub const NETWORK_PROBE_BUDGET: ExecutionBudget = ExecutionBudget {
    timeout_ms: 5_000,
    max_output_bytes: 65_536,
};

/// Real network adapter for the safe subset.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RealNetworkAdapter {
    target_os: TargetOs,
}

impl RealNetworkAdapter {
    /// Creates an adapter for the explicit target OS.
    #[must_use]
    pub const fn for_os(target_os: TargetOs) -> Self {
        Self { target_os }
    }

    /// Detects the current OS.
    #[must_use]
    pub fn detect() -> Self {
        Self {
            target_os: crate::local_identity::detect_target_os(),
        }
    }

    fn unavailable(reason_code: u16) -> BoundedCollectorOutput {
        BoundedCollectorOutput {
            evidence_ref: EvidenceRef {
                sha256: [0u8; 32],
                revision: 0,
                len_kb: 0,
                origin_tag: OriginTag::Real,
                kind: aak_ports::ArtifactKind::NetworkEvidence,
            },
            support: CapabilitySupport::Unavailable { reason_code },
            quality: DataQuality::Unknown,
            origin: EvidenceOrigin::Real,
            observation_code: 0,
        }
    }

    fn probe_net02(
        &self,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let (program, args) = match self.target_os {
            TargetOs::MacOs => ("arp", vec!["-an"]),
            TargetOs::Windows => (
                "powershell",
                vec![
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Get-NetNeighbor | Select-Object IPAddress,LinkLayerAddress,State | ConvertTo-Json -Depth 3",
                ],
            ),
            TargetOs::Other => return Ok(Self::unavailable(1)),
        };
        let Some(output) = run_probe(program, &args, budget, cancel)? else {
            return Ok(Self::unavailable(2));
        };
        if output.status_code != Some(0) {
            return Ok(Self::unavailable(2));
        }
        let ok = match self.target_os {
            TargetOs::MacOs => parse_arp_entries(&String::from_utf8_lossy(&output.stdout)),
            TargetOs::Windows => parse_windows_neighbors(&String::from_utf8_lossy(&output.stdout)),
            TargetOs::Other => false,
        };
        if !ok {
            return Ok(Self::unavailable(3));
        }
        Ok(BoundedCollectorOutput {
            evidence_ref: EvidenceRef {
                sha256: [0u8; 32],
                revision: 0,
                len_kb: u16::try_from(output.stdout.len().saturating_add(1023) / 1024)
                    .unwrap_or(u16::MAX),
                origin_tag: OriginTag::Real,
                kind: aak_ports::ArtifactKind::NetworkEvidence,
            },
            support: CapabilitySupport::AvailableVerified,
            quality: DataQuality::Partial,
            origin: EvidenceOrigin::Real,
            observation_code: 1,
        })
    }

    fn probe_net06(
        &self,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let (program, args) = match self.target_os {
            TargetOs::MacOs => ("route", vec!["-n", "get", "default"]),
            TargetOs::Windows => (
                "powershell",
                vec![
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Get-NetRoute -DestinationPrefix 0.0.0.0/0 | Select-Object -First 1 -ExpandProperty NextHop",
                ],
            ),
            TargetOs::Other => return Ok(Self::unavailable(1)),
        };
        let Some(output) = run_probe(program, &args, budget, cancel)? else {
            return Ok(Self::unavailable(2));
        };
        if output.status_code != Some(0) {
            return Ok(Self::unavailable(2));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let ok = match self.target_os {
            TargetOs::MacOs => parse_macos_gateway(&text),
            TargetOs::Windows => parse_windows_gateway(&text),
            TargetOs::Other => false,
        };
        if !ok {
            return Ok(Self::unavailable(3));
        }
        Ok(BoundedCollectorOutput {
            evidence_ref: EvidenceRef {
                sha256: [0u8; 32],
                revision: 0,
                len_kb: u16::try_from(output.stdout.len().saturating_add(1023) / 1024)
                    .unwrap_or(u16::MAX),
                origin_tag: OriginTag::Real,
                kind: aak_ports::ArtifactKind::NetworkEvidence,
            },
            support: CapabilitySupport::AvailableVerified,
            quality: DataQuality::Partial,
            origin: EvidenceOrigin::Real,
            observation_code: 1,
        })
    }
}

impl RealNetworkAdapter {
    fn scope_error() -> PortError {
        PortError::CapabilityUnavailable(12)
    }

    /// Reads the local neighbour cache as explicit `(ipv4, mac)` entries.
    ///
    /// This is a read-only local cache read: it emits no packet and returns an empty list when
    /// the cache holds no parseable entry. Never guesses a missing address.
    ///
    /// # Errors
    /// Returns [`PortError`] when the OS is unsupported or the bounded command fails.
    pub fn read_neighbors(
        &self,
        budget: ExecutionBudget,
    ) -> Result<Vec<ObservedNeighbor>, PortError> {
        let (program, args) = match self.target_os {
            TargetOs::MacOs => ("arp", vec!["-an"]),
            TargetOs::Windows => (
                "powershell",
                vec![
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Get-NetNeighbor | Select-Object IPAddress,LinkLayerAddress,State | ConvertTo-Json -Depth 3",
                ],
            ),
            TargetOs::Other => return Err(PortError::CapabilityUnavailable(1)),
        };
        let Some(output) = run_probe(program, &args, budget, &CancelToken::default())? else {
            return Ok(Vec::new());
        };
        if output.status_code != Some(0) {
            return Ok(Vec::new());
        }
        let text = String::from_utf8_lossy(&output.stdout);
        Ok(match self.target_os {
            TargetOs::MacOs => parse_arp_neighbors(&text),
            TargetOs::Windows => parse_windows_neighbor_entries(&text),
            TargetOs::Other => Vec::new(),
        })
    }

    fn target_in_scope(scope: &NetworkScope, target: &NetworkTarget) -> bool {
        scope.contains(target.ipv4)
    }

    fn tcp_probe(target: &NetworkTarget) -> Option<(u8, Vec<u8>)> {
        if target.protocol != ServiceProtocol::Tcp {
            return None;
        }
        let port = target.port?;
        let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), port));
        let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(1_500)).ok()?;
        let _ = stream.set_read_timeout(Some(Duration::from_millis(1_500)));
        let mut buffer = [0u8; 4_096];
        match stream.read(&mut buffer) {
            Ok(0) => Some((2, Vec::new())),
            Ok(read) => Some((1, buffer[..read].to_vec())),
            Err(_) => Some((2, Vec::new())),
        }
    }

    fn http_probe(target: &NetworkTarget) -> Option<(u8, Vec<u8>)> {
        if target.protocol != ServiceProtocol::Tcp {
            return None;
        }
        let port = target.port?;
        let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), port));
        let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(1_500)).ok()?;
        let _ = stream.set_read_timeout(Some(Duration::from_millis(1_500)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(1_500)));
        let host = target
            .hostname
            .clone()
            .unwrap_or_else(|| Ipv4Addr::from(target.ipv4).to_string());
        if !Self::is_safe_hostname(&host) {
            return Some((2, Vec::new()));
        }
        let request = format!("HEAD / HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\n\r\n");
        if stream.write_all(request.as_bytes()).is_err() {
            return Some((2, Vec::new()));
        }
        let mut buffer = [0u8; 4_096];
        match stream.read(&mut buffer) {
            Ok(0) => Some((2, Vec::new())),
            Ok(read) => Some((1, buffer[..read].to_vec())),
            Err(_) => Some((2, Vec::new())),
        }
    }

    fn http_output(
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let Some((code, payload)) = Self::http_probe(target) else {
            return Ok(Self::unavailable(13));
        };
        raw.extend_from_slice(&payload);
        Ok(Self::raw_output(code, &payload))
    }

    fn protocol_output(
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
        probe: fn(&NetworkTarget, Duration) -> Result<protocols::ProtocolObservation, PortError>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let observation = probe(target, Duration::from_millis(1_500))?;
        raw.extend_from_slice(&observation.raw);
        Ok(Self::observed(
            u32::from(observation.code),
            observation.quality,
            &observation.raw,
        ))
    }

    fn raw_output(code: u8, raw: &[u8]) -> BoundedCollectorOutput {
        BoundedCollectorOutput {
            evidence_ref: EvidenceRef {
                sha256: [0u8; 32],
                revision: 0,
                len_kb: u16::try_from(raw.len().saturating_add(1023) / 1024).unwrap_or(u16::MAX),
                origin_tag: OriginTag::Real,
                kind: aak_ports::ArtifactKind::NetworkEvidence,
            },
            support: CapabilitySupport::AvailableVerified,
            quality: DataQuality::Partial,
            origin: EvidenceOrigin::Real,
            observation_code: u32::from(code),
        }
    }

    /// Accepts a hostname only when it can be interpolated into a PowerShell script safely.
    fn is_safe_hostname(value: &str) -> bool {
        !value.is_empty()
            && value.len() <= 253
            && value
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphanumeric)
            && !value.contains(['\r', '\n'])
            && value.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '.')
            })
    }

    fn probe_net05(
        &self,
        scope: &NetworkScope,
        targets: &[NetworkTarget],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let Some(target) = targets.first() else {
            return Ok(Self::unavailable(14));
        };
        if !Self::target_in_scope(scope, target) {
            return Err(Self::scope_error());
        }
        let Some(hostname) = target.hostname.as_ref() else {
            return Ok(Self::unavailable(14));
        };
        let script;
        let (program, args) = match self.target_os {
            TargetOs::MacOs => (
                "dscacheutil",
                vec!["-q", "host", "-a", "name", hostname.as_str()],
            ),
            TargetOs::Windows => {
                if !Self::is_safe_hostname(hostname) {
                    return Ok(Self::unavailable(14));
                }
                script = format!("Resolve-DnsName -Name {hostname} -Type A | Out-String");
                (
                    "powershell",
                    vec!["-NoProfile", "-NonInteractive", "-Command", script.as_str()],
                )
            }
            TargetOs::Other => return Ok(Self::unavailable(1)),
        };
        let Some(output) = run_probe(program, &args, budget, cancel)? else {
            return Ok(Self::unavailable(2));
        };
        if output.status_code != Some(0) || output.stdout.is_empty() {
            return Ok(Self::unavailable(3));
        }
        Ok(Self::raw_output(1, &output.stdout))
    }

    fn probe_net07(
        &self,
        scope: &NetworkScope,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if scope.interface.is_empty() {
            return Err(Self::scope_error());
        }
        let deadline =
            Instant::now() + Duration::from_millis(u64::from(budget.timeout_ms.min(3_000)));
        let mut raw = Vec::new();
        let mut bound = false;
        for (port, group) in [
            (5353u16, [224u8, 0, 0, 251]),
            (1900u16, [239u8, 255, 255, 250]),
            (137u16, [0u8, 0, 0, 0]),
        ] {
            if cancel.is_cancelled() {
                return Err(PortError::CancelledBySupervisor);
            }
            let Ok(socket) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)) else {
                continue;
            };
            bound = true;
            if group != [0u8; 4] {
                let _ = socket.join_multicast_v4(&Ipv4Addr::from(group), &Ipv4Addr::UNSPECIFIED);
            }
            let _ = socket.set_read_timeout(Some(Duration::from_millis(250)));
            let mut payload = [0u8; 2_048];
            while Instant::now() < deadline {
                if cancel.is_cancelled() {
                    return Err(PortError::CancelledBySupervisor);
                }
                if let Ok((read, _)) = socket.recv_from(&mut payload) {
                    if read > 0 {
                        raw.extend_from_slice(&payload[..read]);
                        return Ok(Self::observed(1, DataQuality::Valid, &raw));
                    }
                }
            }
        }
        if !bound {
            return Ok(Self::unavailable(29));
        }
        // No passive announcement observed is UNKNOWN, never "not exposed".
        Ok(Self::observed(2, DataQuality::Unknown, &raw))
    }

    fn probe_r24(
        &self,
        scope: &NetworkScope,
        target: &NetworkTarget,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if !Self::target_in_scope(scope, target) {
            return Err(Self::scope_error());
        }
        let (program, args) = match self.target_os {
            TargetOs::MacOs => ("system_profiler", vec!["SPAirPortDataType"]),
            TargetOs::Windows => ("netsh", vec!["wlan", "show", "interfaces"]),
            TargetOs::Other => return Ok(Self::unavailable(1)),
        };
        let Some(output) = run_probe(program, &args, budget, cancel)? else {
            return Ok(Self::unavailable(2));
        };
        if output.status_code != Some(0) || output.stdout.is_empty() {
            return Ok(Self::unavailable(3));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let code = if text.contains("WPA3") || text.contains("WPA2") {
            1
        } else if text.contains("WEP") || text.contains("WPA") {
            2
        } else if text.contains("None") || text.contains("Open") || text.contains("Ouvert") {
            3
        } else {
            2
        };
        Ok(Self::observed(code, DataQuality::Partial, &output.stdout))
    }

    fn smb2_output(
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
        signing_only: bool,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if signing_only {
            return match smb2::probe(target, Duration::from_millis(1_500))? {
                smb2::SmbProbe::Smb2(negotiate) => {
                    raw.extend_from_slice(&negotiate.raw);
                    let code = if negotiate.signing_required { 1 } else { 2 };
                    Ok(Self::observed(code, DataQuality::Valid, &negotiate.raw))
                }
                smb2::SmbProbe::Smb1 => Ok(Self::unavailable(SMB1_ONLY)),
                smb2::SmbProbe::NotSmb => Ok(Self::unavailable(13)),
            };
        }
        match smb2::probe_null_session(target, Duration::from_millis(2_000))? {
            smb2::NullSessionOutcome::Allowed(bytes) => {
                raw.extend_from_slice(&bytes);
                Ok(Self::observed(1, DataQuality::Valid, &bytes))
            }
            smb2::NullSessionOutcome::Refused(bytes) => {
                raw.extend_from_slice(&bytes);
                Ok(Self::observed(2, DataQuality::Valid, &bytes))
            }
            smb2::NullSessionOutcome::Smb1(bytes) => {
                raw.extend_from_slice(&bytes);
                Ok(Self::unavailable(SMB1_ONLY))
            }
            smb2::NullSessionOutcome::NoProof(bytes) => {
                raw.extend_from_slice(&bytes);
                Ok(Self::raw_output(1, &bytes))
            }
        }
    }

    fn db_output(
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        match db_handshake::probe(target, Duration::from_millis(1_500)) {
            Ok(handshake) => {
                raw.extend_from_slice(&handshake.raw);
                Ok(Self::raw_output(1, &handshake.raw))
            }
            Err(PortError::CapabilityUnavailable(code)) => Ok(Self::unavailable(code)),
            Err(error) => Err(error),
        }
    }

    fn rtsp_output(
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if target.protocol != ServiceProtocol::Tcp || target.port != Some(554) {
            return Ok(Self::unavailable(13));
        }
        let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), 554));
        let Ok(mut stream) = TcpStream::connect_timeout(&address, Duration::from_millis(1_500))
        else {
            return Ok(Self::unavailable(13));
        };
        let _ = stream.set_read_timeout(Some(Duration::from_millis(1_500)));
        let host = target
            .hostname
            .clone()
            .unwrap_or_else(|| Ipv4Addr::from(target.ipv4).to_string());
        if !Self::is_safe_hostname(&host) {
            return Ok(Self::unavailable(13));
        }
        let request = format!("OPTIONS rtsp://{host}/ RTSP/1.0\r\nCSeq: 1\r\n\r\n");
        if stream.write_all(request.as_bytes()).is_err() {
            return Ok(Self::unavailable(13));
        }
        let mut buffer = [0u8; 4_096];
        match stream.read(&mut buffer) {
            Ok(read) if read > 0 && is_rtsp_response(&String::from_utf8_lossy(&buffer[..read])) => {
                raw.extend_from_slice(&buffer[..read]);
                Ok(Self::raw_output(1, &buffer[..read]))
            }
            Ok(read) => {
                raw.extend_from_slice(&buffer[..read]);
                Ok(Self::raw_output(2, &buffer[..read]))
            }
            Err(_) => Ok(Self::unavailable(13)),
        }
    }

    fn nfs_output(
        &self,
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if self.target_os == TargetOs::Windows {
            return Ok(Self::unavailable(28));
        }
        if target.port != Some(2049) {
            return Ok(Self::unavailable(13));
        }
        let address = Ipv4Addr::from(target.ipv4).to_string();
        let Some(output) = run_probe(
            "showmount",
            &["-e", &address],
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )?
        else {
            return Ok(Self::unavailable(13));
        };
        raw.extend_from_slice(&output.stdout);
        if output.status_code != Some(0) {
            return Ok(Self::unavailable(13));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        if !has_nfs_export(&text) {
            return Ok(Self::raw_output(2, &output.stdout));
        }
        Ok(Self::raw_output(1, &output.stdout))
    }

    /// Bounded Windows `SslStream` TLS probe. Placeholders are replaced with typed values.
    const TLS_WINDOWS_SCRIPT: &str = r#"$ErrorActionPreference='Stop'
$target='__TARGET__'
$port=__PORT__
$hostName='__HOST__'
function Invoke-AakTlsProbe($protocols) {
  $client = New-Object System.Net.Sockets.TcpClient
  $ssl = $null
  try {
    $client.Connect($target, $port)
    $stream = $client.GetStream()
    $script:policyErrors = [System.Net.Security.SslPolicyErrors]::None
    $callback = [System.Net.Security.RemoteCertificateValidationCallback]{
      param($sender, $certificate, $chain, $errors)
      $script:policyErrors = $errors
      return $true
    }
    $ssl = New-Object System.Net.Security.SslStream($stream, $false, $callback)
    if ($protocols -eq $null) {
      $ssl.AuthenticateAsClient($hostName)
    } else {
      $ssl.AuthenticateAsClient($hostName, $null, $protocols, $false)
    }
    $cert = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($ssl.RemoteCertificate)
    $now = [DateTime]::UtcNow
    return [ordered]@{
      protocol = $ssl.SslProtocol.ToString()
      cipher = $ssl.CipherAlgorithm.ToString()
      hash = $ssl.HashAlgorithm.ToString()
      expired = ($cert.NotAfter.ToUniversalTime() -lt $now)
      notYetValid = ($cert.NotBefore.ToUniversalTime() -gt $now)
      nameMismatch = (($script:policyErrors -band [System.Net.Security.SslPolicyErrors]::RemoteCertificateNameMismatch) -ne 0)
      chainErrors = (($script:policyErrors -band [System.Net.Security.SslPolicyErrors]::RemoteCertificateChainErrors) -ne 0)
      subject = $cert.Subject
      issuer = $cert.Issuer
      notBefore = $cert.NotBefore.ToUniversalTime().ToString('o')
      notAfter = $cert.NotAfter.ToUniversalTime().ToString('o')
    }
  } catch {
    return $null
  } finally {
    if ($ssl -ne $null) { $ssl.Dispose() }
    $client.Close()
  }
}
$result = Invoke-AakTlsProbe $null
if ($result -eq $null) {
  $result = Invoke-AakTlsProbe ([System.Security.Authentication.SslProtocols]::Tls -bor [System.Security.Authentication.SslProtocols]::Tls11)
}
if ($result -eq $null) {
  '{"error":"TLS_PROBE_FAILED"}'
  exit 1
}
$result | ConvertTo-Json -Compress
"#;

    fn tls_output(
        &self,
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if self.target_os == TargetOs::Windows {
            return self.tls_output_windows(target, raw);
        }
        let Some(port) = target.port else {
            return Ok(Self::unavailable(13));
        };
        let host = target
            .hostname
            .clone()
            .filter(|value| Self::is_safe_hostname(value))
            .unwrap_or_else(|| Ipv4Addr::from(target.ipv4).to_string());
        let connect = format!("{}:{port}", Ipv4Addr::from(target.ipv4));
        let Some(output) = run_probe(
            "openssl",
            &[
                "s_client",
                "-connect",
                &connect,
                "-servername",
                &host,
                "-brief",
            ],
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )?
        else {
            return Ok(Self::unavailable(13));
        };
        if output.status_code != Some(0) {
            return Ok(Self::unavailable(17));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let Some(observation) = parsers::parse_openssl_tls_brief(&text) else {
            return Ok(Self::unavailable(17));
        };
        let (quality, code) = parsers::classify_tls(&observation);
        raw.extend_from_slice(&output.stdout);
        Ok(Self::observed(code, quality, &output.stdout))
    }

    fn tls_output_windows(
        &self,
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let Some(port) = target.port else {
            return Ok(Self::unavailable(13));
        };
        let host = target
            .hostname
            .clone()
            .filter(|value| Self::is_safe_hostname(value))
            .unwrap_or_else(|| Ipv4Addr::from(target.ipv4).to_string());
        let script = Self::TLS_WINDOWS_SCRIPT
            .replace("__TARGET__", &Ipv4Addr::from(target.ipv4).to_string())
            .replace("__PORT__", &port.to_string())
            .replace("__HOST__", &host);
        let Some(output) = run_probe(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-Command", script.as_str()],
            NETWORK_PROBE_BUDGET,
            &CancelToken::default(),
        )?
        else {
            return Ok(Self::unavailable(17));
        };
        if output.status_code != Some(0) {
            return Ok(Self::unavailable(17));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let Some(observation) = parsers::parse_windows_tls_json(&text) else {
            return Ok(Self::unavailable(17));
        };
        let (quality, code) = parsers::classify_tls(&observation);
        raw.extend_from_slice(&output.stdout);
        Ok(Self::observed(code, quality, &output.stdout))
    }

    /// Real observation that is not yet qualified: `ImplementedUntested`, explicit quality.
    fn observed(code: u32, quality: DataQuality, raw: &[u8]) -> BoundedCollectorOutput {
        BoundedCollectorOutput {
            evidence_ref: EvidenceRef {
                sha256: [0u8; 32],
                revision: 0,
                len_kb: u16::try_from(raw.len().saturating_add(1023) / 1024).unwrap_or(u16::MAX),
                origin_tag: OriginTag::Real,
                kind: aak_ports::ArtifactKind::NetworkEvidence,
            },
            support: CapabilitySupport::ImplementedUntested,
            quality,
            origin: EvidenceOrigin::Real,
            observation_code: code,
        }
    }

    /// `R10`: TCP 9100 banner/connect plus public web administration, never prints a document.
    fn printer_output(
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        match target.port {
            Some(9100) => {
                let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), 9100));
                let Ok(mut stream) =
                    TcpStream::connect_timeout(&address, Duration::from_millis(1_500))
                else {
                    return Ok(Self::observed(3, DataQuality::Valid, &[]));
                };
                let _ = stream.set_read_timeout(Some(Duration::from_millis(1_500)));
                let mut buffer = [0u8; 256];
                Ok(match stream.read(&mut buffer) {
                    Ok(read) if read > 0 => {
                        raw.extend_from_slice(&buffer[..read]);
                        Self::observed(1, DataQuality::Valid, &buffer[..read])
                    }
                    Ok(_) | Err(_) => Self::observed(2, DataQuality::Partial, &[]),
                })
            }
            Some(80 | 443) => Self::http_output(target, raw),
            _ => Ok(Self::unavailable(13)),
        }
    }

    /// `R14`: strictly passive SSDP announcement observation. Emits zero packets.
    fn passive_ssdp(
        &self,
        target: &NetworkTarget,
        budget: ExecutionBudget,
        cancel: &CancelToken,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if cancel.is_cancelled() {
            return Err(PortError::CancelledBySupervisor);
        }
        if budget.timeout_ms == 0 {
            return Err(PortError::BudgetExceeded);
        }
        let group = Ipv4Addr::new(239, 255, 255, 250);
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 1900))
            .or_else(|_| UdpSocket::bind((group, 1900)))
            .map_err(|_| PortError::CapabilityUnavailable(20))?;
        let _ = socket.join_multicast_v4(&group, &Ipv4Addr::UNSPECIFIED);
        let _ = socket.set_read_timeout(Some(Duration::from_millis(250)));
        let deadline =
            Instant::now() + Duration::from_millis(u64::from(budget.timeout_ms.min(3_000)));
        let mut payload = [0u8; 2_048];
        while Instant::now() < deadline {
            if cancel.is_cancelled() {
                return Err(PortError::CancelledBySupervisor);
            }
            if let Ok((read, source)) = socket.recv_from(&mut payload) {
                if read > 0
                    && source.ip() == Ipv4Addr::from(target.ipv4)
                    && is_ssdp_datagram(&payload[..read])
                {
                    raw.extend_from_slice(&payload[..read]);
                    return Ok(Self::observed(1, DataQuality::Valid, &payload[..read]));
                }
            }
        }
        // An unobserved announcement is `UNKNOWN`, never `not_exposed`.
        Ok(Self::observed(2, DataQuality::Unknown, &[]))
    }

    /// `R18`: probable device family from one observed port, low confidence only.
    fn classify_device_output(target: &NetworkTarget) -> BoundedCollectorOutput {
        let Some(port) = target.port else {
            return Self::observed(0, DataQuality::Unknown, &[]);
        };
        let family = classify_port(port);
        if family == 0 {
            return Self::observed(0, DataQuality::Unknown, &[]);
        }
        Self::observed(u32::from(family), DataQuality::Partial, &port.to_be_bytes())
    }

    /// `R19`: observed versus declared inventory. No declared-inventory port exists yet.
    fn inventory_relation_output() -> BoundedCollectorOutput {
        Self::observed(1, DataQuality::Unknown, &[])
    }

    fn approval_matches(
        scope: &NetworkScope,
        target: &NetworkTarget,
        approval: &NetworkProbeApproval,
    ) -> bool {
        approval.approval_id != 0
            && approval.scope_version == scope.scope_version
            && approval.target_ipv4 == target.ipv4
    }

    /// Sends one bounded UDP query and returns the first response from `target`.
    fn udp_query_from_target(
        packet: &[u8],
        destination: SocketAddr,
        target: &NetworkTarget,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> Result<Option<Vec<u8>>, PortError> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
            .map_err(|_| PortError::CapabilityUnavailable(21))?;
        let _ = socket.set_read_timeout(Some(Duration::from_millis(250)));
        socket
            .send_to(packet, destination)
            .map_err(|_| PortError::CapabilityUnavailable(21))?;
        let deadline = Instant::now() + timeout;
        let mut payload = [0u8; 1_024];
        while Instant::now() < deadline {
            if cancel.is_cancelled() {
                return Err(PortError::CancelledBySupervisor);
            }
            if let Ok((read, source)) = socket.recv_from(&mut payload) {
                if source.ip() == Ipv4Addr::from(target.ipv4) {
                    return Ok(Some(payload[..read].to_vec()));
                }
            }
        }
        Ok(None)
    }

    /// `R20`: one random-name LLMNR query; never answers, never poisons.
    fn identity_probe(
        target: &NetworkTarget,
        scope: &NetworkScope,
        approval: Option<&NetworkProbeApproval>,
        budget: ExecutionBudget,
        cancel: &CancelToken,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let Some(approval) = approval else {
            return Ok(Self::unavailable(19));
        };
        if !approval.allow_identity_probe || !Self::approval_matches(scope, target, approval) {
            return Ok(Self::unavailable(19));
        }
        if cancel.is_cancelled() {
            return Err(PortError::CancelledBySupervisor);
        }
        if budget.timeout_ms == 0 {
            return Err(PortError::BudgetExceeded);
        }
        let id = random_query_id();
        let timeout = Duration::from_millis(u64::from(budget.timeout_ms.min(2_000)));
        let llmnr_name = format!("aak-{id:08x}");
        let mdns_name = format!("aak-{id:08x}.local");
        let nbt_name = format!("AAK{id:08X}");
        let Some(llmnr) = build_dns_query(id, &llmnr_name) else {
            return Ok(Self::unavailable(19));
        };
        let Some(mdns) = build_dns_query(id, &mdns_name) else {
            return Ok(Self::unavailable(19));
        };
        let Some(nbt) = build_nbt_ns_query(id, &nbt_name) else {
            return Ok(Self::unavailable(19));
        };
        let deadline = Instant::now() + timeout;
        for (packet, destination) in [
            (
                llmnr,
                SocketAddr::from((Ipv4Addr::new(224, 0, 0, 252), 5355)),
            ),
            (
                mdns,
                SocketAddr::from((Ipv4Addr::new(224, 0, 0, 251), 5353)),
            ),
            (
                nbt,
                SocketAddr::from((Ipv4Addr::new(255, 255, 255, 255), 137)),
            ),
        ] {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            if let Some(payload) =
                Self::udp_query_from_target(&packet, destination, target, remaining, cancel)?
            {
                raw.extend_from_slice(&payload);
                return Ok(Self::observed(1, DataQuality::Valid, &payload));
            }
        }
        Ok(Self::observed(2, DataQuality::Unknown, &[]))
    }

    /// `R21`: one bounded DNS test query; `UNKNOWN` without a validated referential.
    fn resolver_probe(
        target: &NetworkTarget,
        scope: &NetworkScope,
        approval: Option<&NetworkProbeApproval>,
        budget: ExecutionBudget,
        cancel: &CancelToken,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let Some(approval) = approval else {
            return Ok(Self::unavailable(19));
        };
        if !approval.allow_resolver_probe || !Self::approval_matches(scope, target, approval) {
            return Ok(Self::unavailable(19));
        }
        if target.protocol != ServiceProtocol::Udp || target.port != Some(53) {
            return Ok(Self::unavailable(13));
        }
        if cancel.is_cancelled() {
            return Err(PortError::CancelledBySupervisor);
        }
        if budget.timeout_ms == 0 {
            return Err(PortError::BudgetExceeded);
        }
        let id = random_query_id();
        let name = format!("aak-{id:08x}.invalid");
        let Some(query) = build_dns_query(id, &name) else {
            return Ok(Self::unavailable(19));
        };
        let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), 53));
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
            .map_err(|_| PortError::CapabilityUnavailable(22))?;
        let _ = socket.set_read_timeout(Some(Duration::from_millis(500)));
        let _ = socket.send_to(&query, address);
        let mut payload = [0u8; 1_024];
        if let Ok((read, _)) = socket.recv_from(&mut payload) {
            if dns_answer_count(&payload[..read]).is_some() {
                // A responder exists, but no validated referential allows a verdict.
                raw.extend_from_slice(&payload[..read]);
                return Ok(Self::observed(3, DataQuality::Unknown, &payload[..read]));
            }
        }
        Ok(Self::observed(4, DataQuality::Unknown, &[]))
    }

    /// `R22`: one bounded source-to-target reachability test; no segmentation policy exists.
    fn segmentation_probe(
        target: &NetworkTarget,
        scope: &NetworkScope,
        approval: Option<&NetworkProbeApproval>,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let Some(approval) = approval else {
            return Ok(Self::unavailable(19));
        };
        if !approval.allow_segmentation_probe || !Self::approval_matches(scope, target, approval) {
            return Ok(Self::unavailable(19));
        }
        if cancel.is_cancelled() {
            return Err(PortError::CancelledBySupervisor);
        }
        if budget.timeout_ms == 0 {
            return Err(PortError::BudgetExceeded);
        }
        let port = target.port.unwrap_or(445);
        let address = SocketAddr::from((Ipv4Addr::from(target.ipv4), port));
        let reachable = TcpStream::connect_timeout(&address, Duration::from_millis(1_500)).is_ok();
        if reachable {
            Ok(Self::observed(1, DataQuality::Unknown, &port.to_be_bytes()))
        } else {
            Ok(Self::observed(2, DataQuality::Unknown, &[]))
        }
    }

    fn control_port(control: NetControlId) -> Option<u16> {
        match control.index() {
            3 => Some(3389), // R04 RDP
            4 => Some(23),   // R05 Telnet
            5 => Some(21),   // R06 FTP
            6 => Some(5900), // R07 VNC
            7 => Some(161),  // R08 SNMP
            11 => Some(22),  // R12 SSH configuration
            15 => Some(0),   // R16 service version: port supplied by target
            _ => None,
        }
    }

    fn tcp_output(
        target: &NetworkTarget,
        raw: &mut Vec<u8>,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let Some((code, payload)) = Self::tcp_probe(target) else {
            return Ok(Self::unavailable(13));
        };
        raw.extend_from_slice(&payload);
        Ok(BoundedCollectorOutput {
            evidence_ref: EvidenceRef {
                sha256: [0u8; 32],
                revision: 0,
                len_kb: u16::try_from(payload.len().saturating_add(1023) / 1024)
                    .unwrap_or(u16::MAX),
                origin_tag: OriginTag::Real,
                kind: aak_ports::ArtifactKind::NetworkEvidence,
            },
            support: CapabilitySupport::AvailableVerified,
            quality: DataQuality::Partial,
            origin: EvidenceOrigin::Real,
            observation_code: u32::from(code),
        })
    }

    fn ping_targets(
        &self,
        scope: &NetworkScope,
        targets: &[NetworkTarget],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        if targets.is_empty()
            || targets
                .iter()
                .any(|target| !Self::target_in_scope(scope, target))
        {
            return Err(Self::scope_error());
        }
        let mut reachable = false;
        for target in targets {
            if cancel.is_cancelled() {
                return Err(PortError::CancelledBySupervisor);
            }
            let address = Ipv4Addr::from(target.ipv4).to_string();
            let (program, args) = match self.target_os {
                TargetOs::MacOs => ("ping", vec!["-c", "1", "-W", "1000", address.as_str()]),
                TargetOs::Windows => ("ping", vec!["-n", "1", "-w", "1000", address.as_str()]),
                TargetOs::Other => return Ok(Self::unavailable(1)),
            };
            if let Some(output) = run_probe(program, &args, budget, cancel)? {
                if output.status_code == Some(0) {
                    reachable = true;
                }
            }
        }
        Ok(BoundedCollectorOutput {
            evidence_ref: EvidenceRef {
                sha256: [0u8; 32],
                revision: 0,
                len_kb: 0,
                origin_tag: OriginTag::Real,
                kind: aak_ports::ArtifactKind::NetworkEvidence,
            },
            support: CapabilitySupport::AvailableVerified,
            quality: DataQuality::Partial,
            origin: EvidenceOrigin::Real,
            observation_code: u32::from(reachable),
        })
    }
}

mod parsers;
mod ports;

pub use parsers::*;

#[cfg(test)]
mod tests;
