//! Background worker: TMP session, mesh pulls, and network discovery.
//!
//! Used by the Tauri shell via the same command channel.

use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

use serde_json::Value;

use pydeco::opcodes::op;
use pydeco::{discover_decos, CallRecord, FoundDeco};

use crate::state::{ConnState, DetailData, NetData, TmpState};
use crate::tmp::{TmpClient, TmpErr};

/// Pull cadence for the slower detail/config tier (on connect, and every Nth pull thereafter).
pub const DETAIL_TIER_CADENCE: u64 = 4;

/// Which read tiers to execute on a pull cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PullTier {
    /// Fast live-only tier (15 s auto-refresh); carries forward cached detail-tier data.
    LiveOnly,
    /// Full live + detail/config tier (connect and periodic detail refresh).
    LiveAndDetail,
}

/// Returns true when the detail/config tier should be pulled for this cycle.
pub fn should_pull_detail(pull_count: u64, detail_loaded: bool) -> bool {
    !detail_loaded || pull_count % DETAIL_TIER_CADENCE == 0
}

/// Process an optional-opcode result without counting model-unsupported `App`
/// errors as sync failures; dead transport errors still abort the session.
fn accept_optional_read(res: Result<Value, TmpErr>, dead: &std::cell::Cell<bool>) -> Option<Value> {
    match res {
        Ok(v) => Some(v),
        Err(e) if e.is_dead() => {
            dead.set(true);
            None
        }
        Err(_) => None,
    }
}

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
    Found { id: u64, units: Vec<FoundDeco> },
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

fn handle_discover(id: u64, tx: &Sender<Ev>, scan: impl FnOnce() -> Vec<FoundDeco>) {
    let found = scan();
    tx.send(Ev::Found { id, units: found }).ok();
}

/// The API worker owns the TMP session so the UI thread never blocks.
pub fn worker(rx: Receiver<Cmd>, tx: Sender<Ev>) {
    let mut client_filter = String::from("default");
    let mut tmp: Option<TmpClient> = None;
    let mut cached_detail = DetailData::default();
    let mut detail_loaded = false;
    let mut pull_count: u64 = 0;

    while let Ok(cmd) = rx.recv() {
        match cmd {
            Cmd::Connect {
                host,
                email,
                account_password,
            } => {
                client_filter = String::from("default");
                cached_detail = DetailData::default();
                detail_loaded = false;
                pull_count = 0;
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
                            let (data, log, dead) =
                                tiered_pull(session, "default", PullTier::LiveAndDetail, None);
                            if !dead {
                                cached_detail = data.tmp.detail.clone();
                                detail_loaded = true;
                                pull_count = 1;
                            }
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
                cached_detail = DetailData::default();
                detail_loaded = false;
                pull_count = 0;
                if let Some(mut t) = tmp.take() {
                    t.close();
                }
                tx.send(Ev::Status(ConnState::Disconnected)).ok();
                tx.send(Ev::TmpStatus(TmpState::Off)).ok();
            }
            Cmd::Pull => {
                let Some(session) = tmp.as_mut() else {
                    tx.send(Ev::Status(ConnState::Failed {
                        error: "not signed in".into(),
                    }))
                    .ok();
                    continue;
                };
                let tier = if should_pull_detail(pull_count, detail_loaded) {
                    PullTier::LiveAndDetail
                } else {
                    PullTier::LiveOnly
                };
                let (data, log, dead) =
                    tiered_pull(session, &client_filter, tier, Some(&cached_detail));
                if !dead {
                    if tier == PullTier::LiveAndDetail {
                        cached_detail = data.tmp.detail.clone();
                        detail_loaded = true;
                    }
                    pull_count = pull_count.wrapping_add(1);
                }
                emit_pull_result(&mut tmp, &tx, data, log, dead, SESSION_CLOSED_MSG);
            }
            Cmd::Discover { id } => {
                handle_discover(id, &tx, discover_decos);
            }
            Cmd::SetClientFilter { mac } => {
                client_filter = mac;
                if let Some(session) = tmp.as_mut() {
                    let (data, log, dead) = tiered_pull(
                        session,
                        &client_filter,
                        PullTier::LiveOnly,
                        Some(&cached_detail),
                    );
                    emit_pull_result(&mut tmp, &tx, data, log, dead, SESSION_CLOSED_MSG);
                }
            }
        }
    }
}

/// Read both live and detail/config tiers from the unit.
/// The bool is true when the TMP session itself died.
pub fn full_pull(tmp: &mut TmpClient, client_filter: &str) -> (NetData, Vec<CallRecord>, bool) {
    tiered_pull(tmp, client_filter, PullTier::LiveAndDetail, None)
}

