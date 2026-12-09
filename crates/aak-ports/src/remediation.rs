//! `EC` remediation identifiers, targets, approval, and the bounded remediation port.

use crate::*;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

/// Execution profile governing whether `EC` remediations may run at all.
///
/// The profile never substitutes for qualification evidence: `LabUnqualified` is a
/// `TEST`-only allowance that keeps every result at `IMPLEMENTED_UNTESTED`.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EcExecutionProfile {
    /// No execution; every support query reports `UNAVAILABLE`.
    #[default]
    Refused = 0,
    /// `TEST` only: execution allowed with a single-use approval, never qualified.
    LabUnqualified = 1,
    /// Execution allowed with recorded lab qualification evidence.
    ProductionQualified = 2,
}

/// Risk class attached to every executable remediation.
///
/// The class drives the confirmation level and the rollback promise. It never replaces
/// the per-action qualification: a `REVERSIBLE` action on an unqualified OS is still refused.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EcRiskClass {
    /// The initial state can be restored without data loss.
    Reversible = 0,
    /// The action changes a software component and may require a maintenance window or reboot.
    Maintenance = 1,
    /// Rollback is not guaranteed; a recovery key or vendor recovery path is mandatory.
    Irreversible = 2,
}

/// The 17 executable host remediations (`EC`), mapped to dense bits `0..=16`.
///
/// The numeric discriminants are internal bit indexes and must never move: existing
/// `AAK-EC-EVIDENCE-V1` digests and `ec_verified_mask` bits depend on them. The persisted
/// catalogue code is returned by [`u8::from`] and maps to the real `REMxx` number.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EcRemediationId {
    /// REM01: Enable local firewall on standard profiles.
    Rem01EnableFirewall = 0,
    /// REM02: Enable real-time antivirus protection.
    Rem02EnableRealtimeAv = 1,
    /// REM03: Configure interactive session lock timeout.
    Rem03SessionLockTimeout = 2,
    /// REM04: Disable local guest account.
    Rem04DisableGuestAccount = 3,
    /// REM05: Disable non-essential exposed remote management service locally.
    Rem05DisableExposedService = 4,
    /// REM06: Restrict overly permissive local inbound firewall rule.
    Rem06RestrictInboundRule = 5,
    /// REM07: Install a signed, pre-staged update package.
    Rem07InstallUpdates = 6,
    /// REM09: Enable system-volume disk encryption with an exported recovery key.
    Rem09DiskEncryption = 7,
    /// REM11: Disable one named local administrator account.
    Rem11LocalAdminAccount = 8,
    /// REM12: Remove one named SMB share.
    Rem12SmbShare = 9,
    /// REM14: Disable one named exposed service.
    Rem14ExposedService = 10,
    /// REM16: Disable one discovery protocol or require SMB signing.
    Rem16DiscoveryProtocol = 11,
    /// REM17: Disable host UPnP services.
    Rem17UpnpHost = 12,
    /// REM19: Apply a host USB mass-storage policy.
    Rem19UsbPolicy = 13,
    /// REM20: Remove one named browser extension.
    Rem20BrowserExtension = 14,
    /// REM21: Configure a Time Machine destination and verify it is listed.
    Rem21Backup = 15,
    /// REM22: Install a signed, pre-staged antivirus/EDR package.
    Rem22AvInstall = 16,
}

impl EcRemediationId {
    /// Returns the dense bitmask (`1u32 << idx`) for this remediation inside
    /// `HostCoverageSoA::ec_verified_mask`.
    #[must_use]
    pub const fn bit(self) -> u32 {
        1u32 << (self as u8)
    }

    /// Returns the risk class declared by the V3 classification.
    #[must_use]
    pub const fn risk_class(self) -> EcRiskClass {
        match self {
            Self::Rem01EnableFirewall
            | Self::Rem02EnableRealtimeAv
            | Self::Rem03SessionLockTimeout
            | Self::Rem04DisableGuestAccount
            | Self::Rem05DisableExposedService
            | Self::Rem06RestrictInboundRule
            | Self::Rem11LocalAdminAccount
            | Self::Rem12SmbShare
            | Self::Rem14ExposedService
            | Self::Rem16DiscoveryProtocol
            | Self::Rem17UpnpHost
            | Self::Rem19UsbPolicy
            | Self::Rem20BrowserExtension => EcRiskClass::Reversible,
            Self::Rem07InstallUpdates | Self::Rem21Backup | Self::Rem22AvInstall => {
                EcRiskClass::Maintenance
            }
            Self::Rem09DiskEncryption => EcRiskClass::Irreversible,
        }
    }

