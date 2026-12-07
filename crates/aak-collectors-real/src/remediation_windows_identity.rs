//! Windows `EC` family: disable one named local administrator (REM11).
//!
//! Scope is deliberately narrow: one named local account, member of `Administrators`, never the
//! built-in `Administrator`/`Guest` (SID suffix `-500`/`-501`), never the last enabled admin.
//! Password changes and global authentication policies remain AM.

use aak_ports::{is_safe_ec_token, EcRemediationId, EcTargetParams};

use crate::remediation_real::EcCommandPlan;

const READ_TAIL: &str = r#"'; $u=Get-LocalUser -Name $n -ErrorAction SilentlyContinue; if ($null -eq $u) { Write-Error 'ACCOUNT_ABSENT'; exit 1 }; if ($u.SID.Value -match '-(500|501)$') { Write-Error 'BUILTIN_ACCOUNT'; exit 1 }; $admins=@(Get-LocalGroupMember -Group 'Administrators' -ErrorAction SilentlyContinue | Where-Object { $_.ObjectClass -eq 'User' }); if (-not ($admins.Name -contains $u.Name)) { Write-Error 'NOT_ADMIN'; exit 1 }; $enabled=@($admins | ForEach-Object { Get-LocalUser -Name $_.Name -ErrorAction Stop } | Where-Object { $_.Enabled }); if ($u.Enabled -and $enabled.Count -le 1) { Write-Error 'LAST_ENABLED_ADMIN'; exit 1 }; if ($u.Enabled) { '{"Enabled":true}' } else { '{"Enabled":false}' }"#;

const WRITE_TAIL: &str = r#"'; $u=Get-LocalUser -Name $n -ErrorAction SilentlyContinue; if ($null -ne $u) { Disable-LocalUser -Name $n }"#;

const ROLLBACK_TAIL: &str = r#"'; $u=Get-LocalUser -Name $n -ErrorAction SilentlyContinue; if ($null -ne $u) { Enable-LocalUser -Name $n }"#;

fn script(prefix: &str, account: &str, tail: &str) -> String {
    let mut value = String::with_capacity(prefix.len() + account.len() + tail.len());
    value.push_str(prefix);
    value.push_str(account);
    value.push_str(tail);
    value
}

/// Builds the exact Windows plan for REM11.
#[must_use]
pub(crate) fn plan(remediation: EcRemediationId, target: &EcTargetParams) -> Option<EcCommandPlan> {
    let EcTargetParams::LocalAdminAccount { account_name } = target else {
        return None;
    };
    if remediation != EcRemediationId::Rem11LocalAdminAccount
        || !is_safe_ec_token(account_name)
        || account_name.eq_ignore_ascii_case("Administrator")
        || account_name.eq_ignore_ascii_case("Guest")
    {
        return None;
    }
    Some(EcCommandPlan {
        remediation,
        read_command: script("$n='", account_name, READ_TAIL),
        write_command: script("$n='", account_name, WRITE_TAIL),
        verify_command: script("$n='", account_name, READ_TAIL),
        rollback_command: script("$n='", account_name, ROLLBACK_TAIL),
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
            &target("Audit Admin"),
        )
        .expect("plan");
        assert!(plan.read_command.contains("Get-LocalGroupMember"));
        assert!(plan.read_command.contains("LAST_ENABLED_ADMIN"));
        assert!(plan.write_command.contains("Disable-LocalUser"));
        assert!(plan.rollback_command.contains("Enable-LocalUser"));
    }

    #[test]
    fn builtin_accounts_are_refused() {
        for name in ["Administrator", "administrator", "Guest", "guest"] {
            assert!(
                plan(EcRemediationId::Rem11LocalAdminAccount, &target(name)).is_none(),
                "{name}"
            );
        }
    }

    #[test]
    fn unsafe_names_are_refused() {
        assert!(plan(
            EcRemediationId::Rem11LocalAdminAccount,
            &target("x'; Remove-Item C:\\ -Recurse")
        )
        .is_none());
    }
}
