//! Licence volume-level 365 j + 15 j et gates d'écran.
//!
//! Une licence par Clé A, pas par mission. Le temps qualifié (`K_time`) est requis pour
//! démarrer et pour ouvrir un nouvel audit ; un temps indisponible ou un recul bloque les
//! nouveaux audits sans inventer de succès. Ce module porte la sérialisation et la
//! vérification `K_mac` ; les I/O de volume sont limitées à l'enregistrement de licence.
//!
//! Depuis D29 (11 décembre 2026), la clé `K_mac` est dérivée de l'enveloppe volume-level
//! (`aak/volume_protection.bin`), pas de l'enveloppe d'une mission. En PRODUCTION, une
//! licence sans MAC valide est refusée avec `LICENSE_UNVERIFIED_PROTECTION`.

use std::path::{Path, PathBuf};

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

/// Schéma de l'enregistrement de licence.
pub const LICENSE_SCHEMA: &str = "AAK-LICENSE-V1";
/// Durée de licence en jours.
pub const LICENSE_DAYS: u64 = 365;
/// Durée de grâce en jours.
pub const GRACE_DAYS: u64 = 15;
/// Secondes dans une journée.
pub const DAY_SECONDS: u64 = 86_400;
/// Chemin relatif de l'enregistrement dans le volume `A`.
pub const LICENSE_RELATIVE_PATH: &str = "aak/license.json";
/// Taille maximale de l'enregistrement de licence.
pub const MAX_LICENSE_BYTES: u64 = 16 * 1024;
/// Protection attendue en PRODUCTION.
pub const LICENSE_PROTECTION_K_MAC: &str = "K_MAC";
/// Protection de l'implémentation TEST actuelle.
pub const LICENSE_PROTECTION_UNPROTECTED: &str = "UNPROTECTED";
/// Domaine HMAC de l'enregistrement de licence.
const LICENSE_MAC_DOMAIN: &[u8] = b"AAK-LICENSE-MAC-V1";
/// Longueur d'une MAC hexadécimale SHA-256.
const LICENSE_MAC_HEX_LEN: usize = 64;

/// État de licence affiché et utilisé par les gates.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LicenseState {
    /// Aucun enregistrement de licence.
    Absent,
    /// Dans les 365 jours.
    Active,
    /// 365 jours dépassés, dans les 15 jours de grâce.
    Grace,
    /// Grâce dépassée.
    Expired,
    /// Temps non qualifié ou recul détecté.
    TimeUnavailable,
}

impl LicenseState {
    /// Libellé stable.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Absent => "ABSENT",
            Self::Active => "ACTIVE",
            Self::Grace => "GRACE",
            Self::Expired => "EXPIRED",
            Self::TimeUnavailable => "TIME_UNAVAILABLE",
        }
    }

    /// Seul `ACTIVE` ouvre un nouvel audit ; `GRACE` ne sert qu'à terminer un audit en cours.
    #[must_use]
    pub const fn allows_new_audit(self) -> bool {
        matches!(self, Self::Active)
    }
}

/// Erreur de licence.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LicenseError {
    /// Enregistrement incohérent ou altéré.
    InvalidRecord,
    /// Temps non qualifié.
    TimeUnavailable,
    /// Recul de temps détecté.
    Rollback,
    /// Dépassement arithmétique.
    Overflow,
    /// Lecture ou écriture de l'enregistrement impossible.
    StorageFailure,
    /// En PRODUCTION, l'enregistrement n'est pas authentifié par `K_mac`.
    UnverifiedProtection,
}

impl LicenseError {
    /// Code stable.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidRecord => "LICENSE_INVALID_RECORD",
            Self::TimeUnavailable => "LICENSE_TIME_UNAVAILABLE",
            Self::Rollback => "LICENSE_TIME_ROLLBACK",
            Self::Overflow => "LICENSE_OVERFLOW",
            Self::StorageFailure => "LICENSE_STORAGE_FAILURE",
            Self::UnverifiedProtection => "LICENSE_UNVERIFIED_PROTECTION",
        }
    }
}

