//! Changes that make Wi-Fi drop for a moment: the guest network (`0x4008`), the
//! multi-link network (`0x43B1`) and ECO mode (`0x43C1`). None of them ever names the
//! main network, the one for smart devices, the radios or the link between the Decos.

use serde_json::{Map, Value, json};

use super::{Change, Kind, Made, NoChange, RawReply, text};

/// Seconds that the guest network may stay on (WCT-054). -1 is without an end.
pub const GUEST_TIMES: [i64; 4] = [3600, 14400, 86400, -1];
/// The guest speed limits in Kbps, with 1000 for 1 Mbps.
pub const GUEST_RATES: std::ops::RangeInclusive<i64> = 1000..=1_000_000;
/// A direction without a limit.
const NOT_SET: i64 = -1;

/// The speed limits of the guest network, in Kbps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuestLimit {
    pub on: bool,
    pub down: i64,
    pub up: i64,
}

type Guest = Map<String, Value>;

/// Every guest network that the reply has, by band.
fn guests(wifi: &Value) -> Result<Vec<(&String, &Guest)>, NoChange> {
    let bands = wifi.as_object().ok_or(NoChange::UnknownForm)?;
    let mut all = Vec::new();
    for (band, parts) in bands.iter().filter(|(band, _)| band.starts_with("band")) {
        match parts.get("guest") {
            // An empty table of the router's language arrives as a list.
            None => {}
            Some(Value::Array(none)) if none.is_empty() => {}
            Some(Value::Object(guest)) => all.push((band, guest)),
            Some(_) => return Err(NoChange::UnknownForm),
        }
    }
    Ok(all)
}

/// The guest networks that change together (WCT-056a). One that is separate is
/// configured on its own, and may not have a password.
fn eligible(wifi: &Value) -> Result<Vec<(&String, &Guest)>, NoChange> {
    let mut together = Vec::new();
    for (band, guest) in guests(wifi)? {
        match guest.get("is_separate") {
            Some(Value::Bool(true)) => {}
            Some(Value::Bool(false)) => together.push((band, guest)),
            Some(_) => return Err(NoChange::UnknownForm),
            // Nobody has seen yet whether it belongs to the others (Q-54).
            None if band.starts_with("band6") => return Err(NoChange::SixGhz),
            None => together.push((band, guest)),
        }
    }
    if together.is_empty() {
        return Err(NoChange::UnknownForm);
    }
    Ok(together)
}

fn flag(guest: &Guest, key: &str) -> Result<bool, NoChange> {
    let value = guest.get(key).and_then(Value::as_bool);
    value.ok_or(NoChange::UnknownForm)
}

/// A number, or the same number as text (WSF-082).
fn number(value: &Value) -> Option<i64> {
    match value {
        Value::String(text) => text.parse().ok(),
        value => value.as_i64(),
    }
}

fn limit(guest: &Guest) -> Option<GuestLimit> {
    let limit = guest.get("bandwidth_limit")?;
    Some(GuestLimit {
        on: match &limit["enable"] {
            Value::String(text) => text.parse().ok()?,
            value => value.as_bool()?,
        },
        down: number(&limit["downstream_bandwidth"])?,
        up: number(&limit["upstream_bandwidth"])?,
    })
}

/// In the form that the router gets it: no text (WCT-056a, guest speed limit).
fn limit_value(limit: GuestLimit) -> Value {
    json!({
        "enable": limit.on,
        "downstream_bandwidth": limit.down,
        "upstream_bandwidth": limit.up,
    })
}

/// The one value that a change is about, for every guest network. Those that it skips
/// are in it too, because they must stay as they are.
pub(super) fn guest_view(kind: Kind, wifi: &Value) -> Option<Value> {
    let mut view = Map::new();
    for (band, guest) in guests(wifi).ok()? {
        let value = match kind {
            Kind::GuestPower => guest.get("enable")?.clone(),
            Kind::GuestTime => guest.get("access_duration").and_then(number).into(),
            Kind::GuestIsolation => guest.get("host_isolation").cloned().into(),
            _ => limit(guest).map(limit_value).into(),
        };
        view.insert(band.clone(), value);
    }
    Some(view.into())
}

/// What the page shows about the guest network. Every part is `None` when the networks
/// that change together do not agree, or do not tell it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuestValues {
    /// Whether any of them is on.
    pub on: bool,
    pub time: Option<i64>,
    pub isolated: Option<bool>,
    pub limit: Option<GuestLimit>,
}

fn agreed<T: PartialEq>(mut all: impl Iterator<Item = Option<T>>) -> Option<T> {
    let first = all.next()??;
    all.all(|it| it.as_ref() == Some(&first)).then_some(first)
}

