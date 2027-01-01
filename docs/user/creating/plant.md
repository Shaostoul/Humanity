# Adding a Plant to HumanityOS

**Checked against the code 2026-12-11 (hot reload):** `plants.csv` (and `items.csv`, for the seed)
are now read again a moment after you save them, with no restart. **Earlier on 2026-12-11:**
`plants.csv` has 33 columns (35 until its two price columns
went on 2026-12-24), not 26 (nine added after
`harvest_item`, which is no longer the last); `schemas/plant.toml` exists; the tomato line is the
current one; a seed item is needed to sow from the backpack; where the data folder is; `just
validate-data` is for source checkouts only.

This guide shows you how to add your own plant to the game. You do not need
any programming experience. If you can open a folder and edit a text file,
you can do this.

## What is a plant in HumanityOS?

A plant is something you can grow in the game: a tomato, a carrot, wheat,
and so on. Every plant is described by one line of text in a data file that
ships with the game. Adding a new plant means adding one new line to that
file, no programming required.

## What you need

1. **A text editor.** This is a program that edits plain text files.
   Windows comes with one called Notepad. Any text editor works.
2. **Your data folder.** This is the folder where the game keeps the files you
   can edit. To find it, open HumanityOS, go to **Settings**, then **Data**, and
   press **Open** on the line "Game data (modding)". (If you unpacked the
   game's download, it is the `data` folder next to `HumanityOS.exe`; some
   setups keep it in `%APPDATA%\HumanityOS\data` instead; in a copy of the
   project source code it is `C:\Humanity\data`.)
3. The file you will edit is called `plants.csv` inside that folder.

**What is a CSV?** CSV stands for "comma separated values". It is a plain
text file where each line describes one thing, and the details on that line
are separated by commas. Think of it as a spreadsheet saved as simple text:
each line is a row, each comma starts a new column.

## Step by step

1. **Open the file.** In your file browser, go to the `data` folder and
   open `plants.csv` with your text editor (right-click the file, choose
   "Open with", pick Notepad or your editor).
2. **Look at the top of the file.** The first lines all start with a `#`
   symbol. Lines starting with `#` are comments: notes for humans that the
   game ignores. These comments explain what every column means, with the
   sources behind the numbers. The line right after them, starting with
   `id,name,description`, is the header: it names the 33 columns in order.
3. **Find an existing plant to copy.** Each plant is one line. Here is the
   real tomato line from the game (it is one single long line in the file,
   even if it wraps on your screen here):

   ```
   tomato,Tomato,Fresh red tomatoes - heavy feeder requiring consistent moisture - do not eat the leaves or stems: they can make you ill,fruit,70,1.15,0.15,0.05,0.20,6.0,6.8,18,30,0.50,0.80,18.14,45.36,seed:sprout:vegetative:flower:fruit:ripe,spring:summer,1,store:seed_swap,basil:carrot:parsley,fennel,vegetable_tomato_0,true,,1.5,0.9,4,0.418,15,25,30
   ```

4. **Copy that line and paste it at the very bottom of the file**, on a new
   line of its own.
5. **Change the first value.** The first value is the plant's id: a short,
   unique, lowercase name with underscores instead of spaces (this style is
   called snake_case). Change `tomato` to something new that is not already
   in the file. No two plants may share an id.
6. **Change the rest of the values one at a time.** Work left to right.
   Change the display name, then the description, and so on. The "Field
   reference" section at the bottom of this guide explains each one in
   plain words. Three rules to keep in mind:
   - Do not add or remove commas. The number of values must stay the same.
   - No value may contain a comma (a description uses semicolons instead).
   - Some values are lists. Lists use colons between entries, like
     `spring:summer`. Leave a value empty (nothing between the commas) if it
     does not apply. Notice the `,,` after `true` in the tomato line: that
     empty value is `n_fixed_pct`, because tomatoes do not take nitrogen from
     the air.
7. **Check the harvest item carefully.** The 26th value, `harvest_item`
   (`vegetable_tomato_0` in the tomato line), is the id of the item you
   receive when you harvest. It must match a real item id from
   `data/items.csv`. If it does not, the game warns in its log and tries to
   guess an item from the plant's id, which may give you nothing. The nine
   values after it describe light and nutrients; the last eight of them may
   all be left empty, and the game then uses its general rules for them.
8. **Give it a seed (optional, but needed to plant it from your backpack).**
   A seed in your backpack is an item whose id is `seed_` plus the plant's id
   plus `_0`. Open `data/items.csv`, copy the `seed_tomato_0` line to the
   bottom, and change its id to `seed_<your plant id>_0` and its name. Without
   it the plant still exists, but you have nothing to sow from the backpack.
9. **Save the file.** In Notepad that is File, then Save.

### Optional: give your plant a custom 3D look

The game can build a 3D model of your plant automatically. If you skip this
step, your plant still works and gets a sensible default look.

To customize it, open `data/plants_visual.ron` in your text editor. RON is
another human-readable text format, a bit like CSV but with named values in
parentheses.

