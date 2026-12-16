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
//!
//! A type may also describe its **stat block**: how a monster or NPC reads on a book
//! page, so another program can show it the way GMs are used to finding it:
//!
//! ```toml
//! [actor_types.npc.display.statblock]
//! subtitle = "{size} {creature_type}[, {alignment}]"
//! sections = [
//!   { lines = [
//!     { label = "Armor Class", text = "{ac}" },
//!     { label = "Hit Points", text = "{hp.max}[ ({hit_dice})]" },
//!   ] },
//!   { abilities = { path = "abilities" } },
//!   { heading = "Actions", items = { kinds = ["weapon"], text = "{+attack} to hit, {damage} damage" } },
//!   { text = "{notes}" },
//! ]
//! ```
//!
//! Texts are templates. `{path}` is a value, looked up in what the system calculates
//! (`derived`) first, then in `data`, then on the document itself (`{name}`); `{+path}`
//! shows a number with its sign; `{path|upper}` and `{path|capital}` change its case,
//! `{path|fraction}` shows 0.5 as 1/2 and `{path|thousands}` shows 12500 as 12,500.
//! A line may instead list items (`items = { kinds = ["attack"], match = { attack_type = "melee" },
//! text = "{description}" }`), joined with commas or `separator`. Text in `[ ]` is left out when any value in it is
//! missing, and a line whose values are all missing is left out. Lists of words are
//! joined with commas. Item templates look in the item the same way. See [`StatBlock::render`].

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
    /// How a document of this type reads as a stat block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statblock: Option<StatBlock>,
}

/// The layout of a stat block, top to bottom.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct StatBlock {
    /// The line under the name, e.g. "Medium construct, unaligned".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub sections: Vec<StatSection>,
}

/// One part of a stat block, drawn with a rule above it. A section may hold any of
/// an ability row, lines, item entries and text, shown in that order.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct StatSection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// "**Label** text" lines.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<StatLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abilities: Option<AbilityRow>,
    /// One entry per item of the given kinds: "***Title.*** text".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<ItemEntries>,
    /// Running text (a template); may use **bold** and *italic*.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct StatLine {
    pub label: String,
    #[serde(default)]
    pub text: String,
    /// Build the line from items instead: each one's `text`, joined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<ItemEntries>,
}

/// A row of ability scores with their modifiers.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AbilityRow {
    /// Where the abilities are: an object of ability → score, or ability → { value }.
    pub path: String,
    /// Which abilities, in order; all of them in the document's order when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<String>,
    /// The modifier's name inside each ability (in `derived` or `data`); default `mod`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifier: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ItemEntries {
    /// Item kinds to list; every item when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<String>,
    /// Only items whose `data` has these values.
    #[serde(default, rename = "match", skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub matches: std::collections::BTreeMap<String, Value>,
    /// Between items when they make one line; default ", ".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub separator: Option<String>,
    /// The entry's bold title; default `{name}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub text: String,
}

/// A stat block filled in for one document, ready to draw.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RenderedBlock {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub sections: Vec<RenderedSection>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RenderedSection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<RenderedAbility>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RenderedAbility {
    pub label: String,
    pub score: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifier: Option<String>,
}

/// Where template values come from, first match wins.
struct Sources<'a>([&'a Value; 3]);

impl Sources<'_> {
    fn get(&self, path: &str) -> Option<&Value> {
        self.0.iter().find_map(|root| at(root, path))
    }
}

fn at<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(root, |v, k| v.get(k)).filter(|v| !v.is_null())
}

fn number_text(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

/// A value as words, or None when there's nothing to show.
fn shown(v: &Value, signed: bool) -> Option<String> {
    let s = match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => {
            let f = n.as_f64()?;
            if signed && f >= 0.0 { format!("+{}", number_text(f)) } else { number_text(f).replace('-', "−") }
        }
        Value::Bool(b) => (if *b { "yes" } else { "no" }).to_string(),
        Value::Array(a) => a.iter().filter_map(|x| shown(x, false)).collect::<Vec<_>>().join(", "),
        _ => String::new(),
    };
    (!s.is_empty()).then_some(s)
}

/// 0.5 as "1/2" (challenge ratings): halves, thirds, quarters, sixths and eighths.
fn fraction(v: &str) -> Option<String> {
    let n: f64 = v.parse().ok()?;
    if n <= 0.0 || n >= 1.0 {
        return None;
    }
    [2, 3, 4, 6, 8].iter().find(|&&d| ((1.0 / d as f64) - n).abs() < 0.01).map(|d| format!("1/{d}"))
}

/// 12500 as "12,500".
fn thousands(v: &str) -> String {
    let (sign, digits) = v.strip_prefix(['+', '−', '-']).map_or(("", v), |d| (&v[..v.len() - d.len()], d));
    if digits.len() < 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return v.to_string();
    }
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    format!("{sign}{out}")
}

