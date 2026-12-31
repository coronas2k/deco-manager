use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use deco_desktop::api::CallRecord;
use deco_desktop::dto::UiSnapshot;
use deco_desktop::state::{DetailData, NetData};
use serde_json::Value;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("desktop")
        .join("e2e")
        .join("fixtures")
}

fn require<'a>(root: &'a Value, key: &str) -> &'a Value {
    root.get(key)
        .unwrap_or_else(|| panic!("missing key '{key}' in tmp-raw-payloads.json"))
}

fn build_snapshot_from_raw(raw: &Value) -> UiSnapshot {
    let meta = require(raw, "meta");
    let host = meta["host"].as_str().expect("meta.host");
    let status = meta["status"].as_str().expect("meta.status");
    let pulled_at_unix = meta["pulled_at_unix"]
        .as_u64()
        .expect("meta.pulled_at_unix");

    let mut data = NetData::default();
    data.apply_tmp_system_info(require(raw, "system_info"));
    data.apply_device_list(require(raw, "device_list"));
    data.apply_tmp_resource(require(raw, "device_resource_info"));
    data.apply_device_list_speed(require(raw, "device_list_speed"));
    data.apply_client_list(require(raw, "client_list"));
    data.apply_client_list_speed(require(raw, "client_list_speed"));
    data.apply_tmp_wan_lan(require(raw, "wan_lan_status"));
    data.apply_tmp_mode(require(raw, "operation_mode"));
    data.apply_tmp_wifi(require(raw, "wifi_bands_info"));
    data.apply_tmp_wifi(require(raw, "wifi_bands"));
    data.apply_tmp_wifi(require(raw, "mlo"));
    data.tmp.apply_speedtest(require(raw, "speedtest"));
    data.tmp.apply_messages(require(raw, "messages"));
    data.tmp.apply_qos(require(raw, "qos_bandwidth"));
    data.tmp.apply_parental(require(raw, "parental_controls"));

    let mut detail = DetailData::default();
    detail.apply_blocked_list(require(raw, "blocked_list"));
    detail.apply_dhcp_leases(require(raw, "dhcp_leases"));
    detail.apply_reservations(require(raw, "reservations"));
    detail.apply_port_forwarding(require(raw, "port_forwarding"));
    detail.apply_ipv6(require(raw, "ipv6"));
    detail.apply_doh(require(raw, "doh"));
    detail.apply_upnp(require(raw, "upnp"));
    detail.apply_homeshield(require(raw, "homeshield"));
    detail.apply_led_schedule(require(raw, "led_schedule"));
    detail.apply_wireless_link(require(raw, "wireless_link"));
    detail.apply_firmware(require(raw, "firmware"));
    detail.apply_fast_roaming(require(raw, "ieee_802_11r"));
    detail.apply_beamforming(require(raw, "beamforming"));
    detail.apply_client_isolation(require(raw, "client_isolation"));
    detail.apply_reboot_schedule(require(raw, "reboot_schedule"));
    detail.apply_auto_update(require(raw, "auto_update"));
    detail.apply_timezone(require(raw, "timezone"));
    detail.apply_lan_ip(require(raw, "lan_ip"));
    detail.apply_dhcp_server(require(raw, "dhcp_server"));
    detail.apply_ddns(require(raw, "ddns"));
    detail.apply_iptv_vlan(require(raw, "iptv_vlan"));
    detail.apply_sip_alg(require(raw, "sip_alg"));
    detail.apply_mac_clone(require(raw, "mac_clone"));
    detail.apply_fixed_wan_port(require(raw, "fixed_wan_port"));
    detail.apply_static_routes(require(raw, "static_routes"));
    detail.apply_vpn_client(require(raw, "vpn_client_info"));
    detail.apply_internet_backup(require(raw, "internet_backup"));
    detail.apply_dpi_qos(require(raw, "dpi_qos"));
    detail.apply_network_quality(require(raw, "network_quality"));
    detail.apply_access_control_mode(require(raw, "access_control_mode"));
    detail.apply_access_control_list(require(raw, "access_control_white_list"));
    detail.apply_family_time(require(raw, "family_time"));
    detail.apply_family_care(require(raw, "family_care"));
    data.tmp.detail = detail;
    data.pulled_at = Some(Instant::now());
    data.pulled_at_unix = Some(pulled_at_unix as i64);

    let log = vec![
        CallRecord {
            when: "10:30:00".into(),
            endpoint: "device_list 0x400F",
            ok: true,
            note: "3 units".into(),
        },
        CallRecord {
            when: "10:30:00".into(),
            endpoint: "client_list 0x4012",
            ok: true,
            note: "3 clients".into(),
        },
        CallRecord {
            when: "10:30:01".into(),
            endpoint: "network_quality 0x4265",
            ok: true,
            note: "ok".into(),
        },
    ];

    UiSnapshot::from_net_with_log(&data, status, host, None, &log)
}