impl GuestValues {
    /// # Errors
    ///
    /// Why no guest network can be changed.
    pub fn of(wifi: &Value) -> Result<Self, NoChange> {
        let all = eligible(wifi)?;
        let each = || all.iter().map(|(_, guest)| *guest);
        let on: Vec<bool> = each()
            .map(|guest| flag(guest, "enable"))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            on: on.contains(&true),
            time: agreed(each().map(|guest| guest.get("access_duration").and_then(number))),
            isolated: agreed(each().map(|guest| guest.get("host_isolation")?.as_bool())),
            limit: agreed(each().map(limit)),
        })
    }
}

/// Whether the main network is on, by band. No change may alter it (WSF-084).
pub fn main_wifi(wifi: &Value) -> Option<Value> {
    let bands = wifi.as_object()?.iter();
    let hosts = bands.filter(|(band, _)| band.starts_with("band"));
    let hosts: Map<String, Value> = hosts
        .filter_map(|(band, parts)| Some((band.clone(), parts.get("host")?.get("enable")?.clone())))
        .collect();
    let known = !hosts.is_empty() && hosts.values().all(Value::is_boolean);
    known.then(|| hosts.into())
}

/// The networks of a multi-link reply, without what is only for the router.
pub(super) fn mlo_view(reply: &Value) -> Option<Value> {
    let mut mlo = reply["mlo"].as_object()?.clone();
    mlo.remove("band_list");
    let mut bands = names(mlo.get("band")?)?;
    bands.sort_unstable();
    mlo.insert("band".into(), bands.into());
    Some(mlo.into())
}

fn names(list: &Value) -> Option<Vec<&str>> {
    list.as_array()?.iter().map(Value::as_str).collect()
}

/// The bands that the multi-link network can use, in the order of the router. Without
/// a list only those that it uses now.
pub fn mlo_choices(reply: &Value) -> Option<Vec<&str>> {
    let mlo = reply.get("mlo")?;
    names(mlo.get("band_list").or_else(|| mlo.get("band"))?)
}

const ECO: [&str; 4] = ["enable", "has_set_eco_mode", "power_mode", "duration"];
const POWER: [&str; 4] = ["type", "schedule_mode", "time_begin", "time_end"];

/// Without the counters, which move by themselves (WCT-057).
pub(super) fn eco_view(reply: &Value) -> Option<Value> {
    let eco = reply.as_object()?;
    Some(json!({ "enable": eco.get("enable")?, "power_mode": eco.get("power_mode")? }))
}

fn has_only(object: Option<&Map<String, Value>>, keys: &[&str]) -> bool {
    object.is_some_and(|object| {
        object.len() == keys.len() && keys.iter().all(|key| object.contains_key(*key))
    })
}

impl Change {
    /// The guest network on or off, on every band where it is one network.
    pub fn guest_power(wifi: &Value, on: bool) -> Made {
        let all = eligible(wifi)?;
        let mut now = Vec::new();
        for (_, guest) in &all {
            now.push(flag(guest, "enable")?);
            if on {
                text(guest, "ssid").map_err(|_| NoChange::NoName)?;
            }
        }
        if now.iter().all(|it| *it == on) {
            return Err(NoChange::Nothing);
        }
        Self::guest(Kind::GuestPower, wifi, |_| {
            (json!({ "enable": on }), on.into())
        })
    }

    /// How long the guest network stays on once it is switched on, in seconds.
    pub fn guest_time(wifi: &Value, seconds: i64) -> Made {
        if !GUEST_TIMES.contains(&seconds) {
            return Err(NoChange::NotAllowed);
        }
        let all = eligible(wifi)?;
        let now = all
            .iter()
            .map(|(_, guest)| guest.get("access_duration").and_then(number));
        let now: Option<Vec<i64>> = now.collect();
        let now = now.ok_or(NoChange::UnknownForm)?;
        if now.iter().all(|it| *it == seconds) {
            return Err(NoChange::Nothing);
        }
        Self::guest(Kind::GuestTime, wifi, |_| {
            (json!({ "access_duration": seconds }), seconds.into())
        })
    }

    /// Whether guests are kept away from the devices at home. Only while the guest
    /// network is off.
    pub fn guest_isolation(wifi: &Value, on: bool) -> Made {
        let all = eligible(wifi)?;
        let mut now = Vec::new();
        for (_, guest) in &all {
            if flag(guest, "enable")? {
                return Err(NoChange::GuestOn);
            }
            now.push(flag(guest, "host_isolation")?);
        }
        if now.iter().all(|it| *it == on) {
            return Err(NoChange::Nothing);
        }
        Self::guest(Kind::GuestIsolation, wifi, |_| {
            (json!({ "host_isolation": on }), on.into())
        })
    }

