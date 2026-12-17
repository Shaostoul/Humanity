# Adding Game Data (Items, Recipes, Plants, Machines, Quests)

**Checked against the code 2026-12-11:** plant rows have 35 columns, not 26; the worked example
now adds kohlrabi (quinoa already ships, `data/plants.csv:272`); data loads through
`load_data_or_embedded`, not `AssetManager::load_csv`; the watcher moved to
`crates/humanity-core/src/hot_reload/` and live reloads are a short list in
`src/engine/hot_reload_gates.rs` (most files need a restart); `just validate-data` needs a source
checkout with cargo and Node; `data/tools/` (removed) does not exist; there are 39 schema files;
`data/entities/plants/*.ron` is read by no code.

HumanityOS is data-driven: game content lives in plain text files under `data/`, editable with a
text editor. Modding means editing these files. This doc is the contributor workflow; the rule
behind it is [docs/design/infinite-of-x.md](../design/infinite-of-x.md): **anything that can exist
more than once is a data file, not code.** No `vec![Thing::a(), Thing::b()]` literals, ever. Read
that doc's pre-ship checklist before adding any new content category.

## Formats and where things live

| Format | Used for | Examples |
|--------|----------|----------|
| CSV | Tabular databases | `data/items.csv`, `data/recipes.csv`, `data/plants.csv`, `data/creatures.csv`, `data/materials.csv`, `data/skills/`, `data/equipment.csv` |
| RON | Structured configs | `data/machines/home.ron`, `data/quests/*.ron`, `data/blueprints/*.ron`, `data/entities/*.ron`, `data/planets/*.ron`, `data/plants_visual.ron`, `data/vehicles/kits.ron` |
| TOML | Settings + catalogs | `data/config.toml`, `data/keybinds.toml`, `data/calendar.toml`, `data/sounds.toml` |
| JSON | Web-facing + big generated data | `data/glossary.json`, `data/star_systems/sol.json`, `data/i18n/`, `data/gui/navigation.json` |

`data/README.md` has the directory map. RON is Rust Object Notation, a text format close to how a
Rust struct is written.

**How a file is loaded.** The game's registries (items, recipes, plants, creatures, quests and more)
are read by `load_data_registries` (`src/engine/registries.rs:29`). Each file goes through
`humanity_core::embedded_data::load_data_or_embedded`: the data folder's copy is used when this
version can read ALL of it; if a single row cannot be read, the whole file is set aside and the copy
built into the exe is used instead, with one log line naming the file and why (BUG-163). Settings >
Data lists every file that run set aside, and why (`src/gui/pages/settings/data_folder.rs:13-14`),
so a modder whose edit "did nothing" looks there first.

The built-in copies are `include_str!` of the checkout's own files
(`crates/humanity-core/src/embedded_data.rs`), so editing an existing file needs no Rust change:
the next build embeds it. A **new** data file has to be added there in three places (its constant,
the `get_embedded` match, and `EMBEDDED_KEYS`; a unit test fails when `EMBEDDED_KEYS` names a
file the match does not return). CSV
parsing (`humanity_core::data_parse::parse_csv`) skips `#` comment lines and blank lines and maps
columns by the header row, which is why every CSV opens with a documented column legend: keep that
convention.

**Which data folder the game reads.** A build run from a checkout reads the checkout's own `data/`;
an installed game reads its per-user data folder (`%APPDATA%\HumanityOS\data` on Windows), and a
portable or zip copy reads `data/` beside the exe. The detail, and what an update does to an edited
file, is in [config-and-data-folders.md](../design/config-and-data-folders.md).

## Schemas and validation

- `schemas/*.toml` (39 files) document each data format: `schemas/item.toml`,
  `schemas/recipe.toml`, `schemas/plant.toml`, ... Read the relevant schema before adding rows, and
  update it in the same commit if you extend a format. A schema is a reference document: apart from
  `schemas/how_to.toml` (checked by `src/how_to/check.rs`), no code checks a data file against its
  schema, so keeping it true is your job.
