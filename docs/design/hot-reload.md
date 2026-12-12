# Hot reload: what changes while the app runs, and what needs a restart

**Status (2026-12-11):** built, partly. One file watcher watches the data folder; a short, explicit
list of files is read again when saved (the "gates"). A few folders outside `data/` have watchers of
their own, and the PBR shader is rebuilt when one of its parts is saved. Most data files, the game's
registries included, are read at start and need a restart. There is no general "everything reloads"
mechanism, whatever older comments say (section 6).
**Code:** `crates/humanity-core/src/hot_reload/` (the watcher and its coordinator),
`src/engine/hot_reload_gates.rs` (what a change rebuilds), `src/assets/mod.rs` (the asset manager's
small cache), `src/renderer/mod.rs` `poll_shader_reload` and `src/renderer/shader_loader.rs` (the
shader). **Data:** every file under `data/`, and `assets/shaders/pbr/`, `assets/emoji/`,
`assets/icons/brands/`. **Related:** [input-and-key-bindings.md](input-and-key-bindings.md) (the key
files, the busiest gate), [config-and-data-folders.md](config-and-data-folders.md) (which data folder
is watched), [materials-and-pipelines.md](materials-and-pipelines.md) (the megashader's parts),
[infinite-of-x.md](infinite-of-x.md).
**Checked against the code 2026-12-11 (fact-checked):** `data/sounds.toml`'s file, volume and bus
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

### The game's registries are read at start

The registries the simulation reads every tick (items, recipes, plants, skills, status effects,
creatures, containers and more) are parsed into the `DataStore` by
`registries::load_data_registries` (`src/engine/registries.rs:29`). It runs at start
(`src/engine/engine_boot.rs:157`) and once more when the 3D world first loads
(`src/engine/world_load.rs:466`). `load_world` runs only while `world_loaded` is false
(`src/engine/frame_load_screens.rs:34`), and nothing sets it back, so in practice the registries are
read at most twice a run: at start, and at the first entry into the world. No gate reads them again
and nothing removes their `DataStore` entries on a change. An edit to `items.csv` made after the
first world entry waits for a restart.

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
makes every in-memory reuse work its answer out again. It does not reload the boot-time registries,
but it does make the asset manager read `game.csv` on every call (`parse_kept`,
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
reads the room light probes) is also the head of the room-probe update compute shader,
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
| `data/blueprints/hull_profile.ron` | yes | the hull regrown; an invalid edit falls back to the built-in profile (`hot_reload_gates.rs:65-73`) |
| `data/gui/navigation.json` | yes | the top menu read again; a copy that does not read is refused and the menu keeps what it had (`hot_reload_gates.rs:77-79`, `src/gui/navigation.rs:655`) |
| `data/social/sites.json` | yes | the sites Social links recognise (`hot_reload_gates.rs:90-92`, `src/gui/pages/profile_links.rs:194`) |
| `data/characters/**` | yes | the character library read again next frame: bodies, role maps, clips, the graph (`hot_reload_gates.rs:96-98`, `src/engine/animation.rs:662`) |
| `data/game.csv`: `gravity_m_s2` and the nine walk, run and crouch speeds | yes | interior gravity and the walking pace set again (`hot_reload_gates.rs:103-110`, `src/engine/walk_pace.rs:47`) |
| `data/game.csv`: the other 14 rows | no reader | `hold_to_build_time`, `grid_snap_size`, `day_length_minutes`, `crop_growth_multiplier`, `enable_hot_reload` and the rest are read by no code (checked by name, 2026-12-11), so editing them does nothing at all |
| `assets/shaders/pbr/*.wgsl` | yes | reassembled, validated, pipelines rebuilt, once a second at most (`src/renderer/mod.rs:2172`); the room-probe update pass's copy of `85-room-gi.wgsl` does not reload (`room_probes_gpu.rs:83-86`) |
| any other `assets/shaders/*.wgsl` | no (rebuild) | compiled into the exe (`include_str!`, e.g. `src/renderer/bloom.rs:136`, `taa.rs:373`) |
| `assets/emoji/` | yes | its own watcher (`src/gui/widgets/emoji/pack.rs:75-95`) |
| `assets/icons/brands/` | yes | its own watcher (`src/gui/widgets/logo_tile.rs:72-90`) |
| `data/sounds.toml`: which file, volume and bus a sound plays | no | the engine's catalogue is read once at start (`engine_boot.rs:291`) and never again, reuse switch or not; restart after editing it |
| `data/audio/` loudness data (and the audio manager's own catalogue copy, used to match a file to its levels) | first use; every use with reuse off | `crates/humanity-core/src/audio/mod.rs:228` |
| the registries: `items.csv`, `recipes.csv`, `plants.csv`, `status_effects.csv`, `skills/*`, `equipment.csv`, `creatures.csv`, `abilities.csv`, `entities/*.ron`, `blueprints/basic.ron`, `weather/events.ron`, `trade_goods.ron`, `vehicles/kits.ron`, `containers/*`, `food/item_profiles.ron`, `food_system.ron`, `environment/*.ron`, `garden/nutrients.ron`, `manufacturing.ron`, `crafting/tools.ron` | no | read at start and at the first world entry only (`registries.rs:29`, `engine_boot.rs:157`, `world_load.rs:466`) |
| `data/i18n/*.json` (every word on screen) | no | the catalogue is a `OnceLock`, built once a run (`crates/humanity-core/src/i18n.rs:65`) |
| `data/gui/theme.ron` | no, from a text editor | read at start (`engine_boot.rs:86`); Settings' theme editor changes it live and writes the file. Note `load_theme` and `Theme::save` look for `data/gui/theme.ron` under the working folder and the exe's folder, not the resolved data folder (`src/gui/theme.rs:722`, `:954`) |
| `data/keymaps.ron` (the F1 key list) | no | read at start (`engine_boot.rs:118`) |
| `data/laws/laws.json` | no | a `OnceLock` (`src/gui/laws.rs:177`) |
| `data/particles.ron` | no | read once at start (`engine_boot.rs:300`, `src/renderer/particles.rs:406`) |
| `data/updater/*.json` | no | read once a run (`src/updater/choices.rs:4`) |
| `data/gui/garment_textures.json` | no | "a change takes effect at the next start" (`src/gui/garment_textures.rs`, `LEVELS_PATH`) |
| the pack catalogues (`data/music/packs.ron`, `data/models/packs.ron`, `data/maps/packs.json`) | when their user next reads them | read from disk each time a reader needs them: the Settings sections, the music's build (`src/engine/music.rs:337`), the home's furniture (`src/engine/home_meshes.rs:1029`), the Maps page (`src/gui/pages/maps/planet_view/places.rs:114`); not watched ([downloadable-packs.md](downloadable-packs.md)) |

**For a modder:** the safe assumption is "restart", unless the file is in a "yes" row. To check a file
not listed, search `src/engine/hot_reload_gates.rs` for its name; if it is not there, and its loader
does not have a watcher of its own, it is read at start.

### Adding a gate

A new live reload is a few lines in `hot_reload_gates.rs`, never in `src/lib.rs` (the file's own
comment): match the changed path, then call the one function that rebuilds what the file drives. The
pattern the newer gates follow (navigation, Social links, the key files): read the file whole, and if
it does not parse, keep what is in memory and say so in the log (and on screen where a person
edits it). A registry in the `DataStore` would be reloaded by re-running its `put` from
`load_data_registries` and inserting the result under the same key, which also moves the key's change
stamp (`DataStore::stamp`) so readers that keep derived rows rebuild them.

## 4. Interfaces

- `HotReloadCoordinator::new(data_dir)`, `watch_file(path, report_as)`, `poll() -> Vec<String>`
  (`crates/humanity-core/src/hot_reload/mod.rs`).
- `hot_reload_gates::poll_and_apply(&mut EngineState)` once a frame.
- `AssetManager::invalidate(relative_path)`.
- The rebuild functions the gates call: `net_route::reload_planet_defs`, `home_meshes::rebuild_hull`,
  `home_meshes::rebuild_plant_meshes`, `navigation::reload`, `profile_links::reload`,
  `keybinds_file::apply_changes` and `follow_storage_choice`, `AnimationRuntime::request_reread`,
  `walk_pace::apply`.
- `Renderer::poll_shader_reload()`; `shader_loader::validate_wgsl`, `assembled_pbr_source_from_dir`,
  `pbr_parts_mtime`, `find_shaders_dir`.
- Environment: `HUMANITY_SHADERS_FROM_DISK=1` (boot from the on-disk parts),
  `HUMANITY_NO_REUSE=1` (every reuse off).
- Log lines to look for in `run.log`: `FileWatcher: watching <dir>`, `Hot-reload: <path>`,
  `Cache invalidated: game.csv`, `[HotReload] armed`, `[HotReload] megashader reassembled + N PSOs
  rebuilt`, `[HotReload] ... REJECTED (old pipelines kept)`.

## 5. Rules that must stay true

- **A bad edit never breaks the running app.** Every gate keeps what it had when the file does not
  read (the key files, navigation, Social links, the hull's built-in fallback), and the shader keeps
  its old pipelines. Tests: `keybinds_file_tests.rs::a_broken_edit_is_refused_with_words_and_the_last_good_map_stays`,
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

## 6. Limits and known gaps

- **The registries do not reload.** The module comment at
  `crates/humanity-core/src/hot_reload/mod.rs:5` says "systems reload on next access", and
  `watcher.rs:3-4` says "The game re-loads the data on the next access (lazy reload)". Neither holds for
  the `DataStore`: no code removes a registry's entry when its file changes, and
  `load_data_registries` runs only at start and at the first world entry (section 2). Verified
  2026-12-11. The comments should say what the gates do instead.
- **`data/game.csv` promises more than it does.** Its header says "Runtime-tunable gameplay
  parameters. Changes detected by file watcher trigger hot-reload", and its `enable_hot_reload` row
  says "Enable F5 hot-reload for assets and configs". Only 10 of its 24 rows have a reader; there is no
  F5 reload.
- **Comments that claim a reload that does not exist:** `src/renderer/particles.rs:4` ("Emitter types
  are loaded from `data/particles.ron` and are hot-reloadable"; it is read once at start), and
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
- **A world loaded once keeps its registries.** Going back to the menu and into the world again does
  not re-read them.
- **Home designs, machine layouts and the ship file** are read when a home is built and written by the
  construction editor; this document does not trace each of their read points. Treat them as "restart"
  for a hand edit.
- **No reload on the website.**

## 7. What is next

Written plans: none for a general reload. `docs/design/engine-architecture.md` section 3 describes an
`AssetWatcher` and `ChangeRouter` with per-extension reloads; that was the March 2026 target and was
not built in that form (the explicit gates are what exists). The shader's parts were split so one
saved part rebuilds the whole module ([materials-and-pipelines.md](materials-and-pipelines.md)), which is
built.

Suggestions (not decided):

- A registry gate: re-run `load_data_registries` when any of its files changes, so every registry
  reloads at once through the loader that already refuses a file it cannot read whole
  (`embedded_data::load_data_or_embedded`).
- Correct the comments listed in section 6 and the header of `data/game.csv`, or give its 14 unread
  rows readers.
- A gate for `data/keymaps.ron` and for the word catalogue.

## 8. Where to look

- `crates/humanity-core/src/hot_reload/mod.rs`: `HotReloadCoordinator`.
- `crates/humanity-core/src/hot_reload/watcher.rs`: `FileWatcher`, `watch_file`, `poll_changes`.
- `crates/humanity-core/src/hot_reload/data_store.rs`: `DataStore` and its change stamps.
- `src/engine/hot_reload_gates.rs`: every live gate, in one function.
- `src/engine/registries.rs`: the boot-time registries.
- `src/assets/mod.rs`: `AssetManager`, `invalidate`, `game_setting_f64`.
- `src/renderer/mod.rs`: `poll_shader_reload`. `src/renderer/shader_loader.rs`: assembly and validation.
- `crates/humanity-core/src/reuse.rs`: the one reuse switch.
- Tests: `watcher.rs` (its own), `data_store.rs` (its own), `src/config/keybinds_file_tests.rs`,
  `src/gui/navigation_tests.rs`, `src/renderer/shader_loader.rs` (its own), `src/engine/registries.rs`
  (its own, the loader on the shipped data).
