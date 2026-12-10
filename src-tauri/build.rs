fn main() {
    let attributes =
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
            "runtime_profile",
            "create_mission",
            "open_mission",
            "list_missions",
            "set_next_audit_due",
            "archive_mission",
            "purge_mission",
            "get_projection",
            "dispatch_ui_event",
            "submit_secret_ui",
            "submit_key_passphrase",
            "open_secret_window",
            "read_handover_code",
            "read_export_secret",
            "ask_alfred",
            "get_capability_manifest",
            "verify_export_axes",
            "deliver_export_package",
        ]));
    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
