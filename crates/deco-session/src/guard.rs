//! Which devices a change must leave alone, so that nobody locks out themselves, this
//! computer, a Deco or the router (`docs/specifications/protocol/09-write-catalogue.md`,
//! WCT-020 to WCT-024). Everything it looks at is a fresh answer of the Deco.

use std::net::{IpAddr, Ipv4Addr};

use serde_json::Value;

pub mod text {
    pub const UNKNOWN_REQUESTER: &str = "Deco cannot tell which device this page is open on, so it cannot make sure that it does not lock you out. Nothing was sent.";
    pub const NOT_IN_LAN: &str = "The computer that Deco runs on has no address in the network of the Deco, so Deco cannot recognise it. Nothing was sent.";
    pub const NO_GATEWAY: &str =
        "The Deco did not tell the address of the router. Nothing was sent.";
    pub const NO_LIST: &str = "The Deco did not tell which devices it knows. Nothing was sent.";
    pub const YOURSELF: &str = "This is the device you are using. Nothing was sent.";
    pub const HOST: &str = "This is the computer that Deco runs on. Nothing was sent.";
    pub const UNIT: &str = "This is a Deco. Nothing was sent.";
    pub const ROUTER: &str = "This is the router, or an address behind it. Nothing was sent.";
    pub const OTHER_ADDRESS: &str = "This device is in use here. It can only be reserved the address that it has now. Nothing was sent.";
}

/// Who pressed the button (WCT-020).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requester {
    /// The app and its page are on this computer.
    ThisComputer,
    /// The other end of the connection, never what a header says.
    Address(IpAddr),
    /// Somebody in between speaks for the page.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mac([u8; 6]);

impl Mac {
    /// Upper or lower case, with any of the usual separators or none.
    pub fn parse(text: &str) -> Option<Self> {
        let digits: Vec<u8> = text
            .bytes()
            .filter(|byte| !matches!(byte, b'-' | b':' | b'.'))
            .collect();
        if digits.len() != 12 || !digits.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        let mut bytes = [0; 6];
        for (byte, pair) in bytes.iter_mut().zip(digits.chunks(2)) {
            let pair = std::str::from_utf8(pair).ok()?;
            *byte = u8::from_str_radix(pair, 16).ok()?;
        }
        Some(Self(bytes))
    }
}

/// The addresses of the computer that this program runs on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnAddresses {
    pub ips: Vec<Ipv4Addr>,
    /// Phones do not tell them. Then the client list names the one of our address.
    pub macs: Vec<Mac>,
}

impl OwnAddresses {
    /// Asks the system. Without an answer the list is empty, and then a guard refuses.
    pub fn look_up() -> Self {
        /// What phones say instead of the real one.
        const PLACEHOLDERS: [[u8; 6]; 2] = [[0; 6], [2, 0, 0, 0, 0, 0]];
        let mut own = Self::default();
        for interface in getifaddrs::getifaddrs().into_iter().flatten() {
            match interface.address {
                getifaddrs::Address::V4(v4) if !v4.address.is_loopback() => {
                    own.ips.push(v4.address);
                }
                getifaddrs::Address::Mac(mac) if !PLACEHOLDERS.contains(&mac) => {
                    own.macs.push(Mac(mac));
                }
                _ => {}
            }
        }
        own
    }
}

/// The fresh answers that a guard needs.
#[derive(Clone, Copy, Debug)]
pub struct Home<'a> {
    /// `0x4012`
    pub clients: &'a Value,
    /// `0x400F`
    pub units: &'a Value,
    /// `0x4211`
    pub lan: &'a Value,
    /// `0x4213`
    pub dhcp: &'a Value,
    /// `0x4004`
    pub wan: &'a Value,
    /// An access point still tells the network of its time as a router.
    pub access_point: bool,
}

/// An IPv4 network with its mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Network {
    /// The address of the router in it.
    pub router: Ipv4Addr,
    pub mask: Ipv4Addr,
}

impl Network {
    fn new(router: Ipv4Addr, mask: Ipv4Addr) -> Option<Self> {
        let bits = mask.to_bits();
        let contiguous = bits.leading_ones() + bits.trailing_zeros() == 32;
        (contiguous && bits != 0 && !router.is_unspecified()).then_some(Self { router, mask })
    }

