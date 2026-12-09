//! T3 — signing identity, trust anchors, expiry, anti-rollback, and recipient binding.
//!
//! This module implements the T3 contract and a `TEST_SOFTWARE` signing authority. A real
//! secure-element authority is intentionally absent: it remains blocked by OD-1 and must never be
//! replaced by a software fallback in production.

use aak_core::add_calendar_months_utc;
use aak_ports::sha256_digest;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

/// Twelve calendar months, the maximum lifetime of a signing pair/attestation reference.
pub const SIGNING_IDENTITY_MONTHS: u32 = 12;
/// Maximum trust horizon for new signatures, unless a shorter signed bound applies.
pub const TRUST_HORIZON_SECONDS: u64 = 168 * 60 * 60;

/// Closed trust domain. Domains are never compared across each other.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TrustDomain {
    /// Export manifest signature.
    ExportSigning = 1,
    /// Signed trust-anchor package.
    TrustAnchor = 2,
    /// Recipient key binding.
    RecipientBinding = 3,
}

impl TrustDomain {
    /// Stable domain label used in signed statements.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ExportSigning => "EXPORT_SIGNING",
            Self::TrustAnchor => "TRUST_ANCHOR",
            Self::RecipientBinding => "RECIPIENT_BINDING",
        }
    }
}

/// Signing profile.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SigningProfile {
    /// Laboratory software key. Never a production authority.
    TestSoftware = 1,
    /// Secure element associated with `A` (not delivered; OD-1).
    SecureElement = 2,
    /// Organisation software key wrapped by `Clé A` (`K_export`).
    OrganizationSoftware = 3,
}

impl SigningProfile {
    /// Stable label used in statements and reader axes.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TestSoftware => "TEST_SOFTWARE",
            Self::SecureElement => "SECURE_ELEMENT",
            Self::OrganizationSoftware => "ORGANIZATION_SOFTWARE",
        }
    }
}

/// Identity status.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IdentityStatus {
    /// Active.
    Active = 1,
    /// Revoked by a signed package.
    Revoked = 2,
    /// Compromised; historical reads remain explicit.
    Compromised = 3,
}

/// Signing identity bound to one operational key `A`.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SigningIdentity {
    /// SHA-256 fingerprint of the Ed25519 public key.
    pub fingerprint: [u8; 32],
    /// Signing profile.
    pub profile: SigningProfile,
    /// Domain separation tag.
    pub domain: TrustDomain,
    /// Monotonic anchor sequence; rollback is refused.
    pub sequence: u64,
    /// Reference emission timestamp.
    pub issued_at_utc_s: u64,
    /// Key/attestation expiry (12 calendar months maximum).
    pub expires_at_utc_s: u64,
    /// Trust horizon for new signatures.
    pub trust_until_utc_s: u64,
    /// Status.
    pub status: IdentityStatus,
}

impl SigningIdentity {
    /// Builds a TEST identity with a 12-calendar-month expiry and a 168-hour trust horizon.
    #[must_use]
    pub fn new_test(fingerprint: [u8; 32], issued_at_utc_s: u64, sequence: u64) -> Self {
        let expires_at_utc_s = add_calendar_months_utc(issued_at_utc_s, SIGNING_IDENTITY_MONTHS);
        Self {
            fingerprint,
            profile: SigningProfile::TestSoftware,
            domain: TrustDomain::ExportSigning,
            sequence,
            issued_at_utc_s,
            expires_at_utc_s,
            trust_until_utc_s: issued_at_utc_s
                .saturating_add(TRUST_HORIZON_SECONDS)
                .min(expires_at_utc_s),
            status: IdentityStatus::Active,
        }
    }

    /// Builds an organisation software identity bound to `K_export`.
    #[must_use]
    pub fn new_organization(fingerprint: [u8; 32], issued_at_utc_s: u64, sequence: u64) -> Self {
        let mut identity = Self::new_test(fingerprint, issued_at_utc_s, sequence);
        identity.profile = SigningProfile::OrganizationSoftware;
        identity
    }

