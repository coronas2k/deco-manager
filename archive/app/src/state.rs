//! Live network state — everything here comes from the Deco unit's own
//! local web API (api.rs). There is no seeded demo data: fields stay empty
//! until a real connection fills them.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;

/// Connection lifecycle, shown in the sidebar and Services page.
#[derive(Clone, Debug)]
pub enum ConnState {
    /// Never connected in this session.
    Disconnected,
    /// Login handshake in progress (keys → auth → login).
    Connecting,
    /// Logged in; the stok session is live.
    Connected { host: String, since: Instant },
    /// Wrong password (-5002). Attempts allowed before the lockout.
    WrongPassword {
        failure_count: i64,
        attempts_allowed: i64,
    },
    /// Too many failed attempts (-5003/-5007); locked for a while.
    Locked,
    /// The unit could not be reached, or the session dropped.
    Failed { error: String },
}

/// State of the Deco app's own control channel (TMP over SSH,
/// `tmp.rs`) — the optional second connection signed in with the
/// TP-Link account.
#[derive(Clone, Debug, PartialEq)]
pub enum TmpState {
    /// No account given; the channel stays off.
    Off,
    /// SSH login + ALLOC in progress.
    Connecting,
    /// Token allocated; the reads are live.
    Connected,
    /// The unit refused it or the channel dropped (reason kept).
    Failed(String),
}

/// One Deco unit from /admin/device?form=device_list
/// (field names from the unit's own model mappings:
/// modules/advanced/system/reboot/models.js, firmwareDeco/models.js,
/// networkMap/mapRouter/controllers.js).
#[derive(Clone, Debug, Default)]
pub struct DecoUnit {
    pub mac: String,
    pub device_id: String,
    pub model: String,
    /// Location name; the unit stores it base64-encoded.
    pub nickname: String,
    /// "master" for the main unit, anything else for satellites.
    pub role: String,
    /// MAC of the parent unit (topology `previous` field).
    pub parent_mac: String,
    pub ip: String,
    pub online: bool,
    pub group_status: String,
    pub software_ver: String,
    pub hardware_ver: String,
    pub new_version: String,
    pub need_upgrade: bool,
    /// Backhaul signal, when `signal_level` is present (`2.4 GHz 3 · 5 GHz 4`).
    pub signal: String,
    /// Per-unit CPU/RAM from `0x4317` (fraction 0..1 or percent 0..100).
    pub cpu: Option<f64>,
    pub mem: Option<f64>,
    /// Per-unit throughput from `0x422F` (Kbps).
    pub down_kbps: Option<f64>,
    pub up_kbps: Option<f64>,
}

impl DecoUnit {
    pub fn is_main(&self) -> bool {
        self.role.eq_ignore_ascii_case("master")
    }
    /// Depth in the mesh tree (0 = main).
    pub fn depth(&self, units: &[DecoUnit]) -> usize {
        if self.is_main() {
            return 0;
        }
        let mut depth = 0;
        let mut visited: Vec<&str> = Vec::new();
        if !self.mac.is_empty() {
            visited.push(self.mac.as_str());
        }
        let mut mac = self.parent_mac.as_str();
        while !mac.is_empty() {
            if visited.iter().any(|seen| seen.eq_ignore_ascii_case(mac)) {
                break;
            }
            match units
                .iter()
                .find(|u| !u.mac.is_empty() && u.mac.eq_ignore_ascii_case(mac))
            {
                Some(parent) => {
                    depth += 1;
                    if parent.is_main() {
                        break;
                    }
                    visited.push(parent.mac.as_str());
                    mac = parent.parent_mac.as_str();
                }
                None => break,
            }
        }
        depth
    }
}

/// One client from /admin/client?form=client_list
/// (field names from modules/networkMap/mapClients/models.js).
#[derive(Clone, Debug, Default)]
pub struct Client {
    pub name: String,
    /// Client type from the unit ("phone", "laptop", …).
    pub kind: String,
    pub mac: String,
    pub ip: String,
    /// Live rates in Kbps as the unit reports them.
    pub down_kbps: f64,
    pub up_kbps: f64,
    /// interface: band2_4 / band5 / band5_2 / band6 / band6_2 / mlo /
    /// wired / zigbee / bluetooth.
    pub interface: String,
    pub online: bool,
    /// Internet access paused (enable_internet false).
    pub internet_paused: bool,
    pub enable_priority: bool,
    /// Unit this client is attached to, when the read includes it.
    pub unit_mac: String,
}

impl Client {
    /// Rate label using the ORIGINAL APP's rule, decompiled from the iOS
    /// binary: `-[VMClientInfo stringWithSpeed:]` (0x1006d4258) calls
    /// `-[NetworkUIUtils speedValueWithSpeed:]` (0x10060baa0) and
    /// `speedUnitWithSpeed:` (0x10060b9f4) — a rate in Kbps is shown as
    /// **kbps below 1000, Mbps below 1,000,000 (÷1000), Gbps above
    /// (÷1,000,000)** — with the value formatted by
    /// `getFormatSpeedValue:` (0x10060c848): 2 decimals below 1, 1 below
    /// 10, none above. A rate of -1 is the app's "no data" sentinel and
    /// renders as "- - " (format "%@ %@" with "- -" and an empty string).
    pub fn rate_label(kbps: f64) -> String {
        if kbps < 0.0 {
            return "- - ".to_string();
        }
        let (value, unit) = if kbps < 1000.0 {
            (kbps, "kbps")
        } else if kbps < 1_000_000.0 {
            (kbps / 1000.0, "Mbps")
        } else {
            (kbps / 1_000_000.0, "Gbps")
        };
        let digits = if value < 1.0 {
            2
        } else if value < 10.0 {
            1
        } else {
            0
        };
        format!("{:.*} {}", digits, value, unit)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Internet {
    /// inet_status from /admin/network?form=internet ("ONLINE"/"OFFLINE").
    pub online: bool,
    pub raw: String,
}

/// CPU and memory as fractions (0..1). `None` means the field was not in the
/// last read — that is not the same as a reported 0%.
#[derive(Clone, Debug, Default)]
pub struct Performance {
    pub cpu: Option<f64>,
    pub mem: Option<f64>,
}

/// One radio from a Wi-Fi read. Passwords are never copied.
#[derive(Clone, Debug, Default)]
pub struct WifiBand {
    pub id: String,
    pub label: String,
    pub ssid: String,
    pub enabled: Option<bool>,
    pub channel: String,
    pub width: String,
    pub guest_ssid: String,
    pub guest_enabled: Option<bool>,
}

/// Wi-Fi radios from the app channel (`0x4009` / `0x42F0`) or the web
/// `wlan` form. SSIDs may arrive base64-encoded.
#[derive(Clone, Debug, Default)]
pub struct WifiInfo {
    pub ssid: String,
    pub guest_on: bool,
    pub guest_ssid: String,
    /// True when a read included a guest object or guest flag.
    pub guest_seen: bool,
    pub iot_on: bool,
    pub iot_ssid: String,
    pub iot_seen: bool,
    pub mlo_on: bool,
    pub mlo_ssid: String,
    pub mlo_band: String,
    pub mlo_seen: bool,
    pub channels: String,
    pub bands: Vec<WifiBand>,
    /// True after a Wi-Fi read is applied. False means the radios were not read.
    pub reported: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mode {
    pub sysmode: String,
    pub workmode: String,
}

/// Last speed-test results from the app channel (opcode 0x4010).
#[derive(Clone, Debug)]
pub struct SpeedTest {
    pub down_kbps: f64,
    pub up_kbps: f64,
    pub ping_ms: f64,
    /// Unix seconds of the last run, as the unit reports it.
    pub when_unix: i64,
}

impl SpeedTest {
    /// One direction of the result, shown the way the original's
    /// dashboard card does it: `-[VMNDCardSpeedTestInfo
    /// curDownloadSpeedString]` (0x1006bd9b0) formats the Mbps value with
    /// "%0.2f" and falls back to "--" (0x1033f1d61) when it is zero; the
    /// unit beside it is a fixed "Mbps" (`curDownloadUnitString`
    /// 0x1006bda64). The unit reports rates in Kbps (the QoS auto-fill
    /// guard 0x1000e7aec checks 0x401 = 1025 Kbps, so the results arrive
    /// in Kbps), so the value is divided by 1000 first.
    pub fn mbps_label(kbps: f64) -> String {
        let mbps = kbps / 1000.0;
        if mbps <= 0.0 {
            "--".to_string()
        } else {
            format!("{:.2}", mbps)
        }
    }

    /// The result band the original picks for this download value:
    /// `-[VMNDCardSpeedTestInfo resultImageName]` (0x1006bd72c) compares
    /// the Mbps value against the doubles 50.0 / 15.0 / 8.0 and then
    /// > 0 / == 0, choosing one of five result images. The card formats
    /// the same value directly with "%0.2f" beside a fixed "Mbps" unit
    /// (curDownloadSpeedString 0x1006bd9b0), so the value the tiers run
    /// on is the Mbps figure; the rebuild's raw field is Kbps (like every
    /// other Deco rate), hence the ÷1000 here.
    pub fn result_band(down_kbps: f64) -> &'static str {
        let mbps = down_kbps / 1000.0;
        if mbps >= 50.0 {
            "≥ 50 Mbps"
        } else if mbps >= 15.0 {
            "15 – 50 Mbps"
        } else if mbps >= 8.0 {
            "8 – 15 Mbps"
        } else if mbps > 0.0 {
            "below 8 Mbps"
        } else {
            "no result"
        }
    }

    /// The racing-game score ladder over the same Mbps value, decompiled
    /// from `-[VMNDCardSpeedTestInfo score]` (0x1006bd840): the constants
    /// 0x3c/0x32/0x28/0x1e/0x14 and the 10/0 tail are returned at
    /// ≥ 100 / ≥ 50 / ≥ 30 / ≥ 15 / ≥ 8 / > 0 / == 0 Mbps. The top of the
    /// ladder is 60.
    pub fn racing_score(down_kbps: f64) -> u32 {
        let mbps = down_kbps / 1000.0;
        if mbps >= 100.0 {
            60
        } else if mbps >= 50.0 {
            50
        } else if mbps >= 30.0 {
            40
        } else if mbps >= 15.0 {
            30
        } else if mbps >= 8.0 {
            20
        } else if mbps > 0.0 {
            10
        } else {
            0
        }
    }
}

/// One notification from the message center (opcode 0x4028).
/// The exact item keys are not documented; the mapper tries the
/// known candidates and keeps whatever the unit actually sends.
#[derive(Clone, Debug, Default)]
pub struct DecoMessage {
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub time_unix: i64,
    pub read: bool,
}

/// QoS total bandwidth settings (opcode 0x4219).
#[derive(Clone, Debug, Default)]
pub struct Qos {
    pub up_kbps: f64,
    pub down_kbps: f64,
}

/// One parental-control profile (opcode 0x4270, `owner_list`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParentalProfile {
    pub name: String,
    pub internet_blocked: bool,
    pub client_count: usize,
    pub filter_level: String,
    pub time_limits_enabled: bool,
    pub bed_time_enabled: bool,
    pub off_time_enabled: bool,
}

/// One blocked client from `blocked_list` (opcode 0x4018).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockedClient {
    pub name: String,
    pub mac: String,
    pub kind: String,
}

/// One active DHCP lease from `dhcp_leases` (opcode 0x423D).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DhcpLease {
    pub name: String,
    pub ip: String,
    pub mac: String,
    pub lease_time: String,
}

/// One static DHCP reservation from `reservations` (opcode 0x40C0).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DhcpReservation {
    pub name: String,
    pub ip: String,
    pub mac: String,
}

/// One port-forwarding rule from `port_forwarding` (opcode 0x40B0).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PortForwardRule {
    pub name: String,
    pub protocol: String,
    pub external_port: String,
    pub internal_ip: String,
    pub internal_port: String,
    pub enabled: Option<bool>,
}

