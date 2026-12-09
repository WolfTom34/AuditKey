//! Client for the short-lived privileged macOS EC helper.

use std::io::{BufReader, Read, Write};
use std::net::Shutdown;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use aak_ports::{hex_encode, EcRemediationId, EcTargetParams, PortError};
use base64::Engine;
use serde::{Deserialize, Serialize};

const HELPER_REFUSED: u16 = 140;
const MAX_RESPONSE_BYTES: u64 = 128 * 1024;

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

/// A live privileged helper session over a 0600 Unix socket.
pub struct MacHelperClient {
    socket_path: PathBuf,
    token: String,
    session_dir: PathBuf,
}

#[derive(Serialize)]
struct HelperApprovalWire {
    id: u64,
    #[serde(rename = "targetDigest")]
    target_digest: String,
    #[serde(rename = "beforeStateDigest")]
    before_state_digest: String,
}

#[derive(Serialize)]
struct HelperRequest<'a> {
    token: &'a str,
    operation: &'a str,
    remediation: u8,
    target: &'a EcTargetParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    before_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    approval: Option<HelperApprovalWire>,
}

#[derive(Deserialize)]
struct HelperResponse {
    ok: bool,
    code: Option<String>,
    #[serde(default)]
    stdout: String,
    #[serde(default)]
    stderr: String,
    #[serde(default)]
    exit: i32,
    #[serde(default)]
    truncated: bool,
}

impl MacHelperClient {
    /// Starts the helper through a single administrator authorization and connects to it.
    ///
    /// # Errors
    /// Returns [`PortError::CapabilityUnavailable`] if the helper cannot be authorized or the
    /// socket does not become available.
    pub fn start(helper_path: &Path) -> Result<Self, PortError> {
        verify_helper_signature(helper_path)?;
        let mut random = [0u8; 32];
        getrandom::fill(&mut random)
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        let token = hex_encode(&random);
        let mut directory_nonce = [0u8; 8];
        getrandom::fill(&mut directory_nonce)
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        let session_dir = std::env::temp_dir().join(format!(
            "aak-ec-helper-{}-{}",
            std::process::id(),
            hex_encode(&directory_nonce)
        ));
        let mut builder = std::fs::DirBuilder::new();
        builder.mode(0o700);
        builder
            .create(&session_dir)
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        let token_path = session_dir.join("token");
        let mut token_file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&token_path)
            .map_err(|_| {
                let _ = std::fs::remove_dir_all(&session_dir);
                PortError::CapabilityUnavailable(HELPER_REFUSED)
            })?;
        token_file
            .write_all(token.as_bytes())
            .and_then(|()| token_file.flush())
            .map_err(|_| {
                let _ = std::fs::remove_dir_all(&session_dir);
                PortError::CapabilityUnavailable(HELPER_REFUSED)
            })?;
        let uid = std::fs::metadata(&session_dir)
            .map(|metadata| metadata.uid())
            .map_err(|_| {
                let _ = std::fs::remove_dir_all(&session_dir);
                PortError::CapabilityUnavailable(HELPER_REFUSED)
            })?;
        let shell_command = format!(
            "nohup {} --session-dir {} --uid {} >/dev/null 2>&1 &",
            shell_quote(&helper_path.display().to_string()),
            shell_quote(&session_dir.display().to_string()),
            uid
        );
        let command = format!(
            "do shell script \"{}\" with administrator privileges",
            apple_script_quote(&shell_command)
        );
        let output = std::process::Command::new("osascript")
            .args(["-e", &command])
            .output()
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        if !output.status.success() {
            let _ = std::fs::remove_dir_all(&session_dir);
            return Err(PortError::CapabilityUnavailable(HELPER_REFUSED));
        }
        let socket_path = session_dir.join("helper.sock");
        for _ in 0..300 {
            if UnixStream::connect(&socket_path).is_ok() {
                return Ok(Self {
                    socket_path: socket_path.clone(),
                    token,
                    session_dir,
                });
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = std::fs::remove_dir_all(&session_dir);
        Err(PortError::CapabilityUnavailable(HELPER_REFUSED))
    }

    /// Sends one operation to the helper.
    ///
    /// # Errors
    /// Returns [`PortError::CapabilityUnavailable`] if the helper refuses or the response is
    /// malformed.
    pub fn request(
        &mut self,
        operation: &str,
        remediation: EcRemediationId,
        target: &EcTargetParams,
        before_state: Option<&[u8]>,
        approval: Option<MacHelperApproval>,
    ) -> Result<MacHelperOutput, PortError> {
        let request = HelperRequest {
            token: &self.token,
            operation,
            remediation: u8::from(remediation),
            target,
            before_state: before_state
                .map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes)),
            approval: approval.map(|approval| HelperApprovalWire {
                id: approval.id,
                target_digest: hex_encode(&approval.target_digest),
                before_state_digest: hex_encode(&approval.before_state_digest),
            }),
        };
        let mut body = serde_json::to_vec(&request)
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        body.push(b'\n');
        let mut stream = UnixStream::connect(&self.socket_path)
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        stream
            .set_read_timeout(Some(Duration::from_secs(130)))
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        stream
            .set_write_timeout(Some(Duration::from_secs(30)))
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        stream
            .write_all(&body)
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        stream
            .flush()
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        let _ = stream.shutdown(Shutdown::Write);
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader
            .by_ref()
            .take(MAX_RESPONSE_BYTES)
            .read_to_string(&mut line)
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        let response: HelperResponse = serde_json::from_str(line.trim())
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        if !response.ok {
            return Err(PortError::CapabilityUnavailable(helper_reason_code(
                response.code.as_deref(),
            )));
        }
        Ok(MacHelperOutput {
            stdout: response.stdout,
            stderr: response.stderr,
            exit: response.exit,
            truncated: response.truncated,
        })
    }
}

