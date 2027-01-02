# Modding basics: changing HumanityOS with a text editor

**Checked against the code 2026-12-11 (version 0.1589.7); again 2026-12-11 (hot reload): the game's
lists are now read again when you save one, or refused with the reason on screen; again 2026-12-19
(version 0.1593.0): Your home's two files added, the hull file gone with the seed ship; again
2026-12-19: `gui/your_home.ron`'s graph spans (`src/gui/pages/your_home/layout.rs`) and the
generated ship's files, which the world draws again when saved (`src/engine/zone_view.rs`); again
2026-12-21: the files of Game's pages, Avatar, Home, Colony and Market; again 2026-12-23: what
the screen says when a file does not read; again 2026-12-26: the files of the picture's light, weather, water and
marks (`src/engine/hot_reload_gates.rs`), the ship's lamps and its day, its spec sheet and the town square's people.** Start here:
every other guide in this folder assumes what this page explains.

HumanityOS keeps almost everything that makes up its world in plain text files: the items, the
recipes, the plants, the planets, the keys, the colours, the words on screen, the walking speed.
Changing one of those files and saving it is called *modding* (short for "modifying"). You do not
need to program, and you do not need to rebuild anything. You need a text editor and this page.

This page explains, in order:

1. where the files are on your computer;
2. the four kinds of file, and how to edit each one without breaking it;
3. when the game notices your change;
4. how to tell whether your change was used;
5. what a game update does to your changes;
6. how to undo a change.

## What you need

- **The HumanityOS desktop app.** The website at united-humanity.us does not read your files:
  modding is for the program on your computer.
- **A text editor.** A program that edits plain text and nothing else. Windows comes with Notepad.
  Notepad++ (free) is nicer, because it shows line numbers, and the game tells you about problems by
  line number. A word processor such as Microsoft Word is not a text editor: it adds hidden
  formatting. A spreadsheet program such as Excel can open a `.csv` file, but it often changes the
  file when it saves (it rewrites numbers and dates, and can damage the note lines at the top), so
  edit `.csv` files in a text editor too.
- **About ten minutes** to read this page once.

## 1. Find your data folder

The *data folder* is the folder named `data` that holds the game's text files. The game reads
exactly one data folder. Which one depends on how HumanityOS was set up on your computer:

| How you have HumanityOS | Settings > Data says | Your data folder |
|---|---|---|
| You unzipped the download (`HumanityOS-<platform>.zip`) and run the program from that folder | Mode: Beside the app (legacy) | the `data` folder next to the program |
| You chose "Next to the app (portable)" the first time it started, or a file named `portable.txt` sits next to the program | Mode: Portable | the `data` folder next to the program |
| You chose "My user folder (recommended)" the first time it started | Mode: Per-user | Windows: `%APPDATA%\HumanityOS\data`. macOS: `~/Library/Application Support/HumanityOS/data`. Linux: `~/.local/share/HumanityOS/data` |

Despite the word "legacy", the first line is what every unzipped download shows today. Nothing is
wrong.

The sure way to find it, whatever your setup:

1. Open HumanityOS and go to **Settings**, then **Data** in the list of sections.
2. In the **Storage** box, find the line **Game data (modding):** followed by a folder path.
3. Press **Open** at the end of that line.

What you should see: your file manager opens a folder holding files such as `items.csv`,
`game.csv` and `keybinds.toml`, and folders such as `planets` and `quests`.

A per-user data folder starts with the files built into the program (about 150 of them), so it
may not hold every file the zip download carries. If a guide names a file you cannot find there,
that is why.

**You can also edit inside the app.** The **Files** page has a place called **HumanityOS folder**
that shows the same folder as a tree. Choose a text file, change it in the middle pane, and press
**Save**. Save keeps the file's previous version beside it, ending in `.bak`, and **Put back the
previous version** brings it back.

**Your own files are somewhere else, and are not mods.** Your settings (`config.json`), your
identity (`identity.json`), your own key changes (`keybinds.toml`) and your saves live in the
folders Settings > Data lists as **Saves** and **Settings + identity**. Never share those with
anyone: your identity file is your account. Do not edit `config.json` while the app is open, because
the app writes over it the next time it saves a setting.

## 2. The four kinds of file

Some rules hold for every file:

- **Keep a copy before you change a file** (section 6 says where to put it).
- **Save as plain UTF-8 text.** In Notepad: File, Save As, and set Encoding to **UTF-8** (not
  "ANSI", and not "UTF-8 with BOM"). CSV files read either way; for the other kinds, plain UTF-8 is
  the safe choice.
- **Keep the file's name and ending.** When you save a new file from Notepad, set "Save as type" to
  **All files (\*.\*)**, or Notepad adds `.txt` to the end and the game never reads it. In File
  Explorer, turn on **View > File name extensions** so you can see the endings.
- **Decimals use a dot**, like `9.81`, never a comma, whatever language your computer uses.
- **Read the notes at the top.** Lines that start with `#` (in CSV and TOML files) or `//` (in RON
  files) are notes for people, and the game skips them. Most files explain their own columns or
  fields in notes at the top.

### CSV files (`.csv`): a table

CSV stands for "comma-separated values". Each line is one row of a table, and the values on a line
are separated by commas. The first line that is not a note is the header: the name of each column.
Two lines of `data/game.csv`:

```
setting,value,description,category,min_value,max_value,data_type
gravity_m_s2,9.81,Interior artificial gravity aboard the homestead; planet surfaces use each planet's own gravity from data/planets,physics,0.0,50.0,float
```

- Every row needs the same number of commas as the header. A missing or extra comma is the most
  common mistake: the game counts commas to know which value is which.
- A value that itself contains a comma goes in double quotes: `"red, green and blue"`.
- An `id` (the first column of most tables) must be unique in its file: lowercase words joined by
  underscores, no spaces.
- Blank lines and note lines are skipped, and spaces around a value are ignored.
- For most of the game's lists (items, recipes, plants, status effects and many more), one row the
  game cannot read when it starts sets the whole file aside for that run, and the game uses its own
  built-in copy instead (section 4 shows where it says so). A save it cannot read while it runs is
  refused, and the game keeps what it had (section 3). Either way it never runs on half a list.

### RON files (`.ron`): records inside records

RON stands for "Rusty Object Notation". A RON file is a record of named values in round brackets,
and records can hold lists and other records. The start of `data/world/death.ron`:

```
(
    // How long a pack stays where you fell, in minutes of PLAY...
    keep_minutes_of_play: 60.0,
    // A notice this many minutes of play before a pack is gone (0 for no warning).
    warn_minutes_left: 5.0,
)
```

- Each value is `name: value,` with a comma after it (a comma after the last one is fine).
- Lists go in square brackets `[ ]`, records in round brackets `( )`, text in double quotes.
- Every bracket you open must be closed. Notepad++ highlights the matching bracket when the cursor
  is next to one.
- Spell names exactly as the file does. Some files refuse a name they do not know (the quest files
  do), others quietly ignore it, so a misspelt name can simply do nothing.

### TOML files (`.toml`): settings in groups

A TOML file is a list of `name = value` lines under `[group]` headings. From `data/keybinds.toml`:

```
[movement]
jump = ["Space"]
sprint = ["ShiftLeft", "ShiftRight"]
```