/// One firmware catalog entry from `firmware` (opcode 0x4301).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FirmwareEntry {
    pub model: String,
    pub hardware_ver: String,
    pub current_version: String,
    pub new_version: String,
    pub need_upgrade: bool,
}

/// One static route entry from `static_routes` (opcode 0x4294).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StaticRoute {
    pub name: String,
    pub network: String,
    pub mask: String,
    pub gateway: String,
    pub interface: String,
    pub enabled: Option<bool>,
}

/// Detail-tier read-only domains pulled on connect and on a slower cadence.
/// Carried forward across intermediate live-tier ticks so the UI never flickers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DetailData {
    pub blocked: Vec<BlockedClient>,
    pub blocked_seen: bool,
    pub dhcp_leases: Vec<DhcpLease>,
    pub dhcp_leases_seen: bool,
    pub reservations: Vec<DhcpReservation>,
    pub reservations_seen: bool,
    pub port_forwarding: Vec<PortForwardRule>,
    pub port_forwarding_seen: bool,
    pub ipv6: String,
    pub ipv6_seen: bool,
    pub doh: String,
    pub doh_seen: bool,
    pub upnp: Option<bool>,
    pub homeshield: String,
    pub homeshield_seen: bool,
    pub led_schedule: String,
    pub led_schedule_seen: bool,
    pub wireless_link: String,
    pub wireless_link_seen: bool,
    pub firmware: Vec<FirmwareEntry>,
    pub firmware_seen: bool,
    pub fast_roaming: Option<bool>,
    pub beamforming: Option<bool>,
    pub client_isolation: Option<bool>,
    pub reboot_schedule: String,
    pub reboot_schedule_seen: bool,
    pub auto_update: Option<bool>,
    pub timezone: String,
    pub timezone_seen: bool,
    pub lan_config: String,
    pub lan_config_seen: bool,
    pub dhcp_pool: String,
    pub dhcp_pool_seen: bool,
    pub ddns: String,
    pub ddns_seen: bool,
    pub iptv_vlan: String,
    pub iptv_vlan_seen: bool,
    pub sip_alg: Option<bool>,
    pub mac_clone: String,
    pub mac_clone_seen: bool,
    pub fixed_wan_port: String,
    pub fixed_wan_port_seen: bool,
    pub vpn_client: String,
    pub vpn_client_seen: bool,
    pub internet_backup: String,
    pub internet_backup_seen: bool,
    pub dpi_qos: String,
    pub dpi_qos_seen: bool,
    pub static_routes: Vec<StaticRoute>,
    pub static_routes_seen: bool,
    pub access_control: String,
    pub access_control_seen: bool,
    pub access_control_list: Vec<BlockedClient>,
    pub access_control_list_seen: bool,
    pub network_quality: String,
    pub network_quality_seen: bool,
    pub family_time: String,
    pub family_time_seen: bool,
    pub family_care: String,
    pub family_care_seen: bool,
}

impl DetailData {
    /// 0x4018 result: `client_list` of blocked devices.
    pub fn apply_blocked_list(&mut self, v: &Value) {
        self.blocked_seen = true;
        let list = v
            .get("client_list")
            .and_then(|a| a.as_array())
            .cloned()
            .unwrap_or_default();
        self.blocked = list
            .iter()
            .map(|c| BlockedClient {
                name: text_field(c, "name")
                    .or_else(|| text_field(c, "client_name"))
                    .unwrap_or_default(),
                mac: str_any(c, &["mac", "client_mac"]),
                kind: str_any(c, &["client_type", "type"]),
            })
            .filter(|c| !c.mac.is_empty() || !c.name.is_empty())
            .collect();
    }

    /// 0x423D result: `client_lease` (or `lease_list`) active DHCP leases.
    pub fn apply_dhcp_leases(&mut self, v: &Value) {
        self.dhcp_leases_seen = true;
        let list = v
            .get("client_lease")
            .or_else(|| v.get("lease_list"))
            .and_then(|a| a.as_array())
            .cloned()
            .unwrap_or_default();
        self.dhcp_leases = list
            .iter()
            .map(|item| DhcpLease {
                name: text_field(item, "name")
                    .or_else(|| text_field(item, "hostname"))
                    .or_else(|| text_field(item, "client_name"))
                    .unwrap_or_default(),
                ip: str_any(item, &["ip", "ip_addr", "ipaddr"]),
                mac: str_any(item, &["mac", "mac_addr", "macaddr"]),
                lease_time: lease_time_label(item),
            })
            .filter(|l| !l.ip.is_empty() || !l.mac.is_empty())
            .collect();
    }

    /// 0x40C0 result: `reservation_list` static DHCP reservations.
    pub fn apply_reservations(&mut self, v: &Value) {
        self.reservations_seen = true;
        let list = v
            .get("reservation_list")
            .and_then(|a| a.as_array())
            .cloned()
            .unwrap_or_default();
        self.reservations = list
            .iter()
            .map(|item| DhcpReservation {
                name: text_field(item, "name")
                    .or_else(|| text_field(item, "note"))
                    .or_else(|| text_field(item, "client_name"))
                    .unwrap_or_default(),
                ip: str_any(item, &["ip", "ip_addr"]),
                mac: str_any(item, &["mac", "mac_addr"]),
            })
            .filter(|r| !r.ip.is_empty() || !r.mac.is_empty())
            .collect();
    }

    /// 0x40B0 result: `port_forwarding_list`.
    pub fn apply_port_forwarding(&mut self, v: &Value) {
        self.port_forwarding_seen = true;
        let list = v
            .get("port_forwarding_list")
            .and_then(|a| a.as_array())
            .cloned()
            .unwrap_or_default();
        self.port_forwarding = list
            .iter()
            .map(|item| PortForwardRule {
                name: text_field(item, "name")
                    .or_else(|| text_field(item, "service_name"))
                    .unwrap_or_default(),
                protocol: str_any(item, &["protocol", "proto"]).to_ascii_uppercase(),
                external_port: port_field(item, &["external_port", "ext_port"]),
                internal_ip: str_any(item, &["internal_ip", "ip"]),
                internal_port: port_field(item, &["internal_port", "int_port"]),
                enabled: bool_any(item, &["enable", "enabled"]),
            })
            .filter(|r| !r.external_port.is_empty() || !r.internal_ip.is_empty())
            .collect();
    }

    /// 0x4006 result: `enable_ipv6` (+ optional `wan` address/mode).
    pub fn apply_ipv6(&mut self, v: &Value) {
        let Some(enabled) = bool_any(v, &["enable_ipv6", "enable"]) else {
            return;
        };
        self.ipv6_seen = true;
        if !enabled {
            self.ipv6 = "Off".into();
            return;
        }
        let mut parts = vec!["On".to_string()];
        if let Some(wan) = v.get("wan") {
            let dial = str_any(wan, &["dial_type", "connection_type", "type"]);
            if !dial.is_empty() {
                parts.push(dial);
            }
            let addr = str_any(wan, &["ip", "ip6_addr", "ipv6_addr"]);
            if !addr.is_empty() {
                parts.push(addr);
            }
        }
        self.ipv6 = parts.join(" · ");
    }

    /// 0x43D0 result: `enable` + optional `config` (server/provider name; never secrets).
    pub fn apply_doh(&mut self, v: &Value) {
        let Some(enabled) = bool_any(v, &["enable", "enabled"]) else {
            return;
        };
        self.doh_seen = true;
        if !enabled {
            self.doh = "Off".into();
            return;
        }
        let mut parts = vec!["On".to_string()];
        if let Some(cfg) = v.get("config") {
            let provider = str_any(cfg, &["provider", "name", "server", "mode"]);
            if !provider.is_empty() {
                parts.push(provider);
            }
        }
        self.doh = parts.join(" · ");
    }

    /// 0x424A result: `enable`.
    pub fn apply_upnp(&mut self, v: &Value) {
        if let Some(enabled) = bool_any(v, &["enable", "enabled"]) {
            self.upnp = Some(enabled);
        }
    }

    /// 0x4267 result: `iot_protection`, `intrusion_prevention`, `web_protection`.
    pub fn apply_homeshield(&mut self, v: &Value) {
        let items = [
            ("Web", flag_or_nested_enable(v, "web_protection")),
            (
                "Intrusion",
                flag_or_nested_enable(v, "intrusion_prevention"),
            ),
            ("IoT", flag_or_nested_enable(v, "iot_protection")),
        ];
        if items.iter().all(|(_, state)| state.is_none()) {
            return;
        }
        self.homeshield_seen = true;
        let active: Vec<&str> = items
            .iter()
            .filter_map(|(label, state)| (*state == Some(true)).then_some(*label))
            .collect();
        self.homeshield = if active.is_empty() {
            "All off".into()
        } else {
            active.join(" · ")
        };
    }

    /// 0x401A result: `enable`, `enable_night_mode`, `schedule` (`time_begin`/`time_end`).
    pub fn apply_led_schedule(&mut self, v: &Value) {
        let enabled = bool_any(v, &["enable"]);
        let night = bool_any(v, &["enable_night_mode"]);
        if enabled.is_none() && night.is_none() {
            return;
        }
        self.led_schedule_seen = true;
        let mut parts = Vec::new();
        if let Some(on) = enabled {
            parts.push(if on {
                "On".to_string()
            } else {
                "Off".to_string()
            });
        }
        if night == Some(true) {
            let range = v.get("schedule").or(Some(v)).and_then(format_minute_range);
            if let Some(r) = range {
                parts.push(format!("Night mode {r}"));
            } else {
                parts.push("Night mode on".into());
            }
        }
        self.led_schedule = parts.join(" · ");
    }

    /// 0x4318 result: wireless backhaul bands (`band2_4`, `band5`, `band5_1`, `band5_2`, `band6`, `mlo`).
    pub fn apply_wireless_link(&mut self, v: &Value) {
        let bands = [
            ("band2_4", "2.4 GHz"),
            ("band5", "5 GHz"),
            ("band5_1", "5 GHz"),
            ("band5_2", "5 GHz-2"),
            ("band6", "6 GHz"),
            ("band6_2", "6 GHz-2"),
            ("mlo", "MLO"),
        ];
        let mut seen_any = false;
        let mut active: Vec<String> = Vec::new();
        for (key, label) in bands {
            let Some(obj) = v.get(key) else {
                continue;
            };
            seen_any = true;
            let mode = str_any(obj, &["mode", "status", "state"]).to_ascii_lowercase();
            let mode_down = matches!(mode.as_str(), "off" | "down" | "disabled" | "none")
                || mode.ends_with("_down")
                || mode.ends_with("_off")
                || mode.ends_with("_disabled");
            let on = obj
                .as_bool()
                .or_else(|| bool_any(obj, &["enable", "enabled", "backhaul_enable"]))
                .unwrap_or(!mode_down);
            if on {
                let channel = int_or_str(obj, "channel");
                let text = if channel.is_empty() {
                    label.to_string()
                } else {
                    format!("{label} ch {channel}")
                };
                if !active.contains(&text) {
                    active.push(text);
                }
            }
        }
        if !seen_any {
            return;
        }
        self.wireless_link_seen = true;
        self.wireless_link = if active.is_empty() {
            "Off".into()
        } else {
            active.join(" · ")
        };
    }

