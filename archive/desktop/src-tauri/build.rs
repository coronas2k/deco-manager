fn main() {
    let attrs =
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
            "connect",
            "disconnect",
            "pull",
            "discover",
            "set_client_filter",
            "saved_login",
            "current_snapshot",
            "forget_login",
        ]));
    tauri_build::try_build(attrs).expect("failed to run tauri-build");
}
