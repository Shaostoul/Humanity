# Adding a Recipe to HumanityOS

**Checked against the code 2026-12-22:** the example row is the current one, and an output may have a part of a gram; what the printers, the recycler and the rolling mill make needs no recipe, nor does what is put together or sewn from several materials; and a recipe that loses weight says where it went. **Checked 2026-12-11 (hot reload):** `recipes.csv` is now read again a moment after you save it, so a running game needs no restart; a save the game cannot read is refused and the game keeps the recipes it had. **Earlier on 2026-12-11:** the example row is the current one (it makes slag too); item ids must be in `items.csv` (`components.csv` is read by nothing yet); the example id is one not already taken; hand tools come from `data/crafting/tools.ron`; where the data folder is; `just validate-data` is for source checkouts only.

This guide walks you through adding your own crafting recipe to the game. No experience needed. If you can open a folder and edit a text file, you can do this.

## What is a recipe in HumanityOS?

A recipe tells the game how to turn some items into other items. For example: two pieces of iron ore plus one piece of coal become 5 kg of iron (and 1.4 kg of slag). Every recipe in the game lives in one plain text file, and you can add your own by adding one line to that file.

**Some things need no recipe.** The home's 3D printers can make any tool, pot, box or part that is made of one material, from its own weight of that material: the game works those out by itself, from the item's `base_material` and `weight_kg` in `items.csv`. So if you add a steel spanner as an item, the metal printer can already make it (`data/printing/made_how.ron` decides which things are printed, and `data/printing/printers.ron` how fast and how big). A weapon or a piece of armor is printed the same way when it is all metal or all plastic: a longsword or a steel helmet needs no recipe. A thing of several materials, or of one no printer takes, is made by hand, and the game works that out too: `data/printing/put_together.ron` says what share of its weight is steel, wood, cloth and so on, and which machine it is made at (a coat at the sewing machine, a blanket on the loom, a bow at the workbench). The first line there that fits your item is used, so a new cotton shirt already has its recipe. The recycler (`data/printing/recycler.ron`) and the rolling mill (`data/feedstock/forms.ron`) work out theirs the same way. Write a recipe for anything cooked, mixed or smelted, and for any thing you want made another way: a line of your own in `recipes.csv` takes the place of the one the game worked out. What no home makes, such as salt or a medicine, says why on its card (`not_made` in `data/printing/made_how.ron`). Each of these files explains its own lines at its top.

## What you need