    /// 0x4301 result: `fw_list`.
    pub fn apply_firmware(&mut self, v: &Value) {
        self.firmware_seen = true;
        let list = v
            .get("fw_list")
            .and_then(|a| a.as_array())
            .cloned()
            .unwrap_or_default();
        self.firmware = list
            .iter()
            .map(|item| {
                let new_version = text_field(item, "new_version")
                    .or_else(|| text_field(item, "new_ver"))
                    .or_else(|| text_field(item, "version"))
                    .unwrap_or_default();
                let need_upgrade = bool_any(item, &["need_to_upgrade", "need_upgrade"])
                    .unwrap_or(!new_version.is_empty());
                FirmwareEntry {
                    model: str_any(item, &["device_model", "model"]),
                    hardware_ver: str_any(item, &["hardware_ver", "hw_ver"]),
                    current_version: text_field(item, "software_ver")
                        .or_else(|| text_field(item, "cur_ver"))
                        .or_else(|| text_field(item, "current_version"))
                        .unwrap_or_default(),
                    new_version,
                    need_upgrade,
                }
            })
            .filter(|f| {
                !f.model.is_empty() || !f.current_version.is_empty() || !f.new_version.is_empty()
            })
            .collect();
    }

    /// 0x4208 result: `enable` (802.11r fast roaming).
    pub fn apply_fast_roaming(&mut self, v: &Value) {
        if let Some(enabled) = bool_any(v, &["enable", "enabled"]) {
            self.fast_roaming = Some(enabled);
        }
    }

    /// 0x421B result: `enable` (beamforming).
    pub fn apply_beamforming(&mut self, v: &Value) {
        if let Some(enabled) = bool_any(v, &["enable", "enabled"]) {
            self.beamforming = Some(enabled);
        }
    }

    /// 0x4302 result: `enable` (client / device isolation).
    pub fn apply_client_isolation(&mut self, v: &Value) {
        if let Some(enabled) = bool_any(v, &["enable", "enabled"]) {
            self.client_isolation = Some(enabled);
        }
    }

    /// 0x42E0 result: `enable` + optional `setting` (`mode`, `time`, `day`).
    pub fn apply_reboot_schedule(&mut self, v: &Value) {
        let Some(enabled) = bool_any(v, &["enable", "enabled"]) else {
            return;
        };
        self.reboot_schedule_seen = true;
        if !enabled {
            self.reboot_schedule = "Off".into();
            return;
        }
        let mut parts = vec!["On".to_string()];
        if let Some(setting) = v.get("setting").filter(|s| s.is_object()) {
            let mode = str_any(setting, &["mode", "repeat_mode", "type"]);
            if !mode.is_empty() {
                let day_name = setting
                    .get("day")
                    .and_then(Value::as_i64)
                    .and_then(|d| ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].get(d as usize).copied());
                let pretty_mode = match mode.to_ascii_lowercase().as_str() {
                    "every_day" | "daily" => "Daily".to_string(),
                    "every_week" | "weekly" => match day_name {
                        Some(day) => format!("Weekly ({day})"),
                        None => "Weekly".to_string(),
                    },
                    "every_month" | "monthly" => "Monthly".to_string(),
                    _ => mode.replace('_', " "),
                };
                parts.push(pretty_mode);
            }
            if let Some(mins) = setting.get("time").and_then(Value::as_i64) {
                if (0..=1440).contains(&mins) {
                    parts.push(format!("{:02}:{:02}", mins / 60, mins % 60));
                }
            } else {
                let time_str = str_any(setting, &["time"]);
                if !time_str.is_empty() {
                    parts.push(time_str);
                }
            }
        }
        self.reboot_schedule = parts.join(" · ");
    }

    /// 0x427E result: `enable_auto_update` (or `enable`).
    pub fn apply_auto_update(&mut self, v: &Value) {
        if let Some(enabled) = bool_any(v, &["enable_auto_update", "enable", "enabled"]) {
            self.auto_update = Some(enabled);
        }
    }

    /// 0x427C result: `tz_region`, `timezone`, `time`.
    pub fn apply_timezone(&mut self, v: &Value) {
        let region = str_any(v, &["tz_region", "region", "city"]);
        let tz = int_or_str(v, "timezone");
        if region.is_empty() && tz.is_empty() {
            return;
        }
        self.timezone_seen = true;
        let mut parts = Vec::new();
        if !region.is_empty() {
            parts.push(region);
        }
        if !tz.is_empty() {
            parts.push(format_utc_offset(&tz));
        }
        self.timezone = parts.join(" · ");
    }

    /// 0x4211 result: `lan_ip` (`ip`, `mask`) and optional `dns_server_ip`.
    pub fn apply_lan_ip(&mut self, v: &Value) {
        let lan_obj = v.get("lan_ip").filter(|x| x.is_object());
        let ip = lan_obj
            .map(|o| str_any(o, &["ip", "ipaddr", "ip_addr"]))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| str_any(v, &["lan_ip", "ip", "ipaddr"]));
        let mask = lan_obj
            .map(|o| str_any(o, &["mask", "netmask", "subnet_mask"]))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| str_any(v, &["mask", "netmask"]));
        let dns = str_any(v, &["dns_server_ip", "pri_dns"]);
        if ip.is_empty() && mask.is_empty() && dns.is_empty() {
            return;
        }
        self.lan_config_seen = true;
        let mut parts = Vec::new();
        if !ip.is_empty() {
            parts.push(ip);
        }
        if !mask.is_empty() {
            parts.push(mask);
        }
        if !dns.is_empty() {
            parts.push(format!("DNS {dns}"));
        }
        self.lan_config = parts.join(" · ");
    }

    /// 0x4213 result: `start_ip`, `end_ip`, `gateway`, `enable`.
    pub fn apply_dhcp_server(&mut self, v: &Value) {
        let enabled = bool_any(v, &["enable", "enabled"]);
        let start = str_any(v, &["start_ip", "ip_start"]);
        let end = str_any(v, &["end_ip", "ip_end"]);
        let gw = str_any(v, &["gateway", "default_gateway"]);
        if enabled.is_none() && start.is_empty() && end.is_empty() && gw.is_empty() {
            return;
        }
        self.dhcp_pool_seen = true;
        if enabled == Some(false) {
            self.dhcp_pool = "Off".into();
            return;
        }
        let mut parts = Vec::new();
        if !start.is_empty() && !end.is_empty() {
            parts.push(format!("{start} – {end}"));
        } else if !start.is_empty() {
            parts.push(start);
        }
        if !gw.is_empty() {
            parts.push(format!("GW {gw}"));
        }
        self.dhcp_pool = if parts.is_empty() {
            "On".into()
        } else {
            parts.join(" · ")
        };
    }

    /// 0x40D0 result: `ddns_enable`, `ddns_info` (domain/mode/status only — never credentials).
    pub fn apply_ddns(&mut self, v: &Value) {
        let info = v.get("ddns_info").filter(|x| x.is_object());
        let enabled = bool_any(v, &["ddns_enable", "ddns_status", "enable"])
            .or_else(|| info.and_then(|o| bool_any(o, &["ddns_status", "enable", "enabled"])));
        let Some(enabled) = enabled else {
            return;
        };
        self.ddns_seen = true;
        if !enabled {
            self.ddns = "Off".into();
            return;
        }
        let mut parts = vec!["On".to_string()];
        let mode = info
            .map(|o| str_any(o, &["mode", "provider", "type"]))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| str_any(v, &["mode", "provider"]));
        let domain = info
            .map(|o| str_any(o, &["domain_name", "domain"]))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| str_any(v, &["domain_name", "domain"]));
        if !mode.is_empty() {
            parts.push(mode);
        }
        if !domain.is_empty() {
            parts.push(domain);
        }
        self.ddns = parts.join(" · ");
    }

    /// 0x420D result: `vlan` (`enable`, `id`, `mode`/`isp_name`).
    pub fn apply_iptv_vlan(&mut self, v: &Value) {
        let vlan = v.get("vlan").filter(|x| x.is_object()).unwrap_or(v);
        let Some(enabled) = bool_any(vlan, &["enable", "enabled"]) else {
            return;
        };
        self.iptv_vlan_seen = true;
        if !enabled {
            self.iptv_vlan = "Off".into();
            return;
        }
        let mut parts = vec!["On".to_string()];
        let isp = str_any(vlan, &["isp_name", "mode"]);
        if !isp.is_empty() {
            parts.push(isp);
        }
        let vid = int_or_str(vlan, "id");
        if !vid.is_empty() {
            parts.push(format!("VLAN {vid}"));
        }
        self.iptv_vlan = parts.join(" · ");
    }

    /// 0x421D result: `enable` (SIP ALG helper).
    pub fn apply_sip_alg(&mut self, v: &Value) {
        if let Some(enabled) = bool_any(v, &["enable", "enabled"]) {
            self.sip_alg = Some(enabled);
        }
    }

    /// 0x4226 result: `clone_mode` (+ optional `enable` / `mac`).
    pub fn apply_mac_clone(&mut self, v: &Value) {
        let enabled = bool_any(v, &["enable", "enabled"]);
        let mode = str_any(v, &["clone_mode", "mode"]);
        if enabled.is_none() && mode.is_empty() {
            return;
        }
        self.mac_clone_seen = true;
        if enabled == Some(false) || mode.eq_ignore_ascii_case("default") || mode.eq_ignore_ascii_case("off") {
            self.mac_clone = "Off".into();
            return;
        }
        let mut parts = Vec::new();
        if !mode.is_empty() {
            parts.push(mode.replace('_', " "));
        } else {
            parts.push("On".into());
        }
        let mac = str_any(v, &["mac", "mac_addr"]);
        if !mac.is_empty() {
            parts.push(mac);
        }
        self.mac_clone = parts.join(" · ");
    }

    /// 0x4242 result: `fixed_wan_port`, `linked_port`, `port_list`.
    pub fn apply_fixed_wan_port(&mut self, v: &Value) {
        let fixed = int_or_str(v, "fixed_wan_port");
        let linked = int_or_str(v, "linked_port");
        let port_count = v
            .get("port_list")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0);
        if fixed.is_empty() && linked.is_empty() && port_count == 0 {
            return;
        }
        self.fixed_wan_port_seen = true;
        let mut parts = Vec::new();
        if !fixed.is_empty() {
            if fixed == "-1" || fixed == "0" {
                parts.push("Auto".into());
            } else {
                parts.push(format!("Port {fixed}"));
            }
        }
        if !linked.is_empty() && linked != "-1" {
            parts.push(format!("Linked port {linked}"));
        }
        if port_count > 0 {
            parts.push(format!("{port_count} ports"));
        }
        self.fixed_wan_port = parts.join(" · ");
    }

    /// 0x4370 result: `enable`, `client_access`, `server_setting` (status/type only — never credentials).
    pub fn apply_vpn_client(&mut self, v: &Value) {
        let Some(enabled) = bool_any(v, &["enable", "enabled"]) else {
            return;
        };
        self.vpn_client_seen = true;
        if !enabled {
            self.vpn_client = "Off".into();
            return;
        }
        let mut parts = vec!["On".to_string()];
        if let Some(setting) = v.get("server_setting").filter(|s| s.is_object()) {
            let kind = str_any(setting, &["type", "vpn_type", "protocol"]);
            if !kind.is_empty() {
                parts.push(kind);
            }
            let status = str_any(setting, &["status", "connect_status"]);
            if !status.is_empty() {
                parts.push(status);
            }
        }
        let access = str_any(v, &["client_access"]);
        if !access.is_empty() {
            parts.push(access.replace('_', " "));
        }
        self.vpn_client = parts.join(" · ");
    }

    /// 0x43E0 result: `enable`, `client_access`, `hotspot_list` (count/status only — never passwords).
    pub fn apply_internet_backup(&mut self, v: &Value) {
        let Some(enabled) = bool_any(v, &["enable", "enabled"]) else {
            return;
        };
        self.internet_backup_seen = true;
        if !enabled {
            self.internet_backup = "Off".into();
            return;
        }
        let mut parts = vec!["On".to_string()];
        let access = str_any(v, &["client_access"]);
        if !access.is_empty() {
            parts.push(access.replace('_', " "));
        }
        if let Some(list) = v.get("hotspot_list").and_then(Value::as_array) {
            if !list.is_empty() {
                let n = list.len();
                parts.push(if n == 1 {
                    "1 hotspot".into()
                } else {
                    format!("{n} hotspots")
                });
            }
        }
        self.internet_backup = parts.join(" · ");
    }

    /// 0x4378 result: `dpi_qos_mode_info`, `most_used_apps`, `enable`.
    pub fn apply_dpi_qos(&mut self, v: &Value) {
        let enabled = bool_any(v, &["enable", "enabled"]);
        let mode_info = v.get("dpi_qos_mode_info");
        let apps = v.get("most_used_apps").and_then(Value::as_array);
        if enabled.is_none() && mode_info.is_none() && apps.is_none() {
            return;
        }
        self.dpi_qos_seen = true;
        if enabled == Some(false) {
            self.dpi_qos = "Off".into();
            return;
        }
        let mut parts = Vec::new();
        if let Some(m) = mode_info {
            if let Some(s) = m.get("mode").and_then(Value::as_str) {
                if !s.is_empty() {
                    parts.push(s.to_string());
                }
            } else if let Some(arr) = m.as_array() {
                let active: Vec<String> = arr
                    .iter()
                    .filter(|item| bool_any(item, &["enable", "selected"]).unwrap_or(true))
                    .map(|item| str_any(item, &["mode", "name", "type"]))
                    .filter(|s| !s.is_empty())
                    .take(3)
                    .collect();
                if !active.is_empty() {
                    parts.push(active.join(", "));
                }
            }
        }
        if let Some(list) = apps {
            if !list.is_empty() {
                let n = list.len();
                parts.push(if n == 1 {
                    "1 tracked app".into()
                } else {
                    format!("{n} tracked apps")
                });
            }
        }
        self.dpi_qos = if parts.is_empty() {
            if enabled == Some(true) {
                "On".into()
            } else {
                "Configured".into()
            }
        } else {
            parts.join(" · ")
        };
    }

    /// 0x4294 result: `route_static_list`.
    pub fn apply_static_routes(&mut self, v: &Value) {
        self.static_routes_seen = true;
        let list = v
            .get("route_static_list")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        self.static_routes = list
            .iter()
            .map(|item| StaticRoute {
                name: text_field(item, "name")
                    .or_else(|| text_field(item, "description"))
                    .unwrap_or_default(),
                network: str_any(item, &["network", "target", "dst_ip", "ip"]),
                mask: str_any(item, &["mask", "netmask"]),
                gateway: str_any(item, &["gateway", "next_hop"]),
                interface: str_any(item, &["interface", "iface"]),
                enabled: bool_any(item, &["enable", "enabled"]),
            })
            .filter(|r| !r.network.is_empty() || !r.gateway.is_empty())
            .collect();
    }

    /// 0x4401 result: `access_control_mode`, `guest_network_access`, `new_device_notify`.
    pub fn apply_access_control_mode(&mut self, v: &Value) {
        let mode = str_any(v, &["access_control_mode", "mode"]);
        let guest = bool_any(v, &["guest_network_access"]);
        let notify = bool_any(v, &["new_device_notify"]);
        if mode.is_empty() && guest.is_none() && notify.is_none() {
            return;
        }
        self.access_control_seen = true;
        let mut parts = Vec::new();
        if !mode.is_empty() {
            let label = match mode.to_ascii_lowercase().as_str() {
                "block_list" | "blacklist" => "Block list".to_string(),
                "white_list" | "whitelist" | "allow_list" => "Allow list".to_string(),
                _ => mode.replace('_', " "),
            };
            parts.push(label);
        }
        if let Some(g) = guest {
            parts.push(if g {
                "Guest allowed".into()
            } else {
                "Guest isolated".into()
            });
        }
        if notify == Some(true) {
            parts.push("New-device alerts on".into());
        }
        self.access_control = parts.join(" · ");
    }

    /// 0x4403 result: `client_list` of access-control allow/block entries.
    pub fn apply_access_control_list(&mut self, v: &Value) {
        self.access_control_list_seen = true;
        let list = v
            .get("client_list")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        self.access_control_list = list
            .iter()
            .map(|c| BlockedClient {
                name: text_field(c, "name")
                    .or_else(|| text_field(c, "client_name"))
                    .unwrap_or_default(),
                mac: str_any(c, &["mac", "client_mac"]),
                kind: str_any(c, &["client_type", "type"]),
            })
            .filter(|c| !c.mac.is_empty() || !c.name.is_empty())
            .collect();
    }

    /// 0x4265 result: `network_quality` and optional `network_security` scan result.
    pub fn apply_network_quality(&mut self, v: &Value) {
        let nq = v.get("network_quality");
        let ns = v.get("network_security");
        if nq.is_none() && ns.is_none() {
            return;
        }
        self.network_quality_seen = true;
        if let Some(s) = nq.and_then(Value::as_str) {
            if !s.is_empty() {
                self.network_quality = s.to_string();
                return;
            }
        }
        let mut parts = Vec::new();
        if let Some(nq) = nq.filter(|x| x.is_object()) {
            let status = str_any(nq, &["status", "result", "quality"]);
            if !status.is_empty() {
                parts.push(status.replace('_', " "));
            }
            if let Some(score) = nq.get("score").and_then(Value::as_i64) {
                parts.push(format!("Score {score}"));
            }
            if let Some(issues) = nq.get("issue_count").and_then(Value::as_i64) {
                parts.push(if issues == 0 {
                    "No issues".into()
                } else if issues == 1 {
                    "1 issue".into()
                } else {
                    format!("{issues} issues")
                });
            }
            if let Some(detail) = nq.get("detail").and_then(Value::as_array) {
                for item in detail {
                    let kind = str_any(item, &["type"]);
                    let state = str_any(item, &["state"]);
                    if !state.is_empty() {
                        if kind.eq_ignore_ascii_case("channel_quality") {
                            parts.push(format!("Channels {state}"));
                        } else if !kind.is_empty() {
                            parts.push(format!("{} {state}", kind.replace('_', " ")));
                        } else {
                            parts.push(state);
                        }
                    }
                }
            }
            if parts.is_empty() {
                let state = str_any(nq, &["state"]);
                if !state.is_empty() {
                    parts.push(state.replace('_', " "));
                }
            }
        }
        if let Some(detail) = ns
            .and_then(|s| s.get("detail"))
            .and_then(Value::as_array)
        {
            let unsafe_items: Vec<String> = detail
                .iter()
                .filter(|item| str_any(item, &["state"]).eq_ignore_ascii_case("unsafe"))
                .map(|item| str_any(item, &["type"]).replace('_', " "))
                .filter(|s| !s.is_empty())
                .collect();
            let safe_count = detail
                .iter()
                .filter(|item| str_any(item, &["state"]).eq_ignore_ascii_case("safe"))
                .count();
            if !unsafe_items.is_empty() {
                let n = unsafe_items.len();
                let label = if n == 1 { "1 alert" } else { "alerts" };
                if n == 1 {
                    parts.push(format!("{label} ({})", unsafe_items.join(", ")));
                } else {
                    parts.push(format!("{n} {label} ({})", unsafe_items.join(", ")));
                }
            } else if safe_count > 0 {
                parts.push(format!("{safe_count} security checks safe"));
            }
        }
        self.network_quality = if parts.is_empty() {
            "No scan result".into()
        } else {
            parts.join(" · ")
        };
    }

    /// 0x4278 result: `enable`, `remaining_time`, `client_list` (Family Time pause).
    pub fn apply_family_time(&mut self, v: &Value) {
        let Some(enabled) = bool_any(v, &["enable", "enabled"]) else {
            return;
        };
        self.family_time_seen = true;
        if !enabled {
            self.family_time = "Off".into();
            return;
        }
        let mut parts = vec!["Paused".to_string()];
        let remain = lease_time_label(&serde_json::json!({
            "remain_time": v.get("remaining_time").or_else(|| v.get("remain_time"))
        }));
        if !remain.is_empty() {
            parts.push(format!("{remain} left"));
        }
        if let Some(clients) = v.get("client_list").and_then(Value::as_array) {
            if !clients.is_empty() {
                let n = clients.len();
                parts.push(if n == 1 {
                    "1 device".into()
                } else {
                    format!("{n} devices")
                });
            }
        }
        self.family_time = parts.join(" · ");
    }

    /// 0x4330 result: `family_care` (HomeShield parental status).
    pub fn apply_family_care(&mut self, v: &Value) {
        let Some(fc) = v.get("family_care") else {
            return;
        };
        self.family_care_seen = true;
        if let Some(b) = fc.as_bool() {
            self.family_care = if b { "On".into() } else { "Off".into() };
            return;
        }
        if let Some(arr) = fc.as_array() {
            self.family_care = match arr.len() {
                0 => "No profiles".into(),
                1 => "1 profile".into(),
                n => format!("{n} profiles"),
            };
            return;
        }
        if let Some(enabled) = bool_any(fc, &["enable", "enabled"]) {
            let status = str_any(fc, &["state", "status", "version"]);
            self.family_care = match (enabled, status.is_empty()) {
                (false, _) => "Off".into(),
                (true, true) => "On".into(),
                (true, false) => format!("On · {status}"),
            };
            return;
        }
        let status = str_any(fc, &["state", "status", "version"]);
        self.family_care = if status.is_empty() {
            "Configured".into()
        } else {
            status
        };
    }
}

