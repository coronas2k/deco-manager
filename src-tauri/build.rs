fn main() {
    // Only these commands exist for the web view. See rule 5 in CLAUDE.md
    // before adding one.
    let commands = &[
        "current_snapshot",
        "pull",
        "connect",
        "disconnect",
        "discover",
        "pause_session",
        "resume_session",
        "trust_host_key",
        "saved_login",
        "forget_login",
        "setting_state",
        "change_setting",
        "apply_change",
        "clear_change",
    ];
    let manifest = tauri_build::AppManifest::new().commands(commands);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}
