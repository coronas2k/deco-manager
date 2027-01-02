//! Which reads are due, and the last good reply to each of them.
//!
//! The router answers one request at a time and slowly, so no read is repeated
//! within its window, whoever asks. A read that fails keeps its old value and
//! never stops the others. Specification: 05-read-catalogue.md and
//! 07-polling-and-caching.md in `docs/specifications/protocol/`.
//!
//! The cache holds replies from which the router crate already removed every
//! secret field. It lives in memory only.

use std::time::{Duration, Instant};

use serde_json::Value;

use crate::{replies::apply_reply, state::NetData};

/// Window of the values that change all the time.
pub const FAST: Duration = Duration::from_secs(30);
/// Window of the client list. On a large network it is 120 KB, for which a Deco needs
/// nine seconds. Who is online changes slowly; the speeds are a read of their own.
pub const LIST: Duration = Duration::from_secs(2 * 60);
/// Window of the settings.
pub const SLOW: Duration = Duration::from_secs(5 * 60);
/// Never due: only asked for directly before a change that needs it.
const ON_DEMAND: Duration = Duration::MAX;

/// Pause after a read that got no answer, without and with an old value.
const RETRY: Duration = Duration::from_secs(10);
const RETRY_WITH_VALUE: Duration = Duration::from_secs(20);

/// A summary names this many missing reads and counts the others.
const NAMED: usize = 4;

struct Planned {
    /// The read's name in `pydeco`.
    name: &'static str,
    /// What the user calls it.
    label: &'static str,
    window: Duration,
}

const fn fast(name: &'static str, label: &'static str) -> Planned {
    Planned {
        name,
        label,
        window: FAST,
    }
}

const fn slow(name: &'static str, label: &'static str) -> Planned {
    Planned {
        name,
        label,
        window: SLOW,
    }
}

const fn on_demand(name: &'static str, label: &'static str) -> Planned {
    Planned {
        name,
        label,
        window: ON_DEMAND,
    }
}

/// Every read, in the order in which the replies are applied. That order
/// matters: see `apply_reply`. The unit list comes after the WAN status, because
/// its internet state is the newer one.
const PLAN: &[Planned] = &[
    slow("wan_lan_status", "internet connection"),
    fast("device_list", "Deco units"),
    Planned {
        name: "client_list",
        label: "clients",
        window: LIST,
    },
    fast("client_list_speed", "client speeds"),
    fast("device_list_speed", "unit speeds"),
    slow("system_info", "network name"),
    slow("operation_mode", "operation mode"),
    slow("wifi_bands_info", "Wi-Fi networks"),
    slow("wifi_bands", "Wi-Fi channels"),
    slow("mlo", "MLO network"),
    slow("device_resource_info", "processor and memory"),
    slow("wireless_link", "wireless link"),
    slow("network_quality", "network check"),
    slow("speedtest", "speed test"),
    slow("lan_ip", "local address"),
    slow("dhcp_server", "address pool"),
    slow("dhcp_leases", "address leases"),
    slow("reservations", "address reservations"),
    slow("port_forwarding", "port forwarding"),
    slow("upnp", "UPnP"),
    slow("static_routes", "static routes"),
    on_demand("system_routes", "system routes"),
    slow("ipv6", "IPv6"),
    slow("doh", "encrypted DNS"),
    slow("ddns", "dynamic DNS"),
    slow("vpn_client_info", "VPN client"),
    slow("iptv_vlan", "IPTV and VLAN"),
    slow("sip_alg", "SIP ALG"),
    slow("mac_clone", "MAC clone"),
    slow("fixed_wan_port", "WAN port"),
    slow("internet_backup", "internet backup"),
    slow("qos_bandwidth", "bandwidth limits"),
    slow("dpi_qos", "app priority"),
    slow("blocked_list", "blocked clients"),
    slow("access_control_mode", "access control"),
    slow("access_control_white_list", "allowed clients"),
    slow("client_isolation", "client isolation"),
    slow("homeshield", "HomeShield"),
    slow("parental_controls", "parental controls"),
    slow("family_time", "family time"),
    slow("family_care", "family care"),
    slow("ieee_802_11r", "fast roaming"),
    slow("beamforming", "beamforming"),
    slow("eco_mode", "ECO mode"),
    on_demand("wifi_schedule", "Wi-Fi schedule"),
    slow("monthly_report_switch", "monthly report"),
    slow("led_schedule", "LED schedule"),
    slow("reboot_schedule", "restart schedule"),
    slow("auto_update", "automatic updates"),
    slow("timezone", "time zone"),
];

/// Without these two there is little to show, so they are always tried again
/// and always named.
const CORE: [&str; 2] = ["device_list", "client_list"];

/// Why a read has no new value. The link is still good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// This firmware does not have the read.
    Absent,
    /// The router refuses the read in the form this app may send.
    NotForUs,
    NoAnswer,
    /// Any other refusal, or a reply nobody can read.
    Failed,
}

