# Packages

A package is a folder in `packages/` with a `hearth.toml`. Restart the server after adding one.

## Sharing and installing

To share a package, zip its folder. `hearth.toml` can sit at the root of the zip or inside one top-level folder, so GitHub's **Code → Download ZIP** and release archives work as-is. In the desktop app, use **Install from link** (paste the `.zip` URL) or **Install from file** on the Game Systems or Add-on Modules tab. Installed packages go to the app's `packages` folder and override built-in ones with the same `id`. Reinstalling replaces the old version. The GM turns modules and themes on in **Settings**.

```toml
id = "my-system"          # lowercase letters, digits, '-'. Must be unique.
type = "system"           # "system" | "module" | "theme"
name = "My System"
version = "0.1.0"
description = "…"
authors = ["You"]
license = "MIT"
systems = []              # modules only: compatible system ids (empty = any)

[client]
scripts = ["main.js"]     # ES modules; `export default function init(hearth, pkg)`
styles  = ["style.css"]

[server]
script = "rules.rhai"     # optional Rhai script

[actor_types.character]
label = "Character"
sheet = "sheets/character.html"   # optional; see sheets.md
template = { hp = { value = 10, max = 10 }, level = 1 }

[item_types.weapon]
label = "Weapon"
template = { damage = "1d8" }
```

All paths are relative to the package folder and can't leave it. Files are served at `/packages/<id>/<path>`.

## Systems

A world uses exactly one system, chosen when the world is created (`--system`). The smallest possible system is a manifest with one actor type (see `packages/freeform`). Hearthfire generates a sheet from the template.

## Display hints

A system can say how to show its actors and items where its sheets don't run, such as a catalogue list in another tool. Per type, `summary` lists short facts to show beside a name and `filters` the fields worth filtering by. `path` is a dot path into `data`; `role` (optional) says what the value means, so tools can treat it alike across systems: `level`, `challenge`, `type`, `size`, `alignment`.

```toml
[actor_types.npc.display]
summary = [{ path = "level", label = "Level", role = "level" }, { path = "ac", label = "AC" }]
filters = [{ path = "level", label = "Level", role = "level" }]
```

### Stat blocks

A type can also say how it reads as a **stat block**, the way a monster or NPC is printed in a book, so other tools show it the way GMs are used to finding it. Sections are drawn top to bottom with a rule between them; each may hold an ability row, `label text` lines, one entry per item, and running text, in that order.

```toml
[actor_types.npc.display.statblock]
subtitle = "{size|capital} {creature_type}[, {alignment}]"
sections = [
  { lines = [
    { label = "Armor Class", text = "{ac}" },
    { label = "Hit Points", text = "{hp.max}[ ({hit_dice})]" },
    { label = "Challenge", text = "{cr|fraction}[ ({xp|thousands} XP)]" },
  ] },
  { abilities = { path = "abilities", keys = ["str", "dex", "con", "int", "wis", "cha"] } },
  { heading = "Offense", lines = [
    { label = "Melee", items = { kinds = ["attack"], match = { attack_type = "melee" }, text = "{description}" } },
  ] },
  { heading = "Actions", items = { kinds = ["weapon"], text = "*Weapon Attack:* {+attack} to hit. *Hit:* {damage}[{+damage_mod}] damage." } },
  { text = "{notes}" },
]
```

Texts are templates:

- `{path}` is a value, looked up in what the system calculates (`derived`) first, then `data`, then the document itself (`{name}`). Lists of words are joined with commas.
- `{+path}` shows a number with its sign (+2, −1).
- `{path|upper}`, `{path|capital}` change case; `{path|fraction}` shows 0.5 as 1/2; `{path|thousands}` shows 12500 as 12,500.
- Text in `[ ]` is left out when any value in it is missing. A line whose values are all missing is left out, and so is an empty section.
- An ability row shows each ability's score (the value itself, or its `total` or `value`) and its modifier (`mod`, or the name given as `modifier`).
- `items` picks items by `kinds` and by `match` on their `data`. In a section it makes one ***Title.*** entry per item (`title` defaults to `{name}`); in a line it joins them (`separator`, default ", "). Item templates look in the item the same way.

Tools get calculated values for a catalogue entry from `POST /api/derive` (GM): send `{ "doc": {…actor} }`, get `{ "derived": {…} }` back, worked out by the system's rules and `prepare_actor`, with nothing stored. Items without ids are named `#0`, `#1`… in the answer, as stat blocks look them up. `hearth-protocol` has the renderer (`StatBlock::render`).

