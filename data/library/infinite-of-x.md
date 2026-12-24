# Infinite-of-X Principle

> Anything that can exist more than once is a data file, not code.

Everything on HumanityOS is designed for civilization scale. Two people using it today must be the same codebase that handles two billion people using it in twenty years. Ten items in the inventory today must be the same inventory system that handles ten million items. Hard-coding the first of anything forces a refactor when the second arrives. Do it right the first time.

This doc is the rule, the gate, and the audit.

## The rule

If a thing in your code could ever have a sibling, it goes in a file under `data/`, not in a `vec![]` literal. If a string is user-visible, it goes through i18n or the help registry. If a number is a tuning value, it goes in a config.

**Categories of things that must be data-driven:**

- Planets, moons, stars, asteroids (physical objects)
- Items, recipes, ingredients, materials
- Skills, traits, stats, progression curves
- NPCs, factions, dialogue, personalities
- Quests, events, achievements
- Shaders, materials, textures, biomes
- Vehicles, ships, buildings, furniture
- Commands, hotbars, keybindings, shortcuts
- Help topics, tooltips, glossary entries
- Settings categories, form fields
- Themes, color palettes, accent presets
- Marketplace categories, task labels, server roles
- Streaming scenes, studio presets
- Audio clips, music tracks, sound effects

## Moddable with a text editor (operator, 2026-12-08)