/// Enregistrement autoritaire de licence, protégé par `K_time`/`K_mac` au repos.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseRecord {
    /// Schéma, exactement `AAK-LICENSE-V1`.
    pub schema: String,
    /// Identifiant de licence.
    pub license_id: String,
    /// Démarrage à l'activation, en secondes UTC.
    pub started_at_utc_s: u64,
    /// Fin des 365 jours.
    pub expires_at_utc_s: u64,
    /// Fin des 15 jours de grâce.
    pub grace_expires_at_utc_s: u64,
    /// Source de temps, `LOCAL_ANCHORED`.
    pub time_source: String,
    /// Compteur d'ancrage anti-rollback.
    pub anchor_counter: u64,
    /// Statut persisté, non autoritaire ; `state_at` fait foi.
    pub status: LicenseState,
    /// Premier audit lié.
    pub first_audit_id: String,
    /// Dernière observation de temps qualifiée.
    pub last_verified_at_utc_s: u64,
    /// Protection au repos : `UNPROTECTED` (TEST) ou `K_MAC` (PRODUCTION).
    #[serde(default = "default_protection")]
    pub protection: String,
    /// HMAC-SHA256 hexadécimale couvrant tous les autres champs ; absente en `UNPROTECTED`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac: Option<String>,
}

impl LicenseRecord {
    /// Démarre une licence à l'activation.
    ///
    /// # Errors
    /// Retourne [`LicenseError::InvalidRecord`] si un identifiant est vide ou si `now_utc_s`
    /// vaut zéro, et [`LicenseError::Overflow`] si les bornes dépassent `u64`.
    pub fn start(
        license_id: impl Into<String>,
        first_audit_id: impl Into<String>,
        now_utc_s: u64,
    ) -> Result<Self, LicenseError> {
        let license_id = license_id.into();
        let first_audit_id = first_audit_id.into();
        if now_utc_s == 0 || !valid_identifier(&license_id) || !valid_identifier(&first_audit_id) {
            return Err(LicenseError::InvalidRecord);
        }
        let expires_at_utc_s = now_utc_s
            .checked_add(LICENSE_DAYS * DAY_SECONDS)
            .ok_or(LicenseError::Overflow)?;
        let grace_expires_at_utc_s = expires_at_utc_s
            .checked_add(GRACE_DAYS * DAY_SECONDS)
            .ok_or(LicenseError::Overflow)?;
        Ok(Self {
            schema: LICENSE_SCHEMA.to_owned(),
            license_id,
            started_at_utc_s: now_utc_s,
            expires_at_utc_s,
            grace_expires_at_utc_s,
            time_source: "LOCAL_ANCHORED".to_owned(),
            anchor_counter: 0,
            status: LicenseState::Active,
            first_audit_id,
            last_verified_at_utc_s: now_utc_s,
            protection: LICENSE_PROTECTION_UNPROTECTED.to_owned(),
            mac: None,
        })
    }

    /// Vérifie l'intégrité structurelle de l'enregistrement.
    ///
    /// # Errors
    /// Retourne [`LicenseError::InvalidRecord`] si le schéma, les identifiants, les bornes ou
    /// la source de temps sont incohérents.
    pub fn validate(&self) -> Result<(), LicenseError> {
        if self.schema != LICENSE_SCHEMA
            || self.time_source != "LOCAL_ANCHORED"
            || self.started_at_utc_s == 0
            || self.last_verified_at_utc_s < self.started_at_utc_s
            || !valid_identifier(&self.license_id)
            || !valid_identifier(&self.first_audit_id)
        {
            return Err(LicenseError::InvalidRecord);
        }
        let expected_expiry = self
            .started_at_utc_s
            .checked_add(LICENSE_DAYS * DAY_SECONDS)
            .ok_or(LicenseError::InvalidRecord)?;
        let expected_grace = expected_expiry
            .checked_add(GRACE_DAYS * DAY_SECONDS)
            .ok_or(LicenseError::InvalidRecord)?;
        if self.expires_at_utc_s != expected_expiry || self.grace_expires_at_utc_s != expected_grace
        {
            return Err(LicenseError::InvalidRecord);
        }
        if self.protection != LICENSE_PROTECTION_UNPROTECTED
            && self.protection != LICENSE_PROTECTION_K_MAC
        {
            return Err(LicenseError::InvalidRecord);
        }
        match (self.protection.as_str(), self.mac.as_deref()) {
            (LICENSE_PROTECTION_UNPROTECTED, None) => {}
            (LICENSE_PROTECTION_K_MAC, Some(mac))
                if mac.len() == LICENSE_MAC_HEX_LEN
                    && mac.bytes().all(|byte| byte.is_ascii_hexdigit()) => {}
            _ => return Err(LicenseError::InvalidRecord),
        }
        Ok(())
    }

