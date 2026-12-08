//! Short-lived privileged EC helper for macOS.
//!
//! Launched once by the unprivileged app through `osascript … with administrator privileges`.
//! It accepts a closed set of operations over a 0600 Unix socket in a 0700 session directory,
//! maps `(remediation, target)` to the same fixed scripts as the app adapter, executes them as
//! root, and returns bounded stdout/stderr. No arbitrary script is accepted.

#[cfg(target_os = "macos")]
mod imp {
    use std::io::{BufReader, Read, Write};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::os::unix::io::AsRawFd;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use aak_collectors_real::{macos_rollback_script, plan_for_macos};
    use aak_ports::{EcRemediationId, EcTargetParams};
    use base64::Engine;
    use serde::{Deserialize, Serialize};

    const MAX_REQUEST_BYTES: usize = 64 * 1024;
    const MAX_OUTPUT_BYTES: u64 = 64 * 1024;
    const MAX_RESPONSE_BYTES: usize = 96 * 1024;
    const MAX_AUTH_FAILURES: u32 = 10;
    const SCRIPT_TIMEOUT: Duration = Duration::from_secs(120);
    const IDLE_TIMEOUT: Duration = Duration::from_secs(15 * 60);

    #[derive(Deserialize)]
    struct HelperRequest {
        token: String,
        operation: String,
        remediation: u8,
        target: EcTargetParams,
        #[serde(default)]
        before_state: Option<String>,
    }

    #[derive(Serialize)]
    struct HelperResponse {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        code: Option<String>,
        #[serde(default)]
        stdout: String,
        #[serde(default)]
        stderr: String,
        #[serde(default)]
        exit: i32,
    }

    pub(super) fn main() {
        if let Err(error) = run() {
            eprintln!("aak-ec-helper refused: {error}");
            std::process::exit(2);
        }
    }

