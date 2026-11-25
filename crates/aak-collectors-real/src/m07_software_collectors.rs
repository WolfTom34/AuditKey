//! Bounded read-only collectors for module `M07` (`H22..H24`): software and browser extensions.
//!
//! `H22` inventories installed software without executing it. `H23` stays blocked by the absent
//! offline CVE database (OD-2) and never approximates a vulnerability. `H24` reads only extension
//! identifiers, versions, and activation where the native profile exposes it; no history, cookie,
//! favourite, or profile content is read.

use crate::local_identity::stdout_text;
use crate::probe::{push_line, run_probe, Probe};
use crate::reason_codes;
use aak_ports::{
    CancelToken, CapabilitySupport, DataQuality, ExecutionBudget, PortError, TargetOs,
};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn parse_mdfind_applications(text: &str) -> Option<Vec<String>> {
    let mut names = BTreeSet::new();
    for line in text.lines() {
        let path = line.trim();
        if path.is_empty() || !path.ends_with(".app") || path.contains(".app/") {
            continue;
        }
        let name = path
            .rsplit('/')
            .next()
            .unwrap_or(path)
            .trim_end_matches(".app")
            .trim();
        if !name.is_empty() {
            names.insert(name.to_owned());
        }
    }
    if names.is_empty() {
        None
    } else {
        Some(names.into_iter().collect())
    }
}

fn parse_windows_installed_software(text: &str) -> Option<Vec<(String, Option<String>)>> {
    let value: Value = serde_json::from_str(text).ok()?;
    let entries = match value {
        Value::Array(entries) => entries,
        Value::Object(_) => vec![value],
        _ => return None,
    };
    let mut software = Vec::new();
    for entry in entries {
        let Some(name) = entry.get("DisplayName").and_then(Value::as_str) else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let version = entry
            .get("DisplayVersion")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|version| !version.is_empty())
            .map(std::string::ToString::to_string);
        software.push((name.to_owned(), version));
    }
    if software.is_empty() {
        None
    } else {
        Some(software)
    }
}

fn parse_chromium_manifest_version(text: &str) -> Option<String> {
    let value: Value = serde_json::from_str(text).ok()?;
    let version = value.get("version")?.as_str()?.trim();
    if version.is_empty() {
        None
    } else {
        Some(version.to_owned())
    }
}

fn parse_firefox_extensions(text: &str) -> Option<Vec<(String, String, bool)>> {
    let value: Value = serde_json::from_str(text).ok()?;
    let addons = value.get("addons")?.as_array()?;
    let mut extensions = Vec::new();
    for addon in addons {
        if addon.get("type").and_then(Value::as_str) != Some("extension") {
            continue;
        }
        let Some(id) = addon.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(version) = addon.get("version").and_then(Value::as_str) else {
            continue;
        };
        let active = addon
            .get("active")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        extensions.push((id.to_owned(), version.to_owned(), active));
    }
    Some(extensions)
}

fn browser_roots(os: TargetOs) -> Vec<(&'static str, PathBuf)> {
    let mut roots = Vec::new();
    if os == TargetOs::MacOs {
        if let Ok(home) = std::env::var("HOME") {
            let support = PathBuf::from(home).join("Library/Application Support");
            for (browser, relative) in [
                ("chrome", "Google/Chrome"),
                ("edge", "Microsoft Edge"),
                ("brave", "BraveSoftware/Brave-Browser"),
                ("chromium", "Chromium"),
            ] {
                roots.push((browser, support.join(relative)));
            }
            roots.push(("firefox", support.join("Firefox/Profiles")));
        }
    } else if os == TargetOs::Windows {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            for (browser, relative) in [
                ("chrome", "Google/Chrome/User Data"),
                ("edge", "Microsoft/Edge/User Data"),
                ("brave", "BraveSoftware/Brave-Browser/User Data"),
                ("chromium", "Chromium/User Data"),
            ] {
                roots.push((browser, PathBuf::from(&local).join(relative)));
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            roots.push((
                "firefox",
                PathBuf::from(appdata).join("Mozilla/Firefox/Profiles"),
            ));
        }
    }
    roots
}

fn read_bounded(path: &Path, max_bytes: usize) -> Result<Option<Vec<u8>>, PortError> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.len() > max_bytes as u64 => Err(PortError::BudgetExceeded),
        Ok(_) => fs::read(path)
            .map(Some)
            .map_err(|_| PortError::CapabilityUnavailable(8)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(PortError::CapabilityUnavailable(9)),
    }
}

fn extension_id(value: &str) -> bool {
    value.len() == 32
        && value
            .chars()
            .all(|character| character.is_ascii_lowercase())
}

