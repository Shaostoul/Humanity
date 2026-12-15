# HumanityOS game data

This folder holds the game's data: items, recipes, plants, planets, keys, colours, words and much
more, in plain text files (CSV, RON, TOML and JSON). There is no database. Open any of these files
in Notepad or another text editor, change it and save it: that is how HumanityOS is modded. No
programming and no rebuilding are needed.

**Checked against the code 2026-12-11:** earlier versions of this file said the game reloads every
file as soon as you save it, and that F5 forces a full reload. There is no F5 reload, and only some
files are read again while the game runs. This file now says what really happens, and its old
column tables (which no longer matched the files) were replaced by the notes at the top of each file.

The full guide, written for people who have never modded a game before:
**docs/user/creating/modding-basics.md**, also online at
https://github.com/Shaostoul/Humanity/blob/main/docs/user/creating/modding-basics.md

## Before you change anything

1. **Keep a copy of the file first.** Put it outside this folder, or give the copy a name ending in
   `.bak`. Some folders are read whole (every `.ron` file in `quests` is read as quests), so a copy
   with its normal ending left inside this folder can be read as extra data.
2. **Use a text editor**, such as Notepad or Notepad++. A spreadsheet program can quietly change a
   `.csv` file when it saves it.
3. **Save as plain UTF-8 text**, and keep the file's name and ending (Notepad can add `.txt` if
   "Save as type" is not set to "All files").

## Is this the folder the game reads?

If you unzipped the download, or the game is in portable mode, yes: this `data` folder next to the
program is the one. If you chose "My user folder" when the game first started, the game reads
`%APPDATA%\HumanityOS\data` on Windows instead. To be sure, open the game and go to
**Settings > Data**: the line **Game data (modding)** shows the folder the game uses, with an
**Open** button.

## When your change shows

- **While the game runs, within a moment of saving:** `keybinds.toml` (and your own key file beside
  your settings), the gravity and walking speed rows of `game.csv`, `planets/<name>.ron`,
  `plants_visual.ron`, `blueprints/hull_profile.ron`, `gui/navigation.json`, `social/sites.json` and
  anything under `characters/`.
- **When the game starts, and once more the first time you enter the 3D world:** the game's lists,
  such as `items.csv`, `recipes.csv`, `plants.csv`, `status_effects.csv`, `skills/`, `creatures.csv`
  and the quest files. Once you have been in the world, close the game and start it again to see a
  change to these. Going back to the menu and into the world again does not read them again.
- **Everything else: when the game starts.** Restart after changing it. This includes the words
  (`i18n/`), the colours (`gui/theme.ron`) and the sounds (`sounds.toml`).

## Did the game use my change?

- **Settings > Data**, in the **Data folder** box, lists every file the game could not read this run,
  with the reason (often a line number). The game used its own built-in copy of that file instead,
  so a mistake never breaks the game.
- **Settings > Controls** shows any problem with a key file, line by line.
- **The log**, `game.log`, in `%APPDATA%\HumanityOS\logs` on Windows (or a `logs` folder next to the
  program in portable mode), says `Hot-reload: <file>` when the game saw you save a file, and names
  every file it could not read.

## What a game update does to your changes

Your edits are never thrown away. For the game's own data files, an update brings every file you
did not edit up to date and keeps every file you did edit as it is. Settings > Data then lists each
kept file with a **Use the game's copy** button, which puts the new version in place and renames
yours to `<name>.yours-<version>` (it is never deleted). For other files (models, textures, sounds),
if the update changes a file you edited, the new version goes in and your copy is kept in the
`kept-edits` folder next to this one.

## Some of the main files

- `items.csv`: every item. `recipes.csv`: what can be made from what. `plants.csv`: every crop.
  Each CSV file explains its columns in the `#` lines at its top.
- `game.csv`: gravity aboard your home and the walking, running and crouching speeds. Only those
  rows are read today; the others in the file do nothing yet.
- `keybinds.toml`: the default key for every action. To change keys just for yourself, use
  Settings > Controls, or your own key file, which that page opens with "Open my key file".
- `quests/`: the quests, every `.ron` file in the folder.
- `planets/`: one file per planet. The list of worlds in the sky is `star_systems/sol.json`.
- `blueprints/ship_structure.ron`: the ship you live on, and `homes/`: the home designs.
- `gui/theme.ron`: the colours and sizes. `gui/navigation.json`: the top menu.
- `i18n/`: every word on screen, one file per language.
- `mods/`: for a mod system that is planned but not working yet (read `mods/README.md`).

Read by nothing today, so changing them does nothing: `config.toml`, `player.toml`, `calendar.toml`,
and `ships/starter_fleet.ron`, `ships/bridge.ron`, `ships/layout_medium.ron` and `ships/reactor.ron`
(the ship is `blueprints/ship_structure.ron`).

## File formats

- **CSV (`.csv`)**: a table. One row per line, values separated by commas, the first line that is
  not a note names the columns. A value that contains a comma goes in double quotes. Lines starting
  with `#` are notes. Lists inside one value use other marks, explained in each file's notes (for
  example `iron_ore_0:2|coal_0:1` in a recipe).
- **RON (`.ron`)**: named values in round brackets, `name: value,`, lists in square brackets. Lines
  starting with `//` are notes.
- **TOML (`.toml`)**: `name = value` lines under `[group]` headings. Lines starting with `#` are
  notes.
- **JSON (`.json`)**: records in curly braces, lists in square brackets, every name and text in
  double quotes, no comma after the last entry, and no note lines.

Decimals always use a dot (`9.81`), never a comma.

## Guides

Step-by-step guides for each kind of thing (items, recipes, plants, planets, keys, colours, tuning
numbers, sharing a mod and more) are in docs/user/creating/ of the HumanityOS source, online at
https://github.com/Shaostoul/Humanity/tree/main/docs/user/creating

The game data in this folder is public domain (CC0 1.0, see `LICENSE`), apart from the files that
carry their own licence (the Library's texts, the fonts and some datasets: see LICENSES.md in the
HumanityOS source).
