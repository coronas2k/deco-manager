//! The optional reads: details that many models or firmware versions lack.

use serde_json::Value;

use crate::fields::*;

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
    pub monthly_report: Option<bool>,
    pub eco_mode: String,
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

    /// 0x401A result: `enable`, `enable_night_mode`, `time_begin` and `time_end`,
    /// beside them or inside `schedule`.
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
            let range = v
                .get("schedule")
                .and_then(format_minute_range)
                .or_else(|| format_minute_range(v));
            if let Some(r) = range {
                parts.push(format!("Night mode {r}"));
            } else {
                parts.push("Night mode on".into());
            }
        } else if night == Some(false) && enabled != Some(false) {
            parts.push("Night mode off".into());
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

    /// 0x4222 result: `enable` (monthly report).
    pub fn apply_monthly_report(&mut self, v: &Value) {
        if let Some(enabled) = bool_any(v, &["enable"]) {
            self.monthly_report = Some(enabled);
        }
    }

    /// 0x43C0 result: `enable` and `power_mode` with the hours.
    pub fn apply_eco_mode(&mut self, v: &Value) {
        let Some(enabled) = bool_any(v, &["enable"]) else {
            return;
        };
        let power = &v["power_mode"];
        let hours = match power["schedule_mode"].as_str() {
            Some("all_day") => Some("All day".into()),
            _ => format_minute_range(power),
        };
        self.eco_mode = match hours {
            _ if !enabled => "Off".into(),
            Some(hours) => format!("On · {hours}"),
            None => "On".into(),
        };
    }

    /// 0x4302 result: `enable` (client / device isolation).
    pub fn apply_client_isolation(&mut self, v: &Value) {
        if let Some(enabled) = bool_any(v, &["enable", "enabled"]) {
            self.client_isolation = Some(enabled);
        }
    }

    /// 0x42E0 result: `enable` + optional `setting` (`mode`, `time`, `day`, 0 = Monday).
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
                let day_name = setting.get("day").and_then(integer).and_then(|d| {
                    ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
                        .get(d as usize)
                        .copied()
                });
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
            if let Some(mins) = setting.get("time").and_then(integer) {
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
        if enabled == Some(false)
            || mode.eq_ignore_ascii_case("default")
            || mode.eq_ignore_ascii_case("off")
        {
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
        if let Some(list) = v.get("hotspot_list").and_then(Value::as_array)
            && !list.is_empty()
        {
            let n = list.len();
            parts.push(if n == 1 {
                "1 hotspot".into()
            } else {
                format!("{n} hotspots")
            });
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
        if let Some(list) = apps
            && !list.is_empty()
        {
            let n = list.len();
            parts.push(if n == 1 {
                "1 tracked app".into()
            } else {
                format!("{n} tracked apps")
            });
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
        if let Some(s) = nq.and_then(Value::as_str)
            && !s.is_empty()
        {
            self.network_quality = s.to_string();
            return;
        }
        let mut parts = Vec::new();
        if let Some(nq) = nq.filter(|x| x.is_object()) {
            let status = str_any(nq, &["status", "result", "quality"]);
            if !status.is_empty() {
                parts.push(status.replace('_', " "));
            }
            if let Some(score) = nq.get("score").and_then(integer) {
                parts.push(format!("Score {score}"));
            }
            if let Some(issues) = nq.get("issue_count").and_then(integer) {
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
        if let Some(detail) = ns.and_then(|s| s.get("detail")).and_then(Value::as_array) {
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
        if let Some(clients) = v.get("client_list").and_then(Value::as_array)
            && !clients.is_empty()
        {
            let n = clients.len();
            parts.push(if n == 1 {
                "1 device".into()
            } else {
                format!("{n} devices")
            });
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
