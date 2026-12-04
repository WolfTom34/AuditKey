//! macOS `EC` family: disable one named local administrator (REM11).
//!
//! Scope is one local account in the `admin` group, never `root`, never a system account
//! (UID < 501), never the last enabled admin. Passwords and global policies remain AM.

use aak_ports::{EcRemediationId, EcTargetParams};

use crate::remediation_macos::MacEcCommandPlan;

const READ_TAIL: &str = r#"'; id -u "$u" >/dev/null 2>&1 || { printf '{"Enabled":false}\n'; exit 0; }; uid=$(id -u "$u"); [ "$uid" -ge 501 ] || { echo 'system account' >&2; exit 1; }; dscl . -read /Groups/admin GroupMembership 2>/dev/null | tr ' ' '\n' | grep -qx "$u" || { echo 'not admin' >&2; exit 1; }; aa=$(dscl . -read /Users/"$u" AuthenticationAuthority 2>/dev/null); case "$aa" in *";DisabledUser;"*) printf '{"Enabled":false}\n'; exit 0;; esac; n=0; for a in $(dscl . -read /Groups/admin GroupMembership 2>/dev/null | cut -d' ' -f2-); do s=$(dscl . -read /Users/"$a" UserShell 2>/dev/null | awk '{print $2}'); [ "$s" = "/usr/bin/false" ] && continue; x=$(dscl . -read /Users/"$a" AuthenticationAuthority 2>/dev/null); case "$x" in *";DisabledUser;"*) continue;; esac; n=$((n+1)); done; [ "$n" -le 1 ] && { echo 'last admin' >&2; exit 1; }; printf '{"Enabled":true}\n'"#;

const WRITE_TAIL: &str = r#"'; pwpolicy -u "$u" disableuser"#;

const ROLLBACK_TAIL: &str = r#"'; pwpolicy -u "$u" enableuser"#;

fn script(account: &str, tail: &str) -> String {
    let mut value = String::with_capacity(account.len() + tail.len() + 4);
    value.push_str("u='");
    value.push_str(account);
    value.push_str(tail);
    value
}

/// macOS short names: letters, digits, dot, underscore, hyphen. No spaces, no quotes.
fn is_safe_macos_account(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
}

/// Builds the exact macOS plan for REM11.
#[must_use]
pub(crate) fn plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    let EcTargetParams::LocalAdminAccount { account_name } = target else {
        return None;
    };
    if remediation != EcRemediationId::Rem11LocalAdminAccount
        || !is_safe_macos_account(account_name)
        || account_name.eq_ignore_ascii_case("root")
    {
        return None;
    }
    Some(MacEcCommandPlan {
        remediation,
        read_script: script(account_name, READ_TAIL),
        write_script: script(account_name, WRITE_TAIL),
        rollback_script: script(account_name, ROLLBACK_TAIL),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(name: &str) -> EcTargetParams {
        EcTargetParams::LocalAdminAccount {
            account_name: name.into(),
        }
    }

    #[test]
    fn normal_account_plan_is_bounded() {
        let plan = plan(
            EcRemediationId::Rem11LocalAdminAccount,
            &target("audit.admin"),
        )
        .expect("plan");
        assert!(plan.read_script.contains("GroupMembership"));
        assert!(plan.read_script.contains("last admin"));
        assert!(plan.write_script.contains("disableuser"));
        assert!(plan.rollback_script.contains("enableuser"));
    }

    #[test]
    fn root_and_unsafe_names_are_refused() {
        assert!(plan(EcRemediationId::Rem11LocalAdminAccount, &target("root")).is_none());
        assert!(plan(
            EcRemediationId::Rem11LocalAdminAccount,
            &target("x'; rm -rf /")
        )
        .is_none());
        assert!(plan(
            EcRemediationId::Rem11LocalAdminAccount,
            &target("space name")
        )
        .is_none());
    }
}
