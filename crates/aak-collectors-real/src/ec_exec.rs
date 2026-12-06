//! Bounded Windows `EC` execution primitives.
//!
//! This module owns the pure parts of `HST06`/`HST07`: the exact readback contract, the
//! deterministic evidence digest, and the bounded elevation envelope. It never decides that a
//! remediation succeeded — only the independent readback does.

use aak_ports::{
    sha256_digest, ArtifactKind, DiscoveryProtocolId, EcRemediationId, EcTargetParams, EvidenceRef,
    OriginTag, UsbPolicyId,
};

/// PowerShell executable used by the bounded envelope.
pub const POWERSHELL: &str = "powershell";

/// Argument prefix shared by every bounded PowerShell call (no profile, no interactive input).
pub const POWERSHELL_ARGS: [&str; 5] = [
    "-NoProfile",
    "-NonInteractive",
    "-ExecutionPolicy",
    "Bypass",
    "-Command",
];

/// Expected post-condition for one `EC`.
///
/// Returns the projected field and the required boolean value. The target is part of the
/// contract because parameterized actions (REM14/REM16/REM20) read a different field per
/// service, protocol, or extension. Actions with a non-boolean or multi-condition readback
/// return `None` here and are verified by their family adapter.
#[must_use]
pub fn post_condition(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<(&'static str, bool)> {
    match remediation {
        EcRemediationId::Rem01EnableFirewall => Some(("Enabled", true)),
        EcRemediationId::Rem02EnableRealtimeAv => Some(("RealTimeProtectionEnabled", true)),
        EcRemediationId::Rem04DisableGuestAccount => Some(("Enabled", false)),
        EcRemediationId::Rem05DisableExposedService | EcRemediationId::Rem06RestrictInboundRule => {
            Some(("Enabled", false))
        }
        // REM03: `Enabled` means the machine inactivity timeout is configured to the target.
        EcRemediationId::Rem03SessionLockTimeout => Some(("Enabled", true)),
        // REM11: `Enabled` is the local account state.
        EcRemediationId::Rem11LocalAdminAccount => Some(("Enabled", false)),
        // REM12: `Exists` is the share presence.
        EcRemediationId::Rem12SmbShare => Some(("Exists", false)),
        // REM14: `Enabled` means the selected service is still exposed.
        EcRemediationId::Rem14ExposedService => Some(("Enabled", false)),
        // REM16: `Enabled` means the insecure protocol is still enabled, except SMB signing
        // where `Enabled` means signing is required.
        EcRemediationId::Rem16DiscoveryProtocol => match target {
            EcTargetParams::DiscoveryProtocol {
                protocol: DiscoveryProtocolId::SmbSigning,
            } => Some(("Enabled", true)),
            _ => Some(("Enabled", false)),
        },
        // REM17: `Enabled` means at least one host UPnP service is running.
        EcRemediationId::Rem17UpnpHost => Some(("Enabled", false)),
        // REM19: `Enabled` means the block or read-only restriction is active.
        EcRemediationId::Rem19UsbPolicy => match target {
            EcTargetParams::UsbPolicy {
                policy: UsbPolicyId::Block | UsbPolicyId::ReadOnly,
            } => Some(("Enabled", true)),
            _ => None,
        },
        // REM07/REM22: `Enabled` means the package probe now succeeds.
        EcRemediationId::Rem07InstallUpdates | EcRemediationId::Rem22AvInstall => {
            Some(("Enabled", true))
        }
        // REM09: `Enabled` means the system volume is encrypted or encrypting.
        EcRemediationId::Rem09DiskEncryption => Some(("Enabled", true)),
        // REM20: `Enabled` means the extension directory is still active.
        EcRemediationId::Rem20BrowserExtension => Some(("Enabled", false)),
        // REM21: `Enabled` means a Time Machine destination is configured.
        EcRemediationId::Rem21Backup => Some(("Enabled", true)),
    }
}

/// Evaluates the independent readback against the declared post-condition.
///
/// Returns `None` when the payload is not a readable projected state, so an unparsable readback
/// can never be mistaken for success.
#[must_use]
pub fn condition_verified(
    remediation: EcRemediationId,
    target: &EcTargetParams,
    json: &str,
) -> Option<bool> {
    let (_, expected) = post_condition(remediation, target)?;
    let actual = projected_value(remediation, target, json)?;
    Some(actual == expected)
}

/// Reads the projected boolean for `remediation` from a readback payload.
#[must_use]
pub fn projected_value(
    remediation: EcRemediationId,
    target: &EcTargetParams,
    json: &str,
) -> Option<bool> {
    let (field, _) = post_condition(remediation, target)?;
    first_object(json)?.get(field)?.as_bool()
}

/// Evaluates a rollback: the readback must equal the value captured before the remediation.
///
/// An unparsable pre-state or readback returns `None`; no default value is ever substituted.
#[must_use]
pub fn rollback_verified(
    remediation: EcRemediationId,
    target: &EcTargetParams,
    before_json: &str,
    after_json: &str,
) -> Option<bool> {
    let before = projected_value(remediation, target, before_json)?;
    let after = projected_value(remediation, target, after_json)?;
    Some(before == after)
}

/// Returns whether a readback explicitly defers verification until a reboot.
#[must_use]
pub fn deferred(json: &str) -> bool {
    first_object(json).and_then(|value| value.get("Deferred").and_then(serde_json::Value::as_bool))
        == Some(true)
}

fn first_object(json: &str) -> Option<serde_json::Value> {
    let value = serde_json::from_str::<serde_json::Value>(json).ok()?;
    match value {
        serde_json::Value::Array(entries) => entries.into_iter().next(),
        other => Some(other),
    }
}

/// Encodes `script` as the UTF-16LE base64 payload accepted by `-EncodedCommand`.
#[must_use]
pub fn encode_powershell(script: &str) -> String {
    let mut bytes = Vec::with_capacity(script.len() * 2);
    for unit in script.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    base64(&bytes)
}

/// Returns the exact readback script for one remediation and target.
#[must_use]
pub fn readback_script(remediation: EcRemediationId, target: &EcTargetParams) -> Option<String> {
    let plan = crate::remediation_real::plan_for(remediation, target)?;
    Some(plan.verify_command)
}

/// Builds the deterministic evidence reference shared by every bounded `EC` adapter.
#[must_use]
pub fn evidence_ref(
    remediation: EcRemediationId,
    target: &EcTargetParams,
    pre_digest: &[u8; 32],
    post_text: &str,
    exit_code: i32,
    verified: bool,
) -> EvidenceRef {
    let mut material = Vec::with_capacity(104);
    material.extend_from_slice(b"AAK-EC-EVIDENCE-V1\n");
    material.push(remediation as u8);
    material.extend_from_slice(&target.digest());
    material.extend_from_slice(pre_digest);
    material.extend_from_slice(&sha256_digest(post_text.as_bytes()));
    material.push(u8::from(verified));
    material.extend_from_slice(&exit_code.to_be_bytes());
    EvidenceRef {
        sha256: sha256_digest(&material),
        revision: 1,
        len_kb: u16::try_from(post_text.len().saturating_add(1023) / 1024)
            .unwrap_or(u16::MAX)
            .max(1),
        origin_tag: OriginTag::Real,
        kind: ArtifactKind::HostEvidence,
    }
}

/// Whether a launch line proves the process already holds the administrator role.
#[must_use]
pub fn elevation_reported(text: &str) -> bool {
    text.trim().eq_ignore_ascii_case("True")
}

/// Bounded elevation launcher: one `Start-Process -Verb RunAs`, waited, exit code only.
///
/// The launcher never keeps a privileged process alive and never captures privileged stdout;
/// the independent readback remains the only source of truth.
#[must_use]
pub fn elevation_launcher(script: &str) -> String {
    let encoded = encode_powershell(script);
    format!(
        "$p = Start-Process -FilePath powershell -Verb RunAs -Wait -PassThru -WindowStyle Hidden \
         -ArgumentList '-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass',\
         '-EncodedCommand','{encoded}'; $p.ExitCode"
    )
}

fn base64(input: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).map_or(0, |byte| u32::from(*byte));
        let b2 = chunk.get(2).map_or(0, |byte| u32::from(*byte));
        let triple = (b0 << 16) | (b1 << 8) | b2;
        output.push(char::from(ALPHABET[((triple >> 18) & 0x3F) as usize]));
        output.push(char::from(ALPHABET[((triple >> 12) & 0x3F) as usize]));
        output.push(if chunk.len() > 1 {
            char::from(ALPHABET[((triple >> 6) & 0x3F) as usize])
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            char::from(ALPHABET[(triple & 0x3F) as usize])
        } else {
            '='
        });
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use aak_ports::FirewallProfileId;

    fn firewall_target() -> EcTargetParams {
        EcTargetParams::FirewallProfile {
            profile: FirewallProfileId::Public,
        }
    }

    #[test]
    fn projected_states_are_read_or_refused_never_guessed() {
        assert_eq!(
            condition_verified(
                EcRemediationId::Rem01EnableFirewall,
                &firewall_target(),
                r#"{"Enabled":true}"#
            ),
            Some(true)
        );
        assert_eq!(
            condition_verified(
                EcRemediationId::Rem01EnableFirewall,
                &firewall_target(),
                r#"{"Enabled":false}"#
            ),
            Some(false)
        );
        assert_eq!(
            condition_verified(
                EcRemediationId::Rem01EnableFirewall,
                &firewall_target(),
                r#"[{"Enabled":true}]"#
            ),
            Some(true)
        );
        assert_eq!(
            condition_verified(
                EcRemediationId::Rem04DisableGuestAccount,
                &EcTargetParams::GuestAccount {
                    sid: "S-1-5-21-1-2-3-501".into(),
                },
                r#"{"Enabled":false}"#
            ),
            Some(true)
        );
        assert_eq!(
            condition_verified(
                EcRemediationId::Rem02EnableRealtimeAv,
                &EcTargetParams::DefenderRealtime,
                r#"{"Enabled":true}"#
            ),
            None
        );
        assert_eq!(
            condition_verified(
                EcRemediationId::Rem01EnableFirewall,
                &firewall_target(),
                "Enabled : True"
            ),
            None
        );
        assert_eq!(
            condition_verified(
                EcRemediationId::Rem01EnableFirewall,
                &firewall_target(),
                "{}"
            ),
            None
        );
    }

    #[test]
    fn powershell_encoding_matches_the_utf16le_contract() {
        assert_eq!(encode_powershell("A"), "QQA=");
        assert_eq!(encode_powershell("AB"), "QQBCAA==");
        assert_eq!(encode_powershell(""), "");
        assert!(elevation_reported("True\n"));
        assert!(!elevation_reported("False"));
    }

    #[test]
    fn readback_scripts_project_a_single_boolean() {
        let script = readback_script(
            EcRemediationId::Rem01EnableFirewall,
            &EcTargetParams::FirewallProfile {
                profile: FirewallProfileId::Public,
            },
        )
        .expect("REM01");
        assert!(script.contains("Get-NetFirewallProfile"));
        assert!(script.contains("ConvertTo-Json"));
        assert!(readback_script(
            EcRemediationId::Rem03SessionLockTimeout,
            &EcTargetParams::DefenderRealtime
        )
        .is_none());
    }

    #[test]
    fn elevation_launcher_is_bounded_and_never_persistent() {
        let launcher = elevation_launcher("Get-Date");
        assert!(launcher.contains("-Verb RunAs"));
        assert!(launcher.contains("-Wait"));
        assert!(launcher.contains("-EncodedCommand"));
        assert!(launcher.contains("ExitCode"));
        assert!(!launcher.contains("Start-Process powershell -NoExit"));
    }

    #[test]
    fn rollback_compares_the_readback_to_the_captured_value() {
        assert_eq!(
            rollback_verified(
                EcRemediationId::Rem01EnableFirewall,
                &firewall_target(),
                r#"{"Enabled":false}"#,
                r#"{"Enabled":false}"#
            ),
            Some(true)
        );
        assert_eq!(
            rollback_verified(
                EcRemediationId::Rem01EnableFirewall,
                &firewall_target(),
                r#"{"Enabled":false}"#,
                r#"{"Enabled":true}"#
            ),
            Some(false)
        );
        assert_eq!(
            rollback_verified(
                EcRemediationId::Rem01EnableFirewall,
                &firewall_target(),
                "Enabled : False",
                r#"{"Enabled":false}"#
            ),
            None
        );
        assert_eq!(
            projected_value(
                EcRemediationId::Rem02EnableRealtimeAv,
                &EcTargetParams::DefenderRealtime,
                r#"{"RealTimeProtectionEnabled":false}"#
            ),
            Some(false)
        );
        assert_eq!(
            projected_value(
                EcRemediationId::Rem01EnableFirewall,
                &firewall_target(),
                "{}"
            ),
            None
        );
    }
}
