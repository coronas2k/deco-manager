//! The session against a router made of a script. Time is simulated.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

use deco_core::session::{LockReason, Record, StorageError};
use pydeco::{ChangeRead, FoundDeco, PortCheckError, RawReply, SearchError, SignedIn, Unit};
use secrecy::ExposeSecret;
use serde_json::{Value, json};
use tokio::sync::Notify;
use tokio::time::sleep;

use super::*;
use crate::lock;

#[path = "session/changes_tests.rs"]
mod changes_tests;
#[path = "session/home_tests.rs"]
mod home_tests;
#[path = "session/wifi_tests.rs"]
mod wifi_tests;

const SECRET: &str = "synthetic-secret";
const KEY: &str = "SHA256:first";
const OTHER_KEY: &str = "SHA256:second";
const READ_TIME: Duration = Duration::from_millis(100);

/// What one sign-in does. The default works.
#[derive(Default)]
struct Script {
    fails_before_password: Option<SignInError>,
    waits_before_password: bool,
    waits_after_password: bool,
    fails_after_password: Option<SignInError>,
}

fn before(error: SignInError) -> Script {
    Script {
        fails_before_password: Some(error),
        ..Script::default()
    }
}

fn after(error: SignInError) -> Script {
    Script {
        fails_after_password: Some(error),
        ..Script::default()
    }
}

struct Attempt {
    address: String,
    trusted: Option<Fingerprint>,
    /// `None` until the password went out.
    password: Option<String>,
}

#[derive(Default)]
struct World {
    scripts: Mutex<VecDeque<Script>>,
    attempts: Mutex<Vec<Attempt>>,
    go_on: Notify,
    reads: Mutex<Vec<&'static str>>,
    failing_read: Mutex<Option<(&'static str, ReadError)>>,
    lost: Mutex<Option<LinkLost>>,
    changes: changes_tests::Light,
    open: AtomicUsize,

    record: Mutex<Option<Record>>,
    disk_full: AtomicBool,

    shown: Mutex<Vec<UiSnapshot>>,
    hidden: AtomicBool,
    saved: Mutex<Vec<(SavedLogin, u64)>>,
    login_store_locked: AtomicBool,
    shared: AtomicBool,
}

struct FakeRouter(Arc<World>);
struct FakeLink(Arc<World>);
struct FakeStore(Arc<World>);
struct FakeShell(Arc<World>);

impl Connector for FakeRouter {
    type Link = FakeLink;

    async fn search(&self) -> Result<Vec<FoundDeco>, SearchError> {
        unreachable!("the session never searches")
    }

    async fn discover(&self, _: &str) -> Result<Unit, DiscoverError> {
        unreachable!("sign_in does this")
    }

    async fn check_port(&self, _: &str) -> Result<(), PortCheckError> {
        self.0.changes.check_port()
    }

    async fn sign_in<F, Fut>(
        &self,
        login: Login,
        before_password: F,
    ) -> Result<SignedIn<FakeLink>, SignInError>
    where
        F: FnOnce(Fingerprint) -> Fut + Send,
        Fut: Future<Output = Result<(), Stop>> + Send,
    {
        let world = &self.0;
        let script = lock(&world.scripts).pop_front().unwrap_or_default();
        lock(&world.attempts).push(Attempt {
            address: login.address.clone(),
            trusted: login.trusted.clone(),
            password: None,
        });
        if script.waits_before_password {
            world.go_on.notified().await;
        }
        if let Some(error) = script.fails_before_password {
            return Err(error);
        }
        let host_key = login.trusted.unwrap_or(Fingerprint::new(KEY));
        before_password(host_key.clone())
            .await
            .map_err(|Stop| SignInError::Stopped)?;
        let marked = lock(&world.record).clone().expect("a record");
        assert!(marked.login_started_ms.is_some(), "marker before password");
        lock(&world.attempts).last_mut().expect("this one").password =
            Some(login.password.expose_secret().to_owned());
        if script.waits_after_password {
            world.go_on.notified().await;
        }
        if let Some(error) = script.fails_after_password {
            return Err(error);
        }
        *lock(&world.lost) = None;
        assert_eq!(world.open.fetch_add(1, SeqCst), 0, "one session only");
        let link = FakeLink(Arc::clone(world));
        Ok(SignedIn { link, host_key })
    }
}

impl Drop for FakeLink {
    fn drop(&mut self) {
        self.0.open.fetch_sub(1, SeqCst);
    }
}

impl Link for FakeLink {
    async fn read(&mut self, read: Read) -> Result<Value, ReadError> {
        sleep(READ_TIME).await;
        if let Some(lost) = self.lost() {
            return Err(lost.into());
        }
        lock(&self.0.reads).push(read.name());
        if let Some((name, error)) = &*lock(&self.0.failing_read)
            && *name == read.name()
        {
            return Err(error.clone());
        }
        if let Some(reply) = self.0.changes.reply(read) {
            return reply;
        }
        Ok(match read {
            Read::DeviceList => json!({ "device_list": [
                { "mac": "02-00-00-00-00-01", "role": "master", "inet_status": "online" }
            ]}),
            Read::ClientList => json!({ "client_list": [] }),
            _ => json!({}),
        })
    }

