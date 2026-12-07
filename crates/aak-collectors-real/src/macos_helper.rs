//! Client for the short-lived privileged macOS EC helper.

use std::io::{BufReader, Read, Write};
use std::net::Shutdown;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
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
}

/// A live privileged helper session over a 0600 Unix socket.
pub struct MacHelperClient {
    socket_path: PathBuf,
    token: String,
    session_dir: PathBuf,
}

#[derive(Serialize)]
struct HelperRequest<'a> {
    token: &'a str,
    operation: &'a str,
    remediation: u8,
    target: &'a EcTargetParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    before_state: Option<String>,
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
}

impl MacHelperClient {
    /// Starts the helper through a single administrator authorization and connects to it.
    ///
    /// # Errors
    /// Returns [`PortError::CapabilityUnavailable`] if the helper cannot be authorized or the
    /// socket does not become available.
    pub fn start(helper_path: &Path) -> Result<Self, PortError> {
        let mut random = [0u8; 32];
        getrandom::fill(&mut random)
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        let token = hex_encode(&random);
        let session_dir = std::env::temp_dir().join(format!(
            "aak-ec-helper-{}-{}",
            std::process::id(),
            &token[..16]
        ));
        std::fs::create_dir_all(&session_dir)
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        std::fs::set_permissions(&session_dir, std::fs::Permissions::from_mode(0o700))
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        let uid = std::fs::metadata(&session_dir)
            .map(|metadata| metadata.uid())
            .map_err(|_| PortError::CapabilityUnavailable(HELPER_REFUSED))?;
        let command = format!(
            "do shell script \"nohup '{}' --session-dir '{}' --token '{}' --uid {} >/dev/null 2>&1 &\" with administrator privileges",
            helper_path.display(),
            session_dir.display(),
            token,
            uid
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
    ) -> Result<MacHelperOutput, PortError> {
        let request = HelperRequest {
            token: &self.token,
            operation,
            remediation: u8::from(remediation),
            target,
            before_state: before_state
                .map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes)),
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
            let code = match response.code.as_deref() {
                Some("EC_NO_PLAN") => 136,
                Some("EC_PRE_STATE_REQUIRED" | "EC_PRE_STATE_INVALID") => 135,
                Some("EC_HELPER_TIMEOUT") => 121,
                _ => HELPER_REFUSED,
            };
            return Err(PortError::CapabilityUnavailable(code));
        }
        Ok(MacHelperOutput {
            stdout: response.stdout,
            stderr: response.stderr,
            exit: response.exit,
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
