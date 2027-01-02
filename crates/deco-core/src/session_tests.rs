//! One test for each rule, named after the row of the transition table in
//! `04-session-lifecycle.md` where there is one.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::*;

const ROUTER: &str = "192.168.68.1";
const KEY: &str = "SHA256:first";
const OTHER_KEY: &str = "SHA256:second";

/// A disk that survives a restart of the session and can fail.
#[derive(Clone, Default)]
struct Disk {
    record: Rc<RefCell<Option<Record>>>,
    broken: Rc<Cell<bool>>,
}

impl Disk {
    fn saved(&self) -> Record {
        self.record.borrow().clone().unwrap_or_default()
    }
}

impl RecordStore for Disk {
    fn load(&self) -> Result<Option<Record>, StorageError> {
        if self.broken.get() {
            return Err(StorageError);
        }
        Ok(self.record.borrow().clone())
    }

    fn save(&self, record: &Record) -> Result<(), StorageError> {
        if self.broken.get() {
            return Err(StorageError);
        }
        *self.record.borrow_mut() = Some(record.clone());
        Ok(())
    }
}

struct Case {
    disk: Disk,
    session: Session<Disk>,
    now: Instant,
}

impl Case {
    fn new() -> Self {
        Self::on(Disk::default())
    }

    fn on(disk: Disk) -> Self {
        let mut session = Session::new(disk.clone(), 1_000);
        session.aim_at(ROUTER);
        Self {
            disk,
            session,
            now: Instant::now(),
        }
    }

    fn restart(self) -> Self {
        Self::on(self.disk)
    }

    fn wait(&mut self, seconds: u64) {
        self.now += Duration::from_secs(seconds);
    }

    fn ask(&self, asked: Asked) -> Result<(), Refusal> {
        self.session.may_sign_in(self.now, asked)
    }

    fn state(&self) -> State {
        self.session.state(self.now)
    }

    /// An attempt that ends before the password is sent.
    fn stopped_early(&mut self, outcome: Outcome) {
        self.session.attempt_started(self.now);
        let ended = self
            .session
            .attempt_ended(self.now, 1_000, outcome, Some(KEY));
        assert_eq!(ended, Ok(()));
    }

    fn attempt(&mut self, outcome: Outcome) -> Result<(), StorageError> {
        self.session.attempt_started(self.now);
        self.session.password_goes_out(1_000).unwrap();
        self.session
            .attempt_ended(self.now, 2_000, outcome, Some(KEY))
    }

    /// Signs in and reads something.
    fn connect(&mut self) {
        self.attempt(Outcome::SignedIn).unwrap();
        self.session.request_ended(self.now, true);
    }

    fn lose_session(&mut self) {
        self.session.link_ended(self.now, LinkEnd::SessionTaken);
    }

    fn back_off(&self) -> u64 {
        match self.state() {
            State::SessionTaken { until } => (until - self.now).as_secs(),
            state => panic!("{state:?}"),
        }
    }
}

#[test]
fn first_start_is_disconnected_and_may_connect() {
    let case = Case::new();
    assert_eq!(case.state(), State::Disconnected);
    assert_eq!(case.ask(Asked::User), Ok(()));
    assert_eq!(case.disk.saved(), Record::default());
}

#[test]
fn signing_in_clears_the_marker_and_trusts_the_first_key() {
    let mut case = Case::new();
    case.session.attempt_started(case.now);
    case.session.password_goes_out(1_000).unwrap();
    assert_eq!(case.disk.saved().login_started_ms, Some(1_000));

    let ended = case
        .session
        .attempt_ended(case.now, 2_000, Outcome::SignedIn, Some(KEY));
    assert_eq!(ended, Ok(()));
    assert_eq!(case.state(), State::Connected);
    assert_eq!(case.disk.saved().login_started_ms, None);
    assert_eq!(case.session.trusted_key(), Some(KEY));

    // A key that is trusted already is never replaced by a login.
    let ended = case
        .session
        .attempt_ended(case.now, 2_000, Outcome::SignedIn, Some(OTHER_KEY));
    assert_eq!(ended, Ok(()));
    assert_eq!(case.restart().session.trusted_key(), Some(KEY));
}

