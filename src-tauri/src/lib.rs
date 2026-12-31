//! Thin shell around the interface: window, commands, events, saved login.

use std::sync::{Arc, Mutex};

use deco_core::{UiFoundDeco, UiSnapshot};
use tauri::{AppHandle, Emitter, Manager, State, async_runtime::spawn_blocking};

pub mod credentials;
#[cfg(feature = "recorded-replies")]
mod recorded;

use credentials::{LoginStore, SavedLoginView, SystemStore};

/// Event that carries a new `UiSnapshot` to the interface.
const SNAPSHOT_EVENT: &str = "snapshot";

struct Session {
    snapshot: Mutex<UiSnapshot>,
}

type Logins = Arc<LoginStore<SystemStore>>;

#[cfg(any(test, not(feature = "recorded-replies")))]
fn disconnected() -> UiSnapshot {
    UiSnapshot::from_net(
        &deco_core::NetData::default(),
        "disconnected",
        "",
        None,
        Vec::new(),
    )
}

fn first_snapshot() -> UiSnapshot {
    #[cfg(feature = "recorded-replies")]
    return recorded::snapshot();
    #[cfg(not(feature = "recorded-replies"))]
    disconnected()
}

/// Reads the router once more. The connection is not written yet, so only a
/// build with `recorded-replies` has something to read.
fn read_again() -> Result<UiSnapshot, String> {
    #[cfg(feature = "recorded-replies")]
    return Ok(recorded::snapshot());
    #[cfg(not(feature = "recorded-replies"))]
    Err(NOT_CONNECTED.into())
}

#[tauri::command]
fn current_snapshot(session: State<Session>) -> UiSnapshot {
    lock(&session.snapshot).clone()
}

#[tauri::command]
fn pull(app: AppHandle, session: State<Session>) -> Result<(), String> {
    let snapshot = read_again()?;
    *lock(&session.snapshot) = snapshot.clone();
    app.emit(SNAPSHOT_EVENT, snapshot)
        .map_err(|_| "The window could not be updated.".into())
}

const NOT_CONNECTED: &str = "Not connected to a Deco.";

/// Returns once the attempt is accepted. The result arrives as snapshots.
/// Without a password it uses the saved login.
#[tauri::command]
async fn connect(host: String, email: String, password: Option<String>) -> Result<(), String> {
    drop((host, email, password));
    Err(NOT_CONNECTED.into())
}

/// Ends the session and clears the data. The saved login stays.
#[tauri::command]
async fn disconnect() -> Result<(), String> {
    Err(NOT_CONNECTED.into())
}

/// Searches the local network. Sends no password.
#[tauri::command]
async fn discover() -> Result<Vec<UiFoundDeco>, String> {
    Err(NOT_CONNECTED.into())
}

/// Hands the session to the TP-Link app, or frees it because a phone app left
/// the screen (`background`).
#[tauri::command]
async fn pause_session(background: bool) -> Result<(), String> {
    let _ = background;
    Err(NOT_CONNECTED.into())
}

#[tauri::command]
async fn resume_session() -> Result<(), String> {
    Err(NOT_CONNECTED.into())
}

/// Trusts the new key of the Deco, if it is still the one the user saw.
#[tauri::command]
async fn trust_host_key(fingerprint: String) -> Result<(), String> {
    drop(fingerprint);
    Err(NOT_CONNECTED.into())
}

/// The saved address and email. The password stays in Rust.
#[tauri::command]
async fn saved_login(logins: State<'_, Logins>) -> Result<Option<SavedLoginView>, String> {
    let logins = Arc::clone(&logins);
    // An unlock prompt can block the call, so it must not hold the main thread.
    let login = spawn_blocking(move || logins.load()).await;
    Ok(login.unwrap_or_default().map(SavedLoginView::from))
}

#[tauri::command]
async fn forget_login(logins: State<'_, Logins>) -> Result<(), String> {
    let logins = Arc::clone(&logins);
    match spawn_blocking(move || logins.forget()).await {
        Ok(result) => result.map_err(|error| error.to_string()),
        Err(_) => Err(credentials::StoreError::Failed.to_string()),
    }
}

/// A panic while the lock was held cannot leave half a snapshot behind.
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();

    // Single instance has to be the first plugin.
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build());

    builder
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(Session {
                snapshot: Mutex::new(first_snapshot()),
            });
            app.manage::<Logins>(Arc::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            current_snapshot,
            pull,
            connect,
            disconnect,
            discover,
            pause_session,
            resume_session,
            trust_host_key,
            saved_login,
            forget_login
        ])
        .run(tauri::generate_context!())
        .expect("error while running Deco");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_start_claims_nothing() {
        let snapshot = disconnected();
        assert_eq!(snapshot.status, "disconnected");
        assert_eq!(snapshot.internet, "unreported");
        assert!(!snapshot.units_reported && !snapshot.clients_reported);
    }

    /// A read without a parser would be a request whose reply is thrown away.
    #[test]
    fn every_read_has_a_parser() {
        for read in pydeco::Read::ALL {
            let mut net = deco_core::NetData::default();
            let empty = serde_json::json!({});
            assert!(
                deco_core::apply_reply(&mut net, read.name(), &empty),
                "{read:?}"
            );
        }
    }
}
