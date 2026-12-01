//! Test-only fault vocabulary. Never linked into a production build.
//!
//! The production runtime owns storage, credentials, time, policy, and the static Alfred
//! catalog. This crate only carries the laboratory incident identifiers consumed by the
//! `test-harness` feature.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod sim_network;

pub use sim_network::{SimNetworkHostRemediationAdapter, HYP_LOT_B_SIM};

/// Laboratory incidents injectable through the incident console.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LabIncidentKind {
    /// Simulates immediate removal of operational volume `Clé A` (`KEY_REMOVED`).
    KeyRemoved = 1,
    /// Forces the next transactional write to halt after writing `intent` (`COMMIT_UNKNOWN`).
    CommitUnknown = 2,
    /// Advances the monotonic inactivity clock by 10 minutes (`INACTIVITY_10M`).
    Inactivity10m = 3,
    /// Forces local network qualification or discovery refusal (`NETWORK_REFUSED`).
    NetworkRefused = 4,
    /// Forces local privilege elevation refusal on elevated controls (`ELEVATION_REFUSED`).
    ElevationRefused = 5,
    /// Forces `Clé B` backup verification failure (`BACKUP_B_FAILED`).
    BackupBFailed = 6,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incident_discriminants_are_stable() {
        assert_eq!(LabIncidentKind::KeyRemoved as u8, 1);
        assert_eq!(LabIncidentKind::CommitUnknown as u8, 2);
        assert_eq!(LabIncidentKind::Inactivity10m as u8, 3);
        assert_eq!(LabIncidentKind::NetworkRefused as u8, 4);
        assert_eq!(LabIncidentKind::ElevationRefused as u8, 5);
        assert_eq!(LabIncidentKind::BackupBFailed as u8, 6);
    }
}
