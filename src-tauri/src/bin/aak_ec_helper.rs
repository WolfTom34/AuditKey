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
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
    use std::os::unix::io::AsRawFd;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::os::unix::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use sha2::{Digest, Sha256};

    use aak_collectors_real::{macos_rollback_script, plan_for_macos};
    use aak_ports::{hex_encode, sha256_digest, EcRemediationId, EcTargetParams};
    use base64::Engine;
    use core_foundation::base::TCFType;
    use core_foundation::data::CFData;
    use security_framework::os::macos::code_signing::{
        Flags, GuestAttributes, SecCode, SecRequirement,
    };
    use serde::{Deserialize, Serialize};
    use std::str::FromStr;

    const APP_IDENTIFIER: &str = "com.alliance.auditkey";
    const STAGING_ROOT: &str = "/var/db/aak/ec-staging";
    const MAX_REQUEST_BYTES: usize = 64 * 1024;
    const MAX_OUTPUT_BYTES: u64 = 64 * 1024;
    const MAX_RESPONSE_BYTES: usize = 96 * 1024;
    const MAX_AUTH_FAILURES: u32 = 10;
    const SCRIPT_TIMEOUT: Duration = Duration::from_secs(120);
    const IDLE_TIMEOUT: Duration = Duration::from_secs(15 * 60);

    #[derive(Clone, Deserialize)]
    struct HelperApproval {
        id: u64,
        #[serde(rename = "targetDigest")]
        target_digest: String,
        #[serde(rename = "beforeStateDigest")]
        before_state_digest: String,
    }

    #[derive(Deserialize)]
    struct HelperRequest {
        token: String,
        operation: String,
        remediation: u8,
        target: EcTargetParams,
        #[serde(default)]
        before_state: Option<String>,
        #[serde(default)]
        approval: Option<HelperApproval>,
    }

    #[derive(Default)]
    struct HelperState {
        consumed_approvals: std::collections::BTreeSet<u64>,
    }

    struct StagingGuard {
        directory: PathBuf,
    }

    impl Drop for StagingGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.directory);
        }
    }

    enum PeerPolicy {
        UidOnly,
        SignedApp(SecRequirement),
    }

    #[derive(Clone, Serialize)]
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
        #[serde(default)]
        truncated: bool,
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
        let peer_policy = peer_policy()?;
        let mut helper_state = HelperState::default();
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
                    if !handle_connection(
                        stream,
                        &token,
                        uid,
                        &peer_policy,
                        &mut failed_auth,
                        &mut helper_state,
                    )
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

    fn peer_policy() -> Result<PeerPolicy, String> {
        if cfg!(debug_assertions) {
            return Ok(PeerPolicy::UidOnly);
        }
        let self_code = SecCode::for_self(Flags::default())
            .map_err(|error| format!("helper code unavailable: {error}"))?;
        let anchor = SecRequirement::from_str("anchor apple generic")
            .map_err(|_| "invalid anchor requirement".to_owned())?;
        self_code
            .check_validity(Flags::STRICT_VALIDATE | Flags::CHECK_NESTED_CODE, &anchor)
            .map_err(|_| "helper is not signed by Apple".to_owned())?;
        let team = self_team_id()?;
        Ok(PeerPolicy::SignedApp(app_requirement(&team)?))
    }

    fn app_requirement(team_id: &str) -> Result<SecRequirement, String> {
        SecRequirement::from_str(&format!(
            "identifier \"{APP_IDENTIFIER}\" and anchor apple generic \
             and certificate leaf[subject.OU] = \"{team_id}\""
        ))
        .map_err(|_| "invalid app requirement".to_owned())
    }

    fn self_team_id() -> Result<String, String> {
        let executable =
            std::env::current_exe().map_err(|_| "helper path unavailable".to_owned())?;
        let output = Command::new("/usr/bin/codesign")
            .args(["-dv", "--verbose=4"])
            .arg(&executable)
            .output()
            .map_err(|_| "codesign unavailable".to_owned())?;
        if !output.status.success() {
            return Err("helper signature unreadable".into());
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        team_id_from_codesign_output(&stderr)
            .or_else(|| team_id_from_codesign_output(&stdout))
            .ok_or_else(|| "helper has no TeamIdentifier".to_owned())
    }

    fn team_id_from_codesign_output(output: &str) -> Option<String> {
        output.lines().find_map(|line| {
            let value = line.strip_prefix("TeamIdentifier=")?.trim();
            (!value.is_empty() && value != "not set").then(|| value.to_owned())
        })
    }

    fn peer_audit_token(stream: &UnixStream) -> Result<[u8; 32], String> {
        let mut token = [0u8; 32];
        let mut length = token.len() as libc::socklen_t;
        // SAFETY: `stream` owns a live Unix socket and `token`/`length` are valid out-parameters.
        let result = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                libc::SOL_LOCAL,
                libc::LOCAL_PEERTOKEN,
                token.as_mut_ptr().cast(),
                &mut length,
            )
        };
        if result != 0 || length as usize != token.len() {
            return Err(format!(
                "peer audit token unavailable: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(token)
    }

    fn verify_peer(stream: &UnixStream, policy: &PeerPolicy) -> Result<(), String> {
        let PeerPolicy::SignedApp(requirement) = policy else {
            return Ok(());
        };
        let token = peer_audit_token(stream)?;
        let data = CFData::from_buffer(&token);
        let mut attributes = GuestAttributes::new();
        attributes.set_audit_token(data.as_concrete_TypeRef());
        let guest = SecCode::copy_guest_with_attribues(None, &attributes, Flags::default())
            .map_err(|error| format!("peer code unavailable: {error}"))?;
        guest
            .check_validity(
                Flags::STRICT_VALIDATE | Flags::CHECK_NESTED_CODE,
                requirement,
            )
            .map_err(|error| format!("peer signature rejected: {error}"))
    }

    fn handle_connection(
        stream: UnixStream,
        expected_token: &str,
        expected_uid: u32,
        peer_policy: &PeerPolicy,
        failed_auth: &mut u32,
        helper_state: &mut HelperState,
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
        if verify_peer(&stream, peer_policy).is_err() {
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
        let response = process_request(&request, helper_state);
        write_response(stream, &response)?;
        Ok(true)
    }

    fn write_response(mut stream: UnixStream, response: &HelperResponse) -> Result<(), String> {
        let mut response = response.clone();
        loop {
            let mut bytes = serde_json::to_vec(&response).map_err(|error| error.to_string())?;
            if bytes.len() <= MAX_RESPONSE_BYTES {
                bytes.push(b'\n');
                stream
                    .write_all(&bytes)
                    .map_err(|error| error.to_string())?;
                stream.flush().map_err(|error| error.to_string())?;
                return Ok(());
            }
            response.truncated = true;
            if !shrink_response(&mut response) {
                let fallback = failure("EC_RESPONSE_TOO_LARGE");
                let mut bytes = serde_json::to_vec(&fallback).map_err(|error| error.to_string())?;
                bytes.push(b'\n');
                stream
                    .write_all(&bytes)
                    .map_err(|error| error.to_string())?;
                stream.flush().map_err(|error| error.to_string())?;
                return Ok(());
            }
        }
    }

    fn shrink_response(response: &mut HelperResponse) -> bool {
        if response.stdout.len() >= response.stderr.len() {
            truncate_utf8(&mut response.stdout)
        } else {
            truncate_utf8(&mut response.stderr)
        }
    }

    fn truncate_utf8(value: &mut String) -> bool {
        if value.is_empty() {
            return false;
        }
        let mut length = value.len() / 2;
        while length > 0 && !value.is_char_boundary(length) {
            length -= 1;
        }
        value.truncate(length);
        true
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

    fn process_request(request: &HelperRequest, state: &mut HelperState) -> HelperResponse {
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
        let approval_id = if request.operation == "write" {
            match validate_write_approval(request, &request.target) {
                Ok(id) => Some(id),
                Err(code) => return failure(code),
            }
        } else {
            None
        };
        let staged = if request.operation == "write" {
            match stage_package(&request.target) {
                Ok(staged) => staged,
                Err(code) => return failure(code),
            }
        } else {
            None
        };
        let effective_target = staged
            .as_ref()
            .map(|(target, _)| target)
            .unwrap_or(&request.target);
        let Some(plan) = plan_for_macos(remediation, effective_target) else {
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
        if let Some(approval_id) = approval_id {
            if !state.consumed_approvals.insert(approval_id) {
                return failure("EC_APPROVAL_REPLAY");
            }
        }
        match run_script(&script) {
            Ok((stdout, stderr, exit)) => HelperResponse {
                ok: true,
                code: None,
                stdout,
                stderr,
                exit,
                truncated: false,
            },
            Err(code) => failure(code),
        }
    }

    fn validate_write_approval(
        request: &HelperRequest,
        target: &EcTargetParams,
    ) -> Result<u64, &'static str> {
        let Some(approval) = request.approval.as_ref() else {
            return Err("EC_APPROVAL_REQUIRED");
        };
        if approval.id == 0
            || !is_hex64(&approval.target_digest)
            || !is_hex64(&approval.before_state_digest)
        {
            return Err("EC_APPROVAL_INVALID");
        }
        if approval.target_digest != hex_encode(&target.digest()) {
            return Err("EC_APPROVAL_INVALID");
        }
        let Some(before) = request.before_state.as_deref() else {
            return Err("EC_PRE_STATE_REQUIRED");
        };
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(before) else {
            return Err("EC_PRE_STATE_INVALID");
        };
        if approval.before_state_digest != hex_encode(&sha256_digest(&bytes)) {
            return Err("EC_APPROVAL_INVALID");
        }
        Ok(approval.id)
    }

    fn is_hex64(value: &str) -> bool {
        value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
    }

    fn stage_package(
        target: &EcTargetParams,
    ) -> Result<Option<(EcTargetParams, StagingGuard)>, &'static str> {
        let (package_path, package_sha256, signer) = match target {
            EcTargetParams::UpdatePackage {
                package_path,
                package_sha256,
                signer,
                ..
            }
            | EcTargetParams::AvPackage {
                package_path,
                package_sha256,
                signer,
                ..
            } => (package_path, package_sha256, signer),
            _ => return Ok(None),
        };
        if !package_path.to_ascii_lowercase().ends_with(".pkg") {
            return Err("EC_PACKAGE_INVALID");
        }
        let metadata =
            std::fs::symlink_metadata(package_path).map_err(|_| "EC_PACKAGE_FILE_ABSENT")?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err("EC_PACKAGE_FILE_INVALID");
        }
        let staging_root = ensure_staging_root()?;
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).map_err(|_| "EC_STAGING_UNAVAILABLE")?;
        let directory = staging_root.join(hex_encode(&nonce));
        let mut builder = std::fs::DirBuilder::new();
        builder.mode(0o700);
        builder
            .create(&directory)
            .map_err(|_| "EC_STAGING_UNAVAILABLE")?;
        let guard = StagingGuard {
            directory: directory.clone(),
        };
        let staged_path = directory.join("package.pkg");
        copy_and_hash(Path::new(package_path), &staged_path, package_sha256)?;
        verify_staged_package(&staged_path, signer)?;
        let staged_target = replace_package_path(target, &staged_path)?;
        Ok(Some((staged_target, guard)))
    }

    fn ensure_staging_root() -> Result<PathBuf, &'static str> {
        let root = Path::new(STAGING_ROOT);
        if !root.exists() {
            let mut builder = std::fs::DirBuilder::new();
            builder.recursive(true).mode(0o700);
            builder.create(root).map_err(|_| "EC_STAGING_UNAVAILABLE")?;
        }
        let metadata = std::fs::symlink_metadata(root).map_err(|_| "EC_STAGING_UNAVAILABLE")?;
        if metadata.file_type().is_symlink()
            || !metadata.is_dir()
            || metadata.uid() != 0
            || metadata.permissions().mode() & 0o077 != 0
        {
            return Err("EC_STAGING_INVALID");
        }
        cleanup_stale_staging(root);
        Ok(root.to_path_buf())
    }

    fn cleanup_stale_staging(root: &Path) {
        let Ok(entries) = std::fs::read_dir(root) else {
            return;
        };
        let now = std::time::SystemTime::now();
        for entry in entries.flatten() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            let Ok(modified) = metadata.modified() else {
                continue;
            };
            if now
                .duration_since(modified)
                .map(|age| age.as_secs() > 3600)
                .unwrap_or(false)
            {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }

    fn copy_and_hash(
        source: &Path,
        destination: &Path,
        expected: &[u8; 32],
    ) -> Result<(), &'static str> {
        use std::os::unix::io::FromRawFd;

        let source_path = std::ffi::CString::new(source.as_os_str().as_bytes())
            .map_err(|_| "EC_PACKAGE_FILE_INVALID")?;
        // SAFETY: the path is a valid NUL-terminated string; the returned descriptor is owned
        // by `File` immediately. `O_NOFOLLOW` refuses a symlink swapped after the metadata check.
        let descriptor = unsafe {
            libc::open(
                source_path.as_ptr(),
                libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        };
        if descriptor < 0 {
            return Err("EC_PACKAGE_FILE_ABSENT");
        }
        // SAFETY: `descriptor` is a freshly opened file descriptor and is not used elsewhere.
        let mut input = unsafe { std::fs::File::from_raw_fd(descriptor) };
        let opened = input.metadata().map_err(|_| "EC_PACKAGE_FILE_INVALID")?;
        if !opened.is_file() {
            return Err("EC_PACKAGE_FILE_INVALID");
        }
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(destination)
            .map_err(|_| "EC_STAGING_UNAVAILABLE")?;
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 64 * 1024];
        loop {
            let read = input
                .read(&mut buffer)
                .map_err(|_| "EC_PACKAGE_READ_FAILED")?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
            output
                .write_all(&buffer[..read])
                .map_err(|_| "EC_STAGING_WRITE_FAILED")?;
        }
        output.flush().map_err(|_| "EC_STAGING_WRITE_FAILED")?;
        let actual: [u8; 32] = hasher.finalize().into();
        if &actual != expected {
            return Err("EC_PACKAGE_DIGEST_MISMATCH");
        }
        Ok(())
    }

    fn verify_staged_package(path: &Path, signer: &str) -> Result<(), &'static str> {
        let signature = Command::new("/usr/sbin/pkgutil")
            .arg("--check-signature")
            .arg(path)
            .output()
            .map_err(|_| "EC_PACKAGE_SIGNATURE_UNREADABLE")?;
        if !signature.status.success() {
            return Err("EC_PACKAGE_SIGNATURE_INVALID");
        }
        let output = String::from_utf8_lossy(&signature.stdout);
        if !output.contains(&format!("({signer})")) {
            return Err("EC_PACKAGE_SIGNER_MISMATCH");
        }
        let assessment = Command::new("/usr/sbin/spctl")
            .args(["--assess", "--type", "install", "-vv"])
            .arg(path)
            .output()
            .map_err(|_| "EC_PACKAGE_SIGNATURE_UNREADABLE")?;
        if !assessment.status.success() {
            return Err("EC_PACKAGE_NOTARIZATION_INVALID");
        }
        Ok(())
    }

    fn replace_package_path(
        target: &EcTargetParams,
        staged_path: &Path,
    ) -> Result<EcTargetParams, &'static str> {
        let path = staged_path
            .to_str()
            .ok_or("EC_STAGING_UNAVAILABLE")?
            .to_owned();
        match target {
            EcTargetParams::UpdatePackage {
                package_ref,
                package_sha256,
                target_version,
                verify_kind,
                verify_value,
                signer,
                ..
            } => Ok(EcTargetParams::UpdatePackage {
                package_ref: package_ref.clone(),
                package_path: path,
                package_sha256: *package_sha256,
                target_version: target_version.clone(),
                verify_kind: *verify_kind,
                verify_value: verify_value.clone(),
                signer: signer.clone(),
            }),
            EcTargetParams::AvPackage {
                package_ref,
                package_sha256,
                target_version,
                verify_kind,
                verify_value,
                signer,
                ..
            } => Ok(EcTargetParams::AvPackage {
                package_ref: package_ref.clone(),
                package_path: path,
                package_sha256: *package_sha256,
                target_version: target_version.clone(),
                verify_kind: *verify_kind,
                verify_value: verify_value.clone(),
                signer: signer.clone(),
            }),
            _ => Err("EC_PACKAGE_INVALID"),
        }
    }

    fn failure(code: &str) -> HelperResponse {
        HelperResponse {
            ok: false,
            code: Some(code.to_owned()),
            stdout: String::new(),
            stderr: String::new(),
            exit: -1,
            truncated: false,
        }
    }

    fn drain_bounded(reader: &mut impl Read) -> Vec<u8> {
        let mut buffer = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(read) => {
                    if buffer.len() < MAX_OUTPUT_BYTES as usize {
                        let remaining = MAX_OUTPUT_BYTES as usize - buffer.len();
                        buffer.extend_from_slice(&chunk[..read.min(remaining)]);
                    }
                }
                Err(_) => break,
            }
        }
        buffer
    }

    fn run_script(script: &str) -> Result<(String, String, i32), &'static str> {
        let mut child = Command::new("/bin/sh")
            .args(["-c", script])
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(|_| "EC_HELPER_SPAWN_FAILED")?;
        let mut stdout = child.stdout.take().ok_or("EC_HELPER_SPAWN_FAILED")?;
        let mut stderr = child.stderr.take().ok_or("EC_HELPER_SPAWN_FAILED")?;
        let (stdout_tx, stdout_rx) = std::sync::mpsc::channel();
        let (stderr_tx, stderr_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = stdout_tx.send(drain_bounded(&mut stdout));
        });
        std::thread::spawn(move || {
            let _ = stderr_tx.send(drain_bounded(&mut stderr));
        });
        let start = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if start.elapsed() > SCRIPT_TIMEOUT => {
                    let pid = child.id() as libc::pid_t;
                    // SAFETY: `process_group(0)` put the shell in its own group; a negative
                    // pid targets that group so descendants (installer, daemon) are stopped.
                    unsafe {
                        libc::kill(-pid, libc::SIGKILL);
                    }
                    let _ = child.wait();
                    return Err("EC_HELPER_TIMEOUT");
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(25)),
                Err(_) => {
                    let pid = child.id() as libc::pid_t;
                    // SAFETY: same process-group rationale as the timeout path.
                    unsafe {
                        libc::kill(-pid, libc::SIGKILL);
                    }
                    let _ = child.wait();
                    return Err("EC_HELPER_WAIT_FAILED");
                }
            }
        };
        let stdout = stdout_rx
            .recv_timeout(Duration::from_secs(5))
            .unwrap_or_default();
        let stderr = stderr_rx
            .recv_timeout(Duration::from_secs(5))
            .unwrap_or_default();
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
                approval: None,
            };
            let response = process_request(&request, &mut HelperState::default());
            assert!(!response.ok);
            assert_eq!(response.code.as_deref(), Some("EC_NOT_EXECUTABLE"));
        }

        #[test]
        fn write_requires_a_valid_approval_binding() {
            let target = EcTargetParams::DefenderRealtime;
            let before = base64::engine::general_purpose::STANDARD.encode(b"pre-state");
            let valid = HelperApproval {
                id: 7,
                target_digest: hex_encode(&target.digest()),
                before_state_digest: hex_encode(&sha256_digest(b"pre-state")),
            };
            let mut request = HelperRequest {
                token: String::new(),
                operation: "write".to_owned(),
                remediation: 2,
                target: target.clone(),
                before_state: Some(before),
                approval: None,
            };
            assert_eq!(
                validate_write_approval(&request, &target),
                Err("EC_APPROVAL_REQUIRED")
            );
            request.approval = Some(HelperApproval {
                target_digest: hex_encode(&[0u8; 32]),
                ..valid.clone()
            });
            assert_eq!(
                validate_write_approval(&request, &target),
                Err("EC_APPROVAL_INVALID")
            );
            request.approval = Some(valid);
            assert_eq!(validate_write_approval(&request, &target), Ok(7));
        }

        #[test]
        fn team_identifier_is_parsed_from_codesign_output() {
            let output = "Executable=/tmp/aak-ec-helper\nIdentifier=aak-ec-helper\nTeamIdentifier=ABCDE12345\n";
            assert_eq!(
                team_id_from_codesign_output(output).as_deref(),
                Some("ABCDE12345")
            );
            assert!(team_id_from_codesign_output("TeamIdentifier=not set").is_none());
        }

        #[test]
        fn package_copy_verifies_digest() {
            let directory =
                std::env::temp_dir().join(format!("aak-ec-helper-copy-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&directory);
            std::fs::create_dir_all(&directory).expect("temp dir");
            let source = directory.join("source.pkg");
            std::fs::write(&source, b"payload").expect("source");
            let digest: [u8; 32] = Sha256::digest(b"payload").into();
            let staged = directory.join("staged.pkg");
            assert_eq!(copy_and_hash(&source, &staged, &digest), Ok(()));
            assert_eq!(
                copy_and_hash(&source, &directory.join("wrong.pkg"), &[0u8; 32]),
                Err("EC_PACKAGE_DIGEST_MISMATCH")
            );
            let _ = std::fs::remove_dir_all(directory);
        }

        #[test]
        fn staged_package_requires_a_valid_signature() {
            let directory = std::env::temp_dir()
                .join(format!("aak-ec-helper-signature-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&directory);
            std::fs::create_dir_all(&directory).expect("temp dir");
            let fake = directory.join("package.pkg");
            std::fs::write(&fake, b"not a signed package").expect("package");
            assert!(matches!(
                verify_staged_package(&fake, "ABCDE12345"),
                Err("EC_PACKAGE_SIGNATURE_INVALID" | "EC_PACKAGE_SIGNATURE_UNREADABLE")
            ));
            let _ = std::fs::remove_dir_all(directory);
        }

        #[test]
        fn response_truncation_stays_on_utf8_boundaries() {
            let mut value = "éééé".to_owned();
            assert!(truncate_utf8(&mut value));
            assert!(value.is_char_boundary(value.len()));
            assert!(value.len() < 8);
            assert!(!truncate_utf8(&mut String::new()));
        }

        #[test]
        fn staging_rewrites_only_the_path() {
            let target = EcTargetParams::UpdatePackage {
                package_ref: "upd-1".into(),
                package_path: "/Volumes/AAK-A/ec-packages/update.pkg".into(),
                package_sha256: [0xAB; 32],
                target_version: "1.2.3".into(),
                verify_kind: aak_ports::EcPackageVerifyKind::PkgReceipt,
                verify_value: "com.example.update".into(),
                signer: "ABCDE12345".into(),
            };
            let staged = replace_package_path(
                &target,
                Path::new("/var/db/aak/ec-staging/1234/package.pkg"),
            )
            .expect("staged target");
            match staged {
                EcTargetParams::UpdatePackage {
                    package_path,
                    signer,
                    ..
                } => {
                    assert_eq!(package_path, "/var/db/aak/ec-staging/1234/package.pkg");
                    assert_eq!(signer, "ABCDE12345");
                }
                _ => panic!("wrong target kind"),
            }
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
