//! Host control identifiers, modules, and the bounded host collector port.

use crate::*;

/// Host control identifier (`H01` to `H26`, mapped to bit `0..=25` in `HostCoverageSoA`).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum HostControlId {
    /// H01: OS identification and edition.
    H01 = 0,
    /// H02: OS End-of-Life (EOL) status against offline reference.
    H02 = 1,
    /// H03: Pending reboot indicator (macOS default `unknown`; no reboot triggered).
    H03 = 2,
    /// H04: Local update state/history only (offline; no repository or vendor lookup).
    H04 = 3,
    /// H05: Local host firewall active across profiles.
    H05 = 4,
    /// H06: Antivirus / EDR presence and active state.
    H06 = 5,
    /// H07: Real-time protection and signature freshness.
    H07 = 6,
    /// H08: System disk encryption (BitLocker / FileVault).
    H08 = 7,
    /// H09: Secure Boot and hardware security chip (TPM / Secure Enclave).
    H09 = 8,
    /// H10: Local administrator accounts inventory.
    H10 = 9,
    /// H11: Passwordless local accounts (strictly metadata, zero password hash read).
    H11 = 10,
    /// H12: Non-expiring passwords policy.
    H12 = 11,
    /// H13: Guest account enabled status.
    H13 = 12,
    /// H14: Interactive session lock timeout policy.
    H14 = 13,
    /// H15: User Account Control (UAC — Windows only, `NotApplicableWithReason` on macOS).
    H15 = 14,
    /// H16: Local listening TCP/UDP ports.
    H16 = 15,
    /// H17: Exposed local network shares.
    H17 = 16,
    /// H18: Active outbound connections snapshot.
    H18 = 17,
    /// H19: Connected USB mass storage history.
    H19 = 18,
    /// H20: USB blocking / encryption policy.
    H20 = 19,
    /// H21: External media file access indicators (metadata only).
    H21 = 20,
    /// H22: Installed software inventory.
    H22 = 21,
    /// H23: Vulnerable or obsolete software against offline reference.
    H23 = 22,
    /// H24: Browsers and extensions (ID, version, enabled state only).
    H24 = 23,
    /// H25: Backup solution configured on host.
    H25 = 24,
    /// H26: Backup restoration test declaration / evidence.
    H26 = 25,
}

impl HostControlId {
    /// Returns the bitmask (`1u32 << idx`) for this control inside `HostCoverageSoA`.
    #[must_use]
    pub const fn bit(self) -> u32 {
        1u32 << (self as u8)
    }

    /// Returns the control at 0-based `index` (`0 = H01`, `25 = H26`).
    #[must_use]
    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::H01),
            1 => Some(Self::H02),
            2 => Some(Self::H03),
            3 => Some(Self::H04),
            4 => Some(Self::H05),
            5 => Some(Self::H06),
            6 => Some(Self::H07),
            7 => Some(Self::H08),
            8 => Some(Self::H09),
            9 => Some(Self::H10),
            10 => Some(Self::H11),
            11 => Some(Self::H12),
            12 => Some(Self::H13),
            13 => Some(Self::H14),
            14 => Some(Self::H15),
            15 => Some(Self::H16),
            16 => Some(Self::H17),
            17 => Some(Self::H18),
            18 => Some(Self::H19),
            19 => Some(Self::H20),
            20 => Some(Self::H21),
            21 => Some(Self::H22),
            22 => Some(Self::H23),
            23 => Some(Self::H24),
            24 => Some(Self::H25),
            25 => Some(Self::H26),
            _ => None,
        }
    }
}

/// Host collection module (`M01..M08`) used for module-level execution budgets.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum HostModule {
    /// M01: system and updates (`H01..H04`).
    M01 = 1,
    /// M02: machine protections (`H05..H07`).
    M02 = 2,
    /// M03: encryption and boot integrity (`H08..H09`).
    M03 = 3,
    /// M04: accounts and access (`H10..H15`).
    M04 = 4,
    /// M05: local exposure (`H16..H18`).
    M05 = 5,
    /// M06: external media and data leakage (`H19..H21`).
    M06 = 6,
    /// M07: software (`H22..H24`).
    M07 = 7,
    /// M08: backup (`H25..H26`).
    M08 = 8,
}

impl HostModule {
    /// Returns the module containing `control`, per the Stage 7 pseudocode mapping.
    #[must_use]
    pub const fn from_control(control: HostControlId) -> Self {
        match control as u8 {
            0..=3 => Self::M01,
            4..=6 => Self::M02,
            7..=8 => Self::M03,
            9..=14 => Self::M04,
            15..=17 => Self::M05,
            18..=20 => Self::M06,
            21..=23 => Self::M07,
            _ => Self::M08,
        }
    }

    /// Stable module label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::M01 => "M01",
            Self::M02 => "M02",
            Self::M03 => "M03",
            Self::M04 => "M04",
            Self::M05 => "M05",
            Self::M06 => "M06",
            Self::M07 => "M07",
            Self::M08 => "M08",
        }
    }
}

/// 8. `IDENTITY` / `LOCAL_ADAPTERS` (Stage 7): Bounded read-only local host collectors (`H01..H26`).
pub trait HostCollectorPort {
    /// Declares capability support for `control` on `os` (`AVAILABLE_VERIFIED`, `NOT_APPLICABLE`, etc.).
    fn capability_support(&self, control: HostControlId, os: TargetOs) -> CapabilitySupport;

    /// Reads minimal local host identity (`HST01`) without triggering `H01..H26`.
    ///
    /// # Errors
    /// Returns [`PortError`] if local identity cannot be read within `budget`.
    fn read_minimal_local_identity(
        &self,
        budget: ExecutionBudget,
    ) -> Result<LocalHostIdentity, PortError>;

    /// Collects a single read-only host control (`H01..H26`) under strict time and byte budgets.
    ///
    /// # Errors
    /// Returns [`PortError`] if cancelled, elevation refused, or budget exceeded.
    fn collect_host_control(
        &self,
        control: HostControlId,
        elevated: bool,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError>;
}
