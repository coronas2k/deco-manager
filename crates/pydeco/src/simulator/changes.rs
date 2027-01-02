//! What each change does to the replies of the simulated router, as
//! `docs/specifications/protocol/09-write-catalogue.md` describes it, with the traps
//! that were seen on real units. Kept apart from `change.rs`, so that a mistake there
//! does not repeat itself here.

use std::collections::HashMap;

use serde_json::{Map, Value, json};

use crate::{Change, Read};

type Replies = HashMap<Read, Value>;

/// Wrong envelope, wrong type or a missing key (WCT-004).
const BAD: i64 = 1;
/// The bandwidth for QoS is not set.
const NO_BANDWIDTH: i64 = -3501;

/// The word that goes with a number. `None`: this is no change the router knows.
pub(super) fn word(opcode: u16) -> Option<&'static str> {
    Some(match opcode {
        0x4003 | 0x4008 | 0x4013 | 0x401B | 0x4209 | 0x421A | 0x421C | 0x421E | 0x4223 | 0x424B
        | 0x4303 | 0x4379 | 0x43B1 | 0x43C1 => "set",
        0x40C1 | 0x4299 => "add",
        0x40C2 | 0x4297 => "edit",
        0x40C3 | 0x4296 => "remove",
        0x4017 => "block",
        0x4019 => "unblock",
        _ => return None,
    })
}

/// For tests without sockets: does to `replies` what the router would do.
///
/// # Errors
///
/// The router's error code. Then nothing has changed.
pub fn apply(change: &Change, replies: &mut Replies) -> Result<(), i64> {
    let body = serde_json::from_str(&change.body()).map_err(|_| BAD)?;
    run(change.opcode(), &body, replies)
}

pub(super) fn run(opcode: u16, body: &Value, replies: &mut Replies) -> Result<(), i64> {
    let params = &body["params"];
    if body["operation"].as_str() != word(opcode) || !params.is_object() {
        return Err(BAD);
    }
    let switch = match opcode {
        0x401B => Read::LedSchedule,
        0x4209 => Read::FastRoaming,
        0x421C => Read::Beamforming,
        0x421E => Read::SipAlg,
        0x4223 => Read::MonthlyReportSwitch,
        0x424B => Read::Upnp,
        0x4303 => Read::ClientIsolation,
        _ => return other(opcode, params, replies).ok_or(BAD)?,
    };
    // It takes over exactly what the body says.
    replies.insert(switch, params.clone());
    Ok(())
}

/// `None` is a body that the router cannot use.
fn other(opcode: u16, params: &Value, replies: &mut Replies) -> Option<Result<(), i64>> {
    match opcode {
        0x4003 => {
            let id = &params["device_id"];
            let units = list(replies, Read::DeviceList, "device_list")?;
            let unit = units.iter_mut().find(|unit| unit["device_id"] == *id)?;
            unit["nickname"] = params["nickname"].clone();
        }
        0x4008 => wifi(params, replies)?,
        0x4013 => return client(params, replies),
        0x4017 => {
            let new = one(&params["client_list"])?;
            let mac = new["mac"].as_str()?.to_owned();
            new["name"].as_str().and(new["client_type"].as_str())?;
            list(replies, Read::BlockedList, "client_list")?.push(new.clone());
            for client in list(replies, Read::ClientList, "client_list")? {
                if client["mac"] == *mac {
                    client["online"] = false.into();
                    client["ip"] = "".into();
                }
            }
        }
        0x4019 => remove(
            list(replies, Read::BlockedList, "client_list")?,
            "mac",
            one(&params["client_list"])?,
        )?,
        0x40C1 => {
            let new = one(&params["reservation_list"])?.clone();
            list(replies, Read::Reservations, "reservation_list")?.push(new);
        }
        0x40C2 => {
            let all = list(replies, Read::Reservations, "reservation_list")?;
            let entry = all.iter_mut().find(|entry| {
                entry["mac"] == params["original_mac"] && entry["ip"] == params["original_ip"]
            })?;
            entry["mac"] = params["mac"].clone();
            entry["ip"] = params["ip"].clone();
        }
        0x40C3 => remove(
            list(replies, Read::Reservations, "reservation_list")?,
            "mac",
            one(&params["reservation_list"])?,
        )?,
        0x421A => merge(replies.get_mut(&Read::QosBandwidth)?, params),
        0x4296 => remove(
            list(replies, Read::StaticRoutes, "route_static_list")?,
            "id",
            one(&params["route_static_id_list"])?,
        )?,
        0x4297 => {
            let all = list(replies, Read::StaticRoutes, "route_static_list")?;
            let route = all.iter_mut().find(|route| route["id"] == params["id"])?;
            *route = params.clone();
        }
        0x4299 => {
            let all = list(replies, Read::StaticRoutes, "route_static_list")?;
            let ids = all.iter().filter_map(|it| it["id"].as_str()?.parse().ok());
            let mut new = params.clone();
            new["id"] = (ids.max().unwrap_or(0_u32) + 1).to_string().into();
            all.push(new);
        }
        0x4379 if params["enable"] == false => {
            replies.insert(Read::DpiQos, json!({ "enable": false }));
            // It switches the limits off too (WCT-132a).
            replies.get_mut(&Read::QosBandwidth)?["enable"] = false.into();
        }
        0x4379 => {
            let modes = params["dpi_qos_mode_info"].as_array()?;
            replies.get_mut(&Read::DpiQos)?["dpi_qos_mode_info"] = modes.clone().into();
        }
        0x43B1 => mlo(&params["mlo"], replies)?,
        0x43C1 => {
            let eco = replies.get_mut(&Read::EcoMode)?;
            merge(eco, params);
            // Counters that move by themselves.
            let counter = &mut eco["duration"]["eco_mode_duration"];
            *counter = (counter.as_i64().unwrap_or(0) + 1).into();
        }
        _ => return None,
    }
    Some(Ok(()))
}