    /// Reissues trust for the same pair without extending the key/attestation expiry.
    #[must_use]
    pub fn reissue(&self, now_utc_s: u64) -> Self {
        let mut reissued = self.clone();
        reissued.trust_until_utc_s = now_utc_s
            .saturating_add(TRUST_HORIZON_SECONDS)
            .min(self.expires_at_utc_s);
        reissued
    }
}

/// Signed trust-anchor package for a domain and sequence.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustAnchor {
    /// Domain anchored by this package.
    pub subject_domain: TrustDomain,
    /// Anchor sequence.
    pub sequence: u64,
    /// Emission timestamp.
    pub issued_at_utc_s: u64,
    /// Anchor expiry.
    pub expires_at_utc_s: u64,
    /// Trust horizon for new signatures.
    pub trust_until_utc_s: u64,
    /// Authorized public-key fingerprints.
    pub authorities: Vec<[u8; 32]>,
    /// Status.
    pub status: IdentityStatus,
}

impl TrustAnchor {
    /// Builds a TEST anchor from one identity.
    #[must_use]
    pub fn from_identity(identity: &SigningIdentity) -> Self {
        Self {
            subject_domain: identity.domain,
            sequence: identity.sequence,
            issued_at_utc_s: identity.issued_at_utc_s,
            expires_at_utc_s: identity.expires_at_utc_s,
            trust_until_utc_s: identity.trust_until_utc_s,
            authorities: vec![identity.fingerprint],
            status: IdentityStatus::Active,
        }
    }

    /// Canonical digest used to detect a same-sequence content conflict.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        let mut bytes = Vec::with_capacity(128);
        bytes.extend_from_slice(&(self.subject_domain as u8).to_le_bytes());
        bytes.extend_from_slice(&self.sequence.to_le_bytes());
        bytes.extend_from_slice(&self.issued_at_utc_s.to_le_bytes());
        bytes.extend_from_slice(&self.expires_at_utc_s.to_le_bytes());
        bytes.extend_from_slice(&self.trust_until_utc_s.to_le_bytes());
        bytes.push(self.status as u8);
        for authority in &self.authorities {
            bytes.extend_from_slice(authority);
        }
        sha256_digest(&bytes)
    }
}

/// Whether a historical read is allowed to cross the 168-hour horizon.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrustMode {
    /// Current validity only (`TRUSTED`/`TRUSTED_TEST`).
    Current,
    /// Historical read: expired/outdated signatures are labeled `ARCHIVAL`, never "currently valid".
    Archival,
}

/// Trust assessment for a signature, displayed as separate reader axes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TrustAssessment {
    /// Identity label.
    pub identity: &'static str,
    /// Trust label.
    pub trust: &'static str,
    /// Time label.
    pub time: &'static str,
    /// Freshness label.
    pub freshness: &'static str,
}

/// Trust failure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrustError {
    /// No secure signing authority is available (production without OD-1).
    SigningAuthorityUnavailable,
    /// The signature carries no T3 identity.
    IdentityUnknown,
    /// Identity revoked.
    IdentityRevoked,
    /// Identity compromised.
    IdentityCompromised,
    /// Key/attestation expired.
    IdentityExpired,
    /// Trust horizon exceeded.
    TrustOutdated,
    /// Time is unavailable or earlier than issuance.
    TimeUncertain,
    /// Domain mismatch.
    DomainMismatch,
    /// Fingerprint not authorized by the anchor.
    UnknownAuthority,
    /// Anchor sequence is older than the current one.
    SequenceRollback,
    /// Same sequence with different content.
    SequenceConflict,
    /// Anchor expired.
    AnchorExpired,
    /// Recipient fingerprint is invalid.
    InvalidRecipient,
    /// Recipient binding proof is missing or imported only.
    RecipientUnbound,
    /// Recipient revoked.
    RecipientRevoked,
}

