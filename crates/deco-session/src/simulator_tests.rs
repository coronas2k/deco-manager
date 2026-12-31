//! The whole Rust side against the simulated router: real sockets on loopback,
//! real SSH, a real file for the lock. Only the window and the login store are
//! replaced. The waiting times of the session rules are the real ones.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use deco_core::{UiConnectionState, UiSnapshot};
use pydeco::Read;
use pydeco::simulator::{Fault, PasswordAnswer, SessionAnswer, Simulator, short_times};
use tokio::sync::watch;
use tokio::time::timeout;

use crate::SavedLogin;
use crate::lock;
use crate::record::{RecordFile, TestFolder};
use crate::session::{Command, Handle, Shell, session, text};

struct Screen {
    shown: watch::Sender<UiSnapshot>,
    saved: Arc<Mutex<Vec<SavedLogin>>>,
    secrets: [String; 2],
}

impl Shell for Screen {
    fn show(&self, snapshot: UiSnapshot) {
        let sent = serde_json::to_string(&snapshot).expect("serialises");
        assert!(!self.secrets.iter().any(|secret| sent.contains(secret)));
        self.shown.send_replace(snapshot);
    }

    fn visible(&self) -> bool {
        true
    }

    fn save_login(&self, login: SavedLogin, _: u64) -> impl Future<Output = bool> + Send + 'static {
        lock(&self.saved).push(login);
        std::future::ready(true)
    }
}

/// One run of the app.
struct App {
    session: Handle,
    shown: watch::Receiver<UiSnapshot>,
    saved: Arc<Mutex<Vec<SavedLogin>>>,
}

impl App {
    fn start(router: &Simulator, folder: &TestFolder) -> Self {
        let (sender, shown) = watch::channel(crate::disconnected());
        let saved = Arc::default();
        let screen = Screen {
            shown: sender,
            saved: Arc::clone(&saved),
            secrets: [router.email().into(), router.password().into()],
        };
        let connector = Arc::new(router.connector(short_times()));
        let store = RecordFile::new(Some(folder.0.clone()));
        let (session, task) = session(connector, store, screen);
        tokio::spawn(task.run());
        Self {
            session,
            shown,
            saved,
        }
    }

    async fn connect(&self, login: SavedLogin) -> Result<(), &'static str> {
        let save = Some(0);
        self.session.send(Command::Connect { login, save }).await
    }

    async fn until(&mut self, what: impl Fn(&UiSnapshot) -> bool) -> UiSnapshot {
        let found = timeout(Duration::from_secs(60), self.shown.wait_for(|s| what(s)));
        if let Ok(snapshot) = found.await {
            return snapshot.expect("the session runs").clone();
        }
        let last = self.shown.borrow();
        let state = last.connection.state;
        panic!("still {} {state:?} {}", last.status, last.error)
    }

    async fn until_state(&mut self, state: UiConnectionState) -> UiSnapshot {
        self.until(|s| s.connection.state == state).await
    }

    async fn until_connected(&mut self) -> UiSnapshot {
        self.until(|s| s.status == "connected").await
    }
}

fn login(router: &Simulator) -> SavedLogin {
    SavedLogin {
        host: router.address().into(),
        email: router.email().into(),
        password: router.password().into(),
    }
}

async fn simulator() -> Simulator {
    Simulator::start().await.expect("a simulated router")
}

