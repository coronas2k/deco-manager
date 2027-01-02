//! All contact with the router: search, discovery, sign-in and reads.
//!
//! [`Read`] is the complete list of reads and [`Change`] the complete list of
//! changes (rule 1 of `CLAUDE.md`). There is no way to build another request.
//! [`Router`] is the entry point; the traits [`Connector`] and [`Link`] describe
//! what it does, for code that must also run without a network.
//!
//! It keeps no state between runs and takes no decision about the user: the login
//! lock, the login marker, the trusted host key and the times to stay away from the
//! router belong to the caller. It never tries a password twice.

mod api;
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

pub use api::{CallRecord, Connector, Fingerprint, FoundDeco, Link, Login, SignedIn, Timing, Unit};
pub use change::clients::{LONGEST_NAME, pinned};
pub use change::lists::{LONGEST_ROUTE_NAME, Route};
pub use change::qos::{AppMode, LEAST_RATE, QosRates, priority_text};
pub use change::settings::LOCATIONS;
pub use change::wifi::{GUEST_RATES, GUEST_TIMES, GuestLimit, GuestValues, main_wifi, mlo_choices};
pub use change::{Change, ChangeRead, Kind, NoChange, Operation, RawReply, same_mac};
pub use error::{AddressError, ConnectFailure, DiscoverError, LinkLost, PortCheckError};
pub use error::{ReadError, RouterText, SearchError, SignInError, Stop};
pub use opcodes::{NotARead, Read};
pub use router::{Router, RouterLink};
