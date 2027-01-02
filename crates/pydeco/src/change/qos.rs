//! Which apps come first, `0x4379` (WCT-132a). `reply` is a fresh answer to `0x4378`.

use serde_json::{Value, json};

use super::{Change, Kind, Made, NoChange};

/// What the user wants for one entry, in the order of the reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppMode {
    pub selected: bool,
    /// A priority that one of the entries has now, as text.
    pub priority: String,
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
