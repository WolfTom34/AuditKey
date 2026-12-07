//! macOS `EC` family: SMB signing (REM16).
//!
//! LLMNR and NBT-NS are Windows discovery protocols; macOS has no native equivalent to disable.
//! mDNS is the system Bonjour responder and is not a bounded EC target. Only client SMB signing
//! is executable, through the `[default]` section of `/etc/nsmb.conf`.

use aak_ports::{DiscoveryProtocolId, EcRemediationId, EcTargetParams};

use crate::remediation_macos::MacEcCommandPlan;

const READ_SCRIPT: &str = r#"f=/etc/nsmb.conf; [ -r "$f" ] || { printf '{"Enabled":false}\n'; exit 0; }; awk -v found=0 '/^[[:space:]]*\[/ { sec=$0; gsub(/[[:space:]]/,"",sec); in_default=(sec=="[default]"); next } in_default && /^[[:space:]]*signing_required[[:space:]]*=/ { line=$0; sub(/^[^=]*=[[:space:]]*/,"",line); gsub(/[[:space:]]/,"",line); if (tolower(line)=="yes") found=1 } END { if (found) print "{\"Enabled\":true}"; else print "{\"Enabled\":false}" }' "$f""#;

fn write_script(value: &str) -> String {
    format!(
        "f=/etc/nsmb.conf; touch \"$f\"; tmp=$(mktemp /tmp/aak-nsmb.XXXXXX) || exit 1; awk -v val={value} 'BEGIN {{ in_default=0; done=0; seen=0 }} /^[[:space:]]*\\[/ {{ if (in_default && !done) print \"signing_required=\" val; sec=$0; gsub(/[[:space:]]/,\"\",sec); in_default=(sec==\"[default]\"); if (in_default) seen=1; print; next }} in_default && /^[[:space:]]*signing_required[[:space:]]*=/ {{ print \"signing_required=\" val; done=1; next }} {{ print }} END {{ if (in_default && !done) print \"signing_required=\" val; if (!seen) {{ print \"[default]\"; print \"signing_required=\" val }} }}' \"$f\" > \"$tmp\" && mv \"$tmp\" \"$f\" && chmod 644 \"$f\""
    )
}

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
        write_script: write_script("yes"),
        rollback_script: write_script("no"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(protocol: DiscoveryProtocolId) -> EcTargetParams {
        EcTargetParams::DiscoveryProtocol { protocol }
    }

    #[test]
    fn smb_signing_plan_is_bounded_to_default_section() {
        let plan = plan(
            EcRemediationId::Rem16DiscoveryProtocol,
            &target(DiscoveryProtocolId::SmbSigning),
        )
        .expect("plan");
        assert!(plan.read_script.contains("/etc/nsmb.conf"));
        assert!(plan.read_script.contains("[default]"));
        assert!(plan.write_script.contains("signing_required="));
        assert!(plan.write_script.contains("in_default"));
        assert!(plan.rollback_script.contains("val=no"));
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
