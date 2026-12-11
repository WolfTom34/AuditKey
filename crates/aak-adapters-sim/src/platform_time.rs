//! Platform-anchored local time (`PLATFORM_ANCHORED_LOCAL_TIME`).
//!
//! PR2 stores a dedicated `K_time` on `Clé A` and anchors `(utc, boot_id, counter)` with a
//! keyed HMAC. PR2 is explicitly `NON_PRODUCTION` for critical timestamp decisions until PR6
//! wraps `K_time` under `K_enc`. A missing, tampered, or rolled-back anchor returns
//! `TimeConfidence::Unavailable`; callers must refuse `TIME_REQUIRED` operations.

use aak_ports::{
    EnvironmentMode, EvidenceOrigin, PolicyEvaluation, PolicyParamId, PolicyPort, PortError,
    QualifiedTimestamp, TimeConfidence, TimePort,
};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

use crate::key_a_protection::{KeyProtectionError, UnlockedKeyProtection};
use crate::sim_ports_and_alfred::SimTimePolicyAdapter;

const KEY_FILE: &str = "time.key";
const SEALED_KEY_FILE: &str = "time_key.sealed";
const ANCHOR_FILE: &str = "time_anchor.bin";
const ANCHOR_MAGIC: &[u8; 8] = b"AAKTIME1";
const ANCHOR_LEN: usize = 8 + 8 + 8 + 16 + 32;
const KEY_LEN: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct AnchorState {
    last_utc_s: u64,
    counter: u64,
}

/// Runtime time adapter: platform-anchored in production, deterministic in test-harness.
pub enum RuntimeTimeAdapter {
    /// Production platform time anchored on `Clé A`.
    Platform(PlatformTimeAdapter),
    /// Laboratory clock used by `TEST` missions.
    Test(SimTimePolicyAdapter),
}

impl TimePort for RuntimeTimeAdapter {
    fn monotonic_ms(&self) -> u64 {
        match self {
            Self::Platform(adapter) => adapter.monotonic_ms(),
            Self::Test(adapter) => adapter.monotonic_ms(),
        }
    }

    fn observe_qualified_time(&self) -> Result<QualifiedTimestamp, PortError> {
        match self {
            Self::Platform(adapter) => adapter.observe_qualified_time(),
            Self::Test(adapter) => adapter.observe_qualified_time(),
        }
    }
}

impl PolicyPort for RuntimeTimeAdapter {
    fn environment_mode(&self) -> EnvironmentMode {
        match self {
            Self::Platform(adapter) => adapter.environment_mode(),
            Self::Test(adapter) => adapter.environment_mode(),
        }
    }

    fn evaluate_param(&self, param: PolicyParamId) -> PolicyEvaluation<u64> {
        match self {
            Self::Platform(adapter) => adapter.evaluate_param(param),
            Self::Test(adapter) => adapter.evaluate_param(param),
        }
    }
}

#[cfg(feature = "test-harness")]
impl RuntimeTimeAdapter {
    /// Advances the laboratory clock (test harness only).
    pub fn advance_ms(&mut self, delta_ms: u64) {
        if let Self::Test(adapter) = self {
            adapter.advance_ms(delta_ms);
        }
    }

    /// Injects the `INACTIVITY_10M` laboratory incident (test harness only).
    pub fn inject_inactivity_10m(&mut self) {
        if let Self::Test(adapter) = self {
            adapter.inject_inactivity_10m();
        }
    }
}

/// Platform-anchored local time adapter backed by `K_time` on `Clé A`.
pub struct PlatformTimeAdapter {
    key_a_dir: PathBuf,
    key: Zeroizing<[u8; KEY_LEN]>,
    boot_id: [u8; 16],
    anchor_required: bool,
    state: Mutex<Option<AnchorState>>,
    policy: SimTimePolicyAdapter,
    start: Instant,
}

impl PlatformTimeAdapter {
    /// Creates the adapter, creating `K_time` on `Clé A` if it does not exist.
    ///
    /// # Errors
    /// Returns [`PortError::IntegrityOrStorageFailure`] if `Clé A` or the key file is unusable.
    pub fn new(key_a_dir: PathBuf, environment: EnvironmentMode) -> Result<Self, PortError> {
        if !key_a_dir.is_dir() {
            return Err(PortError::KeyAAbsentOrInvalid);
        }
        let aak_dir = key_a_dir.join("aak");
        fs::create_dir_all(&aak_dir).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        let (key, key_created) = load_or_create_key(&aak_dir)?;
        Self::from_key(key_a_dir, environment, key, key_created)
    }