    /// Valide l'enregistrement pour l'environnement cible et vérifie la MAC `K_mac`.
    ///
    /// # Errors
    /// Retourne [`LicenseError::UnverifiedProtection`] en PRODUCTION si l'enregistrement n'est
    /// pas authentifié par `K_mac`, et [`LicenseError::InvalidRecord`] si la MAC ne couvre pas
    /// exactement le contenu.
    pub fn validate_for(
        &self,
        production: bool,
        k_mac: Option<&[u8; 32]>,
    ) -> Result<(), LicenseError> {
        self.validate()?;
        if production && self.protection != LICENSE_PROTECTION_K_MAC {
            return Err(LicenseError::UnverifiedProtection);
        }
        if self.protection == LICENSE_PROTECTION_K_MAC {
            let key = k_mac.ok_or(LicenseError::UnverifiedProtection)?;
            let decoded = aak_ports::hex_decode(self.mac.as_deref().unwrap_or_default())
                .map_err(|_| LicenseError::InvalidRecord)?;
            self.mac_verifier(key)?
                .verify_slice(&decoded)
                .map_err(|_| LicenseError::InvalidRecord)?;
        }
        Ok(())
    }

    fn mac_verifier(&self, k_mac: &[u8; 32]) -> Result<Hmac<Sha256>, LicenseError> {
        let mut canonical = self.clone();
        canonical.mac = None;
        let bytes = serde_json::to_vec(&canonical).map_err(|_| LicenseError::InvalidRecord)?;
        let mut verifier =
            Hmac::<Sha256>::new_from_slice(k_mac).map_err(|_| LicenseError::InvalidRecord)?;
        verifier.update(LICENSE_MAC_DOMAIN);
        verifier.update(&bytes);
        Ok(verifier)
    }

    fn compute_mac(&self, k_mac: &[u8; 32]) -> Result<[u8; 32], LicenseError> {
        let verifier = self.mac_verifier(k_mac)?;
        Ok(verifier.finalize().into_bytes().into())
    }

    /// Calcule l'état autoritaire à `now_utc_s`.
    #[must_use]
    pub fn state_at(&self, now_utc_s: u64, time_available: bool) -> LicenseState {
        if !time_available
            || now_utc_s < self.started_at_utc_s
            || now_utc_s < self.last_verified_at_utc_s
        {
            return LicenseState::TimeUnavailable;
        }
        if now_utc_s < self.expires_at_utc_s {
            LicenseState::Active
        } else if now_utc_s < self.grace_expires_at_utc_s {
            LicenseState::Grace
        } else {
            LicenseState::Expired
        }
    }

    /// Jours restants avant l'expiration, arrondis au jour supérieur, zéro après expiration.
    #[must_use]
    pub fn days_remaining(&self, now_utc_s: u64) -> u64 {
        if now_utc_s >= self.expires_at_utc_s {
            0
        } else {
            (self.expires_at_utc_s - now_utc_s).div_ceil(DAY_SECONDS)
        }
    }

    /// Enregistre une observation de temps qualifiée et met à jour le compteur d'ancrage.
    ///
    /// # Errors
    /// Retourne [`LicenseError::TimeUnavailable`] si le temps n'est pas qualifié,
    /// [`LicenseError::Rollback`] si le temps recule, et [`LicenseError::Overflow`] si le
    /// compteur d'ancrage déborde.
    pub fn observe(
        &mut self,
        now_utc_s: u64,
        time_available: bool,
    ) -> Result<LicenseState, LicenseError> {
        if !time_available {
            return Err(LicenseError::TimeUnavailable);
        }
        if now_utc_s < self.last_verified_at_utc_s || now_utc_s < self.started_at_utc_s {
            return Err(LicenseError::Rollback);
        }
        self.anchor_counter = self
            .anchor_counter
            .checked_add(1)
            .ok_or(LicenseError::Overflow)?;
        self.last_verified_at_utc_s = now_utc_s;
        let state = self.state_at(now_utc_s, true);
        self.status = state;
        Ok(state)
    }
}

/// Absolute path of the license record under a volume root.
#[must_use]
pub fn license_path(root: &Path) -> PathBuf {
    root.join(LICENSE_RELATIVE_PATH)
}

