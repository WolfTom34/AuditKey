//! macOS `EC` family: disable one Chromium browser extension (REM20).
//!
//! The extension directory is renamed to `<id>.aak-disabled`, never deleted. Rollback renames it
//! back. Chrome/Edge must be closed. Firefox uses a different layout and is refused.

use aak_ports::{BrowserId, EcRemediationId, EcTargetParams};

use crate::remediation_macos::MacEcCommandPlan;

fn is_chromium_extension_id(value: &str) -> bool {
    value.len() == 32
        && value
            .chars()
            .all(|character| ('a'..='p').contains(&character))
}

/// Builds the exact macOS plan for REM20.
#[must_use]
pub(crate) fn plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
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
    let (root, process) = match browser {
        BrowserId::Chrome => ("Google/Chrome", "Google Chrome"),
        BrowserId::Edge => ("Microsoft Edge", "Microsoft Edge"),
        BrowserId::Firefox => return None,
    };
    let mut read = String::from("p=\"$HOME/Library/Application Support/");
    read.push_str(root);
    read.push('/');
    read.push_str(profile);
    read.push_str("/Extensions/");
    read.push_str(extension_id);
    read.push_str("\"; if pgrep -x '");
    read.push_str(process);
    read.push_str("' >/dev/null 2>&1; then echo 'browser running' >&2; exit 1; fi; if [ -d \"$p\" ]; then printf '{\"Enabled\":true}\\n'; else printf '{\"Enabled\":false}\\n'; fi");
    let mut write = String::from("p=\"$HOME/Library/Application Support/");
    write.push_str(root);
    write.push('/');
    write.push_str(profile);
    write.push_str("/Extensions/");
    write.push_str(extension_id);
    write.push_str("\"; [ -d \"$p\" ] || { echo 'extension absent' >&2; exit 1; }; mv \"$p\" \"$p.aak-disabled\"");
    let mut rollback = String::from("p=\"$HOME/Library/Application Support/");
    rollback.push_str(root);
    rollback.push('/');
    rollback.push_str(profile);
    rollback.push_str("/Extensions/");
    rollback.push_str(extension_id);
    rollback.push_str("\"; [ -d \"$p.aak-disabled\" ] && mv \"$p.aak-disabled\" \"$p\" || true");
    Some(MacEcCommandPlan {
        remediation,
        read_script: read,
        write_script: write,
        rollback_script: rollback,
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
        assert!(plan.write_script.contains("mv \"$p\" \"$p.aak-disabled\""));
        assert!(plan
            .rollback_script
            .contains("mv \"$p.aak-disabled\" \"$p\""));
        assert!(plan.read_script.contains("pgrep -x 'Google Chrome'"));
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
    }
}
