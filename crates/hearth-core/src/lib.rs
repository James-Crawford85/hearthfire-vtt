//! Hearthfire core: the rules engine on top of the world model.
//!
//! The world model, the operations that mutate it and the wire messages live in
//! [`hearth_protocol`] and are re-exported here under their old paths
//! (`hearth_core::model`, `hearth_core::ops`, `hearth_core::protocol`, …).
//!
//! Everything that changes a world goes through an [`Op`]. The server applies
//! ops authoritatively and re-broadcasts them; clients apply the same ops to
//! their local mirror. Systems and modules never need new op types — they
//! store their data in the free-form `data` / `flags` JSON of entities.

pub use hearth_protocol::messages as protocol;
pub use hearth_protocol::{display, geometry, model, ops, patch, scoped};

pub mod advance;
pub mod books;
pub mod creation;
pub mod forge;
pub mod formula;
pub mod loot;
pub mod requires;
pub mod rules;

pub use hearth_protocol::{new_id, PROTOCOL};
pub use model::*;
pub use ops::{Op, OpError};
pub use protocol::{ClientMsg, ServerMsg};
pub use scoped::{Scoped, Shared};
