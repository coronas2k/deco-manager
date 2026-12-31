//! All contact with the router: search, discovery, sign-in and reads.
//!
//! This crate can only read: [`Read`] is the complete list of requests it knows,
//! and there is no way to build another one. Only the feature `safe-writes` adds
//! `Change`, the changes that rule 1 of `CLAUDE.md` allows. [`Router`] is the entry point; the
//! traits [`Connector`] and [`Link`] describe what it does, for code that must
//! also run without a network.
//!
//! It keeps no state between runs and takes no decision about the user: the login
//! lock, the login marker, the trusted host key and the times to stay away from the
//! router belong to the caller. It never tries a password twice.

mod api;
#[cfg(feature = "safe-writes")]
mod change;
mod discovery;
mod error;
mod exchange;
mod frame;
mod opcodes;
mod router;
mod search;
#[cfg(any(test, feature = "simulator"))]
pub mod simulator;
mod ssh;
#[cfg(test)]
mod tests;

pub use api::{CallRecord, Connector, Fingerprint, FoundDeco, Link, Login, SignedIn, Unit};
#[cfg(feature = "safe-writes")]
pub use change::{Change, NoChange};
pub use error::{AddressError, ConnectFailure, DiscoverError, LinkLost, PortCheckError};
pub use error::{ReadError, RouterText, SearchError, SignInError, Stop};
pub use opcodes::{NotARead, Read};
pub use router::{Router, RouterLink};