    /// Whether this action must carry a recovery key or a vendor recovery path.
    #[must_use]
    pub const fn is_irreversible(self) -> bool {
        matches!(self.risk_class(), EcRiskClass::Irreversible)
    }

    /// Whether `kind` is an acceptable target kind for this remediation.
    ///
    /// This binds the persisted target to the action and rejects a mismatched typed target
    /// before any pre-state read.
    #[must_use]
    pub const fn accepts_target_kind(self, kind: u8) -> bool {
        match self {
            Self::Rem01EnableFirewall => matches!(kind, 1 | 7),
            Self::Rem02EnableRealtimeAv => kind == 2,
            Self::Rem03SessionLockTimeout => kind == 5,
            Self::Rem04DisableGuestAccount => matches!(kind, 3 | 8),
            Self::Rem05DisableExposedService => matches!(kind, 6 | 9),
            Self::Rem06RestrictInboundRule => kind == 4,
            Self::Rem07InstallUpdates => kind == 10,
            Self::Rem09DiskEncryption => kind == 11,
            Self::Rem11LocalAdminAccount => kind == 12,
            Self::Rem12SmbShare => kind == 13,
            Self::Rem14ExposedService => kind == 14,
            Self::Rem16DiscoveryProtocol => kind == 15,
            Self::Rem17UpnpHost => kind == 16,
            Self::Rem19UsbPolicy => kind == 17,
            Self::Rem20BrowserExtension => kind == 18,
            Self::Rem21Backup => kind == 19,
            Self::Rem22AvInstall => kind == 20,
        }
    }

    /// Returns the persisted catalogue code (`REMxx` number).
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Rem01EnableFirewall => 1,
            Self::Rem02EnableRealtimeAv => 2,
            Self::Rem03SessionLockTimeout => 3,
            Self::Rem04DisableGuestAccount => 4,
            Self::Rem05DisableExposedService => 5,
            Self::Rem06RestrictInboundRule => 6,
            Self::Rem07InstallUpdates => 7,
            Self::Rem09DiskEncryption => 9,
            Self::Rem11LocalAdminAccount => 11,
            Self::Rem12SmbShare => 12,
            Self::Rem14ExposedService => 14,
            Self::Rem16DiscoveryProtocol => 16,
            Self::Rem17UpnpHost => 17,
            Self::Rem19UsbPolicy => 19,
            Self::Rem20BrowserExtension => 20,
            Self::Rem21Backup => 21,
            Self::Rem22AvInstall => 22,
        }
    }
}

impl From<EcRemediationId> for u8 {
    /// Returns the persisted catalogue code used in snapshots, not the `repr(u8)` bit index.
    fn from(value: EcRemediationId) -> Self {
        value.code()
    }
}

impl TryFrom<u8> for EcRemediationId {
    type Error = u8;

    fn try_from(code: u8) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(Self::Rem01EnableFirewall),
            2 => Ok(Self::Rem02EnableRealtimeAv),
            3 => Ok(Self::Rem03SessionLockTimeout),
            4 => Ok(Self::Rem04DisableGuestAccount),
            5 => Ok(Self::Rem05DisableExposedService),
            6 => Ok(Self::Rem06RestrictInboundRule),
            7 => Ok(Self::Rem07InstallUpdates),
            9 => Ok(Self::Rem09DiskEncryption),
            11 => Ok(Self::Rem11LocalAdminAccount),
            12 => Ok(Self::Rem12SmbShare),
            14 => Ok(Self::Rem14ExposedService),
            16 => Ok(Self::Rem16DiscoveryProtocol),
            17 => Ok(Self::Rem17UpnpHost),
            19 => Ok(Self::Rem19UsbPolicy),
            20 => Ok(Self::Rem20BrowserExtension),
            21 => Ok(Self::Rem21Backup),
            22 => Ok(Self::Rem22AvInstall),
            other => Err(other),
        }
    }
}

