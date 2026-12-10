//! Order recap: B1 encrypted production path (`commande.age`) and legacy O2 clear/TEST
//! verification. B1 does not verify an Alliance signature or require an Alliance key.

use std::path::Path;

use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::Deserialize;

use aak_order_keygen::{decrypt_identity_with_password, decrypt_order_with_identity};

/// TEST order key pinned in the release profile.
const TEST_ORDER_KEY_HEX: &str = "1358e2ce6a33ec7e7198a5cbb2d423a9db6ade6c8535b2d22c0ace9b436f145d";
const TEST_ORDER_KEY_ID: &str = "test-order-2026-01";
const MAX_PAYLOAD_BYTES: u64 = 64 * 1024;
const MAX_SIGNATURE_BYTES: u64 = 4 * 1024;
const MAX_ENCRYPTED_ORDER_BYTES: u64 = 128 * 1024;
const MAX_IDENTITY_BYTES: u64 = 16 * 1024;

/// Order verification status.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderStatus {
    /// Signature and binding are valid.
    Verified,
    /// Both files are absent.
    Absent,
    /// Only one of the two files is present.
    Incomplete,
    /// Signature is invalid or malformed.
    InvalidSignature,
    /// Payload schema is invalid.
    InvalidSchema,
    /// Audit, envelope or key binding differs.
    Mismatch,
    /// Files cannot be read.
    Unreadable,
    /// `key_id` is not pinned.
    UnknownKey,
    /// No PRODUCTION key is pinned yet (legacy path; defensive, plaintext is refused first).
    ProductionKeyMissing,
    /// TEST key used in PRODUCTION (legacy path; defensive, plaintext is refused first).
    TestKeyInProduction,
    /// Files changed after activation.
    Changed,
    /// Encrypted order detected; command password required.
    PassphraseRequired,
    /// Encrypted order detected but the AAK identity is absent.
    IdentityMissing,
    /// Command password is wrong or the encrypted order is corrupted.
    DecryptFailed,
    /// Plaintext legacy order refused in PRODUCTION.
    PlaintextRefused,
    /// `AAK-ORDER-V1` encrypted order refused in PRODUCTION (D28).
    V1RefusedInProduction,
}

impl OrderStatus {
    /// Stable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Verified => "VERIFIED",
            Self::Absent => "ABSENT",
            Self::Incomplete => "INCOMPLETE",
            Self::InvalidSignature => "INVALID_SIGNATURE",
            Self::InvalidSchema => "INVALID_SCHEMA",
            Self::Mismatch => "MISMATCH",
            Self::Unreadable => "UNREADABLE",
            Self::UnknownKey => "UNKNOWN_KEY",
            Self::ProductionKeyMissing => "PRODUCTION_KEY_MISSING",
            Self::TestKeyInProduction => "TEST_KEY_IN_PRODUCTION",
            Self::Changed => "ORDER_CHANGED_AFTER_ACTIVATION",
            Self::PassphraseRequired => "ORDER_PASSPHRASE_REQUIRED",
            Self::IdentityMissing => "ORDER_IDENTITY_MISSING",
            Self::DecryptFailed => "ORDER_DECRYPT_FAILED",
            Self::PlaintextRefused => "ORDER_PLAINTEXT_REFUSED",
            Self::V1RefusedInProduction => "ORDER_V1_REFUSED_IN_PRODUCTION",
        }
    }

    /// Whether activation is allowed for this status.
    #[must_use]
    pub const fn activation_allowed(self, production: bool) -> bool {
        matches!(self, Self::Verified) || (!production && matches!(self, Self::Absent))
    }
}

/// Minimal company recap exposed to the cockpit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OrderRecap {
    /// Order identifier.
    pub order_id: String,
    /// Legal company name.
    pub company: String,
    /// Director name.
    pub director: String,
    /// Contract reference.
    pub contract_reference: String,
    /// Number of declared documents.
    pub documents: usize,
    /// Offered product.
    pub product: String,
    /// License duration in days.
    pub license_days: u16,
}

