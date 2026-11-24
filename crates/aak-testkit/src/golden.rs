//! Golden identifiers and default structures shared by tests.

use aak_core::MissionHeaderHot;
use aak_ports::{AuditId, OperationalKeyAId, Revision};

use crate::builders::MissionHeaderBuilder;

/// Golden mission identifier.
pub const GOLDEN_AUDIT_ID: AuditId = AuditId([0xA1; 16]);
/// Golden operational key `A` identifier.
pub const GOLDEN_KEY_A_ID: OperationalKeyAId = OperationalKeyAId([0xB2; 16]);
/// Golden revision.
pub const GOLDEN_REVISION: Revision = Revision(7);

/// Returns a deterministic mission header in `TEST` mode.
#[must_use]
pub fn golden_header() -> MissionHeaderHot {
    MissionHeaderBuilder::new(
        GOLDEN_AUDIT_ID,
        GOLDEN_KEY_A_ID,
        aak_ports::EnvironmentMode::Test,
    )
    .with_revision(GOLDEN_REVISION)
    .with_route_stage(6)
    .build()
}

/// Returns the deterministic capability skeleton.
#[must_use]
pub fn golden_manifest() -> aak_ports::FunctionCapabilityManifest {
    aak_ports::FunctionCapabilityManifest::v1_skeleton()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_header_is_stable_and_test_tagged() {
        let header = golden_header();
        assert_eq!(header.audit_id, GOLDEN_AUDIT_ID);
        assert_eq!(header.key_a_id, GOLDEN_KEY_A_ID);
        assert_eq!(header.revision, GOLDEN_REVISION);
        assert_eq!(header.env_mode, aak_ports::EnvironmentMode::Test);
        assert_eq!(header.route_stage, 6);
    }

    #[test]
    fn golden_manifest_is_valid_and_complete() {
        let manifest = golden_manifest();
        assert_eq!(manifest.validate(), Ok(()));
        assert!(manifest.is_v1_complete());
    }
}
