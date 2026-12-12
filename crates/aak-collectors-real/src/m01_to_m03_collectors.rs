//! Bounded read-only collectors for modules `M01..M08` (`H01..H26`) on macOS and Windows.
//!
//! Four axes remain explicitly separated: execution status (`CapabilitySupport`), data quality
//! (`DataQuality`), applicability (`NotApplicableWithReason`), and compliance conclusion (left to
//! the deterministic rules engine). No collector downloads updates, scans a repository, reboots,
//! installs software, reads a secret, or changes an OS setting.
//!
//! Invariant: a non-zero exit code, missing executable, unrecognized localized text, or unparsed
//! output never becomes a negative observation. It becomes `Unavailable` or `Unknown`/`Partial`.

use crate::local_identity::{detect_target_os, read_minimal_identity, stdout_text};
use crate::m04_identity_collectors::{probe_h10, probe_h12, probe_h13, probe_h14, probe_h15};
use crate::m05_exposure_collectors::{probe_h16, probe_h17, probe_h18};
use crate::m06_peripherals_collectors::{probe_h19, probe_h20, probe_h21};
use crate::m07_software_collectors::{probe_h22, probe_h24};
use crate::m08_backup_collectors::{probe_h25, probe_h26};
use crate::probe::{interpret, parse_true_false, run_probe, Probe};
use crate::reason_codes;
use crate::support_check::check_os_support;
use crate::update_check::{check_update_availability, UpdateAvailability};
use aak_ports::{
    sha256_digest, ArtifactKind, ArtifactRef, BoundedCollectorOutput, CancelToken,
    CapabilitySupport, DataQuality, EvidenceOrigin, EvidenceRef, ExecutionBudget,
    HostCollectorPort, HostControlId, LocalHostIdentity, OriginTag, PortError, TargetOs,
};
use std::path::Path;

/// Read-only real host collector for `H01..H26` (`M01..M08`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RealHostCollector {
    target_os: TargetOs,
}

impl RealHostCollector {
    /// Creates a collector for the explicit target OS (used by tests and the orchestrator).
    #[must_use]
    pub const fn for_os(target_os: TargetOs) -> Self {
        Self { target_os }
    }

    /// Creates a collector for the current OS.
    #[must_use]
    pub const fn detect() -> Self {
        Self {
            target_os: detect_target_os(),
        }
    }

    /// Returns the target OS of this collector.
    #[must_use]
    pub const fn target_os(self) -> TargetOs {
        self.target_os
    }
}

/// Bounded raw collector result, before persistence on `Clé A`.
///
/// The raw bytes are bounded by the collector budget and never exposed through UI projections.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RawCollectorOutput {
    /// Execution/capability status.
    pub support: CapabilitySupport,
    /// Data quality.
    pub quality: DataQuality,
    /// Normalized observation code.
    pub observation_code: u32,
    /// Raw bounded output (empty when the probe produced no evidence).
    pub raw: Vec<u8>,
    /// Provenance.
    pub origin: EvidenceOrigin,
}

/// Parses macOS `socketfilterfw --getglobalstate` strictly (`(State = 1)` vs `(State = 0)`).
#[must_use]
pub fn parse_socketfilter_state(text: &str) -> Option<bool> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("(state = 1)") {
        Some(true)
    } else if lower.contains("(state = 0)") {
        Some(false)
    } else {
        None
    }
}

/// Parses macOS `fdesetup status` (`FileVault is On.` / `FileVault is Off.`).
#[must_use]
pub fn parse_filevault_status(text: &str) -> Option<bool> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("filevault is on") {
        Some(true)
    } else if lower.contains("filevault is off") {
        Some(false)
    } else {
        None
    }
}

/// Parses Windows `Get-NetFirewallProfile | ConvertTo-Json` output.
///
/// Uses typed JSON rather than localized `netsh` labels.
#[must_use]
pub fn parse_windows_firewall_json(text: &str) -> Option<bool> {
    let value: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let profiles = value.as_array()?;
    let mut states = Vec::new();
    for profile in profiles {
        states.push(profile.get("Enabled")?.as_bool()?);
    }
    if states.len() == 3 {
        Some(states.iter().all(|enabled| *enabled))
    } else {
        None
    }
}

