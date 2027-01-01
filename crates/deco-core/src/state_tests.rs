use super::*;
use serde_json::json;

#[test]
fn apply_tmp_wan_reads_nested_status_and_ip() {
    let mut net = NetData::default();
    net.apply_tmp_wan_lan(&serde_json::json!({
        "wan": { "inet_status": "online", "ip": "203.0.113.8", "proto": "dhcp" }
    }));
    assert!(net.internet.online);
    assert_eq!(net.internet.raw, "online");
    assert_eq!(net.wan, "Dynamic IP · 203.0.113.8");
}

#[test]
fn apply_tmp_wan_reads_ip_info_and_ipv4_status() {
    let mut net = NetData::default();
    net.apply_tmp_wan_lan(&serde_json::json!({
        "wan": {
            "dial_type": "dynamic_ip",
            "ip_info": {
                "ip": "198.51.100.20",
                "gateway": "198.51.100.1",
                "dns1": "1.1.1.1",
                "dns2": "1.0.0.1"
            },
            "ipv4": { "inet_status": "ONLINE", "connect_type": "dhcp" }
        },
        "lan": { "ip_info": { "ip": "192.168.15.1" } }
    }));
    assert!(net.internet.online);
    assert_eq!(net.internet.raw, "ONLINE");
    assert_eq!(net.wan, "Dynamic IP · 198.51.100.20");
    assert_eq!(net.gateway, "198.51.100.1");
    assert_eq!(net.dns, "1.1.1.1 · 1.0.0.1");
    assert_eq!(net.lan, "192.168.15.1");
}

#[test]
fn apply_device_list_keeps_plain_nickname() {
    let mut net = NetData::default();
    net.apply_device_list(&serde_json::json!({
        "device_list": [{ "mac": "AA:BB:CC:DD:EE:FF", "nickname": "Living Room", "role": "master" }]
    }));
    assert_eq!(net.units.len(), 1);
    assert_eq!(net.units[0].nickname, "Living Room");
}

#[test]
fn apply_device_list_maps_mac_from_fixture() {
    use serde_json::json;
    let mac = "AA:BB:CC:DD:EE:01";
    let mut net = NetData::default();
    net.apply_device_list(&json!({
        "device_list": [{
            "mac": mac,
            "role": "master",
            "online": true,
            "group_status": "connected"
        }]
    }));
    assert_eq!(net.units.len(), 1);
    assert_eq!(net.units[0].mac, mac);
}

#[test]
fn apply_tmp_wifi_decodes_base64_ssid() {
    use serde_json::json;
    let mut net = NetData::default();
    // "DecoHome" in standard base64
    net.apply_tmp_wifi(&json!({
        "band2_4": {
            "host": { "ssid": "RGVjb0hvbWU=", "channel": "6" }
        }
    }));
    assert_eq!(net.wifi.ssid, "DecoHome");
}

#[test]
fn apply_tmp_wifi_reads_guest_bands_iot_and_mlo() {
    use serde_json::json;
    let mut net = NetData::default();
    net.apply_tmp_wifi(&json!({
        "band2_4": {
            "host": { "ssid": "RGVjb0hvbWU=", "channel": 6, "channel_width": "HT40", "enable": true },
            "guest": { "ssid": "R3Vlc3Q=", "enable": true }
        },
        "band5_1": { "host": { "ssid": "RGVjb0hvbWU=", "channel": 40, "enable": true } },
        "band6": { "host": { "enable": true, "channel": 37 } },
        "iot": { "host": { "enable": false, "ssid": "IoT" } },
        "mlo": { "host": { "enable": true, "ssid": "MLO", "band": ["band5", "band6"] } }
    }));
    assert_eq!(net.wifi.ssid, "DecoHome");
    assert!(net.wifi.guest_seen);
    assert!(net.wifi.guest_on);
    assert_eq!(net.wifi.guest_ssid, "Guest");
    assert_eq!(net.wifi.bands.len(), 3);
    assert!(net.wifi.channels.contains("2.4 GHz ch 6 HT40"));
    assert!(net.wifi.channels.contains("5 GHz ch 40"));
    assert!(net.wifi.iot_seen);
    assert!(!net.wifi.iot_on);
    assert_eq!(net.wifi.iot_ssid, "IoT");
    assert!(net.wifi.mlo_on);
    assert_eq!(net.wifi.mlo_ssid, "MLO");
    assert_eq!(net.wifi.mlo_band, "5 GHz, 6 GHz");
}

