//! Function-level capability manifest: what is specified, simulated, implemented, tested,
//! unavailable, or blocked, per operating system and architecture.
//!
//! The manifest is deliberately explicit: a capability may be declared `TestedOnIdentifiedConfig`
//! only when it carries an [`ArtifactRef`] proving the qualification run.

use core::fmt;

use crate::ids_and_outcomes::{ArtifactRef, HypothesisId};
use crate::{
    EcRemediationId, FunctionFeasibilityStatus, HostControlId, NetControlId, NetDiscoveryOp,
    TargetOs,
};

/// Reference architecture for a capability entry.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TargetArch {
    /// 64-bit ARM (Apple Silicon macOS).
    Aarch64 = 1,
    /// 64-bit x86 (Windows 11 26H2 x64).
    X86_64 = 2,
    /// Architecture-independent function (e.g. export pipeline, Alfred).
    Universal = 3,
}

impl fmt::Display for TargetArch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Aarch64 => f.write_str("AARCH64"),
            Self::X86_64 => f.write_str("X86_64"),
            Self::Universal => f.write_str("UNIVERSAL"),
        }
    }
}

/// Reference OS version for a capability entry.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TargetOsVersion {
    /// macOS 15 Apple Silicon (commercial catalog, not the V1 qualification reference).
    MacOs15 = 1,
    /// Windows 11 26H2 x64.
    Windows11_26H2 = 2,
    /// OS-version-independent function.
    VersionIndependent = 3,
    /// macOS 27.2 Apple Silicon (V1 qualification reference, OD-15).
    MacOs27 = 4,
}

impl fmt::Display for TargetOsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MacOs15 => f.write_str("MACOS_15"),
            Self::Windows11_26H2 => f.write_str("WINDOWS_11_26H2"),
            Self::VersionIndependent => f.write_str("VERSION_INDEPENDENT"),
            Self::MacOs27 => f.write_str("MACOS_27"),
        }
    }
}

/// Function covered by the capability manifest.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CapabilityFunction {
    /// One of the 26 host controls (`H01..H26`).
    HostControl(HostControlId),
    /// One of the 24 network controls (`R01..R24`).
    NetworkControl(NetControlId),
    /// Local network context read (`NET00`/`NET01`).
    NetworkContext,
    /// One of the bounded network discovery operations (`NET02..NET08`).
    NetworkDiscovery(NetDiscoveryOp),
    /// One of the 17 executable remediations (`EC`).
    Remediation(EcRemediationId),
    /// T1–T7 export pipeline.
    Export,
    /// Client backup `B`.
    BackupB,
    /// Alfred deterministic/offline assistant.
    Alfred,
    /// T1.1 verifier-reader.
    ReaderT11,
}

impl fmt::Display for CapabilityFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HostControl(control) => write!(f, "H{:02}", *control as u8 + 1),
            Self::NetworkControl(control) => write!(f, "R{:02}", control.index() + 1),
            Self::NetworkContext => f.write_str("NET00_NET01"),
            Self::NetworkDiscovery(op) => write!(f, "NET{:02}", *op as u8),
            Self::Remediation(remediation) => write!(f, "REM{:02}", remediation.code()),
            Self::Export => f.write_str("EXPORT"),
            Self::BackupB => f.write_str("BACKUP_B"),
            Self::Alfred => f.write_str("ALFRED"),
            Self::ReaderT11 => f.write_str("READER_T11"),
        }
    }
}

/// All 17 catalogue `EC` identifiers, in catalogue order.
const ALL_EC: [EcRemediationId; 17] = [
    EcRemediationId::Rem01EnableFirewall,
    EcRemediationId::Rem02EnableRealtimeAv,
    EcRemediationId::Rem03SessionLockTimeout,
    EcRemediationId::Rem04DisableGuestAccount,
    EcRemediationId::Rem05DisableExposedService,
    EcRemediationId::Rem06RestrictInboundRule,
    EcRemediationId::Rem07InstallUpdates,
    EcRemediationId::Rem09DiskEncryption,
    EcRemediationId::Rem11LocalAdminAccount,
    EcRemediationId::Rem12SmbShare,
    EcRemediationId::Rem14ExposedService,
    EcRemediationId::Rem16DiscoveryProtocol,
    EcRemediationId::Rem17UpnpHost,
    EcRemediationId::Rem19UsbPolicy,
    EcRemediationId::Rem20BrowserExtension,
    EcRemediationId::Rem21Backup,
    EcRemediationId::Rem22AvInstall,
];