/// Single-use approval token required before executing any `EC` remediation (`HST06`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SingleUseEcApproval {
    /// Unique approval identifier.
    pub approval_id: u64,
    /// Bound mission identifier.
    pub audit_id: AuditId,
    /// Bound host asset identifier.
    pub asset_id: AssetId,
    /// Target executable remediation.
    pub remediation: EcRemediationId,
    /// SHA-256 digest of the typed EC target parameters.
    pub target_digest: [u8; 32],
    /// EC target kind code.
    pub target_kind: u8,
    /// SHA-256 digest of the pre-remediation state (`before_state_digest`).
    pub before_state_digest: [u8; 32],
    /// Whether this approval has already been consumed (`AVAILABLE` vs `CONSUMED`).
    pub consumed: bool,
}

/// Firewall profile for an EC target.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FirewallProfileId {
    /// Domain profile.
    Domain = 1,
    /// Private profile.
    Private = 2,
    /// Public profile.
    Public = 3,
}

impl FirewallProfileId {
    /// Windows profile name.
    #[must_use]
    pub const fn windows_name(self) -> &'static str {
        match self {
            Self::Domain => "Domain",
            Self::Private => "Private",
            Self::Public => "Public",
        }
    }
}

/// One exposed service that REM14 may disable.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExposedServiceId {
    /// SMBv1 feature.
    SmbV1 = 1,
    /// Telnet server/client.
    Telnet = 2,
    /// FTP server.
    Ftp = 3,
    /// VNC server, only when catalogued.
    Vnc = 4,
    /// SNMP service.
    Snmp = 5,
    /// RTSP service.
    Rtsp = 6,
    /// Print spooler.
    Printing = 7,
}

/// One discovery protocol that REM16 may change.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiscoveryProtocolId {
    /// LLMNR.
    Llmnr = 1,
    /// NetBIOS name service.
    NbtNs = 2,
    /// Multicast DNS.
    Mdns = 3,
    /// Require SMB signing.
    SmbSigning = 4,
}

/// USB mass-storage policy that REM19 may apply.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UsbPolicyId {
    /// Block mass storage.
    Block = 1,
    /// Mount mass storage read-only.
    ReadOnly = 2,
}

/// Browser targeted by REM20.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BrowserId {
    /// Google Chrome.
    Chrome = 1,
    /// Microsoft Edge.
    Edge = 2,
    /// Mozilla Firefox.
    Firefox = 3,
}

/// Closed verification vocabulary for a catalogued package.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EcPackageVerifyKind {
    /// A Windows hotfix identifier is installed (`Get-HotFix`).
    KbInstalled = 1,
    /// A Windows service is running (`Get-Service`).
    ServiceRunning = 2,
    /// A macOS package receipt exists (`pkgutil --pkg-info`).
    PkgReceipt = 3,
    /// A macOS process name is running (`pgrep -x`).
    ProcessRunning = 4,
}

