//! macOS `EC` family: configure a Time Machine destination (REM21).
//!
//! Scope is limited to adding a mounted `/Volumes/...` destination and verifying it is listed by
//! `tmutil`. The restore test remains AM (REM25). Rollback removes the destination.

use aak_ports::{EcRemediationId, EcTargetParams};

use crate::remediation_macos::MacEcCommandPlan;

/// Builds the exact macOS plan for REM21.
#[must_use]
pub(crate) fn plan(
    remediation: EcRemediationId,
    target: &EcTargetParams,
) -> Option<MacEcCommandPlan> {
    let EcTargetParams::BackupJob {
        target_ref: _,
        target_path,
    } = target
    else {
        return None;
    };
    if remediation != EcRemediationId::Rem21Backup
        || !target_path.starts_with("/Volumes/")
        || !aak_ports::is_safe_absolute_package_path(target_path)
    {
        return None;
    }
    let mut read = String::from("t='");
    read.push_str(target_path);
    read.push_str(
        r#"'; out=$(tmutil destinationinfo 2>/dev/null); dest=0; printf '%s' "$out" | grep -Fq "$t" && dest=1; writable=0; [ -d "$t" ] && [ -w "$t" ] && writable=1; latest=$(tmutil latestbackup 2>/dev/null || true); case "$latest" in *'"'*|*'\\'*|*';'*) latest='';; esac; artifact=false; [ -n "$latest" ] && [ -e "$latest" ] && artifact=true; if [ "$dest" -eq 1 ] && [ "$writable" -eq 1 ]; then on=true; else on=false; fi; printf '{"Enabled":%s,"DestinationPresent":%s,"Writable":%s,"LatestBackup":"%s","ArtifactVerified":%s}\n' "$on" "$dest" "$writable" "$latest" "$artifact""#,
    );
    let mut write = String::from("tmutil setdestination -a '");
    write.push_str(target_path);
    write.push('\'');
    let mut rollback = String::from("t='");
    rollback.push_str(target_path);
    rollback.push_str("'; id=$(tmutil destinationinfo 2>/dev/null | awk -F': ' -v t=\"$t\" '/^Mount Point/ {mp=$2} /^ID/ {if (index(mp,t)>0) {print $2; exit}}'); [ -n \"$id\" ] && tmutil removedestination \"$id\" 2>/dev/null || true");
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

    #[test]
    fn time_machine_destination_plan_is_bounded() {
        let plan = plan(
            EcRemediationId::Rem21Backup,
            &EcTargetParams::BackupJob {
                target_ref: "backup-1".into(),
                target_path: "/Volumes/AAK-BACKUP".into(),
            },
        )
        .expect("plan");
        assert!(plan.read_script.contains("tmutil destinationinfo"));
        assert!(plan.read_script.contains("tmutil latestbackup"));
        assert!(plan.read_script.contains("Writable"));
        assert!(plan.write_script.contains("tmutil setdestination -a"));
        assert!(plan.rollback_script.contains("tmutil removedestination"));
    }

    #[test]
    fn non_volume_targets_are_refused() {
        for target_ref in ["/tmp/backup", "/Volumes/../etc", "relative"] {
            assert!(
                plan(
                    EcRemediationId::Rem21Backup,
                    &EcTargetParams::BackupJob {
                        target_ref: "backup-1".into(),
                        target_path: target_ref.into(),
                    }
                )
                .is_none(),
                "{target_ref}"
            );
        }
    }
}
