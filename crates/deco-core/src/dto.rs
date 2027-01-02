//! The snapshot the user interface receives. It carries no secrets.

use serde::{Deserialize, Serialize};

use crate::format::{speed_band, speed_score};
use crate::state::{DecoUnit, NetData, TmpData};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiLogLine {
    /// Unix seconds, written as text.
    pub when: String,
    pub endpoint: String,
    pub note: String,
    pub ok: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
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
    pub cpu: Option<f64>,
    pub mem: Option<f64>,
    pub down_kbps: Option<f64>,
    pub up_kbps: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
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

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiWifiBand {
    pub label: String,
    pub ssid: String,
    pub channel: String,
    pub width: String,
    pub enabled: Option<bool>,
    pub guest_ssid: String,
    pub guest_on: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiMessage {
    pub title: String,
    pub detail: String,
    pub time_unix: i64,
    pub read: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiBlockedClient {
    pub name: String,
    pub mac: String,
    pub kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiDhcpLease {
    pub name: String,
    pub ip: String,
    pub mac: String,
    pub lease_time: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiReservation {
    pub name: String,
    pub ip: String,
    pub mac: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiPortForward {
    pub name: String,
    pub protocol: String,
    pub external_port: String,
    pub internal_ip: String,
    pub internal_port: String,
    pub enabled: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiFirmwareInfo {
    pub model: String,
    pub hardware: String,
    pub current_version: String,
    pub new_version: String,
    pub need_upgrade: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiParentalProfile {
    pub name: String,
    pub internet_blocked: bool,
    pub client_count: usize,
    pub filter_level: String,
    pub time_limits_enabled: bool,
    pub bed_time_enabled: bool,
    pub off_time_enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
pub struct UiStaticRoute {
    pub name: String,
    pub network: String,
    pub mask: String,
    pub gateway: String,
    pub interface: String,
    pub enabled: Option<bool>,
}

/// Why the app stays away from the router. It decides what is shown before
/// `status` does.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum UiConnectionState {
    #[default]
    #[serde(rename = "")]
    None,
    Locked,
    Paused,
    Waiting,
    Unreachable,
    HostKeyChanged,
    Unsupported,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct UiConnection {
    pub state: UiConnectionState,
    /// The next automatic try, for `waiting`.
    pub retry_at_unix: Option<i64>,
    /// SHA-256 fingerprints, for `host_key_changed`.
    pub old_fingerprint: String,
    pub new_fingerprint: String,
    /// The login store is missing or locked: the login lives in memory only.
    pub login_not_saved: bool,
}

/// A Deco that answered the search on the local network.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(export)]
pub struct UiFoundDeco {
    pub ip: String,
    /// Empty when the Deco did not report its model.
    pub model: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[ts(export)]
pub struct UiSnapshot {
    pub connection: UiConnection,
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
    pub parental_profiles: Vec<UiParentalProfile>,
    pub parental_reported: bool,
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
    pub fast_roaming: String,
    pub beamforming: String,
    /// Empty when this firmware does not have it, as the next one.
    pub monthly_report: String,
    pub eco_mode: String,
    pub client_isolation: String,
    pub reboot_schedule: String,
    pub auto_update: String,
    pub timezone: String,
    pub lan_config: String,
    pub dhcp_pool: String,
    pub ddns: String,
    pub iptv_vlan: String,
    pub sip_alg: String,
    pub mac_clone: String,
    pub fixed_wan_port: String,
    pub vpn_client: String,
    pub internet_backup: String,
    pub dpi_qos: String,
    pub static_routes: Vec<UiStaticRoute>,
    pub static_routes_reported: bool,
    pub access_control: String,
    pub access_control_list: Vec<UiBlockedClient>,
    pub access_control_list_reported: bool,
    pub network_quality: String,
    pub family_time: String,
    pub family_care: String,
    pub pulled_at_unix: Option<i64>,
    pub sync_summary: String,
    pub log: Vec<UiLogLine>,
}

impl UiSnapshot {
    /// Builds the snapshot from the network state and the state of the connection.
    pub fn from_net(
        net: &NetData,
        status: &str,
        host: &str,
        error: Option<&str>,
        log: Vec<UiLogLine>,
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
                    speed_band(s.down_kbps).to_string(),
                    Some(s.down_kbps),
                    Some(s.up_kbps),
                    Some(s.ping_ms),
                    Some(speed_score(s.down_kbps)),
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
        let parental_profiles = net
            .tmp
            .parental
            .iter()
            .map(|p| UiParentalProfile {
                name: p.name.clone(),
                internet_blocked: p.internet_blocked,
                client_count: p.client_count,
                filter_level: p.filter_level.clone(),
                time_limits_enabled: p.time_limits_enabled,
                bed_time_enabled: p.bed_time_enabled,
                off_time_enabled: p.off_time_enabled,
            })
            .collect();
        let static_routes = detail
            .static_routes
            .iter()
            .map(|r| UiStaticRoute {
                name: r.name.clone(),
                network: r.network.clone(),
                mask: r.mask.clone(),
                gateway: r.gateway.clone(),
                interface: r.interface.clone(),
                enabled: r.enabled,
            })
            .collect();
        let access_control_list = detail
            .access_control_list
            .iter()
            .map(|b| UiBlockedClient {
                name: b.name.clone(),
                mac: b.mac.clone(),
                kind: b.kind.clone(),
            })
            .collect();

        Self {
            connection: UiConnection::default(),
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
            guest: match (net.wifi.guest_mixed, net.wifi.guest_ssid.as_str()) {
                (true, "") => "Differs between bands".into(),
                (true, name) => format!("Differs between bands · {name}"),
                _ => feature_line(
                    net.wifi.guest_seen,
                    net.wifi.guest_on,
                    &net.wifi.guest_ssid,
                    "",
                ),
            },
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
            parental_profiles,
            parental_reported: net.tmp.parental_seen,
            blocked_clients,
            blocked_clients_reported: detail.blocked_seen,
            dhcp_leases,
            dhcp_leases_reported: detail.dhcp_leases_seen,
            reservations,
            reservations_reported: detail.reservations_seen,
            port_forwarding,
            port_forwarding_reported: detail.port_forwarding_seen,
            ipv6: seen_text(detail.ipv6_seen, &detail.ipv6),
            doh: seen_text(detail.doh_seen, &detail.doh),
            upnp: opt_bool_label(detail.upnp),
            homeshield: seen_text(detail.homeshield_seen, &detail.homeshield),
            led_schedule: seen_text(detail.led_schedule_seen, &detail.led_schedule),
            wireless_link: seen_text(detail.wireless_link_seen, &detail.wireless_link),
            firmware_list,
            firmware_reported: detail.firmware_seen,
            fast_roaming: opt_bool_label(detail.fast_roaming),
            beamforming: opt_bool_label(detail.beamforming),
            monthly_report: opt_bool_label(detail.monthly_report),
            eco_mode: detail.eco_mode.clone(),
            client_isolation: opt_bool_label(detail.client_isolation),
            reboot_schedule: seen_text(detail.reboot_schedule_seen, &detail.reboot_schedule),
            auto_update: opt_bool_label(detail.auto_update),
            timezone: seen_text(detail.timezone_seen, &detail.timezone),
            lan_config: seen_text(detail.lan_config_seen, &detail.lan_config),
            dhcp_pool: seen_text(detail.dhcp_pool_seen, &detail.dhcp_pool),
            ddns: seen_text(detail.ddns_seen, &detail.ddns),
            iptv_vlan: seen_text(detail.iptv_vlan_seen, &detail.iptv_vlan),
            sip_alg: opt_bool_label(detail.sip_alg),
            mac_clone: seen_text(detail.mac_clone_seen, &detail.mac_clone),
            fixed_wan_port: seen_text(detail.fixed_wan_port_seen, &detail.fixed_wan_port),
            vpn_client: seen_text(detail.vpn_client_seen, &detail.vpn_client),
            internet_backup: seen_text(detail.internet_backup_seen, &detail.internet_backup),
            dpi_qos: seen_text(detail.dpi_qos_seen, &detail.dpi_qos),
            static_routes,
            static_routes_reported: detail.static_routes_seen,
            access_control: seen_text(detail.access_control_seen, &detail.access_control),
            access_control_list,
            access_control_list_reported: detail.access_control_list_seen,
            network_quality: seen_text(detail.network_quality_seen, &detail.network_quality),
            family_time: seen_text(detail.family_time_seen, &detail.family_time),
            family_care: seen_text(detail.family_care_seen, &detail.family_care),
            pulled_at_unix: net.pulled_at_unix,
            sync_summary: net.sync_summary.clone().unwrap_or_default(),
            log,
        }
    }
}

fn opt_bool_label(v: Option<bool>) -> String {
    match v {
        Some(true) => "On".into(),
        Some(false) => "Off".into(),
        None => String::new(),
    }
}

fn seen_text(seen: bool, s: &str) -> String {
    if seen { s.to_string() } else { String::new() }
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
        cpu: u.cpu,
        mem: u.mem,
        down_kbps: u.down_kbps,
        up_kbps: u.up_kbps,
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

/// Online or offline only when the router says exactly that.
fn map_internet(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        state @ ("online" | "offline") => state.into(),
        _ => "unreported".into(),
    }
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)]
mod tests {
    use super::*;
    use crate::state::{Client, DecoMessage, SpeedTest};

    #[test]
    fn connection_states_have_the_agreed_names() {
        use UiConnectionState::*;
        let names = [
            None,
            Locked,
            Paused,
            Waiting,
            Unreachable,
            HostKeyChanged,
            Unsupported,
        ]
        .map(|state| serde_json::to_value(state).expect("serialises"));
        assert_eq!(
            names,
            [
                "",
                "locked",
                "paused",
                "waiting",
                "unreachable",
                "host_key_changed",
                "unsupported"
            ]
        );
    }

    #[test]
    fn unreported_internet_is_not_offline() {
        let mut net = crate::state::NetData::default();
        let snap = UiSnapshot::from_net(&net, "disconnected", "", None, Vec::new());
        assert_eq!(snap.internet, "unreported");
        net.internet.raw = "offline".into();
        net.internet.online = false;
        let snap = UiSnapshot::from_net(&net, "connected", "192.168.15.165", None, Vec::new());
        assert_eq!(snap.internet, "offline");
    }

    #[test]
    fn internet_is_offline_only_when_the_router_says_so() {
        for (raw, shown) in [
            ("ONLINE", "online"),
            (" offline ", "offline"),
            ("connecting", "unreported"),
            ("", "unreported"),
        ] {
            assert_eq!(map_internet(raw), shown, "{raw}");
        }
    }

    #[test]
    fn a_guest_network_in_one_band_only_is_neither_on_nor_off() {
        let guest = |low, high| {
            let mut net = NetData::default();
            net.apply_tmp_wifi(&serde_json::json!({
                "band2_4": { "guest": { "enable": low, "ssid": "Guests" } },
                "band5_1": { "guest": { "enable": high } }
            }));
            UiSnapshot::from_net(&net, "connected", "", None, Vec::new()).guest
        };
        assert_eq!(guest(true, true), "On · Guests");
        assert_eq!(guest(false, false), "Off · Guests");
        assert_eq!(guest(true, false), "Differs between bands · Guests");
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

        let snap = UiSnapshot::from_net(&net, "connected", "192.168.68.1", None, Vec::new());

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
        let empty = UiSnapshot::from_net(&net, "disconnected", "", None, Vec::new());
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
        let zero_ts = UiSnapshot::from_net(&net, "connected", "192.168.68.1", None, Vec::new());
        assert_eq!(zero_ts.speed_score, Some(60));
        assert_eq!(zero_ts.speed_when_unix, None);

        net.tmp.speedtest = Some(SpeedTest {
            down_kbps: 120_000.0,
            up_kbps: 40_000.0,
            ping_ms: 4.0,
            when_unix: -5,
        });
        let neg_ts = UiSnapshot::from_net(&net, "connected", "192.168.68.1", None, Vec::new());
        assert_eq!(neg_ts.speed_when_unix, None);

        net.tmp.speedtest = Some(SpeedTest {
            down_kbps: 120_000.0,
            up_kbps: 40_000.0,
            ping_ms: 4.0,
            when_unix: 1_735_111_222,
        });
        let pos_ts = UiSnapshot::from_net(&net, "connected", "192.168.68.1", None, Vec::new());
        assert_eq!(pos_ts.speed_score, Some(60));
        assert_eq!(pos_ts.speed_when_unix, Some(1_735_111_222));
    }

    #[test]
    fn snapshot_maps_detail_domains_and_safe_defaults() {
        let mut net = NetData::default();
        let empty = UiSnapshot::from_net(&net, "disconnected", "", None, Vec::new());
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

        let snap = UiSnapshot::from_net(&net, "connected", "192.168.15.1", None, Vec::new());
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

    #[test]
    fn snapshot_maps_read_domains_and_per_unit_telemetry() {
        let mut net = NetData::default();
        let empty = UiSnapshot::from_net(&net, "disconnected", "", None, Vec::new());
        assert!(!empty.parental_reported);
        assert!(!empty.static_routes_reported);
        assert!(!empty.access_control_list_reported);
        assert_eq!(empty.fast_roaming, "");
        assert_eq!(empty.beamforming, "");
        assert_eq!(empty.client_isolation, "");
        assert_eq!(empty.reboot_schedule, "");
        assert_eq!(empty.auto_update, "");
        assert_eq!(empty.timezone, "");
        assert_eq!(empty.lan_config, "");
        assert_eq!(empty.dhcp_pool, "");
        assert_eq!(empty.ddns, "");
        assert_eq!(empty.iptv_vlan, "");
        assert_eq!(empty.sip_alg, "");
        assert_eq!(empty.mac_clone, "");
        assert_eq!(empty.fixed_wan_port, "");
        assert_eq!(empty.vpn_client, "");
        assert_eq!(empty.internet_backup, "");
        assert_eq!(empty.dpi_qos, "");
        assert_eq!(empty.access_control, "");
        assert_eq!(empty.network_quality, "");
        assert_eq!(empty.family_time, "");
        assert_eq!(empty.family_care, "");

        net.units_reported = true;
        net.units = vec![DecoUnit {
            mac: "AA:BB:CC:00:00:01".into(),
            role: "master".into(),
            cpu: Some(18.0),
            mem: Some(52.0),
            down_kbps: Some(85_000.0),
            up_kbps: Some(12_000.0),
            ..DecoUnit::default()
        }];
        net.tmp.apply_parental(&serde_json::json!({
            "owner_list": [{
                "name": "Kids",
                "internet_blocked": true,
                "client_list": ["m1"],
                "filter_level": "teen",
                "bed_time": { "enable": true }
            }]
        }));
        net.tmp
            .detail
            .apply_fast_roaming(&serde_json::json!({ "enable": true }));
        net.tmp
            .detail
            .apply_beamforming(&serde_json::json!({ "enable": true }));
        net.tmp
            .detail
            .apply_client_isolation(&serde_json::json!({ "enable": false }));
        net.tmp
            .detail
            .apply_auto_update(&serde_json::json!({ "enable_auto_update": true }));
        net.tmp
            .detail
            .apply_sip_alg(&serde_json::json!({ "enable": false }));
        net.tmp.detail.apply_static_routes(&serde_json::json!({
            "route_static_list": [{
                "name": "Lab",
                "network": "10.0.0.0",
                "mask": "255.255.255.0",
                "gateway": "192.168.15.2",
                "enable": true
            }]
        }));
        net.tmp.detail.apply_access_control_list(&serde_json::json!({
            "client_list": [{ "name": "Phone", "mac": "AA:BB:CC:00:00:09", "client_type": "phone" }]
        }));

        let snap = UiSnapshot::from_net(&net, "connected", "192.168.15.1", None, Vec::new());
        assert_eq!(snap.units[0].cpu, Some(18.0));
        assert_eq!(snap.units[0].mem, Some(52.0));
        assert_eq!(snap.units[0].down_kbps, Some(85_000.0));
        assert_eq!(snap.units[0].up_kbps, Some(12_000.0));
        assert!(snap.parental_reported);
        assert_eq!(snap.parental_profiles.len(), 1);
        assert_eq!(snap.parental_profiles[0].name, "Kids");
        assert!(snap.parental_profiles[0].internet_blocked);
        assert!(snap.parental_profiles[0].bed_time_enabled);
        assert_eq!(snap.fast_roaming, "On");
        assert_eq!(snap.beamforming, "On");
        assert_eq!(snap.client_isolation, "Off");
        assert_eq!(snap.auto_update, "On");
        assert_eq!(snap.sip_alg, "Off");
        assert!(snap.static_routes_reported);
        assert_eq!(snap.static_routes[0].network, "10.0.0.0");
        assert!(snap.access_control_list_reported);
        assert_eq!(snap.access_control_list[0].name, "Phone");
    }
}