- **`just validate-data`** (`Justfile:487-490`) is the data gate. It runs three things:
  `node scripts/build-how-to.js --check`, `node scripts/gen-navigation.js --check`, and the
  workspace's library tests whose names contain `registry`, `parses`, `data_is_wired`, `shipped`,
  `from_csv`, `from_ron` or `xp_curve` (through `scripts/lib-tests.js`, which is `cargo test --lib`
  for every workspace member). Those tests parse the shipped files and check cross-references, for
  example `every_shipped_plant_resolves_a_harvest_item`
  (`crates/humanity-systems/src/farming/mod.rs:3976`).
  - It needs a **source checkout with the Rust toolchain and Node**: it is a cargo test run, so the
    first run compiles the workspace (minutes); later runs are quick.
  - It checks the **checkout's** `data/`, never an installed game's data folder. A modder with only
    the installed game cannot run it; Settings > Data is their check.
  - What each gate covers, in full: [checks-and-lints.md](../contributor/checks-and-lints.md).
- Full check before pushing Rust: `just verify`.

## Hot reload: live, or restart?

One file watcher watches the data folder (`crates/humanity-core/src/hot_reload/watcher.rs`), and
once a frame `src/engine/hot_reload_gates.rs` rebuilds what a short list of files drive. A change to
any other file is logged (`Hot-reload: <path>`) and then ignored until the thing that reads it reads
it again, which for most files is the next start. The full table, family by family, is
[docs/design/hot-reload.md](../design/hot-reload.md). For the files this guide touches:

| File | Saved while the game runs |
|------|---------------------------|
| `data/plants_visual.ron` | **Live**: every procedural plant regenerates next frame (`hot_reload_gates.rs:37-43`) |
| `data/planets/*.ron` | **Live**: planet defs re-read, surface meshes rebuilt (`hot_reload_gates.rs:27-36`) |
| `data/plants.csv`, `items.csv`, `recipes.csv`, `creatures.csv`, `quests/*.ron`, `blueprints/basic.ron`, `entities/*.ron` | **Restart.** Read at start (`engine_boot.rs:157`) and once more at the first world entry of a run (`world_load.rs:466`), never again |
| `data/machines/home.ron` | **Restart** (read at start, `engine_boot.rs:126`) |
| `data/sounds.toml` | On first use of the sound data; on every use with the Dev page's "Turn off all reuse" on |

To make another file reload live, add a gate in `src/engine/hot_reload_gates.rs` (its own comment:
"a new gate is added here, not in lib.rs"); hot-reload.md, "Adding a gate", shows the pattern.

## ID naming conventions (observed in the shipped CSVs)

- snake_case everywhere: `vegetable_tomato_0`, `grain_wheat_0`, `t_shirt_0`.
- **The `_0` suffix = default style/variant** (documented in the `data/items.csv` header). Future
  visual variants of the same logical item count up: `_1`, `_2`. New items should carry `_0` from
  day one.
- Category prefixes on item ids (`vegetable_`, `grain_`, `fruit_`, `seed_`) keep the namespace
  readable; plant ids themselves are bare (`tomato`, `wheat`) because the CSV is already the plant
  namespace.
- Cross-references are by id string: `plants.csv`'s `harvest_item` column points at an `items.csv`
  id (checked by the test named above); planting outside Creative uses up one `seed_<plant id>_0`
  item (`crates/humanity-systems/src/farming/mod.rs:1852`). `companion_plants` and `adverse_plants`
  are colon-separated plant ids that no code reads and no test checks (`schemas/plant.toml` marks
  them `engine = false`).

## Worked example: adding a new plant end to end

Say we add kohlrabi, which `data/plants.csv` does not have yet.

**The numbers below are illustrative.** They were copied from the neighbouring brassica rows
(cabbage, turnip) to show the shape of a row, not looked up. Before shipping a real row, source
every figure (the file's header names USDA, FAO and university extension services; the
per-column rules and sourcing notes are in `schemas/plant.toml`). The game teaches real skills, so
an unsourced number is a bug.