(Moved here from CLAUDE.md on 2026-12-18, word for word, when it was trimmed again; operator: "Maybe it'll save tokens and reading time?" CLAUDE.md keeps the rule's name and a short form, with its full force.)

**Moddable with a text editor (operator, 2026-12-08).** Verbatim: "Can we not make all bindings
rebindable in a human readable format editable with a text editor like notepad++? The notepad
fallback always ensure people can edit variables we want editable without requiring rebuilding the
exe. If someone wants to cheat or mod the game in any way we want to make it easy." So anything a
person might want to change (key bindings, tuning numbers, rules, widget layouts) lives in a
human-readable data file (TOML, RON, CSV, JSON) that Notepad can edit and the running app reloads, beside its in-app control: code holds what an
action DOES, data holds which key, number or rule drives it.

## The pre-ship checklist

Every new feature passes this gate before it ships.

1. **Sibling check.** Could this thing plausibly have a second instance? If yes, data file, not code.
2. **Behavior check.** Any numeric or string value a modder or tuner might want to change? Config file.
3. **UI chrome check.** All colors, spacing, radius, fonts pulled from theme tokens, not literals.
4. **Label check.** User-visible strings routed through i18n (`data/i18n/`) or the help registry (`data/help/topics.json`).
5. **Parity check.** Does native need this too? If yes, port before shipping or open a ticket explicitly scoping the native work.
6. **Checklist check.** Did you update `docs/FEATURES.md` and (if applicable) `docs/STATUS.md`?

Failing any step means you are making a refactor your future self will curse you for.

## Current audit (snapshot at v0.123.0)

Automated scan of `src/` and `web/` for `vec![ X, Y, Z, ... ]` patterns and large
static arrays. Updated after the v0.123.0 audit Session 2 migrations (Tier 3 of
the repo audit).

### Migrated

| Where (was) | What | Now lives in | Shipped |
|-------------|------|--------------|---------|
| `src/gui/mod.rs:1048-1058` | 5 planet definitions | `data/star_systems/sol.json` (was `data/solar_system/bodies.json` (moved), moved since) | v0.94.0 |
| `src/gui/pages/inventory.rs:13-20` | 6 equipment slots | `data/inventory/equipment_slots.json` via `load_equipment_slots()` | v0.123.0 |
| `src/gui/pages/bugs.rs:8-9` | Bug severities (4) + categories (6) | `data/bugs/taxonomy.json` via `load_bug_taxonomy()` | v0.123.0 |
| `src/gui/pages/crafting.rs:11-14` | 12 crafting categories | `data/crafting/categories.json` via `load_crafting_categories()` | v0.123.0 |
| `src/gui/pages/market.rs:12-15` | 9 market categories | `data/market/categories.json` via `load_market_categories()` | v0.123.0 |
| `src/gui/pages/resources.rs:22-92` (removed) | 6 resource categories with 30+ URLs | `data/resources/catalog.json` (removed) (RETIRED v0.415.0; the external catalog is now `data/external/catalog.json`) | v0.123.0 |
| `src/gui/mod.rs:417-426` | 8 studio scene presets | `data/studio/scenes.json` via `load_studio_scenes()` | v0.123.0 |
| `src/gui/mod.rs:427-432` | 4 default studio sources | `data/studio/sources.json` via `load_studio_sources()` | v0.123.0 |
| Theme page (both apps) | Ready-made themes and accents, the ends of every slider | `data/gui/looks/themes.json`, `accents.json`, `ranges.json`, read by the app and fetched by the website | 2026-12-23 (`data/themes/presets.json` (removed) until then) |

All v0.123.0 migrations follow the same shape: top-level `pub fn load_X(data_dir)`
in `src/gui/mod.rs` returning an owned Vec, populated into `GuiState` at startup
in `lib.rs`, consumed by pages from `state.X`. They fell back to an empty Vec on
missing/malformed input. Do not copy that part: since BUG-673 (2026-12-22) a file that does not
read gives the copy built into the exe (step 3 of the template below).

### Migrated in v0.133.0

| Where | What | Target file | Notes |
|-------|------|-------------|-------|
| `src/gui/mod.rs:840-849` | 8 hardcoded player skills with XP defaults | `data/skills/default_profile.json` | Loader: `load_default_player_skills()`. |
| `src/gui/pages/studio.rs:20-35` | Streaming platforms, resolutions, FPS, positions | `data/studio/streaming_config.json` | Loader: `load_studio_streaming_config()` → `state.studio_streaming_config`. |
| `web/chat/chat-ui.js:1652-1720` | 30+ command palette items | `data/commands.json` | Fetched at startup; `action_id`/`nav_url` fields hydrate via `CMD_PALETTE_ACTIONS` registry. `requires_role` gates mod/admin categories. |
| `src/gui/pages/donate.rs:122-143` | 5 FAQ entries | `data/donate/faq.json` | Loader: `load_donate_faq()` → `state.donate_faq`. |
| `web/chat/chat-ui.js:70-77` | 6 notification sound presets | `data/sounds/presets.json` | Fetched at startup; empty until resolved. |
| `src/gui/pages/onboarding.rs:69-86` (removed) (file removed) | 4 onboarding concept cards | `data/onboarding/core_concepts.json` | Loader `load_onboarding_concepts()` removed with the page in v0.415.0, `onboarding.rs` itself on 2026-10-30. The file is kept as content, but nothing reads it today (the note in `src/gui/mod.rs`). |
| `src/gui/pages/onboarding.rs:95-104` (removed) (file removed) | 8 core-page shortcuts | `data/onboarding/core_pages.json` | Loader `load_onboarding_core_pages()` and `page_id_to_gui_page()` removed with the page in v0.415.0, `onboarding.rs` itself on 2026-10-30. The file is kept as content, but nothing reads it today. |

### Migrated in v0.135.0

| Where | What | Target file | Notes |
|-------|------|-------------|-------|
| `src/gui/pages/ai_usage.rs:93-94` (removed) | AI provider list + time window choices | `data/ai_usage/filters.json` (removed) | RETIRED with the ai-usage page (v0.197.0); kept here as a record of the migration, not as a live path. |
| `src/gui/pages/tasks.rs:30` | 4 default project names in TaskPageState | `data/tasks/default_projects.json` | Read in `TaskPageState::default()` via `load_default_projects()` (thread-local, not GuiState field). |

### Migrated in v0.508.0

| Where | What | Target file | Notes |
|-------|------|-------------|-------|
| `src/gui/pages/inventory.rs` | Hardcoded `GrowMedium` enum + `grow_medium()` match + the per-medium garden edit form (aeroponic / soil bed / grain tray / mushroom / aquaponic / field) | `data/garden/grow_media.ron` | Loader: `load_grow_media()` -> `state.grow_media: Vec<GrowMedium>`. The garden edit modal renders each medium's label / note / controls (`Slider` / `Crop` / `Toggle`) from the registry, matched to a garden machine by id (exact / prefix / suffix, first match wins). Adding a plot-type is now a data edit, not code (the long-deferred garden plot-types arc). |

### Migrated in v0.1305.0

| Where | What | Target file | Notes |
|-------|------|-------------|-------|
| `scripts/build-library.js` | The ENTIRE Library taxonomy: 16 categories and 80 documents as a `const CATEGORIES = [...]` literal, holding every category name, document title and source path | `data/library/catalog.json` + `data/library/tags.json` | The script now READS the catalog and generates `data/library/index.json` from it, instead of owning the list. Adding a document is a row in the catalog and nothing else. Tags cross-cut the categories (a category is the one shelf a doc sits on, tags are every other way to look for it) and the build FAILS on a tag that `tags.json` does not define, so the two cannot drift. Rendered as filter chips by `src/gui/pages/library.rs` and `web/pages/library-app.js` from the same manifest. |

This one is worth reading as a cautionary example: the list was already being
written INTO a data file, which made it look compliant. It was not. The source
of truth was still a code literal, and a doc could only be added by editing a
script. "Generates a data file" is not the same as "is data driven"; the test is
whether a non-programmer can add the second instance.

### Still outstanding (lower-priority)

| Where | What | Target file | Notes |
|-------|------|-------------|-------|
| `src/gui/pages/calculator.rs:75,93-98` | Calculator button labels | n/a | Acceptable as UI logic, pure layout, not domain data. |

## Already done (reference patterns)

Study these to understand the target architecture:

- **Items**: `data/items.csv` → loaded via AssetManager; the components live in the single file `crates/humanity-core/src/ecs/components.rs` (there is no `crates/humanity-core/src/ecs/components/` directory).
- **Recipes**: `data/recipes.csv` → crafting system.
- **Plants**: `data/plants.csv` → farming system.
- **Planets**: `data/planets/*.ron` → terrain loader.
- **Quests**: `data/quests/*.ron` → quest system.
- **Ships**: `data/ships/*.ron` → ship layout parser.
- **Chemistry**: `data/chemistry/*` → 396 entries (elements, alloys, compounds, gases, toxins).
- **External catalog**: `data/external/catalog.json` → the Tools page on both clients (replaced `data/tools/` (removed) + `data/resources/` in 2026-07).
- **Onboarding quests**: `data/onboarding/quests.json` → the Tasks page's suggested cards, on both apps.
- **AI onboarding steps**: `data/ai/onboarding.json` → structured flow for AI agents.
- **Theme tokens**: `data/gui/theme.ron` → loaded by `src/gui/theme.rs`.
- **i18n**: `data/i18n/*.json` → 5 language files loaded at runtime.
- **Glossary**: `data/glossary.json` → 150+ term definitions for overlay.

The pattern: **open file, deserialize, iterate. Never hardcode a list.**

## Migration template

When you move a hardcoded list into a data file, follow this template:

1. **Create the data file** under `data/<category>/<name>.{json,ron,csv,toml}`. Pick the format that fits the shape of the data (CSV for flat tables, TOML for small config, RON for Rust-shaped structs, JSON for universal consumption).
2. **Define the schema** as a Rust struct (or TypeScript if web-only) with `#[derive(Deserialize)]`. Put the struct next to the code that uses it.
3. **Replace the hardcoded vec!** with a load function that reads through `humanity_core::embedded_data::load_data_or_embedded(data_dir, "<file>", parse)`, and build the file into the exe (a constant, a line in `get_embedded` and the same line in `EMBEDDED_KEYS`, all in `embedded_data.rs`). A file that is missing, or that this version cannot read, then gives the built-in copy; the log says it once, the screen names the file and its line, and Settings > Data lists it. **Never return an empty list because a file did not parse**: on 2026-12-22 that emptied a home of every bed, crop and machine, and nothing on the screen said why (BUG-673). A file too big to build in calls `note_refused` instead, so the screen says that what it holds is missing.
4. **Hot reload** where it makes sense: `AssetManager` + `FileWatcher` already exist. Subscribe to changes, re-parse on file change.
5. **Schema file**: if the data shape is complex, add `schemas/<name>.toml` documenting the fields, valid ranges, and relationships. Modders read this first.
6. **Documentation**: add an entry to `docs/FEATURES.md` under the relevant system so the capability is discoverable.

## Checklist: before opening a PR

Before you commit new code that adds any list-shaped data, ask:

- [ ] Is this a list of things that could grow? → data file.
- [ ] Does the list have user-visible strings? → i18n routing.
- [ ] Does the list have any numeric tuning values? → config file or inline with defaults.
- [ ] Is there a Rust struct for parsing? `#[derive(Deserialize)]` on it.
- [ ] Graceful degradation on missing/malformed data?
- [ ] Schema or comment in the data file explaining the shape?
- [ ] Entry in `docs/FEATURES.md` if this is user-facing?
- [ ] Native AND web consume the same data file where possible?

If any box is unchecked and there isn't a documented reason, the design is not done yet.

## Why this matters

Every refactor is a bug opportunity. Every hardcoded list is a future refactor. Every refactor across a web + native codebase is two bug opportunities. Data-driven from day one is the cheapest way to scale the codebase from its current size toward the infinite user, infinite planet, infinite everything that the mission requires.

Poverty ends through leverage. Leverage comes from building once and reusing, not rewriting.