impl TrustError {
    /// Stable workflow/reader code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::SigningAuthorityUnavailable => "SIGNING_AUTHORITY_UNAVAILABLE",
            Self::IdentityUnknown => "IDENTITY_UNKNOWN",
            Self::IdentityRevoked => "IDENTITY_REVOKED",
            Self::IdentityCompromised => "IDENTITY_COMPROMISED",
            Self::IdentityExpired => "IDENTITY_EXPIRED",
            Self::TrustOutdated => "TRUST_OUTDATED",
            Self::TimeUncertain => "TIME_UNCERTAIN",
            Self::DomainMismatch => "TRUST_DOMAIN_MISMATCH",
            Self::UnknownAuthority => "TRUST_UNKNOWN",
            Self::SequenceRollback => "TRUST_SEQUENCE_ROLLBACK",
            Self::SequenceConflict => "TRUST_SEQUENCE_CONFLICT",
            Self::AnchorExpired => "TRUST_ANCHOR_EXPIRED",
            Self::InvalidRecipient => "RECIPIENT_INVALID",
            Self::RecipientUnbound => "RECIPIENT_UNBOUND",
            Self::RecipientRevoked => "RECIPIENT_REVOKED",
        }
    }
}

/// Trust store holding the current anchor, sequence, and revocations.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct TrustStore {
    anchor: Option<TrustAnchor>,
    last_sequence: u64,
    last_digest: Option<[u8; 32]>,
    revoked: Vec<[u8; 32]>,
}

impl TrustStore {
    /// Empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Installs a signed anchor package with rollback/conflict protection.
    ///
    /// # Errors
    /// Returns [`TrustError`] for expired, rolled-back, conflicting, or revoked anchors.
    pub fn install_anchor(
        &mut self,
        anchor: TrustAnchor,
        now_utc_s: u64,
    ) -> Result<(), TrustError> {
        if anchor.status != IdentityStatus::Active {
            return Err(TrustError::IdentityRevoked);
        }
        if now_utc_s < anchor.issued_at_utc_s {
            return Err(TrustError::TimeUncertain);
        }
        if now_utc_s >= anchor.expires_at_utc_s {
            return Err(TrustError::AnchorExpired);
        }
        if anchor.sequence < self.last_sequence {
            return Err(TrustError::SequenceRollback);
        }
        let digest = anchor.digest();
        if anchor.sequence == self.last_sequence
            && self.last_digest.is_some_and(|previous| previous != digest)
        {
            return Err(TrustError::SequenceConflict);
        }
        self.last_sequence = anchor.sequence;
        self.last_digest = Some(digest);
        self.anchor = Some(anchor);
        Ok(())
    }

    /// Revokes an identity fingerprint.
    pub fn revoke(&mut self, fingerprint: [u8; 32]) {
        if !self.revoked.contains(&fingerprint) {
            self.revoked.push(fingerprint);
        }
    }

    /// Whether the anchor authorizes a fingerprint.
    #[must_use]
    pub fn allows(&self, fingerprint: [u8; 32]) -> bool {
        self.anchor
            .as_ref()
            .is_some_and(|anchor| anchor.authorities.contains(&fingerprint))
    }

    /// Assesses a signature identity without rejecting historical signatures.
    #[must_use]
    pub fn assess(&self, identity: &SigningIdentity, now_utc_s: u64) -> TrustAssessment {
        let trust = if identity.status == IdentityStatus::Revoked
            || self.revoked.contains(&identity.fingerprint)
        {
            "IDENTITY_REVOKED"
        } else if identity.status == IdentityStatus::Compromised {
            "IDENTITY_COMPROMISED"
        } else if !self.allows(identity.fingerprint) {
            "TRUST_UNKNOWN"
        } else if self
            .anchor
            .as_ref()
            .is_some_and(|anchor| identity.sequence < anchor.sequence)
        {
            "TRUST_SEQUENCE_ROLLBACK"
        } else if now_utc_s < identity.issued_at_utc_s {
            "TIME_UNCERTAIN"
        } else if now_utc_s >= identity.expires_at_utc_s {
            "IDENTITY_EXPIRED"
        } else if now_utc_s >= identity.trust_until_utc_s {
            "TRUST_OUTDATED"
        } else if identity.profile == SigningProfile::OrganizationSoftware {
            "TRUSTED"
        } else {
            "TRUSTED_TEST"
        };
        let time = if now_utc_s < identity.issued_at_utc_s {
            "TIME_UNCERTAIN"
        } else if now_utc_s >= identity.expires_at_utc_s {
            "IDENTITY_EXPIRED"
        } else {
            "TIME_VERIFIED"
        };
        let freshness = if now_utc_s < identity.trust_until_utc_s {
            "168H"
        } else {
            "OUTDATED"
        };
        TrustAssessment {
            identity: identity.profile.label(),
            trust,
            time,
            freshness,
        }
    }

