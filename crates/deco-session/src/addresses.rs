//! Which addresses a reservation or a static route may have in this home (WCT-045,
//! WCT-111, WCT-112). Everything here is a fresh answer of the Deco.

use std::net::Ipv4Addr;

use pydeco::Route;
use serde_json::Value;

use crate::guard::{Home, Mac, Network, clients, ip, unit_ips};

pub mod text {
    pub const NO_NETWORK: &str =
        "The Deco did not tell its network, addresses and leases. Nothing was sent.";
    pub const NOT_IN_POOL: &str = "The address has to be in the address range of the Deco, which Settings shows. Nothing was sent.";
    pub const RESERVED: &str =
        "This address is reserved for another device already. Nothing was sent.";
    pub const IN_USE: &str = "Another device uses this address now. Nothing was sent.";
    pub const GATEWAY: &str = "The gateway has to be another device in your home network, and not a Deco or the computer that Deco runs on. Nothing was sent.";
    pub const OVERLAPS: &str =
        "This destination overlaps with a network that the Deco uses itself. Nothing was sent.";
    pub const NO_WAN: &str = "The Deco did not tell its internet addresses, so it is not sure that the route leaves them alone. Nothing was sent.";
    pub const NO_ROUTES: &str = "The Deco did not tell its routing table. Nothing was sent.";
}

type Answer = Result<(), &'static str>;

/// WCT-045. `leases` answers `0x423D` and `reservations` `0x40C0`. The guard has looked
/// at the device and at the addresses of the Decos and the router before.
pub fn reservation(
    home: &Home<'_>,
    leases: &Value,
    reservations: &Value,
    mac: Mac,
    new: Ipv4Addr,
) -> Answer {
    let network = Network::of_lan(home.lan).ok_or(text::NO_NETWORK)?;
    let pool = |keys: [&str; 2]| keys.iter().find_map(|key| ip(&home.dhcp[*key]));
    let first = pool(["start_ip", "ip_start"]).ok_or(text::NO_NETWORK)?;
    let last = pool(["end_ip", "ip_end"]).ok_or(text::NO_NETWORK)?;
    let gives_addresses = home.dhcp["enable"] != false;
    if !gives_addresses || !network.holds(new) || new < first || last < new {
        return Err(text::NOT_IN_POOL);
    }
    let holders = |list: &Value, key: &str| -> Result<Vec<(Mac, Ipv4Addr)>, &'static str> {
        let all = list[key].as_array().ok_or(text::NO_NETWORK)?;
        let entry = |it: &Value| Some((Mac::parse(it["mac"].as_str()?)?, ip(&it["ip"])?));
        let all: Option<_> = all.iter().map(entry).collect();
        all.ok_or(text::NO_NETWORK)
    };
    let others = |all: Vec<(Mac, Ipv4Addr)>| all.iter().any(|(it, ip)| *it != mac && *ip == new);
    if others(holders(reservations, "reservation_list")?) {
        return Err(text::RESERVED);
    }
    let online = clients(home.clients).ok_or(text::NO_NETWORK)?;
    let online = online.iter().filter_map(|it| Some((it.mac, it.ip?)));
    if others(online.collect()) || others(holders(leases, "client_lease")?) {
        return Err(text::IN_USE);
    }
    Ok(())
}

