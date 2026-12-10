//! `AAK-ORDER-V2` — commande B1 avec profil entreprise.
//!
//! Le site ne fournit ni `audit_id` ni `key_a_id` : la clé les génère et les lie localement.
//! Ce module ne fait aucune I/O et ne déchiffre rien : il valide le JSON déjà déchiffré par
//! le chemin B1 (`commande.age` + `order-identity.age`).
//!
//! Règles : taille maximale 64 Kio, JSON valide, schéma exact, aucun champ inconnu, tous les
//! champs obligatoires présents, refus en entier. Aucune donnée de paiement, facturation ou
//! livraison n'est acceptée.

use serde::{Deserialize, Serialize};

/// Taille maximale du JSON déchiffré.
pub const MAX_ORDER_V2_BYTES: usize = 64 * 1024;
/// Schéma attendu.
pub const ORDER_V2_SCHEMA: &str = "AAK-ORDER-V2";
/// Durée de licence imposée pour la V1.
pub const ORDER_V2_LICENSE_DAYS: u16 = 365;

/// Code d'erreur stable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderV2ErrorCode {
    /// Fichier trop volumineux.
    TooLarge,
    /// JSON invalide.
    InvalidJson,
    /// Champ inconnu.
    UnknownField,
    /// Schéma différent de `AAK-ORDER-V2`.
    InvalidSchema,
    /// Champ obligatoire absent, vide ou hors bornes.
    InvalidField,
    /// SIRET invalide (format, Luhn ou exception La Poste).
    InvalidSiret,
    /// Envelope ID invalide.
    InvalidEnvelope,
    /// Date RFC 3339 UTC invalide.
    InvalidDate,
    /// Adresse e-mail invalide.
    InvalidEmail,
    /// Téléphone non E.164.
    InvalidPhone,
    /// Fonction ou `roleOther` incohérent.
    InvalidRole,
    /// Sites absents ou hors bornes.
    InvalidSites,
    /// Durée de licence différente de 365 jours.
    InvalidLicenseDays,
}

impl OrderV2ErrorCode {
    /// Libellé stable.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TooLarge => "ORDER_V2_TOO_LARGE",
            Self::InvalidJson => "ORDER_V2_INVALID_JSON",
            Self::UnknownField => "ORDER_V2_UNKNOWN_FIELD",
            Self::InvalidSchema => "ORDER_V2_INVALID_SCHEMA",
            Self::InvalidField => "ORDER_V2_INVALID_FIELD",
            Self::InvalidSiret => "ORDER_V2_INVALID_SIRET",
            Self::InvalidEnvelope => "ORDER_V2_INVALID_ENVELOPE",
            Self::InvalidDate => "ORDER_V2_INVALID_DATE",
            Self::InvalidEmail => "ORDER_V2_INVALID_EMAIL",
            Self::InvalidPhone => "ORDER_V2_INVALID_PHONE",
            Self::InvalidRole => "ORDER_V2_INVALID_ROLE",
            Self::InvalidSites => "ORDER_V2_INVALID_SITES",
            Self::InvalidLicenseDays => "ORDER_V2_INVALID_LICENSE_DAYS",
        }
    }
}

/// Erreur de validation, avec le champ fautif quand il est connu.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OrderV2Error {
    /// Code stable.
    pub code: OrderV2ErrorCode,
    /// Champ fautif (`company.siret`, etc.), si applicable.
    pub field: Option<&'static str>,
    /// Détail non secret destiné au diagnostic.
    pub detail: String,
}

impl OrderV2Error {
    fn new(code: OrderV2ErrorCode, field: Option<&'static str>, detail: impl Into<String>) -> Self {
        Self {
            code,
            field,
            detail: detail.into(),
        }
    }

    /// Libellé stable de l'erreur.
    #[must_use]
    pub fn label(&self) -> &'static str {
        self.code.label()
    }
}

/// Bloc commande.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OrderBlock {
    /// Référence de commande.
    pub reference: String,
    /// Envelope ID attendu, issu de DocuSign.
    pub envelope_id_expected: String,
    /// Date de signature du contrat.
    pub contract_signed_at: String,
    /// Version des conditions générales.
    pub terms_version: String,
    /// Date d'acceptation des conditions générales.
    pub terms_accepted_at: String,
}

