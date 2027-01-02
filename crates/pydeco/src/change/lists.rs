//! Changes of a list: blocked devices, reserved addresses and static routes. A view is
//! the whole list, because all other entries must stay as they are (WCT-015). Whether
//! an address fits the home is for the caller to check.

use std::net::Ipv4Addr;

use serde_json::{Map, Value, json};

use super::{BASE64, Change, Engine, Kind, Made, NoChange, mac, text, typed_name, with_mac};

/// When the reply names no number (WCT-046, WCT-111).
const MOST_RESERVATIONS: usize = 64;
const MOST_ROUTES: usize = 32;
const MOST_BLOCKED: usize = 128;

/// Longest name of a route.
pub const LONGEST_ROUTE_NAME: usize = 32;

/// The entries under `key`. An object without the key is an empty list on some
/// firmware, but only where `may_be_absent` says so.
fn entries<'a>(reply: &'a Value, key: &str, may_be_absent: bool) -> Result<&'a [Value], NoChange> {
    match reply.as_object().map(|reply| reply.get(key)) {
        Some(Some(Value::Array(all))) => Ok(all),
        Some(None) if may_be_absent => Ok(&[]),
        _ => Err(NoChange::UnknownForm),
    }
}

fn room(reply: &Value, key: &str, otherwise: usize, now: usize) -> Result<(), NoChange> {
    let most = match &reply[key] {
        Value::Null => otherwise,
        most => most
            .as_u64()
            .and_then(|most| usize::try_from(most).ok())
            .ok_or(NoChange::UnknownForm)?,
    };
    if now < most {
        Ok(())
    } else {
        Err(NoChange::Full)
    }
}

/// The router may give a list in another order next time.
fn sorted(mut all: Vec<Value>) -> Value {
    all.sort_by_cached_key(Value::to_string);
    all.into()
}

fn with(view: &Value, new: Value) -> Value {
    let mut all = view.as_array().cloned().unwrap_or_default();
    all.push(new);
    sorted(all)
}

fn without(view: &Value, old: &Value) -> Value {
    let mut all = view.as_array().cloned().unwrap_or_default();
    all.retain(|entry| entry != old);
    all.into()
}

// Blocked devices

fn blocked_entry(entry: &Map<String, Value>) -> Option<Value> {
    Some(json!({
        "mac": mac(entry.get("mac")?.as_str()?)?,
        "name": entry.get("name")?.as_str()?,
        "client_type": entry.get("client_type")?.as_str()?,
    }))
}

pub(super) fn blocked(reply: &Value) -> Option<Value> {
    let all = entries(reply, "client_list", true).ok()?;
    let all = all.iter().map(|entry| blocked_entry(entry.as_object()?));
    all.collect::<Option<_>>().map(sorted)
}

// Reserved addresses

fn reserved_entry(entry: &Map<String, Value>) -> Option<Value> {
    let known = |key: &String| ["mac", "ip", "name"].contains(&key.as_str());
    let ip: Ipv4Addr = entry.get("ip")?.as_str()?.parse().ok()?;
    let mac = mac(entry.get("mac")?.as_str()?)?;
    let known = entry.keys().all(known);
    known.then(|| reserved(&mac, ip))
}

fn reserved(mac: &str, ip: Ipv4Addr) -> Value {
    json!({ "mac": mac, "ip": ip.to_string() })
}

pub(super) fn reservations(reply: &Value) -> Option<Value> {
    let all = entries(reply, "reservation_list", false).ok()?;
    let all = all.iter().map(|entry| reserved_entry(entry.as_object()?));
    all.collect::<Option<_>>().map(sorted)
}

// Static routes

/// The only form that was seen working. A BE63 answers with `network` instead of `ip`
/// and without `id`, and nobody has seen what it accepts.
const ROUTE: [&str; 7] = ["enable", "gateway", "id", "interface", "ip", "mask", "name"];

