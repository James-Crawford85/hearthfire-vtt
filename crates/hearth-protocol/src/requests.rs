//! Small request payloads used inside client messages.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// How the player wants an action rolled.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ActionOptions {
    /// `advantage`, `disadvantage` or `normal` (default: from the actor's `mods`).
    #[serde(default)]
    pub mode: Option<String>,
    /// Double the dice (damage after a critical hit).
    #[serde(default)]
    pub crit: bool,
    /// Cast or use at a higher level: `@cast_level` in formulas.
    #[serde(default)]
    pub level: Option<i64>,
    /// This attack roll confirms a critical threat: its follow-ups are critical.
    #[serde(default)]
    pub confirming: bool,
}

/// What the player chose: entry → a score (point buy, manual) or an index into the
/// values or rolls (array, roll).
pub type Assign = BTreeMap<String, i64>;