/// Bloc entreprise.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CompanyBlock {
    /// Raison sociale.
    pub legal_name: String,
    /// SIRET du siège (14 chiffres, espaces tolérés).
    pub siret: String,
    /// Secteur d'activité.
    pub sector: String,
}

/// Fonction du dirigeant.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DirectorRole {
    /// Gérant.
    Gerant,
    /// Président.
    President,
    /// Directeur général.
    DirecteurGeneral,
    /// Autre fonction, précisée dans `roleOther`.
    Autre,
}

/// Bloc dirigeant.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DirectorBlock {
    /// Prénom.
    pub first_name: String,
    /// Nom.
    pub last_name: String,
    /// Fonction.
    pub role: DirectorRole,
    /// Précision si `role` vaut `AUTRE`.
    pub role_other: Option<String>,
    /// Adresse e-mail.
    pub email: String,
    /// Téléphone au format E.164, facultatif.
    pub phone: Option<String>,
}

/// Un site déclaré.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SiteBlock {
    /// Nom du site.
    pub name: String,
    /// Ville du site.
    pub city: String,
}

/// Bloc organisation.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OrganisationBlock {
    /// Nombre de salariés, tous sites confondus.
    pub employees: u16,
    /// Sites déclarés, le premier étant le siège.
    pub sites: Vec<SiteBlock>,
}

/// Qui gère l'informatique.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ItManagement {
    /// Interne.
    Interne,
    /// Prestataire externe.
    Prestataire,
    /// Les deux.
    Mixte,
    /// Personne en particulier.
    Aucune,
}

/// Bloc informatique.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItBlock {
    /// Estimation du nombre de postes, ou `null` si inconnu.
    pub estimated_workstations: Option<u16>,
    /// Gestion de l'informatique.
    pub management: ItManagement,
}

/// Niveau de risque perçu.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PerceivedRiskLevel {
    /// Faible.
    Faible,
    /// Modéré.
    Modere,
    /// Élevé.
    Eleve,
    /// Très élevé.
    TresEleve,
    /// Je ne sais pas l'évaluer.
    NeSaitPas,
}

/// Bloc ressenti face au risque.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PerceivedRiskBlock {
    /// Niveau choisi.
    pub level: PerceivedRiskLevel,
    /// Précision facultative.
    pub note: Option<String>,
}

/// Bloc offre.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OfferBlock {
    /// Produit commandé.
    pub product: String,
    /// Durée de licence en jours.
    pub license_days: u16,
}

/// Commande `AAK-ORDER-V2` déchiffrée et validée.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OrderV2 {
    /// Schéma, exactement `AAK-ORDER-V2`.
    pub schema: String,
    /// Date de préparation du fichier.
    pub prepared_at: String,
    /// Bloc commande.
    pub order: OrderBlock,
    /// Bloc entreprise.
    pub company: CompanyBlock,
    /// Bloc dirigeant.
    pub director: DirectorBlock,
    /// Bloc organisation.
    pub organisation: OrganisationBlock,
    /// Bloc informatique.
    pub it: ItBlock,
    /// Description de l'activité.
    pub activity: String,
    /// Ressenti face au risque.
    pub perceived_risk: PerceivedRiskBlock,
    /// Offre.
    pub offer: OfferBlock,
}

impl OrderV2 {
    /// Décode et valide une commande V2.
    ///
    /// # Errors
    /// Retourne [`OrderV2Error`] si le fichier dépasse 64 Kio, si le JSON est invalide, si un
    /// champ est inconnu, si le schéma n'est pas `AAK-ORDER-V2` ou si un champ est invalide.
    pub fn parse(bytes: &[u8]) -> Result<Self, OrderV2Error> {
        if bytes.len() > MAX_ORDER_V2_BYTES {
            return Err(OrderV2Error::new(
                OrderV2ErrorCode::TooLarge,
                None,
                "Commande V2 supérieure à 64 Kio.",
            ));
        }
        let order: Self = serde_json::from_slice(bytes).map_err(|error| {
            let detail = error.to_string();
            let code = if detail.contains("unknown field") {
                OrderV2ErrorCode::UnknownField
            } else {
                OrderV2ErrorCode::InvalidJson
            };
            let message = if code == OrderV2ErrorCode::UnknownField {
                detail
            } else {
                "JSON invalide.".to_owned()
            };
            OrderV2Error::new(code, None, message)
        })?;
        order.validate()?;
        Ok(order)
    }

