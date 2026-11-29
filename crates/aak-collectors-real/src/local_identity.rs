//! Minimal local host identity (`HST01`) and bounded, shell-free command execution.
//!
//! Every command is invoked directly with fixed arguments (`std::process::Command`, never a shell),
//! under an explicit [`ExecutionBudget`] (timeout + max output bytes) and a cooperative
//! [`CancelToken`]. Collected values are hashed before leaving this module; raw hostnames and
//! hardware serials are never persisted in the identity struct.
//!
//! Invariant: a command that fails to execute or exits non-zero never produces a negative security
//! observation. Callers must check the exit code before interpreting stdout.

use aak_ports::{
    sha256_digest, CancelToken, EvidenceOrigin, ExecutionBudget, LocalHostIdentity, PortError,
    TargetOs,
};
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// Result of a bounded command execution.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CommandOutput {
    /// Process exit code (`None` if the process was terminated by a signal).
    pub status_code: Option<i32>,
    /// Captured stdout bytes, bounded by `budget.max_output_bytes`.
    pub stdout: Vec<u8>,
}

/// Detects the current target OS for the first real slice.
#[must_use]
pub const fn detect_target_os() -> TargetOs {
    if cfg!(target_os = "macos") {
        TargetOs::MacOs
    } else if cfg!(windows) {
        TargetOs::Windows
    } else {
        TargetOs::Other
    }
}

fn join_reader(
    reader: thread::JoinHandle<Result<Vec<u8>, PortError>>,
) -> Result<Vec<u8>, PortError> {
    let start = Instant::now();
    while !reader.is_finished() {
        // The child has already exited; this only drains its pipes. 250 ms was too tight under
        // parallel test load and silently degraded controls, so keep a wider margin.
        if start.elapsed() >= Duration::from_millis(2_000) {
            return Err(PortError::CapabilityUnavailable(5));
        }
        thread::sleep(Duration::from_millis(5));
    }
    reader
        .join()
        .map_err(|_| PortError::CapabilityUnavailable(4))?
}

fn windows_system32(executable: &str) -> String {
    // Never derive system paths from the caller-controlled environment.
    format!("C:\\Windows\\System32\\{executable}")
}

fn windows_powershell() -> String {
    "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe".to_owned()
}

/// Resolves catalogued tools to absolute paths so `PATH`/current-directory hijacking cannot occur.
fn resolve_program(program: &str) -> Option<String> {
    if program.contains('/') || program.contains('\\') {
        return match program {
            "/usr/libexec/ApplicationFirewall/socketfilterfw" => Some(program.to_owned()),
            _ => None,
        };
    }
    match program {
        // Fixed-script remediations only: callers pass constant macOS plans, never free text.
        "sh" => Some("/bin/sh".to_owned()),
        "launchctl" => Some("/bin/launchctl".to_owned()),
        "osascript" => Some("/usr/bin/osascript".to_owned()),
        "id" => Some("/usr/bin/id".to_owned()),
        "hostname" => Some(if cfg!(windows) {
            windows_system32("hostname.exe")
        } else {
            "/bin/hostname".to_owned()
        }),
        "sw_vers" => Some("/usr/bin/sw_vers".to_owned()),
        "ioreg" => Some("/usr/sbin/ioreg".to_owned()),
        "ifconfig" => Some("/sbin/ifconfig".to_owned()),
        "softwareupdate" => Some("/usr/sbin/softwareupdate".to_owned()),
        "defaults" => Some("/usr/bin/defaults".to_owned()),
        "fdesetup" => Some("/usr/bin/fdesetup".to_owned()),
        "system_profiler" => Some("/usr/sbin/system_profiler".to_owned()),
        "dscl" => Some("/usr/bin/dscl".to_owned()),
        "pwpolicy" => Some("/usr/bin/pwpolicy".to_owned()),
        "sysadminctl" => Some("/usr/sbin/sysadminctl".to_owned()),
        "lsof" => Some("/usr/sbin/lsof".to_owned()),
        "sharing" => Some("/usr/sbin/sharing".to_owned()),
        "tmutil" => Some("/usr/bin/tmutil".to_owned()),
        "mdfind" => Some("/usr/bin/mdfind".to_owned()),
        "powershell" => Some(windows_powershell()),
        "reg" => Some(windows_system32("reg.exe")),
        "netsh" => Some(windows_system32("netsh.exe")),
        "manage-bde" => Some(windows_system32("manage-bde.exe")),
        "getmac" => Some(windows_system32("getmac.exe")),
        "ipconfig" => Some(windows_system32("ipconfig.exe")),
        "arp" => Some("/usr/sbin/arp".to_owned()),
        "route" => Some("/sbin/route".to_owned()),
        "ping" => Some(if cfg!(windows) {
            windows_system32("ping.exe")
        } else {
            "/sbin/ping".to_owned()
        }),
        "dscacheutil" => Some("/usr/bin/dscacheutil".to_owned()),
        "networksetup" => Some("/usr/sbin/networksetup".to_owned()),
        "tcpdump" => Some("/usr/sbin/tcpdump".to_owned()),
        "smbutil" => Some("/usr/bin/smbutil".to_owned()),
        "showmount" => Some("/usr/bin/showmount".to_owned()),
        "openssl" => Some("/usr/bin/openssl".to_owned()),
        _ => None,
    }
}

