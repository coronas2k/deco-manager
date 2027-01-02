//! The changes that rule 1 of `CLAUDE.md` allows. There is no way to build another
//! one: a [`Change`] is made from a fresh reply, and only from a form that a real
//! Deco of ours has sent.

use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::{Map, Value, json};

use crate::Read;
use crate::exchange::clean;

pub(crate) mod clients;
pub(crate) mod lists;
pub(crate) mod qos;
pub(crate) mod settings;
pub(crate) mod wifi;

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

macro_rules! kinds {
    ($($kind:ident $name:literal $opcode:literal $operation:ident $read:ident)*) => {
        /// Every change there is: its name in the note on the disk, its number, its
        /// word, and the read that shows the result.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Kind {
            $($kind,)*
        }

        impl Kind {
            pub const ALL: &[Self] = &[$(Self::$kind,)*];

            pub const fn name(self) -> &'static str {
                match self { $(Self::$kind => $name,)* }
            }

            pub const fn opcode(self) -> u16 {
                match self { $(Self::$kind => $opcode,)* }
            }

            const fn operation(self) -> Operation {
                match self { $(Self::$kind => Operation::$operation,)* }
            }

            pub const fn read(self) -> Read {
                match self { $(Self::$kind => Read::$read,)* }
            }
        }
    };
}

kinds! {
    NightMode "night_mode" 0x401B Set LedSchedule
    LedPower "led_power" 0x401B Set LedSchedule
    FastRoaming "fast_roaming" 0x4209 Set FastRoaming
    Beamforming "beamforming" 0x421C Set Beamforming
    ClientIsolation "client_isolation" 0x4303 Set ClientIsolation
    Upnp "upnp" 0x424B Set Upnp
    SipAlg "sip_alg" 0x421E Set SipAlg
    MonthlyReport "monthly_report" 0x4223 Set MonthlyReportSwitch
    ClientName "client_name" 0x4013 Set ClientList
    ClientMesh "client_mesh" 0x4013 Set ClientList
    ClientIsolated "client_isolated" 0x4013 Set ClientList
    ClientPriority "client_priority" 0x4013 Set ClientList
    ClientLink "client_link" 0x4013 Set ClientList
    ClientBlock "client_block" 0x4017 Block BlockedList
    ClientUnblock "client_unblock" 0x4019 Unblock BlockedList
    UnitLocation "unit_location" 0x4003 Set DeviceList
    ReservationAdd "reservation_add" 0x40C1 Add Reservations
    ReservationEdit "reservation_edit" 0x40C2 Edit Reservations
    ReservationRemove "reservation_remove" 0x40C3 Remove Reservations
    RouteAdd "route_add" 0x4299 Add StaticRoutes
    RouteEdit "route_edit" 0x4297 Edit StaticRoutes
    RouteRemove "route_remove" 0x4296 Remove StaticRoutes
    AppQosOff "app_qos_off" 0x4379 Set DpiQos
    AppQosModes "app_qos_modes" 0x4379 Set DpiQos
    QosRates "qos_rates" 0x421A Set QosBandwidth
    GuestPower "guest_power" 0x4008 Set WifiBandsInfo
    GuestTime "guest_time" 0x4008 Set WifiBandsInfo
    GuestIsolation "guest_isolation" 0x4008 Set WifiBandsInfo
    GuestLimit "guest_limit" 0x4008 Set WifiBandsInfo
    Mlo "mlo" 0x43B1 Set Mlo
    EcoMode "eco_mode" 0x43C1 Set EcoMode
}

impl Kind {
    pub fn of_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.name() == name)
    }

    /// Whether it is one of the shapes of `0x4013`.
    const fn is_about_a_client(self) -> bool {
        matches!(
            self,
            Self::ClientName
                | Self::ClientMesh
                | Self::ClientIsolated
                | Self::ClientPriority
                | Self::ClientLink
        )
    }

    /// The part of a reply that this change is about, without what moves by itself.
    /// `target` is the device, Deco or nothing. `None`: it is not there, or the reply
    /// has a form that is not known. The reply holds no secret, so neither does this.
    pub fn view(self, reply: &Value, target: &str) -> Option<Value> {
        match self {
            kind if kind.is_about_a_client() => clients::view(reply, target),
            Self::ClientBlock | Self::ClientUnblock => lists::blocked(reply),
            Self::UnitLocation => settings::location(reply, target),
            Self::ReservationAdd | Self::ReservationEdit | Self::ReservationRemove => {
                lists::reservations(reply)
            }
            Self::RouteAdd | Self::RouteEdit | Self::RouteRemove => lists::routes(reply),
            Self::AppQosOff => Some(json!({ "enable": qos::apps_on(reply)? })),
            Self::AppQosModes => qos::modes(reply).map(Value::from),
            Self::QosRates => qos::rates(reply),
            Self::GuestPower | Self::GuestTime | Self::GuestIsolation | Self::GuestLimit => {
                wifi::guest_view(self, reply)
            }
            Self::Mlo => wifi::mlo_view(reply),
            Self::EcoMode => wifi::eco_view(reply),
            _ => Some(reply.clone()),
        }
    }

    /// Whether a fresh view shows what was expected.
    pub fn shows(self, now: &Value, expected: &Value) -> bool {
        match self {
            kind if kind.is_about_a_client() => clients::same(kind, now, expected),
            Self::RouteAdd | Self::RouteEdit | Self::RouteRemove => {
                lists::same_routes(now, expected)
            }
            _ => now == expected,
        }
    }
}