    /// Valide tous les champs après désérialisation.
    ///
    /// # Errors
    /// Retourne la première [`OrderV2Error`] rencontrée.
    pub fn validate(&self) -> Result<(), OrderV2Error> {
        if self.schema != ORDER_V2_SCHEMA {
            return Err(OrderV2Error::new(
                OrderV2ErrorCode::InvalidSchema,
                Some("schema"),
                "Schéma différent de AAK-ORDER-V2.",
            ));
        }
        require_date(&self.prepared_at, "preparedAt")?;
        require_token(&self.order.reference, "order.reference", 64)?;
        require_envelope(&self.order.envelope_id_expected)?;
        require_date(&self.order.contract_signed_at, "order.contractSignedAt")?;
        require_token(&self.order.terms_version, "order.termsVersion", 64)?;
        require_date(&self.order.terms_accepted_at, "order.termsAcceptedAt")?;
        require_text(&self.company.legal_name, "company.legalName", 2, 120)?;
        require_siret(&self.company.siret)?;
        require_text(&self.company.sector, "company.sector", 2, 80)?;
        require_text(&self.director.first_name, "director.firstName", 1, 60)?;
        require_text(&self.director.last_name, "director.lastName", 1, 60)?;
        match (self.director.role, self.director.role_other.as_deref()) {
            (DirectorRole::Autre, Some(other)) => {
                require_text(other, "director.roleOther", 2, 60)?;
            }
            (DirectorRole::Autre, None) => {
                return Err(OrderV2Error::new(
                    OrderV2ErrorCode::InvalidRole,
                    Some("director.roleOther"),
                    "roleOther est obligatoire quand role vaut AUTRE.",
                ));
            }
            (_, Some(_)) => {
                return Err(OrderV2Error::new(
                    OrderV2ErrorCode::InvalidRole,
                    Some("director.roleOther"),
                    "roleOther doit être null quand role n'est pas AUTRE.",
                ));
            }
            (_, None) => {}
        }
        require_email(&self.director.email)?;
        if let Some(phone) = self.director.phone.as_deref() {
            require_phone(phone)?;
        }
        if self.organisation.employees > 9_999 {
            return Err(OrderV2Error::new(
                OrderV2ErrorCode::InvalidField,
                Some("organisation.employees"),
                "Le nombre de salariés doit être compris entre 0 et 9 999.",
            ));
        }
        require_sites(&self.organisation.sites)?;
        if let Some(count) = self.it.estimated_workstations {
            if !(1..=999).contains(&count) {
                return Err(OrderV2Error::new(
                    OrderV2ErrorCode::InvalidField,
                    Some("it.estimatedWorkstations"),
                    "Le nombre de postes doit être compris entre 1 et 999, ou null.",
                ));
            }
        }
        require_text(&self.activity, "activity", 20, 600)?;
        if let Some(note) = self.perceived_risk.note.as_deref() {
            if note.chars().count() > 300 || note.chars().any(char::is_control) {
                return Err(OrderV2Error::new(
                    OrderV2ErrorCode::InvalidField,
                    Some("perceivedRisk.note"),
                    "La précision du ressenti ne doit pas dépasser 300 caractères ni contenir de caractère de contrôle.",
                ));
            }
        }
        require_token(&self.offer.product, "offer.product", 64)?;
        if self.offer.license_days != ORDER_V2_LICENSE_DAYS {
            return Err(OrderV2Error::new(
                OrderV2ErrorCode::InvalidLicenseDays,
                Some("offer.licenseDays"),
                "La V1 exige exactement 365 jours de licence.",
            ));
        }
        Ok(())
    }

    /// Compare l'Envelope ID attendu à une saisie, avec la normalisation AAK.
    #[must_use]
    pub fn envelope_matches(&self, supplied: &str) -> bool {
        aak_core::compare_envelope_id(&self.order.envelope_id_expected, supplied)
            == aak_core::EnvelopeComparison::Match
    }