#[test]
fn raw_tmp_payloads_match_ui_snapshot_contract() {
    let dir = fixtures_dir();
    let raw_path = dir.join("tmp-raw-payloads.json");
    let raw_text = fs::read_to_string(&raw_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", raw_path.display()));
    let raw: Value = serde_json::from_str(&raw_text).expect("valid tmp-raw-payloads.json");

    let snap = build_snapshot_from_raw(&raw);

    // Core mesh, WAN/LAN, and mode parity
    assert_eq!(snap.status, "connected");
    assert_eq!(snap.host, "192.168.68.1");
    assert_eq!(snap.internet, "online");
    assert_eq!(snap.wan, "Dynamic IP · 203.0.113.42");
    assert_eq!(snap.gateway, "203.0.113.1");
    assert_eq!(snap.dns, "1.1.1.1 · 9.9.9.9");
    assert_eq!(snap.lan, "192.168.68.1");
    assert_eq!(snap.mode, "AP");

    // Performance: KB pair (441726 / 883452 = 0.5), never raw 441726%
    assert_eq!(snap.cpu, Some(14.0));
    assert!((snap.mem.expect("mem ratio") - 0.5).abs() < 1e-6);

    // Deco Units: hierarchy via parent_device_id + previous, per-unit telemetry & speed
    assert_eq!(snap.units.len(), 3);
    assert_eq!(snap.units[0].nickname, "Main Hall");
    assert!(snap.units[0].main);
    assert_eq!(snap.units[0].depth, 0);
    assert_eq!(snap.units[0].cpu, Some(14.0));
    assert!((snap.units[0].mem.unwrap() - 0.5).abs() < 1e-6);
    assert_eq!(snap.units[0].down_kbps, Some(28150.0));
    assert_eq!(snap.units[0].up_kbps, Some(4200.0));

    assert_eq!(snap.units[1].nickname, "Study");
    assert!(!snap.units[1].main);
    assert_eq!(snap.units[1].parent_mac, "AA-11-22-33-44-01");
    assert_eq!(snap.units[1].depth, 1);
    assert_eq!(snap.units[1].down_kbps, Some(12400.0));
    assert_eq!(snap.units[1].up_kbps, Some(850.0));

    assert_eq!(snap.units[2].nickname, "Loft");
    assert_eq!(snap.units[2].parent_mac, "AA-11-22-33-44-02");
    assert_eq!(snap.units[2].depth, 2);

    // Clients: linked_device_info.device_id -> unit_mac, connection_type -> interface, live speeds merged
    assert_eq!(snap.clients.len(), 3);
    assert_eq!(snap.clients[0].name, "Studio Tablet");
    assert_eq!(snap.clients[0].interface, "band5");
    assert_eq!(snap.clients[0].unit_mac, "AA-11-22-33-44-02");
    assert_eq!(snap.clients[0].down_kbps, 18500.0);
    assert_eq!(snap.clients[0].up_kbps, 2100.0);
    assert!(snap.clients[0].enable_priority);
    assert!(snap.clients[0].online);

    assert_eq!(snap.clients[1].name, "Workstation ETH");
    assert_eq!(snap.clients[1].interface, "wired");
    assert_eq!(snap.clients[1].unit_mac, "AA-11-22-33-44-01");
    assert_eq!(snap.clients[1].down_kbps, 6400.0);

    assert_eq!(snap.clients[2].name, "Smart Plug");
    assert_eq!(snap.clients[2].interface, "band2_4");
    assert_eq!(snap.clients[2].unit_mac, "AA-11-22-33-44-03");
    assert!(!snap.clients[2].online);
    assert!(snap.clients[2].internet_paused);

    // Wi-Fi: band5_1 + band5 merged into ONE "5 GHz" row with SSID + channel 48, nested IoT parsed
    assert_eq!(snap.ssid, "Home Mesh");
    assert_eq!(snap.guest, "Off · Home Mesh_Guest");
    assert_eq!(snap.iot, "Off · Home Mesh_IoT");
    assert_eq!(snap.mlo, "Off · Home Mesh_MLO · 5 GHz, 6 GHz");
    assert_eq!(snap.wifi_bands.len(), 3);
    let band5 = snap
        .wifi_bands
        .iter()
        .find(|b| b.label == "5 GHz")
        .expect("single 5 GHz band");
    assert_eq!(band5.ssid, "Home Mesh");
    assert_eq!(band5.channel, "48");
    assert_eq!(band5.width, "160MHz");
    assert_eq!(snap.fast_roaming, "On");
    assert_eq!(snap.beamforming, "On");
    assert_eq!(snap.client_isolation, "Off");

    // Units system & firmware parity (including wireless_link_down -> Off and base64 fw version)
    assert_eq!(snap.wireless_link, "Off");
    assert_eq!(snap.led_schedule, "On · Night mode 22:00–07:00");
    assert_eq!(snap.reboot_schedule, "On · Weekly (Sun) · 05:00");
    assert_eq!(snap.auto_update, "Off");
    assert_eq!(snap.timezone, "Asia/Bahrain · UTC+03:00");
    assert_eq!(snap.firmware_list.len(), 2);
    assert_eq!(snap.firmware_list[0].model, "X55Pro");
    assert!(!snap.firmware_list[0].need_upgrade);
    assert_eq!(snap.firmware_list[1].model, "BE63");
    assert!(snap.firmware_list[1].need_upgrade);
    assert_eq!(
        snap.firmware_list[1].new_version,
        "1.3.6 Build 26111812 Rel. 22591"
    );

    // Network parity
    assert_eq!(snap.lan_config, "192.168.68.1 · 255.255.252.0");
    assert_eq!(
        snap.dhcp_pool,
        "192.168.68.50 – 192.168.71.250 · GW 192.168.68.1"
    );
    assert_eq!(snap.ipv6, "On · dynamic_ip · 2001:db8::42");
    assert_eq!(snap.doh, "On · Cloudflare");
    assert_eq!(snap.upnp, "On");
    assert_eq!(snap.sip_alg, "On");
    assert_eq!(snap.ddns, "Off");
    assert_eq!(snap.iptv_vlan, "Off");
    assert_eq!(snap.mac_clone, "Off");
    assert_eq!(snap.fixed_wan_port, "Auto · Linked port 0 · 4 ports");
    assert_eq!(snap.vpn_client, "Off");
    assert_eq!(snap.internet_backup, "Off");
    assert_eq!(snap.dpi_qos, "Off");
    assert_eq!(snap.static_routes.len(), 1);
    assert_eq!(snap.dhcp_leases.len(), 1);
    assert_eq!(snap.reservations.len(), 1);
    assert_eq!(snap.port_forwarding.len(), 1);

    // Security & Parental parity
    assert_eq!(snap.homeshield, "Web · IoT");
    assert_eq!(
        snap.network_quality,
        "Channels optimal · 3 alerts (upnp, wps, firmware ver)"
    );
    assert_eq!(snap.access_control, "Block list · Guest isolated");
    assert_eq!(snap.access_control_list.len(), 1);
    assert_eq!(snap.family_time, "Off");
    assert_eq!(snap.family_care, "No profiles");
    assert_eq!(snap.parental_profiles.len(), 1);
    assert_eq!(snap.parental_profiles[0].name, "Kids");
    assert_eq!(snap.parental_profiles[0].client_count, 2);
    assert_eq!(snap.parental_profiles[0].filter_level, "teen");
    assert!(snap.parental_profiles[0].time_limits_enabled);
    assert!(snap.parental_profiles[0].bed_time_enabled);
    assert_eq!(snap.blocked_clients.len(), 1);
    assert_eq!(snap.blocked_clients[0].name, "Unknown Phone");

    // Messages, Speed Test & QoS parity
    assert_eq!(snap.messages.len(), 2);
    assert_eq!(
        snap.messages[0].detail,
        "Studio Tablet joined the network"
    );
    assert!(!snap.messages[0].read);
    assert_eq!(snap.speed_down, Some(942180.0));
    assert_eq!(snap.speed_up, Some(418520.0));
    assert_eq!(snap.speed_ping, Some(12.0));
    assert_eq!(snap.qos_down, Some(2560000.0));
    assert_eq!(snap.qos_up, Some(1280000.0));

    // Contract snapshot file sync check (consumed by Playwright tmp-parity.spec.ts)
    let contract_path = dir.join("tmp-parity-snapshot.json");
    let rendered = format!(
        "{}\n",
        serde_json::to_string_pretty(&snap).expect("serialize UiSnapshot")
    );
    if std::env::var("UPDATE_TMP_PARITY_SNAPSHOT").as_deref() == Ok("1") {
        fs::write(&contract_path, &rendered)
            .unwrap_or_else(|e| panic!("failed to write {}: {e}", contract_path.display()));
    } else {
        let committed_text = fs::read_to_string(&contract_path).unwrap_or_else(|e| {
            panic!(
                "missing {}: {e} (run UPDATE_TMP_PARITY_SNAPSHOT=1 cargo test --offline --test tmp_ui_parity)",
                contract_path.display()
            )
        });
        let committed: Value =
            serde_json::from_str(&committed_text).expect("valid tmp-parity-snapshot.json");
        let actual: Value = serde_json::to_value(&snap).expect("UiSnapshot as Value");
        assert_eq!(
            actual, committed,
            "UiSnapshot drifted from desktop/e2e/fixtures/tmp-parity-snapshot.json — re-run with UPDATE_TMP_PARITY_SNAPSHOT=1 if intentional"
        );
    }
}
