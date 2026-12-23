# Adding an Item to HumanityOS

**Checked against the code 2026-12-11 (hot reload):** `items.csv`, `recipes.csv`, `equipment.csv`
and `trade_goods.ron` are read again a moment after you save them, and the Avatar page's item
card now reads the same item list as the rest of the game; the trading post's list and eating still
wait for a restart. **Again 2026-12-23:** what the screen says when a file does not read.

This guide shows you how to add your own item to the game: a tool, a piece of food, a material,
anything a person can carry. You do not need any programming experience. If you can open a folder
and edit a text file, you can do this.

## What is an item in HumanityOS?

An item is anything that can sit in your pack: a hammer, a heap of iron beads, a bag of seeds, a shirt.
Every item in the game is one line of text in one file, `items.csv`. Adding an item means adding one
line to that file. Other files can then *use* your item (sell it, craft it, wear it, eat it), each by
naming its id, and this guide shows those too.

## What you need

1. **A text editor.** Notepad works (press the Windows key, type "notepad", press Enter). Do not use
   Word or another word processor: they add hidden formatting that breaks the file.
2. **Your data folder.** Where it is depends on how you installed the game. Settings > Data shows
   its path on the line **Game data (modding)**. [Modding basics](/library#modding-basics) explains the
   data folder, when the game picks up a change, and how to undo one; read it first if this is your
   first change.
3. The file you will edit: `items.csv` in that folder.

**What is a CSV?** CSV stands for "comma separated values". It is a plain text file where each line
describes one thing and the details on that line are separated by commas. Each line is a row, each
comma starts a new column.

## The columns

Below the comment lines (lines starting with `#`, which the game skips) is the header line. It names
the eleven columns, in this order:

```
id,name,category,subcategory,base_material,weight_kg,stack_size,durability,description,content_class,volume_l
```

Not every column does something yet. This is what the game reads today:

| Column | What it does in the game |
|---|---|
| `id` | The item's internal name. Every other file names your item by this. |
| `name` | What players see in the pack, the Avatar page's Crafting section and everywhere else. |
| `category` | Shown as a coloured badge on the item's card on the Avatar page. Nothing else uses it. |
| `subcategory` | Shown on the item's card. Nothing else uses it. |
| `base_material` | Shown on the card as "Material". Nothing checks it. |
| `weight_kg` | The mass of one, in kilograms. Counts against what you can carry. For a material counted in grams (see below), `0.001`. |
| `stack_size` | How many fit in one pack slot. `1` means it does not stack. |
| `durability` | Uses before it wears out (a tool loses one use per craft). `0` means it never wears out. Anything above 0 also gets a quality grade when you make it by hand. |
| `description` | One or two sentences, shown on the item's card. |
| `content_class` | What it physically is, for containers: `solid`, `dry_goods`, `liquid`, `water`, `food`, `flammable`, `corrosive`, `hazmat` and the rest listed in `data/containers/content_classes.ron`. Putting the wrong class in a container damages the container. |
| `volume_l` | Litres one takes up in a pack or container. `0` means "unknown", and then it takes no room at all. |

So `category` does not make something food or wearable. Those come from their own files, described
further down.

**Things and materials.** A hammer is counted: one, two, three. Metal, plastic, rubber, glass and wire
are weighed. The end of the `id` says which: an id that ends in `_g` is a material counted in **grams**
(`steel_beads_g`), and every other id ends in `_0` and is counted one by one. For a material, write
`weight_kg` as `0.001` (one of it is one gram), `stack_size` as `1000000`, and `volume_l` as the litres
one gram takes: for steel beads that is `0.000212`. The game then shows "3.5 kg" by itself, and the
shop's price for it is a price per kilogram.

Two rules matter more than any others, because a broken line costs you the whole file (see "If
something goes wrong"):

- **Keep all eleven columns, in this order.** The game finds each column by the header's name, so
  every line must give its values in the header's order: a value in the wrong place is read as the
  column it landed in.
- **Never leave a number empty.** Write `0`. An empty `weight_kg`, `stack_size`, `durability` or
  `volume_l` is a line the game cannot read.

## Step by step

We will add a walking stick by copying a line that works and changing it one value at a time.

1. **Open the file.** In your data folder, right-click `items.csv`, choose "Open with", and pick
   Notepad.
2. **Find a line to copy.** Here is the hammer, as it ships:
   ```
   hammer_0,Hammer,tool,striking,steel,0.8,1,200,Claw hammer for nails and light demolition,solid,0.29
   ```
   Read it against the header: the id is `hammer_0`, the name `Hammer`, the category `tool`, and so on.
3. **Copy it to the end of the file.** Select the whole line, copy it (Ctrl+C), click at the very end
   of the file, press Enter, and paste (Ctrl+V).
4. **Change the id.** Lowercase letters, digits and underscores, no spaces, and no other item may
   have it. Items end in `_0` by convention (the plain version; a `_1` would be a second style of
   the same thing). Change `hammer_0` to `walking_stick_0`.
5. **Change the rest, left to right.** Our finished line:
   ```
   walking_stick_0,Walking Stick,tool,travel,oak,0.6,1,0,Straight oak staff that steadies your step on rough ground,solid,1.2
   ```
   That is: a tool, 0.6 kg, one per slot, never wears out, and 1.2 litres of room.
6. **Check the description has no commas.** The file has no way to tell a comma inside a sentence
   from a comma between columns, so a comma in a description splits the line. Use a colon or a full
   stop instead.
7. **Save the file** (Ctrl+S).

Your item now exists, but nothing gives it to you yet. The next part fixes that.

## Getting your item in the game

An item only reaches your pack when something gives it to you. Pick one of these.

### Buy it at the trading post

The trading post (in your homestead, and aboard the ship) sells everything listed in
`data/trade_goods.ron` that is also an item.

1. Open `trade_goods.ron` and add a line inside the big `[ ... ]` list, for example just after the
   hammer's line:
   ```
   (id: "walking_stick_0", name: "Walking Stick", category: "tool", base_value: 4, weight_kg: 0.6, description: "Straight oak staff that steadies your step"),
   ```
   The `id` must match your `items.csv` id exactly. `base_value` is in credits: the trading post
   charges 1.25 times it (rounded up) and pays you half of it when you sell. Keep the quotes, the
   colons and the comma at the end.
2. Save, then **close the game fully and start it again**. The game reads `trade_goods.ron` again
   as soon as you save it, but the trading post builds the list it shows only once per run.
3. Walk up to the trading post, press E for its card, press **Trade**, and buy your walking stick.
4. Press I to open the Avatar page. Your stick is in your pack; select it to see its card with
   the category, weight, material and description you wrote.

### Craft it

Add a recipe whose output is your item: one line in `data/recipes.csv`. [Adding a
Recipe](/library#recipe) walks through it. A recipe for our stick could be
`carve_walking_stick,Carve Walking Stick,crafting,wood_plank_0:1,walking_stick_0:1,30,,woodworking,0,Carve a plank into a walking stick`.

### Start with it

`data/homes/starts.ron` lists what a *new* character carries in each kind of home (the `kit:` lines,
as `("item_id", how_many)`). Adding `("walking_stick_0", 1)` to the Homestead's kit gives one to every
new character who starts there. A character you already have keeps what they have.

## Making your item do more

Each of these is a separate file that names your item by its id.

- **Wear it or hold it: `data/equipment.csv`.** Without a row here, the Avatar page refuses to
  equip an item ("That item has no wearable stats"). The columns are `id`, `slot` (one of the ids in
  `data/inventory/equipment_slots.json`: `head`, `chest`, `legs`, `feet`, `hands`, `grip_r` for the
  main hand, `grip_l`, `back`), `clo` (how warm a garment is; the file's comments give real values),
  the five `armor_*` columns (0 to 1), `damage` (above 0 makes a held thing a weapon), `damage_type`,
  `range_m`, `stat_modifiers`, `description`, `grip` and `skill`. Of the `stat_modifiers`, only
  `speed` (walking speed, for example `speed:1.05:multiply`) and `carry_capacity` (extra kilograms,
  `carry_capacity:25:add`) change anything today. The file's own comments explain every column; copy
  the row of a similar item.
- **Eat it or drink it: `data/food/item_profiles.ron`.** An item is food only if it is listed here:
  under `items`, as `("your_item_0", "profile_id")`, where the profile is a row of
  `nutrition_profiles` in `data/food_system.ron`; and under `portions` (grams eaten) or `drinks`
  (litres drunk). The category `food` alone does nothing. Restart the game after this one: what you
  can eat or drink is read only when the game starts.
- **Let it be fuel, feed or a tool for a recipe:** the machine files, `data/livestock/care.ron` (what
  animals eat) and `data/crafting/tools.ron` each name items by id the same way.

## When your change shows up

**Save, and the running game uses it.** `items.csv`, `recipes.csv`, `equipment.csv` and
`trade_goods.ron` are among the game's lists, which it reads again about a third of a second after
you save one, with no restart. A message at the corner of the screen says "Data files read again:
items.csv." Your item's name, weight and card change at once, in your pack too, and a recipe that
makes it appears in the Avatar page's Crafting section.

Two things still wait for a restart:

- **The trading post's list.** It is built once per run, so a new line or a new price in
  `trade_goods.ron` shows there after you close the game and start it again.
- **Eating and drinking.** Which items `food/item_profiles.ron` makes food or drink, and how much
  one is, are read only when the game starts.

If you save a file the game cannot read, it keeps everything as it was before your save, and the
message names the file and what is wrong (see "If something goes wrong").

[Modding basics](/library#modding-basics) explains this for every kind of file, and
[the hot reload design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md) lists what changes while the game runs.

## If something goes wrong

The game does not crash over a broken line. If you save an `items.csv` it cannot read while it
runs, it uses none of your save and keeps the item list it had. If the game starts with such a file,
it sets your whole file aside for that run and uses the item list built into the program instead.
Either way, the sign of a mistake is that your new item, *and every other change you made to the
file*, is missing.

1. **Look at Settings > Data, "Live data files".** It says whether the game read your save again,
   or names the file it did not read and why. The message at the corner of the screen said it too:
   "The game could not use items.csv, line 212, so it keeps what it had." and the reason. Press
   **Reload data files now** to make it check again. Fix the line and save; the game reads it then.
2. **Look in Settings > Data's Data folder box.** For a file the game could not read when it
   started, it says under "Not used this run, because this version cannot read them" the file and
   the line it could not read, and why. A message at the corner of the screen names it as the game
   starts, and the same line is in the game's log,
   `game.log`, starting with `[built-in data copy] data/items.csv`. The log is in
   `%APPDATA%\HumanityOS\logs`, or in the `logs` folder beside the game if you keep the game in one
   folder.
3. **Count the commas on your line.** Ten commas, eleven values. A missing or extra comma (often one
   inside the description) shifts every value after it.
4. **Check for empty numbers** and for letters where a number belongs (`0,6` instead of `0.6`).
5. **Check your ids match.** An id in `trade_goods.ron`, `recipes.csv` or `equipment.csv` that is
   spelled differently from the one in `items.csv` is quietly ignored: the trading post will not
   list it, and a recipe that makes it puts a thing in your pack shown only by its bare id, with no
   weight and no details.
6. **Two lines with the same id:** the game keeps only the last one, and the first is lost without
   a word. Make every id unique.
7. **Undo.** Delete your line and save. If the file is past saving, Settings > Data offers "Use the
   game's copy", which puts the original back and keeps yours beside it under a new name.

If you work from a copy of the project's source code with the developer tools installed, `just
validate-data` (run in the project folder) checks the project's own data files and points at
mistakes. It checks the project's `data` folder, not the game's data folder, and a first run takes
minutes because it builds the checks.

## The schema file

`schemas/item.toml` is the written description of this format, with example values and the full
list of categories. It agrees with this guide on the columns, with two differences: its "Reloads:
not live" line, which says an edit after the world has opened needs a restart, was written before
2026-12-11 and is not true any more (the game reads `items.csv` again when you save it, see "When
your change shows up"), and its example row predates the `volume_l` column. Where they disagree,
trust the header in `items.csv` and this guide.

For the curious: the game reads `items.csv` through `ItemRegistry::from_csv` in
`crates/humanity-systems/src/inventory/mod.rs`, called from `load_data_registries` in
`src/engine/registries.rs` at start and again after each save of one of the game's lists
(`src/engine/registry_reload.rs`). The Avatar page's card shows the same item list, the copy the
last read made (`GuiState.prefs.item_registry`). The rule that anything there can be more than one of
lives in a data file is in [infinite-of-x.md](/library#infinite-of-x).
