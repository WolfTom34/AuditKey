//! Bounded read-only collectors for module `M06` (`H19..H21`): external media and data traces.
//!
//! The collectors never open a file on a removable volume, never copy content, and never attribute
//! an action to a person. `H19` and `H21` are Windows-only in the corpus; macOS reports an explicit
//! non-applicability instead of an invented equivalent. `H20` has no documented non-privileged
//! policy source on macOS and stays explicitly unavailable there.

use crate::local_identity::stdout_text;
use crate::probe::{parse_reg_dword, run_probe, Probe};
use crate::reason_codes;
use aak_ports::{
    CancelToken, CapabilitySupport, DataQuality, ExecutionBudget, PortError, TargetOs,
};

/// Parses the minimized recent-items summary (`TOTAL|n` plus `extension|count` lines).
fn parse_recent_items_summary(text: &str) -> Option<u32> {
    let mut total = None;
    for line in text.lines() {
        let value = line.trim();
        if let Some(rest) = value.strip_prefix("TOTAL|") {
            total = rest.parse::<u32>().ok();
        }
    }
    total
}

pub(crate) fn probe_h19(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        // The corpus declares USBSTOR Windows-only; the registry key `na_on` list is empty, so the
        // collector itself carries the explicit non-applicability.
        TargetOs::MacOs => Ok(Probe::static_support(
            CapabilitySupport::NotApplicableWithReason { reason_code: 19 },
        )),
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "reg",
                &["query", r"HKLM\SYSTEM\CurrentControlSet\Enum\USBSTOR", "/s"],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H19_USBSTOR_UNREADABLE));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H19_USBSTOR_UNREADABLE));
            }
            // USBSTOR entries are historical indices only, never proof of use or copy.
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                DataQuality::Partial,
                1,
                output.stdout,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

pub(crate) fn probe_h20(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => Ok(Probe::unavailable(
            reason_codes::H20_MACOS_POLICY_SOURCE_ABSENT,
        )),
        TargetOs::Windows => {
            let Some(usbstor) = run_probe(
                "reg",
                &[
                    "query",
                    r"HKLM\SYSTEM\CurrentControlSet\Services\USBSTOR",
                    "/v",
                    "Start",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H20_POLICY_UNREADABLE));
            };
            if usbstor.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H20_POLICY_UNREADABLE));
            }
            // Removable-data BitLocker policy is optional; its absence is a valid "not configured".
            let fve = run_probe(
                "reg",
                &[
                    "query",
                    r"HKLM\SOFTWARE\Policies\Microsoft\FVE",
                    "/v",
                    "RDVDenyWriteAccess",
                ],
                budget,
                cancel,
            )?;
            let mut raw = usbstor.stdout.clone();
            if let Some(fve) = &fve {
                raw.extend_from_slice(b"\n");
                raw.extend_from_slice(&fve.stdout);
            }
            let start = parse_reg_dword(&stdout_text(&usbstor), "Start");
            let deny_write = fve
                .as_ref()
                .filter(|output| output.status_code == Some(0))
                .and_then(|output| parse_reg_dword(&stdout_text(output), "RDVDenyWriteAccess"));
            let Some(start) = start else {
                return Ok(Probe::unparsed(
                    usbstor,
                    CapabilitySupport::AvailableVerified,
                ));
            };
            let blocked = start == 4 || deny_write == Some(1);
            // Third-party endpoint policies are outside this local registry source.
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                DataQuality::Partial,
                u32::from(blocked),
                raw,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

pub(crate) fn probe_h21(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        // Jump Lists/recent items are Windows-only in the corpus.
        TargetOs::MacOs => Ok(Probe::static_support(
            CapabilitySupport::NotApplicableWithReason { reason_code: 21 },
        )),
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; try { $p=Join-Path $env:APPDATA 'Microsoft\\Windows\\Recent'; if (Test-Path $p) { $items=@(Get-ChildItem $p -File -ErrorAction SilentlyContinue); 'TOTAL|' + $items.Count; $items | Group-Object Extension | Sort-Object Name | ForEach-Object { $_.Name + '|' + $_.Count } } else { 'TOTAL|0' } } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(
                    reason_codes::H21_RECENT_ITEMS_UNREADABLE,
                ));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(
                    reason_codes::H21_RECENT_ITEMS_UNREADABLE,
                ));
            }
            match parse_recent_items_summary(&stdout_text(&output)) {
                // Minimized counts only: no document name, path, or content is returned.
                Some(_) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    DataQuality::Partial,
                    1,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_items_summary_requires_the_minimized_total_line() {
        assert_eq!(
            parse_recent_items_summary("TOTAL|42\n.pdf|10\n.docx|5\n"),
            Some(42)
        );
        assert_eq!(parse_recent_items_summary("TOTAL|0\n"), Some(0));
        assert_eq!(parse_recent_items_summary("document.pdf\n"), None);
        assert_eq!(parse_recent_items_summary("TOTAL|many\n"), None);
    }
}
