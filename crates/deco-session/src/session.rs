//! The one task that owns the connection to the router.
//!
//! Commands send it messages; it signs in, reads and reports with snapshots. It
//! does one thing at a time, so a command takes effect after the running
//! request. `deco_core::session` decides whether a login is allowed, and
//! `deco_core::reads` what is read.

use std::collections::VecDeque;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use deco_core::reads::{Failure, ReadCache};
use deco_core::session::{Asked, LinkEnd, Outcome, RecordStore, Refusal, State, TrustError};
use deco_core::{UiConnection, UiConnectionState, UiLogLine, UiSnapshot};
use pydeco::{AddressError, ConnectFailure, DiscoverError, Fingerprint, Login, SignInError, Stop};
use pydeco::{CallRecord, Connector, Link, LinkLost, Read, ReadError, Timing};
use tokio::sync::{mpsc, oneshot};

use crate::action::{ChangeAction, ChangeRequest};
use crate::guard::{OwnAddresses, Requester};
use crate::login::SavedLogin;
use crate::setting::Setting;

pub mod changes;

/// While slow reads arrive, the screens get news about this often.
const NEWS_EVERY: Duration = Duration::from_secs(2);
/// Lines of the call record that are kept.
const LOG_LINES: usize = 100;

/// Fixed texts for the user. They never hold anything the router or a library said.
pub mod text {
    pub const NOT_CONNECTED: &str = "Not connected to a Deco.";
    pub const CLOSING: &str = "Deco is closing.";
    pub const BUSY: &str = "A sign-in is already running.";
    pub const CONNECTED: &str = "Deco is already connected. Disconnect first to use another login.";
    pub const LOCKED: &str = "Type the password again and press Connect.";
    pub const HOST_KEY_CHANGED: &str =
        "This Deco showed another identity than before. Check it on the Connection screen.";
    pub const PAUSED: &str = "The connection is paused.";
    pub const SESSION_TAKEN: &str =
        "Another app is using the Deco. Deco waits before it tries again.";
    pub const TOO_SOON: &str = "Wait a few seconds and try again.";
    pub const NOT_THIS_KEY: &str = "This is not the identity the Deco showed last.";
    pub const NOT_STORED: &str = "Deco could not save its state.";
    pub const REJECTED: &str = "The Deco refused the email or password.";
    pub const UNCERTAIN: &str =
        "The connection ended before the Deco answered the sign-in. It may count as a failed one.";
    pub const NO_ANSWER: &str = "No Deco answered at this address.";
    pub const BAD_ADDRESS: &str = "This is not the address of a Deco in your home network.";
    pub const NEWER_ACCESS: &str =
        "This Deco only offers a kind of access that Deco cannot use yet.";
    pub const NO_SECURE_LINK: &str = "A secure connection to the Deco could not be set up.";
    pub const NO_SESSION: &str = "The Deco accepted the sign-in but did not start a session.";
    pub const NO_FIRST_READ: &str = "The Deco accepted the sign-in but did not answer.";
    pub const LOST: &str = "The connection to the Deco ended.";
}

/// What the session needs from the app around it.
pub trait Shell: Send + 'static {
    fn show(&self, snapshot: UiSnapshot);
    /// Whether the user can see the app now.
    fn visible(&self) -> bool;
    /// Whether several pages share this session. Then no Connect may replace a
    /// session that is open or an attempt that waits: it belongs to all of them.
    fn shared(&self) -> bool {
        false
    }
    /// The addresses of this computer, for the guards of a change.
    fn own_addresses(&self) -> OwnAddresses {
        OwnAddresses::look_up()
    }
    /// Saves the login in the store of the system, unless the user has forgotten
    /// it since `ticket`. May take long. True when it is saved.
    fn save_login(
        &self,
        login: SavedLogin,
        ticket: u64,
    ) -> impl Future<Output = bool> + Send + 'static;
}

