# Config and data folders: where the desktop app keeps things

**Status (2026-12-11):** built. Storage modes since v0.707 (the first-boot chooser); the identity in
its own file since 2026-12-01 (BUG-445); the data folder brought up to date after an update while
keeping edits since 2026-10-12 (BUG-163 part 2); file-level data updates from the desktop updater
since 2026-11-29 (BUG-430); the switch between portable and per-user storage in Settings since
2026-12-09 (BUG-480, BUG-489).
**Code:** `crates/humanity-core/src/storage.rs` (modes, the OS folder, the person's files, the
switch), `crates/humanity-core/src/storage/refresh.rs` (the data folder after an update),
`crates/humanity-core/src/embedded_data.rs` (the copies built into the exe), `src/lib.rs`
`find_data_dir` (which data folder is read), `src/config.rs` `AppConfig::config_path`,
`src/config/identity_file.rs`, `src/log_files.rs`, `crates/humanity-systems/src/persistence.rs`
(saves). **Data:** `data/` (the game's data, editable), the person's folder (below). **Related:**
[data-folder-updates.md](data-folder-updates.md) (what an update does to an edited data folder, in
full), [../ai/storage.md](../ai/storage.md) (the relay's database, and every file in the person's
folder), [synced-folders.md](synced-folders.md), [hot-reload.md](hot-reload.md),
[mods.md](mods.md), [updater.md](updater.md).

## 1. What it is for

The desktop app keeps two different kinds of thing, and keeps them apart:

- **The game's data**: the `data/` folder (items, recipes, planets, keys, words: 85 files and 104
  folders at its top level on 2026-12-11, mostly CSV, RON, TOML and JSON) and the `assets/` folder beside it (models, textures,
  sounds, shaders). This is what a modder edits. It ships with the app.
- **The person's own files**: their settings (`config.json`), their identity (`identity.json`), their
  key changes (`keybinds.toml`), saves, logs, direct messages and the private stores. These are never
  part of a download and never overwritten by an update.

Where each lives depends on a choice the person makes once (or on how the folder was laid out), so a
USB-drive copy can carry everything in one folder while a normal install keeps the person's files in
their user profile.

## 2. How it works

### The four storage modes

`storage::mode()` (`crates/humanity-core/src/storage.rs:220`) detects one of four states once a run
(`detect`, `storage.rs:199`), checked in this order:

| Mode | How it is recognised | Game data | The person's files |
|---|---|---|---|
| **Portable** | a `portable.txt` file beside the exe | `data/` beside the exe | beside the exe: `config.json`, `saves/`, `logs/`, `ai/`, `program/` |
| **LegacyBesideExe** | a `data/` folder beside the exe, no marker | `data/` beside the exe | the OS folder |
| **Installed** | the OS folder holds `config.json`, `data/` or `saves/` | the OS folder's `data/` | the OS folder |
| **Undecided** | none of the above | nothing written yet | nothing written yet |

**Undecided** shows one box to tick at the foot of the first window, "Keep my files beside the app, for a
USB stick" (`src/gui/pages/title_begin.rs`, 2027-01-01; a window of its own before that). Leaving the
window by Join, by bringing an account back or to look round decides (`keep_files`): without the tick
`choose_installed`, with it `choose_portable`, which writes the marker.
Nothing is written before that. A phone app and a test build are always Installed.

Note the order: the platform download (`HumanityOS-<platform>.zip`) puts `data/` beside the exe
(`.github/workflows/build-desktop.yml`, "Bundle binary with data"; `scripts/lib/release-files.js`
`ROOTS`), so an unzipped download with no `portable.txt` is detected as **LegacyBesideExe**: the game
data is read beside the exe and the person's files go to the OS folder. The chooser appears only when
the exe has no `data/` beside it and the OS folder holds nothing.

### The OS folder

`storage::os_root()` (`storage.rs:160`), in order:

1. a test build: the test program's own stand-in folder in the temp folder (`test_stand_in_root`,
   BUG-443: no test may touch the person's real files);
2. `HUMANITY_DATA_DIR`, when set: a second profile on one computer, and every dev launcher's sandbox;
3. per platform: Windows `%APPDATA%\HumanityOS`; macOS `~/Library/Application Support/HumanityOS`;
   Linux `$XDG_DATA_HOME/HumanityOS`, else `~/.local/share/HumanityOS`; Android the same under the
   app's private `HOME`.

### Where each of the person's files is

