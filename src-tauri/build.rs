fn main() {
    // Only these commands exist for the web view. See rule 5 in CLAUDE.md
    // before adding one.
    let commands = &["current_snapshot", "pull", "saved_login", "forget_login"];
    let manifest = tauri_build::AppManifest::new().commands(commands);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}
