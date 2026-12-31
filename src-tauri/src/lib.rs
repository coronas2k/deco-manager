//! Thin shell around the interface: window, commands, events, saved login.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use deco_core::session::RecordStore;
use deco_core::{UiFoundDeco, UiSnapshot};
#[cfg(not(feature = "recorded-replies"))]
use deco_session::record::RecordFile;
use deco_session::{Command, Handle, SavedLogin, SavedLoginView, Shell};
use deco_session::{arguments, connect_command, disconnected, lock};
use tauri::async_runtime::{block_on, spawn, spawn_blocking};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
use tokio::time::timeout;

#[cfg(all(mobile, feature = "safe-writes"))]
compile_error!("safe-writes is for the desktop app only");

pub mod credentials;
#[cfg(feature = "recorded-replies")]
mod recorded;
#[cfg(all(test, target_os = "linux", not(feature = "recorded-replies")))]
mod window_test;

use credentials::LoginStore;
#[cfg(not(test))]
use credentials::SystemStore;
/// No test touches the login store of the system.
#[cfg(test)]
use credentials::tests::FakeStore as SystemStore;

/// Event that carries a new `UiSnapshot` to the interface.
const SNAPSHOT_EVENT: &str = "snapshot";

/// Time for the router to say goodbye before the app closes.
const CLOSING_TIME: Duration = Duration::from_secs(5);

#[cfg(not(feature = "recorded-replies"))]
type Deco = pydeco::Router;
#[cfg(feature = "recorded-replies")]
type Deco = recorded::Recorded;

type Logins = Arc<LoginStore<SystemStore>>;

/// What the interface sees, also when it asks before the first event.
struct Shown(Mutex<UiSnapshot>);

struct Closing {
    /// The session with the router has ended.
    done: AtomicBool,
}

/// Connects the session to the window and the login store.
struct AppShell {
    app: AppHandle,
    logins: Logins,
}

impl Shell for AppShell {
    fn show(&self, snapshot: UiSnapshot) {
        *lock(&self.app.state::<Shown>().0) = snapshot.clone();
        // It fails only without a window, and then there is nobody to tell.
        let _ = self.app.emit(SNAPSHOT_EVENT, snapshot);
    }

    #[cfg(desktop)]
    fn visible(&self) -> bool {
        self.app.get_webview_window("main").is_some_and(|window| {
            window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(true)
        })
    }

    /// A phone app that left the screen has told the session so.
    #[cfg(mobile)]
    fn visible(&self) -> bool {
        true
    }

    fn save_login(
        &self,
        login: SavedLogin,
        ticket: u64,
    ) -> impl Future<Output = bool> + Send + 'static {
        let logins = Arc::clone(&self.logins);
        let saved = spawn_blocking(move || {
            // The recording has no account that could be saved.
            cfg!(feature = "recorded-replies") || logins.save(login, ticket).is_ok()
        });
        async move { saved.await.unwrap_or(false) }
    }
}

#[tauri::command]
fn current_snapshot(shown: State<Shown>) -> UiSnapshot {
    lock(&shown.0).clone()
}

/// Reads what is due. Always ends in a `snapshot` event.
#[tauri::command]
async fn pull(session: State<'_, Handle>) -> Result<(), String> {
    Ok(session.send(Command::Pull).await?)
}

/// Returns once the attempt is accepted. The result arrives as snapshots.
/// Without a password it uses the saved login.
#[tauri::command]
async fn connect(
    session: State<'_, Handle>,
    logins: State<'_, Logins>,
    host: String,
    email: String,
    password: Option<String>,
) -> Result<(), String> {
    let saved = load(&logins);
    let command = connect_command(&host, &email, password, logins.ticket(), saved).await?;
    Ok(session.send(command).await?)
}

/// Ends the session and clears the data. The saved login stays.
#[tauri::command]
async fn disconnect(session: State<'_, Handle>) -> Result<(), String> {
    Ok(session.send(Command::Disconnect).await?)
}

/// Searches the local network. Sends no password.
#[tauri::command]
async fn discover(router: State<'_, Arc<Deco>>) -> Result<Vec<UiFoundDeco>, String> {
    Ok(deco_session::discover(router.inner().as_ref()).await?)
}

/// Hands the session to the TP-Link app, or frees it because a phone app left
/// the screen (`background`).
#[tauri::command]
async fn pause_session(session: State<'_, Handle>, background: bool) -> Result<(), String> {
    let command = if background {
        Command::Leave
    } else {
        Command::Pause
    };
    Ok(session.send(command).await?)
}

#[tauri::command]
async fn resume_session(session: State<'_, Handle>) -> Result<(), String> {
    Ok(session.send(Command::Resume).await?)
}

/// Trusts the new key of the Deco, if it is still the one the user saw.
#[tauri::command]
async fn trust_host_key(session: State<'_, Handle>, fingerprint: String) -> Result<(), String> {
    let fingerprint = arguments::fingerprint(fingerprint)?;
    Ok(session.send(Command::Trust(fingerprint)).await?)
}

/// The saved address and email. The password stays in Rust.
#[tauri::command]
async fn saved_login(logins: State<'_, Logins>) -> Result<Option<SavedLoginView>, String> {
    Ok(load(&logins).await.map(SavedLoginView::from))
}

/// An unlock prompt can block the call, so it must not hold the main thread.
async fn load(logins: &Logins) -> Option<SavedLogin> {
    #[cfg(feature = "recorded-replies")]
    {
        let _ = logins;
        Some(recorded::login())
    }
    #[cfg(not(feature = "recorded-replies"))]
    {
        let logins = Arc::clone(logins);
        let login = spawn_blocking(move || logins.load()).await;
        login.unwrap_or_default()
    }
}

