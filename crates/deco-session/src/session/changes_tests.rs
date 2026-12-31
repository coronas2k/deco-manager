//! The gate against a router made of a script. Time is simulated.

use deco_core::session::ChangeNote;
use pydeco::Change;

use super::super::changes::{LightStage, LightState, text};
use super::*;

const BE63: (&str, &str) = ("BE63", "1.3.5 Build 26071712 Rel. 18941");
const X55: (&str, &str) = ("X55Pro", "1.7.5 Build 26081412 Rel. 18821");

type Answers = Result<(), ReadError>;

/// The part of the scripted router that knows about changes.
pub(super) struct Light {
    light: Mutex<Value>,
    units: Mutex<Vec<(&'static str, &'static str)>>,
    /// Every change that arrived.
    sent: Mutex<Vec<Value>>,
    answer: Mutex<Answers>,
    /// What the light says after the change. `None`: what was wanted.
    becomes: Mutex<Option<Value>>,
    /// This many reads of the light still show the old value.
    late: AtomicUsize,
    old: Mutex<Value>,
    light_fails: AtomicBool,
    port_closed: AtomicBool,
    port_checks: AtomicUsize,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            light: Mutex::new(light(true)),
            units: Mutex::new(vec![BE63, X55]),
            sent: Mutex::default(),
            answer: Mutex::new(Ok(())),
            becomes: Mutex::default(),
            late: AtomicUsize::new(0),
            old: Mutex::default(),
            light_fails: AtomicBool::new(false),
            port_closed: AtomicBool::new(false),
            port_checks: AtomicUsize::new(0),
        }
    }
}

impl Light {
    pub fn reply(&self, read: Read) -> Option<Result<Value, ReadError>> {
        match read {
            Read::LedSchedule if self.light_fails.load(SeqCst) => Some(Err(ReadError::TimedOut)),
            Read::LedSchedule => {
                let late = |left: usize| left.checked_sub(1);
                let late = self.late.fetch_update(SeqCst, SeqCst, late).is_ok();
                let sent = !lock(&self.sent).is_empty();
                let shown = if late && sent { &self.old } else { &self.light };
                Some(Ok(lock(shown).clone()))
            }
            Read::DeviceList => {
                let units = lock(&self.units);
                let units = units.iter().enumerate().map(|(index, (model, version))| {
                    json!({
                        "mac": format!("02-00-00-00-00-{index:02}"),
                        "role": if index == 0 { "master" } else { "slave" },
                        "inet_status": "online",
                        "device_model": model,
                        "software_ver": version,
                    })
                });
                Some(Ok(json!({ "device_list": units.collect::<Vec<_>>() })))
            }
            _ => None,
        }
    }

    pub fn change(&self, change: &Change) -> Answers {
        lock(&self.sent).push(change.wanted().clone());
        let answer = lock(&self.answer).clone();
        if !matches!(answer, Err(ReadError::ErrorCode { .. })) {
            let becomes = lock(&self.becomes).clone();
            let mut light = lock(&self.light);
            *lock(&self.old) = light.clone();
            *light = becomes.unwrap_or_else(|| change.wanted().clone());
        }
        answer
    }

    pub fn check_port(&self) -> Result<(), PortCheckError> {
        self.port_checks.fetch_add(1, SeqCst);
        if self.port_closed.load(SeqCst) {
            Err(PortCheckError::Closed)
        } else {
            Ok(())
        }
    }
}

fn light(night_mode: bool) -> Value {
    json!({
        "enable": true,
        "enable_night_mode": night_mode,
        "led_individual_control": false,
        "schedule": [],
        "time_begin": 1320,
        "time_end": 420,
    })
}

impl App {
    async fn light(&self) -> LightState {
        let (sender, light) = oneshot::channel();
        assert_eq!(self.send(Command::Light(sender)).await, Ok(()));
        light.await.expect("an answer")
    }

