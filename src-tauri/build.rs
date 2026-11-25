fn main() {
    let attributes =
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
            "create_mission",
            "open_mission",
            "get_projection",
            "dispatch_ui_event",
            "submit_secret_ui",
            "open_secret_window",
            "read_handover_code",
            "read_export_secret",
            "ask_alfred",
            "inject_lab_incident",
            "get_capability_manifest",
            "verify_export_axes",
            "deliver_export_package",
            "run_f1_replay",
        ]));
    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