fn route_entry(entry: &Value) -> Option<Value> {
    let route = entry.as_object()?;
    let whole = route.len() == ROUTE.len() && ROUTE.iter().all(|key| route.contains_key(*key));
    let address = |key: &str| route[key].as_str()?.parse::<Ipv4Addr>().ok();
    if !whole || route["id"].as_str().is_none_or(str::is_empty) {
        return None;
    }
    Some(json!({
        "enable": route["enable"].as_bool()?,
        "gateway": address("gateway")?.to_string(),
        "interface": route["interface"].as_str()?,
        "ip": address("ip")?.to_string(),
        "mask": address("mask")?.to_string(),
        "name": route["name"].as_str()?,
    }))
}

/// Without the numbers of the entries: a route that comes back gets a new one
/// (WCT-016).
pub(super) fn routes(reply: &Value) -> Option<Value> {
    let all = entries(reply, "route_static_list", false).ok()?;
    let all: Option<Vec<_>> = all.iter().map(route_entry).collect();
    let all = all?;
    // An empty list tells nothing about the form of an entry. The known one comes with
    // the list of interfaces.
    let interfaces = reply["interface"].as_array();
    if all.is_empty() && interfaces.is_none() {
        return None;
    }
    Some(sorted(all))
}

/// A name may come back in Base64 (WCT-110).
pub(super) fn same_routes(now: &Value, expected: &Value) -> bool {
    let (Some(now), Some(expected)) = (now.as_array(), expected.as_array()) else {
        return false;
    };
    let same = |now: &Value, expected: &Value| {
        let encoded = expected["name"].as_str().map(|name| BASE64.encode(name));
        let mut other = expected.clone();
        other["name"] = encoded.into();
        now == expected || *now == other
    };
    now.len() == expected.len()
        && expected
            .iter()
            .all(|it| now.iter().any(|now| same(now, it)))
}

/// What a person types for a route. It always leads into the home network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub name: String,
    pub network: Ipv4Addr,
    pub mask: Ipv4Addr,
    pub gateway: Ipv4Addr,
}

impl Route {
    /// Everything that is clear without a reply. Each change looks again.
    pub fn check(&self) -> Result<(), NoChange> {
        typed_name(&self.name, LONGEST_ROUTE_NAME)?;
        if !is_private(self.network, self.mask)? {
            return Err(NoChange::PublicDestination);
        }
        let gateway = self.gateway;
        if gateway.is_unspecified() || gateway.is_multicast() || gateway.is_broadcast() {
            return Err(NoChange::NotAllowed);
        }
        Ok(())
    }

    fn entry(&self, on: bool) -> Value {
        json!({
            "enable": on,
            "gateway": self.gateway.to_string(),
            "interface": "lan",
            "ip": self.network.to_string(),
            "mask": self.mask.to_string(),
            "name": self.name,
        })
    }
}

/// WCT-111, WCT-113: whether the whole destination lies in a private block. An error if
/// it is no network at all.
fn is_private(network: Ipv4Addr, mask: Ipv4Addr) -> Result<bool, NoChange> {
    const PRIVATE: [(Ipv4Addr, u32); 5] = [
        (Ipv4Addr::new(10, 0, 0, 0), 8),
        (Ipv4Addr::new(172, 16, 0, 0), 12),
        (Ipv4Addr::new(192, 168, 0, 0), 16),
        (Ipv4Addr::new(100, 64, 0, 0), 10),
        (Ipv4Addr::new(169, 254, 0, 0), 16),
    ];
    let bits = mask.to_bits();
    let length = bits.leading_ones();
    let contiguous = length + bits.trailing_zeros() == 32;
    if !contiguous || length < 8 || network.to_bits() & !bits != 0 {
        return Err(NoChange::NotAllowed);
    }
    Ok(PRIVATE.iter().any(|(block, block_length)| {
        let block_mask = u32::MAX << (32 - block_length);
        length >= *block_length && network.to_bits() & block_mask == block.to_bits()
    }))
}

