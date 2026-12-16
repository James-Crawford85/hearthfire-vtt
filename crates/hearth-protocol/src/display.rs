//! Display hints: what a system says about showing its documents in places that
//! don't run its sheets, such as a catalogue list in another program.
//!
//! In a system's `hearth.toml`, per actor or item type:
//!
//! ```toml
//! [actor_types.npc.display]
//! summary = [
//!   { path = "level", label = "Level", role = "level" },
//!   { path = "creature_type", label = "Type", role = "type" },
//! ]
//! filters = [{ path = "level", label = "Level", role = "level" }]
//! ```
//!
//! `path` is a dot path into the document's `data`. `role` is optional and says what
//! the value means, so a tool can treat it alike across systems: `level`, `challenge`
//! (a monster's challenge rating), `type`, `size`, `alignment`. Other roles may be added;
//! readers should ignore ones they don't know.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DisplayHints {
    /// Short facts to show beside a document's name, in order (e.g. "CR 3 · Large dragon").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub summary: Vec<HintField>,
    /// Fields worth filtering a list by.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<HintField>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct HintField {
    pub path: String,
    #[serde(default)]
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

impl DisplayHints {
    pub fn is_empty(&self) -> bool {
        self.summary.is_empty() && self.filters.is_empty()
    }
}

impl HintField {
    /// This field's value in a document's `data`, if it has one.
    pub fn value<'a>(&self, data: &'a Value) -> Option<&'a Value> {
        self.path.split('.').try_fold(data, |v, k| v.get(k)).filter(|v| !v.is_null())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn hints_read_from_a_manifest_and_find_values() {
        let h: DisplayHints = serde_json::from_value(json!({
            "summary": [{"path": "details.cr", "label": "CR", "role": "challenge"}, {"path": "size", "label": "Size"}]
        }))
        .unwrap();
        assert_eq!(h.summary[0].role.as_deref(), Some("challenge"));
        assert!(h.filters.is_empty() && !h.is_empty());
        let data = json!({"details": {"cr": 3}, "size": null});
        assert_eq!(h.summary[0].value(&data), Some(&json!(3)));
        assert_eq!(h.summary[1].value(&data), None);
    }
}
