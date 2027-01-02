//! T-160 and following: nobody locks themselves out. Every address is made up.

use serde_json::json;

use super::*;

const HOST: &str = "02-00-00-00-01-10";
const PHONE: &str = "02-00-00-00-01-20";
const OTHER: &str = "02-00-00-00-01-30";
const AWAY: &str = "02-00-00-00-01-40";

struct World {
    clients: Value,
    units: Value,
    lan: Value,
    dhcp: Value,
    wan: Value,
    access_point: bool,
    own: OwnAddresses,
}

fn address(last: u8) -> Ipv4Addr {
    Ipv4Addr::new(192, 168, 68, last)
}

fn mac(text: &str) -> Mac {
    Mac::parse(text).expect("a MAC address")
}

fn world() -> World {
    let client = |mac: &str, ip: &str| json!({ "mac": mac, "ip": ip, "online": !ip.is_empty() });
    World {
        clients: json!({ "client_list": [
            client(HOST, "192.168.68.10"),
            client(PHONE, "192.168.68.20"),
            client(OTHER, "192.168.68.30"),
            client(AWAY, ""),
        ] }),
        units: json!({ "device_list": [
            { "mac": "02-00-00-00-00-01", "role": "master", "device_ip": "192.168.68.1",
              "bssid_2g": "02:00:00:00:00:A1", "bssid_sta_5g": "0200000000A2" },
            { "mac": "02-00-00-00-00-02", "role": "slave", "ip": "192.168.68.2",
              "bssid_6g": "02:00:00:00:00:b1", "bssid_sta_6g": "" },
        ] }),
        lan: json!({ "lan_ip": { "ip": "192.168.68.1", "mask": "255.255.252.0" },
            "wan_ip": ["203.0.113.5"], "dns_server_ip": ["192.0.2.53"] }),
        dhcp: json!({ "gateway": "192.168.68.1" }),
        wan: json!({ "wan": { "ip_info": { "ip": "203.0.113.5", "gateway": "203.0.113.1" } } }),
        access_point: false,
        own: OwnAddresses {
            ips: vec![Ipv4Addr::new(172, 17, 0, 1), address(10)],
            macs: vec![mac("02:00:00:00:01:11")],
        },
    }
}

impl World {
    fn guard(&self, from: Requester) -> Result<Guard, &'static str> {
        let home = Home {
            clients: &self.clients,
            units: &self.units,
            lan: &self.lan,
            dhcp: &self.dhcp,
            wan: &self.wan,
            access_point: self.access_point,
        };
        Guard::new(from, &self.own, &home)
    }

    fn refuses(&self, from: Requester) -> &'static str {
        self.guard(from).expect_err("refused")
    }
}

fn peer(last: u8) -> Requester {
    Requester::Address(address(last).into())
}

#[test]
fn a_mac_is_read_in_every_usual_form() {
    let same = mac("AA-BB-CC-DD-EE-0F");
    for text in ["aa:bb:cc:dd:ee:0f", "AABB.CCDD.EE0F", "aabbccddee0f"] {
        assert_eq!(mac(text), same);
    }
    for text in [
        "",
        "AA-BB-CC-DD-EE",
        "AA-BB-CC-DD-EE-0G",
        "AA-BB-CC-DD-EE-0F-00",
        "é",
    ] {
        assert_eq!(Mac::parse(text), None, "{text}");
    }
}

#[test]
fn nobody_blocks_themselves_the_host_a_deco_or_the_router() {
    let world = world();
    let guard = world.guard(peer(20)).expect("known");
    for (target, expected) in [
        (PHONE, Err(text::YOURSELF)),
        ("02:00:00:00:01:20", Err(text::YOURSELF)),
        (HOST, Err(text::HOST)),
        // Another network card of the host, which is not in the list.
        ("02-00-00-00-01-11", Err(text::HOST)),
        ("02-00-00-00-00-01", Err(text::UNIT)),
        ("02-00-00-00-00-02", Err(text::UNIT)),
        ("02-00-00-00-00-A1", Err(text::UNIT)),
        ("02-00-00-00-00-B1", Err(text::UNIT)),
        (OTHER, Ok(())),
        (AWAY, Ok(())),
    ] {
        assert_eq!(guard.may_block(mac(target)), expected, "{target}");
    }
}

/// The router has an entry in the client list of an access point.
#[test]
fn the_router_of_an_access_point_is_protected() {
    let mut world = world();
    world.access_point = true;
    world.lan = json!({ "ip": "10.0.0.1", "mask": "255.255.255.0" });
    world.dhcp = json!({ "gateway": "10.0.0.1" });
    world.wan = json!({ "wan": { "ip_info": {
        "ip": "192.168.68.1", "mask": "255.255.255.0", "gateway": "192.168.68.30" } } });
    let guard = world.guard(Requester::ThisComputer).expect("known");
    assert_eq!(guard.may_block(mac(OTHER)), Err(text::ROUTER));
    assert_eq!(guard.may_block(mac(PHONE)), Ok(()));
    // Nobody knows which device it is.
    world.wan["wan"]["ip_info"]["gateway"] = json!("");
    assert_eq!(world.refuses(Requester::ThisComputer), text::NO_GATEWAY);
}