| What | Where | Code |
|---|---|---|
| `config.json` (settings only) | `HUMANITY_DATA_DIR`, else the test stand-in, else beside the exe when Portable, else Windows `%APPDATA%\HumanityOS\config.json`, other systems `~/.config/HumanityOS/config.json` | `AppConfig::config_path`, `per_user_config_path` (`src/config.rs:1455`) |
| `identity.json` and its kept copies | beside `config.json` | `src/config/identity_file.rs` |
| `keybinds.toml` and `keybinds.kept-<n>.toml` | beside `config.json` | `src/config/keybinds_file.rs:45` |
| the other files beside `config.json` | `protected_setup.json`, `media_from_here.json`, `file_picker.json`, `config.identity-kept.json`, `crash-report.json` (why the game stopped, until it is sent or deleted) | `storage::PERSON_FILES` (`storage.rs:550`) |
| folders beside `config.json` | `profile/`, `orgs/`, `tasks/`, `relay/` (the desktop's own relay), `music/`, `stuff/` (what you own, sealed), `calendar/` (my own events, sealed), `notes/` (your notes, sealed), `synced/` (synced folders' state and kept copies), `books/` (your server's books before you publish them, sealed) | `storage::PERSON_DIRS` (`storage.rs:569`) |
| `saves/` | beside the exe when Portable, else the OS folder | `persistence::saves_dir` (`crates/humanity-systems/src/persistence.rs:553`) |
| `backups/saves/` | beside `saves/` | `persistence::backups_dir` |
| `logs/` (`game.log`, `game.prev.log`, `game-crash.log`) | beside the exe when Portable, else `%APPDATA%\HumanityOS\logs`, else `~/.local/share/HumanityOS/logs` | `log_files::log_dir` (`src/log_files.rs:32`) |
| `ai/` (the AI engine and models the person chose) | beside the exe when Portable, else the OS folder | `src/ai/paths.rs` `ai_root` |
| `program/` (Windows: the versions of HumanityOS's big part, and which one runs; [updater.md](updater.md)) | beside the exe when Portable, else the OS folder | `humanity_first::place::parts_folder` |
| `updates/`, `kept-edits/` | beside the data folder | `updater::updates_folder_for`, `data_sync::KEPT_EDITS_DIR` |

What every file in the person's folder holds, and how the private stores are sealed, is written up in
[../ai/storage.md](../ai/storage.md), section "The desktop's data folder". The identity file is
written only by an identity action, never by a settings save; a replaced identity is kept as
`identity.kept-<n>.json` (`src/config/identity_file.rs`, the module comment).

### Which data folder is read

`find_data_dir` (`src/lib.rs:193`) gathers candidates in order: `data/` beside the exe; the mode's
writable data folder (`storage::writable_data_dir`: beside the exe when Portable or LegacyBesideExe,
the OS folder's `data/` when Installed); `data/` in each of up to six folders above the exe; `data/`
in the working folder. It prefers a source tree's own `data/` (one with `world/solar_system.ron`
whose parent holds `Cargo.toml`), so a build run from a checkout always reads the live files; then any
data folder with `world/solar_system.ron`; then the first candidate. The answer is published once as
`storage::DATA_DIR` (`src/engine/engine_boot.rs:50`) and read through `storage::data_dir()` by about
fifty files. The `assets/` folder is the one beside it (`storage::assets_dir`).

### The folder the app works in

About 280 files open `data/...` relative to the working folder, which is whatever folder started the
program: the exe's for a double-click, Windows' system folder for the start at sign-in. So the base
service and the game take **the data folder's parent** as their working folder as soon as they run,
before anything reads a file (`src/start_folder.rs` `settle`, called first thing in `src/program.rs`; BUG-725,
2026-12-23), as the phone's app does (`src/android.rs` `use_app_folder`). Each log says where the program
was started and where it works. Three cases stay where they are: a start in a folder whose `data` is
that same data folder, a link to it included (every rig, whose requests and pictures go in its own
folder); a new computer with no data folder yet, which settles once the first-boot choice has made one;
and the server (`--headless`), the simulation runs and the command-line tools, which keep the folder they
were started in. Checked by `just verify-start-folder`, which starts the real exe in an empty folder and with its data in the
OS folder.

### The copies built into the exe

Every data file the code cannot run without is also compiled into the exe
(`crates/humanity-core/src/embedded_data.rs`; the list is `EMBEDDED_KEYS`). Loaders read the data
folder first and fall back to the built-in copy (`embedded_data::load_data_or_embedded`): a file that
is missing, or that this version cannot read in full, is served from the exe, with one log line
naming the file and why (BUG-163 part 1). Settings > Data lists every file the run did not use from
the folder. Files with no built-in copy (models, textures, big generated data) are only on disk.

### The first run, and every start after it

On its first run the mode's writable data folder does not exist, so
`storage::extract_data_if_needed` (`storage.rs:308`) writes every built-in file there
(`extract_embedded_to`) and records what it wrote in `data/.shipped.json`. On every later start it runs
`refresh::refresh_on_start` instead (below). Neither ever touches a source tree's `data/` or a folder
reached through a link (every rig's data folder is a junction to the checkout's own).

### Switching storage later

Settings > Data > Storage switches between portable and per-user storage
(`src/gui/pages/settings/storage_switch.rs`): `storage::migrate_to_portable` and
`migrate_to_per_user` (`storage.rs:673`, `:716`) copy the person's files (`PERSON_FILES`,
`PERSON_FILE_PREFIXES`, `PERSON_DIRS`) and the folders `data`, `saves`, `logs`, `backups`, `cache`,
`ai`, `program` (`MIGRATE_DIRS`; from LegacyBesideExe, all but `data`, which is already beside the exe) on a
worker thread: copy first, commit last (the marker written or removed), delete never. A file already
at the destination is renamed `<name>-backup` first, and going back to per-user renames the exe-side
`data/` aside rather than deleting it. The app restarts into the new place.

### The caches rule

Nothing is kept across runs as an optimisation during development (CLAUDE.md, the no-caches rule):
no shader caches, no baked asset caches written to disk. Downloaded packs and models are data the
person chose, not caches ([downloadable-packs.md](downloadable-packs.md)). In memory, reuse across
frames obeys the one "turn off all reuse" switch ([hot-reload.md](hot-reload.md)).

## 3. Data and modding: do my edits survive an update?

The full design and its as-built notes are [data-folder-updates.md](data-folder-updates.md). In short,
there are two mechanisms, and they treat an edit differently:

1. **Files built into the exe** (the ones in `EMBEDDED_KEYS`: the registries, the keys, the words, the
   homes and machine layouts). At each start whose exe ships different data from the stamp
   (`refresh.rs`), every such file is judged: one that still holds what the game last wrote is
   replaced with this version's copy; one that is missing is written; **one the person or a mod edited
   is kept as it is**, and Settings > Data lists it with "Use the game's copy" (which renames the
   person's file to `<name>.yours-<version>` and never deletes it). If this version cannot read the
   kept file in full, the built-in copy is used for that run and the log says why.
2. **Every other file the release carries** (models, textures, sounds, map packs, large data). The
   desktop updater compares the release's signed data manifest with what the folder holds
   (`src/updater/desktop.rs::plan`): a file the person edited that the release does not change is
   left alone; **one the release does change gets the new version, and the person's copy is kept** in
   `kept-edits/v<version>/` beside the data folder, and the update line says so once. Files arrive in
   `updates/data-<version>/` and move in at the next start ([updater.md](updater.md)).

So an edit is never lost, but only an edit to a file built into the exe stays in use across an update
by default. For a modder: keep a copy of your changed files; after an update, check Settings > Data
and the `kept-edits/` folder.

A data folder that is a source tree's, or reached through a link, is never refreshed or synced: a
developer's checkout is never rewritten by the game (BUG-151).

## 4. Interfaces

- `storage::mode()`, `choose_installed()`, `choose_portable()`, `choices_made()`, `os_root()`,
  `data_dir()`, `assets_dir()`, `writable_data_dir()`, `exe_dir()`, `data_dir_override()`,
  `extract_data_if_needed()`, `migrate_to_portable()`, `migrate_to_per_user()`.
- `AppConfig::config_path()`, `per_user_config_path()`, `load()`, `save()`, `save_soon()`.
- `persistence::saves_dir()`, `backups_dir()`; `log_files::log_dir()`; `ai::paths::ai_root()`.
- `embedded_data::load_data_or_embedded`, `load_text_or_embedded`, `note_builtin_copy`,
  `EMBEDDED_KEYS`.
- Environment: `HUMANITY_DATA_DIR` (moves the whole person's folder), `HUMANITY_NO_REUSE`.
- In the app: the title screen's chooser; Settings > Data (Storage, the data folder's state, kept
  files, save snapshots, Map packs); the Files page's "HumanityOS folder" place
  (`src/gui/pages/files/app_folder.rs`) to look through and edit the app's text files.

## 5. Rules that must stay true

- **Tests never touch the person's real files.** In a test build `os_root` and `config_path` answer
  the stand-in folder (`config/stand_in_tests.rs`; BUG-443, after lib tests saved over the operator's
  `config.json` on 2026-12-01).
- **Nothing is written while Undecided** (`writable_data_dir` is None).
- **A storage switch carries every person's file** (`config/person_files_tests.rs` holds
  `PERSON_FILES` to the stores' own paths; `storage::tests::a_switch_carries_the_identity_and_every_file_of_the_persons_beside_config`).
- **A settings save cannot write the identity** (the identity fields are `skip_serializing`;
  `identity_file_tests.rs`).
- **Every start reads the same files**, whoever made it and from whatever folder
  (`src/start_folder/tests.rs`; `just verify-start-folder`).
- **A saved choice is only ever changed by the person.** A level its list does not hold draws as the default and
  is kept (`src/config.rs` `kept_level`; `a_choice_outlives_a_list_that_did_not_read`).
- **An edit is never overwritten without a copy**, by the refresh or by the updater
  (`storage/refresh_tests.rs`, `src/updater/data_sync_tests.rs`, `desktop_tests.rs`).
- **A source tree or a linked folder is left alone byte for byte**
  (`refresh_tests.rs::a_source_tree_and_a_linked_folder_are_left_alone_byte_for_byte`).

## 6. Limits and known gaps

- **`config.json` and the OS folder disagree off Windows.** On Linux and macOS `config.json` goes to
  `~/.config/HumanityOS/` (`src/config.rs:1514`), while saves, the data folder and the stores under
  `os_root` go to `~/.local/share/HumanityOS/` or `~/Library/Application Support/HumanityOS/`. So
  `detect` (which looks for `config.json` in `os_root`) does not see it there, and the person's
  files are split across two folders. On Windows both are `%APPDATA%\HumanityOS`.
- **Logs do not follow `HUMANITY_DATA_DIR`**, and on macOS they go to `~/.local/share/HumanityOS/logs`
  rather than Application Support (`log_files::log_dir` reads `APPDATA`, then `HOME`).
- **The mode names are older than the download's layout.** `LegacyBesideExe` is described in the code
  as the state of pre-v0.706 installs, but it is also what every unzipped download is today (section 2).
- **`find_data_dir` is a heuristic** (the `world/solar_system.ron` test, the six-folder walk); a stray
  `data/` folder in the working folder can be picked.
- **Settings in `config.json` are read at start.** Editing it in a text editor while the app runs is
  overwritten by the app's next save.

## 7. What is next

Written plans:

- **Synced folders** keep chosen folders the same on all of a person's devices; rung 1 was built
  2026-12-10 ([synced-folders.md](synced-folders.md)).
- **The mod overlay** would let a modder's edits live in `data/mods/<id>/` over untouched base files,
  so every base file could always be refreshed ([data-folder-updates.md](data-folder-updates.md),
  option C; [mods.md](mods.md)). Not built.

Suggestions (not decided):

- Put `config.json` under `os_root` on every platform, so one folder holds everything and `detect` sees
  it.
- Make `log_dir` go through `storage` like the other stores (the theme does since 2026-12-23).
- Rename `LegacyBesideExe` to say what it is now (the download's own layout), per the naming rule.

## 8. Where to look

- `crates/humanity-core/src/storage.rs`: modes, `os_root`, `PERSON_FILES`, the switch.
- `crates/humanity-core/src/storage/refresh.rs`: the stamp and the refresh after an update.
- `crates/humanity-core/src/embedded_data.rs`: the built-in copies and their loader.
- `src/lib.rs` `find_data_dir`; `src/engine/engine_boot.rs` (where the data folder is published).
- `src/config.rs` `config_path`; `src/config/identity_file.rs`, `identity_kept.rs`, `keybinds_file.rs`.
- `src/log_files.rs`; `crates/humanity-systems/src/persistence.rs` (`saves_dir`, `backups_dir`).
- `src/gui/pages/title.rs` (the chooser), `src/gui/pages/settings/storage_switch.rs`,
  `src/gui/pages/settings/data_folder.rs` (Settings > Data's data folder block).
- Tests: `crates/humanity-core/src/storage/refresh_tests.rs`, `storage.rs` (its own),
  `src/config/stand_in_tests.rs`, `person_files_tests.rs`, `identity_file_tests.rs`.
