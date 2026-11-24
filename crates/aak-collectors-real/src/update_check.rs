//! Read-only update availability probe (`H04-A`).
//!
//! The probe only asks the host update agent whether updates are proposed. It never installs,
//! reboots, or changes the update policy. The key remains offline; only this helper may use the
//! audit host connection.

use crate::probe::run_probe;
use aak_ports::{
    CancelToken, CapabilitySupport, DataQuality, ExecutionBudget, PortError, TargetOs,
};
use serde_json::Value;

/// Budget for the update availability probe: 120 s / 1 MiB.
pub const UPDATE_CHECK_BUDGET: ExecutionBudget = ExecutionBudget {
    timeout_ms: 120_000,
    max_output_bytes: 1_048_576,
};

/// Update availability result.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UpdateCheckStatus {
    /// At least one update is proposed.
    UpdatesAvailable = 1,
    /// The source is reachable and proposes no update.
    NoUpdatesFound = 2,
    /// The update source could not be reached.
    SourceUnreachable = 3,
    /// The command failed or its output is not parsable.
    Error = 4,
    /// The check was not run.
    NotChecked = 5,
}

impl UpdateCheckStatus {
    /// Stable observation code.
    #[must_use]
    pub const fn observation_code(self) -> u32 {
        self as u32
    }

    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::UpdatesAvailable => "UPDATES_AVAILABLE",
            Self::NoUpdatesFound => "NO_UPDATES_FOUND",
            Self::SourceUnreachable => "SOURCE_UNREACHABLE",
            Self::Error => "ERROR",
            Self::NotChecked => "NOT_CHECKED",
        }
    }
}

/// One proposed update.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UpdateItem {
    /// Native identifier (KB, label, or product ID).
    pub identifier: String,
    /// Human-readable title.
    pub title: String,
    /// Optional version.
    pub version: Option<String>,
    /// Optional severity.
    pub severity: Option<String>,
    /// Whether the update requires a restart.
    pub reboot_required: bool,
}

/// Update availability observation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UpdateAvailability {
    /// Result status.
    pub status: UpdateCheckStatus,
    /// Source label.
    pub source: &'static str,
    /// Proposed updates.
    pub updates: Vec<UpdateItem>,
    /// Bounded native output for evidence.
    pub raw: Vec<u8>,
    /// Capability support observed.
    pub support: CapabilitySupport,
    /// Data quality observed.
    pub quality: DataQuality,
    /// Normalized observation code.
    pub observation_code: u32,
}

impl UpdateAvailability {
    fn unavailable(reason_code: u16, source: &'static str, status: UpdateCheckStatus) -> Self {
        Self {
            status,
            source,
            updates: Vec::new(),
            raw: Vec::new(),
            support: CapabilitySupport::Unavailable { reason_code },
            quality: DataQuality::Unknown,
            observation_code: status.observation_code(),
        }
    }

    /// Number of proposed updates.
    #[must_use]
    pub fn count(&self) -> usize {
        self.updates.len()
    }
}

