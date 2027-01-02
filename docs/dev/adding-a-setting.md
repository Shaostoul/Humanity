# Adding a setting that persists: a worked walkthrough

A **persisted setting** is a choice a person makes for themselves on this device, kept in their
`config.json` so it is still there after a restart. How the Settings page is laid out, where the
files live and how a save is written are in [settings-page.md](../design/settings-page.md) (section
2.4 is the save and load); the rule every graphics and gameplay choice meets is in
[graphics-settings.md](../design/graphics-settings.md). This guide is the step-by-step for adding
one.

**Checked against the code 2026-12-11; the paths again 2026-12-15** (the settings now live in `GuiState`'s
shared settings area, `state.prefs.settings`: base-service.md, prep B).

## The model to open beside this guide

**`map_packs_on_wifi`, commit `132f6a188` (2026-12-09)**: Settings > Data > Map packs, on a phone,
"Download them by themselves on Wi-Fi". One switch, off by default. The commit is large (it built
the whole map packs download); the setting's own part is small and touches every place a setting
must:

| Leg | Where |
|---|---|
| The live value | `src/gui/settings_state.rs:315` (field), `:522` (default `false`) |
| The saved field | `src/config.rs:605-609` (`#[serde(default)] pub map_packs_on_wifi: bool`) |
| The save leg | `src/config.rs:1765`, inside `AppConfig::from_gui_state` (:1683) |
| The load leg | `src/config.rs:2037`, inside `AppConfig::apply_to_gui_state` (:1907) |
| The control | `src/gui/pages/settings/map_packs.rs:31-48` and :121-122; called from `src/gui/pages/settings.rs:3955` |
| Its words | `data/i18n/en.json:10321-10322` (`map_packs.on_wifi_setting`, `map_packs.on_wifi_setting_hint`) |
| What reads it | `src/engine/frame_tail.rs:298` (`crate::map_packs::ui::tick(.., settings.map_packs_on_wifi)`) |
| The persistence check | `tests/settings_persistence_lint.rs`, its `SETTINGS_FILES` line for `settings/map_packs.rs` |

For a graphics setting, open **Garment textures** beside it as well (commit `4d5d250de`,
2026-11-10): a level chosen from a data file, with its video memory shown and its own round-trip
test.

## Step 0. Check it does not exist, and decide which kind it is

Grep `docs/FEATURES.md` and the Settings page's code first. Then pick the right shape, because not
every choice is a new field:

- **How harsh a game system is** (Off, Forgiving, Realistic): a row in `data/gameplay/levels.json`,
  saved in config.json's one `gameplay` map (`src/config.rs:998`), with no new field. Its checklist:
  [graphics-settings.md](../design/graphics-settings.md), "Checklist for a new gameplay setting".
- **What the screen draws**: a plain setting (this guide) plus the graphics rule (step 8).
- **A key binding**: not config.json. Keys are `keybinds.toml` beside it, holding only the keys a
  person changed (`src/config/keybinds_file.rs`).
- **A server's setting**, which an admin changes for everyone on it: Server Settings and the relay,
  not this page ([server-settings-page.md](../design/server-settings-page.md)).
- **Anything else**: a plain field, the steps below.

## Step 1. The live value: a field on `SettingsState`

Every value the page edits is a field of `SettingsState` (`src/gui/settings_state.rs`), kept as
`GuiState.prefs.settings`. Add the field with a doc comment saying where it is on the page, the date and
what it does, and its value in `SettingsState`'s `Default`:

```rust
/// Settings > Data > Map packs, on the phone (2026-12-09, crate::map_packs): the Maps page starts
/// the map pack download by itself while on Wi-Fi, and pauses it on mobile data. Off by default.
pub map_packs_on_wifi: bool,
```

## Step 2. The saved value: a field on `AppConfig`

`AppConfig` (`src/config.rs`) is what `config.json` holds. Add the same field there:

```rust
/// Settings > Data > Map packs, on the phone (2026-12-09, crate::map_packs; docs/design/platforms.md
/// S8): ... Off by default, and in a config from before the setting: nothing downloads until the
/// person taps Download.
#[serde(default)]
pub map_packs_on_wifi: bool,
```

- **Every field needs a serde default** (`#[serde(default)]`, or `#[serde(default = "default_x")]`
  with a `fn default_x()` beside the others). `AppConfig::default()` builds itself by parsing `{}`
  and panics with "AppConfig: every field must carry a serde default" when one does not.
- **The two defaults must agree.** A fresh install has no config.json, so `load_if_exists` returns
  `None` and the app keeps `SettingsState`'s defaults; a config.json written before your field
  existed takes the serde default. If the two differ, a new player and an old one start differently.