fn collect_chromium_extensions(
    browser: &str,
    root: &Path,
    raw: &mut Vec<u8>,
    max_bytes: usize,
    cancel: &CancelToken,
) -> Result<bool, PortError> {
    if !root.is_dir() {
        return Ok(false);
    }
    let mut found = false;
    for profile in fs::read_dir(root).map_err(|_| PortError::CapabilityUnavailable(10))? {
        if cancel.is_cancelled() {
            return Err(PortError::CancelledBySupervisor);
        }
        let profile = profile.map_err(|_| PortError::CapabilityUnavailable(10))?;
        let extensions = profile.path().join("Extensions");
        if !extensions.is_dir() {
            continue;
        }
        let profile_name = profile.file_name().to_string_lossy().into_owned();
        for extension in
            fs::read_dir(&extensions).map_err(|_| PortError::CapabilityUnavailable(10))?
        {
            let extension = extension.map_err(|_| PortError::CapabilityUnavailable(10))?;
            let id = extension.file_name().to_string_lossy().into_owned();
            if !extension_id(&id) {
                continue;
            }
            for version in
                fs::read_dir(extension.path()).map_err(|_| PortError::CapabilityUnavailable(10))?
            {
                let version = version.map_err(|_| PortError::CapabilityUnavailable(10))?;
                if !version.path().is_dir() {
                    continue;
                }
                let manifest = version.path().join("manifest.json");
                let version_value = match read_bounded(&manifest, max_bytes) {
                    Ok(Some(bytes)) => {
                        let version_text = String::from_utf8_lossy(&bytes);
                        parse_chromium_manifest_version(&version_text)
                            .unwrap_or_else(|| "UNKNOWN".into())
                    }
                    Ok(None) => continue,
                    // An oversized manifest is an explicit unknown version, not a silent skip.
                    Err(PortError::BudgetExceeded) => "FILE_TOO_LARGE".into(),
                    Err(error) => return Err(error),
                };
                let line = format!("{browser}|{profile_name}|{id}|{version_value}|UNKNOWN");
                if !push_line(raw, &line, max_bytes) {
                    return Err(PortError::BudgetExceeded);
                }
                found = true;
            }
        }
    }
    Ok(found)
}

fn collect_firefox_extensions(
    root: &Path,
    raw: &mut Vec<u8>,
    max_bytes: usize,
    cancel: &CancelToken,
) -> Result<bool, PortError> {
    if !root.is_dir() {
        return Ok(false);
    }
    let mut found = false;
    for profile in fs::read_dir(root).map_err(|_| PortError::CapabilityUnavailable(11))? {
        if cancel.is_cancelled() {
            return Err(PortError::CancelledBySupervisor);
        }
        let profile = profile.map_err(|_| PortError::CapabilityUnavailable(11))?;
        let path = profile.path().join("extensions.json");
        let profile_name = profile.file_name().to_string_lossy().into_owned();
        let bytes = match read_bounded(&path, max_bytes) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(PortError::BudgetExceeded) => {
                let line = format!("firefox|{profile_name}|FILE_TOO_LARGE");
                if !push_line(raw, &line, max_bytes) {
                    return Err(PortError::BudgetExceeded);
                }
                found = true;
                continue;
            }
            Err(error) => return Err(error),
        };
        let text = String::from_utf8_lossy(&bytes);
        match parse_firefox_extensions(&text) {
            Some(extensions) => {
                for (id, version, active) in extensions {
                    let line =
                        format!("firefox|{profile_name}|{id}|{version}|{}", u8::from(active));
                    if !push_line(raw, &line, max_bytes) {
                        return Err(PortError::BudgetExceeded);
                    }
                    found = true;
                }
            }
            None => {
                let line = format!("firefox|{profile_name}|UNREADABLE");
                if !push_line(raw, &line, max_bytes) {
                    return Err(PortError::BudgetExceeded);
                }
                found = true;
            }
        }
    }
    Ok(found)
}