#[test]
fn apply_tmp_wifi_keeps_guest_from_the_first_read() {
    use serde_json::json;
    let mut net = NetData::default();
    net.apply_tmp_wifi(&json!({
        "band2_4": { "guest": { "ssid": "R3Vlc3Q=", "enable": true }, "host": { "ssid": "RGVjb0hvbWU=" } }
    }));
    net.apply_tmp_wifi(&json!({
        "band5_1": { "host": { "channel": 44 } }
    }));
    assert_eq!(net.wifi.guest_ssid, "Guest");
    assert_eq!(net.wifi.ssid, "DecoHome");
    assert!(
        net.wifi
            .bands
            .iter()
            .any(|b| b.id == "band5_1" && b.channel == "44")
    );
}

#[test]
fn apply_device_list_uses_master_internet_and_signal() {
    use serde_json::json;
    let mut net = NetData::default();
    net.apply_device_list(&json!({
        "device_list": [{
            "role": "master",
            "mac": "AA:BB:CC:DD:EE:FF",
            "ip": "192.168.15.1",
            "inet_status": "online",
            "signal_level": { "band2_4": 3, "band5": 4 }
        }]
    }));
    assert_eq!(net.units[0].ip, "192.168.15.1");
    assert_eq!(net.units[0].signal, "2.4 GHz 3 · 5 GHz 4");
    assert!(net.internet.online);
    assert_eq!(net.internet.raw, "online");
}

#[test]
fn apply_tmp_resource_uses_used_over_total_and_ignores_a_byte_count() {
    use serde_json::json;
    let mut counted = NetData::default();
    counted.apply_tmp_resource(&json!({ "mem": 443192 }));
    assert!(counted.performance.mem.is_none());

    let mut ratio = NetData::default();
    ratio.apply_tmp_resource(&json!({ "mem_used": 256.0, "mem_total": 512.0, "cpu_usage": 4.0 }));
    assert_eq!(ratio.performance.mem, Some(0.5));
    assert_eq!(ratio.performance.cpu, Some(4.0));
}

#[test]
fn apply_client_list_maps_one_client() {
    use serde_json::json;
    let mut net = NetData::default();
    net.apply_client_list(&json!({
        "client_list": [{
            "name": "phone-1",
            "mac": "11:22:33:44:55:66",
            "ip": "192.168.15.42",
            "online": true,
            "interface": "band5"
        }]
    }));
    assert_eq!(net.clients.len(), 1);
    assert_eq!(net.clients[0].mac, "11:22:33:44:55:66");
    assert_eq!(net.clients[0].name, "phone-1");
}

#[test]
fn the_network_of_a_client_is_not_its_link() {
    let mut net = NetData::default();
    net.apply_client_list(&json!({
        "client_list": [
            { "mac": "01", "online": false, "interface": "main", "wire_type": "unknown" },
            { "mac": "02", "online": true, "interface": "Guest" },
            { "mac": "03", "online": true, "interface": "iot", "wire_type": "wired" },
            { "mac": "04", "online": true, "interface": "main",
              "linked_device_info": { "connection_type": ["band5"] } },
        ]
    }));
    let links: Vec<&str> = net.clients.iter().map(|it| it.interface.as_str()).collect();
    assert_eq!(links, ["", "", "wired", "band5"]);
}

#[test]
fn apply_qos_stays_none_without_bandwidth_keys() {
    let mut tmp = TmpData::default();
    tmp.apply_qos(&serde_json::json!({ "bandwidth_mode": "auto" }));
    assert!(tmp.qos.is_none());
    tmp.apply_qos(&serde_json::json!({}));
    assert!(tmp.qos.is_none());
}

