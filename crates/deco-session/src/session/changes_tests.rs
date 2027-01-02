//! The gate against a router made of a script. Time is simulated.

use std::collections::HashMap;

use deco_core::session::ChangeNote;
use pydeco::Change;

use super::super::changes::{ChangeStage, SettingState, SettingsState, text};
use super::*;

const BE63: (&str, &str) = ("BE63", "1.3.5 Build 26071712 Rel. 18941");
const X55: (&str, &str) = ("X55Pro", "1.7.5 Build 26081412 Rel. 18821");

type Answers = Result<(), ReadError>;
type Home = HashMap<Read, Value>;

/// The part of the scripted router that knows about changes.
pub(super) struct Light {
    /// The read that `light` answers. The status light, unless a test says otherwise.
    about: Mutex<Read>,
    light: Mutex<Value>,
    clients: Mutex<Value>,
    mode: Mutex<&'static str>,
    units: Mutex<Vec<(&'static str, &'static str)>>,
    /// Every change that arrived.
    sent: Mutex<Vec<Value>>,
    pub answer: Mutex<Answers>,
    /// What the light says after the change. `None`: what was wanted.
    becomes: Mutex<Option<Value>>,
    /// This many reads of the light still show the old value.
    late: AtomicUsize,
    old: Mutex<Value>,
    light_fails: AtomicBool,
    port_closed: AtomicBool,
    /// A whole simulated home instead of all of the above.
    pub home: Mutex<Option<Home>>,
    /// What happens there right after a change.
    pub meanwhile: Mutex<Option<fn(&mut Home)>>,
    port_checks: AtomicUsize,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            about: Mutex::new(Read::LedSchedule),
            light: Mutex::new(light(true)),
            clients: Mutex::new(json!([])),
            mode: Mutex::new("Router"),
            units: Mutex::new(vec![BE63, X55]),
            sent: Mutex::default(),
            answer: Mutex::new(Ok(())),
            becomes: Mutex::default(),
            late: AtomicUsize::new(0),
            old: Mutex::default(),
            light_fails: AtomicBool::new(false),
            port_closed: AtomicBool::new(false),
            home: Mutex::default(),
            meanwhile: Mutex::default(),
            port_checks: AtomicUsize::new(0),
        }
    }
}