    async fn press(&self, on: bool) -> Answer {
        let seen = light(!on);
        self.send(Command::NightMode { on, seen }).await
    }

    fn sent(&self) -> Vec<Value> {
        lock(&self.world.changes.sent).clone()
    }

    async fn stage(&self) -> Option<LightStage> {
        self.light().await.change.map(|change| change.stage)
    }
}

#[tokio::test(start_paused = true)]
async fn one_press_sends_once_and_shows_what_the_deco_says() {
    let world = world();
    let app = App::connected(&world).await;
    let before = app.light().await;
    assert_eq!((before.night_mode, before.refusal), (Some(true), None));
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.sent(), [light(false)]);
    let after = app.light().await;
    assert_eq!(after.night_mode, Some(false));
    assert_eq!(after.change.expect("a change").stage, LightStage::Done);
    let record = lock(&world.record).clone().expect("a record");
    assert_eq!(record.change, None, "the note is gone");

    // The undo is another press.
    assert_eq!(app.press(true).await, Ok(()));
    assert_eq!(app.sent(), [light(false), light(true)]);
    app.wait(1000).await;
    assert_eq!(app.sent().len(), 2);
    assert_eq!(app.passwords(), 1);
}

#[tokio::test(start_paused = true)]
async fn nothing_is_sent_when_a_check_fails() {
    let world = world();
    let app = App::connected(&world).await;
    let here = &world.changes;

    lock(&here.light)["time_end"] = 390.into();
    assert_eq!(app.press(false).await, Err(text::CHANGED_SINCE));
    *lock(&here.light) = light(true);

    lock(&here.light)["enable"] = false.into();
    let seen = lock(&here.light).clone();
    let off = app.send(Command::NightMode { on: false, seen }).await;
    assert_eq!(off, Err(text::LIGHT_OFF));
    *lock(&here.light) = light(true);

    here.light_fails.store(true, SeqCst);
    assert_eq!(app.press(false).await, Err(text::NOT_READ));
    here.light_fails.store(false, SeqCst);

    world.disk_full.store(true, SeqCst);
    assert_eq!(app.press(false).await, Err(text::NOT_NOTED));
    world.disk_full.store(false, SeqCst);

    assert_eq!(app.sent(), [] as [Value; 0]);
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.sent().len(), 1);
}

/// The owner removed the list of tried firmware on 2027-01-01. What still counts is
/// the form of the answer.
#[tokio::test(start_paused = true)]
async fn an_update_of_a_deco_does_not_stop_changes() {
    let world = world();
    *lock(&world.changes.units) = vec![("BE85", "9.9.9 Build 1 Rel. 1"), BE63];
    let app = App::connected(&world).await;
    assert_eq!(app.light().await.night_mode, Some(true));
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.stage().await, Some(LightStage::Done));
}

/// Two pages of the web version: the second press was for a value that is gone.
#[tokio::test(start_paused = true)]
async fn two_presses_at_once_send_one_change() {
    let world = world();
    let app = App::connected(&world).await;
    let (one, two) = tokio::join!(app.press(false), app.press(false));
    assert_eq!((one, two), (Ok(()), Err(text::CHANGED_SINCE)));
    assert_eq!(app.sent().len(), 1);
}

/// "No sign-in for a change."
#[tokio::test(start_paused = true)]
async fn a_change_never_signs_in() {
    let world = world();
    let app = App::connected(&world).await;
    app.wait(300).await;
    assert_eq!(app.open(), 0, "closed after the idle time");
    assert_eq!(app.press(false).await, Err(text::NO_SESSION));
    assert_eq!(app.send(Command::Pause).await, Ok(()));
    assert_eq!(app.press(false).await, Err(text::NO_SESSION));
    app.wait(1000).await;
    assert_eq!((app.passwords(), app.sent().len()), (1, 0));
}

