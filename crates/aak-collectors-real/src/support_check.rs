//! Read-only H02 OS support probe.
//!
//! The probe reads the local OS version and evaluates the minimal support table. It never
//! installs, updates, reboots, or accesses the network.

use crate::probe::run_probe;
use aak_core::support::{evaluate_support, windows_11_version_for_build, SupportStatus};
use aak_ports::{
    CancelToken, CapabilitySupport, DataQuality, ExecutionBudget, PortError, TargetOs,
};

/// H02 support observation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SupportObservation {
    /// Support status.
    pub status: SupportStatus,
    /// Product label.
    pub product: &'static str,
    /// Observed version label.
    pub version: String,
    /// Bounded native output.
    pub raw: Vec<u8>,
    /// Capability support axis.
    pub support: CapabilitySupport,
    /// Data quality axis.
    pub quality: DataQuality,
    /// Observation code (`0` ended, `1` supported, `2` active macOS, `3` unknown).
    pub observation_code: u32,
}

impl SupportObservation {
    fn unknown(raw: Vec<u8>, support: CapabilitySupport) -> Self {
        Self {
            status: SupportStatus::Unknown,
            product: "UNKNOWN",
            version: "UNKNOWN".into(),
            raw,
            support,
            quality: DataQuality::Unknown,
            observation_code: 3,
        }
    }
}

/// Checks OS support against the minimal table.
///
/// # Errors
/// Returns [`PortError`] for cancellation, budget exhaustion, or process execution failure.
pub fn check_os_support(
    os: TargetOs,
    now_utc_s: u64,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<SupportObservation, PortError> {
    match os {
        TargetOs::MacOs => check_macos(now_utc_s, budget, cancel),
        TargetOs::Windows => check_windows(now_utc_s, budget, cancel),
        TargetOs::Other => Ok(SupportObservation::unknown(
            Vec::new(),
            CapabilitySupport::Unavailable { reason_code: 1 },
        )),
    }
}

fn check_macos(
    now_utc_s: u64,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<SupportObservation, PortError> {
    let Some(output) = run_probe("sw_vers", &["-productVersion"], budget, cancel)? else {
        return Ok(SupportObservation::unknown(
            Vec::new(),
            CapabilitySupport::Unavailable { reason_code: 1 },
        ));
    };
    if output.status_code != Some(0) {
        return Ok(SupportObservation::unknown(
            output.stdout,
            CapabilitySupport::Unavailable { reason_code: 1 },
        ));
    }
    let version = parse_macos_version(&String::from_utf8_lossy(&output.stdout));
    let Some(version) = version else {
        return Ok(SupportObservation::unknown(
            output.stdout,
            CapabilitySupport::AvailableVerified,
        ));
    };
    let status = evaluate_support("macOS", &version, now_utc_s);
    let quality = if status == SupportStatus::Supported {
        DataQuality::Valid
    } else {
        DataQuality::Unknown
    };
    Ok(SupportObservation {
        status,
        product: "macOS",
        version,
        raw: output.stdout,
        support: CapabilitySupport::AvailableVerified,
        quality,
        observation_code: status_code(status),
    })
}

fn check_windows(
    now_utc_s: u64,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<SupportObservation, PortError> {
    let Some(output) = run_probe(
        "powershell",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[System.Environment]::OSVersion.Version.Build",
        ],
        budget,
        cancel,
    )?
    else {
        return Ok(SupportObservation::unknown(
            Vec::new(),
            CapabilitySupport::Unavailable { reason_code: 1 },
        ));
    };
    if output.status_code != Some(0) {
        return Ok(SupportObservation::unknown(
            output.stdout,
            CapabilitySupport::Unavailable { reason_code: 1 },
        ));
    }
    let build = parse_windows_build(&String::from_utf8_lossy(&output.stdout));
    let Some(build) = build else {
        return Ok(SupportObservation::unknown(
            output.stdout,
            CapabilitySupport::AvailableVerified,
        ));
    };
    let Some(family) = windows_11_version_for_build(build) else {
        return Ok(SupportObservation::unknown(
            output.stdout,
            CapabilitySupport::AvailableVerified,
        ));
    };
    let status = evaluate_support("Windows 11", family, now_utc_s);
    Ok(SupportObservation {
        status,
        product: "Windows 11",
        version: family.to_owned(),
        raw: output.stdout,
        support: CapabilitySupport::AvailableVerified,
        quality: DataQuality::Valid,
        observation_code: status_code(status),
    })
}

fn status_code(status: SupportStatus) -> u32 {
    match status {
        SupportStatus::SupportEnded => 0,
        SupportStatus::Supported => 1,
        SupportStatus::ActiveSecurityUpdates => 2,
        SupportStatus::Unknown => 3,
    }
}

/// Parses `sw_vers -productVersion` output.
#[must_use]
pub fn parse_macos_version(text: &str) -> Option<String> {
    let value = text.lines().next()?.trim();
    if value.is_empty() || !value.chars().next()?.is_ascii_digit() {
        return None;
    }
    Some(value.to_owned())
}

/// Parses a Windows build number.
#[must_use]
pub fn parse_windows_build(text: &str) -> Option<u32> {
    text.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_version_parser_accepts_exact_output() {
        assert_eq!(parse_macos_version("27.2\n"), Some("27.2".into()));
        assert_eq!(parse_macos_version("garbage"), None);
    }

    #[test]
    fn windows_build_parser_maps_reference_families() {
        assert_eq!(parse_windows_build("26300"), Some(26300));
        assert_eq!(windows_11_version_for_build(26300), Some("26H2"));
        assert_eq!(windows_11_version_for_build(26200), Some("25H2"));
        assert_eq!(windows_11_version_for_build(26100), Some("24H2"));
        assert_eq!(windows_11_version_for_build(22631), Some("23H2"));
        assert_eq!(windows_11_version_for_build(99999), None);
    }

    #[test]
    fn unknown_version_is_never_supported() {
        let observation =
            SupportObservation::unknown(Vec::new(), CapabilitySupport::AvailableVerified);
        assert_eq!(observation.status, SupportStatus::Unknown);
        assert_eq!(observation.observation_code, 3);
    }
}
