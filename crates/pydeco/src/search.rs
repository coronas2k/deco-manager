//! Searching the home network for Decos.
//!
//! The question goes to each address by itself. Broadcast and multicast need a
//! permission on iOS that Apple must approve (`docs/platforms.md`), and knocking
//! on the control port of a whole network would use up the pause that a router
//! needs between two connections (TRN-013).

use std::net::Ipv4Addr;
use std::time::Duration;

use tokio::net::UdpSocket;

use crate::discovery::sweep;
use crate::{FoundDeco, SearchError, Unit};

/// Addresses asked at once (`docs/platforms.md`).
const BATCH: usize = 64;
const PAUSE: Duration = Duration::from_millis(250);
const WAIT: Duration = Duration::from_millis(1500);
/// Largest network searched: 1022 addresses around our own. Decos use /24 or /22.
const SMALLEST_PREFIX: u8 = 22;

/// Finds the main units in the networks this device is connected to.
pub(crate) async fn search(port: u16) -> Result<Vec<FoundDeco>, SearchError> {
    let interfaces = if_addrs::get_if_addrs().map_err(|_| SearchError::Socket)?;
    let own = interfaces
        .iter()
        .filter_map(|interface| match &interface.addr {
            if_addrs::IfAddr::V4(v4) => Some((v4.ip, v4.prefixlen)),
            if_addrs::IfAddr::V6(_) => None,
        });
    let networks = networks(own);
    if networks.is_empty() {
        return Err(SearchError::NoNetwork);
    }
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .await
        .map_err(|_| SearchError::Socket)?;
    // Twice: phones ask for permission at the first packet and may lose it.
    for _ in 0..2 {
        for network in &networks {
            let found = sweep(&socket, network, port, BATCH, PAUSE, WAIT).await;
            if !found.is_empty() {
                return Ok(main_units(found));
            }
        }
    }
    Ok(Vec::new())
}

/// Every unit of a mesh answers, but only the main one takes a login. The others
/// are listed only when no main unit answered.
fn main_units(mut units: Vec<Unit>) -> Vec<FoundDeco> {
    if units.iter().any(|unit| unit.is_main == Some(true)) {
        units.retain(|unit| unit.is_main == Some(true));
    }
    units.sort_by_key(|unit| unit.address);
    let found = units.into_iter().map(|unit| FoundDeco {
        address: unit.address,
        model: unit.model,
    });
    found.collect()
}

/// The addresses to ask, one list for each home network, likely ones first.
/// Interface names are not looked at: they differ on every system.
fn networks(own: impl Iterator<Item = (Ipv4Addr, u8)>) -> Vec<Vec<Ipv4Addr>> {
    // A prefix of 31 or 32 has no neighbours: tunnels, mostly.
    let mut own: Vec<_> = own
        .filter(|(address, prefix)| address.is_private() && *prefix < 31)
        .map(|(address, prefix)| (address, prefix.max(SMALLEST_PREFIX)))
        .collect();
    // Decos use 192.168.x.x unless told otherwise; containers like 172.16/12.
    own.sort_by_key(|(address, _)| match address.octets()[0] {
        192 => 0,
        10 => 1,
        _ => 2,
    });
    let mut networks: Vec<(u32, Vec<Ipv4Addr>)> = Vec::new();
    for (address, prefix) in own {
        let size = 1u32 << (32 - prefix);
        let first = address.to_bits() & !(size - 1);
        if networks.iter().any(|(known, _)| *known == first) {
            continue;
        }
        let hosts = (first + 1..first + size - 1).map(Ipv4Addr::from_bits);
        networks.push((first, hosts.filter(|host| *host != address).collect()));
    }
    networks.into_iter().map(|(_, hosts)| hosts).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Access;

    fn ip(text: &str) -> Ipv4Addr {
        text.parse().expect("address")
    }

    #[test]
    fn home_networks_are_listed_without_own_and_special_addresses() {
        let own = [
            (ip("127.0.0.1"), 8),
            (ip("172.17.0.1"), 16),
            (ip("203.0.113.7"), 24),
            (ip("10.8.0.2"), 32),
            (ip("192.168.68.50"), 24),
            (ip("192.168.68.51"), 24),
        ];
        let networks = networks(own.into_iter());
        assert_eq!(networks.len(), 2);
        assert_eq!(networks[0].len(), 253);
        assert_eq!(networks[0][0], ip("192.168.68.1"));
        assert_eq!(networks[0][252], ip("192.168.68.254"));
        assert!(!networks[0].contains(&ip("192.168.68.50")));
        // A large network is searched only around the own address.
        assert_eq!(networks[1].len(), 1021);
        assert_eq!(networks[1][0], ip("172.17.0.2"));
        assert_eq!(networks[1][1020], ip("172.17.3.254"));
    }

    #[test]
    fn satellites_are_listed_only_without_a_main_unit() {
        let unit = |last, is_main| Unit {
            address: Ipv4Addr::new(192, 168, 68, last),
            model: None,
            is_main,
            access: Access {
                ssh_allowed: true,
                port: 20001,
                hash_user: true,
                other_version_line: false,
            },
        };
        let addresses = |units| -> Vec<u8> {
            let found = main_units(units).into_iter();
            found.map(|deco| deco.address.octets()[3]).collect()
        };
        let all = vec![unit(3, Some(false)), unit(1, Some(true)), unit(2, None)];
        assert_eq!(addresses(all), [1]);
        assert_eq!(addresses(vec![unit(3, Some(false)), unit(2, None)]), [2, 3]);
        assert_eq!(addresses(vec![]), [0u8; 0]);
    }
}