/// WCT-111, WCT-112. `routes` answers `0x4294` and `table` `0x4298`. `host` are the
/// addresses of this computer.
pub fn route(
    home: &Home<'_>,
    routes: &Value,
    table: &Value,
    host: &[Ipv4Addr],
    new: &Route,
) -> Answer {
    let lan = Network::of_lan(home.lan).ok_or(text::NO_NETWORK)?;
    let units = unit_ips(home.units).ok_or(text::NO_NETWORK)?;
    let gateway = new.gateway;
    if host.is_empty() {
        return Err(crate::guard::text::NOT_IN_LAN);
    }
    let taken = gateway == lan.router || units.contains(&gateway) || host.contains(&gateway);
    if !lan.holds(gateway) || taken {
        return Err(text::GATEWAY);
    }

    let wan = &home.wan["wan"]["ip_info"];
    let must = ["ip", "gateway", "dns1"].map(|key| ip(&wan[key]));
    let holds = |ip: Ipv4Addr| within(ip, new.network, new.mask);
    for address in must {
        if holds(address.ok_or(text::NO_WAN)?) {
            return Err(text::OVERLAPS);
        }
    }
    if ip(&wan["dns2"]).is_some_and(holds) || overlaps(new, lan.router, lan.mask) {
        return Err(text::OVERLAPS);
    }

    let own = routes["route_static_list"]
        .as_array()
        .ok_or(text::NO_ROUTES)?;
    let table = table["route_system_list"]
        .as_array()
        .ok_or(text::NO_ROUTES)?;
    for entry in table {
        let address = |key: &str| entry[key].as_str().and_then(|ip| ip.parse().ok());
        let (Some(network), Some(mask)) = (address("ip"), address("mask")) else {
            return Err(text::NO_ROUTES);
        };
        let default = mask == Ipv4Addr::UNSPECIFIED;
        // The table repeats the routes of the user.
        let copy = own
            .iter()
            .any(|own| own["ip"] == entry["ip"] && own["mask"] == entry["mask"]);
        if !default && !copy && overlaps(new, network, mask) {
            return Err(text::OVERLAPS);
        }
    }
    Ok(())
}

fn within(ip: Ipv4Addr, network: Ipv4Addr, mask: Ipv4Addr) -> bool {
    (ip.to_bits() ^ network.to_bits()) & mask.to_bits() == 0
}

