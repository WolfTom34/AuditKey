//! macOS `EC` family: disable one browser extension (REM20).
//!
//! Chrome/Edge extensions are directories under `Extensions/<id>`; Firefox extensions are
//! `<id>.xpi` files or directories. The item is renamed to `.aak-disabled`, never deleted.
//! Rollback renames it back. The browser must be closed and policy-forced extensions are refused.

use aak_ports::{BrowserId, EcRemediationId, EcTargetParams};

use crate::remediation_macos::MacEcCommandPlan;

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
    {
        return None;
    }
    if *browser == BrowserId::Firefox {
        return firefox_plan(remediation, profile, extension_id);
    }
    if !is_chromium_extension_id(extension_id) {
        return None;
    }
    let (root, process) = match browser {
        BrowserId::Chrome => ("Google/Chrome", "Google Chrome"),
        BrowserId::Edge => ("Microsoft Edge", "Microsoft Edge"),
        BrowserId::Firefox => unreachable!(),
    };
    let mut base = String::from("\"/Users/$(stat -f%Su /dev/console)/Library/Application Support/");
    base.push_str(root);
    base.push('/');
    base.push_str(profile);
    base.push_str("/Extensions/");
    base.push_str(extension_id);
    base.push('"');
    let mut read = String::from("p=");
    read.push_str(&base);
    read.push_str("; if pgrep -x '");
    read.push_str(process);
    read.push_str("' >/dev/null 2>&1; then echo 'browser running' >&2; exit 1; fi; if [ -d \"$p\" ]; then printf '{\"Enabled\":true}\\n'; else printf '{\"Enabled\":false}\\n'; fi");
    let mut write = String::from("p=");
    write.push_str(&base);
    write.push_str("; [ -d \"$p\" ] || { echo 'extension absent' >&2; exit 1; }; mv \"$p\" \"$p.aak-disabled\"");
    let mut rollback = String::from("p=");
    rollback.push_str(&base);
    rollback.push_str("; [ -d \"$p.aak-disabled\" ] && mv \"$p.aak-disabled\" \"$p\" || true");
    Some(MacEcCommandPlan {
        remediation,
        read_script: read,
        write_script: write,
        rollback_script: rollback,
    })
}

fn firefox_plan(
    remediation: EcRemediationId,
    profile: &str,
    extension_id: &str,
) -> Option<MacEcCommandPlan> {
    if !is_firefox_extension_id(extension_id) {
        return None;
    }
    let mut base = String::from(
        "\"/Users/$(stat -f%Su /dev/console)/Library/Application Support/Firefox/Profiles/",
    );
    base.push_str(profile);
    base.push_str("/extensions\"");
    let mut read = String::from("root=");
    read.push_str(&base);
    read.push_str("; x=\"$root/");
    read.push_str(extension_id);
    read.push_str(".xpi\"; d=\"$root/");
    read.push_str(extension_id);
    read.push_str("\"; if pgrep -x firefox >/dev/null 2>&1; then echo 'browser running' >&2; exit 1; fi; for f in '/Applications/Firefox.app/Contents/Resources/distribution/policies.json' '/Library/Application Support/Mozilla/policies.json'; do [ -r \"$f\" ] && grep -Fq '");
    read.push_str(extension_id);
    read.push_str("' \"$f\" && { echo 'force-installed' >&2; exit 1; }; done; if [ -f \"$x\" ] || [ -d \"$d\" ]; then printf '{\"Enabled\":true}\\n'; else printf '{\"Enabled\":false}\\n'; fi");
    let mut write = String::from("root=");
    write.push_str(&base);
    write.push_str("; x=\"$root/");
    write.push_str(extension_id);
    write.push_str(".xpi\"; d=\"$root/");
    write.push_str(extension_id);
    write.push_str("\"; if [ -f \"$x\" ] && [ -d \"$d\" ]; then echo 'ambiguous' >&2; exit 1; fi; if [ -f \"$x\" ]; then mv \"$x\" \"$x.aak-disabled\"; elif [ -d \"$d\" ]; then mv \"$d\" \"$d.aak-disabled\"; else echo 'extension absent' >&2; exit 1; fi");
    let mut rollback = String::from("root=");
    rollback.push_str(&base);
    rollback.push_str("; x=\"$root/");
    rollback.push_str(extension_id);
    rollback.push_str(".xpi\"; d=\"$root/");
    rollback.push_str(extension_id);
    rollback.push_str("\"; if [ -f \"$x.aak-disabled\" ]; then mv \"$x.aak-disabled\" \"$x\"; elif [ -d \"$d.aak-disabled\" ]; then mv \"$d.aak-disabled\" \"$d\"; fi");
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
    fn firefox_extension_is_disabled_by_rename() {
        let plan = plan(
            EcRemediationId::Rem20BrowserExtension,
            &target(BrowserId::Firefox, "uBlock0@raymondhill.net"),
        )
        .expect("plan");
        assert!(plan.write_script.contains("Firefox/Profiles"));
        assert!(plan.write_script.contains("aak-disabled"));
        assert!(plan.read_script.contains("policies.json"));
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
            &target(BrowserId::Firefox, "x'; rm -rf /")
        )
        .is_none());
    }
}