/// One capability declaration for a function, OS, and architecture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FunctionCapabilityEntry {
    /// Function covered by this entry.
    pub function: CapabilityFunction,
    /// Target operating system.
    pub os: TargetOs,
    /// Reference OS version/build family.
    pub os_version: TargetOsVersion,
    /// Target architecture.
    pub arch: TargetArch,
    /// Feasibility/qualification status.
    pub status: FunctionFeasibilityStatus,
    /// Qualification evidence; mandatory for `TestedOnIdentifiedConfig`.
    pub evidence: Option<ArtifactRef>,
    /// Optional limitation code documented in the feasibility report.
    pub limits_code: u16,
}

/// Versioned function capability manifest.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FunctionCapabilityManifest {
    /// Manifest schema version (currently `1`).
    pub schema_version: u16,
    /// One entry per function/OS/architecture tuple.
    pub entries: Vec<FunctionCapabilityEntry>,
}

impl FunctionCapabilityManifest {
    /// Manual-matrix schema version accepted by [`Self::validate`].
    pub const SCHEMA_VERSION: u16 = 1;

    /// Validates schema, uniqueness, and evidence rules.
    ///
    /// # Errors
    /// Returns [`CapabilityManifestError`] when the manifest is empty, uses an unsupported schema,
    /// duplicates a tuple, or claims qualification without evidence.
    pub fn validate(&self) -> Result<(), CapabilityManifestError> {
        if self.schema_version != Self::SCHEMA_VERSION {
            return Err(CapabilityManifestError::UnsupportedSchema {
                found: self.schema_version,
            });
        }
        if self.entries.is_empty() {
            return Err(CapabilityManifestError::Empty);
        }
        for (index, entry) in self.entries.iter().enumerate() {
            for previous in &self.entries[..index] {
                if previous.function == entry.function
                    && previous.os == entry.os
                    && previous.os_version == entry.os_version
                    && previous.arch == entry.arch
                {
                    return Err(CapabilityManifestError::DuplicateEntry {
                        function: entry.function,
                        os: entry.os,
                        os_version: entry.os_version,
                        arch: entry.arch,
                    });
                }
            }
            if matches!(
                entry.status,
                FunctionFeasibilityStatus::TestedOnIdentifiedConfig
            ) {
                match entry.evidence {
                    None => {
                        return Err(CapabilityManifestError::MissingEvidence {
                            function: entry.function,
                            os: entry.os,
                            os_version: entry.os_version,
                            arch: entry.arch,
                        });
                    }
                    Some(evidence) if !is_qualification_proof(&evidence) => {
                        return Err(CapabilityManifestError::InvalidEvidence {
                            function: entry.function,
                            os: entry.os,
                            os_version: entry.os_version,
                            arch: entry.arch,
                        });
                    }
                    Some(_) => {}
                }
            }
        }
        Ok(())
    }

