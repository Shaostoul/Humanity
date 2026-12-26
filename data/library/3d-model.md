# Adding a 3D Model to HumanityOS

**Checked against the code 2026-12-11:** `data/machines/home.ron` is the machine file of the Homestead start's family household only (each start and household has its own); placing a machine in the Normal play mode takes an item named after it; planet trees come from `data/vegetation/trees.ron`, a data file; where the data folder is; `just validate-data` is for source checkouts only. The example block and the loader names were already right. **Again 2026-12-23:** what happens when a machine file does not read. **Again 2026-12-26:** which looks a model file cannot ask for (`src/renderer/surface_finishes.rs`).

This guide walks you through adding your own 3D model to the game.
No experience needed. Every term is explained as we go.

## What is a 3D model in HumanityOS?

A 3D model is a file that describes the shape of an object, like a crate, a
machine, or a plant, so the game can draw it. In HumanityOS a model is a
GLB file (a single file that packs the whole shape together; GLTF, a close
cousin, also works). You tell the game about your model by adding a few
lines to a plain text file, and the game does the rest.

## What you need

1. **A text editor.** Any program that edits plain text, like Notepad on
   Windows. You do not need anything fancy.
2. **Your data folder.** This is where the game keeps the files you can
   edit, and it is where your changes go. To find it, open HumanityOS, go
   to **Settings**, then **Data**, and press **Open** on the line "Game data
   (modding)". (If you unpacked the game's download, it is the `data`
   folder next to `HumanityOS.exe`; some setups keep it in
   `%APPDATA%\HumanityOS\data` instead.)
3. **A model file** ending in `.glb` (or `.gltf`). If you do not have one
   yet, the game already ships with a demo model at
   `data/models/test_crate.glb`, and this guide uses it.

A few rules about the model file itself, for when you make your own:
sizes are in meters (a 2 meter crate must be 2 meters in the file), "up"
is the Y direction, and everything should be joined into ONE mesh (one
connected shape) because the game reads only the first shape in the file.
Tools like Blender (a free 3D program) export this way by default. The
full authoring notes live in `docs/game/model-pipeline.md`.

**Making metal look like metal.** A model file can carry pictures that say
how rough and how metal each spot is (Blender's "Principled" material writes
them when its Roughness and Metallic come from a picture). If yours has
them, chrome mirrors the room and enamel has a soft shine. Plain numbers
work too: a Metallic of 1, or a Roughness under 0.8, is read the same way.
If it says nothing, the whole model is drawn matt, which is right for wood
and cloth.

**Lights and glass.** A material with an Emission color glows: a dial's lit
mark, a display. A material with an Alpha under 1 is glass you see through.
A model can have several materials, each with its own look.

**Skin, cloth and clear paint** are not something a model file can ask for
yet. The game gives them to people, their clothes and the cars, from
`data/materials/surface_finishes.ron` ([Tuning numbers](/library#tuning-numbers)).

The game's own washing machine was made by a small script that runs
Blender. To read it, see `scripts/blender/models/washer.py` in the source
code.

## Step by step

We will add a new machine that uses a model. A "machine" here just means
a placeable object in your homestead.

1. Open the file `data/machines/home.ron` in your text editor. RON is a
   plain text format the game reads: names and values, grouped with
   parentheses. You can read it like a list of labeled facts. This file
   belongs to one household: the Homestead start's family. Each kind of
   home and household has its own machine file in `data/machines/` (the
   Homestead's "Just you" is `home_solo.ron`, the Cabin is `cabin.ron`;
   `data/homes/starts.ron` lists which is which), so edit the one for the
   home you play.
2. Scroll down to the `catalog:` section, the list of machine types.
   Each machine type is a block that starts with a name in quotes, like `"loom": (` and ends with `),`. Find one block and
   look at it for a moment so the shape feels familiar.
3. Copy a whole block, from its `"name": (` line down to its closing `),`
   line. Paste the copy right after the original, inside the same list.
4. Change the name in quotes on the first line. The name must be unique
   in the file. Here is a real, working block you can compare against
   (this exact entry ships with the game):

```ron
        "model_test": (
            shape: "box",
            size: (1.0, 1.2, 1.0),
            color: (0.75, 0.55, 0.25),
            label: "Model test crate",
            category: "Machines",
            stats: [
                (
                    kind: "progress",
                    value: "GLB pipeline demo",
                    status: "ok",
                ),
            ],
            power: None,
            ports: [],
            storage: [],
            auto_recipe: None,
            container_type: None,
            model: Some("models/test_crate.glb"),
        ),
```

5. Change one field at a time, saving after each change. Start with
   `label` (the name players see), then `size` (width, height, depth in
   meters), then `color`.
6. The important line is the last one: `model: Some("models/your_file.glb")`.
   Put your model file in the `data/models` folder, then write its path
   here starting with `models/`. If you have no model yet, keep
   `models/test_crate.glb` to see the demo crate.
7. Save the file. Start the game (or restart it if it was running), open
   the construction editor, and place your new machine. It appears in the
   catalog under the `category` you chose. In the Creative and Dev play
   modes it is placed free. In the Normal play mode, placing a machine
   takes one of its item from your backpack or home storage: an item whose
   id is the machine's name plus `_0` (for `"my_crate"`, the item
   `my_crate_0` in `data/items.csv`). Without that item, the editor says
   it cannot be placed in Normal mode.

## Seeing it in the game

When you place the machine, the game draws your GLB model instead of the
plain colored box. The box is still there behind the scenes: the `shape`
and `size` fields stay as the fallback (what gets drawn if the model file
is missing or broken) and as the pick volume (the invisible region you
click to select the object). So keep `size` roughly matching your model's
real dimensions.

For the curious, here is what happens inside the game code:

- Machine models are read by `parse_gltf_model` in
  `src/assets/model_pictures.rs`: the shape, the color picture (at most
  1024 pixels on a side) and, when the file has them, the pictures of its
  roughness, metal, fine relief and glow (at most 512). The function
  `parse_gltf_mesh_textured` in `src/assets/mod.rs` reads the shape and
  the color only, and is used for decorations and trees.
- `resolve_model_path` looks for your file in the game DATA folder first
  (`data/models/...`, the tree you can edit and mod), then in that
  folder's parent (the repo root, so `assets/models/...` also works if
  you downloaded the source code).
