//! Changes of one device, `0x4013`. The router takes exactly one device and one of the
//! shapes of WCT-032. `clients` is always a fresh answer to `0x4012`.

use serde_json::{Map, Value, json};

use super::{BASE64, Change, Engine, Kind, Made, NoChange, text, typed_name, with_mac};

/// Longest name of a device, in bytes, before it is encoded (WCT-017).
pub const LONGEST_NAME: usize = 64;

/// When the reply names no number (WCT-036).
const MOST_PRIORITIES: u64 = 16;

/// What a change of something else must leave alone (WCT-038).
const KEPT: [&str; 9] = [
    "name",
    "client_type",
    "enable_priority",
    "enable_isolation",
    "client_mesh",
    "link_priority",
    "space_id",
    "owner_id",
    "interface",
];
/// The Deco tells these only while the device is online.
const SOMETIMES: [&str; 2] = ["client_mesh", "link_priority"];

fn list(clients: &Value) -> Result<&[Value], NoChange> {
    let all = clients["client_list"].as_array();
    all.map(Vec::as_slice).ok_or(NoChange::UnknownForm)
}

fn find<'a>(clients: &'a Value, mac: &str) -> Result<&'a Map<String, Value>, NoChange> {
    with_mac(list(clients)?, mac)
}

pub(super) fn view(clients: &Value, mac: &str) -> Option<Value> {
    Some(view_of(find(clients, mac).ok()?))
}

fn view_of(client: &Map<String, Value>) -> Value {
    let kept = KEPT
        .iter()
        .filter_map(|key| Some(((*key).to_owned(), client.get(*key)?.clone())));
    let mut view: Map<String, Value> = kept.collect();
    if let Some(place) = view.get_mut("link_priority")
        && let Some(known) = link_of(place)
    {
        *place = known;
    }
    if let Some(left) = client.get("remain_time") {
        view.insert("priority_time".into(), priority_time(left).into());
    }
    view.into()
}

/// The time counts down, so the seconds are never compared (WCT-036).
fn priority_time(left: &Value) -> &'static str {
    match left.as_i64() {
        Some(-1 | 0) => "none",
        Some(1..=3600) => "within the hour",
        _ => "longer",
    }
}

pub(super) fn same(kind: Kind, now: &Value, expected: &Value) -> bool {
    let (Some(now), Some(expected)) = (now.as_object(), expected.as_object()) else {
        return false;
    };
    let about = match kind {
        Kind::ClientMesh => "client_mesh",
        Kind::ClientLink => "link_priority",
        _ => "",
    };
    expected.iter().all(|(key, value)| match now.get(key) {
        Some(now) => now == value,
        None => *key != about && SOMETIMES.contains(&key.as_str()),
    })
}

/// Without what says nothing: the band and the Deco of a choice that is automatic.
/// `None`: the form is not known.
fn link_of(place: &Value) -> Option<Value> {
    let automatic = |key: &str| place[key].as_bool();
    let (band_auto, device_auto) = (automatic("band_auto")?, automatic("device_auto")?);
    let mut link = json!({ "band_auto": band_auto, "device_auto": device_auto });
    if !band_auto {
        link["band"] = place.get("band")?.clone();
    }
    if !device_auto {
        link["device_id"] = place.get("device_id")?.clone();
    }
    Some(link)
}

/// Whether the device may only use one Deco or band. `None`: the Deco did not tell it.
pub fn pinned(clients: &Value, mac: &str) -> Option<bool> {
    let place = link_of(find(clients, mac).ok()?.get("link_priority")?)?;
    Some(place["band_auto"] == false || place["device_auto"] == false)
}