    /// Returns `true` when `function` has at least one entry for `os`.
    #[must_use]
    pub fn has_entry(&self, function: CapabilityFunction, os: TargetOs) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.function == function && entry.os == os)
    }

    /// Checks the V1 completeness matrix:
    /// - 26 host controls on macOS and Windows;
    /// - 24 network controls on macOS and Windows;
    /// - all 17 catalogue EC remediations on macOS and Windows (presence, not qualification);
    /// - export, backup, Alfred, and reader on macOS and Windows.
    #[must_use]
    pub fn is_v1_complete(&self) -> bool {
        (0..26u8).all(|index| {
            HostControlId::from_index(index).is_some_and(|control| {
                self.has_entry(CapabilityFunction::HostControl(control), TargetOs::MacOs)
                    && self.has_entry(CapabilityFunction::HostControl(control), TargetOs::Windows)
            })
        }) && (1..=24u8).all(|index| {
            NetControlId::new(index).is_some_and(|control| {
                self.has_entry(CapabilityFunction::NetworkControl(control), TargetOs::MacOs)
                    && self.has_entry(
                        CapabilityFunction::NetworkControl(control),
                        TargetOs::Windows,
                    )
            })
        }) && [
            CapabilityFunction::NetworkContext,
            CapabilityFunction::NetworkDiscovery(NetDiscoveryOp::Net02NeighborCache),
            CapabilityFunction::NetworkDiscovery(NetDiscoveryOp::Net03SubnetSweep),
            CapabilityFunction::NetworkDiscovery(NetDiscoveryOp::Net04LocalNameResolution),
            CapabilityFunction::NetworkDiscovery(NetDiscoveryOp::Net05MulticastNameQuery),
            CapabilityFunction::NetworkDiscovery(NetDiscoveryOp::Net06GatewayObservation),
            CapabilityFunction::NetworkDiscovery(NetDiscoveryOp::Net07PassiveBroadcastListen),
            CapabilityFunction::NetworkDiscovery(NetDiscoveryOp::Net08ServiceEnrichment),
        ]
        .iter()
        .all(|function| {
            self.has_entry(*function, TargetOs::MacOs)
                && self.has_entry(*function, TargetOs::Windows)
        }) && ALL_EC.iter().all(|remediation| {
            self.has_entry(
                CapabilityFunction::Remediation(*remediation),
                TargetOs::MacOs,
            ) && self.has_entry(
                CapabilityFunction::Remediation(*remediation),
                TargetOs::Windows,
            )
        }) && [
            CapabilityFunction::Export,
            CapabilityFunction::BackupB,
            CapabilityFunction::Alfred,
            CapabilityFunction::ReaderT11,
        ]
        .iter()
        .all(|function| {
            self.has_entry(*function, TargetOs::MacOs)
                && self.has_entry(*function, TargetOs::Windows)
        })
    }

    /// Builds the honest P0 skeleton for the current repository state.
    ///
    /// No entry claims `TestedOnIdentifiedConfig`: macOS 27.2 and Windows 11 26H2 have not yet been
    /// qualified. Network, backup, and unqualified EC entries are explicitly simulated or
    /// specified-not-delivered.
    #[must_use]
    pub fn v1_skeleton() -> Self {
        let mut entries = Vec::with_capacity(158);
        for os in [TargetOs::MacOs, TargetOs::Windows] {
            let arch = match os {
                TargetOs::MacOs => TargetArch::Aarch64,
                TargetOs::Windows => TargetArch::X86_64,
                TargetOs::Other => TargetArch::Universal,
            };
            let os_version = match os {
                TargetOs::MacOs => TargetOsVersion::MacOs27,
                TargetOs::Windows => TargetOsVersion::Windows11_26H2,
                TargetOs::Other => TargetOsVersion::VersionIndependent,
            };
            for index in 0..26u8 {
                if let Some(control) = HostControlId::from_index(index) {
                    entries.push(FunctionCapabilityEntry {
                        function: CapabilityFunction::HostControl(control),
                        os,
                        os_version,
                        arch,
                        status: host_status(control, os),
                        evidence: None,
                        limits_code: 0,
                    });
                }
            }
            for index in 1..=24u8 {
                if let Some(control) = NetControlId::new(index) {
                    entries.push(FunctionCapabilityEntry {
                        function: CapabilityFunction::NetworkControl(control),
                        os,
                        os_version,
                        arch,
                        status: network_control_status(control, os),
                        evidence: None,
                        limits_code: 0,
                    });
                }
            }
            entries.push(FunctionCapabilityEntry {
                function: CapabilityFunction::NetworkContext,
                os,
                os_version,
                arch,
                status: FunctionFeasibilityStatus::ImplementedUntested,
                evidence: None,
                limits_code: 0,
            });
            for op in [
                NetDiscoveryOp::Net02NeighborCache,
                NetDiscoveryOp::Net03SubnetSweep,
                NetDiscoveryOp::Net04LocalNameResolution,
                NetDiscoveryOp::Net05MulticastNameQuery,
                NetDiscoveryOp::Net06GatewayObservation,
                NetDiscoveryOp::Net07PassiveBroadcastListen,
                NetDiscoveryOp::Net08ServiceEnrichment,
            ] {
                entries.push(FunctionCapabilityEntry {
                    function: CapabilityFunction::NetworkDiscovery(op),
                    os,
                    os_version,
                    arch,
                    status: discovery_status(op, os),
                    evidence: None,
                    limits_code: 0,
                });
            }
            for remediation in ALL_EC {
                entries.push(FunctionCapabilityEntry {
                    function: CapabilityFunction::Remediation(remediation),
                    os,
                    os_version,
                    arch,
                    status: ec_status(remediation, os),
                    evidence: None,
                    limits_code: 0,
                });
            }
            for function in [
                CapabilityFunction::Export,
                CapabilityFunction::BackupB,
                CapabilityFunction::Alfred,
                CapabilityFunction::ReaderT11,
            ] {
                entries.push(FunctionCapabilityEntry {
                    function,
                    os,
                    os_version,
                    arch,
                    status: cross_function_status(function),
                    evidence: None,
                    limits_code: 0,
                });
            }
        }
        Self {
            schema_version: Self::SCHEMA_VERSION,
            entries,
        }
    }
}

