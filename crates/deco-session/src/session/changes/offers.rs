//! What a page may offer at this moment, made from the last answers of the Deco. Each
//! offer comes from the same code that makes the change, so that no button is there
//! for something that would be refused. The gate looks again with fresh answers.

use pydeco::{GuestValues, Kind, LOCATIONS, QosRates, RawReply, priority_text};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::*;

/// What the page shows about everything that it can change. `None` and a list without
/// an entry: the Deco did not tell it, or does not have it in this mode.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct SettingsState {
    pub settings: Vec<SettingState>,
    /// The last change, if its result is not clear or it was made in this run.
    pub change: Option<SettingChange>,
    pub clients: Vec<ClientState>,
    pub units: Vec<UnitState>,
    pub blocked: Option<ListState>,
    pub reservations: Option<ListState>,
    pub routes: Option<RoutesState>,
    pub app_qos: Option<AppQosState>,
    pub qos: Option<QosState>,
    pub guest: Option<GuestState>,
    pub mlo: Option<MloState>,
    pub eco: Option<EcoState>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct SettingState {
    pub setting: Setting,
    /// The Deco's last answer, word for word.
    pub reply: Option<String>,
    /// `None` when it cannot be changed. Then `refusal` says why, if there is a reply.
    pub on: Option<bool>,
    pub refusal: Option<String>,
}

/// A switch of one device. Like [`SettingState`].
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Offer {
    pub on: Option<bool>,
    pub refusal: Option<String>,
}

/// One device. `seen` goes back with every change of it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ClientState {
    pub mac: String,
    pub seen: String,
    /// Why it cannot get another name.
    pub rename_refusal: Option<String>,
    pub mesh: Offer,
    /// `on: None` without a refusal: not told, or not in this mode. Whether it would hit
    /// the one who asks is found out at the press.
    pub isolated: Offer,
    /// On is one hour.
    pub priority: Offer,
    /// Whether it is tied to one Deco and one band.
    pub pinned: Offer,
    pub block_refusal: Option<String>,
}

/// The rates of the line in Kbps, with 1024 for 1 Mbps.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct QosState {
    pub seen: String,
    /// Then the numbers are 0.
    pub refusal: Option<String>,
    pub down: u64,
    pub up: u64,
    pub down_most: u64,
    pub up_most: u64,
}

/// The guest networks that change together. What they do not tell, or not alike, is
/// `None` and cannot be changed.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct GuestState {
    pub seen: String,
    pub power: Offer,
    /// Seconds. -1 is without an end.
    pub time: Option<i64>,
    pub isolated: Option<bool>,
    pub limit: Option<GuestLimitState>,
    /// Why the last two wait: the guest network is on.
    pub only_while_off: Option<String>,
}