    /// Assesses a historical read. Revoked, compromised, unknown, rollback, and time-uncertain
    /// identities remain refused; only freshness expiry and identity expiry become `ARCHIVAL`.
    #[must_use]
    pub fn assess_archival(&self, identity: &SigningIdentity, now_utc_s: u64) -> TrustAssessment {
        let base = self.assess(identity, now_utc_s);
        if matches!(base.trust, "TRUST_OUTDATED" | "IDENTITY_EXPIRED") {
            TrustAssessment {
                trust: "ARCHIVAL",
                freshness: "OUTDATED",
                ..base
            }
        } else {
            base
        }
    }

    /// Authorizes a new signature. Historical signatures use [`Self::assess`] instead.
    ///
    /// # Errors
    /// Returns [`TrustError`] when the identity cannot sign now.
    pub fn authorize_signing(
        &self,
        identity: &SigningIdentity,
        now_utc_s: u64,
    ) -> Result<(), TrustError> {
        if identity.domain != TrustDomain::ExportSigning {
            return Err(TrustError::DomainMismatch);
        }
        if !self.allows(identity.fingerprint) {
            return Err(TrustError::UnknownAuthority);
        }
        if identity.status == IdentityStatus::Revoked
            || self.revoked.contains(&identity.fingerprint)
        {
            return Err(TrustError::IdentityRevoked);
        }
        if identity.status == IdentityStatus::Compromised {
            return Err(TrustError::IdentityCompromised);
        }
        if now_utc_s < identity.issued_at_utc_s {
            return Err(TrustError::TimeUncertain);
        }
        if now_utc_s >= identity.expires_at_utc_s {
            return Err(TrustError::IdentityExpired);
        }
        if now_utc_s >= identity.trust_until_utc_s {
            return Err(TrustError::TrustOutdated);
        }
        if self
            .anchor
            .as_ref()
            .is_some_and(|anchor| identity.sequence < anchor.sequence)
        {
            return Err(TrustError::SequenceRollback);
        }
        Ok(())
    }
}

/// Recipient role.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RecipientRole {
    /// External auditor.
    ExternalAuditor = 1,
    /// Organization.
    Organization = 2,
}

/// How the recipient binding was established.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BindingChannel {
    /// Independent, recognized channel.
    IndependentVerified = 1,
    /// Imported file only; never sufficient for T3.
    ImportedFile = 2,
}

/// Recipient binding status.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RecipientStatus {
    /// Active.
    Active = 1,
    /// Revoked.
    Revoked = 2,
}

/// X25519 recipient identity and its proof of binding.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipientIdentity {
    /// X25519 public-key fingerprint.
    pub fingerprint: [u8; 32],
    /// Recipient role.
    pub role: RecipientRole,
    /// Reference to the independent proof (never a secret).
    pub binding_proof_ref: String,
    /// Binding timestamp.
    pub bound_at_utc_s: u64,
    /// Binding channel.
    pub channel: BindingChannel,
    /// Status.
    pub status: RecipientStatus,
}

