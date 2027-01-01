//! The on/off settings that the user can change (rule 1 of `CLAUDE.md`). The body of
//! each change is made in `pydeco`; here is what the gate has to know about it.

use std::time::Duration;

use pydeco::{Change, NoChange, Read};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Setting {
    NightMode,
    FastRoaming,
    Beamforming,
    ClientIsolation,
    Upnp,
    SipAlg,
}

impl Setting {
    pub const ALL: [Self; 6] = [
        Self::NightMode,
        Self::FastRoaming,
        Self::Beamforming,
        Self::ClientIsolation,
        Self::Upnp,
        Self::SipAlg,
    ];

    /// What shows its value.
    pub const fn read(self) -> Read {
        match self {
            Self::NightMode => Read::LedSchedule,
            Self::FastRoaming => Read::FastRoaming,
            Self::Beamforming => Read::Beamforming,
            Self::ClientIsolation => Read::ClientIsolation,
            Self::Upnp => Read::Upnp,
            Self::SipAlg => Read::SipAlg,
        }
    }

    /// The setting of a note on the disk.
    pub fn of_note(read: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|it| it.read().name() == read)
    }

    pub fn change(self, reply: &Value, on: bool) -> Result<Change, NoChange> {
        match self {
            Self::NightMode => Change::night_mode(reply, on),
            Self::FastRoaming => Change::fast_roaming(reply, on),
            Self::Beamforming => Change::beamforming(reply, on),
            Self::ClientIsolation => Change::client_isolation(reply, on),
            Self::Upnp => Change::upnp(reply, on),
            Self::SipAlg => Change::sip_alg(reply, on),
        }
    }

    pub fn value(self, reply: &Value) -> Option<bool> {
        let key = match self {
            Self::NightMode => "enable_night_mode",
            _ => "enable",
        };
        reply[key].as_bool()
    }

    /// How long the old value may still be there after the change (WCT-104).
    pub const fn patience(self) -> Duration {
        match self {
            Self::Upnp | Self::SipAlg => Duration::from_secs(180),
            // Wi-Fi restarts, and this computer may use it.
            Self::FastRoaming | Self::Beamforming => Duration::from_secs(60),
            Self::NightMode | Self::ClientIsolation => Duration::from_secs(15),
        }
    }

    /// What a Deco in access point mode does not do. Source: TP-Link's table, see
    /// `docs/specifications/ui/05-screens.md`, "Router or access point".
    pub const fn needs_router_mode(self) -> bool {
        matches!(self, Self::ClientIsolation | Self::Upnp | Self::SipAlg)
    }
}
