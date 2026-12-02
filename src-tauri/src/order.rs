//! O2 — signed order recap verification.

use std::path::Path;

use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::Deserialize;

/// TEST order key pinned in the release profile.
const TEST_ORDER_KEY_HEX: &str = "1358e2ce6a33ec7e7198a5cbb2d423a9db6ade6c8535b2d22c0ace9b436f145d";
const TEST_ORDER_KEY_ID: &str = "test-order-2026-01";
const MAX_PAYLOAD_BYTES: u64 = 64 * 1024;
const MAX_SIGNATURE_BYTES: u64 = 4 * 1024;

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
    /// No PRODUCTION key is pinned yet.
    ProductionKeyMissing,
    /// TEST key used in PRODUCTION.
    TestKeyInProduction,
    /// Files changed after activation.
    Changed,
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

/// Verified order state.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OrderState {
    /// Status.
    pub status: OrderStatus,
    /// Verified recap, when available.
    pub recap: Option<OrderRecap>,
    /// Non-secret diagnostic.
    pub detail: Option<String>,
    /// SHA-256 of the exact payload and signature files, when verified.
    pub digest: Option<[u8; 32]>,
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

    fn status(status: OrderStatus, detail: impl Into<String>) -> Self {
        Self {
            status,
            recap: None,
            detail: Some(detail.into()),
            digest: None,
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

/// Loads and verifies `order/commande.json` and `order/commande.sig.json`.
#[must_use]
pub fn load_order(
    root: &Path,
    production: bool,
    audit_id: [u8; 16],
    envelope_id: &str,
    key_a_id: [u8; 16],
) -> OrderState {
    let payload_path = root.join("order/commande.json");
    let signature_path = root.join("order/commande.sig.json");
    let payload_exists = payload_path.is_file();
    let signature_exists = signature_path.is_file();
    if !payload_exists && !signature_exists {
        return OrderState {
            status: OrderStatus::Absent,
            recap: None,
            detail: Some("Fichiers de commande absents.".to_owned()),
            digest: None,
        };
    }
    if !payload_exists || !signature_exists {
        return OrderState::status(OrderStatus::Incomplete, "Paire de fichiers incomplète.");
    }
    let payload_bytes = match read_bounded(&payload_path, MAX_PAYLOAD_BYTES) {
        Ok(bytes) => bytes,
        Err(error) => return OrderState::status(OrderStatus::Unreadable, error),
    };
    let signature_bytes = match read_bounded(&signature_path, MAX_SIGNATURE_BYTES) {
        Ok(bytes) => bytes,
        Err(error) => return OrderState::status(OrderStatus::Unreadable, error),
    };
    let signature_file: SignatureFile = match serde_json::from_slice(&signature_bytes) {
        Ok(value) => value,
        Err(error) => return OrderState::status(OrderStatus::InvalidSignature, error.to_string()),
    };
    if signature_file.schema != "AAK-ORDER-SIG-V1" || signature_file.algorithm != "ED25519" {
        return OrderState::status(
            OrderStatus::InvalidSignature,
            "Profil de signature non supporté.",
        );
    }
    let (key_hex, key_production) = if signature_file.key_id == TEST_ORDER_KEY_ID {
        (TEST_ORDER_KEY_HEX, false)
    } else if !crate::order_keys::PRODUCTION_ORDER_KEY_ID.is_empty()
        && signature_file.key_id == crate::order_keys::PRODUCTION_ORDER_KEY_ID
    {
        match crate::order_keys::PRODUCTION_ORDER_KEY_HEX {
            Some(hex) => (hex, true),
            None => {
                return OrderState::status(
                    OrderStatus::ProductionKeyMissing,
                    "Clé PRODUCTION absente.",
                )
            }
        }
    } else {
        return if production {
            OrderState::status(OrderStatus::ProductionKeyMissing, "Clé PRODUCTION absente.")
        } else {
            OrderState::status(OrderStatus::UnknownKey, "key_id inconnu.")
        };
    };
    if production && !key_production {
        return OrderState::status(
            OrderStatus::TestKeyInProduction,
            "Clé TEST refusée en PRODUCTION.",
        );
    }
    let key_bytes = match aak_ports::hex_decode(key_hex) {
        Ok(bytes) => bytes,
        Err(_) => return OrderState::status(OrderStatus::Unreadable, "Clé publique invalide."),
    };
    let key_bytes: [u8; 32] = match key_bytes.try_into() {
        Ok(bytes) => bytes,
        Err(_) => return OrderState::status(OrderStatus::Unreadable, "Clé publique invalide."),
    };
    let verifying_key = match VerifyingKey::from_bytes(&key_bytes) {
        Ok(key) => key,
        Err(_) => return OrderState::status(OrderStatus::Unreadable, "Clé publique invalide."),
    };
    let signature = match base64::engine::general_purpose::STANDARD
        .decode(signature_file.signature_b64.as_bytes())
    {
        Ok(bytes) => bytes,
        Err(error) => return OrderState::status(OrderStatus::InvalidSignature, error.to_string()),
    };
    let signature = match Signature::from_slice(&signature) {
        Ok(signature) => signature,
        Err(error) => return OrderState::status(OrderStatus::InvalidSignature, error.to_string()),
    };
    let mut message = Vec::with_capacity(payload_bytes.len() + 64);
    message.extend_from_slice(b"AAK-ORDER-V1\0");
    message.extend_from_slice(signature_file.key_id.as_bytes());
    message.push(0);
    message.extend_from_slice(&payload_bytes);
    if verifying_key.verify(&message, &signature).is_err() {
        return OrderState::status(OrderStatus::InvalidSignature, "Signature invalide.");
    }
    let payload: OrderPayload = match serde_json::from_slice(&payload_bytes) {
        Ok(value) => value,
        Err(error) => return OrderState::status(OrderStatus::InvalidSchema, error.to_string()),
    };
    if payload.schema != "AAK-ORDER-V1" {
        return OrderState::status(OrderStatus::InvalidSchema, "Schéma de commande inconnu.");
    }
    if payload.audit_id != aak_ports::hex_encode(&audit_id)
        || payload.key_a_id != aak_ports::hex_encode(&key_a_id)
        || aak_core::compare_envelope_id(&payload.envelope_id, envelope_id)
            != aak_core::EnvelopeComparison::Match
    {
        return OrderState::status(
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
        detail: None,
        digest: Some(digest),
    }
}

fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let metadata = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !metadata.file_type().is_file() {
        return Err("Le fichier de commande doit être un fichier régulier.".to_owned());
    }
    let mut file = std::fs::File::open(path).map_err(|error| error.to_string())?;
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
    fn post_activation_change_is_detected() {
        let mut state = OrderState {
            status: OrderStatus::Verified,
            recap: None,
            detail: None,
            digest: Some([0xAA; 32]),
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

    #[test]
    fn test_key_is_refused_in_production() {
        let root = copy_vector("valid", "production");
        assert_eq!(load(&root, true).status, OrderStatus::TestKeyInProduction);
        let _ = std::fs::remove_dir_all(root);
    }
}