/// Typed target parameters for an EC remediation.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EcTargetParams {
    /// REM01: exact firewall profile.
    FirewallProfile {
        /// Profile.
        profile: FirewallProfileId,
    },
    /// REM02: Microsoft Defender real-time protection.
    DefenderRealtime,
    /// REM04: exact local guest SID.
    GuestAccount {
        /// SID string, validated by [`EcTargetParams::is_valid`] and the adapter.
        sid: String,
    },
    /// REM06: exact inbound firewall rule.
    InboundRule {
        /// Rule display name, validated by [`EcTargetParams::is_valid`] and the adapter.
        rule_name: String,
    },
    /// REM03: exact interactive account and timeout.
    SessionLock {
        /// Account identifier.
        account: String,
        /// Idle timeout in seconds.
        timeout_s: u32,
    },
    /// REM05: disable local RDP incoming.
    RdpDisable,
    /// REM01 on macOS: application firewall global state.
    MacOsFirewall,
    /// REM04 on macOS: built-in guest account.
    MacOsGuestAccount,
    /// REM05 on macOS: screen sharing / remote management.
    MacOsRemoteManagement,
    /// REM07: signed update package catalogued on `Clé A`.
    UpdatePackage {
        /// Catalogued package reference, never an arbitrary path.
        package_ref: String,
        /// Absolute path resolved by the orchestrator from the package catalogue.
        package_path: String,
        /// SHA-256 of the package file, bound by the approval.
        package_sha256: [u8; 32],
        /// Version expected after installation.
        target_version: String,
        /// Closed verification probe.
        verify_kind: EcPackageVerifyKind,
        /// Probe value (KB id, service name, receipt id, process name).
        verify_value: String,
        /// Expected package signer (`Team ID` on macOS, certificate thumbprint on Windows).
        signer: String,
    },
    /// REM09: system volume to encrypt.
    DiskEncryption {
        /// Catalogued volume reference (`C:`, `disk1s1`, UUID).
        volume_ref: String,
    },
    /// REM11: one named local administrator account.
    LocalAdminAccount {
        /// Account name.
        account_name: String,
    },
    /// REM12: one named SMB share.
    SmbShare {
        /// Share name.
        share_name: String,
    },
    /// REM14: one named exposed service.
    ExposedService {
        /// Service identifier.
        service: ExposedServiceId,
    },
    /// REM16: one discovery protocol.
    DiscoveryProtocol {
        /// Protocol identifier.
        protocol: DiscoveryProtocolId,
    },
    /// REM17: host UPnP services.
    UpnpHost,
    /// REM19: host USB mass-storage policy.
    UsbPolicy {
        /// Policy identifier.
        policy: UsbPolicyId,
    },
    /// REM20: one browser extension in one profile.
    BrowserExtension {
        /// Browser identifier.
        browser: BrowserId,
        /// Profile directory name.
        profile: String,
        /// Exact extension identifier.
        extension_id: String,
    },
    /// REM21: catalogue-approved backup target.
    BackupJob {
        /// Catalogued target reference.
        target_ref: String,
        /// Absolute volume path resolved by the orchestrator from the backup catalogue.
        target_path: String,
    },
    /// REM22: signed antivirus/EDR package catalogued on `Clé A`.
    AvPackage {
        /// Catalogued package reference.
        package_ref: String,
        /// Absolute path resolved by the orchestrator from the package catalogue.
        package_path: String,
        /// SHA-256 of the package file, bound by the approval.
        package_sha256: [u8; 32],
        /// Version expected after installation.
        target_version: String,
        /// Closed verification probe.
        verify_kind: EcPackageVerifyKind,
        /// Probe value (service name or process name).
        verify_value: String,
        /// Expected package signer (`Team ID` on macOS, certificate thumbprint on Windows).
        signer: String,
    },
}

impl EcTargetParams {
    /// Stable target kind code. New kinds start at `10` and are never reused.
    #[must_use]
    pub const fn kind(&self) -> u8 {
        match self {
            Self::FirewallProfile { .. } => 1,
            Self::DefenderRealtime => 2,
            Self::GuestAccount { .. } => 3,
            Self::InboundRule { .. } => 4,
            Self::SessionLock { .. } => 5,
            Self::RdpDisable => 6,
            Self::MacOsFirewall => 7,
            Self::MacOsGuestAccount => 8,
            Self::MacOsRemoteManagement => 9,
            Self::UpdatePackage { .. } => 10,
            Self::DiskEncryption { .. } => 11,
            Self::LocalAdminAccount { .. } => 12,
            Self::SmbShare { .. } => 13,
            Self::ExposedService { .. } => 14,
            Self::DiscoveryProtocol { .. } => 15,
            Self::UpnpHost => 16,
            Self::UsbPolicy { .. } => 17,
            Self::BrowserExtension { .. } => 18,
            Self::BackupJob { .. } => 19,
            Self::AvPackage { .. } => 20,
        }
    }

