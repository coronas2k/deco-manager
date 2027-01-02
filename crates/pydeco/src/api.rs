//! What the session rules build on. [`Connector`] and [`Link`] are traits, so
//! that those rules can be tested without a network.

use std::fmt;
use std::future::Future;
use std::net::Ipv4Addr;
use std::time::{Duration, SystemTime};

use secrecy::SecretString;
use serde_json::Value;

use crate::{ChangeRead, DiscoverError, LinkLost, PortCheckError, RawReply, Read, ReadError};
use crate::{SearchError, SignInError, Stop};

/// A host key fingerprint: `SHA256:` and the unpadded Base64 text that common SSH
/// tools print. Not a secret; made to be shown and stored.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Fingerprint(String);

impl Fingerprint {
    /// Wraps a stored fingerprint. A damaged text matches no key, so it stops the
    /// next login before the password instead of letting it through.
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Everything one login needs. `Debug` hides the email address and the password.
pub struct Login {
    /// IPv4 address or host name in the home network, as typed.
    pub address: String,
    /// The TP-Link account. Spaces around it and capital letters do not matter.
    pub email: SecretString,
    /// Sent byte for byte. Never trim it.
    pub password: SecretString,
    /// The key this router showed before. `None` only for a router that was never
    /// signed in to: any key is then accepted and reported in [`SignedIn`].
    pub trusted: Option<Fingerprint>,
}

impl fmt::Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Login")
            .field("address", &self.address)
            .field("trusted", &self.trusted)
            .finish_non_exhaustive()
    }
}

/// A working link and the host key it was opened with. Store the key if there was
/// no trusted one.
#[derive(Debug)]
pub struct SignedIn<L> {
    pub link: L,
    pub host_key: Fingerprint,
}

/// A Deco found by the search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundDeco {
    pub address: Ipv4Addr,
    /// Model name for display, when the unit reports one.
    pub model: Option<String>,
}

/// What a unit says about itself before any login.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub address: Ipv4Addr,
    pub model: Option<String>,
    /// `None` when the unit does not say.
    pub is_main: Option<bool>,
    pub(crate) access: Access,
}

impl Unit {
    /// Whether this app can sign in to the unit at all.
    pub fn supported(&self) -> bool {
        self.access.ssh_allowed && !self.access.other_version_line
    }
}

/// The four decisions of DSC-009.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Access {
    pub ssh_allowed: bool,
    pub port: u16,
    pub hash_user: bool,
    pub other_version_line: bool,
}

/// One line of the call record. Holds no reply and no secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallRecord {
    pub read: Read,
    pub started: SystemTime,
    pub took: Duration,
    pub timing: Timing,
    /// Size of the reply in bytes, or why there is none.
    pub outcome: Result<usize, ReadError>,
}

/// Where the time of one read went. If it was asked twice, this is the second time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timing {
    /// This app waited before it asked.
    pub pause: Duration,
    /// From the question to the first part of the reply. `None`: there was none.
    pub first: Option<Duration>,
    /// From there to the last part.
    pub rest: Duration,
    /// The router sends a long reply in parts, and each has to be asked for.
    pub parts: u32,
    /// The router refused, and was asked once more after a longer pause.
    pub asked_twice: bool,
}

/// Finds routers and signs in to them. [`Router`](crate::Router) is the real one.
///
/// Every function ends by itself: each has its own time limit. Dropping a future
/// stops the work.
pub trait Connector: Send + Sync + 'static {
    type Link: Link;

    /// Looks for Decos in the home networks this device is connected to. Sends no
    /// password and opens no connection to the control port. An empty list means
    /// that none answered. Call it only after the user asked for it: phones ask
    /// for permission at the first local packet.
    fn search(&self) -> impl Future<Output = Result<Vec<FoundDeco>, SearchError>> + Send;

    /// Asks one address what it is, with one repeat and a limit of 6 seconds.
    /// Opens no connection.
    fn discover(&self, address: &str) -> impl Future<Output = Result<Unit, DiscoverError>> + Send;

    /// Whether the control port is up, without a login: discovery first, then a
    /// connection that sends nothing and waits for the router's first bytes.
    fn check_port(&self, address: &str) -> impl Future<Output = Result<(), PortCheckError>> + Send;

    /// Signs in once: discovery, connection, host key check, one password, control
    /// channel, session. It never repeats a step by itself.
    ///
    /// `before_password` runs exactly once per attempt that gets that far: after
    /// the host key was checked and directly before the password goes out. Save the
    /// login marker there and return [`Stop`] if that fails. It gets the key the
    /// router showed. It counts towards the time limit of 15 seconds.
    ///
    /// Attempts and port checks keep 5 seconds between them; a call that comes too
    /// early waits. If the future is dropped after `before_password` finished,
    /// treat the login as uncertain.
    fn sign_in<F, Fut>(
        &self,
        login: Login,
        before_password: F,
    ) -> impl Future<Output = Result<SignedIn<Self::Link>, SignInError>> + Send
    where
        F: FnOnce(Fingerprint) -> Fut + Send,
        Fut: Future<Output = Result<(), Stop>> + Send;
}

/// An open session with the router.
///
/// It answers the router's heartbeats by itself, also while nothing is read.
/// Dropping it closes the connection; [`close`](Link::close) also waits for that.
pub trait Link: Send + 'static {
    /// Reads one value and waits for the answer, 15 seconds at most. Returns what
    /// is inside `result` of the reply (the whole reply if it has no `result`),
    /// without its secret fields. Leaves 100 ms after the previous request, and
    /// 400 ms once the router has refused a quick one. If the future is dropped, a
    /// request that was already sent still runs to its end, and the next one waits
    /// for it.
    fn read(&mut self, read: Read) -> impl Future<Output = Result<Value, ReadError>> + Send;

    /// Like [`read`](Link::read), but the reply keeps its secrets. It is made for a
    /// change whose body has to repeat a password, and nothing else can look inside.
    fn read_for_change(
        &mut self,
        read: ChangeRead,
    ) -> impl Future<Output = Result<RawReply, ReadError>> + Send;

    /// Sends one change and waits for the answer, like a read. `Ok` means that the
    /// router accepted it, not that it did it: only a read shows that. After any
    /// error but `ErrorCode` nobody knows whether it was applied. Never send it a
    /// second time.
    fn change(
        &mut self,
        change: &crate::Change,
    ) -> impl Future<Output = Result<(), ReadError>> + Send;

    /// The record of the last finished read, once.
    fn take_record(&mut self) -> Option<CallRecord>;

    /// Why the link ended, without asking the router. `None` while it is open.
    fn lost(&self) -> Option<LinkLost>;

    /// Ends the session in an orderly way, 2 seconds at most.
    fn close(self) -> impl Future<Output = ()> + Send;
}
