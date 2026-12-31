//! All contact with the router. This crate can only read: [`Read`] is the
//! complete list of requests it knows, and there is no way to build another one.
//!
//! The connection itself (discovery, SSH, framing) is not written yet.

mod opcodes;

pub use opcodes::{NotARead, Read};