pub enum Command {
    /// The app started and found this login in the store. It is used once, unless
    /// a lock forbids it.
    Start(SavedLogin),
    /// `save` is the ticket for [`Shell::save_login`]. A login without one was
    /// saved before: it is used but never saved again.
    Connect {
        login: SavedLogin,
        save: Option<u64>,
    },
    Disconnect,
    /// The page asks from time to time. Reads what is due.
    Pull,
    /// The user asks. The client list is due sooner then.
    Refresh,
    /// The user hands the session to the TP-Link app.
    Pause,
    /// A phone app left the screen.
    Leave,
    /// The system paused the app. A system question does that too, so a running
    /// sign-in goes on, but its password waits for `Resumed`.
    Suspended,
    /// The end of `Suspended`. The page may not have noticed either of them.
    Resumed,
    Resume,
    Trust(String),
    /// What is known about the settings and the last change. Sends nothing.
    Settings(oneshot::Sender<changes::SettingsState>),
    /// One press of a switch. `seen` is the answer on the user's screen.
    Change {
        setting: Setting,
        on: bool,
        seen: serde_json::Value,
    },
    /// One press of any other button that changes something. `from` is who pressed it.
    Apply {
        request: ChangeRequest,
        from: Requester,
    },
    /// The user has looked at an unclear change: the one with this time.
    ForgiveChange(u64),
    LoginSaved(bool),
    Stop,
}

type Answer = Result<(), &'static str>;

struct Message {
    command: Command,
    answer: oneshot::Sender<Answer>,
}

/// Sends commands to the task.
#[derive(Clone)]
pub struct Handle(mpsc::UnboundedSender<Message>);

impl Handle {
    pub async fn send(&self, command: Command) -> Answer {
        self.post(command).await.unwrap_or(Err(text::CLOSING))
    }

    /// For places that cannot wait.
    pub fn post(&self, command: Command) -> oneshot::Receiver<Answer> {
        let (answer, receiver) = oneshot::channel();
        // Without a task the answer is dropped, which the receiver notices.
        let _ = self.0.send(Message { command, answer });
        receiver
    }
}

/// The task, which the caller has to run, and the way to talk to it.
pub fn session<C: Connector, S: RecordStore, U: Shell>(
    router: Arc<C>,
    store: S,
    shell: U,
) -> (Handle, Task<C, S, U>) {
    let (sender, inbox) = mpsc::unbounded_channel();
    let handle = Handle(sender);
    let task = Task {
        router,
        rules: deco_core::session::Session::new(store, unix_ms()),
        shell,
        handle: handle.clone(),
        inbox,
        deferred: VecDeque::new(),
        wanted: None,
        login: None,
        save: None,
        login_not_saved: false,
        link: None,
        settling: false,
        cache: ReadCache::default(),
        queue: VecDeque::new(),
        away: false,
        page_left: false,
        retry_at: None,
        owed: false,
        list_wanted: false,
        shown_at: now(),
        error: None,
        log: VecDeque::new(),
        changes: changes::Changes::default(),
    };
    (handle, task)
}

pub struct Task<C: Connector, S, U> {
    router: Arc<C>,
    rules: deco_core::session::Session<S>,
    shell: U,
    /// For messages to itself.
    handle: Handle,
    inbox: mpsc::UnboundedReceiver<Message>,
    /// Commands that came during a sign-in and wait for its end.
    deferred: VecDeque<Message>,
    /// The login in use. It stays in memory for the reconnect after an idle time.
    login: Option<SavedLogin>,
    /// Save `login` after the router accepted it.
    save: Option<u64>,
    login_not_saved: bool,
    /// A login that has to happen as soon as the rules allow it.
    wanted: Option<Asked>,
    link: Option<C::Link>,
    /// The link is new and has not brought enough to call it connected.
    settling: bool,
    cache: ReadCache,
    queue: VecDeque<Read>,
    /// A phone app that is not on the screen. No sign-in starts then: what is
    /// `wanted` waits for the return.
    away: bool,
    /// The page said that it left the screen, so its next `Resume` is the return.
    page_left: bool,
    /// End of the back-off, when one try is made.
    retry_at: Option<Instant>,
    /// Somebody waits for the snapshot after the fast reads.
    owed: bool,
    /// The user pressed Refresh, which also counts for the client list.
    list_wanted: bool,
    shown_at: Instant,
    error: Option<&'static str>,
    log: VecDeque<UiLogLine>,
    changes: changes::Changes,
}