/// The Deco and the band that the device uses at this moment. Only this pin was tried
/// (WCT-035).
fn place_now(client: &Map<String, Value>, units: &Value, wifi: &Value) -> Result<Value, NoChange> {
    let link = client.get("linked_device_info").ok_or(NoChange::NoPlace)?;
    let wireless = client.get("wire_type") == Some(&"wireless".into());
    let bands = link["connection_type"].as_array();
    let (true, Some([band])) = (wireless, bands.map(Vec::as_slice)) else {
        return Err(NoChange::NoPlace);
    };
    let band = band
        .as_str()
        .filter(|band| ["band2_4", "band5"].contains(band));
    let (Some(band), Some(id)) = (band, link["device_id"].as_str()) else {
        return Err(NoChange::NoPlace);
    };
    let units = units["device_list"]
        .as_array()
        .ok_or(NoChange::UnknownForm)?;
    let connected = units.iter().any(|unit| {
        // One of the two alone can be wrong while a Deco restarts (RD-020).
        unit["device_id"] == id
            && unit["group_status"] == "connected"
            && unit["inet_status"] == "online"
    });
    // The client list says "band5" for both halves of 5 GHz.
    let on = wifi.as_object().is_some_and(|bands| {
        let mut same = bands.iter().filter(|(name, _)| name.starts_with(band));
        same.any(|(_, parts)| parts["host"]["enable"] == true)
    });
    if !connected || !on {
        return Err(NoChange::NoPlace);
    }
    Ok(json!({
        "band_auto": false,
        "device_auto": false,
        "band": [band],
        "device_id": id,
    }))
}

/// The fields that every shape repeats, if the device has no priority (WCT-037).
fn without_priority(client: &Map<String, Value>) -> Result<(), NoChange> {
    let on = client.get("enable_priority").and_then(Value::as_bool);
    let left = client.get("remain_time").and_then(Value::as_i64);
    match (on, left) {
        (Some(false), Some(left)) if left <= 0 => Ok(()),
        (Some(_), Some(_)) => Err(NoChange::HasPriority),
        _ => Err(NoChange::UnknownForm),
    }
}

impl Change {
    pub fn client_name(clients: &Value, mac: &str, name: &str) -> Made {
        let client = find(clients, mac)?;
        without_priority(client)?;
        let old = text(client, "name")?;
        let new = BASE64.encode(typed_name(name, LONGEST_NAME)?);
        if old == new {
            return Err(NoChange::Nothing);
        }
        // Without the flag the name is accepted and ignored (WCT-033).
        let params = json!({
            "mac": text(client, "mac")?,
            "name": new,
            "user_set_name_type": true,
            "client_type": text(client, "client_type")?,
            "enable_priority": false,
            "remain_time": client["remain_time"],
            "space_id": repeated(client, "space_id")?,
        });
        Ok(Self::client(Kind::ClientName, client, params, |wanted| {
            wanted["name"] = new.into();
        }))
    }

    /// Whether the Decos may move the device to another one.
    pub fn client_mesh(clients: &Value, mac: &str, on: bool) -> Made {
        let client = find(clients, mac)?;
        if client.get("online") != Some(&true.into()) {
            return Err(NoChange::Offline);
        }
        without_priority(client)?;
        let now = client.get("client_mesh").and_then(Value::as_bool);
        if now.ok_or(NoChange::UnknownForm)? == on {
            return Err(NoChange::Nothing);
        }
        let params = json!({
            "client_mesh": on,
            "client_type": text(client, "client_type")?,
            "enable_priority": false,
            "mac": text(client, "mac")?,
            "name": text(client, "name")?,
            "owner_id": repeated(client, "owner_id")?,
            "remain_time": client["remain_time"],
            "space_id": repeated(client, "space_id")?,
            "user_set_name_type": false,
        });
        Ok(Self::client(Kind::ClientMesh, client, params, |wanted| {
            wanted["client_mesh"] = on.into();
        }))
    }

    /// Whether the device is kept away from the others at home. `network` is a fresh
    /// answer to `0x4302`. Whom it must not hit is for the caller to check.
    pub fn client_isolated(clients: &Value, network: &Value, mac: &str, on: bool) -> Made {
        let client = find(clients, mac)?;
        // Without the switch of the network the flag has no effect (WCT-034).
        if !network["enable"].as_bool().ok_or(NoChange::UnknownForm)? {
            return Err(NoChange::NotIsolating);
        }
        if client.get("online") != Some(&true.into()) {
            return Err(NoChange::Offline);
        }
        without_priority(client)?;
        let now = client.get("enable_isolation").and_then(Value::as_bool);
        if now.ok_or(NoChange::UnknownForm)? == on {
            return Err(NoChange::Nothing);
        }
        let params = json!({
            "enable_isolation": on,
            "enable_priority": false,
            "mac": text(client, "mac")?,
            "remain_time": client["remain_time"],
            "space_id": repeated(client, "space_id")?,
            "user_set_name_type": false,
        });
        Ok(Self::client(
            Kind::ClientIsolated,
            client,
            params,
            |wanted| {
                wanted["enable_isolation"] = on.into();
            },
        ))
    }

