//! Minimal OS support table and lifecycle finding.
//!
//! CVE matching is permanently out of product scope (OD-17). This module only answers whether the
//! reference OS version is supported, and derives a lifecycle finding when support has ended.

/// Support status for one OS version.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SupportStatus {
    /// Supported until the published EOL date.
    Supported = 1,
    /// Support ended.
    SupportEnded = 2,
    /// Security updates are observed, but no EOL date is published (macOS).
    ActiveSecurityUpdates = 3,
    /// No reliable support information.
    Unknown = 4,
}

impl SupportStatus {
    /// Maps a collector observation code to a support status.
    #[must_use]
    pub const fn from_code(code: u32) -> Self {
        match code {
            0 => Self::SupportEnded,
            1 => Self::Supported,
            2 => Self::ActiveSecurityUpdates,
            _ => Self::Unknown,
        }
    }

    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Supported => "SUPPORTED",
            Self::SupportEnded => "SUPPORT_ENDED",
            Self::ActiveSecurityUpdates => "ACTIVE_SECURITY_UPDATES",
            Self::Unknown => "UNKNOWN",
        }
    }
}

/// One minimal OS support entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SupportEntry {
    /// Product label.
    pub product: &'static str,
    /// Version label.
    pub version: &'static str,
    /// EOL date (UTC seconds), when published.
    pub eol_date_utc_s: Option<u64>,
}

/// Minimal support table for the V1 reference and catalog versions.
pub const SUPPORT_TABLE: &[SupportEntry] = &[
    SupportEntry {
        product: "Windows 11",
        version: "26H2",
        eol_date_utc_s: Some(1_854_799_199), // 2028-10-10 06:59:59 PDT = 13:59:59 UTC
    },
    SupportEntry {
        product: "Windows 11",
        version: "25H2",
        eol_date_utc_s: Some(1_823_435_999), // 2027-10-13 06:59:59 PDT = 13:59:59 UTC
    },
    SupportEntry {
        product: "Windows 11",
        version: "24H2",
        eol_date_utc_s: Some(1_791_986_399), // 2026-10-14 06:59:59 PDT = 13:59:59 UTC
    },
    SupportEntry {
        product: "Windows 11",
        version: "23H2",
        eol_date_utc_s: Some(1_762_955_999), // 2025-11-12 06:59:59 PST = 14:59:59 UTC
    },
    SupportEntry {
        product: "macOS",
        version: "27.2",
        eol_date_utc_s: None,
    },
    SupportEntry {
        product: "macOS",
        version: "27.2.1",
        eol_date_utc_s: None,
    },
    SupportEntry {
        product: "macOS",
        version: "26.7.3",
        eol_date_utc_s: None,
    },
    SupportEntry {
        product: "macOS",
        version: "15.8.3",
        eol_date_utc_s: None,
    },
];

/// Maps a Windows 11 build number to its release family.
#[must_use]
pub const fn windows_11_version_for_build(build: u32) -> Option<&'static str> {
    match build {
        26300..=26399 => Some("26H2"),
        26200..=26299 => Some("25H2"),
        26100..=26199 => Some("24H2"),
        22631..=22639 => Some("23H2"),
        _ => None,
    }
}

/// Lifecycle finding derived from support and update availability.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LifecycleFinding {
    /// Support ended, but an update/upgrade is available.
    SupportEndedUpgradeAvailable = 1,
    /// Support ended and no supported upgrade path is available.
    SupportEndedNoUpgradePath = 2,
}

impl LifecycleFinding {
    /// Policy priority. OD-17 fixes P1 for lifecycle findings.
    #[must_use]
    pub const fn priority(self) -> u8 {
        1
    }

    /// Stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::SupportEndedUpgradeAvailable => "SUPPORT_ENDED_UPGRADE_AVAILABLE",
            Self::SupportEndedNoUpgradePath => "SUPPORT_ENDED_NO_UPGRADE_PATH",
        }
    }
}

/// Evaluates support for a product/version at `now_utc_s`.
#[must_use]
pub fn evaluate_support(product: &str, version: &str, now_utc_s: u64) -> SupportStatus {
    let Some(entry) = SUPPORT_TABLE
        .iter()
        .find(|entry| entry.product == product && entry.version == version)
    else {
        return SupportStatus::Unknown;
    };
    match entry.eol_date_utc_s {
        Some(eol) if now_utc_s >= eol => SupportStatus::SupportEnded,
        Some(_) => SupportStatus::Supported,
        None => SupportStatus::ActiveSecurityUpdates,
    }
}

/// Derives a lifecycle finding from support and update availability.
#[must_use]
pub fn lifecycle_finding(
    support: SupportStatus,
    update_available: bool,
) -> Option<LifecycleFinding> {
    if support != SupportStatus::SupportEnded {
        return None;
    }
    if update_available {
        Some(LifecycleFinding::SupportEndedUpgradeAvailable)
    } else {
        Some(LifecycleFinding::SupportEndedNoUpgradePath)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_26h2_is_supported_before_eol_and_ended_after() {
        let eol = SUPPORT_TABLE[0].eol_date_utc_s.expect("eol");
        assert_eq!(
            evaluate_support("Windows 11", "26H2", eol - 1),
            SupportStatus::Supported
        );
        assert_eq!(
            evaluate_support("Windows 11", "26H2", eol),
            SupportStatus::SupportEnded
        );
    }

    #[test]
    fn macos_has_no_invented_eol_date() {
        assert_eq!(
            evaluate_support("macOS", "27.2", 1_700_000_000),
            SupportStatus::ActiveSecurityUpdates
        );
    }

    #[test]
    fn lifecycle_finding_requires_ended_support() {
        assert_eq!(lifecycle_finding(SupportStatus::Supported, false), None);
        assert_eq!(
            lifecycle_finding(SupportStatus::SupportEnded, true),
            Some(LifecycleFinding::SupportEndedUpgradeAvailable)
        );
        assert_eq!(
            lifecycle_finding(SupportStatus::SupportEnded, false),
            Some(LifecycleFinding::SupportEndedNoUpgradePath)
        );
        assert_eq!(
            lifecycle_finding(SupportStatus::ActiveSecurityUpdates, false),
            None
        );
        assert_eq!(LifecycleFinding::SupportEndedNoUpgradePath.priority(), 1);
    }
}