#[test]
fn missing_cpu_stays_unreported() {
    let net = NetData::default();
    assert_eq!(net.performance.cpu, None);
    assert_eq!(net.performance.mem, None);

    let mut partial = NetData::default();
    partial.apply_tmp_resource(&serde_json::json!({
        "device_list": [{ "mem_usage": 0.5 }]
    }));
    assert_eq!(partial.performance.cpu, None);
    assert_eq!(partial.performance.mem, Some(0.5));

    let mut zero = NetData::default();
    zero.apply_tmp_resource(&json!({ "device_list": [{ "cpu_usage": 0.0, "mem_usage": 0.0 }] }));
    assert_eq!(zero.performance.cpu, Some(0.0));
    assert_eq!(zero.performance.mem, Some(0.0));

    let mut absent = NetData::default();
    absent.apply_tmp_resource(&json!({}));
    assert_eq!(absent.performance.cpu, None);
}

#[test]
fn empty_client_list_is_a_real_empty_read() {
    let mut net = NetData::default();
    assert!(!net.clients_reported);
    net.apply_client_list(&serde_json::json!({ "client_list": [] }));
    assert!(net.clients_reported);
    assert!(net.clients.is_empty());
}

#[test]
fn empty_message_list_is_a_real_empty_read() {
    let mut tmp = TmpData::default();
    assert!(!tmp.messages_seen);
    tmp.apply_messages(&serde_json::json!({ "message_list": [] }));
    assert!(tmp.messages_seen);
    assert!(tmp.messages.is_empty());
}

#[test]
fn speedtest_without_rates_is_seen_but_empty() {
    let mut tmp = TmpData::default();
    tmp.apply_speedtest(&serde_json::json!({}));
    assert!(tmp.speedtest_seen);
    assert!(tmp.speedtest.is_none());
}

#[test]
fn order_units_tree_places_grandchildren_under_their_parent() {
    use serde_json::json;
    let mut net = NetData::default();
    net.apply_device_list(&json!({
        "device_list": [
            {
                "mac": "00:00:00:00:00:03",
                "role": "slave",
                "previous": "ff:00:00:00:00:02",
                "nickname": "Grandchild C"
            },
            {
                "mac": "FF:00:00:00:00:02",
                "role": "slave",
                "previous": "aa:00:00:00:00:01",
                "nickname": "Satellite B"
            },
            {
                "mac": "11:00:00:00:00:04",
                "role": "slave",
                "previous": "AA:00:00:00:00:01",
                "nickname": "Satellite D"
            },
            {
                "mac": "AA:00:00:00:00:01",
                "role": "master",
                "previous": "",
                "nickname": "Main"
            }
        ]
    }));

    let macs: Vec<&str> = net.units.iter().map(|u| u.mac.as_str()).collect();
    assert_eq!(
        macs,
        vec![
            "AA:00:00:00:00:01",
            "11:00:00:00:00:04",
            "FF:00:00:00:00:02",
            "00:00:00:00:00:03",
        ]
    );

    let depths: Vec<usize> = net.units.iter().map(|u| u.depth(&net.units)).collect();
    assert_eq!(depths, vec![0, 1, 1, 2]);
}

#[test]
fn order_units_tree_handles_parent_cycles_without_dropping_units() {
    let sat_b = DecoUnit {
        mac: "BB:00:00:00:00:01".into(),
        role: "slave".into(),
        parent_mac: "aa:00:00:00:00:02".into(),
        ..Default::default()
    };
    let sat_a = DecoUnit {
        mac: "AA:00:00:00:00:02".into(),
        role: "slave".into(),
        parent_mac: "bb:00:00:00:00:01".into(),
        ..Default::default()
    };

    let ordered = order_units_tree(vec![sat_b, sat_a]);
    let macs: Vec<&str> = ordered.iter().map(|u| u.mac.as_str()).collect();
    assert_eq!(macs, vec!["AA:00:00:00:00:02", "BB:00:00:00:00:01"]);
    assert_eq!(ordered[0].depth(&ordered), 1);
    assert_eq!(ordered[1].depth(&ordered), 1);

    let self_parent = DecoUnit {
        mac: "CC:00:00:00:00:03".into(),
        role: "slave".into(),
        parent_mac: "cc:00:00:00:00:03".into(),
        ..Default::default()
    };
    let ordered_self = order_units_tree(vec![self_parent]);
    assert_eq!(ordered_self.len(), 1);
    assert_eq!(ordered_self[0].depth(&ordered_self), 0);
}

