//! Licence volume-level 365 j + 15 j et gates d'écran.
//!
//! Une licence par Clé A, pas par mission. Le temps qualifié (`K_time`) est requis pour
//! démarrer et pour ouvrir un nouvel audit ; un temps indisponible ou un recul bloque les
//! nouveaux audits sans inventer de succès. Ce module est pur : aucune I/O, aucun secret.

use serde::{Deserialize, Serialize};

/// Schéma de l'enregistrement de licence.
pub const LICENSE_SCHEMA: &str = "AAK-LICENSE-V1";
/// Durée de licence en jours.
pub const LICENSE_DAYS: u64 = 365;
/// Durée de grâce en jours.
pub const GRACE_DAYS: u64 = 15;
/// Secondes dans une journée.
pub const DAY_SECONDS: u64 = 86_400;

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
        Ok(())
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
}