impl<C: Connector, S: RecordStore + Send + 'static, U: Shell> Task<C, S, U> {
    pub async fn run(mut self) {
        self.show();
        loop {
            while let Some(message) = self.waiting_message() {
                if self.handle(message).await {
                    return;
                }
            }
            if self.step().await {
                continue;
            }
            let wake = self.wake_at();
            tokio::select! {
                message = self.inbox.recv() => match message {
                    Some(message) => if self.handle(message).await { return },
                    None => return,
                },
                () = sleep_until(wake) => self.on_time().await,
            }
        }
    }

    fn waiting_message(&mut self) -> Option<Message> {
        let deferred = self.deferred.pop_front();
        deferred.or_else(|| self.inbox.try_recv().ok())
    }

    /// Returns true when the task has to end.
    async fn handle(&mut self, Message { command, answer }: Message) -> bool {
        let mut stop = false;
        let result = match command {
            Command::Start(_) if self.login.is_some() => Ok(()),
            Command::Start(login) => {
                self.rules.aim_at(&login.host);
                self.login = Some(login);
                self.reconnect()
            }
            Command::Connect { login, save } => self.connect(login, save).await,
            Command::Disconnect => {
                self.close_link().await;
                self.rules.resume();
                self.rules.aim_at("");
                self.login = None;
                self.cache = ReadCache::default();
                self.error = None;
                self.retry_at = None;
                self.show();
                Ok(())
            }
            command @ (Command::Pull | Command::Refresh) => {
                self.list_wanted |= matches!(command, Command::Refresh);
                self.pull();
                Ok(())
            }
            Command::Pause if self.login.is_none() => Err(text::NOT_CONNECTED),
            Command::Pause => {
                self.rules.pause();
                self.close_link().await;
                self.show();
                Ok(())
            }
            // Nobody sees the app, so nothing is shown. The next snapshot belongs
            // to the return.
            command @ (Command::Leave | Command::Suspended) => {
                self.away = true;
                self.page_left |= matches!(command, Command::Leave);
                self.close_link().await;
                Ok(())
            }
            Command::Resumed if !self.away => Ok(()),
            Command::Resumed => {
                self.away = false;
                // The snapshot says why, if this is refused.
                let _ = self.reconnect();
                Ok(())
            }
            Command::Resume => self.resume(),
            Command::Trust(fingerprint) => match self.rules.trust(&fingerprint) {
                Ok(()) => {
                    self.error = None;
                    self.show();
                    Ok(())
                }
                Err(TrustError::NotThisKey) => Err(text::NOT_THIS_KEY),
                Err(TrustError::Storage) => Err(text::NOT_STORED),
            },
            Command::Settings(answer) => {
                let _ = answer.send(self.settings());
                Ok(())
            }
            Command::Change { setting, on, seen } => self.change(setting, on, &seen).await,
            Command::Apply { request, from } => self.apply(request, from).await,
            Command::ForgiveChange(since_ms) => {
                let forgiven = self.rules.forgive_change(since_ms);
                // Other pages of the web version learn it from the snapshot.
                self.show();
                forgiven.map_err(|_| text::NOT_STORED)
            }
            Command::LoginSaved(saved) => {
                self.login_not_saved = !saved;
                self.show();
                Ok(())
            }
            Command::Stop => {
                self.close_link().await;
                stop = true;
                Ok(())
            }
        };
        let _ = answer.send(result);
        stop
    }

    async fn connect(&mut self, login: SavedLogin, save: Option<u64>) -> Answer {
        let asked = match save {
            Some(_) => Asked::TypedPassword,
            None => Asked::User,
        };
        if self.shell.shared() {
            if self.wanted.is_some() {
                return Err(text::BUSY);
            }
            match self.link.as_ref().map(Link::lost) {
                None => {}
                Some(Some(lost)) => self.drop_link(lost),
                // The password is not compared: the answer would tell a page
                // whether a guess is right.
                Some(None) => {
                    let current = self.login.as_ref();
                    let same = current.is_some_and(|current| current.same_account(&login));
                    return if same { Ok(()) } else { Err(text::CONNECTED) };
                }
            }
        }
        // Pressing Connect ends the user's own pause, and nothing else. It can
        // arrive after the user left, because the login store was slow.
        self.rules.resume();
        self.rules.aim_at(&login.host);
        if let Err(refusal) = self.allowed_soon(asked) {
            let current = self.login.as_ref().map_or("", |login| &login.host);
            self.rules.aim_at(current);
            self.show();
            return Err(refusal);
        }
        self.close_link().await;
        if self.login.as_ref() != Some(&login) {
            self.cache = ReadCache::default();
        }
        self.login = Some(login);
        self.save = save;
        self.error = None;
        self.wanted = Some(asked);
        self.show();
        Ok(())
    }

    /// A pull ends in a snapshot whatever happens.
    fn pull(&mut self) {
        self.owed = true;
        if self.wanted.is_some() || self.settling {
            return;
        }
        if let Some(lost) = self.link.as_ref().and_then(Link::lost) {
            // It ended while nobody asked for anything. This pull may connect once.
            self.drop_link(lost);
            self.error = None;
        }
        let due = self.due();
        self.list_wanted &= due.contains(&Read::ClientList);
        if self.link.is_some() {
            self.queue = due;
        } else if !due.is_empty()
            && self.login.is_some()
            && !self.away
            && !self.watches_port()
            && self.rules.may_sign_in(now(), Asked::Refresh).is_ok()
        {
            self.wanted = Some(Asked::Refresh);
        }
        if self.wanted.is_none() && !self.fast_reads_left() {
            self.show();
        }
    }

    fn resume(&mut self) -> Answer {
        let was_away = std::mem::take(&mut self.away);
        if std::mem::take(&mut self.page_left) {
            if was_away {
                // The user asked for nothing, so the snapshot is the whole answer.
                let _ = self.reconnect();
            } else {
                // `Resumed` came first and made the one attempt.
                self.pull();
            }
            return Ok(());
        }
        self.rules.resume();
        self.reconnect()
    }

    /// One attempt, unless a rule forbids it. Always shows a snapshot.
    fn reconnect(&mut self) -> Answer {
        if self.link.is_some() || self.wanted.is_some() {
            self.pull();
            return Ok(());
        }
        let result = match self.login {
            None => Err(text::NOT_CONNECTED),
            Some(_) => self.allowed_soon(Asked::User),
        };
        if result.is_ok() {
            self.wanted = Some(Asked::User);
        }
        self.show();
        result
    }

    /// The time between two attempts is waited out, every other refusal is final.
    fn allowed_soon(&self, asked: Asked) -> Answer {
        match self.rules.may_sign_in(now(), asked) {
            Ok(()) | Err(Refusal::TooSoon { .. }) => Ok(()),
            Err(refusal) => Err(refusal_text(refusal)),
        }
    }

    /// Does one thing that takes time. False when there is nothing to do.
    async fn step(&mut self) -> bool {
        if let Some(asked) = self.wanted {
            if self.away {
                return false;
            }
            match self.rules.may_sign_in(now(), asked) {
                Ok(()) => self.sign_in(asked).await,
                Err(Refusal::TooSoon { .. }) if asked != Asked::Refresh => return false,
                Err(_) => {
                    self.wanted = None;
                    self.show();
                }
            }
            return true;
        }
        if self.link.is_none() {
            return false;
        }
        if self.result_due() {
            self.read_result().await;
            // Still the old value: nobody has to hear of that.
            if !self.result_awaited() || self.link.is_none() {
                self.show();
            }
            return true;
        }
        match self.queue.pop_front() {
            Some(read) => self.read(read).await,
            None => return false,
        }
        true
    }

    /// When the task has to wake up although nobody calls.
    fn wake_at(&mut self) -> Option<Instant> {
        if let Some(asked) = self.wanted.filter(|_| !self.away) {
            return match self.rules.may_sign_in(now(), asked) {
                Err(Refusal::TooSoon { until }) => Some(until),
                _ => Some(now()),
            };
        }
        if let State::SessionTaken { until } = self.rules.state(now()) {
            self.retry_at = Some(until);
        }
        [
            self.retry_at,
            self.rules.idle_until(),
            self.next_look(),
            self.next_read_of_result(),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    fn next_look(&self) -> Option<Instant> {
        self.changes.next_look()
    }

    /// After a change the port is watched, and no refresh signs in.
    fn watches_port(&self) -> bool {
        self.next_look().is_some()
    }

    async fn on_time(&mut self) {
        self.look_at_port().await;
        let now = now();
        if self.retry_at.is_some_and(|at| at <= now) {
            self.retry_at = None;
            if self.login.is_some() && !self.away && self.rules.state(now) == State::Disconnected {
                // Behind other windows nobody waits for the data: the user or the
                // next refresh connects.
                if self.shell.visible() {
                    self.wanted = Some(Asked::Refresh);
                } else {
                    self.error = Some(text::SESSION_TAKEN);
                }
                self.show();
            }
        }
        if self.rules.idle_until().is_some_and(|at| at <= now) {
            match self.link.as_ref().and_then(Link::lost) {
                Some(lost) => {
                    self.drop_link(lost);
                    self.show();
                }
                // Still healthy: the next refresh connects again.
                None => self.close_link().await,
            }
        }
    }

    async fn sign_in(&mut self, asked: Asked) {
        self.wanted = None;
        self.changes.stop_watching();
        let Some(login) = self.login.clone() else {
            return;
        };
        self.error = None;
        // The trusted key belongs to the address.
        self.rules.aim_at(&login.host);
        self.settling = true;
        self.show();
        let started = Instant::now();
        self.rules.attempt_started(now());
        let request = Login {
            address: login.host.clone(),
            email: login.email.clone().into(),
            password: login.password.clone().into(),
            trusted: self.rules.trusted_key().map(Fingerprint::new),
        };

        // Holds the key the router showed, from the moment the password may go out.
        let password_out = OnceLock::new();
        let suspended = AtomicBool::new(false);
        // The password was due while the app was not on the screen.
        let held = AtomicBool::new(false);
        let result = {
            let rules = &mut self.rules;
            let before_password = |key: Fingerprint| {
                held.store(suspended.load(SeqCst), SeqCst);
                if held.load(SeqCst) {
                    return std::future::ready(Err(Stop));
                }
                let marked = rules.password_goes_out(unix_ms()).map_err(|_| Stop);
                if marked.is_ok() {
                    let _ = password_out.set(key);
                }
                std::future::ready(marked)
            };
            let attempt = self.router.sign_in(request, before_password);
            tokio::pin!(attempt);
            loop {
                tokio::select! {
                    // First whether the user left, then the next step.
                    biased;
                    message = self.inbox.recv() => {
                        let Some(message) = message else { break None };
                        let interrupts = matches!(
                            message.command,
                            Command::Disconnect | Command::Pause | Command::Leave | Command::Stop
                        );
                        match message.command {
                            Command::Connect { .. } => {
                                let _ = message.answer.send(Err(text::BUSY));
                            }
                            command @ (Command::Suspended | Command::Resumed) => {
                                suspended.store(matches!(command, Command::Suspended), SeqCst);
                                let _ = message.answer.send(Ok(()));
                            }
                            command @ (Command::Pull | Command::Refresh) => {
                                self.list_wanted |= matches!(command, Command::Refresh);
                                self.owed = true;
                                let _ = message.answer.send(Ok(()));
                            }
                            _ => self.deferred.push_back(message),
                        }
                        // After the password went out, only the router's answer
                        // tells whether it counted a failed login.
                        if interrupts && password_out.get().is_none() {
                            break None;
                        }
                    }
                    result = &mut attempt => break Some(result),
                }
            }
        };

        let result = result.filter(|_| !held.load(SeqCst));
        self.away = suspended.load(SeqCst);
        if held.load(SeqCst) {
            self.wanted = Some(asked);
        }
        let key = password_out.get().map(Fingerprint::as_str);
        let (outcome, error) = match &result {
            Some(Ok(_)) => (Outcome::SignedIn, None),
            Some(Err(error)) => (outcome(error), Some(failure_text(error))),
            None => (Outcome::NotSent, None),
        };
        let stored = self.rules.attempt_ended(now(), unix_ms(), outcome, key);
        self.settling = false;
        self.error = error;
        if result.is_some() {
            self.log(LogEntry {
                endpoint: "sign-in".into(),
                note: format!("{} · {}", error.unwrap_or("ok"), took(started.elapsed())),
                ok: error.is_none(),
            });
        }
        if stored.is_err() {
            self.log(LogEntry {
                endpoint: "sign-in".into(),
                note: text::NOT_STORED.into(),
                ok: false,
            });
        }
        if let Some(Ok(signed_in)) = result {
            self.link = Some(signed_in.link);
            self.settling = true;
            self.owed = true;
            self.queue = self.due();
            // The first read proves that the session works.
            self.queue.retain(|read| *read != Read::DeviceList);
            self.queue.push_front(Read::DeviceList);
            if let Some(ticket) = self.save.take() {
                let saved = self.shell.save_login(login, ticket);
                let handle = self.handle.clone();
                tokio::spawn(async move {
                    let saved = saved.await;
                    handle.send(Command::LoginSaved(saved)).await
                });
            }
        } else {
            self.show();
        }
    }

    /// Asks for one value and keeps the answer. False without a new value; then the
    /// link may be gone.
    async fn fetch(&mut self, read: Read) -> bool {
        let Some(link) = &mut self.link else {
            return false;
        };
        let result = link.read(read).await;
        self.keep(read, result)
    }

    /// Like [`Self::fetch`], for the one change that has to repeat a password. Only the
    /// reply without it is kept.
    async fn fetch_raw(&mut self, read: pydeco::ChangeRead) -> Option<pydeco::RawReply> {
        let raw = self.link.as_mut()?.read_for_change(read).await;
        let shown = raw.as_ref().map(pydeco::RawReply::without_secrets);
        let ok = self.keep(read.read(), shown.map_err(Clone::clone));
        raw.ok().filter(|_| ok)
    }

    fn keep(&mut self, read: Read, result: Result<serde_json::Value, ReadError>) -> bool {
        let Some(link) = &mut self.link else {
            return false;
        };
        self.list_wanted &= read != Read::ClientList;
        let record = link.take_record();
        self.rules.request_ended(now(), result.is_ok());
        if let Some(record) = record {
            self.log(log_entry(&record));
        }
        let ok = result.is_ok();
        match result {
            Ok(reply) => self.cache.store(read.name(), reply, now(), unix_seconds()),
            Err(ReadError::Lost(lost)) => self.drop_link(lost),
            Err(error) => self.cache.fail(read.name(), failure(&error), now()),
        }
        ok
    }

    async fn read(&mut self, read: Read) {
        let had_data = self.cache.net().clients_reported;
        let ok = self.fetch(read).await;
        if self.link.is_none() {
            self.show();
            return;
        }
        if self.settling && read == Read::DeviceList {
            if !ok {
                self.close_link().await;
                self.error = Some(text::NO_FIRST_READ);
                self.show();
                return;
            }
            if had_data {
                // The old values are on screen, so there is nothing to wait for.
                self.settling = false;
                self.show();
            }
        }
        if self.fast_reads_left() {
            return;
        }
        // The fast values are complete.
        let news = now().saturating_duration_since(self.shown_at) >= NEWS_EVERY;
        if self.settling || self.owed || self.queue.is_empty() || news {
            self.settling = false;
            self.show();
        }
    }

    fn due(&self) -> VecDeque<Read> {
        let by_name = |name| Read::ALL.iter().copied().find(|read| read.name() == name);
        self.cache
            .due(now(), self.list_wanted)
            .into_iter()
            .filter_map(by_name)
            .collect()
    }

    fn fast_reads_left(&self) -> bool {
        self.queue
            .iter()
            .any(|read| ReadCache::is_fast(read.name()))
    }

    /// Ends the session in an orderly way, so that another app can have it.
    async fn close_link(&mut self) {
        self.wanted = None;
        self.changes.stop_watching();
        self.queue.clear();
        self.settling = false;
        if let Some(link) = self.link.take() {
            link.close().await;
            self.rules.link_ended(now(), LinkEnd::Other);
        }
    }

    /// The link ended by itself. Nothing connects again before somebody asks,
    /// except once at the end of a back-off.
    fn drop_link(&mut self, lost: LinkLost) {
        self.link = None;
        self.queue.clear();
        self.settling = false;
        let end = if lost.session_taken() {
            LinkEnd::SessionTaken
        } else {
            self.error = Some(text::LOST);
            self.watch_port();
            LinkEnd::Other
        };
        self.rules.link_ended(now(), end);
    }

    fn log(&mut self, entry: LogEntry) {
        if self.log.len() == LOG_LINES {
            self.log.pop_front();
        }
        self.log.push_back(UiLogLine {
            when: unix_seconds().to_string(),
            endpoint: entry.endpoint,
            note: entry.note,
            ok: entry.ok,
        });
    }

    fn show(&mut self) {
        self.shown_at = now();
        if self.wanted.is_none() && !self.settling && !self.fast_reads_left() {
            self.owed = false;
        }
        self.shell.show(self.snapshot());
    }

    fn snapshot(&self) -> UiSnapshot {
        let now = now();
        let net = self.cache.net();
        let connecting = self.wanted.is_some() || self.settling;
        let state = match self.rules.state(now) {
            _ if connecting => State::Disconnected,
            // Signed out: only a lock still matters.
            state if self.login.is_none() && !matches!(state, State::Locked(_)) => {
                State::Disconnected
            }
            state => state,
        };
        let shown = match state {
            State::HostKeyChanged => UiConnectionState::HostKeyChanged,
            State::Locked(_) => UiConnectionState::Locked,
            State::Paused => UiConnectionState::Paused,
            State::SessionTaken { .. } => UiConnectionState::Waiting,
            State::Unreachable => UiConnectionState::Unreachable,
            State::Unsupported => UiConnectionState::Unsupported,
            State::Connected | State::Disconnected => UiConnectionState::None,
        };
        // A link that was closed after an idle time is still a good connection.
        let healthy = state == State::Connected || net.pulled_at_unix.is_some();
        let status = match shown {
            _ if connecting => "connecting",
            UiConnectionState::None if self.error.is_some() => "failed",
            UiConnectionState::None if healthy => "connected",
            _ => "disconnected",
        };
        let error = match state {
            State::Locked(_) => self.error.or(Some(text::LOCKED)),
            _ => self.error,
        };
        let host = self.login.as_ref().map_or("", |login| &login.host);
        let log = self.log.iter().cloned().collect();
        let mut snapshot = UiSnapshot::from_net(&net, status, host, error, log);
        snapshot.connection = UiConnection {
            state: shown,
            login_not_saved: self.login_not_saved,
            ..UiConnection::default()
        };
        if let State::SessionTaken { until } = state {
            let at = since_1970() + until.saturating_duration_since(now);
            let rounded_up = at.as_secs() + u64::from(at.subsec_nanos() > 0);
            snapshot.connection.retry_at_unix = i64::try_from(rounded_up).ok();
        }
        if state == State::HostKeyChanged {
            let key = |key: Option<&str>| key.unwrap_or_default().to_owned();
            snapshot.connection.old_fingerprint = key(self.rules.trusted_key());
            snapshot.connection.new_fingerprint = key(self.rules.seen_key());
        }
        snapshot
    }
}

struct LogEntry {
    endpoint: String,
    note: String,
    ok: bool,
}

/// Name, size and time only: a reply holds personal data.
fn log_entry(record: &CallRecord) -> LogEntry {
    let took = took(record.took);
    let split = split(&record.timing);
    LogEntry {
        endpoint: format!("{} 0x{:04X}", record.read.name(), record.read.code()),
        note: match &record.outcome {
            Ok(bytes) => format!("{bytes} bytes · {took}{split}"),
            Err(error) => format!("{error} · {took}{split}"),
        },
        ok: record.outcome.is_ok(),
    }
}

/// Tells whether this app, the Deco or a long reply took the time.
fn split(timing: &Timing) -> String {
    let Some(first) = timing.first else {
        return String::new();
    };
    let pause = timing.pause.as_millis();
    let mut text = format!(" (pause {pause}, answer {}", first.as_millis());
    if timing.parts > 1 {
        let more = timing.parts - 1;
        let word = if more == 1 { "part" } else { "parts" };
        text += &format!(", {more} more {word} {}", timing.rest.as_millis());
    }
    if timing.asked_twice {
        text += ", asked twice";
    }
    text + ")"
}

fn took(time: Duration) -> String {
    format!("{} ms", time.as_millis())
}

fn refusal_text(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Locked(_) => text::LOCKED,
        Refusal::HostKeyChanged => text::HOST_KEY_CHANGED,
        Refusal::Paused => text::PAUSED,
        Refusal::SessionTaken { .. } => text::SESSION_TAKEN,
        Refusal::TooSoon { .. } => text::TOO_SOON,
    }
}