/// Two networks overlap when one holds the other, so the wider mask decides.
fn overlaps(new: &Route, network: Ipv4Addr, mask: Ipv4Addr) -> bool {
    let wider = Ipv4Addr::from_bits(mask.to_bits() & new.mask.to_bits());
    within(network, new.network, wider)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    struct Answers {
        clients: Value,
        units: Value,
        lan: Value,
        dhcp: Value,
        wan: Value,
    }

    impl Answers {
        fn new() -> Self {
            Self {
                clients: json!({ "client_list": [
                    { "mac": "02-00-00-00-00-01", "online": true, "ip": "192.0.2.101" },
                    { "mac": "02-00-00-00-00-02", "online": false, "ip": "192.0.2.102" },
                ] }),
                units: json!({ "device_list": [
                    { "mac": "02-00-00-00-01-00", "device_ip": "192.0.2.1" },
                    { "mac": "02-00-00-00-01-01", "device_ip": "192.0.2.2" },
                ] }),
                lan: json!({ "lan_ip": { "ip": "192.0.2.1", "mask": "255.255.255.0" } }),
                dhcp: json!({
                    "start_ip": "192.0.2.100", "end_ip": "192.0.2.200", "gateway": "192.0.2.1",
                }),
                wan: json!({ "wan": { "ip_info": {
                    "ip": "10.8.0.2", "gateway": "10.8.0.1", "dns1": "100.64.0.53", "dns2": "",
                } } }),
            }
        }

        fn home(&self) -> Home<'_> {
            Home {
                clients: &self.clients,
                units: &self.units,
                lan: &self.lan,
                dhcp: &self.dhcp,
                wan: &self.wan,
                access_point: false,
            }
        }
    }

    const fn ip(last: u8) -> Ipv4Addr {
        Ipv4Addr::new(192, 0, 2, last)
    }

    #[test]
    fn a_reserved_address_is_free_and_in_the_range() {
        let mut answers = Answers::new();
        let mut leases = json!({ "client_lease": [
            { "mac": "02-00-00-00-00-01", "ip": "192.0.2.101" },
            { "mac": "02-00-00-00-00-03", "ip": "192.0.2.103" },
        ] });
        let reserved = json!({ "reservation_list": [
            { "mac": "02-00-00-00-00-04", "ip": "192.0.2.104" },
        ] });
        let me = Mac::parse("02-00-00-00-00-01").expect("a MAC");
        let check = |answers: &Answers, leases: &Value, last: u8| {
            reservation(&answers.home(), leases, &reserved, me, ip(last))
        };
        // Its own lease, the address of a device that is offline, and the two ends.
        for last in [101, 102, 100, 200] {
            assert_eq!(check(&answers, &leases, last), Ok(()), "{last}");
        }
        for (last, why) in [
            (99, text::NOT_IN_POOL),
            (201, text::NOT_IN_POOL),
            (255, text::NOT_IN_POOL),
            (103, text::IN_USE),
            (104, text::RESERVED),
        ] {
            assert_eq!(check(&answers, &leases, last), Err(why), "{last}");
        }
        answers.clients["client_list"][1]["online"] = true.into();
        assert_eq!(check(&answers, &leases, 102), Err(text::IN_USE));
        leases["client_lease"][1]["ip"] = "?".into();
        assert_eq!(check(&answers, &leases, 110), Err(text::NO_NETWORK));
        let none = json!({});
        assert_eq!(check(&answers, &none, 110), Err(text::NO_NETWORK));
        let leases = json!({ "client_lease": [] });
        answers.dhcp = json!({ "enable": true, "gateway": "192.0.2.1" });
        assert_eq!(check(&answers, &leases, 110), Err(text::NO_NETWORK));
        // Newer firmware, and a Deco that gives out no addresses.
        answers.dhcp =
            json!({ "enable": true, "ip_start": "192.0.2.100", "ip_end": "192.0.2.200" });
        assert_eq!(check(&answers, &leases, 110), Ok(()));
        answers.dhcp["enable"] = false.into();
        assert_eq!(check(&answers, &leases, 110), Err(text::NOT_IN_POOL));
    }

    #[test]
    fn a_route_leaves_every_other_network_alone() {
        let answers = Answers::new();
        let routes = json!({ "route_static_list": [{ "ip": "10.50.0.0", "mask": "255.255.0.0" }] });
        let table = json!({ "route_system_list": [
            { "ip": "0.0.0.0", "mask": "0.0.0.0", "interface": "internet" },
            { "ip": "10.50.0.0", "mask": "255.255.0.0", "interface": "lan" },
            { "ip": "172.20.0.0", "mask": "255.255.0.0", "interface": "internet" },
        ] });
        let host = [ip(20)];
        let check = |network: [u8; 4], mask: [u8; 4], gateway: u8| {
            let new = Route {
                name: "Lab".into(),
                network: network.into(),
                mask: mask.into(),
                gateway: ip(gateway),
            };
            route(&answers.home(), &routes, &table, &host, &new)
        };
        let (wide, narrow) = ([255, 255, 0, 0], [255, 255, 255, 0]);
        assert_eq!(check([10, 20, 0, 0], wide, 9), Ok(()));
        // An edit may keep its own network, which the table repeats.
        assert_eq!(check([10, 50, 0, 0], wide, 9), Ok(()));
        for gateway in [0, 1, 2, 20, 255] {
            let refused = check([10, 20, 0, 0], wide, gateway);
            assert_eq!(refused, Err(text::GATEWAY), "{gateway}");
        }
        for (network, mask) in [
            ([192, 0, 2, 0], narrow),
            ([192, 0, 0, 0], wide),
            ([10, 8, 0, 0], narrow),
            ([100, 64, 0, 0], wide),
            ([172, 20, 7, 0], narrow),
            ([172, 16, 0, 0], [255, 240, 0, 0]),
        ] {
            let refused = check(network, mask, 9);
            assert_eq!(refused, Err(text::OVERLAPS), "{network:?}");
        }

        let new = Route {
            name: "Lab".into(),
            network: [10, 20, 0, 0].into(),
            mask: wide.into(),
            gateway: ip(9),
        };
        let home = answers.home();
        let none = json!({});
        let refused = route(&home, &routes, &none, &host, &new);
        assert_eq!(refused, Err(text::NO_ROUTES));
        let refused = route(&home, &routes, &table, &[], &new);
        assert_eq!(refused, Err(crate::guard::text::NOT_IN_LAN));
        let home = Home { wan: &none, ..home };
        let refused = route(&home, &routes, &table, &host, &new);
        assert_eq!(refused, Err(text::NO_WAN));
    }
}
