//! A simulated router on this machine, for tests
//! (`docs/specifications/protocol/14-test-and-simulator.md`).
//!
//! It speaks discovery, SSH and the control channel on real sockets, on loopback
//! only, on free ports, with keys and a password made for the run. Everything it
//! tells is invented. Passing a test against it proves that this crate follows the
//! specification, not that a real router does.
//!
//! ```
//! use pydeco::simulator::{Fault, Simulator, short_times};
//! use pydeco::{Connector, Link, Read, ReadError};
//!
//! # tokio::runtime::Runtime::new().unwrap().block_on(async {
//! let router = Simulator::start().await.unwrap();
//! let app = router.connector(short_times());
//! let login = router.login(None);
//! let mut link = app.sign_in(login, async |_| Ok(())).await.unwrap().link;
//! assert!(link.read(Read::DeviceList).await.is_ok());
//!
//! router.change(|now| drop(now.faults.insert(Read::Upnp, Fault::Status(12))));
//! assert_eq!(link.read(Read::Upnp).await, Err(ReadError::NotPresent));
//! assert_eq!(router.counts().logins, 1);
//! # });
//! ```

mod changes;
pub(crate) mod channel;
mod ssh;

use std::collections::HashMap;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use secrecy::SecretString;
use serde_json::{Map, Value, json};
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::broadcast;
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::Instant;

use crate::discovery::{QUESTION, random, user_name};
use crate::frame::{HEARTBEAT, be32, checksum};
use crate::{Fingerprint, Login, Read, Router};

pub use crate::router::Timings;
pub use changes::apply;

/// Waiting times for tests: all short, but long enough for a debug build to do
/// its cryptography.
pub fn short_times() -> Timings {
    Timings {
        discovery_repeat: Duration::from_millis(100),
        discovery: Duration::from_millis(300),
        between_connections: Duration::from_millis(20),
        port_check: Duration::from_millis(300),
        sign_in: Duration::from_secs(10),
        channel: Duration::from_millis(500),
        between_requests: Duration::from_millis(5),
        between_requests_careful: Duration::from_millis(20),
        request: Duration::from_millis(500),
    }
}

/// How the simulated router behaves right now. Everything else is healthy.
#[derive(Clone, Debug)]
pub struct Behaviour {
    /// Discovery questions get no answer.
    pub discovery_silent: bool,
    /// Replaces fields in the `result` of the discovery answer: `tmp_port`,
    /// `tpap`, `banner_type`, `need_account_digest` and so on.
    pub discovery_result: Map<String, Value>,
    pub discovery_error: i64,
    /// Four datagrams that must be ignored come before each answer: too short,
    /// wrong serial, wrong checksum, and from another address where the system has
    /// a second loopback address.
    pub stray_datagrams: bool,
    /// New connections are accepted and then left without a byte.
    pub silent_port: bool,
    /// SSH as very old units speak it: an RSA host key with SHA-1 signatures,
    /// SHA-1 key exchange and integrity, and a cipher in CBC mode.
    pub legacy_ssh: bool,
    pub password: PasswordAnswer,
    /// The request for the control channel gets no answer.
    pub channel_silent: bool,
    pub session: SessionAnswer,
    /// The next read is answered with a goodbye. Once.
    pub goodbye_at_next_read: Option<u8>,
    /// The reply comes at once, instead of an acknowledgement and a pull.
    pub direct_replies: bool,
    /// Largest part of a reply, in bytes.
    pub part_size: usize,
    pub compressed: bool,
    /// Every answer comes this much later.
    pub delay: Duration,
    /// Before each part come an event nobody asked for and a reply to an earlier
    /// request with the same number.
    pub stray_packets: bool,
    /// Before each part comes a heartbeat.
    pub heartbeats: bool,
    pub faults: HashMap<Read, Fault>,
    /// What happens to a read that comes sooner than this after the last reply.
    pub too_soon: Option<(Duration, Fault)>,
    pub change: ChangeAnswer,
}

