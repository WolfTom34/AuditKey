//! Bounded read-only collectors for module `M04` (`H10..H15`): local identity and access.
//!
//! No password, hash, secret, or credential material is read. Only account metadata and policy
//! values exposed by native local sources are collected; unknown or localized output stays
//! `Unknown` and never becomes a negative observation.

use crate::local_identity::CommandOutput;
use crate::probe::{
    interpret, parse_boolish, parse_reg_dword, parse_true_false, run_probe, run_probe_merged, Probe,
};
use crate::reason_codes;
use aak_ports::{
    CancelToken, CapabilitySupport, DataQuality, ExecutionBudget, PortError, TargetOs,
};

/// Parses macOS `dscl . -read /Groups/admin GroupMembership`.
fn parse_dscl_group_membership(text: &str) -> Option<Vec<String>> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("GroupMembership:") {
            return Some(
                rest.split_whitespace()
                    .map(std::string::ToString::to_string)
                    .collect(),
            );
        }
    }
    None
}

/// Parses Windows `Get-LocalGroupMember` output (one `DOMAIN\name` per line).
fn parse_windows_group_members(text: &str) -> Option<Vec<String>> {
    let mut members = Vec::new();
    for line in text.lines() {
        let value = line.trim();
        if value.is_empty() {
            continue;
        }
        if value.eq_ignore_ascii_case("ERROR") {
            return None;
        }
        members.push(value.to_owned());
    }
    if members.is_empty() {
        None
    } else {
        Some(members)
    }
}

/// Parses macOS `pwpolicy` output for an active `maxMinutesUntilChangePassword`.
fn parse_macos_password_expiration(text: &str) -> Option<bool> {
    if let Some(position) = text.find("maxMinutesUntilChangePassword") {
        let tail = &text[position..];
        let value_start = tail.find("<integer>").or_else(|| tail.find("<real>"))?;
        let tail = &tail[value_start..];
        let open = tail.find('>')? + 1;
        let close = tail[open..].find('<')? + open;
        let value = tail[open..close].trim().parse::<f64>().ok()?;
        return Some(value > 0.0);
    }
    if text.trim().is_empty() {
        None
    } else {
        Some(false)
    }
}

/// Parses macOS `dscl . -list /Users UniqueID` and keeps regular local accounts.
fn parse_local_users(text: &str) -> Option<Vec<String>> {
    let mut users = Vec::new();
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let Some(name) = fields.next() else {
            continue;
        };
        let Some(uid) = fields.next().and_then(|value| value.parse::<u32>().ok()) else {
            continue;
        };
        if uid >= 501 && name != "nobody" {
            users.push(name.to_owned());
        }
    }
    if users.is_empty() {
        None
    } else {
        Some(users)
    }
}

/// Parses Windows `Get-LocalUser` output (`name|1` when the password expires, `name|0` otherwise).
fn parse_windows_password_expiration(text: &str) -> Option<bool> {
    let mut found = false;
    let mut all_expire = true;
    for line in text.lines() {
        let value = line.trim();
        if value.is_empty() {
            continue;
        }
        if value.eq_ignore_ascii_case("ERROR") {
            return None;
        }
        let (_, flag) = value.rsplit_once('|')?;
        found = true;
        match flag {
            "1" => {}
            "0" => all_expire = false,
            _ => return None,
        }
    }
    if found {
        Some(all_expire)
    } else {
        None
    }
}

/// Parses macOS `sysadminctl -screenLock status` (stdout or stderr).
fn parse_macos_screen_lock(text: &str) -> Option<bool> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("screenlock is off") {
        return Some(false);
    }
    if lower.contains("screenlock delay is immediate") {
        return Some(true);
    }
    let position = lower.find("screenlock delay is")?;
    let tail = lower[position + "screenlock delay is".len()..].trim();
    let first = tail.split_whitespace().next()?;
    let amount = first.parse::<u64>().ok()?;
    let unit_tail = &tail[first.len()..];
    let seconds = if unit_tail.contains("hour") {
        amount.saturating_mul(3_600)
    } else if unit_tail.contains("minute") {
        amount.saturating_mul(60)
    } else if unit_tail.contains("second") {
        amount
    } else {
        return None;
    };
    Some(seconds <= 900)
}