/// Everything served only through the Deco app's own TMP channel.
#[derive(Clone, Debug, Default)]
pub struct TmpData {
    pub speedtest: Option<SpeedTest>,
    /// True after a speed-test read is applied, even when the unit has no result.
    pub speedtest_seen: bool,
    pub messages: Vec<DecoMessage>,
    /// True after a message-center read is applied, even when the list is empty.
    pub messages_seen: bool,
    pub qos: Option<Qos>,
    pub parental: Vec<ParentalProfile>,
    /// True after a parental-control read is applied, even when the list is empty.
    pub parental_seen: bool,
    /// Detail-tier domains (`dhcp_leases`, `reservations`, `blocked_list`, etc.).
    pub detail: DetailData,
}

impl TmpData {
    /// 0x4010 result: down_speed / up_speed / ping_time /
    /// last_speed_test_time. Rates arrive in Kbps, like every other
    /// Deco rate field.
    pub fn apply_speedtest(&mut self, v: &Value) {
        self.speedtest_seen = true;
        let down = v.get("down_speed").and_then(|x| x.as_f64());
        let up = v.get("up_speed").and_then(|x| x.as_f64());
        if down.is_none() && up.is_none() {
            return; // never measured (or the unit answered nothing)
        }
        self.speedtest = Some(SpeedTest {
            down_kbps: down.unwrap_or(0.0),
            up_kbps: up.unwrap_or(0.0),
            ping_ms: v.get("ping_time").and_then(|x| x.as_f64()).unwrap_or(0.0),
            when_unix: v
                .get("last_speed_test_time")
                .and_then(|x| x.as_i64())
                .unwrap_or(0),
        });
    }

    /// 0x4028 result: message_list. Item keys are mapped defensively —
    /// whatever the unit actually names them is what gets shown.
    pub fn apply_messages(&mut self, v: &Value) {
        self.messages_seen = true;
        let list = v
            .get("message_list")
            .and_then(|m| m.as_array())
            .cloned()
            .unwrap_or_default();
        self.messages = list
            .iter()
            .map(|m| DecoMessage {
                kind: str_any(m, &["type", "msg_type", "message_type"]),
                title: text_field(m, "title")
                    .or_else(|| text_field(m, "msg_title"))
                    .or_else(|| text_field(m, "subject"))
                    .unwrap_or_default(),
                detail: text_field(m, "content")
                    .or_else(|| text_field(m, "msg_content"))
                    .or_else(|| text_field(m, "detail"))
                    .or_else(|| text_field(m, "description"))
                    .unwrap_or_default(),
                time_unix: int_any(m, &["timestamp", "time", "create_time", "msg_time"]),
                read: bool_any(m, &["read", "is_read", "read_flag"]).unwrap_or(true),
            })
            .collect();
    }