pub(crate) fn probe_h22(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    let max_bytes = budget.max_output_bytes as usize;
    match os {
        TargetOs::MacOs => {
            let Some(output) = run_probe(
                "mdfind",
                &["kMDItemContentType == 'com.apple.application-bundle'"],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H22_INVENTORY_UNREADABLE));
            };
            if output.status_code != Some(0) {
                return Ok(Probe::unavailable(reason_codes::H22_INVENTORY_UNREADABLE));
            }
            let Some(names) = parse_mdfind_applications(&stdout_text(&output)) else {
                return Ok(Probe::unparsed(
                    output,
                    CapabilitySupport::AvailableVerified,
                ));
            };
            let mut raw = Vec::new();
            for name in names {
                if !push_line(&mut raw, &format!("app|{name}"), max_bytes) {
                    return Err(PortError::BudgetExceeded);
                }
            }
            // Spotlight exposes bundle names, not authoritative versions: `Partial`, no claim.
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                DataQuality::Partial,
                1,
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
                    "$ErrorActionPreference='Stop'; try { $paths=@('HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*','HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*','HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*'); $apps=@(Get-ItemProperty $paths -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName } | Select-Object DisplayName,DisplayVersion); ConvertTo-Json -InputObject $apps -Compress } catch { 'ERROR' }",
                ],
                budget,
                cancel,
            )?
            else {
                return Ok(Probe::unavailable(reason_codes::H22_INVENTORY_UNREADABLE));
            };
            if output.status_code != Some(0) || stdout_text(&output).trim() == "ERROR" {
                return Ok(Probe::unavailable(reason_codes::H22_INVENTORY_UNREADABLE));
            }
            let Some(software) = parse_windows_installed_software(&stdout_text(&output)) else {
                return Ok(Probe::unparsed(
                    output,
                    CapabilitySupport::AvailableVerified,
                ));
            };
            let mut raw = Vec::new();
            for (name, version) in software {
                let version = version.unwrap_or_else(|| "UNKNOWN".into());
                if !push_line(&mut raw, &format!("app|{name}|{version}"), max_bytes) {
                    return Err(PortError::BudgetExceeded);
                }
            }
            Ok(Probe::observed(
                CapabilitySupport::AvailableVerified,
                DataQuality::Partial,
                1,
                raw,
            ))
        }
        TargetOs::Other => Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS)),
    }
}

pub(crate) fn probe_h24(
    os: TargetOs,
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Probe, PortError> {
    if os == TargetOs::Other {
        return Ok(Probe::unavailable(reason_codes::UNSUPPORTED_OS));
    }
    let max_bytes = budget.max_output_bytes as usize;
    let mut raw = Vec::new();
    let mut found = false;
    for (browser, root) in browser_roots(os) {
        if browser == "firefox" {
            found |= collect_firefox_extensions(&root, &mut raw, max_bytes, cancel)?;
        } else {
            found |= collect_chromium_extensions(browser, &root, &mut raw, max_bytes, cancel)?;
        }
    }
    if !found {
        // No known profile was readable: this is not proof that no extension exists.
        raw.extend_from_slice(b"NO_BROWSER_PROFILE_FOUND\n");
    }
    Ok(Probe::observed(
        CapabilitySupport::AvailableVerified,
        DataQuality::Partial,
        1,
        raw,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn application_inventory_filters_nested_bundles_and_deduplicates() {
        let text = "/Applications/Safari.app\n/Applications/Foo.app/Helpers/Bar.app\n/System/Applications/Mail.app\n/Applications/Safari.app\n";
        assert_eq!(
            parse_mdfind_applications(text),
            Some(vec!["Mail".to_owned(), "Safari".to_owned()])
        );
        assert_eq!(parse_mdfind_applications(""), None);
    }

    #[test]
    fn windows_uninstall_json_accepts_array_and_single_object() {
        let array = r#"[{"DisplayName":"App A","DisplayVersion":"1.2"},{"DisplayName":"App B"}]"#;
        assert_eq!(
            parse_windows_installed_software(array),
            Some(vec![
                ("App A".to_owned(), Some("1.2".to_owned())),
                ("App B".to_owned(), None)
            ])
        );
        let single = r#"{"DisplayName":"Solo","DisplayVersion":"3.0"}"#;
        assert_eq!(
            parse_windows_installed_software(single),
            Some(vec![("Solo".to_owned(), Some("3.0".to_owned()))])
        );
        assert_eq!(parse_windows_installed_software("[]"), None);
        assert_eq!(parse_windows_installed_software("not json"), None);
    }

    #[test]
    fn chromium_and_firefox_parsers_extract_only_metadata() {
        assert_eq!(
            parse_chromium_manifest_version(r#"{"name":"x","version":"1.2.3"}"#),
            Some("1.2.3".to_owned())
        );
        assert_eq!(parse_chromium_manifest_version(r#"{"name":"x"}"#), None);

        let firefox = r#"{"addons":[{"id":"a@b","version":"2.0","type":"extension","active":true},{"id":"theme","version":"1","type":"theme","active":true}]}"#;
        assert_eq!(
            parse_firefox_extensions(firefox),
            Some(vec![("a@b".to_owned(), "2.0".to_owned(), true)])
        );
        assert_eq!(parse_firefox_extensions("{}"), None);
    }

    #[test]
    fn extension_ids_are_strictly_32_lowercase_letters() {
        assert!(extension_id("abcdefghijklmnopabcdefghijklmnop"));
        assert!(!extension_id("abcdefghijklmnopabcdefghijklmno"));
        assert!(!extension_id("ABCDEFGHIJKLMNOPABCDEFGHIJKLMNOP"));
        assert!(!extension_id("not-an-extension"));
    }
}
