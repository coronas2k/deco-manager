use std::sync::atomic::{AtomicU64, Ordering};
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FoundUnit {
    pub ip: String,
    pub ssid: String,
}

struct MeshHub {
    cmd_tx: Sender<Cmd>,
    conn: Mutex<ConnState>,
    net: Mutex<NetData>,
    log: Mutex<Vec<CallRecord>>,
    discover_seq: AtomicU64,
    discover_wait: Mutex<Option<(u64, Sender<Vec<FoundUnit>>)>>,
    /// Login waiting for a successful SSH session before it is written to the keychain.
    pending: Mutex<Option<credentials::SavedLogin>>,
    /// Non-secret summary of the login saved in the keychain (never stores the password).
    saved_login: Mutex<Option<SavedLoginView>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct SavedLoginView {
    host: String,
    email: String,
}

fn build_snapshot(hub: &MeshHub) -> UiSnapshot {
    let conn = hub
        .conn
        .lock()
        .map(|c| c.clone())
        .unwrap_or(ConnState::Disconnected);
    let net = hub.net.lock().map(|n| n.clone()).unwrap_or_default();
    let log = hub.log.lock().map(|l| l.clone()).unwrap_or_default();
    let (status, host, err) = worker::conn_for_snapshot(&conn);
    UiSnapshot::from_net_with_log(&net, &status, &host, err.as_deref(), &log)
}

fn emit_snapshot(app: &AppHandle, hub: &MeshHub) {
    let snap = build_snapshot(hub);
    let _ = app.emit("snapshot", &snap);
}

fn cached_saved_login(hub: &MeshHub) -> Option<SavedLoginView> {
    hub.saved_login
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

fn set_saved_login(hub: &MeshHub, login: Option<SavedLoginView>) {
    *hub.saved_login.lock().unwrap_or_else(|e| e.into_inner()) = login;
}

fn finish_pending_save(
    hub: &MeshHub,
    save_fn: impl FnOnce(&credentials::SavedLogin) -> Result<(), String>,
) {
    let pending_login = hub
        .pending
        .lock()
        .ok()
        .and_then(|mut pending| pending.take());
    if let Some(login) = pending_login {
        match save_fn(&login) {
            Ok(()) => set_saved_login(
                hub,
                Some(SavedLoginView {
                    host: login.host,
                    email: login.email,
                }),
            ),
            Err(_) => {
                eprintln!("could not store the Deco login in the keychain");
            }
        }
    }
}

fn clear_saved_login(
    hub: &MeshHub,
    delete_fn: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    hub.pending
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take();
    delete_fn()?;
    set_saved_login(hub, None);
    Ok(())
}

fn register_discover_wait(hub: &MeshHub) -> Result<(u64, Receiver<Vec<FoundUnit>>), String> {
    let mut wait = hub.discover_wait.lock().map_err(|e| e.to_string())?;
    if wait.is_some() {
        return Err("discover already in progress".into());
    }
    let id = hub.discover_seq.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = mpsc::channel();
    *wait = Some((id, tx));
    Ok((id, rx))
}

fn complete_discover_wait(hub: &MeshHub, id: u64, units: Vec<FoundUnit>) -> bool {
    let reply = if let Ok(mut wait) = hub.discover_wait.lock() {
        if wait.as_ref().is_some_and(|(wait_id, _)| *wait_id == id) {
            wait.take().map(|(_, tx)| tx)
        } else {
            None
        }
    } else {
        None
    };
    if let Some(tx) = reply {
        tx.send(units).is_ok()
    } else {
        false
    }
}

fn clear_discover_wait(hub: &MeshHub, id: u64) {
    if let Ok(mut wait) = hub.discover_wait.lock() {
        if wait.as_ref().is_some_and(|(wait_id, _)| *wait_id == id) {
            *wait = None;
        }
    }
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
fn saved_login(hub: State<Arc<MeshHub>>) -> Option<SavedLoginView> {
    cached_saved_login(&hub)
}

#[tauri::command]
fn current_snapshot(hub: State<Arc<MeshHub>>) -> UiSnapshot {
    build_snapshot(&hub)
}

#[tauri::command]
fn forget_login(hub: State<Arc<MeshHub>>) -> Result<(), String> {
    clear_saved_login(&hub, credentials::delete)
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
async fn discover(hub: State<'_, Arc<MeshHub>>) -> Result<Vec<FoundUnit>, String> {
    let (id, rx) = register_discover_wait(&hub)?;
    if let Err(err) = send_cmd(&hub, Cmd::Discover { id }) {
        clear_discover_wait(&hub, id);
        return Err(err);
    }
    match tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(Duration::from_secs(120)))
        .await
    {
        Ok(Ok(units)) => Ok(units),
        Ok(Err(mpsc::RecvTimeoutError::Timeout)) => {
            clear_discover_wait(&hub, id);
            Err("discover timed out".into())
        }
        Ok(Err(mpsc::RecvTimeoutError::Disconnected)) => {
            clear_discover_wait(&hub, id);
            Err("worker stopped".into())
        }
        Err(_) => {
            clear_discover_wait(&hub, id);
            Err("discover task failed".into())
        }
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
                    finish_pending_save(&hub, credentials::save);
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
            Ev::Found { id, units } => {
                let units: Vec<FoundUnit> = units
                    .into_iter()
                    .map(|f| FoundUnit {
                        ip: f.ip,
                        ssid: f.ssid,
                    })
                    .collect();
                complete_discover_wait(&hub, id, units);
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
                discover_seq: AtomicU64::new(1),
                discover_wait: Mutex::new(None),
                pending: Mutex::new(None),
                saved_login: Mutex::new(None),
            });

            let bridge_hub = Arc::clone(&hub);
            let app_handle = app.handle().clone();
            std::thread::spawn(move || run_event_bridge(app_handle, ev_rx, bridge_hub));

            if let Some(login) = credentials::load() {
                set_saved_login(
                    &hub,
                    Some(SavedLoginView {
                        host: login.host.clone(),
                        email: login.email.clone(),
                    }),
                );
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
            saved_login,
            current_snapshot,
            forget_login
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::TryRecvError;
    use std::time::Instant;

    fn test_hub() -> (MeshHub, Receiver<Cmd>) {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let hub = MeshHub {
            cmd_tx,
            conn: Mutex::new(ConnState::Disconnected),
            net: Mutex::new(NetData::default()),
            log: Mutex::new(Vec::new()),
            discover_seq: AtomicU64::new(1),
            discover_wait: Mutex::new(None),
            pending: Mutex::new(None),
            saved_login: Mutex::new(None),
        };
        (hub, cmd_rx)
    }

    #[test]
    fn build_snapshot_starts_disconnected() {
        let (hub, _rx) = test_hub();
        let snap = build_snapshot(&hub);
        assert_eq!(snap.status, "disconnected");
        assert!(snap.host.is_empty());
        assert!(snap.error.is_empty());
        assert!(snap.units.is_empty());
        assert!(snap.log.is_empty());
    }

    #[test]
    fn build_snapshot_reflects_updated_state_without_exposing_pending_secret() {
        let (hub, _rx) = test_hub();
        *hub.conn.lock().unwrap() = ConnState::Connected {
            host: "192.168.15.165".into(),
            since: Instant::now(),
        };
        {
            let mut net = hub.net.lock().unwrap();
            net.network_name = "Home Mesh".into();
            net.units_reported = true;
        }
        hub.log.lock().unwrap().push(CallRecord {
            when: "12:00:00".into(),
            endpoint: "TMP_OP_DEVICE_LIST",
            note: "ok".into(),
            ok: true,
        });
        *hub.pending.lock().unwrap() = Some(credentials::SavedLogin {
            host: "192.168.15.165".into(),
            email: "person@example.com".into(),
            password: "super-secret-password".into(),
        });

        let snap = build_snapshot(&hub);
        assert_eq!(snap.status, "connected");
        assert_eq!(snap.host, "192.168.15.165");
        assert!(snap.error.is_empty());
        assert_eq!(snap.network_name, "Home Mesh");
        assert!(snap.units_reported);
        assert_eq!(snap.log.len(), 1);
        assert_eq!(snap.log[0].endpoint, "TMP_OP_DEVICE_LIST");

        let serialized = serde_json::to_string(&snap).unwrap();
        assert!(!serialized.contains("super-secret-password"));
    }

    #[test]
    fn stale_discover_reply_does_not_resolve_or_clear_newer_waiter() {
        let (hub, _rx) = test_hub();

        let (id1, _rx1) = register_discover_wait(&hub).unwrap();
        assert_eq!(id1, 1);
        // Simulate request 1 timing out and clearing its waiter.
        clear_discover_wait(&hub, id1);

        let (id2, rx2) = register_discover_wait(&hub).unwrap();
        assert_eq!(id2, 2);

        let stale = vec![FoundUnit {
            ip: "192.168.15.10".into(),
            ssid: "OldMesh".into(),
        }];
        assert!(!complete_discover_wait(&hub, id1, stale));
        // Newer waiter must still be waiting and intact.
        assert!(matches!(rx2.try_recv(), Err(TryRecvError::Empty)));
        assert!(hub.discover_wait.lock().unwrap().is_some());

        let fresh = vec![FoundUnit {
            ip: "192.168.15.20".into(),
            ssid: "FreshMesh".into(),
        }];
        assert!(complete_discover_wait(&hub, id2, fresh.clone()));
        assert_eq!(rx2.try_recv().unwrap(), fresh);
        assert!(hub.discover_wait.lock().unwrap().is_none());
    }

    #[test]
    fn clear_discover_wait_with_mismatched_id_leaves_active_waiter_untouched() {
        let (hub, _rx) = test_hub();

        let (id1, _rx1) = register_discover_wait(&hub).unwrap();
        clear_discover_wait(&hub, id1);

        let (id2, rx2) = register_discover_wait(&hub).unwrap();
        assert_eq!(id2, 2);

        // Old task trying to clear id1 must not touch active waiter id2.
        clear_discover_wait(&hub, id1);
        assert!(hub.discover_wait.lock().unwrap().is_some());
        assert!(matches!(rx2.try_recv(), Err(TryRecvError::Empty)));

        let units = vec![FoundUnit {
            ip: "192.168.15.30".into(),
            ssid: "HomeMesh".into(),
        }];
        assert!(complete_discover_wait(&hub, id2, units.clone()));
        assert_eq!(rx2.try_recv().unwrap(), units);
        assert!(hub.discover_wait.lock().unwrap().is_none());
    }

    #[test]
    fn saved_login_cache_lifecycle_without_keychain() {
        let (hub, _rx) = test_hub();
        assert_eq!(cached_saved_login(&hub), None);

        let view = SavedLoginView {
            host: "192.168.15.165".into(),
            email: "person@example.com".into(),
        };
        set_saved_login(&hub, Some(view.clone()));
        assert_eq!(cached_saved_login(&hub), Some(view.clone()));

        // Failed keychain save on connect leaves existing cache untouched.
        *hub.pending.lock().unwrap() = Some(credentials::SavedLogin {
            host: "192.168.15.200".into(),
            email: "other@example.com".into(),
            password: "secret".into(),
        });
        finish_pending_save(&hub, |_| Err("the keychain is locked".into()));
        assert!(hub.pending.lock().unwrap().is_none());
        assert_eq!(cached_saved_login(&hub), Some(view.clone()));

        // Successful keychain save updates cached non-secret view.
        *hub.pending.lock().unwrap() = Some(credentials::SavedLogin {
            host: "192.168.15.200".into(),
            email: "other@example.com".into(),
            password: "secret".into(),
        });
        finish_pending_save(&hub, |_| Ok(()));
        assert!(hub.pending.lock().unwrap().is_none());
        assert_eq!(
            cached_saved_login(&hub),
            Some(SavedLoginView {
                host: "192.168.15.200".into(),
                email: "other@example.com".into(),
            })
        );

        // Failed delete clears pending but keeps cached view.
        *hub.pending.lock().unwrap() = Some(credentials::SavedLogin {
            host: "192.168.15.200".into(),
            email: "other@example.com".into(),
            password: "secret".into(),
        });
        assert!(clear_saved_login(&hub, || Err("the keychain is locked".into())).is_err());
        assert!(hub.pending.lock().unwrap().is_none());
        assert!(cached_saved_login(&hub).is_some());

        // Successful delete clears cached view to None.
        clear_saved_login(&hub, || Ok(())).unwrap();
        assert_eq!(cached_saved_login(&hub), None);
    }
}
