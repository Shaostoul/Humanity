# Mods: what works for modders today, and the unwired mod loader

**Status (2026-12-11):** modding by **editing the data folder in place** works and is supported:
loaders read the folder first, edits survive updates (with the limits in section 3), and several
files reload while the app runs. A **mod package framework** (`ModLoader`, mod folders with a
`mod.json`) was written on 2026-03-23 (v0.40.0, c68bc0396) and has **never been wired**: no code calls
it (checked 2026-12-11 by searching `src/` and `crates/` for `ModLoader`, `scan_mods`, `resolve_path`
and `ModManifest`). A mod folder placed today does nothing.
**Code:** `crates/humanity-core/src/mods/mod.rs` (the unwired loader, native builds only,
`crates/humanity-core/src/lib.rs:132`); for what works, `crates/humanity-core/src/embedded_data.rs`,
`crates/humanity-core/src/storage/refresh.rs`, `src/engine/hot_reload_gates.rs`. **Data:**
`data/mods/README.md`, `data/mods/example-mod/mod.json`; also a second, older layout in the repo's
top-level `mods/` (section 6). **Related:** [config-and-data-folders.md](config-and-data-folders.md),
[data-folder-updates.md](data-folder-updates.md), [hot-reload.md](hot-reload.md),
[input-and-key-bindings.md](input-and-key-bindings.md), [infinite-of-x.md](infinite-of-x.md),
[../dev/adding-game-data.md](../dev/adding-game-data.md).
**Checked against the code 2026-12-11 (fact-checked):** `data/mods/` can reach a per-user data folder
with an update; which folder the Files page's "HumanityOS folder" opens; a line number in
`app_folder.rs`.

## 1. What it is for

HumanityOS is data-driven: items, recipes, plants, planets, machines, keys, words and tuning numbers
are plain text files a person can open in Notepad. The operator's rule (CLAUDE.md, "Moddable with a
text editor", 2026-12-08): "If someone wants to cheat or mod the game in any way we want to make it
easy." So modding is meant to need no tools beyond a text editor, and no rebuild.

Two levels of modding are in view:

- **Editing the game's own data files** (built, section 2).
- **Mod packages**: a folder of changed and added files, kept apart from the base files, applied over
  them in an order, shareable as one unit (designed in code, not wired, section 4).

## 2. What works today: editing the data folder

### Which folder

