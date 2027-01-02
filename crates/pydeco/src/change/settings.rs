//! The settings of the whole network that are one switch, and the place of a Deco.

use serde_json::{Value, json};

use super::{Change, Kind, Made, NoChange};

/// The names that the router offers and that were tried (WCT-120).
pub const LOCATIONS: [&str; 10] = [
    "bedroom",
    "hallway",
    "kitchen",
    "living_room",
    "master_bedroom",
    "office",
    "study",
    "basement",
    "family_room",
    "study_room",
];

/// A complete answer to `0x401A` in one of the two known forms.
struct Light {
    on: bool,
    night_mode: bool,
    begin: u64,
    end: u64,
}

impl Light {
    fn of(reply: &Value) -> Result<Self, NoChange> {
        // Whole numbers, and text on some models (RD-080).
        let minute = |key: &str| {
            let minute = match &reply[key] {
                Value::String(text) => text.parse().ok(),
                value => value.as_u64(),
            };
            minute.filter(|minute| *minute < 24 * 60)
        };
        let (Some(on), Some(night_mode), Some(begin), Some(end)) = (
            reply["enable"].as_bool(),
            reply["enable_night_mode"].as_bool(),
            minute("time_begin"),
            minute("time_end"),
        ) else {
            return Err(NoChange::UnknownForm);
        };
        // Newer firmware has two keys more. They are sent back in the state that was
        // seen, and no other.
        let newer = reply.get("schedule").is_some();
        let as_seen = reply["led_individual_control"] == false && reply["schedule"] == json!([]);
        let keys = reply.as_object().map_or(0, serde_json::Map::len);
        if (newer && !as_seen) || keys != if newer { 6 } else { 4 } {
            return Err(NoChange::UnknownForm);
        }
        Ok(Self {
            on,
            night_mode,
            begin,
            end,
        })
    }
}

impl Change {
    /// Night mode of the status light, `0x401B`. `reply` is a fresh answer to
    /// `0x401A`. The body repeats all of it (WCT-123).
    pub fn night_mode(reply: &Value, on: bool) -> Made {
        let light = Light::of(reply)?;
        if light.begin == light.end {
            return Err(NoChange::UnknownForm);
        }
        if !light.on {
            return Err(NoChange::LightOff);
        }
        if light.night_mode == on {
            return Err(NoChange::Nothing);
        }
        let mut params = reply.clone();
        params["enable_night_mode"] = on.into();
        Ok(Self::whole(Kind::NightMode, reply, params))
    }

    /// The status light itself, `0x401B`. Off also ends night mode, because its flag
    /// would stay set otherwise (WCT-123).
    pub fn led_power(reply: &Value, on: bool) -> Made {
        if Light::of(reply)?.on == on {
            return Err(NoChange::Nothing);
        }
        let mut params = reply.clone();
        params["enable"] = on.into();
        if !on {
            params["enable_night_mode"] = false.into();
        }
        Ok(Self::whole(Kind::LedPower, reply, params))
    }

    /// Fast roaming (802.11r), `0x4209`. Wi-Fi drops for a short time.
    pub fn fast_roaming(reply: &Value, on: bool) -> Made {
        Self::switch(Kind::FastRoaming, reply, on)
    }

    /// Beamforming, `0x421C`. Wi-Fi drops for a short time.
    pub fn beamforming(reply: &Value, on: bool) -> Made {
        Self::switch(Kind::Beamforming, reply, on)
    }

    /// The isolation switch of the whole network, `0x4303`. Whether a device would be
    /// cut off by it is for the caller to check (WCT-039).
    pub fn client_isolation(reply: &Value, on: bool) -> Made {
        Self::switch(Kind::ClientIsolation, reply, on)
    }

    /// `0x424B`.
    pub fn upnp(reply: &Value, on: bool) -> Made {
        Self::switch(Kind::Upnp, reply, on)
    }

    /// The SIP helper, `0x421E`.
    pub fn sip_alg(reply: &Value, on: bool) -> Made {
        Self::switch(Kind::SipAlg, reply, on)
    }

    /// `0x4223`. Off may delete the reports that are there (WCT-133).
    pub fn monthly_report(reply: &Value, on: bool) -> Made {
        Self::switch(Kind::MonthlyReport, reply, on)
    }

    /// A setting whose reply and body are both exactly `{enable}`.
    fn switch(kind: Kind, reply: &Value, on: bool) -> Made {
        let now = reply["enable"].as_bool().ok_or(NoChange::UnknownForm)?;
        if *reply != json!({ "enable": now }) {
            return Err(NoChange::UnknownForm);
        }
        if now == on {
            return Err(NoChange::Nothing);
        }
        Ok(Self::whole(kind, reply, json!({ "enable": on })))
    }

    /// A body that the next reply repeats.
    fn whole(kind: Kind, reply: &Value, params: Value) -> Self {
        let wanted = params.clone();
        Self::new(kind, String::new(), params, reply.clone(), wanted)
    }

    /// The place of one Deco, `0x4003`. `units` is a fresh answer to `0x400F`.
    pub fn unit_location(units: &Value, device_id: &str, place: &str) -> Made {
        let before = location(units, device_id).ok_or(NoChange::Gone)?;
        if !LOCATIONS.contains(&place) {
            return Err(NoChange::NotAllowed);
        }
        let now = before["nickname"].as_str().ok_or(NoChange::UnknownForm)?;
        if now == place {
            return Err(NoChange::Nothing);
        }
        if !LOCATIONS.contains(&now) {
            return Err(NoChange::OwnName);
        }
        let params = json!({ "device_id": before["device_id"], "nickname": place });
        let wanted = params.clone();
        Ok(Self::new(
            Kind::UnitLocation,
            device_id.to_owned(),
            params,
            before,
            wanted,
        ))
    }
}

pub(super) fn location(units: &Value, device_id: &str) -> Option<Value> {
    let all = units["device_list"].as_array()?;
    let unit = all
        .iter()
        .find(|unit| !device_id.is_empty() && unit["device_id"] == device_id)?;
    Some(json!({ "device_id": unit["device_id"], "nickname": unit["nickname"] }))
}