#[tokio::test]
async fn sign_in_refresh_and_disconnect() {
    let router = simulator().await;
    let folder = TestFolder::new("sign-in");
    let mut app = App::start(&router, &folder);
    router.change(|now| drop(now.faults.insert(Read::Upnp, Fault::Status(12))));

    app.connect(login(&router)).await.expect("accepted");
    let first = app.until_connected().await;
    assert_eq!(first.internet, "online");
    assert_eq!(first.units.len(), 3);
    assert!(first.units.iter().any(|unit| unit.nickname == "Lighthouse"));
    assert!(first.clients_reported && !first.clients.is_empty());
    // Every value was asked for once, and a missing function stops nothing.
    app.until(|s| s.log.len() == Read::ALL.len() + 1).await;
    let log = app.shown.borrow().log.clone();
    let failed: Vec<_> = log.iter().filter(|line| !line.ok).collect();
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(failed[0].endpoint.starts_with("upnp 0x"));

    assert_eq!(*lock(&app.saved), [login(&router)]);
    let file = std::fs::read_to_string(folder.0.join("session.json")).expect("a file");
    assert!(file.contains(router.host_key().as_str()));
    assert!(!file.contains(router.password()) && !file.contains(router.email()));

    // Nothing is due yet, so a refresh sends nothing.
    let requests = router.counts().requests.len();
    app.shown.mark_unchanged();
    app.session.send(Command::Pull).await.expect("pull");
    app.shown.changed().await.expect("an answer");
    assert_eq!(router.counts().requests.len(), requests);

    app.session.send(Command::Disconnect).await.expect("done");
    let last = app.until(|s| s.status == "disconnected").await;
    assert!(!last.units_reported);
    let counts = router.counts();
    assert_eq!((counts.logins, counts.other_logins), (1, 0));
    // The router's side of the connection ends a moment later.
    let free = async {
        while router.counts().open_channels > 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let free = timeout(Duration::from_secs(1), free).await;
    assert_eq!(free, Ok(()), "the session is free for another app");
}

#[tokio::test]
async fn a_wrong_password_stays_locked_after_a_restart() {
    let router = simulator().await;
    let folder = TestFolder::new("wrong-password");
    let mut app = App::start(&router, &folder);
    let wrong = SavedLogin {
        password: "synthetic-wrong".into(),
        ..login(&router)
    };
    app.connect(wrong.clone()).await.expect("accepted");
    let locked = app.until_state(UiConnectionState::Locked).await;
    assert_eq!(locked.error, text::REJECTED);
    app.session.send(Command::Pull).await.expect("pull");
    let resumed = app.session.send(Command::Resume).await;
    assert_eq!(resumed, Err(text::LOCKED));
    assert!(lock(&app.saved).is_empty());
    app.session.send(Command::Stop).await.expect("stopped");
    assert_eq!(router.counts().logins, 1);

    // The next start has the right login, but does not use it.
    let mut app = App::start(&router, &folder);
    let start = app.session.send(Command::Start(login(&router))).await;
    assert_eq!(start, Err(text::LOCKED));
    app.until_state(UiConnectionState::Locked).await;
    assert_eq!(router.counts().logins, 1);

    app.connect(login(&router)).await.expect("accepted");
    app.until_connected().await;
    app.session.send(Command::Stop).await.expect("stopped");
    assert_eq!(router.counts().logins, 2);

    let mut app = App::start(&router, &folder);
    let start = app.session.send(Command::Start(login(&router))).await;
    assert_eq!(start, Ok(()), "unlocked for good");
    app.until_connected().await;
}

#[tokio::test]
async fn a_connection_cut_after_the_password_locks() {
    let router = simulator().await;
    let folder = TestFolder::new("cut");
    let mut app = App::start(&router, &folder);
    router.change(|now| now.password = PasswordAnswer::Cut);
    app.connect(login(&router)).await.expect("accepted");
    let locked = app.until_state(UiConnectionState::Locked).await;
    assert_eq!(locked.error, text::UNCERTAIN);
    assert_eq!(router.counts().logins, 1);
}

#[tokio::test]
async fn a_changed_key_stops_the_password() {
    let router = simulator().await;
    let folder = TestFolder::new("changed-key");
    let mut app = App::start(&router, &folder);
    app.connect(login(&router)).await.expect("accepted");
    app.until_connected().await;
    app.session.send(Command::Stop).await.expect("stopped");
    let old = router.host_key();

    router.change_host_keys();
    let mut app = App::start(&router, &folder);
    let start = app.session.send(Command::Start(login(&router))).await;
    assert_eq!(start, Ok(()));
    let shown = app.until_state(UiConnectionState::HostKeyChanged).await;
    assert_eq!(shown.connection.old_fingerprint, old.as_str());
    let new = shown.connection.new_fingerprint;
    assert_eq!(new, router.host_key().as_str());
    let refused = app.connect(login(&router)).await;
    assert_eq!(refused, Err(text::HOST_KEY_CHANGED));
    assert_eq!(router.counts().logins, 1, "no password for the new key");

    app.session.send(Command::Trust(new)).await.expect("stored");
    app.until_state(UiConnectionState::None).await;
    assert_eq!(router.counts().logins, 1, "trust alone does not connect");
    app.connect(login(&router)).await.expect("accepted");
    app.until_connected().await;
}

#[tokio::test]
async fn a_taken_session_is_left_alone() {
    let router = simulator().await;
    let folder = TestFolder::new("taken");
    let mut app = App::start(&router, &folder);
    router.change(|now| now.session = SessionAnswer::Goodbye(3));
    app.connect(login(&router)).await.expect("accepted");
    let waiting = app.until_state(UiConnectionState::Waiting).await;
    assert!(waiting.connection.retry_at_unix.is_some());
    router.heal();
    app.session.send(Command::Pull).await.expect("pull");
    let refused = app.connect(login(&router)).await;
    assert_eq!(refused, Err(text::SESSION_TAKEN));
    assert_eq!(router.counts().logins, 1);
    // One attempt at the end of the 30 seconds.
    app.until_connected().await;
    assert_eq!(router.counts().logins, 2);

    router.take_session(Duration::from_secs(60));
    // The next refresh after the goodbye has arrived notices it.
    let taken = |s: &UiSnapshot| s.connection.state == UiConnectionState::Waiting;
    while !taken(&app.shown.borrow_and_update()) {
        app.session.send(Command::Pull).await.expect("pull");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(router.counts().logins, 2);
}

#[tokio::test]
async fn a_closed_port_is_no_failed_login() {
    let router = simulator().await;
    let folder = TestFolder::new("closed-port");
    let mut app = App::start(&router, &folder);
    router.close_port().await;
    app.connect(login(&router)).await.expect("accepted");
    let shown = app.until_state(UiConnectionState::Unreachable).await;
    assert_eq!(shown.error, text::NO_ANSWER);
    router.open_port().await.expect("the same port");
    app.connect(login(&router)).await.expect("accepted");
    app.until_connected().await;
    assert_eq!(router.counts().logins, 1);
}

/// The real sockets, SSH and file under one change, its undo and a lost answer.
#[cfg(feature = "safe-writes")]
#[tokio::test]
async fn night_mode_goes_off_and_on_again() {
    use crate::{LightStage, LightState};
    use pydeco::simulator::ChangeAnswer;

    const CHANGE: u16 = 0x401B;

    async fn light(app: &App) -> LightState {
        let (sender, light) = tokio::sync::oneshot::channel();
        let sent = app.session.send(Command::Light(sender)).await;
        assert_eq!(sent, Ok(()));
        light.await.expect("an answer")
    }
    async fn press(app: &App, on: bool) -> Result<(), &'static str> {
        let seen = light(app).await.reply.expect("a reply");
        let seen = crate::arguments::light_reply(&seen).expect("JSON");
        app.session.send(Command::NightMode { on, seen }).await
    }
    let changes = |router: &Simulator| {
        let requests = router.counts().requests;
        requests.iter().filter(|it| it.opcode == CHANGE).count()
    };

    let router = simulator().await;
    let folder = TestFolder::new("night-mode");
    // The answer of a real BE63, and a mesh of such units.
    let answer = serde_json::json!({
        "enable": true,
        "enable_night_mode": true,
        "led_individual_control": false,
        "schedule": [],
        "time_begin": 1320,
        "time_end": 420,
    });
    router.set_reply(Read::LedSchedule, answer.clone());
    let mut units = router.reply(Read::DeviceList);
    for unit in units["device_list"].as_array_mut().expect("units") {
        unit["device_model"] = "BE63".into();
    }
    router.set_reply(Read::DeviceList, units);
    router.set_firmware(None, "1.3.5 Build 26071712 Rel. 18941");

    let mut app = App::start(&router, &folder);
    app.connect(login(&router)).await.expect("accepted");
    let shown = app.until(|s| !s.led_schedule.is_empty()).await;
    assert_eq!(shown.led_schedule, "On · Night mode 22:00–07:00");
    assert_eq!(light(&app).await.night_mode, Some(true));
    assert!(press(&app, false).await.is_err(), "the switch is off");
    app.session
        .send(Command::AllowChanges(true))
        .await
        .expect("on");

    assert_eq!(press(&app, false).await, Ok(()));
    let after = light(&app).await;
    assert_eq!(after.night_mode, Some(false));
    assert_eq!(after.change.expect("a change").stage, LightStage::Done);
    assert_eq!(press(&app, true).await, Ok(()));
    assert_eq!(router.reply(Read::LedSchedule), answer, "all as before");
    assert_eq!(changes(&router), 2);

    router.change(|now| now.change = ChangeAnswer::CutAfterApplying);
    assert_eq!(press(&app, false).await, Ok(()));
    let stage = light(&app).await.change.expect("a change").stage;
    assert_eq!(stage, LightStage::Checking);
    let file = std::fs::read_to_string(folder.0.join("session.json")).expect("a file");
    assert!(file.contains("\"wanted\""), "the note is on the disk");
    timeout(Duration::from_secs(60), async {
        while light(&app).await.change.expect("a change").stage != LightStage::Done {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("the result is read");
    assert_eq!((changes(&router), router.counts().logins), (3, 2));
}