Each entry under `crops:` is one plant made of its parts: its stems, the vines
it sends over the ground, its leaves, its flowers and its fruit. Every part
says how many there are, how long they are in meters, which way they point in
degrees, and what color they have. Find the crop that is most like yours, copy
its whole entry, change the key in quotes to match your new plant's id exactly,
and adjust the numbers. A part your plant does not have is simply left out. The
comments above `crops:` explain each value. You can even edit this file while
the game is running: when you save it, every plant is rebuilt on the next
frame, so you watch the plants change live.

Trees and bushes are under `plants:` in the same file, where one recipe is the
whole plant: its height and spread in meters, its leaf, flower and fruit
colors, and at what point in its growth flowers and fruit appear (`flower_at`
and `fruit_at`, as fractions from 0 to 1).

A small tree can have a full crown: add a `crown` line to its recipe, as the
apple has. It says how long and how wide one leaf is, how many leaves are
drawn, how much of the tree flowers, and how many fruits hang in it. The game
then grows the tree branch by branch, wherever it stands in the ground, as
tall and as wide as `height_m` and `spread_m` say.

Inside the crown, the `wood` line says how the trunk and the branches grow: whether
the leaves sit in turn or facing each other, how high the lowest branch is, how
many main branches there are and how far they lean, and whether the middle is
kept open, as an apple's is pruned. How thick each branch is follows from what
it carries. Try `suckers: 5, sprouts: 8` to see a tree nobody has pruned. The
comments at the top of the file explain every number.

A plant can also be one of the trees that grow on the planet: write
`planet_tree: Some("birch")` instead of a crown, with an id from
`data/vegetation/trees.ron`, as the cherry blossom has. It is then that very
tree, with its bark, its leaves and its flowers, grown to `height_m`. Give it
`planet_leaf` too, or the leaves near you stay flat triangles: `shape`, a row of
`leaf_shapes` in the same file, and `width`, how wide a leaf is for its length. A
leaf cut into lobes, as a maple's is, says how many in `lobes`. A tree in flower
says in `flowers` how many it has and how wide they are: fewer and wider ones
make it lighter for the computer, and over the cherry's row stands such a line.
`round_crown` gives such a tree the round, closed crown of a street's cherry: how
many `limbs` leave its trunk, how much of each is `bare`, and how much hangs on
it (`fill`); `pruned` says where on the trunk it begins.

The same file says what glows after dark aboard the ship. `glows` is the grass
beside the streets: how bright it is (`nits`), and how much brighter it swells
where a foot comes down (`step`). `leaf_lights` is the leaves and petals near the
town centres: a row for each shape of `leaf_shapes`, with one of six patterns
(`Smooth`, `Wisps`, `Cells`, `Freckles`, `Frost` or `Ripples`), its color and its
brightness. A shape without a row does not glow. Write `uses: Real` instead of
`Show` and all of them glow a dim green, as a plant with a mushroom's genes does
today. **Glowing plants**, in Settings > Graphics, turns all of it up or down.

## Seeing it in the game

1. Save your edits.
2. If the game is closed, start it. If it is running, you need do nothing
   more: the game reads `plants.csv` (and `items.csv`, for your seed) again
   about a third of a second after you save, and a message on the
   screen says "Data files read again:" with the file names. If the
   message says instead that the game could not use the file, it kept the
   plant list it had; see "If something goes wrong".
3. Plant your new seed in a grow bed or tower near you and watch it grow
   through the stages you listed.

For the curious, here is what happens under the hood. When the game starts,
it reads `plants.csv` right away: the startup code in
`src/engine/registries.rs` (a function called `load_data_registries`, run
again after each save of one of the game's lists by
`src/engine/registry_reload.rs`) hands the file to `PlantRegistry::from_csv` in
`crates/humanity-systems/src/farming/mod.rs`, and the result is stored in the
game's data store under the name `plant_registry`. The file is read by a
shared parser (`parse_csv` in `crates/humanity-core/src/data_parse.rs`) that
skips the `#` comment lines and matches values to columns by the header line.
The game uses your `plants.csv` only if it can read every line of it
(`load_data_or_embedded` in `crates/humanity-core/src/embedded_data.rs`). If
the file is missing, or one line in it cannot be read, when the game starts,
the game uses the copy of the plant list that was built into the program
instead; if that happens to a save while the game runs, it keeps the plant
list it had. Either way the game always has plants and never runs on half a
file.

## If something goes wrong

The game does not crash over a broken line. If you save a `plants.csv` it
cannot read while it runs, it keeps the plant list it had and says so in a
message on the screen and in **Settings > Data**, under "Live
data files", with the file and the reason. If it starts with such a file, it
sets your whole file aside for that run, plays with its own built-in plant
list, and says so in two places:

- In the app: **Settings > Data**, under "Not used this run", lists
  `plants.csv` with the reason.
- In its log: the log is `game.log` in `%APPDATA%\HumanityOS\logs` (or in the
  `logs` folder beside the game, if you keep everything beside it). Look for
  the line containing `[built-in data copy] data/plants.csv`. It names the
  line number and the column the game could not read.

So if your plant does not show up, or your other changes seem to have vanished too:

