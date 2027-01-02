//! The gate for the changes that rule 1 of `CLAUDE.md` allows
//! (`docs/specifications/protocol/08-write-safety.md`). It is the same for every change;
//! `apply.rs` has the checks before one, and `offers.rs` what the pages may offer.
//!
//! One press of a button sends at most one change. A note is on the disk before it
//! goes out and stays until a read has shown the result, also after a restart.
//! Nothing here sends a change a second time or puts an old value back.

use pydeco::{Change, Kind, NoChange};
use serde_json::Value;

use super::*;
use crate::setting::{kind_of_note, needs_router_mode, patience};
use deco_core::session::{ChangeNote, Unclear};

mod apply;
mod offers;

pub use offers::{
    AppQosModeState, AppQosState, ClientState, ListState, Offer, RouteState, RoutesState,
    SettingState, SettingsState, UnitState,
};

/// While the old value is still there, it is read this often.
const LOOK_AGAIN: Duration = Duration::from_secs(5);

/// WSF-080, WSF-081: how the port is watched when the session ended.
const PORT_EVERY: Duration = Duration::from_secs(5);
const PORT_STAYS_OPEN: Duration = Duration::from_secs(25);
const PORT_LIMIT: Duration = Duration::from_secs(150);

pub(super) mod text {
    pub const WAITS: &str = "The last change has no clear result yet. Nothing was sent.";
    pub const NO_SESSION: &str = "Deco is not connected. Nothing was sent.";
    pub const NOT_READ: &str = "The Deco did not tell its settings. Nothing was sent.";
    pub const CHANGED_SINCE: &str = "The setting has changed in the meantime. Nothing was sent.";
    pub const UNKNOWN_FORM: &str =
        "The Deco describes this setting in a way this app does not know. Nothing was sent.";
    pub const LIGHT_OFF: &str = "The status light is off. Nothing was sent.";
    pub const ALREADY: &str = "It is set like this already. Nothing was sent.";
    pub const ACCESS_POINT: &str = "The Deco works as an access point, and then it does not have this setting. Nothing was sent.";
    pub const ISOLATED: &str = "At least one device is marked as isolated. Turning this on would cut it off from the others. Nothing was sent.";
    pub const ISOLATION_UNKNOWN: &str =
        "The Deco did not tell which devices are marked as isolated. Nothing was sent.";
    pub const GONE: &str = "It is not in the list of the Deco any more. Nothing was sent.";
    pub const OFFLINE: &str = "The device is offline. Nothing was sent.";
    pub const HAS_PRIORITY: &str = "The device has high priority at the moment, and this change could start its time again. Nothing was sent.";
    pub const NOT_ALLOWED: &str = "Deco does not send this value. Nothing was sent.";
    pub const OWN_NAME: &str = "This Deco has a name of your own. Only the TP-Link Deco app can put that back, so change it there. Nothing was sent.";
    pub const FULL: &str = "The list of the Deco is full. Nothing was sent.";
    pub const TAKEN: &str =
        "There is a route to this network or with this name already. Nothing was sent.";
    pub const PUBLIC: &str = "Deco only changes routes to private networks behind another device at home. Nothing was sent.";
    pub const NOT_NOTED: &str = "Deco could not save its note. Nothing was sent.";

