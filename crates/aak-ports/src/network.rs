//! Network scope, targets, discovery operations, evidence, and the bounded network port.

use crate::*;

/// Bounded Stage 6 network discovery operations (`NET02` to `NET08`, separate from `R01..R24`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum NetDiscoveryOp {
    /// NET02: Local ARP / neighbor cache read.
    Net02NeighborCache = 2,
    /// NET03: Bounded ARP / ICMP discovery on authorized directly connected subnet.
    Net03SubnetSweep = 3,
    /// NET04: Reverse DNS / local name resolution.
    Net04LocalNameResolution = 4,
    /// NET05: NetBIOS / LLMNR / mDNS resolution.
    Net05MulticastNameQuery = 5,
    /// NET06: Gateway and DHCP lease observation.
    Net06GatewayObservation = 6,
    /// NET07: Strictly passive broadcast/multicast listen (emits zero network packets).
    Net07PassiveBroadcastListen = 7,
    /// NET08: Preliminary service claim / OUI enrichment (does not auto-confirm identity).
    Net08ServiceEnrichment = 8,
}

impl NetDiscoveryOp {
    /// Returns `true` if the discovery operation is strictly passive (`NET07` invariant I04).
    #[must_use]
    pub const fn is_passive(self) -> bool {
        matches!(self, Self::Net07PassiveBroadcastListen)
    }
}

/// Network control identifier (`R01` to `R24`, mapped to bit `0..=23` in `NetworkAssetSoA`).
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct NetControlId(u8);

impl NetControlId {
    /// Creates a validated `NetControlId` for `1..=24` (`R01..R24`).
    #[must_use]
    pub const fn new(one_based: u8) -> Option<Self> {
        if one_based >= 1 && one_based <= 24 {
            Some(Self(one_based - 1))
        } else {
            None
        }
    }

    /// Returns the 0-based index (`0..=23`).
    #[must_use]
    pub const fn index(self) -> u8 {
        self.0
    }

    /// Returns the bitmask (`1u32 << idx`) for this control inside `NetworkAssetSoA`.
    #[must_use]
    pub const fn bit(self) -> u32 {
        1u32 << self.0
    }
}

/// IPv4 CIDR used to bound active network operations.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ipv4Cidr {
    /// Network address bytes.
    pub network: [u8; 4],
    /// Prefix length (`0..=32`).
    pub prefix_len: u8,
}

impl Ipv4Cidr {
    /// Creates a validated CIDR.
    #[must_use]
    pub const fn new(network: [u8; 4], prefix_len: u8) -> Option<Self> {
        if prefix_len <= 32 {
            Some(Self {
                network,
                prefix_len,
            })
        } else {
            None
        }
    }

    /// Parses a canonical IPv4 CIDR (`a.b.c.d/prefix`).
    ///
    /// Non-canonical host bits (for example `192.168.1.5/24`) are refused so that the declared
    /// scope is unambiguous and the persisted value matches what the operator typed.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (address, prefix) = text.trim().split_once('/')?;
        let address: std::net::Ipv4Addr = address.trim().parse().ok()?;
        let prefix_len: u8 = prefix.trim().parse().ok()?;
        if prefix_len > 32 {
            return None;
        }
        let network = address.octets();
        let mask = prefix_mask(prefix_len);
        if u32::from_be_bytes(network) & mask != u32::from_be_bytes(network) {
            return None;
        }
        Some(Self {
            network,
            prefix_len,
        })
    }

    /// Whether the whole CIDR lies inside RFC1918 or IPv4 link-local space.
    ///
    /// The check covers the full address range, not only the network address: a CIDR such as
    /// `10.0.0.0/7` straddles public space and is refused.
    #[must_use]
    pub fn is_private_or_link_local(self) -> bool {
        let mask = prefix_mask(self.prefix_len);
        let start = u32::from_be_bytes(self.network) & mask;
        let end = start | !mask;
        const PRIVATE_BLOCKS: [([u8; 4], u8); 4] = [
            ([10, 0, 0, 0], 8),
            ([172, 16, 0, 0], 12),
            ([192, 168, 0, 0], 16),
            ([169, 254, 0, 0], 16),
        ];
        PRIVATE_BLOCKS.iter().any(|(network, prefix)| {
            let block_mask = prefix_mask(*prefix);
            let block_start = u32::from_be_bytes(*network) & block_mask;
            let block_end = block_start | !block_mask;
            start >= block_start && end <= block_end
        })
    }

    /// Whether `address` belongs to this CIDR.
    #[must_use]
    pub const fn contains(self, address: [u8; 4]) -> bool {
        let mask = if self.prefix_len == 0 {
            0
        } else {
            u32::MAX << (32 - self.prefix_len)
        };
        let network = u32::from_be_bytes(self.network) & mask;
        let candidate = u32::from_be_bytes(address) & mask;
        network == candidate
    }
}