/// Network simulations use one named hypothesis.
pub const HYP_NETWORK_SIMULATED: HypothesisId = HypothesisId("HYP-NET-SIM");
/// Backup B simulation uses one named hypothesis.
pub const HYP_BACKUP_SIMULATED: HypothesisId = HypothesisId("HYP-BACKUP-SIM");
/// EC laboratory simulations use one named hypothesis.
pub const HYP_EC_SIMULATED: HypothesisId = HypothesisId("HYP-EC-SIM");

fn host_status(control: HostControlId, os: TargetOs) -> FunctionFeasibilityStatus {
    match (control, os) {
        (HostControlId::H02, _) => FunctionFeasibilityStatus::ImplementedUntested,
        (HostControlId::H11, _) => FunctionFeasibilityStatus::ImplementedUntested,
        (HostControlId::H23, _) => FunctionFeasibilityStatus::Unavailable { reason_code: 1123 },
        (HostControlId::H03, TargetOs::MacOs) => {
            FunctionFeasibilityStatus::Unavailable { reason_code: 30 }
        }
        (HostControlId::H09, TargetOs::MacOs) => FunctionFeasibilityStatus::ImplementedUntested,
        (HostControlId::H15, TargetOs::MacOs) => {
            FunctionFeasibilityStatus::NotApplicableWithReason { reason_code: 15 }
        }
        (HostControlId::H19, TargetOs::MacOs) => {
            FunctionFeasibilityStatus::NotApplicableWithReason { reason_code: 19 }
        }
        (HostControlId::H21, TargetOs::MacOs) => {
            FunctionFeasibilityStatus::NotApplicableWithReason { reason_code: 21 }
        }
        (HostControlId::H20, TargetOs::MacOs) => {
            FunctionFeasibilityStatus::Unavailable { reason_code: 1120 }
        }
        (
            HostControlId::H01
            | HostControlId::H03
            | HostControlId::H04
            | HostControlId::H05
            | HostControlId::H06
            | HostControlId::H07
            | HostControlId::H08
            | HostControlId::H09
            | HostControlId::H10
            | HostControlId::H12
            | HostControlId::H13
            | HostControlId::H14
            | HostControlId::H15
            | HostControlId::H16
            | HostControlId::H17
            | HostControlId::H18
            | HostControlId::H19
            | HostControlId::H20
            | HostControlId::H21
            | HostControlId::H22
            | HostControlId::H24
            | HostControlId::H25,
            _,
        ) => FunctionFeasibilityStatus::ImplementedUntested,
        (HostControlId::H26, _) => FunctionFeasibilityStatus::Declared,
    }
}

fn ec_status(remediation: EcRemediationId, os: TargetOs) -> FunctionFeasibilityStatus {
    use FunctionFeasibilityStatus::{
        ImplementedUntested, NotApplicableWithReason, Specified, Unavailable,
    };
    match (remediation, os) {
        // Windows: the legacy four plus the P4/P5 reversible families.
        (
            EcRemediationId::Rem01EnableFirewall
            | EcRemediationId::Rem02EnableRealtimeAv
            | EcRemediationId::Rem03SessionLockTimeout
            | EcRemediationId::Rem04DisableGuestAccount
            | EcRemediationId::Rem05DisableExposedService
            | EcRemediationId::Rem06RestrictInboundRule
            | EcRemediationId::Rem07InstallUpdates
            | EcRemediationId::Rem09DiskEncryption
            | EcRemediationId::Rem11LocalAdminAccount
            | EcRemediationId::Rem12SmbShare
            | EcRemediationId::Rem14ExposedService
            | EcRemediationId::Rem16DiscoveryProtocol
            | EcRemediationId::Rem17UpnpHost
            | EcRemediationId::Rem19UsbPolicy
            | EcRemediationId::Rem20BrowserExtension
            | EcRemediationId::Rem22AvInstall,
            TargetOs::Windows,
        ) => ImplementedUntested,
        // Windows: no native client backup backend.
        (EcRemediationId::Rem21Backup, TargetOs::Windows) => Unavailable { reason_code: 7 },
        // macOS: legacy REM01/04/05 plus the P6 families.
        (
            EcRemediationId::Rem01EnableFirewall
            | EcRemediationId::Rem03SessionLockTimeout
            | EcRemediationId::Rem04DisableGuestAccount
            | EcRemediationId::Rem05DisableExposedService
            | EcRemediationId::Rem07InstallUpdates
            | EcRemediationId::Rem11LocalAdminAccount
            | EcRemediationId::Rem12SmbShare
            | EcRemediationId::Rem14ExposedService
            | EcRemediationId::Rem16DiscoveryProtocol
            | EcRemediationId::Rem20BrowserExtension
            | EcRemediationId::Rem21Backup
            | EcRemediationId::Rem22AvInstall,
            TargetOs::MacOs,
        ) => ImplementedUntested,
        // macOS: no verifiable native backend for these Windows-oriented actions.
        (
            EcRemediationId::Rem02EnableRealtimeAv
            | EcRemediationId::Rem06RestrictInboundRule
            | EcRemediationId::Rem09DiskEncryption
            | EcRemediationId::Rem19UsbPolicy,
            TargetOs::MacOs,
        ) => Unavailable { reason_code: 138 },
        // macOS: no host UPnP service to disable.
        (EcRemediationId::Rem17UpnpHost, TargetOs::MacOs) => {
            NotApplicableWithReason { reason_code: 16 }
        }
        // Specified but not delivered on either OS.
        _ => Specified,
    }
}