impl Default for Behaviour {
    fn default() -> Self {
        Self {
            discovery_silent: false,
            discovery_result: Map::new(),
            discovery_error: 0,
            stray_datagrams: false,
            silent_port: false,
            legacy_ssh: false,
            password: PasswordAnswer::Check,
            channel_silent: false,
            session: SessionAnswer::Give,
            goodbye_at_next_read: None,
            direct_replies: false,
            part_size: 1024,
            compressed: false,
            delay: Duration::ZERO,
            stray_packets: false,
            heartbeats: false,
            faults: HashMap::new(),
            too_soon: None,
            change: ChangeAnswer::Apply,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasswordAnswer {
    /// Right or wrong.
    Check,
    Refuse,
    /// Refuses and names no method to go on with.
    RefuseForGood,
    /// Closes the connection as soon as the password arrives.
    Cut,
    Silent,
}

/// What a client gets that asks for a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionAnswer {
    Give,
    RefuseAssociation,
    Goodbye(u8),
    EmptyToken,
}

/// What the router does with a change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChangeAnswer {
    #[default]
    Apply,
    /// Refused, nothing applied.
    ErrorCode(i64),
    /// Accepted and then ignored.
    AcceptOnly,
    /// Applied, and the `time_end` of the status light changes too.
    ApplyMore,
    /// Applied without an answer.
    Silent,
    /// The connection ends in place of an answer.
    CutAfterApplying,
    CutWithoutApplying,
}

/// What happens to one read instead of its reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// An empty frame.
    Refused,
    ErrorCode(i64),
    /// 12 means that the firmware does not have the function.
    Status(u8),
    Silent,
    /// These bytes in place of the JSON document.
    Document(Vec<u8>),
    /// Bytes that are no frame.
    BrokenFraming,
    /// A good frame that holds no packet.
    NoPacket,
    OutOfOrder,
    TotalChanges,
    WrongBodyChecksum,
    /// The connection ends before the request is counted.
    CutBefore,
    /// The connection ends after the request is counted.
    CutAfter,
    /// The complete reply, directly followed by a goodbye.
    ReplyThenGoodbye(u8),
}

/// What reached the simulated router so far.
#[derive(Clone, Debug, Default)]
pub struct Counts {
    pub discoveries: usize,
    /// TCP connections, and how many of them are open now.
    pub connections: usize,
    pub open_connections: usize,
    /// Password attempts, right or wrong.
    pub logins: usize,
    /// Attempts with any other method.
    pub other_logins: usize,
    /// Control channels open now.
    pub open_channels: usize,
    /// Heartbeats that were answered.
    pub heartbeats: usize,
    /// Every request, the one for the session included.
    pub requests: Vec<Arrived>,
}

/// A request that reached the simulated router.
#[derive(Clone, Debug)]
pub struct Arrived {
    pub opcode: u16,
    pub body: String,
    pub at: Instant,
}

type Hook = Box<dyn Fn(u16) + Send + Sync>;

/// Something the router does by itself on every open channel.
#[derive(Clone, Copy)]
enum Push {
    Heartbeat,
    Goodbye(u8),
    Cut,
}

pub(crate) struct Shared {
    email: String,
    password: String,
    /// The port that discovery names.
    port: u16,
    pub(crate) behaviour: Mutex<Behaviour>,
    pub(crate) counts: Mutex<Counts>,
    pub(crate) replies: Mutex<HashMap<Read, Value>>,
    /// Session tokens given out, so that tests can look for them in logs.
    pub(crate) tokens: Mutex<Vec<String>>,
    hook: Mutex<Option<Hook>>,
    second_keys: Mutex<bool>,
    taken_until: Mutex<Option<Instant>>,
    push: broadcast::Sender<Push>,
    connections: Mutex<JoinSet<()>>,
}

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A failed test may have panicked with the lock held; that is no second error.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    pub fn new(port: u16) -> Arc<Self> {
        Arc::new(Self {
            email: "Simulated.Person@Example.com".into(),
            // Spaces at both ends belong to a password, and letters may be of any
            // alphabet.
            password: format!(" påss {:016x} ", random()),
            port,
            behaviour: Mutex::default(),
            counts: Mutex::default(),
            replies: Mutex::new(replies()),
            tokens: Mutex::default(),
            hook: Mutex::default(),
            second_keys: Mutex::new(false),
            taken_until: Mutex::default(),
            push: broadcast::channel(16).0,
            connections: Mutex::default(),
        })
    }

    fn now(&self) -> Behaviour {
        lock(&self.behaviour).clone()
    }

    fn discovery_result(&self) -> Map<String, Value> {
        let mut result = Map::from_iter([
            ("device_model".into(), json!("X00")),
            ("role".into(), json!("master")),
            ("tmp_port".into(), json!([self.port])),
            ("need_account_digest".into(), json!(true)),
        ]);
        result.extend(self.now().discovery_result);
        result
    }

    /// The one user name that may sign in.
    pub(crate) fn user(&self) -> String {
        let hashed = self.discovery_result().get("need_account_digest") == Some(&json!(true));
        user_name(&self.email, hashed)
    }

    fn session_answer(&self) -> SessionAnswer {
        match *lock(&self.taken_until) {
            Some(until) if Instant::now() < until => SessionAnswer::Goodbye(3),
            _ => self.now().session,
        }
    }
}

