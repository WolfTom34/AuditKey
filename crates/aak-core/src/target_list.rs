//! Declared and observed-confirmed network targets (`NET-02` input contract).
//!
//! A target enters the mission perimeter only through an explicit operator act: importing a
//! validated TOML list, or confirming an observed neighbour. Observation alone never includes a
//! target, and no address is ever derived from the host.

use aak_ports::{parse_mac_address, sha256_digest, DatabaseProtocol, Ipv4Cidr};
use serde::Deserialize;

/// Maximum number of targets accepted in one list.
pub const MAX_TARGETS: usize = 128;
/// Current target list schema version.
pub const TARGET_LIST_VERSION: u16 = 1;
/// Maximum accepted size of one imported target file (256 KiB).
pub const MAX_TARGET_FILE_BYTES: usize = 256 * 1024;

/// Origin of one target entry.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TargetSource {
    /// Declared by the operator through an imported TOML list.
    #[default]
    Declared = 1,
    /// Observed on the network and explicitly confirmed by the auditor.
    ObservedConfirmed = 2,
}

/// Expected operating system of a target, when declared.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ExpectedOs {
    /// Not declared.
    #[default]
    Unknown = 0,
    /// macOS expected.
    MacOs = 1,
    /// Windows expected.
    Windows = 2,
}

/// Declared network service, used to select the controls that apply.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum ServiceKind {
    /// SMB file service (`R01`).
    Smb = 1,
    /// SSH (`R08`, `R12`).
    Ssh = 2,
    /// Remote desktop (`R04`).
    Rdp = 3,
    /// Telnet (`R05`).
    Telnet = 4,
    /// FTP (`R06`).
    Ftp = 5,
    /// VNC (`R07`).
    Vnc = 6,
    /// RTSP (`R09`).
    Rtsp = 7,
    /// NFS (`R11`).
    Nfs = 8,
    /// Raw printing (`R10`).
    Printing = 9,
    /// Plain HTTP (`R15`, `R16`).
    Http = 10,
    /// TLS (`R13`, `R15`, `R16`).
    Https = 11,
    /// Declared database service (`R03`, `OD-27`).
    Database = 12,
    /// SNMP (`R08`), UDP/161.
    Snmp = 13,
}

impl ServiceKind {
    /// Parses the closed TOML vocabulary.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "smb" => Some(Self::Smb),
            "ssh" => Some(Self::Ssh),
            "rdp" => Some(Self::Rdp),
            "telnet" => Some(Self::Telnet),
            "ftp" => Some(Self::Ftp),
            "vnc" => Some(Self::Vnc),
            "rtsp" => Some(Self::Rtsp),
            "nfs" => Some(Self::Nfs),
            "printing" => Some(Self::Printing),
            "http" => Some(Self::Http),
            "https" => Some(Self::Https),
            "database" => Some(Self::Database),
            "snmp" => Some(Self::Snmp),
            _ => None,
        }
    }

    /// Rebuilds a service from a persisted code.
    #[must_use]
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::Smb),
            2 => Some(Self::Ssh),
            3 => Some(Self::Rdp),
            4 => Some(Self::Telnet),
            5 => Some(Self::Ftp),
            6 => Some(Self::Vnc),
            7 => Some(Self::Rtsp),
            8 => Some(Self::Nfs),
            9 => Some(Self::Printing),
            10 => Some(Self::Http),
            11 => Some(Self::Https),
            12 => Some(Self::Database),
            13 => Some(Self::Snmp),
            _ => None,
        }
    }
}

/// One explicitly included network target.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TargetEntry {
    /// Operator-visible label (1..=64 characters).
    pub label: String,
    /// IPv4 address bytes.
    pub ipv4: [u8; 4],
    /// Optional link-layer address.
    pub mac: Option<[u8; 6]>,
    /// Optional declared service ports (`1..=65535`, unique, sorted).
    pub ports: Vec<u16>,
    /// Declared database protocol for `R03`.
    pub database_protocol: Option<DatabaseProtocol>,
    /// Declared services (`None` = no declaration, fixed catalogue ports apply).
    pub services: Vec<ServiceKind>,
    /// Optional expected OS.
    pub expected_os: ExpectedOs,
    /// How this entry entered the perimeter.
    pub source: TargetSource,
}

/// Bounded, validated list of network targets.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct TargetList {
    entries: Vec<TargetEntry>,
}