    /// The network of the home as `0x4211` tells it.
    pub fn of_lan(lan: &Value) -> Option<Self> {
        let lan = match &lan["lan_ip"] {
            inner @ Value::Object(_) => inner,
            _ => lan,
        };
        Self::new(ip(&lan["ip"])?, ip(&lan["mask"])?)
    }

    pub fn first(&self) -> Ipv4Addr {
        Ipv4Addr::from_bits(self.router.to_bits() & self.mask.to_bits())
    }

    pub fn last(&self) -> Ipv4Addr {
        Ipv4Addr::from_bits(self.router.to_bits() | !self.mask.to_bits())
    }

    /// Whether this is the address of a device: not the first and not the last one.
    pub fn holds(&self, ip: Ipv4Addr) -> bool {
        self.first() < ip && ip < self.last()
    }
}

/// An address that is written the usual way. An empty text or `0.0.0.0` is none.
pub fn ip(value: &Value) -> Option<Ipv4Addr> {
    let ip: Ipv4Addr = value.as_str()?.parse().ok()?;
    (!ip.is_unspecified()).then_some(ip)
}

#[derive(Clone, Debug, Default)]
struct Devices {
    ips: Vec<Ipv4Addr>,
    macs: Vec<Mac>,
}

impl Devices {
    fn has(&self, mac: Mac, ip: Option<Ipv4Addr>) -> bool {
        self.macs.contains(&mac) || ip.is_some_and(|ip| self.ips.contains(&ip))
    }
}

/// A device of the client list.
#[derive(Clone, Copy, Debug)]
pub struct Client {
    pub mac: Mac,
    /// Only while it is online.
    pub ip: Option<Ipv4Addr>,
}

/// Every client whose MAC can be read. `None`: there is no list.
pub fn clients(reply: &Value) -> Option<Vec<Client>> {
    let all = reply["client_list"].as_array()?;
    let client = |client: &Value| {
        let online = client["online"] == true;
        Some(Client {
            mac: Mac::parse(client["mac"].as_str()?)?,
            ip: ip(&client["ip"]).filter(|_| online),
        })
    };
    Some(all.iter().filter_map(client).collect())
}

/// The devices that are protected at this moment.
#[derive(Debug)]
pub struct Guard {
    clients: Vec<Client>,
    requester: Devices,
    host: Devices,
    units: Devices,
    router: Devices,
}

type Answer = Result<(), &'static str>;