/// A running simulated router. It stops when it is dropped.
pub struct Simulator {
    shared: Arc<Shared>,
    discovery_port: u16,
    discovery: JoinHandle<()>,
    door: Mutex<Option<JoinHandle<()>>>,
}

impl Simulator {
    pub async fn start() -> io::Result<Self> {
        ssh::make_host_keys().await;
        let udp = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let shared = Shared::new(tcp.local_addr()?.port());
        Ok(Self {
            discovery_port: udp.local_addr()?.port(),
            discovery: tokio::spawn(answer_discovery(udp, shared.clone())),
            door: Mutex::new(Some(tokio::spawn(open_door(tcp, shared.clone())))),
            shared,
        })
    }

    /// The real client, pointed at this router.
    pub fn connector(&self, timings: Timings) -> Router {
        Router::with(self.discovery_port, timings)
    }

    /// Address to type in.
    pub fn address(&self) -> &'static str {
        "127.0.0.1"
    }

    pub fn email(&self) -> &str {
        &self.shared.email
    }

    pub fn password(&self) -> &str {
        &self.shared.password
    }

    /// The right login.
    pub fn login(&self, trusted: Option<Fingerprint>) -> Login {
        Login {
            address: self.address().into(),
            email: SecretString::from(self.email()),
            password: SecretString::from(self.password()),
            trusted,
        }
    }

    /// The host key that a client sees now.
    pub fn host_key(&self) -> Fingerprint {
        let second = *lock(&self.shared.second_keys);
        ssh::host_key(second, self.shared.now().legacy_ssh)
    }

    /// From now on shows the other of its two sets of host keys.
    pub fn change_host_keys(&self) {
        let mut second = lock(&self.shared.second_keys);
        *second = !*second;
    }

    pub fn change(&self, change: impl FnOnce(&mut Behaviour)) {
        change(&mut lock(&self.shared.behaviour));
    }

    /// Everything is healthy again. A session taken by [`Self::take_session`] is
    /// given back; the port and the data stay as they are.
    pub fn heal(&self) {
        *lock(&self.shared.behaviour) = Behaviour::default();
        *lock(&self.shared.taken_until) = None;
    }

    #[cfg(test)]
    pub(crate) fn shared(&self) -> &Shared {
        &self.shared
    }

    pub fn counts(&self) -> Counts {
        lock(&self.shared.counts).clone()
    }

    /// Calls `hook` with the number of each request as it arrives.
    pub fn on_request(&self, hook: impl Fn(u16) + Send + Sync + 'static) {
        *lock(&self.shared.hook) = Some(Box::new(hook));
    }

    /// What the router tells for a read.
    pub fn reply(&self, read: Read) -> Value {
        lock(&self.shared.replies)[&read].clone()
    }

    pub fn set_reply(&self, read: Read, reply: Value) {
        lock(&self.shared.replies).insert(read, reply);
    }

    /// Another firmware on one unit, counted from 0, or on all.
    pub fn set_firmware(&self, unit: Option<usize>, version: &str) {
        self.change_units(|index, fields| {
            if unit.is_none_or(|unit| unit == index) {
                fields.insert("software_ver".into(), version.into());
            }
        });
    }

    /// The internet is down for this reason (`unplugged`, `weak` and so on), or up.
    pub fn set_internet(&self, cause: Option<&str>) {
        let state = if cause.is_some() { "offline" } else { "online" };
        self.change_units(|_, fields| {
            fields.insert("inet_status".into(), state.into());
            fields.insert("inet_error_msg".into(), cause.unwrap_or("well").into());
        });
    }

    fn change_units(&self, change: impl Fn(usize, &mut Map<String, Value>)) {
        let mut replies = lock(&self.shared.replies);
        let units = replies
            .get_mut(&Read::DeviceList)
            .and_then(|reply| reply.get_mut("device_list"))
            .and_then(Value::as_array_mut);
        for (index, unit) in units.into_iter().flatten().enumerate() {
            if let Some(fields) = unit.as_object_mut() {
                change(index, fields);
            }
        }
    }

    /// Closes the control port. Open sessions go on.
    pub async fn close_port(&self) {
        let door = lock(&self.door).take();
        if let Some(door) = door {
            door.abort();
            let _ = door.await;
        }
    }

    /// Opens the control port again, with the same number.
    pub async fn open_port(&self) -> io::Result<()> {
        self.close_port().await;
        let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, self.shared.port)).await?;
        let door = tokio::spawn(open_door(tcp, self.shared.clone()));
        *lock(&self.door) = Some(door);
        Ok(())
    }

    /// Sends a heartbeat to every open session.
    pub fn send_heartbeat(&self) {
        let _ = self.shared.push.send(Push::Heartbeat);
    }

    /// Ends every open session with this reason.
    pub fn say_goodbye(&self, reason: u8) {
        let _ = self.shared.push.send(Push::Goodbye(reason));
    }

    /// Ends every connection with an open session, without a word.
    pub fn cut(&self) {
        let _ = self.shared.push.send(Push::Cut);
    }

    /// The vendor's app takes the session: goodbye 16 now, and goodbye 3 for
    /// everyone who signs in during the given time.
    pub fn take_session(&self, during: Duration) {
        *lock(&self.shared.taken_until) = Some(Instant::now() + during);
        self.say_goodbye(16);
    }
}