fn network_control_status(control: NetControlId, os: TargetOs) -> FunctionFeasibilityStatus {
    match (control.index(), os) {
        (1, _) => FunctionFeasibilityStatus::Unavailable { reason_code: 17 },
        (16, _) => FunctionFeasibilityStatus::Unavailable { reason_code: 25 },
        (10, TargetOs::Windows) => FunctionFeasibilityStatus::Unavailable { reason_code: 28 },
        _ => FunctionFeasibilityStatus::ImplementedUntested,
    }
}

fn discovery_status(_op: NetDiscoveryOp, _os: TargetOs) -> FunctionFeasibilityStatus {
    FunctionFeasibilityStatus::ImplementedUntested
}

fn cross_function_status(function: CapabilityFunction) -> FunctionFeasibilityStatus {
    match function {
        CapabilityFunction::BackupB => FunctionFeasibilityStatus::ImplementedUntested,
        CapabilityFunction::Alfred => FunctionFeasibilityStatus::ImplementedUntested,
        CapabilityFunction::Export | CapabilityFunction::ReaderT11 => {
            FunctionFeasibilityStatus::ImplementedUntested
        }
        CapabilityFunction::HostControl(_)
        | CapabilityFunction::NetworkControl(_)
        | CapabilityFunction::NetworkContext
        | CapabilityFunction::NetworkDiscovery(_)
        | CapabilityFunction::Remediation(_) => FunctionFeasibilityStatus::Specified,
    }
}

/// Returns `true` when an artifact reference is a non-trivial qualification proof.
#[must_use]
pub fn is_qualification_proof(evidence: &ArtifactRef) -> bool {
    evidence.revision > 0 && evidence.len_kb > 0 && evidence.sha256 != [0u8; 32]
}

