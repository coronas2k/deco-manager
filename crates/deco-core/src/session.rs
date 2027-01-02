//! When the app may sign in, and every reason to stay away. No timer runs here:
//! the caller passes the time, and does what the answers say.
//!
//! The rules follow `04-session-lifecycle.md`. Three differ on purpose:
//!
//! - The user unlocks by typing the password again, which makes one attempt. The
//!   lock is removed only when the router accepts it, so an attempt that never
//!   reached the router leaves the lock in place.
//! - A pause lasts until the user ends it. It does not run out after 10 minutes.
//! - A changed key is shown before the lock. Both exist together only when the
//!   user typed the password and the router then showed another key.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Time between the start or end of one attempt and the next one.
pub const SPACING: Duration = Duration::from_secs(5);
/// Time between two attempts at a router that does not answer, unless the user
/// asks for one.
const UNREACHABLE_PAUSE: Duration = Duration::from_secs(30);
/// A link without a request is closed after this time.
const IDLE_LIMIT: Duration = Duration::from_secs(2 * 60);
const FIRST_BACK_OFF: Duration = Duration::from_secs(30);
const LONGEST_BACK_OFF: Duration = Duration::from_secs(10 * 60);

/// What has to survive a restart. Holds no secret.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub lock: Option<Lock>,
    /// Set while a password is on its way to the router. A start that finds it
    /// does not know how that login ended, so it counts as a lock.
    pub login_started_ms: Option<u64>,
    /// The trusted host key of each router address.
    pub trusted_keys: BTreeMap<String, String>,
    /// A change of the router whose result is not known or not clear. It
    /// blocks every other change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<ChangeNote>,
}

/// Written before a change goes out (WSF-041). While it exists, no other change
/// is sent. Holds no secret.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeNote {
    pub since_ms: u64,
    /// The router that got it.
    pub host_key: String,
    /// The read that shows the setting. Without it, the note is about the light.
    #[serde(default = "light")]
    pub read: String,
    /// The name of the change. Notes of version 0.2.0 have none: there, every read
    /// belonged to one change.
    #[serde(default)]
    pub kind: String,
    /// The device or Deco that it is for.
    #[serde(default)]
    pub target: String,
    pub before: Value,
    pub wanted: Value,
    /// For a change that makes Wi-Fi drop: on which bands the main network was on.
    /// It has to be the same afterwards (WSF-084).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_wifi: Option<Value>,
    /// Why the user has to look at it. `None`: a read has to show the result.
    pub unclear: Option<Unclear>,
}

fn light() -> String {
    "led_schedule".into()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unclear {
    /// The router still had the old values.
    NotApplied,
    /// Neither the old values nor the wanted ones.
    Different,
    /// The router did not tell its values.
    NotRead,
    /// The change itself may have worked, but the main network is not as before.
    MainWifi,
    /// Another router answered.
    OtherRouter,
    /// The record could not be read, so it might have held a note.
    RecordUnreadable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lock {
    pub reason: LockReason,
    pub since_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockReason {
    /// The router refused the password.
    Rejected,
    /// The connection ended before the router said yes or no.
    Uncertain,
    /// The app stopped during a login.
    Interrupted,
    /// The record could not be read, so it might have held a lock.
    RecordUnreadable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageError;

/// Where the [`Record`] lives. `save` returns only when the record would survive
/// a power failure.
pub trait RecordStore {
    /// `None` when nothing was ever saved.
    fn load(&self) -> Result<Option<Record>, StorageError>;
    fn save(&self, record: &Record) -> Result<(), StorageError>;
}

/// Who wants to use the router.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// The user typed the password and pressed Connect.
    TypedPassword,
    /// The user asked for a connection with the login the app already has.
    User,
    /// A refresh.
    Refresh,
}

/// Why no login is allowed now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Locked(LockReason),
    HostKeyChanged,
    Paused,
    /// The TP-Link app has the router's only session.
    SessionTaken {
        until: Instant,
    },
    /// Too soon after the last attempt.
    TooSoon {
        until: Instant,
    },
}

/// What is shown. `Disconnected` is healthy: the next request connects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    HostKeyChanged,
    Locked(LockReason),
    Paused,
    SessionTaken { until: Instant },
    Connected,
    Unreachable,
    Unsupported,
    Disconnected,
}

/// How one login attempt ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome<'a> {
    SignedIn,
    /// The router accepted the password, but another client has the session.
    SessionTaken,
    /// The router accepted the password, but the session did not start.
    AcceptedOnly,
    Rejected,
    /// The connection ended or went silent after the password was sent.
    Uncertain,
    HostKeyChanged {
        seen: &'a str,
    },
    NoAnswer,
    Unsupported,
    /// Any other failure before the password was sent.
    NotSent,
}