/// Read the live tier (and optionally the detail/config tier) from the unit.
/// Optional opcodes degrade silently on model-unsupported `App` errors while
/// still propagating dead-session transport failures.
pub fn tiered_pull(
    tmp: &mut TmpClient,
    client_filter: &str,
    tier: PullTier,
    cached_detail: Option<&DetailData>,
) -> (NetData, Vec<CallRecord>, bool) {
    let mut data = NetData::default();
    data.client_filter = client_filter.to_string();
    if let Some(prev) = cached_detail {
        data.tmp.detail = prev.clone();
    }
    let mut fail = 0u8;
    let mut tried = 0u8;
    let mut first_fail: Option<String> = None;
    let dead = std::cell::Cell::new(false);

    let mut step = |name: &'static str, res: Result<Value, TmpErr>| -> Option<Value> {
        tried += 1;
        match res {
            Ok(v) => Some(v),
            Err(e) if e.is_dead() => {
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
        tmp.get_op(op::SYSTEM_INFO, "system_info 0x4001", None),
    ) {
        data.apply_tmp_system_info(&v);
    }
    if !dead.get() {
        if let Some(v) = step(
            "device_list 0x400F",
            tmp.get_op(op::DEVICE_LIST, "device_list 0x400F", None),
        ) {
            data.apply_device_list(&v);
        }
        if let Some(v) = step(
            "client_list 0x4012",
            tmp.get_op(op::CLIENT_LIST, "client_list 0x4012", None),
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
        if !dead.get() && !data.clients.is_empty() {
            if let Some(v) =
                accept_optional_read(tmp.get_op(0x4014, "client_list_speed 0x4014", None), &dead)
            {
                data.apply_client_list_speed(&v);
            }
        }
        if !dead.get() {
            if let Some(v) = step(
                "wan_lan_status 0x4004",
                tmp.get_op(op::WAN_LAN, "wan_lan_status 0x4004", None),
            ) {
                data.apply_tmp_wan_lan(&v);
            }
        }
        if !dead.get() {
            if let Some(v) = step(
                "operation_mode 0x40A0",
                tmp.get_op(op::OPERATION_MODE, "operation_mode 0x40A0", None),
            ) {
                data.apply_tmp_mode(&v);
            }
        }
        if !dead.get() {
            if let Some(v) = step(
                "wifi_bands_info 0x4009",
                tmp.get_op(op::WIFI_BANDS_INFO, "wifi_bands_info 0x4009", None),
            ) {
                data.apply_tmp_wifi(&v);
            }
        }
        if !dead.get() {
            if let Some(v) = step(
                "wifi_bands 0x42F0",
                tmp.get_op(op::WIFI_BANDS, "wifi_bands 0x42F0", None),
            ) {
                data.apply_tmp_wifi(&v);
            }
        }
        if !dead.get() {
            if let Some(v) = accept_optional_read(tmp.get_op(0x43B0, "mlo 0x43B0", None), &dead) {
                data.apply_tmp_wifi(&v);
            }
        }
        if !dead.get() {
            let device_ids: Vec<Value> = data
                .units
                .iter()
                .filter(|u| !u.device_id.is_empty())
                .map(|u| serde_json::json!({ "device_id": u.device_id }))
                .collect();
            if !device_ids.is_empty() {
                let params = serde_json::json!({ "device_list": device_ids });
                if let Some(v) = step(
                    "device_resource_info 0x4317",
                    tmp.get_op(
                        op::DEVICE_RESOURCE,
                        "device_resource_info 0x4317",
                        Some(params.clone()),
                    ),
                ) {
                    data.apply_tmp_resource(&v);
                }
                if !dead.get() {
                    if let Some(v) = accept_optional_read(
                        tmp.get_op(0x422F, "device_list_speed 0x422F", Some(params)),
                        &dead,
                    ) {
                        data.apply_device_list_speed(&v);
                    }
                }
            }
        }
        if !dead.get() {
            if let Some(v) = step(
                "speedtest 0x4010",
                tmp.get_op(op::SPEEDTEST, "speedtest 0x4010", None),
            ) {
                data.tmp.apply_speedtest(&v);
            }
        }
        if !dead.get() {
            if let Some(v) = step(
                "messages 0x4028",
                tmp.get_op(op::MESSAGES, "messages 0x4028", None),
            ) {
                data.tmp.apply_messages(&v);
            }
        }
        if !dead.get() {
            if let Some(v) = step(
                "qos_bandwidth 0x4219",
                tmp.get_op(op::QOS_BANDWIDTH, "qos_bandwidth 0x4219", None),
            ) {
                data.tmp.apply_qos(&v);
            }
        }
        if !dead.get() {
            if let Some(v) = step(
                "parental_controls 0x4270",
                tmp.get_op(op::PARENTAL, "parental_controls 0x4270", None),
            ) {
                data.tmp.apply_parental(&v);
            }
        }

        if tier == PullTier::LiveAndDetail && !dead.get() {
            type DetailParser = fn(&mut DetailData, &Value);
            let mut detail = DetailData::default();
            let detail_reads: &[(u16, &'static str, DetailParser)] = &[
                (
                    0x4018,
                    "blocked_list 0x4018",
                    DetailData::apply_blocked_list,
                ),
                (0x423D, "dhcp_leases 0x423D", DetailData::apply_dhcp_leases),
                (
                    0x40C0,
                    "reservations 0x40C0",
                    DetailData::apply_reservations,
                ),
                (
                    0x40B0,
                    "port_forwarding 0x40B0",
                    DetailData::apply_port_forwarding,
                ),
                (0x4006, "ipv6 0x4006", DetailData::apply_ipv6),
                (0x43D0, "doh 0x43D0", DetailData::apply_doh),
                (0x424A, "upnp 0x424A", DetailData::apply_upnp),
                (0x4267, "homeshield 0x4267", DetailData::apply_homeshield),
                (
                    0x401A,
                    "led_schedule 0x401A",
                    DetailData::apply_led_schedule,
                ),
                (
                    0x4318,
                    "wireless_link 0x4318",
                    DetailData::apply_wireless_link,
                ),
                (0x4301, "firmware 0x4301", DetailData::apply_firmware),
                (
                    0x4208,
                    "ieee_802_11r 0x4208",
                    DetailData::apply_fast_roaming,
                ),
                (0x421B, "beamforming 0x421B", DetailData::apply_beamforming),
                (
                    0x4302,
                    "client_isolation 0x4302",
                    DetailData::apply_client_isolation,
                ),
                (
                    0x42E0,
                    "reboot_schedule 0x42E0",
                    DetailData::apply_reboot_schedule,
                ),
                (0x427E, "auto_update 0x427E", DetailData::apply_auto_update),
                (0x427C, "timezone 0x427C", DetailData::apply_timezone),
                (0x4211, "lan_ip 0x4211", DetailData::apply_lan_ip),
                (0x4213, "dhcp_server 0x4213", DetailData::apply_dhcp_server),
                (0x40D0, "ddns 0x40D0", DetailData::apply_ddns),
                (0x420D, "iptv_vlan 0x420D", DetailData::apply_iptv_vlan),
                (0x421D, "sip_alg 0x421D", DetailData::apply_sip_alg),
                (0x4226, "mac_clone 0x4226", DetailData::apply_mac_clone),
                (
                    0x4242,
                    "fixed_wan_port 0x4242",
                    DetailData::apply_fixed_wan_port,
                ),
                (
                    0x4370,
                    "vpn_client_info 0x4370",
                    DetailData::apply_vpn_client,
                ),
                (
                    0x43E0,
                    "internet_backup 0x43E0",
                    DetailData::apply_internet_backup,
                ),
                (0x4378, "dpi_qos 0x4378", DetailData::apply_dpi_qos),
                (
                    0x4294,
                    "static_routes 0x4294",
                    DetailData::apply_static_routes,
                ),
                (
                    0x4401,
                    "access_control_mode 0x4401",
                    DetailData::apply_access_control_mode,
                ),
                (
                    0x4403,
                    "access_control_white_list 0x4403",
                    DetailData::apply_access_control_list,
                ),
                (
                    0x4265,
                    "network_quality 0x4265",
                    DetailData::apply_network_quality,
                ),
                (0x4278, "family_time 0x4278", DetailData::apply_family_time),
                (0x4330, "family_care 0x4330", DetailData::apply_family_care),
            ];
            for &(code, label, apply) in detail_reads {
                if dead.get() {
                    break;
                }
                let params = if code == 0x4265 {
                    Some(serde_json::json!({
                        "scan_type": ["network_security", "network_quality"]
                    }))
                } else {
                    None
                };
                if let Some(v) = accept_optional_read(tmp.get_op(code, label, params), &dead) {
                    apply(&mut detail, &v);
                }
            }
            if !dead.get() {
                data.tmp.detail = detail;
            }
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
    (data, tmp.log().to_vec(), dead)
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
        let sample = vec![FoundDeco {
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

    #[test]
    fn should_pull_detail_runs_on_first_load_and_every_cadence_tick() {
        assert!(should_pull_detail(1, false));
        assert!(should_pull_detail(0, true));
        assert!(!should_pull_detail(1, true));
        assert!(!should_pull_detail(2, true));
        assert!(!should_pull_detail(3, true));
        assert!(should_pull_detail(4, true));
        assert!(!should_pull_detail(5, true));
        assert!(should_pull_detail(8, true));
    }

    #[test]
    fn optional_read_ignores_app_error_but_marks_dead_transport() {
        let dead = std::cell::Cell::new(false);
        let app_err = accept_optional_read(
            Err(TmpErr::App {
                code: -1,
                message: "unsupported".into(),
            }),
            &dead,
        );
        assert!(app_err.is_none());
        assert!(!dead.get());

        let ok = accept_optional_read(Ok(serde_json::json!({"enable": true})), &dead);
        assert!(ok.is_some());
        assert!(!dead.get());

        let closed = accept_optional_read(Err(TmpErr::Closed("eof".into())), &dead);
        assert!(closed.is_none());
        assert!(dead.get());
    }
}
