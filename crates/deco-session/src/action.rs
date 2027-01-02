//! The changes that a page can ask for, as it sends them, and how sure the user has
//! to be. `pydeco` makes the body; the gate is `session/changes.rs`.

use serde::Deserialize;

use crate::Setting;

pub const WRONG_WORD: &str = "Type the word that is shown. Nothing was sent.";

/// One press of a button.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, ts_rs::TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct ChangeRequest {
    pub action: ChangeAction,
    /// What was on the screen, as `setting_state` gave it. For a switch this is the
    /// answer of the Deco, and for everything else its fingerprint.
    pub seen: String,
}

/// Every change of rule 1 in `CLAUDE.md`. There is none for a number or a body.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, ts_rs::TS)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[ts(export)]
pub enum ChangeAction {
    ToggleSetting {
        setting: Setting,
        on: bool,
    },
    ClientRename {
        mac: String,
        name: String,
    },
    ClientMesh {
        mac: String,
        enabled: bool,
    },
    ClientIsolate {
        mac: String,
        enabled: bool,
    },
    /// On is one hour.
    ClientPriority {
        mac: String,
        enabled: bool,
    },
    /// Ties the device to the Deco and band that it uses now, or lets it choose.
    ClientLinkPriority {
        mac: String,
        pin_current: bool,
        confirm_word: Option<String>,
    },
    ClientBlock {
        mac: String,
    },
    ClientUnblock {
        mac: String,
    },
    UnitLocation {
        device_id: String,
        preset: String,
    },
    ReservationAdd {
        mac: String,
        ip: String,
    },
    ReservationEdit {
        mac: String,
        old_ip: String,
        new_ip: String,
    },
    ReservationRemove {
        mac: String,
    },
    StaticRouteAdd {
        name: String,
        network: String,
        mask: String,
        gateway: String,
    },
    StaticRouteEdit {
        id: String,
        name: String,
        network: String,
        mask: String,
        gateway: String,
        enable: bool,
    },
    StaticRouteRemove {
        id: String,
    },
    AppQosDisable,
    /// One for each mode, in the order of `setting_state`.
    AppQosModes {
        modes: Vec<AppQosModeEdit>,
    },
    /// With 1024 for 1 Mbps.
    QosBandwidth {
        downstream_kbps: u64,
        upstream_kbps: u64,
        confirm_word: String,
    },
    GuestEnable {
        enabled: bool,
    },
    GuestDuration {
        seconds: i64,
    },
    GuestIsolation {
        enabled: bool,
    },
    /// With 1000 for 1 Mbps. -1 is no limit.
    GuestBandwidth {
        enable: bool,
        downstream_kbps: i64,
        upstream_kbps: i64,
    },
    MloUpdate {
        enabled: bool,
        bands: Vec<String>,
    },
    EcoMode {
        enabled: bool,
        confirm_word: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, ts_rs::TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct AppQosModeEdit {
    pub selected: bool,
    pub priority: String,
}

impl ChangeAction {
    /// What the user has to do first, and the word that the page sent along.
    pub fn confirmation(&self) -> (Confirm, Option<&str>) {
        let level = match self {
            Self::ToggleSetting { setting, on } => match setting {
                Setting::FastRoaming | Setting::Beamforming => Confirm::Dialog,
                Setting::MonthlyReport if !on => Confirm::Dialog,
                _ => Confirm::OnePress,
            },
            Self::ClientLinkPriority {
                pin_current: true,
                confirm_word,
                ..
            } => return (Confirm::Word("PIN"), confirm_word.as_deref()),
            Self::QosBandwidth { confirm_word, .. } => {
                return (Confirm::Word("QOS"), Some(confirm_word));
            }
            Self::EcoMode { confirm_word, .. } => {
                return (Confirm::Word("ECO"), Some(confirm_word));
            }
            Self::ClientLinkPriority { .. }
            | Self::ClientIsolate { enabled: true, .. }
            | Self::ClientBlock { .. }
            | Self::GuestEnable { .. }
            | Self::GuestDuration { .. }
            | Self::GuestIsolation { .. }
            | Self::GuestBandwidth { .. }
            | Self::MloUpdate { .. } => Confirm::Dialog,
            _ => Confirm::OnePress,
        };
        (level, None)
    }
}

/// What the user has to do before a change goes out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirm {
    OnePress,
    /// The page asks first.
    Dialog,
    /// The user types this word, and it is checked here (WSF-032).
    Word(&'static str),
}

impl Confirm {
    pub fn check(self, typed: Option<&str>) -> Result<(), &'static str> {
        match self {
            Self::OnePress | Self::Dialog => Ok(()),
            Self::Word(word) => match typed {
                Some(typed) if typed.trim().eq_ignore_ascii_case(word) => Ok(()),
                _ => Err(WRONG_WORD),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn a_word_is_checked_here() {
        let word = Confirm::Word("ECO");
        assert_eq!(word.check(Some(" eco ")), Ok(()));
        for typed in [None, Some(""), Some("PIN"), Some("ECO ECO")] {
            assert_eq!(word.check(typed), Err(WRONG_WORD), "{typed:?}");
        }
        assert_eq!(Confirm::OnePress.check(None), Ok(()));
        assert_eq!(Confirm::Dialog.check(None), Ok(()));
    }

    fn parse(value: Value) -> Option<ChangeRequest> {
        serde_json::from_value(value).ok()
    }

    /// There is no way to name a number or a body.
    #[test]
    fn only_listed_actions_are_understood() {
        let action = json!({ "kind": "toggle_setting", "setting": "upnp", "on": false });
        assert!(parse(json!({ "action": action, "seen": "{}" })).is_some());
        for action in [
            json!({ "kind": "raw", "opcode": 0x401D }),
            json!({ "kind": "toggle_setting", "setting": "firmware", "on": true }),
            json!({ "kind": "toggle_setting", "setting": "upnp", "on": true, "opcode": 1 }),
            json!({ "kind": "toggle_setting", "setting": "upnp", "on": "true" }),
            json!({ "opcode": 0x424B, "params": {} }),
        ] {
            let request = json!({ "action": action, "seen": "{}" });
            assert_eq!(parse(request), None, "{action}");
        }
        assert_eq!(parse(json!({ "action": action })), None);
        let more = json!({ "action": action, "seen": "{}", "params": {} });
        assert_eq!(parse(more), None);
    }
}