    /// Digest SHA-256 des octets exacts de la commande déchiffrée.
    #[must_use]
    pub fn digest(bytes: &[u8]) -> [u8; 32] {
        aak_ports::sha256_digest(bytes)
    }
}

fn require_text(
    value: &str,
    field: &'static str,
    min: usize,
    max: usize,
) -> Result<(), OrderV2Error> {
    let length = value.chars().count();
    if length < min || length > max {
        return Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidField,
            Some(field),
            format!("Longueur attendue entre {min} et {max} caractères."),
        ));
    }
    if value.chars().any(char::is_control) {
        return Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidField,
            Some(field),
            "Caractère de contrôle interdit.",
        ));
    }
    Ok(())
}

fn require_token(value: &str, field: &'static str, max: usize) -> Result<(), OrderV2Error> {
    if value.is_empty() || value.len() > max {
        return Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidField,
            Some(field),
            format!("Token attendu entre 1 et {max} caractères ASCII."),
        ));
    }
    if !value
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "-_.:/".contains(character))
    {
        return Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidField,
            Some(field),
            "Caractères autorisés : ASCII alphanumérique et - _ . : /.",
        ));
    }
    Ok(())
}

fn require_date(value: &str, field: &'static str) -> Result<(), OrderV2Error> {
    if is_rfc3339_utc(value) {
        Ok(())
    } else {
        Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidDate,
            Some(field),
            "Date RFC 3339 UTC attendue (YYYY-MM-DDTHH:MM:SSZ).",
        ))
    }
}

fn require_envelope(value: &str) -> Result<(), OrderV2Error> {
    let normalized = value.trim_matches(' ').to_ascii_lowercase();
    if normalized.is_empty() || normalized.len() > 128 {
        return Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidEnvelope,
            Some("order.envelopeIdExpected"),
            "Envelope ID attendu non vide et borné à 128 caractères.",
        ));
    }
    if !normalized
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
    {
        return Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidEnvelope,
            Some("order.envelopeIdExpected"),
            "Envelope ID : ASCII alphanumérique, - ou _ uniquement.",
        ));
    }
    Ok(())
}

fn require_siret(value: &str) -> Result<(), OrderV2Error> {
    let digits: Vec<u8> = value
        .chars()
        .filter(|character| *character != ' ')
        .map(|character| {
            if character.is_ascii_digit() {
                Ok(character as u8 - b'0')
            } else {
                Err(())
            }
        })
        .collect::<Result<_, _>>()
        .map_err(|()| {
            OrderV2Error::new(
                OrderV2ErrorCode::InvalidSiret,
                Some("company.siret"),
                "Le SIRET doit contenir 14 chiffres (espaces tolérés).",
            )
        })?;
    if digits.len() != 14 {
        return Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidSiret,
            Some("company.siret"),
            "Le SIRET doit contenir 14 chiffres.",
        ));
    }
    if luhn_valid(&digits) || la_poste_valid(&digits) {
        Ok(())
    } else {
        Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidSiret,
            Some("company.siret"),
            "Clé de Luhn invalide (exception La Poste incluse).",
        ))
    }
}

fn luhn_valid(digits: &[u8]) -> bool {
    let mut sum = 0u32;
    let mut double = false;
    for &digit in digits.iter().rev() {
        let mut value = u32::from(digit);
        if double {
            value *= 2;
            if value > 9 {
                value -= 9;
            }
        }
        sum += value;
        double = !double;
    }
    sum.is_multiple_of(10)
}

/// Exception La Poste : SIREN `356000000` et somme des chiffres multiple de 5.
fn la_poste_valid(digits: &[u8]) -> bool {
    const LA_POSTE_SIREN: [u8; 9] = [3, 5, 6, 0, 0, 0, 0, 0, 0];
    digits.starts_with(&LA_POSTE_SIREN[..])
        && digits
            .iter()
            .map(|digit| u32::from(*digit))
            .sum::<u32>()
            .is_multiple_of(5)
}