fn outcome(error: &SignInError) -> Outcome<'_> {
    use ConnectFailure::{NoCommonAlgorithm, Refused, TimedOut};
    match error {
        // Away from home, a name is not found either.
        SignInError::Discover(DiscoverError::NoAnswer)
        | SignInError::Discover(DiscoverError::Address(AddressError::NotFound))
        | SignInError::Connect(Refused | TimedOut) => Outcome::NoAnswer,
        SignInError::TlsOnly
        | SignInError::OtherVersionLine
        | SignInError::Connect(NoCommonAlgorithm) => Outcome::Unsupported,
        SignInError::Discover(_) | SignInError::Connect(_) | SignInError::Stopped => {
            Outcome::NotSent
        }
        SignInError::HostKeyChanged { seen, .. } => Outcome::HostKeyChanged {
            seen: seen.as_str(),
        },
        SignInError::Rejected => Outcome::Rejected,
        SignInError::LostAfterPassword => Outcome::Uncertain,
        _ if error.session_taken() => Outcome::SessionTaken,
        SignInError::Channel | SignInError::Session(_) => Outcome::AcceptedOnly,
    }
}

fn failure_text(error: &SignInError) -> &'static str {
    match error {
        SignInError::Discover(DiscoverError::Address(
            AddressError::Invalid | AddressError::NotLocal,
        )) => text::BAD_ADDRESS,
        SignInError::Discover(_)
        | SignInError::Connect(ConnectFailure::Refused | ConnectFailure::TimedOut) => {
            text::NO_ANSWER
        }
        SignInError::TlsOnly
        | SignInError::OtherVersionLine
        | SignInError::Connect(ConnectFailure::NoCommonAlgorithm) => text::NEWER_ACCESS,
        SignInError::Connect(_) => text::NO_SECURE_LINK,
        SignInError::HostKeyChanged { .. } => text::HOST_KEY_CHANGED,
        SignInError::Stopped => text::NOT_STORED,
        SignInError::Rejected => text::REJECTED,
        SignInError::LostAfterPassword => text::UNCERTAIN,
        _ if error.session_taken() => text::SESSION_TAKEN,
        SignInError::Channel | SignInError::Session(_) => text::NO_SESSION,
    }
}

fn failure(error: &ReadError) -> Failure {
    match error {
        ReadError::NotPresent => Failure::Absent,
        ReadError::ErrorCode { code: 1, .. } => Failure::NotForUs,
        ReadError::TimedOut => Failure::NoAnswer,
        _ => Failure::Failed,
    }
}

/// The clock of the timers, so that tests can move it.
fn now() -> Instant {
    tokio::time::Instant::now().into_std()
}

fn since_1970() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

fn unix_ms() -> u64 {
    u64::try_from(since_1970().as_millis()).unwrap_or(u64::MAX)
}

fn unix_seconds() -> i64 {
    i64::try_from(since_1970().as_secs()).unwrap_or(i64::MAX)
}

async fn sleep_until(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at.into()).await,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