impl std::fmt::Debug for Simulator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Simulator")
            .field("discovery_port", &self.discovery_port)
            .field("port", &self.shared.port)
            .finish_non_exhaustive()
    }
}

impl Drop for Simulator {
    fn drop(&mut self) {
        self.discovery.abort();
        if let Some(door) = lock(&self.door).take() {
            door.abort();
        }
        lock(&self.shared.connections).abort_all();
    }
}

/// One invented reply for each read.
pub fn replies() -> HashMap<Read, Value> {
    let mut replies: Map<String, Value> =
        serde_json::from_str(include_str!("replies.json")).expect("the replies are JSON");
    Read::ALL
        .iter()
        .map(|read| {
            let reply = replies.remove(read.name());
            (*read, reply.expect("there is a reply for every read"))
        })
        .collect()
}

async fn open_door(listener: TcpListener, shared: Arc<Shared>) {
    loop {
        if let Ok((stream, _)) = listener.accept().await {
            let mut connections = lock(&shared.connections);
            while connections.try_join_next().is_some() {}
            connections.spawn(ssh::serve(stream, shared.clone()));
        }
    }
}

/// A discovery answer with this serial and body.
pub(crate) fn discovery_answer(serial: u32, body: &[u8]) -> Vec<u8> {
    let length = u16::try_from(body.len()).expect("a short body");
    let mut bytes = vec![2, 0, 0, 1];
    bytes.extend_from_slice(&length.to_be_bytes());
    bytes.extend_from_slice(&[0, 0]);
    bytes.extend_from_slice(&serial.to_be_bytes());
    bytes.extend_from_slice(&[0; 4]);
    bytes.extend_from_slice(body);
    let sum = checksum(&bytes, 12);
    bytes[12..16].copy_from_slice(&sum.to_be_bytes());
    bytes
}

async fn answer_discovery(socket: UdpSocket, shared: Arc<Shared>) {
    let mut buffer = [0; 2048];
    loop {
        let Ok((length, client)) = socket.recv_from(&mut buffer).await else {
            continue;
        };
        let question = &buffer[..length];
        if length != 16 || question[..8] != QUESTION || checksum(question, 12) != be32(question, 12)
        {
            continue;
        }
        let serial = be32(question, 8);
        lock(&shared.counts).discoveries += 1;
        let now = shared.now();
        if now.discovery_silent {
            continue;
        }
        if now.stray_datagrams {
            send_strays(&socket, client, serial).await;
        }
        let body = json!({
            "error_code": now.discovery_error,
            "result": shared.discovery_result(),
        });
        let answer = discovery_answer(serial, body.to_string().as_bytes());
        let _ = socket.send_to(&answer, client).await;
    }
}

/// Answers that would send the client to another port, if it believed them.
async fn send_strays(socket: &UdpSocket, client: SocketAddr, serial: u32) {
    let body = br#"{"error_code":0,"result":{"device_model":"STRAY","tmp_port":[9]}}"#;
    let good = discovery_answer(serial, body);
    let mut damaged = good.clone();
    damaged[12] ^= 1;
    for stray in [&good[..15], &discovery_answer(serial ^ 1, body), &damaged] {
        let _ = socket.send_to(stray, client).await;
    }
    if let Ok(other) = UdpSocket::bind((Ipv4Addr::new(127, 0, 0, 2), 0)).await {
        let _ = other.send_to(&good, client).await;
    }
}

/// Used by the channel for what the router sends by itself.
fn pushed(push: Push) -> Option<[u8; 4]> {
    match push {
        Push::Heartbeat => Some(HEARTBEAT),
        Push::Goodbye(reason) => Some([1, 1, 6, reason]),
        Push::Cut => None,
    }
}