/// Loads the license record, if present.
///
/// # Errors
/// Returns [`LicenseError::InvalidRecord`] if the file is corrupt or tampered, and
/// [`LicenseError::StorageFailure`] if it cannot be read.
pub fn load(root: &Path) -> Result<Option<LicenseRecord>, LicenseError> {
    let path = license_path(root);
    if !path.exists() {
        return Ok(None);
    }
    let bytes = read_bounded(&path, MAX_LICENSE_BYTES)?;
    let record: LicenseRecord =
        serde_json::from_slice(&bytes).map_err(|_| LicenseError::InvalidRecord)?;
    record.validate()?;
    Ok(Some(record))
}

/// Loads and validates the license for the target environment.
///
/// # Errors
/// Returns [`LicenseError::UnverifiedProtection`] in PRODUCTION when the record is not
/// authenticated by `K_mac`, plus the errors of [`load`].
pub fn load_for(
    root: &Path,
    production: bool,
    k_mac: Option<&[u8; 32]>,
) -> Result<Option<LicenseRecord>, LicenseError> {
    let record = load(root)?;
    if let Some(record) = &record {
        record.validate_for(production, k_mac)?;
    }
    Ok(record)
}

/// Writes the license record atomically with owner-only permissions.
///
/// # Errors
/// Returns [`LicenseError::InvalidRecord`] if the record is inconsistent, and
/// [`LicenseError::StorageFailure`] if the write fails.
pub fn save(root: &Path, record: &LicenseRecord) -> Result<(), LicenseError> {
    record.validate()?;
    let path = license_path(root);
    let parent = path.parent().ok_or(LicenseError::StorageFailure)?;
    std::fs::create_dir_all(parent).map_err(|_| LicenseError::StorageFailure)?;
    let bytes = serde_json::to_vec_pretty(record).map_err(|_| LicenseError::StorageFailure)?;
    let tmp = path.with_extension("tmp");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    use std::io::Write;
    let mut file = options
        .open(&tmp)
        .map_err(|_| LicenseError::StorageFailure)?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| LicenseError::StorageFailure)?;
    std::fs::rename(&tmp, &path).map_err(|_| LicenseError::StorageFailure)?;
    #[cfg(unix)]
    if let Ok(directory) = std::fs::File::open(parent) {
        let _ = directory.sync_all();
    }
    Ok(())
}

/// Writes the license for the target environment, sealing it with `K_mac` when provided.
///
/// # Errors
/// Returns [`LicenseError::UnverifiedProtection`] in PRODUCTION when the record is not
/// authenticated by `K_mac`, plus the errors of [`save`].
pub fn save_for(
    root: &Path,
    record: &LicenseRecord,
    production: bool,
    k_mac: Option<&[u8; 32]>,
) -> Result<(), LicenseError> {
    let mut stored = record.clone();
    match k_mac {
        Some(key) => {
            stored.protection = LICENSE_PROTECTION_K_MAC.to_owned();
            stored.mac = Some(aak_ports::hex_encode(&stored.compute_mac(key)?));
        }
        None if production => return Err(LicenseError::UnverifiedProtection),
        None => {}
    }
    stored.validate_for(production, k_mac)?;
    save(root, &stored)
}

fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>, LicenseError> {
    use std::io::Read;
    let metadata = std::fs::symlink_metadata(path).map_err(|_| LicenseError::StorageFailure)?;
    if !metadata.file_type().is_file() {
        return Err(LicenseError::StorageFailure);
    }
    let mut file = std::fs::File::open(path).map_err(|_| LicenseError::StorageFailure)?;
    let mut bytes = Vec::new();
    file.by_ref()
        .take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| LicenseError::StorageFailure)?;
    if bytes.len() as u64 > max {
        return Err(LicenseError::InvalidRecord);
    }
    Ok(bytes)
}

fn default_protection() -> String {
    LICENSE_PROTECTION_UNPROTECTED.to_owned()
}

fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .chars()
            .all(|character| !character.is_control() && !character.is_whitespace())
}

/// Une gate d'écran calculée par Rust.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenGateDto {
    /// Identifiant d'écran (`missions`, `expired`, `nouvelAudit`, `suivi`, `rapport`).
    pub screen: String,
    /// Autorisation d'afficher l'écran.
    pub allowed: bool,
    /// Code stable du motif de refus.
    pub reason_code: Option<String>,
    /// Texte français du motif.
    pub reason_text: Option<String>,
}

