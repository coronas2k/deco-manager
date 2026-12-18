//! Background worker: TMP session, mesh pulls, and network discovery.
//!
//! Used by the Tauri shell via the same command channel.

use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

use serde_json::Value;

use crate::api::{self, CallRecord};
use crate::state::{ConnState, NetData, TmpState};
use crate::tmp::{self, TmpClient};

/// Commands the UI or Tauri shell sends to the worker thread.
pub enum Cmd {
    Connect {
        host: String,
        /// TP-Link account email + password. SSH user is hex(SHA-1(email)).
        email: String,
        account_password: String,
    },
    Disconnect,
    Pull,
    /// Scan the local network for Deco units (no login attempts).
    Discover {
        id: u64,
    },
    SetClientFilter {
        mac: String,
    },
}

/// Results the worker thread sends back.
pub enum Ev {
    Status(ConnState),
    TmpStatus(TmpState),
    Snapshot(Box<NetData>, Vec<CallRecord>),
    Note(String),
    CallLog(Vec<CallRecord>),
    Found { id: u64, units: Vec<api::FoundDeco> },
}

const SESSION_CLOSED_MSG: &str = "the app channel closed — sign in again on the Services page";

fn handle_dead_session(tmp: &mut Option<TmpClient>, tx: &Sender<Ev>, msg: &str) {
    if let Some(mut gone) = tmp.take() {
        gone.close();
    }
    tx.send(Ev::TmpStatus(TmpState::Failed(msg.into()))).ok();
    tx.send(Ev::Status(ConnState::Failed { error: msg.into() }))
        .ok();
}

fn emit_pull_result(
    tmp: &mut Option<TmpClient>,
    tx: &Sender<Ev>,
    data: NetData,
    log: Vec<CallRecord>,
    dead: bool,
    dead_msg: &str,
) {
    if dead {
        handle_dead_session(tmp, tx, dead_msg);
    }
    tx.send(Ev::Snapshot(Box::new(data), log)).ok();
}

fn handle_discover(id: u64, tx: &Sender<Ev>, scan: impl FnOnce() -> Vec<api::FoundDeco>) {
    let found = scan();
    tx.send(Ev::Found { id, units: found }).ok();
}

/// The API worker owns the TMP session so the UI thread never blocks.
pub fn worker(rx: Receiver<Cmd>, tx: Sender<Ev>) {
    let mut client_filter = String::from("default");
    let mut tmp: Option<TmpClient> = None;

    while let Ok(cmd) = rx.recv() {
        match cmd {
            Cmd::Connect {
                host,
                email,
                account_password,
            } => {
                client_filter = String::from("default");
                if let Some(mut t) = tmp.take() {
                    t.close();
                }
                tx.send(Ev::Status(ConnState::Connecting)).ok();
                tx.send(Ev::TmpStatus(TmpState::Connecting)).ok();
                match TmpClient::connect(&host, &email, &account_password) {
                    Ok(t) => {
                        tmp = Some(t);
                        tx.send(Ev::Status(ConnState::Connected {
                            host: host.clone(),
                            since: Instant::now(),
                        }))
                        .ok();
                        tx.send(Ev::TmpStatus(TmpState::Connected)).ok();
                        if let Some(session) = tmp.as_mut() {
                            let (data, log, dead) = full_pull(session, "default");
                            emit_pull_result(
                                &mut tmp,
                                &tx,
                                data,
                                log,
                                dead,
                                "the app channel closed during the first read",
                            );
                        }
                    }
                    Err(e) => {
                        let msg = e.message();
                        tx.send(Ev::TmpStatus(TmpState::Failed(msg.clone()))).ok();
                        tx.send(Ev::Status(ConnState::Failed { error: msg })).ok();
                    }
                }
            }
            Cmd::Disconnect => {
                client_filter = String::from("default");
                if let Some(mut t) = tmp.take() {
                    t.close();
                }
                tx.send(Ev::Status(ConnState::Disconnected)).ok();
                tx.send(Ev::TmpStatus(TmpState::Off)).ok();
                tx.send(Ev::CallLog(Vec::new())).ok();
            }
            Cmd::Pull => {
                let Some(session) = tmp.as_mut() else {
                    tx.send(Ev::Status(ConnState::Failed {
                        error: "not signed in".into(),
                    }))
                    .ok();
                    continue;
                };
                let (data, log, dead) = full_pull(session, &client_filter);
                emit_pull_result(&mut tmp, &tx, data, log, dead, SESSION_CLOSED_MSG);
            }
            Cmd::Discover { id } => {
                handle_discover(id, &tx, api::discover_decos);
            }
            Cmd::SetClientFilter { mac } => {
                client_filter = mac;
                if let Some(session) = tmp.as_mut() {
                    let (data, log, dead) = full_pull(session, &client_filter);
                    emit_pull_result(&mut tmp, &tx, data, log, dead, SESSION_CLOSED_MSG);
                }
            }
        }
    }
}