/// Executes `program` with fixed `args` under `budget`, without any shell.
///
/// Cancellation is polled every 5 ms while the child runs. Output over `max_output_bytes` kills the
/// child immediately and returns [`PortError::BudgetExceeded`].
///
/// # Errors
/// - [`PortError::BudgetExceeded`] if the timeout elapses or output exceeds `max_output_bytes`.
/// - [`PortError::CancelledBySupervisor`] if `cancel.is_cancelled()` becomes set.
/// - [`PortError::CapabilityUnavailable`] if the executable cannot be spawned or stdout cannot be read.
pub(crate) fn run_bounded_command(
    program: &str,
    args: &[&str],
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<CommandOutput, PortError> {
    run_bounded_command_impl(program, args, budget, cancel, false)
}

/// Executes `program` like [`run_bounded_command`] and appends bounded `stderr` to stdout.
///
/// Only probes whose native tool writes its effective result to `stderr` (for example
/// `sysadminctl -screenLock status`) use this variant. The merged payload is still bounded by
/// `max_output_bytes`; overflow is never silently truncated.
pub(crate) fn run_bounded_command_merged(
    program: &str,
    args: &[&str],
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<CommandOutput, PortError> {
    run_bounded_command_impl(program, args, budget, cancel, true)
}

fn run_bounded_command_impl(
    program: &str,
    args: &[&str],
    budget: ExecutionBudget,
    cancel: &CancelToken,
    merge_stderr: bool,
) -> Result<CommandOutput, PortError> {
    if cancel.is_cancelled() {
        return Err(PortError::CancelledBySupervisor);
    }
    if budget.timeout_ms == 0 || budget.max_output_bytes == 0 {
        return Err(PortError::BudgetExceeded);
    }
    let resolved = resolve_program(program).ok_or(PortError::CapabilityUnavailable(7))?;
    let mut command = Command::new(resolved);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(if merge_stderr {
            Stdio::piped()
        } else {
            Stdio::null()
        });
    let mut child = command
        .spawn()
        .map_err(|_| PortError::CapabilityUnavailable(1))?;
    let stdout = child
        .stdout
        .take()
        .ok_or(PortError::CapabilityUnavailable(2))?;
    let stderr = if merge_stderr {
        Some(
            child
                .stderr
                .take()
                .ok_or(PortError::CapabilityUnavailable(2))?,
        )
    } else {
        None
    };
    let max_bytes = budget.max_output_bytes as usize;
    let overflow = Arc::new(AtomicBool::new(false));
    let reader = spawn_bounded_reader(stdout, max_bytes, Arc::clone(&overflow));
    let mut stderr_reader =
        stderr.map(|stream| spawn_bounded_reader(stream, max_bytes, overflow.clone()));
    let start = Instant::now();
    let timeout = Duration::from_millis(u64::from(budget.timeout_ms));
    let status = loop {
        if cancel.is_cancelled() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(PortError::CancelledBySupervisor);
        }
        if overflow.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = reader.join();
            if let Some(stderr_reader) = stderr_reader.take() {
                let _ = stderr_reader.join();
            }
            return Err(PortError::BudgetExceeded);
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(PortError::BudgetExceeded);
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(PortError::CapabilityUnavailable(3));
            }
        }
    };
    let mut stdout = join_reader(reader)?;
    if let Some(stderr_reader) = stderr_reader {
        let stderr = join_reader(stderr_reader)?;
        if !stderr.is_empty() {
            if !stdout.is_empty() {
                stdout.push(b'\n');
            }
            stdout.extend_from_slice(&stderr);
        }
    }
    if stdout.len() > max_bytes {
        return Err(PortError::BudgetExceeded);
    }
    Ok(CommandOutput {
        status_code: status.code(),
        stdout,
    })
}

