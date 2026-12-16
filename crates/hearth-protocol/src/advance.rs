//! The parts of advancement that travel over the wire or sit in the world: grants on items
//! and the player's level-up picks. The engine that applies them is in `hearth-core`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::model::Item;
use crate::Id;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GrantKind {
    #[default]
    Items,
    Choice,
    Points,
    Roll,
    /// The player picks `count` items of a type (`from`, e.g. any feat) from what they can take.
    Pick,
}

/// Something an item gives at a level (classes) or when added (others).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Grant {
    #[serde(default)]
    pub id: Id,
    /// The level it comes at (classes). 0 or 1: when the item is added.
    #[serde(default)]
    pub level: u32,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub kind: GrantKind,
    /// `items`: what's given. `choice`: what's picked from.
    #[serde(default)]
    pub items: Vec<Item>,
    /// `choice`: how many to pick (default 1).
    #[serde(default)]
    pub count: u32,
    /// `points`: the actor's list (e.g. `abilities`). `roll`: the item's list to record results in (e.g. `hp_rolls`).
    #[serde(default)]
    pub path: String,
    /// `points`: the field raised in each entry (e.g. `value`).
    #[serde(default)]
    pub field: String,
    /// `points`: how many points to spend.
    #[serde(default)]
    pub amount: i64,
    /// `points`: at most this many on one entry (0 = no limit).
    #[serde(default)]
    pub max_each: i64,
    /// `points`: no entry may go above this.
    #[serde(default)]
    pub cap: Option<i64>,
    /// `points`: only these entries may be raised (empty: any), e.g. the skills a class picks from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub only: Vec<String>,
    /// `roll`: the dice (e.g. `1d{@item.hit_die}`); `{}` blocks and `@paths` are filled in.
    #[serde(default)]
    pub formula: String,
    /// `roll`: the player may take the average instead.
    #[serde(default)]
    pub average: bool,
    /// Classes: comes again every this many levels after `level` (0: once), e.g. hit
    /// points from level 2 with every 1, or ability points from 4 with every 4.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub every: u32,
    /// Classes: a repeating grant stops after this level (0: no end).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub until: u32,
    /// `points`: the amount as a formula, used instead of `amount` when set
    /// (e.g. `@item.skill_ranks + @abilities.int.mod`). Worked out with the new level in place.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub amount_formula: String,
    /// `points`: the cap as a formula, used instead of `cap` when set (e.g. `@level`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cap_formula: String,
    /// `pick`: the item type to pick from (e.g. `feat`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from: String,
    /// `pick`: only items whose data matches (field → value, or a list of allowed values),
    /// e.g. `{ "feat_type": "combat" }` for a fighter's bonus feats.
    #[serde(default, rename = "where", skip_serializing_if = "Map::is_empty")]
    pub only_where: Map<String, Value>,
    /// Only given when this formula is true at that step (with the new level in place), e.g.
    /// `@favored_class == @item.name` for a favored class bonus.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub when: String,
    /// `pick`: may be left empty (an archetype is chosen at 1st level, but not required).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    /// The feature this grant is (e.g. "Bonus Feat"): an item that replaces it (an alternate
    /// racial trait) leaves the grant out, like a replaced feature item.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub feature: String,
}

impl Grant {
    /// Whether an item can be picked for this grant (its type and the `where` fields).
    pub fn allows(&self, it: &Item) -> bool {
        (self.from.is_empty() || it.kind == self.from)
            && self.only_where.iter().all(|(k, want)| {
                // `name` matches the item's name (a list of feats a bloodline offers); others its data.
                let name = Value::String(it.name.clone());
                let have = if k == "name" { &name } else { it.data.get(k).unwrap_or(&Value::Null) };
                let ok = |h: &Value| match want {
                    Value::Array(options) => options.contains(h),
                    w => w == h,
                };
                // A list field (a spell's classes) matches when any of its values does.
                match have {
                    Value::Array(values) => values.iter().any(ok),
                    h => ok(h),
                }
            })
    }
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl Grant {
    /// Whether this grant comes at a class level.
    pub fn comes_at(&self, level: u32) -> bool {
        let first = self.level.max(1);
        if level < first || (self.until > 0 && level > self.until) {
            return false;
        }
        if self.every == 0 {
            return level == first;
        }
        (level - first) % self.every == 0
    }

    /// Whether it comes at any level up to `level` (for a sub-item gained now).
    pub fn came_by(&self, level: u32) -> bool {
        (1..=level).any(|l| self.comes_at(l))
    }
}

/// What the player picked in the level-up dialog.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AdvanceRequest {
    /// Level up this item (a class the actor has)…
    #[serde(default)]
    pub item_id: Option<Id>,
    /// …or add this one (a new class, an ancestry, a background).
    #[serde(default)]
    pub add: Option<Item>,
    /// `choice` grants: grant id → indexes of the picked items.
    #[serde(default)]
    pub choices: BTreeMap<Id, Vec<usize>>,
    /// `points` grants: grant id → entry key → points.
    #[serde(default)]
    pub points: BTreeMap<Id, BTreeMap<String, i64>>,
    /// `roll` grants: grant id → `"average"` to take the average (otherwise rolled).
    #[serde(default)]
    pub rolls: BTreeMap<Id, String>,
    /// `pick` grants: grant id → the items picked (documents from the Items directory or a collection).
    #[serde(default)]
    pub picks: BTreeMap<Id, Vec<Item>>,
}