/// Read the mesh, clients, WAN, Wi-Fi and the extra app-channel records.
/// The bool is true when the TMP session itself died.
pub fn full_pull(tmp: &mut TmpClient, client_filter: &str) -> (NetData, Vec<CallRecord>, bool) {
    let mut data = NetData::default();
    data.client_filter = client_filter.to_string();
    let mut fail = 0u8;
    let mut tried = 0u8;
    let mut first_fail: Option<String> = None;
    let dead = std::cell::Cell::new(false);

    let mut step = |name: &'static str, res: Result<Value, tmp::TmpErr>| -> Option<Value> {
        tried += 1;
        match res {
            Ok(v) => Some(v),
            Err(e) if e.fatal() => {
                dead.set(true);
                fail += 1;
                if first_fail.is_none() {
                    first_fail = Some(format!("{name} — {}", e.message()));
                }
                None
            }
            Err(e) => {
                fail += 1;
                if first_fail.is_none() {
                    first_fail = Some(format!("{name} — {}", e.message()));
                }
                None
            }
        }
    };

    if let Some(v) = step(
        "system_info 0x4001",
        tmp.get("system_info 0x4001", tmp::op::SYSTEM_INFO),
    ) {
        data.apply_tmp_system_info(&v);
    }
    if !dead.get() {
        if let Some(v) = step(
            "device_list 0x400F",
            tmp.get("device_list 0x400F", tmp::op::DEVICE_LIST),
        ) {
            data.apply_device_list(&v);
        }
        if let Some(v) = step(
            "client_list 0x4012",
            tmp.get("client_list 0x4012", tmp::op::CLIENT_LIST),
        ) {
            data.apply_client_list(&v);
            if !client_filter.is_empty() && client_filter != "default" {
                let want = client_filter.to_ascii_lowercase();
                let tagged = data.clients.iter().any(|c| !c.unit_mac.is_empty());
                if tagged {
                    data.clients
                        .retain(|c| c.unit_mac.eq_ignore_ascii_case(&want));
                }
            }
        }
        if let Some(v) = step(
            "wan_lan_status 0x4004",
            tmp.get("wan_lan_status 0x4004", tmp::op::WAN_LAN),
        ) {
            data.apply_tmp_wan_lan(&v);
        }
        if let Some(v) = step(
            "operation_mode 0x40A0",
            tmp.get("operation_mode 0x40A0", tmp::op::OPERATION_MODE),
        ) {
            data.apply_tmp_mode(&v);
        }
        if let Some(v) = step(
            "wifi_bands_info 0x4009",
            tmp.get("wifi_bands_info 0x4009", tmp::op::WIFI_BANDS_INFO),
        ) {
            data.apply_tmp_wifi(&v);
        }
        if let Some(v) = step(
            "wifi_bands 0x42F0",
            tmp.get("wifi_bands 0x42F0", tmp::op::WIFI_BANDS),
        ) {
            data.apply_tmp_wifi(&v);
        }
        if let Some(id) = data
            .units
            .iter()
            .find(|u| u.is_main())
            .or_else(|| data.units.first())
            .map(|u| u.device_id.clone())
            .filter(|id| !id.is_empty())
        {
            let params = serde_json::json!({ "device_list": [{ "device_id": id }] });
            if let Some(v) = step(
                "device_resource_info 0x4317",
                tmp.get_params(
                    "device_resource_info 0x4317",
                    tmp::op::DEVICE_RESOURCE,
                    Some(params),
                ),
            ) {
                data.apply_tmp_resource(&v);
            }
        }
        if let Some(v) = step(
            "speedtest 0x4010",
            tmp.get("speedtest 0x4010", tmp::op::SPEEDTEST),
        ) {
            data.tmp.apply_speedtest(&v);
        }
        if let Some(v) = step(
            "messages 0x4028",
            tmp.get("messages 0x4028", tmp::op::MESSAGES),
        ) {
            data.tmp.apply_messages(&v);
        }
        if let Some(v) = step(
            "qos_bandwidth 0x4219",
            tmp.get("qos_bandwidth 0x4219", tmp::op::QOS_BANDWIDTH),
        ) {
            data.tmp.apply_qos(&v);
        }
        if let Some(v) = step(
            "parental_controls 0x4270",
            tmp.get("parental_controls 0x4270", tmp::op::PARENTAL),
        ) {
            data.tmp.apply_parental(&v);
        }
    }

    drop(step);
    finish(tmp, data, fail, tried, first_fail, dead.get())
}

fn finish(
    tmp: &TmpClient,
    mut data: NetData,
    fail: u8,
    tried: u8,
    first_fail: Option<String>,
    dead: bool,
) -> (NetData, Vec<CallRecord>, bool) {
    data.web_sync_summary = if fail == 0 {
        None
    } else {
        Some(format!(
            "App channel: {fail}/{tried} reads failed (first: {})",
            first_fail.unwrap_or_else(|| "unknown".into())
        ))
    };
    data.pulled_at = Some(Instant::now());
    data.pulled_at_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs() as i64);
    (data, tmp.log.clone(), dead)
}