/// How the order was protected at load time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderProtectionMode {
    /// No order files.
    None,
    /// Legacy Ed25519-signed plaintext order.
    SignedLegacy,
    /// X25519/age encrypted order.
    EncryptedAge,
}

impl OrderProtectionMode {
    /// Stable label for UI and report.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::SignedLegacy => "SIGNED_LEGACY",
            Self::EncryptedAge => "ENCRYPTED_AGE",
        }
    }
}

/// Verified order state.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OrderState {
    /// Status.
    pub status: OrderStatus,
    /// Verified recap, when available.
    pub recap: Option<OrderRecap>,
    /// Full company profile for `AAK-ORDER-V2`, when available.
    pub company: Option<crate::order_v2::CompanyProfile>,
    /// Non-secret diagnostic.
    pub detail: Option<String>,
    /// SHA-256 of the exact order files (payload+signature or ciphertext+identity),
    /// when verified.
    pub digest: Option<[u8; 32]>,
    /// Protection mode detected at load time.
    pub protection: OrderProtectionMode,
}

impl OrderState {
    /// Detects a post-activation change against the digest captured at activation.
    pub fn apply_activation_digest(&mut self, expected: Option<[u8; 32]>) {
        if let Some(expected) = expected {
            if self.status == OrderStatus::Verified && self.digest != Some(expected) {
                self.status = OrderStatus::Changed;
                self.recap = None;
                self.detail = Some("Fichier de commande modifié après activation.".to_owned());
            }
        }
    }

    fn status_with_mode(
        status: OrderStatus,
        detail: impl Into<String>,
        protection: OrderProtectionMode,
    ) -> Self {
        Self {
            status,
            recap: None,
            company: None,
            detail: Some(detail.into()),
            digest: None,
            protection,
        }
    }
}

#[derive(Deserialize)]
struct SignatureFile {
    schema: String,
    key_id: String,
    algorithm: String,
    signature_b64: String,
}

#[derive(Deserialize)]
struct OrderPayload {
    schema: String,
    order_id: String,
    audit_id: String,
    envelope_id: String,
    key_a_id: String,
    company: Company,
    director: Director,
    contract: Contract,
    offer: Offer,
}

#[derive(Deserialize)]
struct Company {
    legal_name: String,
}

#[derive(Deserialize)]
struct Director {
    name: String,
}

#[derive(Deserialize)]
struct Contract {
    reference: String,
    documents: Vec<Document>,
}

#[derive(Deserialize)]
struct Document {}

#[derive(Deserialize)]
struct Offer {
    product: String,
    license_days: u16,
}