fn spawn_bounded_reader(
    stream: impl Read + Send + 'static,
    max_bytes: usize,
    overflow: Arc<AtomicBool>,
) -> thread::JoinHandle<Result<Vec<u8>, PortError>> {
    thread::spawn(move || -> Result<Vec<u8>, PortError> {
        let mut buf = Vec::new();
        let mut limited = stream.take(
            u64::try_from(max_bytes)
                .unwrap_or(u64::MAX)
                .saturating_add(1),
        );
        limited
            .read_to_end(&mut buf)
            .map_err(|_| PortError::CapabilityUnavailable(6))?;
        if buf.len() > max_bytes {
            overflow.store(true, Ordering::Relaxed);
        }
        Ok(buf)
    })
}

/// Converts bounded stdout to lossy UTF-8 text (never panics on invalid bytes).
#[must_use]
pub fn stdout_text(output: &CommandOutput) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Hashes a text value to a stable 64-bit identifier (first 8 bytes of SHA-256).
#[must_use]
pub fn stable_hash64(value: &str) -> u64 {
    let digest = sha256_digest(value.trim().as_bytes());
    u64::from_be_bytes([
        digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
    ])
}

fn parse_mac_field(field: &str) -> Option<[u8; 6]> {
    let candidate = field.trim_matches(|c: char| c == '"' || c == '\'');
    let mac = aak_ports::parse_mac_address(candidate)?;
    (mac != [0u8; 6]).then_some(mac)
}

/// Extracts the first 17-character `xx:xx:xx:xx:xx:xx` or `xx-xx-...` MAC address.
///
/// Handles comma-separated Windows `getmac /fo csv` fields and space-separated `ifconfig` output.
#[must_use]
pub fn parse_first_mac(text: &str) -> Option<[u8; 6]> {
    text.split(|c: char| c == ',' || c.is_whitespace())
        .find_map(parse_mac_field)
}

/// Extracts the first non-loopback, non-link-local IPv4 address from `ifconfig`/`ipconfig` output.
///
/// Returns `None` when no usable IPv4 exists (e.g. IPv6-only host); callers must not substitute a
/// fabricated address. `169.254.0.0/16` autoconfiguration addresses are ignored.
#[must_use]
pub fn parse_first_ipv4(text: &str) -> Option<[u8; 4]> {
    for line in text.lines() {
        let line = line.trim();
        let candidate = if let Some(rest) = line.strip_prefix("inet ") {
            rest.split_whitespace().next()
        } else if let Some(pos) = line.find("IPv4 Address") {
            line[pos..].split(':').nth(1).map(str::trim)
        } else {
            None
        };
        let Some(candidate) = candidate else { continue };
        let candidate = candidate.split('(').next().unwrap_or(candidate);
        let candidate = candidate.trim_matches(|c: char| c == '(' || c == ')' || c == ',');
        let octets: Vec<&str> = candidate.split('.').collect();
        if octets.len() != 4 {
            continue;
        }
        let mut ip = [0u8; 4];
        let mut valid = true;
        for (i, octet) in octets.iter().enumerate() {
            match octet.parse::<u8>() {
                Ok(v) => ip[i] = v,
                Err(_) => {
                    valid = false;
                    break;
                }
            }
        }
        if valid && ip != [127, 0, 0, 1] && ip != [0, 0, 0, 0] && !(ip[0] == 169 && ip[1] == 254) {
            return Some(ip);
        }
    }
    None
}

/// Extracts a quoted value after `key = "..."` on a single line (e.g. `"IOPlatformUUID" = "..."`).
///
/// Parsing is line-bounded so a key mentioned in a header cannot capture a later assignment.
#[must_use]
pub fn parse_quoted_value(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let Some(pos) = line.find(key) else { continue };
        let rest = &line[pos + key.len()..];
        let Some(equals) = rest.find('=') else {
            continue;
        };
        let rest = &rest[equals + 1..];
        let Some(first_quote) = rest.find('"') else {
            continue;
        };
        let rest = &rest[first_quote + 1..];
        let Some(second_quote) = rest.find('"') else {
            continue;
        };
        let value = rest[..second_quote].trim();
        if !value.is_empty() {
            return Some(value.to_owned());
        }
    }
    None
}