/// Fill in a template. None when it has values and all of them are missing.
fn fill(template: &str, src: &Sources) -> Option<String> {
    let mut out = String::new();
    let (mut asked, mut found) = (0, 0);
    // The optional group being built: its text, and whether a value in it was missing.
    let mut group: Option<(String, bool)> = None;
    let mut chars = template.chars();
    while let Some(c) = chars.next() {
        match c {
            '[' if group.is_none() => group = Some((String::new(), false)),
            ']' if group.is_some() => {
                let (text, missing) = group.take().unwrap();
                if !missing {
                    out.push_str(&text);
                }
            }
            '{' => {
                let name: String = chars.by_ref().take_while(|&c| c != '}').collect();
                let (name, filter) = name.split_once('|').map_or((name.as_str(), ""), |(n, f)| (n, f.trim()));
                let (signed, path) = match name.strip_prefix('+') {
                    Some(p) => (true, p.trim()),
                    None => (false, name.trim()),
                };
                asked += 1;
                let value = src.get(path).and_then(|v| shown(v, signed)).map(|v| match filter {
                    "upper" => v.to_uppercase(),
                    "capital" => {
                        let mut c = v.chars();
                        c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
                    }
                    "fraction" => fraction(&v).unwrap_or(v),
                    "thousands" => thousands(&v),
                    _ => v,
                });
                if value.is_some() {
                    found += 1;
                }
                match (&mut group, value) {
                    (Some((text, _)), Some(v)) => text.push_str(&v),
                    (Some((_, missing)), None) => *missing = true,
                    (None, Some(v)) => out.push_str(&v),
                    (None, None) => {}
                }
            }
            c => match &mut group {
                Some((text, _)) => text.push(c),
                None => out.push(c),
            },
        }
    }
    let out = out.trim().to_string();
    (!(asked > 0 && found == 0) && !out.is_empty()).then_some(out)
}

impl StatBlock {
    /// Fill this layout in for one document (an actor as a catalogue or the world
    /// holds it), using `derived` for what the system calculates. Empty sections are dropped.
    pub fn render(&self, doc: &Value, derived: &Value) -> RenderedBlock {
        let empty = Value::Null;
        let data = doc.get("data").unwrap_or(&empty);
        let src = Sources([derived, data, doc]);
        let name = doc.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
        let subtitle = self.subtitle.as_deref().and_then(|t| fill(t, &src));
        let mut sections = Vec::new();
        for s in &self.sections {
            let lines: Vec<(String, String)> = s
                .lines
                .iter()
                .filter_map(|l| {
                    let text = match &l.items {
                        Some(i) => {
                            let parts: Vec<String> = i.render(doc, derived).into_iter().map(|(title, text)| if text.is_empty() { title } else { text }).collect();
                            (!parts.is_empty()).then(|| parts.join(i.separator.as_deref().unwrap_or(", ")))
                        }
                        None => fill(&l.text, &src),
                    };
                    text.map(|t| (l.label.clone(), t))
                })
                .collect();
            let abilities = s.abilities.as_ref().map(|a| a.render(&src)).unwrap_or_default();
            let entries = s.items.as_ref().map(|i| i.render(doc, derived)).unwrap_or_default();
            let text = s.text.as_deref().and_then(|t| fill(t, &src));
            if lines.is_empty() && abilities.is_empty() && entries.is_empty() && text.is_none() {
                continue;
            }
            sections.push(RenderedSection { heading: s.heading.clone(), lines, abilities, entries, text });
        }
        RenderedBlock { name, subtitle, sections }
    }
}

impl AbilityRow {
    fn render(&self, src: &Sources) -> Vec<RenderedAbility> {
        let modifier = self.modifier.as_deref().unwrap_or("mod");
        let keys: Vec<String> = if self.keys.is_empty() {
            src.0.iter().find_map(|r| at(r, &self.path)?.as_object().map(|o| o.keys().cloned().collect())).unwrap_or_default()
        } else {
            self.keys.clone()
        };
        keys.iter()
            .filter_map(|k| {
                let path = format!("{}.{k}", self.path);
                src.get(&path)?;
                // The score is the ability itself, or its value or total, wherever it is.
                let score = src
                    .0
                    .iter()
                    .find_map(|root| match at(root, &path)? {
                        Value::Object(o) => o.get("total").or_else(|| o.get("value")).and_then(|x| shown(x, false)),
                        v => shown(v, false),
                    })
                    .unwrap_or_else(|| "—".into());
                Some(RenderedAbility { label: k.to_uppercase(), score, modifier: src.get(&format!("{path}.{modifier}")).and_then(|m| shown(m, true)) })
            })
            .collect()
    }
}