#[test]
fn apply_client_list_speed_merges_by_normalized_mac() {
    let mut net = NetData::default();
    net.apply_client_list(&json!({
        "client_list": [
            {
                "name": "Laptop",
                "mac": "AA-BB-CC-DD-EE-01",
                "ip": "192.168.15.20",
                "down_speed": 0,
                "up_speed": 0
            }
        ]
    }));
    net.apply_client_list_speed(&json!({
        "client_list_speed": [
            {
                "mac": "aa:bb:cc:dd:ee:01",
                "down_speed": 42_500,
                "up_speed": 8_100
            },
            {
                "mac": "11:22:33:44:55:66",
                "down_speed": 999
            }
        ]
    }));
    assert_eq!(net.clients[0].down_kbps, 42_500.0);
    assert_eq!(net.clients[0].up_kbps, 8_100.0);
}

#[test]
fn detail_parsers_map_all_read_domains_defensively() {
    let mut d = DetailData::default();

    d.apply_blocked_list(&json!({
        "client_list": [
            { "name": "Rogue", "mac": "AA:BB:CC:00:00:01", "client_type": "phone" }
        ]
    }));
    assert!(d.blocked_seen);
    assert_eq!(d.blocked.len(), 1);
    assert_eq!(d.blocked[0].name, "Rogue");

    d.apply_dhcp_leases(&json!({
        "client_lease": [
            { "hostname": "nas", "ip": "192.168.15.10", "mac": "AA:BB:CC:00:00:02", "lease_time": 7260 }
        ]
    }));
    assert!(d.dhcp_leases_seen);
    assert_eq!(d.dhcp_leases[0].lease_time, "2h 1m");

    d.apply_reservations(&json!({
        "reservation_list": [
            { "name": "Server", "ip": "192.168.15.10", "mac": "AA:BB:CC:00:00:02" }
        ]
    }));
    assert!(d.reservations_seen);
    assert_eq!(d.reservations[0].ip, "192.168.15.10");

    d.apply_port_forwarding(&json!({
        "port_forwarding_list": [
            {
                "name": "HTTPS",
                "protocol": "tcp",
                "external_port": 443,
                "internal_ip": "192.168.15.10",
                "internal_port": 8443,
                "enable": true
            }
        ]
    }));
    assert!(d.port_forwarding_seen);
    assert_eq!(d.port_forwarding[0].protocol, "TCP");
    assert_eq!(d.port_forwarding[0].external_port, "443");
    assert_eq!(d.port_forwarding[0].enabled, Some(true));

    d.apply_ipv6(&json!({
        "enable_ipv6": true,
        "wan": { "dial_type": "dynamic", "ip": "2001:db8::1" }
    }));
    assert_eq!(d.ipv6, "On · dynamic · 2001:db8::1");

    d.apply_doh(&json!({
        "enable": true,
        "config": { "provider": "Cloudflare" }
    }));
    assert_eq!(d.doh, "On · Cloudflare");

    d.apply_upnp(&json!({ "enable": false }));
    assert_eq!(d.upnp, Some(false));

    d.apply_homeshield(&json!({
        "web_protection": { "enable": true },
        "intrusion_prevention": true,
        "iot_protection": false
    }));
    assert_eq!(d.homeshield, "Web · Intrusion");

    d.apply_led_schedule(&json!({
        "enable": true,
        "enable_night_mode": true,
        "schedule": { "time_begin": 1320, "time_end": 420 }
    }));
    assert_eq!(d.led_schedule, "On · Night mode 22:00–07:00");
    // A BE63 with firmware 1.3.5: the times stand beside an empty list.
    d.apply_led_schedule(&json!({
        "enable": true,
        "enable_night_mode": true,
        "led_individual_control": false,
        "schedule": [],
        "time_begin": 1320,
        "time_end": 390
    }));
    assert_eq!(d.led_schedule, "On · Night mode 22:00–06:30");
    d.apply_led_schedule(&json!({ "enable": true, "enable_night_mode": false }));
    assert_eq!(d.led_schedule, "On · Night mode off");
    d.apply_led_schedule(&json!({ "enable": false, "enable_night_mode": false }));
    assert_eq!(d.led_schedule, "Off");

    d.apply_wireless_link(&json!({
        "band2_4": { "enable": true, "channel": 6 },
        "band5_1": { "enable": true, "channel": 36 },
        "band6": { "enable": false }
    }));
    assert_eq!(d.wireless_link, "2.4 GHz ch 6 · 5 GHz ch 36");

    d.apply_firmware(&json!({
        "fw_list": [
            {
                "model": "BE85",
                "hardware_ver": "1.0",
                "cur_ver": "1.0.5",
                "new_ver": "1.1.0",
                "need_to_upgrade": true
            }
        ]
    }));
    assert!(d.firmware_seen);
    assert_eq!(d.firmware[0].model, "BE85");
    assert!(d.firmware[0].need_upgrade);
}