/// Only the keys of the body change, in each band that it names.
fn wifi(params: &Value, replies: &mut Replies) -> Option<()> {
    let wifi = replies.get_mut(&Read::WifiBandsInfo)?;
    for (band, parts) in params.as_object()? {
        for (part, keys) in parts.as_object()? {
            merge(wifi.get_mut(band)?.get_mut(part)?, keys);
        }
    }
    Some(())
}

fn client(params: &Value, replies: &mut Replies) -> Option<Result<(), i64>> {
    let new = one(&params["client_list"])?.as_object()?;
    let isolates = replies.get(&Read::ClientIsolation)?["enable"] == true;
    let has_bandwidth = replies.get(&Read::QosBandwidth)?["has_set_bandwidth"] == true;
    let all = list(replies, Read::ClientList, "client_list")?;
    let client = all.iter_mut().find(|it| it["mac"] == new["mac"])?;
    let was_first = client["enable_priority"] == true;
    if new.get("enable_priority") == Some(&true.into()) && !was_first && !has_bandwidth {
        return Some(Err(NO_BANDWIDTH));
    }
    let mut new = new.clone();
    // The shape for the preferred Deco is the whole entry, without this flag.
    let whole = new.contains_key("link_priority");
    let by_user = match new.remove("user_set_name_type") {
        Some(by_user) => by_user == true,
        None if whole => false,
        None => return None,
    };
    if !by_user {
        new.remove("name");
    }
    // Accepted without effect (WCT-034).
    if !isolates {
        new.remove("enable_isolation");
    }
    // "Off" reads back as 0 (WCT-036).
    if new.get("enable_priority") == Some(&false.into()) {
        new.insert("remain_time".into(), 0.into());
    }
    merge(client, &Value::Object(new));
    Some(Ok(()))
}

/// An object that is not complete is accepted, and switches the network off (WCT-056b).
fn mlo(new: &Value, replies: &mut Replies) -> Option<()> {
    let old = replies.get_mut(&Read::Mlo)?["mlo"].as_object_mut()?;
    let new = new.as_object()?;
    let complete = old
        .keys()
        .all(|key| key == "band_list" || new.contains_key(key));
    if complete {
        old.extend(new.clone());
    } else {
        old.insert("enable".into(), false.into());
        old.insert("band".into(), json!([]));
    }
    Some(())
}

fn list<'a>(replies: &'a mut Replies, read: Read, key: &str) -> Option<&'a mut Vec<Value>> {
    replies.get_mut(&read)?.get_mut(key)?.as_array_mut()
}

fn one(list: &Value) -> Option<&Value> {
    match &**list.as_array()? {
        [one] => Some(one),
        _ => None,
    }
}

fn remove(all: &mut Vec<Value>, key: &str, value: &Value) -> Option<()> {
    let index = all.iter().position(|entry| entry[key] == *value)?;
    all.remove(index);
    Some(())
}

fn merge(old: &mut Value, new: &Value) {
    match (old, new) {
        (Value::Object(old), Value::Object(new)) => {
            for (key, value) in new {
                merge(old.entry(key).or_insert(Value::Object(Map::new())), value);
            }
        }
        (old, new) => *old = new.clone(),
    }
}
