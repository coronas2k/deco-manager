//! The real [`Connector`]: one router on the local network.

use std::net::SocketAddrV4;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime};

use secrecy::ExposeSecret;
use serde_json::Value;
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::sync::{Mutex, MutexGuard};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until, timeout};

use crate::discovery::{self, DISCOVERY_PORT, DiscoveryTimes};
use crate::exchange::{self, ExchangeTimes, Requests};
use crate::ssh::{self, Connection};
use crate::{CallRecord, ChangeRead, Connector, DiscoverError, Fingerprint, FoundDeco, Link};
use crate::{LinkLost, Login, PortCheckError, RawReply, Read, ReadError, SearchError};
use crate::{SignInError, SignedIn, Stop, Timing, Unit, search};

/// Every waiting time of the protocol. Only tests use other values.
#[derive(Clone, Copy, Debug)]
pub struct Timings {
    /// When the discovery question is repeated, and when it is given up.
    pub discovery_repeat: Duration,
    pub discovery: Duration,
    /// Between two connections to the control port.
    pub between_connections: Duration,
    pub port_check: Duration,
    /// From the start of the connection to the accepted login.
    pub sign_in: Duration,
    pub channel: Duration,
    /// Before a request, as long as the router copes with it, and otherwise.
    pub between_requests: Duration,
    pub between_requests_careful: Duration,
    pub request: Duration,
}

impl Default for Timings {
    fn default() -> Self {
        Self {
            discovery_repeat: Duration::from_secs(3),
            discovery: Duration::from_secs(6),
            between_connections: Duration::from_secs(5),
            port_check: Duration::from_secs(3),
            sign_in: Duration::from_secs(15),
            channel: Duration::from_secs(15),
            between_requests: Duration::from_millis(100),
            between_requests_careful: Duration::from_millis(400),
            request: Duration::from_secs(15),
        }
    }
}

/// Finds Decos and signs in to them. Keep one for the whole run of the app: it
/// remembers when the control port was last used.
#[derive(Debug)]
pub struct Router {
    discovery_port: u16,
    timings: Timings,
    /// When the control port was last used. Held during an attempt, so there is
    /// never more than one.
    last_connection: Mutex<Option<Instant>>,
    /// The router did not cope with quick requests. Lasts for the run of the app.
    careful: Arc<AtomicBool>,
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

impl Router {
    pub fn new() -> Self {
        Self::with(DISCOVERY_PORT, Timings::default())
    }

    pub(crate) fn with(discovery_port: u16, timings: Timings) -> Self {
        Self {
            discovery_port,
            timings,
            last_connection: Mutex::new(None),
            careful: Arc::default(),
        }
    }

    /// Waits until the control port may be used again (TRN-013).
    async fn turn(&self) -> MutexGuard<'_, Option<Instant>> {
        let turn = self.last_connection.lock().await;
        if let Some(last) = *turn {
            sleep_until(last + self.timings.between_connections).await;
        }
        turn
    }

    async fn ask(&self, address: &str) -> Result<Unit, DiscoverError> {
        let address = discovery::resolve(address).await?;
        let times = DiscoveryTimes {
            repeat: self.timings.discovery_repeat,
            total: self.timings.discovery,
        };
        discovery::discover(address, self.discovery_port, times).await
    }

    async fn attempt<F, Fut>(
        &self,
        unit: &Unit,
        login: Login,
        before_password: F,
    ) -> Result<SignedIn<RouterLink>, SignInError>
    where
        F: FnOnce(Fingerprint) -> Fut + Send,
        Fut: Future<Output = Result<(), Stop>> + Send,
    {
        let deadline = Instant::now() + self.timings.sign_in;
        let address = SocketAddrV4::new(unit.address, unit.access.port);
        let mut connection = ssh::connect(address, login.trusted, deadline).await?;

        // Everything from here on closes the connection in an orderly way.
        let host_key = connection.host_key().clone();
        let result = async {
            match tokio::time::timeout_at(deadline, before_password(host_key.clone())).await {
                Ok(Ok(())) => {}
                Ok(Err(Stop)) => return Err(SignInError::Stopped),
                Err(_) => return Err(SignInError::Connect(crate::ConnectFailure::TimedOut)),
            }
            let user = discovery::user_name(login.email.expose_secret(), unit.access.hash_user);
            let password = login.password.expose_secret();
            connection.log_in(user, password, deadline).await?;
            let channel = connection.open_channel(self.timings.channel).await?;
            let times = ExchangeTimes {
                gap: self.timings.between_requests,
                careful_gap: self.timings.between_requests_careful,
                limit: self.timings.request,
            };
            exchange::open(channel, times, Arc::clone(&self.careful))
                .await
                .map_err(SignInError::Session)
        }
        .await;
        match result {
            Ok((requests, serve)) => Ok(SignedIn {
                link: RouterLink::new(requests, serve, connection),
                host_key,
            }),
            Err(error) => {
                connection.close().await;
                Err(error)
            }
        }
    }
}

