//! macOS `EC` family: session lock timeout (REM03).
//!
//! Applies to the current console user only. The account in the target must match `id -un`;
//! another account is refused rather than silently modifying the auditor's own settings.
//! Rollback restores the captured `defaults` values.

use aak_ports::{EcRemediationId, EcTargetParams};

use crate::remediation_macos::MacEcCommandPlan;

/// Builds the exact macOS plan for REM03.
#[must_use]
pub(crate) fn plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    let EcTargetParams::SessionLock { account, timeout_s } = target else {
        return None;
    };
    if remediation != EcRemediationId::Rem03SessionLockTimeout
        || !aak_ports::is_safe_ec_token(account)
        || !(60..=3600).contains(timeout_s)
    {
        return None;
    }
    let mut read = String::from("u='");
    read.push_str(account);
    read.push_str(
        r#"'; [ "$(id -un)" = "$u" ] || { echo 'not current user' >&2; exit 1; }; a=$(defaults read com.apple.screensaver askForPassword 2>/dev/null) || a=null; d=$(defaults read com.apple.screensaver askForPasswordDelay 2>/dev/null) || d=null; i=$(defaults read com.apple.screensaver idleTime 2>/dev/null) || i=null; if [ "$a" = "1" ] && [ "$d" = "0" ] && [ "$i" -gt 0 ] 2>/dev/null && [ "$i" -le "#,
    );
    read.push_str(&timeout_s.to_string());
    read.push_str(
        r#" ] 2>/dev/null; then on=true; else on=false; fi; printf '{"Enabled":%s,"AskForPassword":%s,"AskForPasswordDelay":%s,"IdleTime":%s}\n' "$on" "$a" "$d" "$i""#,
    );
    let write = format!(
        "defaults write com.apple.screensaver askForPassword -int 1; defaults write com.apple.screensaver askForPasswordDelay -int 0; defaults write com.apple.screensaver idleTime -int {timeout_s}"
    );
    Some(MacEcCommandPlan {
        remediation,
        read_script: read,
        write_script: write,
        rollback_script: "echo 'ROLLBACK_STATE_REQUIRED' >&2; exit 1".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(account: &str, timeout_s: u32) -> EcTargetParams {
        EcTargetParams::SessionLock {
            account: account.into(),
            timeout_s,
        }
    }

    #[test]
    fn plan_targets_the_current_user_only() {
        let plan = plan(
            EcRemediationId::Rem03SessionLockTimeout,
            &target("auditor", 600),
        )
        .expect("plan");
        assert!(plan.read_script.contains("id -un"));
        assert!(plan.write_script.contains("idleTime -int 600"));
        assert!(plan.read_script.contains("AskForPassword"));
    }

    #[test]
    fn out_of_range_and_unsafe_targets_are_refused() {
        assert!(plan(
            EcRemediationId::Rem03SessionLockTimeout,
            &target("auditor", 30)
        )
        .is_none());
        assert!(plan(
            EcRemediationId::Rem03SessionLockTimeout,
            &target("x'; rm -rf /", 600)
        )
        .is_none());
    }
}
