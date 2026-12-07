//! Windows `EC` family: disable one browser extension (REM20).
//!
//! Chrome/Edge extensions are directories under `Extensions/<id>`; Firefox extensions are
//! `<id>.xpi` files or directories. The item is renamed to `.aak-disabled`, never deleted.
//! Rollback renames it back. The browser must be closed and policy-forced extensions are refused.

use aak_ports::{BrowserId, EcRemediationId, EcTargetParams};

use crate::remediation_real::EcCommandPlan;

const CHROME_ROOT: &str = "Google\\Chrome\\User Data";
const EDGE_ROOT: &str = "Microsoft\\Edge\\User Data";
const FIREFOX_ROOT: &str = "Mozilla\\Firefox\\Profiles";

fn is_chromium_extension_id(value: &str) -> bool {
    value.len() == 32
        && value
            .chars()
            .all(|character| ('a'..='p').contains(&character))
}

fn is_firefox_extension_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.trim() == value
        && !value.contains("..")
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '.' | '_' | '-' | '@' | '{' | '}' | ':')
        })
}

/// Builds the exact Windows plan for REM20.
#[must_use]
pub(crate) fn plan(remediation: EcRemediationId, target: &EcTargetParams) -> Option<EcCommandPlan> {
    let EcTargetParams::BrowserExtension {
        browser,
        profile,
        extension_id,
    } = target
    else {
        return None;
    };
    if remediation != EcRemediationId::Rem20BrowserExtension
        || !aak_ports::is_safe_ec_token(profile)
    {
        return None;
    }
    if *browser == BrowserId::Firefox {
        return firefox_plan(remediation, profile, extension_id);
    }
    if !is_chromium_extension_id(extension_id) {
        return None;
    }
    let (root, policy, process) = match browser {
        BrowserId::Chrome => (
            CHROME_ROOT,
            "HKLM:\\SOFTWARE\\Policies\\Google\\Chrome\\ExtensionInstallForcelist",
            "chrome",
        ),
        BrowserId::Edge => (
            EDGE_ROOT,
            "HKLM:\\SOFTWARE\\Policies\\Microsoft\\Edge\\ExtensionInstallForcelist",
            "msedge",
        ),
        BrowserId::Firefox => unreachable!(),
    };
    let mut read = String::from("$p=Join-Path $env:LOCALAPPDATA '");
    read.push_str(root);
    read.push('\\');
    read.push_str(profile);
    read.push_str("\\Extensions\\");
    read.push_str(extension_id);
    read.push_str("'; $pol=Get-ItemProperty -Path '");
    read.push_str(policy);
    read.push_str("' -ErrorAction SilentlyContinue; if ($null -ne $pol -and ($pol.PSObject.Properties.Value | Where-Object { $_ -like '");
    read.push_str(extension_id);
    read.push_str("*' })) { Write-Error 'FORCE_INSTALLED'; exit 1 }; if (Get-Process ");
    read.push_str(process);
    read.push_str(" -ErrorAction SilentlyContinue) { Write-Error 'BROWSER_RUNNING'; exit 1 }; $on=Test-Path -LiteralPath $p; [pscustomobject]@{Enabled=$on} | ConvertTo-Json -Compress");
    let mut write = String::from("$p=Join-Path $env:LOCALAPPDATA '");
    write.push_str(root);
    write.push('\\');
    write.push_str(profile);
    write.push_str("\\Extensions\\");
    write.push_str(extension_id);
    write.push_str("'; if (-not (Test-Path -LiteralPath $p)) { Write-Error 'EXTENSION_ABSENT'; exit 1 }; Rename-Item -LiteralPath $p -NewName '");
    write.push_str(extension_id);
    write.push_str(".aak-disabled'");
    let mut rollback = String::from("$p=Join-Path $env:LOCALAPPDATA '");
    rollback.push_str(root);
    rollback.push('\\');
    rollback.push_str(profile);
    rollback.push_str("\\Extensions\\");
    rollback.push_str(extension_id);
    rollback.push_str("'; $d=\"$p.aak-disabled\"; if (Test-Path -LiteralPath $d) { Rename-Item -LiteralPath $d -NewName '");
    rollback.push_str(extension_id);
    rollback.push_str("' }");
    Some(EcCommandPlan {
        remediation,
        read_command: read.clone(),
        write_command: write,
        verify_command: read,
        rollback_command: rollback,
    })
}