fn require_email(value: &str) -> Result<(), OrderV2Error> {
    let length = value.chars().count();
    let parts: Vec<&str> = value.split('@').collect();
    let valid = length <= 254
        && parts.len() == 2
        && !parts[0].is_empty()
        && !parts[1].is_empty()
        && parts[1].contains('.')
        && !parts[1].starts_with('.')
        && !parts[1].ends_with('.')
        && !value.chars().any(char::is_whitespace)
        && !value.chars().any(char::is_control)
        && !value.contains("..");
    if valid {
        Ok(())
    } else {
        Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidEmail,
            Some("director.email"),
            "Adresse e-mail invalide.",
        ))
    }
}

fn require_phone(value: &str) -> Result<(), OrderV2Error> {
    let digits = value.strip_prefix('+').unwrap_or("");
    let valid = value.starts_with('+')
        && (8..=15).contains(&digits.len())
        && digits.chars().all(|character| character.is_ascii_digit());
    if valid {
        Ok(())
    } else {
        Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidPhone,
            Some("director.phone"),
            "Téléphone E.164 attendu (+ suivi de 8 à 15 chiffres).",
        ))
    }
}

fn require_sites(sites: &[SiteBlock]) -> Result<(), OrderV2Error> {
    if sites.is_empty() || sites.len() > 10 {
        return Err(OrderV2Error::new(
            OrderV2ErrorCode::InvalidSites,
            Some("organisation.sites"),
            "1 à 10 sites sont requis.",
        ));
    }
    for site in sites {
        require_text(&site.name, "organisation.sites[].name", 2, 40)?;
        require_text(&site.city, "organisation.sites[].city", 2, 60)?;
    }
    Ok(())
}

/// Valide strictement `YYYY-MM-DDTHH:MM:SSZ`.
fn is_rfc3339_utc(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return false;
    }
    let year = parse_digits(&bytes[0..4]);
    let month = parse_digits(&bytes[5..7]);
    let day = parse_digits(&bytes[8..10]);
    let hour = parse_digits(&bytes[11..13]);
    let minute = parse_digits(&bytes[14..16]);
    let second = parse_digits(&bytes[17..19]);
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute), Some(second)) =
        (year, month, day, hour, minute, second)
    else {
        return false;
    };
    if !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 59 {
        return false;
    }
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => return false,
    };
    (1..=max_day).contains(&day)
}

fn parse_digits(bytes: &[u8]) -> Option<u32> {
    let mut value = 0u32;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + u32::from(byte - b'0');
    }
    Some(value)
}

fn is_leap_year(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// Un site dans le profil entreprise.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteProfile {
    /// Nom du site.
    pub name: String,
    /// Ville du site.
    pub city: String,
}

/// Profil entreprise exposé à l'interface, sans secret.
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanyProfile {
    /// Raison sociale.
    pub legal_name: String,
    /// SIRET du siège.
    pub siret: String,
    /// Secteur d'activité.
    pub sector: String,
    /// Prénom du dirigeant.
    pub director_first_name: String,
    /// Nom du dirigeant.
    pub director_last_name: String,
    /// Fonction (`GERANT`, `PRESIDENT`, `DIRECTEUR_GENERAL`, `AUTRE`).
    pub director_role: String,
    /// Précision de fonction.
    pub director_role_other: Option<String>,
    /// Adresse e-mail du dirigeant.
    pub director_email: String,
    /// Téléphone du dirigeant.
    pub director_phone: Option<String>,
    /// Nombre de salariés.
    pub employees: u16,
    /// Sites déclarés.
    pub sites: Vec<SiteProfile>,
    /// Estimation du nombre de postes.
    pub estimated_workstations: Option<u16>,
    /// Gestion informatique (`INTERNE`, `PRESTATAIRE`, `MIXTE`, `AUCUNE`).
    pub management: String,
    /// Description de l'activité.
    pub activity: String,
    /// Ressenti face au risque.
    pub perceived_risk_level: String,
    /// Précision du ressenti.
    pub perceived_risk_note: Option<String>,
    /// Référence de commande.
    pub order_reference: String,
    /// Date de signature du contrat.
    pub contract_signed_at: String,
    /// Version des conditions générales.
    pub terms_version: String,
    /// Date d'acceptation des conditions générales.
    pub terms_accepted_at: String,
    /// Produit commandé.
    pub product: String,
    /// Durée de licence en jours.
    pub license_days: u16,
}