#[test]
fn per_unit_resource_and_speed_attach_by_device_id_and_mac() {
    let mut net = NetData::default();
    net.apply_device_list(&json!({
        "device_list": [
            { "device_id": "id-main", "mac": "AA:BB:CC:00:00:01", "role": "master", "nickname": "Main" },
            { "device_id": "id-sat", "mac": "AA:BB:CC:00:00:02", "role": "slave", "previous": "AA:BB:CC:00:00:01", "nickname": "Office" }
        ]
    }));
    net.apply_tmp_resource(&json!({
        "device_list": [
            { "device_id": "id-sat", "cpu_usage": 22.0, "mem_usage": 48.0 },
            { "device_id": "id-main", "cpu_usage": 15.0, "mem_usage": 60.0 }
        ]
    }));
    assert_eq!(net.performance.cpu, Some(15.0));
    assert_eq!(net.performance.mem, Some(60.0));
    assert_eq!(net.units[0].cpu, Some(15.0));
    assert_eq!(net.units[0].mem, Some(60.0));
    assert_eq!(net.units[1].cpu, Some(22.0));
    assert_eq!(net.units[1].mem, Some(48.0));

    net.apply_device_list_speed(&json!({
        "device_list": [
            { "device_id": "id-main", "down_speed": 120_000, "up_speed": 15_000 },
            { "mac": "aa-bb-cc-00-00-02", "down_speed": 45_000, "up_speed": -1 }
        ]
    }));
    assert_eq!(net.units[0].down_kbps, Some(120_000.0));
    assert_eq!(net.units[0].up_kbps, Some(15_000.0));
    assert_eq!(net.units[1].down_kbps, Some(45_000.0));
    assert_eq!(net.units[1].up_kbps, None);
}