fn firefox_plan(
    remediation: EcRemediationId,
    profile: &str,
    extension_id: &str,
) -> Option<EcCommandPlan> {
    if !is_firefox_extension_id(extension_id) {
        return None;
    }
    let mut base = String::from("Join-Path $env:APPDATA '");
    base.push_str(FIREFOX_ROOT);
    base.push('\\');
    base.push_str(profile);
    base.push_str("\\extensions'");
    let mut read = String::from("$root=");
    read.push_str(&base);
    read.push_str("; $x=Join-Path $root '");
    read.push_str(extension_id);
    read.push_str(".xpi'; $d=Join-Path $root '");
    read.push_str(extension_id);
    read.push_str("'; if (Get-Process firefox -ErrorAction SilentlyContinue) { Write-Error 'BROWSER_RUNNING'; exit 1 }; $pol=Get-ItemProperty -Path 'HKLM:\\SOFTWARE\\Policies\\Mozilla\\Firefox' -ErrorAction SilentlyContinue; if ($null -ne $pol -and ($pol.PSObject.Properties.Value | Where-Object { $_.ToString().Contains('");
    read.push_str(extension_id);
    read.push_str("') })) { Write-Error 'FORCE_INSTALLED'; exit 1 }; $on=(Test-Path -LiteralPath $x) -or (Test-Path -LiteralPath $d); [pscustomobject]@{Enabled=$on} | ConvertTo-Json -Compress");
    let mut write = String::from("$root=");
    write.push_str(&base);
    write.push_str("; $x=Join-Path $root '");
    write.push_str(extension_id);
    write.push_str(".xpi'; $d=Join-Path $root '");
    write.push_str(extension_id);
    write.push_str("'; if ((Test-Path -LiteralPath $x) -and (Test-Path -LiteralPath $d)) { Write-Error 'AMBIGUOUS'; exit 1 }; if (Test-Path -LiteralPath $x) { Rename-Item -LiteralPath $x -NewName '");
    write.push_str(extension_id);
    write.push_str(".xpi.aak-disabled' } elseif (Test-Path -LiteralPath $d) { Rename-Item -LiteralPath $d -NewName '");
    write.push_str(extension_id);
    write.push_str(".aak-disabled' } else { Write-Error 'EXTENSION_ABSENT'; exit 1 }");
    let mut rollback = String::from("$root=");
    rollback.push_str(&base);
    rollback.push_str("; $x=Join-Path $root '");
    rollback.push_str(extension_id);
    rollback.push_str(".xpi'; $d=Join-Path $root '");
    rollback.push_str(extension_id);
    rollback.push_str("'; if (Test-Path -LiteralPath \"$x.aak-disabled\") { Rename-Item -LiteralPath \"$x.aak-disabled\" -NewName '");
    rollback.push_str(extension_id);
    rollback.push_str(".xpi' } elseif (Test-Path -LiteralPath \"$d.aak-disabled\") { Rename-Item -LiteralPath \"$d.aak-disabled\" -NewName '");
    rollback.push_str(extension_id);
    rollback.push_str("' }");
    Some(EcCommandPlan {
        remediation,
        read_command: read.clone(),
        write_command: write,
        verify_command: read,
        rollback_command: rollback,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(browser: BrowserId, id: &str) -> EcTargetParams {
        EcTargetParams::BrowserExtension {
            browser,
            profile: "Default".into(),
            extension_id: id.into(),
        }
    }

    #[test]
    fn chrome_extension_is_disabled_by_rename() {
        let id = "a".repeat(32);
        let plan = plan(
            EcRemediationId::Rem20BrowserExtension,
            &target(BrowserId::Chrome, &id),
        )
        .expect("plan");
        assert!(plan.write_command.contains("Rename-Item"));
        assert!(plan.write_command.contains(".aak-disabled"));
        assert!(plan.read_command.contains("ExtensionInstallForcelist"));
        assert!(plan.rollback_command.contains("Rename-Item"));
    }

    #[test]
    fn firefox_extension_is_disabled_by_rename() {
        let plan = plan(
            EcRemediationId::Rem20BrowserExtension,
            &target(BrowserId::Firefox, "uBlock0@raymondhill.net"),
        )
        .expect("plan");
        assert!(plan.write_command.contains("Mozilla\\Firefox\\Profiles"));
        assert!(plan.write_command.contains(".xpi.aak-disabled"));
        assert!(plan.read_command.contains("Get-Process firefox"));
    }

    #[test]
    fn invalid_ids_are_refused() {
        assert!(plan(
            EcRemediationId::Rem20BrowserExtension,
            &target(BrowserId::Chrome, "short")
        )
        .is_none());
        assert!(plan(
            EcRemediationId::Rem20BrowserExtension,
            &target(BrowserId::Firefox, "x'; Remove-Item C:\\")
        )
        .is_none());
    }
}
