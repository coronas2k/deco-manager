//! Deco in the browser. One program on the home network serves the interface of
//! the apps and owns the one session with the router; every page shares it
//! (`docs/platforms.md`, section "Web").

use std::fs::{self, File, TryLockError};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use deco_core::{UiFoundDeco, UiSnapshot};
use deco_session::record::RecordFile;
use deco_session::{Command, Handle, SavedLogin, Shell, arguments, disconnected, session};
use pydeco::Connector;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::time::{Instant, timeout};

mod api;
mod config;
mod doors;
mod files;
mod gate;
mod logins;
mod pages;
mod signal;
mod tls;

pub use config::Config;
pub use doors::is_healthy;
pub use signal::stop_signal;

use logins::Logins;
use pages::Pages;

/// Time for the router to say goodbye before the program ends (WEB-14).
const CLOSING_TIME: Duration = Duration::from_secs(4);

/// For the owner, who chose this in the settings (WEB-20).
const OPEN_TO_ALL: &str = "there is no sign-in: everyone on this network can open the page, \
     see the data and use its buttons, also the ones that change the Deco";

/// Waiting times. Tests use shorter ones.
#[derive(Clone, Copy, Debug)]
pub struct Times {
    /// From the last visible page to the end of the router session.
    pub away_after: Duration,
    /// A page that is still there opens a new stream after this time. One that
    /// vanished without a word stops counting.
    pub stream: Duration,
    pub keep_alive: Duration,
}

impl Default for Times {
    fn default() -> Self {
        Self {
            away_after: Duration::from_secs(60),
            stream: Duration::from_secs(2 * 60),
            keep_alive: Duration::from_secs(15),
        }
    }
}

/// Takes one line. It never gets a secret.
pub type Log = fn(&str);

type Found = Result<Vec<UiFoundDeco>, &'static str>;
type Search = Box<dyn Fn() -> Pin<Box<dyn Future<Output = Found> + Send>> + Send + Sync>;

struct Server {
    config: Config,
    times: Times,
    log: Log,
    logins: Arc<Logins>,
    session: Handle,
    pages: Arc<Pages>,
    /// The last snapshot, as text.
    shown: watch::Receiver<Arc<str>>,
    search: Search,
    unknown_host_logged: Mutex<Option<Instant>>,
}

/// What the session sees of the pages: all of them together.
struct AllPages {
    shown: watch::Sender<Arc<str>>,
    open: watch::Receiver<usize>,
    logins: Arc<Logins>,
}

impl Shell for AllPages {
    fn show(&self, snapshot: UiSnapshot) {
        self.shown.send_replace(text(&snapshot));
    }

    fn visible(&self) -> bool {
        *self.open.borrow() > 0
    }

    fn shared(&self) -> bool {
        true
    }

    fn save_login(
        &self,
        login: SavedLogin,
        ticket: u64,
    ) -> impl Future<Output = bool> + Send + 'static {
        self.logins.save(login, ticket);
        std::future::ready(true)
    }
}

fn text(snapshot: &UiSnapshot) -> Arc<str> {
    let text = serde_json::to_string(snapshot);
    text.expect("a snapshot is plain data").into()
}

