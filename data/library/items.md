# Adding an Item to HumanityOS

This guide shows you how to add your own item to the game: a tool, a piece of food, a material,
anything a person can carry. You do not need any programming experience. If you can open a folder
and edit a text file, you can do this.

## What is an item in HumanityOS?

An item is anything that can sit in your pack: a hammer, an iron ingot, a bag of seeds, a shirt.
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
| `name` | What players see in the pack, the Crafting page and everywhere else. |
| `category` | Shown as a coloured badge on the item's card in the Inventory page. Nothing else uses it. |
| `subcategory` | Shown on the item's card. Nothing else uses it. |
| `base_material` | Shown on the card as "Material". Nothing checks it. |
| `weight_kg` | The mass of one, in kilograms. Counts against what you can carry. |
| `stack_size` | How many fit in one pack slot. `1` means it does not stack. |
| `durability` | Uses before it wears out (a tool loses one use per craft). `0` means it never wears out. Anything above 0 also gets a quality grade when you make it by hand. |
| `description` | One or two sentences, shown on the item's card. |
| `content_class` | What it physically is, for containers: `solid`, `dry_goods`, `liquid`, `water`, `food`, `flammable`, `corrosive`, `hazmat` and the rest listed in `data/containers/content_classes.ron`. Putting the wrong class in a container damages the container. |
| `volume_l` | Litres one takes up in a pack or container. `0` means "unknown", and then it takes no room at all. |

So `category` does not make something food or wearable. Those come from their own files, described
further down.

Two rules matter more than any others, because a broken line costs you the whole file (see "If
something goes wrong"):

- **Keep all eleven columns, in this order.** The game finds most columns by the header's names, but
  the Inventory page's item card reads them by position, so a column out of place shows the wrong
  details there.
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
2. Save, then **close the game fully and start it again**: the trading post builds its list once per
   run.
3. Walk up to the trading post, press E for its card, press **Trade**, and buy your walking stick.
4. Press I to open the Inventory page. Your stick is in your pack; select it to see its card with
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

- **Wear it or hold it: `data/equipment.csv`.** Without a row here, the Inventory page refuses to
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
  (litres drunk). The category `food` alone does nothing. Restart the game after this one.
- **Let it be fuel, feed or a tool for a recipe:** the machine files, `data/livestock/care.ron` (what
  animals eat) and `data/crafting/tools.ron` each name items by id the same way.

## When your change shows up

**Restart the game after saving any of these files** (`items.csv`, `trade_goods.ron`,
`recipes.csv`, `equipment.csv`, `food/item_profiles.ron`). The game reads them when it starts and
once more the first time you open the 3D world in that run, and never again until the next start:
going back to the menu and pressing Play again does not read them. So an edit saved before you
first enter the world is picked up; any edit after that waits for a restart. (The Inventory page's
item card is stricter still: it reads `items.csv` once per run.)

[Modding basics](/library#modding-basics) explains this for every kind of file, and
[the hot reload design](https://github.com/Shaostoul/Humanity/blob/main/docs/design/hot-reload.md) lists the few files that do change while the
game runs.

## If something goes wrong

The game does not crash over a broken line. If it cannot read a line of your `items.csv`, it sets
your whole file aside for that run and uses the item list built into the program instead. So the
sign of a mistake is that your new item, *and every other change you made to the file*, is missing.

1. **Look in Settings > Data.** Under "Not used this run, because this version cannot read them", it
   names the file and the line it could not read, and why. The same line is in the game's log,
   `run.log`, starting with `[built-in data copy] data/items.csv`. The log is in
   `%APPDATA%\HumanityOS\logs`, or in the `logs` folder beside the game if you keep the game in one
   folder.
2. **Count the commas on your line.** Ten commas, eleven values. A missing or extra comma (often one
   inside the description) shifts every value after it.
3. **Check for empty numbers** and for letters where a number belongs (`0,6` instead of `0.6`).
4. **Check your ids match.** An id in `trade_goods.ron`, `recipes.csv` or `equipment.csv` that is
   spelled differently from the one in `items.csv` is quietly ignored: the trading post will not
   list it, and a recipe that makes it puts a thing in your pack shown only by its bare id, with no
   weight and no details.
5. **Two lines with the same id** confuse the game: the item list keeps the last one and the item
   card shows the first. Make every id unique.
6. **Undo.** Delete your line and save. If the file is past saving, Settings > Data offers "Use the
   game's copy", which puts the original back and keeps yours beside it under a new name.

If you work from a copy of the project's source code with the developer tools installed, `just
validate-data` (run in the project folder) checks the project's own data files and points at
mistakes. It checks the project's `data` folder, not the game's data folder, and a first run takes
minutes because it builds the checks.

## The schema file

`schemas/item.toml` is the written description of this format, with example values and the full
list of categories. It agrees with this guide on the columns, with two differences: its line
"Hot-reloadable: Yes (changes apply without restart)" is not true today (see "When your change shows
up"), and its example row predates the `volume_l` column. Where they disagree, trust the header in
`items.csv`.

For the curious: the game reads `items.csv` through `ItemRegistry::from_csv` in
`crates/humanity-systems/src/inventory/mod.rs`, called from `load_data_registries` in
`src/engine/registries.rs` when the game starts and again the first time the world opens; the
Inventory page's card reads the same file in `lookup_item_details` in
`src/gui/pages/inventory.rs`. The rule that anything there can be more than one of lives in a data
file is in [infinite-of-x.md](/library#infinite-of-x).
