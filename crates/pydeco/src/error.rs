//! What can go wrong, in words that hold no secret.
//!
//! No text here contains a password, an email address, a user name or a token,
//! and no error keeps the text of a library error, which might.

use std::fmt;

use crate::Fingerprint;

/// Why an address cannot be used. Nothing was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AddressError {
    #[error("the address is not a host name or an IPv4 address")]
    Invalid,
    #[error("the name was not found, or has no IPv4 address")]
    NotFound,
    /// Only private, link-local and loopback addresses are accepted, so that a
    /// typing mistake cannot send a password to the internet.
    #[error("the address is not in a home network")]
    NotLocal,
}

/// Why no usable main unit was found at an address. No password was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DiscoverError {
    #[error(transparent)]
    Address(#[from] AddressError),
    /// No valid answer within the time limit. The device may be off, on another
    /// network, no Deco, or out of reach because the system blocks local access.
    #[error("no Deco answered at this address")]
    NoAnswer,
}

/// Why the control port is not ready. No password was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PortCheckError {
    #[error(transparent)]
    Discover(#[from] DiscoverError),
    #[error("this Deco offers only the newer TLS access")]
    TlsOnly,
    /// The port is closed, or stayed silent.
    #[error("the control port does not answer")]
    Closed,
}

/// Why the search of the local network could not run at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SearchError {
    #[error("this device is not connected to a home network")]
    NoNetwork,
    #[error("the system did not allow the search")]
    Socket,
}

/// Why the connection failed before the password went out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConnectFailure {
    #[error("the control port refused the connection or could not be reached")]
    Refused,
    #[error("the router did not complete the connection in time")]
    TimedOut,
    #[error("the router and this app have no common encryption method")]
    NoCommonAlgorithm,
    /// The signature did not match, or the key is of a kind or size this app
    /// cannot check: RSA below 1024 bits, for example. Never skipped.
    #[error("the router's host key could not be verified")]
    HostKeyUnverified,
    #[error("the router presented a certificate instead of a plain host key")]
    CertificateRefused,
    #[error("the encrypted connection could not be set up")]
    Handshake,
}

/// Returned by the caller's hook to stop a login before the password goes out,
/// for example when the login marker could not be saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop;

/// Why a sign-in failed. [`password_may_have_failed`] is the question that
/// decides about the login lock.
///
/// [`password_may_have_failed`]: SignInError::password_may_have_failed
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SignInError {
    #[error(transparent)]
    Discover(#[from] DiscoverError),
    /// The unit offers only the newer TLS access. No connection was opened.
    #[error("this Deco offers only the newer TLS access, which this app does not support")]
    TlsOnly,
    /// The unit asks for another SSH version line. No connection was opened.
    #[error("this Deco needs a variant of SSH that this app does not support")]
    OtherVersionLine,
    #[error("{0}")]
    Connect(ConnectFailure),
    /// The router showed another key than the trusted one. The password was not
    /// sent. This is not a failed login.
    #[error("the router's host key changed from {trusted} to {seen}")]
    HostKeyChanged {
        trusted: Fingerprint,
        seen: Fingerprint,
    },
    /// The caller's hook said [`Stop`]. The password was not sent.
    #[error("the login was stopped before the password was sent")]
    Stopped,
    /// The router refused the login. Counts on its failure counter.
    #[error("the router refused the login")]
    Rejected,
    /// The connection ended or went silent after the password was sent and before
    /// the router said yes or no. It may have been counted as a failure.
    #[error("the connection was lost after the password was sent")]
    LostAfterPassword,
    /// The router accepted the login but did not open the control channel.
    #[error("the router accepted the login but not the control channel")]
    Channel,
    /// The router accepted the login but gave no session. Holds the reason, for
    /// example that the vendor's app has the only session.
    #[error("the router accepted the login but gave no session: {0}")]
    Session(ReadError),
}

impl SignInError {
    /// Whether the router may have counted a failed login: the password was sent
    /// and the router did not accept it. Never sign in again without the user.
    pub fn password_may_have_failed(&self) -> bool {
        matches!(self, Self::Rejected | Self::LostAfterPassword)
    }

    /// Whether the router accepted the login before the failure.
    pub fn login_accepted(&self) -> bool {
        matches!(self, Self::Channel | Self::Session(_))
    }

    /// Whether another client holds the router's only session.
    pub fn session_taken(&self) -> bool {
        matches!(self, Self::Session(ReadError::Lost(lost)) if lost.session_taken())
    }
}

/// Why one read failed.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReadError {
    /// The router answered with an empty frame. The link stays usable.
    #[error("the router refused the request")]
    Refused,
    /// This firmware does not have the function (status 12). Hide the feature;
    /// do not ask again. The link stays usable.
    #[error("this firmware does not have the function")]
    NotPresent,
    /// Another status than 0 in the reply. The link stays usable.
    #[error("the router answered with status {0}")]
    Status(u8),
    /// The router understood the request and said no. The link stays usable.
    #[error("the router answered with error {code}")]
    ErrorCode { code: i64, message: RouterText },
    /// The reply was not what the protocol allows. The link stays usable.
    #[error("the reply could not be read: {0}")]
    Malformed(&'static str),
    /// No complete reply in time. The link stays usable; a late reply is dropped.
    #[error("the router did not answer in time")]
    TimedOut,
    /// The link is gone. Every later read fails with the same cause.
    #[error(transparent)]
    Lost(#[from] LinkLost),
}

/// Why a link ended. The first cause is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LinkLost {
    /// The router said goodbye with this reason (FRM-031): 4 is a restart, 6 a
    /// firmware upgrade, 8 a changed account or password.
    #[error("the router ended the session (reason {0})")]
    Goodbye(u8),
    #[error("the router refused the session")]
    AssociationRefused,
    /// Bytes that are no frame. The stream cannot be trusted any more.
    #[error("the router sent data that does not follow the protocol: {0}")]
    BadFrame(&'static str),
    #[error("the connection to the router ended")]
    Closed,
}

impl LinkLost {
    /// Whether another client, usually the vendor's phone app, has the session.
    pub fn session_taken(&self) -> bool {
        matches!(
            self,
            Self::AssociationRefused | Self::Goodbye(3) | Self::Goodbye(7) | Self::Goodbye(16)
        )
    }
}

/// Text that came from the router with an error. It may hold anything, so
/// `Debug` hides it. Do not log it.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct RouterText(Option<String>);

impl RouterText {
    pub(crate) fn new(text: Option<&str>) -> Self {
        Self(text.map(|text| text.chars().take(200).collect()))
    }

    pub fn as_str(&self) -> Option<&str> {
        self.0.as_deref()
    }
}

impl fmt::Debug for RouterText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_some() { "Some(..)" } else { "None" })
    }
}