/// Parses Windows `Get-BitLockerVolume` JSON with the numeric `p` protection alias.
#[must_use]
pub fn parse_bitlocker_json(text: &str) -> Option<bool> {
    let value: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    match value.get("p")?.as_i64()? {
        1 => Some(true),
        0 => Some(false),
        _ => None,
    }
}

/// Parses `RealTimeProtectionEnabled|AntivirusSignatureAge` (days).
///
/// Returns `Some(true)` only when real-time protection is enabled and signatures are at most
/// seven days old.
#[must_use]
pub fn parse_realtime_signature_age(text: &str) -> Option<bool> {
    let (enabled, age) = text.trim().split_once('|')?;
    let enabled = enabled.trim().eq_ignore_ascii_case("true");
    let age = age.trim().parse::<u64>().ok()?;
    Some(enabled && age <= 7)
}

/// Parses Windows `manage-bde -status C:` (`Protection On` / `Protection Off`).
#[must_use]
pub fn parse_bde_protection(text: &str) -> Option<bool> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("protection on") {
        Some(true)
    } else if lower.contains("protection off") {
        Some(false)
    } else {
        None
    }
}

/// Parses Windows `netsh advfirewall show allprofiles state`; requires exactly 3 recognized profiles.
#[must_use]
pub fn parse_netsh_firewall(text: &str) -> Option<bool> {
    let mut states = Vec::new();
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(pos) = lower.find("state") {
            let tail = &lower[pos + 5..];
            if tail.contains("on") && !tail.contains("off") {
                states.push(true);
            } else if tail.contains("off") {
                states.push(false);
            }
        }
    }
    if states.len() == 3 {
        Some(states.iter().all(|value| *value))
    } else {
        None
    }
}

fn probe_h01(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    let args: &[&str] = match os {
        TargetOs::MacOs => &[],
        TargetOs::Windows => &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "$os = Get-CimInstance Win32_OperatingSystem; $os.Caption + '|' + $os.Version + '|' + $os.BuildNumber",
        ],
        TargetOs::Other => return Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    };
    let program = if os == TargetOs::MacOs {
        "sw_vers"
    } else {
        "powershell"
    };
    let Some(output) = run_probe(program, args, budget, cancel)? else {
        return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
    };
    if output.status_code != Some(0) {
        return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
    }
    if stdout_text(&output).trim().is_empty() {
        return Ok(Probe::unparsed(
            output,
            CapabilitySupport::AvailableVerified,
        ));
    }
    Ok(Probe {
        support: CapabilitySupport::AvailableVerified,
        quality: DataQuality::Valid,
        observation_code: 1,
        raw: output.stdout,
    })
}

