//! State of the network, filled from decoded router replies.
//!
//! A field stays empty, and its `*_reported` or `*_seen` flag stays false,
//! until a read supplied it. Passwords in a reply are never copied.

use serde_json::Value;

use crate::detail::DetailData;
use crate::fields::*;

/// One Deco unit from the device list (`0x400F`).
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

/// One client from the client list (`0x4012`).
/// (field names from modules/networkMap/mapClients/models.js).
#[derive(Clone, Debug, Default)]
pub struct Client {
    pub name: String,
    /// Client type from the unit ("phone", "laptop", …).
    pub kind: String,
    pub mac: String,
    pub ip: String,
    /// Live rates in Kbps as the unit reports them; -1 while unknown.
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

#[derive(Clone, Debug, Default)]
pub struct Internet {
    /// `inet_status` as the router wrote it, in any letter case.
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
    /// True when the guest network is on in some bands only.
    pub guest_mixed: bool,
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
        // -1 means that the test never ran.
        let down = num_field(v, &["down_speed"]).filter(|&d| d >= 0.0);
        let up = num_field(v, &["up_speed"]).filter(|&u| u >= 0.0);
        if down.is_none() && up.is_none() {
            return;
        }
        self.speedtest = Some(SpeedTest {
            down_kbps: down.unwrap_or(0.0),
            up_kbps: up.unwrap_or(0.0),
            ping_ms: num_field(v, &["ping_time"]).unwrap_or(0.0),
            when_unix: int_any(v, &["last_speed_test_time"]),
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
        let up = num_field(v, &["upstream_bandwidth"]);
        let down = num_field(v, &["downstream_bandwidth"]);
        // Until the user sets a bandwidth, both rates hold the placeholder 100.
        if bool_any(v, &["has_set_bandwidth"]) == Some(false) || up.is_none() && down.is_none() {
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
    /// True after a CPU/RAM read is applied including a partial one.
    pub performance_reported: bool,
    pub wifi: WifiInfo,
    /// Extras served only over the Deco app's TMP channel.
    pub tmp: TmpData,
    pub pulled_at_unix: Option<i64>,
    pub client_filter: String,
    /// Set when one or more reads failed on the last pull.
    pub sync_summary: Option<String>,
}

/// `interface` of a client can hold the network it uses, which says nothing about its link.
fn names_network(interface: &str) -> bool {
    ["main", "guest", "iot"]
        .iter()
        .any(|it| interface.eq_ignore_ascii_case(it))
}

impl NetData {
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
                    if !parent_id.is_empty()
                        && !parent_id.eq_ignore_ascii_case(&device_id)
                        && let Some((_, mac)) = mac_by_id
                            .iter()
                            .find(|(id, _)| id.eq_ignore_ascii_case(&parent_id))
                    {
                        parent_mac = mac.clone();
                    }
                }
                DecoUnit {
                    mac: str_field(d, "mac"),
                    device_id,
                    model: str_field(d, "device_model"),
                    nickname: unit_name(d),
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
        if let Some(status) = list
            .iter()
            .find(|d| str_field(d, "role").eq_ignore_ascii_case("master"))
            .and_then(|d| text_field(d, "inet_status"))
        {
            self.set_internet_status(&status);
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
                } else if !top_iface.is_empty() && !names_network(&top_iface) {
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
                    name: encoded_field(c, "name").unwrap_or_default(),
                    kind: str_field(c, "client_type"),
                    mac: str_field(c, "mac"),
                    ip: str_field(c, "ip"),
                    down_kbps: num_field(c, &["down_speed"]).unwrap_or(-1.0),
                    up_kbps: num_field(c, &["up_speed"]).unwrap_or(-1.0),
                    interface,
                    online: bool_any(c, &["online"]).unwrap_or(false),
                    internet_paused: bool_any(c, &["enable_internet"]) == Some(false),
                    enable_priority: bool_any(c, &["enable_priority"]).unwrap_or(false),
                    unit_mac,
                }
            })
            .collect();
    }

    /// 0x4014 result: `client_list_speed` live per-client throughput.
    /// Merges fresher down/up rates onto matching entries in `self.clients` by MAC.
    /// A client without an entry moves no data: its rate is 0, not unknown.
    pub fn apply_client_list_speed(&mut self, v: &Value) {
        let Some(list) = v.get("client_list_speed").and_then(|a| a.as_array()) else {
            return;
        };
        for client in &mut self.clients {
            client.down_kbps = client.down_kbps.max(0.0);
            client.up_kbps = client.up_kbps.max(0.0);
        }
        for entry in list {
            let raw_mac = str_any(entry, &["mac", "client_mac"]);
            let key = normalize_mac(&raw_mac);
            if key.is_empty() {
                continue;
            }
            let down = num_field(entry, &["down_speed", "download_speed"]);
            let up = num_field(entry, &["up_speed", "upload_speed"]);
            if let Some(client) = self
                .clients
                .iter_mut()
                .find(|c| normalize_mac(&c.mac) == key)
            {
                client.down_kbps = down.filter(|&d| d >= 0.0).unwrap_or(-1.0);
                client.up_kbps = up.filter(|&u| u >= 0.0).unwrap_or(-1.0);
            }
        }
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
        if self.gateway.is_empty()
            && let Some(gateway) = ipv4.and_then(|info| text_field(info, "gateway"))
        {
            self.gateway = gateway;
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
            && self.internet.raw.is_empty()
        {
            self.set_internet_status(&status);
        }
        if self.network_name.is_empty()
            && let Some(name) = text_field(v, "nickname")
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
            let down = num_field(entry, &["down_speed", "download_speed"]).filter(|&d| d >= 0.0);
            let up = num_field(entry, &["up_speed", "upload_speed"]).filter(|&u| u >= 0.0);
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
            // The backhaul holds the channel in use, the radio only the setting,
            // where 0 means automatic.
            let channels: Vec<String> = [
                object_field(node, "backhaul"),
                Some(host),
                Some(node),
                object_field(node, "radio"),
            ]
            .into_iter()
            .flatten()
            .filter_map(channel_text)
            .collect();
            let channel = match channels.iter().find(|c| *c != "0") {
                Some(channel) => channel.clone(),
                None if channels.is_empty() => String::new(),
                None => "Auto".into(),
            };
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
                if wifi.iot_ssid.is_empty()
                    && let Some(ssid) = text_field(host, "ssid")
                {
                    wifi.iot_ssid = ssid;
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
    if wifi.mlo_band.is_empty()
        && let Some(band) = text_field(v, "mlo_band")
    {
        wifi.mlo_seen = true;
        let label = band_label_of(&band);
        wifi.mlo_band = if label.is_empty() {
            band
        } else {
            label.to_string()
        };
    }
}

fn refresh_wifi_summary(wifi: &mut WifiInfo) {
    if wifi.ssid.is_empty()
        && let Some(band) = wifi
            .bands
            .iter()
            .find(|b| b.id.starts_with("band5") && !b.ssid.is_empty())
            .or_else(|| wifi.bands.iter().find(|b| !b.ssid.is_empty()))
    {
        wifi.ssid = band.ssid.clone();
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
    let guest_is = |state| wifi.bands.iter().any(|b| b.guest_enabled == Some(state));
    wifi.guest_mixed = guest_is(true) && guest_is(false);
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

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