#[test]
fn no_answer_is_unreachable_and_not_a_failed_login() {
    let mut case = Case::new();
    case.stopped_early(Outcome::NoAnswer);
    assert_eq!(case.state(), State::Unreachable);
    assert_eq!(case.disk.saved().lock, None);

    // The user may try after 5 seconds, a refresh after 30.
    case.wait(5);
    assert_eq!(case.ask(Asked::User), Ok(()));
    assert!(matches!(
        case.ask(Asked::Refresh),
        Err(Refusal::TooSoon { .. })
    ));
    case.wait(25);
    assert_eq!(case.ask(Asked::Refresh), Ok(()));

    case.connect();
    assert_eq!(case.state(), State::Connected);
    case.session.link_ended(case.now, LinkEnd::Other);
    assert_eq!(case.state(), State::Disconnected);
}

#[test]
fn a_router_without_ssh_is_unsupported() {
    let mut case = Case::new();
    case.stopped_early(Outcome::Unsupported);
    assert_eq!(case.state(), State::Unsupported);
    assert_eq!(case.disk.saved().lock, None);
    case.session.aim_at("192.168.68.2");
    assert_eq!(case.state(), State::Disconnected);
}

#[test]
fn marker_that_cannot_be_saved_stops_the_login() {
    let mut case = Case::new();
    case.session.attempt_started(case.now);
    case.disk.broken.set(true);
    assert_eq!(case.session.password_goes_out(1_000), Err(StorageError));

    let ended = case
        .session
        .attempt_ended(case.now, 1_000, Outcome::NotSent, Some(KEY));
    assert_eq!(ended, Ok(()));
    assert_eq!(case.state(), State::Disconnected);
    assert!(matches!(
        case.ask(Asked::User),
        Err(Refusal::TooSoon { .. })
    ));
}

#[test]
fn changed_key_waits_for_the_user_and_does_not_lock() {
    let mut case = Case::new();
    case.connect();
    case.session.link_ended(case.now, LinkEnd::Other);
    case.wait(5);
    case.stopped_early(Outcome::HostKeyChanged { seen: OTHER_KEY });
    assert_eq!(case.state(), State::HostKeyChanged);
    assert_eq!(case.disk.saved().lock, None);
    case.wait(3600);
    for asked in [Asked::TypedPassword, Asked::User, Asked::Refresh] {
        assert_eq!(case.ask(asked), Err(Refusal::HostKeyChanged));
    }

    assert_eq!(case.session.trust(KEY), Err(TrustError::NotThisKey));
    assert_eq!(case.state(), State::HostKeyChanged);
    assert_eq!(case.session.trust(OTHER_KEY), Ok(()));
    assert_eq!(case.state(), State::Disconnected);
    assert_eq!(case.session.trust(OTHER_KEY), Err(TrustError::NotThisKey));
    assert_eq!(case.restart().session.trusted_key(), Some(OTHER_KEY));
}

#[test]
fn key_that_waits_is_forgotten_at_a_restart_but_not_trusted() {
    let mut case = Case::new();
    case.connect();
    case.stopped_early(Outcome::HostKeyChanged { seen: OTHER_KEY });
    let case = case.restart();
    assert_eq!(case.state(), State::Disconnected);
    assert_eq!(case.session.trusted_key(), Some(KEY));
}

#[test]
fn key_that_cannot_be_saved_is_not_trusted() {
    let mut case = Case::new();
    case.connect();
    case.stopped_early(Outcome::HostKeyChanged { seen: OTHER_KEY });
    case.disk.broken.set(true);
    assert_eq!(case.session.trust(OTHER_KEY), Err(TrustError::Storage));
    assert_eq!(case.state(), State::HostKeyChanged);
    assert_eq!(case.session.trusted_key(), Some(KEY));
}

#[test]
fn each_address_has_its_own_key() {
    let mut case = Case::new();
    case.connect();
    case.session.aim_at("deco.lan");
    assert_eq!(case.session.trusted_key(), None);
    case.session.aim_at(" 192.168.68.1 ");
    assert_eq!(case.session.trusted_key(), Some(KEY));
}