    pub const DONE: &str = "Done. The Deco shows the new setting.";
    pub const CHECKING: &str = "The change was sent. Its result is read as soon as the Deco answers. It is not sent again.";
    pub const NOT_APPLIED: &str = "The Deco still has the old setting.";
    pub const DIFFERENT: &str = "The Deco now has other settings than the ones that were sent.";
    pub const RESULT_NOT_READ: &str = "The Deco did not tell whether it took the change.";
    pub const OTHER_ROUTER: &str =
        "Another Deco answered than the one that got the change, so its result is not known.";
    pub const RECORD: &str =
        "Deco could not read its own notes. A change may have been sent before.";
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct SettingChange {
    /// The name of the change. Empty for one that this version does not know.
    pub kind: String,
    /// The device or Deco that it is for.
    pub target: String,
    /// For a change that is a switch.
    pub setting: Option<Setting>,
    /// Where the user put that switch.
    pub on: bool,
    pub since_ms: u64,
    pub stage: ChangeStage,
    pub text: String,
    pub before: String,
    pub wanted: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ChangeStage {
    /// Sent, and not read back yet.
    Checking,
    Done,
    /// The Deco said no.
    Refused,
    /// Blocks every other change until the user has looked at it.
    Unclear,
}

#[derive(Default)]
pub(super) struct Changes {
    /// The last change of this run that ended clearly.
    last: Option<SettingChange>,
    /// When the change without a result went out, if that was in this run.
    sent: Option<Instant>,
    port: Option<PortWatch>,
    /// The next read of a result that was not there yet, and the last one.
    look: Option<Look>,
}

struct Look {
    next: Instant,
    until: Instant,
}

struct PortWatch {
    next: Instant,
    was_closed: bool,
}

impl Changes {
    pub fn next_look(&self) -> Option<Instant> {
        self.port.as_ref().map(|port| port.next)
    }

    /// Somebody else decides about the next sign-in now.
    pub fn stop_watching(&mut self) {
        self.port = None;
        self.sent = None;
        self.look = None;
    }
}

impl<C: Connector, S: RecordStore + Send + 'static, U: Shell> Task<C, S, U> {
    /// `seen` is the answer that the user had on the screen. An error means that
    /// nothing was sent. `Ok` says nothing about the result: see [`SettingsState`].
    pub(super) async fn change(&mut self, setting: Setting, on: bool, seen: &Value) -> Answer {
        self.may_change()?;
        let change = self.checked_change(setting, on, seen).await;
        self.send_change(change).await
    }

    fn may_change(&self) -> Answer {
        if self.rules.change().is_some() {
            return Err(text::WAITS);
        }
        // A change never causes a sign-in.
        let open = self.link.as_ref().is_some_and(|link| link.lost().is_none());
        if !open || self.settling || self.wanted.is_some() || self.away {
            return Err(text::NO_SESSION);
        }
        Ok(())
    }

    /// The only place where a change goes out.
    async fn send_change(&mut self, change: Result<Change, &'static str>) -> Answer {
        if change.is_err() {
            self.show();
        }
        let change = change?;
        let Some(host_key) = self.rules.trusted_key() else {
            return Err(text::NO_SESSION);
        };
        let note = ChangeNote {
            since_ms: unix_ms(),
            host_key: host_key.to_owned(),
            read: change.kind().read().name().into(),
            kind: change.kind().name().into(),
            target: change.target().into(),
            before: change.before().clone(),
            wanted: change.wanted().clone(),
            unclear: None,
        };
        let Some(link) = &mut self.link else {
            return Err(text::NO_SESSION);
        };
        self.rules
            .change_goes_out(note)
            .map_err(|_| text::NOT_NOTED)?;
        self.changes.last = None;
        let started = Instant::now();
        self.changes.sent = Some(now());
        let result = link.change(&change).await;
        self.rules.request_ended(now(), result.is_ok());
        let said = match &result {
            Ok(()) => "accepted".to_owned(),
            Err(error) => error.to_string(),
        };
        self.log(LogEntry {
            endpoint: format!("change 0x{:04X}", change.opcode()),
            note: format!("{said} · {}", took(started.elapsed())),
            ok: result.is_ok(),
        });
        match result {
            Err(ReadError::ErrorCode { code, .. }) => {
                let text =
                    format!("The Deco refused the change (error {code}). It has the old setting.");
                self.end_change(ChangeStage::Refused, text);
            }
            Err(ReadError::Lost(lost)) => {
                self.drop_link(lost);
            }
            // Accepted is not applied, and silence is not refused (WSF-003, WSF-004).
            Ok(()) | Err(_) => self.read_result().await,
        }
        self.show();
        Ok(())
    }

    /// Fresh reads, and the change that fits them. The setting itself comes last, so
    /// that nothing happens between its read and the change.
    async fn checked_change(
        &mut self,
        setting: Setting,
        on: bool,
        seen: &Value,
    ) -> Result<Change, &'static str> {
        if needs_router_mode(setting.kind()) && self.is_access_point() {
            return Err(text::ACCESS_POINT);
        }
        if setting == Setting::ClientIsolation && on {
            self.nobody_is_isolated().await?;
        }
        if !self.fetch(setting.read()).await {
            return Err(text::NOT_READ);
        }
        let reply = self.cache.reply(setting.read().name());
        let reply = reply.ok_or(text::NOT_READ)?;
        if reply != seen {
            return Err(text::CHANGED_SINCE);
        }
        setting.change(reply, on).map_err(no_change)
    }