impl RecipientIdentity {
    /// Validates the binding before any delivery.
    ///
    /// # Errors
    /// Returns [`TrustError`] for an invalid, imported-only, or revoked recipient.
    pub fn validate_binding(&self) -> Result<(), TrustError> {
        if self.fingerprint == [0u8; 32] {
            return Err(TrustError::InvalidRecipient);
        }
        if self.status != RecipientStatus::Active {
            return Err(TrustError::RecipientRevoked);
        }
        if self.binding_proof_ref.trim().is_empty()
            || self.channel != BindingChannel::IndependentVerified
        {
            return Err(TrustError::RecipientUnbound);
        }
        Ok(())
    }
}

/// Signing authority port. No method exposes private key bytes.
pub trait SigningAuthority: Send + Sync {
    /// Returns the public identity.
    ///
    /// # Errors
    /// Returns [`TrustError::SigningAuthorityUnavailable`] when no qualified authority exists.
    fn identity(&self) -> Result<&SigningIdentity, TrustError>;

    /// Returns the Ed25519 public key bytes.
    ///
    /// # Errors
    /// Returns [`TrustError::SigningAuthorityUnavailable`] when no qualified authority exists.
    fn public_key(&self) -> Result<[u8; 32], TrustError>;

    /// Returns the Ed25519 verifying key.
    ///
    /// # Errors
    /// Returns [`TrustError::SigningAuthorityUnavailable`] when no qualified authority exists.
    fn verifying_key(&self) -> Result<VerifyingKey, TrustError>;

    /// Signs bytes inside the authority boundary.
    ///
    /// # Errors
    /// Returns [`TrustError::SigningAuthorityUnavailable`] when no qualified authority exists.
    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, TrustError>;
}

/// Laboratory software authority. Explicitly `TEST_SOFTWARE`, never production-qualified.
pub struct SoftwareTestSigningAuthority {
    key: SigningKey,
    identity: SigningIdentity,
}

impl SoftwareTestSigningAuthority {
    /// Builds a TEST authority from a 32-byte seed.
    #[must_use]
    pub fn new(seed: &[u8; 32], issued_at_utc_s: u64, sequence: u64) -> Self {
        let key = SigningKey::from_bytes(seed);
        let fingerprint = sha256_digest(&key.verifying_key().to_bytes());
        Self {
            key,
            identity: SigningIdentity::new_test(fingerprint, issued_at_utc_s, sequence),
        }
    }

    /// Verifying key for TEST-only verification call sites.
    #[must_use]
    pub fn verifying_key(&self) -> VerifyingKey {
        self.key.verifying_key()
    }
}

impl SigningAuthority for SoftwareTestSigningAuthority {
    fn identity(&self) -> Result<&SigningIdentity, TrustError> {
        Ok(&self.identity)
    }

    fn public_key(&self) -> Result<[u8; 32], TrustError> {
        Ok(self.key.verifying_key().to_bytes())
    }

    fn verifying_key(&self) -> Result<VerifyingKey, TrustError> {
        Ok(self.key.verifying_key())
    }

    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, TrustError> {
        Ok(self.key.sign(message).to_bytes().to_vec())
    }
}

/// Organisation software authority derived from the mission's `K_export`.
pub struct SoftwareOrganizationSigningAuthority {
    key: SigningKey,
    identity: SigningIdentity,
}

impl SoftwareOrganizationSigningAuthority {
    /// Builds the organisation authority from a 32-byte seed.
    #[must_use]
    pub fn new(seed: &[u8; 32], issued_at_utc_s: u64, sequence: u64) -> Self {
        let key = SigningKey::from_bytes(seed);
        let fingerprint = sha256_digest(&key.verifying_key().to_bytes());
        Self {
            key,
            identity: SigningIdentity::new_organization(fingerprint, issued_at_utc_s, sequence),
        }
    }

    /// Verifying key for verification call sites.
    #[must_use]
    pub fn verifying_key(&self) -> VerifyingKey {
        self.key.verifying_key()
    }
}

impl SigningAuthority for SoftwareOrganizationSigningAuthority {
    fn identity(&self) -> Result<&SigningIdentity, TrustError> {
        Ok(&self.identity)
    }