#[test]
fn failure_before_the_password_only_waits_five_seconds() {
    let mut case = Case::new();
    case.stopped_early(Outcome::NotSent);
    assert_eq!(case.state(), State::Disconnected);
    let until = case.now + SPACING;
    assert_eq!(case.ask(Asked::User), Err(Refusal::TooSoon { until }));
    case.wait(5);
    assert_eq!(case.ask(Asked::User), Ok(()));
}

#[test]
fn spacing_counts_from_the_start_and_from_the_end() {
    let mut case = Case::new();
    case.session.attempt_started(case.now);
    case.wait(4);
    assert!(case.ask(Asked::User).is_err());
    case.wait(4);
    case.stopped_early(Outcome::NotSent);
    case.wait(4);
    assert!(case.ask(Asked::User).is_err());
}

#[test]
fn refused_or_uncertain_login_locks_also_after_a_restart() {
    for (outcome, reason) in [
        (Outcome::Rejected, LockReason::Rejected),
        (Outcome::Uncertain, LockReason::Uncertain),
    ] {
        let mut case = Case::new();
        case.attempt(outcome).unwrap();
        assert_eq!(case.disk.saved().login_started_ms, None);
        assert_eq!(case.state(), State::Locked(reason));

        let mut case = case.restart();
        assert_eq!(case.state(), State::Locked(reason));
        case.wait(24 * 3600);
        assert_eq!(case.ask(Asked::User), Err(Refusal::Locked(reason)));
        assert_eq!(case.ask(Asked::Refresh), Err(Refusal::Locked(reason)));
        assert_eq!(case.ask(Asked::TypedPassword), Ok(()));
    }
}

#[test]
fn accepted_login_without_a_session_does_not_lock() {
    let mut case = Case::new();
    case.attempt(Outcome::AcceptedOnly).unwrap();
    assert_eq!(case.state(), State::Disconnected);
    assert_eq!(case.disk.saved().lock, None);
    assert_eq!(case.session.trusted_key(), Some(KEY));
}

#[test]
fn stop_in_the_middle_of_a_login_locks_the_next_start() {
    let mut case = Case::new();
    case.session.attempt_started(case.now);
    case.session.password_goes_out(1_000).unwrap();
    // The running attempt does not see its own marker as a lock.
    assert_eq!(case.state(), State::Disconnected);

    let case = case.restart();
    assert_eq!(case.state(), State::Locked(LockReason::Interrupted));
    // It lasts for every later start as well.
    let case = case.restart();
    assert_eq!(case.state(), State::Locked(LockReason::Interrupted));
}

#[test]
fn stop_before_the_password_does_not_lock() {
    let mut case = Case::new();
    case.session.attempt_started(case.now);
    assert_eq!(case.restart().state(), State::Disconnected);
}

#[test]
fn lock_that_cannot_be_saved_holds_now_and_at_the_next_start() {
    let mut case = Case::new();
    case.session.attempt_started(case.now);
    case.session.password_goes_out(1_000).unwrap();
    case.disk.broken.set(true);
    let ended = case
        .session
        .attempt_ended(case.now, 2_000, Outcome::Rejected, Some(KEY));
    assert_eq!(ended, Err(StorageError));
    assert_eq!(case.state(), State::Locked(LockReason::Rejected));

    case.disk.broken.set(false);
    let case = case.restart();
    assert_eq!(case.state(), State::Locked(LockReason::Interrupted));
}

#[test]
fn marker_that_stays_after_a_good_login_only_locks_the_next_start() {
    let mut case = Case::new();
    case.session.attempt_started(case.now);
    case.session.password_goes_out(1_000).unwrap();
    case.disk.broken.set(true);
    let ended = case
        .session
        .attempt_ended(case.now, 2_000, Outcome::SignedIn, Some(KEY));
    assert_eq!(ended, Err(StorageError));
    assert_eq!(case.state(), State::Connected);

    case.disk.broken.set(false);
    let case = case.restart();
    assert_eq!(case.state(), State::Locked(LockReason::Interrupted));
}

#[test]
fn record_that_cannot_be_read_counts_as_a_lock() {
    let disk = Disk::default();
    disk.broken.set(true);
    let case = Case::on(disk);
    assert_eq!(case.state(), State::Locked(LockReason::RecordUnreadable));
}