    async fn read_for_change(&mut self, read: ChangeRead) -> Result<RawReply, ReadError> {
        let reply = self.read(read.read()).await?;
        let raw = self.0.changes.raw(read.read());
        Ok(raw.unwrap_or_else(|| RawReply::new(reply)))
    }

    async fn change(&mut self, change: &pydeco::Change) -> Result<(), ReadError> {
        sleep(READ_TIME).await;
        lock(&self.0.reads).push("change");
        // The note has to be on the disk by now.
        let record = lock(&self.0.record).clone().expect("a record");
        let note = record.change.expect("a note");
        assert_eq!((&note.wanted, note.unclear), (change.wanted(), None));
        assert_eq!(note.kind, change.kind().name());
        let result = self.0.changes.change(change);
        if let Err(ReadError::Lost(lost)) = result {
            *lock(&self.0.lost) = Some(lost);
        }
        result
    }

    fn take_record(&mut self) -> Option<CallRecord> {
        None
    }

    fn lost(&self) -> Option<LinkLost> {
        *lock(&self.0.lost)
    }

    async fn close(self) {}
}

impl RecordStore for FakeStore {
    fn load(&self) -> Result<Option<Record>, StorageError> {
        Ok(lock(&self.0.record).clone())
    }

    fn save(&self, record: &Record) -> Result<(), StorageError> {
        if self.0.disk_full.load(SeqCst) {
            return Err(StorageError);
        }
        *lock(&self.0.record) = Some(record.clone());
        Ok(())
    }
}

impl Shell for FakeShell {
    fn show(&self, snapshot: UiSnapshot) {
        let text = serde_json::to_string(&snapshot).expect("serialises");
        assert!(!text.contains(SECRET) && !text.contains("example.com"));
        lock(&self.0.shown).push(snapshot);
    }

    fn visible(&self) -> bool {
        !self.0.hidden.load(SeqCst)
    }

    fn save_login(
        &self,
        login: SavedLogin,
        ticket: u64,
    ) -> impl Future<Output = bool> + Send + 'static {
        lock(&self.0.saved).push((login, ticket));
        std::future::ready(!self.0.login_store_locked.load(SeqCst))
    }

    fn shared(&self) -> bool {
        self.0.shared.load(SeqCst)
    }

    /// The desk of the simulated home.
    fn own_addresses(&self) -> OwnAddresses {
        OwnAddresses {
            ips: vec![[192, 0, 2, 102].into()],
            macs: Vec::new(),
        }
    }
}

/// One run of the app. `world` outlives it.
struct App {
    world: Arc<World>,
    session: Handle,
}

impl App {
    fn start(world: &Arc<World>) -> Self {
        let (session, task) = session(
            Arc::new(FakeRouter(Arc::clone(world))),
            FakeStore(Arc::clone(world)),
            FakeShell(Arc::clone(world)),
        );
        tokio::spawn(task.run());
        let world = Arc::clone(world);
        Self { world, session }
    }

    /// Signed in with the saved login, everything read.
    async fn connected(world: &Arc<World>) -> Self {
        let app = Self::start(world);
        assert_eq!(app.send(Command::Start(login())).await, Ok(()));
        app.wait(10).await;
        assert_eq!(app.last().status, "connected");
        app
    }

    async fn send(&self, command: Command) -> Answer {
        self.session.send(command).await
    }

    async fn typed(&self) -> Answer {
        let login = login();
        let save = Some(7);
        self.send(Command::Connect { login, save }).await
    }

    async fn with_saved_login(&self) -> Answer {
        let login = login();
        self.send(Command::Connect { login, save: None }).await
    }

    async fn wait(&self, seconds: u64) {
        sleep(Duration::from_secs(seconds)).await;
    }

    fn script(&self, script: Script) {
        lock(&self.world.scripts).push_back(script);
    }

    fn attempts(&self) -> usize {
        lock(&self.world.attempts).len()
    }

    /// Password attempts at the router.
    fn passwords(&self) -> usize {
        let attempts = lock(&self.world.attempts);
        attempts.iter().filter(|a| a.password.is_some()).count()
    }

    fn open(&self) -> usize {
        self.world.open.load(SeqCst)
    }

    fn reads(&self) -> usize {
        lock(&self.world.reads).len()
    }

    fn last(&self) -> UiSnapshot {
        lock(&self.world.shown).last().cloned().expect("a snapshot")
    }

    fn shown(&self) -> usize {
        lock(&self.world.shown).len()
    }

    fn state(&self) -> UiConnectionState {
        self.last().connection.state
    }

    fn lock_reason(&self) -> Option<LockReason> {
        let record = lock(&self.world.record).clone()?;
        record.lock.map(|lock| lock.reason)
    }
}