impl Connector for Router {
    type Link = RouterLink;

    async fn search(&self) -> Result<Vec<FoundDeco>, SearchError> {
        search::search(self.discovery_port).await
    }

    async fn discover(&self, address: &str) -> Result<Unit, DiscoverError> {
        self.ask(address).await
    }

    async fn check_port(&self, address: &str) -> Result<(), PortCheckError> {
        let mut turn = self.turn().await;
        let unit = self.ask(address).await?;
        if !unit.access.ssh_allowed {
            return Err(PortCheckError::TlsOnly);
        }
        *turn = Some(Instant::now());
        let first_bytes = async {
            let mut stream = TcpStream::connect((unit.address, unit.access.port)).await?;
            stream.read(&mut [0; 64]).await
        };
        let result = timeout(self.timings.port_check, first_bytes).await;
        *turn = Some(Instant::now());
        match result {
            Ok(Ok(length)) if length > 0 => Ok(()),
            _ => Err(PortCheckError::Closed),
        }
    }

    async fn sign_in<F, Fut>(
        &self,
        login: Login,
        before_password: F,
    ) -> Result<SignedIn<RouterLink>, SignInError>
    where
        F: FnOnce(Fingerprint) -> Fut + Send,
        Fut: Future<Output = Result<(), Stop>> + Send,
    {
        let mut turn = self.turn().await;
        let unit = self.ask(&login.address).await?;
        if !unit.access.ssh_allowed {
            return Err(SignInError::TlsOnly);
        }
        if unit.access.other_version_line {
            return Err(SignInError::OtherVersionLine);
        }
        *turn = Some(Instant::now());
        let result = self.attempt(&unit, login, before_password).await;
        *turn = Some(Instant::now());
        result
    }
}

/// A session with a real router.
pub struct RouterLink {
    requests: Requests,
    /// Owns the connection and closes it when it ends.
    task: JoinHandle<()>,
    record: Option<CallRecord>,
}

impl RouterLink {
    fn new(
        requests: Requests,
        serve: impl Future<Output = ()> + Send + 'static,
        connection: Connection,
    ) -> Self {
        let task = tokio::spawn(async move {
            serve.await;
            connection.close().await;
        });
        Self {
            requests,
            task,
            record: None,
        }
    }
}

impl std::fmt::Debug for RouterLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RouterLink")
            .field("lost", &self.lost())
            .finish_non_exhaustive()
    }
}

/// Makes the call record of one read.
struct Clock {
    read: Read,
    started: SystemTime,
    clock: Instant,
}

impl Clock {
    fn start(read: Read) -> Self {
        Self {
            read,
            started: SystemTime::now(),
            clock: Instant::now(),
        }
    }

    fn record<T>(self, reply: &Result<(T, usize), ReadError>, timing: Timing) -> CallRecord {
        CallRecord {
            read: self.read,
            started: self.started,
            took: self.clock.elapsed(),
            timing,
            outcome: reply.as_ref().map(|(_, size)| *size).map_err(Clone::clone),
        }
    }
}

impl Link for RouterLink {
    async fn read(&mut self, read: Read) -> Result<Value, ReadError> {
        let clock = Clock::start(read);
        let (reply, timing) = self.requests.read(read).await;
        self.record = Some(clock.record(&reply, timing));
        reply.map(|(reply, _)| reply)
    }

    async fn read_for_change(&mut self, read: ChangeRead) -> Result<RawReply, ReadError> {
        let clock = Clock::start(read.read());
        let (reply, timing) = self.requests.read_for_change(read).await;
        self.record = Some(clock.record(&reply, timing));
        reply.map(|(reply, _)| reply)
    }

    async fn change(&mut self, change: &crate::Change) -> Result<(), ReadError> {
        self.requests.change(change).await.map(drop)
    }

    fn take_record(&mut self) -> Option<CallRecord> {
        self.record.take()
    }

    fn lost(&self) -> Option<LinkLost> {
        self.requests.lost()
    }

    async fn close(self) {
        let Self {
            requests, mut task, ..
        } = self;
        drop(requests);
        if timeout(Duration::from_secs(2), &mut task).await.is_err() {
            task.abort();
        }
    }
}
