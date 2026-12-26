# The world save: what a home's save file holds, where it lives, how it is kept safe

**Status (2026-12-11):** built. A save knowing its kind (a "home") since v0.380; the backpack and
skills saved since v0.381 (homes increment 3); its start and household since 2026-10-12; the save
code compiled into the relay since
v0.1415.0 (2026-09-28) although the relay does not use it; snapshots and crash-safe writes since
v0.1442.0 (2026-10-03); one save per server and identity since 2026-10-12 (ship homes increment 6);
moved into `crates/humanity-systems` by the crate split (2026-11-02). Since then each field has been
added with the system it saves (dates in section 2.2). Not built: a saved position, a version
number in the file, signing, and saves held by a server (section 7). Dormant: three fields always
written with fixed values, and two functions only tests call (section 6).
**Code:** `crates/humanity-systems/src/persistence.rs` (the format, the files, snapshots),
`crates/humanity-systems/src/persistence/live_save.rs` (which save is live, the restore hold),
`src/save_load.rs` (what goes in and comes out, the time away), `src/engine/save_slot.rs` (which slot
is live), `src/gui/pages/settings.rs` (Settings > Data > Save snapshots). **Data:** none (the save is
the player's file, not game data). **Related:** [docs/ai/storage.md](../ai/storage.md) (the desktop's
data folder), [characters-and-servers.md](characters-and-servers.md),
[character-and-save-custody.md](character-and-save-custody.md),
[homes-as-profiles.md](homes-as-profiles.md), [offline-progression.md](offline-progression.md),
[farm-clock.md](farm-clock.md), [home-machines.md](home-machines.md) (section 2.10),
[crafting.md](crafting.md), [ship-stores.md](ship-stores.md),
[ship-homes-increment-6-plan.md](ship-homes-increment-6-plan.md), the How-to
[restore a save snapshot](../../data/how_to/humanityos/restore_save_snapshot.json).

## 1. What it is for

The **world save** is one file that holds a character's game: who they are (name, look, outfit), what
they carry, their skills, their body, their home and what they built, their garden, animals,
machines, vehicles and the world clock. It is written while they play and read when they come back,
so a restart, a crash or a power cut loses at most a couple of minutes.

Every save is a `WorldSave` (`persistence.rs:22`), written as readable, pretty-printed JSON. A person
can open it in a text editor. It is not encrypted and not signed, unlike the other private stores on
the desktop (organisations, the profile, the Stuff page), which are sealed files
([docs/ai/storage.md](../ai/storage.md)).

## 2. How it works

### 2.1 Where the files live

`saves_dir()` (`persistence.rs:553`) is the `saves` folder of the app's data folder: on Windows
`%APPDATA%\HumanityOS\saves`, beside the exe in portable mode (`storage::portable_saves_dir`), and in
the folder `HUMANITY_DATA_DIR` names when it is set (the dev sandboxes and a second profile;
`humanity_core::storage::os_root`). A headless run is given a scratch folder instead
(`EngineState::saves_dir`, `src/engine/state.rs:1223`), so it never reads a person's own saves.

```
HumanityOS/
  saves/offline_home.json                         your own home (SaveSlot::Offline)
  saves/servers/<16 hex>-<16 hex>.json            your home on one server, for one identity
  saves/servers/<name>.erased-<day>.json          a server save set aside after its account was erased
  backups/saves/<slot>/<slot>_YYYY-MM-DD_HH-MM-SS.mmmZ.json   the snapshots of each save
```

A **save slot** (`SaveSlot`, `persistence.rs:358`) is which file is live:

