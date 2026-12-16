//! Well-known `emit` channels: messages relayed between clients through
//! [`ClientMsg::Emit`](crate::ClientMsg::Emit) that the Hearthfire web client acts on.
//! Receivers only obey these when they come from a GM.

use serde::{Deserialize, Serialize};

use crate::Id;

/// Open a journal (at a page) for every player who can see it.
pub const JOURNAL_SHOW: &str = "core.journal.show";
/// Pop a picture up for players.
pub const IMAGE_SHOW: &str = "core.image.show";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct JournalShow {
    pub id: Id,
    #[serde(default)]
    pub page: Option<Id>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ImageShow {
    /// A URL players can load: usually an upload on the server (`/assets/...`).
    pub src: String,
    #[serde(default)]
    pub title: String,
}