## Step 3. The save leg and the load leg

- **Save:** one line in `AppConfig::from_gui_state`, `map_packs_on_wifi: state.prefs.settings.map_packs_on_wifi,`
  (`.clone()` for a `String`).
- **Load:** one line in `AppConfig::apply_to_gui_state`,
  `state.prefs.settings.map_packs_on_wifi = self.map_packs_on_wifi;`.
- **A value read from a data file is checked as it loads.** Garment textures keeps a level id from
  `data/gui/garment_textures.json`; its load leg (`src/config.rs:2038-2043`) takes the id only if
  `garment_textures::is_level` knows it, and otherwise logs one line and uses the default. That is
  also how a retired value goes away with no migration code: the old `"full"` level now simply loads
  as `1k` (step 10).

## Step 4. The control, and the flag that saves it

Draw it in `src/gui/pages/settings.rs` or in a section file under `src/gui/pages/settings/` that
`settings.rs` calls with `(ui, theme, state, hint)`. The model's file is declared at `settings.rs:21`
(`pub(crate) mod map_packs;`) and called inside Settings > Data at `settings.rs:3955`. Its shape:

```rust
let mut on_wifi = state.prefs.settings.map_packs_on_wifi;           // a working copy
// ... widgets::toggle(ui, theme, t("map_packs.on_wifi_setting"), &mut on_wifi);
// ... widgets::setting_hint(ui, theme, hint, t("map_packs.on_wifi_setting_hint"));
if on_wifi != state.prefs.settings.map_packs_on_wifi {
    state.prefs.settings.map_packs_on_wifi = on_wifi;
    state.prefs.settings_dirty = true;                               // without this, nothing is saved
}
```

**`settings_dirty` is what saves.** The frame's tail (`src/engine/frame_tail.rs:478`) applies the
settings the engine needs (field of view, VSync, window mode and the rest) and then calls
`AppConfig::from_gui_state(..).save_soon()` (:533) only when the flag is set. A control that
changes the value without setting it works until the next launch and then silently reverts.

## Step 5. Something must read it

A control whose value nothing reads changes no pixel and no behaviour. `tests/settings_used_lint.rs`
(BUG-235) fails a setting the Settings page binds that no code reads except its own control, its
save and its load; it lists no offender (the last, Dark Mode, went with its switch: BUG-234). The model's reader is the
map packs' per-frame work (`frame_tail.rs:298`). When the engine must apply a change at once, add
it to the `settings_dirty` block in `frame_tail.rs` beside the others.

## Step 6. The persistence lint, and its hand-kept list

`tests/settings_persistence_lint.rs` reads the Settings files for every
`&mut state.prefs.settings.<field>` binding and every `state.prefs.settings.<field> = ..` assignment, and fails
unless each such field is:

1. a field on `AppConfig` (`pub <field>:`);
2. written by `from_gui_state` (the text `<field>: state.prefs.settings.<field>`);
3. assigned somewhere in `config.rs`'s production code, its tests left out.

**Trap: its list of files is kept by hand.** It reads only the files in `SETTINGS_FILES`. A control
in a NEW file is invisible to it until you add the file there, with a dated comment and its red run,
as the model did:

```rust
// Settings > Data > Map packs (2026-12-09, docs/design/platforms.md S8): on the phone, "Download
// them by themselves on Wi-Fi" (`map_packs_on_wifi`), drawn by settings/map_packs.rs. Seen red
// 2026-12-09 with its load leg removed from config.rs: "map_packs_on_wifi: never read by
// apply_to_state".
"src/gui/pages/settings/map_packs.rs",
```

(`settings_used_lint` finds the Settings files itself, by following calls whose arguments start
`ui, theme, state`; the persistence lint does not.) Scratch state that must never reach the disk
goes in `INTENTIONALLY_TRANSIENT` with its reason; the recovery phrase fields are there, because
writing a recovery phrase into a plain config file would be a security bug.

## Step 7. A round-trip test, seen red

The model for levels is `every_offered_garment_texture_level_survives_a_restart` in `config.rs`'s
tests (about :3340): for each value, set it on a `GuiState`, build `AppConfig::from_gui_state`, turn
it into JSON and back, apply it to a fresh `GuiState`, and compare; then check that `{}` and a value
the file no longer lists load as the default. Its doc comment records the red run: "Seen red
2026-11-10 with the save leg writing the default instead of the setting". Break your save leg the
same way, watch the test fail, restore it.

```bash
just test-lib survives_a_restart     # the round-trip tests whose names contain those words
node scripts/run-lints.js settings_persistence_lint settings_used_lint i18n_lint
```