    /// 0x4219 result: upstream_bandwidth / downstream_bandwidth (Kbps).
    pub fn apply_qos(&mut self, v: &Value) {
        let up = v.get("upstream_bandwidth").and_then(|x| x.as_f64());
        let down = v.get("downstream_bandwidth").and_then(|x| x.as_f64());
        if up.is_none() && down.is_none() {
            return;
        }
        self.qos = Some(Qos {
            up_kbps: up.unwrap_or(0.0),
            down_kbps: down.unwrap_or(0.0),
        });
    }

    /// 0x4270 result: owner_list (the parental profiles).
    pub fn apply_parental(&mut self, v: &Value) {
        self.parental_seen = true;
        let list = v
            .get("owner_list")
            .and_then(|o| o.as_array())
            .cloned()
            .unwrap_or_default();
        self.parental = list
            .iter()
            .map(|o| ParentalProfile {
                name: text_field(o, "name")
                    .or_else(|| text_field(o, "owner_name"))
                    .or_else(|| text_field(o, "nick_name"))
                    .unwrap_or_default(),
                internet_blocked: bool_any(o, &["internet_blocked", "blocked", "is_blocked"])
                    .unwrap_or(false),
                client_count: o
                    .get("client_list")
                    .and_then(Value::as_array)
                    .map(Vec::len)
                    .or_else(|| {
                        o.get("client_count")
                            .and_then(Value::as_u64)
                            .map(|n| n as usize)
                    })
                    .unwrap_or(0),
                filter_level: str_any(o, &["filter_level", "level", "age_level"]),
                time_limits_enabled: flag_or_nested_enable(o, "time_limits").unwrap_or(false),
                bed_time_enabled: flag_or_nested_enable(o, "bed_time").unwrap_or(false),
                off_time_enabled: flag_or_nested_enable(o, "off_time").unwrap_or(false),
            })
            .collect();
    }
}

fn str_any(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(s) = v.get(*k).and_then(|x| x.as_str()) {
            if !s.is_empty() {
                return s.to_string();
            }
        }
    }
    String::new()
}

fn int_any(v: &Value, keys: &[&str]) -> i64 {
    for k in keys {
        if let Some(n) = v.get(*k).and_then(|x| x.as_i64()) {
            return n;
        }
    }
    0
}

fn bool_any(v: &Value, keys: &[&str]) -> Option<bool> {
    for k in keys {
        if let Some(b) = v.get(*k).and_then(|x| x.as_bool()) {
            return Some(b);
        }
        if let Some(n) = v.get(*k).and_then(|x| x.as_i64()) {
            return Some(n != 0);
        }
        if let Some(s) = v.get(*k).and_then(|x| x.as_str()) {
            match s.trim().to_ascii_lowercase().as_str() {
                "true" | "on" | "1" => return Some(true),
                "false" | "off" | "0" => return Some(false),
                _ => {}
            }
        }
    }
    None
}

fn flag_or_nested_enable(v: &Value, key: &str) -> Option<bool> {
    let field = v.get(key)?;
    if let Some(b) = field.as_bool() {
        return Some(b);
    }
    if let Some(n) = field.as_i64() {
        return Some(n != 0);
    }
    bool_any(field, &["enable", "enabled", "state"])
}

fn int_or_str(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn port_field(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        let s = int_or_str(v, k);
        if !s.is_empty() {
            return s;
        }
    }
    String::new()
}

fn lease_time_label(v: &Value) -> String {
    for k in ["lease_time", "remain_time", "time"] {
        match v.get(k) {
            Some(Value::String(s)) if !s.trim().is_empty() => return s.trim().to_string(),
            Some(Value::Number(n)) => {
                if let Some(secs) = n.as_i64() {
                    if secs <= 0 {
                        continue;
                    }
                    let h = secs / 3600;
                    let m = (secs % 3600) / 60;
                    return if h > 0 && m > 0 {
                        format!("{h}h {m}m")
                    } else if h > 0 {
                        format!("{h}h")
                    } else if m > 0 {
                        format!("{m}m")
                    } else {
                        format!("{secs}s")
                    };
                }
            }
            _ => {}
        }
    }
    String::new()
}

fn format_minute_range(v: &Value) -> Option<String> {
    let start = v.get("time_begin").and_then(Value::as_i64)?;
    let end = v.get("time_end").and_then(Value::as_i64)?;
    if !(0..=1440).contains(&start) || !(0..=1440).contains(&end) {
        return None;
    }
    Some(format!(
        "{:02}:{:02}–{:02}:{:02}",
        start / 60,
        start % 60,
        end / 60,
        end % 60
    ))
}

fn format_utc_offset(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Ok(mins) = trimmed.parse::<i64>() {
        if (-720..=840).contains(&mins) {
            let sign = if mins >= 0 { '+' } else { '-' };
            let abs = mins.unsigned_abs();
            return format!("UTC{sign}{:02}:{:02}", abs / 60, abs % 60);
        }
    }
    trimmed.to_string()
}