impl Drop for MacHelperClient {
    fn drop(&mut self) {
        let request = serde_json::json!({
            "token": self.token,
            "operation": "shutdown",
            "remediation": 1,
            "target": {"type": "defenderRealtime"},
        });
        if let Ok(mut body) = serde_json::to_vec(&request) {
            body.push(b'\n');
            if let Ok(mut stream) = UnixStream::connect(&self.socket_path) {
                let _ = stream.write_all(&body);
                let _ = stream.flush();
                let _ = stream.shutdown(Shutdown::Write);
            }
        }
        let _ = std::fs::remove_dir_all(&self.session_dir);
    }
}

fn helper_reason_code(code: Option<&str>) -> u16 {
    match code {
        Some("EC_NO_PLAN") => 136,
        Some("EC_PRE_STATE_REQUIRED" | "EC_PRE_STATE_INVALID") => 135,
        Some("EC_HELPER_TIMEOUT") => 142,
        Some("EC_UNQUALIFIED_IN_PRODUCTION") => 131,
        Some("EC_APPROVAL_REQUIRED") => 143,
        Some("EC_APPROVAL_INVALID") => 144,
        Some("EC_APPROVAL_REPLAY") => 145,
        Some("EC_PEER_REJECTED") => 146,
        Some("EC_PACKAGE_INVALID" | "EC_PACKAGE_FILE_ABSENT" | "EC_PACKAGE_FILE_INVALID") => 147,
        Some(
            "EC_PACKAGE_SIGNER_MISMATCH"
            | "EC_PACKAGE_SIGNATURE_INVALID"
            | "EC_PACKAGE_SIGNATURE_UNREADABLE",
        ) => 148,
        Some("EC_PACKAGE_NOTARIZATION_INVALID") => 149,
        Some(
            "EC_STAGING_INVALID"
            | "EC_STAGING_UNAVAILABLE"
            | "EC_STAGING_WRITE_FAILED"
            | "EC_PACKAGE_READ_FAILED",
        ) => 150,
        Some("EC_PACKAGE_DIGEST_MISMATCH") => 151,
        _ => HELPER_REFUSED,
    }
}

#[cfg(not(debug_assertions))]
fn verify_helper_signature(helper_path: &Path) -> Result<(), PortError> {
    let helper_team =
        codesign_team(helper_path).ok_or(PortError::CapabilityUnavailable(HELPER_REFUSED))?;
    let app =
        std::env::current_exe().map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
    let app_team = codesign_team(&app).ok_or(PortError::CapabilityUnavailable(HELPER_REFUSED))?;
    if helper_team != app_team {
        return Err(PortError::CapabilityUnavailable(HELPER_REFUSED));
    }
    let output = std::process::Command::new("/usr/bin/codesign")
        .args(["--verify", "--strict", "--verbose=0"])
        .arg(helper_path)
        .output()
        .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
    if !output.status.success() {
        return Err(PortError::CapabilityUnavailable(HELPER_REFUSED));
    }
    Ok(())
}

#[cfg(debug_assertions)]
fn verify_helper_signature(_helper_path: &Path) -> Result<(), PortError> {
    Ok(())
}

#[cfg(not(debug_assertions))]
fn codesign_team(path: &Path) -> Option<String> {
    let output = std::process::Command::new("/usr/bin/codesign")
        .args(["-dv", "--verbose=4"])
        .arg(path)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    stderr.lines().find_map(|line| {
        let value = line.strip_prefix("TeamIdentifier=")?.trim();
        (!value.is_empty() && value != "not set").then(|| value.to_owned())
    })
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn apple_script_quote(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helper_refusals_are_mapped_without_collapsing() {
        assert_eq!(helper_reason_code(Some("EC_APPROVAL_REQUIRED")), 143);
        assert_eq!(helper_reason_code(Some("EC_APPROVAL_INVALID")), 144);
        assert_eq!(helper_reason_code(Some("EC_APPROVAL_REPLAY")), 145);
        assert_eq!(helper_reason_code(Some("EC_PEER_REJECTED")), 146);
        assert_eq!(helper_reason_code(Some("EC_PACKAGE_FILE_INVALID")), 147);
        assert_eq!(helper_reason_code(Some("EC_PACKAGE_SIGNER_MISMATCH")), 148);
        assert_eq!(
            helper_reason_code(Some("EC_PACKAGE_NOTARIZATION_INVALID")),
            149
        );
        assert_eq!(helper_reason_code(Some("EC_STAGING_INVALID")), 150);
        assert_eq!(helper_reason_code(Some("EC_PACKAGE_DIGEST_MISMATCH")), 151);
        assert_eq!(helper_reason_code(Some("UNKNOWN")), HELPER_REFUSED);
    }
}