fn probe_h03(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        // Corpus: macOS pending-reboot is `unknown` by default; no invented value.
        TargetOs::MacOs => Ok(Probe::unavailable(reason_codes::H03_MACOS_UNKNOWN)),
        TargetOs::Windows => {
            let Some(key1) = run_probe(
                "reg",
                &[
                    "query",
                    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            let Some(key2) = run_probe(
                "reg",
                &[
                    "query",
                    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            let mut raw = key1.stdout;
            raw.extend_from_slice(&key2.stdout);
            let codes = [key1.status_code, key2.status_code];
            if codes.contains(&Some(0)) {
                return Ok(Probe {
                    support: CapabilitySupport::AvailableVerified,
                    quality: DataQuality::Valid,
                    observation_code: 0,
                    raw,
                });
            }
            if codes.iter().all(|code| *code == Some(1)) {
                return Ok(Probe {
                    support: CapabilitySupport::AvailableVerified,
                    quality: DataQuality::Valid,
                    observation_code: 1,
                    raw,
                });
            }
            Ok(Probe::unavailable(reason_codes::H03_REG_ACCESS_FAILED))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

fn probe_h04(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    let args: &[&str] = match os {
        TargetOs::MacOs => &["--history"],
        TargetOs::Windows => &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-HotFix | Select-Object -First 10 | Out-String",
        ],
        TargetOs::Other => return Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    };
    let program = if os == TargetOs::MacOs {
        "softwareupdate"
    } else {
        "powershell"
    };
    let Some(output) = run_probe(program, args, budget, cancel)? else {
        return Ok(Probe::unavailable(
            reason_codes::H04_LOCAL_HISTORY_UNREADABLE,
        ));
    };
    if output.status_code != Some(0) {
        return Ok(Probe::unavailable(
            reason_codes::H04_LOCAL_HISTORY_UNREADABLE,
        ));
    }
    // Local history only: readable state is `Partial` with code `2` (no compliance claim);
    // no offline baseline can prove "up to date".
    if stdout_text(&output).trim().is_empty() {
        return Ok(Probe::unparsed(
            output,
            CapabilitySupport::AvailableVerified,
        ));
    }
    Ok(Probe {
        support: CapabilitySupport::AvailableVerified,
        quality: DataQuality::Partial,
        observation_code: 2,
        raw: output.stdout,
    })
}

fn probe_h05(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(output) = run_probe(
                "/usr/libexec/ApplicationFirewall/socketfilterfw",
                &["--getglobalstate"],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            Ok(interpret(
                output,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                parse_socketfilter_state,
            ))
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; Get-NetFirewallProfile | Select-Object Name,Enabled | ConvertTo-Json -Compress",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            Ok(interpret(
                output,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                parse_windows_firewall_json,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

fn probe_h06(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let path = "/Library/Apple/System/Library/CoreServices/XProtect.bundle";
            let present = Path::new(path).exists();
            // Non-detection never proves absence on macOS (`partial_v1`).
            let raw = format!("xprotect_bundle_present={present}").into_bytes();
            Ok(Probe {
                support: CapabilitySupport::AvailableVerified,
                quality: DataQuality::Partial,
                observation_code: u32::from(present),
                raw,
            })
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; try { if ((Get-MpComputerStatus).AntivirusEnabled -and (Get-MpComputerStatus).AMServiceEnabled) { 'True' } else { 'False' } } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            Ok(interpret(
                output,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                parse_true_false,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

fn probe_h07(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let path = "/Library/Apple/System/Library/CoreServices/XProtect.bundle";
            let present = std::path::Path::new(path).exists();
            let age_days = std::fs::metadata(path)
                .ok()
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|modified| {
                    std::time::SystemTime::now()
                        .duration_since(modified)
                        .ok()
                        .map(|duration| duration.as_secs() / 86_400)
                });
            let raw =
                format!("xprotect_bundle_present={present};age_days={age_days:?}").into_bytes();
            Ok(Probe {
                support: CapabilitySupport::AvailableVerified,
                quality: DataQuality::Partial,
                observation_code: match age_days {
                    Some(age) if age <= 7 => 1,
                    Some(_) => 2,
                    None => 0,
                },
                raw,
            })
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; try { $s=Get-MpComputerStatus; '{0}|{1}' -f $s.RealTimeProtectionEnabled,$s.AntivirusSignatureAge } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            Ok(interpret(
                output,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                parse_realtime_signature_age,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

fn probe_h08(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(output) = run_probe("fdesetup", &["status"], budget, cancel)? else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            Ok(interpret(
                output,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                parse_filevault_status,
            ))
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; try { Get-BitLockerVolume -MountPoint 'C:' | Select-Object @{n='p';e={[int]$_.ProtectionStatus}} | ConvertTo-Json -Compress } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            Ok(interpret(
                output,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                parse_bitlocker_json,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

/// Parses the two macOS `system_profiler` sections used by `H09`.
///
/// Returns `(secure_boot_present, chip_present)`. Only the English schema keys are
/// interpreted; localized values are preserved as redacted raw evidence and never turned
/// into a compliance verdict.
#[must_use]
pub fn parse_macos_h09_json(text: &str) -> Option<(bool, bool)> {
    macos_h09_redacted_evidence(text).map(|(secure_boot, chip, _)| (secure_boot, chip))
}

/// Extracts only the informative `H09` fields, never serial numbers, UUIDs or UDIDs.
fn macos_h09_redacted_evidence(text: &str) -> Option<(bool, bool, Vec<u8>)> {
    let value: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let ibridge = value.get("SPiBridgeDataType")?.as_array()?.first()?;
    let hardware = value.get("SPHardwareDataType")?.as_array()?.first()?;
    let secure_boot = ibridge
        .get("ibridge_secure_boot")
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let chip = hardware
        .get("chip_type")
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let mut object = serde_json::Map::new();
    if let Some(value) = secure_boot {
        object.insert("secure_boot".to_owned(), serde_json::Value::from(value));
    }
    if let Some(value) = chip {
        object.insert("chip_type".to_owned(), serde_json::Value::from(value));
    }
    let raw = serde_json::to_vec(&object).ok()?;
    Some((secure_boot.is_some(), chip.is_some(), raw))
}

fn probe_h09(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(output) = run_probe(
                "system_profiler",
                &["SPiBridgeDataType", "SPHardwareDataType", "-json"],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            }
            let text = stdout_text(&output);
            let Some((secure_boot, chip, raw)) = macos_h09_redacted_evidence(&text) else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            let (quality, observation_code) = match (secure_boot, chip) {
                (true, true) => (DataQuality::Valid, 1),
                (true, false) => (DataQuality::Partial, 1),
                (false, _) => (DataQuality::Partial, 0),
            };
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                quality,
                observation_code,
                raw,
            ))
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; try { if (Confirm-SecureBootUEFI) { 'True' } else { 'False' } } catch { if ($_.Exception.Message -match 'not supported|non pris en charge') { 'NOT_UEFI' } else { 'ERROR' } }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::PROBE_EXEC_FAILED));
            }
            let text = stdout_text(&output);
            if text.trim().eq_ignore_ascii_case("NOT_UEFI") {
                return Ok(Probe::static_support(
                    CapabilitySupport::NotApplicableWithReason {
                        reason_code: reason_codes::H09_NOT_UEFI,
                    },
                ));
            }
            Ok(interpret(
                output,
                CapabilitySupport::AvailableVerified,
                DataQuality::Partial,
                parse_true_false,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

fn probe_h02(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    let now_utc_s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let observation = check_os_support(os, now_utc_s, budget, cancel)?;
    Ok(Probe {
        support: observation.support,
        quality: observation.quality,
        observation_code: observation.observation_code,
        raw: observation.raw,
    })
}

fn probe(
    control: HostControlId,
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match control {
        HostControlId::H01 => probe_h01(os, budget, cancel),
        HostControlId::H02 => probe_h02(os, budget, cancel),
        HostControlId::H03 => probe_h03(os, budget, cancel),
        HostControlId::H04 => probe_h04(os, budget, cancel),
        HostControlId::H05 => probe_h05(os, budget, cancel),
        HostControlId::H06 => probe_h06(os, budget, cancel),
        HostControlId::H07 => probe_h07(os, budget, cancel),
        HostControlId::H08 => probe_h08(os, budget, cancel),
        HostControlId::H09 => probe_h09(os, budget, cancel),
        HostControlId::H10 => probe_h10(os, budget, cancel),
        HostControlId::H11 => Ok(Probe::static_support(
            CapabilitySupport::SpecifiedNotDelivered,
        )),
        HostControlId::H12 => probe_h12(os, budget, cancel),
        HostControlId::H13 => probe_h13(os, budget, cancel),
        HostControlId::H14 => probe_h14(os, budget, cancel),
        HostControlId::H15 => probe_h15(os, budget, cancel),
        HostControlId::H16 => probe_h16(os, budget, cancel),
        HostControlId::H17 => probe_h17(os, budget, cancel),
        HostControlId::H18 => probe_h18(os, budget, cancel),
        HostControlId::H19 => probe_h19(os, budget, cancel),
        HostControlId::H20 => probe_h20(os, budget, cancel),
        HostControlId::H21 => probe_h21(os, budget, cancel),
        HostControlId::H22 => probe_h22(os, budget, cancel),
        HostControlId::H23 => Ok(Probe::unavailable(1123)),
        HostControlId::H24 => probe_h24(os, budget, cancel),
        HostControlId::H25 => probe_h25(os, budget, cancel),
        HostControlId::H26 => probe_h26(),
    }
}

/// Builds an evidence descriptor for bounded raw bytes.
///
/// Invariant: `revision: 0` means "captured but not yet committed on `Clé A`"; Phase 7 persists the
/// payload and replaces this descriptor with the store-returned revision. Empty raw payloads use a
/// zero digest and `len_kb: 0` instead of pretending to be `sha256("")`.
fn evidence_ref(raw: &[u8]) -> EvidenceRef {
    if raw.is_empty() {
        return ArtifactRef {
            sha256: [0u8; 32],
            revision: 0,
            len_kb: 0,
            origin_tag: OriginTag::Real,
            kind: ArtifactKind::HostEvidence,
        };
    }
    let len_kb = u16::try_from(raw.len().saturating_add(1023) / 1024).unwrap_or(u16::MAX);
    ArtifactRef {
        sha256: sha256_digest(raw),
        revision: 0,
        len_kb,
        origin_tag: OriginTag::Real,
        kind: ArtifactKind::HostEvidence,
    }
}

impl RealHostCollector {
    /// Runs the read-only M01 update availability probe (`H04-A`).
    ///
    /// # Errors
    /// Returns [`PortError`] for cancellation, budget exhaustion, or process execution failure.
    pub fn check_update_availability(
        &self,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<UpdateAvailability, PortError> {
        check_update_availability(self.target_os, budget, cancel)
    }

    /// Collects a bounded raw output for a real host control, before `EvidenceSink` persistence.
    ///
    /// # Errors
    /// Returns [`PortError`] on cancellation, budget exhaustion, or probe failure.
    pub fn collect_host_control_raw(
        &self,
        control: HostControlId,
        _elevated: bool,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<RawCollectorOutput, PortError> {
        if cancel.is_cancelled() {
            return Err(PortError::CancelledBySupervisor);
        }
        if budget.timeout_ms == 0 || budget.max_output_bytes == 0 {
            return Err(PortError::BudgetExceeded);
        }
        let declared = self.capability_support(control, self.target_os);
        if !matches!(
            declared,
            CapabilitySupport::AvailableVerified | CapabilitySupport::ImplementedUntested
        ) {
            let probe = Probe::static_support(declared);
            return Ok(RawCollectorOutput {
                support: probe.support,
                quality: probe.quality,
                observation_code: probe.observation_code,
                raw: probe.raw,
                origin: EvidenceOrigin::Real,
            });
        }
        let mut probe = probe(control, self.target_os, budget, cancel)?;
        if matches!(declared, CapabilitySupport::ImplementedUntested)
            && matches!(probe.support, CapabilitySupport::AvailableVerified)
        {
            probe.support = CapabilitySupport::ImplementedUntested;
        }
        Ok(RawCollectorOutput {
            support: probe.support,
            quality: probe.quality,
            observation_code: probe.observation_code,
            raw: probe.raw,
            origin: EvidenceOrigin::Real,
        })
    }
}

impl HostCollectorPort for RealHostCollector {
    fn capability_support(&self, control: HostControlId, os: TargetOs) -> CapabilitySupport {
        if os == TargetOs::Other {
            return CapabilitySupport::Unavailable {
                reason_code: reason_codes::UNSUPPORTED_OS,
            };
        }
        match control {
            HostControlId::H02 => CapabilitySupport::ImplementedUntested,
            HostControlId::H11 => CapabilitySupport::SpecifiedNotDelivered,
            HostControlId::H23 => CapabilitySupport::Unavailable { reason_code: 1123 },
            HostControlId::H26 => CapabilitySupport::Declared,
            HostControlId::H03 if os == TargetOs::MacOs => CapabilitySupport::Unavailable {
                reason_code: reason_codes::H03_MACOS_UNKNOWN,
            },
            HostControlId::H09 if os == TargetOs::MacOs => CapabilitySupport::ImplementedUntested,
            HostControlId::H15 if os == TargetOs::MacOs => {
                CapabilitySupport::NotApplicableWithReason { reason_code: 15 }
            }
            HostControlId::H19 if os == TargetOs::MacOs => {
                CapabilitySupport::NotApplicableWithReason { reason_code: 19 }
            }
            HostControlId::H21 if os == TargetOs::MacOs => {
                CapabilitySupport::NotApplicableWithReason { reason_code: 21 }
            }
            HostControlId::H20 if os == TargetOs::MacOs => CapabilitySupport::Unavailable {
                reason_code: reason_codes::H20_MACOS_POLICY_SOURCE_ABSENT,
            },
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
            | HostControlId::H25 => CapabilitySupport::ImplementedUntested,
        }
    }

    fn read_minimal_local_identity(
        &self,
        budget: ExecutionBudget,
    ) -> Result<LocalHostIdentity, PortError> {
        // `HostCollectorPort` does not accept a cancellation token for HST01; the supervisor must
        // keep this probe short (budget-bounded) and preempt at the operation boundary.
        read_minimal_identity(self.target_os, budget, &CancelToken::default())
    }

    fn collect_host_control(
        &self,
        control: HostControlId,
        _elevated: bool,
        budget: ExecutionBudget,
        cancel: &CancelToken,
    ) -> Result<BoundedCollectorOutput, PortError> {
        let raw = self.collect_host_control_raw(control, _elevated, budget, cancel)?;
        Ok(BoundedCollectorOutput {
            evidence_ref: evidence_ref(&raw.raw),
            support: raw.support,
            quality: raw.quality,
            origin: raw.origin,
            observation_code: raw.observation_code,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_h09_parser_reads_schema_keys_without_localized_verdict() {
        let both = r#"{
            "SPiBridgeDataType": [{"ibridge_secure_boot": "Sécurité maximale"}],
            "SPHardwareDataType": [{"chip_type": "Apple M3 Pro"}]
        }"#;
        assert_eq!(parse_macos_h09_json(both), Some((true, true)));

        let secure_boot_only = r#"{
            "SPiBridgeDataType": [{"ibridge_secure_boot": "Full Security"}],
            "SPHardwareDataType": [{}]
        }"#;
        assert_eq!(parse_macos_h09_json(secure_boot_only), Some((true, false)));

        let chip_only = r#"{
            "SPiBridgeDataType": [{}],
            "SPHardwareDataType": [{"chip_type": "Apple M3 Pro"}]
        }"#;
        assert_eq!(parse_macos_h09_json(chip_only), Some((false, true)));
    }

    #[test]
    fn macos_h09_parser_rejects_malformed_or_missing_sections() {
        assert_eq!(parse_macos_h09_json("not json"), None);
        assert_eq!(parse_macos_h09_json("{}"), None);
        assert_eq!(
            parse_macos_h09_json(r#"{"SPiBridgeDataType": [], "SPHardwareDataType": []}"#),
            None
        );
        assert_eq!(
            parse_macos_h09_json(r#"{"SPiBridgeDataType": [{}], "SPHardwareDataType": [{}]}"#),
            Some((false, false))
        );
    }

    #[test]
    fn macos_h09_evidence_redacts_serial_uuid_and_udid() {
        let text = r#"{
            "SPiBridgeDataType": [{
                "ibridge_secure_boot": "Sécurité maximale",
                "ibridge_boot_uuid": "BOOT-UUID-SHOULD-NOT-LEAK"
            }],
            "SPHardwareDataType": [{
                "chip_type": "Apple M3 Pro",
                "serial_number": "SERIAL-SHOULD-NOT-LEAK",
                "platform_UUID": "UUID-SHOULD-NOT-LEAK",
                "provisioning_UDID": "UDID-SHOULD-NOT-LEAK"
            }]
        }"#;
        let (secure_boot, chip, raw) =
            macos_h09_redacted_evidence(text).expect("redacted evidence");
        assert!(secure_boot && chip);
        let raw = String::from_utf8(raw).expect("utf8");
        assert!(raw.contains("secure_boot"));
        assert!(raw.contains("chip_type"));
        for forbidden in [
            "SERIAL-SHOULD-NOT-LEAK",
            "UUID-SHOULD-NOT-LEAK",
            "UDID-SHOULD-NOT-LEAK",
            "BOOT-UUID-SHOULD-NOT-LEAK",
            "ibridge_boot_uuid",
        ] {
            assert!(!raw.contains(forbidden), "leaked {forbidden}");
        }
    }

    #[test]
    fn macos_h03_h20_remain_unavailable_without_a_reliable_source() {
        let collector = RealHostCollector::for_os(TargetOs::MacOs);
        assert_eq!(
            collector.capability_support(HostControlId::H03, TargetOs::MacOs),
            CapabilitySupport::Unavailable {
                reason_code: reason_codes::H03_MACOS_UNKNOWN
            }
        );
        assert_eq!(
            collector.capability_support(HostControlId::H20, TargetOs::MacOs),
            CapabilitySupport::Unavailable {
                reason_code: reason_codes::H20_MACOS_POLICY_SOURCE_ABSENT
            }
        );
    }

    #[test]
    fn macos_h09_support_is_implemented_untested() {
        let collector = RealHostCollector::for_os(TargetOs::MacOs);
        assert_eq!(
            collector.capability_support(HostControlId::H09, TargetOs::MacOs),
            CapabilitySupport::ImplementedUntested
        );
    }
}