- **Offline**: your own home, `offline_home.json` (`OFFLINE_SAVE_FILE`).
- **Server**: your home and things on one server, kept on this computer. `slot_path` (`:382`) names
  the file from the first 16 hex digits of the BLAKE3 hash of the server's address and the first 16
  hex digits of your identity's public key, so a file list never names where you play. A server
  world starts you fresh from the start you choose there; only your name, look and outfit cross
  over (`src/engine/save_slot.rs`, the operator's rule of 2026-10-04).
- **Shown**: a copy of a home being looked around (2026-12-25, [home-showcase.md](home-showcase.md)). It has no file:
  `save_load::save_active_home` writes nothing while it is live, and your own world waits in memory and on disk.

Which slot is live comes from the pairing the character picker made (`live_save::slot_for`,
`live_save.rs:241`): a home pairing, no identity, no server, or an account erased on that server all
mean Offline. `engine::save_slot::follow` swaps the live save when the pairing changes, writing the
old one first (`write_active`). The live save is held in a thread-local `ActiveHome` (`live_save.rs:30`:
the slot, the path, the start, the household, the server and where the home stood aboard). When a
server confirms an account erased, its save is renamed aside, never deleted (`set_aside`, `:255`).

The character picker lists every save at the top of `saves/` by its `name` (`showroom.rs::load_homes`);
server saves sit one folder down so they never show as characters of their own.

### 2.2 What is saved

`save_load::save_home_at` (`src/save_load.rs:1033`) builds the save from the live world with
`extract_world_save` (`:239`) and the DataStore, then writes it. Grouped by what they are (the field
names are `WorldSave`'s):

| Group | Fields |
|---|---|
| The file | `name`, `timestamp` (the wall-clock second the world is current to, below), `kind` (`"offline"` or `"server"`), `start` and `household` (which home design and machine file, `data/homes/starts.ron`), `server`, `ship_place` (ship id, ship file hash and plot), `home_plot_box`, `progress_saved` |
| The character | `character_name`, `appearance`, `outfit`, `body` (health, vitals, running effects, a death, the day's intake; 2026-10-04), `wake_at` (which respawner), `urine_tank_person_days` |
| What they carry | `inventory` (id and count per slot), `inventory_state` (wear and grade per slot, 2026-09-26), `inventory_age` (food age, 2026-10-04), `harvest_basket`, `home_id`, `fleet_held`, `left_packs` |
| What they know | `skills` (level and XP per skill), `practice`, `quests` |
| The home | `home` (the character's own design and machines, when built outside the Dev mode), `placed_items` (home storage's contents), `constructions` (builds, with progress, doors and fires), `deployed_vehicles`, `machine_settings` (recipes, keep targets, switches, thermostats), `machine_levels` (battery charge, tank litres, vessel contents), `machine_day_energy`, `ship_supply`, `ship_meals` |
| Making things | `crafts` (batches in flight, from `active_crafts_export`: [crafting.md](crafting.md)), `machine_parts_kept` (the parts of a gram the machines hold until they make a whole one, 2026-12-22) |
| The garden and animals | `crops` with the parallel `crop_soil`, `crop_pollination` and `crop_picking`, `soil_memory`, `farm_owed` ([farm-clock.md](farm-clock.md)), `herd`, `herd_care`, `herd_lost` |
| The ship | `ship_air` (each ring's air and the day it stands at, 2026-12-22, [ship-life-support.md](ship-life-support.md) section 12) |
| Mining | `asteroids` (each one's kind, size and tonnes left), `drone`, `keep_mining` (the asteroid of the standing order), `mining_craft` (which craft flies, each one's charge and wear), `hauler_share` (the rock the home asked the ship's hauler for, and how far the next load has come), `yard_given_t` (the tonnes of metal the home gave the ship's yard) |
| The clock | `game_time` (game seconds) |

Required fields, which a file must have to load: `name`, `timestamp`, `game_time`,
`player_position`, `player_rotation`, `inventory`, `skills`, `constructions` and `weather_state`.
Every other field has a default and may be missing.

**A save that keeps only the character.** With "Start every session from the default home" on
(`fresh_world_each_launch`, Settings > Gameplay, off by default since 2026-10-04) your own home's save
records the character and leaves the progress already in the file alone (`identity_only_save`). A
server's save always keeps its progress (`save_active_home`, `:1008`).

### 2.3 When it is written

- Every 2 minutes of wall-clock time while the app runs (`periodic_save_due(120)`,
  `src/engine/frame_save_editor.rs:19`; the first call only arms the timer).
- On quit and on closing to the tray (`engine::quit::save_game`, `src/engine/quit.rs:42`).
- After the picker's Enter, when the character's name or look is set (`frame_save_editor.rs:509`).
- When the build editor keeps edits into the character's own home (`own_home::keep_edits_now`).
- When the live slot changes (`save_slot::write_active`) and when the home's plot aboard changes.
- **Never** while a restored snapshot waits to be loaded (section 2.5).

The save is stamped with the moment the world is current to, not simply the clock (`WorldHold`,
`save_load.rs:56`, BUG-253): until the person enters a world, and while the picker is open, the
world's systems run with no time passing, so a save written then is stamped earlier and the next load
counts the held time as time away.

### 2.4 Writing safely, and the snapshots

`save_world` (`persistence.rs:573`) serialises the save and hands the bytes to `write_save_bytes`
(`:968`):

1. **Keep a snapshot** of the file about to be replaced (`snapshot_save`), in
   `backups/saves/<slot>/`, named by its UTC moment (no colons, which Windows forbids). It is skipped
   when the newest snapshot taken at or before now is younger than 15 minutes
   (`SNAPSHOT_SPACING_SECS`, `:631`), or when the save is byte for byte the same as any copy already
   kept. Then the slot is pruned to the newest 10 (`SNAPSHOTS_KEPT`, `:617`). A snapshot that fails
   (disk full) is logged and the save goes ahead.
2. **Write crash-safely** with `humanity_core::atomic_write::write_atomic`: a temp file, flushed, then
   renamed over the save, so a crash mid-write leaves the previous save whole.

Ten copies at least 15 minutes apart reach back at least two and a quarter hours of play, and usually
across sessions, since a copy is only taken when a save is about to be overwritten. A clock set back
cannot switch the spacing off (the spacing is measured from the newest copy at or before now), and a
copy stamped older than every kept one protects itself in its own prune.

Server saves keep their snapshots with the others (`snapshots_root_for`, `:661`), and
`snapshot_slot_save` (`:677`) sends a server save's snapshot back to `saves/servers/`.

### 2.5 Restoring a snapshot

Settings > Data > Save snapshots (`draw_save_snapshots`, `src/gui/pages/settings.rs:3701`) lists each
slot's copies with their time, age and size, with Restore beside each (asking "Yes, restore" first),
"Snapshot now" (`live_save::snapshot_active_home_now`, a forced copy, refused when nothing changed)
and an Open button for the backups folder. The step-by-step guide is the How-to
[restore a save snapshot](../../data/how_to/humanityos/restore_save_snapshot.json).

`restore_snapshot` (`persistence.rs:988`) parses the snapshot first (a damaged copy is refused and
nothing changes), keeps a forced snapshot of the save it replaces (so a restore can be undone, the
copy being restored from protected from the prune), then writes the snapshot's bytes over the save.
When that save is the live one, `restore_snapshot_into_game` (`settings.rs:3862`) **holds every save**
(`hold_saves_for_restore`, so the old world in memory cannot write over the restore) and asks for a
reload by path (`reload_after_restore`); `save_load::take_pending_load` (`:1138`) takes it, and
applying any save releases the hold (`release_restore_hold`).

### 2.6 Loading: what is put back, and what is rebuilt

`apply_save_to_world` (`src/save_load.rs:558`) puts a save on the world. Only kinds `"offline"` and
`"server"` apply (`applies_to_the_world`, `:820`), and only the character applies when the save has no
progress or when your own home loads with "Start every session from the default home" on
(`applies_progress`, `:828`). The save is **authoritative**: the backpack, vehicles, crops, soil
memory, builds, the drone and (when recorded) the asteroids are cleared and rebuilt from the file, so
loading one save over another never leaks anything across. Machines go back to their spawn level first
and then take the saved levels by instance id. In-flight
crafts from the world it replaced are dropped (`abort_active_crafts`).

**Rebuilt from the data files, not saved:** the ship and the home's structure (from the start's
design, or the character's own `home`), the home's machines (from the household's machine file, with
the saved settings and levels put back on them), the animals (respawned from
`data/entities/livestock.ron`, then given their saved timers and care; the dead stay dead), and every
registry (recipes, items). **Not saved at all:** the player's position (a load stands you at
the home's front door, because a position means nothing without the frame and plot it was taken in,
`save_load.rs:18-21`), the weather, the passive-income timer, the settings (config.json) and the
identity (identity.json). Pieces a server keeps (`SharedPiece`) are never in a save.

### 2.7 The time away

`resume_home` (`save_load.rs:1529`) brings the world from the save's moment to now. The game clock
resumes where the save left it, never jumped (`catch_up_world`, `:1367`), so nothing advances offline
by accident. With **Offline progression** on (`offline_progression`, default on, `src/config.rs:797`)
the time away is `(now - timestamp) x the time speed`, and these opt in: crops age, scaffolds go up,
fires burn down, craft batches count down (`restored_crafts`, `:1435`), soil pH reactions continue, the
drone flies its order, animals regrow their yield, and the automated machines run through it
([crafting.md](crafting.md) section 2.6). The body, the urine tank, a pack left where the player fell,
pests and picking windows deliberately do not move. A notice says what happened while away when it was
a minute or more (`away_notice`, `:1449`). The whole model is [offline-progression.md](offline-progression.md).

## 3. Data and modding

There is no data file for the format: it is `WorldSave` and serde. A save is plain JSON, so editing it
in a text editor works (while the game is closed: the game writes over it every two minutes). A field
that is missing takes its default; a field the game does not know is ignored; a file that does not
parse is refused with a log line, and a damaged snapshot cannot be restored.

**Versioning.** A save carries no version number. The format changes outright, by the project's rule
before v1.0 (CLAUDE.md, "No backwards-compatibility debt before launch"): a new field arrives with a
serde default so the file loads; a field that changes meaning is replaced and the old one is ignored,
never converted. Examples from the code: `player_health` gave way to `body` (`persistence.rs:256-257`),
`heater_draw_w` to `machine_day_energy` (`:217-218`), `design` to `start` (`:65`), and since BUG-433 a
machine's recipe lives in `machine_settings`, not `machine_levels` (`:203`). **None of CLAUDE.md's
documented active migrations is world-save code:** the vault's PBKDF2 move and the identity's move
into identity.json are other files, and the version-tagged blueprint schemas concern blueprint files
(the save stores a build's `blueprint_id`; no load path checks a blueprint version). The
`migration-guard` agent (`.claude/agents/migration-guard.md`) reviews changes to persisted formats,
saves included.

## 4. Interfaces

- **Functions:** `persistence::save_world`, `load_world`, `slot_path`, `saves_dir`, `backups_dir`,
  `snapshot_save`, `restore_snapshot`, `list_snapshot_slots`; `live_save::active_home`,
  `set_active_home`, `active_home_path`, `hold_saves_for_restore`, `release_restore_hold`;
  `save_load::save_active_home`, `extract_world_save`, `apply_save_to_world`, `resume_home`,
  `take_pending_load`, `apply_onto_running_world`.
- **DataStore slots read when saving:** `active_crafts_export`, the mining order and unit, the machine
  settings, the ship supply ledger, the mess hall's meter, the pending herd and care, the farm's owed
  record, the game clock.
- **Settings:** `offline_progression` and `fresh_world_each_launch` (`src/config.rs:797-805`), `time_speed`.
- **In-app control:** Settings > Data (the saves and backups folders with Open buttons, Save snapshots).
- **The relay** compiles this module (`crates/humanity-systems/src/lib.rs:28-32`) but keeps its own
  shared world elsewhere: two SQLite tables, `game_world_snapshots` (the whole server world as one JSON
  blob) and `player_progress` (quest, XP, reputation per public key), in
  `src/relay/storage/game_persistence.rs`.

## 5. Rules that must stay true

- **A crash never tears a save:** `a_crash_between_write_and_rename_leaves_the_previous_save`.
- **A restore can be undone, and stepping back through copies keeps them:**
  `restoring_a_snapshot_puts_its_bytes_back_and_keeps_what_it_replaced`,
  `stepping_back_through_restores_keeps_the_history`, `restoring_the_oldest_of_a_full_slot_keeps_it`.
- **The history is not rolled out by habit:** `rotation_keeps_exactly_n_and_the_newest`,
  `automatic_snapshots_wait_out_the_spacing`, `repeated_snapshot_now_clicks_keep_the_history`,
  `a_clock_set_back_does_not_switch_the_spacing_off`,
  `with_every_snapshot_in_the_future_a_new_one_is_still_kept`.
- **One file per server and identity, never naming the server:**
  `server_saves_are_one_file_per_server_and_identity`.
- **Nothing is saved over a waiting restore,** and loading releases the hold:
  `save_load::tests::a_restored_home_holds_saves_until_it_is_loaded`.
- **A save round-trips** (`round_trip_save_load`), and a save missing the newer fields still loads
  (`new_offline_has_defaults`, `legacy_save_without_kind_design_defaults`,
  `a_save_from_before_this_increment_loads_as_a_homestead_with_no_place`).
- **Tests never touch a real save.** Every test writes in a scratch folder; a test build's
  `os_root` is a stand-in folder (BUG-443).

Run them with `just test-lib persistence` and `just test-lib save_load`.

## 6. Limits and known gaps

- **No position.** A load always stands you at the front door (section 2.6).
- **Three dead fields.** `player_position`, `player_rotation` and `weather_state` are required, written
  with fixed values (`new_offline`, `persistence.rs:438-446`) and never read.
- **A stale comment.** `persistence.rs:115-117` calls `constructions` "dormant schema (never written or
  read)"; the save has written and read it since 2026-09-25.
- **Unused functions.** `list_saves` and `auto_save` (`persistence.rs:1020`, `:1049`) have no caller
  outside tests; the picker reads the folder itself.
- **A third kind.** `kind` may be `"real"`, "the real-life side", which `apply_save_to_world` skips;
  nothing writes it outside tests, and the Real/Sim toggle it came from was removed.
- **Settled trades are per save, not per identity** (`save_load.rs:451`, known gap of 2026-10-02): a
  completed trade can replay into another home of the same identity whose save does not list it.
- **A server save lives on the computer that played it,** so two computers give one person two
  characters on a server until the server holds inventories (ship homes increment 8).
- **The autosave writes on the frame.** Moving its disk flush to a writer thread is listed in
  PRIORITIES TIER 0 (the stutter work), with its own review because every reader and writer of the
  file waits on it.
- **`docs/reference/sqlite_save_backend.md` (deleted 2026-12-19) did not describe what
  exists:** there is no SQLite world save on the desktop, no events table and no `save_db`, `load_db`
  or `events` command. The only SQLite game store is the relay's, above.

## 7. What is next

Written plans:

- **Saves a server keeps for a closed realm**, and characters listed from the server
  ([characters-and-servers.md](characters-and-servers.md), [character-and-save-custody.md](character-and-save-custody.md)).
- **Server-held inventories** (ship homes increment 8), which end the two-computers gap and real escrow
  for trades.
- **The autosave's disk flush on a writer thread** (PRIORITIES TIER 0).

Suggestions (mine, not planned anywhere): remove the three dead fields, `list_saves`, `auto_save` and
the `"real"` kind (KISS), and correct the `constructions` comment. (The old SQLite plan, `docs/reference/sqlite_save_backend.md` (deleted),
is gone; see the end of this doc.)

## 8. Where to look

- `crates/humanity-systems/src/persistence.rs`: `WorldSave` (`:22`), `SavedHome` (`:284`), `BodySave`
  (`:298`), `SaveSlot` and `slot_path` (`:358`, `:382`), `ConstructionSave` (`:499`), `saves_dir`
  (`:553`), `save_world` (`:573`), the snapshot code (`:587-1002`), `load_world` (`:1005`), its tests.
- `crates/humanity-systems/src/persistence/live_save.rs`: the live save, the restore hold, slots,
  setting an erased account's save aside.
- `src/save_load.rs`: `extract_world_save`, `apply_save_to_world`, `save_home_at`, `catch_up_world`,
  `resume_home`; its tests and `save_load_body_tests.rs`, `save_load_farm_tests.rs`,
  `save_load_slot_tests.rs`.
- `src/engine/save_slot.rs` (and `save_slot_tests.rs`, `save_slot_home_tests.rs`): which save is live.
- `src/engine/frame_save_editor.rs`, `src/engine/quit.rs`: when it is written.
- `src/gui/pages/settings.rs`: Settings > Data, Save snapshots.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 10a6f884b:docs/reference/sqlite_save_backend.md`.

- `reference/sqlite_save_backend.md` (at 10a6f884b): the first persistence plan, a desktop SQLite store with an events table and `save_db` / `load_db` commands; never built.