## Rules

The easiest way to make a system is the in-app [system builder](builder.md), which writes `builder.json` alongside `hearth.toml`. By hand, systems declare calculated values, lookup tables, tracked resources, actions (attack, then damage) and conditions in `hearth.toml`, and the server works them out. No scripting is needed for most games. See [rules.md](rules.md).

## Combat

A system sets how initiative is rolled:

```toml
[combat]
initiative = "1d20 + @initiative"   # @paths resolve against the combatant's actor
```

`@paths` look in the actor's `derived` values (from `prepare_actor`) first, then its `data`. Without a `[combat]` section, initiative is `1d20`. If a combatant's actor lacks a value the formula needs, that roll falls back to `1d20`.

## Collections (content packs)

Systems and modules can ship ready-made content (monsters, equipment, rules, handouts) that GMs browse in the **Collections** tab and import into their world:

```toml
[[packs]]
id = "bestiary"
label = "Bestiary"
kind = "actor"               # actor, item, journal, table or macro
path = "packs/bestiary.json"
public = false               # true: players can browse it too
```

**A rules reference** is a `journal` pack: one entry per rule (`{ "id", "name", "folder", "content" }`, content in markdown). Entries link to each other and to conditions with `[[Name]]`. Everything in the system's packs, its conditions (with their descriptions) and the world's journal, items, actors and collections can be found with **Ctrl+Space** (or the 🔍 Look up button), so one entry per rule ("Dodge", "Cover") makes each findable by name.

The file is a JSON array of documents shaped like the world's own (see [client-api.md](client-api.md)), each with at least a `name`:

```json
[
  { "id": "goblin", "name": "Goblin", "kind": "npc", "data": { "hp": { "value": 7, "max": 7 } },
    "items": [ { "id": "scimitar", "name": "Scimitar", "kind": "weapon", "data": { "damage": "1d6" } } ] }
]
```

Item entries can be dragged straight onto an actor's sheet. Importing makes a fresh copy (with the system template filled in), so the pack itself never changes. Pack files are only served through `/api/collections/<package>/<pack>`, which checks who's asking: players can't read non-public packs, even by guessing the file's URL. `packages/d20-lite` ships three packs as examples.

**Books.** An entry can name the book it comes from in `data.source` ("Advanced Player's Guide"). The GM can then switch books off for a world (Settings → **📚 Books…**, which lists every book the world's packages name, with counts). Players aren't offered anything from a book that's off: `/api/collections` leaves those entries out of what it sends them, and the server refuses a level up that adds or picks one. That covers the Collections sidebar, the Ctrl+Space lookup, **+ Add** lists and the level-up dialog's picks. The GM still sees everything, marked "book off", and can hand something out anyway. Nothing already on a character is removed, and entries that don't name a book are always on. The world stores the choice as `settings.core.books.off`, a list of book names; `GET /api/books` (GM) lists the books.

## Server scripts (Rhai)

Define any of these functions. Each runs for the system and every enabled module that defines it.

```rhai
// Called after any change to an actor or its items.
// Return a map; results from all packages are merged into actor.derived.
fn prepare_actor(actor) {
    #{ str_mod: floor_div(actor.data.str - 10, 2) }
}

// Called for every roll. Return a map to store in message.flags[<package id>], or ().
fn on_roll(roll, actor) {
    // roll.total, roll.formula, roll.groups[i].sides, roll.groups[i].dice[j].value / .kept
    ()
}
```

Helpers: `roll("2d6") -> int`, `floor_div(a, b) -> int` (rounds down; Rhai's `/` truncates toward zero), `print(x)` (goes to the server log).

Derived values work in roll formulas: `1d20 + @str_mod`.

## Modules

Modules are client scripts and/or server scripts. Example (`packages/dice-tray`):

```js
export default function init(hearth, pkg) {
  hearth.ui.chatControls.append(
    hearth.ui.el('button', { text: 'd20', on: { click: () => hearth.roll('1d20') } }));
}
```

Store module data in `flags[pkg.id]` on entities, or world settings via `hearth.settings.set(pkg.id, key, value)`. See [client-api.md](client-api.md).

## Themes

A theme is a stylesheet. Override the custom properties at the top of `web/css/core.css` (`--bg`, `--panel`, `--text`, `--accent`, `--font`, …) and add any extra rules. See `packages/theme-parchment`.