1. **The agronomy row.** Add a line to `data/plants.csv` following its header legend. The header
   row (`data/plants.csv:137`) has **35 columns**: id, name, description, type, growth_days,
   water_liters_per_day, nutrient_n/p/k, ph_min/max, temp_min/max_c, humidity_min/max,
   yield_min/max, growth_stages (colon-separated), seasons, seed_value, harvest_value,
   skill_required, seed_source, companion_plants, adverse_plants, harvest_item, needs_light,
   n_fixed_pct, removal_n/p2o5/k2o_g_per_kg, area_per_plant_m2, dli_min, dli_target,
   dli_saturation. The last nine may be left blank: the loader treats a blank as "not sourced" and
   falls back (`PlantRow` and the `parse_*` helpers in `crates/humanity-systems/src/farming/mod.rs`).
   No commas inside a cell, since the file is plain comma-separated.

   ```
   kohlrabi,Kohlrabi,Swollen-stem brassica eaten raw or cooked - a quick cool-season crop,vegetable,55,0.2,0.12,0.05,0.10,6.0,7.5,7,24,0.50,0.80,1,1,seed:sprout:leaf_growth:stem_swell:mature,spring:fall,3,8,1,store:trade,,,vegetable_kohlrabi_0,true,,,,,,,,
   ```

   `yield_min` and `yield_max` count items of `harvest_item` per plant (here one stem each), not
   kilograms; read the `yield_min` legend before choosing them.

2. **The harvest item and the seed.** `harvest_item` names `vegetable_kohlrabi_0`, so add it to
   `data/items.csv` (11 columns: id, name, category, subcategory, base_material, weight_kg,
   stack_size, durability, description, content_class, volume_l), and add `seed_kohlrabi_0` so the
   plant can be sown outside Creative. Model both on the turnip rows (`vegetable_turnip_0`,
   `seed_turnip_0`).

3. **The visual recipe.** Add a `"kohlrabi"` entry to `data/plants_visual.ron`. This is the full 3D
   appearance, no model file needed: `crates/humanity-terrain/src/plant_mesh.rs` turns the numbers
   into a procedural mesh at any growth stage (forms: `rosette | herb | vine | tree | bulb |
   bromeliad`; an unknown form falls back to rosette). Without an entry the plant still renders, as
   a generic rosette or herb varied by its id (`generic_visual`, `plant_mesh.rs:84`). Copy a nearby
   entry and tune `height_m`, colours, `flower_at`/`fruit_at`. This file reloads live: save it with
   the game running and the plants regenerate.

4. **Optional: its food value.** For the food loop to count its calories, add a row to
   `data/food/crop_nutrition.ron` with a sourced figure (the file's header explains its USDA
   FoodData Central basis); a crop without one is left out of computed food
   (`crates/humanity-systems/src/grow_machines.rs:421`).

5. **Optional recipes.** Rows in `data/recipes.csv` to cook or preserve it (inputs and outputs as
   `item_id:count`, separated by `|`).

6. **Optional photoscanned model.** Only for hero visuals, see
   [adding-3d-models.md](adding-3d-models.md); the procedural path is the default and covers
   gameplay.

7. **Validate and see it.** Run `just validate-data`. Then restart the game (plants.csv and
   items.csv are not reloaded live), plant one in a grow machine and watch it grow. If the plant is
   missing entirely, open Settings > Data: a row the loader could not read sets the whole
   `plants.csv` aside for the built-in copy, which does not have your plant. If it shows but looks
   like a generic rosette, your `plants_visual.ron` key does not match the CSV id.

Note: `data/entities/plants/*.ron` (two files, `plant_001.ron` and `tomato.ron`, per-stage NPK ppm)
is embedded and copied into the data folder, but no code parses it today (checked 2026-12-11), so
adding one changes nothing in the game.

## Other content types, same shape

- **Machines**: a row in `data/machines/home.ron` (primitive `shape`/`size` plus optional `model:`
  GLB). Placeable via the construction catalog.
- **Quests**: RON chains in `data/quests/` (`tutorial.ron`, `farming.ron`, ...); any other file a
  modder drops in that folder is read too (`QuestRegistry::load`, `registries.rs:144`).
- **Creatures**: `data/creatures.csv` + `schemas/creature.toml`.
- **Blueprints/construction**: `data/blueprints/*.ron`.
- **Celestial bodies**: their own pipeline, see [adding-planets-celestial.md](adding-planets-celestial.md).
- **Sounds**: `data/sounds.toml`, see [adding-sounds-music.md](adding-sounds-music.md).

## The rules that gate a merge

1. Infinite-of-X checklist passes (no hardcoded content arrays in code).
2. Schema updated if the format changed; `just validate-data` green.
3. Ids follow the conventions above; cross-references resolve.
4. Real-world numbers sourced honestly (this project teaches real skills).
5. No compatibility shims for old formats pre-launch: when a format must change, change it outright
   (operator directive, 2026-06-30, see CLAUDE.md).
