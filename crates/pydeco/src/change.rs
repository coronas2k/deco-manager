//! The changes that rule 1 of `CLAUDE.md` allows. There is no way to build another
//! one: a [`Change`] is made from a fresh reply, and only from a form that a real
//! Deco of ours has sent.

use std::fmt;

use serde_json::{Value, json};

use crate::Read;
use crate::exchange::clean;

/// The word that says what a body does (WCT-003). The ones of changes that are not
/// allowed are left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Set,
    Add,
    Edit,
    Remove,
    Block,
    Unblock,
}

impl Operation {
    const fn word(self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::Add => "add",
            Self::Edit => "edit",
            Self::Remove => "remove",
            Self::Block => "block",
            Self::Unblock => "unblock",
        }
    }
}

/// The reads whose reply may keep its secrets, because a change has to repeat them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeRead {
    Mlo,
    WifiBandsInfo,
}

impl ChangeRead {
    pub const fn read(self) -> Read {
        match self {
            Self::Mlo => Read::Mlo,
            Self::WifiBandsInfo => Read::WifiBandsInfo,
        }
    }
}

/// A reply with its passwords. It lives in memory only, and nothing outside this
/// crate can look inside.
#[derive(Clone)]
pub struct RawReply(Value);

impl RawReply {
    pub fn new(reply: Value) -> Self {
        Self(reply)
    }

    /// The same reply as [`Link::read`](crate::Link::read) gives it.
    pub fn without_secrets(&self) -> Value {
        let mut reply = self.0.clone();
        clean(&mut reply);
        reply
    }
}

impl fmt::Debug for RawReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RawReply(..)")
    }
}

/// One permitted change with its complete body.
#[derive(Clone, PartialEq)]
pub struct Change {
    opcode: u16,
    operation: Operation,
    /// May hold a password that the router has to get back. Only [`Change::body`]
    /// uses it.
    params: Value,
}

/// Without the body.
impl fmt::Debug for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Change")
            .field("opcode", &format_args!("0x{:04X}", self.opcode))
            .field("operation", &self.operation)
            .finish_non_exhaustive()
    }
}

/// Why no change can be made from this reply. Nothing was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NoChange {
    /// A key more or less, or another type. It is not repaired (WSF-052).
    #[error("the Deco describes the setting in a form this app does not know")]
    UnknownForm,
    #[error("the light is off")]
    LightOff,
    #[error("it is set like this already")]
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
        Ok(Self::set(0x401B, params))
    }

    /// Fast roaming (802.11r), `0x4209`. Wi-Fi drops for a short time.
    pub fn fast_roaming(reply: &Value, on: bool) -> Result<Self, NoChange> {
        Self::switch(0x4209, reply, on)
    }

    /// Beamforming, `0x421C`. Wi-Fi drops for a short time.
    pub fn beamforming(reply: &Value, on: bool) -> Result<Self, NoChange> {
        Self::switch(0x421C, reply, on)
    }

    /// The isolation switch of the whole network, `0x4303`. Whether a device would be
    /// cut off by it is for the caller to check (WCT-039).
    pub fn client_isolation(reply: &Value, on: bool) -> Result<Self, NoChange> {
        Self::switch(0x4303, reply, on)
    }

    /// `0x424B`.
    pub fn upnp(reply: &Value, on: bool) -> Result<Self, NoChange> {
        Self::switch(0x424B, reply, on)
    }

    /// The SIP helper, `0x421E`.
    pub fn sip_alg(reply: &Value, on: bool) -> Result<Self, NoChange> {
        Self::switch(0x421E, reply, on)
    }

    /// A setting whose reply and body are both exactly `{enable}`.
    fn switch(opcode: u16, reply: &Value, on: bool) -> Result<Self, NoChange> {
        let now = reply["enable"].as_bool().ok_or(NoChange::UnknownForm)?;
        if *reply != json!({ "enable": now }) {
            return Err(NoChange::UnknownForm);
        }
        if now == on {
            return Err(NoChange::Nothing);
        }
        Ok(Self::set(opcode, json!({ "enable": on })))
    }

    const fn set(opcode: u16, params: Value) -> Self {
        Self {
            opcode,
            operation: Operation::Set,
            params,
        }
    }

    pub const fn opcode(&self) -> u16 {
        self.opcode
    }

    /// What a read shows once the change has worked. Holds no secret.
    pub fn wanted(&self) -> Value {
        let mut wanted = self.params.clone();
        clean(&mut wanted);
        wanted
    }

    /// For the router only: it may hold a password.
    pub(crate) fn body(&self) -> String {
        json!({ "operation": self.operation.word(), "params": self.params }).to_string()
    }
}
