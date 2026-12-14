#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

use aak_order_keygen::{
    encrypted_identity_base64, generate_order_key, is_safe_order_id, write_recovery_bundle,
};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use tauri::{Manager, State};

/// Files and values returned to the helper UI after generation.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct GeneratedBundle {
    public_key: String,
    password: String,
    encrypted_identity_b64: String,
    output_dir: String,
    recovery_path: String,
    identity_path: String,
}

/// Result returned after a successful one-time upload.
#[derive(serde::Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct UploadOutcome {
    message: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct UploadPayload<'a> {
    order_id: &'a str,
    public_key: &'a str,
    encrypted_identity_b64: &'a str,
    helper_version: &'a str,
}

#[tauri::command]
fn generate_bundle(
    app: tauri::AppHandle,
    state: State<'_, Mutex<Option<PathBuf>>>,
    order_id: String,
) -> Result<GeneratedBundle, String> {
    if !is_safe_order_id(&order_id) {
        return Err("Identifiant de commande invalide.".to_owned());
    }

    let base = app
        .path()
        .download_dir()
        .or_else(|_| app.path().home_dir())
        .map_err(|_| "Dossier de téléchargement introuvable.".to_owned())?;
    let output_dir = base.join(format!("AAK-Order-{order_id}"));

    let key = generate_order_key().map_err(|error| format!("Génération impossible : {error}"))?;
    let paths = write_recovery_bundle(&output_dir, &order_id, &key)
        .map_err(|error| format!("Écriture impossible : {error}"))?;
    let encrypted_identity_b64 = encrypted_identity_base64(&key);

    *state
        .lock()
        .map_err(|_| "État interne indisponible.".to_owned())? = Some(output_dir.clone());

    Ok(GeneratedBundle {
        public_key: key.public_key.clone(),
        password: key.password.to_string(),
        encrypted_identity_b64,
        output_dir: output_dir.display().to_string(),
        recovery_path: paths.recovery.display().to_string(),
        identity_path: paths.identity.display().to_string(),
    })
}

#[tauri::command]
async fn upload_bundle(
    order_id: String,
    public_key: String,
    encrypted_identity_b64: String,
    token: String,
) -> Result<UploadOutcome, String> {
    if !is_safe_order_id(&order_id) {
        return Err("Identifiant de commande invalide.".to_owned());
    }
    if !validate_token(&token) {
        return Err("Code d'envoi invalide.".to_owned());
    }
    if !validate_public_key(&public_key) {
        return Err("Clé publique invalide.".to_owned());
    }
    if !validate_encrypted_identity_b64(&encrypted_identity_b64) {
        return Err("Identité chiffrée invalide.".to_owned());
    }

    let url = upload_url()?;
    let endpoint = reqwest::Url::parse(&url).map_err(|_| "URL d'envoi invalide.".to_owned())?;
    if endpoint.scheme() != "https" {
        return Err("L'envoi au site exige HTTPS.".to_owned());
    }

    let payload = UploadPayload {
        order_id: &order_id,
        public_key: &public_key,
        encrypted_identity_b64: &encrypted_identity_b64,
        helper_version: env!("CARGO_PKG_VERSION"),
    };
    let body = serde_json::to_vec(&payload).map_err(|_| "Données d'envoi invalides.".to_owned())?;
    if body.len() > 8 * 1024 {
        return Err("Données d'envoi trop volumineuses.".to_owned());
    }

    let client = reqwest::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| "Client HTTPS indisponible.".to_owned())?;
    let response = client
        .post(endpoint)
        .bearer_auth(token)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body)
        .send()
        .await
        .map_err(|error| format!("Envoi impossible : {error}"))?;

    upload_status_outcome(response.status().as_u16())
}

/// Maps the site's HTTP status to the helper outcome without any network dependency.
fn upload_status_outcome(status: u16) -> Result<UploadOutcome, String> {
    match status {
        200 | 201 | 204 => Ok(UploadOutcome {
            message: "Clé publique envoyée au site.".to_owned(),
        }),
        401 | 403 => Err("Code d'envoi invalide, expiré ou déjà utilisé.".to_owned()),
        409 => Err("Commande incohérente avec le code d'envoi.".to_owned()),
        413 => Err("Données d'envoi trop volumineuses.".to_owned()),
        other => Err(format!("Le site a refusé l'envoi (HTTP {other}).")),
    }
}