const fn prefix_mask(prefix_len: u8) -> u32 {
    if prefix_len == 0 {
        0
    } else {
        u32::MAX << (32 - prefix_len)
    }
}

/// Authorized network scope for active operations.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NetworkScope {
    /// Interface identifier or name.
    pub interface: String,
    /// Authorized IPv4 CIDRs.
    pub authorized_cidrs: Vec<Ipv4Cidr>,
    /// Scope version.
    pub scope_version: ScopeVersion,
}

impl NetworkScope {
    /// Whether a target address is inside the authorized scope.
    #[must_use]
    pub fn contains(&self, address: [u8; 4]) -> bool {
        self.authorized_cidrs
            .iter()
            .any(|cidr| cidr.contains(address))
    }
}

/// A network control result plus the exact payload to persist as evidence.
///
/// The structured [`BoundedCollectorOutput`] drives the rules layer; `raw` is what must be
/// written on `Clé A` so the observation can be re-read and audited later.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NetworkEvidence {
    /// Structured output consumed by the rules layer.
    pub output: BoundedCollectorOutput,
    /// Raw payload captured by the probe (empty when it produced none).
    pub raw: Vec<u8>,
}

/// Explicit operator approval for the active identity, resolver, and segmentation probes.
///
/// The plain [`NetworkPort::execute_network_control_on`] entry point never emits these probes;
/// only [`NetworkPort::execute_network_control_approved_on`] does, and only for the flag
/// matching the requested control. None of these probes poisons a responder or captures traffic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NetworkProbeApproval {
    /// Unique single-use approval identifier.
    pub approval_id: u64,
    /// Bound mission identifier.
    pub audit_id: AuditId,
    /// Scope version this approval applies to.
    pub scope_version: ScopeVersion,
    /// Exact target IPv4 this approval is bound to.
    pub target_ipv4: [u8; 4],
    /// Allows random-name LLMNR/mDNS queries (`R20`).
    pub allow_identity_probe: bool,
    /// Allows one bounded DNS test query (`R21`).
    pub allow_resolver_probe: bool,
    /// Allows one bounded source-to-target reachability test (`R22`).
    pub allow_segmentation_probe: bool,
}

/// Service protocol for a network target.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ServiceProtocol {
    /// TCP.
    Tcp = 1,
    /// UDP.
    Udp = 2,
}

/// Declared database protocol for `R03` (`OD-27`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DatabaseProtocol {
    /// PostgreSQL.
    Postgres = 1,
    /// MySQL / MariaDB.
    MySql = 2,
    /// Microsoft SQL Server.
    MsSql = 3,
    /// MongoDB.
    MongoDb = 4,
    /// Redis.
    Redis = 5,
    /// Elasticsearch / OpenSearch.
    Elasticsearch = 6,
}

impl DatabaseProtocol {
    /// Parses the closed target vocabulary.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "postgres" | "postgresql" => Some(Self::Postgres),
            "mysql" | "mariadb" => Some(Self::MySql),
            "mssql" | "sqlserver" => Some(Self::MsSql),
            "mongodb" | "mongo" => Some(Self::MongoDb),
            "redis" => Some(Self::Redis),
            "elasticsearch" | "opensearch" => Some(Self::Elasticsearch),
            _ => None,
        }
    }

    /// Rebuilds a protocol from a persisted code.
    #[must_use]
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::Postgres),
            2 => Some(Self::MySql),
            3 => Some(Self::MsSql),
            4 => Some(Self::MongoDb),
            5 => Some(Self::Redis),
            6 => Some(Self::Elasticsearch),
            _ => None,
        }
    }

    /// Standard TCP port for this protocol.
    #[must_use]
    pub const fn default_port(self) -> u16 {
        match self {
            Self::Postgres => 5432,
            Self::MySql => 3306,
            Self::MsSql => 1433,
            Self::MongoDb => 27017,
            Self::Redis => 6379,
            Self::Elasticsearch => 9200,
        }
    }

    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Postgres => "postgres",
            Self::MySql => "mysql",
            Self::MsSql => "mssql",
            Self::MongoDb => "mongodb",
            Self::Redis => "redis",
            Self::Elasticsearch => "elasticsearch",
        }
    }
}

/// One explicitly authorized network target.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NetworkTarget {
    /// Host asset identifier.
    pub asset_id: AssetId,
    /// IPv4 address bytes.
    pub ipv4: [u8; 4],
    /// Optional service port.
    pub port: Option<u16>,
    /// Transport protocol.
    pub protocol: ServiceProtocol,
    /// Optional database protocol for `R03`.
    pub database_protocol: Option<DatabaseProtocol>,
    /// Optional local hostname for name-resolution checks.
    pub hostname: Option<String>,
}

