//! The changes that rule 1 of `CLAUDE.md` allows. There is no way to build another
//! one: a [`Change`] is made from a fresh reply, and only from a form that a real
//! Deco of ours has sent.

use serde_json::{Value, json};

/// One permitted change with its complete body.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    opcode: u16,
    params: Value,
}

/// Why no change can be made from this reply. Nothing was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NoChange {
    /// A key more or less, or another type. It is not repaired (WSF-052).
    #[error("the Deco describes its light in a form this app does not know")]
    UnknownForm,
    #[error("the light is off")]
    LightOff,
    #[error("the light is set like this already")]
    Nothing,
}

impl Change {
    /// Night mode of the status light, `0x401B`. `reply` is a fresh answer to
    /// `0x401A`. The body repeats all of it (WCT-123).
    ///
    /// The form is that of a BE63 with firmware 1.3.5. It has two keys more than
    /// the specification knows. They are only sent back in the state that was seen.
    pub fn night_mode(reply: &Value, on: bool) -> Result<Self, NoChange> {
        let minute = |key: &str| reply[key].as_u64().filter(|minute| *minute < 24 * 60);
        let (Some(enable), Some(night_mode), Some(begin), Some(end)) = (
            reply["enable"].as_bool(),
            reply["enable_night_mode"].as_bool(),
            minute("time_begin"),
            minute("time_end"),
        ) else {
            return Err(NoChange::UnknownForm);
        };
        let known = json!({
            "enable": enable,
            "enable_night_mode": night_mode,
            "led_individual_control": false,
            "schedule": [],
            "time_begin": begin,
            "time_end": end,
        });
        if *reply != known || begin == end {
            return Err(NoChange::UnknownForm);
        }
        if !enable {
            return Err(NoChange::LightOff);
        }
        if night_mode == on {
            return Err(NoChange::Nothing);
        }
        let mut params = known;
        params["enable_night_mode"] = on.into();
        Ok(Self {
            opcode: 0x401B,
            params,
        })
    }

    pub const fn opcode(&self) -> u16 {
        self.opcode
    }

    /// What a read shows once the change has worked.
    pub const fn wanted(&self) -> &Value {
        &self.params
    }

    pub(crate) fn body(&self) -> String {
        json!({ "operation": "set", "params": self.params }).to_string()
    }
}
