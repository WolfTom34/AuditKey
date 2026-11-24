//! Deterministic builders for shared DOD structures.

use aak_core::MissionHeaderHot;
use aak_ports::{
    AuditId, EnvironmentMode, FunctionCapabilityEntry, FunctionFeasibilityStatus,
    OperationalKeyAId, Revision, TargetArch, TargetOs, TargetOsVersion,
};

/// Builder for a 64-byte [`MissionHeaderHot`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MissionHeaderBuilder {
    audit_id: AuditId,
    key_a_id: OperationalKeyAId,
    env_mode: EnvironmentMode,
    revision: Revision,
    route_stage: u8,
}

impl MissionHeaderBuilder {
    /// Creates a builder at revision 0 and stage 3.
    #[must_use]
    pub const fn new(
        audit_id: AuditId,
        key_a_id: OperationalKeyAId,
        env_mode: EnvironmentMode,
    ) -> Self {
        Self {
            audit_id,
            key_a_id,
            env_mode,
            revision: Revision(0),
            route_stage: 3,
        }
    }

    /// Sets the committed revision.
    #[must_use]
    pub const fn with_revision(mut self, revision: Revision) -> Self {
        self.revision = revision;
        self
    }

    /// Sets the route stage (`3..=9`).
    #[must_use]
    pub const fn with_route_stage(mut self, route_stage: u8) -> Self {
        self.route_stage = route_stage;
        self
    }

    /// Builds the header.
    #[must_use]
    pub fn build(self) -> MissionHeaderHot {
        let mut header = MissionHeaderHot::new(self.audit_id, self.key_a_id, self.env_mode);
        header.revision = self.revision;
        header.route_stage = self.route_stage;
        header
    }
}

impl Default for MissionHeaderBuilder {
    fn default() -> Self {
        Self::new(
            AuditId([0xA1; 16]),
            OperationalKeyAId([0xB2; 16]),
            EnvironmentMode::Test,
        )
    }
}

/// Builder for one capability manifest entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CapabilityEntryBuilder {
    status: FunctionFeasibilityStatus,
    os: TargetOs,
    os_version: TargetOsVersion,
    arch: TargetArch,
}

impl CapabilityEntryBuilder {
    /// Creates an entry builder with a mandatory status.
    #[must_use]
    pub const fn new(status: FunctionFeasibilityStatus) -> Self {
        Self {
            status,
            os: TargetOs::MacOs,
            os_version: TargetOsVersion::MacOs15,
            arch: TargetArch::Aarch64,
        }
    }

    /// Builds an entry for `function`.
    #[must_use]
    pub fn build(self, function: aak_ports::CapabilityFunction) -> FunctionCapabilityEntry {
        FunctionCapabilityEntry {
            function,
            os: self.os,
            os_version: self.os_version,
            arch: self.arch,
            status: self.status,
            evidence: None,
            limits_code: 0,
        }
    }
}