/// Entrées pures des gates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GateInputs {
    /// Temps courant qualifié ou non.
    pub now_utc_s: u64,
    /// Indique si le temps est qualifié.
    pub time_available: bool,
    /// L'audit précédent est clôturé.
    pub previous_audit_closed: bool,
    /// La séquence suivante est disponible dans le registre.
    pub next_sequence_available: bool,
    /// Le rapport est validé par le dirigeant.
    pub report_validated: bool,
    /// Le lecteur U11 est disponible.
    pub u11_available: bool,
}

/// Calcule les gates des écrans de licence et de suivi.
#[must_use]
pub fn screen_gates(license: Option<&LicenseRecord>, inputs: GateInputs) -> Vec<ScreenGateDto> {
    let state = license.map_or(LicenseState::Absent, |record| {
        record.state_at(inputs.now_utc_s, inputs.time_available)
    });
    vec![
        gate("missions", true, None, None),
        if matches!(state, LicenseState::Expired | LicenseState::TimeUnavailable) {
            gate("expired", true, None, None)
        } else {
            gate(
                "expired",
                false,
                Some("LICENSE_NOT_EXPIRED"),
                Some("La licence n'est pas expirée."),
            )
        },
        match license {
            Some(_) => gate("suivi", true, None, None),
            None => gate(
                "suivi",
                false,
                Some("LICENSE_ABSENT"),
                Some("Aucune licence enregistrée."),
            ),
        },
        match state {
            LicenseState::Absent => gate(
                "nouvelAudit",
                false,
                Some("LICENSE_ABSENT"),
                Some("Aucune licence enregistrée."),
            ),
            LicenseState::TimeUnavailable => gate(
                "nouvelAudit",
                false,
                Some("LICENSE_TIME_UNAVAILABLE"),
                Some("Temps non qualifié : aucun nouvel audit."),
            ),
            LicenseState::Expired => gate(
                "nouvelAudit",
                false,
                Some("LICENSE_EXPIRED"),
                Some("Licence expirée : aucun nouvel audit."),
            ),
            LicenseState::Grace => gate(
                "nouvelAudit",
                false,
                Some("LICENSE_GRACE_CLOSE_ONLY"),
                Some("Grâce limitée à la clôture de l'audit en cours."),
            ),
            LicenseState::Active if !inputs.previous_audit_closed => gate(
                "nouvelAudit",
                false,
                Some("PREVIOUS_AUDIT_OPEN"),
                Some("L'audit précédent doit être clôturé."),
            ),
            LicenseState::Active if !inputs.next_sequence_available => gate(
                "nouvelAudit",
                false,
                Some("SEQUENCE_UNAVAILABLE"),
                Some("La séquence d'audit suivante n'est pas disponible."),
            ),
            LicenseState::Active => gate("nouvelAudit", true, None, None),
        },
        if !inputs.report_validated {
            gate(
                "rapport",
                false,
                Some("REPORT_NOT_VALIDATED"),
                Some("Le rapport n'est pas validé par le dirigeant."),
            )
        } else if !inputs.u11_available {
            gate(
                "rapport",
                false,
                Some("U11_UNAVAILABLE"),
                Some("Le lecteur U11 n'est pas disponible."),
            )
        } else {
            gate("rapport", true, None, None)
        },
    ]
}