impl ItemEntries {
    fn render(&self, doc: &Value, derived: &Value) -> Vec<(String, String)> {
        let empty = Value::Null;
        let items = doc.get("items").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        items
            .iter()
            .enumerate()
            .filter(|(_, i)| self.kinds.is_empty() || i.get("kind").and_then(Value::as_str).is_some_and(|k| self.kinds.iter().any(|x| x == k)))
            .filter(|(_, i)| self.matches.iter().all(|(k, want)| i.get("data").and_then(|d| at(d, k)) == Some(want)))
            .filter_map(|(i, item)| {
                // An item without an id is `#index` (as `POST /api/derive` names it).
                let id = item.get("id").and_then(Value::as_str).map(String::from).unwrap_or_else(|| format!("#{i}"));
                let item_derived = derived.get("items").and_then(|d| d.get(&id)).unwrap_or(&empty);
                let src = Sources([item_derived, item.get("data").unwrap_or(&empty), item]);
                let title = fill(self.title.as_deref().unwrap_or("{name}"), &src)?;
                Some((title, fill(&self.text, &src).unwrap_or_default()))
            })
            .collect()
    }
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
        self.summary.is_empty() && self.filters.is_empty() && self.statblock.is_none()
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

    #[test]
    fn a_stat_block_fills_in_from_derived_then_data_and_drops_what_is_missing() {
        let block: StatBlock = serde_json::from_value(json!({
            "subtitle": "{size} {type}[, {alignment}]",
            "sections": [
                { "lines": [
                    { "label": "Armor Class", "text": "{ac}" },
                    { "label": "Hit Points", "text": "{hp.max}[ ({hit_dice})]" },
                    { "label": "Fort", "text": "{+saves.fort}" },
                    { "label": "Languages", "text": "{languages}" },
                    { "label": "Alignment", "text": "{alignment|upper}, {size|capital}" },
                    { "label": "Melee", "items": { "kinds": ["weapon"], "match": { "reach": true }, "text": "{name} {damage}" } },
                    { "label": "Ranged", "items": { "kinds": ["weapon"], "match": { "reach": false } } }
                ] },
                { "abilities": { "path": "abilities", "keys": ["str", "dex"] } },
                { "heading": "Actions", "items": { "kinds": ["weapon"], "text": "{+attack} to hit, {damage} damage" } },
                { "heading": "Lore", "text": "{lore}" }
            ]
        }))
        .unwrap();
        let doc = json!({
            "name": "Animated Thing", "kind": "npc",
            "data": { "size": "medium", "alignment": "le", "type": "construct", "ac": 18, "hp": { "max": 33 }, "languages": [],
                      "abilities": { "str": { "value": 14 }, "dex": 11 } },
            "items": [
                { "id": "slam", "name": "Slam", "kind": "weapon", "data": { "damage": "1d6+2", "reach": true } },
                { "id": "bite", "name": "Bite", "kind": "weapon", "data": { "damage": "1d4", "reach": true } },
                { "id": "torch", "name": "Torch", "kind": "gear", "data": {} }
            ]
        });
        let derived = json!({ "saves": { "fort": 3 }, "abilities": { "str": { "mod": 2 }, "dex": { "mod": 0 } }, "items": { "slam": { "attack": 4 } } });
        let r = block.render(&doc, &derived);
        assert_eq!(r.name, "Animated Thing");
        assert_eq!(r.subtitle.as_deref(), Some("medium construct, le"));
        assert_eq!(
            r.sections[0].lines,
            vec![
                ("Armor Class".into(), "18".into()),
                ("Hit Points".into(), "33".into()),
                ("Fort".into(), "+3".into()),
                ("Alignment".into(), "LE, Medium".into()),
                ("Melee".into(), "Slam 1d6+2, Bite 1d4".into()),
            ]
        );
        assert_eq!(r.sections[1].abilities[0], RenderedAbility { label: "STR".into(), score: "14".into(), modifier: Some("+2".into()) });
        assert_eq!(r.sections[1].abilities[1].score, "11");
        assert_eq!(r.sections[2].entries[0], ("Slam".into(), "+4 to hit, 1d6+2 damage".into()));
        assert_eq!(r.sections.len(), 3, "the empty lore section is dropped");
        assert_eq!(fraction("0.5").as_deref(), Some("1/2"));
        assert_eq!(fraction("0.125").as_deref(), Some("1/8"));
        assert_eq!(fraction("0.333").as_deref(), Some("1/3"));
        assert_eq!(fraction("2"), None);
        assert_eq!(thousands("1600"), "1,600");
        assert_eq!(thousands("1234567"), "1,234,567");
        assert_eq!(thousands("+12500"), "+12,500");
        assert_eq!(thousands("900"), "900");
        assert_eq!(thousands("3d6"), "3d6");
    }
}
