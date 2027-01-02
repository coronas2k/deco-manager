//! The recorded replies must give the recorded snapshot.

use std::{fs, path::PathBuf};

use deco_core::{NetData, UiLogLine, UiSnapshot, apply_reply};
use serde_json::{Value, json};

fn fixture(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).expect("valid JSON")
}

/// The recorded replies, in the order they are applied.
const READS: [&str; 48] = [
    "system_info",
    "device_list",
    "device_resource_info",
    "device_list_speed",
    "client_list",
    "client_list_speed",
    "wan_lan_status",
    "operation_mode",
    "wifi_bands_info",
    "wifi_bands",
    "mlo",
    "speedtest",
    "messages",
    "qos_bandwidth",
    "parental_controls",
    "blocked_list",
    "dhcp_leases",
    "reservations",
    "port_forwarding",
    "ipv6",
    "doh",
    "upnp",
    "homeshield",
    "led_schedule",
    "wireless_link",
    "firmware",
    "ieee_802_11r",
    "beamforming",
    "client_isolation",
    "reboot_schedule",
    "auto_update",
    "timezone",
    "lan_ip",
    "dhcp_server",
    "ddns",
    "iptv_vlan",
    "sip_alg",
    "mac_clone",
    "fixed_wan_port",
    "static_routes",
    "vpn_client_info",
    "internet_backup",
    "dpi_qos",
    "network_quality",
    "access_control_mode",
    "access_control_white_list",
    "family_time",
    "family_care",
];

fn snapshot() -> UiSnapshot {
    let raw = fixture("replies.json");
    let mut net = NetData::default();
    for name in READS {
        assert!(apply_reply(&mut net, name, &raw[name]), "no parser: {name}");
    }
    net.pulled_at_unix = raw["meta"]["pulled_at_unix"].as_i64();

    // The snapshot has three log lines that no reply holds.
    let log = [
        ("10:30:00", "device_list 0x400F", "3 units"),
        ("10:30:00", "client_list 0x4012", "3 clients"),
        ("10:30:01", "network_quality 0x4265", "ok"),
    ]
    .map(|(when, endpoint, note)| UiLogLine {
        when: when.into(),
        endpoint: endpoint.into(),
        note: note.into(),
        ok: true,
    });
    UiSnapshot::from_net(
        &net,
        raw["meta"]["status"].as_str().expect("status"),
        raw["meta"]["host"].as_str().expect("host"),
        None,
        log.into(),
    )
}

#[test]
fn every_recorded_reply_is_used() {
    let raw = fixture("replies.json");
    let recorded = raw
        .as_object()
        .expect("object")
        .keys()
        .filter(|k| *k != "meta");
    let mut recorded: Vec<_> = recorded.map(String::as_str).collect();
    let mut reads = READS.to_vec();
    recorded.sort_unstable();
    reads.sort_unstable();
    assert_eq!(recorded, reads);
}

/// Compares every field, so a difference names the field that changed.
/// Intended differences: the recorded snapshot has no `connection`, no
/// `monthly_report` and no `eco_mode`, and it counts the weekdays from Sunday instead
/// of Monday (NRM-072).
#[test]
fn recorded_replies_give_the_recorded_snapshot() {
    let mut expected = fixture("snapshot.json");
    assert_eq!(expected["reboot_schedule"], "On · Weekly (Sun) · 05:00");
    expected["reboot_schedule"] = json!("On · Weekly (Mon) · 05:00");
    // Nobody recorded these two reads, so they stay "not reported".
    expected["monthly_report"] = json!("");
    expected["eco_mode"] = json!("");
    let mut actual = serde_json::to_value(snapshot()).expect("serialises");
    let connection = actual
        .as_object_mut()
        .and_then(|all| all.remove("connection"));
    assert_eq!(connection.expect("connection")["state"], "");
    let (expected, actual) = (
        expected.as_object().expect("object"),
        actual.as_object().expect("object"),
    );
    let mut keys: Vec<_> = expected.keys().chain(actual.keys()).collect();
    keys.sort_unstable();
    keys.dedup();
    let different: Vec<_> = keys
        .into_iter()
        .filter(|key| expected.get(*key) != actual.get(*key))
        .map(|key| format!("{key}: {:?} -> {:?}", expected.get(key), actual.get(key)))
        .collect();
    assert!(different.is_empty(), "{}", different.join("\n"));
}

/// Several ordinary reads carry passwords or account data on some firmware
/// (`docs/specifications/protocol/05-read-catalogue.md`, RD-007).
#[test]
fn passwords_in_replies_do_not_reach_the_snapshot() {
    const SECRET: &str = "synthetic-secret";
    // The same text as the router would encode it.
    const ENCODED: &str = "c3ludGhldGljLXNlY3JldA==";
    let user = json!({ "username": SECRET, "password": SECRET });
    let network = json!({ "ssid": "SG9tZQ==", "password": ENCODED, "enable": true });
    let band = json!({ "host": network, "guest": network, "iot": network });
    let wan =
        json!({ "dial_type": "pppoe", "user_info": user, "ip_info": { "ip": "203.0.113.8" } });

    let mut net = NetData::default();
    for (name, reply) in [
        (
            "wifi_bands_info",
            json!({ "band2_4": band, "band5_1": band }),
        ),
        (
            "wifi_bands",
            json!({ "band2_4": band, "iot": band, "mlo": band }),
        ),
        ("mlo", json!({ "mlo": band })),
        ("wan_lan_status", json!({ "wan": wan, "user_info": user })),
        ("ipv6", json!({ "enable_ipv6": true, "wan": wan })),
        (
            "ddns",
            json!({ "enable": true, "username": SECRET, "password": SECRET }),
        ),
        (
            "vpn_client_info",
            json!({ "enable": true, "server_setting": user }),
        ),
        (
            "internet_backup",
            json!({ "enable": true, "hotspot_list": [network] }),
        ),
    ] {
        assert!(apply_reply(&mut net, name, &reply));
    }
    let snapshot = UiSnapshot::from_net(&net, "connected", "192.0.2.1", None, Vec::new());
    let text = serde_json::to_string(&snapshot).expect("serialises");
    assert!(text.contains("Home"), "the replies were not parsed");
    assert!(!text.contains(SECRET) && !text.contains(ENCODED), "{text}");
}