#[test]
fn only_an_accepted_password_unlocks() {
    let mut case = Case::new();
    case.attempt(Outcome::Rejected).unwrap();
    case.wait(5);
    assert_eq!(case.ask(Asked::TypedPassword), Ok(()));

    // The router was not reached: the password is still unproven.
    case.stopped_early(Outcome::NoAnswer);
    assert_eq!(case.state(), State::Locked(LockReason::Rejected));
    let mut case = case.restart();
    assert_eq!(case.state(), State::Locked(LockReason::Rejected));

    case.connect();
    assert_eq!(case.state(), State::Connected);
    assert_eq!(case.restart().state(), State::Disconnected);
}

#[test]
fn interrupted_login_stays_locked_after_an_attempt_without_a_password() {
    let mut case = Case::new();
    case.session.attempt_started(case.now);
    case.session.password_goes_out(1_000).unwrap();
    let mut case = case.restart();
    case.stopped_early(Outcome::NoAnswer);
    assert_eq!(
        case.restart().state(),
        State::Locked(LockReason::Interrupted)
    );
}

#[test]
fn key_that_changed_during_an_unlock_can_be_decided() {
    let mut case = Case::new();
    case.connect();
    case.attempt(Outcome::Rejected).unwrap();
    case.stopped_early(Outcome::HostKeyChanged { seen: OTHER_KEY });
    assert_eq!(case.state(), State::HostKeyChanged);
    case.session.trust(OTHER_KEY).unwrap();
    assert_eq!(case.state(), State::Locked(LockReason::Rejected));
}

#[test]
fn taken_session_backs_off_longer_each_time() {
    let mut case = Case::new();
    let mut waits = Vec::new();
    for _ in 0..7 {
        case.attempt(Outcome::SessionTaken).unwrap();
        waits.push(case.back_off());
        case.wait(waits[waits.len() - 1]);
        assert_eq!(case.state(), State::Disconnected);
    }
    assert_eq!(waits, [30, 60, 120, 240, 480, 600, 600]);
    assert_eq!(case.disk.saved().lock, None);

    // Signing in is not enough; a request has to succeed.
    case.attempt(Outcome::SignedIn).unwrap();
    case.session.request_ended(case.now, false);
    case.lose_session();
    assert_eq!(case.back_off(), 600);
    case.wait(600);
    case.connect();
    case.lose_session();
    assert_eq!(case.back_off(), 30);
}

#[test]
fn nobody_gets_past_the_back_off() {
    let mut case = Case::new();
    case.connect();
    case.lose_session();
    case.session.pause();
    case.session.resume();
    case.wait(29);
    for asked in [Asked::TypedPassword, Asked::User, Asked::Refresh] {
        assert!(matches!(case.ask(asked), Err(Refusal::SessionTaken { .. })));
    }
    case.wait(1);
    assert_eq!(case.ask(Asked::Refresh), Ok(()));
}

#[test]
fn other_link_failure_does_not_back_off() {
    let mut case = Case::new();
    case.connect();
    case.session.link_ended(case.now, LinkEnd::Other);
    assert_eq!(case.state(), State::Disconnected);
    case.wait(5);
    assert_eq!(case.ask(Asked::Refresh), Ok(()));
}

#[test]
fn idle_time_counts_from_the_last_request_even_a_failed_one() {
    let mut case = Case::new();
    assert_eq!(case.session.idle_until(), None);
    case.connect();
    case.wait(100);
    case.session.request_ended(case.now, false);
    assert_eq!(
        case.session.idle_until(),
        Some(case.now + Duration::from_secs(120))
    );
    case.session.link_ended(case.now, LinkEnd::Other);
    assert_eq!(case.session.idle_until(), None);
}

#[test]
fn pause_lasts_until_the_user_ends_it() {
    let mut case = Case::new();
    case.connect();
    case.session.pause();
    case.session.link_ended(case.now, LinkEnd::Other);
    assert_eq!(case.state(), State::Paused);
    case.wait(24 * 3600);
    assert_eq!(case.ask(Asked::User), Err(Refusal::Paused));
    case.session.resume();
    assert_eq!(case.state(), State::Disconnected);
    assert_eq!(case.ask(Asked::User), Ok(()));
}

