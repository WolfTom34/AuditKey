//! macOS `EC` family: remove one named SMB share point (REM12).
//!
//! Removal uses `sharing -r`. The pre-state captures the directory path and every SMB flag
//! (`smb_name`, shared, guest, read-only, encrypted). Rollback recreates the share point with
//! those flags. Directory ACLs are untouched by share-point removal.

use aak_ports::{EcRemediationId, EcTargetParams};
use serde_json::Value;

use crate::remediation_macos::MacEcCommandPlan;

/// Builds the exact macOS plan for REM12.
#[must_use]
pub(crate) fn plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    let EcTargetParams::SmbShare { share_name } = target else {
        return None;
    };
    if remediation != EcRemediationId::Rem12SmbShare
        || !aak_ports::is_safe_ec_token(share_name)
        || share_name.ends_with('$')
    {
        return None;
    }
    let mut read = String::from("n='");
    read.push_str(share_name);
    read.push_str(
        r#"'; rec=$(dscl . -read "/SharePoints/$n" 2>/dev/null) || { printf '{"Exists":false}\n'; exit 0; }; p=$(printf '%s\n' "$rec" | awk -F': ' '/dsAttrTypeNative:directory_path/ {print $2; exit}'); smb=$(printf '%s\n' "$rec" | awk -F': ' '/dsAttrTypeNative:smb_name/ {print $2; exit}'); shr=$(printf '%s\n' "$rec" | awk -F': ' '/dsAttrTypeNative:smb_shared/ {print $2; exit}'); gst=$(printf '%s\n' "$rec" | awk -F': ' '/dsAttrTypeNative:smb_guest/ {print $2; exit}'); ro=$(printf '%s\n' "$rec" | awk -F': ' '/dsAttrTypeNative:smb_read_only/ {print $2; exit}'); enc=$(printf '%s\n' "$rec" | awk -F': ' '/dsAttrTypeNative:smb_encrypted/ {print $2; exit}'); [ -n "$p" ] || { echo 'unreadable share path' >&2; exit 1; }; case "$p" in *\"*|*\\*|*';'*|*..*) echo 'unsafe share path' >&2; exit 1;; esac; case "$smb" in *\"*|*\\*|*';'*) echo 'unsafe smb name' >&2; exit 1;; esac; for v in "$shr" "$gst" "$ro" "$enc"; do case "$v" in ''|0|1) ;; *) echo 'unreadable share flags' >&2; exit 1;; esac; done; printf '{"Exists":true,"Path":"%s","SmbName":"%s","Shared":"%s","Guest":"%s","ReadOnly":"%s","Encrypted":"%s"}\n' "$p" "$smb" "${shr:-1}" "${gst:-1}" "${ro:-0}" "${enc:-0}""#,
    );
    let mut write = String::from("n='");
    write.push_str(share_name);
    write.push_str("'; sharing -r \"$n\"");
    Some(MacEcCommandPlan {
        remediation,
        read_script: read.clone(),
        write_script: write,
        rollback_script: "echo 'ROLLBACK_STATE_REQUIRED' >&2; exit 1".into(),
    })
}

/// Rebuilds the share point from the captured pre-state, including all SMB flags.
#[must_use]
pub(crate) fn rollback_command(before_json: &str, expected_share: &str) -> Option<String> {
    let root: Value = serde_json::from_str(before_json).ok()?;
    if root.get("Exists").and_then(Value::as_bool) != Some(true) {
        return Some("true".into());
    }
    let path = root.get("Path")?.as_str()?;
    if !aak_ports::is_safe_absolute_package_path(path) {
        return None;
    }
    let smb_name = root
        .get("SmbName")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !smb_name.is_empty() && !aak_ports::is_safe_ec_token(smb_name) {
        return None;
    }
    let flag = |key: &str| -> Option<&'static str> {
        match root.get(key)?.as_str()? {
            "0" => Some("0"),
            "1" => Some("1"),
            _ => None,
        }
    };
    let shared = flag("Shared")?;
    let guest = flag("Guest")?;
    let read_only = flag("ReadOnly")?;
    let encrypted = flag("Encrypted")?;
    let mut command = format!(
        "sharing -a '{path}' -n '{expected_share}' -s 00{shared} -g 00{guest} -R {read_only} -E {encrypted}"
    );
    if !smb_name.is_empty() {
        command.push_str(" -S '");
        command.push_str(smb_name);
        command.push('\'');
    }
    Some(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removal_plan_captures_all_flags() {
        let plan = plan(
            EcRemediationId::Rem12SmbShare,
            &EcTargetParams::SmbShare {
                share_name: "Projets".into(),
            },
        )
        .expect("plan");
        assert!(plan.read_script.contains("/SharePoints/$n"));
        assert!(plan.read_script.contains("smb_read_only"));
        assert!(plan.read_script.contains("smb_encrypted"));
        assert!(plan.write_script.contains("sharing -r"));
    }

    #[test]
    fn rollback_restores_flags() {
        let state = r#"{"Exists":true,"Path":"/Users/Shared/Projets","SmbName":"Projets SMB","Shared":"1","Guest":"0","ReadOnly":"1","Encrypted":"1"}"#;
        let command = rollback_command(state, "Projets").expect("rollback");
        assert!(command.contains("sharing -a '/Users/Shared/Projets'"));
        assert!(command.contains("-s 001"));
        assert!(command.contains("-g 000"));
        assert!(command.contains("-R 1"));
        assert!(command.contains("-E 1"));
        assert!(command.contains("-S 'Projets SMB'"));
    }

    #[test]
    fn absent_share_rollback_is_a_noop() {
        assert_eq!(
            rollback_command(r#"{"Exists":false}"#, "Projets"),
            Some("true".into())
        );
    }

    #[test]
    fn malicious_state_is_refused() {
        let bad_path = r#"{"Exists":true,"Path":"/Users/x'; rm -rf /","SmbName":"x","Shared":"1","Guest":"1","ReadOnly":"0","Encrypted":"0"}"#;
        assert!(rollback_command(bad_path, "Projets").is_none());
        let bad_flag = r#"{"Exists":true,"Path":"/Users/Shared/x","SmbName":"x","Shared":"2","Guest":"1","ReadOnly":"0","Encrypted":"0"}"#;
        assert!(rollback_command(bad_flag, "Projets").is_none());
    }

    #[test]
    fn system_shares_are_refused() {
        for name in ["C$", "ADMIN$", "IPC$"] {
            assert!(
                plan(
                    EcRemediationId::Rem12SmbShare,
                    &EcTargetParams::SmbShare {
                        share_name: name.into(),
                    }
                )
                .is_none(),
                "{name}"
            );
        }
    }
}