#[test]
fn detail_parsers_and_enriched_parental_map_defensively() {
    let mut d = DetailData::default();

    d.apply_fast_roaming(&json!({ "enable": true }));
    d.apply_beamforming(&json!({ "enable": true }));
    d.apply_client_isolation(&json!({ "enable": false }));
    assert_eq!(d.fast_roaming, Some(true));
    assert_eq!(d.beamforming, Some(true));
    assert_eq!(d.client_isolation, Some(false));

    d.apply_reboot_schedule(
        &json!({ "enable": true, "setting": { "mode": "weekly", "time": 180 } }),
    );
    assert_eq!(d.reboot_schedule, "On · Weekly · 03:00");
    d.apply_auto_update(&json!({ "enable_auto_update": true }));
    assert_eq!(d.auto_update, Some(true));
    d.apply_timezone(&json!({ "tz_region": "Asia/Riyadh", "timezone": 180 }));
    assert_eq!(d.timezone, "Asia/Riyadh · UTC+03:00");

    d.apply_lan_ip(&json!({ "lan_ip": { "ip": "192.168.15.1", "mask": "255.255.255.0" }, "dns_server_ip": "1.1.1.1" }));
    assert_eq!(d.lan_config, "192.168.15.1 · 255.255.255.0 · DNS 1.1.1.1");
    d.apply_dhcp_server(&json!({ "enable": true, "start_ip": "192.168.15.100", "end_ip": "192.168.15.250", "gateway": "192.168.15.1" }));
    assert_eq!(
        d.dhcp_pool,
        "192.168.15.100 – 192.168.15.250 · GW 192.168.15.1"
    );
    d.apply_ddns(&json!({ "ddns_enable": true, "ddns_info": { "mode": "tplink", "domain_name": "home.tplinkdns.com", "password": "secret" } }));
    assert_eq!(d.ddns, "On · tplink · home.tplinkdns.com");
    assert!(!d.ddns.contains("secret"));
    d.apply_iptv_vlan(&json!({ "vlan": { "enable": true, "isp_name": "Custom", "id": 35 } }));
    assert_eq!(d.iptv_vlan, "On · Custom · VLAN 35");
    d.apply_sip_alg(&json!({ "enable": false }));
    assert_eq!(d.sip_alg, Some(false));
    d.apply_mac_clone(&json!({ "clone_mode": "custom", "mac": "AA:BB:CC:11:22:33" }));
    assert_eq!(d.mac_clone, "custom · AA:BB:CC:11:22:33");
    d.apply_fixed_wan_port(
        &json!({ "fixed_wan_port": 1, "linked_port": 1, "port_list": [{}, {}] }),
    );
    assert_eq!(d.fixed_wan_port, "Port 1 · Linked port 1 · 2 ports");
    d.apply_vpn_client(&json!({ "enable": true, "client_access": "all_clients", "server_setting": { "type": "wireguard", "status": "connected", "private_key": "topsecret" } }));
    assert_eq!(d.vpn_client, "On · wireguard · connected · all clients");
    assert!(!d.vpn_client.contains("topsecret"));
    d.apply_internet_backup(&json!({ "enable": true, "client_access": "all_clients", "hotspot_list": [{ "ssid": "Phone", "password": "secret" }] }));
    assert_eq!(d.internet_backup, "On · all clients · 1 hotspot");
    assert!(!d.internet_backup.contains("secret"));
    d.apply_dpi_qos(&json!({ "enable": true, "dpi_qos_mode_info": { "mode": "gaming" }, "most_used_apps": [{}, {}] }));
    assert_eq!(d.dpi_qos, "gaming · 2 tracked apps");
    d.apply_static_routes(&json!({
        "route_static_list": [{
            "name": "Lab",
            "network": "10.0.0.0",
            "mask": "255.255.255.0",
            "gateway": "192.168.15.2",
            "interface": "lan",
            "enable": true
        }]
    }));
    assert!(d.static_routes_seen);
    assert_eq!(d.static_routes.len(), 1);
    assert_eq!(d.static_routes[0].network, "10.0.0.0");

    d.apply_access_control_mode(&json!({ "access_control_mode": "block_list", "guest_network_access": false, "new_device_notify": true }));
    assert_eq!(
        d.access_control,
        "Block list · Guest isolated · New-device alerts on"
    );
    d.apply_access_control_list(&json!({ "client_list": [{ "name": "Guest", "mac": "AA:BB:CC:00:00:99", "client_type": "phone" }] }));
    assert!(d.access_control_list_seen);
    assert_eq!(d.access_control_list.len(), 1);
    d.apply_network_quality(
        &json!({ "network_quality": { "status": "good", "score": 95, "issue_count": 0 } }),
    );
    assert_eq!(d.network_quality, "good · Score 95 · No issues");
    d.apply_family_time(
        &json!({ "enable": true, "remaining_time": 1800, "client_list": ["m1", "m2"] }),
    );
    assert_eq!(d.family_time, "Paused · 30m left · 2 devices");
    d.apply_family_care(&json!({ "family_care": { "enable": true, "status": "active" } }));
    assert_eq!(d.family_care, "On · active");

    let mut tmp = TmpData::default();
    tmp.apply_parental(&json!({
        "owner_list": [{
            "name": "Kids",
            "internet_blocked": true,
            "client_list": ["AA:BB:CC:00:00:01", "AA:BB:CC:00:00:02"],
            "filter_level": "child",
            "time_limits": { "enable": true },
            "bed_time": { "enable": true },
            "off_time": { "enable": false }
        }]
    }));
    assert_eq!(tmp.parental.len(), 1);
    assert_eq!(tmp.parental[0].name, "Kids");
    assert!(tmp.parental[0].internet_blocked);
    assert_eq!(tmp.parental[0].client_count, 2);
    assert_eq!(tmp.parental[0].filter_level, "child");
    assert!(tmp.parental[0].time_limits_enabled);
    assert!(tmp.parental[0].bed_time_enabled);
    assert!(!tmp.parental[0].off_time_enabled);
}