/// The route with this number, as the router wrote it. Only a private one that leads
/// into the home network can be changed: an undo has to be possible.
fn own_route<'a>(reply: &'a Value, id: &str) -> Result<&'a Value, NoChange> {
    let all = entries(reply, "route_static_list", false)?;
    let mut found = all.iter().filter(|route| route["id"] == id);
    let route = found.next().ok_or(NoChange::Gone)?;
    if found.next().is_some() || route_entry(route).is_none() {
        return Err(NoChange::UnknownForm);
    }
    let address = |key: &str| route[key].as_str().and_then(|ip| ip.parse().ok());
    let network = address("ip").ok_or(NoChange::UnknownForm)?;
    let mask = address("mask").ok_or(NoChange::UnknownForm)?;
    if route["interface"] != "lan" || !is_private(network, mask).unwrap_or(false) {
        return Err(NoChange::PublicDestination);
    }
    Ok(route)
}

/// No second route to the same network or with the same name.
fn is_new(route: &Route, others: &Value) -> Result<(), NoChange> {
    let encoded = BASE64.encode(&route.name);
    let taken = others.as_array().into_iter().flatten().any(|other| {
        let same_network = other["ip"] == route.network.to_string().as_str()
            && other["mask"] == route.mask.to_string().as_str();
        same_network || other["name"] == route.name.as_str() || other["name"] == encoded.as_str()
    });
    if taken { Err(NoChange::Taken) } else { Ok(()) }
}

impl Change {
    /// `0x4017`. The name and the type are copied from `clients`, a fresh answer to
    /// `0x4012`; `list` is one to `0x4018`. Whom it must not hit is for the caller to
    /// check.
    pub fn client_block(clients: &Value, list: &Value, target: &str) -> Made {
        let before = blocked(list).ok_or(NoChange::UnknownForm)?;
        let client = with_mac(entries(clients, "client_list", false)?, target)?;
        let all = entries(list, "client_list", true)?;
        if with_mac(all, target) != Err(NoChange::Gone) {
            return Err(NoChange::Nothing);
        }
        room(list, "max_count", MOST_BLOCKED, all.len())?;
        let entry = json!({
            "mac": text(client, "mac")?,
            "name": text(client, "name")?,
            "client_type": text(client, "client_type")?,
        });
        let new = entry.as_object().and_then(blocked_entry);
        let wanted = with(&before, new.ok_or(NoChange::UnknownForm)?);
        let params = json!({ "client_list": [entry] });
        Ok(Self::list(Kind::ClientBlock, params, before, wanted))
    }

    /// `0x4019`. `list` is a fresh answer to `0x4018`.
    pub fn client_unblock(list: &Value, target: &str) -> Made {
        let before = blocked(list).ok_or(NoChange::UnknownForm)?;
        let entry = with_mac(entries(list, "client_list", true)?, target)?;
        let old = blocked_entry(entry).ok_or(NoChange::UnknownForm)?;
        let params = json!({ "client_list": [text(entry, "mac")?] });
        let wanted = without(&before, &old);
        Ok(Self::list(Kind::ClientUnblock, params, before, wanted))
    }

    /// `0x40C1`. `list` is a fresh answer to `0x40C0`, also in the next two. `target`
    /// is the MAC as the router wrote it (WCT-018).
    pub fn reservation_add(list: &Value, target: &str, ip: Ipv4Addr) -> Made {
        let before = reservations(list).ok_or(NoChange::UnknownForm)?;
        let all = entries(list, "reservation_list", false)?;
        let key = mac(target).ok_or(NoChange::NotAllowed)?;
        if with_mac(all, target) != Err(NoChange::Gone) {
            return Err(NoChange::Nothing);
        }
        room(
            list,
            "reservation_list_max_count",
            MOST_RESERVATIONS,
            all.len(),
        )?;
        let entry = json!({ "mac": target, "ip": ip.to_string() });
        let params = json!({ "reservation_list": [entry] });
        let wanted = with(&before, reserved(&key, ip));
        Ok(Self::list(Kind::ReservationAdd, params, before, wanted))
    }

