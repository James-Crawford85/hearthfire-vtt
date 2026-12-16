//! The language HearthfireVTT speaks: the world document model, the operations that
//! change it, and the WebSocket messages between server and clients.
//!
//! This crate has no rules engine. `hearth-core` re-exports everything here and adds
//! the engine; other programs that talk to a Hearthfire server (such as Mantel) depend
//! on this crate alone, so a change to the protocol breaks them at compile time.
//!
//! A GM connection sees every applied op (`ServerMsg::Applied`), including each
//! `actor_update` patch and item change: that is how a tool keeps linked actors in step.

pub mod advance;
pub mod channels;
pub mod display;
pub mod geometry;
pub mod messages;
pub mod model;
pub mod ops;
pub mod patch;
pub mod requests;
pub mod scoped;

pub use messages::{ClientMsg, ServerMsg};
pub use model::*;
pub use ops::{Op, OpError};
pub use scoped::{Scoped, Shared};

/// The protocol's version: the workspace version, shared with the server and clients.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The wire protocol's number. It goes up when a change would break a program built against
/// an older one (a renamed field, a removed message); adding optional fields or new messages
/// does not change it.
pub const PROTOCOL: u32 = 1;

/// Generate a short random id (12 hex chars).
pub fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..12].to_string()
}