impl Guard {
    pub fn new(from: Requester, own: &OwnAddresses, home: &Home<'_>) -> Result<Self, &'static str> {
        let clients = clients(home.clients).ok_or(text::NO_LIST)?;
        let units = units(home.units).ok_or(text::NO_LIST)?;
        // The client list knows the MAC of an address, also where the system hides it.
        let with_macs = |ips: Vec<Ipv4Addr>, mut macs: Vec<Mac>| {
            let same = |client: &&Client| client.ip.is_some_and(|ip| ips.contains(&ip));
            macs.extend(clients.iter().filter(same).map(|client| client.mac));
            Devices { ips, macs }
        };
        let host = with_macs(own.ips.clone(), own.macs.clone());
        let requester = match from {
            Requester::ThisComputer => host.clone(),
            Requester::Address(address) => match address.to_canonical() {
                address if address.is_loopback() => host.clone(),
                IpAddr::V4(ip) if host.ips.contains(&ip) => host.clone(),
                IpAddr::V4(ip) => with_macs(vec![ip], Vec::new()),
                IpAddr::V6(_) => Devices::default(),
            },
            Requester::Unknown => Devices::default(),
        };
        let is_host = requester.ips == host.ips;
        if !is_host && requester.macs.is_empty() {
            return Err(text::UNKNOWN_REQUESTER);
        }
        let network = network(home).ok_or(text::NO_GATEWAY)?;
        if !host.ips.iter().any(|ip| network.holds(*ip)) {
            return Err(text::NOT_IN_LAN);
        }
        let router = with_macs(router(home).ok_or(text::NO_GATEWAY)?, Vec::new());
        Ok(Self {
            requester,
            host,
            units,
            router,
            clients,
        })
    }

    /// The block guard, WCT-022.
    pub fn may_block(&self, mac: Mac) -> Answer {
        let ip = self.ip_of(mac);
        for (protected, text) in [
            (&self.requester, text::YOURSELF),
            (&self.host, text::HOST),
            (&self.units, text::UNIT),
            (&self.router, text::ROUTER),
        ] {
            if protected.has(mac, ip) {
                return Err(text);
            }
        }
        Ok(())
    }

    /// The reservation guard for an edit or a removal, WCT-024. `reserved` is the
    /// address that the entry holds now.
    pub fn may_change_reservation(&self, mac: Mac, reserved: Option<Ipv4Addr>) -> Answer {
        self.may_block(mac)?;
        if self.units.has(mac, reserved) {
            return Err(text::UNIT);
        }
        if self.router.has(mac, reserved) {
            return Err(text::ROUTER);
        }
        Ok(())
    }

    /// The reservation guard for a new entry, WCT-024. A device that is in use here
    /// keeps the address that it has.
    pub fn may_reserve(&self, mac: Mac, new: Ipv4Addr) -> Answer {
        if self.units.has(mac, Some(new)) {
            return Err(text::UNIT);
        }
        if self.router.has(mac, Some(new)) {
            return Err(text::ROUTER);
        }
        let in_use = [&self.requester, &self.host]
            .into_iter()
            .any(|devices| devices.has(mac, self.ip_of(mac)));
        if in_use && self.ip_of(mac) != Some(new) {
            return Err(text::OTHER_ADDRESS);
        }
        Ok(())
    }

    fn ip_of(&self, mac: Mac) -> Option<Ipv4Addr> {
        self.clients
            .iter()
            .find(|client| client.mac == mac)
            .and_then(|client| client.ip)
    }

    /// The addresses of this computer.
    pub fn host_ips(&self) -> &[Ipv4Addr] {
        &self.host.ips
    }

    pub fn unit_ips(&self) -> &[Ipv4Addr] {
        &self.units.ips
    }
}

pub fn unit_ips(reply: &Value) -> Option<Vec<Ipv4Addr>> {
    units(reply).map(|units| units.ips)
}

/// Every address of every Deco. `None` when one of them cannot be recognised.
fn units(reply: &Value) -> Option<Devices> {
    let all = reply["device_list"]
        .as_array()
        .filter(|all| !all.is_empty())?;
    let mut devices = Devices::default();
    for unit in all {
        devices.macs.push(Mac::parse(unit["mac"].as_str()?)?);
        devices.ips.extend(unit_ip(unit));
        // `bssid_2g`, `bssid_sta_5g` and so on: one for each radio.
        let radios = unit.as_object()?.iter();
        let radios = radios.filter(|(key, _)| key.starts_with("bssid"));
        devices
            .macs
            .extend(radios.filter_map(|(_, mac)| Mac::parse(mac.as_str()?)));
    }
    Some(devices)
}

fn unit_ip(unit: &Value) -> Option<Ipv4Addr> {
    ip(&unit["device_ip"]).or_else(|| ip(&unit["ip"]))
}

/// The network that the devices of this home are in.
fn network(home: &Home<'_>) -> Option<Network> {
    if !home.access_point {
        return Network::of_lan(home.lan);
    }
    let mut units = home.units["device_list"].as_array()?.iter();
    let main = unit_ip(units.find(|unit| unit["role"] == "master")?)?;
    let wan = &home.wan["wan"]["ip_info"];
    let mask = if ip(&wan["ip"]) == Some(main) {
        ip(&wan["mask"])
    } else {
        Network::of_lan(home.lan)
            .filter(|lan| lan.holds(main) || lan.router == main)
            .map(|lan| lan.mask)
    };
    Network::new(main, mask?)
}

/// The router of this home and everything behind it. `None` when the one address that
/// matters is missing.
fn router(home: &Home<'_>) -> Option<Vec<Ipv4Addr>> {
    let wan = &home.wan["wan"]["ip_info"];
    let mut all = if home.access_point {
        vec![ip(&wan["gateway"])?]
    } else {
        vec![
            Network::of_lan(home.lan)?.router,
            ip(&home.dhcp["gateway"])?,
        ]
    };
    let more = ["ip", "gateway", "dns1", "dns2"].map(|key| &wan[key]);
    let lists = ["wan_ip", "dns_server_ip"].map(|key| home.lan[key].as_array());
    let more = more
        .into_iter()
        .chain(lists.into_iter().flatten().flatten());
    all.extend(more.filter_map(ip));
    Some(all)
}

#[cfg(test)]
#[path = "guard_tests.rs"]
mod tests;
