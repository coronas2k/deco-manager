//! Rust port of `pydeco` v0.2.0 (MIT) — local TP-Link Deco TMP-over-SSH
//! protocol client, full business-v2 opcode registry, and LAN port-20001
//! discovery.

pub mod client;
pub mod discover;
pub mod opcodes;
pub mod transport;

pub use client::{DecoClient, WriteGuard};
pub use discover::{discover_decos, FoundDeco};
pub use transport::{
    CallRecord, ConnectOptions, DecoError, DecoTransport, DEFAULT_TIMEOUT, SSH_PORT, TMP_DAEMON,
};
