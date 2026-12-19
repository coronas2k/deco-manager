//! Serializable view model for the Tauri/Chakra UI — no secrets, no `Instant`.

use serde::{Deserialize, Serialize};

use crate::api::CallRecord;
use crate::state::{DecoUnit, NetData, SpeedTest, TmpData};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiLogLine {
    pub when: String,
    pub endpoint: String,
    pub note: String,
    pub ok: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiUnit {
    pub mac: String,
    pub nickname: String,
    pub model: String,
    pub ip: String,
    pub hardware: String,
    pub signal: String,
    pub online: bool,
    pub main: bool,
    pub depth: usize,
    pub firmware: String,
    pub parent_mac: String,
    pub need_upgrade: bool,
    pub new_version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiClient {
    pub name: String,
    pub kind: String,
    pub mac: String,
    pub ip: String,
    pub down_kbps: f64,
    pub up_kbps: f64,
    pub interface: String,
    pub online: bool,
    pub internet_paused: bool,
    pub enable_priority: bool,
    pub unit_mac: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiWifiBand {
    pub label: String,
    pub ssid: String,
    pub channel: String,
    pub width: String,
    pub enabled: Option<bool>,
    pub guest_ssid: String,
    pub guest_on: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiMessage {
    pub title: String,
    pub detail: String,
    pub time_unix: i64,
    pub read: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiBlockedClient {
    pub name: String,
    pub mac: String,
    pub kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiDhcpLease {
    pub name: String,
    pub ip: String,
    pub mac: String,
    pub lease_time: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiReservation {
    pub name: String,
    pub ip: String,
    pub mac: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiPortForward {
    pub name: String,
    pub protocol: String,
    pub external_port: String,
    pub internal_ip: String,
    pub internal_port: String,
    pub enabled: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiFirmwareInfo {
    pub model: String,
    pub hardware: String,
    pub current_version: String,
    pub new_version: String,
    pub need_upgrade: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UiSnapshot {
    pub status: String,
    pub host: String,
    pub error: String,
    pub network_name: String,
    pub mode: String,
    pub internet: String,
    pub wan: String,
    pub gateway: String,
    pub dns: String,
    pub lan: String,
    pub units: Vec<UiUnit>,
    pub units_reported: bool,
    pub clients: Vec<UiClient>,
    pub clients_reported: bool,
    pub client_filter: String,
    pub cpu: Option<f64>,
    pub mem: Option<f64>,
    pub ssid: String,
    pub guest: String,
    pub iot: String,
    pub mlo: String,
    pub wifi_bands: Vec<UiWifiBand>,
    pub qos_down: Option<f64>,
    pub qos_up: Option<f64>,
    pub speedtest_label: String,
    pub speed_down: Option<f64>,
    pub speed_up: Option<f64>,
    pub speed_ping: Option<f64>,
    pub speed_score: Option<u32>,
    pub speed_when_unix: Option<i64>,
    pub message_count: usize,
    pub messages_reported: bool,
    pub messages: Vec<UiMessage>,
    pub parental: String,
    pub blocked_clients: Vec<UiBlockedClient>,
    pub blocked_clients_reported: bool,
    pub dhcp_leases: Vec<UiDhcpLease>,
    pub dhcp_leases_reported: bool,
    pub reservations: Vec<UiReservation>,
    pub reservations_reported: bool,
    pub port_forwarding: Vec<UiPortForward>,
    pub port_forwarding_reported: bool,
    pub ipv6: String,
    pub doh: String,
    pub upnp: String,
    pub homeshield: String,
    pub led_schedule: String,
    pub wireless_link: String,
    pub firmware_list: Vec<UiFirmwareInfo>,
    pub firmware_reported: bool,
    pub pulled_at_unix: Option<i64>,
    pub sync_summary: String,
    pub log: Vec<UiLogLine>,
}

impl UiSnapshot {
    /// Build a snapshot from live mesh state and connection metadata.
    pub fn from_net(net: &NetData, status: &str, host: &str, error: Option<&str>) -> Self {
        Self::from_net_with_log(net, status, host, error, &[])
    }

    pub fn from_net_with_log(
        net: &NetData,
        status: &str,
        host: &str,
        error: Option<&str>,
        log: &[CallRecord],
    ) -> Self {
        let mode = if net.mode.sysmode.is_empty() {
            net.mode.workmode.clone()
        } else {
            net.mode.sysmode.clone()
        };

        let units: Vec<UiUnit> = net
            .units
            .iter()
            .map(|u| unit_row(u, net.units.as_slice()))
            .collect();

        let clients: Vec<UiClient> = net
            .clients
            .iter()
            .map(|c| UiClient {
                name: c.name.clone(),
                kind: c.kind.clone(),
                mac: c.mac.clone(),
                ip: c.ip.clone(),
                down_kbps: c.down_kbps,
                up_kbps: c.up_kbps,
                interface: c.interface.clone(),
                online: c.online,
                internet_paused: c.internet_paused,
                enable_priority: c.enable_priority,
                unit_mac: c.unit_mac.clone(),
            })
            .collect();

        let (cpu, mem) = if net.performance_reported {
            (net.performance.cpu, net.performance.mem)
        } else {
            (None, None)
        };

        let (qos_down, qos_up) = net
            .tmp
            .qos
            .as_ref()
            .map(|q| (Some(q.down_kbps), Some(q.up_kbps)))
            .unwrap_or((None, None));

        let (speedtest_label, speed_down, speed_up, speed_ping, speed_score, speed_when_unix) =
            match &net.tmp.speedtest {
                Some(s) => (
                    SpeedTest::result_band(s.down_kbps).to_string(),
                    Some(s.down_kbps),
                    Some(s.up_kbps),
                    Some(s.ping_ms),
                    Some(SpeedTest::racing_score(s.down_kbps)),
                    (s.when_unix > 0).then_some(s.when_unix),
                ),
                None if net.tmp.speedtest_seen => {
                    ("no result".into(), None, None, None, None, None)
                }
                None => (String::new(), None, None, None, None, None),
            };

        let messages = net
            .tmp
            .messages
            .iter()
            .filter_map(|m| {
                let title = if m.title.is_empty() {
                    m.kind.clone()
                } else {
                    m.title.clone()
                };
                if title.is_empty() && m.detail.is_empty() {
                    return None;
                }
                Some(UiMessage {
                    title,
                    detail: m.detail.clone(),
                    time_unix: m.time_unix,
                    read: m.read,
                })
            })
            .collect();

        let log = log
            .iter()
            .map(|c| UiLogLine {
                when: c.when.clone(),
                endpoint: c.endpoint.to_string(),
                note: c.note.clone(),
                ok: c.ok,
            })
            .collect();

        let detail = &net.tmp.detail;
        let blocked_clients = detail
            .blocked
            .iter()
            .map(|b| UiBlockedClient {
                name: b.name.clone(),
                mac: b.mac.clone(),
                kind: b.kind.clone(),
            })
            .collect();
        let dhcp_leases = detail
            .dhcp_leases
            .iter()
            .map(|l| UiDhcpLease {
                name: l.name.clone(),
                ip: l.ip.clone(),
                mac: l.mac.clone(),
                lease_time: l.lease_time.clone(),
            })
            .collect();
        let reservations = detail
            .reservations
            .iter()
            .map(|r| UiReservation {
                name: r.name.clone(),
                ip: r.ip.clone(),
                mac: r.mac.clone(),
            })
            .collect();
        let port_forwarding = detail
            .port_forwarding
            .iter()
            .map(|p| UiPortForward {
                name: p.name.clone(),
                protocol: p.protocol.clone(),
                external_port: p.external_port.clone(),
                internal_ip: p.internal_ip.clone(),
                internal_port: p.internal_port.clone(),
                enabled: p.enabled,
            })
            .collect();
        let firmware_list = detail
            .firmware
            .iter()
            .map(|f| UiFirmwareInfo {
                model: f.model.clone(),
                hardware: f.hardware_ver.clone(),
                current_version: f.current_version.clone(),
                new_version: f.new_version.clone(),
                need_upgrade: f.need_upgrade,
            })
            .collect();
        let upnp = match detail.upnp {
            Some(true) => "On".into(),
            Some(false) => "Off".into(),
            None => String::new(),
        };

        Self {
            status: status.to_string(),
            host: host.to_string(),
            error: error.unwrap_or("").to_string(),
            network_name: net.network_name.clone(),
            mode,
            internet: map_internet(&net.internet.raw),
            wan: net.wan.clone(),
            gateway: net.gateway.clone(),
            dns: net.dns.clone(),
            lan: net.lan.clone(),
            units,
            units_reported: net.units_reported,
            clients,
            clients_reported: net.clients_reported,
            client_filter: net.client_filter.clone(),
            cpu,
            mem,
            ssid: net.wifi.ssid.clone(),
            guest: feature_line(
                net.wifi.guest_seen,
                net.wifi.guest_on,
                &net.wifi.guest_ssid,
                "",
            ),
            iot: feature_line(net.wifi.iot_seen, net.wifi.iot_on, &net.wifi.iot_ssid, ""),
            mlo: feature_line(
                net.wifi.mlo_seen,
                net.wifi.mlo_on,
                &net.wifi.mlo_ssid,
                &net.wifi.mlo_band,
            ),
            wifi_bands: net
                .wifi
                .bands
                .iter()
                .map(|b| UiWifiBand {
                    label: b.label.clone(),
                    ssid: b.ssid.clone(),
                    channel: b.channel.clone(),
                    width: b.width.clone(),
                    enabled: b.enabled,
                    guest_ssid: b.guest_ssid.clone(),
                    guest_on: b.guest_enabled,
                })
                .collect(),
            qos_down,
            qos_up,
            speedtest_label,
            speed_down,
            speed_up,
            speed_ping,
            speed_score,
            speed_when_unix,
            message_count: net.tmp.messages.len(),
            messages_reported: net.tmp.messages_seen,
            messages,
            parental: parental_line(&net.tmp),
            blocked_clients,
            blocked_clients_reported: detail.blocked_seen,
            dhcp_leases,
            dhcp_leases_reported: detail.dhcp_leases_seen,
            reservations,
            reservations_reported: detail.reservations_seen,
            port_forwarding,
            port_forwarding_reported: detail.port_forwarding_seen,
            ipv6: if detail.ipv6_seen {
                detail.ipv6.clone()
            } else {
                String::new()
            },
            doh: if detail.doh_seen {
                detail.doh.clone()
            } else {
                String::new()
            },
            upnp,
            homeshield: if detail.homeshield_seen {
                detail.homeshield.clone()
            } else {
                String::new()
            },
            led_schedule: if detail.led_schedule_seen {
                detail.led_schedule.clone()
            } else {
                String::new()
            },
            wireless_link: if detail.wireless_link_seen {
                detail.wireless_link.clone()
            } else {
                String::new()
            },
            firmware_list,
            firmware_reported: detail.firmware_seen,
            pulled_at_unix: net.pulled_at_unix,
            sync_summary: net.web_sync_summary.clone().unwrap_or_default(),
            log,
        }
    }
}

fn unit_row(u: &DecoUnit, all: &[DecoUnit]) -> UiUnit {
    UiUnit {
        mac: u.mac.clone(),
        nickname: u.nickname.clone(),
        model: u.model.clone(),
        ip: u.ip.clone(),
        hardware: u.hardware_ver.clone(),
        signal: u.signal.clone(),
        online: u.online,
        main: u.is_main(),
        depth: u.depth(all),
        firmware: u.software_ver.clone(),
        parent_mac: u.parent_mac.clone(),
        need_upgrade: u.need_upgrade,
        new_version: u.new_version.clone(),
    }
}

fn feature_line(seen: bool, on: bool, name: &str, extra: &str) -> String {
    if !seen {
        return String::new();
    }
    let mut parts = vec![if on {
        "On".to_string()
    } else {
        "Off".to_string()
    }];
    if !name.is_empty() {
        parts.push(name.to_string());
    }
    if !extra.is_empty() {
        parts.push(extra.to_string());
    }
    parts.join(" · ")
}

fn parental_line(tmp: &TmpData) -> String {
    if !tmp.parental_seen {
        return String::new();
    }
    if tmp.parental.is_empty() {
        return "None".into();
    }
    let names: Vec<&str> = tmp
        .parental
        .iter()
        .map(|p| p.name.as_str())
        .filter(|name| !name.is_empty())
        .collect();
    if names.is_empty() {
        format!("{} profiles", tmp.parental.len())
    } else {
        names.join(", ")
    }
}

/// Empty `raw` is unreported; case-insensitive `online` is online; any other non-empty value is offline.
fn map_internet(raw: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        "unreported".into()
    } else if raw.eq_ignore_ascii_case("online") {
        "online".into()
    } else {
        "offline".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Client, DecoMessage};

    #[test]
    fn unreported_internet_is_not_offline() {
        let mut net = crate::state::NetData::default();
        let snap = UiSnapshot::from_net(&net, "disconnected", "", None);
        assert_eq!(snap.internet, "unreported");
        net.internet.raw = "offline".into();
        net.internet.online = false;
        let snap = UiSnapshot::from_net(&net, "connected", "192.168.15.165", None);
        assert_eq!(snap.internet, "offline");
    }

    #[test]
    fn snapshot_maps_enriched_unit_client_message_and_meta_fields() {
        let mut net = NetData::default();
        net.pulled_at_unix = Some(1_735_000_123);
        net.client_filter = "AA-BB-CC-DD-EE-01".into();
        net.units_reported = true;
        net.units = vec![
            DecoUnit {
                mac: "AA-BB-CC-DD-EE-01".into(),
                nickname: "Living Room".into(),
                model: "BE85".into(),
                role: "master".into(),
                parent_mac: String::new(),
                ip: "192.168.68.1".into(),
                online: true,
                software_ver: "1.0.0".into(),
                hardware_ver: "1.0".into(),
                need_upgrade: false,
                new_version: String::new(),
                ..DecoUnit::default()
            },
            DecoUnit {
                mac: "AA-BB-CC-DD-EE-02".into(),
                nickname: "Office".into(),
                model: "BE85".into(),
                role: "slave".into(),
                parent_mac: "AA-BB-CC-DD-EE-01".into(),
                ip: "192.168.68.2".into(),
                online: true,
                software_ver: "1.0.0".into(),
                hardware_ver: "1.0".into(),
                need_upgrade: true,
                new_version: "1.1.0".into(),
                ..DecoUnit::default()
            },
        ];
        net.clients_reported = true;
        net.clients = vec![
            Client {
                name: "Work Laptop".into(),
                kind: "laptop".into(),
                mac: "11-22-33-44-55-66".into(),
                ip: "192.168.68.50".into(),
                down_kbps: 12_500.0,
                up_kbps: 3_200.0,
                interface: "band5".into(),
                online: true,
                internet_paused: false,
                enable_priority: true,
                unit_mac: "AA-BB-CC-DD-EE-02".into(),
                ..Client::default()
            },
            Client {
                name: "Kid Tablet".into(),
                kind: "tablet".into(),
                mac: "11-22-33-44-55-77".into(),
                ip: "192.168.68.51".into(),
                down_kbps: 0.0,
                up_kbps: 0.0,
                interface: "band2_4".into(),
                online: false,
                internet_paused: true,
                enable_priority: false,
                unit_mac: "AA-BB-CC-DD-EE-01".into(),
                ..Client::default()
            },
        ];
        net.tmp.messages_seen = true;
        net.tmp.messages = vec![
            DecoMessage {
                kind: "security".into(),
                title: "New device".into(),
                detail: "Work Laptop joined".into(),
                time_unix: 1_735_000_010,
                read: false,
            },
            DecoMessage {
                kind: "firmware".into(),
                title: "Update available".into(),
                detail: "1.1.0 ready".into(),
                time_unix: 1_735_000_020,
                read: true,
            },
        ];
        net.tmp.speedtest_seen = true;
        net.tmp.speedtest = Some(SpeedTest {
            down_kbps: 75_000.0,
            up_kbps: 25_000.0,
            ping_ms: 8.5,
            when_unix: 1_735_000_000,
        });

        let snap = UiSnapshot::from_net(&net, "connected", "192.168.68.1", None);

        assert_eq!(snap.pulled_at_unix, Some(1_735_000_123));
        assert_eq!(snap.client_filter, "AA-BB-CC-DD-EE-01");
        assert!(snap.messages_reported);
        assert_eq!(snap.speed_score, Some(50));
        assert_eq!(snap.speed_when_unix, Some(1_735_000_000));

        assert_eq!(snap.units.len(), 2);
        assert_eq!(snap.units[0].parent_mac, "");
        assert!(!snap.units[0].need_upgrade);
        assert_eq!(snap.units[0].new_version, "");
        assert_eq!(snap.units[1].parent_mac, "AA-BB-CC-DD-EE-01");
        assert!(snap.units[1].need_upgrade);
        assert_eq!(snap.units[1].new_version, "1.1.0");
        assert_eq!(snap.units[1].depth, 1);

        assert_eq!(snap.clients.len(), 2);
        assert!(snap.clients[0].online);
        assert!(!snap.clients[0].internet_paused);
        assert!(snap.clients[0].enable_priority);
        assert_eq!(snap.clients[0].unit_mac, "AA-BB-CC-DD-EE-02");
        assert!(!snap.clients[1].online);
        assert!(snap.clients[1].internet_paused);
        assert!(!snap.clients[1].enable_priority);
        assert_eq!(snap.clients[1].unit_mac, "AA-BB-CC-DD-EE-01");

        assert_eq!(snap.messages.len(), 2);
        assert!(!snap.messages[0].read);
        assert!(snap.messages[1].read);

        let json = serde_json::to_value(&snap).expect("snapshot serializes to JSON");
        assert_eq!(json["pulled_at_unix"], 1_735_000_123);
        assert_eq!(json["client_filter"], "AA-BB-CC-DD-EE-01");
        assert_eq!(json["messages_reported"], true);
        assert_eq!(json["speed_score"], 50);
        assert_eq!(json["speed_when_unix"], 1_735_000_000);
        assert_eq!(json["units"][1]["parent_mac"], "AA-BB-CC-DD-EE-01");
        assert_eq!(json["units"][1]["need_upgrade"], true);
        assert_eq!(json["units"][1]["new_version"], "1.1.0");
        assert_eq!(json["clients"][0]["online"], true);
        assert_eq!(json["clients"][0]["internet_paused"], false);
        assert_eq!(json["clients"][0]["enable_priority"], true);
        assert_eq!(json["clients"][0]["unit_mac"], "AA-BB-CC-DD-EE-02");
        assert_eq!(json["messages"][0]["read"], false);
        assert_eq!(json["messages"][1]["read"], true);
    }

    #[test]
    fn speed_when_unix_is_none_when_zero_or_absent() {
        let mut net = NetData::default();
        let empty = UiSnapshot::from_net(&net, "disconnected", "", None);
        assert_eq!(empty.pulled_at_unix, None);
        assert_eq!(empty.client_filter, "");
        assert!(!empty.messages_reported);
        assert_eq!(empty.speed_score, None);
        assert_eq!(empty.speed_when_unix, None);

        net.tmp.speedtest_seen = true;
        net.tmp.speedtest = Some(SpeedTest {
            down_kbps: 120_000.0,
            up_kbps: 40_000.0,
            ping_ms: 4.0,
            when_unix: 0,
        });
        let zero_ts = UiSnapshot::from_net(&net, "connected", "192.168.68.1", None);
        assert_eq!(zero_ts.speed_score, Some(60));
        assert_eq!(zero_ts.speed_when_unix, None);

        net.tmp.speedtest = Some(SpeedTest {
            down_kbps: 120_000.0,
            up_kbps: 40_000.0,
            ping_ms: 4.0,
            when_unix: -5,
        });
        let neg_ts = UiSnapshot::from_net(&net, "connected", "192.168.68.1", None);
        assert_eq!(neg_ts.speed_when_unix, None);

        net.tmp.speedtest = Some(SpeedTest {
            down_kbps: 120_000.0,
            up_kbps: 40_000.0,
            ping_ms: 4.0,
            when_unix: 1_735_111_222,
        });
        let pos_ts = UiSnapshot::from_net(&net, "connected", "192.168.68.1", None);
        assert_eq!(pos_ts.speed_score, Some(60));
        assert_eq!(pos_ts.speed_when_unix, Some(1_735_111_222));
    }

    #[test]
    fn snapshot_maps_detail_domains_and_safe_defaults() {
        let mut net = NetData::default();
        let empty = UiSnapshot::from_net(&net, "disconnected", "", None);
        assert!(!empty.blocked_clients_reported);
        assert!(!empty.dhcp_leases_reported);
        assert!(!empty.reservations_reported);
        assert!(!empty.port_forwarding_reported);
        assert!(!empty.firmware_reported);
        assert_eq!(empty.ipv6, "");
        assert_eq!(empty.doh, "");
        assert_eq!(empty.upnp, "");
        assert_eq!(empty.homeshield, "");
        assert_eq!(empty.led_schedule, "");
        assert_eq!(empty.wireless_link, "");

        net.tmp
            .detail
            .apply_upnp(&serde_json::json!({ "enable": true }));
        net.tmp
            .detail
            .apply_ipv6(&serde_json::json!({ "enable_ipv6": false }));
        net.tmp
            .detail
            .apply_doh(&serde_json::json!({ "enable": true, "config": { "provider": "Quad9" } }));
        net.tmp.detail.apply_dhcp_leases(&serde_json::json!({
            "client_lease": [{ "name": "printer", "ip": "192.168.15.40", "mac": "AA:BB:CC:11:22:33", "lease_time": 3600 }]
        }));
        net.tmp.detail.apply_reservations(&serde_json::json!({
            "reservation_list": [{ "name": "nas", "ip": "192.168.15.10", "mac": "AA:BB:CC:11:22:44" }]
        }));
        net.tmp.detail.apply_blocked_list(&serde_json::json!({
            "client_list": [{ "name": "Guest Phone", "mac": "AA:BB:CC:11:22:55", "client_type": "phone" }]
        }));
        net.tmp.detail.apply_port_forwarding(&serde_json::json!({
            "port_forwarding_list": [{
                "name": "SSH",
                "protocol": "tcp",
                "external_port": 2222,
                "internal_ip": "192.168.15.10",
                "internal_port": 22,
                "enable": true
            }]
        }));
        net.tmp.detail.apply_firmware(&serde_json::json!({
            "fw_list": [{
                "model": "BE85",
                "hardware_ver": "1.0",
                "cur_ver": "1.0.0",
                "new_ver": "1.1.0",
                "need_upgrade": true
            }]
        }));

        let snap = UiSnapshot::from_net(&net, "connected", "192.168.15.1", None);
        assert_eq!(snap.upnp, "On");
        assert_eq!(snap.ipv6, "Off");
        assert_eq!(snap.doh, "On · Quad9");
        assert!(snap.dhcp_leases_reported);
        assert_eq!(snap.dhcp_leases.len(), 1);
        assert_eq!(snap.dhcp_leases[0].lease_time, "1h");
        assert!(snap.reservations_reported);
        assert_eq!(snap.reservations[0].ip, "192.168.15.10");
        assert!(snap.blocked_clients_reported);
        assert_eq!(snap.blocked_clients[0].name, "Guest Phone");
        assert!(snap.port_forwarding_reported);
        assert_eq!(snap.port_forwarding[0].external_port, "2222");
        assert!(snap.firmware_reported);
        assert_eq!(snap.firmware_list[0].model, "BE85");
    }
}