/// Validation failures of an imported target list.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TargetListError {
    /// Unsupported schema version.
    InvalidVersion(u16),
    /// The list declares no asset.
    Empty,
    /// The list exceeds [`MAX_TARGETS`].
    TooManyEntries(usize),
    /// Label is empty, longer than 64 bytes, or contains a control character.
    InvalidLabel(usize),
    /// IPv4 address is not a valid dotted quad.
    InvalidIpv4(usize),
    /// The same IPv4 appears more than once.
    DuplicateIpv4(usize),
    /// A declared MAC address is malformed.
    InvalidMac(usize),
    /// A declared port is outside `1..=65535`.
    InvalidPort(usize),
    /// A declared expected OS is not `MACOS`, `WINDOWS`, or `UNKNOWN`.
    InvalidExpectedOs(usize),
    /// A declared service is not in the closed vocabulary.
    InvalidService(usize),
    /// A declared database protocol is missing, unknown, or used without `database`.
    InvalidDatabaseProtocol(usize),
    /// The target is outside every declared CIDR.
    OutOfScope(usize),
    /// The mission declares no authorized CIDR, so no target can be validated.
    NoDeclaredScope,
}

impl TargetListError {
    /// Stable code used by the UI and the logs.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidVersion(_) => "TARGET_LIST_INVALID_VERSION",
            Self::Empty => "TARGET_LIST_EMPTY",
            Self::TooManyEntries(_) => "TARGET_LIST_TOO_MANY",
            Self::InvalidLabel(_) => "TARGET_LIST_INVALID_LABEL",
            Self::InvalidIpv4(_) => "TARGET_LIST_INVALID_IPV4",
            Self::DuplicateIpv4(_) => "TARGET_LIST_DUPLICATE_IPV4",
            Self::InvalidMac(_) => "TARGET_LIST_INVALID_MAC",
            Self::InvalidPort(_) => "TARGET_LIST_INVALID_PORT",
            Self::InvalidExpectedOs(_) => "TARGET_LIST_INVALID_EXPECTED_OS",
            Self::InvalidService(_) => "TARGET_LIST_INVALID_SERVICE",
            Self::InvalidDatabaseProtocol(_) => "TARGET_LIST_INVALID_DATABASE_PROTOCOL",
            Self::OutOfScope(_) => "TARGET_LIST_OUT_OF_SCOPE",
            Self::NoDeclaredScope => "TARGET_LIST_NO_DECLARED_SCOPE",
        }
    }

    /// Zero-based asset index, when the failure is attached to one entry.
    #[must_use]
    pub const fn entry_index(&self) -> Option<usize> {
        match self {
            Self::InvalidLabel(index)
            | Self::InvalidIpv4(index)
            | Self::DuplicateIpv4(index)
            | Self::InvalidMac(index)
            | Self::InvalidPort(index)
            | Self::InvalidExpectedOs(index)
            | Self::InvalidService(index)
            | Self::InvalidDatabaseProtocol(index)
            | Self::OutOfScope(index) => Some(*index),
            Self::InvalidVersion(_)
            | Self::Empty
            | Self::TooManyEntries(_)
            | Self::NoDeclaredScope => None,
        }
    }
}

#[derive(Deserialize)]
struct TargetFile {
    version: u16,
    #[serde(default)]
    asset: Vec<AssetFile>,
}

#[derive(Deserialize)]
struct AssetFile {
    label: String,
    ipv4: String,
    #[serde(default)]
    mac: Option<String>,
    #[serde(default)]
    ports: Vec<u32>,
    #[serde(default)]
    expected_os: Option<String>,
    #[serde(default)]
    services: Vec<String>,
    #[serde(default)]
    database_protocol: Option<String>,
}