/// Map connection state to Tauri snapshot status, host, and optional error text.
pub fn conn_for_snapshot(conn: &ConnState) -> (String, String, Option<String>) {
    match conn {
        ConnState::Disconnected => ("disconnected".into(), String::new(), None),
        ConnState::Connecting => ("connecting".into(), String::new(), None),
        ConnState::Connected { host, .. } => ("connected".into(), host.clone(), None),
        ConnState::WrongPassword {
            failure_count,
            attempts_allowed,
        } => (
            "failed".into(),
            String::new(),
            Some(format!(
                "wrong password ({failure_count}/{attempts_allowed})"
            )),
        ),
        ConnState::Locked => (
            "failed".into(),
            String::new(),
            Some("too many failed attempts".into()),
        ),
        ConnState::Failed { error } => ("failed".into(), String::new(), Some(error.clone())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn dead_session_emits_tmp_failed_then_conn_failed_before_snapshot() {
        let (tx, rx) = mpsc::channel();
        let mut tmp: Option<TmpClient> = None;
        let msg = "the app channel closed during the first read";

        emit_pull_result(&mut tmp, &tx, NetData::default(), Vec::new(), true, msg);

        assert!(tmp.is_none());
        let events: Vec<Ev> = rx.try_iter().collect();
        assert_eq!(events.len(), 3);

        match &events[0] {
            Ev::TmpStatus(TmpState::Failed(m)) => assert_eq!(m, msg),
            _ => panic!("expected Ev::TmpStatus(TmpState::Failed)"),
        }
        match &events[1] {
            Ev::Status(conn) => {
                assert_eq!(
                    conn_for_snapshot(conn),
                    ("failed".into(), String::new(), Some(msg.into()))
                );
            }
            _ => panic!("expected Ev::Status(ConnState::Failed)"),
        }
        assert!(matches!(&events[2], Ev::Snapshot(_, _)));
    }

    #[test]
    fn live_pull_emits_only_snapshot() {
        let (tx, rx) = mpsc::channel();
        let mut tmp: Option<TmpClient> = None;

        emit_pull_result(
            &mut tmp,
            &tx,
            NetData::default(),
            Vec::new(),
            false,
            SESSION_CLOSED_MSG,
        );

        let events: Vec<Ev> = rx.try_iter().collect();
        assert_eq!(events.len(), 1);
        assert!(matches!(&events[0], Ev::Snapshot(_, _)));
    }

    #[test]
    fn discover_tags_found_event_with_request_id() {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        let sample = vec![api::FoundDeco {
            ip: "192.168.15.20".into(),
            ssid: String::new(),
        }];

        cmd_tx.send(Cmd::Discover { id: 1 }).unwrap();
        cmd_tx.send(Cmd::Discover { id: 2 }).unwrap();

        for cmd in cmd_rx.try_iter() {
            match cmd {
                Cmd::Discover { id } => {
                    let units = if id == 1 { Vec::new() } else { sample.clone() };
                    handle_discover(id, &ev_tx, || units);
                }
                _ => panic!("expected Cmd::Discover"),
            }
        }

        let events: Vec<Ev> = ev_rx.try_iter().collect();
        assert_eq!(events.len(), 2);
        match &events[0] {
            Ev::Found { id, units } => {
                assert_eq!(*id, 1);
                assert!(units.is_empty());
            }
            _ => panic!("expected Ev::Found for id 1"),
        }
        match &events[1] {
            Ev::Found { id, units } => {
                assert_eq!(*id, 2);
                assert_eq!(units.len(), 1);
                assert_eq!(units[0].ip, "192.168.15.20");
                assert!(units[0].ssid.is_empty());
            }
            _ => panic!("expected Ev::Found for id 2"),
        }
    }

    #[test]
    fn conn_for_snapshot_maps_all_states() {
        assert_eq!(
            conn_for_snapshot(&ConnState::Disconnected),
            ("disconnected".into(), String::new(), None)
        );
        assert_eq!(
            conn_for_snapshot(&ConnState::Connecting),
            ("connecting".into(), String::new(), None)
        );
        assert_eq!(
            conn_for_snapshot(&ConnState::Connected {
                host: "192.168.15.20".into(),
                since: Instant::now(),
            }),
            ("connected".into(), "192.168.15.20".into(), None)
        );
        assert_eq!(
            conn_for_snapshot(&ConnState::WrongPassword {
                failure_count: 2,
                attempts_allowed: 8,
            }),
            (
                "failed".into(),
                String::new(),
                Some("wrong password (2/8)".into())
            )
        );
        assert_eq!(
            conn_for_snapshot(&ConnState::Locked),
            (
                "failed".into(),
                String::new(),
                Some("too many failed attempts".into())
            )
        );
        assert_eq!(
            conn_for_snapshot(&ConnState::Failed {
                error: "session dropped".into(),
            }),
            (
                "failed".into(),
                String::new(),
                Some("session dropped".into())
            )
        );
    }
}