    /// Creates the adapter with `K_time` sealed under the volume `K_enc`.
    ///
    /// A legacy plaintext `time.key` is migrated once and removed after the sealed file is
    /// verified. A sealed key written by the previous mission-level envelope is re-sealed
    /// with the volume key when `legacy` is supplied. The raw key never remains on `Clé A`
    /// after a successful migration.
    ///
    /// # Errors
    /// Returns [`PortError::IntegrityOrStorageFailure`] if the sealed key cannot be opened or
    /// written, or [`PortError::KeyAAbsentOrInvalid`] if `Clé A` is not mounted.
    pub fn new_protected(
        key_a_dir: PathBuf,
        environment: EnvironmentMode,
        unlocked: &UnlockedKeyProtection,
        legacy: Option<&UnlockedKeyProtection>,
    ) -> Result<Self, PortError> {
        if !key_a_dir.is_dir() {
            return Err(PortError::KeyAAbsentOrInvalid);
        }
        let aak_dir = key_a_dir.join("aak");
        fs::create_dir_all(&aak_dir).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        let sealed_path = aak_dir.join(SEALED_KEY_FILE);
        let legacy_path = aak_dir.join(KEY_FILE);
        let (key, first_use) = if sealed_path.exists() {
            let sealed =
                fs::read(&sealed_path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
            match unlocked.open_time_key(&sealed) {
                Ok(key) => (key, false),
                Err(KeyProtectionError::WrongPassphraseOrCorrupt) => {
                    let Some(legacy) = legacy else {
                        return Err(PortError::IntegrityOrStorageFailure);
                    };
                    let key = legacy
                        .open_time_key(&sealed)
                        .map_err(|_| PortError::IntegrityOrStorageFailure)?;
                    let resealed = unlocked
                        .seal_time_key(&key)
                        .map_err(|_| PortError::IntegrityOrStorageFailure)?;
                    write_private_file(&sealed_path, &resealed)?;
                    (key, false)
                }
                Err(_) => return Err(PortError::IntegrityOrStorageFailure),
            }
        } else if legacy_path.exists() {
            let legacy =
                fs::read(&legacy_path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
            if legacy.len() != KEY_LEN {
                return Err(PortError::IntegrityOrStorageFailure);
            }
            let mut key = Zeroizing::new([0u8; KEY_LEN]);
            key.copy_from_slice(&legacy);
            let sealed = unlocked
                .seal_time_key(&key)
                .map_err(|_| PortError::IntegrityOrStorageFailure)?;
            write_private_file(&sealed_path, &sealed)?;
            fs::remove_file(&legacy_path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
            (key, false)
        } else {
            let mut key = Zeroizing::new([0u8; KEY_LEN]);
            getrandom::fill(&mut *key).map_err(|_| PortError::IntegrityOrStorageFailure)?;
            let sealed = unlocked
                .seal_time_key(&key)
                .map_err(|_| PortError::IntegrityOrStorageFailure)?;
            write_private_file(&sealed_path, &sealed)?;
            let volume_evidence = aak_dir.join("license.json").exists();
            (key, !volume_evidence)
        };
        Self::from_key(key_a_dir, environment, key, first_use)
    }

    fn from_key(
        key_a_dir: PathBuf,
        environment: EnvironmentMode,
        key: Zeroizing<[u8; KEY_LEN]>,
        first_use: bool,
    ) -> Result<Self, PortError> {
        let mut boot_id = [0u8; 16];
        getrandom::fill(&mut boot_id).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        Ok(Self {
            key_a_dir,
            key,
            boot_id,
            anchor_required: !first_use,
            state: Mutex::new(None),
            policy: SimTimePolicyAdapter::new(environment, 1_700_000_000),
            start: Instant::now(),
        })
    }

    fn anchor_path(&self) -> PathBuf {
        self.key_a_dir.join("aak").join(ANCHOR_FILE)
    }

    fn observe_anchored(&self) -> Result<QualifiedTimestamp, PortError> {
        let now_utc_s = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .map_err(|_| PortError::PolicyUnresolved(PolicyParamId::Q012SecureHardwareComponent))?;
        let mut guard = self
            .state
            .lock()
            .map_err(|_| PortError::IntegrityOrStorageFailure)?;
        let anchor = match *guard {
            Some(anchor) => anchor,
            None => match load_anchor(&self.anchor_path(), &self.key) {
                Ok(Some(anchor)) => {
                    *guard = Some(anchor);
                    anchor
                }
                Ok(None) if self.anchor_required => return Ok(unavailable(now_utc_s)),
                Ok(None) => AnchorState::default(),
                Err(()) => return Ok(unavailable(now_utc_s)),
            },
        };
        if anchor.counter != 0 && now_utc_s < anchor.last_utc_s {
            return Ok(unavailable(now_utc_s));
        }
        let next = AnchorState {
            last_utc_s: now_utc_s.max(anchor.last_utc_s),
            counter: anchor.counter.saturating_add(1),
        };
        if write_anchor(&self.anchor_path(), &self.key, self.boot_id, next).is_err() {
            return Ok(unavailable(now_utc_s));
        }
        *guard = Some(next);
        Ok(QualifiedTimestamp {
            utc_seconds: now_utc_s,
            uncertainty_ms: 1_000,
            confidence: TimeConfidence::LocalAnchored,
            origin: EvidenceOrigin::Real,
        })
    }
}

impl TimePort for PlatformTimeAdapter {
    fn monotonic_ms(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn observe_qualified_time(&self) -> Result<QualifiedTimestamp, PortError> {
        self.observe_anchored()
    }
}

impl PolicyPort for PlatformTimeAdapter {
    fn environment_mode(&self) -> EnvironmentMode {
        self.policy.environment_mode()
    }

    fn evaluate_param(&self, param: PolicyParamId) -> PolicyEvaluation<u64> {
        self.policy.evaluate_param(param)
    }
}

fn unavailable(utc_seconds: u64) -> QualifiedTimestamp {
    QualifiedTimestamp {
        utc_seconds,
        uncertainty_ms: u32::MAX,
        confidence: TimeConfidence::Unavailable,
        origin: EvidenceOrigin::Real,
    }
}

fn write_private_file(path: &Path, bytes: &[u8]) -> Result<(), PortError> {
    let tmp = path.with_extension("tmp");
    let _ = fs::remove_file(&tmp);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&tmp)
        .map_err(|_| PortError::IntegrityOrStorageFailure)?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| PortError::IntegrityOrStorageFailure)?;
    drop(file);
    fs::rename(&tmp, path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
    let readback = fs::read(path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
    if readback != bytes {
        return Err(PortError::IntegrityOrStorageFailure);
    }
    Ok(())
}

fn load_or_create_key(aak_dir: &Path) -> Result<(Zeroizing<[u8; KEY_LEN]>, bool), PortError> {
    let path = aak_dir.join(KEY_FILE);
    if path.exists() {
        let bytes = fs::read(&path).map_err(|_| PortError::IntegrityOrStorageFailure)?;
        if bytes.len() != KEY_LEN {
            return Err(PortError::IntegrityOrStorageFailure);
        }
        let mut key = Zeroizing::new([0u8; KEY_LEN]);
        key.copy_from_slice(&bytes);
        return Ok((key, false));
    }
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    getrandom::fill(&mut *key).map_err(|_| PortError::IntegrityOrStorageFailure)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&path)
        .map_err(|_| PortError::IntegrityOrStorageFailure)?;
    file.write_all(&*key)
        .and_then(|()| file.sync_all())
        .map_err(|_| PortError::IntegrityOrStorageFailure)?;
    Ok((key, true))
}

fn load_anchor(path: &Path, key: &[u8; KEY_LEN]) -> Result<Option<AnchorState>, ()> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
    };
    if bytes.len() != ANCHOR_LEN || &bytes[..8] != ANCHOR_MAGIC {
        return Err(());
    }
    let mut header = [0u8; ANCHOR_LEN - 32];
    header.copy_from_slice(&bytes[..ANCHOR_LEN - 32]);
    let mut mac = Hmac::<Sha256>::new_from_slice(key).map_err(|_| ())?;
    mac.update(&header);
    mac.verify_slice(&bytes[ANCHOR_LEN - 32..])
        .map_err(|_| ())?;
    let last_utc_s = u64::from_be_bytes(bytes[8..16].try_into().map_err(|_| ())?);
    let counter = u64::from_be_bytes(bytes[16..24].try_into().map_err(|_| ())?);
    Ok(Some(AnchorState {
        last_utc_s,
        counter,
    }))
}

fn write_anchor(
    path: &Path,
    key: &[u8; KEY_LEN],
    boot_id: [u8; 16],
    anchor: AnchorState,
) -> Result<(), ()> {
    let mut header = [0u8; ANCHOR_LEN - 32];
    header[..8].copy_from_slice(ANCHOR_MAGIC);
    header[8..16].copy_from_slice(&anchor.last_utc_s.to_be_bytes());
    header[16..24].copy_from_slice(&anchor.counter.to_be_bytes());
    header[24..40].copy_from_slice(&boot_id);
    let mut mac = Hmac::<Sha256>::new_from_slice(key).map_err(|_| ())?;
    mac.update(&header);
    let signature = mac.finalize().into_bytes();
    let mut bytes = Vec::with_capacity(ANCHOR_LEN);
    bytes.extend_from_slice(&header);
    bytes.extend_from_slice(&signature);
    let tmp = path.with_extension("tmp");
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp).map_err(|_| ())?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| ())?;
    if fs::rename(&tmp, path).is_err() {
        let _ = fs::remove_file(path);
        fs::rename(&tmp, path).map_err(|_| ())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("aak_time_{}_{}_{}", std::process::id(), id, label));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn observe_is_local_anchored_and_persists_key_and_anchor() {
        let dir = temp_dir("anchored");
        let adapter =
            PlatformTimeAdapter::new(dir.clone(), EnvironmentMode::Production).expect("adapter");
        let first = adapter.observe_qualified_time().expect("time");
        assert_eq!(first.confidence, TimeConfidence::LocalAnchored);
        assert!(dir.join("aak/time.key").exists());
        assert!(dir.join("aak/time_anchor.bin").exists());
        let second = adapter.observe_qualified_time().expect("time");
        assert_eq!(second.confidence, TimeConfidence::LocalAnchored);
    }

    #[test]
    fn a_future_anchor_is_refused_as_rollback() {
        let dir = temp_dir("rollback");
        let adapter =
            PlatformTimeAdapter::new(dir.clone(), EnvironmentMode::Production).expect("adapter");
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_secs();
        write_anchor(
            &dir.join("aak/time_anchor.bin"),
            &adapter.key,
            adapter.boot_id,
            AnchorState {
                last_utc_s: now + 3_600,
                counter: 7,
            },
        )
        .expect("anchor");
        let second = PlatformTimeAdapter::new(dir, EnvironmentMode::Production).expect("adapter");
        let observed = second.observe_qualified_time().expect("time");
        assert_eq!(observed.confidence, TimeConfidence::Unavailable);
    }

    #[test]
    fn a_tampered_anchor_is_unavailable() {
        let dir = temp_dir("tampered");
        let adapter =
            PlatformTimeAdapter::new(dir.clone(), EnvironmentMode::Production).expect("adapter");
        adapter.observe_qualified_time().expect("time");
        fs::write(dir.join("aak/time_anchor.bin"), b"tampered").expect("tamper");
        let second = PlatformTimeAdapter::new(dir, EnvironmentMode::Production).expect("adapter");
        let observed = second.observe_qualified_time().expect("time");
        assert_eq!(observed.confidence, TimeConfidence::Unavailable);
        assert!(!observed.is_usable());
    }

    fn unlocked(dir: &Path) -> crate::key_a_protection::UnlockedKeyProtection {
        let store = crate::key_a_protection::KeyProtectionStore::new(dir);
        store
            .initialize_with_params(
                b"Correct#Horse#Battery#9",
                aak_ports::AuditId([0x31; 16]),
                aak_ports::OperationalKeyAId([0x32; 16]),
                16,
                crate::key_a_protection::KeyProtectionParams::TEST,
            )
            .expect("initialize protection");
        store
            .unlock(
                b"Correct#Horse#Battery#9",
                aak_ports::AuditId([0x31; 16]),
                aak_ports::OperationalKeyAId([0x32; 16]),
            )
            .expect("unlock protection")
    }

    #[test]
    fn protected_time_key_is_sealed_and_reloads() {
        let dir = temp_dir("protected_time");
        let unlocked = unlocked(&dir);
        let adapter = PlatformTimeAdapter::new_protected(
            dir.clone(),
            EnvironmentMode::Production,
            &unlocked,
            None,
        )
        .expect("protected adapter");
        assert_eq!(
            adapter.observe_qualified_time().expect("time").confidence,
            TimeConfidence::LocalAnchored
        );
        assert!(dir.join("aak/time_key.sealed").exists());
        assert!(!dir.join("aak/time.key").exists());
        let reloaded =
            PlatformTimeAdapter::new_protected(dir, EnvironmentMode::Production, &unlocked, None)
                .expect("reload");
        assert_eq!(
            reloaded.observe_qualified_time().expect("time").confidence,
            TimeConfidence::LocalAnchored
        );
    }

    #[test]
    fn a_legacy_plaintext_time_key_is_migrated_and_removed() {
        let dir = temp_dir("time_migration");
        let legacy = PlatformTimeAdapter::new(dir.clone(), EnvironmentMode::Production)
            .expect("legacy adapter");
        legacy.observe_qualified_time().expect("legacy time");
        assert!(dir.join("aak/time.key").exists());

        let unlocked = unlocked(&dir);
        let protected = PlatformTimeAdapter::new_protected(
            dir.clone(),
            EnvironmentMode::Production,
            &unlocked,
            None,
        )
        .expect("migrate");
        assert!(dir.join("aak/time_key.sealed").exists());
        assert!(!dir.join("aak/time.key").exists());
        assert_eq!(
            protected.observe_qualified_time().expect("time").confidence,
            TimeConfidence::LocalAnchored
        );
    }

    #[test]
    fn a_tampered_sealed_time_key_is_refused() {
        let dir = temp_dir("sealed_tamper");
        let unlocked = unlocked(&dir);
        PlatformTimeAdapter::new_protected(
            dir.clone(),
            EnvironmentMode::Production,
            &unlocked,
            None,
        )
        .expect("adapter");
        let path = dir.join("aak/time_key.sealed");
        let mut bytes = fs::read(&path).expect("sealed");
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;
        fs::write(&path, bytes).expect("tamper");
        assert_eq!(
            PlatformTimeAdapter::new_protected(dir, EnvironmentMode::Production, &unlocked, None)
                .err(),
            Some(PortError::IntegrityOrStorageFailure)
        );
    }

    #[test]
    fn a_missing_time_key_on_a_known_volume_requires_the_anchor() {
        let dir = temp_dir("time_reset");
        fs::create_dir_all(dir.join("aak")).expect("aak");
        fs::write(dir.join("aak/license.json"), b"{}").expect("license");
        let unlocked = unlocked(&dir);
        let adapter =
            PlatformTimeAdapter::new_protected(dir, EnvironmentMode::Production, &unlocked, None)
                .expect("adapter");
        assert_eq!(
            adapter.observe_qualified_time().expect("time").confidence,
            TimeConfidence::Unavailable
        );
    }

    #[test]
    fn a_mission_sealed_time_key_is_resealed_with_the_volume_key() {
        let dir = temp_dir("time_reseal");
        let mission = unlocked(&dir);
        let mission_adapter = PlatformTimeAdapter::new_protected(
            dir.clone(),
            EnvironmentMode::Production,
            &mission,
            None,
        )
        .expect("mission adapter");
        mission_adapter
            .observe_qualified_time()
            .expect("mission time");
        let volume_store = crate::key_a_protection::KeyProtectionStore::new_volume(&dir);
        volume_store
            .initialize_volume_with_params(
                b"Correct#Horse#Battery#9",
                [0x77; 16],
                aak_ports::OperationalKeyAId([0x32; 16]),
                16,
                crate::key_a_protection::KeyProtectionParams::TEST,
            )
            .expect("volume envelope");
        let volume = volume_store
            .unlock_volume(
                b"Correct#Horse#Battery#9",
                [0x77; 16],
                aak_ports::OperationalKeyAId([0x32; 16]),
            )
            .expect("volume unlock");
        let migrated = PlatformTimeAdapter::new_protected(
            dir.clone(),
            EnvironmentMode::Production,
            &volume,
            Some(&mission),
        )
        .expect("migrate");
        assert_eq!(
            migrated.observe_qualified_time().expect("time").confidence,
            TimeConfidence::LocalAnchored
        );
        let reopened =
            PlatformTimeAdapter::new_protected(dir, EnvironmentMode::Production, &volume, None)
                .expect("volume only");
        assert_eq!(
            reopened.observe_qualified_time().expect("time").confidence,
            TimeConfidence::LocalAnchored
        );
    }

    #[cfg(unix)]
    #[test]
    fn key_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir("perms");
        PlatformTimeAdapter::new(dir.clone(), EnvironmentMode::Production).expect("adapter");
        let mode = fs::metadata(dir.join("aak/time.key"))
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
}