/// Capability manifest validation failure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CapabilityManifestError {
    /// Unsupported schema version.
    UnsupportedSchema {
        /// Version found in the manifest.
        found: u16,
    },
    /// Manifest has no entries.
    Empty,
    /// Duplicate `(function, os, arch)` tuple.
    DuplicateEntry {
        /// Duplicated function.
        function: CapabilityFunction,
        /// Duplicated OS.
        os: TargetOs,
        /// Duplicated OS version.
        os_version: TargetOsVersion,
        /// Duplicated architecture.
        arch: TargetArch,
    },
    /// `TestedOnIdentifiedConfig` claimed without a qualification artifact.
    MissingEvidence {
        /// Function claimed as tested.
        function: CapabilityFunction,
        /// OS claimed as tested.
        os: TargetOs,
        /// OS version claimed as tested.
        os_version: TargetOsVersion,
        /// Architecture claimed as tested.
        arch: TargetArch,
    },
    /// `TestedOnIdentifiedConfig` claimed with an empty/unreadable qualification artifact.
    InvalidEvidence {
        /// Function claimed as tested.
        function: CapabilityFunction,
        /// OS claimed as tested.
        os: TargetOs,
        /// OS version claimed as tested.
        os_version: TargetOsVersion,
        /// Architecture claimed as tested.
        arch: TargetArch,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_is_complete_and_valid() {
        let manifest = FunctionCapabilityManifest::v1_skeleton();
        assert_eq!(manifest.validate(), Ok(()));
        assert!(manifest.is_v1_complete());
        assert_eq!(manifest.entries.len(), 158);
    }

    #[test]
    fn r01_windows_and_network_context_are_implemented_untested() {
        let manifest = FunctionCapabilityManifest::v1_skeleton();
        let r01 = NetControlId::new(1).expect("R01");
        let windows_r01 = manifest
            .entries
            .iter()
            .find(|entry| {
                entry.function == CapabilityFunction::NetworkControl(r01)
                    && entry.os == TargetOs::Windows
            })
            .expect("R01 Windows entry");
        assert_eq!(
            windows_r01.status,
            FunctionFeasibilityStatus::ImplementedUntested
        );

        for os in [TargetOs::MacOs, TargetOs::Windows] {
            let context = manifest
                .entries
                .iter()
                .find(|entry| {
                    entry.function == CapabilityFunction::NetworkContext && entry.os == os
                })
                .expect("network context entry");
            assert_eq!(
                context.status,
                FunctionFeasibilityStatus::ImplementedUntested,
                "network context must not stay simulated on {os:?}"
            );
        }

        let h09_macos = manifest
            .entries
            .iter()
            .find(|entry| {
                entry.function == CapabilityFunction::HostControl(HostControlId::H09)
                    && entry.os == TargetOs::MacOs
            })
            .expect("H09 macOS entry");
        assert_eq!(
            h09_macos.status,
            FunctionFeasibilityStatus::ImplementedUntested
        );

        let r13_windows = manifest
            .entries
            .iter()
            .find(|entry| {
                entry.function
                    == CapabilityFunction::NetworkControl(NetControlId::new(13).expect("R13"))
                    && entry.os == TargetOs::Windows
            })
            .expect("R13 Windows entry");
        assert_eq!(
            r13_windows.status,
            FunctionFeasibilityStatus::ImplementedUntested
        );
    }

    #[test]
    fn macos_entries_use_the_27_reference() {
        let manifest = FunctionCapabilityManifest::v1_skeleton();
        let macos: Vec<_> = manifest
            .entries
            .iter()
            .filter(|entry| entry.os == TargetOs::MacOs)
            .collect();
        assert!(!macos.is_empty());
        assert!(macos
            .iter()
            .all(|entry| entry.os_version == TargetOsVersion::MacOs27));
    }

    #[test]
    fn tested_without_evidence_is_rejected() {
        let mut manifest = FunctionCapabilityManifest::v1_skeleton();
        if let Some(entry) = manifest.entries.first_mut() {
            entry.status = FunctionFeasibilityStatus::TestedOnIdentifiedConfig;
            entry.evidence = None;
        }
        assert!(matches!(
            manifest.validate(),
            Err(CapabilityManifestError::MissingEvidence { .. })
        ));
    }

    #[test]
    fn tested_with_empty_evidence_is_rejected() {
        use crate::ids_and_outcomes::{ArtifactKind, OriginTag};
        let mut manifest = FunctionCapabilityManifest::v1_skeleton();
        if let Some(entry) = manifest.entries.first_mut() {
            entry.status = FunctionFeasibilityStatus::TestedOnIdentifiedConfig;
            entry.evidence = Some(ArtifactRef {
                sha256: [0u8; 32],
                revision: 0,
                len_kb: 0,
                origin_tag: OriginTag::Real,
                kind: ArtifactKind::HostEvidence,
            });
        }
        assert!(matches!(
            manifest.validate(),
            Err(CapabilityManifestError::InvalidEvidence { .. })
        ));
    }

    #[test]
    fn status_conversion_is_lossless_or_explicitly_none() {
        assert_eq!(
            FunctionFeasibilityStatus::Specified.to_support(),
            Some(crate::CapabilitySupport::SpecifiedNotDelivered)
        );
        assert_eq!(
            FunctionFeasibilityStatus::ImplementedUntested.to_support(),
            Some(crate::CapabilitySupport::ImplementedUntested)
        );
        assert_eq!(
            FunctionFeasibilityStatus::Simulated {
                hypothesis_id: HYP_NETWORK_SIMULATED
            }
            .to_support(),
            Some(crate::CapabilitySupport::SimulatedTestOnly)
        );
    }

    #[test]
    fn duplicate_function_os_arch_is_rejected() {
        let mut manifest = FunctionCapabilityManifest::v1_skeleton();
        if let Some(entry) = manifest.entries.first().copied() {
            manifest.entries.push(entry);
        }
        assert!(matches!(
            manifest.validate(),
            Err(CapabilityManifestError::DuplicateEntry { .. })
        ));
    }
}