#[test]
fn loopback_and_own_addresses_are_this_computer() {
    let world = world();
    let loopback = Requester::Address(Ipv4Addr::LOCALHOST.into());
    let mapped = Requester::Address(address(10).to_ipv6_mapped().into());
    for from in [Requester::ThisComputer, loopback, mapped, peer(10)] {
        let guard = world.guard(from).expect("known");
        assert_eq!(guard.may_block(mac(HOST)), Err(text::YOURSELF), "{from:?}");
        assert_eq!(guard.may_block(mac(PHONE)), Ok(()));
    }
}

#[test]
fn an_unknown_requester_changes_nothing() {
    let mut world = world();
    let v6 = Requester::Address("fe80::1".parse().expect("an address"));
    for from in [Requester::Unknown, peer(99), v6] {
        assert_eq!(world.refuses(from), text::UNKNOWN_REQUESTER, "{from:?}");
    }
    // An address that a device had before says nothing.
    world.clients["client_list"][1]["online"] = false.into();
    assert_eq!(world.refuses(peer(20)), text::UNKNOWN_REQUESTER);
}

/// WCT-021: as in a container with a network of its own.
#[test]
fn a_host_outside_the_network_changes_nothing() {
    let mut world = world();
    world.own.ips = vec![Ipv4Addr::new(172, 17, 0, 2)];
    assert_eq!(world.refuses(peer(20)), text::NOT_IN_LAN);
    world.own = OwnAddresses::default();
    assert_eq!(world.refuses(Requester::ThisComputer), text::NOT_IN_LAN);
}

#[test]
fn a_missing_answer_is_a_refusal() {
    type Break = fn(&mut World);
    let cases: [(Break, &str); 7] = [
        (|world| world.clients = json!({}), text::NO_LIST),
        (
            |world| world.units = json!({ "device_list": [] }),
            text::NO_LIST,
        ),
        (
            |world| world.units["device_list"][1]["mac"] = json!(""),
            text::NO_LIST,
        ),
        (|world| world.lan = json!({}), text::NO_GATEWAY),
        (|world| world.dhcp = json!({}), text::NO_GATEWAY),
        (
            |world| world.dhcp["gateway"] = json!("0.0.0.0"),
            text::NO_GATEWAY,
        ),
        (
            |world| world.lan["lan_ip"]["mask"] = json!("255.0.255.0"),
            text::NO_GATEWAY,
        ),
    ];
    for (index, (break_it, expected)) in cases.into_iter().enumerate() {
        let mut world = world();
        break_it(&mut world);
        assert_eq!(world.refuses(peer(20)), expected, "case {index}");
    }
}

#[test]
fn reservations_of_protected_devices_stay() {
    let world = world();
    let guard = world.guard(peer(20)).expect("known");
    for (target, reserved, expected) in [
        (PHONE, 20, Err(text::YOURSELF)),
        (HOST, 10, Err(text::HOST)),
        ("02-00-00-00-00-02", 2, Err(text::UNIT)),
        (OTHER, 1, Err(text::UNIT)),
        (OTHER, 30, Ok(())),
        (AWAY, 40, Ok(())),
    ] {
        let answer = guard.may_change_reservation(mac(target), Some(address(reserved)));
        assert_eq!(answer, expected, "{target}");
    }
}

#[test]
fn a_device_in_use_keeps_its_address() {
    let world = world();
    let guard = world.guard(peer(20)).expect("known");
    for (target, new, expected) in [
        (PHONE, 20, Ok(())),
        (PHONE, 21, Err(text::OTHER_ADDRESS)),
        (HOST, 10, Ok(())),
        (HOST, 11, Err(text::OTHER_ADDRESS)),
        ("02-00-00-00-01-11", 12, Err(text::OTHER_ADDRESS)),
        ("02-00-00-00-00-02", 2, Err(text::UNIT)),
        (OTHER, 31, Ok(())),
        (AWAY, 41, Ok(())),
    ] {
        let answer = guard.may_reserve(mac(target), address(new));
        assert_eq!(answer, expected, "{target} {new}");
    }
}

#[test]
fn a_network_knows_its_addresses() {
    let lan = Network::of_lan(&json!({ "ip": "192.168.68.1", "mask": "255.255.252.0" }));
    let lan = lan.expect("a network");
    assert_eq!(lan.first(), address(0));
    assert_eq!(lan.last(), Ipv4Addr::new(192, 168, 71, 255));
    assert!(lan.holds(Ipv4Addr::new(192, 168, 70, 0)));
    assert!(!lan.holds(lan.first()) && !lan.holds(lan.last()));
    assert!(!lan.holds(Ipv4Addr::new(192, 168, 72, 1)));
}