#[test]
fn real_hardware_shapes_parse_cleanly() {
    use serde_json::json;

    let mut net = NetData::default();
    net.apply_device_list(&json!({
        "device_list": [{ "role": "master", "device_id": "M1", "mac": "AA:BB:CC:00:00:01" }]
    }));
    net.apply_tmp_resource(&json!({
        "device_list": [{
            "device_id": "M1",
            "cpu_usage": 15,
            "memory_usage": 441726,
            "memory_total": 883452
        }]
    }));
    assert_eq!(net.units[0].cpu, Some(15.0));
    assert_eq!(net.units[0].mem, Some(0.5));
    assert_eq!(net.performance.mem, Some(0.5));

    let mut lone_kb = NetData::default();
    lone_kb.apply_tmp_resource(&json!({ "memory_usage": 441726 }));
    assert!(lone_kb.performance.mem.is_none());

    let mut d = DetailData::default();
    d.apply_reboot_schedule(&json!({
        "enable": true,
        "setting": { "day": 0, "mode": "every_week", "time": 300 }
    }));
    assert_eq!(d.reboot_schedule, "On · Weekly (Mon) · 05:00");

    d.apply_family_time(&json!({
        "enable": "false",
        "remaining_time": 0,
        "client_list": []
    }));
    assert_eq!(d.family_time, "Off");

    d.apply_family_care(&json!({ "family_care": [] }));
    assert_eq!(d.family_care, "No profiles");

    d.apply_network_quality(&json!({
        "network_quality": {
            "state": "idle",
            "detail": [{ "type": "channel_quality", "state": "optimal" }]
        },
        "network_security": {
            "state": "idle",
            "detail": [
                { "type": "upnp", "state": "unsafe" },
                { "type": "wps", "state": "unsafe" },
                { "type": "dmz", "state": "safe" }
            ]
        }
    }));
    assert_eq!(d.network_quality, "Channels optimal · 2 alerts (upnp, wps)");

    d.apply_firmware(&json!({
        "fw_list": [{
            "device_model": "BE63",
            "new_version": "MS4zLjYgQnVpbGQgMjYxMTE4MTIgUmVsLiAyMjU5MQ==",
            "need_to_upgrade": true
        }]
    }));
    assert_eq!(d.firmware.len(), 1);
    assert_eq!(d.firmware[0].new_version, "1.3.6 Build 26111812 Rel. 22591");
}

// The rules of docs/specifications/protocol/06-normalisation.md.

fn unit_named(unit: Value) -> String {
    let mut net = NetData::default();
    net.apply_device_list(&json!({ "device_list": [unit] }));
    net.units.remove(0).nickname
}

fn client(client: Value) -> Client {
    let mut net = NetData::default();
    net.apply_client_list(&json!({ "client_list": [client] }));
    net.clients.remove(0)
}