/// Loads the order from Key A.
///
/// `order/commande.age` takes precedence and requires a command password. Otherwise the
/// legacy `order/commande.json` + `order/commande.sig.json` pair is verified; PRODUCTION
/// refuses that plaintext format.
#[must_use]
pub fn load_order(
    root: &Path,
    production: bool,
    audit_id: [u8; 16],
    envelope_id: &str,
    key_a_id: [u8; 16],
) -> OrderState {
    let encrypted_path = root.join("order/commande.age");
    if encrypted_path.exists() {
        if !encrypted_path.is_file() {
            return OrderState::status_with_mode(
                OrderStatus::Unreadable,
                "Le fichier de commande chiffrée doit être un fichier régulier.",
                OrderProtectionMode::EncryptedAge,
            );
        }
        let identity_path = root.join("order/order-identity.age");
        if !identity_path.is_file() {
            return OrderState::status_with_mode(
                OrderStatus::IdentityMissing,
                "Identité AAK absente : impossible de déchiffrer la commande.",
                OrderProtectionMode::EncryptedAge,
            );
        }
        return OrderState::status_with_mode(
            OrderStatus::PassphraseRequired,
            "Commande chiffrée : mot de passe de commande requis.",
            OrderProtectionMode::EncryptedAge,
        );
    }

    let payload_path = root.join("order/commande.json");
    let signature_path = root.join("order/commande.sig.json");
    let payload_exists = payload_path.is_file();
    let signature_exists = signature_path.is_file();
    if !payload_exists && !signature_exists {
        return OrderState {
            status: OrderStatus::Absent,
            recap: None,
            company: None,
            detail: Some("Fichiers de commande absents.".to_owned()),
            digest: None,
            protection: OrderProtectionMode::None,
        };
    }
    if production {
        return OrderState::status_with_mode(
            OrderStatus::PlaintextRefused,
            "Commande en clair refusée en PRODUCTION : utilisez commande.age.",
            OrderProtectionMode::SignedLegacy,
        );
    }
    if !payload_exists || !signature_exists {
        return signed_status(OrderStatus::Incomplete, "Paire de fichiers incomplète.");
    }
    let payload_bytes = match read_bounded(&payload_path, MAX_PAYLOAD_BYTES, "La commande") {
        Ok(bytes) => bytes,
        Err(error) => return signed_status(OrderStatus::Unreadable, error),
    };
    let signature_bytes = match read_bounded(&signature_path, MAX_SIGNATURE_BYTES, "La signature") {
        Ok(bytes) => bytes,
        Err(error) => return signed_status(OrderStatus::Unreadable, error),
    };
    let signature_file: SignatureFile = match serde_json::from_slice(&signature_bytes) {
        Ok(value) => value,
        Err(error) => return signed_status(OrderStatus::InvalidSignature, error.to_string()),
    };
    if signature_file.schema != "AAK-ORDER-SIG-V1" || signature_file.algorithm != "ED25519" {
        return signed_status(
            OrderStatus::InvalidSignature,
            "Profil de signature non supporté.",
        );
    }
    let (key_hex, key_production) = if signature_file.key_id == TEST_ORDER_KEY_ID {
        (TEST_ORDER_KEY_HEX, false)
    } else if let Some(key) = crate::order_keys::PRODUCTION_ORDER_KEYS
        .iter()
        .find(|key| key.key_id == signature_file.key_id)
    {
        (key.public_key_hex, true)
    } else {
        return if production && crate::order_keys::PRODUCTION_ORDER_KEYS.is_empty() {
            signed_status(OrderStatus::ProductionKeyMissing, "Clé PRODUCTION absente.")
        } else {
            signed_status(OrderStatus::UnknownKey, "key_id inconnu.")
        };
    };
    if production && !key_production {
        return signed_status(
            OrderStatus::TestKeyInProduction,
            "Clé TEST refusée en PRODUCTION.",
        );
    }
    let key_bytes = match aak_ports::hex_decode(key_hex) {
        Ok(bytes) => bytes,
        Err(_) => return signed_status(OrderStatus::Unreadable, "Clé publique invalide."),
    };
    let key_bytes: [u8; 32] = match key_bytes.try_into() {
        Ok(bytes) => bytes,
        Err(_) => return signed_status(OrderStatus::Unreadable, "Clé publique invalide."),
    };
    let verifying_key = match VerifyingKey::from_bytes(&key_bytes) {
        Ok(key) => key,
        Err(_) => return signed_status(OrderStatus::Unreadable, "Clé publique invalide."),
    };
    let signature = match base64::engine::general_purpose::STANDARD
        .decode(signature_file.signature_b64.as_bytes())
    {
        Ok(bytes) => bytes,
        Err(error) => return signed_status(OrderStatus::InvalidSignature, error.to_string()),
    };
    let signature = match Signature::from_slice(&signature) {
        Ok(signature) => signature,
        Err(error) => return signed_status(OrderStatus::InvalidSignature, error.to_string()),
    };
    let mut message = Vec::with_capacity(payload_bytes.len() + 64);
    message.extend_from_slice(b"AAK-ORDER-V1\0");
    message.extend_from_slice(signature_file.key_id.as_bytes());
    message.push(0);
    message.extend_from_slice(&payload_bytes);
    if verifying_key.verify(&message, &signature).is_err() {
        return signed_status(OrderStatus::InvalidSignature, "Signature invalide.");
    }
    let payload: OrderPayload = match serde_json::from_slice(&payload_bytes) {
        Ok(value) => value,
        Err(error) => return signed_status(OrderStatus::InvalidSchema, error.to_string()),
    };
    if payload.schema != "AAK-ORDER-V1" {
        return signed_status(OrderStatus::InvalidSchema, "Schéma de commande inconnu.");
    }
    if payload.audit_id != aak_ports::hex_encode(&audit_id)
        || payload.key_a_id != aak_ports::hex_encode(&key_a_id)
        || aak_core::compare_envelope_id(&payload.envelope_id, envelope_id)
            != aak_core::EnvelopeComparison::Match
    {
        return signed_status(
            OrderStatus::Mismatch,
            "Liaison mission/enveloppe/clé divergente.",
        );
    }
    let recap = OrderRecap {
        order_id: payload.order_id,
        company: payload.company.legal_name,
        director: payload.director.name,
        contract_reference: payload.contract.reference,
        documents: payload.contract.documents.len(),
        product: payload.offer.product,
        license_days: payload.offer.license_days,
    };
    let mut digest_input = Vec::with_capacity(payload_bytes.len() + signature_bytes.len());
    digest_input.extend_from_slice(&payload_bytes);
    digest_input.extend_from_slice(&signature_bytes);
    let digest = aak_ports::sha256_digest(&digest_input);
    digest_input.fill(0);
    OrderState {
        status: OrderStatus::Verified,
        recap: Some(recap),
        company: None,
        detail: None,
        digest: Some(digest),
        protection: OrderProtectionMode::SignedLegacy,
    }
}