    /// High priority for one hour, or none. Other times are not tried. `qos` is a fresh
    /// answer to `0x4219`.
    pub fn client_priority(clients: &Value, qos: &Value, mac: &str, on: bool) -> Made {
        let client = find(clients, mac)?;
        let now = client.get("enable_priority").and_then(Value::as_bool);
        let now = now.ok_or(NoChange::UnknownForm)?;
        if client.get("remain_time").and_then(Value::as_i64).is_none() {
            return Err(NoChange::UnknownForm);
        }
        if now == on {
            return Err(NoChange::Nothing);
        }
        if on {
            if qos["enable"] != true || qos["has_set_bandwidth"] != true {
                return Err(NoChange::NoRates);
            }
            let most = match &clients["priority_count_max"] {
                Value::Null => MOST_PRIORITIES,
                most => most.as_u64().ok_or(NoChange::UnknownForm)?,
            };
            let have = list(clients)?
                .iter()
                .filter(|it| it["enable_priority"] == true);
            if u64::try_from(have.count()).is_ok_and(|have| have >= most) {
                return Err(NoChange::Full);
            }
        }
        let params = json!({
            "client_type": text(client, "client_type")?,
            "enable_priority": on,
            "mac": text(client, "mac")?,
            "remain_time": if on { 3600 } else { -1 },
            "space_id": repeated(client, "space_id")?,
            "user_set_name_type": false,
        });
        Ok(Self::client(
            Kind::ClientPriority,
            client,
            params,
            |wanted| {
                wanted["enable_priority"] = on.into();
                wanted["priority_time"] = if on { "within the hour" } else { "none" }.into();
            },
        ))
    }

    /// Ties the device to the Deco and the band that it uses now, or lets it choose
    /// again. `units` and `wifi` are fresh answers to `0x400F` and `0x4009`.
    pub fn client_link(clients: &Value, units: &Value, wifi: &Value, mac: &str, pin: bool) -> Made {
        let client = find(clients, mac)?;
        without_priority(client)?;
        let now = match client.get("link_priority") {
            Some(now) => Some(link_of(now).ok_or(NoChange::UnknownForm)?),
            None => None,
        };
        let new = if pin {
            if client.get("online") != Some(&true.into()) {
                return Err(NoChange::Offline);
            }
            place_now(client, units, wifi)?
        } else {
            // Nothing to let go of is known.
            now.as_ref().ok_or(NoChange::UnknownForm)?;
            json!({ "band_auto": true, "device_auto": true })
        };
        if now.as_ref() == Some(&new) {
            return Err(NoChange::Nothing);
        }
        text(client, "mac")?;
        let mut params = Value::Object(client.clone());
        params["link_priority"] = new.clone();
        Ok(Self::client(Kind::ClientLink, client, params, |wanted| {
            wanted["link_priority"] = new;
        }))
    }

    fn client(
        kind: Kind,
        client: &Map<String, Value>,
        entry: Value,
        wish: impl FnOnce(&mut Value),
    ) -> Self {
        let before = view_of(client);
        let mut wanted = before.clone();
        wish(&mut wanted);
        let mac = client["mac"].as_str().unwrap_or_default().to_owned();
        let params = json!({ "client_list": [entry] });
        Self::new(kind, mac, params, before, wanted)
    }
}

/// Only sent back. It may be empty, as for a device that belongs to nobody.
fn repeated<'a>(client: &'a Map<String, Value>, key: &str) -> Result<&'a str, NoChange> {
    let value = client.get(key).and_then(Value::as_str);
    value.ok_or(NoChange::UnknownForm)
}
