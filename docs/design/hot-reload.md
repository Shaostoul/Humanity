# Hot reload: what changes while the app runs, and what needs a restart

**Status (2026-12-11):** built, partly. One file watcher watches the data folder. Every file the
game's registries are read from (items, recipes, plants, skills, status effects, creatures, quests,
the ship's stores and the rest) is live since 2026-12-11: a save reads them all again within about a third of
a second, or is refused with its reason on screen and the game keeps what it had ("The registries
live", section 2). Since 2026-12-12 the home is live too: saving its design, the ship file or the
household's machine file rebuilds the home where the player stands, or refuses it with its reason
(rung 3, section 7; [live-building.md](live-building.md)). A short, explicit list of other files is read again when saved (the "gates"). A few
folders outside `data/` have watchers of their own, and the PBR shader is rebuilt when one of its parts
is saved. The other data files (the words, the theme, the sound catalogue and more, section 3) are read
at start and need a restart; making them live is rung 2 (section 7).
**Code:** `crates/humanity-core/src/hot_reload/` (the watcher and its coordinator),
`src/engine/registry_reload.rs` (the registries live), `src/engine/home_reload.rs` (the home live),
`crates/humanity-core/src/embedded_data.rs`
(`reporting`, what a load read), `src/engine/hot_reload_gates.rs` (what a change rebuilds),
`src/gui/pages/settings/data_reload.rs` (Settings > Data's block), `src/assets/mod.rs` (the asset manager's
small cache), `src/renderer/mod.rs` `poll_shader_reload` and `src/renderer/shader_loader.rs` (the
shader). **Data:** every file under `data/`, and `assets/shaders/pbr/`, `assets/emoji/`,
`assets/icons/brands/`. **Related:** [input-and-key-bindings.md](input-and-key-bindings.md) (the key
files, the busiest gate), [config-and-data-folders.md](config-and-data-folders.md) (which data folder
is watched), [materials-and-pipelines.md](materials-and-pipelines.md) (the megashader's parts),
[infinite-of-x.md](infinite-of-x.md).

**Checked against the code 2026-12-18:** the ship's files. The hand-made seed ship (`data/blueprints/ship_structure.ron` (removed)) and its hull wrap are gone; the ship is generated from `data/ship/` at every load ([ship-generator.md](ship-generator.md)).

**Checked against the code 2026-12-11, after the registries went live:** sections 2 to 8 describe the
reload as built. **Earlier the same day (fact-checked):** `data/sounds.toml`'s file, volume and bus
choices are read once at start (only the loudness lookup follows the reuse switch); the count of
shaders that do not reload; the second, non-reloading copy of `85-room-gi.wgsl`; line numbers in
`hot_reload_gates.rs`.

## 1. What it is for

Modding and tuning should not need a rebuild or a restart. Change a number in a data file, save it,
and see the result in the running game: a planet's colours, a plant's leaves, a key, the walking
speed. The data rule (everything countable is a data file) only pays off fully when an edit shows up
without restarting, and the operator's text-editor rule (CLAUDE.md, "Moddable with a text editor",
2026-12-08) asks for exactly that: "the running app reloads".

This document says, file family by file family, which edits show while the app runs and which wait
for the next start, so a modder or a tutorial writer knows before they try.

## 2. How it works

### The watcher

`FileWatcher` (`crates/humanity-core/src/hot_reload/watcher.rs`) is a `notify` watcher over the
whole data folder, recursive, created once at start (`HotReloadCoordinator::new`, called at
`src/engine/engine_boot.rs:64` with the data folder the app resolved). It reports a path when the
operating system says a file was created or modified, as a path relative to the data folder with
forward slashes (`items.csv`, `planets/earth.ron`).

It can also watch single files outside the data folder (`watch_file`): today only the person's own
`keybinds.toml` beside their settings, reported by a name no data file can have (`<settings
folder>/keybinds.toml`). It watches that file's folder, not the file, so a save that writes a new
file and renames it over the old one (Notepad++, and the app's own atomic writes) is seen.

On the website and in a WASM build there is no watcher (`HotReloadCoordinator::poll` returns nothing).

### Once a frame: the gates

`hot_reload_gates::poll_and_apply` (`src/engine/hot_reload_gates.rs:19`) runs once a frame, from
`src/engine/frame_move_setup.rs:14`. It:

1. takes the changed paths from the watcher (`HotReloadCoordinator::poll`);
2. drops each one's entry from the asset manager's cache (`AssetManager::invalidate`,
   `src/assets/mod.rs:530`) and logs `Hot-reload: <path>`;
3. runs every explicit gate whose file is in the list (the table below). A gate rebuilds the one
   thing that file drives.

That is the whole mechanism. **A change to any other file is logged and then ignored** until the
thing that reads it reads it again, which for most files is the next start.

### What the asset manager's cache holds

The asset manager keeps parsed files only for `load_csv_or_embedded`, and the only file read through
it is `data/game.csv` (`game_setting_f64`, `src/assets/mod.rs:453`). So step 2 above matters for
`game.csv` and nothing else. Its model cache (`mesh_cache`) is not touched by `invalidate`; a model is
read again only when something loads it again (and, with the reuse switch off, on every load).

### The registries live (since 2026-12-11)

The registries the simulation reads every tick (items, recipes, plants, skills, status effects,
creatures, containers, quests, the ship's stores and more) are parsed into the `DataStore` by
`registries::load_data_registries` (`src/engine/registries.rs`), and the Workshop page's recipe list
by `gui::load_crafting_recipes` from the same files. Both run inside ONE function,
`registry_reload::load` (`src/engine/registry_reload.rs`), at start (`engine_boot.rs`) and at every
reload, so the two can never read different files. How a reload goes:

1. **Which files.** `load` runs inside `embedded_data::reporting`, a scope on the thread like
   `data_parse::refusing_rows`. Every data file a loader asks for through `load_data_or_embedded`,
   `load_text_or_embedded` or `read_data_or_embedded` is noted, and so is each folder read whole
   (`quests/`, `note_read_folder`). The engine keeps that set with each file's mark (modified time and
   length), so a file a future registry reads is live the day it is added, with no list to keep in step
   (`RegistryReload`, `EngineState::registry_reload`). Three loaders that read their file another way
   were moved onto the shared rule for this: the garden nutrients (`NutrientData::load_from`), the
   fluid table (`FluidTable::load`, which also stopped turning a file that does not parse into an empty
   table) and the quest loader's notes for a mod's own files.
2. **Settle.** A save is often two or three watcher events (truncate, write, rename). `poll` notes the
   frame's changes that belong to the set and reloads once none has been reported for `SETTLE`
   (300 ms).
3. **What changed.** The marks say, not the events: a file whose mark moved since it was read, or a
   file added to, changed in or gone from a folder read whole. So the button below and a folder whose
   watcher sees nothing work the same way.
4. **Build aside, off the frame.** `load` runs again into a fresh `DataStore`, on a worker thread
   (`RegistryReload::begin`): the whole load reads 39 files and a folder in about 200 ms in a debug
   build (measured 2026-12-12 by `the_shipped_data_folder_is_watched_whole_and_reads`, run with
   `--nocapture`), many frames' worth, so the frame never waits for it; the first frame that finds it
   finished decides and swaps (`finish`). A press or a save while one runs waits for it, then gets its
   own. Only the dev verb (its answer is the outcome) and the world opening (the world needs the
   registries) wait for the load. A loader that panics on the worker is a refusal (the panic hook still
   writes it to game-crash.log), not a crash. The report also names each file whose copy in the data folder
   did not read in full: every fall back to the built-in copy (`note_builtin_copy`), every partial read
   of a file the exe has no copy of, every mod quest file that does not parse (`note_refused`).
5. **Decide.** A CHANGED file that did not read refuses the whole reload: nothing is swapped, and its old
   mark is kept, so it stays "changed" (and refused) until it reads, never quietly replaced by the
   built-in copy at some later reload. A file that did not read at start either and was not changed (an
   old data folder, BUG-163) gets the built-in copy as it did then and blocks nothing.
6. **Swap.** `DataStore::absorb` moves every key of the fresh store into the live one at once; each
   key's change stamp moves, so views that keep rows derived from a registry rebuild. The person's own
   choices that sit beside the registries (the cooking and preserving cards' next choice) are seeded once
   at start by `registries::seed_registry_state`, apart from the load, so a reload never resets them.
   The GUI's copies (the quality grades and tap-water litres for the Workshop page, the item registry
   for the Inventory card, the fleet's prices) are set by `registry_reload::mirror` after the start
   load and after every swap, and the Workshop page's list comes back from the same load; nothing copies
   them per frame. Files the swapped load served from the built-in copy go onto Settings > Data's
   "not used this run" list, and files it read from the data folder come off it
   (`embedded_data::settle_builtin_copies`).
7. **Tell.** The log always ("Data reload: ..."), a toast for anything read or refused (a refused file is
   said by `src/gui/unread_files.rs`, once for each save of it, however many readers refuse it), and Settings >
   Data's "Live data files" block: how many files and folders are watched (or that the folder cannot be
   watched), what the last reload did, and "Reload data files now".
8. **The world opening** checks too (`world_load.rs`, `Trigger::WorldEntry`): an edit the watcher could
   not see is read then, and with nothing changed nothing is read.

Things already in the world look their row up by id each time, so a changed row shows at once. A
deleted row behaves as it does when a modded save loads into an unmodded game: the raw id, never a crash
(production code has no `unwrap` on a registry lookup; checked 2026-12-11). A value copied into a thing
when it was made (a creature's health at its spawn) keeps the copy until that thing is made again.

### Other ways a file is read again

- **Watchers of their own** for folders outside `data/`: the emoji pack (`assets/emoji/`,
  `src/gui/widgets/emoji/pack.rs:75`) and the brand logos (`assets/icons/brands/`,
  `src/gui/widgets/logo_tile.rs:72`). Each bumps a version number on any change, which drops the
  pictures drawn from the old files.
- **Read on first use, and on every use with the reuse switch off**: the audio manager's own copy of
  the sound catalogue, which it uses only to match a file to its loudness level and the person's
  level, and the loudness data (`AudioManager::read_data`, `crates/humanity-core/src/audio/mod.rs:228`).
  The catalogue that picks each sound's file, volume and bus is a different copy,
  `EngineState::sound_catalog`, loaded once at start (`src/engine/engine_boot.rs:291`,
  `SoundCatalog::load`) and never read again, reuse switch or not: the game's sounds
  (`src/engine/sfx.rs:62`, `:80`), the footsteps (`src/engine/frame_audio.rs:81-84`) and Settings'
  Play button (`frame_audio.rs:30`) all use it.
- **The shader**, polled once a second (below).

### The reuse switch

The Dev page's "Turn off all reuse" (or `HUMANITY_NO_REUSE=1`, `crates/humanity-core/src/reuse.rs`)
makes every in-memory reuse work its answer out again. The registries and their GUI copies are not a
reuse: they are the data as last loaded, read again on every save (above), so the switch does not touch
them; it does make the asset manager read `game.csv` on every call (`parse_kept`,
`src/assets/mod.rs:188`) and the audio manager read its loudness data (and its own catalogue copy)
on every sound; the boot-time catalogue that picks a sound's file, volume and bus is not re-read. When an edit seems not to take, turning
reuse off is the quick way to rule a kept copy in or out (CLAUDE.md, the no-caches rule).

### The PBR shader

The megashader that draws every lit surface is assembled from the numbered parts in
`assets/shaders/pbr/` (13 files today; [materials-and-pipelines.md](materials-and-pipelines.md)). At start
the renderer finds `assets/shaders/` beside the exe or up to six folders above it, or in the working
folder (`shader_loader::find_shaders_dir`, `src/renderer/shader_loader.rs:434`), and notes the newest
part's modification time (`src/renderer/mod.rs:1249`).

`Renderer::poll_shader_reload` (`src/renderer/mod.rs:2172`), called every frame from
`src/engine/frame_dev_ipc.rs:20` once the world's renderer exists, checks at most once a second
whether the newest modification time moved. It is a time poll, not a watcher, because `notify`
delivered no events at all through the rigs' NTFS junctions (the comment at `src/renderer/mod.rs:1226`).
When a part changed it:

1. reassembles the parts in name order (`assembled_pbr_source_from_dir`);
2. validates the source with naga (`validate_wgsl`: it parses, it has every entry point, and the
   permutation switches are declared and used), and the terrain-batch variant the same way;
3. on any failure logs `[HotReload] ... REJECTED (old pipelines kept)` and changes nothing;
4. otherwise compiles both modules and rebuilds every pipeline made from them in place
   (`pipeline.recreate_pipelines`), keeping the bind group layouts, so the running world is untouched,
   and logs how many pipelines it rebuilt and how long it took.

The boot itself compiles the copy built into the exe, unless `HUMANITY_SHADERS_FROM_DISK=1`
(`boot_pbr_source`, `shader_loader.rs:198`), which the rigs use because a rig boots, captures and
exits without ever seeing a part change. **Only the PBR parts reload.** The renderer's other shaders
are compiled into the exe with `include_str!` (21 `.wgsl` files outside `pbr/`, from 27 `include_str!`
sites under `src/renderer/`, five of them in tests: bloom, TAA, the sky view, the clouds' composite,
the shadows, skinning and so on) and change only with a rebuild.

**One PBR part is compiled twice, and only one copy reloads.** `pbr/85-room-gi.wgsl` (how a surface
reads the room light probes, and since 2026-12-22 what a shiny one sees of its room) is also the head of the room-probe update compute shader,
`UPDATE_SHADER` in `src/renderer/room_probes_gpu.rs:83-86`, built by `include_str!`. The shader poll
rebuilds only the megashader's pipelines, so saving that part changes how the megashader reads the
probes while the probe update pass keeps the copy built into the exe until a rebuild.

## 3. Data and modding: the table

"Live" means saving the file changes the running app, usually within a frame. "Start" means the
change shows at the next start.

| Data family | Reloads live | What happens, and the evidence |
|---|---|---|
| `data/keybinds.toml` and the person's `keybinds.toml` | yes | both read again; a refused file keeps the old keys and says which line (`hot_reload_gates.rs:84`, `src/config/keybinds_file.rs:186` `apply_changes`, then `reload` at `:154`) |
| `data/planets/*.ron` | yes | planet defs read again, surface meshes rebuilt (`hot_reload_gates.rs:31-36`, `net_route.rs:967`) |
| `data/plants_visual.ron` | yes | every procedural plant regenerated next frame (`hot_reload_gates.rs:41-43`) |
| `data/homes/<kind>.ron` (the design in effect), `data/ship/shared_places.ron` (the generated ship's shared places), the household's `data/machines/<file>.ron`, the ship machines it names and `data/machines/catalog.ron` | yes (2026-12-12; the catalog 2026-12-14) | the home rebuilt where the player stands about 300 ms after a save, offline, when the home was built from the data files (the Dev play mode, or no home of the character's own); a file that does not read, or a design that no longer fits its plot, is refused with its reason and the home stays as it was; waits while the build editor is open (`home_reload.rs`, [live-building.md](live-building.md)) |
| `data/gui/navigation.json` | yes | the top menu read again; a copy that does not read is refused and the menu keeps what it had (`hot_reload_gates.rs:77-79`, `src/gui/navigation.rs:655`) |
| `data/social/sites.json` | yes | the sites Social links recognise (`hot_reload_gates.rs:90-92`, `src/gui/pages/profile_links.rs:194`) |
| `data/characters/**` | yes | the character library read again next frame: bodies, role maps, clips, the graph (`hot_reload_gates.rs:96-98`, `src/engine/animation.rs:662`) |
| `data/game.csv`: `gravity_m_s2` and the nine walk, run and crouch speeds | yes | interior gravity and the walking pace set again (`hot_reload_gates.rs:103-110`, `src/engine/walk_pace.rs:47`) |
| `data/game.csv`: the other 14 rows | no reader | `hold_to_build_time`, `grid_snap_size`, `day_length_minutes`, `crop_growth_multiplier`, `enable_hot_reload` and the rest are read by no code (checked by name, 2026-12-11), so editing them does nothing at all |
| `assets/shaders/pbr/*.wgsl` | yes | reassembled, validated, pipelines rebuilt, once a second at most (`src/renderer/mod.rs:2172`); the room-probe update pass's copy of `85-room-gi.wgsl` does not reload (`room_probes_gpu.rs:83-86`) |
| `data/air/*.ron` | yes, but `levels.ron` at the next start | what is in the air and how it takes light (`hot_reload_gates.rs`, `src/engine/air.rs`) |
| `data/materials/surface_finishes.ron` | yes | how skin, cloth, clear coats and eyes take light (`hot_reload_gates.rs`, `src/renderer/surface_finishes.rs`) |
| `data/marks/*.ron` | yes, but `levels.ron` at the next start | the stains, prints and wear on surfaces (`hot_reload_gates.rs`, `src/engine/marks.rs`) |
| `data/lighting/held_lights.ron` | yes | the lights you can carry: how bright, how wide, how far and where they are held (`hot_reload_gates.rs`, `src/engine/held_light.rs`) |
| `data/lighting/bloom.ron` | yes | how much, how far and how bright the glow round bright lights is (`hot_reload_gates.rs`, `src/renderer/bloom.rs` `reread_bloom_look`) |
| any other `assets/shaders/*.wgsl` | no (rebuild) | compiled into the exe (`include_str!`, e.g. `src/renderer/bloom.rs`, `taa.rs:373`) |
| `assets/emoji/` | yes | its own watcher (`src/gui/widgets/emoji/pack.rs:75-95`) |
| `assets/icons/brands/` | yes | its own watcher (`src/gui/widgets/logo_tile.rs:72-90`) |
| `data/sounds.toml`: which file, volume and bus a sound plays | no | the engine's catalogue is read once at start (`engine_boot.rs:291`) and never again, reuse switch or not; restart after editing it |
| `data/audio/` loudness data (and the audio manager's own catalogue copy, used to match a file to its levels) | first use; every use with reuse off | `crates/humanity-core/src/audio/mod.rs:228` |
| the registries: `items.csv`, `recipes.csv`, `plants.csv`, `status_effects.csv`, `skills/*`, `equipment.csv`, `creatures.csv`, `abilities.csv`, `entities/*.ron`, `blueprints/basic.ron`, `weather/events.ron`, `ship/stores.ron`, `vehicles/kits.ron`, `containers/*`, `food/item_profiles.ron`, `food_system.ron`, `environment/*.ron`, `garden/nutrients.ron`, `manufacturing.ron`, `crafting/tools.ron`, `quests/*.ron` (every file the load reports reading; Settings > Data says how many) | yes (2026-12-11) | all read again about 300 ms after a save; a saved file that does not read is refused, named on screen with the reason, and the game keeps what it had (`registry_reload.rs`, section 2). A value copied into a thing when it was made keeps the copy |
| `data/i18n/*.json` (every word on screen) | no | the catalogue is a `OnceLock`, built once a run (`crates/humanity-core/src/i18n.rs:65`) |
| `data/gui/theme.ron` | yes (2026-12-23) | the look changes on the next frame; a file that does not read is refused in the log and the look stays (`src/gui/theme/file.rs`). The Theme page changes it live and writes the file, and its own save is not taken for an edit |
| `data/keymaps.ron` (the F1 key list) | no | read at start (`engine_boot.rs:118`) |
| `data/laws/laws.json` | no | a `OnceLock` (`src/gui/laws.rs:177`) |
| `data/particles.ron` | yes (2026-12-22) | every effect in the air changes when it is saved; a file that does not read is refused and named on screen, and an effect being changed on the effects row keeps those changes (`src/renderer/particle_defs.rs`) |
| `data/effects/`, `data/effects_when.ron`, `data/player_suns.ron` (2026-12-23), `data/looks.ron`, `data/gui/effect_levels.json` | yes (2026-12-22) | effects being played begin again as the file has them; a file that does not read leaves the last good one in use and the log says why |
| `data/dev/effects_row.ron` | yes (2026-12-22) | the effects row is laid out again (`src/engine/effects_row.rs`) |
| `data/updater/*.json` | no | read once a run (`src/updater/choices.rs:4`) |
| `data/gui/garment_textures.json` | no | "a change takes effect at the next start" (`src/gui/garment_textures.rs`, `LEVELS_PATH`) |
| the pack catalogues (`data/music/packs.ron`, `data/models/packs.ron`, `data/maps/packs.json`) | when their user next reads them | read from disk each time a reader needs them: the Settings sections, the music's build (`src/engine/music.rs:337`), the home's furniture (`src/engine/home_meshes.rs:1029`), the Maps page (`src/gui/pages/maps/planet_view/places.rs:114`); not watched ([downloadable-packs.md](downloadable-packs.md)) |

**For a modder:** the safe assumption is "restart", unless the file is in a "yes" row. Settings > Data's
"Live data files" says when a save was read or refused. To check a file not listed, search
`src/engine/hot_reload_gates.rs` for its name; if it is not there, its loader does not go through
`registry_reload::load` and has no watcher of its own, it is read at start.

### Adding a gate

A new live reload is a few lines in `hot_reload_gates.rs`, never in `src/lib.rs` (the file's own
comment): match the changed path, then call the one function that rebuilds what the file drives. The
pattern the newer gates follow (navigation, Social links, the key files): read the file whole, and if
it does not parse, keep what is in memory and say so in the log (and on screen where a person
edits it, by `world_dev.data_reload.unread.kept`, never a toast of its own). A new registry needs no gate: load it in `load_data_registries` through the shared rule
(`load_data_or_embedded` and friends) and it is live, because the load reports its file. A loader that
reads a file another way must call `embedded_data::note_read` (and `note_refused` when it skips one),
or its file is not watched. Person's state never goes in `load_data_registries`: seed it in
`seed_registry_state`, or a reload resets it.

## 4. Interfaces

- `HotReloadCoordinator::new(data_dir)`, `watch_file(path, report_as)`, `poll() -> Vec<String>`
  (`crates/humanity-core/src/hot_reload/mod.rs`).
- `hot_reload_gates::poll_and_apply(&mut EngineState)` once a frame; it calls
  `registry_reload::poll(state, &changes)` first.
- `registry_reload::load(data_dir) -> (GameData, LoadReport)`, `RegistryReload::{new, covers, note,
  due, changed, reload_into}`, `registry_reload::reload(state, Trigger) -> String` (the sentence),
  `registry_reload::mirror(store, gui)`; `registries::seed_registry_state`.
- `embedded_data::{reporting, LoadReport, note_read, note_read_folder, note_refused,
  settle_builtin_copies}`; `DataStore::absorb`; `HotReloadCoordinator::watching`.
- The dev verb `{"reload_data":"1"}` (`engine/verbs.rs`, both transports; first in the verb order),
  answered "Showcase: reload_data -> <sentence>"; the MCP tool `game_reload_data` returns that
  sentence ([docs/ai/mcp.md](../ai/mcp.md)).
- `GuiState.world_dev.data_reload` (`DataReloadState`: the button's request, the watched count, the last
  reload) and `GuiState.prefs.item_registry`.
- `AssetManager::invalidate(relative_path)`.
- The rebuild functions the gates call: `net_route::reload_planet_defs`, `home_meshes::rebuild_hull`,
  `home_meshes::rebuild_plant_meshes`, `navigation::reload`, `profile_links::reload`,
  `keybinds_file::apply_changes` and `follow_storage_choice`, `AnimationRuntime::request_reread`,
  `walk_pace::apply`.
- `Renderer::poll_shader_reload()`; `shader_loader::validate_wgsl`, `assembled_pbr_source_from_dir`,
  `pbr_parts_mtime`, `find_shaders_dir`.
- Environment: `HUMANITY_SHADERS_FROM_DISK=1` (boot from the on-disk parts),
  `HUMANITY_NO_REUSE=1` (every reuse off).
- Log lines to look for in `game.log`: `FileWatcher: watching <dir>`, `Hot-reload: <path>`,
  `Cache invalidated: game.csv`, `[HotReload] armed`, `[HotReload] megashader reassembled + N PSOs
  rebuilt`, `[HotReload] ... REJECTED (old pipelines kept)`, `Data reload: read again after <files>
  changed: N registries swapped in (X ms)`, `Data reload: refused, nothing swapped, ...`.

## 5. Rules that must stay true

- **A bad edit never breaks the running app.** Every gate keeps what it had when the file does not
  read (the registries, the key files, navigation, Social links, the hull's built-in fallback), and the
  shader keeps its old pipelines. Tests: `registry_reload_tests.rs` (a saved file is read again and
  swapped in; one that does not read is refused and the game keeps what it had; an unchanged stale file
  blocks nothing; the person's choices survive; a new quest file counts; a save settles first), `keybinds_file_tests.rs::a_broken_edit_is_refused_with_words_and_the_last_good_map_stays`,
  `navigation_tests.rs`, `shader_loader.rs` (`embedded_pbr_shader_parses_and_validates`,
  `validate_wgsl_rejects_broken_and_entryless_sources`,
  `validate_wgsl_refuses_a_megashader_missing_a_permutation_switch`).
- **The watcher reports a file outside the data folder by its name, and nothing else in its folder**
  (`watcher.rs::a_watched_file_outside_the_data_folder_is_reported_by_its_name`).
- **New gates go in `hot_reload_gates.rs`.** The size ratchet keeps frame work out of `src/lib.rs`
  (`tests/file_size_ratchet.rs`; the budgets are listed in
  [the engine's crate card](../crates/humanity-engine.md)).
- **The shader's hot path passes the same gate as a disk boot** (`validate_wgsl`), so a stale tree
  without the permutation switches is refused rather than silently compiling the cloud march into the
  terrain pass.
- **Reuse obeys the switch.** `parse_kept` and the audio data's re-read follow `reuse::enabled()`
  (`tests/reuse_switch_lint.rs`).
- **The registries' set is what the load read**, never a list written by hand
  (`embedded_data.rs` tests `a_load_reports_what_it_read_and_what_did_not_read`,
  `a_built_in_copy_is_a_refusal_and_scopes_nest`,
  `a_reports_built_in_copies_reach_the_runs_list_only_when_settled`); every registry loads by the shared
  rule (`registries.rs` `every_registry_here_loads_by_the_shared_rule`).
- **The load inserts data only.** Person's state is seeded apart (`seed_registry_state`), or a reload
  would reset it (`a_reload_keeps_the_persons_choices`).

## 6. Limits and known gaps

- **A value copied into a thing when it was made keeps the copy.** A creature's health, a spawned
  item's numbers: they follow an edit when the thing is made again. Each system that should follow an
  edit at once gets a re-read as it is found (section 7).
- **A save is noticed only where the watcher sees it.** Through an NTFS junction (the rigs' data folder)
  `notify` delivers no events; there the button, the dev verb and the world opening read the edit, and
  Settings > Data says the folder is not watched only when the watcher did not start at all.
- **`data/game.csv` promises more than it does.** Its header says "Runtime-tunable gameplay
  parameters. Changes detected by file watcher trigger hot-reload", and its `enable_hot_reload` row
  says "Enable F5 hot-reload for assets and configs". Only 10 of its 24 rows have a reader; there is no
  F5 reload.
- **A comment that claims a reload that does not exist:**
  `src/renderer/shader_loader.rs:3` ("Shaders live in `assets/shaders/*.wgsl` and are reloaded on
  change"; only the PBR parts are). `ShaderLoader::watch`, `poll_changes` and `recompile` have no
  caller: the real reload is the mtime poll in `src/renderer/mod.rs`.
- **The room-probe update pass keeps its boot copy of `85-room-gi.wgsl`.** The part is compiled a
  second time into `UPDATE_SHADER` (`src/renderer/room_probes_gpu.rs:83-86`), which the shader poll
  does not rebuild, so after saving it the megashader and the probe update can disagree about the
  probe layout until a rebuild (section 2).
- **Sound choices do not reload.** `data/sounds.toml`'s file, volume and bus for each sound are read
  into `EngineState::sound_catalog` once at start; only the audio manager's loudness lookup follows
  the reuse switch (section 2).
- **The words do not reload.** Editing `data/i18n/en.json` needs a restart, though `i18n.rs`'s `load`
  comment speaks of "a hot edit".
- **No reload on the website.**

## 7. What is next: every data file live (the plan, 2026-12-11)

The operator, 2026-12-11, asked how often data should reload and then: "Let's do that. We need to make
this process as good as possible. Hot reload also helps us develop and reduce token usage waste." So the
goal is every data file a person might edit live: save it in Notepad and the running game uses it
within a second, or says on screen which file, which line and why it was not used, and keeps what it
had. Not on a timer: the watcher already names every saved file, so a reload follows a save, and a
timer would only re-read unchanged files and leave a window of old values between save and check.
Built in rungs, one family working and checked before the next ("one working before many", CLAUDE.md).

### Rung 1: the registries (BUILT 2026-12-11; how it works is section 2, "The registries live")

Every file `load_data_registries` reads (items, recipes, plants, skills, status effects, creatures,
containers, quests, the ship's stores and the rest, section 3's registry row).

1. **Which files.** The loader reports the files it read: every path it asks
   `embedded_data::load_data_or_embedded` or `read_data_or_embedded` for, and each folder it reads
   whole (`quests/`), collected inside a scope (`embedded_data::reporting`). The engine keeps that set,
   so a file a future registry reads is live the day it is added, with no list to keep in step.
2. **Settle.** A save is often two or three events (truncate, write, rename). The reload waits until no
   file of the set has changed for 300 ms, then runs once.
3. **Build aside.** `load_data_registries` runs again into a fresh `DataStore`, inside the reporting
   scope, which also collects every file whose disk copy did not read in full: each point that falls
   back to the built-in copy (`note_builtin_copy`), each partial read of a file the exe has no copy of,
   and each mod quest file that does not parse.
4. **Decide.** When a file that changed did not read in full, nothing is swapped: the game keeps every
   registry it had, and a toast, Settings > Data and the log name the file and why. A file that did not
   read at start either and was not changed (an old data folder, BUG-163) gets the built-in copy as it
   did at start and blocks nothing.
5. **Swap.** Every data key the fresh store holds moves into the live store in one step. Each key's
   change stamp moves (`DataStore::stamp`), so whatever keeps rows derived from a registry rebuilds
   them. The player's own state that the loader used to seed (the cooking and preserving cards' next
   choice) is seeded once at start instead, so a reload never resets it.
6. **Copies follow.** Copies of registry data kept outside the store are taken again when the store's
   stamp moves, never "once while empty": the GUI's quality grades and tap list
   (`engine/frame_cards.rs`), the fleet's prices (`engine/fleet.rs`). The inventory card stops parsing
   `items.csv` itself from a copy read once (`gui/pages/inventory.rs`): `ItemDef` carries the category,
   material and description, and the card reads the item registry (one parser, KISS).
7. **Things already in the world.** Everything that holds an id looks its row up again by id, so a
   changed row shows at once. A deleted row behaves as it does when a modded save loads into an
   unmodded game: the raw id, never a crash (production code has no `unwrap` on a registry lookup;
   checked 2026-12-11). A value copied into a thing when it was made (an animal's health at its spawn)
   keeps the copy until that thing is made again; each system that copies a row at spawn and should
   follow an edit gets a re-read in a later rung, as it is found.
8. **By hand.** "Reload data files now" on Settings > Data, for a folder whose watcher sees nothing
   (the rigs' data folder is an NTFS junction, through which `notify` delivers no events; the shader
   poll's comment in `src/renderer/mod.rs`). It looks through the whole folder for files saved since the
   start or the last look (`HotReloadCoordinator::look`), so the files of the gates in
   `engine/hot_reload_gates.rs` are read again as well as the registries, and the answer names them (until
   2026-12-26 it said that nothing had changed). The dev verb `{"reload_data":"1"}` (both transports,
   `engine/verbs.rs`) runs it at once and answers what changed or why not, and the MCP tool
   `game_reload_data` returns that answer, so an agent edits a data file and confirms it took in the
   running game without a restart or a reboot.
9. **What it costs.** Measured before choosing: when the whole load costs more than a few
   milliseconds, the fresh store is built on a worker thread and swapped in when it arrives, so a save
   never stalls a frame.
10. **Who it reaches.** The player's own game. The relay keeps no registries (its shared building
    reads its own blueprint copy), so a person's edit changes their own game only; making that easy is
    the stated aim ("If someone wants to cheat or mod the game in any way we want to make it easy",
    operator, 2026-12-08).
11. **Held by** tests that edit a file in a temp data folder and reload: a good edit swaps and moves the
    stamps; a broken edit swaps nothing and names the line; an unchanged stale file does not block; the
    player's cooking choice survives; the GUI copies follow; every file the loader reads is in the
    reported set.

As built, two points changed from the plan above. Point 6: the GUI's copies are not taken again "when
the stamp moves" per frame but set by `registry_reload::mirror` in the same pass as the swap, which is
simpler and not a reuse at all. Point 9: measured at about 200 ms in a debug build (2026-12-12), so the
load runs on a worker thread and is swapped in when it arrives (section 2, step 4).

### Rung 2: the other files that need a restart today

One gate each, in the same style (read whole, refuse with words, keep what it had), in this order:
`data/sounds.toml` (the engine's sound catalogue, `engine_boot.rs:291`), `data/particles.ron` (done 2026-12-22),
`data/keymaps.ron`, `data/laws/laws.json`,
`data/gui/garment_textures.json`, then the words (`data/i18n/*.json`: the catalogue is a `OnceLock`
and `t()` hands out `&'static str`, so it needs its own design before it can be swapped). The game.csv
rows with no reader get readers or leave the file (section 6).

### Rung 3: home designs, machine layouts and the ship file (BUILT 2026-12-12)

A save to the home's design, the ship file or the household's machines rebuilds the home around the
player: read through readers that never move a file aside, put together on the plot it stands on,
refused with its words when it does not read or fit, and rebuilt with the build editor's own
`rebuild_homestead`. Offline and where the data files are the home; it waits while the build editor
is open. How it works, its watch mode for an AI session and what comes next: [live-building.md](live-building.md).

Suggestions (this writer's, not decided): an mtime poll as a safety net for folders the watcher cannot
see, spread one file a frame so it costs nothing measurable.

## 8. Where to look

- `crates/humanity-core/src/hot_reload/mod.rs`: `HotReloadCoordinator`.
- `crates/humanity-core/src/hot_reload/watcher.rs`: `FileWatcher`, `watch_file`, `poll_changes`.
- `crates/humanity-core/src/hot_reload/data_store.rs`: `DataStore` and its change stamps.
- `src/engine/hot_reload_gates.rs`: every live gate, in one function.
- `src/engine/registries.rs`: the registries' loader (`load_data_registries`) and the person's state beside them (`seed_registry_state`).
- `src/engine/registry_reload.rs` and `registry_reload_tests.rs`: the registries live: the one load, the set, settle, build aside, refuse or swap, the GUI's copies.
- `src/engine/home_reload.rs` and `home_reload_tests.rs`: the home live: its files, the non-destructive read, the refusal, the rebuild.
- `crates/humanity-core/src/embedded_data.rs`: `reporting` and `LoadReport`, what a load read and could not read.
- `src/gui/pages/settings/data_reload.rs`: Settings > Data's "Live data files" block and its Reload button.
- `src/assets/mod.rs`: `AssetManager`, `invalidate`, `game_setting_f64`.
- `src/renderer/mod.rs`: `poll_shader_reload`. `src/renderer/shader_loader.rs`: assembly and validation.
- `crates/humanity-core/src/reuse.rs`: the one reuse switch.
- Tests: `watcher.rs` (its own), `data_store.rs` (its own), `src/config/keybinds_file_tests.rs`,
  `src/gui/navigation_tests.rs`, `src/renderer/shader_loader.rs` (its own), `src/engine/registries.rs`
  (its own, the loader on the shipped data).