fn is_physical_interface(name: &str) -> bool {
    name.starts_with("en")
        && !name.starts_with("anpi")
        && !name.starts_with("awdl")
        && !name.starts_with("llw")
        && !name.starts_with("bridge")
        && !name.starts_with("utun")
        && !name.starts_with("gif")
        && !name.starts_with("stf")
        && !name.starts_with("ipsec")
}

/// Parses the first physical `en*` block of an `ifconfig` output and returns `(mac, optional IPv4)`.
#[must_use]
pub fn parse_physical_interface(text: &str) -> Option<(String, [u8; 6], Option<[u8; 4]>)> {
    let mut current_name = String::new();
    let mut current_mac: Option<[u8; 6]> = None;
    let mut current_ip: Option<[u8; 4]> = None;
    let mut fallback: Option<(String, [u8; 6], Option<[u8; 4]>)> = None;
    let check_current = |name: &str, mac: Option<[u8; 6]>, ip: Option<[u8; 4]>| {
        if is_physical_interface(name) {
            mac.map(|value| (name.to_owned(), value, ip))
        } else {
            None
        }
    };
    for line in text.lines() {
        if !line.starts_with(char::is_whitespace) {
            if let Some(found) = check_current(&current_name, current_mac, current_ip) {
                if found.2.is_some() {
                    return Some(found);
                }
                if fallback.is_none() {
                    fallback = Some(found);
                }
            }
            current_name = line.split(':').next().unwrap_or("").trim().to_owned();
            current_mac = None;
            current_ip = None;
        } else {
            if current_mac.is_none() {
                current_mac = parse_first_mac(line);
            }
            if current_ip.is_none() {
                current_ip = parse_first_ipv4(line);
            }
        }
    }
    if let Some(found) = check_current(&current_name, current_mac, current_ip) {
        if found.2.is_some() {
            return Some(found);
        }
        if fallback.is_none() {
            fallback = Some(found);
        }
    }
    fallback
}

/// Parses a correlated Windows `MAC|IPv4` pair produced by `Get-NetAdapter -Physical`.
#[must_use]
pub fn parse_windows_adapter_pair(text: &str) -> Option<([u8; 6], Option<[u8; 4]>)> {
    let (mac_part, ip_part) = text.trim().split_once('|')?;
    let mac = parse_first_mac(mac_part)?;
    let ip_text = ip_part.trim();
    if ip_text.is_empty() {
        return Some((mac, None));
    }
    let octets: Vec<&str> = ip_text.split('.').collect();
    if octets.len() != 4 {
        return Some((mac, None));
    }
    let mut ip = [0u8; 4];
    for (i, octet) in octets.iter().enumerate() {
        match octet.parse::<u8>() {
            Ok(value) => ip[i] = value,
            Err(_) => return Some((mac, None)),
        }
    }
    if ip == [0u8; 4] || ip == [127, 0, 0, 1] || (ip[0] == 169 && ip[1] == 254) {
        Some((mac, None))
    } else {
        Some((mac, Some(ip)))
    }
}

