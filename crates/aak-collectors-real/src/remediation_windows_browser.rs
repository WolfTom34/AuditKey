//! Windows `EC` family: disable one Chromium browser extension (REM20).
//!
//! The extension directory is renamed to `<id>.aak-disabled`, never deleted. Rollback renames it
//! back. Chrome/Edge must be closed and the extension must not be force-installed by policy.

use aak_ports::{BrowserId, EcRemediationId, EcTargetParams};

use crate::remediation_real::EcCommandPlan;

const CHROME_ROOT: &str = "Google\\Chrome\\User Data";
const EDGE_ROOT: &str = "Microsoft\\Edge\\User Data";

fn is_chromium_extension_id(value: &str) -> bool {
    value.len() == 32
        && value
            .chars()
            .all(|character| ('a'..='p').contains(&character))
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
        || !is_chromium_extension_id(extension_id)
    {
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
        BrowserId::Firefox => return None,
    };
    let mut read = String::from("$p=Join-Path $env:LOCALAPPDATA '");
    read.push_str(root);
    read.push('\\');
    read.push_str(profile);
    read.push_str("\\Extensions\\");
    read.push_str(extension_id);
    read.push_str("'; $src=Join-Path $p ''; $pol=Get-ItemProperty -Path '");
    read.push_str(policy);
    read.push_str("' -ErrorAction SilentlyContinue; if ($null -ne $pol -and ($pol.PSObject.Properties.Value | Where-Object { $_ -like '");
    read.push_str(extension_id);
    read.push_str("*' })) { Write-Error 'FORCE_INSTALLED'; exit 1 }; if (Get-Process ");
    read.push_str(process);
    read.push_str(" -ErrorAction SilentlyContinue) { Write-Error 'BROWSER_RUNNING'; exit 1 }; $on=Test-Path -LiteralPath $src; [pscustomobject]@{Enabled=$on} | ConvertTo-Json -Compress");
    let mut write = String::from("$src=Join-Path $env:LOCALAPPDATA '");
    write.push_str(root);
    write.push('\\');
    write.push_str(profile);
    write.push_str("\\Extensions\\");
    write.push_str(extension_id);
    write.push_str("'; if (-not (Test-Path -LiteralPath $src)) { Write-Error 'EXTENSION_ABSENT'; exit 1 }; Rename-Item -LiteralPath $src -NewName '");
    write.push_str(extension_id);
    write.push_str(".aak-disabled'");
    let mut rollback = String::from("$src=Join-Path $env:LOCALAPPDATA '");
    rollback.push_str(root);
    rollback.push('\\');
    rollback.push_str(profile);
    rollback.push_str("\\Extensions\\");
    rollback.push_str(extension_id);
    rollback.push_str("'; $dst=\"$src.aak-disabled\"; if (Test-Path -LiteralPath $dst) { Rename-Item -LiteralPath $dst -NewName '");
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
    fn firefox_and_invalid_ids_are_refused() {
        assert!(plan(
            EcRemediationId::Rem20BrowserExtension,
            &target(BrowserId::Firefox, &"a".repeat(32))
        )
        .is_none());
        assert!(plan(
            EcRemediationId::Rem20BrowserExtension,
            &target(BrowserId::Chrome, "short")
        )
        .is_none());
        assert!(plan(
            EcRemediationId::Rem20BrowserExtension,
            &target(BrowserId::Chrome, &"z".repeat(32))
        )
        .is_none());
    }
}