impl CompanyProfile {
    /// Construit le profil d'affichage à partir d'une commande V2 validée.
    #[must_use]
    pub fn from_order(order: &OrderV2) -> Self {
        Self {
            legal_name: order.company.legal_name.clone(),
            siret: order.company.siret.clone(),
            sector: order.company.sector.clone(),
            director_first_name: order.director.first_name.clone(),
            director_last_name: order.director.last_name.clone(),
            director_role: role_label(order.director.role).to_owned(),
            director_role_other: order.director.role_other.clone(),
            director_email: order.director.email.clone(),
            director_phone: order.director.phone.clone(),
            employees: order.organisation.employees,
            sites: order
                .organisation
                .sites
                .iter()
                .map(|site| SiteProfile {
                    name: site.name.clone(),
                    city: site.city.clone(),
                })
                .collect(),
            estimated_workstations: order.it.estimated_workstations,
            management: management_label(order.it.management).to_owned(),
            activity: order.activity.clone(),
            perceived_risk_level: risk_label(order.perceived_risk.level).to_owned(),
            perceived_risk_note: order.perceived_risk.note.clone(),
            order_reference: order.order.reference.clone(),
            contract_signed_at: order.order.contract_signed_at.clone(),
            terms_version: order.order.terms_version.clone(),
            terms_accepted_at: order.order.terms_accepted_at.clone(),
            product: order.offer.product.clone(),
            license_days: order.offer.license_days,
        }
    }
}

fn role_label(role: DirectorRole) -> &'static str {
    match role {
        DirectorRole::Gerant => "GERANT",
        DirectorRole::President => "PRESIDENT",
        DirectorRole::DirecteurGeneral => "DIRECTEUR_GENERAL",
        DirectorRole::Autre => "AUTRE",
    }
}

fn management_label(management: ItManagement) -> &'static str {
    match management {
        ItManagement::Interne => "INTERNE",
        ItManagement::Prestataire => "PRESTATAIRE",
        ItManagement::Mixte => "MIXTE",
        ItManagement::Aucune => "AUCUNE",
    }
}