Text goes in double quotes, lists in square brackets. The key file is the TOML file you are most
likely to edit: [key-bindings.md](/library#key-bindings).

### JSON files (`.json`): records in curly braces

```
{
  "id": "walk_pace",
  "default": "simplified"
}
```

- Records go in curly braces `{ }`, lists in square brackets `[ ]`.
- Every name and every piece of text is in double quotes.
- Commas go between entries, but **never after the last one** in a record or list. This is the
  most common JSON mistake.
- JSON has no note lines. Some of the game's JSON files carry an entry named `_doc` or `_comment`
  instead, which the game ignores.

## 3. When the game notices your change

The game watches its data folder while it runs. The game's lists, and a few other files, are read
again the moment you save them; the rest are read only when the game starts. Each file falls into
one of three groups. (In the code, the files that change live are called "hot reloaded".)

### The game's lists: read again a moment after you save

Save any of these files and the running game reads all of them again, about a third of a second
after the save, with no restart and no rebuild:

`items.csv`, `recipes.csv`, `crafting/tools.ron`, `plants.csv`, `status_effects.csv`,
`equipment.csv`, `creatures.csv`, `abilities.csv`, the skill files (`skills/skills.csv`,
`stages.json`, `families.json`, `practice.json`, `practice_quality.json` and `guides.json`), every
`.ron` file in `quests/` (a new one you add counts too), `entities/destinations.ron`,
`entities/livestock.ron`, `entities/wild_spawns.ron`, `livestock/care.ron`, `blueprints/basic.ron`,
`weather/events.ron`, `ship/stores.ron`, `vehicles/kits.ron`, the five files in `containers/`,
`garden/nutrients.ron`, `manufacturing.ron`, `environment/climate.ron`,
`environment/region_kinds.ron`, `asteroids/rock.ron` (what rock is made of), `printing/printers.ron`,
`printing/made_how.ron` and `printing/recycler.ron` (the home's printers and recycler),
`printing/put_together.ron` (everything put together, sewn or woven from several materials),
`feedstock/forms.ron` (rod, strip and wire), `recipe_mass_notes.ron` (where a recipe's lost weight
goes), `ship/air.ron` (the air of the ship's rings), `medical/bad_air.ron` (what bad or thin air does to a
person), `ship/parts.ron` (the parts under the homes, for when something makes a hole in the ship),
`ship/refuge.ron` (the refuge's valve, canisters and oxygen), `ship/barracks.ron` (how many bunks a barracks has),
`livestock/sharing.ron` (which farm animals may live together), `ship/animal_sections.ron` (the ring's
sheep, goats and cows) and `ship/gene_vault.ron` (how each kind of life is kept in the gene vault).

Two more files are read here only in part, and the rest of each only when the game starts:

- `food_system.ron`: its cooking and preserving parts (how a dish or a jar comes out when you make
  it) are read again when you save. Its nutrition, its spoilage and what eating a meal does are read
  only at start: restart after editing those.
- `food/item_profiles.ron`: what the containers make of each food is read again when you save.
  Which items you can eat or drink, and how much one is, are read only at start.

**What you see when the game reads your save.** A short message on the screen (a "toast")
says "Data files read again: items.csv." It stands at the bottom, in the middle; on a page with
the four corners it comes out beside the bell at the top. It goes away by itself. Things already in the world look their row up each time,
so a changed name or craft time shows at once. A number the game copied into a thing when it made
it stays on that thing: a creature keeps the health it was given when it appeared, and a craft
already under way keeps the time it started with. New ones use your edit; the guides say where
this matters.

**What happens when the game cannot read your save.** If a file you saved has a row the game cannot
read, a field it does not know or a missing bracket, or if you deleted it, the game uses none of
it. It keeps every list exactly as it was before your save (it does not switch to its own built-in
copy), and one message on the screen says so with the line and the reason, for example
"The game could not use items.csv, line 212, so it keeps what it had." followed by what is wrong.
Fix the file and save it again. Until you do, the game
reads nothing else you save from this group either, because it reads these files all together.

**Settings > Data, "Live data files".** Just below the Data folder box (section 4), this block says
"Watching N data files and folders for a save." and what the last reload did, as
`Read again at <time>, after <files> changed.` or as
`Not read at <time>: <file>: <reason>. The game keeps what it had. Save the file again once it is fixed.`
Its button, **Reload data files now**, reads again every data file that changed since the game read
it. Use it when an edit did not show: in a few folders (a linked folder, for one) the game is never
told of a save. If the game could not watch your data folder at all, the block says "This data
folder cannot be watched for saves", and your edits are read when you press the button or open the
world.

The first time you open the 3D world in a run, the game also checks these files and reads any that
changed since it last read them. With nothing changed, it reads nothing.

### Other files the running game reads again when you save

| File | What it changes | Guide |
|---|---|---|
| `keybinds.toml` (in the data folder, and your own beside your settings) | which key does what | [key-bindings.md](/library#key-bindings) |
| `game.csv`, only the gravity row and the walking, running and crouching speeds | gravity aboard your home, how fast you move | [tuning-numbers.md](/library#tuning-numbers) |
| `planets/<name>.ron` | a planet's colours, terrain and sea level | [planet.md](/library#planet) |
| `plants_visual.ron` | how the grown plants look | [plant.md](/library#plant) |
| `gui/theme.ron` and the pictures in `gui/icons/` | the colours, sizes and icons of every page | [themes.md](/library#themes) |
| `gui/navigation.json` | the app's top menu | [top-menu.md](/library#top-menu) |
| `gui/avatar.ron` | the Avatar page: which column each section stands in, and in what order (the page's Arrange button writes the same file) | |
| `gui/workshop.json` | the Workshop page: its columns' order, and how narrow each may get | |
| `gui/colony.json` | the Colony page: which widgets show, their order and pictures, and the card size | |
| `gui/your_home.ron` | the Home page: which widgets show, their order and pictures, which sections Your things holds, the tile and card sizes, each air reading's good range (with its source), and how far back the power, water and air graphs can go | [tuning-numbers.md](/library#tuning-numbers) |
| `garden/plant_icons.json` | the picture each plant shows on its tiles, in the garden, the backpack and the Workshop | |
| `inventory/item_pictures.json` | the picture each thing and animal shows on its tiles; the file says how a new thing finds one | |
| `ship/gen_rules.ron`, `ship/drums.ron`, `ship/looks.ron` and the orders in `ship/orders/` | the generated ship's shape and look, drawn again about a second after you save (where the plots and homes stand waits for the next time the world is built) | [ship-and-home.md](/library#ship-and-home) |
| `ship/street_things.ron` | the benches along the ship's streets, and the taps, bins and notice boards: which one stands where | [ship-and-home.md](/library#ship-and-home) |
| `ways/goods.ron` | the goods lift that brings pallets up into the town | [ship-and-home.md](/library#ship-and-home) |
| `ways/sets.ron` and `ways/things.ron` | what fills the halls under the homes, such as the town's workshop: machines, furniture, pallet shelves, a loader, and where each stands | [ship-and-home.md](/library#ship-and-home) |
| `ship/street_lamps.ron`, `ship/lamps.ron` and `ship/sunline.ron` | the lamps along the ship's streets, the lamps that make its day between two stars, and its day itself | [ship-and-home.md](/library#ship-and-home) |
| `sheets/ship.ron` | the rows of the ship's spec sheet, which opens from the Colony page. The game works out every number itself: a row says only which one it is | |
| `crowd/town_day.ron` and `crowd/townspeople.ron` | the people on the town square through the day, and their names | [tuning-numbers.md](/library#tuning-numbers) |
| `social/sites.json` | the websites your Profile's links recognise | |
| `effects/<name>.ron`, `particles.ron`, `effects_when.ron`, `looks.ron`, the pictures in `effects/pictures/` and `gui/effect_levels.json` | how fire, welding, spells and every other effect look, what starts each, and the looks for the whole picture | [effects.md](/library#effects) |
| `player_suns.ron` | the kinds of small suns the players are on the town square's floor map: how hot, how big, how spotted | |
| the files in `lighting/`, `water/`, `marks/`, `air/` and `materials/` | how light, water, stains, dust and surfaces look | [tuning-numbers.md](/library#tuning-numbers), "How the picture looks", with the few that need a restart |
| `weather/lightning.ron`, `weather/ground_cover.ron` | lightning and thunder, and what rain and snow leave on the ground | [weather-and-climate.md](/library#weather-and-climate) |
| anything under `characters/` | bodies, the way they walk, their colours, the poses of photo mode | [characters.md](/library#characters) |
| pictures in `assets/emoji/` and `assets/icons/brands/` (beside the data folder) | the emoji and the website logos | |

If you save one of these with a mistake in it, the key files say so on screen (section 4), and keep what they had until
the file reads again. The files of light, weather, water, marks, air and materials say so on screen too, and the game uses
its own copy of the file until then. The others say so only in the log; the top menu keeps what it had.

**For programmers:** the parts of the main 3D shader in `assets/shaders/pbr/` also reload live,
checked once a second. Every start uses the shader built into the program, though, so a shader edit
lasts only until you close the game; save the part again in the next session to see it again.

### Only when the game starts

Everything else is read once, when the app starts. Among the files people change most often:

- `i18n/<language>.json`: every word on screen (a new language file also appears in the language
  choice);
- `keymaps.ron`: the list of keys that F1 shows;
- `sounds.toml`: which sound plays when ([audio-file.md](/library#audio-file));
- `gameplay/levels.json`: the choices Settings > Gameplay offers;
- `world/death.ron`: what dying costs in the Realistic death mode;
- `mining/drones.ron`, `mining/hauler.ron` and `ship/yard.ron`: the mining craft, the ship's hauler
  and the yard ([tuning-numbers.md](/library#tuning-numbers)).

**If a file is not named in the first two groups, assume it needs a restart.** To see whether the
game read a save of one of its lists, look at Settings > Data, "Live data files": it names the files
it read again, or the file it refused and why.

A few things are read at other moments: the room types in `rooms.ron` when the world loads, when the
construction editor opens and when your home is rebuilt ([room-structure.md](/library#room-structure));
the How-to page's files when that page first opens; the Things page's lists when you press **Read
the files again** on that page; and each download catalogue when its section of Settings opens.

## 4. Did the game use my change?

1. **Look for the change itself.** For a live file, switch back to the game. For a start-time
   file, restart first.
2. **For one of the game's lists, look at Settings > Data, "Live data files"**, just below the
   **Data folder** box. It says when the game last read your files again and which ones, or which
   file it did not read and why (the toast on the screen said the same when you
   saved). If it says nothing about your save, press **Reload data files now**.
3. **Look at the Data folder box in Settings > Data.** If the game could not read one of its files
   this run, it lists it under "Not used this run, because this version cannot read them (the game
   used its own copy instead):", one line per file, with the reason (often a line number and what is
   wrong on it). A message on the screen says so too when the game finds it: which
   file, which line, and that the game is using its own copy. Files the game has no copy of its own
   for (a file you added, or a character's) are listed apart, because what they hold is missing from
   the game until they read. Fix the file and save it. It comes off this list as soon as the game
   reads your fixed copy, which for a file that is not read live is the next start.
4. **For keys, look at Settings > Controls.** A key file the game refused is named at the top of
   the keys, with each wrong line and what to fix; a message on the screen (a
   "toast") says so too the moment you save.
5. **Read the log.** Each run writes a log file, `game.log`: on Windows in
   `%APPDATA%\HumanityOS\logs`, or in a `logs` folder next to the program in Portable mode. Open it
   in your text editor and search for the file's name:
   - `Hot-reload: game.csv` means the game saw you save it;
   - a line with `Data reload:` in it says what the game did with a save of one of its lists (read
     again, or refused and why);
   - a line starting `[built-in data copy] data/items.csv:` means the game did not use your file,
     and says why.

   You can also read the end of the log inside the app: **Settings > Data > Send my log**, then
   **Look at it first**. Nothing is sent unless you choose a person and send it.

Not every problem reaches the screen. A few live files (the top menu's `gui/navigation.json`, for
one) say so only in the log when you save them with a mistake while the game runs, and keep what
they had; at the next start they are listed in Settings > Data too.

## 5. What a game update does to your changes

Your changes are never thrown away by an update. What happens depends on the file:

- **Files built into the program** (the game's lists, the keys, the words, the homes and most of the
  files named in this guide): at the first start after an update, every such file you did not edit
  is brought up to date, and **every file you did edit is kept as you left it and stays in use**.
  Settings > Data then lists them under "Kept as you left them...", each with two buttons: **Use
  the game's copy** (puts the new version in place, read from the next start, or a moment later for
  the game's lists in section 3, and renames yours to
  `<name>.yours-<version>`, for example `items.csv.yours-0.1590.0`, never deleting it) and **Show
  the file**.
- **Other files** (models, textures, sounds, map packs, large data): a file you edited is left alone
  if the update does not change it. If the update does change it, the new version goes in, and your
  copy is kept in a folder named `kept-edits` next to the data folder, under the update's version.

Two things to know:

- **A kept file stops following updates.** If an update adds new items to `items.csv` and you
  edited yours, you keep your file and do not get the new items. To have both, press **Use the
  game's copy**, then copy your changes from the `.yours-` file into the new one.
- **A kept file the new version cannot read** is set aside for that run, and it shows under "Not
  used this run". Redo your change on the new version of the file.

The list of kept files appears only after an update has run. Until then, an edited file is simply
in use. The full story is in [the data folder after an update](https://github.com/Shaostoul/Humanity/blob/main/docs/design/data-folder-updates.md).

If you run HumanityOS from a copy of its source code, the game never rewrites that `data` folder.

## 6. Undo a change

- **Keep a copy first.** Before you edit a file, copy it somewhere outside the data folder (a
  folder in your Documents is fine), or give the copy a name ending in `.bak`. Do not leave copies
  with their normal ending inside the data folder: some folders are read whole, so a copy that
  Windows names `farming - Copy.ron` inside `quests` would be read as more quests. To undo, copy
  your saved copy back over the changed file.
- **If you edited on the Files page**, press **Put back the previous version**. It holds one copy:
  the version before your latest save.
- **After an update**, Settings > Data's **Use the game's copy** gives you the game's version of a
  kept file. To go back to yours, rename the `.yours-` file to the file's normal name by hand (the
  app has no button for that yet).
- **Take a fresh copy from the download.** The zip download of the same version holds every file
  as it shipped.

Deleting a changed file is not a clean undo: for some files the game falls back to a copy inside
the program and lists the file under "Not used this run", for others the thing the file described
disappears. Put a copy back instead.

## 7. Checking files before you start the game

If you work from a copy of the HumanityOS source code (the developer's way, not the player's), the
command `just validate-data` checks that the game's loaders can read the data files. It needs the
source code, Node and the Rust tools, its first run compiles the whole project (several minutes), and
it checks the **source code's own** `data` folder, never the data folder of a game you installed.
It is not something you can run from the game's folder.

For a game you play, Settings > Data is the checker: start the game and read the **Data folder**
box, and, after you save one of the game's lists while it runs, the **Live data files** block
below it (section 4).

## If something goes wrong

**I changed a file and nothing happened.**

1. Look at Settings > Data, **Live data files**. Did the game read your save again, or did it
   refuse the file, and why? Press **Reload data files now** to make it check. A refused file
   changes nothing until you fix it and save again.
2. Check that you edited the right folder: compare the path in Settings > Data, **Game data
   (modding)**, with where your file is. Editing a second copy (an old download in your Downloads
   folder, say) is a common mistake.
3. Check which group the file is in (section 3). Many files need a restart. The game's lists do
   not, but a thing already in the world may keep a number it was given when it was made.
4. Look for the file under "Not used this run" in Settings > Data, and in the log.
5. Check the file's ending: `items.csv.txt` is not `items.csv`.
6. Some lines are read by nothing yet. In `game.csv`, only the gravity row and the speed rows do
   anything ([tuning-numbers.md](/library#tuning-numbers)).

**After my change, a whole list went back to how it was** (all the items are the original ones,
say). When the game started, the file was set aside because one line could not be read, and the
game used its own copy. Settings > Data names the file and the line. (While the game runs, a save
it cannot read changes nothing instead: section 3.)

**My change disappeared after an update.** Look in Settings > Data for "Kept as you left them",
for a `.yours-` file beside the original, and in the `kept-edits` folder next to the data folder.

**Windows will not let me save the file ("Access is denied").** The game is in a folder Windows
protects, such as `C:\Program Files`. Move the HumanityOS folder somewhere you own, such as your
Documents, and edit it there.

**The game will not start after my change.** It should not happen: a file the game cannot read is
set aside, not fatal. Put your copy back (section 6), start the game, and if it still fails, read
`game-crash.log` in the logs folder and ask for help in the community chat at
[united-humanity.us](https://united-humanity.us), with the file you changed.

## Where to go next

- [key-bindings.md](/library#key-bindings): change which key does what.
- [tuning-numbers.md](/library#tuning-numbers): gravity, walking speed and the other numbers.
- [themes.md](/library#themes): the colours.
- [sharing-a-mod.md](/library#sharing-a-mod): give your changes to someone else.
- [The list of every guide](/library#user-creating-readme).

## For the curious: where this lives in the code

- Which data folder is read, and the storage modes: `crates/humanity-core/src/storage.rs`
  (`mode`, `writable_data_dir`) and `find_data_dir` in `src/lib.rs`.
- The other live files: `src/engine/hot_reload_gates.rs` (one function, one block per file).
- The game's lists: `load_data_registries` in `src/engine/registries.rs`, read at start and again
  after each save by `src/engine/registry_reload.rs` (which files count is whatever that load reads;
  there is no list kept by hand). Settings > Data's "Live data files":
  `src/gui/pages/settings/data_reload.rs`.
- The built-in copies and the "not used" list: `load_data_or_embedded` and `note_builtin_copy` in
  `crates/humanity-core/src/embedded_data.rs`.
- What an update keeps: `crates/humanity-core/src/storage/refresh.rs`; Settings > Data's box:
  `src/gui/pages/settings/data_folder.rs`.
- The design documents: [hot-reload.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md),
  [config-and-data-folders.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/config-and-data-folders.md),
  [data-folder-updates.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/data-folder-updates.md), [mods.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/mods.md).