/// Parses and validates a declared target list against the authorized CIDRs.
///
/// Every entry must fall inside at least one declared CIDR. Invalid input is refused with the
/// failing asset index; nothing is repaired or defaulted.
///
/// # Errors
/// Returns [`TargetListError`] describing the first invalid entry.
pub fn parse_target_list(text: &str, cidrs: &[Ipv4Cidr]) -> Result<TargetList, TargetListError> {
    if cidrs.is_empty() {
        return Err(TargetListError::NoDeclaredScope);
    }
    let file: TargetFile = toml::from_str(text).map_err(|_| TargetListError::InvalidVersion(0))?;
    if file.version != TARGET_LIST_VERSION {
        return Err(TargetListError::InvalidVersion(file.version));
    }
    if file.asset.is_empty() {
        return Err(TargetListError::Empty);
    }
    if file.asset.len() > MAX_TARGETS {
        return Err(TargetListError::TooManyEntries(file.asset.len()));
    }

    let mut entries: Vec<TargetEntry> = Vec::with_capacity(file.asset.len());
    for (index, asset) in file.asset.iter().enumerate() {
        let label = asset.label.trim().to_string();
        if label.is_empty() || label.len() > 64 || label.chars().any(char::is_control) {
            return Err(TargetListError::InvalidLabel(index));
        }
        let Ok(ipv4) = asset.ipv4.parse::<std::net::Ipv4Addr>() else {
            return Err(TargetListError::InvalidIpv4(index));
        };
        let octets = ipv4.octets();
        if entries.iter().any(|entry| entry.ipv4 == octets) {
            return Err(TargetListError::DuplicateIpv4(index));
        }
        let mac = match asset.mac.as_deref() {
            None => None,
            Some(value) if value.trim().is_empty() => None,
            Some(value) => {
                Some(parse_mac_address(value.trim()).ok_or(TargetListError::InvalidMac(index))?)
            }
        };
        let mut ports = Vec::with_capacity(asset.ports.len());
        for port in &asset.ports {
            let Ok(port) = u16::try_from(*port) else {
                return Err(TargetListError::InvalidPort(index));
            };
            if port == 0 {
                return Err(TargetListError::InvalidPort(index));
            }
            ports.push(port);
        }
        ports.sort_unstable();
        ports.dedup();
        let expected_os = match asset.expected_os.as_deref() {
            None | Some("") => ExpectedOs::Unknown,
            Some("MACOS") => ExpectedOs::MacOs,
            Some("WINDOWS") => ExpectedOs::Windows,
            Some("UNKNOWN") => ExpectedOs::Unknown,
            Some(_) => return Err(TargetListError::InvalidExpectedOs(index)),
        };
        let mut services: Vec<ServiceKind> = Vec::with_capacity(asset.services.len());
        for service in &asset.services {
            let kind = ServiceKind::parse(service).ok_or(TargetListError::InvalidService(index))?;
            if !services.contains(&kind) {
                services.push(kind);
            }
        }
        services.sort_unstable();
        let database_protocol = match asset.database_protocol.as_deref() {
            None | Some("") => None,
            Some(value) => Some(
                DatabaseProtocol::parse(value)
                    .ok_or(TargetListError::InvalidDatabaseProtocol(index))?,
            ),
        };
        let has_database = services.contains(&ServiceKind::Database);
        if has_database != database_protocol.is_some() {
            return Err(TargetListError::InvalidDatabaseProtocol(index));
        }
        if !cidrs.iter().any(|cidr| cidr.contains(octets)) {
            return Err(TargetListError::OutOfScope(index));
        }
        entries.push(TargetEntry {
            label,
            ipv4: octets,
            mac,
            ports,
            services,
            database_protocol,
            expected_os,
            source: TargetSource::Declared,
        });
    }
    Ok(TargetList { entries })
}

/// Neighbour observed on the network, before any inclusion decision.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ObservedPeer {
    /// Observed IPv4 address.
    pub ipv4: [u8; 4],
    /// Observed link-layer address.
    pub mac: [u8; 6],
    /// Whether the auditor explicitly confirmed this peer.
    pub confirmed: bool,
}

/// `R19` relation between the declared perimeter and what was observed.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetObservationStatus {
    /// Declared and observed with the same MAC.
    Confirmed = 1,
    /// Declared and observed with a different MAC; explicit resolution required.
    Conflict = 2,
    /// Declared but not observed; absence of observation is not absence.
    ToQualify = 3,
    /// Observed and explicitly confirmed by the auditor without being declared.
    ObservedConfirmed = 4,
    /// Observed but not confirmed; never included in the perimeter.
    ToIdentify = 5,
    /// Explicitly excluded by the auditor; no control is executed against it.
    Excluded = 6,
}

/// One `R19` comparison row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TargetObservation {
    /// Compared IPv4 address.
    pub ipv4: [u8; 4],
    /// Observed MAC, when the peer was seen.
    pub mac: Option<[u8; 6]>,
    /// Relation to the declared perimeter.
    pub status: TargetObservationStatus,
}

/// Compares the declared targets with the observed neighbours (`R19`).
///
/// The result is sorted by IPv4 and never includes an unconfirmed observation in the perimeter.
#[must_use]
pub fn classify_targets(
    declared: &TargetList,
    observed: &[ObservedPeer],
    excluded: &[[u8; 4]],
) -> Vec<TargetObservation> {
    let mut rows: Vec<TargetObservation> = Vec::with_capacity(declared.len() + observed.len());
    let is_excluded = |ipv4: [u8; 4]| excluded.contains(&ipv4);
    for entry in declared.entries() {
        match observed.iter().find(|peer| peer.ipv4 == entry.ipv4) {
            Some(peer) if entry.mac == Some(peer.mac) => {
                let status = if entry.source == TargetSource::ObservedConfirmed {
                    TargetObservationStatus::ObservedConfirmed
                } else {
                    TargetObservationStatus::Confirmed
                };
                rows.push(TargetObservation {
                    ipv4: entry.ipv4,
                    mac: Some(peer.mac),
                    status,
                });
            }
            // An observed address without a declared MAC does not prove the identity.
            Some(peer) if entry.mac.is_none() => rows.push(TargetObservation {
                ipv4: entry.ipv4,
                mac: Some(peer.mac),
                status: TargetObservationStatus::ToQualify,
            }),
            Some(peer) => rows.push(TargetObservation {
                ipv4: entry.ipv4,
                mac: Some(peer.mac),
                status: TargetObservationStatus::Conflict,
            }),
            None => rows.push(TargetObservation {
                ipv4: entry.ipv4,
                mac: None,
                status: TargetObservationStatus::ToQualify,
            }),
        }
    }
    for peer in observed {
        if declared.contains(peer.ipv4) {
            continue;
        }
        rows.push(TargetObservation {
            ipv4: peer.ipv4,
            mac: Some(peer.mac),
            status: if peer.confirmed {
                TargetObservationStatus::ObservedConfirmed
            } else {
                TargetObservationStatus::ToIdentify
            },
        });
    }
    for row in &mut rows {
        if is_excluded(row.ipv4) {
            row.status = TargetObservationStatus::Excluded;
        }
    }
    rows.sort_by_key(|row| row.ipv4);
    rows
}