    /// `0x40C2`: another address for the same device. The body is no list.
    pub fn reservation_edit(list: &Value, target: &str, old: Ipv4Addr, new: Ipv4Addr) -> Made {
        let before = reservations(list).ok_or(NoChange::UnknownForm)?;
        let entry = with_mac(entries(list, "reservation_list", false)?, target)?;
        let was = reserved_entry(entry).ok_or(NoChange::UnknownForm)?;
        if was["ip"] != old.to_string().as_str() {
            return Err(NoChange::Gone);
        }
        if old == new {
            return Err(NoChange::Nothing);
        }
        let mac_now = text(entry, "mac")?;
        let params = json!({
            "original_mac": mac_now,
            "original_ip": text(entry, "ip")?,
            "mac": mac_now,
            "ip": new.to_string(),
        });
        let key = mac(target).ok_or(NoChange::NotAllowed)?;
        let wanted = with(&without(&before, &was), reserved(&key, new));
        Ok(Self::list(Kind::ReservationEdit, params, before, wanted))
    }

    /// `0x40C3`.
    pub fn reservation_remove(list: &Value, target: &str) -> Made {
        let before = reservations(list).ok_or(NoChange::UnknownForm)?;
        let entry = with_mac(entries(list, "reservation_list", false)?, target)?;
        let was = reserved_entry(entry).ok_or(NoChange::UnknownForm)?;
        let params = json!({ "reservation_list": [text(entry, "mac")?] });
        let wanted = without(&before, &was);
        Ok(Self::list(Kind::ReservationRemove, params, before, wanted))
    }

    /// `0x4299`. `list` is a fresh answer to `0x4294`, also in the next two.
    pub fn route_add(list: &Value, route: &Route) -> Made {
        route.check()?;
        let before = routes(list).ok_or(NoChange::UnknownForm)?;
        let interfaces = list["interface"].as_array();
        if interfaces.is_some_and(|all| !all.iter().any(|it| it == "lan")) {
            return Err(NoChange::UnknownForm);
        }
        is_new(route, &before)?;
        let now = entries(list, "route_static_list", false)?.len();
        room(list, "max_count", MOST_ROUTES, now)?;
        let params = route.entry(true);
        let wanted = with(&before, params.clone());
        Ok(Self::list(Kind::RouteAdd, params, before, wanted))
    }

    /// `0x4297`: the whole route as read, with the new values.
    pub fn route_edit(list: &Value, id: &str, route: &Route, on: bool) -> Made {
        route.check()?;
        let before = routes(list).ok_or(NoChange::UnknownForm)?;
        let now = own_route(list, id)?;
        let was = route_entry(now).ok_or(NoChange::UnknownForm)?;
        let others = without(&before, &was);
        is_new(route, &others)?;
        let mut params = now.clone();
        for (key, value) in route.entry(on).as_object().into_iter().flatten() {
            params[key] = value.clone();
        }
        // A name that the router keeps in Base64 stays in Base64.
        let encoded = BASE64.encode(&route.name);
        if now["name"] == encoded.as_str() {
            params["name"] = encoded.into();
        }
        let will = route_entry(&params).ok_or(NoChange::UnknownForm)?;
        if will == was {
            return Err(NoChange::Nothing);
        }
        let wanted = with(&others, will);
        Ok(Self::list(Kind::RouteEdit, params, before, wanted))
    }

    /// `0x4296`.
    pub fn route_remove(list: &Value, id: &str) -> Made {
        let before = routes(list).ok_or(NoChange::UnknownForm)?;
        let was = route_entry(own_route(list, id)?).ok_or(NoChange::UnknownForm)?;
        let params = json!({ "route_static_id_list": [id] });
        let wanted = without(&before, &was);
        Ok(Self::list(Kind::RouteRemove, params, before, wanted))
    }

    const fn list(kind: Kind, params: Value, before: Value, wanted: Value) -> Self {
        Self::new(kind, String::new(), params, before, wanted)
    }
}