fn signed_status(status: OrderStatus, detail: impl Into<String>) -> OrderState {
    OrderState::status_with_mode(status, detail, OrderProtectionMode::SignedLegacy)
}

fn encrypted_status(status: OrderStatus, detail: impl Into<String>) -> OrderState {
    OrderState::status_with_mode(status, detail, OrderProtectionMode::EncryptedAge)
}

/// Loads and decrypts `order/commande.age` with the command password.
///
/// The password is used in memory only. The encrypted identity is read from
/// `order/order-identity.age`; the decrypted JSON is never written to disk.
#[must_use]
pub fn load_encrypted_order(
    root: &Path,
    production: bool,
    audit_id: [u8; 16],
    envelope_id: &str,
    key_a_id: [u8; 16],
    passphrase: &[u8],
) -> OrderState {
    let identity_path = root.join("order/order-identity.age");
    let encrypted_path = root.join("order/commande.age");
    let identity_bytes = match read_bounded(&identity_path, MAX_IDENTITY_BYTES, "L'identité AAK") {
        Ok(bytes) => bytes,
        Err(error) => return encrypted_status(OrderStatus::Unreadable, error),
    };
    let ciphertext = match read_bounded(
        &encrypted_path,
        MAX_ENCRYPTED_ORDER_BYTES,
        "La commande chiffrée",
    ) {
        Ok(bytes) => bytes,
        Err(error) => return encrypted_status(OrderStatus::Unreadable, error),
    };
    let password = match std::str::from_utf8(passphrase) {
        Ok(value) => value.trim_end_matches(['\r', '\n']),
        Err(_) => {
            return encrypted_status(
                OrderStatus::DecryptFailed,
                "Mot de passe de commande invalide.",
            );
        }
    };
    if password.is_empty() {
        return encrypted_status(OrderStatus::DecryptFailed, "Mot de passe de commande vide.");
    }
    let identity = match decrypt_identity_with_password(&identity_bytes, password) {
        Ok(identity) => identity,
        Err(_) => {
            return encrypted_status(
                OrderStatus::DecryptFailed,
                "Mot de passe incorrect ou identité chiffrée altérée.",
            );
        }
    };
    let plaintext = match decrypt_order_with_identity(&identity, &ciphertext) {
        Ok(plaintext) => zeroize::Zeroizing::new(plaintext),
        Err(_) => {
            return encrypted_status(
                OrderStatus::DecryptFailed,
                "Commande chiffrée illisible ou altérée.",
            );
        }
    };
    let schema = serde_json::from_slice::<serde_json::Value>(plaintext.as_slice())
        .ok()
        .and_then(|value| {
            value
                .get("schema")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_default();
    if schema == crate::order_v2::ORDER_V2_SCHEMA {
        let order = match crate::order_v2::OrderV2::parse(plaintext.as_slice()) {
            Ok(order) => order,
            Err(error) => return encrypted_status(OrderStatus::InvalidSchema, error.detail),
        };
        if !order.envelope_matches(envelope_id) {
            return encrypted_status(OrderStatus::Mismatch, "Liaison enveloppe divergente.");
        }
        let recap = OrderRecap {
            order_id: order.order.reference.clone(),
            company: order.company.legal_name.clone(),
            director: format!("{} {}", order.director.first_name, order.director.last_name)
                .trim()
                .to_owned(),
            contract_reference: order.order.reference.clone(),
            // V2 does not carry a document count; the UI displays "—" for zero.
            documents: 0,
            product: order.offer.product.clone(),
            license_days: order.offer.license_days,
        };
        let mut digest_input = Vec::with_capacity(ciphertext.len() + identity_bytes.len());
        digest_input.extend_from_slice(&ciphertext);
        digest_input.extend_from_slice(&identity_bytes);
        let digest = aak_ports::sha256_digest(&digest_input);
        digest_input.fill(0);
        return OrderState {
            status: OrderStatus::Verified,
            recap: Some(recap),
            company: Some(crate::order_v2::CompanyProfile::from_order(&order)),
            detail: None,
            digest: Some(digest),
            protection: OrderProtectionMode::EncryptedAge,
        };
    }
    if schema == "AAK-ORDER-V1" && production {
        return encrypted_status(
            OrderStatus::V1RefusedInProduction,
            "Commande V1 refusée en PRODUCTION : réémettez une commande AAK-ORDER-V2.",
        );
    }
    let payload: OrderPayload = match serde_json::from_slice(plaintext.as_slice()) {
        Ok(value) => value,
        Err(error) => {
            return encrypted_status(OrderStatus::InvalidSchema, error.to_string());
        }
    };
    if payload.schema != "AAK-ORDER-V1" {
        return encrypted_status(OrderStatus::InvalidSchema, "Schéma de commande inconnu.");
    }
    if payload.audit_id != aak_ports::hex_encode(&audit_id)
        || payload.key_a_id != aak_ports::hex_encode(&key_a_id)
        || aak_core::compare_envelope_id(&payload.envelope_id, envelope_id)
            != aak_core::EnvelopeComparison::Match
    {
        return encrypted_status(
            OrderStatus::Mismatch,
            "Liaison mission/enveloppe/clé divergente.",
        );
    }
    let recap = OrderRecap {
        order_id: payload.order_id,
        company: payload.company.legal_name,
        director: payload.director.name,
        contract_reference: payload.contract.reference,
        documents: payload.contract.documents.len(),
        product: payload.offer.product,
        license_days: payload.offer.license_days,
    };
    let mut digest_input = Vec::with_capacity(ciphertext.len() + identity_bytes.len());
    digest_input.extend_from_slice(&ciphertext);
    digest_input.extend_from_slice(&identity_bytes);
    let digest = aak_ports::sha256_digest(&digest_input);
    digest_input.fill(0);
    OrderState {
        status: OrderStatus::Verified,
        recap: Some(recap),
        company: None,
        detail: None,
        digest: Some(digest),
        protection: OrderProtectionMode::EncryptedAge,
    }
}

fn read_bounded(path: &Path, max: u64, label: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let metadata = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !metadata.file_type().is_file() {
        return Err(format!("{label} doit être un fichier régulier."));
    }
    let mut file = {
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW);
        }
        options.open(path).map_err(|error| error.to_string())?
    };
    let mut bytes = Vec::new();
    file.by_ref()
        .take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 > max {
        return Err("Fichier trop volumineux.".to_owned());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy_vector(case: &str, tag: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("aak-order-{}-{}-{}", case, tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("order")).expect("dir");
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/ALIGNMENT-V3/test-vectors")
            .join(case);
        for name in ["commande.json", "commande.sig.json"] {
            std::fs::copy(source.join(name), root.join("order").join(name)).expect("copy");
        }
        root
    }

    fn load(root: &Path, production: bool) -> OrderState {
        load_order(root, production, [0x11; 16], "ENV-2026-001", [0xa1; 16])
    }

    fn valid_order_bytes() -> Vec<u8> {
        std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../docs/ALIGNMENT-V3/test-vectors/valid/commande.json"),
        )
        .expect("valid order")
    }

    fn valid_order_v2_bytes() -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "schema": "AAK-ORDER-V2",
            "preparedAt": "2026-12-10T10:00:00Z",
            "order": {
                "reference": "CMD-2026-001",
                "envelopeIdExpected": "ENV-2026-001",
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
        }))
        .expect("v2 order")
    }

    fn encrypted_root(tag: &str, payload: &[u8]) -> (std::path::PathBuf, String) {
        use aak_order_keygen::{encrypt_order_for_public_key, generate_order_key};

        let root = std::env::temp_dir().join(format!(
            "aak-order-encrypted-{}-{}",
            tag,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("order")).expect("dir");
        let key = generate_order_key().expect("key");
        let ciphertext =
            encrypt_order_for_public_key(&key.public_key, payload).expect("encrypt order");
        std::fs::write(root.join("order/commande.age"), ciphertext).expect("ciphertext");
        std::fs::write(
            root.join("order/order-identity.age"),
            &key.encrypted_identity,
        )
        .expect("identity");
        (root, key.password.to_string())
    }

    #[test]
    fn order_vector_valid_verifies() {
        let root = copy_vector("valid", "valid");
        let state = load(&root, false);
        assert_eq!(state.status, OrderStatus::Verified);
        assert_eq!(state.recap.expect("recap").company, "Menuiserie Durand SAS");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn order_vector_tampered_is_rejected() {
        let root = copy_vector("tampered", "tampered");
        assert_eq!(load(&root, false).status, OrderStatus::InvalidSignature);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn order_vector_unknown_key_is_rejected() {
        let root = copy_vector("unknown-key", "unknown");
        assert_eq!(load(&root, false).status, OrderStatus::UnknownKey);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn encrypted_order_requires_passphrase() {
        let (root, _) = encrypted_root("required", &valid_order_bytes());
        let state = load(&root, false);
        assert_eq!(state.status, OrderStatus::PassphraseRequired);
        assert_eq!(state.protection, OrderProtectionMode::EncryptedAge);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn encrypted_order_decrypts_with_the_password() {
        let (root, password) = encrypted_root("decrypt", &valid_order_bytes());
        let state = load_encrypted_order(
            &root,
            false,
            [0x11; 16],
            "ENV-2026-001",
            [0xa1; 16],
            password.as_bytes(),
        );
        assert_eq!(state.status, OrderStatus::Verified);
        assert_eq!(state.protection, OrderProtectionMode::EncryptedAge);
        assert_eq!(state.recap.expect("recap").company, "Menuiserie Durand SAS");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn encrypted_order_v2_decrypts_and_maps_recap() {
        let (root, password) = encrypted_root("v2", &valid_order_v2_bytes());
        let state = load_encrypted_order(
            &root,
            false,
            [0x11; 16],
            "ENV-2026-001",
            [0xa1; 16],
            password.as_bytes(),
        );
        assert_eq!(state.status, OrderStatus::Verified);
        let recap = state.recap.expect("recap");
        assert_eq!(recap.company, "Exemple SAS");
        assert_eq!(recap.director, "Camille Martin");
        assert_eq!(recap.license_days, 365);
        assert_eq!(recap.documents, 0);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn encrypted_order_v1_is_refused_in_production() {
        let (root, password) = encrypted_root("production", &valid_order_bytes());
        assert_eq!(
            load(&root, true).status,
            OrderStatus::PassphraseRequired,
            "the encrypted format must be requested before the V1 refusal"
        );
        let state = load_encrypted_order(
            &root,
            true,
            [0x11; 16],
            "ENV-2026-001",
            [0xa1; 16],
            password.as_bytes(),
        );
        assert_eq!(state.status, OrderStatus::V1RefusedInProduction);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn encrypted_order_bad_password_is_rejected() {
        let (root, _) = encrypted_root("bad-password", &valid_order_bytes());
        let state = load_encrypted_order(
            &root,
            false,
            [0x11; 16],
            "ENV-2026-001",
            [0xa1; 16],
            b"wrong-password-0000000000000000000000000000",
        );
        assert_eq!(state.status, OrderStatus::DecryptFailed);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn encrypted_order_missing_identity_is_explicit() {
        let (root, _) = encrypted_root("missing-identity", &valid_order_bytes());
        std::fs::remove_file(root.join("order/order-identity.age")).expect("remove identity");
        let state = load(&root, false);
        assert_eq!(state.status, OrderStatus::IdentityMissing);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn encrypted_order_tampered_is_rejected() {
        let (root, password) = encrypted_root("tampered", &valid_order_bytes());
        let path = root.join("order/commande.age");
        let mut ciphertext = std::fs::read(&path).expect("ciphertext");
        let last = ciphertext.len() - 1;
        ciphertext[last] ^= 0x01;
        std::fs::write(&path, ciphertext).expect("tamper");
        let state = load_encrypted_order(
            &root,
            false,
            [0x11; 16],
            "ENV-2026-001",
            [0xa1; 16],
            password.as_bytes(),
        );
        assert_eq!(state.status, OrderStatus::DecryptFailed);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn encrypted_order_mismatch_is_rejected() {
        let payload = String::from_utf8(valid_order_bytes())
            .expect("utf8")
            .replace(
                "11111111111111111111111111111111",
                "22222222222222222222222222222222",
            );
        let (root, password) = encrypted_root("mismatch", payload.as_bytes());
        let state = load_encrypted_order(
            &root,
            false,
            [0x11; 16],
            "ENV-2026-001",
            [0xa1; 16],
            password.as_bytes(),
        );
        assert_eq!(state.status, OrderStatus::Mismatch);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn plaintext_order_is_refused_in_production() {
        let root = copy_vector("valid", "plaintext-production");
        assert_eq!(load(&root, true).status, OrderStatus::PlaintextRefused);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn post_activation_change_is_detected() {
        let mut state = OrderState {
            status: OrderStatus::Verified,
            recap: None,
            company: None,
            detail: None,
            digest: Some([0xAA; 32]),
            protection: OrderProtectionMode::SignedLegacy,
        };
        state.apply_activation_digest(Some([0xAA; 32]));
        assert_eq!(state.status, OrderStatus::Verified);
        state.apply_activation_digest(Some([0xBB; 32]));
        assert_eq!(state.status, OrderStatus::Changed);
        assert_eq!(state.status.label(), "ORDER_CHANGED_AFTER_ACTIVATION");
    }

    #[test]
    fn activation_policy_is_fail_closed() {
        assert!(OrderStatus::Verified.activation_allowed(true));
        assert!(!OrderStatus::Absent.activation_allowed(true));
        assert!(OrderStatus::Absent.activation_allowed(false));
        assert!(!OrderStatus::InvalidSignature.activation_allowed(false));
        assert!(!OrderStatus::Mismatch.activation_allowed(true));
    }
}