    fn run() -> Result<(), String> {
        let mut session_dir = None;
        let mut uid = None;
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--session-dir" => session_dir = args.next(),
                "--uid" => uid = args.next().and_then(|value| value.parse::<u32>().ok()),
                _ => return Err("unknown argument".into()),
            }
        }
        let session_dir = std::path::PathBuf::from(session_dir.ok_or("missing session dir")?);
        let uid = uid.ok_or("missing uid")?;
        validate_session_dir(&session_dir, uid)?;
        let token_path = session_dir.join("token");
        let metadata = std::fs::symlink_metadata(&token_path).map_err(|error| error.to_string())?;
        if metadata.file_type().is_symlink()
            || !metadata.is_file()
            || metadata.uid() != uid
            || metadata.permissions().mode() & 0o077 != 0
        {
            return Err("invalid token file".into());
        }
        let token = std::fs::read_to_string(&token_path).map_err(|error| error.to_string())?;
        std::fs::remove_file(&token_path).map_err(|error| error.to_string())?;
        let token = token.trim().to_owned();
        if token.len() != 64 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("invalid token".into());
        }
        let socket_path = session_dir.join("helper.sock");
        let _ = std::fs::remove_file(&socket_path);
        let listener = UnixListener::bind(&socket_path).map_err(|error| error.to_string())?;
        std::fs::set_permissions(&socket_path, std::fs::Permissions::from_mode(0o600))
            .map_err(|error| error.to_string())?;
        let socket_path_c = std::ffi::CString::new(socket_path.as_os_str().as_bytes())
            .map_err(|_| "socket path contains NUL".to_owned())?;
        // SAFETY: `socket_path_c` is a valid NUL-terminated path. `gid = -1` leaves the group
        // unchanged; the socket stays 0600 and is owned by the unprivileged app user.
        let chown_result = unsafe { libc::chown(socket_path_c.as_ptr(), uid, libc::gid_t::MAX) };
        if chown_result != 0 {
            return Err(format!("chown socket: {}", std::io::Error::last_os_error()));
        }
        listener
            .set_nonblocking(true)
            .map_err(|error| error.to_string())?;

        let mut last_activity = Instant::now();
        let mut failed_auth = 0u32;
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    last_activity = Instant::now();
                    if !handle_connection(stream, &token, uid, &mut failed_auth)
                        .map_err(|error| format!("handle: {error}"))?
                    {
                        break;
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    if last_activity.elapsed() > IDLE_TIMEOUT {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(error) => return Err(format!("accept: {error}")),
            }
        }
        let _ = std::fs::remove_file(&socket_path);
        Ok(())
    }

    fn validate_session_dir(path: &std::path::Path, uid: u32) -> Result<(), String> {
        let metadata = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err("session dir is not a real directory".into());
        }
        if metadata.uid() != uid {
            return Err("session dir owner mismatch".into());
        }
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err("session dir is not 0700".into());
        }
        Ok(())
    }

    fn handle_connection(
        stream: UnixStream,
        expected_token: &str,
        expected_uid: u32,
        failed_auth: &mut u32,
    ) -> Result<bool, String> {
        stream
            .set_nonblocking(false)
            .map_err(|error| format!("set_nonblocking: {error}"))?;
        // A peer that closes immediately after `shutdown` can make `setsockopt` fail with
        // EINVAL on macOS. The request bytes are already buffered; the read still succeeds.
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

        let mut peer_uid: libc::uid_t = 0;
        let mut peer_gid: libc::gid_t = 0;
        // SAFETY: `stream` owns a valid Unix socket descriptor for the duration of the call.
        let peer_result =
            unsafe { libc::getpeereid(stream.as_raw_fd(), &mut peer_uid, &mut peer_gid) };
        if peer_result != 0 || peer_uid != expected_uid {
            write_response(stream, &failure("EC_PEER_REJECTED"))?;
            return Ok(true);
        }

        let mut reader = BufReader::new(
            stream
                .try_clone()
                .map_err(|error| format!("try_clone: {error}"))?,
        );
        let mut line = String::new();
        if reader
            .by_ref()
            .take(MAX_REQUEST_BYTES as u64 + 1)
            .read_to_string(&mut line)
            .is_err()
        {
            let _ = write_response(stream, &failure("EC_REQUEST_INVALID"));
            return Ok(true);
        }
        if line.len() > MAX_REQUEST_BYTES {
            write_response(stream, &failure("EC_REQUEST_TOO_LARGE"))?;
            return Ok(true);
        }
        let request: HelperRequest = match serde_json::from_str(&line) {
            Ok(request) => request,
            Err(_) => {
                write_response(stream, &failure("EC_REQUEST_INVALID"))?;
                return Ok(true);
            }
        };
        if !constant_time_eq(request.token.as_bytes(), expected_token.as_bytes()) {
            *failed_auth = failed_auth.saturating_add(1);
            write_response(stream, &failure("EC_INVALID_TOKEN"))?;
            return Ok(*failed_auth < MAX_AUTH_FAILURES);
        }
        *failed_auth = 0;
        if request.operation == "shutdown" {
            return Ok(false);
        }
        let response = process_request(&request);
        write_response(stream, &response)?;
        Ok(true)
    }

    fn write_response(mut stream: UnixStream, response: &HelperResponse) -> Result<(), String> {
        let mut bytes = serde_json::to_vec(response).map_err(|error| error.to_string())?;
        if bytes.len() > MAX_RESPONSE_BYTES {
            bytes = serde_json::to_vec(&failure("EC_RESPONSE_TOO_LARGE"))
                .map_err(|error| error.to_string())?;
        }
        bytes.push(b'\n');
        stream
            .write_all(&bytes)
            .map_err(|error| error.to_string())?;
        stream.flush().map_err(|error| error.to_string())?;
        Ok(())
    }

    fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
        if left.len() != right.len() {
            return false;
        }
        let mut difference = 0u8;
        for (left, right) in left.iter().zip(right) {
            difference |= left ^ right;
        }
        difference == 0
    }

    fn process_request(request: &HelperRequest) -> HelperResponse {
        let Ok(remediation) = EcRemediationId::try_from(request.remediation) else {
            return failure("EC_NOT_EXECUTABLE");
        };
        if !aak_ports::ec_qualification::is_qualified(u8::from(remediation)) {
            return failure("EC_UNQUALIFIED_IN_PRODUCTION");
        }
        if !request.target.is_valid() || !remediation.accepts_target_kind(request.target.kind()) {
            return failure("EC_INVALID_TARGET");
        }
        if !matches!(
            request.operation.as_str(),
            "read" | "verify" | "write" | "rollback"
        ) {
            return failure("EC_OPERATION_INVALID");
        }
        let Some(plan) = plan_for_macos(remediation, &request.target) else {
            return failure("EC_NO_PLAN");
        };
        let script = match request.operation.as_str() {
            "read" | "verify" => plan.read_script,
            "write" => plan.write_script,
            "rollback" => {
                let Some(before) = request.before_state.as_deref() else {
                    return failure("EC_PRE_STATE_REQUIRED");
                };
                let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(before) else {
                    return failure("EC_PRE_STATE_INVALID");
                };
                let Ok(before_json) = String::from_utf8(bytes) else {
                    return failure("EC_PRE_STATE_INVALID");
                };
                let Some(script) =
                    macos_rollback_script(remediation, &request.target, &before_json)
                else {
                    return failure("EC_PRE_STATE_INVALID");
                };
                script
            }
            _ => return failure("EC_OPERATION_INVALID"),
        };
        match run_script(&script) {
            Ok((stdout, stderr, exit)) => HelperResponse {
                ok: true,
                code: None,
                stdout,
                stderr,
                exit,
            },
            Err(code) => failure(code),
        }
    }

    fn failure(code: &str) -> HelperResponse {
        HelperResponse {
            ok: false,
            code: Some(code.to_owned()),
            stdout: String::new(),
            stderr: String::new(),
            exit: -1,
        }
    }

    fn run_script(script: &str) -> Result<(String, String, i32), &'static str> {
        let mut child = Command::new("/bin/sh")
            .args(["-c", script])
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| "EC_HELPER_SPAWN_FAILED")?;
        let mut stdout = child.stdout.take().ok_or("EC_HELPER_SPAWN_FAILED")?;
        let mut stderr = child.stderr.take().ok_or("EC_HELPER_SPAWN_FAILED")?;
        let out_reader = std::thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = stdout
                .by_ref()
                .take(MAX_OUTPUT_BYTES)
                .read_to_end(&mut buffer);
            buffer
        });
        let err_reader = std::thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = stderr
                .by_ref()
                .take(MAX_OUTPUT_BYTES)
                .read_to_end(&mut buffer);
            buffer
        });
        let start = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if start.elapsed() > SCRIPT_TIMEOUT => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("EC_HELPER_TIMEOUT");
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(25)),
                Err(_) => return Err("EC_HELPER_WAIT_FAILED"),
            }
        };
        let stdout = out_reader.join().unwrap_or_default();
        let stderr = err_reader.join().unwrap_or_default();
        Ok((
            String::from_utf8_lossy(&stdout).into_owned(),
            String::from_utf8_lossy(&stderr).into_owned(),
            status.code().unwrap_or(-1),
        ))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn token_comparison_is_exact() {
            assert!(constant_time_eq(b"same-token", b"same-token"));
            assert!(!constant_time_eq(b"same-token", b"same-tokeN"));
            assert!(!constant_time_eq(b"short", b"longer"));
        }

        #[test]
        fn non_ec_action_is_refused_before_planning() {
            let request = HelperRequest {
                token: String::new(),
                operation: "read".to_owned(),
                remediation: 8,
                target: EcTargetParams::DefenderRealtime,
                before_state: None,
            };
            let response = process_request(&request);
            assert!(!response.ok);
            assert_eq!(response.code.as_deref(), Some("EC_NOT_EXECUTABLE"));
        }
    }
}

#[cfg(target_os = "macos")]
fn main() {
    imp::main();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("aak-ec-helper is macOS-only");
    std::process::exit(2);
}