- Machine models are wired through the `model` field on `MachineDef` in
  `crates/humanity-ship/src/machines.rs`.
- A second surface exists for scattered plants: `data/entities/decorations.ron`
  holds rows like `(model: "grass_medium_02_v1", near: "machine_id",
  count: 8, spread: 5.0)` that sprinkle plant models from
  `assets/models/plants/` near a machine. Those plant files are listed in
  `assets/models/plants/manifest.json` and prepared with
  `node scripts/repack-plant-gltf.js --split`. Textured plants render
  through a special sun-lit, see-through-edges material (search
  `src/engine/world_load.rs` for "Type 19: textured mesh").
- Not everything takes models yet: vehicle kits in
  `data/vehicles/kits.ron` do not have the `model` field so far. The trees
  you see on planets are species rows in `data/vegetation/trees.ron`,
  whose `model` field names a model folder under `assets/models/plants/`
  (or is left empty for a tree the game builds from the row's numbers).

## If something goes wrong

- The game is forgiving. If a model file is missing or broken, the game
  skips it and draws the fallback box instead of crashing. Check the log
  (`game.log` in `%APPDATA%\HumanityOS\logs`, or in the `logs` folder
  beside the app if you keep everything beside it) for a warning line
  naming your file.
- If your new machine does not appear at all, the text file itself
  probably has a typo (a missing comma or parenthesis). The game then uses
  none of it: a save it cannot read while it runs changes nothing, and a
  file it cannot read when it starts is set aside for the copy built into
  the program, so the home keeps its other machines. A message at the
  corner of the screen names the file, the line and what is wrong, and
  **Settings > Data** lists it. Compare your block character by character
  against the example above.
- If you work from a copy of the source code (with Rust and Node
  installed), `just validate-data` checks the data files in that copy, not
  your game's data folder. Its first run takes minutes because it builds
  the program.
- Still stuck? Undo your change (delete your new block), save, and
  restart. The game returns to normal, and you can try again.

## Field reference

One line per field, in plain words:

- `shape`: the fallback form, usually `"box"`.
- `size`: width, height, depth in meters, like `(1.0, 1.2, 1.0)`.
- `color`: red, green, blue amounts from 0.0 to 1.0 for the fallback box.
- `label`: the name shown to players in the game.
- `category`: which catalog group the machine appears under.
- `stats`: little status lines shown on the machine's info card; each has
  a `kind` (what it is), a `value` (the text), and a `status` (like `"ok"`).
- `power`: electricity use; `None` means it needs no power.
- `ports`: connection points for pipes or wires; `[]` means none. A machine
  that takes metal beads by pipe, as the printers do, has
  `[(utility: Beads, dir: In, label: "metal beads")]`; one that gives them has
  `dir: Out`.
- `storage`: built-in storage slots; `[]` means none.
- `auto_recipe`: a recipe it runs by itself; `None` means it does not.
- `container_type`: what kind of container it counts as; `None` for none.
- `model`: the 3D model file to draw; `Some("models/file.glb")` to use
  one, `None` to draw the plain box.