#[derive(Default)]
struct Entry {
    kept: Option<Kept>,
    pause: Pause,
    /// The last try failed in a way the user should know about.
    missing: bool,
}

struct Kept {
    reply: Value,
    at: Instant,
    at_unix: i64,
}

#[derive(Default)]
enum Pause {
    #[default]
    None,
    Until(Instant),
    /// Not asked again until the next connection.
    ForGood,
}

pub struct ReadCache {
    entries: Vec<Entry>,
}

impl Default for ReadCache {
    fn default() -> Self {
        Self {
            entries: PLAN.iter().map(|_| Entry::default()).collect(),
        }
    }
}

impl ReadCache {
    /// Names of every read in the plan.
    pub fn plan() -> impl Iterator<Item = &'static str> {
        PLAN.iter().map(|read| read.name)
    }

    /// The reads that may be sent now, the fast ones first. `by_user`: somebody pressed
    /// Refresh, and then the client list counts as one of the fast ones.
    pub fn due(&self, now: Instant, by_user: bool) -> Vec<&'static str> {
        let due = |(read, entry): (&Planned, &Entry)| {
            let paused = match entry.pause {
                Pause::None => false,
                Pause::Until(end) => now < end,
                Pause::ForGood => true,
            };
            let window = match read.window {
                LIST if by_user => FAST,
                window => window,
            };
            let fresh = entry
                .kept
                .as_ref()
                .is_some_and(|kept| now.saturating_duration_since(kept.at) < window);
            let due = read.window != ON_DEMAND && !paused && !fresh;
            due.then_some((read.window, read.name))
        };
        let mut reads: Vec<_> = PLAN.iter().zip(&self.entries).filter_map(due).collect();
        reads.sort_by_key(|(window, _)| *window);
        reads.into_iter().map(|(_, name)| name).collect()
    }

    /// Whether a refresh is complete only with this read, if it is due.
    pub fn is_fast(name: &str) -> bool {
        PLAN.iter()
            .any(|read| read.name == name && read.window <= LIST)
    }

    pub fn store(&mut self, name: &str, reply: Value, now: Instant, now_unix: i64) {
        if let Some((_, entry)) = self.entry(name) {
            *entry = Entry {
                kept: Some(Kept {
                    reply,
                    at: now,
                    at_unix: now_unix,
                }),
                ..Entry::default()
            };
        }
    }

    /// The last good reply to one read, as it arrived.
    pub fn reply(&self, name: &str) -> Option<&Value> {
        let (_, entry) = PLAN
            .iter()
            .zip(&self.entries)
            .find(|(read, _)| read.name == name)?;
        entry.kept.as_ref().map(|kept| &kept.reply)
    }

    pub fn fail(&mut self, name: &str, failure: Failure, now: Instant) {
        let Some((read, entry)) = self.entry(name) else {
            return;
        };
        let core = CORE.contains(&name);
        let for_good = matches!(failure, Failure::Absent | Failure::NotForUs) && !core;
        entry.missing = !for_good && read.window != ON_DEMAND;
        entry.pause = match failure {
            _ if for_good || read.window == ON_DEMAND => Pause::ForGood,
            Failure::NoAnswer if entry.kept.is_some() => Pause::Until(now + RETRY_WITH_VALUE),
            Failure::NoAnswer => Pause::Until(now + RETRY),
            _ => Pause::Until(now + read.window),
        };
    }

    /// The network as the newest replies describe it. The read time is the
    /// oldest one among the fast reads. The client list is older by design and does not
    /// count; when it fails, the summary names it.
    pub fn net(&self) -> NetData {
        let mut net = NetData::default();
        for (read, entry) in PLAN.iter().zip(&self.entries) {
            let Some(kept) = &entry.kept else { continue };
            apply_reply(&mut net, read.name, &kept.reply);
            if read.window == FAST {
                let oldest = net.pulled_at_unix.unwrap_or(kept.at_unix);
                net.pulled_at_unix = Some(oldest.min(kept.at_unix));
            }
        }
        net.sync_summary = self.missing();
        net
    }

    /// Fixed words only: nothing the router sent.
    fn missing(&self) -> Option<String> {
        let missing: Vec<_> = PLAN
            .iter()
            .zip(&self.entries)
            .filter(|(_, entry)| entry.missing)
            .map(|(read, _)| read.label)
            .collect();
        let more = missing.len().saturating_sub(NAMED);
        let named = missing[..missing.len() - more].join(", ");
        match (missing.is_empty(), more) {
            (true, _) => None,
            (_, 0) => Some(format!("Could not read: {named}.")),
            _ => Some(format!("Could not read: {named} and {more} more.")),
        }
    }

    fn entry(&mut self, name: &str) -> Option<(&'static Planned, &mut Entry)> {
        PLAN.iter()
            .zip(&mut self.entries)
            .find(|(read, _)| read.name == name)
    }
}

#[cfg(test)]
#[path = "reads_tests.rs"]
mod tests;