fn risk_label(level: PerceivedRiskLevel) -> &'static str {
    match level {
        PerceivedRiskLevel::Faible => "FAIBLE",
        PerceivedRiskLevel::Modere => "MODERE",
        PerceivedRiskLevel::Eleve => "ELEVE",
        PerceivedRiskLevel::TresEleve => "TRES_ELEVE",
        PerceivedRiskLevel::NeSaitPas => "NE_SAIT_PAS",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> serde_json::Value {
        serde_json::json!({
            "schema": "AAK-ORDER-V2",
            "preparedAt": "2026-12-10T10:00:00Z",
            "order": {
                "reference": "CMD-2026-001",
                "envelopeIdExpected": "ABC123",
                "contractSignedAt": "2026-12-09T15:00:00Z",
                "termsVersion": "2026-12",
                "termsAcceptedAt": "2026-12-09T15:00:00Z"
            },
            "company": {
                "legalName": "Exemple SAS",
                "siret": "73282932000074",
                "sector": "Industrie"
            },
            "director": {
                "firstName": "Camille",
                "lastName": "Martin",
                "role": "GERANT",
                "roleOther": null,
                "email": "camille@example.fr",
                "phone": "+33612345678"
            },
            "organisation": {
                "employees": 24,
                "sites": [{ "name": "Siège", "city": "Lyon" }]
            },
            "it": {
                "estimatedWorkstations": 18,
                "management": "MIXTE"
            },
            "activity": "Atelier de fabrication et de pose de menuiseries sur mesure.",
            "perceivedRisk": {
                "level": "MODERE",
                "note": "Vigilance sur les accès distants"
            },
            "offer": {
                "product": "CLE-V1",
                "licenseDays": 365
            }
        })
    }

    fn parse_value(value: &serde_json::Value) -> Result<OrderV2, OrderV2Error> {
        OrderV2::parse(serde_json::to_vec(value).expect("json").as_slice())
    }

    #[test]
    fn order_v2_accepts_valid_sample() {
        let order = parse_value(&sample()).expect("valid");
        assert_eq!(order.company.siret, "73282932000074");
        assert!(order.envelope_matches(" abc123 "));
        assert!(!order.envelope_matches("other"));
    }

    #[test]
    fn order_v2_company_profile_maps_fields() {
        let order = parse_value(&sample()).expect("valid");
        let profile = CompanyProfile::from_order(&order);
        assert_eq!(profile.legal_name, "Exemple SAS");
        assert_eq!(profile.director_first_name, "Camille");
        assert_eq!(profile.director_role, "GERANT");
        assert_eq!(profile.management, "MIXTE");
        assert_eq!(profile.perceived_risk_level, "MODERE");
        assert_eq!(profile.sites.len(), 1);
        assert_eq!(profile.order_reference, "CMD-2026-001");
    }

    #[test]
    fn order_v2_rejects_v1_schema() {
        let mut value = sample();
        value["schema"] = serde_json::json!("AAK-ORDER-V1");
        let error = parse_value(&value).expect_err("v1 refused");
        assert_eq!(error.code, OrderV2ErrorCode::InvalidSchema);
    }

    #[test]
    fn order_v2_rejects_unknown_field() {
        let mut value = sample();
        value["payment"] = serde_json::json!({ "card": "4111" });
        let error = parse_value(&value).expect_err("unknown field");
        assert_eq!(error.code, OrderV2ErrorCode::UnknownField);
    }

    #[test]
    fn order_v2_rejects_invalid_siret() {
        let mut value = sample();
        value["company"]["siret"] = serde_json::json!("12345678900012");
        let error = parse_value(&value).expect_err("bad luhn");
        assert_eq!(error.code, OrderV2ErrorCode::InvalidSiret);
    }

    #[test]
    fn order_v2_accepts_la_poste_exception() {
        let mut value = sample();
        value["company"]["siret"] = serde_json::json!("35600000000001");
        parse_value(&value).expect("la poste");
    }

    #[test]
    fn order_v2_rejects_role_other_without_value() {
        let mut value = sample();
        value["director"]["role"] = serde_json::json!("AUTRE");
        let error = parse_value(&value).expect_err("role other missing");
        assert_eq!(error.code, OrderV2ErrorCode::InvalidRole);
    }

    #[test]
    fn order_v2_rejects_sites_out_of_bounds() {
        let mut value = sample();
        value["organisation"]["sites"] = serde_json::json!([]);
        let error = parse_value(&value).expect_err("no site");
        assert_eq!(error.code, OrderV2ErrorCode::InvalidSites);
    }

    #[test]
    fn order_v2_rejects_wrong_license_days() {
        let mut value = sample();
        value["offer"]["licenseDays"] = serde_json::json!(364);
        let error = parse_value(&value).expect_err("bad days");
        assert_eq!(error.code, OrderV2ErrorCode::InvalidLicenseDays);
    }

    #[test]
    fn order_v2_rejects_bad_phone_and_email() {
        let mut value = sample();
        value["director"]["phone"] = serde_json::json!("06 12 34 56 78");
        let error = parse_value(&value).expect_err("bad phone");
        assert_eq!(error.code, OrderV2ErrorCode::InvalidPhone);

        let mut value = sample();
        value["director"]["email"] = serde_json::json!("not-an-email");
        let error = parse_value(&value).expect_err("bad email");
        assert_eq!(error.code, OrderV2ErrorCode::InvalidEmail);
    }

    #[test]
    fn order_v2_rejects_bad_date() {
        let mut value = sample();
        value["preparedAt"] = serde_json::json!("2026-02-30T10:00:00Z");
        let error = parse_value(&value).expect_err("bad date");
        assert_eq!(error.code, OrderV2ErrorCode::InvalidDate);
    }

    #[test]
    fn order_v2_rejects_oversized_file() {
        let bytes = vec![b' '; MAX_ORDER_V2_BYTES + 1];
        let error = OrderV2::parse(&bytes).expect_err("too large");
        assert_eq!(error.code, OrderV2ErrorCode::TooLarge);
    }

    #[test]
    fn order_v2_digest_is_stable() {
        let bytes = serde_json::to_vec(&sample()).expect("json");
        let first = OrderV2::digest(&bytes);
        let second = OrderV2::digest(&bytes);
        assert_eq!(first, second);
        assert_eq!(first.len(), 32);
    }
}