fn normalize_mac(mac: &str) -> String {
    mac.chars()
        .filter(|c| c.is_ascii_hexdigit())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Everything a full pull fills, straight from the unit.
#[derive(Clone, Debug, Default)]
pub struct NetData {
    pub network_name: String,
    pub mode: Mode,
    pub internet: Internet,
    pub wan: String,
    pub gateway: String,
    pub dns: String,
    pub lan: String,
    pub units: Vec<DecoUnit>,
    /// True after a device-list read is applied, including a real empty list.
    pub units_reported: bool,
    pub clients: Vec<Client>,
    /// True after a client-list read is applied, including a real empty list.
    pub clients_reported: bool,
    pub performance: Performance,
    /// True after a CPU/RAM read is applied (web or app channel), including a partial one.
    pub performance_reported: bool,
    pub wifi: WifiInfo,
    /// Extras served only over the Deco app's TMP channel.
    pub tmp: TmpData,
    pub pulled_at: Option<Instant>,
    pub pulled_at_unix: Option<i64>,
    pub client_filter: String,
    /// Set when one or more web API reads fail on the last pull; None when all eight succeed.
    pub web_sync_summary: Option<String>,
}

impl NetData {
    pub fn online_units(&self) -> usize {
        self.units.iter().filter(|u| u.online).count()
    }
    /// One mesh sentence. A device list that was never applied is a failed
    /// read, not an empty mesh.
    pub fn mesh_status_line(&self) -> String {
        if !self.units_reported {
            if self.pulled_at.is_none() {
                return "Reading Deco units…".into();
            }
            return self
                .web_sync_summary
                .clone()
                .unwrap_or_else(|| "Could not read Deco units.".into());
        }
        self.units_panel_status().to_string()
    }

    /// Panel summary using the original app's wordings
    /// (MainDashboard.strings DeviceListPanel*Status).
    pub fn units_panel_status(&self) -> &'static str {
        if self.units.is_empty() {
            return "No Deco units are connected to this network.";
        }
        let online = self.online_units();
        if online == self.units.len() {
            "All Decos are online."
        } else if online == 0 {
            "All Decos are offline."
        } else {
            "Some Decos are experiencing problems."
        }
    }

    // ---- mappers from the unit's JSON -------------------------------

    pub fn apply_device_list(&mut self, v: &Value) {
        self.units_reported = true;
        let list = v
            .get("device_list")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();
        let mac_by_id: Vec<(String, String)> = list
            .iter()
            .filter_map(|d| {
                let id = str_field(d, "device_id");
                let mac = str_field(d, "mac");
                (!id.is_empty() && !mac.is_empty()).then_some((id, mac))
            })
            .collect();
        let units = list
            .iter()
            .map(|d| {
                let device_id = str_field(d, "device_id");
                let role = str_field(d, "role");
                let mut parent_mac = str_field(d, "previous");
                if parent_mac.is_empty() && !role.eq_ignore_ascii_case("master") {
                    let parent_id = str_field(d, "parent_device_id");
                    if !parent_id.is_empty() && !parent_id.eq_ignore_ascii_case(&device_id) {
                        if let Some((_, mac)) = mac_by_id
                            .iter()
                            .find(|(id, _)| id.eq_ignore_ascii_case(&parent_id))
                        {
                            parent_mac = mac.clone();
                        }
                    }
                }
                DecoUnit {
                    mac: str_field(d, "mac"),
                    device_id,
                    model: str_field(d, "device_model"),
                    nickname: text_field(d, "custom_nickname")
                        .or_else(|| text_field(d, "nickname"))
                        .unwrap_or_default(),
                    role,
                    parent_mac,
                    ip: text_field(d, "device_ip")
                        .or_else(|| text_field(d, "ip"))
                        .or_else(|| text_field(d, "lan_ip"))
                        .unwrap_or_default(),
                    online: d
                        .get("online")
                        .and_then(|o| o.as_bool())
                        .unwrap_or_else(|| {
                            // some firmwares report group_status instead
                            !str_field(d, "group_status").eq_ignore_ascii_case("disconnected")
                        }),
                    group_status: str_field(d, "group_status"),
                    software_ver: str_field(d, "software_ver"),
                    hardware_ver: str_field(d, "hardware_ver"),
                    new_version: str_field(d, "new_version"),
                    need_upgrade: d
                        .get("need_to_upgrade")
                        .and_then(|n| n.as_bool())
                        .unwrap_or(false)
                        || d.get("needToUpgrade")
                            .and_then(|n| n.as_bool())
                            .unwrap_or(false),
                    signal: signal_line(d),
                    cpu: None,
                    mem: None,
                    down_kbps: None,
                    up_kbps: None,
                }
            })
            .collect();
        if self.internet.raw.is_empty() {
            if let Some(status) = list
                .iter()
                .find(|d| str_field(d, "role").eq_ignore_ascii_case("master"))
                .and_then(|d| text_field(d, "inet_status"))
            {
                self.set_internet_status(&status);
            }
        }
        // main unit first, then parent-before-child DFS topology tree order
        self.units = order_units_tree(units);
    }

    pub fn apply_client_list(&mut self, v: &Value) {
        self.clients_reported = true;
        let list = v
            .get("client_list")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();
        let unit_mac_by_id: Vec<(String, String)> = self
            .units
            .iter()
            .filter(|u| !u.device_id.is_empty() && !u.mac.is_empty())
            .map(|u| (u.device_id.clone(), u.mac.clone()))
            .collect();
        self.clients = list
            .iter()
            .map(|c| {
                let linked = c.get("linked_device_info").filter(|x| x.is_object());
                let linked_conn = linked
                    .and_then(|l| l.get("connection_type"))
                    .and_then(|ct| {
                        ct.as_str().map(str::to_string).or_else(|| {
                            ct.as_array().and_then(|arr| {
                                arr.iter()
                                    .filter_map(Value::as_str)
                                    .find(|s| !s.is_empty())
                                    .map(str::to_string)
                            })
                        })
                    })
                    .unwrap_or_default();
                let wire_type = str_field(c, "wire_type");
                let top_iface = str_field(c, "interface");
                let interface = if !linked_conn.is_empty() {
                    linked_conn
                } else if wire_type.eq_ignore_ascii_case("wired") {
                    "wired".to_string()
                } else if !top_iface.is_empty() {
                    top_iface
                } else {
                    str_field(c, "connection_type")
                };

                let unit_mac = ["device_mac", "deco_mac", "parent_mac", "owner_mac"]
                    .iter()
                    .find_map(|k| {
                        let s = str_field(c, k);
                        (!s.is_empty()).then_some(s)
                    })
                    .or_else(|| {
                        linked.and_then(|l| {
                            let m = str_any(l, &["mac", "device_mac"]);
                            if !m.is_empty() {
                                return Some(m);
                            }
                            let did = str_field(l, "device_id");
                            if did.is_empty() {
                                return None;
                            }
                            unit_mac_by_id
                                .iter()
                                .find(|(id, _)| id.eq_ignore_ascii_case(&did))
                                .map(|(_, mac)| mac.clone())
                        })
                    })
                    .unwrap_or_default();

                Client {
                    name: text_field(c, "name").unwrap_or_default(),
                    kind: str_field(c, "client_type"),
                    mac: str_field(c, "mac"),
                    ip: str_field(c, "ip"),
                    down_kbps: c.get("down_speed").and_then(|x| x.as_f64()).unwrap_or(0.0),
                    up_kbps: c.get("up_speed").and_then(|x| x.as_f64()).unwrap_or(0.0),
                    interface,
                    online: c.get("online").and_then(|o| o.as_bool()).unwrap_or(true),
                    internet_paused: c
                        .get("enable_internet")
                        .map(|e| e.as_bool() == Some(false))
                        .unwrap_or(false),
                    enable_priority: c
                        .get("enable_priority")
                        .and_then(|e| e.as_bool())
                        .unwrap_or(false),
                    unit_mac,
                }
            })
            .collect();
    }

    /// 0x4014 result: `client_list_speed` live per-client throughput.
    /// Merges fresher down/up rates onto matching entries in `self.clients` by MAC.
    pub fn apply_client_list_speed(&mut self, v: &Value) {
        let Some(list) = v.get("client_list_speed").and_then(|a| a.as_array()) else {
            return;
        };
        for entry in list {
            let raw_mac = str_any(entry, &["mac", "client_mac"]);
            let key = normalize_mac(&raw_mac);
            if key.is_empty() {
                continue;
            }
            let down = entry
                .get("down_speed")
                .or_else(|| entry.get("download_speed"))
                .and_then(Value::as_f64);
            let up = entry
                .get("up_speed")
                .or_else(|| entry.get("upload_speed"))
                .and_then(Value::as_f64);
            if let Some(client) = self
                .clients
                .iter_mut()
                .find(|c| normalize_mac(&c.mac) == key)
            {
                if let Some(d) = down {
                    if d >= 0.0 {
                        client.down_kbps = d;
                    }
                }
                if let Some(u) = up {
                    if u >= 0.0 {
                        client.up_kbps = u;
                    }
                }
            }
        }
    }

    pub fn apply_internet(&mut self, v: &Value) {
        let v4 = v.get("ipv4").cloned().unwrap_or(v.clone());
        self.internet.raw = str_field(&v4, "inet_status");
        self.internet.online = self.internet.raw.eq_ignore_ascii_case("online");
    }

    pub fn apply_performance(&mut self, v: &Value) {
        self.performance_reported = true;
        if let Some(cpu) = v.get("cpu_usage").and_then(|x| x.as_f64()) {
            self.performance.cpu = Some(cpu);
        }
        if let Some(mem) = v.get("mem_usage").and_then(|x| x.as_f64()) {
            self.performance.mem = Some(mem);
        }
    }

    pub fn apply_wlan(&mut self, v: &Value) {
        self.wifi = WifiInfo::default();
        self.absorb_wifi(v);
    }

    /// Wi-Fi reads (`0x4009` / `0x42F0`). A later read fills gaps and does
    /// not wipe a guest name or channel an earlier read already had.
    pub fn apply_tmp_wifi(&mut self, v: &Value) {
        let prev = self.wifi.ssid.clone();
        self.absorb_wifi(v);
        if self.wifi.ssid.is_empty() {
            self.wifi.ssid = prev;
        }
    }

    fn absorb_wifi(&mut self, v: &Value) {
        self.wifi.reported = true;
        for band in parse_wifi_bands(v) {
            merge_wifi_band(&mut self.wifi.bands, band);
        }
        absorb_iot_mlo(&mut self.wifi, v);
        refresh_wifi_summary(&mut self.wifi);
    }

    /// WAN/LAN read (`0x4004`). The Deco app puts the public address under
    /// `wan.ip_info` and the dial type in `wan.dial_type` (`dynamic_ip`).
    /// Internet up/down is `ipv4.inet_status`, on `wan` or beside it.
    pub fn apply_tmp_wan_lan(&mut self, v: &Value) {
        let wan = v.get("wan").filter(|n| n.is_object()).unwrap_or(v);
        let ipv4 = object_field(wan, "ipv4").or_else(|| object_field(v, "ipv4"));
        let ip_info = object_field(wan, "ip_info");

        if let Some(status) = inet_status_of(wan)
            .or_else(|| ipv4.and_then(inet_status_of))
            .or_else(|| inet_status_of(v))
        {
            self.set_internet_status(&status);
        }

        let ip = ip_info
            .and_then(|info| text_field(info, "ip"))
            .or_else(|| ipv4.and_then(|info| text_field(info, "ip")))
            .or_else(|| text_field(wan, "ip"))
            .or_else(|| text_field(wan, "ipaddr"))
            .or_else(|| text_field(wan, "ip_addr"))
            .or_else(|| text_field(wan, "wan_ip"))
            .unwrap_or_default();
        let dial = text_field(wan, "dial_type")
            .or_else(|| text_field(wan, "proto"))
            .or_else(|| text_field(wan, "conn_type"))
            .or_else(|| text_field(wan, "connect_type"))
            .or_else(|| ipv4.and_then(|info| text_field(info, "connect_type")))
            .unwrap_or_default();
        let dial = dial_label(&dial);
        if !ip.is_empty() {
            self.wan = if dial.is_empty() {
                ip
            } else {
                format!("{dial} · {ip}")
            };
        } else if !dial.is_empty() {
            self.wan = dial;
        }

        if let Some(info) = ip_info {
            if let Some(gateway) = text_field(info, "gateway") {
                self.gateway = gateway;
            }
            let dns = [
                text_field(info, "dns1"),
                text_field(info, "dns2"),
                text_field(info, "pri_dns"),
                text_field(info, "snd_dns"),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
            if !dns.is_empty() {
                self.dns = dns.join(" · ");
            }
        }
        if self.gateway.is_empty() {
            if let Some(gateway) = ipv4.and_then(|info| text_field(info, "gateway")) {
                self.gateway = gateway;
            }
        }
        if let Some(lan) = object_field(v, "lan").and_then(|lan| {
            object_field(lan, "ip_info")
                .and_then(|info| text_field(info, "ip"))
                .or_else(|| text_field(lan, "ip"))
                .or_else(|| text_field(lan, "ipaddr"))
        }) {
            self.lan = lan;
        }
    }

    fn set_internet_status(&mut self, status: &str) {
        let normalized = status.trim();
        if normalized.is_empty() {
            return;
        }
        self.internet.raw = normalized.to_string();
        self.internet.online = matches!(
            normalized.to_ascii_lowercase().as_str(),
            "online" | "connected" | "up" | "1" | "true"
        );
    }

    /// Operation mode (`0x40A0`) or the mode field inside system info.
    pub fn apply_tmp_mode(&mut self, v: &Value) {
        if let Some(mode) = text_field(v, "mode")
            .or_else(|| text_field(v, "sysmode"))
            .or_else(|| text_field(v, "workmode"))
            .or_else(|| text_field(v, "operation_mode"))
        {
            self.mode.workmode = mode.clone();
            if self.mode.sysmode.is_empty() {
                self.mode.sysmode = mode;
            }
        } else if let Some(nested) = v.get("operation_mode").filter(|n| n.is_object()) {
            self.apply_tmp_mode(nested);
        }
    }

    /// System info (`0x4001`): mode plus the mesh name when present.
    pub fn apply_tmp_system_info(&mut self, v: &Value) {
        self.apply_tmp_mode(v);
        if let Some(status) = v
            .get("working_status")
            .and_then(|ws| {
                if ws.is_object() {
                    inet_status_of(ws)
                } else {
                    ws.as_str().map(str::to_string)
                }
            })
            .filter(|s| {
                matches!(
                    s.to_ascii_lowercase().as_str(),
                    "online" | "offline" | "connected" | "up" | "down"
                )
            })
        {
            if self.internet.raw.is_empty() {
                self.set_internet_status(&status);
            }
        }
        if self.network_name.is_empty() {
            if let Some(name) = text_field(v, "nickname")
                .or_else(|| text_field(v, "group_name"))
                .or_else(|| text_field(v, "device_name"))
                .or_else(|| {
                    v.get("group_data").and_then(|g| {
                        text_field(g, "nickname")
                            .or_else(|| text_field(g, "group_name"))
                            .or_else(|| text_field(g, "name"))
                    })
                })
            {
                self.network_name = name;
            }
        }
    }

    /// Per-device resource read (`0x4317`). Populates per-unit CPU/RAM when
    /// entries match known units (by `device_id` or `mac`) and sets the mesh
    /// summary performance from the main unit (or the first reported device).
    pub fn apply_tmp_resource(&mut self, v: &Value) {
        self.performance_reported = true;
        let list = v.get("device_list").and_then(|d| d.as_array());
        if let Some(entries) = list {
            let main_id = self
                .units
                .iter()
                .find(|u| u.is_main())
                .map(|u| u.device_id.clone())
                .unwrap_or_default();
            let main_mac = self
                .units
                .iter()
                .find(|u| u.is_main())
                .map(|u| normalize_mac(&u.mac))
                .unwrap_or_default();

            let mut main_perf: Option<(Option<f64>, Option<f64>)> = None;
            for entry in entries {
                let (cpu, mem) = extract_resource_pair(entry);
                let id = str_field(entry, "device_id");
                let mac = normalize_mac(&str_any(entry, &["mac", "device_mac"]));
                if let Some(unit) = self.units.iter_mut().find(|u| {
                    (!id.is_empty() && u.device_id.eq_ignore_ascii_case(&id))
                        || (!mac.is_empty() && normalize_mac(&u.mac) == mac)
                }) {
                    if cpu.is_some() {
                        unit.cpu = cpu;
                    }
                    if mem.is_some() {
                        unit.mem = mem;
                    }
                }
                let is_main = (!main_id.is_empty() && id.eq_ignore_ascii_case(&main_id))
                    || (!main_mac.is_empty() && !mac.is_empty() && mac == main_mac);
                if is_main {
                    main_perf = Some((cpu, mem));
                }
            }
            let (cpu, mem) = main_perf
                .or_else(|| entries.first().map(extract_resource_pair))
                .unwrap_or((None, None));
            if let Some(c) = cpu {
                self.performance.cpu = Some(c);
            }
            if let Some(m) = mem {
                self.performance.mem = Some(m);
            }
            return;
        }
        let (cpu, mem) = extract_resource_pair(v);
        if let Some(c) = cpu {
            self.performance.cpu = Some(c);
        }
        if let Some(m) = mem {
            self.performance.mem = Some(m);
        }
    }

    /// Per-device speed read (`0x422F`). Merges down/up Kbps onto matching units.
    pub fn apply_device_list_speed(&mut self, v: &Value) {
        let Some(entries) = v
            .get("device_list")
            .or_else(|| v.get("device_list_speed"))
            .and_then(Value::as_array)
        else {
            return;
        };
        for entry in entries {
            let id = str_field(entry, "device_id");
            let mac = normalize_mac(&str_any(entry, &["mac", "device_mac"]));
            if id.is_empty() && mac.is_empty() {
                continue;
            }
            let down = entry
                .get("down_speed")
                .or_else(|| entry.get("download_speed"))
                .and_then(Value::as_f64)
                .filter(|&d| d >= 0.0);
            let up = entry
                .get("up_speed")
                .or_else(|| entry.get("upload_speed"))
                .and_then(Value::as_f64)
                .filter(|&u| u >= 0.0);
            if let Some(unit) = self.units.iter_mut().find(|u| {
                (!id.is_empty() && u.device_id.eq_ignore_ascii_case(&id))
                    || (!mac.is_empty() && normalize_mac(&u.mac) == mac)
            }) {
                if down.is_some() {
                    unit.down_kbps = down;
                }
                if up.is_some() {
                    unit.up_kbps = up;
                }
            }
        }
    }
}

fn extract_resource_pair(src: &Value) -> (Option<f64>, Option<f64>) {
    let cpu = num_field(src, &["cpu_usage", "cpu", "cpuUsage"]);
    let mem = if let (Some(used), Some(total)) = (
        num_field(
            src,
            &[
                "mem_used",
                "memory_used",
                "used_mem",
                "mem_usage",
                "memory_usage",
                "memUsage",
            ],
        ),
        num_field(src, &["mem_total", "memory_total", "total_mem"]),
    ) {
        (total > 0.0).then_some(used / total)
    } else if let Some(mem) = num_field(src, &["mem_usage", "memory_usage", "memUsage", "mem"]) {
        // A lone byte/KB count is not a percentage. Keep only a 0–100 reading.
        (0.0..=100.0).contains(&mem).then_some(mem)
    } else {
        None
    };
    (cpu, mem)
}

// ---- helpers -----------------------------------------------------------

fn cmp_units_main_then_mac(a: &DecoUnit, b: &DecoUnit) -> std::cmp::Ordering {
    b.is_main()
        .cmp(&a.is_main())
        .then_with(|| a.mac.to_ascii_lowercase().cmp(&b.mac.to_ascii_lowercase()))
}

/// Orders Deco units in parent-before-child pre-order DFS topology tree order:
/// main units first, roots without a present parent next, direct children
/// sorted case-insensitively by MAC, and any unvisited cycle members appended
/// at the end so no unit is ever dropped.
fn order_units_tree(units: Vec<DecoUnit>) -> Vec<DecoUnit> {
    let n = units.len();
    if n <= 1 {
        return units;
    }

    let parent_idx: Vec<Option<usize>> = units
        .iter()
        .enumerate()
        .map(|(idx, unit)| {
            if unit.is_main() || unit.parent_mac.is_empty() {
                return None;
            }
            if !unit.mac.is_empty() && unit.parent_mac.eq_ignore_ascii_case(&unit.mac) {
                return None;
            }
            units
                .iter()
                .enumerate()
                .find(|&(j, candidate)| {
                    j != idx
                        && !candidate.mac.is_empty()
                        && candidate.mac.eq_ignore_ascii_case(&unit.parent_mac)
                })
                .map(|(j, _)| j)
        })
        .collect();

    let mut roots = Vec::new();
    let mut children = vec![Vec::new(); n];
    for (idx, parent) in parent_idx.into_iter().enumerate() {
        match parent {
            Some(p) => children[p].push(idx),
            None => roots.push(idx),
        }
    }

    roots.sort_by(|&a, &b| cmp_units_main_then_mac(&units[a], &units[b]));
    for child_list in &mut children {
        child_list.sort_by(|&a, &b| {
            units[a]
                .mac
                .to_ascii_lowercase()
                .cmp(&units[b].mac.to_ascii_lowercase())
        });
    }

    let mut visited = vec![false; n];
    let mut order = Vec::with_capacity(n);
    let mut stack = Vec::new();
    for root in roots {
        stack.push(root);
        while let Some(idx) = stack.pop() {
            if visited[idx] {
                continue;
            }
            visited[idx] = true;
            order.push(idx);
            for &child in children[idx].iter().rev() {
                if !visited[child] {
                    stack.push(child);
                }
            }
        }
    }

    let mut remaining: Vec<usize> = (0..n).filter(|&i| !visited[i]).collect();
    remaining.sort_by(|&a, &b| cmp_units_main_then_mac(&units[a], &units[b]));
    order.extend(remaining);

    let mut slots: Vec<Option<DecoUnit>> = units.into_iter().map(Some).collect();
    order
        .into_iter()
        .filter_map(|idx| slots[idx].take())
        .collect()
}

const WIFI_BANDS: &[(&str, &str)] = &[
    ("band2_4", "2.4 GHz"),
    ("band2", "2.4 GHz"),
    ("band5", "5 GHz"),
    ("band5_1", "5 GHz"),
    ("band5_2", "5 GHz-2"),
    ("band6", "6 GHz"),
    ("band6_2", "6 GHz-2"),
];

fn parse_wifi_bands(v: &Value) -> Vec<WifiBand> {
    WIFI_BANDS
        .iter()
        .filter_map(|(id, label)| {
            let node = v.get(*id).filter(|n| n.is_object())?;
            let host = node.get("host").filter(|n| n.is_object()).unwrap_or(node);
            let guest = node.get("guest").filter(|n| n.is_object());
            let channel = channel_text(host)
                .or_else(|| channel_text(node))
                .unwrap_or_default();
            let width = text_field(host, "channel_width")
                .or_else(|| text_field(node, "channel_width"))
                .unwrap_or_default();
            let ssid = text_field(host, "ssid")
                .or_else(|| text_field(node, "ssid"))
                .unwrap_or_default();
            let enabled = flag(host, "enable")
                .or_else(|| flag(node, "enable"))
                .or_else(|| flag(host, "enable_2g"))
                .or_else(|| flag(host, "enable_5g"))
                .or_else(|| flag(host, "enable_6g"));
            let (guest_ssid, guest_enabled) = match guest {
                Some(guest) => (
                    text_field(guest, "ssid").unwrap_or_default(),
                    flag(guest, "enable"),
                ),
                None => (String::new(), None),
            };
            Some(WifiBand {
                id: (*id).to_string(),
                label: (*label).to_string(),
                ssid,
                enabled,
                channel,
                width,
                guest_ssid,
                guest_enabled,
            })
        })
        .collect()
}

fn merge_wifi_band(bands: &mut Vec<WifiBand>, band: WifiBand) {
    if let Some(existing) = bands
        .iter_mut()
        .find(|b| b.id == band.id || (!band.label.is_empty() && b.label == band.label))
    {
        if !band.ssid.is_empty() {
            existing.ssid = band.ssid;
        }
        if band.enabled.is_some() {
            existing.enabled = band.enabled;
        }
        if !band.channel.is_empty() {
            existing.channel = band.channel;
        }
        if !band.width.is_empty() {
            existing.width = band.width;
        }
        if !band.guest_ssid.is_empty() {
            existing.guest_ssid = band.guest_ssid;
        }
        if band.guest_enabled.is_some() {
            existing.guest_enabled = band.guest_enabled;
        }
        return;
    }
    bands.push(band);
}

fn absorb_iot_mlo(wifi: &mut WifiInfo, v: &Value) {
    if let Some(iot) = v.get("iot").filter(|n| n.is_object()) {
        wifi.iot_seen = true;
        let host = iot.get("host").filter(|n| n.is_object()).unwrap_or(iot);
        if let Some(ssid) = text_field(host, "ssid") {
            wifi.iot_ssid = ssid;
        }
        if let Some(on) = flag(host, "enable").or_else(|| flag(iot, "enable")) {
            wifi.iot_on = on;
        }
    } else {
        for key in ["band2_4", "band5", "band5_1", "band5_2", "band6"] {
            if let Some(iot) = v
                .get(key)
                .and_then(|b| b.get("iot"))
                .filter(|n| n.is_object())
            {
                wifi.iot_seen = true;
                let host = iot.get("host").filter(|n| n.is_object()).unwrap_or(iot);
                if wifi.iot_ssid.is_empty() {
                    if let Some(ssid) = text_field(host, "ssid") {
                        wifi.iot_ssid = ssid;
                    }
                }
                if flag(host, "enable").or_else(|| flag(iot, "enable")) == Some(true) {
                    wifi.iot_on = true;
                }
            }
        }
    }
    if let Some(on) = flag(v, "iot_enable") {
        wifi.iot_seen = true;
        wifi.iot_on = on;
    }
    if let Some(mlo) = v.get("mlo").filter(|n| n.is_object()) {
        wifi.mlo_seen = true;
        let host = mlo.get("host").filter(|n| n.is_object()).unwrap_or(mlo);
        if let Some(ssid) = text_field(host, "ssid") {
            wifi.mlo_ssid = ssid;
        }
        if let Some(on) = flag(host, "enable").or_else(|| flag(mlo, "enable")) {
            wifi.mlo_on = on;
        }
        if let Some(names) = host.get("band").and_then(|b| b.as_array()) {
            let labels: Vec<&str> = names
                .iter()
                .filter_map(|item| item.as_str())
                .map(band_label_of)
                .filter(|label| !label.is_empty())
                .collect();
            if !labels.is_empty() {
                wifi.mlo_band = labels.join(", ");
            }
        } else if let Some(band) = text_field(host, "band").or_else(|| text_field(v, "mlo_band")) {
            let label = band_label_of(&band);
            wifi.mlo_band = if label.is_empty() {
                band
            } else {
                label.to_string()
            };
        }
    }
    if let Some(on) = flag(v, "mlo_enable") {
        wifi.mlo_seen = true;
        wifi.mlo_on = on;
    }
    if wifi.mlo_band.is_empty() {
        if let Some(band) = text_field(v, "mlo_band") {
            wifi.mlo_seen = true;
            let label = band_label_of(&band);
            wifi.mlo_band = if label.is_empty() {
                band
            } else {
                label.to_string()
            };
        }
    }
}

fn refresh_wifi_summary(wifi: &mut WifiInfo) {
    if wifi.ssid.is_empty() {
        if let Some(band) = wifi
            .bands
            .iter()
            .find(|b| b.id == "band2_4" && !b.ssid.is_empty())
            .or_else(|| wifi.bands.iter().find(|b| !b.ssid.is_empty()))
        {
            wifi.ssid = band.ssid.clone();
        }
    }
    wifi.guest_seen = wifi.guest_seen
        || wifi
            .bands
            .iter()
            .any(|b| b.guest_enabled.is_some() || !b.guest_ssid.is_empty());
    if let Some(guest) = wifi
        .bands
        .iter()
        .find(|b| b.guest_enabled == Some(true) && !b.guest_ssid.is_empty())
        .or_else(|| wifi.bands.iter().find(|b| !b.guest_ssid.is_empty()))
    {
        wifi.guest_ssid = guest.guest_ssid.clone();
        wifi.guest_on = guest.guest_enabled.unwrap_or(true);
    } else if wifi.bands.iter().any(|b| b.guest_enabled == Some(true)) {
        wifi.guest_on = true;
    }
    wifi.channels = wifi
        .bands
        .iter()
        .filter(|b| !b.channel.is_empty())
        .map(|b| {
            if b.width.is_empty() {
                format!("{} ch {}", b.label, b.channel)
            } else {
                format!("{} ch {} {}", b.label, b.channel, b.width)
            }
        })
        .collect::<Vec<_>>()
        .join(" · ");
}

fn band_label_of(id: &str) -> &'static str {
    WIFI_BANDS
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(_, label)| *label)
        .unwrap_or("")
}