/// One permitted change with its complete body.
#[derive(Clone, PartialEq)]
pub struct Change {
    kind: Kind,
    target: String,
    /// May hold a password that the router has to get back. Only [`Change::body`]
    /// uses it.
    params: Value,
    before: Value,
    wanted: Value,
}

/// Without the body.
impl fmt::Debug for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Change")
            .field("kind", &self.kind)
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
    /// The device, Deco or entry is not in the reply.
    #[error("it is not there any more")]
    Gone,
    #[error("the device is offline")]
    Offline,
    /// The bodies for a device repeat its priority, and could start the time again
    /// (WCT-037).
    #[error("the device has high priority at the moment")]
    HasPriority,
    /// WCT-036: the router refuses a priority without them.
    #[error("QoS has no rates")]
    NoRates,
    /// WCT-034: the router would ignore the flag of a device.
    #[error("the isolation of the network is off")]
    NotIsolating,
    /// WCT-035: only the place where the device is now was tried.
    #[error("the device is not at one Deco and one band")]
    NoPlace,
    /// WCT-056a, Q-54.
    #[error("the guest network on 6 GHz does not tell whether it is separate")]
    SixGhz,
    #[error("the network has no name")]
    NoName,
    #[error("the guest network is on")]
    GuestOn,
    #[error("QoS is off")]
    QosOff,
    /// A value that no change may have.
    #[error("this value is not allowed")]
    NotAllowed,
    /// An undo would need a form that nobody has tried (WCT-120).
    #[error("this Deco has a name of its own")]
    OwnName,
    #[error("the list is full")]
    Full,
    #[error("there is another one like it")]
    Taken,
    /// WCT-113.
    #[error("the destination is not a private network")]
    PublicDestination,
}

type Made = Result<Change, NoChange>;

impl Change {
    const fn new(kind: Kind, target: String, params: Value, before: Value, wanted: Value) -> Self {
        Self {
            kind,
            target,
            params,
            before,
            wanted,
        }
    }

    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// The device or Deco it is for, as [`Kind::view`] needs it. Empty for the rest.
    pub fn target(&self) -> &str {
        &self.target
    }

    pub const fn opcode(&self) -> u16 {
        self.kind.opcode()
    }

    /// What [`Kind::view`] gave before the change. Holds no secret.
    pub const fn before(&self) -> &Value {
        &self.before
    }

    /// What it gives once the change has worked. Holds no secret.
    pub const fn wanted(&self) -> &Value {
        &self.wanted
    }

    /// For the router only: it may hold a password.
    pub(crate) fn body(&self) -> String {
        json!({ "operation": self.kind.operation().word(), "params": self.params }).to_string()
    }
}

/// The form in which the app compares MAC addresses. The router always gets its own.
pub fn same_mac(one: &str, other: &str) -> bool {
    match (mac(one), mac(other)) {
        (Some(one), Some(other)) => one == other,
        _ => false,
    }
}

fn mac(text: &str) -> Option<String> {
    let digits: String = text
        .chars()
        .filter(|c| !matches!(c, '-' | ':' | '.'))
        .collect();
    let known = digits.len() == 12 && digits.chars().all(|c| c.is_ascii_hexdigit());
    known.then(|| digits.to_ascii_uppercase())
}

/// The one entry of a list with this MAC. Two of them are no known form.
fn with_mac<'a>(all: &'a [Value], target: &str) -> Result<&'a Map<String, Value>, NoChange> {
    let mut found = all.iter().filter(|entry| {
        entry["mac"]
            .as_str()
            .is_some_and(|mac| same_mac(mac, target))
    });
    let entry = found.next().ok_or(NoChange::Gone)?;
    if found.next().is_some() {
        return Err(NoChange::UnknownForm);
    }
    entry.as_object().ok_or(NoChange::UnknownForm)
}

fn text<'a>(entry: &'a Map<String, Value>, key: &str) -> Result<&'a str, NoChange> {
    let text = entry.get(key).and_then(Value::as_str);
    text.filter(|text| !text.is_empty())
        .ok_or(NoChange::UnknownForm)
}

/// A name that a person typed: 1 to `longest` bytes, nothing invisible.
fn typed_name(name: &str, longest: usize) -> Result<&str, NoChange> {
    let fine = !name.is_empty()
        && name.len() <= longest
        && name.trim() == name
        && !name.chars().any(char::is_control);
    fine.then_some(name).ok_or(NoChange::NotAllowed)
}