fn login() -> SavedLogin {
    SavedLogin {
        host: "192.0.2.1".into(),
        email: "person@example.com".into(),
        password: SECRET.into(),
    }
}

fn world() -> Arc<World> {
    Arc::default()
}

/// How many values a connection asks for. Some are only read for a change.
pub(crate) fn planned() -> usize {
    ReadCache::default()
        .due(std::time::Instant::now(), false)
        .len()
}

#[tokio::test(start_paused = true)]
async fn without_a_login_nothing_is_sent() {
    let app = App::start(&world());
    assert_eq!(app.send(Command::Pull).await, Ok(()));
    assert_eq!(app.send(Command::Resume).await, Err(text::NOT_CONNECTED));
    assert_eq!(app.send(Command::Pause).await, Err(text::NOT_CONNECTED));
    app.wait(1000).await;
    assert_eq!(app.attempts(), 0);
    assert_eq!(app.last().status, "disconnected");
}

#[tokio::test(start_paused = true)]
async fn start_connects_once_and_shows_the_fast_values_first() {
    let app = App::connected(&world()).await;
    assert_eq!((app.passwords(), app.open()), (1, 1));
    assert_eq!(app.reads(), planned(), "every value once");

    let shown = lock(&app.world.shown).clone();
    let first = shown.iter().find(|s| s.status == "connected");
    let first = first.expect("connected");
    assert!(first.units_reported && first.clients_reported);
    assert_eq!(first.internet, "online");
    let before = shown.iter().take_while(|s| s.status != "connected");
    assert!(before.skip(1).all(|s| s.status == "connecting"));
    let after = shown.iter().filter(|s| s.status == "connected").count();
    assert!((2..6).contains(&after), "news while slow values arrive");
    // The login came from the store.
    assert!(lock(&app.world.saved).is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_refresh_reads_only_what_is_due() {
    let app = App::connected(&world()).await;
    let (reads, shown) = (app.reads(), app.shown());
    app.send(Command::Pull).await.expect("pull");
    app.wait(1).await;
    assert_eq!(app.reads(), reads, "values are fresh");
    assert_eq!(app.shown(), shown + 1, "but there is an answer");

    app.wait(30).await;
    app.send(Command::Pull).await.expect("pull");
    app.wait(5).await;
    assert_eq!(app.reads(), reads + 3, "the client list has more time");
    assert_eq!(app.shown(), shown + 2, "one answer for one refresh");
    assert_eq!(app.attempts(), 1);
}

/// The client list is the slowest read by far, so it is asked every two minutes, or
/// when the user presses Refresh.
#[tokio::test(start_paused = true)]
async fn the_client_list_is_read_every_two_minutes_and_on_request() {
    let app = App::connected(&world()).await;
    let lists = || {
        let reads = lock(&app.world.reads);
        reads.iter().filter(|it| **it == "client_list").count()
    };
    for _ in 0..3 {
        app.wait(31).await;
        app.send(Command::Pull).await.expect("pull");
    }
    assert_eq!(lists(), 1);
    app.wait(31).await;
    app.send(Command::Pull).await.expect("pull");
    app.wait(1).await;
    assert_eq!(lists(), 2);

    // Within 30 seconds even the user gets the value that is there, and the press
    // is not remembered.
    app.send(Command::Refresh).await.expect("refresh");
    app.wait(31).await;
    app.send(Command::Pull).await.expect("pull");
    app.wait(1).await;
    assert_eq!(lists(), 2);

    // The page's own request does not take the user's away.
    app.send(Command::Refresh).await.expect("refresh");
    app.send(Command::Pull).await.expect("pull");
    app.wait(5).await;
    assert_eq!(lists(), 3);
}

#[test]
fn the_log_tells_where_the_time_went() {
    let milliseconds = Duration::from_millis;
    let timing = Timing {
        pause: milliseconds(100),
        first: Some(milliseconds(2500)),
        rest: milliseconds(6000),
        parts: 16,
        asked_twice: false,
    };
    let mut record = CallRecord {
        read: Read::ClientList,
        started: UNIX_EPOCH,
        took: milliseconds(8600),
        timing,
        outcome: Ok(123_161),
    };
    let note = |record: &CallRecord| log_entry(record).note;
    assert_eq!(
        note(&record),
        "123161 bytes · 8600 ms (pause 100, answer 2500, 15 more parts 6000)"
    );
    record.timing.parts = 1;
    record.timing.asked_twice = true;
    assert_eq!(
        note(&record),
        "123161 bytes · 8600 ms (pause 100, answer 2500, asked twice)"
    );
    record.timing = Timing::default();
    record.outcome = Err(ReadError::TimedOut);
    assert_eq!(note(&record), "the router did not answer in time · 8600 ms");
}

#[tokio::test(start_paused = true)]
async fn a_typed_login_is_saved_after_the_router_accepted_it() {
    let app = App::start(&world());
    app.script(Script {
        waits_after_password: true,
        ..Script::default()
    });
    assert_eq!(app.typed().await, Ok(()));
    app.wait(1).await;
    assert_eq!(app.last().status, "connecting");
    assert!(lock(&app.world.saved).is_empty());
    app.world.go_on.notify_one();
    app.wait(10).await;
    assert_eq!(*lock(&app.world.saved), [(login(), 7)]);
    assert!(!app.last().connection.login_not_saved);
}

#[tokio::test(start_paused = true)]
async fn the_app_works_without_a_login_store() {
    let world = world();
    world.login_store_locked.store(true, SeqCst);
    let app = App::start(&world);
    app.typed().await.expect("accepted");
    app.wait(10).await;
    assert_eq!(app.last().status, "connected");
    assert!(app.last().connection.login_not_saved);
}

#[tokio::test(start_paused = true)]
async fn a_refused_password_locks_until_it_is_typed_again() {
    let world = world();
    let app = App::start(&world);
    app.script(after(SignInError::Rejected));
    app.send(Command::Start(login())).await.expect("accepted");
    app.wait(10).await;
    assert_eq!(app.state(), UiConnectionState::Locked);
    assert_eq!(app.last().error, text::REJECTED);
    assert_eq!(app.lock_reason(), Some(LockReason::Rejected));

    // Nothing but a typed password gets past it, also after a restart.
    for app in [app, App::start(&world)] {
        let _ = app.send(Command::Start(login())).await;
        assert_eq!(app.with_saved_login().await, Err(text::LOCKED));
        assert_eq!(app.send(Command::Resume).await, Err(text::LOCKED));
        app.send(Command::Leave).await.expect("leave");
        assert_eq!(app.send(Command::Resume).await, Ok(()), "a return");
        app.send(Command::Pull).await.expect("pull");
        app.wait(3600).await;
        assert_eq!(app.passwords(), 1);
        assert_eq!(app.state(), UiConnectionState::Locked);
        assert!(lock(&world.saved).is_empty());
        app.send(Command::Stop).await.expect("stop");
    }

    let app = App::start(&world);
    app.typed().await.expect("accepted");
    app.wait(10).await;
    assert_eq!(app.passwords(), 2);
    assert_eq!(app.last().status, "connected");
    assert_eq!(app.lock_reason(), None);
}

#[tokio::test(start_paused = true)]
async fn an_unknown_result_locks_as_well() {
    let app = App::start(&world());
    app.script(after(SignInError::LostAfterPassword));
    app.typed().await.expect("accepted");
    app.wait(100).await;
    assert_eq!(app.state(), UiConnectionState::Locked);
    assert_eq!(app.lock_reason(), Some(LockReason::Uncertain));
    assert_eq!(app.passwords(), 1);
    assert!(lock(&app.world.saved).is_empty());
}

#[tokio::test(start_paused = true)]
async fn no_password_goes_out_when_the_marker_cannot_be_saved() {
    let world = world();
    world.disk_full.store(true, SeqCst);
    let app = App::start(&world);
    app.typed().await.expect("accepted");
    app.wait(100).await;
    assert_eq!((app.attempts(), app.passwords()), (1, 0));
    assert_eq!(app.last().status, "failed");
    assert_eq!(app.last().error, text::NOT_STORED);
}

#[tokio::test(start_paused = true)]
async fn a_changed_key_waits_for_the_user() {
    let world = world();
    App::connected(&world)
        .await
        .send(Command::Stop)
        .await
        .expect("stop");
    let app = App::start(&world);
    app.script(before(SignInError::HostKeyChanged {
        trusted: Fingerprint::new(KEY),
        seen: Fingerprint::new(OTHER_KEY),
    }));
    app.send(Command::Start(login())).await.expect("accepted");
    app.wait(1).await;
    let connection = app.last().connection;
    assert_eq!(connection.state, UiConnectionState::HostKeyChanged);
    assert_eq!(connection.old_fingerprint, KEY);
    assert_eq!(connection.new_fingerprint, OTHER_KEY);

    assert_eq!(app.typed().await, Err(text::HOST_KEY_CHANGED));
    let wrong = app.send(Command::Trust(KEY.into())).await;
    assert_eq!(wrong, Err(text::NOT_THIS_KEY));
    app.send(Command::Pull).await.expect("pull");
    app.wait(100).await;
    assert_eq!(app.attempts(), 2);

    app.send(Command::Trust(OTHER_KEY.into()))
        .await
        .expect("trusted");
    app.wait(100).await;
    assert_eq!(app.attempts(), 2, "trust does not connect");
    assert_eq!(app.state(), UiConnectionState::None);

    app.with_saved_login().await.expect("accepted");
    app.wait(10).await;
    assert_eq!(app.last().status, "connected");
    let trusted = lock(&world.attempts)
        .last()
        .expect("attempt")
        .trusted
        .clone();
    assert_eq!(trusted, Some(Fingerprint::new(OTHER_KEY)));
}

fn taken() -> SignInError {
    SignInError::Session(ReadError::Lost(LinkLost::AssociationRefused))
}

#[tokio::test(start_paused = true)]
async fn another_app_keeps_the_session_it_took() {
    let app = App::connected(&world()).await;
    *lock(&app.world.lost) = Some(LinkLost::Goodbye(3));
    app.wait(31).await;
    app.script(after(taken()));
    app.send(Command::Pull).await.expect("pull");
    app.wait(1).await;
    assert_eq!(app.state(), UiConnectionState::Waiting);
    let retry = app.last().connection.retry_at_unix.expect("a time");
    assert!((28..=31).contains(&(retry - unix_seconds())));
    assert!(app.last().units_reported, "old values stay");

    // Nobody can shorten the time.
    assert_eq!(app.with_saved_login().await, Err(text::SESSION_TAKEN));
    assert_eq!(app.typed().await, Err(text::SESSION_TAKEN));
    assert_eq!(app.send(Command::Resume).await, Err(text::SESSION_TAKEN));
    app.send(Command::Pull).await.expect("pull");
    app.wait(27).await;
    assert_eq!(app.attempts(), 1);

    // One try at its end, then twice the time.
    app.wait(5).await;
    assert_eq!(app.attempts(), 2);
    assert_eq!(app.state(), UiConnectionState::Waiting);
    app.wait(50).await;
    assert_eq!(app.attempts(), 2);
    app.wait(20).await;
    assert_eq!(app.attempts(), 3);
    assert_eq!(app.last().status, "connected");
}

#[tokio::test(start_paused = true)]
async fn a_hidden_window_does_not_take_the_session_back() {
    let app = App::start(&world());
    app.world.hidden.store(true, SeqCst);
    app.script(after(taken()));
    app.typed().await.expect("accepted");
    app.wait(100).await;
    assert_eq!(app.attempts(), 1);
    assert_eq!(app.last().status, "failed");
    assert_eq!(app.last().error, text::SESSION_TAKEN);
    assert!(lock(&app.world.saved).is_empty());
    // The password was right, so the next look at the app connects.
    app.send(Command::Pull).await.expect("pull");
    app.wait(10).await;
    assert_eq!(app.last().status, "connected");
    assert_eq!(lock(&app.world.saved).len(), 1);
}

/// A refused connection to another address must not change where the back-off
/// ends, nor which key is trusted there.
#[tokio::test(start_paused = true)]
async fn the_trusted_key_belongs_to_the_address_in_use() {
    let app = App::connected(&world()).await;
    *lock(&app.world.lost) = Some(LinkLost::Goodbye(3));
    app.wait(31).await;
    app.send(Command::Pull).await.expect("pull");
    let elsewhere = SavedLogin {
        host: "192.0.2.77".into(),
        ..login()
    };
    let command = Command::Connect {
        login: elsewhere,
        save: Some(0),
    };
    assert_eq!(app.send(command).await, Err(text::SESSION_TAKEN));
    app.wait(40).await;
    let attempts = lock(&app.world.attempts);
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[1].address, "192.0.2.1");
    assert_eq!(attempts[1].trusted, Some(Fingerprint::new(KEY)));
}

#[tokio::test(start_paused = true)]
async fn a_lost_link_is_reported_and_not_opened_again_by_itself() {
    let app = App::connected(&world()).await;
    app.wait(31).await;
    app.send(Command::Pull).await.expect("pull");
    *lock(&app.world.lost) = Some(LinkLost::Closed);
    app.wait(1000).await;
    assert_eq!(app.last().status, "failed");
    assert_eq!(app.last().error, text::LOST);
    assert!(app.last().units_reported, "old values stay");
    assert_eq!(app.attempts(), 1);

    app.send(Command::Pull).await.expect("pull");
    app.wait(10).await;
    assert_eq!(app.attempts(), 2);
    assert_eq!(app.last().status, "connected");
    assert_eq!(app.last().error, "");
}

#[tokio::test(start_paused = true)]
async fn a_failed_read_leaves_the_rest() {
    let world = world();
    *lock(&world.failing_read) = Some(("client_list", ReadError::Status(3)));
    let app = App::connected(&world).await;
    assert!(app.last().units_reported);
    assert!(!app.last().clients_reported);
    assert_eq!(app.open(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_session_that_answers_nothing_is_not_a_connection() {
    let world = world();
    *lock(&world.failing_read) = Some(("device_list", ReadError::TimedOut));
    let app = App::start(&world);
    app.typed().await.expect("accepted");
    app.wait(100).await;
    assert_eq!(app.last().status, "failed");
    assert_eq!(app.last().error, text::NO_FIRST_READ);
    assert_eq!((app.attempts(), app.open()), (1, 0));
}

#[tokio::test(start_paused = true)]
async fn an_absent_router_is_not_a_failed_login() {
    let app = App::start(&world());
    let no_answer = || before(SignInError::Discover(DiscoverError::NoAnswer));
    app.script(no_answer());
    app.send(Command::Start(login())).await.expect("accepted");
    app.wait(1).await;
    assert_eq!(app.state(), UiConnectionState::Unreachable);
    assert_eq!(app.last().error, text::NO_ANSWER);
    for _ in 0..5 {
        app.send(Command::Pull).await.expect("pull");
        app.wait(4).await;
    }
    assert_eq!(app.attempts(), 1, "a refresh waits");
    // The user does not have to.
    app.with_saved_login().await.expect("accepted");
    app.wait(10).await;
    assert_eq!(app.attempts(), 2);
    assert_eq!(app.last().status, "connected");
}

#[tokio::test(start_paused = true)]
async fn an_unsupported_router_is_named() {
    let app = App::start(&world());
    app.script(before(SignInError::TlsOnly));
    app.typed().await.expect("accepted");
    app.wait(1).await;
    assert_eq!(app.state(), UiConnectionState::Unsupported);
    assert_eq!(app.passwords(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_pause_gives_the_session_away_until_the_user_ends_it() {
    let app = App::connected(&world()).await;
    app.send(Command::Pause).await.expect("pause");
    assert_eq!(app.open(), 0);
    assert_eq!(app.state(), UiConnectionState::Paused);
    app.send(Command::Leave).await.expect("leave");
    app.send(Command::Resume).await.expect("a return");
    app.send(Command::Pull).await.expect("pull");
    app.wait(3600).await;
    assert_eq!(app.state(), UiConnectionState::Paused);
    assert_eq!(app.attempts(), 1);
    app.send(Command::Resume).await.expect("resume");
    app.wait(10).await;
    assert_eq!(app.attempts(), 2);
    assert_eq!(app.last().status, "connected");
}

#[tokio::test(start_paused = true)]
async fn a_phone_app_frees_the_session_and_comes_back_once() {
    for leave in [Command::Leave, Command::Suspended] {
        let app = App::connected(&world()).await;
        let shown = app.shown();
        app.send(leave).await.expect("leave");
        assert_eq!((app.open(), app.shown()), (0, shown));
        app.send(Command::Pull).await.expect("pull");
        app.wait(1000).await;
        assert_eq!(app.attempts(), 1, "nothing runs in the background");

        app.script(before(SignInError::Discover(DiscoverError::NoAnswer)));
        app.send(Command::Resume).await.expect("return");
        app.wait(1000).await;
        assert_eq!(app.attempts(), 2, "one try");
        assert_eq!(app.state(), UiConnectionState::Unreachable);
        assert!(app.last().units_reported, "the last values stay");
    }
}

/// Android can pause the app without hiding the page, and tells about a normal
/// return twice, in either order.
#[tokio::test(start_paused = true)]
async fn the_system_and_the_page_count_as_one_return() {
    let app = App::connected(&world()).await;
    app.send(Command::Suspended).await.expect("suspended");
    app.send(Command::Resumed).await.expect("resumed");
    app.wait(10).await;
    assert_eq!((app.attempts(), app.open()), (2, 1));

    for page_first in [true, false] {
        let app = App::connected(&world()).await;
        app.send(Command::Suspended).await.expect("suspended");
        app.send(Command::Leave).await.expect("leave");
        app.script(before(SignInError::Discover(DiscoverError::NoAnswer)));
        for page in [page_first, !page_first] {
            let command = if page {
                Command::Resume
            } else {
                Command::Resumed
            };
            app.send(command).await.expect("a return");
            app.wait(10).await;
        }
        assert_eq!(app.attempts(), 2, "page first: {page_first}");
    }

    // The user's own pause outlives a return.
    app.send(Command::Pause).await.expect("pause");
    app.send(Command::Leave).await.expect("leave");
    app.send(Command::Resumed).await.expect("resumed");
    app.send(Command::Resume).await.expect("a return");
    assert_eq!(app.state(), UiConnectionState::Paused);
}

/// The login store can answer after the user has left. What waits for it then
/// waits for the return as well.
#[tokio::test(start_paused = true)]
async fn nothing_signs_in_while_a_phone_app_is_away() {
    for leave in [Command::Leave, Command::Suspended] {
        for start in [true, false] {
            let app = App::start(&world());
            let back = match leave {
                Command::Leave => Command::Resume,
                _ => Command::Resumed,
            };
            let leave = match leave {
                Command::Leave => Command::Leave,
                _ => Command::Suspended,
            };
            app.send(leave).await.expect("leave");
            if start {
                app.send(Command::Start(login())).await.expect("kept");
            } else {
                app.typed().await.expect("kept");
            }
            app.send(Command::Pull).await.expect("pull");
            app.wait(1000).await;
            assert_eq!(app.attempts(), 0, "nobody is watching");

            app.send(back).await.expect("return");
            app.wait(1000).await;
            assert_eq!((app.attempts(), app.passwords()), (1, 1));
            assert_eq!(app.last().status, "connected");
        }
    }
}

/// A password typed again ends the lock, also when the user left in between.
#[tokio::test(start_paused = true)]
async fn a_typed_password_keeps_its_right_until_the_return() {
    let app = App::start(&world());
    app.script(after(SignInError::Rejected));
    app.typed().await.expect("accepted");
    app.wait(10).await;
    assert_eq!(app.state(), UiConnectionState::Locked);
    app.send(Command::Leave).await.expect("leave");
    app.typed().await.expect("kept");
    app.wait(100).await;
    assert_eq!(app.passwords(), 1);
    app.send(Command::Resume).await.expect("return");
    app.wait(10).await;
    assert_eq!(app.passwords(), 2);
    assert_eq!(app.last().status, "connected");
}

/// A question of the system pauses the app like a user who leaves. The sign-in
/// goes on up to the password, which waits for the return.
#[tokio::test(start_paused = true)]
async fn the_password_waits_for_the_end_of_a_system_question() {
    for back_before_password in [true, false] {
        let app = App::start(&world());
        app.script(Script {
            waits_before_password: true,
            ..Script::default()
        });
        app.typed().await.expect("accepted");
        app.wait(1).await;
        app.send(Command::Suspended).await.expect("suspended");
        if back_before_password {
            app.send(Command::Resumed).await.expect("resumed");
        }
        app.world.go_on.notify_one();
        app.wait(100).await;
        if !back_before_password {
            assert_eq!((app.passwords(), app.lock_reason()), (0, None));
            app.send(Command::Resumed).await.expect("resumed");
            app.wait(100).await;
        }
        assert_eq!(app.passwords(), 1);
        assert_eq!(app.attempts(), if back_before_password { 1 } else { 2 });
        assert_eq!(app.last().status, "connected");
        assert_eq!(lock(&app.world.saved).len(), 1);
    }
}

/// Both are ready at the same moment.
#[tokio::test(start_paused = true)]
async fn leaving_comes_before_the_password() {
    for leave in [Command::Leave, Command::Suspended] {
        let app = App::start(&world());
        app.script(Script {
            waits_before_password: true,
            ..Script::default()
        });
        app.typed().await.expect("accepted");
        app.wait(1).await;
        app.world.go_on.notify_one();
        drop(app.session.post(leave));
        app.wait(100).await;
        assert_eq!((app.passwords(), app.lock_reason()), (0, None));
    }
}

#[tokio::test(start_paused = true)]
async fn the_try_after_the_wait_needs_the_app_on_the_screen() {
    let app = App::start(&world());
    app.script(Script {
        waits_after_password: true,
        fails_after_password: Some(taken()),
        ..Script::default()
    });
    app.typed().await.expect("accepted");
    app.wait(1).await;
    app.send(Command::Suspended).await.expect("suspended");
    app.world.go_on.notify_one();
    app.wait(1000).await;
    assert_eq!(app.passwords(), 1, "nobody is watching");
    app.send(Command::Resumed).await.expect("resumed");
    app.wait(10).await;
    assert_eq!(app.passwords(), 2);
    assert_eq!(app.last().status, "connected");
}

#[tokio::test(start_paused = true)]
async fn disconnect_clears_everything_but_the_saved_login() {
    let app = App::connected(&world()).await;
    app.send(Command::Disconnect).await.expect("disconnect");
    let last = app.last();
    assert_eq!((app.open(), last.status.as_str()), (0, "disconnected"));
    assert!(!last.units_reported && last.host.is_empty());
    app.send(Command::Pull).await.expect("pull");
    app.wait(1000).await;
    assert_eq!(app.attempts(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_sign_in_can_be_stopped_before_the_password() {
    for command in [Command::Disconnect, Command::Pause, Command::Leave] {
        let app = App::start(&world());
        app.script(Script {
            waits_before_password: true,
            ..Script::default()
        });
        app.typed().await.expect("accepted");
        app.wait(1).await;
        app.send(command).await.expect("stopped");
        app.world.go_on.notify_one();
        app.wait(100).await;
        assert_eq!((app.attempts(), app.passwords()), (1, 0));
        assert_eq!((app.open(), app.lock_reason()), (0, None));
        assert_ne!(app.last().status, "connecting");
    }
}

#[tokio::test(start_paused = true)]
async fn after_the_password_the_answer_of_the_router_counts() {
    let app = App::start(&world());
    app.script(Script {
        waits_after_password: true,
        fails_after_password: Some(SignInError::Rejected),
        ..Script::default()
    });
    app.typed().await.expect("accepted");
    app.wait(1).await;
    assert_eq!(app.typed().await, Err(text::BUSY));
    assert_eq!(app.with_saved_login().await, Err(text::BUSY));
    // The system's own question about the local network looks like this.
    assert_eq!(app.send(Command::Suspended).await, Ok(()));
    let disconnect = app.session.post(Command::Disconnect);
    app.wait(1).await;
    app.world.go_on.notify_one();
    assert_eq!(disconnect.await, Ok(Ok(())));
    assert_eq!(app.lock_reason(), Some(LockReason::Rejected));
    assert_eq!(app.state(), UiConnectionState::Locked);
    assert_eq!(app.passwords(), 1);
}

#[tokio::test(start_paused = true)]
async fn an_unused_link_is_closed_and_opened_for_the_next_refresh() {
    let app = App::connected(&world()).await;
    app.wait(3 * 60).await;
    assert_eq!(app.open(), 0);
    assert_eq!(app.last().status, "connected", "not a problem");
    app.send(Command::Pull).await.expect("pull");
    app.wait(10).await;
    assert_eq!((app.open(), app.attempts()), (1, 2));
}

#[tokio::test(start_paused = true)]
async fn two_clicks_leave_time_between_two_attempts() {
    let app = App::connected(&world()).await;
    let start = now();
    app.with_saved_login().await.expect("accepted");
    app.wait(1).await;
    app.with_saved_login().await.expect("accepted");
    while app.attempts() < 3 {
        sleep(READ_TIME).await;
    }
    assert!(now() - start >= Duration::from_secs(5));
}

#[tokio::test(start_paused = true)]
async fn the_end_of_the_app_frees_the_session() {
    let app = App::connected(&world()).await;
    app.send(Command::Stop).await.expect("stop");
    assert_eq!(app.open(), 0);
    assert_eq!(app.send(Command::Pull).await, Err(text::CLOSING));
}

/// The web server: several pages, one session.
fn shared_world() -> Arc<World> {
    let world = world();
    world.shared.store(true, SeqCst);
    world
}

#[tokio::test(start_paused = true)]
async fn on_the_web_connect_leaves_an_open_session_alone() {
    let app = App::connected(&shared_world()).await;
    let reads = app.reads();
    assert_eq!(app.typed().await, Ok(()), "it is there already");
    assert_eq!(app.with_saved_login().await, Ok(()));
    let mut guess = login();
    guess.password = "another".into();
    let save = Some(1);
    let answer = app.send(Command::Connect { login: guess, save }).await;
    assert_eq!(answer, Ok(()), "says nothing about the password");
    let mut login = login();
    login.host = "192.0.2.2".into();
    let answer = app.send(Command::Connect { login, save }).await;
    assert_eq!(answer, Err(text::CONNECTED));
    app.wait(20).await;
    assert_eq!((app.passwords(), app.open()), (1, 1));
    assert_eq!(app.reads(), reads);
    assert_eq!(app.last().status, "connected");
    assert_eq!(app.last().host, "192.0.2.1");
    assert!(lock(&app.world.saved).is_empty());
}

#[tokio::test(start_paused = true)]
async fn on_the_web_two_presses_at_once_make_one_attempt() {
    let app = App::start(&shared_world());
    app.script(after(SignInError::Rejected));
    // Both are in the queue before the task looks at the first.
    let connect = || Command::Connect {
        login: login(),
        save: Some(0),
    };
    let first = app.session.post(connect());
    let second = app.session.post(connect());
    assert_eq!(first.await, Ok(Ok(())));
    assert_eq!(second.await, Ok(Err(text::BUSY)));
    app.wait(100).await;
    assert_eq!(app.passwords(), 1);
    assert_eq!(app.state(), UiConnectionState::Locked);
}

/// The other page pressed while the first attempt waits for its time.
#[tokio::test(start_paused = true)]
async fn on_the_web_a_waiting_attempt_is_not_replaced() {
    let app = App::start(&shared_world());
    app.script(before(SignInError::Connect(
        ConnectFailure::NoCommonAlgorithm,
    )));
    app.typed().await.expect("accepted");
    app.wait(1).await;
    app.typed().await.expect("accepted, and waits for its time");
    assert_eq!(app.typed().await, Err(text::BUSY));
    app.wait(20).await;
    assert_eq!((app.attempts(), app.passwords()), (2, 1));
}

#[tokio::test(start_paused = true)]
async fn on_the_web_connect_replaces_a_dead_link() {
    let app = App::connected(&shared_world()).await;
    *lock(&app.world.lost) = Some(LinkLost::Closed);
    app.wait(10).await;
    assert_eq!(app.typed().await, Ok(()));
    app.wait(10).await;
    assert_eq!((app.passwords(), app.open()), (2, 1));
}

/// The last page went, and the next one also presses Connect.
#[tokio::test(start_paused = true)]
async fn on_the_web_a_return_and_a_press_make_one_attempt() {
    let app = App::connected(&shared_world()).await;
    app.send(Command::Leave).await.expect("leave");
    app.wait(600).await;
    assert_eq!((app.passwords(), app.open()), (1, 0));
    let returned = app.session.post(Command::Resume);
    let login = login();
    let pressed = app.session.post(Command::Connect { login, save: None });
    assert_eq!(returned.await, Ok(Ok(())));
    assert_eq!(pressed.await, Ok(Err(text::BUSY)));
    app.wait(20).await;
    assert_eq!((app.passwords(), app.open()), (2, 1));
}