1. Find the line number in one of the places above ("Live data files" first;
   **Reload data files now** there makes the game check again).
2. Open `plants.csv` again and re-read that line slowly. The most common
   mistakes are a missing comma, an extra comma, or words where a number
   belongs (a missing comma shifts every value after it one column left).
3. Compare your line against the tomato line, value by value.
4. Fix it and save. The running game reads it then; no restart is needed.

If you work from a copy of the project source code (with Rust and Node
installed), you can also run `just validate-data` in that folder. It checks
the data files in that copy, not your game's data folder, and its first run
takes minutes because it builds the program.

The full technical description of every column, with its units, the sources
of the numbers and which columns the game actually reads, is in
`schemas/plant.toml` (added 2026-09-15). The `#` comment block at the top of
`plants.csv` says the same in shorter form.

## Field reference

The values on each line, in order, in plain words. "Not read" means the
game's farming does not use the value today (`schemas/plant.toml` marks those
columns): fill them in for people and future systems, but changing one does
not change your plant in the game.

| # | Field | Meaning |
|---|-------|---------|
| 1 | `id` | Unique short name in snake_case, like `blueberry`. Never shown to players. |
| 2 | `name` | The display name players see, like `Blueberry`. |
| 3 | `description` | One short sentence about the plant, with no commas. Not read. |
| 4 | `type` | Category. The file uses ten: `vegetable`, `fruit`, `herb`, `grain`, `legume`, `alien`, `tree`, `medicinal`, `decorative`, `fiber`. Not read. |
| 5 | `growth_days` | Days from planting to the first harvest, based on the real plant. Each is one game day of 24 game hours. |
| 6 | `water_liters_per_day` | Liters of water one plant needs per day. |
| 7 | `nutrient_n` | How much nitrogen it needs, compared with other plants (higher means hungrier). Not a weight. |
| 8 | `nutrient_p` | How much phosphorus it needs, read the same way. |
| 9 | `nutrient_k` | How much potassium it needs, read the same way. |
| 10 | `ph_min` | Lowest soil pH it likes (pH is a 0 to 14 acidity scale; 7 is neutral). |
| 11 | `ph_max` | Highest soil pH it likes. |
| 12 | `temp_min_c` | Coldest growing temperature, in Celsius. |
| 13 | `temp_max_c` | Warmest growing temperature, in Celsius. |
| 14 | `humidity_min` | Lowest comfortable air moisture, from 0.0 (bone dry) to 1.0 (saturated). |
| 15 | `humidity_max` | Highest comfortable air moisture, same 0.0 to 1.0 scale. |
| 16 | `yield_min` | Smallest harvest one plant gives, counted in harvest items. Fractions are allowed and common (a wheat plant gives 0.0019). |
| 17 | `yield_max` | Largest harvest one plant gives. The harvest falls between the two. |
| 18 | `growth_stages` | The stages it grows through, separated by colons, like `seed:sprout:vegetative:flower:fruit:ripe`. Every plant can have its own list. If you leave it empty, a built-in default list is used. |
| 19 | `seasons` | Seasons it grows in, separated by colons, like `spring:summer`. |
| 20 | `skill_required` | Minimum farming skill level needed to grow it (1 is beginner). Not read. |
| 21 | `seed_source` | Where seeds come from, separated by colons, like `store:seed_swap`. Not read. |
| 22 | `companion_plants` | Ids of plants that grow well next to it, separated by colons. May be empty. Not read. |
| 23 | `adverse_plants` | Ids of plants that should not grow next to it, separated by colons. May be empty. Not read. |
| 24 | `harvest_item` | The id of the item harvesting gives you. Must be a real id from `data/items.csv`. |
| 25 | `needs_light` | `true` for every green plant. `false` only for mushrooms and other fungi, which grow in the dark. Empty counts as `true`. |
| 26 | `n_fixed_pct` | For beans, peas and other plants that take nitrogen from the air: the share of their nitrogen they get that way, in percent. Empty means none. |
| 27 | `removal_n_g_per_kg` | Grams of nitrogen one kilogram of harvest takes out of the soil. Empty means the game works it out from `nutrient_n`. |
| 28 | `removal_p2o5_g_per_kg` | The same for phosphorus (as P2O5). May be empty. |
| 29 | `removal_k2o_g_per_kg` | The same for potassium (as K2O). May be empty. |
| 30 | `area_per_plant_m2` | Floor space one plant takes, in square meters. A bed or field plot holds as many plants as fit. Empty means one plant per bed or cup, whatever its size. |
| 31 | `dli_min` | The least daily light it still grows on, in moles of light per square meter per day. May be empty. |
| 32 | `dli_target` | The daily light it needs for a good harvest, same unit. It decides how much grow light a bed needs. Empty means the game plans it like lettuce. |
| 33 | `dli_saturation` | The daily light above which more light barely helps, same unit. May be empty. |

That is everything. One new line in one text file (and one more for its
seed), and you have added a plant to HumanityOS. For the design philosophy
behind this (everything that can exist more than once lives in a data file,
not in code), see [the infinite-of-x design note](../../design/infinite-of-x.md).
