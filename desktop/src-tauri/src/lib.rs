use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

mod credentials;

use deco_desktop::api::CallRecord;
use deco_desktop::dto::UiSnapshot;
use deco_desktop::state::{ConnState, NetData};
use deco_desktop::worker::{self, Cmd, Ev};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Clone, Serialize)]
pub struct FoundUnit {
    pub ip: String,
    pub ssid: String,
}

struct MeshHub {
    cmd_tx: Sender<Cmd>,
    conn: Mutex<ConnState>,
    net: Mutex<NetData>,
    log: Mutex<Vec<CallRecord>>,
    discover_wait: Mutex<Option<Sender<Vec<FoundUnit>>>>,
    /// Login waiting for a successful SSH session before it is written to the keychain.
    pending: Mutex<Option<credentials::SavedLogin>>,
}

#[derive(Serialize)]
struct SavedLoginView {
    host: String,
    email: String,
}

fn emit_snapshot(app: &AppHandle, hub: &MeshHub) {
    let conn = hub
        .conn
        .lock()
        .map(|c| c.clone())
        .unwrap_or(ConnState::Disconnected);
    let net = hub.net.lock().map(|n| n.clone()).unwrap_or_default();
    let log = hub.log.lock().map(|l| l.clone()).unwrap_or_default();
    let (status, host, err) = worker::conn_for_snapshot(&conn);
    let snap = UiSnapshot::from_net_with_log(&net, &status, &host, err.as_deref(), &log);
    let _ = app.emit("snapshot", &snap);
}

fn send_cmd(hub: &MeshHub, cmd: Cmd) -> Result<(), String> {
    hub.cmd_tx.send(cmd).map_err(|e| e.to_string())
}

#[tauri::command]
fn connect(
    host: String,
    email: String,
    account_password: String,
    hub: State<Arc<MeshHub>>,
) -> Result<(), String> {
    let host = host.trim().to_string();
    let email = email.trim().to_string();
    if host.is_empty() || email.is_empty() {
        return Err("Enter the Deco address and account email.".into());
    }
    let password = if account_password.is_empty() {
        match credentials::load() {
            Some(saved) if saved.host == host && saved.email == email => saved.password,
            _ => return Err("Enter the account password.".into()),
        }
    } else {
        account_password
    };
    {
        let mut pending = hub.pending.lock().map_err(|e| e.to_string())?;
        *pending = Some(credentials::SavedLogin {
            host: host.clone(),
            email: email.clone(),
            password: password.clone(),
        });
    }
    if let Err(err) = send_cmd(
        &hub,
        Cmd::Connect {
            host,
            email,
            account_password: password,
        },
    ) {
        if let Ok(mut pending) = hub.pending.lock() {
            pending.take();
        }
        return Err(err);
    }
    Ok(())
}

#[tauri::command]
fn saved_login() -> Option<SavedLoginView> {
    credentials::load().map(|login| SavedLoginView {
        host: login.host,
        email: login.email,
    })
}

#[tauri::command]
fn disconnect(hub: State<Arc<MeshHub>>) -> Result<(), String> {
    send_cmd(&hub, Cmd::Disconnect)
}

#[tauri::command]
fn pull(hub: State<Arc<MeshHub>>) -> Result<(), String> {
    send_cmd(&hub, Cmd::Pull)
}

#[tauri::command]
fn discover(hub: State<Arc<MeshHub>>) -> Result<Vec<FoundUnit>, String> {
    let (tx, rx) = mpsc::channel();
    {
        let mut wait = hub.discover_wait.lock().map_err(|e| e.to_string())?;
        if wait.is_some() {
            return Err("discover already in progress".into());
        }
        *wait = Some(tx);
    }
    send_cmd(&hub, Cmd::Discover)?;
    match rx.recv_timeout(Duration::from_secs(120)) {
        Ok(units) => Ok(units),
        Err(mpsc::RecvTimeoutError::Timeout) => {
            if let Ok(mut wait) = hub.discover_wait.lock() {
                *wait = None;
            }
            Err("discover timed out".into())
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => Err("worker stopped".into()),
    }
}

#[tauri::command]
fn set_client_filter(mac: String, hub: State<Arc<MeshHub>>) -> Result<(), String> {
    send_cmd(&hub, Cmd::SetClientFilter { mac })
}

fn run_event_bridge(app: AppHandle, ev_rx: Receiver<Ev>, hub: Arc<MeshHub>) {
    while let Ok(ev) = ev_rx.recv() {
        match ev {
            Ev::Status(s) => {
                let disconnected = matches!(s, ConnState::Disconnected);
                let connected = matches!(s, ConnState::Connected { .. });
                let failed = matches!(
                    s,
                    ConnState::Failed { .. } | ConnState::WrongPassword { .. } | ConnState::Locked
                );
                if connected {
                    if let Ok(mut pending) = hub.pending.lock() {
                        if let Some(login) = pending.take() {
                            if credentials::save(&login).is_err() {
                                eprintln!("could not store the Deco login in the keychain");
                            }
                        }
                    }
                } else if failed {
                    if let Ok(mut pending) = hub.pending.lock() {
                        pending.take();
                    }
                }
                if let Ok(mut c) = hub.conn.lock() {
                    *c = s;
                }
                if disconnected {
                    if let Ok(mut net) = hub.net.lock() {
                        *net = NetData::default();
                    }
                    if let Ok(mut log) = hub.log.lock() {
                        log.clear();
                    }
                }
                emit_snapshot(&app, &hub);
            }
            Ev::Snapshot(data, log) => {
                if let Ok(mut net) = hub.net.lock() {
                    *net = *data;
                }
                if let Ok(mut stored) = hub.log.lock() {
                    *stored = log;
                }
                emit_snapshot(&app, &hub);
            }
            Ev::Found(found) => {
                let units: Vec<FoundUnit> = found
                    .into_iter()
                    .map(|f| FoundUnit {
                        ip: f.ip,
                        ssid: f.ssid,
                    })
                    .collect();
                if let Ok(mut wait) = hub.discover_wait.lock() {
                    if let Some(reply) = wait.take() {
                        let _ = reply.send(units);
                    }
                }
            }
            Ev::TmpStatus(_) | Ev::Note(_) | Ev::CallLog(_) => {}
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>();
            let (ev_tx, ev_rx) = mpsc::channel::<Ev>();

            std::thread::spawn(move || worker::worker(cmd_rx, ev_tx));

            let hub = Arc::new(MeshHub {
                cmd_tx,
                conn: Mutex::new(ConnState::Disconnected),
                net: Mutex::new(NetData::default()),
                log: Mutex::new(Vec::new()),
                discover_wait: Mutex::new(None),
                pending: Mutex::new(None),
            });

            let bridge_hub = Arc::clone(&hub);
            let app_handle = app.handle().clone();
            std::thread::spawn(move || run_event_bridge(app_handle, ev_rx, bridge_hub));

            if let Some(login) = credentials::load() {
                let _ = hub.cmd_tx.send(Cmd::Connect {
                    host: login.host,
                    email: login.email,
                    account_password: login.password,
                });
            }

            app.manage(hub);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            connect,
            disconnect,
            pull,
            discover,
            set_client_filter,
            saved_login
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