    fn is_access_point(&self) -> bool {
        let mode = self.cache.net().mode.workmode.to_ascii_lowercase();
        mode == "ap" || mode.contains("access")
    }

    /// WCT-039: the switch for the network must not cut off devices that the user did
    /// not choose.
    async fn nobody_is_isolated(&mut self) -> Result<(), &'static str> {
        if !self.fetch(Read::ClientList).await {
            return Err(text::ISOLATION_UNKNOWN);
        }
        let reply = self.cache.reply(Read::ClientList.name());
        let clients = reply.and_then(|reply| reply["client_list"].as_array());
        let clients = clients.ok_or(text::ISOLATION_UNKNOWN)?;
        for client in clients {
            match client["enable_isolation"].as_bool() {
                Some(false) => {}
                Some(true) => return Err(text::ISOLATED),
                None => return Err(text::ISOLATION_UNKNOWN),
            }
        }
        Ok(())
    }

    /// Whether a change of any run still waits for a read.
    pub(super) fn result_awaited(&self) -> bool {
        self.rules.change().is_some_and(|it| it.unclear.is_none())
    }

    /// When the link can tell the result of a change.
    pub(super) fn next_read_of_result(&self) -> Option<Instant> {
        if !self.result_awaited() || self.link.is_none() || self.settling {
            return None;
        }
        Some(
            self.changes
                .look
                .as_ref()
                .map_or_else(now, |look| look.next),
        )
    }

    pub(super) fn result_due(&self) -> bool {
        self.next_read_of_result().is_some_and(|at| at <= now())
    }

    /// Reads once and compares all that the change is about (WSF-080 to WSF-087). Until
    /// the wanted value is there, the task comes back and does other work meanwhile.
    /// Without a link the note stays, and the next session comes back here.
    pub(super) async fn read_result(&mut self) {
        let Some(note) = self.rules.change().cloned() else {
            return;
        };
        if self.rules.trusted_key() != Some(note.host_key.as_str()) {
            return self.unclear(Unclear::OtherRouter);
        }
        // A note of a newer version about something this one does not know.
        let Some(kind) = kind_of_note(&note.kind, &note.read) else {
            return self.unclear(Unclear::NotRead);
        };
        let first = || now() + patience(kind);
        let until = self.changes.look.take().map_or_else(first, |it| it.until);
        let why = if self.fetch(kind.read()).await {
            let reply = self.cache.reply(kind.read().name());
            match reply.and_then(|reply| kind.view(reply, &note.target)) {
                Some(now) if kind.shows(&now, &note.wanted) => {
                    return self.end_change(ChangeStage::Done, text::DONE.into());
                }
                Some(now) if kind.shows(&now, &note.before) => Unclear::NotApplied,
                // Another value may be one on the way to the wanted one.
                _ => Unclear::Different,
            }
        } else if self.link.is_none() {
            return;
        } else {
            Unclear::NotRead
        };
        let next = now() + LOOK_AGAIN;
        if next > until {
            self.unclear(why);
        } else {
            self.changes.look = Some(Look { next, until });
        }
    }

    fn end_change(&mut self, stage: ChangeStage, text: String) {
        let note = self.rules.change().cloned();
        self.changes.last = note.map(|note| setting_change(&note, stage, text));
        self.changes.stop_watching();
        if self.rules.change_ended().is_err() {
            self.not_stored();
        }
    }

    fn unclear(&mut self, why: Unclear) {
        self.changes.stop_watching();
        if self.rules.change_unclear(why).is_err() {
            self.not_stored();
        }
    }

    fn not_stored(&mut self) {
        self.log(LogEntry {
            endpoint: "change".into(),
            note: super::text::NOT_STORED.into(),
            ok: false,
        });
    }

    /// The session ended after a change of this run. Its result needs one sign-in,
    /// which must not meet a port that is about to close.
    pub(super) fn watch_port(&mut self) {
        if !self.result_awaited() {
            return;
        }
        self.changes.look = None;
        self.changes.port = self.changes.sent.map(|_| PortWatch {
            next: now() + PORT_EVERY,
            was_closed: false,
        });
    }

    /// Looks at the port without signing in, and signs in once when it is ready.
    pub(super) async fn look_at_port(&mut self) {
        let due = self.changes.next_look().is_some_and(|at| at <= now());
        let (true, Some(sent), Some(login)) = (due, self.changes.sent, &self.login) else {
            return;
        };
        let open = self.router.check_port(&login.host).await.is_ok();
        let now = now();
        let Some(port) = &mut self.changes.port else {
            return;
        };
        if open && (port.was_closed || now >= sent + PORT_STAYS_OPEN) {
            self.changes.stop_watching();
            if self.allowed_soon(Asked::User).is_ok() {
                self.wanted = Some(Asked::User);
            }
            self.show();
        } else if now >= sent + PORT_LIMIT {
            // The next refresh or the user connects, and then the result is read.
            self.changes.stop_watching();
            self.show();
        } else {
            port.was_closed |= !open;
            port.next = now + PORT_EVERY;
        }
    }

    fn last_change(&self) -> Option<SettingChange> {
        let waiting = self.rules.change().map(|note| {
            let (stage, text) = match note.unclear {
                None => (ChangeStage::Checking, text::CHECKING),
                Some(why) => (ChangeStage::Unclear, unclear_text(why)),
            };
            setting_change(note, stage, text.into())
        });
        waiting.or_else(|| self.changes.last.clone())
    }
}