#[test]
fn text_is_decoded_only_when_it_is_really_encoded() {
    for (sent, shown) in [
        ("S2l0Y2hlbiBUVg==", "Kitchen TV"),
        ("QUJD", "ABC"),
        ("AAAA", "AAAA"),
        ("my-tablet", "my-tablet"),
        ("S2l0Y2hlbiBUVg", "S2l0Y2hlbiBUVg"),
        ("/////w==", "/////w=="),
        ("", ""),
    ] {
        assert_eq!(client(json!({ "name": sent })).name, shown, "{sent}");
    }
}

#[test]
fn a_unit_has_its_own_name_only_when_the_location_is_custom() {
    let own = "TWFpbiBIYWxs";
    for (unit, shown) in [
        (json!({ "nickname": "office" }), "Office"),
        (json!({ "nickname": "master_bedroom" }), "Master Bedroom"),
        (json!({ "nickname": "bXkgcm9vbQ==" }), "my room"),
        (
            json!({ "nickname": "custom", "custom_nickname": own }),
            "Main Hall",
        ),
        (
            json!({ "nickname": "Y3VzdG9t", "custom_nickname": own }),
            "Main Hall",
        ),
        (
            json!({ "nickname": "office", "custom_nickname": own }),
            "Office",
        ),
        (json!({ "custom_nickname": own }), "Main Hall"),
        (json!({}), ""),
    ] {
        assert_eq!(unit_named(unit.clone()), shown, "{unit}");
    }
}

#[test]
fn a_client_without_an_online_key_is_offline() {
    assert!(!client(json!({ "mac": "02-00-5E-10-00-01" })).online);
    assert!(client(json!({ "online": 1 })).online);
}

#[test]
fn an_unknown_client_speed_differs_from_no_traffic() {
    let mut net = NetData::default();
    net.apply_client_list(&json!({ "client_list": [
        { "mac": "02-00-5E-10-00-01", "online": true },
        { "mac": "02-00-5E-10-00-02", "online": true },
        { "mac": "02-00-5E-10-00-03", "online": true }
    ] }));
    let speeds = |net: &NetData| {
        net.clients
            .iter()
            .map(|c| (c.down_kbps, c.up_kbps))
            .collect::<Vec<_>>()
    };
    assert_eq!(speeds(&net), [(-1.0, -1.0); 3]);
    net.apply_client_list_speed(&json!({ "client_list_speed": [
        { "mac": "02:00:5e:10:00:01", "down_speed": "18500", "up_speed": 7 },
        { "mac": "02-00-5E-10-00-02", "down_speed": -1, "up_speed": "none" }
    ] }));
    assert_eq!(speeds(&net), [(18500.0, 7.0), (-1.0, -1.0), (0.0, 0.0)]);
}

#[test]
fn placeholders_are_not_shown_as_values() {
    let mut tmp = TmpData::default();
    let qos = |set| json!({ "has_set_bandwidth": set, "upstream_bandwidth": 100, "downstream_bandwidth": "100" });
    tmp.apply_qos(&qos(false));
    assert!(tmp.qos.is_none());
    tmp.apply_qos(&qos(true));
    assert_eq!(tmp.qos.expect("set").down_kbps, 100.0);

    let mut tmp = TmpData::default();
    tmp.apply_speedtest(&json!({ "down_speed": -1, "up_speed": -1 }));
    assert!(tmp.speedtest_seen && tmp.speedtest.is_none());
}

#[test]
fn the_channel_in_use_comes_before_the_setting() {
    for (band, shown) in [
        (
            json!({ "backhaul": { "channel": 44 }, "radio": { "channel": "0" } }),
            "44",
        ),
        (json!({ "radio": { "channel": "36" } }), "36"),
        (json!({ "radio": { "channel": "0" } }), "Auto"),
        (json!({}), ""),
    ] {
        let mut net = NetData::default();
        net.apply_tmp_wifi(&json!({ "band5_1": band }));
        assert_eq!(net.wifi.bands[0].channel, shown);
    }
}
