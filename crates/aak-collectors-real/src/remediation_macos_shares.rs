//! macOS `EC` family: remove one named SMB share point (REM12).
//!
//! Removal uses `sharing -r`. Rollback recreates the share point from the captured directory
//! path with SMB sharing enabled. Directory ACLs are untouched by share-point removal; custom
//! share flags (guest, read-only, encryption) are not restored — the UI must announce this
//! limited rollback.

use aak_ports::{EcRemediationId, EcTargetParams};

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
        r#"'; rec=$(dscl . -read "/SharePoints/$n" 2>/dev/null) || { printf '{"Exists":false}\n'; exit 0; }; p=$(printf '%s\n' "$rec" | awk -F': ' '/directory_path/ {print $2; exit}'); case "$p" in ''|*\"*|*\\*|*';'*) echo 'unreadable share path' >&2; exit 1;; esac; printf '{"Exists":true,"Path":"%s"}\n' "$p""#,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removal_plan_is_exact() {
        let plan = plan(
            EcRemediationId::Rem12SmbShare,
            &EcTargetParams::SmbShare {
                share_name: "Projets".into(),
            },
        )
        .expect("plan");
        assert!(plan.read_script.contains("/SharePoints/$n"));
        assert!(plan.write_script.contains("sharing -r"));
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
