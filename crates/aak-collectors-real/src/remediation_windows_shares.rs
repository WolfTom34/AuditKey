//! Windows `EC` family: remove one named SMB share (REM12).
//!
//! The pre-state captures the share definition and ACL. Removal is fixed; rollback is rebuilt
//! from the captured JSON by a strict Rust parser, never by interpolating unchecked system text.
//! System shares (`C$`, `ADMIN$`, `IPC$`, `print$`) are rejected by the `$` character rule.

use aak_ports::{is_safe_ec_token, EcRemediationId, EcTargetParams};
use serde_json::Value;

use crate::remediation_real::EcCommandPlan;

const READ_TAIL: &str = r#"'; $s=Get-SmbShare -Name $n -ErrorAction SilentlyContinue; if ($null -eq $s) { '{"Exists":false}'; exit 0 }; $o=@(Get-SmbOpenFile -ErrorAction Stop | Where-Object { $_.ShareName -eq $n }); if ($o.Count -gt 0) { Write-Error 'OPEN_HANDLES'; exit 1 }; $a=@(Get-SmbShareAccess -Name $n -ErrorAction Stop | Select-Object AccountName,AccessRight,AccessControlType); [pscustomobject]@{ Exists=$true; Name=$s.Name; Path=$s.Path; Description=$s.Description; Access=$a } | ConvertTo-Json -Compress -Depth 4"#;

const WRITE_TAIL: &str = r#"'; Remove-SmbShare -Name $n -Force"#;

const FIXED_ROLLBACK: &str = "Write-Error 'ROLLBACK_STATE_REQUIRED'; exit 1";

fn script(prefix: &str, share: &str, tail: &str) -> String {
    let mut value = String::with_capacity(prefix.len() + share.len() + tail.len());
    value.push_str(prefix);
    value.push_str(share);
    value.push_str(tail);
    value
}

/// Builds the exact Windows plan for REM12.
#[must_use]
pub(crate) fn plan(remediation: EcRemediationId, target: &EcTargetParams) -> Option<EcCommandPlan> {
    let EcTargetParams::SmbShare { share_name } = target else {
        return None;
    };
    if remediation != EcRemediationId::Rem12SmbShare
        || !is_safe_ec_token(share_name)
        || share_name.ends_with('$')
    {
        return None;
    }
    Some(EcCommandPlan {
        remediation,
        read_command: script("$n='", share_name, READ_TAIL),
        write_command: script("$n='", share_name, WRITE_TAIL),
        verify_command: script("$n='", share_name, READ_TAIL),
        rollback_command: FIXED_ROLLBACK.into(),
    })
}

/// Rebuilds the share from the captured pre-state.
///
/// Returns `None` when the captured definition is absent, mismatched, or contains a character
/// that cannot be embedded safely in a single-quoted PowerShell literal.
#[must_use]
pub(crate) fn rollback_command(before_json: &str, expected_share: &str) -> Option<String> {
    let root: Value = serde_json::from_str(before_json).ok()?;
    if root.get("Exists")?.as_bool() != Some(true) {
        return None;
    }
    let name = root.get("Name")?.as_str()?;
    if !name.eq_ignore_ascii_case(expected_share) || !is_safe_share_literal(name) {
        return None;
    }
    let path = root.get("Path")?.as_str()?;
    if !is_safe_path_literal(path) {
        return None;
    }
    let description = root
        .get("Description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !is_safe_description(description) {
        return None;
    }
    let access = root.get("Access")?;
    let entries: &[Value] = match access {
        Value::Array(items) => items,
        Value::Object(_) => std::slice::from_ref(access),
        _ => return None,
    };
    if entries.is_empty() {
        return None;
    }

    let mut command = String::from("$ErrorActionPreference='Stop'; New-SmbShare -Name '");
    command.push_str(name);
    command.push_str("' -Path '");
    command.push_str(path);
    command.push('\'');
    if !description.is_empty() {
        command.push_str(" -Description '");
        command.push_str(description);
        command.push('\'');
    }
    if entries.iter().any(|entry| {
        !entry
            .get("AccessControlType")
            .and_then(Value::as_str)
            .is_some_and(|value| {
                value.eq_ignore_ascii_case("Allow") || value.eq_ignore_ascii_case("Deny")
            })
    }) {
        return None;
    }
    for (right, flag) in [
        ("Full", "-FullAccess"),
        ("Change", "-ChangeAccess"),
        ("Read", "-ReadAccess"),
    ] {
        let accounts: Vec<&str> = entries
            .iter()
            .filter(|entry| {
                entry
                    .get("AccessControlType")
                    .and_then(Value::as_str)
                    .is_some_and(|value| value.eq_ignore_ascii_case("Allow"))
                    && entry
                        .get("AccessRight")
                        .and_then(Value::as_str)
                        .is_some_and(|value| value.eq_ignore_ascii_case(right))
            })
            .filter_map(|entry| entry.get("AccountName").and_then(Value::as_str))
            .collect();
        if accounts.is_empty() {
            continue;
        }
        if accounts
            .iter()
            .any(|account| !is_safe_account_literal(account))
        {
            return None;
        }
        command.push(' ');
        command.push_str(flag);
        for (index, account) in accounts.iter().enumerate() {
            if index > 0 {
                command.push(',');
            }
            command.push_str(" '");
            command.push_str(account);
            command.push('\'');
        }
    }
    let denied: Vec<&str> = entries
        .iter()
        .filter(|entry| {
            entry
                .get("AccessControlType")
                .and_then(Value::as_str)
                .is_some_and(|value| value.eq_ignore_ascii_case("Deny"))
        })
        .filter_map(|entry| entry.get("AccountName").and_then(Value::as_str))
        .collect();
    if !denied.is_empty() {
        if denied
            .iter()
            .any(|account| !is_safe_account_literal(account))
        {
            return None;
        }
        command.push_str(" -NoAccess");
        for (index, account) in denied.iter().enumerate() {
            if index > 0 {
                command.push(',');
            }
            command.push_str(" '");
            command.push_str(account);
            command.push('\'');
        }
    }
    Some(command)
}