/// Runs until `stop` is ready. Then the router session ends in an orderly way.
/// `ready` gets the address once browsers can connect.
///
/// # Errors
///
/// A text for the owner when the server cannot start. It holds no secret.
pub async fn serve<C: Connector>(
    config: Config,
    times: Times,
    log: Log,
    router: Arc<C>,
    stop: impl Future<Output = ()>,
    ready: impl FnOnce(SocketAddr),
) -> Result<(), String> {
    let _only_one = claim(&config)?;
    let https = config
        .uses_https()
        .then(|| tls::https(&config))
        .transpose()?;
    let login = login_file(&config)?;
    let listener = TcpListener::bind(config.listen).await;
    let listener = listener.map_err(|error| {
        let reason = error.kind();
        format!("cannot listen on the address in DECO_LISTEN: {reason}")
    })?;
    let address = listener
        .local_addr()
        .map_err(|_| "cannot listen on the address in DECO_LISTEN")?;

    let logins = Arc::new(Logins::default());
    let (shown_sender, shown) = watch::channel(text(&disconnected()));
    let (open_sender, open) = watch::channel(0);
    let shell = AllPages {
        shown: shown_sender,
        open,
        logins: Arc::clone(&logins),
    };
    let records = RecordFile::new(Some(config.data.clone()));
    let (session, task) = session(Arc::clone(&router), records, shell);
    let pages = Pages::new(session.clone(), open_sender);
    let watching = Arc::clone(&pages).watch(times.away_after);

    if let Some(login) = login {
        // Once. A lock from an earlier run refuses it, and the pages say so.
        logins.save(login.clone(), logins.ticket());
        drop(session.post(Command::Start(login)));
    }
    // One at a time: a search asks every address of the home network.
    let searching = Arc::new(tokio::sync::Mutex::new(()));
    let search: Search = Box::new(move || {
        let (router, searching) = (Arc::clone(&router), Arc::clone(&searching));
        Box::pin(async move {
            let _one = searching.lock().await;
            deco_session::discover(router.as_ref()).await
        })
    });
    let scheme = if https.is_some() { "https" } else { "http" };
    log(&format!("listening on {scheme}://{address}"));
    if !config.is_loopback() || !config.proxy.is_empty() {
        log(OPEN_TO_ALL);
    }
    if let Some(https) = https.as_ref().filter(|https| https.self_made) {
        log(&format!(
            "browsers warn about the certificate, because this server made it. \
             Its SHA-256 fingerprint is {}",
            https.fingerprint
        ));
    }
    let server = Arc::new(Server {
        config,
        times,
        log,
        logins,
        session: session.clone(),
        pages,
        shown,
        search,
        unknown_host_logged: Mutex::new(None),
    });
    let doors = doors::serve(listener, https.map(|https| https.acceptor), routes(server));
    let mut task = tokio::spawn(task.run());
    ready(address);
    tokio::select! {
        () = stop => {}
        () = watching => {}
        () = doors => {}
        _ = &mut task => return Err("the router session ended unexpectedly".into()),
    }
    let _ = timeout(CLOSING_TIME, session.send(Command::Stop)).await;
    task.abort();
    log("stopped");
    Ok(())
}

fn routes(server: Arc<Server>) -> Router {
    Router::new()
        .route("/health", get(StatusCode::NO_CONTENT))
        .route("/api/snapshots", get(api::snapshots))
        .route("/api/{command}", post(api::command))
        .fallback_service(get(files::file))
        .layer(from_fn_with_state(Arc::clone(&server), gate::check))
        .with_state(server)
}

/// The data folder belongs to one server at a time: two would not see each other's
/// lock, and both would sign in.
fn claim(config: &Config) -> Result<File, String> {
    let bad = |_| "the data folder (DECO_DATA) cannot be written to";
    let mut folder = fs::DirBuilder::new();
    folder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut folder, 0o700);
    folder.create(&config.data).map_err(bad)?;
    let file = File::create(config.data.join("in-use")).map_err(bad)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => {
            Err("another server uses this data folder (DECO_DATA)".into())
        }
        Err(TryLockError::Error(_)) => Err("the data folder (DECO_DATA) cannot be locked".into()),
    }
}

/// The login for a server that starts without its owner (WEB-31).
fn login_file(config: &Config) -> Result<Option<SavedLogin>, String> {
    let Some(file) = &config.login_file else {
        return Ok(None);
    };
    let bad = "the file in DECO_LOGIN_FILE must hold {\"host\": …, \"email\": …, \"password\": …}";
    let text = fs::read(file).map_err(|_| "the file in DECO_LOGIN_FILE cannot be read")?;
    let login: SavedLogin = serde_json::from_slice(&text).map_err(|_| bad)?;
    Ok(Some(SavedLogin {
        host: arguments::address(&login.host).map_err(|_| bad)?,
        email: arguments::email(&login.email).map_err(|_| bad)?,
        password: arguments::password(login.password).map_err(|_| bad)?,
    }))
}