/// 7. `LOCAL_CONTEXT` / `EXECUTOR` (Stage 6): Bounded local network context, discovery, and `R01..R24`.
pub trait NetworkPort {
    /// Reads active local network interface parameters (`NET00`/`NET01`) without emitting any packet.
    ///
    /// # Errors
    /// Returns [`PortError`] if no active interface exists or multiple ambiguous/VPN interfaces conflict.
    fn read_local_network_context(&self) -> Result<LocalHostIdentity, PortError>;

    /// Executes a bounded discovery step (`NET02..NET08`; `NET07` is strictly passive).
    ///
    /// # Errors
    /// Returns [`PortError`] if cancelled, budget exceeded, or capability unavailable.
    fn execute_discovery_step(
        &mut self,
        op: NetDiscoveryOp,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError>;

    /// Executes a bounded network control (`R01..R24`, separate from discovery).
    ///
    /// # Errors
    /// Returns [`PortError`] if cancelled, budget exceeded, or capability unavailable.
    fn execute_network_control(
        &mut self,
        control: NetControlId,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError>;

    /// Executes a discovery step against explicit, scope-checked targets.
    ///
    /// # Errors
    /// Returns [`PortError`] if the target is outside scope, cancelled, or unavailable.
    fn execute_discovery_step_on(
        &mut self,
        _scope: &NetworkScope,
        _targets: &[NetworkTarget],
        op: NetDiscoveryOp,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.execute_discovery_step(op, budget, cancel)
    }

    /// Executes one network control against an explicit, scope-checked target.
    ///
    /// # Errors
    /// Returns [`PortError`] if the target is outside scope, cancelled, or unavailable.
    fn execute_network_control_on(
        &mut self,
        _scope: &NetworkScope,
        _target: &NetworkTarget,
        control: NetControlId,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.execute_network_control(control, budget, cancel)
    }

    /// Executes one active identity/resolver/segmentation control under an explicit approval.
    ///
    /// Adapters that do not implement the approved probes keep the plain behaviour.
    ///
    /// # Errors
    /// Returns [`PortError`] if the target is outside scope, cancelled, or unavailable.
    fn execute_network_control_approved_on(
        &mut self,
        scope: &NetworkScope,
        target: &NetworkTarget,
        control: NetControlId,
        _approval: &NetworkProbeApproval,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        self.execute_network_control_on(scope, target, control, budget, cancel)
    }

    /// Executes one network control and returns the raw payload to persist on `Clé A`.
    ///
    /// `approval` gates the active identity, resolver, and segmentation probes exactly like
    /// [`Self::execute_network_control_approved_on`].
    ///
    /// # Errors
    /// Returns [`PortError`] if the target is outside scope, cancelled, or unavailable.
    fn execute_network_control_evidence_on(
        &mut self,
        scope: &NetworkScope,
        target: &NetworkTarget,
        control: NetControlId,
        approval: Option<&NetworkProbeApproval>,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<NetworkEvidence, PortError> {
        let output = match approval {
            Some(approval) => self.execute_network_control_approved_on(
                scope, target, control, approval, budget, cancel,
            )?,
            None => self.execute_network_control_on(scope, target, control, budget, cancel)?,
        };
        Ok(NetworkEvidence {
            output,
            raw: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Ipv4Cidr;

    #[test]
    fn cidr_parse_requires_canonical_network_and_valid_prefix() {
        let cidr = Ipv4Cidr::parse("192.168.50.0/24").expect("canonical");
        assert_eq!(cidr.network, [192, 168, 50, 0]);
        assert_eq!(cidr.prefix_len, 24);
        assert!(Ipv4Cidr::parse("192.168.50.1/24").is_none());
        assert!(Ipv4Cidr::parse("192.168.50.0/33").is_none());
        assert!(Ipv4Cidr::parse("not-a-cidr").is_none());
    }

    #[test]
    fn cidr_private_check_covers_the_whole_range() {
        for text in [
            "10.0.0.0/8",
            "172.16.0.0/12",
            "192.168.0.0/16",
            "169.254.0.0/16",
            "192.168.50.0/24",
        ] {
            assert!(
                Ipv4Cidr::parse(text)
                    .expect("cidr")
                    .is_private_or_link_local(),
                "{text} must be private"
            );
        }
        for text in [
            "8.8.8.0/24",
            "0.0.0.0/0",
            "10.0.0.0/7",
            "172.0.0.0/12",
            "192.169.0.0/16",
            "127.0.0.0/8",
            "224.0.0.0/4",
        ] {
            assert!(
                !Ipv4Cidr::parse(text)
                    .expect("cidr")
                    .is_private_or_link_local(),
                "{text} must be refused"
            );
        }
    }
}
