//! `aak-adapters-sim` — Lot B/C transactional volume store (`Clé A` / `Clé B`), opaque 4-slot
//! generational secret slab, platform time, policy, and static offline Alfred catalog for
//! Alliance Audit Key. Test-only incidents and simulated network doubles live in `aak-test-doubles`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod auth_and_secrets;
pub mod key_a_protection;
pub use key_a_protection::OrganizationKeyVault;
pub mod platform_time;
pub mod sim_ports_and_alfred;
pub mod volume_store_and_key;

pub use aak_ports::sha256_digest;
pub use auth_and_secrets::{
    SecretSlab4, VolumeAuthSecretAdapter, AUDITOR_VALIDITY_72H_SECONDS,
    CREDENTIAL_RECORD_INTEGRITY, CREDENTIAL_RECORD_INTEGRITY_V2, EXPORT_SECRET_60S_MS,
    KEY_A_ATTESTATION_STATUS, KEY_A_HARDWARE_STATUS, KEY_A_PROTECTION_PROFILE, SECRET_SLAB_SLOTS,
};
pub use platform_time::{PlatformTimeAdapter, RuntimeTimeAdapter};
pub use sim_ports_and_alfred::{
    DeterministicCatalogRulesAdapter, SimTimePolicyAdapter, StaticAlfredLocalAdapter, HYP_LOT_B_SIM,
};
pub use volume_store_and_key::{BackupBVerification, IncidentControl, MountedVolumeAdapter};

#[cfg(test)]
pub use aak_test_doubles::SimNetworkHostRemediationAdapter;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