    /// Canonical SHA-256 digest binding the approval to the target.
    ///
    /// Existing kinds `1..=9` keep their historical byte layout: changing it would
    /// invalidate approvals and proposals persisted before this extension. New kinds
    /// use length-prefixed fields to avoid concatenation collisions.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        let mut bytes = Vec::new();
        bytes.push(self.kind());
        match self {
            Self::FirewallProfile { profile } => bytes.push(*profile as u8),
            Self::DefenderRealtime
            | Self::RdpDisable
            | Self::MacOsFirewall
            | Self::MacOsGuestAccount
            | Self::MacOsRemoteManagement
            | Self::UpnpHost => {}
            Self::GuestAccount { sid } => bytes.extend_from_slice(sid.as_bytes()),
            Self::InboundRule { rule_name } => bytes.extend_from_slice(rule_name.as_bytes()),
            Self::SessionLock { account, timeout_s } => {
                bytes.extend_from_slice(account.as_bytes());
                bytes.extend_from_slice(&timeout_s.to_le_bytes());
            }
            Self::UpdatePackage {
                package_ref,
                package_path,
                package_sha256,
                target_version,
                verify_kind,
                verify_value,
                signer,
            }
            | Self::AvPackage {
                package_ref,
                package_path,
                package_sha256,
                target_version,
                verify_kind,
                verify_value,
                signer,
            } => {
                push_len_prefixed(&mut bytes, package_ref);
                push_len_prefixed(&mut bytes, package_path);
                bytes.extend_from_slice(package_sha256);
                push_len_prefixed(&mut bytes, target_version);
                bytes.push(*verify_kind as u8);
                push_len_prefixed(&mut bytes, verify_value);
                push_len_prefixed(&mut bytes, signer);
            }
            Self::DiskEncryption { volume_ref } => push_len_prefixed(&mut bytes, volume_ref),
            Self::LocalAdminAccount { account_name } => {
                push_len_prefixed(&mut bytes, account_name);
            }
            Self::SmbShare { share_name } => push_len_prefixed(&mut bytes, share_name),
            Self::ExposedService { service } => bytes.push(*service as u8),
            Self::DiscoveryProtocol { protocol } => bytes.push(*protocol as u8),
            Self::UsbPolicy { policy } => bytes.push(*policy as u8),
            Self::BrowserExtension {
                browser,
                profile,
                extension_id,
            } => {
                bytes.push(*browser as u8);
                push_len_prefixed(&mut bytes, profile);
                push_len_prefixed(&mut bytes, extension_id);
            }
            Self::BackupJob {
                target_ref,
                target_path,
            } => {
                push_len_prefixed(&mut bytes, target_ref);
                push_len_prefixed(&mut bytes, target_path);
            }
        }
        sha256_digest(&bytes)
    }

    /// Returns whether this target is safe for a bounded remediation adapter.
    ///
    /// Syntactic validation only: the adapter still checks the live target, policy, and
    /// qualification. Ambiguous or path-like values are rejected here.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        match self {
            Self::FirewallProfile { .. }
            | Self::DefenderRealtime
            | Self::RdpDisable
            | Self::MacOsFirewall
            | Self::MacOsGuestAccount
            | Self::MacOsRemoteManagement
            | Self::UpnpHost
            | Self::ExposedService { .. }
            | Self::DiscoveryProtocol { .. }
            | Self::UsbPolicy { .. } => true,
            Self::GuestAccount { sid } => is_guest_sid(sid),
            Self::InboundRule { rule_name } => is_safe_ec_token(rule_name),
            Self::SessionLock { account, timeout_s } => {
                is_safe_ec_token(account) && (60..=3600).contains(timeout_s)
            }
            Self::UpdatePackage {
                package_ref,
                package_path,
                package_sha256,
                target_version,
                verify_value,
                signer,
                ..
            }
            | Self::AvPackage {
                package_ref,
                package_path,
                package_sha256,
                target_version,
                verify_value,
                signer,
                ..
            } => {
                is_safe_package_ref(package_ref)
                    && is_safe_absolute_package_path(package_path)
                    && *package_sha256 != [0u8; 32]
                    && is_safe_ec_token(target_version)
                    && is_safe_ec_token(verify_value)
                    && is_safe_ec_token(signer)
            }
            Self::DiskEncryption { volume_ref } => is_safe_volume_ref(volume_ref),
            Self::LocalAdminAccount { account_name } => is_safe_ec_token(account_name),
            Self::SmbShare { share_name } => is_safe_ec_token(share_name),
            Self::BrowserExtension {
                profile,
                extension_id,
                ..
            } => is_safe_ec_token(profile) && is_safe_extension_id(extension_id),
            Self::BackupJob {
                target_ref,
                target_path,
            } => {
                is_safe_package_ref(target_ref)
                    && target_path.starts_with("/Volumes/")
                    && is_safe_absolute_package_path(target_path)
            }
        }
    }
}

/// Appends a UTF-8 field with a `u16` little-endian length prefix.
fn push_len_prefixed(bytes: &mut Vec<u8>, value: &str) {
    let length = u16::try_from(value.len()).unwrap_or(u16::MAX);
    bytes.extend_from_slice(&length.to_le_bytes());
    bytes.extend_from_slice(value.as_bytes());
}

/// Returns whether a remediation target token is safe for a bounded adapter command.
///
/// The rule is intentionally narrow: ASCII alphanumeric plus `-`, `_`, `.`, and space, at most
/// 128 bytes. It is not a general sanitizer; adapters still apply it at execution time.
#[must_use]
pub fn is_safe_ec_token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.trim() == value
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | ' ' | '.')
        })
}

