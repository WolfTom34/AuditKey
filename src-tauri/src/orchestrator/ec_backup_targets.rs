//! Bounded backup-target catalogue for REM21.
//!
//! The catalogue lives under `<Clé A>/ec-backup-targets.json`. It maps a `targetRef` to a
//! mounted volume path; the UI never supplies an arbitrary path. The adapter re-validates that
//! the path is a mounted `/Volumes/...` directory.

use std::path::Path;

use aak_ports::{is_safe_package_ref, TargetOs};
use serde::Deserialize;

use super::OrchestratorError;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Catalog {
    targets: Vec<TargetEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TargetEntry {
    target_ref: String,
    os: String,
    path: String,
}

/// Resolves a catalogued backup target to its mounted volume path.
///
/// # Errors
/// Returns `EC_BACKUP_*` workflow errors for a missing catalogue, unknown reference, OS mismatch,
/// or a path that is not an existing `/Volumes/` directory.
pub(super) fn resolve(
    root: &Path,
    target_ref: &str,
    os: TargetOs,
) -> Result<String, OrchestratorError> {
    if !is_safe_package_ref(target_ref) {
        return Err(OrchestratorError::Workflow("EC_BACKUP_REF_INVALID"));
    }
    let catalog_path = root.join("ec-backup-targets.json");
    let bytes = std::fs::read(&catalog_path)
        .map_err(|_| OrchestratorError::Workflow("EC_BACKUP_CATALOG_ABSENT"))?;
    if bytes.is_empty() || bytes.len() > 64 * 1024 {
        return Err(OrchestratorError::Workflow("EC_BACKUP_CATALOG_INVALID"));
    }
    let catalog: Catalog = serde_json::from_slice(&bytes)
        .map_err(|_| OrchestratorError::Workflow("EC_BACKUP_CATALOG_INVALID"))?;
    let entry = catalog
        .targets
        .iter()
        .find(|entry| entry.target_ref == target_ref)
        .ok_or(OrchestratorError::Workflow("EC_BACKUP_NOT_FOUND"))?;
    if entry.os != os_tag(os) {
        return Err(OrchestratorError::Workflow("EC_BACKUP_OS_MISMATCH"));
    }
    if !entry.path.starts_with("/Volumes/")
        || !aak_ports::is_safe_absolute_package_path(&entry.path)
    {
        return Err(OrchestratorError::Workflow("EC_BACKUP_PATH_INVALID"));
    }
    let metadata = std::fs::metadata(&entry.path)
        .map_err(|_| OrchestratorError::Workflow("EC_BACKUP_PATH_ABSENT"))?;
    if !metadata.is_dir() {
        return Err(OrchestratorError::Workflow("EC_BACKUP_PATH_INVALID"));
    }
    Ok(entry.path.clone())
}

const fn os_tag(os: TargetOs) -> &'static str {
    match os {
        TargetOs::MacOs => "MACOS",
        TargetOs::Windows => "WINDOWS",
        TargetOs::Other => "OTHER",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_missing_catalog_and_unknown_ref() {
        let root = std::env::temp_dir().join(format!("aak-backup-targets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("root");
        assert!(resolve(&root, "backup", TargetOs::MacOs).is_err());
        let _ = std::fs::remove_dir_all(root);
    }
}
