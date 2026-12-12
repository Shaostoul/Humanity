# Mods in HumanityOS

**Checked against the code 2026-12-11:** earlier versions of this file said the game scans this
folder for mods when it starts. It does not: the mod loader is written but not switched on, so a mod
folder placed here does nothing yet. This file now says what works today.

## The short version

To change the game today, edit its data files directly. Every item, recipe, plant, planet, key and
many tuning numbers are plain text files you can open in Notepad, Notepad++ or any text editor. No
tools and no rebuilding are needed.

Mod folders in here (like `example-mod`) are for a mod system that is planned but not working yet.

## How to mod today

1. **Find the data folder.** If you found this file in the `data` folder next to the HumanityOS
   program, that `data` folder is the one the game reads. In portable mode it is also next to the
   program. If you chose "My user folder" the first time the game started, it is
   `%APPDATA%\HumanityOS\data` on Windows. Inside the app, the Files page has a "HumanityOS folder"
   place that opens it, lets you edit a text file, and keeps the previous version as `<name>.bak`.
2. **Change a file and save it.** Keep its shape: the same columns in a `.csv` file, the same field
   names in a `.ron`, `.toml` or `.json` file. The lines starting with `#` at the top of each `.csv`
   file explain its columns.
3. **See the change.** Some files change while the game runs (the key files, planets, plant looks,
   the walking speeds and gravity in `game.csv`). Most others, including `items.csv`, `recipes.csv`
   and `plants.csv`, take effect the next time you start the game.
4. **If the game cannot read your file**, it does not break. It uses its own built-in copy of that
   file instead, and says which file and which line in its log (the `logs` folder: on Windows
   `%APPDATA%\HumanityOS\logs`, or next to the program in portable mode) and in Settings > Data.

**Keys:** to change keys just for yourself, use Settings > Controls, or press "Open my key file"
there. That file holds only what you changed, so game updates never get in its way. Editing
`keybinds.toml` in this data folder changes the default keys for everyone who plays from this folder.

## Do my edits survive a game update?

Your edits are never thrown away.

- For most of the game's own data files (items, recipes, plants, keys, words, homes), an update
  brings every file you did not edit up to date and keeps every file you did edit, as you left it.
  Settings > Data lists the files it kept, with a "Use the game's copy" button that sets your version
  aside (it is renamed, never deleted).
- For other files (models, textures, sounds, map packs), a file you edited is left alone unless the
  update changes that same file. Then the new version goes in and your version is kept in the
  `kept-edits` folder next to the data folder.

It is still a good idea to keep your own copy of any file you change.

## The planned mod system (not working yet)

The idea, written in the game's code but not switched on: a mod is a folder in here with a
`mod.json` file, holding its own copies of data files at the same paths as in `data`, so it can
change the game without touching the original files.

```
data/mods/
  my-mod/
    mod.json          the mod's description (below)
    items.csv         would replace data/items.csv
    planets/
      custom.ron      would add a planet
```

A `mod.json` in the format the code reads:

```json
{
  "name": "My Mod",
  "id": "my-mod",
  "version": "1.0.0",
  "author": "Your Name",
  "description": "What this mod does.",
  "load_order": 100,
  "dependencies": []
}
```

| Field          | Type     | Meaning                                            |
|----------------|----------|----------------------------------------------------|
| `name`         | text     | The mod's name as people read it                   |
| `id`           | text     | A unique name, the same as the folder's name       |
| `version`      | text     | The mod's version, like `1.0.0`                    |
| `author`       | text     | Who made it                                        |
| `description`  | text     | One line on what it does                           |
| `load_order`   | number   | Lower numbers apply first (100 if left out)        |
| `dependencies` | list     | The `id` of each mod this one needs (can be empty) |

As written, a mod's file would replace the original file whole (no merging), and when two mods carry
the same file, the one applied last would win. Load order, merging, conflicts, sharing mods and
signing them are open questions that are not decided yet, so this format may change before it works.
`example-mod/mod.json` is a sample of this format.

## More

The full story for modders, including what reloads while the game runs and where every file lives:

- https://github.com/Shaostoul/Humanity/blob/main/docs/design/mods.md
- https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md
- https://github.com/Shaostoul/Humanity/blob/main/docs/design/config-and-data-folders.md
- https://github.com/Shaostoul/Humanity/blob/main/docs/design/input-and-key-bindings.md
