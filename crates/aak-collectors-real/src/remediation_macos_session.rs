//! macOS `EC` family: session lock timeout (REM03).
//!
//! Applies to a named local account through `sudo -u <account> defaults ...`. The account must
//! exist, be a local user (UID >= 501), have a home directory, and its preference file must be
//! readable before the proposal. System accounts and locked homes are refused.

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
        r#"'; id -u "$u" >/dev/null 2>&1 || { printf '{"Enabled":false}\n'; exit 0; }; uid=$(id -u "$u"); [ "$uid" -ge 501 ] || { echo 'system account' >&2; exit 1; }; home=$(dscl . -read "/Users/$u" NFSHomeDirectory 2>/dev/null | awk '{print $2}'); [ -n "$home" ] || { echo 'no home' >&2; exit 1; }; plist="$home/Library/Preferences/com.apple.screensaver"; f="$plist.plist"; if [ -e "$f" ] && [ ! -r "$f" ]; then echo 'preferences unreadable' >&2; exit 1; fi; a=$(defaults read "$plist" askForPassword 2>/dev/null) || a=null; d=$(defaults read "$plist" askForPasswordDelay 2>/dev/null) || d=null; i=$(defaults read "$plist" idleTime 2>/dev/null) || i=null; if [ "$a" = "1" ] && [ "$d" = "0" ] && [ "$i" -gt 0 ] 2>/dev/null && [ "$i" -le "#,
    );
    read.push_str(&timeout_s.to_string());
    read.push_str(
        r#" ] 2>/dev/null; then on=true; else on=false; fi; printf '{"Enabled":%s,"AskForPassword":%s,"AskForPasswordDelay":%s,"IdleTime":%s}\n' "$on" "$a" "$d" "$i""#,
    );
    let write = format!(
        "sudo -u '{account}' defaults write com.apple.screensaver askForPassword -int 1; sudo -u '{account}' defaults write com.apple.screensaver askForPasswordDelay -int 0; sudo -u '{account}' defaults write com.apple.screensaver idleTime -int {timeout_s}"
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
    fn plan_applies_to_the_named_local_account() {
        let plan = plan(
            EcRemediationId::Rem03SessionLockTimeout,
            &target("auditor", 600),
        )
        .expect("plan");
        assert!(plan.read_script.contains("NFSHomeDirectory"));
        assert!(plan.read_script.contains("-ge 501"));
        assert!(plan.write_script.contains("sudo -u 'auditor'"));
        assert!(plan.write_script.contains("idleTime -int 600"));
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
