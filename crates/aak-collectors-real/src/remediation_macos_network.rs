//! macOS `EC` family: SMB signing (REM16).
//!
//! LLMNR and NBT-NS are Windows discovery protocols; macOS has no native equivalent to disable.
//! mDNS is the system Bonjour responder and is not a bounded EC target. Only client SMB signing
//! is executable, through `/etc/nsmb.conf`.

use aak_ports::{DiscoveryProtocolId, EcRemediationId, EcTargetParams};

use crate::remediation_macos::MacEcCommandPlan;

const READ_SCRIPT: &str = r#"f=/etc/nsmb.conf; if [ -r "$f" ] && grep -qiE '^[[:space:]]*signing_required[[:space:]]*=[[:space:]]*yes[[:space:]]*$' "$f"; then printf '{"Enabled":true}\n'; else printf '{"Enabled":false}\n'; fi"#;

const WRITE_SCRIPT: &str = r#"f=/etc/nsmb.conf; touch "$f"; grep -qiE '^\[default\]' "$f" || printf '[default]\n' >> "$f"; if grep -qiE '^[[:space:]]*signing_required[[:space:]]*=' "$f"; then sed -i '' -E 's/^[[:space:]]*signing_required[[:space:]]*=.*/signing_required=yes/' "$f"; else printf 'signing_required=yes\n' >> "$f"; fi"#;

const ROLLBACK_SCRIPT: &str = r#"f=/etc/nsmb.conf; touch "$f"; grep -qiE '^\[default\]' "$f" || printf '[default]\n' >> "$f"; if grep -qiE '^[[:space:]]*signing_required[[:space:]]*=' "$f"; then sed -i '' -E 's/^[[:space:]]*signing_required[[:space:]]*=.*/signing_required=no/' "$f"; else printf 'signing_required=no\n' >> "$f"; fi"#;

/// Builds the exact macOS plan for REM16.
#[must_use]
pub(crate) fn plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    let EcTargetParams::DiscoveryProtocol { protocol } = target else {
        return None;
    };
    if remediation != EcRemediationId::Rem16DiscoveryProtocol
        || *protocol != DiscoveryProtocolId::SmbSigning
    {
        return None;
    }
    Some(MacEcCommandPlan {
        remediation,
        read_script: READ_SCRIPT.into(),
        write_script: WRITE_SCRIPT.into(),
        rollback_script: ROLLBACK_SCRIPT.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(protocol: DiscoveryProtocolId) -> EcTargetParams {
        EcTargetParams::DiscoveryProtocol { protocol }
    }

    #[test]
    fn smb_signing_plan_is_bounded() {
        let plan = plan(
            EcRemediationId::Rem16DiscoveryProtocol,
            &target(DiscoveryProtocolId::SmbSigning),
        )
        .expect("plan");
        assert!(plan.read_script.contains("/etc/nsmb.conf"));
        assert!(plan.write_script.contains("signing_required=yes"));
        assert!(plan.rollback_script.contains("signing_required=no"));
    }

    #[test]
    fn windows_only_protocols_are_refused() {
        for protocol in [
            DiscoveryProtocolId::Llmnr,
            DiscoveryProtocolId::NbtNs,
            DiscoveryProtocolId::Mdns,
        ] {
            assert!(
                plan(EcRemediationId::Rem16DiscoveryProtocol, &target(protocol)).is_none(),
                "{protocol:?}"
            );
        }
    }
}
