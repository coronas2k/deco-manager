//! Which apps come first, `0x4379` (WCT-132a), and the rates of the whole line,
//! `0x421A` (WCT-130). `reply` is a fresh answer to `0x4378` or `0x4219`.

use serde_json::{Value, json};

use super::{Change, Kind, Made, NoChange};

/// What the user wants for one entry, in the order of the reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppMode {
    pub selected: bool,
    /// A priority that one of the entries has now, as text.
    pub priority: String,
}

/// The lowest rate of the line in Kbps: 1 Mbps, with **1024** (WCT-131).
pub const LEAST_RATE: u64 = 1024;

/// The rates of the line in Kbps, and how far they may go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QosRates {
    pub down: u64,
    pub up: u64,
    pub down_most: u64,
    pub up_most: u64,
}

impl QosRates {
    /// # Errors
    ///
    /// Why they cannot be changed.
    pub fn of(reply: &Value) -> Result<Self, NoChange> {
        let on = reply["enable"].as_bool().ok_or(NoChange::UnknownForm)?;
        if !on {
            return Err(NoChange::QosOff);
        }
        let number = |key: &str| reply[key].as_u64().ok_or(NoChange::UnknownForm);
        let rates = Self {
            down: number("downstream_bandwidth")?,
            up: number("upstream_bandwidth")?,
            down_most: number("downstream_bandwidth_max")?,
            up_most: number("upstream_bandwidth_max")?,
        };
        if rates.down_most < LEAST_RATE || rates.up_most < LEAST_RATE {
            return Err(NoChange::UnknownForm);
        }
        Ok(rates)
    }
}

/// The switch and the two rates. Any change sets `has_set_bandwidth` (WCT-132).
pub(super) fn rates(reply: &Value) -> Option<Value> {
    let reply = reply.as_object()?;
    Some(json!({
        "enable": reply.get("enable")?,
        "downstream_bandwidth": reply.get("downstream_bandwidth")?,
        "upstream_bandwidth": reply.get("upstream_bandwidth")?,
    }))
}

/// A reply with a list is on, also without the switch.
pub(super) fn apps_on(reply: &Value) -> Option<bool> {
    match reply.as_object()?.get("enable") {
        Some(on) => on.as_bool(),
        None => modes(reply).map(|_| true),
    }
}

/// The list, if every entry has the two keys that a change needs.
pub(super) fn modes(reply: &Value) -> Option<Vec<Value>> {
    let modes = reply["dpi_qos_mode_info"].as_array()?;
    let known = |mode: &Value| {
        mode["selected"].is_boolean() && (mode["priority"].is_i64() || mode["priority"].is_string())
    };
    (!modes.is_empty() && modes.iter().all(known)).then(|| modes.clone())
}

/// As the page shows it and sends it back.
pub fn priority_text(priority: &Value) -> String {
    match priority {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

impl Change {
    /// Other rates while QoS is on and stays on. Nobody has tried to switch it.
    pub fn qos_rates(reply: &Value, down: u64, up: u64) -> Made {
        let now = QosRates::of(reply)?;
        let fine = |rate: u64, most: u64| (LEAST_RATE..=most).contains(&rate);
        if !fine(down, now.down_most) || !fine(up, now.up_most) {
            return Err(NoChange::NotAllowed);
        }
        if (now.down, now.up) == (down, up) {
            return Err(NoChange::Nothing);
        }
        let params = json!({
            "enable": true,
            "has_set_bandwidth": true,
            "bandwidth_mode": "custom",
            "upstream_bandwidth": up,
            "downstream_bandwidth": down,
            "upstream_bandwidth_max": now.up_most,
            "downstream_bandwidth_max": now.down_most,
        });
        let before = rates(reply).ok_or(NoChange::UnknownForm)?;
        let wanted = rates(&params).ok_or(NoChange::UnknownForm)?;
        Ok(Self::new(
            Kind::QosRates,
            String::new(),
            params,
            before,
            wanted,
        ))
    }

    /// Ends the whole function, and with it the limits of `0x4219`.
    pub fn app_qos_off(reply: &Value) -> Made {
        if !apps_on(reply).ok_or(NoChange::UnknownForm)? {
            return Err(NoChange::Nothing);
        }
        let params = json!({ "enable": false });
        let (before, wanted) = (json!({ "enable": true }), params.clone());
        Ok(Self::new(
            Kind::AppQosOff,
            String::new(),
            params,
            before,
            wanted,
        ))
    }

    /// Every entry goes back as it came, except for the two keys. The priorities are
    /// those that were there, in another order at most.
    pub fn app_qos_modes(reply: &Value, wish: &[AppMode]) -> Made {
        let before = modes(reply).ok_or(NoChange::UnknownForm)?;
        if apps_on(reply) != Some(true) || wish.len() != before.len() {
            return Err(NoChange::UnknownForm);
        }
        let mut left: Vec<&Value> = before.iter().map(|mode| &mode["priority"]).collect();
        let mut modes = before.clone();
        for (mode, wish) in modes.iter_mut().zip(wish) {
            let index = left
                .iter()
                .position(|priority| priority_text(priority) == wish.priority);
            mode["priority"] = left.swap_remove(index.ok_or(NoChange::NotAllowed)?).clone();
            mode["selected"] = wish.selected.into();
        }
        if !wish.iter().any(|mode| mode.selected) {
            return Err(NoChange::NotAllowed);
        }
        if modes == before {
            return Err(NoChange::Nothing);
        }
        let modes = Value::from(modes);
        Ok(Self::new(
            Kind::AppQosModes,
            String::new(),
            json!({ "dpi_qos_mode_info": modes }),
            before.into(),
            modes,
        ))
    }
}
