//! Passive LAN `/24` discovery for Deco units by probing TCP port 20001.
//!
//! No SSH authentication is attempted and no HTTP request is sent.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, TcpStream, UdpSocket};
use std::sync::Mutex;
use std::time::Duration;

use crate::transport::SSH_PORT;

/// One Deco unit found on the local network.
///
/// A unit whose app-channel SSH port (`20001`) answered. `ssid` stays empty:
/// the network name is only available after the TMP session is open.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FoundDeco {
    pub ip: String,
    pub ssid: String,
}

fn is_rfc1918(ip: Ipv4Addr) -> bool {
    let [a, b, _, _] = ip.octets();
    a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168)
}

fn is_skipped_iface(name: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "lo", "utun", "tun", "tap", "ppp", "wg", "awdl", "llw", "gif", "stf", "anpi",
    ];
    PREFIXES.iter().any(|p| name.starts_with(p))
}

/// Extract unique RFC1918 `/24` prefixes from `ifconfig` output, ignoring
/// loopback, point-to-point/VPN tunnels, and link-local addresses.
fn parse_ifconfig_lan_prefixes(output: &str) -> Vec<[u8; 3]> {
    let mut prefixes = Vec::new();
    let mut seen = HashSet::new();
    let mut include_iface = false;

    for line in output.lines() {
        if !line.starts_with('\t') && !line.starts_with(' ') {
            if let Some((iface, rest)) = line.split_once(':') {
                let name = iface.trim();
                let is_up = rest.contains("UP");
                let is_loopback = rest.contains("LOOPBACK");
                let is_ptp = rest.contains("POINTOPOINT");
                include_iface = is_up && !is_loopback && !is_ptp && !is_skipped_iface(name);
            } else {
                include_iface = false;
            }
            continue;
        }
        if !include_iface {
            continue;
        }
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("inet ") else {
            continue;
        };
        let ip_str = rest.split_whitespace().next().unwrap_or("");
        let ip_str = ip_str.strip_prefix("addr:").unwrap_or(ip_str);
        if let Ok(ip) = ip_str.parse::<Ipv4Addr>() {
            if is_rfc1918(ip) {
                let [a, b, c, _] = ip.octets();
                let prefix = [a, b, c];
                if seen.insert(prefix) {
                    prefixes.push(prefix);
                }
            }
        }
    }
    prefixes
}

fn udp_route_ipv4() -> Option<Ipv4Addr> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    match sock.local_addr().ok()?.ip() {
        IpAddr::V4(v4) => Some(v4),
        _ => None,
    }
}

fn local_lan_prefixes() -> Vec<[u8; 3]> {
    let mut prefixes = Vec::new();
    let mut seen = HashSet::new();

    #[cfg(unix)]
    if let Ok(out) = std::process::Command::new("ifconfig").output() {
        if out.status.success() {
            for p in parse_ifconfig_lan_prefixes(&String::from_utf8_lossy(&out.stdout)) {
                if seen.insert(p) {
                    prefixes.push(p);
                }
            }
        }
    }

    if let Some(ip) = udp_route_ipv4() {
        // When a VPN/tunnel (e.g. Tailscale 100.64.0.0/10) owns the default
        // route, do not add its non-RFC1918 subnet if we already found real
        // physical LAN prefixes.
        if is_rfc1918(ip) || prefixes.is_empty() {
            let [a, b, c, _] = ip.octets();
            let prefix = [a, b, c];
            if seen.insert(prefix) {
                prefixes.push(prefix);
            }
        }
    }

    prefixes
}

/// Scan the local LAN `/24` subnet(s) for Deco units listening on TCP port `20001`.
/// No login is attempted and no HTTP traffic is sent.
pub fn discover_decos() -> Vec<FoundDeco> {
    let prefixes = local_lan_prefixes();
    if prefixes.is_empty() {
        return Vec::new();
    }

    let results: Mutex<Vec<FoundDeco>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for [a, b, c] in prefixes {
            for d in 1u8..=254 {
                let host = format!("{a}.{b}.{c}.{d}");
                let results = &results;
                scope.spawn(move || {
                    let addr = match format!("{host}:{SSH_PORT}").parse() {
                        Ok(a) => a,
                        Err(_) => return,
                    };
                    if TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_err() {
                        return;
                    }
                    results.lock().expect("discovery results").push(FoundDeco {
                        ip: host,
                        ssid: String::new(),
                    });
                });
            }
        }
    });
    let mut found = results.into_inner().unwrap_or_default();
    sort_found_decos(&mut found);
    found.dedup_by(|a, b| a.ip == b.ip);
    found
}

/// Sort discovered Deco units numerically by IPv4 address, with lexicographical
/// fallback for non-IPv4 hostnames.
pub fn sort_found_decos(found: &mut [FoundDeco]) {
    found.sort_by(|x, y| compare_ip_str(&x.ip, &y.ip));
}

fn compare_ip_str(a: &str, b: &str) -> Ordering {
    match (a.parse::<Ipv4Addr>(), b.parse::<Ipv4Addr>()) {
        (Ok(ip_a), Ok(ip_b)) => ip_a.cmp(&ip_b),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => a.cmp(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_found_decos_orders_ipv4_numerically_with_string_fallback() {
        let mut found = vec![
            FoundDeco {
                ip: "192.168.15.100".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "deco-b.local".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "192.168.15.20".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "192.168.15.2".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "192.168.2.5".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "deco-a.local".into(),
                ssid: String::new(),
            },
        ];

        sort_found_decos(&mut found);

        let ips: Vec<&str> = found.iter().map(|d| d.ip.as_str()).collect();
        assert_eq!(
            ips,
            vec![
                "192.168.2.5",
                "192.168.15.2",
                "192.168.15.20",
                "192.168.15.100",
                "deco-a.local",
                "deco-b.local",
            ]
        );
    }

    #[test]
    fn parse_ifconfig_prefers_physical_rfc1918_and_skips_vpn_tunnels() {
        let sample = "\
lo0: flags=8049<UP,LOOPBACK,RUNNING,MULTICAST> mtu 16384
\tinet 127.0.0.1 netmask 0xff000000
en0: flags=8863<UP,BROADCAST,SMART,RUNNING,SIMPLEX,MULTICAST> mtu 1500
\tinet 192.168.15.148 netmask 0xffffff00 broadcast 192.168.15.255
utun10: flags=8051<UP,POINTOPOINT,RUNNING,MULTICAST> mtu 1280
\tinet 100.82.176.104 --> 100.82.176.104 netmask 0xffffffff
utun11: flags=8051<UP,POINTOPOINT,RUNNING,MULTICAST> mtu 1280
\tinet 10.99.0.2 --> 10.99.0.1 netmask 0xffffffff
en1: flags=8862<BROADCAST,SMART,RUNNING,SIMPLEX,MULTICAST> mtu 1500
\tinet 192.168.99.5 netmask 0xffffff00 broadcast 192.168.99.255
";
        assert_eq!(parse_ifconfig_lan_prefixes(sample), vec![[192, 168, 15]]);
    }
}
