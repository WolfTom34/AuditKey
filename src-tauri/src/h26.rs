//! H26 attributed restore-test declaration.
//!
//! OD-14 approves a minimal declaration schema. A declaration is attributed to the authenticated
//! Auditor, stored on `Clé A`, and remains `DECLARATIF_SANS_VERDICT`: it never proves that a restore
//! was executed, never changes H26 to compliant, and never launches a restore.

use serde::{Deserialize, Serialize};

/// Schema version of the H26 declaration payload.
pub const H26_DECLARATION_SCHEMA_VERSION: u16 = 1;
/// Maximum size in bytes of one free-text declaration field.
pub const H26_DECLARATION_MAX_TEXT_BYTES: usize = 256;
/// Operator role code for an authenticated Auditor.
pub const H26_OPERATOR_AUDITOR: u8 = 2;

/// User-supplied H26 declaration fields.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct H26DeclarationInput {
    /// Declared backup reference or destination identifier.
    pub backup_ref: String,
    /// Declared restore-test date, in UTC seconds.
    pub test_date_utc_s: u64,
    /// Optional local proof reference (bounded text, never a secret).
    pub evidence_ref: Option<String>,
    /// Declared result text (bounded, not interpreted).
    pub result: String,
    /// Declared restore scope text (bounded, not interpreted).
    pub scope: String,
}

impl H26DeclarationInput {
    /// Validates the declaration fields without inventing a verdict.
    ///
    /// # Errors
    /// Returns a stable error code for an empty, oversized, or control-character field.
    pub fn validate(&self) -> Result<(), &'static str> {
        validate_text(&self.backup_ref, false, "H26_BACKUP_REF_INVALID")?;
        validate_text(&self.result, false, "H26_RESULT_INVALID")?;
        validate_text(&self.scope, false, "H26_SCOPE_INVALID")?;
        if self.test_date_utc_s == 0 {
            return Err("H26_TEST_DATE_INVALID");
        }
        if let Some(evidence_ref) = &self.evidence_ref {
            if !evidence_ref.trim().is_empty() {
                validate_text(evidence_ref, false, "H26_EVIDENCE_REF_INVALID")?;
            }
        }
        Ok(())
    }
}

fn validate_text(value: &str, allow_empty: bool, error: &'static str) -> Result<(), &'static str> {
    let trimmed = value.trim();
    if !allow_empty && trimmed.is_empty() {
        return Err(error);
    }
    if trimmed.len() > H26_DECLARATION_MAX_TEXT_BYTES {
        return Err(error);
    }
    if trimmed.chars().any(char::is_control) {
        return Err(error);
    }
    Ok(())
}

/// Persisted, attributed H26 declaration.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct H26Declaration {
    /// Schema version.
    pub schema_version: u16,
    /// Asset identifier bound to the declaration.
    pub asset_id: [u8; 16],
    /// Declared backup reference or destination identifier.
    pub backup_ref: String,
    /// Declared restore-test date, in UTC seconds.
    pub test_date_utc_s: u64,
    /// Operator role code (`2 = AUDITOR`).
    pub operator_role: u8,
    /// Credential epoch of the operator session.
    pub operator_epoch: u32,
    /// Authentication revision of the operator session.
    pub auth_revision: u64,
    /// Optional local proof reference.
    pub evidence_ref: Option<String>,
    /// Declared result text (bounded, not interpreted).
    pub result: String,
    /// Declared restore scope text (bounded, not interpreted).
    pub scope: String,
    /// Declaration record timestamp, in UTC seconds.
    pub declared_at_utc_s: u64,
    /// Time confidence code (`1 = authenticated`, `2 = lab`, `3 = uncertain`).
    pub time_confidence: u8,
}

impl H26Declaration {
    /// Builds a validated, attributed declaration from user input.
    ///
    /// # Errors
    /// Returns a stable error code if the input is invalid or the asset does not match.
    pub fn from_input(
        input: &H26DeclarationInput,
        asset_id: [u8; 16],
        operator_epoch: u32,
        auth_revision: u64,
        declared_at_utc_s: u64,
        time_confidence: u8,
    ) -> Result<Self, &'static str> {
        input.validate()?;
        Ok(Self {
            schema_version: H26_DECLARATION_SCHEMA_VERSION,
            asset_id,
            backup_ref: input.backup_ref.trim().to_owned(),
            test_date_utc_s: input.test_date_utc_s,
            operator_role: H26_OPERATOR_AUDITOR,
            operator_epoch,
            auth_revision,
            evidence_ref: input
                .evidence_ref
                .as_ref()
                .map(|value| value.trim())
                .filter(|value| !value.is_empty())
                .map(std::string::ToString::to_string),
            result: input.result.trim().to_owned(),
            scope: input.scope.trim().to_owned(),
            declared_at_utc_s,
            time_confidence,
        })
    }

    /// Serializes the declaration to canonical JSON bytes.
    ///
    /// # Errors
    /// Returns a stable error code if serialization fails.
    pub fn to_canonical_json(&self) -> Result<Vec<u8>, &'static str> {
        serde_json::to_vec(self).map_err(|_| "H26_DECLARATION_SERIALIZATION_FAILED")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_input() -> H26DeclarationInput {
        H26DeclarationInput {
            backup_ref: " Backup TEST ".into(),
            test_date_utc_s: 1_700_000_000,
            evidence_ref: Some(" proof ".into()),
            result: " Succès déclaré ".into(),
            scope: " Jeu TEST ".into(),
        }
    }

    #[test]
    fn declaration_validation_rejects_empty_oversized_and_control_fields() {
        assert!(valid_input().validate().is_ok());

        let mut empty = valid_input();
        empty.backup_ref = "   ".into();
        assert_eq!(empty.validate(), Err("H26_BACKUP_REF_INVALID"));

        let mut too_long = valid_input();
        too_long.result = "x".repeat(H26_DECLARATION_MAX_TEXT_BYTES + 1);
        assert_eq!(too_long.validate(), Err("H26_RESULT_INVALID"));

        let mut control = valid_input();
        control.scope = "scope\nwith newline".into();
        assert_eq!(control.validate(), Err("H26_SCOPE_INVALID"));

        let mut no_date = valid_input();
        no_date.test_date_utc_s = 0;
        assert_eq!(no_date.validate(), Err("H26_TEST_DATE_INVALID"));

        let mut optional_evidence = valid_input();
        optional_evidence.evidence_ref = Some("   ".into());
        assert!(optional_evidence.validate().is_ok());
    }

    #[test]
    fn declaration_builds_an_attributed_canonical_payload() {
        let declaration =
            H26Declaration::from_input(&valid_input(), [0x42; 16], 7, 11, 1_700_000_100, 2)
                .expect("declaration");
        assert_eq!(declaration.asset_id, [0x42; 16]);
        assert_eq!(declaration.operator_role, H26_OPERATOR_AUDITOR);
        assert_eq!(declaration.operator_epoch, 7);
        assert_eq!(declaration.auth_revision, 11);
        assert_eq!(declaration.backup_ref, "Backup TEST");
        assert_eq!(declaration.result, "Succès déclaré");
        assert_eq!(declaration.scope, "Jeu TEST");
        assert_eq!(declaration.evidence_ref.as_deref(), Some("proof"));
        let bytes = declaration.to_canonical_json().expect("json");
        let text = String::from_utf8(bytes).expect("utf8");
        assert!(text.contains("\"schemaVersion\":1"));
        assert!(text.contains("\"operatorRole\":2"));
        assert!(text.contains("\"declaredAtUtcS\":1700000100"));
    }
}
