//! Non-macOS fallback for the privileged macOS EC helper.
//!
//! The real helper is Unix-socket based and only compiled on macOS. This stub keeps the
//! cross-platform remediation module type-checking while refusing every helper operation.

use std::path::Path;

use aak_ports::{EcRemediationId, EcTargetParams, PortError};

const HELPER_REFUSED: u16 = 140;

/// Output of one privileged helper operation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MacHelperOutput {
    /// Bounded standard output.
    pub stdout: String,
    /// Bounded standard error.
    pub stderr: String,
    /// Child exit code.
    pub exit: i32,
    /// Whether the helper truncated stdout or stderr to fit the response bound.
    pub truncated: bool,
}

/// Approval binding sent with a privileged write.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MacHelperApproval {
    /// Single-use approval identifier.
    pub id: u64,
    /// SHA-256 digest of the typed target.
    pub target_digest: [u8; 32],
    /// SHA-256 digest of the pre-state.
    pub before_state_digest: [u8; 32],
}

/// Refusing placeholder for the macOS-only privileged helper client.
#[derive(Debug)]
pub struct MacHelperClient;

impl MacHelperClient {
    /// Refuses to start: the helper is unavailable outside macOS.
    ///
    /// # Errors
    /// Always returns [`PortError::CapabilityUnavailable`] on this platform.
    pub fn start(_helper_path: &Path) -> Result<Self, PortError> {
        Err(PortError::CapabilityUnavailable(HELPER_REFUSED))
    }

    /// Refuses every helper request outside macOS.
    ///
    /// # Errors
    /// Always returns [`PortError::CapabilityUnavailable`] on this platform.
    pub fn request(
        &mut self,
        _operation: &str,
        _remediation: EcRemediationId,
        _target: &EcTargetParams,
        _before_state: Option<&[u8]>,
        _approval: Option<MacHelperApproval>,
    ) -> Result<MacHelperOutput, PortError> {
        Err(PortError::CapabilityUnavailable(HELPER_REFUSED))
    }
}
