//! Stable reason codes persisted in collector outputs and deliverables.
//!
//! Codes are append-only: changing an existing value breaks evidence interpretation.

/// Target OS unsupported.
pub const UNSUPPORTED_OS: u16 = 1;
/// `H02` offline EOL table absent from the corpus.
pub const H02_EOL_TABLE_ABSENT: u16 = 20;
/// `H03` macOS pending-reboot default `unknown`.
pub const H03_MACOS_UNKNOWN: u16 = 30;
/// `H03` Windows registry probe failed for a reason other than "key absent".
pub const H03_REG_ACCESS_FAILED: u16 = 32;
/// `H04` local update history could not be read.
pub const H04_LOCAL_HISTORY_UNREADABLE: u16 = 40;
/// `H09` Secure Boot not applicable because the machine is not UEFI.
pub const H09_NOT_UEFI: u16 = 90;
/// `H09` hardware chip dimension not collected in V1.
pub const H09_CHIP_NOT_COLLECTED: u16 = 91;
/// Control outside the implemented collector scope.
pub const UNSUPPORTED_CONTROL: u16 = 99;
/// Probe executable missing or failed to spawn.
pub const PROBE_EXEC_FAILED: u16 = 120;
/// Probe exceeded its execution budget.
pub const PROBE_BUDGET_EXCEEDED: u16 = 121;

/// `EC` execution profile refuses every remediation.
pub const EC_PROFILE_REFUSED: u16 = 130;
/// `EC` unqualified execution requested outside `TEST`.
pub const EC_UNQUALIFIED_IN_PRODUCTION: u16 = 131;
/// `EC` targets the local Windows host; another host OS is unsupported.
pub const EC_HOST_NOT_WINDOWS: u16 = 132;
/// `EC` approval does not match the target or is already consumed.
pub const EC_TARGET_MISMATCH: u16 = 133;
/// `EC` pre-state diverged between approval and execution.
pub const EC_PRE_STATE_DIVERGED: u16 = 134;
/// `EC` pre-state or readback could not be read.
pub const EC_PRE_STATE_UNREADABLE: u16 = 135;
/// `EC` has no named backend or post-condition.
pub const EC_NO_PLAN: u16 = 136;
/// `EC` elevation was refused or did not return an exit code.
pub const EC_ELEVATION_REFUSED: u16 = 137;
/// `EC` has no verifiable macOS backend for this remediation (best-effort/refusal).
pub const EC_MACOS_NOT_VERIFIABLE: u16 = 138;
/// `EC` targets the local macOS host; another host OS is unsupported.
pub const EC_HOST_NOT_MACOS: u16 = 139;
/// `EC` production execution requires the privileged macOS helper sidecar.
pub const EC_HELPER_REQUIRED: u16 = 141;
/// `EC` execution exceeded its budget; the effect may be unknown.
pub const EC_EXEC_TIMEOUT: u16 = 142;
/// `EC` privileged write carried no approval binding.
pub const EC_APPROVAL_REQUIRED: u16 = 143;
/// `EC` approval binding does not match the target or pre-state.
pub const EC_APPROVAL_INVALID: u16 = 144;
/// `EC` approval was already consumed in this helper session.
pub const EC_APPROVAL_REPLAY: u16 = 145;
/// `EC` peer is not the signed application.
pub const EC_PEER_REJECTED: u16 = 146;
/// `EC` package path, extension, or source file is invalid.
pub const EC_PACKAGE_INVALID: u16 = 147;
/// `EC` package signature is invalid or its signer does not match.
pub const EC_PACKAGE_SIGNER_MISMATCH: u16 = 148;
/// `EC` package is not notarized or was rejected by `spctl`.
pub const EC_PACKAGE_NOTARIZATION_INVALID: u16 = 149;
/// `EC` package staging directory is unavailable or invalid.
pub const EC_STAGING_INVALID: u16 = 150;
/// `EC` package digest does not match the approved digest.
pub const EC_PACKAGE_DIGEST_MISMATCH: u16 = 151;

/// `H10` local administrator group unreadable.
pub const H10_ADMIN_GROUP_UNREADABLE: u16 = 1110;
/// `H11` policy unresolved: shadow/hash contradiction, no secret read.
pub const H11_POLICY_UNRESOLVED: u16 = 1111;
/// `H12` password expiration policy unreadable.
pub const H12_POLICY_UNREADABLE: u16 = 1112;
/// `H13` guest account state unreadable.
pub const H13_GUEST_UNREADABLE: u16 = 1113;
/// `H14` session lock policy unreadable.
pub const H14_SESSION_LOCK_UNREADABLE: u16 = 1114;
/// `H15` UAC registry value unreadable.
pub const H15_UAC_UNREADABLE: u16 = 1115;
/// `H16` listening socket inventory unreadable.
pub const H16_SOCKETS_UNREADABLE: u16 = 1116;
/// `H17` local shares inventory unreadable.
pub const H17_SHARES_UNREADABLE: u16 = 1117;
/// `H18` outbound connection snapshot unreadable.
pub const H18_CONNECTIONS_UNREADABLE: u16 = 1118;
/// `H19` USBSTOR history unreadable; non-applicable on macOS (`reason_code = 19`).
pub const H19_USBSTOR_UNREADABLE: u16 = 1119;
/// `H20` no documented non-privileged USB policy source on macOS.
pub const H20_MACOS_POLICY_SOURCE_ABSENT: u16 = 1120;
/// `H20` Windows USB policy registry values unreadable.
pub const H20_POLICY_UNREADABLE: u16 = 1127;
/// `H21` recent-items summary unreadable; non-applicable on macOS (`reason_code = 21`).
pub const H21_RECENT_ITEMS_UNREADABLE: u16 = 1121;
/// `H22` installed-software inventory unreadable.
pub const H22_INVENTORY_UNREADABLE: u16 = 1122;
/// `H23` policy unresolved: offline CVE database absent (OD-2).
pub const H23_CVE_DB_ABSENT: u16 = 1123;
/// `H24` browser extension inventory unreadable.
pub const H24_EXTENSION_INVENTORY_UNREADABLE: u16 = 1124;
/// `H25` backup configuration unreadable.
pub const H25_BACKUP_CONFIG_UNREADABLE: u16 = 1125;
/// `H26` declarative schema unresolved: no attributed declaration captured.
pub const H26_DECLARATION_SCHEMA_UNRESOLVED: u16 = 1126;