/// Returns whether a catalogued package/target reference is safe.
///
/// References are relative catalogue identifiers, never absolute paths. `..`, backslashes,
/// leading slashes, and shell metacharacters are rejected.
#[must_use]
pub fn is_safe_package_ref(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.trim() == value
        && !value.contains("..")
        && !value.starts_with('/')
        && !value.starts_with('.')
        && !value.contains('\\')
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.' | '/')
        })
}

/// Returns whether an absolute package path is safe for a bounded installer command.
///
/// The path is resolved by the orchestrator from the package catalogue, never supplied by the
/// UI. Both POSIX and Windows forms are accepted; quotes, shell metacharacters, and `..` are
/// rejected. Adapters still re-check the file digest before execution.
#[must_use]
pub fn is_safe_absolute_package_path(value: &str) -> bool {
    let absolute = value.starts_with('/')
        || (value.len() >= 3
            && value.as_bytes()[1] == b':'
            && matches!(value.as_bytes()[2], b'\\' | b'/'));
    absolute
        && value.len() <= 260
        && !value.contains("..")
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, ' ' | '-' | '_' | '.' | ':' | '\\' | '/')
        })
}

/// Returns whether a volume reference is safe (`C:`, `disk1s1`, UUID).
#[must_use]
pub fn is_safe_volume_ref(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.trim() == value
        && !value.contains("..")
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.' | ':')
        })
}

/// Returns whether a browser extension identifier is syntactically bounded.
#[must_use]
pub fn is_safe_extension_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.trim() == value
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '-' | '_' | '.' | '{' | '}' | '@')
        })
}

/// Returns whether a value is a structurally plausible local guest SID (`S-1-...`).
fn is_guest_sid(value: &str) -> bool {
    is_safe_ec_token(value)
        && value.len() > 4
        && value.starts_with("S-1-")
        && value[4..]
            .chars()
            .all(|character| character.is_ascii_digit() || character == '-')
        && value.rsplit('-').next() == Some("501")
}

/// 9. `REMEDIATIONS` (Stage 7): Bounded `EC` remediations (`REM01..REM22`) and independent verification.
pub trait RemediationPort {
    /// Declares whether `remediation` is qualified on `os`.
    fn remediation_support(&self, remediation: EcRemediationId, os: TargetOs) -> CapabilitySupport;

    /// Executes an approved `EC` remediation (`HST06`) after verifying the single-use approval.
    ///
    /// # Errors
    /// Returns [`PortError`] if the adapter is not qualified, approval is invalid, or interrupted.
    fn execute_ec_remediation(
        &mut self,
        approval: &mut SingleUseEcApproval,
        target: &EcTargetParams,
        current_before_digest: [u8; 32],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<EvidenceRef, PortError>;

    /// Performs the mandatory independent post-remediation check (`HST07` — Guard P2/P3).
    ///
    /// The target is required: REM14/REM16/REM20 select one service, protocol, or extension,
    /// and REM09/REM21 verify several conditions.
    ///
    /// # Errors
    /// Returns [`PortError`] if the verification read fails or times out.
    fn verify_remediation_independently(
        &self,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<BoundedCollectorOutput, PortError>;

    /// Reads the current pre-remediation state without mutating anything.
    ///
    /// Returns the SHA-256 digest and the raw projected payload. The digest is what
    /// [`SingleUseEcApproval::before_state_digest`] and the execution call must both match;
    /// an unreadable state is an error, never an empty value.
    ///
    /// # Errors
    /// Returns [`PortError`] when the state cannot be read within `budget`.
    fn read_pre_state(
        &self,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        budget: ExecutionBudget,
    ) -> Result<([u8; 32], Vec<u8>), PortError>;

    /// Restores the value captured by [`Self::read_pre_state`] after an explicit consent.
    ///
    /// A rollback never counts as a successful correction. An unparsable `before_state` is
    /// refused rather than replaced by a default.
    ///
    /// # Errors
    /// Returns [`PortError`] when the state cannot be restored or verified.
    fn rollback_ec_remediation(
        &mut self,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        before_state: &[u8],
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError>;

    /// Returns a one-time secret generated by the last execution, if any.
    ///
    /// Used only by `IRREVERSIBLE` disk encryption (REM09) to hand the recovery key to
    /// `SECRET_UI`. The orchestrator stages it in memory and never persists it. Adapters that
    /// generate no secret keep the default `None`.
    fn take_generated_secret(&mut self) -> Option<Zeroizing<Vec<u8>>> {
        None
    }
}