/// Checks update availability on the target OS.
///
/// # Errors
/// Returns [`PortError`] for cancellation, budget exhaustion, or process execution failure.
pub fn check_update_availability(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<UpdateAvailability, PortError> {
    match os {
        TargetOs::MacOs => check_macos(budget, cancel),
        TargetOs::Windows => check_windows(budget, cancel),
        TargetOs::Other => Ok(UpdateAvailability::unavailable(
            1,
            "UNSUPPORTED_OS",
            UpdateCheckStatus::SourceUnreachable,
        )),
    }
}

fn check_macos(
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<UpdateAvailability, PortError> {
    let Some(output) = run_probe("softwareupdate", &["--list"], budget, cancel)? else {
        return Ok(UpdateAvailability::unavailable(
            1,
            "APPLE_SOFTWARE_UPDATE",
            UpdateCheckStatus::SourceUnreachable,
        ));
    };
    if output.status_code != Some(0) {
        return Ok(UpdateAvailability::unavailable(
            1,
            "APPLE_SOFTWARE_UPDATE",
            UpdateCheckStatus::SourceUnreachable,
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let Some(updates) = parse_macos_list(&text) else {
        return Ok(UpdateAvailability::unavailable(
            1,
            "APPLE_SOFTWARE_UPDATE",
            UpdateCheckStatus::Error,
        ));
    };
    let status = if updates.is_empty() {
        UpdateCheckStatus::NoUpdatesFound
    } else {
        UpdateCheckStatus::UpdatesAvailable
    };
    Ok(UpdateAvailability {
        status,
        source: "APPLE_SOFTWARE_UPDATE",
        updates,
        raw: output.stdout,
        support: CapabilitySupport::AvailableVerified,
        quality: DataQuality::Partial,
        observation_code: status.observation_code(),
    })
}

fn check_windows(
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<UpdateAvailability, PortError> {
    let script = concat!(
        "$ErrorActionPreference='Stop';",
        "$session=New-Object -ComObject Microsoft.Update.Session;",
        "$searcher=$session.CreateUpdateSearcher();",
        "$result=$searcher.Search('IsInstalled=0 and IsHidden=0');",
        "if($result.ResultCode -ne 2){exit 2};",
        "$updates=@($result.Updates|ForEach-Object{",
        "[pscustomobject]@{title=$_.Title;kb=($_.KBArticleIDs -join ',');",
        "severity=$_.MsrcSeverity;reboot_required=$_.RebootRequired}});",
        "[pscustomobject]@{count=$updates.Count;updates=$updates}|ConvertTo-Json -Depth 4"
    );
    let Some(output) = run_probe(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", script],
        budget,
        cancel,
    )?
    else {
        return Ok(UpdateAvailability::unavailable(
            1,
            "WINDOWS_UPDATE_OR_WSUS",
            UpdateCheckStatus::SourceUnreachable,
        ));
    };
    if output.status_code != Some(0) {
        return Ok(UpdateAvailability::unavailable(
            1,
            "WINDOWS_UPDATE_OR_WSUS",
            UpdateCheckStatus::SourceUnreachable,
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let Some(updates) = parse_windows_json(&text) else {
        return Ok(UpdateAvailability::unavailable(
            1,
            "WINDOWS_UPDATE_OR_WSUS",
            UpdateCheckStatus::Error,
        ));
    };
    let status = if updates.is_empty() {
        UpdateCheckStatus::NoUpdatesFound
    } else {
        UpdateCheckStatus::UpdatesAvailable
    };
    Ok(UpdateAvailability {
        status,
        source: "WINDOWS_UPDATE_OR_WSUS",
        updates,
        raw: output.stdout,
        support: CapabilitySupport::AvailableVerified,
        quality: DataQuality::Partial,
        observation_code: status.observation_code(),
    })
}

/// Parses `softwareupdate --list` output.
///
/// Returns `None` when the output is not recognized; an explicitly empty list returns
/// `Some(Vec::new())`.
#[must_use]
pub fn parse_macos_list(text: &str) -> Option<Vec<UpdateItem>> {
    let mut updates = Vec::new();
    let mut current: Option<UpdateItem> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(label) = trimmed.strip_prefix("* Label:") {
            if let Some(item) = current.take() {
                updates.push(item);
            }
            current = Some(UpdateItem {
                identifier: label.trim().to_owned(),
                title: String::new(),
                version: None,
                severity: None,
                reboot_required: false,
            });
        } else if let Some(rest) = trimmed.strip_prefix("Title:") {
            if let Some(item) = current.as_mut() {
                item.title = rest.trim().to_owned();
            }
        } else if let Some(rest) = trimmed.strip_prefix("Version:") {
            if let Some(item) = current.as_mut() {
                item.version = Some(rest.trim().to_owned());
            }
        } else if let Some(rest) = trimmed.strip_prefix("Action:") {
            if let Some(item) = current.as_mut() {
                item.reboot_required = rest.trim().eq_ignore_ascii_case("restart");
            }
        }
    }
    if let Some(item) = current {
        updates.push(item);
    }
    if updates.is_empty() {
        let lower = text.to_ascii_lowercase();
        if lower.contains("no new software available")
            || lower.contains("no updates are available")
            || lower.contains("software update found the following")
        {
            return Some(Vec::new());
        }
        return None;
    }
    Some(updates)
}

/// Parses the PowerShell JSON result.
#[must_use]
pub fn parse_windows_json(text: &str) -> Option<Vec<UpdateItem>> {
    let value: Value = serde_json::from_str(text).ok()?;
    let updates = value.get("updates")?.as_array()?;
    let mut output = Vec::with_capacity(updates.len());
    for update in updates {
        let title = update.get("title")?.as_str()?.to_owned();
        let identifier = update
            .get("kb")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let severity = update
            .get("severity")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned);
        let reboot_required = update
            .get("reboot_required")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        output.push(UpdateItem {
            identifier,
            title,
            version: None,
            severity,
            reboot_required,
        });
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_list_parses_updates_and_restart() {
        let text = "\
Software Update Tool\n\
Finding available software\n\
Software Update found the following new or updated software:\n\
* Label: macOS 27.2.1\n\
    Title: macOS 27.2.1\n\
    Version: 27.2.1\n\
    Size: 1234 KiB\n\
    Recommended: YES\n\
    Action: restart\n";
        let updates = parse_macos_list(text).expect("parsed");
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].identifier, "macOS 27.2.1");
        assert!(updates[0].reboot_required);
    }

    #[test]
    fn macos_no_update_is_explicit_not_unknown() {
        let text = "Software Update Tool\nFinding available software\nNo new software available.\n";
        assert_eq!(parse_macos_list(text), Some(Vec::new()));
        assert_eq!(parse_macos_list("garbage"), None);
    }

    #[test]
    fn windows_json_parses_count_and_items() {
        let text = r#"{"count":1,"updates":[{"title":"Security Update","kb":"KB123","severity":"Important","reboot_required":true}]}"#;
        let updates = parse_windows_json(text).expect("parsed");
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].identifier, "KB123");
        assert_eq!(updates[0].severity.as_deref(), Some("Important"));
        assert!(updates[0].reboot_required);
    }

    #[test]
    fn windows_empty_list_is_no_updates() {
        let text = r#"{"count":0,"updates":[]}"#;
        assert_eq!(parse_windows_json(text), Some(Vec::new()));
    }
}