fn signal_line(d: &Value) -> String {
    let Some(sig) = d.get("signal_level").filter(|n| n.is_object()) else {
        return String::new();
    };
    [
        ("band2_4", "2.4 GHz"),
        ("band5", "5 GHz"),
        ("band5_1", "5 GHz"),
        ("band6", "6 GHz"),
    ]
    .into_iter()
    .filter_map(|(key, label)| {
        let value = sig.get(key)?;
        let n = value
            .as_i64()
            .or_else(|| value.as_f64().map(|n| n as i64))
            .or_else(|| value.as_str().and_then(|s| s.parse().ok()))?;
        Some(format!("{label} {n}"))
    })
    .collect::<Vec<_>>()
    .join(" · ")
}

fn flag(v: &Value, key: &str) -> Option<bool> {
    match v.get(key)? {
        Value::Bool(on) => Some(*on),
        Value::Number(n) => Some(n.as_i64().unwrap_or(0) != 0),
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "" => None,
            "1" | "on" | "true" | "enable" | "enabled" | "yes" => Some(true),
            "0" | "off" | "false" | "disable" | "disabled" | "no" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn channel_text(v: &Value) -> Option<String> {
    match v.get("channel")? {
        Value::String(s) => {
            let s = s.trim();
            if s.is_empty() {
                None
            } else {
                Some(s.to_string())
            }
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn object_field<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get(key).filter(|n| n.is_object())
}

fn inet_status_of(v: &Value) -> Option<String> {
    ["inet_status", "internet_status", "wan_status"]
        .into_iter()
        .find_map(|key| status_text(v, key))
}

fn status_text(v: &Value, key: &str) -> Option<String> {
    match v.get(key)? {
        Value::String(s) => {
            let s = s.trim();
            if s.is_empty() {
                None
            } else {
                Some(s.to_string())
            }
        }
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(true) => Some("online".into()),
        Value::Bool(false) => Some("offline".into()),
        _ => None,
    }
}

/// Deco dial types as the app shows them. `dynamic_ip` is DHCP.
fn dial_label(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" => String::new(),
        "dynamic_ip" | "dynamic" | "dhcp" => "Dynamic IP".into(),
        "static_ip" | "static" => "Static IP".into(),
        "pppoe" => "PPPoE".into(),
        "l2tp" => "L2TP".into(),
        "pptp" => "PPTP".into(),
        other => other.to_string(),
    }
}

/// Plain string, or base64 when the value is long enough to be an encoded
/// name or SSID. Short tokens such as "dhcp" are valid base64 and must stay
/// as written.
fn text_field(v: &Value, key: &str) -> Option<String> {
    let raw = v.get(key)?.as_str()?.trim();
    if raw.is_empty() {
        return None;
    }
    let looks_encoded = raw.len() >= 8
        && raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='));
    if looks_encoded {
        if let Some(s) =
            b64_field(v, key).filter(|s| !s.is_empty() && s.chars().all(|c| !c.is_control()))
        {
            return Some(s);
        }
    }
    Some(raw.to_string())
}

fn num_field(v: &Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|k| {
        v.get(*k).and_then(|x| {
            x.as_f64()
                .or_else(|| x.as_str().and_then(|s| s.parse().ok()))
        })
    })
}

fn str_field(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
}

/// The unit base64-encodes names/SSIDs (its web app b64Decode's them).
fn b64_field(v: &Value, key: &str) -> Option<String> {
    let s = v.get(key).and_then(|x| x.as_str())?;
    if s.is_empty() {
        return None;
    }
    use base64::Engine;
    let cleaned: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(cleaned.as_bytes())
        .ok()
        .or_else(|| {
            base64::engine::general_purpose::STANDARD
                .decode(format!("{cleaned}==").as_bytes())
                .ok()
        })?;
    Some(String::from_utf8_lossy(&bytes).trim().to_string())
}

pub fn local_hour() -> f32 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    // local offset isn't trivial in std; UTC fraction of day is close enough
    // for a log timestamp
    ((secs / 3600.0) % 24.0) as f32
}

pub fn local_time_label() -> String {
    pydeco::transport::local_time_label()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rate_label_follows_the_decompiled_cascade() {
        // -[VMClientInfo stringWithSpeed:] (0x1006d4258) via NetworkUIUtils.
        assert_eq!(Client::rate_label(-1.0), "- - ");
        assert_eq!(Client::rate_label(500.0), "500 kbps");
        assert_eq!(Client::rate_label(999.0), "999 kbps");
        assert_eq!(Client::rate_label(1_500.0), "1.5 Mbps");
        assert_eq!(Client::rate_label(9_500.0), "9.5 Mbps");
        assert_eq!(Client::rate_label(25_000.0), "25 Mbps");
        assert_eq!(Client::rate_label(1_500_000.0), "1.5 Gbps");
    }

    #[test]
    fn mbps_label_matches_the_dashboard_card() {
        // curDownloadSpeedString (0x1006bd9b0): "%0.2f" or "--" at zero.
        assert_eq!(SpeedTest::mbps_label(0.0), "--");
        assert_eq!(SpeedTest::mbps_label(234_567.0), "234.57");
    }

    #[test]
    fn result_band_matches_resultimagename() {
        // -[VMNDCardSpeedTestInfo resultImageName] (0x1006bd72c):
        // branches at >= 50 / >= 15 / >= 8 / > 0 / == 0 Mbps.
        assert_eq!(SpeedTest::result_band(0.0), "no result");
        assert_eq!(SpeedTest::result_band(5_000.0), "below 8 Mbps");
        assert_eq!(SpeedTest::result_band(8_000.0), "8 – 15 Mbps");
        assert_eq!(SpeedTest::result_band(15_000.0), "15 – 50 Mbps");
        assert_eq!(SpeedTest::result_band(50_000.0), "≥ 50 Mbps");
    }

    #[test]
    fn racing_score_matches_the_score_ladder() {
        // -[VMNDCardSpeedTestInfo score] (0x1006bd840):
        // 60/50/40/30/20/10/0 at >=100/>=50/>=30/>=15/>=8/>0/==0 Mbps.
        assert_eq!(SpeedTest::racing_score(0.0), 0);
        assert_eq!(SpeedTest::racing_score(500.0), 10);
        assert_eq!(SpeedTest::racing_score(8_000.0), 20);
        assert_eq!(SpeedTest::racing_score(15_000.0), 30);
        assert_eq!(SpeedTest::racing_score(30_000.0), 40);
        assert_eq!(SpeedTest::racing_score(50_000.0), 50);
        assert_eq!(SpeedTest::racing_score(100_000.0), 60);
    }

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
    fn apply_internet_respects_inet_status() {
        use serde_json::json;
        let mut on = NetData::default();
        on.apply_internet(&json!({ "ipv4": { "inet_status": "ONLINE" } }));
        assert!(on.internet.online);
        assert_eq!(on.internet.raw, "ONLINE");

        let mut off = NetData::default();
        off.apply_internet(&json!({ "ipv4": { "inet_status": "OFFLINE" } }));
        assert!(!off.internet.online);
        assert_eq!(off.internet.raw, "OFFLINE");
    }

    #[test]
    fn apply_wlan_decodes_base64_ssid() {
        use serde_json::json;
        let mut net = NetData::default();
        // "DecoHome" in standard base64
        net.apply_wlan(&json!({
            "band2_4": {
                "host": { "ssid": "RGVjb0hvbWU=", "channel": "6" }
            }
        }));
        assert_eq!(net.wifi.ssid, "DecoHome");
    }

    #[test]
    fn apply_wlan_reads_guest_bands_iot_and_mlo() {
        use serde_json::json;
        let mut net = NetData::default();
        net.apply_wlan(&json!({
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
        assert!(net
            .wifi
            .bands
            .iter()
            .any(|b| b.id == "band5_1" && b.channel == "44"));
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
        ratio.apply_tmp_resource(
            &json!({ "mem_used": 256.0, "mem_total": 512.0, "cpu_usage": 4.0 }),
        );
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
    fn speedtest_zero_and_negative_stay_dash_not_gbps() {
        assert_eq!(SpeedTest::mbps_label(0.0), "--");
        assert_eq!(SpeedTest::mbps_label(-1.0), "--");
        let mut tmp = TmpData::default();
        tmp.apply_speedtest(&serde_json::json!({
            "down_speed": 0.0,
            "up_speed": 0.0,
            "ping_time": -1.0
        }));
        let st = tmp.speedtest.expect("zero speeds still recorded");
        assert_eq!(SpeedTest::mbps_label(st.down_kbps), "--");
        assert_eq!(SpeedTest::mbps_label(st.up_kbps), "--");
        assert!(!SpeedTest::mbps_label(st.down_kbps).contains("Gbps"));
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
        zero.apply_performance(&serde_json::json!({ "cpu_usage": 0.0, "mem_usage": 0.0 }));
        assert_eq!(zero.performance.cpu, Some(0.0));
        assert_eq!(zero.performance.mem, Some(0.0));

        let mut absent = NetData::default();
        absent.apply_performance(&serde_json::json!({}));
        assert_eq!(absent.performance.cpu, None);
    }

    #[test]
    fn failed_pull_is_not_an_empty_mesh() {
        let mut net = NetData::default();
        net.pulled_at = Some(Instant::now());
        net.web_sync_summary =
            Some("App channel: 1/12 reads failed (first: device_list 0x400F)".into());
        let line = net.mesh_status_line();
        assert!(!line.contains("No Deco units are connected"));
        assert!(line.contains("reads failed"));

        net.units_reported = true;
        assert_eq!(
            net.mesh_status_line(),
            "No Deco units are connected to this network."
        );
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
    fn parity_detail_parsers_and_enriched_parental_map_defensively() {
        let mut d = DetailData::default();

        d.apply_fast_roaming(&json!({ "enable": true }));
        d.apply_beamforming(&json!({ "enable": true }));
        d.apply_client_isolation(&json!({ "enable": false }));
        assert_eq!(d.fast_roaming, Some(true));
        assert_eq!(d.beamforming, Some(true));
        assert_eq!(d.client_isolation, Some(false));

        d.apply_reboot_schedule(&json!({ "enable": true, "setting": { "mode": "weekly", "time": 180 } }));
        assert_eq!(d.reboot_schedule, "On · Weekly · 03:00");
        d.apply_auto_update(&json!({ "enable_auto_update": true }));
        assert_eq!(d.auto_update, Some(true));
        d.apply_timezone(&json!({ "tz_region": "Asia/Riyadh", "timezone": 180 }));
        assert_eq!(d.timezone, "Asia/Riyadh · UTC+03:00");

        d.apply_lan_ip(&json!({ "lan_ip": { "ip": "192.168.15.1", "mask": "255.255.255.0" }, "dns_server_ip": "1.1.1.1" }));
        assert_eq!(d.lan_config, "192.168.15.1 · 255.255.255.0 · DNS 1.1.1.1");
        d.apply_dhcp_server(&json!({ "enable": true, "start_ip": "192.168.15.100", "end_ip": "192.168.15.250", "gateway": "192.168.15.1" }));
        assert_eq!(d.dhcp_pool, "192.168.15.100 – 192.168.15.250 · GW 192.168.15.1");
        d.apply_ddns(&json!({ "ddns_enable": true, "ddns_info": { "mode": "tplink", "domain_name": "home.tplinkdns.com", "password": "secret" } }));
        assert_eq!(d.ddns, "On · tplink · home.tplinkdns.com");
        assert!(!d.ddns.contains("secret"));
        d.apply_iptv_vlan(&json!({ "vlan": { "enable": true, "isp_name": "Custom", "id": 35 } }));
        assert_eq!(d.iptv_vlan, "On · Custom · VLAN 35");
        d.apply_sip_alg(&json!({ "enable": false }));
        assert_eq!(d.sip_alg, Some(false));
        d.apply_mac_clone(&json!({ "clone_mode": "custom", "mac": "AA:BB:CC:11:22:33" }));
        assert_eq!(d.mac_clone, "custom · AA:BB:CC:11:22:33");
        d.apply_fixed_wan_port(&json!({ "fixed_wan_port": 1, "linked_port": 1, "port_list": [{}, {}] }));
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
        assert_eq!(d.access_control, "Block list · Guest isolated · New-device alerts on");
        d.apply_access_control_list(&json!({ "client_list": [{ "name": "Guest", "mac": "AA:BB:CC:00:00:99", "client_type": "phone" }] }));
        assert!(d.access_control_list_seen);
        assert_eq!(d.access_control_list.len(), 1);
        d.apply_network_quality(&json!({ "network_quality": { "status": "good", "score": 95, "issue_count": 0 } }));
        assert_eq!(d.network_quality, "good · Score 95 · No issues");
        d.apply_family_time(&json!({ "enable": true, "remaining_time": 1800, "client_list": ["m1", "m2"] }));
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
        assert_eq!(d.reboot_schedule, "On · Weekly (Sun) · 05:00");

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
        assert_eq!(
            d.network_quality,
            "Channels optimal · 2 alerts (upnp, wps)"
        );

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
}