impl Light {
    pub fn reply(&self, read: Read) -> Option<Result<Value, ReadError>> {
        if let Some(home) = &*lock(&self.home) {
            let reply = home.get(&read).cloned().map(RawReply::new);
            let reply = reply.map(|reply| reply.without_secrets());
            return Some(reply.ok_or(ReadError::NotPresent));
        }
        if read == *lock(&self.about) {
            return Some(self.setting());
        }
        match read {
            Read::OperationMode => Some(Ok(json!({ "mode": *lock(&self.mode) }))),
            Read::ClientList => Some(Ok(json!({ "client_list": *lock(&self.clients) }))),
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

    /// Like `reply`, for a change that has to repeat a password.
    pub fn raw(&self, read: Read) -> Option<RawReply> {
        let home = lock(&self.home);
        home.as_ref()?.get(&read).cloned().map(RawReply::new)
    }

    fn setting(&self) -> Result<Value, ReadError> {
        if self.light_fails.load(SeqCst) {
            return Err(ReadError::TimedOut);
        }
        let late = |left: usize| left.checked_sub(1);
        let sent = !lock(&self.sent).is_empty();
        let late = sent && self.late.fetch_update(SeqCst, SeqCst, late).is_ok();
        let shown = if late { &self.old } else { &self.light };
        Ok(lock(shown).clone())
    }

    pub fn change(&self, change: &Change) -> Answers {
        lock(&self.sent).push(change.wanted().clone());
        let answer = lock(&self.answer).clone();
        if let Some(home) = &mut *lock(&self.home) {
            let message = pydeco::RouterText::default();
            let applied = pydeco::simulator::apply(change, home);
            applied.map_err(|code| ReadError::ErrorCode { code, message })?;
            if let Some(meanwhile) = *lock(&self.meanwhile) {
                meanwhile(home);
            }
            return answer;
        }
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
    pub(super) async fn settings(&self) -> SettingsState {
        let (sender, settings) = oneshot::channel();
        assert_eq!(self.send(Command::Settings(sender)).await, Ok(()));
        settings.await.expect("an answer")
    }

    async fn setting(&self, setting: Setting) -> SettingState {
        let all = self.settings().await.settings;
        let one = all.into_iter().find(|it| it.setting == setting);
        one.expect("every setting is there")
    }

    async fn light(&self) -> Option<bool> {
        self.setting(Setting::NightMode).await.on
    }

    async fn press(&self, on: bool) -> Answer {
        self.press_from(on, light(!on)).await
    }

    async fn press_from(&self, on: bool, seen: Value) -> Answer {
        let setting = Setting::NightMode;
        self.send(Command::Change { setting, on, seen }).await
    }

    /// A press on another switch than the one of the light.
    async fn flip(&self, setting: Setting, on: bool) -> Answer {
        let seen = json!({ "enable": !on });
        self.send(Command::Change { setting, on, seen }).await
    }

    pub(super) fn sent(&self) -> Vec<Value> {
        lock(&self.world.changes.sent).clone()
    }

    pub(super) async fn stage(&self) -> Option<ChangeStage> {
        self.settings().await.change.map(|change| change.stage)
    }
}

#[tokio::test(start_paused = true)]
async fn one_press_sends_once_and_shows_what_the_deco_says() {
    let world = world();
    let app = App::connected(&world).await;
    let before = app.setting(Setting::NightMode).await;
    assert_eq!((before.on, before.refusal), (Some(true), None));
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.sent(), [light(false)]);
    assert_eq!(app.light().await, Some(false));
    let change = app.settings().await.change.expect("a change");
    assert_eq!(
        (change.setting, change.on),
        (Some(Setting::NightMode), false)
    );
    assert_eq!(change.stage, ChangeStage::Done);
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
    let off = app.press_from(false, seen).await;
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
    assert_eq!(app.light().await, Some(true));
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.stage().await, Some(ChangeStage::Done));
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
    let change = app.settings().await.change.expect("a change");
    assert_eq!(change.stage, ChangeStage::Refused);
    assert!(change.text.contains("error -7"));
    assert_eq!(app.sent().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn silence_is_read_back_and_not_repeated() {
    let world = world();
    let app = App::connected(&world).await;
    *lock(&world.changes.answer) = Err(ReadError::TimedOut);
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.stage().await, Some(ChangeStage::Done));
    assert_eq!(app.sent().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_late_result_is_waited_for() {
    let world = world();
    let app = App::connected(&world).await;
    world.changes.late.store(2, SeqCst);
    assert_eq!(app.press(false).await, Ok(()));
    assert_eq!(app.stage().await, Some(ChangeStage::Checking));
    assert_eq!(app.press(true).await, Err(text::WAITS));
    app.wait(11).await;
    assert_eq!(app.stage().await, Some(ChangeStage::Done));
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
        app.wait(20).await;
        let change = app.settings().await.change.expect("a change");
        assert_eq!((change.stage, &*change.text), (ChangeStage::Unclear, says));
        assert_eq!(app.press(false).await, Err(text::WAITS));

        app.send(Command::Stop).await.expect("stopped");
        let app = App::connected(&world).await;
        assert_eq!(app.stage().await, Some(ChangeStage::Unclear));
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
        assert_eq!(app.stage().await, Some(ChangeStage::Done));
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
    assert_eq!(app.stage().await, Some(ChangeStage::Checking));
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
    assert_eq!(app.stage().await, Some(ChangeStage::Done));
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
    assert_eq!(app.stage().await, Some(ChangeStage::Done));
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
    assert_eq!(app.stage().await, Some(ChangeStage::Checking));
    assert_eq!(app.send(Command::Resume).await, Ok(()));
    app.wait(20).await;
    assert_eq!((app.passwords(), app.sent().len()), (2, 1));
    assert_eq!(app.stage().await, Some(ChangeStage::Done));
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
    assert_eq!(app.stage().await, Some(ChangeStage::Checking));
}

/// WSF-120: a start that finds a note only reads, whether or not the change had
/// arrived.
#[tokio::test(start_paused = true)]
async fn a_restart_reads_and_never_sends() {
    for (now, stage) in [
        (light(false), None),
        (light(true), Some(ChangeStage::Unclear)),
    ] {
        let world = world();
        let app = App::connected(&world).await;
        app.send(Command::Stop).await.expect("stopped");
        let mut record = lock(&world.record).clone().expect("a record");
        record.change = Some(ChangeNote {
            since_ms: 1,
            host_key: record.trusted_keys.values().next().expect("one").clone(),
            read: "led_schedule".into(),
            kind: String::new(),
            target: String::new(),
            before: light(true),
            wanted: light(false),
            main_wifi: None,
            unclear: None,
        });
        *lock(&world.record) = Some(record);
        *lock(&world.changes.light) = now;

        let app = App::connected(&world).await;
        app.wait(30).await;
        let shown = app.stage().await;
        // Done is shown as the last change of this run.
        assert_eq!(shown.or(stage), stage.or(Some(ChangeStage::Done)));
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
        read: "led_schedule".into(),
        kind: String::new(),
        target: String::new(),
        before: light(true),
        wanted: light(false),
        main_wifi: None,
        unclear: None,
    });
    *lock(&world.record) = Some(record);
    *lock(&world.changes.light) = light(false);
    let app = App::connected(&world).await;
    app.wait(30).await;
    let change = app.settings().await.change.expect("a change");
    assert_eq!(
        (change.stage, &*change.text),
        (ChangeStage::Unclear, text::OTHER_ROUTER)
    );
}

/// The world with this setting instead of the light.
fn world_with(setting: Setting, on: bool) -> Arc<World> {
    let world = world();
    *lock(&world.changes.about) = setting.read();
    *lock(&world.changes.light) = json!({ "enable": on });
    world
}

#[tokio::test(start_paused = true)]
async fn every_switch_sends_its_own_change() {
    for setting in Setting::ALL {
        if matches!(setting, Setting::NightMode | Setting::LedPower) {
            continue;
        }
        let world = world_with(setting, true);
        let app = App::connected(&world).await;
        assert_eq!(app.setting(setting).await.on, Some(true), "{setting:?}");
        assert_eq!(app.flip(setting, false).await, Ok(()), "{setting:?}");
        assert_eq!(app.flip(setting, true).await, Ok(()), "{setting:?}");
        assert_eq!(app.setting(setting).await.on, Some(true));
        let change = app.settings().await.change.expect("a change");
        assert_eq!((change.setting, change.on), (Some(setting), true));
        assert_eq!(change.stage, ChangeStage::Done);
        let sent = [json!({ "enable": false }), json!({ "enable": true })];
        assert_eq!(app.sent(), sent, "{setting:?}");
    }
}

/// WCT-104: up to three minutes. The app answers and reads on in that time.
#[tokio::test(start_paused = true)]
async fn upnp_may_take_three_minutes() {
    let world = world_with(Setting::Upnp, true);
    let app = App::connected(&world).await;
    world.changes.late.store(30, SeqCst);
    assert_eq!(app.flip(Setting::Upnp, false).await, Ok(()));
    app.wait(100).await;
    assert_eq!(app.stage().await, Some(ChangeStage::Checking));
    assert_eq!(app.send(Command::Pull).await, Ok(()));
    app.wait(70).await;
    assert_eq!(app.stage().await, Some(ChangeStage::Done));

    let world = world_with(Setting::Upnp, true);
    let app = App::connected(&world).await;
    world.changes.late.store(1000, SeqCst);
    assert_eq!(app.flip(Setting::Upnp, false).await, Ok(()));
    app.wait(170).await;
    assert_eq!(app.stage().await, Some(ChangeStage::Checking));
    app.wait(20).await;
    assert_eq!(app.stage().await, Some(ChangeStage::Unclear));
    assert_eq!((app.sent().len(), app.passwords()), (1, 1));
}

/// The Deco took the change, and Wi-Fi ends the session while the result is awaited.
#[tokio::test(start_paused = true)]
async fn a_session_lost_while_waiting_is_opened_once_more() {
    let world = world_with(Setting::FastRoaming, false);
    let app = App::connected(&world).await;
    world.changes.late.store(1, SeqCst);
    assert_eq!(app.flip(Setting::FastRoaming, true).await, Ok(()));
    *lock(&world.lost) = Some(LinkLost::Closed);
    world.changes.port_closed.store(true, SeqCst);
    app.wait(20).await;
    assert_eq!(app.send(Command::Pull).await, Ok(()));
    app.wait(5).await;
    assert_eq!(app.passwords(), 1);
    world.changes.port_closed.store(false, SeqCst);
    app.wait(20).await;
    assert_eq!(app.stage().await, Some(ChangeStage::Done));
    assert_eq!((app.passwords(), app.sent().len()), (2, 1));
}

#[tokio::test(start_paused = true)]
async fn an_access_point_offers_only_what_it_does() {
    for (setting, possible) in [
        (Setting::Upnp, false),
        (Setting::SipAlg, false),
        (Setting::ClientIsolation, false),
        (Setting::Beamforming, true),
        (Setting::FastRoaming, true),
    ] {
        let world = world_with(setting, true);
        *lock(&world.changes.mode) = "AP";
        let app = App::connected(&world).await;
        let shown = app.setting(setting).await;
        assert_eq!(
            (shown.on.is_some(), shown.refusal.is_none()),
            (possible, possible)
        );
        let expected = if possible {
            Ok(())
        } else {
            Err(text::ACCESS_POINT)
        };
        assert_eq!(app.flip(setting, false).await, expected);
        assert_eq!(app.sent().len(), usize::from(possible));
    }
}

/// WCT-039: nobody is cut off whom the user did not choose.
#[tokio::test(start_paused = true)]
async fn isolation_goes_on_only_when_no_device_is_marked() {
    let free = json!({ "enable_isolation": false });
    for (clients, expected) in [
        (
            json!([free, { "enable_isolation": true }]),
            Err(text::ISOLATED),
        ),
        (json!([free, {}]), Err(text::ISOLATION_UNKNOWN)),
        (json!(null), Err(text::ISOLATION_UNKNOWN)),
        (json!([free, free]), Ok(())),
    ] {
        let world = world_with(Setting::ClientIsolation, false);
        let app = App::connected(&world).await;
        *lock(&world.changes.clients) = clients;
        assert_eq!(app.flip(Setting::ClientIsolation, true).await, expected);
        assert_eq!(app.sent().len(), usize::from(expected.is_ok()));
    }
    // Off cuts off nobody.
    let world = world_with(Setting::ClientIsolation, true);
    *lock(&world.changes.clients) = json!([{ "enable_isolation": true }]);
    let app = App::connected(&world).await;
    assert_eq!(app.flip(Setting::ClientIsolation, false).await, Ok(()));
}

/// The newer command does the same as the older one, and nothing else with a bad answer.
#[tokio::test(start_paused = true)]
async fn a_switch_can_be_pressed_through_either_command() {
    let world = world_with(Setting::Upnp, true);
    let app = App::connected(&world).await;
    let press = |seen: &str| {
        let request = ChangeRequest {
            action: ChangeAction::ToggleSetting {
                setting: Setting::Upnp,
                on: false,
            },
            seen: seen.into(),
        };
        let from = Requester::ThisComputer;
        app.send(Command::Apply { request, from })
    };
    assert!(press("{").await.is_err());
    assert_eq!(
        press(r#"{ "enable": false }"#).await,
        Err(text::CHANGED_SINCE)
    );
    assert_eq!(app.sent(), [] as [Value; 0]);
    assert_eq!(press(r#"{ "enable": true }"#).await, Ok(()));
    assert_eq!(app.sent(), [json!({ "enable": false })]);
    assert_eq!(app.stage().await, Some(ChangeStage::Done));
}