/// Parses the normalized Windows session-lock probe (`key=value;...`).
fn parse_windows_session_lock(text: &str) -> Option<bool> {
    let mut active = None;
    let mut timeout = None;
    let mut secure = None;
    let mut inactivity = None;
    for pair in text.trim().split(';') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        match key.trim() {
            "ScreenSaveActive" => active = value.parse::<u32>().ok(),
            "ScreenSaveTimeOut" => timeout = value.parse::<u64>().ok(),
            "ScreenSaverIsSecure" => secure = value.parse::<u32>().ok(),
            "InactivityTimeoutSecs" => inactivity = value.parse::<u64>().ok(),
            _ => {}
        }
    }
    if let Some(inactivity) = inactivity {
        if inactivity > 0 {
            return Some(inactivity <= 900);
        }
    }
    if active.is_none() && timeout.is_none() && secure.is_none() {
        return None;
    }
    let active = active.unwrap_or(0);
    let secure = secure.unwrap_or(0);
    let timeout = timeout.unwrap_or(0);
    Some(active == 1 && secure == 1 && timeout > 0 && timeout <= 900)
}

pub(crate) fn probe_h10(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(output) = run_probe(
                "dscl",
                &[".", "-read", "/Groups/admin", "GroupMembership"],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H10_ADMIN_GROUP_UNREADABLE));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H10_ADMIN_GROUP_UNREADABLE));
            }
            match parse_dscl_group_membership(&crate::stdout_text(&output)) {
                Some(_) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    DataQuality::Valid,
                    1,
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
                    "$ErrorActionPreference='Stop'; try { Get-LocalGroupMember -SID S-1-5-32-544 | ForEach-Object { $_.Name } } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(
                    reason_codes::H10_ADMIN_GROUP_UNREADABLE,
                ));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H10_ADMIN_GROUP_UNREADABLE));
            }
            match parse_windows_group_members(&crate::stdout_text(&output)) {
                Some(_) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    DataQuality::Valid,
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

pub(crate) fn probe_h12(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(global) = run_probe("pwpolicy", &["-getaccountpolicies"], budget, cancel)?
            else {
                return Ok(Probe::unavailable(reason_codes::H12_POLICY_UNREADABLE));
            };
            let Some(users) = run_probe(
                "dscl",
                &[".", "-list", "/Users", "UniqueID"],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H12_POLICY_UNREADABLE));
            };
            if global.status_code != Some(0) || users.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H12_POLICY_UNREADABLE));
            }
            let Some(user_names) = parse_local_users(&crate::stdout_text(&users)) else {
                return Ok(Probe::unparsed(users, CapabilitySupport::AvailableVerified));
            };
            let max_bytes = budget.max_output_bytes as usize;
            let mut raw = global.stdout.clone();
            let mut quality = DataQuality::Valid;
            let global_policy = parse_macos_password_expiration(&crate::stdout_text(&global));
            let mut all_users_expire = true;
            let mut unknown_user = false;
            for user in user_names {
                let Some(policy) =
                    run_probe("pwpolicy", &["-u", &user, "-getpolicy"], budget, cancel)?
                else {
                    quality = DataQuality::Partial;
                    unknown_user = true;
                    continue;
                };
                if policy.status_code != Some(0) {
                    quality = DataQuality::Partial;
                    unknown_user = true;
                    continue;
                }
                if raw
                    .len()
                    .saturating_add(policy.stdout.len())
                    .saturating_add(1)
                    > max_bytes
                {
                    return Err(PortError::BudgetExceeded);
                }
                raw.extend_from_slice(b"\n");
                raw.extend_from_slice(&policy.stdout);
                match parse_macos_password_expiration(&crate::stdout_text(&policy)) {
                    Some(true) => {}
                    Some(false) => all_users_expire = false,
                    None => unknown_user = true,
                }
            }
            let expiration = if global_policy == Some(true) {
                Some(true)
            } else if !all_users_expire {
                Some(false)
            } else if unknown_user || global_policy.is_none() {
                None
            } else {
                Some(true)
            };
            match expiration {
                Some(expiration) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    quality,
                    u32::from(expiration),
                    raw,
                )),
                None => Ok(Probe::unparsed(
                    CommandOutput {
                        status_code: Some(0),
                        stdout: raw,
                    },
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
                    "$ErrorActionPreference='Stop'; try { Get-LocalUser | Where-Object { $_.Enabled } | ForEach-Object { $_.Name + '|' + $(if ($_.PasswordExpires) { '1' } else { '0' }) } } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H12_POLICY_UNREADABLE));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H12_POLICY_UNREADABLE));
            }
            match parse_windows_password_expiration(&crate::stdout_text(&output)) {
                Some(expiration) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    DataQuality::Valid,
                    u32::from(expiration),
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

pub(crate) fn probe_h13(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(output) = run_probe(
                "defaults",
                &[
                    "read",
                    "/Library/Preferences/com.apple.loginwindow",
                    "GuestEnabled",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H13_GUEST_UNREADABLE));
            };
            Ok(interpret(
                output,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                |text| parse_boolish(text).map(|enabled| !enabled),
            ))
        }
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ErrorActionPreference='Stop'; try { $u=Get-CimInstance Win32_UserAccount -Filter \"LocalAccount=True\" | Where-Object { $_.SID -like '*-501' } | Select-Object -First 1; if ($null -eq $u) { 'ERROR' } elseif ($u.Disabled) { 'False' } else { 'True' } } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H13_GUEST_UNREADABLE));
            };
            Ok(interpret(
                output,
                CapabilitySupport::AvailableVerified,
                DataQuality::Valid,
                |text| parse_true_false(text).map(|enabled| !enabled),
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

pub(crate) fn probe_h14(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => {
            let Some(output) =
                run_probe_merged("sysadminctl", &["-screenLock", "status"], budget, cancel)?
            else {
                return Ok(Probe::unavailable(
                    reason_codes::H14_SESSION_LOCK_UNREADABLE,
                ));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(
                    reason_codes::H14_SESSION_LOCK_UNREADABLE,
                ));
            }
            match parse_macos_screen_lock(&crate::stdout_text(&output)) {
                Some(compliant) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    DataQuality::Valid,
                    u32::from(compliant),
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
                    "function V($p,$n) { (Get-ItemProperty -Path $p -Name $n -ErrorAction SilentlyContinue).$n }; $d='HKCU:\\Control Panel\\Desktop'; $dp='HKCU:\\Software\\Policies\\Microsoft\\Windows\\Control Panel\\Desktop'; $p='HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System'; $ss=V $dp 'ScreenSaveActive'; if ([string]::IsNullOrEmpty($ss)) { $ss=V $d 'ScreenSaveActive' }; $to=V $dp 'ScreenSaveTimeOut'; if ([string]::IsNullOrEmpty($to)) { $to=V $d 'ScreenSaveTimeOut' }; $sec=V $dp 'ScreenSaverIsSecure'; if ([string]::IsNullOrEmpty($sec)) { $sec=V $d 'ScreenSaverIsSecure' }; $it=V $p 'InactivityTimeoutSecs'; 'ScreenSaveActive=' + $ss + ';ScreenSaveTimeOut=' + $to + ';ScreenSaverIsSecure=' + $sec + ';InactivityTimeoutSecs=' + $it",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(
                    reason_codes::H14_SESSION_LOCK_UNREADABLE,
                ));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(
                    reason_codes::H14_SESSION_LOCK_UNREADABLE,
                ));
            }
            match parse_windows_session_lock(&crate::stdout_text(&output)) {
                Some(compliant) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    DataQuality::Valid,
                    u32::from(compliant),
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

pub(crate) fn probe_h15(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    match os {
        TargetOs::MacOs => Ok(Probe::static_support(
            CapabilitySupport::NotApplicableWithReason { reason_code: 15 },
        )),
        TargetOs::Windows => {
            let Some(output) = run_probe(
                "reg",
                &[
                    "query",
                    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
                    "/v",
                    "EnableLUA",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H15_UAC_UNREADABLE));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H15_UAC_UNREADABLE));
            }
            match parse_reg_dword(&crate::stdout_text(&output), "EnableLUA") {
                Some(value) => Ok(Probe::observed(
                    CapabilitySupport::AvailableVerified,
                    DataQuality::Valid,
                    u32::from(value == 1),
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
    fn admin_group_parsers_require_native_format() {
        assert_eq!(
            parse_dscl_group_membership("GroupMembership: root alice\n"),
            Some(vec!["root".to_owned(), "alice".to_owned()])
        );
        assert_eq!(
            parse_dscl_group_membership("GroupMembership: \n"),
            Some(Vec::new())
        );
        assert_eq!(parse_dscl_group_membership("members: root\n"), None);
        assert_eq!(
            parse_windows_group_members("DESKTOP\\Admin\r\nDESKTOP\\Alice\r\n"),
            Some(vec![
                "DESKTOP\\Admin".to_owned(),
                "DESKTOP\\Alice".to_owned()
            ])
        );
        assert_eq!(parse_windows_group_members("ERROR"), None);
        assert_eq!(parse_windows_group_members(""), None);
    }

    #[test]
    fn local_user_parser_keeps_regular_accounts_only() {
        let users = "root 0\ndaemon 1\n_mbsetupuser 248\nalice 501\nbob 502\nnobody 65534\n";
        assert_eq!(
            parse_local_users(users),
            Some(vec!["alice".to_owned(), "bob".to_owned()])
        );
        assert_eq!(parse_local_users("root 0\n"), None);
    }

    #[test]
    fn password_expiration_parsers_do_not_infer_from_unknown_text() {
        let policy = "<key>maxMinutesUntilChangePassword</key>\n<integer>90</integer>\n";
        assert_eq!(parse_macos_password_expiration(policy), Some(true));
        assert_eq!(
            parse_macos_password_expiration(
                "<key>maxMinutesUntilChangePassword</key>\n<integer>0</integer>"
            ),
            Some(false)
        );
        assert_eq!(
            parse_macos_password_expiration("Getting global account policies\n"),
            Some(false)
        );
        assert_eq!(parse_macos_password_expiration("   "), None);

        assert_eq!(
            parse_windows_password_expiration("Alice|1\r\nBob|1\r\n"),
            Some(true)
        );
        assert_eq!(
            parse_windows_password_expiration("Alice|1\r\nBob|0\r\n"),
            Some(false)
        );
        assert_eq!(parse_windows_password_expiration("ERROR"), None);
        assert_eq!(parse_windows_password_expiration("Alice|yes"), None);
        assert_eq!(parse_windows_password_expiration(""), None);
    }

    #[test]
    fn screen_lock_parsers_apply_the_15_minute_threshold_only_to_known_units() {
        assert_eq!(
            parse_macos_screen_lock("screenLock delay is immediate\n"),
            Some(true)
        );
        assert_eq!(
            parse_macos_screen_lock("screenLock delay is 15 minutes\n"),
            Some(true)
        );
        assert_eq!(
            parse_macos_screen_lock("screenLock delay is 16 minutes\n"),
            Some(false)
        );
        assert_eq!(
            parse_macos_screen_lock("screenLock delay is 1 hour\n"),
            Some(false)
        );
        assert_eq!(parse_macos_screen_lock("screenLock is off\n"), Some(false));
        assert_eq!(parse_macos_screen_lock("unknown output"), None);

        assert_eq!(
            parse_windows_session_lock(
                "ScreenSaveActive=1;ScreenSaveTimeOut=600;ScreenSaverIsSecure=1;InactivityTimeoutSecs="
            ),
            Some(true)
        );
        assert_eq!(
            parse_windows_session_lock(
                "ScreenSaveActive=1;ScreenSaveTimeOut=1200;ScreenSaverIsSecure=1;InactivityTimeoutSecs="
            ),
            Some(false)
        );
        assert_eq!(
            parse_windows_session_lock(
                "ScreenSaveActive=1;ScreenSaveTimeOut=600;ScreenSaverIsSecure=0;InactivityTimeoutSecs="
            ),
            Some(false)
        );
        assert_eq!(
            parse_windows_session_lock(
                "ScreenSaveActive=;ScreenSaveTimeOut=;ScreenSaverIsSecure=;InactivityTimeoutSecs=900"
            ),
            Some(true)
        );
        assert_eq!(
            parse_windows_session_lock(
                "ScreenSaveActive=;ScreenSaveTimeOut=;ScreenSaverIsSecure=;InactivityTimeoutSecs=901"
            ),
            Some(false)
        );
        assert_eq!(
            parse_windows_session_lock(
                "ScreenSaveActive=;ScreenSaveTimeOut=;ScreenSaverIsSecure=;InactivityTimeoutSecs="
            ),
            None
        );
    }
}
