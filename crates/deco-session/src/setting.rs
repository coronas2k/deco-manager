//! The on/off settings that the user can change (rule 1 of `CLAUDE.md`). The body of
//! each change is made in `pydeco`; here is what the gate has to know about it.

use std::time::Duration;

use pydeco::{Change, Kind, NoChange, Read};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Setting {
    NightMode,
    LedPower,
    FastRoaming,
    Beamforming,
    ClientIsolation,
    Upnp,
    SipAlg,
    /// Not every Deco has it.
    MonthlyReport,
}

impl Setting {
    pub const ALL: [Self; 8] = [
        Self::NightMode,
        Self::LedPower,
        Self::FastRoaming,
        Self::Beamforming,
        Self::ClientIsolation,
        Self::Upnp,
        Self::SipAlg,
        Self::MonthlyReport,
    ];

    pub const fn kind(self) -> Kind {
        match self {
            Self::LedPower => Kind::LedPower,
            Self::NightMode => Kind::NightMode,
            Self::FastRoaming => Kind::FastRoaming,
            Self::Beamforming => Kind::Beamforming,
            Self::ClientIsolation => Kind::ClientIsolation,
            Self::Upnp => Kind::Upnp,
            Self::SipAlg => Kind::SipAlg,
            Self::MonthlyReport => Kind::MonthlyReport,
        }
    }

    /// What shows its value.
    pub const fn read(self) -> Read {
        self.kind().read()
    }

    pub fn of_kind(kind: Kind) -> Option<Self> {
        Self::ALL.into_iter().find(|it| it.kind() == kind)
    }

    pub fn change(self, reply: &Value, on: bool) -> Result<Change, NoChange> {
        match self {
            Self::LedPower => Change::led_power(reply, on),
            Self::NightMode => Change::night_mode(reply, on),
            Self::FastRoaming => Change::fast_roaming(reply, on),
            Self::Beamforming => Change::beamforming(reply, on),
            Self::ClientIsolation => Change::client_isolation(reply, on),
            Self::Upnp => Change::upnp(reply, on),
            Self::SipAlg => Change::sip_alg(reply, on),
            Self::MonthlyReport => Change::monthly_report(reply, on),
        }
    }

    pub fn value(self, reply: &Value) -> Option<bool> {
        let key = match self {
            Self::NightMode => "enable_night_mode",
            _ => "enable",
        };
        reply[key].as_bool()
    }
}

/// How long the old value may still be there after a change.
pub const fn patience(kind: Kind) -> Duration {
    Duration::from_secs(match kind {
        // WCT-104.
        Kind::Upnp | Kind::SipAlg | Kind::RouteAdd | Kind::RouteEdit | Kind::RouteRemove => 180,
        // Wi-Fi restarts, and this computer may use it.
        Kind::FastRoaming
        | Kind::Beamforming
        | Kind::GuestPower
        | Kind::GuestTime
        | Kind::GuestIsolation
        | Kind::GuestLimit
        | Kind::Mlo
        | Kind::EcoMode => 60,
        Kind::ReservationAdd | Kind::ReservationEdit | Kind::ReservationRemove | Kind::QosRates => {
            30
        }
        _ => 15,
    })
}

/// How long nobody asks after a change: the radios start again, or the device leaves
/// the others (WCT-034, WCT-055).
pub const fn quiet_time(kind: Kind) -> Duration {
    Duration::from_secs(match kind {
        Kind::ClientIsolated => 10,
        kind if touches_wifi(kind) => 10,
        _ => 0,
    })
}

/// Whether the main network has to be compared afterwards (WSF-084).
pub const fn touches_wifi(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::GuestPower
            | Kind::GuestTime
            | Kind::GuestIsolation
            | Kind::GuestLimit
            | Kind::Mlo
            | Kind::EcoMode
    )
}

/// What a Deco in access point mode does not do. Source: TP-Link's table, see
/// `docs/specifications/ui/05-screens.md`, "Router or access point".
pub const fn needs_router_mode(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::ClientIsolation
            | Kind::Upnp
            | Kind::SipAlg
            | Kind::ReservationAdd
            | Kind::ReservationEdit
            | Kind::ReservationRemove
            | Kind::RouteAdd
            | Kind::RouteEdit
            | Kind::RouteRemove
            | Kind::AppQosOff
            | Kind::AppQosModes
            | Kind::QosRates
            | Kind::ClientIsolated
            | Kind::ClientPriority
    )
}

/// The change that a note on the disk is about. Older notes name only the read, and
/// each belonged to one setting then.
pub fn kind_of_note(name: &str, read: &str) -> Option<Kind> {
    if name.is_empty() {
        let older = |it: &Setting| !matches!(it, Setting::LedPower | Setting::MonthlyReport);
        let mut all = Setting::ALL.into_iter().filter(older);
        return all.find(|it| it.read().name() == read).map(Setting::kind);
    }
    Kind::of_name(name)
}
