//! Pinned order verification keys.
//!
//! `PRODUCTION_ORDER_KEY_HEX` is empty until the Alliance key ceremony.
//! Provision it with `scripts/provision-order-key.sh <key_id> <public_hex>`.

/// Production key identifier, empty until provisioned.
pub const PRODUCTION_ORDER_KEY_ID: &str = "";
/// Production Ed25519 public key, hex encoded.
pub const PRODUCTION_ORDER_KEY_HEX: Option<&str> = None;