1. **A text editor.** This is a program that edits plain text files. Windows comes with one called Notepad. To open it, press the Windows key, type "notepad", and press Enter. (Do not use Word or another word processor; those add hidden formatting that breaks the file.)
2. **Your data folder.** This is the folder where the game keeps the files you can edit. To find it, open HumanityOS, go to **Settings**, then **Data**, and press **Open** on the line "Game data (modding)". (If you unpacked the game's download, it is the `data` folder next to `HumanityOS.exe`; some setups keep it in `%APPDATA%\HumanityOS\data` instead.) The recipe file is `recipes.csv` in that folder. If you got the game as a source checkout, the full path looks like `C:\Humanity\data\recipes.csv`.

A quick word about the file type: CSV stands for "comma separated values". It is just a text file where each line is one entry, and the parts of the entry are separated by commas. That is all. You can open it like any other text file.

## Step by step

We will add a recipe by copying a line that already works and changing it one piece at a time.

1. **Open the file.** In your file browser, go to your data folder. Right-click `recipes.csv`, choose "Open with", and pick Notepad (or your text editor).
2. **Look at the top of the file.** Lines that start with `#` are comments. Comments are notes for humans; the game ignores them. Below the comments is the header line, which names each column:
   ```
   id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description
   ```
3. **Find a real recipe line.** Here is one that ships with the game:
   ```
   smelt_iron,Smelt Iron,smelting,iron_ore_0:2|coal_0:1,iron_beads_g:5000|slag_g:1400,10,smelter_0,metallurgy,1,Reduce iron ore into iron and pour it into water as beads
   ```
   Read it against the header. Each comma moves you to the next column: the id is `smelt_iron`, the display name is `Smelt Iron`, the category is `smelting`, and so on.
4. **Copy that line.** Select the whole line, copy it (Ctrl+C), click at the very end of the file, press Enter to start a new line, and paste (Ctrl+V).
5. **Change the id.** The id is the recipe's internal name. It must be unique: if two lines share an id, the game keeps only the last one. Use lowercase letters and underscores, no spaces, and pick an id that is not already in the file (search for it first; `smelt_copper`, for example, is taken). For this guide, change `smelt_iron` to `my_smelt_iron`.
6. **Change the display name.** This is what players see. Spaces are fine here. For example, `My Iron Smelting`.
7. **Change the inputs.** Inputs are written as `item_id:quantity` pairs. The `|` character (called a pipe, usually typed with Shift+Backslash) separates multiple pairs. So `iron_ore_0:2|coal_0:1` means "2 iron ore and 1 coal". Every item id you use must already exist in `data\items.csv`. Open that file to find real ids to use. (`data\components.csv` lists parts too, but the game does not read it yet, so its ids are not items you can hold or craft with.)
8. **Change the outputs.** Same format as inputs. `iron_beads_g:5000|slag_g:1400` means "produces 5 kg of iron and 1.4 kg of slag". An id that ends in `_g` is a material, and its quantity is in **grams**, so write `5000` for 5 kg. Quantities are whole numbers, except that an output may have a part: `gold_beads_g:0.16` is a sixth of a gram, and the game keeps the parts until they make a whole gram. A recipe should not make more than goes in: add up the weights (`weight_kg` in `items.csv`) of both sides, and keep the outputs at or under the inputs. The game itself does not stop you, but if you send your recipe to the project, a check weighs it. If your recipe loses more than a tenth of its weight, say where the rest went: open `data/recipe_mass_notes.ron` and add your recipe's id to the list that fits (steam for water that leaves, smoke for fuel that burns, and so on). The recipe's card in the game then shows that line, and the same check refuses a recipe that loses as much and says nothing.
9. **Set the craft time.** A plain number of seconds. `10` means the recipe takes ten seconds.
10. **Set the station, if any.** Some recipes need a machine, called a station, such as `smelter_0` or `kiln_0`. The value here is that station's item id. Leave this column empty (nothing between the two commas) if the recipe can be made by hand. Some stations also need hand tools in your backpack (a hammer at the forge, a soldering iron at the electronics bench): which ones is decided by the station and the category, in `data/crafting/tools.ron`, and the Avatar page's Crafting section lists them.
11. **Set the skill.** The skill making it trains, as an id like `smithing` (every id is a row of data/skills/skills.csv; every recipe trains one), and after the next comma, the minimum level as a number. Use `0` or `1` for a starter recipe anyone can make.
12. **Write a short description.** One sentence about what the recipe makes.
13. **Save the file.** Ctrl+S in Notepad. That is it: your recipe is now part of the game's data.

## Seeing it in the game

You do not need to do anything special to "install" the recipe. The game reads `recipes.csv` on its own:

- At startup, the game loads all data files, including recipes, into its internal catalog (in the code, `RecipeRegistry::from_csv` in `crates/humanity-systems/src/crafting/mod.rs` reads the file, and `load_data_registries` in `src/engine/registries.rs` stores it under the name `recipe_registry`).
- The crafting system and the Crafting section's recipe browser both read from that catalog, so your recipe shows up in the recipe list automatically.
- While the game runs, it reads `recipes.csv` again about a third of a second after you save it (with the game's other lists, `src/engine/registry_reload.rs`). A message at the corner of the screen says "Data files read again: recipes.csv.", and your recipe is in the Avatar page's Crafting section with no restart. A craft already under way keeps the time it started with; the next one uses your new time.

The website's recipe book (the Crafting section of its Avatar page, `/avatar`) reads a separate file, `data/recipes.json`, which is generated from the CSV. That only matters if you work on the website from a copy of the source code (the script is not part of the game's download): after editing the CSV there, run this command in a terminal from the source folder to regenerate it:

```
node scripts/gen-recipes-json.js
```

The CSV is always the source of truth. The desktop game never reads the JSON, so you can skip this step if you only play the desktop app.

## If something goes wrong

The game does not crash over a broken line. If you save a `recipes.csv` it cannot read while it runs, it uses none of your save and keeps the recipes it had; the message at the corner of the screen says "The game could not use recipes.csv, line 40, so it keeps what it had." and what is wrong. If the game starts with such a file, it sets your whole file aside for that run and crafts from its own built-in recipe list; a message at the corner of the screen says so, and one line in its log says which line it could not read and why. The log is `game.log` in `%APPDATA%\HumanityOS\logs` (or in the `logs` folder beside the game, if you keep the game in one folder); look for a line containing `[built-in data copy] data/recipes.csv`. So the worst case is that your recipe, and any other change you made to the file, does not appear until that line is fixed.

1. **Look at Settings > Data, "Live data files".** It says whether the game read your save again, or which file it did not read and why. Press **Reload data files now** to make it check.
2. **Check your line against the header.** Count the commas. Every recipe line needs exactly the ten columns from the header, in order. A missing or extra comma shifts everything after it.
3. **Check your item ids.** Every id in inputs, outputs, and station_required must exist in `data\items.csv`. A typo in an id is the most common mistake.
4. **Look in Settings > Data's Data folder box.** If the game set your file aside when it started, it is listed there under "Not used this run", with the line it could not read.
5. **Developers only: run the data checker.** If you work from a copy of the source code (with Rust and Node installed), open a terminal in that folder and run:
   ```
   just validate-data
   ```
   It checks the data files in that copy, not your game's data folder, and its first run takes minutes because it builds the program.
6. **Restart the game.** If in doubt, close the game fully and start it again so everything loads fresh.
7. **Undo is always possible.** If things get messy, delete the line you added, save, and you are back where you started.

## Field reference

One line per column, in order:

| Field | What it means |
|---|---|
| `id` | The recipe's unique internal name. Lowercase, underscores, no spaces. |
| `name` | The name players see in menus. Spaces allowed. |
| `category` | What kind of recipe it is: smelting, refining, crafting, cooking, construction, electronics, assembly, textile, or chemistry. Use one of these: the Avatar page's Crafting section lists them in its kind picker (and the website's recipe book as its filters) (`data/crafting/categories.json`), and a new word shows only under "All". It also decides which hand tools a station asks for. |
| `inputs` | What the recipe consumes: `item_id:quantity` pairs separated by `|`. |
| `outputs` | What the recipe produces: same `item_id:quantity` format. |
| `craft_time_sec` | How many seconds the recipe takes. |
| `station_required` | The item id of the machine needed (like `smelter_0`), or empty for hand-crafting. |
| `skill_required` | The skill it trains and needs (like `smithing`), a row of data/skills/skills.csv. |
| `skill_level` | The minimum level of that skill, as a number. Use `0` for none. |
| `description` | A short sentence describing what the recipe makes, with no commas. Not read by the game today: it is a note for people reading the file. |

One more file worth knowing about: `schemas/recipe.toml` is the formal written specification of this format. It describes some extra fields (like byproducts and failure chance) and a `data/recipes/` (planned) folder of per-recipe files. Those are planned but not yet in the game: today, the game only reads the ten CSV columns listed above. When the schema and this guide disagree, trust this guide and the CSV header.

Happy crafting!