    fn public_key(&self) -> Result<[u8; 32], TrustError> {
        Ok(self.key.verifying_key().to_bytes())
    }

    fn verifying_key(&self) -> Result<VerifyingKey, TrustError> {
        Ok(self.key.verifying_key())
    }

    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, TrustError> {
        Ok(self.key.sign(message).to_bytes().to_vec())
    }
}

/// Production authority placeholder: never falls back to software.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct UnavailableSigningAuthority;

impl SigningAuthority for UnavailableSigningAuthority {
    fn identity(&self) -> Result<&SigningIdentity, TrustError> {
        Err(TrustError::SigningAuthorityUnavailable)
    }

    fn public_key(&self) -> Result<[u8; 32], TrustError> {
        Err(TrustError::SigningAuthorityUnavailable)
    }

    fn verifying_key(&self) -> Result<VerifyingKey, TrustError> {
        Err(TrustError::SigningAuthorityUnavailable)
    }

    fn sign(&self, _message: &[u8]) -> Result<Vec<u8>, TrustError> {
        Err(TrustError::SigningAuthorityUnavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::Verifier;

    const NOW: u64 = 1_700_000_000;

    fn authority(seed: u8) -> SoftwareTestSigningAuthority {
        SoftwareTestSigningAuthority::new(&[seed; 32], NOW, 1)
    }

    #[test]
    fn test_authority_signs_and_never_exposes_private_bytes() {
        let authority = authority(0x11);
        let message = b"manifest";
        let signature = authority.sign(message).expect("sign");
        let key = authority.verifying_key();
        let signature = ed25519_dalek::Signature::from_slice(&signature).expect("signature");
        key.verify(message, &signature).expect("verified");
        assert_eq!(
            authority.identity().expect("identity").profile,
            SigningProfile::TestSoftware
        );
    }

    #[test]
    fn two_operational_keys_have_distinct_fingerprints() {
        assert_ne!(
            authority(0x11).identity().expect("a").fingerprint,
            authority(0x22).identity().expect("b").fingerprint
        );
    }

    #[test]
    fn key_expiry_is_twelve_calendar_months_and_reissue_does_not_extend_it() {
        let identity = authority(0x11).identity().expect("identity").clone();
        assert_eq!(
            identity.expires_at_utc_s,
            add_calendar_months_utc(NOW, SIGNING_IDENTITY_MONTHS)
        );
        let reissued = identity.reissue(NOW + 30 * 24 * 3600);
        assert_eq!(reissued.expires_at_utc_s, identity.expires_at_utc_s);
        assert!(reissued.trust_until_utc_s <= reissued.expires_at_utc_s);
    }

    #[test]
    fn trust_horizon_is_at_most_168_hours() {
        let identity = authority(0x11).identity().expect("identity").clone();
        assert_eq!(
            identity.trust_until_utc_s - identity.issued_at_utc_s,
            TRUST_HORIZON_SECONDS
        );
    }

    #[test]
    fn signing_is_refused_after_expiry_or_trust_outdated() {
        let authority = authority(0x11);
        let identity = authority.identity().expect("identity").clone();
        let mut store = TrustStore::new();
        store
            .install_anchor(TrustAnchor::from_identity(&identity), NOW)
            .expect("anchor");
        assert_eq!(
            store.authorize_signing(&identity, identity.expires_at_utc_s),
            Err(TrustError::IdentityExpired)
        );
        assert_eq!(
            store.authorize_signing(&identity, identity.trust_until_utc_s),
            Err(TrustError::TrustOutdated)
        );
        assert_eq!(
            store.authorize_signing(&identity, NOW - 1),
            Err(TrustError::TimeUncertain)
        );
    }

    #[test]
    fn revocations_and_unknown_authorities_block_new_signatures() {
        let signer = authority(0x11);
        let identity = signer.identity().expect("identity").clone();
        let mut store = TrustStore::new();
        store
            .install_anchor(TrustAnchor::from_identity(&identity), NOW)
            .expect("anchor");
        store.revoke(identity.fingerprint);
        assert_eq!(
            store.authorize_signing(&identity, NOW),
            Err(TrustError::IdentityRevoked)
        );

        let unknown = authority(0x22).identity().expect("identity").clone();
        assert_eq!(
            store.authorize_signing(&unknown, NOW),
            Err(TrustError::UnknownAuthority)
        );
    }

    #[test]
    fn sequence_rollback_and_same_sequence_conflict_are_refused() {
        let identity = authority(0x11).identity().expect("identity").clone();
        let mut store = TrustStore::new();
        let anchor = TrustAnchor::from_identity(&identity);
        store.install_anchor(anchor.clone(), NOW).expect("anchor");

        let mut lower = anchor.clone();
        lower.sequence = 0;
        assert_eq!(
            store.install_anchor(lower, NOW),
            Err(TrustError::SequenceRollback)
        );

        let mut conflicting = anchor;
        conflicting.trust_until_utc_s = conflicting.trust_until_utc_s.saturating_sub(1);
        assert_eq!(
            store.install_anchor(conflicting, NOW),
            Err(TrustError::SequenceConflict)
        );
    }

    #[test]
    fn historical_assessment_separates_revocation_expiry_and_trust() {
        let authority = authority(0x11);
        let identity = authority.identity().expect("identity").clone();
        let mut store = TrustStore::new();
        store
            .install_anchor(TrustAnchor::from_identity(&identity), NOW)
            .expect("anchor");
        let assessment = store.assess(&identity, NOW);
        assert_eq!(assessment.trust, "TRUSTED_TEST");
        assert_eq!(assessment.time, "TIME_VERIFIED");

        store.revoke(identity.fingerprint);
        let assessment = store.assess(&identity, NOW);
        assert_eq!(assessment.trust, "IDENTITY_REVOKED");

        let mut fresh_store = TrustStore::new();
        fresh_store
            .install_anchor(TrustAnchor::from_identity(&identity), NOW)
            .expect("fresh anchor");
        let outdated = fresh_store.assess(&identity, identity.trust_until_utc_s);
        assert_eq!(outdated.trust, "TRUST_OUTDATED");
        assert_eq!(outdated.freshness, "OUTDATED");
    }

    #[test]
    fn production_authority_is_unavailable_without_software_fallback() {
        let authority = UnavailableSigningAuthority;
        assert_eq!(
            authority.identity(),
            Err(TrustError::SigningAuthorityUnavailable)
        );
        assert_eq!(
            authority.sign(b"manifest"),
            Err(TrustError::SigningAuthorityUnavailable)
        );
    }

    #[test]
    fn recipient_binding_requires_an_independent_verified_channel() {
        let mut recipient = RecipientIdentity {
            fingerprint: [0x33; 32],
            role: RecipientRole::ExternalAuditor,
            binding_proof_ref: "proof-1".into(),
            bound_at_utc_s: NOW,
            channel: BindingChannel::IndependentVerified,
            status: RecipientStatus::Active,
        };
        assert!(recipient.validate_binding().is_ok());

        recipient.channel = BindingChannel::ImportedFile;
        assert_eq!(
            recipient.validate_binding(),
            Err(TrustError::RecipientUnbound)
        );

        recipient.channel = BindingChannel::IndependentVerified;
        recipient.binding_proof_ref.clear();
        assert_eq!(
            recipient.validate_binding(),
            Err(TrustError::RecipientUnbound)
        );

        recipient.binding_proof_ref = "proof-1".into();
        recipient.status = RecipientStatus::Revoked;
        assert_eq!(
            recipient.validate_binding(),
            Err(TrustError::RecipientRevoked)
        );

        recipient.status = RecipientStatus::Active;
        recipient.fingerprint = [0u8; 32];
        assert_eq!(
            recipient.validate_binding(),
            Err(TrustError::InvalidRecipient)
        );
    }
}