#[tauri::command]
fn open_last_folder(state: State<'_, Mutex<Option<PathBuf>>>) -> Result<(), String> {
    let path = state
        .lock()
        .map_err(|_| "État interne indisponible.".to_owned())?
        .clone()
        .ok_or_else(|| "Aucun dossier généré.".to_owned())?;

    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(target_os = "linux")]
    let program = "xdg-open";

    Command::new(program)
        .arg(&path)
        .spawn()
        .map_err(|error| format!("Ouverture du dossier impossible : {error}"))?;
    Ok(())
}

fn upload_url() -> Result<String, String> {
    const COMPILED: Option<&str> = option_env!("AAK_ORDER_UPLOAD_URL");
    std::env::var("AAK_ORDER_UPLOAD_URL")
        .ok()
        .filter(|value| !value.is_empty())
        .or_else(|| COMPILED.map(str::to_owned))
        .ok_or_else(|| {
            "Envoi au site non configuré. Copiez la clé publique et collez-la sur le site."
                .to_owned()
        })
}

fn validate_token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 512
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.' | '~')
        })
}

fn validate_public_key(value: &str) -> bool {
    value.starts_with("age1")
        && value.len() <= 128
        && value
            .chars()
            .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
}

fn validate_encrypted_identity_b64(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 4096
        && STANDARD.decode(value).is_ok_and(|bytes| !bytes.is_empty())
}

fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(None::<PathBuf>))
        .invoke_handler(tauri::generate_handler![
            generate_bundle,
            upload_bundle,
            open_last_folder
        ])
        .run(tauri::generate_context!())
        .expect("failed to run AAK Order Helper");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encrypted_identity() -> String {
        STANDARD.encode([7u8; 256])
    }

    #[test]
    fn tokens_are_bounded() {
        assert!(validate_token("abcDEF0123-_.~"));
        assert!(!validate_token(""));
        assert!(!validate_token("has space"));
        assert!(!validate_token(&"a".repeat(513)));
    }

    #[test]
    fn public_keys_are_bounded() {
        assert!(validate_public_key(&format!("age1{}", "q".repeat(58))));
        assert!(!validate_public_key("not-a-key"));
        assert!(!validate_public_key("age1UPPER"));
    }

    #[test]
    fn encrypted_identity_is_base64() {
        assert!(validate_encrypted_identity_b64(&encrypted_identity()));
        assert!(!validate_encrypted_identity_b64("not base64"));
        assert!(!validate_encrypted_identity_b64(""));
    }

    #[test]
    fn upload_payload_contains_only_public_material() {
        let payload = UploadPayload {
            order_id: "ORDER-1",
            public_key: "age1qqqq",
            encrypted_identity_b64: &encrypted_identity(),
            helper_version: "0.1.0",
        };
        let json = serde_json::to_string(&payload).expect("json");
        assert!(json.contains("\"orderId\":\"ORDER-1\""));
        assert!(json.contains("\"publicKey\":\"age1qqqq\""));
        assert!(!json.contains("password"));
        assert!(!json.contains("AGE-SECRET-KEY"));
    }

    #[test]
    fn order_ids_are_reused_from_the_library() {
        assert!(is_safe_order_id("ORDER-1"));
        assert!(!is_safe_order_id("bad id"));
    }

    #[test]
    fn upload_status_mapping_is_explicit() {
        for status in [200, 201, 204] {
            assert!(upload_status_outcome(status).is_ok(), "{status}");
        }
        for (status, fragment) in [
            (401, "invalide"),
            (403, "invalide"),
            (409, "incohérente"),
            (413, "volumineuses"),
        ] {
            let error = upload_status_outcome(status).expect_err("refused status");
            assert!(error.contains(fragment), "{status}: {error}");
        }
        let other = upload_status_outcome(500).expect_err("other status");
        assert!(other.contains("HTTP 500"), "{other}");
    }
}
