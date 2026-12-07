#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

use aak_order_keygen::{generate_order_key, is_safe_order_id, write_recovery_bundle};
use tauri::{Manager, State};

/// Files and values returned to the helper UI after generation.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct GeneratedBundle {
    public_key: String,
    password: String,
    output_dir: String,
    recovery_path: String,
    identity_path: String,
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

    *state
        .lock()
        .map_err(|_| "État interne indisponible.".to_owned())? = Some(output_dir.clone());

    Ok(GeneratedBundle {
        public_key: key.public_key.clone(),
        password: key.password.to_string(),
        output_dir: output_dir.display().to_string(),
        recovery_path: paths.recovery.display().to_string(),
        identity_path: paths.identity.display().to_string(),
    })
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

fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(None::<PathBuf>))
        .invoke_handler(tauri::generate_handler![generate_bundle, open_last_folder])
        .run(tauri::generate_context!())
        .expect("failed to run AAK Order Helper");
}