/// In Kbps, with 1000 for 1 Mbps. -1 is not set.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct GuestLimitState {
    pub on: bool,
    pub down: i64,
    pub up: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct MloState {
    pub seen: String,
    pub power: Offer,
    /// The ones in use, and the ones that the Deco offers.
    pub bands: Vec<String>,
    pub choices: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct EcoState {
    pub seen: String,
    pub power: Offer,
}

/// One Deco. `place` is `None` when it cannot be changed.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct UnitState {
    pub device_id: String,
    pub mac: String,
    pub seen: String,
    pub place: Option<String>,
    pub refusal: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ListState {
    pub seen: String,
    /// Why nothing in it can be changed.
    pub refusal: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct RoutesState {
    pub seen: String,
    pub refusal: Option<String>,
    /// Empty with a refusal.
    pub routes: Vec<RouteState>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct RouteState {
    pub id: String,
    pub name: String,
    pub network: String,
    pub mask: String,
    pub gateway: String,
    pub enable: bool,
    /// Why this one stays as it is.
    pub refusal: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct AppQosState {
    pub seen: String,
    /// Only `true` can be changed: nobody has seen how it is switched on.
    pub on: bool,
    pub modes: Vec<AppQosModeState>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct AppQosModeState {
    pub name: String,
    pub selected: bool,
    pub priority: String,
}

/// The fingerprint of everything that a change of this kind is made from (WCT-013).
pub(super) fn seen(kind: Kind, reply: &Value, target: &str) -> Option<String> {
    let view = match kind {
        // One page shows both parts of this answer.
        Kind::AppQosOff | Kind::AppQosModes => Some(reply.clone()),
        // The rates and how far they may go.
        Kind::QosRates => Some(reply.clone()),
        // The page shows all of it, and every change belongs to the whole.
        Kind::GuestPower | Kind::GuestTime | Kind::GuestIsolation | Kind::GuestLimit => {
            guest_parts(reply)
        }
        kind => kind.view(reply, target),
    };
    view.map(|view| fingerprint(&view))
}

/// Every guest network without the time that runs down.
fn guest_parts(wifi: &Value) -> Option<Value> {
    let parts = wifi.as_object()?.iter().filter_map(|(band, parts)| {
        let mut guest = parts.get("guest")?.clone();
        if let Some(guest) = guest.as_object_mut() {
            guest.remove("remain_time");
        }
        Some((band.clone(), guest))
    });
    Some(Value::Object(parts.collect()))
}

fn fingerprint(view: &Value) -> String {
    let hash = Sha256::digest(view.to_string());
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn refusal(result: Result<Change, NoChange>) -> Option<String> {
    result.err().map(|why| quiet(no_change(why)))
}

/// `now` is the state, and `make` the change to the other one.
fn offer(now: Option<bool>, make: impl FnOnce(bool) -> Result<Change, NoChange>) -> Offer {
    let Some(on) = now else {
        return Offer::default();
    };
    match refusal(make(!on)) {
        None => Offer {
            on: Some(on),
            refusal: None,
        },
        refusal => Offer { on: None, refusal },
    }
}

impl<C: Connector, S: RecordStore + Send + 'static, U: Shell> Task<C, S, U> {
    pub(in crate::session) fn settings(&self) -> SettingsState {
        SettingsState {
            settings: Setting::ALL.map(|it| self.setting(it)).into(),
            change: self.last_change(),
            clients: self.clients(),
            units: self.units(),
            blocked: self.list(Kind::ClientUnblock),
            reservations: self.list(Kind::ReservationAdd),
            routes: self.routes(),
            app_qos: self.app_qos(),
            qos: self.qos(),
            guest: self.guest(),
            mlo: self.mlo(),
            eco: self.eco(),
        }
    }

    /// The last answer, unless the Deco does not have the function in this mode.
    fn answer(&self, kind: Kind) -> Option<&Value> {
        let hidden = needs_router_mode(kind) && self.is_access_point();
        self.cache.reply(kind.read().name()).filter(|_| !hidden)
    }

    fn setting(&self, setting: Setting) -> SettingState {
        let reply = self.cache.reply(setting.read().name());
        let possible = reply.map(|reply| -> Result<bool, &'static str> {
            if needs_router_mode(setting.kind()) && self.is_access_point() {
                return Err(text::ACCESS_POINT);
            }
            let on = setting.value(reply).ok_or(text::UNKNOWN_FORM)?;
            setting.change(reply, !on).map_err(no_change)?;
            Ok(on)
        });
        let refusal = possible.and_then(Result::err);
        SettingState {
            setting,
            reply: reply.map(word_for_word),
            on: possible.and_then(Result::ok),
            refusal: refusal.map(quiet),
        }
    }

    fn clients(&self) -> Vec<ClientState> {
        let Some(list) = self.answer(Kind::ClientName) else {
            return Vec::new();
        };
        let nothing = Value::Null;
        let other = |kind: Kind, read: Read| {
            let hidden = needs_router_mode(kind) && self.is_access_point();
            self.cache.reply(read.name()).filter(|_| !hidden)
        };
        let isolation = other(Kind::ClientIsolated, Read::ClientIsolation);
        let qos = other(Kind::ClientPriority, Read::QosBandwidth);
        let units = other(Kind::ClientLink, Read::DeviceList).unwrap_or(&nothing);
        let wifi = other(Kind::ClientLink, Read::WifiBandsInfo).unwrap_or(&nothing);
        let blocked = other(Kind::ClientBlock, Read::BlockedList);
        let all = list["client_list"].as_array().into_iter().flatten();
        let client = |client: &Value| {
            let mac = client["mac"].as_str()?;
            let rename = Change::client_name(list, mac, "\u{2026}");
            Some(ClientState {
                mac: mac.to_owned(),
                seen: seen(Kind::ClientName, list, mac)?,
                rename_refusal: refusal(rename),
                mesh: offer(client["client_mesh"].as_bool(), |on| {
                    Change::client_mesh(list, mac, on)
                }),
                isolated: isolation.map_or_else(Offer::default, |network| {
                    offer(client["enable_isolation"].as_bool(), |on| {
                        Change::client_isolated(list, network, mac, on)
                    })
                }),
                priority: qos.map_or_else(Offer::default, |qos| {
                    offer(client["enable_priority"].as_bool(), |on| {
                        Change::client_priority(list, qos, mac, on)
                    })
                }),
                pinned: offer(pydeco::pinned(list, mac), |pin| {
                    Change::client_link(list, units, wifi, mac, pin)
                }),
                block_refusal: blocked.map_or_else(
                    || Some(quiet(text::NOT_READ)),
                    |blocked| refusal(Change::client_block(list, blocked, mac)),
                ),
            })
        };
        all.filter_map(client).collect()
    }

    fn units(&self) -> Vec<UnitState> {
        let Some(list) = self.answer(Kind::UnitLocation) else {
            return Vec::new();
        };
        let all = list["device_list"].as_array().into_iter().flatten();
        let unit = |unit: &Value| {
            let id = unit["device_id"].as_str()?;
            let now = unit["nickname"].as_str().unwrap_or_default();
            let other = LOCATIONS.iter().find(|it| **it != now)?;
            let refusal = refusal(Change::unit_location(list, id, other));
            Some(UnitState {
                device_id: id.to_owned(),
                mac: unit["mac"].as_str().unwrap_or_default().to_owned(),
                seen: seen(Kind::UnitLocation, list, id)?,
                place: refusal.is_none().then(|| now.to_owned()),
                refusal,
            })
        };
        all.filter_map(unit).collect()
    }

    fn list(&self, kind: Kind) -> Option<ListState> {
        let seen = seen(kind, self.answer(kind)?, "");
        let refusal = seen.is_none().then(|| quiet(text::UNKNOWN_FORM));
        Some(ListState {
            seen: seen.unwrap_or_default(),
            refusal,
        })
    }

    fn routes(&self) -> Option<RoutesState> {
        let reply = self.answer(Kind::RouteAdd)?;
        let ListState { seen, refusal } = self.list(Kind::RouteAdd)?;
        let word = |route: &Value, key: &str| route[key].as_str().unwrap_or_default().to_owned();
        let route = |route: &Value| {
            let id = word(route, "id");
            RouteState {
                name: word(route, "name"),
                network: word(route, "ip"),
                mask: word(route, "mask"),
                gateway: word(route, "gateway"),
                enable: route["enable"] == true,
                refusal: self::refusal(Change::route_remove(reply, &id)),
                id,
            }
        };
        let all = reply["route_static_list"].as_array().into_iter().flatten();
        let routes = all.filter(|_| refusal.is_none()).map(route).collect();
        Some(RoutesState {
            seen,
            refusal,
            routes,
        })
    }

    fn app_qos(&self) -> Option<AppQosState> {
        let reply = self.answer(Kind::AppQosOff)?;
        let on = Kind::AppQosOff.view(reply, "")?["enable"] == true;
        let modes = Kind::AppQosModes.view(reply, "").filter(|_| on);
        let modes = modes.as_ref().and_then(Value::as_array);
        let mode = |(index, mode): (usize, &Value)| AppQosModeState {
            name: mode_name(mode).unwrap_or_else(|| format!("Mode {}", index + 1)),
            selected: mode["selected"] == true,
            priority: priority_text(&mode["priority"]),
        };
        Some(AppQosState {
            seen: seen(Kind::AppQosOff, reply, "")?,
            on,
            modes: modes.into_iter().flatten().enumerate().map(mode).collect(),
        })
    }
}

impl<C: Connector, S: RecordStore + Send + 'static, U: Shell> Task<C, S, U> {
    fn qos(&self) -> Option<QosState> {
        let reply = self.answer(Kind::QosRates)?;
        let (rates, refusal) = match QosRates::of(reply) {
            Ok(rates) => (rates, None),
            Err(why) => (QosRates::default(), Some(quiet(no_change(why)))),
        };
        Some(QosState {
            seen: seen(Kind::QosRates, reply, "")?,
            refusal,
            down: rates.down,
            up: rates.up,
            down_most: rates.down_most,
            up_most: rates.up_most,
        })
    }

    fn guest(&self) -> Option<GuestState> {
        let wifi = self.answer(Kind::GuestPower)?;
        let seen = seen(Kind::GuestPower, wifi, "")?;
        let (now, refused) = match GuestValues::of(wifi) {
            Ok(now) => (Some(now), None),
            Err(why) => (None, Some(quiet(no_change(why)))),
        };
        let on = now.is_some_and(|now| now.on);
        Some(GuestState {
            seen,
            power: match refused {
                Some(why) => Offer {
                    on: None,
                    refusal: Some(why),
                },
                None => offer(Some(on), |on| Change::guest_power(wifi, on)),
            },
            time: now.and_then(|now| now.time),
            isolated: now.and_then(|now| now.isolated),
            limit: now.and_then(|now| now.limit).map(|limit| GuestLimitState {
                on: limit.on,
                down: limit.down,
                up: limit.up,
            }),
            only_while_off: on.then(|| quiet(text::GUEST_ON)),
        })
    }

    /// The password never gets here, and no change is made without one. So an empty one
    /// stands in for it, only to see whether the rest fits. This is never sent.
    fn mlo(&self) -> Option<MloState> {
        let reply = self.answer(Kind::Mlo)?;
        let mut whole = reply.clone();
        if let Some(mlo) = whole["mlo"].as_object_mut() {
            mlo.insert("password".into(), "".into());
        }
        let raw = RawReply::new(whole);
        let words = |all: Vec<&str>| all.into_iter().map(str::to_owned).collect::<Vec<_>>();
        let choices = words(pydeco::mlo_choices(reply).unwrap_or_default());
        let bands = reply["mlo"]["band"].as_array().into_iter().flatten();
        let bands = words(bands.filter_map(Value::as_str).collect());
        // Switched on without bands, it gets all of them.
        let with = if bands.len() < 2 { &choices } else { &bands };
        Some(MloState {
            seen: seen(Kind::Mlo, reply, "").unwrap_or_default(),
            power: offer(reply["mlo"]["enable"].as_bool(), |on| {
                Change::mlo(&raw, on, if on { with } else { &bands })
            }),
            bands,
            choices,
        })
    }

    fn eco(&self) -> Option<EcoState> {
        let reply = self.answer(Kind::EcoMode)?;
        Some(EcoState {
            seen: seen(Kind::EcoMode, reply, "").unwrap_or_default(),
            power: offer(reply["enable"].as_bool(), |on| Change::eco_mode(reply, on)),
        })
    }
}

/// The specification does not say under which key a mode has its name.
fn mode_name(mode: &Value) -> Option<String> {
    let name = ["name", "mode", "type", "id"]
        .iter()
        .find_map(|key| mode[*key].as_str().filter(|name| !name.is_empty()))?;
    let name = name.replace('_', " ");
    let mut letters = name.chars();
    let first = letters.next()?.to_uppercase();
    Some(first.chain(letters).collect())
}
