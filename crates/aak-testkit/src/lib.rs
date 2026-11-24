//! Dev-only testkit for the Alliance Audit Key workspace.
//!
//! This crate is never linked into the production application. It provides deterministic builders,
//! fault injectors, and golden values so tests do not duplicate layout or provenance setup.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod builders;
pub mod faults;
pub mod golden;

pub use builders::{CapabilityEntryBuilder, MissionHeaderBuilder};
pub use faults::{conflict, unknown, CommitFault};
pub use golden::{
    golden_header, golden_manifest, GOLDEN_AUDIT_ID, GOLDEN_KEY_A_ID, GOLDEN_REVISION,
};