## Step 8. Words, hints, and the graphics rule

- **Every word by key.** The label and its hint go into `data/i18n/en.json` with
  `node scripts/i18n-add.js --json '{"map_packs":{"on_wifi_setting":"...","on_wifi_setting_hint":"..."}}'`,
  which also regenerates the website's `web/shared/i18n-en.js`. Never write the English into the
  `t(..)` call's place. `tests/i18n_lint.rs` fails a key the code asks for that `en.json` lacks, and
  a page whose controls without a hint exceed its budget. The hint says in plain words what changes;
  mark a jargon word `[[term]]` for its glossary card (CLAUDE.md, "One word source").
- **A graphics setting says what it changes and what it costs on this computer** (the operator,
  2026-11-10: "I want to make sure when people change graphics settings they know what they're
  actually changing."). Three more pieces, from the checklist in
  [graphics-settings.md](../design/graphics-settings.md):
  1. a row in `data/gui/graphics_settings.ron` saying how its cost is known (Garment textures:
     `(id: "garment_textures", words: Some("garment_textures.title"), hint: Some("garment_textures.hint"), cost: [Computed, Download])`);
  2. `graphics_hint(ui, theme, hint, "<id>")` (`src/gui/pages/settings/graphics.rs:164`) straight
     after the control, which draws the hint and the measured or computed cost line;
  3. its levels as data (`data/gui/garment_textures.json`), each level's memory or download shown,
     and a level whose art does not exist yet left out or said plainly, never upscaled and labelled
     as more.
  The test `every_graphics_control_states_its_cost` (`settings/graphics_tests.rs:93`) fails a
  control with no cost line. A choice the person's hardware cannot run says so in words: what it
  needs, what they have, what works instead (CLAUDE.md, the hardware notice).

## Step 9. The website's mirror

The website's Settings page (`web/pages/settings.html`, `settings-app.js`) keeps its preferences in
the browser's `localStorage` under `humanity_settings`, and reads its words from the same `en.json`
keys (`data-i18n`). If the website offers the same choice, mirror it there with the same words;
the desktop is designed first and the website follows (CLAUDE.md, "Dual-UI parity"). If it does
not, as here (map packs exist only on the desktop and the phone), the difference is written down:
[settings-page.md](../design/settings-page.md) section 2.7 is that list.

## Step 10. No backwards compatibility before v1.0

Nobody uses the app yet, so a setting's format changes outright (CLAUDE.md, "No
backwards-compatibility debt before launch"): no `#[serde(alias = ..)]` for an old name (config.rs
has none), no migration code, no kept "legacy" field. Renaming a setting renames it everywhere in
the same change: the field, the key in config.json, its words' keys, the docs.

What an older config.json does with the change, read in the code:

- a key `AppConfig` no longer has is ignored (it does not deny unknown fields);
- a key it lacks takes its serde default;
- a level id no longer in its data file falls back with one log line (step 3).

**Trap: changing a field's type under the same name resets the whole file.** `parse_file_text`
reads config.json with `serde_json::from_str(json).unwrap_or_default()`, so one field that no longer
parses (a `bool` that became a struct) makes every setting in the file read as its default. The
identity is safe (it lives in `identity.json`); the person's other choices are not. A suggestion,
not a written rule: when a field's type changes, change its name too, so the old key is ignored
instead.

## Step 11. Verify, and update the docs

```bash
cargo check --features native
node scripts/warnings-ratchet.js relay              # config is native-only, but run it before any Rust push
just test-lib survives_a_restart
just lints                                           # the two settings lints, i18n_lint, the theme lints
just snapshot settings_parts                         # every part of the page as a picture; needs a GPU
```

`just snapshot` needs a GPU: without one each page is skipped with a note and the run still exits
0, so a green line there is not proof of a render. Then update:

- [settings-page.md](../design/settings-page.md) when a section or how saving works changes;
- the graphics-settings audit table for a new graphics control;
- `docs/FEATURES.md`, and the design doc of the feature the setting belongs to.

## Traps, in one place

- **No `settings_dirty = true`**: the control works, and reverts at the next launch.
- **A control in a new file not in `SETTINGS_FILES`**: the persistence lint never sees it.
- **No serde default**: `AppConfig::default()` panics, on a fresh install and in tests.
- **Different defaults in `SettingsState` and `AppConfig`**: a new player and an upgraded one start
  apart.
- **A setting nothing reads**: `settings_used_lint` fails, and the person moved a control that does
  nothing.
- **A field's type changed under its old name**: every setting in an older config.json reads as its
  default.
- **A graphics choice with a bare "Low / Medium / High"**: the graphics rule calls that a defect;
  each level says what you see and what it costs.
