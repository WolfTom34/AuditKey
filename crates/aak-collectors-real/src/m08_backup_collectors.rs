//! Bounded read-only collectors for module `M08` (`H25..H26`): backup configuration and declared
//! restore test.
//!
//! `H25` reads configuration only; it never starts, verifies, or restores a backup. `H26` remains
//! declarative: the corpus does not yet fix an attributed declaration schema (`OPEN-SCHEMAS`), so
//! no declaration is invented and the control stays explicitly specified-not-delivered.

use crate::local_identity::stdout_text;
use crate::probe::{run_probe, Probe};
use crate::reason_codes;
use aak_ports::{
    CancelToken, CapabilitySupport, DataQuality, ExecutionBudget, PortError, TargetOs,
};

fn parse_macos_backup_configuration(text: &str) -> Option<bool> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("no destinations configured") {
        return Some(false);
    }
    if text.contains("Name") && text.contains("Kind") {
        return Some(true);
    }
    None
}

fn parse_windows_backup_configuration(text: &str) -> Option<bool> {
    let mut recognized = false;
    let mut active = false;
    for line in text.lines() {
        let value = line.trim();
        if value.is_empty() {
            continue;
        }
        if value.eq_ignore_ascii_case("ERROR") {
            return None;
        }
        if value == "FILEHISTORY_KEY_PRESENT" {
            recognized = true;
            active = true;
            continue;
        }
        if value == "NO_BACKUP_CONFIG" {
            recognized = true;
            continue;
        }
        if let Some(state) = value.strip_prefix("TASK|") {
            recognized = true;
            if !state.eq_ignore_ascii_case("Disabled") {
                active = true;
            }
        }
    }
    if !recognized {
        return None;
    }
    if active {
        Some(true)
    } else {
        Some(false)
    }
}

pub(crate) fn probe_h25(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(output) = run_probe("tmutil", &["destinationinfo"], budget, cancel)? else {
                return Ok(Probe::unavailable(
                    reason_codes::H25_BACKUP_CONFIG_UNREADABLE,
                ));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(
                    reason_codes::H25_BACKUP_CONFIG_UNREADABLE,
                ));
            }
            match parse_macos_backup_configuration(&stdout_text(&output)) {
                Some(configured) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    DataQuality::Valid,
                    u32::from(configured),
                    output.stdout,
                )),
                None => Ok(Probe::unparsed(
                    output,
                    CapabilitySupport::AvailableVerified,
                )),
            }
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='SilentlyContinue'; $any=$false; $active=$false; foreach ($p in @('\\Microsoft\\Windows\\WindowsBackup\\*','\\Microsoft\\Windows\\FileHistory\\*')) { $tasks=@(Get-ScheduledTask -TaskPath $p -ErrorAction SilentlyContinue); foreach ($t in $tasks) { $any=$true; 'TASK|' + $t.State; if ($t.State -ne 'Disabled') { $active=$true } } }; $fh=Get-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\FileHistory' -ErrorAction SilentlyContinue; if ($fh) { 'FILEHISTORY_KEY_PRESENT'; $any=$true; $active=$true }; if (-not $any) { 'NO_BACKUP_CONFIG' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(
                    reason_codes::H25_BACKUP_CONFIG_UNREADABLE,
                ));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(
                    reason_codes::H25_BACKUP_CONFIG_UNREADABLE,
                ));
            }
            match parse_windows_backup_configuration(&stdout_text(&output)) {
                // Configuration only; execution and restorability are never inferred.
                Some(configured) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    DataQuality::Partial,
                    u32::from(configured),
                    output.stdout,
                )),
                None => Ok(Probe::unparsed(
                    output,
                    CapabilitySupport::AvailableVerified,
                )),
            }
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

pub(crate) fn probe_h26() -> Result<Probe, PortError> {
    Ok(Probe::static_support(CapabilitySupport::Declared))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_backup_configuration_distinguishes_absent_from_unparsed() {
        assert_eq!(
            parse_macos_backup_configuration("No destinations configured.\n"),
            Some(false)
        );
        assert_eq!(
            parse_macos_backup_configuration("Name : Backup\nKind : Local\n"),
            Some(true)
        );
        assert_eq!(
            parse_macos_backup_configuration("unexpected output\n"),
            None
        );
    }

    #[test]
    fn windows_backup_configuration_requires_an_explicit_task_or_key() {
        assert_eq!(
            parse_windows_backup_configuration("TASK|Ready\n"),
            Some(true)
        );
        assert_eq!(
            parse_windows_backup_configuration("TASK|Disabled\n"),
            Some(false)
        );
        assert_eq!(
            parse_windows_backup_configuration("FILEHISTORY_KEY_PRESENT\n"),
            Some(true)
        );
        assert_eq!(
            parse_windows_backup_configuration("NO_BACKUP_CONFIG\n"),
            Some(false)
        );
        assert_eq!(parse_windows_backup_configuration("ERROR\n"), None);
        assert_eq!(parse_windows_backup_configuration(""), None);
    }
}