impl TargetList {
    /// Returns the entry for `ipv4`, if declared.
    #[must_use]
    pub fn get(&self, ipv4: [u8; 4]) -> Option<&TargetEntry> {
        self.entries.iter().find(|entry| entry.ipv4 == ipv4)
    }

    /// Rebuilds a validated list from persisted entries.
    ///
    /// # Errors
    /// Returns [`TargetListError`] when the list is empty, exceeds [`MAX_TARGETS`], or repeats
    /// an IPv4 address.
    pub fn from_entries(entries: Vec<TargetEntry>) -> Result<Self, TargetListError> {
        if entries.is_empty() {
            return Err(TargetListError::Empty);
        }
        if entries.len() > MAX_TARGETS {
            return Err(TargetListError::TooManyEntries(entries.len()));
        }
        for (index, entry) in entries.iter().enumerate() {
            if entries
                .iter()
                .take(index)
                .any(|previous| previous.ipv4 == entry.ipv4)
            {
                return Err(TargetListError::DuplicateIpv4(index));
            }
            let has_database = entry.services.contains(&ServiceKind::Database);
            if has_database != entry.database_protocol.is_some() {
                return Err(TargetListError::InvalidDatabaseProtocol(index));
            }
        }
        Ok(Self { entries })
    }

    /// Appends one confirmed target.
    ///
    /// # Errors
    /// Returns [`TargetListError::TooManyEntries`] at the bound and
    /// [`TargetListError::DuplicateIpv4`] when the address is already declared.
    pub fn push(&mut self, entry: TargetEntry) -> Result<(), TargetListError> {
        if self.entries.len() >= MAX_TARGETS {
            return Err(TargetListError::TooManyEntries(self.entries.len() + 1));
        }
        if self.contains(entry.ipv4) {
            return Err(TargetListError::DuplicateIpv4(self.entries.len()));
        }
        self.entries.push(entry);
        Ok(())
    }

    /// Replaces the declared MAC of one target after an explicit conflict resolution.
    ///
    /// # Errors
    /// Returns [`TargetListError::InvalidIpv4`] when the address is not declared.
    pub fn set_mac(&mut self, ipv4: [u8; 4], mac: [u8; 6]) -> Result<(), TargetListError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| entry.ipv4 == ipv4)
            .ok_or(TargetListError::InvalidIpv4(0))?;
        entry.mac = Some(mac);
        Ok(())
    }

    /// Number of entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the list is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Entries in declaration order.
    #[must_use]
    pub fn entries(&self) -> &[TargetEntry] {
        &self.entries
    }

    /// Whether `ipv4` is already included.
    #[must_use]
    pub fn contains(&self, ipv4: [u8; 4]) -> bool {
        self.entries.iter().any(|entry| entry.ipv4 == ipv4)
    }

    /// Canonical digest of the list, independent of declaration order.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        let mut entries: Vec<&TargetEntry> = self.entries.iter().collect();
        entries.sort_by_key(|entry| entry.ipv4);
        let mut material = Vec::with_capacity(32 + entries.len() * 48);
        material.extend_from_slice(b"AAK-TARGET-LIST-V2\n");
        for entry in entries {
            material.extend_from_slice(entry.label.as_bytes());
            material.push(b'|');
            material.extend_from_slice(&entry.ipv4);
            material.push(b'|');
            match entry.mac {
                Some(mac) => material.extend_from_slice(&mac),
                None => material.extend_from_slice(b"--"),
            }
            material.push(b'|');
            for port in &entry.ports {
                material.extend_from_slice(&port.to_be_bytes());
            }
            material.push(b'|');
            for service in &entry.services {
                material.push(*service as u8);
            }
            material.push(b'|');
            material.push(entry.database_protocol.map_or(0, |protocol| protocol as u8));
            material.push(b'|');
            material.push(entry.expected_os as u8);
            material.push(entry.source as u8);
            material.push(b'\n');
        }
        sha256_digest(&material)
    }
}