The game reads one data folder, found at start (`find_data_dir`, `src/lib.rs:193`): for an unzipped
download, the `data/` folder beside the program; for a copy whose person chose "My user folder" on the
first-boot chooser, `%APPDATA%\HumanityOS\data` on Windows; for a portable copy, `data/` beside the
program. [config-and-data-folders.md](config-and-data-folders.md) explains the modes. Inside the app,
the Files page's "HumanityOS folder" place shows each text file and saves an edit with the previous
version kept as `<name>.bak`. It opens the folder above `data/` when that folder also holds `assets/`
(the folder the downloaded zip unpacked into, or a developer's checkout), so `data/` is one of the
folders inside it; only for a copy installed to the person's own folder does it open the data folder
itself (`app_folder_for`, `src/gui/pages/files/app_folder.rs:128-136`).

### How an edit is used

- **Disk first.** Every registry and most loaders read the data folder's copy first
  (`embedded_data::load_data_or_embedded`). A file this version cannot read in full (a removed column,
  a broken row) is not used: the copy built into the program is used for that run, and the log names
  the file, the line and why (`[built-in data copy]`, BUG-163 part 1). Settings > Data lists every
  file the run did not use.
- **When it takes effect.** A few files reload while the app runs: the key files, planets, plant
  visuals, the hull profile, the top menu, Social link sites, characters, interior gravity and walking
  speeds in `game.csv`, and the PBR shader's parts. Most files, the item, recipe and plant lists among
  them, are read at start: restart after editing them. The full table is
  [hot-reload.md](hot-reload.md), section 3.
- **Keys** have their own two-file design: the game's defaults in `data/keybinds.toml` and the
  person's own `keybinds.toml` beside their settings ([input-and-key-bindings.md](input-and-key-bindings.md)).
- **Formats.** CSV with a commented column legend at the top, RON, TOML, JSON. The schemas in
  `schemas/*.toml` document the fields of the bigger formats.

### Does an edit survive an update?

Yes, it is never lost, but how it is treated depends on the file
([data-folder-updates.md](data-folder-updates.md) in full,
[config-and-data-folders.md](config-and-data-folders.md) section 3 in short):

- a file **built into the program** (the registries, keys, words, homes): the start after an update
  refreshes every file nobody edited and **keeps each edited one in use**; Settings > Data lists it
  with "Use the game's copy";
- **any other file** (models, textures, sounds, map packs): the updater leaves an edited file alone if
  the new release does not change it; if the release does change it, the new version goes in and **the
  edited copy is kept** in `kept-edits/v<version>/` beside the data folder.

A developer's checkout (a data folder in a source tree, or reached through a link) is never
refreshed or synced.

## 3. Data and modding: what a modder can change safely

- **Any value in a data file**, keeping the file's shape: the same columns in a CSV, the same field
  names in RON or JSON. A shape this version cannot read makes the game fall back to its built-in copy
  for that file, so a mistake costs the edit, not the game.
- **New rows** in a registry (a new item, recipe or plant), with their cross-references by id (a
  plant's `harvest_item` must be an id in `items.csv`).
- **Keys**, in your own `keybinds.toml` (the person's file holds only changes, so updates never
  conflict with it).
- **What to watch:**
  - a `data/keybinds.toml` defaults file must name every action; after an update that adds an action,
    an edited copy is refused until the new line is added
    ([input-and-key-bindings.md](input-and-key-bindings.md), section 3);
  - 14 of the 24 rows of `data/game.csv` have no reader at all, so editing them does nothing
    ([hot-reload.md](hot-reload.md), section 6);
  - the download catalogues of the AI models (`data/ai/catalog.ron`) and the garment texture packs
    (`data/characters/garment_packs.ron`) are compiled into the program on purpose, so editing the data
    folder's copy changes nothing: a mod cannot point the app at other downloads
    ([downloadable-packs.md](downloadable-packs.md)).

For contributors adding a new kind of data, the workflow is
[../dev/adding-game-data.md](../dev/adding-game-data.md), and `just validate-data` checks every loader
against the shipped files.

## 4. The mod loader, as written (not wired)

`crates/humanity-core/src/mods/mod.rs` (194 lines) holds:

- **`ModManifest`**, read from a mod folder's `mod.json`: `name`, `id` (meant to match the folder
  name), `version` (semver text), `author`, `description` (all required strings), `load_order`
  (integer, default 100, lower loads first), `dependencies` (list of mod ids, default empty). The
  folder's path is filled in at scan time.
- **`ModLoader::scan_mods(mods_dir)`**: every sub-folder of `mods_dir` that holds a `mod.json` that
  parses; a folder without one is skipped, a `mod.json` that does not parse is skipped with a log line.
- **`ModLoader::load_order(mods)`**: the ids sorted by `load_order`, ties by `id`; a dependency that is
  not installed is logged as a warning, nothing more.
- **`ModLoader::resolve_path(base, mods, relative_path)`**: the path of the file a loader should read:
  the last mod in load order that has a file at that relative path wins, else the base data folder's.

**If it were wired**, the written plan is that "every loader resolves a file through
`ModLoader::resolve_path` before `load_data_or_embedded` reads it"
([data-folder-updates.md](data-folder-updates.md), "The mod overlay"). A mod would then be a folder
`data/mods/<id>/` mirroring the data folder's paths (`data/mods/<id>/items.csv` replacing
`data/items.csv` whole), and the base files would never need editing, so every update could refresh
them.

What the written code does **not** do, even if called:

- no merge: a mod's file replaces the base file whole (a mod that adds one item must carry the whole
  `items.csv`, and two such mods cannot both apply);
- dependencies do not change the order, and a missing one does not stop the mod;
- nothing turns a mod on or off, records which mods a save was made with, or reports which mod won a
  conflict;
- `version` is read and never compared; `id` is never checked against the folder name;
- nothing scans for mods anywhere, and no Settings page lists them.

The two unit tests in the file cover the sort and the no-mods path (`test_load_order_sorting`,
`test_resolve_path_no_mods`).

## 5. Rules that must stay true

- **The README that ships says only what is true.** `data/mods/README.md` ships beside the program in
  every download (`scripts/lib/release-files.js` carries all of `data/`). Since 2026-12-11 it says
  plainly that the loader is not wired and points at the in-place way.
- **A base edit is never overwritten without a copy** (the refresh and the updater; tests in
  `crates/humanity-core/src/storage/refresh_tests.rs`, `src/updater/data_sync_tests.rs`,
  `desktop_tests.rs`).
- **An unreadable edit falls back, never empties the game** (`embedded_data::load_data_or_embedded`;
  the registry tests in `src/engine/registries.rs`).
- **Download catalogues a mod must not redirect are compiled in** (`src/ai/catalog.rs`,
  `src/gui/garment_textures/packs.rs`).

## 6. Limits and known gaps

