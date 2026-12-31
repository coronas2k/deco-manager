//! Thin facade over the `pydeco` crate's TMP-over-SSH client and opcodes.
//!
//! All framing, SSH tunnel management, CRC-32 computation, keep-alives,
//! single-attempt ask-pass cleanup, and opcode definitions live in
//! `crates/pydeco`. The desktop app uses this channel strictly read-only
//! (`DecoClient::set` is never called).

pub use pydeco::opcodes::op;
pub use pydeco::{DecoClient as TmpClient, DecoError as TmpErr, SSH_PORT, TMP_DAEMON};
