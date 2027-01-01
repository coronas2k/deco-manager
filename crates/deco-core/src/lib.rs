//! Turns decoded router replies into the snapshot that the screens show.

mod detail;
mod dto;
mod fields;
mod format;
pub mod reads;
mod replies;
pub mod session;
mod state;

pub use dto::*;
pub use replies::apply_reply;
pub use state::NetData;
