//! Bounded read-only collectors for module `M05` (`H16..H18`): local exposure inventory.
//!
//! These collectors list local sockets, shares, and active TCP connections. They never scan a
//! remote network, mount or browse a share, resolve a reputation, or qualify a connection as
//! suspicious. Listening locally is not proof of network accessibility.

use crate::local_identity::{stdout_text, CommandOutput};
use crate::probe::{run_probe, Probe};
use crate::reason_codes;
use aak_ports::{
    CancelToken, CapabilitySupport, DataQuality, ExecutionBudget, PortError, TargetOs,
};

fn merge_outputs(outputs: &[&CommandOutput]) -> Vec<u8> {
    let mut raw = Vec::new();
    for output in outputs {
        if !raw.is_empty() {
            raw.extend_from_slice(b"\n---\n");
        }
        raw.extend_from_slice(&output.stdout);
    }
    raw
}

pub(crate) fn probe_h16(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let tcp = run_probe("lsof", &["-nP", "-iTCP", "-sTCP:LISTEN"], budget, cancel)?;
            let udp = run_probe("lsof", &["-nP", "-iUDP"], budget, cancel)?;
            let successful = [tcp.as_ref(), udp.as_ref()]
                .into_iter()
                .flatten()
                .filter(|output| matches!(output.status_code, Some(0) | Some(1)))
                .collect::<Vec<_>>();
            if successful.is_empty() {
                return Ok(Probe::unavailable(reason_codes::H16_SOCKETS_UNREADABLE));
            }
            let quality = if successful.len() == 2 {
                DataQuality::Valid
            } else {
                DataQuality::Partial
            };
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                quality,
                1,
                merge_outputs(&successful),
            ))
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; try { Get-NetTCPConnection -State Listen | ForEach-Object { 'TCP|' + $_.LocalAddress + '|' + $_.LocalPort + '|' + $_.OwningProcess }; Get-NetUDPEndpoint | ForEach-Object { 'UDP|' + $_.LocalAddress + '|' + $_.LocalPort + '|' + $_.OwningProcess } } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H16_SOCKETS_UNREADABLE));
            };
            if output.status_code != Some(0) || stdout_text(&output).trim() == "ERROR" {
                return Ok(Probe::unavailable(reason_codes::H16_SOCKETS_UNREADABLE));
            }
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                1,
                output.stdout,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

pub(crate) fn probe_h17(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(output) = run_probe("sharing", &["-l", "-f", "json"], budget, cancel)? else {
                return Ok(Probe::unavailable(reason_codes::H17_SHARES_UNREADABLE));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H17_SHARES_UNREADABLE));
            }
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                1,
                output.stdout,
            ))
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; try { Get-SmbShare | ForEach-Object { $_.Name + '|' + $_.Description } } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H17_SHARES_UNREADABLE));
            };
            if output.status_code != Some(0) || stdout_text(&output).trim() == "ERROR" {
                return Ok(Probe::unavailable(reason_codes::H17_SHARES_UNREADABLE));
            }
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                1,
                output.stdout,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

pub(crate) fn probe_h18(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(output) = run_probe(
                "lsof",
                &["-nP", "-iTCP", "-sTCP:ESTABLISHED"],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H18_CONNECTIONS_UNREADABLE));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H18_CONNECTIONS_UNREADABLE));
            }
            // TCP-only snapshot: UDP has no connection state and is deliberately not inferred.
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                DataQuality::Partial,
                1,
                output.stdout,
            ))
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; try { Get-NetTCPConnection -State Established | ForEach-Object { 'TCP|' + $_.LocalAddress + '|' + $_.RemoteAddress + '|' + $_.LocalPort + '|' + $_.RemotePort + '|' + $_.OwningProcess } } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(
                    reason_codes::H18_CONNECTIONS_UNREADABLE,
                ));
            };
            if output.status_code != Some(0) || stdout_text(&output).trim() == "ERROR" {
                return Ok(Probe::unavailable(reason_codes::H18_CONNECTIONS_UNREADABLE));
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merged_raw_evidence_keeps_explicit_separators() {
        let first = CommandOutput {
            status_code: Some(0),
            stdout: b"tcp".to_vec(),
        };
        let second = CommandOutput {
            status_code: Some(0),
            stdout: b"udp".to_vec(),
        };
        assert_eq!(merge_outputs(&[&first, &second]), b"tcp\n---\nudp");
    }
}