fn is_safe_share_literal(value: &str) -> bool {
    is_safe_ec_token(value) && !value.ends_with('$')
}

fn is_safe_path_literal(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 260
        && !value.contains("..")
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, ' ' | '-' | '_' | '.' | ':' | '\\')
        })
}

fn is_safe_account_literal(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, ' ' | '-' | '_' | '.' | '\\' | '@')
        })
}

fn is_safe_description(value: &str) -> bool {
    value.len() <= 256
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, ' ' | '-' | '_' | '.' | ':' | ',' | '(' | ')')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pre_state() -> &'static str {
        r#"{"Exists":true,"Name":"Projets","Path":"D:\\Partages\\Projets","Description":"Equipe projet","Access":[{"AccountName":"DOMAIN\\alice","AccessRight":"Full","AccessControlType":"Allow"},{"AccountName":"Everyone","AccessRight":"Read","AccessControlType":"Allow"},{"AccountName":"DOMAIN\\bob","AccessRight":"Read","AccessControlType":"Deny"}]}"#
    }

    #[test]
    fn removal_plan_is_exact() {
        let plan = plan(
            EcRemediationId::Rem12SmbShare,
            &EcTargetParams::SmbShare {
                share_name: "Projets".into(),
            },
        )
        .expect("plan");
        assert!(plan.read_command.contains("Get-SmbShareAccess"));
        assert!(plan.write_command.contains("Remove-SmbShare"));
        assert!(plan.read_command.contains("OPEN_HANDLES"));
    }

    #[test]
    fn rollback_rebuilds_the_acl() {
        let command = rollback_command(pre_state(), "Projets").expect("rollback");
        assert!(command.contains("New-SmbShare"));
        assert!(command.contains("-FullAccess 'DOMAIN\\alice'"));
        assert!(command.contains("-ReadAccess 'Everyone'"));
        assert!(command.contains("-NoAccess 'DOMAIN\\bob'"));
    }

    #[test]
    fn single_access_object_is_accepted() {
        let json = r#"{"Exists":true,"Name":"Projets","Path":"D:\\Partages\\Projets","Description":"","Access":{"AccountName":"Everyone","AccessRight":"Read","AccessControlType":"Allow"}}"#;
        let command = rollback_command(json, "Projets").expect("rollback");
        assert!(command.contains("-ReadAccess 'Everyone'"));
    }

    #[test]
    fn mismatched_or_malicious_state_is_refused() {
        assert!(rollback_command(pre_state(), "Autre").is_none());
        let bad_path = pre_state().replace(
            "D:\\\\Partages\\\\Projets",
            "D:\\\\x'; Remove-Item C:\\\\ -Recurse",
        );
        assert!(rollback_command(&bad_path, "Projets").is_none());
        let bad_account = pre_state().replace("DOMAIN\\\\alice", "x' -Force");
        assert!(rollback_command(&bad_account, "Projets").is_none());
        assert!(rollback_command(r#"{"Exists":false}"#, "Projets").is_none());
    }

    #[test]
    fn system_share_names_are_refused() {
        for name in ["C$", "ADMIN$", "IPC$", "print$"] {
            assert!(
                plan(
                    EcRemediationId::Rem12SmbShare,
                    &EcTargetParams::SmbShare {
                        share_name: name.into(),
                    },
                )
                .is_none(),
                "{name}"
            );
        }
    }
}