#[test]
fn resume_ends_only_the_pause() {
    let mut case = Case::new();
    case.attempt(Outcome::Rejected).unwrap();
    case.session.pause();
    case.session.resume();
    assert_eq!(case.state(), State::Locked(LockReason::Rejected));
}

#[test]
fn saved_record_has_a_fixed_form() {
    let mut case = Case::new();
    case.connect();
    case.attempt(Outcome::Rejected).unwrap();
    assert_eq!(
        serde_json::to_string(&case.disk.saved()).unwrap(),
        r#"{"lock":{"reason":"rejected","since_ms":2000},"login_started_ms":null,"trusted_keys":{"192.168.68.1":"SHA256:first"}}"#
    );
    let empty: Record = serde_json::from_str("{}").unwrap();
    assert_eq!(empty, Record::default());
}

fn note() -> ChangeNote {
    ChangeNote {
        since_ms: 5,
        host_key: KEY.into(),
        read: "upnp".into(),
        kind: String::new(),
        target: String::new(),
        before: serde_json::json!({ "on": true }),
        wanted: serde_json::json!({ "on": false }),
        main_wifi: None,
        unclear: None,
    }
}

/// WSF-041, WSF-120: the note is on the disk first, and a restart finds it.
#[test]
fn a_change_is_noted_before_it_goes_out() {
    let mut case = Case::new();
    case.disk.broken.set(true);
    assert_eq!(case.session.change_goes_out(note()), Err(StorageError));
    assert_eq!(case.session.change(), None);
    case.disk.broken.set(false);
    assert_eq!(case.session.change_goes_out(note()), Ok(()));
    assert_eq!(case.disk.saved().change, Some(note()));

    let mut again = Case::on(case.disk.clone());
    assert_eq!(again.session.change(), Some(&note()));
    assert_eq!(again.session.change_goes_out(note()), Err(StorageError));
    assert_eq!(again.session.change_ended(), Ok(()));
    assert_eq!(case.disk.saved().change, None);
}

/// The first version with changes knew only the light and did not name it.
#[test]
fn an_older_note_is_about_the_light() {
    let old = r#"{"since_ms":5,"host_key":"k","before":{},"wanted":{},"unclear":null}"#;
    let note: ChangeNote = serde_json::from_str(old).expect("still readable");
    assert_eq!(note.read, "led_schedule");
}

/// WSF-110, WSF-111.
#[test]
fn only_the_user_ends_an_unclear_change() {
    let mut case = Case::new();
    case.session.change_goes_out(note()).expect("saved");
    case.session.forgive_change(5).expect("nothing to do");
    assert!(
        case.session.change().is_some(),
        "its result is not read yet"
    );
    case.session
        .change_unclear(Unclear::Different)
        .expect("saved");
    let mut again = Case::on(case.disk.clone());
    let unclear = |case: &Case| case.session.change().and_then(|note| note.unclear);
    assert_eq!(unclear(&again), Some(Unclear::Different));
    again.session.forgive_change(4).expect("nothing to do");
    assert_eq!(unclear(&again), Some(Unclear::Different), "an older one");
    case.disk.broken.set(true);
    assert_eq!(again.session.forgive_change(5), Err(StorageError));
    assert!(again.session.change().is_some());
    case.disk.broken.set(false);
    assert_eq!(again.session.forgive_change(5), Ok(()));
    assert_eq!(case.disk.saved().change, None);
}

/// A login must not lose the note, and an unreadable record may have held one.
#[test]
fn the_note_survives_everything_else() {
    let mut case = Case::new();
    case.session.change_goes_out(note()).expect("saved");
    case.session.password_goes_out(6).expect("saved");
    let now = case.now;
    let ended = case
        .session
        .attempt_ended(now, 7, Outcome::Rejected, Some(KEY));
    assert_eq!(ended, Ok(()));
    assert_eq!(case.disk.saved().change, Some(note()));

    let disk = Disk::default();
    disk.broken.set(true);
    let case = Case::on(disk);
    let unclear = case.session.change().and_then(|note| note.unclear);
    assert_eq!(unclear, Some(Unclear::RecordUnreadable));
}