/// How a link ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkEnd {
    /// Another client has the session now.
    SessionTaken,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrustError {
    /// No key waits for a decision, or another one than the user saw.
    NotThisKey,
    Storage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Problem {
    Unreachable,
    Unsupported,
}

pub struct Session<S> {
    store: S,
    record: Record,
    /// Key of the router in `record.trusted_keys`.
    address: String,
    /// A key that differs from the trusted one and waits for the user. It is
    /// lost at a restart; the next attempt then meets it again.
    seen_key: Option<String>,
    paused: bool,
    taken_until: Option<Instant>,
    next_back_off: Duration,
    last_attempt: Option<Instant>,
    problem: Option<Problem>,
    /// End of the last request on the open link. `None` without a link.
    last_request: Option<Instant>,
}

impl<S: RecordStore> Session<S> {
    pub fn new(store: S, now_ms: u64) -> Self {
        let mut record = match store.load() {
            Ok(record) => record.unwrap_or_default(),
            Err(StorageError) => Record {
                lock: Some(Lock {
                    reason: LockReason::RecordUnreadable,
                    since_ms: now_ms,
                }),
                change: Some(ChangeNote {
                    since_ms: now_ms,
                    host_key: String::new(),
                    read: light(),
                    kind: String::new(),
                    target: String::new(),
                    before: Value::Null,
                    wanted: Value::Null,
                    main_wifi: None,
                    unclear: Some(Unclear::RecordUnreadable),
                }),
                ..Record::default()
            },
        };
        // The marker itself stays until a login has a known outcome.
        if let (None, Some(since_ms)) = (&record.lock, record.login_started_ms) {
            record.lock = Some(Lock {
                reason: LockReason::Interrupted,
                since_ms,
            });
        }
        Self {
            store,
            record,
            address: String::new(),
            seen_key: None,
            paused: false,
            taken_until: None,
            next_back_off: FIRST_BACK_OFF,
            last_attempt: None,
            problem: None,
            last_request: None,
        }
    }

    /// Aims at a router. What was learned about another address is dropped; the
    /// lock, the back-off and the time between attempts apply to every address.
    pub fn aim_at(&mut self, address: &str) {
        let address = address.trim().to_lowercase();
        if self.address != address {
            self.address = address;
            self.seen_key = None;
            self.problem = None;
        }
    }

    pub fn state(&self, now: Instant) -> State {
        if self.seen_key.is_some() {
            State::HostKeyChanged
        } else if let Some(lock) = &self.record.lock {
            State::Locked(lock.reason)
        } else if self.paused {
            State::Paused
        } else if let Some(until) = self.taken(now) {
            State::SessionTaken { until }
        } else if self.last_request.is_some() {
            State::Connected
        } else {
            match self.problem {
                Some(Problem::Unreachable) => State::Unreachable,
                Some(Problem::Unsupported) => State::Unsupported,
                None => State::Disconnected,
            }
        }
    }

    /// Whether a login may start now. Nothing may be sent after a refusal.
    pub fn may_sign_in(&self, now: Instant, asked: Asked) -> Result<(), Refusal> {
        if let Some(lock) = &self.record.lock
            && asked != Asked::TypedPassword
        {
            return Err(Refusal::Locked(lock.reason));
        }
        if self.seen_key.is_some() {
            return Err(Refusal::HostKeyChanged);
        }
        if self.paused {
            return Err(Refusal::Paused);
        }
        if let Some(until) = self.taken(now) {
            return Err(Refusal::SessionTaken { until });
        }
        let pause = match (asked, self.problem) {
            (Asked::Refresh, Some(_)) => UNREACHABLE_PAUSE,
            _ => SPACING,
        };
        match self.last_attempt.map(|at| at + pause) {
            Some(until) if until > now => Err(Refusal::TooSoon { until }),
            _ => Ok(()),
        }
    }

    pub fn attempt_started(&mut self, now: Instant) {
        self.last_attempt = Some(now);
        self.problem = None;
    }

    /// Call it directly before the password goes out. After an error it must not.
    pub fn password_goes_out(&mut self, now_ms: u64) -> Result<(), StorageError> {
        let marked = Record {
            login_started_ms: Some(now_ms),
            ..self.record.clone()
        };
        self.store.save(&marked)?;
        self.record = marked;
        Ok(())
    }

    /// `host_key` is the key the router showed, if it got that far. Returns an
    /// error when the result could not be saved: then the next start is locked.
    pub fn attempt_ended(
        &mut self,
        now: Instant,
        now_ms: u64,
        outcome: Outcome<'_>,
        host_key: Option<&str>,
    ) -> Result<(), StorageError> {
        self.last_attempt = Some(now);
        self.last_request = None;
        match outcome {
            Outcome::SignedIn => {
                self.last_request = Some(now);
                self.accepted(host_key)
            }
            Outcome::SessionTaken => {
                self.back_off(now);
                self.accepted(host_key)
            }
            Outcome::AcceptedOnly => self.accepted(host_key),
            Outcome::Rejected => self.lock(LockReason::Rejected, now_ms),
            Outcome::Uncertain => self.lock(LockReason::Uncertain, now_ms),
            Outcome::HostKeyChanged { seen } => {
                self.seen_key = Some(seen.to_owned());
                self.clear_marker()
            }
            Outcome::NoAnswer => {
                self.problem = Some(Problem::Unreachable);
                self.clear_marker()
            }
            Outcome::Unsupported => {
                self.problem = Some(Problem::Unsupported);
                self.clear_marker()
            }
            Outcome::NotSent => self.clear_marker(),
        }
    }

    /// A request on the open link is over.
    pub fn request_ended(&mut self, now: Instant, succeeded: bool) {
        self.last_request = Some(now);
        if succeeded {
            self.next_back_off = FIRST_BACK_OFF;
        }
    }

    /// When the open link has to be closed, unless a request comes first.
    pub fn idle_until(&self) -> Option<Instant> {
        self.last_request.map(|at| at + IDLE_LIMIT)
    }

    pub fn link_ended(&mut self, now: Instant, end: LinkEnd) {
        self.last_request = None;
        if end == LinkEnd::SessionTaken {
            self.back_off(now);
        }
    }

    pub fn pause(&mut self) {
        self.paused = true;
    }

    /// Ends the user's own pause and nothing else.
    pub fn resume(&mut self) {
        self.paused = false;
    }

    pub fn trusted_key(&self) -> Option<&str> {
        self.record
            .trusted_keys
            .get(&self.address)
            .map(String::as_str)
    }

    /// The key that waits for the user.
    pub fn seen_key(&self) -> Option<&str> {
        self.seen_key.as_deref()
    }

    /// `fingerprint` is the one the user saw.
    pub fn trust(&mut self, fingerprint: &str) -> Result<(), TrustError> {
        if self.seen_key() != Some(fingerprint) {
            return Err(TrustError::NotThisKey);
        }
        let mut record = self.record.clone();
        record
            .trusted_keys
            .insert(self.address.clone(), fingerprint.to_owned());
        self.store.save(&record).map_err(|_| TrustError::Storage)?;
        self.record = record;
        self.seen_key = None;
        Ok(())
    }

    pub fn change(&self) -> Option<&ChangeNote> {
        self.record.change.as_ref()
    }

    /// Call it directly before a change goes out. After an error it must not.
    pub fn change_goes_out(&mut self, note: ChangeNote) -> Result<(), StorageError> {
        if self.record.change.is_some() {
            return Err(StorageError);
        }
        self.save_change(Some(note))
    }

    /// The result is known: the router refused the change, or a read showed it.
    /// If this cannot be saved, the next start reads the result once more.
    pub fn change_ended(&mut self) -> Result<(), StorageError> {
        let saved = self.save_change(None);
        self.record.change = None;
        saved
    }

    /// Only the user can end this. If it cannot be saved, the next start reads the
    /// result once more.
    pub fn change_unclear(&mut self, why: Unclear) -> Result<(), StorageError> {
        if let Some(note) = &mut self.record.change {
            note.unclear = Some(why);
        }
        self.store.save(&self.record)
    }

    /// `since_ms` is that of the change the user looked at (WSF-111).
    pub fn forgive_change(&mut self, since_ms: u64) -> Result<(), StorageError> {
        match self.change() {
            Some(note) if note.unclear.is_some() && note.since_ms == since_ms => {
                self.save_change(None)
            }
            _ => Ok(()),
        }
    }

    fn save_change(&mut self, change: Option<ChangeNote>) -> Result<(), StorageError> {
        let record = Record {
            change,
            ..self.record.clone()
        };
        self.store.save(&record)?;
        self.record = record;
        Ok(())
    }

    fn taken(&self, now: Instant) -> Option<Instant> {
        self.taken_until.filter(|until| *until > now)
    }

    fn back_off(&mut self, now: Instant) {
        self.taken_until = Some(now + self.next_back_off);
        self.next_back_off = (self.next_back_off * 2).min(LONGEST_BACK_OFF);
    }

    /// The app goes on when this cannot be saved, because the password was right.
    fn accepted(&mut self, host_key: Option<&str>) -> Result<(), StorageError> {
        self.record.lock = None;
        self.record.login_started_ms = None;
        if let Some(key) = host_key {
            self.record
                .trusted_keys
                .entry(self.address.clone())
                .or_insert_with(|| key.to_owned());
        }
        self.store.save(&self.record)
    }

    /// Lock and marker change in one step. If that fails, the lock holds in
    /// memory and the marker on disk locks the next start.
    fn lock(&mut self, reason: LockReason, since_ms: u64) -> Result<(), StorageError> {
        self.record.lock = Some(Lock { reason, since_ms });
        let locked = Record {
            login_started_ms: None,
            ..self.record.clone()
        };
        self.store.save(&locked)?;
        self.record = locked;
        Ok(())
    }

    /// An older lock stays: the password was not tried.
    fn clear_marker(&mut self) -> Result<(), StorageError> {
        if self.record.login_started_ms.take().is_none() {
            return Ok(());
        }
        self.store.save(&self.record)
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