#[tauri::command]
async fn forget_login(logins: State<'_, Logins>) -> Result<(), String> {
    if cfg!(feature = "recorded-replies") {
        return Ok(());
    }
    let logins = Arc::clone(&logins);
    match spawn_blocking(move || logins.forget()).await {
        Ok(result) => result.map_err(|error| error.to_string()),
        Err(_) => Err(credentials::StoreError::Failed.to_string()),
    }
}

/// What is known about the status light and its change. Asks the Deco nothing.
#[cfg(feature = "safe-writes")]
#[tauri::command]
async fn light_state(session: State<'_, Handle>) -> Result<deco_session::LightState, String> {
    let (sender, light) = tokio::sync::oneshot::channel();
    session.send(Command::Light(sender)).await?;
    light
        .await
        .map_err(|_| deco_session::text::CLOSING.to_owned())
}

/// The switch for changes. It is off at every start.
#[cfg(feature = "safe-writes")]
#[tauri::command]
async fn allow_changes(session: State<'_, Handle>, allowed: bool) -> Result<(), String> {
    Ok(session.send(Command::AllowChanges(allowed)).await?)
}

/// Sends one change at most. An error means that nothing was sent; the result is
/// in `light_state`. `seen` is the answer that was on the screen.
#[cfg(feature = "safe-writes")]
#[tauri::command]
async fn set_night_mode(session: State<'_, Handle>, on: bool, seen: String) -> Result<(), String> {
    let seen = arguments::light_reply(&seen)?;
    Ok(session.send(Command::NightMode { on, seen }).await?)
}

/// The user has looked at the unclear change with this time.
#[cfg(feature = "safe-writes")]
#[tauri::command]
async fn clear_change(session: State<'_, Handle>, since_ms: u64) -> Result<(), String> {
    Ok(session.send(Command::ForgiveChange(since_ms)).await?)
}

/// Starts the session and, with a saved login, one sign-in. The login store can
/// wait for the user, so the session does not wait for the store.
fn start(
    app: &AppHandle,
    router: Arc<Deco>,
    logins: Logins,
    records: impl RecordStore + Send + 'static,
) {
    let shell = AppShell {
        app: app.clone(),
        logins: Arc::clone(&logins),
    };
    let (session, task) = deco_session::session(Arc::clone(&router), records, shell);

    app.manage(Shown(Mutex::new(disconnected())));
    app.manage(Closing {
        done: AtomicBool::new(false),
    });
    app.manage(router);
    app.manage(Arc::clone(&logins));
    app.manage(session.clone());

    spawn(task.run());
    spawn(async move {
        if let Some(login) = load(&logins).await {
            // A lock refuses it, and the snapshot says so.
            let _ = session.send(Command::Start(login)).await;
        }
    });
}

#[cfg(feature = "recorded-replies")]
fn record_store(_: &AppHandle) -> recorded::MemoryRecord {
    recorded::MemoryRecord::default()
}

#[cfg(not(feature = "recorded-replies"))]
fn record_store(app: &AppHandle) -> RecordFile {
    let folder = app.path().app_data_dir().ok();
    RecordFile::new(folder)
}

/// The router has one session. It has to be free when the app is gone.
fn on_event(app: &AppHandle, event: RunEvent) {
    let done = || app.state::<Closing>().done.load(Ordering::SeqCst);
    match event {
        RunEvent::ExitRequested { code, api, .. } if !done() => {
            api.prevent_exit();
            let app = app.clone();
            spawn(async move {
                let session = app.state::<Handle>().inner().clone();
                let _ = timeout(CLOSING_TIME, session.send(Command::Stop)).await;
                app.state::<Closing>().done.store(true, Ordering::SeqCst);
                app.exit(code.unwrap_or_default());
            });
        }
        // Some ways to quit skip the request, for example Quit in the macOS menu.
        RunEvent::Exit if !done() => {
            let session = app.state::<Handle>().inner().clone();
            let _ = block_on(async { timeout(CLOSING_TIME, session.send(Command::Stop)).await });
        }
        // In case the page did not notice that it is hidden. iOS also sends this
        // for its own questions, so there only the page counts.
        #[cfg(target_os = "android")]
        RunEvent::WindowEvent {
            event: tauri::WindowEvent::Suspended,
            ..
        } => drop(app.state::<Handle>().post(Command::Suspended)),
        #[cfg(target_os = "android")]
        RunEvent::WindowEvent {
            event: tauri::WindowEvent::Resumed,
            ..
        } => drop(app.state::<Handle>().post(Command::Resumed)),
        _ => {}
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    app(builder, Deco::default(), Logins::default(), record_store).run(on_event);
}

fn app<R: RecordStore + Send + 'static>(
    builder: tauri::Builder<tauri::Wry>,
    router: Deco,
    logins: Logins,
    records: impl FnOnce(&AppHandle) -> R + Send + 'static,
) -> tauri::App {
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
            let app = app.handle();
            start(app, Arc::new(router), logins, records(app));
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
            forget_login,
            #[cfg(feature = "safe-writes")]
            light_state,
            #[cfg(feature = "safe-writes")]
            allow_changes,
            #[cfg(feature = "safe-writes")]
            set_night_mode,
            #[cfg(feature = "safe-writes")]
            clear_change
        ])
        .build(tauri::generate_context!())
        .expect("error while starting Deco")
}