/// As text, because the page would turn 1320.0 into 1320.
fn word_for_word(reply: &Value) -> String {
    format!("{reply:#}")
}

fn setting_change(note: &ChangeNote, stage: ChangeStage, text: String) -> SettingChange {
    let values = |value: &Value| match value {
        Value::Null => String::new(),
        value => word_for_word(value),
    };
    let kind = kind_of_note(&note.kind, &note.read);
    let setting = kind.and_then(Setting::of_kind);
    let on = setting.and_then(|it| it.value(&note.wanted));
    SettingChange {
        kind: kind.map(Kind::name).unwrap_or_default().into(),
        target: note.target.clone(),
        setting,
        on: on.unwrap_or_default(),
        since_ms: note.since_ms,
        stage,
        text,
        before: values(&note.before),
        wanted: values(&note.wanted),
    }
}

fn no_change(why: NoChange) -> &'static str {
    match why {
        NoChange::UnknownForm => text::UNKNOWN_FORM,
        NoChange::LightOff => text::LIGHT_OFF,
        NoChange::Nothing => text::ALREADY,
        NoChange::Gone => text::GONE,
        NoChange::Offline => text::OFFLINE,
        NoChange::HasPriority => text::HAS_PRIORITY,
        NoChange::NotAllowed => text::NOT_ALLOWED,
        NoChange::OwnName => text::OWN_NAME,
        NoChange::Full => text::FULL,
        NoChange::Taken => text::TAKEN,
        NoChange::PublicDestination => text::PUBLIC,
    }
}

fn unclear_text(why: Unclear) -> &'static str {
    match why {
        Unclear::NotApplied => text::NOT_APPLIED,
        Unclear::Different => text::DIFFERENT,
        Unclear::NotRead => text::RESULT_NOT_READ,
        Unclear::OtherRouter => text::OTHER_ROUTER,
        Unclear::RecordUnreadable => text::RECORD,
    }
}