/// Reads minimal local host identity (`HST01`) on the current OS.
///
/// # Errors
/// Returns [`PortError`] if a required native source is unavailable within `budget`.
pub fn read_minimal_identity(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<LocalHostIdentity, PortError> {
    match os {
        TargetOs::MacOs => read_identity_macos(budget, cancel),
        TargetOs::Windows => read_identity_windows(budget, cancel),
        TargetOs::Other => Err(PortError::CapabilityUnavailable(10)),
    }
}

fn read_identity_macos(
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<LocalHostIdentity, PortError> {
    let hostname = run_bounded_command("hostname", &[], budget, cancel)?;
    if hostname.status_code != Some(0) {
        return Err(PortError::CapabilityUnavailable(11));
    }
    let hostname_text = stdout_text(&hostname);
    let hostname_value = hostname_text.lines().next().unwrap_or("").trim();
    if hostname_value.is_empty() {
        return Err(PortError::CapabilityUnavailable(11));
    }

    let ioreg = run_bounded_command(
        "ioreg",
        &["-rd1", "-c", "IOPlatformExpertDevice"],
        budget,
        cancel,
    )?;
    if ioreg.status_code != Some(0) {
        return Err(PortError::CapabilityUnavailable(12));
    }
    let ioreg_text = stdout_text(&ioreg);
    let uuid = parse_quoted_value(&ioreg_text, "IOPlatformUUID")
        .ok_or(PortError::CapabilityUnavailable(12))?;

    // Always inspect the full interface list and select a physical `en*` block; VPN `utun*`
    // default routes must not make HST01 unavailable or select a virtual MAC.
    let ifconfig = run_bounded_command("ifconfig", &[], budget, cancel)?;
    if ifconfig.status_code != Some(0) {
        return Err(PortError::CapabilityUnavailable(13));
    }
    let ifconfig_text = stdout_text(&ifconfig);
    let (interface, mac, ipv4) =
        parse_physical_interface(&ifconfig_text).ok_or(PortError::CapabilityUnavailable(13))?;
    let mut active_interface = [0u8; 16];
    let interface_bytes = interface.as_bytes();
    let interface_len = interface_bytes.len().min(active_interface.len());
    active_interface[..interface_len].copy_from_slice(&interface_bytes[..interface_len]);

    Ok(LocalHostIdentity {
        hostname_hash: stable_hash64(hostname_value),
        hardware_id_hash: stable_hash64(&uuid),
        active_mac: mac,
        active_ipv4: ipv4.unwrap_or([0u8; 4]),
        active_interface,
        active_interface_len: u8::try_from(interface_len).unwrap_or(0),
        os: TargetOs::MacOs,
        origin: EvidenceOrigin::Real,
    })
}

fn read_identity_windows(
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<LocalHostIdentity, PortError> {
    let hostname = run_bounded_command("hostname", &[], budget, cancel)?;
    if hostname.status_code != Some(0) {
        return Err(PortError::CapabilityUnavailable(21));
    }
    let hostname_text = stdout_text(&hostname);
    let hostname_value = hostname_text.lines().next().unwrap_or("").trim();
    if hostname_value.is_empty() {
        return Err(PortError::CapabilityUnavailable(21));
    }

    let uuid_output = run_bounded_command(
        "powershell",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "$ErrorActionPreference='Stop'; (Get-CimInstance Win32_ComputerSystemProduct).UUID",
        ],
        budget,
        cancel,
    )?;
    if uuid_output.status_code != Some(0) {
        return Err(PortError::CapabilityUnavailable(22));
    }
    let uuid_text = stdout_text(&uuid_output);
    let uuid = uuid_text.lines().next().unwrap_or("").trim();
    let uuid_upper = uuid.to_ascii_uppercase();
    if uuid.is_empty()
        || uuid_upper == "UUID"
        || uuid_upper == "00000000-0000-0000-0000-000000000000"
        || uuid_upper == "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF"
    {
        return Err(PortError::CapabilityUnavailable(22));
    }

    // Correlated physical adapter pair: MAC and IPv4 belong to the same active adapter.
    let adapter = run_bounded_command(
        "powershell",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "$ErrorActionPreference='Stop'; $ad = Get-NetAdapter -Physical | Where-Object Status -eq 'Up' | Select-Object -First 1; if ($null -eq $ad) { 'NO_ADAPTER' } else { $ip = Get-NetIPAddress -InterfaceIndex $ad.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue | Select-Object -First 1; $ad.MacAddress + '|' + $(if ($null -ne $ip) { $ip.IPAddress } else { '' }) }",
        ],
        budget,
        cancel,
    )?;
    if adapter.status_code != Some(0) {
        return Err(PortError::CapabilityUnavailable(23));
    }
    let (mac, ipv4) = parse_windows_adapter_pair(&stdout_text(&adapter))
        .ok_or(PortError::CapabilityUnavailable(23))?;

    Ok(LocalHostIdentity {
        hostname_hash: stable_hash64(hostname_value),
        hardware_id_hash: stable_hash64(uuid),
        active_mac: mac,
        active_ipv4: ipv4.unwrap_or([0u8; 4]),
        active_interface: [0u8; 16],
        active_interface_len: 0,
        os: TargetOs::Windows,
        origin: EvidenceOrigin::Real,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn getmac_csv_and_ifconfig_fixtures_are_parsed_strictly() {
        let getmac = "\"02-1A-2B-3C-4D-5E\",\"\\Device\\Tcpip_{GUID}\",\"N/A\"\n";
        assert_eq!(
            parse_first_mac(getmac),
            Some([0x02, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E])
        );
        let ifconfig = "utun3: flags=8051<UP,POINTOPOINT,RUNNING>\n\tinet 10.8.0.2 --> 10.8.0.1\nen0: flags=8863<UP>\n\tether 02:aa:bb:cc:dd:ee\n\tinet 192.168.1.42 netmask 0xffffff00\nanpi0: flags=8863<UP>\n\tether aa:bb:cc:dd:ee:ff\n";
        let (name, mac, ip) = parse_physical_interface(ifconfig).expect("en0 selected");
        assert_eq!(name, "en0");
        assert_eq!(mac, [0x02, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE]);
        assert_eq!(ip, Some([192, 168, 1, 42]));

        let two_interfaces = "en0: flags=8863<UP>\n\tether 02:00:00:00:00:01\nen5: flags=8863<UP>\n\tether 02:00:00:00:00:05\n\tinet 10.0.0.5 netmask 0xffffff00\n";
        let (selected_name, selected_mac, selected_ip) =
            parse_physical_interface(two_interfaces).expect("en5 with IPv4 preferred");
        assert_eq!(selected_name, "en5");
        assert_eq!(selected_mac, [0x02, 0x00, 0x00, 0x00, 0x00, 0x05]);
        assert_eq!(selected_ip, Some([10, 0, 0, 5]));
    }

    #[test]
    fn windows_adapter_pair_correlates_mac_and_ipv4_and_programs_are_absolute() {
        assert_eq!(
            parse_windows_adapter_pair("02-1A-2B-3C-4D-5E|192.168.1.10"),
            Some((
                [0x02, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E],
                Some([192, 168, 1, 10])
            ))
        );
        assert_eq!(
            parse_windows_adapter_pair("02-1A-2B-3C-4D-5E|"),
            Some(([0x02, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E], None))
        );
        if !cfg!(windows) {
            assert!(resolve_program("hostname").is_some_and(|path| path.starts_with('/')));
            assert!(resolve_program("sw_vers").is_some_and(|path| path.starts_with('/')));
            assert!(resolve_program("system_profiler").is_some_and(|path| path.starts_with('/')));
            assert!(resolve_program("unknown-tool").is_none());
        }
    }

    #[test]
    fn quoted_value_is_line_bounded_and_link_local_is_ignored() {
        let text = "header IOPlatformUUID\n  \"IOPlatformUUID\" = \"ABC\"\n";
        assert_eq!(
            parse_quoted_value(text, "IOPlatformUUID").as_deref(),
            Some("ABC")
        );
        assert_eq!(
            parse_first_ipv4("inet 169.254.10.20 netmask 0xffff0000"),
            None
        );
    }

    const COLLECTOR_SOURCES: &[&str] = &[
        include_str!("network_real/mod.rs"),
        include_str!("network_real/ports.rs"),
        include_str!("network_real/parsers.rs"),
        include_str!("m01_to_m03_collectors.rs"),
        include_str!("m04_identity_collectors.rs"),
        include_str!("m05_exposure_collectors.rs"),
        include_str!("m06_peripherals_collectors.rs"),
        include_str!("m07_software_collectors.rs"),
        include_str!("m08_backup_collectors.rs"),
        include_str!("support_check.rs"),
        include_str!("update_check.rs"),
        include_str!("probe.rs"),
    ];

    fn literal_programs(source: &str) -> Vec<String> {
        let mut programs = Vec::new();
        for marker in [
            "run_probe(",
            "run_probe_merged(",
            "run_bounded_command(",
            "run_bounded_command_merged(",
        ] {
            let mut rest = source;
            while let Some(position) = rest.find(marker) {
                rest = &rest[position + marker.len()..];
                let trimmed = rest.trim_start();
                let Some(stripped) = trimmed.strip_prefix('"') else {
                    continue;
                };
                if let Some(end) = stripped.find('"') {
                    programs.push(stripped[..end].to_string());
                }
            }
        }
        programs
    }

    #[test]
    fn every_literal_probe_program_is_resolvable() {
        let mut missing = Vec::new();
        for source in COLLECTOR_SOURCES {
            for program in literal_programs(source) {
                if resolve_program(&program).is_none() {
                    missing.push(program);
                }
            }
        }
        assert!(
            missing.is_empty(),
            "unresolvable probe programs: {missing:?}"
        );
    }

    #[test]
    fn network_programs_resolve_to_absolute_paths() {
        for program in [
            "arp",
            "route",
            "ping",
            "dscacheutil",
            "networksetup",
            "tcpdump",
            "smbutil",
            "showmount",
            "openssl",
        ] {
            let resolved = resolve_program(program).unwrap_or_else(|| panic!("{program}"));
            assert!(
                resolved.starts_with('/') || resolved.contains("System32"),
                "{program} -> {resolved}"
            );
        }
    }
}