    /// The speed limits for guests. Only while the guest network is off. The router
    /// wants its name and password back with them, so this takes the raw reply.
    pub fn guest_limit(wifi: &RawReply, new: GuestLimit) -> Made {
        let fine = |rate: i64| GUEST_RATES.contains(&rate) || (!new.on && rate == NOT_SET);
        if !fine(new.down) || !fine(new.up) {
            return Err(NoChange::NotAllowed);
        }
        let raw = &wifi.0;
        let all = eligible(raw)?;
        let mut same = true;
        for (_, guest) in &all {
            if flag(guest, "enable")? {
                return Err(NoChange::GuestOn);
            }
            same &= limit(guest).ok_or(NoChange::UnknownForm)? == new;
            text(guest, "ssid")?;
            text(guest, "encryption_mode")?;
            // Empty for an open network.
            let password = guest.get("password").and_then(Value::as_str);
            password.ok_or(NoChange::UnknownForm)?;
        }
        if same {
            return Err(NoChange::Nothing);
        }
        Self::guest(Kind::GuestLimit, raw, |guest| {
            let repeated = ["ssid", "password", "enable", "encryption_mode", "vlan_id"];
            let repeated = repeated
                .iter()
                .filter_map(|key| Some(((*key).to_owned(), guest.get(*key)?.clone())));
            let mut body: Map<String, Value> = repeated.collect();
            body.insert("bandwidth_limit".into(), limit_value(new));
            (body.into(), limit_value(new))
        })
    }

    /// `make` gives the new part of one guest network, and the value that a read shows
    /// then.
    fn guest(kind: Kind, wifi: &Value, make: impl Fn(&Guest) -> (Value, Value)) -> Made {
        let before = guest_view(kind, wifi).ok_or(NoChange::UnknownForm)?;
        let mut wanted = before.clone();
        let mut params = Map::new();
        for (band, guest) in eligible(wifi)? {
            let (part, value) = make(guest);
            params.insert(band.clone(), json!({ "guest": part }));
            wanted[band] = value;
        }
        Ok(Self::new(
            kind,
            String::new(),
            params.into(),
            before,
            wanted,
        ))
    }

    /// The multi-link network. The router switches it off when one of its own keys is
    /// missing, so the whole object goes back, with its password (WCT-056b).
    pub fn mlo(reply: &RawReply, on: bool, bands: &[String]) -> Made {
        let before = mlo_view(&reply.without_secrets()).ok_or(NoChange::UnknownForm)?;
        let raw = reply.0["mlo"].as_object().ok_or(NoChange::UnknownForm)?;
        flag(raw, "enable")?;
        // Empty for an open network. Nobody has seen a reply without it, and a body that
        // lacks a key of the router switches the network off.
        let password = raw.get("password").and_then(Value::as_str);
        password.ok_or(NoChange::UnknownForm)?;
        let choices = mlo_choices(&reply.0).ok_or(NoChange::UnknownForm)?;
        let chosen = choices
            .iter()
            .filter(|band| bands.iter().any(|it| it == *band));
        let chosen: Vec<&str> = chosen.copied().collect();
        // One band is no multi-link, unless the router has no second one for it.
        let enough = if on { choices.len().min(2) } else { 1 };
        if chosen.len() != bands.len() || chosen.len() < enough.max(1) {
            return Err(NoChange::NotAllowed);
        }
        if on {
            text(raw, "ssid").map_err(|_| NoChange::NoName)?;
        }
        let mut mlo = raw.clone();
        mlo.remove("band_list");
        mlo.insert("enable".into(), on.into());
        mlo.insert("band".into(), chosen.clone().into());
        let mut wanted = before.clone();
        wanted["enable"] = on.into();
        let mut sorted = chosen;
        sorted.sort_unstable();
        wanted["band"] = sorted.into();
        if wanted == before {
            return Err(NoChange::Nothing);
        }
        let params = json!({ "mlo": mlo });
        Ok(Self::new(Kind::Mlo, String::new(), params, before, wanted))
    }

    /// ECO mode off, or on for the whole day. Nobody has tried it with hours.
    pub fn eco_mode(reply: &Value, on: bool) -> Made {
        let power = &reply["power_mode"];
        let minute = |key: &str| power[key].as_u64().filter(|minute| *minute < 24 * 60);
        let known = has_only(reply.as_object(), &ECO)
            && has_only(power.as_object(), &POWER)
            && power["type"].is_string()
            && power["schedule_mode"].is_string()
            && reply["has_set_eco_mode"].is_boolean()
            && reply["duration"].is_object();
        let now = reply["enable"].as_bool();
        let (true, Some(now), Some(begin), Some(end)) =
            (known, now, minute("time_begin"), minute("time_end"))
        else {
            return Err(NoChange::UnknownForm);
        };
        if begin == end {
            return Err(NoChange::UnknownForm);
        }
        if now == on {
            return Err(NoChange::Nothing);
        }
        let mut params = reply.clone();
        params["enable"] = on.into();
        params["has_set_eco_mode"] = true.into();
        if on {
            params["power_mode"]["type"] = "low_power".into();
            params["power_mode"]["schedule_mode"] = "all_day".into();
        }
        let wanted = json!({ "enable": on, "power_mode": params["power_mode"] });
        let before = json!({ "enable": now, "power_mode": power });
        Ok(Self::new(
            Kind::EcoMode,
            String::new(),
            params,
            before,
            wanted,
        ))
    }
}
