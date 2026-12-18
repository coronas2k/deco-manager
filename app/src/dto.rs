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
    pub message_count: usize,
    pub messages: Vec<UiMessage>,
    pub parental: String,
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

        let (speedtest_label, speed_down, speed_up, speed_ping) = match &net.tmp.speedtest {
            Some(s) => (
                SpeedTest::result_band(s.down_kbps).to_string(),
                Some(s.down_kbps),
                Some(s.up_kbps),
                Some(s.ping_ms),
            ),
            None if net.tmp.speedtest_seen => ("no result".into(), None, None, None),
            None => (String::new(), None, None, None),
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
            message_count: net.tmp.messages.len(),
            messages,
            parental: parental_line(&net.tmp),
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
}