#[tokio::test(start_paused = true)]
async fn a_refusal_ends_the_change_with_its_number() {
    let world = world();
    let app = App::connected(&world).await;
    let message = pydeco::RouterText::default();
    *lock(&world.changes.answer) = Err(ReadError::ErrorCode { code: -7, message });
    assert_eq!(app.press(false).await, Ok(()));
    let change = app.light().await.change.expect("a change");
    assert_eq!(change.stage, LightStage::Refused);
    assert!(change.text.contains("error -7"));
    assert_eq!(app.sent().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn silence_is_read_back_and_not_repeated() {
    let world = world();
    let app = App::connected(&world).await;
    *lock(&world.changes.answer) = Err(ReadError::TimedOut);
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.stage().await, Some(LightStage::Done));
    assert_eq!(app.sent().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_late_result_is_waited_for() {
    let world = world();
    let app = App::connected(&world).await;
    // The first one is the read before the change.
    world.changes.late.store(3, SeqCst);
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.stage().await, Some(LightStage::Done));
}

/// Accepted and ignored, something else changed, and no answer: each blocks every
/// other change, also after a restart, until the user has looked at that change.
#[tokio::test(start_paused = true)]
async fn an_unclear_result_blocks_until_the_user_clears_it() {
    let mut other = light(false);
    other["time_end"] = 1.into();
    for (becomes, says) in [(light(true), text::NOT_APPLIED), (other, text::DIFFERENT)] {
        let world = world();
        let app = App::connected(&world).await;
        *lock(&world.changes.becomes) = Some(becomes);
        assert_eq!(app.press(false).await, Ok(()));
        let change = app.light().await.change.expect("a change");
        assert_eq!((change.stage, &*change.text), (LightStage::Unclear, says));
        assert_eq!(app.press(false).await, Err(text::WAITS));

        app.send(Command::Stop).await.expect("stopped");
        let app = App::connected(&world).await;
        assert_eq!(app.stage().await, Some(LightStage::Unclear));
        assert_eq!(app.press(false).await, Err(text::WAITS));
        let older = Command::ForgiveChange(change.since_ms - 1);
        assert_eq!(app.send(older).await, Ok(()));
        assert_eq!(app.press(false).await, Err(text::WAITS));
        assert_eq!(app.sent().len(), 1, "nothing is repaired by itself");

        let this = Command::ForgiveChange(change.since_ms);
        assert_eq!(app.send(this).await, Ok(()));
        assert_eq!(app.stage().await, None);
        *lock(&world.changes.light) = light(true);
        *lock(&world.changes.becomes) = None;
        assert_eq!(app.press(false).await, Ok(()));
        assert_eq!(app.stage().await, Some(LightStage::Done));
    }
}

/// WSF-080, WSF-081: the port closes for a while. It is watched without a login,
/// no refresh signs in meanwhile, and then one login reads the result.
#[tokio::test(start_paused = true)]
async fn after_a_lost_session_one_sign_in_reads_the_result() {
    let world = world();
    let app = App::connected(&world).await;
    *lock(&world.changes.answer) = Err(LinkLost::Closed.into());
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.stage().await, Some(LightStage::Checking));
    // Open at first, as on an X55 that closes its port some seconds later.
    app.wait(12).await;
    assert_eq!((app.passwords(), app.open()), (1, 0));
    world.changes.port_closed.store(true, SeqCst);
    for _ in 0..3 {
        app.wait(20).await;
        assert_eq!(app.send(Command::Pull).await, Ok(()));
    }
    assert_eq!(app.passwords(), 1, "no login at a closed port");
    assert_eq!(app.press(false).await, Err(text::WAITS));
    world.changes.port_closed.store(false, SeqCst);
    app.wait(20).await;
    assert_eq!((app.passwords(), app.open()), (2, 1));
    assert_eq!(app.stage().await, Some(LightStage::Done));
    assert_eq!(app.sent().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_port_that_stays_open_is_used_after_25_seconds() {
    let world = world();
    let app = App::connected(&world).await;
    *lock(&world.changes.answer) = Err(LinkLost::Closed.into());
    assert_eq!(app.press(false).await, Ok(()));
    app.wait(23).await;
    assert_eq!(app.passwords(), 1);
    app.wait(10).await;
    assert_eq!(app.passwords(), 2);
    assert_eq!(app.stage().await, Some(LightStage::Done));
}

/// Nobody looks for longer than 150 seconds. The note stays for the next session.
#[tokio::test(start_paused = true)]
async fn a_deco_that_stays_away_is_read_at_the_next_connection() {
    let world = world();
    let app = App::connected(&world).await;
    *lock(&world.changes.answer) = Err(LinkLost::Closed.into());
    world.changes.port_closed.store(true, SeqCst);
    assert_eq!(app.press(false).await, Ok(()));
    app.wait(200).await;
    let checks = world.changes.port_checks.load(SeqCst);
    assert!((20..=31).contains(&checks), "{checks}");
    app.wait(1000).await;
    assert_eq!(world.changes.port_checks.load(SeqCst), checks);
    assert_eq!((app.passwords(), app.sent().len()), (1, 1));
    assert_eq!(app.stage().await, Some(LightStage::Checking));
    assert_eq!(app.send(Command::Resume).await, Ok(()));
    app.wait(20).await;
    assert_eq!((app.passwords(), app.sent().len()), (2, 1));
    assert_eq!(app.stage().await, Some(LightStage::Done));
}

/// The user's own Pause ends the watch: the app does not sign in behind it.
#[tokio::test(start_paused = true)]
async fn a_pause_ends_the_watch() {
    let world = world();
    let app = App::connected(&world).await;
    *lock(&world.changes.answer) = Err(LinkLost::Closed.into());
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.send(Command::Pause).await, Ok(()));
    app.wait(500).await;
    assert_eq!(app.passwords(), 1);
    assert_eq!(app.stage().await, Some(LightStage::Checking));
}

/// WSF-120: a start that finds a note only reads, whether or not the change had
/// arrived.
#[tokio::test(start_paused = true)]
async fn a_restart_reads_and_never_sends() {
    for (now, stage) in [
        (light(false), None),
        (light(true), Some(LightStage::Unclear)),
    ] {
        let world = world();
        let app = App::connected(&world).await;
        app.send(Command::Stop).await.expect("stopped");
        let mut record = lock(&world.record).clone().expect("a record");
        record.change = Some(ChangeNote {
            since_ms: 1,
            host_key: record.trusted_keys.values().next().expect("one").clone(),
            before: light(true),
            wanted: light(false),
            unclear: None,
        });
        *lock(&world.record) = Some(record);
        *lock(&world.changes.light) = now;

        let app = App::connected(&world).await;
        app.wait(30).await;
        let shown = app.stage().await;
        // Done is shown as the last change of this run.
        assert_eq!(shown.or(stage), stage.or(Some(LightStage::Done)));
        assert_eq!(app.sent(), [] as [Value; 0]);
    }
}

/// WSF-086: the values of another Deco say nothing about this change.
#[tokio::test(start_paused = true)]
async fn another_deco_does_not_answer_for_the_first() {
    let world = world();
    let app = App::connected(&world).await;
    app.send(Command::Stop).await.expect("stopped");
    let mut record = lock(&world.record).clone().expect("a record");
    record.change = Some(ChangeNote {
        since_ms: 1,
        host_key: "SHA256:gone".into(),
        before: light(true),
        wanted: light(false),
        unclear: None,
    });
    *lock(&world.record) = Some(record);
    *lock(&world.changes.light) = light(false);
    let app = App::connected(&world).await;
    app.wait(30).await;
    let change = app.light().await.change.expect("a change");
    assert_eq!(
        (change.stage, &*change.text),
        (LightStage::Unclear, text::OTHER_ROUTER)
    );
}
