fn main() {
    // Only these commands exist for the web view. See rule 5 in CLAUDE.md
    // before adding one.
    let mut commands = vec![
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
    ];
    // tauri.trial.conf.json allows it. No capability file does.
    if std::env::var_os("CARGO_FEATURE_SAFE_WRITES").is_some() {
        commands.extend([
            "light_state",
            "allow_changes",
            "set_night_mode",
            "clear_change",
        ]);
    }
    let manifest = tauri_build::AppManifest::new().commands(commands.leak());
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}