fn gate(
    screen: &str,
    allowed: bool,
    reason_code: Option<&str>,
    reason_text: Option<&str>,
) -> ScreenGateDto {
    ScreenGateDto {
        screen: screen.to_owned(),
        allowed,
        reason_code: reason_code.map(str::to_owned),
        reason_text: reason_text.map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: u64 = 1_765_000_000;

    fn record() -> LicenseRecord {
        LicenseRecord::start("LIC-001", "AUDIT-001", START).expect("license")
    }

    fn inputs(now: u64) -> GateInputs {
        GateInputs {
            now_utc_s: now,
            time_available: true,
            previous_audit_closed: true,
            next_sequence_available: true,
            report_validated: true,
            u11_available: true,
        }
    }

    fn gate_for(gates: &[ScreenGateDto], screen: &str) -> ScreenGateDto {
        gates
            .iter()
            .find(|gate| gate.screen == screen)
            .cloned()
            .expect("gate")
    }

    #[test]
    fn license_start_sets_exact_boundaries() {
        let license = record();
        assert_eq!(license.expires_at_utc_s, START + 365 * DAY_SECONDS);
        assert_eq!(
            license.grace_expires_at_utc_s,
            START + (365 + 15) * DAY_SECONDS
        );
        assert_eq!(license.status, LicenseState::Active);
        assert_eq!(license.anchor_counter, 0);
        license.validate().expect("valid");
    }

    #[test]
    fn license_state_boundaries_are_exact() {
        let license = record();
        assert_eq!(
            license.state_at(license.expires_at_utc_s - 1, true),
            LicenseState::Active
        );
        assert_eq!(
            license.state_at(license.expires_at_utc_s, true),
            LicenseState::Grace
        );
        assert_eq!(
            license.state_at(license.grace_expires_at_utc_s - 1, true),
            LicenseState::Grace
        );
        assert_eq!(
            license.state_at(license.grace_expires_at_utc_s, true),
            LicenseState::Expired
        );
    }

    #[test]
    fn license_refuses_unqualified_time_and_rollback() {
        let license = record();
        assert_eq!(
            license.state_at(START + 1, false),
            LicenseState::TimeUnavailable
        );
        assert_eq!(
            license.state_at(START - 1, true),
            LicenseState::TimeUnavailable
        );
    }

    #[test]
    fn license_observe_updates_anchor_and_refuses_rollback() {
        let mut license = record();
        assert_eq!(
            license.observe(START + 10, true).expect("observe"),
            LicenseState::Active
        );
        assert_eq!(license.anchor_counter, 1);
        assert_eq!(
            license.observe(START + 5, true),
            Err(LicenseError::Rollback)
        );
        assert_eq!(
            license.observe(START + 11, false),
            Err(LicenseError::TimeUnavailable)
        );
    }

    #[test]
    fn license_days_remaining_rounds_up() {
        let license = record();
        assert_eq!(license.days_remaining(START), 365);
        assert_eq!(license.days_remaining(license.expires_at_utc_s - 1), 1);
        assert_eq!(license.days_remaining(license.expires_at_utc_s), 0);
    }

    #[test]
    fn gate_new_audit_requires_active_closed_and_sequence() {
        let license = record();
        let gates = screen_gates(Some(&license), inputs(START));
        assert!(gate_for(&gates, "nouvelAudit").allowed);

        let mut blocked = inputs(START);
        blocked.previous_audit_closed = false;
        let gates = screen_gates(Some(&license), blocked);
        assert_eq!(
            gate_for(&gates, "nouvelAudit").reason_code.as_deref(),
            Some("PREVIOUS_AUDIT_OPEN")
        );

        let mut blocked = inputs(START);
        blocked.next_sequence_available = false;
        let gates = screen_gates(Some(&license), blocked);
        assert_eq!(
            gate_for(&gates, "nouvelAudit").reason_code.as_deref(),
            Some("SEQUENCE_UNAVAILABLE")
        );
    }

    #[test]
    fn gate_grace_never_opens_a_new_audit() {
        let license = record();
        let gates = screen_gates(Some(&license), inputs(license.expires_at_utc_s));
        let new_audit = gate_for(&gates, "nouvelAudit");
        assert!(!new_audit.allowed);
        assert_eq!(
            new_audit.reason_code.as_deref(),
            Some("LICENSE_GRACE_CLOSE_ONLY")
        );
        assert!(gate_for(&gates, "suivi").allowed);
        assert!(!gate_for(&gates, "expired").allowed);
    }

    #[test]
    fn gate_expired_allows_expired_screen_and_keeps_report() {
        let license = record();
        let gates = screen_gates(Some(&license), inputs(license.grace_expires_at_utc_s));
        assert!(gate_for(&gates, "expired").allowed);
        assert_eq!(
            gate_for(&gates, "nouvelAudit").reason_code.as_deref(),
            Some("LICENSE_EXPIRED")
        );
        assert!(gate_for(&gates, "rapport").allowed);
    }

    #[test]
    fn gate_time_unavailable_blocks_new_audit() {
        let license = record();
        let mut blocked = inputs(START);
        blocked.time_available = false;
        let gates = screen_gates(Some(&license), blocked);
        assert_eq!(
            gate_for(&gates, "nouvelAudit").reason_code.as_deref(),
            Some("LICENSE_TIME_UNAVAILABLE")
        );
        assert!(gate_for(&gates, "expired").allowed);
    }

    #[test]
    fn gate_report_requires_validation_and_u11() {
        let license = record();
        let mut blocked = inputs(START);
        blocked.report_validated = false;
        let gates = screen_gates(Some(&license), blocked);
        assert_eq!(
            gate_for(&gates, "rapport").reason_code.as_deref(),
            Some("REPORT_NOT_VALIDATED")
        );

        let mut blocked = inputs(START);
        blocked.u11_available = false;
        let gates = screen_gates(Some(&license), blocked);
        assert_eq!(
            gate_for(&gates, "rapport").reason_code.as_deref(),
            Some("U11_UNAVAILABLE")
        );
    }

    #[test]
    fn gate_absent_license_blocks_suivi_and_new_audit() {
        let gates = screen_gates(None, inputs(START));
        assert_eq!(
            gate_for(&gates, "suivi").reason_code.as_deref(),
            Some("LICENSE_ABSENT")
        );
        assert_eq!(
            gate_for(&gates, "nouvelAudit").reason_code.as_deref(),
            Some("LICENSE_ABSENT")
        );
        assert!(gate_for(&gates, "missions").allowed);
    }

    #[test]
    fn license_validate_rejects_tampered_bounds() {
        let mut license = record();
        license.expires_at_utc_s += 1;
        assert_eq!(license.validate(), Err(LicenseError::InvalidRecord));
    }

    fn temp_root(label: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "aak-license-{label}-{}-{nanos}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("root");
        root
    }

    #[test]
    fn license_store_round_trip() {
        let root = temp_root("round-trip");
        assert_eq!(load(&root), Ok(None));
        let record = record();
        save(&root, &record).expect("save");
        assert_eq!(load(&root), Ok(Some(record)));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn license_store_rejects_tampered_json() {
        let root = temp_root("tampered");
        let path = license_path(&root);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        std::fs::write(&path, b"{ not json").expect("write");
        assert_eq!(load(&root), Err(LicenseError::InvalidRecord));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn license_production_requires_k_mac() {
        let record = record();
        let key = [0x42; 32];
        assert_eq!(
            record.validate_for(true, Some(&key)),
            Err(LicenseError::UnverifiedProtection)
        );
        let mut protected = record.clone();
        protected.protection = LICENSE_PROTECTION_K_MAC.to_owned();
        protected.mac = Some(aak_ports::hex_encode(
            &protected.compute_mac(&key).expect("mac"),
        ));
        protected.validate_for(true, Some(&key)).expect("protected");
        assert_eq!(
            protected.validate_for(true, Some(&[0x43; 32])),
            Err(LicenseError::InvalidRecord)
        );
        assert_eq!(
            protected.validate_for(true, None),
            Err(LicenseError::UnverifiedProtection)
        );
    }

    #[test]
    fn license_k_mac_detects_tampering() {
        let record = record();
        let key = [0x42; 32];
        let mut protected = record;
        protected.protection = LICENSE_PROTECTION_K_MAC.to_owned();
        protected.mac = Some(aak_ports::hex_encode(
            &protected.compute_mac(&key).expect("mac"),
        ));
        let mut tampered = protected.clone();
        tampered.anchor_counter += 1;
        assert_eq!(
            tampered.validate_for(false, Some(&key)),
            Err(LicenseError::InvalidRecord)
        );
        let mut tampered = protected;
        tampered.last_verified_at_utc_s += 1;
        assert_eq!(
            tampered.validate_for(false, Some(&key)),
            Err(LicenseError::InvalidRecord)
        );
    }

    #[test]
    fn license_load_for_rejects_unprotected_in_production() {
        let root = temp_root("production-protection");
        let key = [0x42; 32];
        let record = record();
        save(&root, &record).expect("save");
        assert_eq!(
            load_for(&root, true, Some(&key)),
            Err(LicenseError::UnverifiedProtection)
        );
        assert!(load_for(&root, false, None).expect("test").is_some());
        save_for(&root, &record, true, Some(&key)).expect("protected save");
        assert!(load_for(&root, true, Some(&key))
            .expect("production")
            .is_some());
        assert_eq!(
            load_for(&root, true, Some(&[0x43; 32])),
            Err(LicenseError::InvalidRecord)
        );
        assert_eq!(
            load_for(&root, true, None),
            Err(LicenseError::UnverifiedProtection)
        );
        assert!(load_for(&root, false, Some(&key))
            .expect("test verifies mac")
            .is_some());
        let _ = std::fs::remove_dir_all(root);
    }
}