- **The loader is not wired** (section 4). `docs/STATUS.md` now says so (row "Mod support framework",
  checked 2026-12-11); until 2026-12-11 `data/mods/README.md` said "The mod loader scans `data/mods/`
  on startup", which was never true.
- **`data/mods/` is not written to a per-user data folder on first run.** It is not among the files
  built into the program (`embedded_data::EMBEDDED_KEYS`), so a copy whose data lives in
  `%APPDATA%\HumanityOS\data` starts with no `mods/` folder there. It may arrive with an update's
  never-had files: the release's data manifest covers all of `data/` (`scripts/gen-data-manifest.js`,
  `source_dirs` from `release-files.js`'s `ROOTS`), and the desktop updater fetches files the install's
  release listed but the folder never had (`src/updater/desktop.rs`, `plan`'s `never_had`, then `sync`
  at `:331-344`, asking first when they come to more than the size limit).
- **Two layouts are on record, and they disagree.** Besides `data/mods/`, the repository has a
  top-level `mods/` folder (added 2026-03-29, v0.86.0, a9115e664) whose README describes mods mirroring
  the ROOT folder (`mods/<id>/data/...`, `mods/<id>/assets/...`, even `web/`), a manifest with
  `priority` and `enabled` instead of `id`, `load_order` and `dependencies`, and says "Engine scans
  `mods/` for mod folders with `mod.json`". Its example `mod.json` has no `id`, so `ModManifest` would
  refuse it. That folder does not ship (it is not in `release-files.js`'s roots) and nothing reads it;
  the Files page's comment names it as part of a developer's checkout
  (`src/gui/pages/files/app_folder.rs:120`).
- **Whole-file replacement** is the only override the written code knows.
- **No in-app control.** The GUI-first rule (CLAUDE.md) means a real mod system needs a page that
  lists, enables and orders mods; none exists, and this is not logged in
  [in-app-ops.md](in-app-ops.md) because there is nothing to operate yet.

## 7. What is next

Written down:

- [data-folder-updates.md](data-folder-updates.md) recommends "A now, C later": keep edits in place
  (built), and later move a player's edited base file into a local mod (`data/mods/local-edits/`) once
  the overlay is wired, so base files can always be refreshed. Option C "needs the mod overlay wired
  first".
- The audit of 2026-12-11 recommends settling it either way: wire `ModLoader` or remove it (KISS).

**Open design questions (not decided; listed so the decision can be made once):**

1. **Wire or remove.** Is the present `ModLoader` the start of the real thing, or superfluous until a
   design exists (the KISS rule)?
2. **Where mods live.** `data/mods/<id>/` mirroring `data/`, or a top-level `mods/<id>/` mirroring the
   whole app (data, assets, shaders)? And for a per-user install, inside its data folder or beside it?
3. **Load order.** A number in each manifest, a list the person orders in the app, or dependencies
   that sort (and refuse a missing one)?
4. **Override granularity.** Whole files only, or row-level merges for CSV registries (add or change
   rows by id), patches for RON and JSON, a way to delete a row?
5. **Conflicts.** When two mods change the same file or row: which wins, and how the app says so in
   words on screen.
6. **Hot reload.** Should adding, removing or editing a mod reload live, through the same gates?
7. **Updates.** How a mod declares the game versions it fits, and what happens to it when an update
   changes a file it overrides.
8. **Multiplayer.** What a server does with a modded client (gameplay state is checked by the server;
   which data must match), and whether servers can offer their own mods.
9. **Sharing.** How a mod travels: a folder copied by hand, an archive, the Files page, a catalogue.
10. **Signing and trust.** Who vouches for a shared mod, whether a signed author identity is required,
    and what a mod may never touch (the download catalogues are already out of reach).
11. **Code.** Data only, or scripts too? Nothing in the code or the docs plans scripting today.

## 8. Where to look

- `crates/humanity-core/src/mods/mod.rs`: `ModManifest`, `ModLoader` (no caller).
- `data/mods/README.md`, `data/mods/example-mod/mod.json`: what ships; `mods/README.md`: the older
  layout, not shipped.
- `crates/humanity-core/src/embedded_data.rs`: `load_data_or_embedded`, `EMBEDDED_KEYS`.
- `crates/humanity-core/src/storage/refresh.rs`: edits kept after an update.
- `src/updater/desktop.rs` `plan`: edits under a changed file kept in `kept-edits/`.
- `src/engine/hot_reload_gates.rs`: what reloads live.
- `src/gui/pages/files/app_folder.rs`: editing the app's files in the app.
- `src/gui/pages/settings/data_folder.rs`: Settings > Data's view of kept and unused files.
