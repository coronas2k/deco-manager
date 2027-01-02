//! Changes of one device, `0x4013`. The router takes exactly one device and one of the
//! shapes of WCT-032. `clients` is always a fresh answer to `0x4012`.

use serde_json::{Map, Value, json};

use super::{BASE64, Change, Engine, Kind, Made, NoChange, text, typed_name, with_mac};

/// Longest name of a device, in bytes, before it is encoded (WCT-017).
pub const LONGEST_NAME: usize = 64;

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
        _ => "",
    };
    expected.iter().all(|(key, value)| match now.get(key) {
        Some(now) => now == value,
        None => *key != about && SOMETIMES.contains(&key.as_str()),
    })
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
