# Crafting: recipes, hand tools, grades and the craft queue

<!-- planned files: data/recipes/ -->

**Status (2026-12-11):** built. The recipe file reaches the crafting system since v0.323 (before
that it was loaded and thrown away, `crafting/mod.rs:123-124`); automated machines since v0.663;
vehicles rolled out onto a factory pad since v0.679; the volume check on results since v0.727; the
station check since v0.749; craft batches kept in the save since 2026-09-25; hand tools, quality
grades, station power and tap water since 2026-09-26; machines working through the time away since
2026-09-27; hand crafts drawing on home storage (BUG-147) and machines never taking from the
backpack (BUG-150) since 2026-10-04; a machine's own feed vessel since 2026-10-20; cooking and
preserving procedures since 2026-11-21; each machine's state as facts since 2026-11-28; the Crafting
page folded into Inventory as its Crafting column, the recipe book, on 2026-12-19
([top-menu-and-game-pages.md](top-menu-and-game-pages.md) section 8). Planned:
section 7. Dormant: half the fields of `schemas/recipe.toml`, and `ManufacturingSystem` (section 6).
**Code:** `crates/humanity-systems/src/crafting/` (`mod.rs`, `tools.rs`, `quality.rs`,
`home_store.rs`, `away.rs`, `auto_lines.rs`); the engine's bridges in `src/engine/`; the recipe book in
`src/gui/pages/crafting.rs` (`draw_column`, Inventory's Crafting column). **Data:** `data/recipes.csv` (schema `schemas/recipe.toml`),
`data/crafting/tools.ron`, `data/crafting/categories.json`, `data/manufacturing.ron`
(`quality_levels`), `data/items.csv`, `data/containers/fluids.ron` (`tap`), and the `auto_recipe` and
`auto_keep` fields of `data/machines/*.ron`. **Related:** [the modder's recipe guide](../user/creating/recipe.md),
[home-machines.md](home-machines.md) (how the machines run), [cooking.md](cooking.md),
[preserving.md](preserving.md), [skills.md](skills.md), [offline-progression.md](offline-progression.md),
[companion-play.md](companion-play.md), [game-economy.md](game-economy.md),
[world-save-format.md](world-save-format.md).

## 1. What it is for

Crafting turns items into other items: rock into iron, planks and nails into a
chest, flour and water into bread, parts into a rover. It is the middle of the game's loop, between
gathering (farming, mining, foraging, the trading post) and using or selling what was made.

There are two ways to craft, and one system runs both:

- **A hand craft.** The player presses Craft in Inventory's Crafting column. The recipe's inputs come out of
  the backpack (and, at home, out of home storage), the craft runs for its time, and the result goes
  into the backpack. A hand craft can need a **station** (a machine placed in the home, such as a
  stove or a forge) and **hand tools** (a hammer, a saw), and what it makes can come out at a
  **grade** (defective to masterwork) set by the crafter's skill.
- **An automated machine.** A home machine whose data names an `auto_recipe` (the grain mill, the
  sawmill, the refinery) keeps running that one recipe by itself against **home storage** (the Barn's
  crates, garage bags, trunks and chests built in the home: the "organize layer" of the Inventory
  page), and rests once it has `auto_keep` of its product on hand. The machine is its own station and
  its own tool, and needs no skill.

Every completed craft trains the recipe's skill, counts for quests, and can be sold at the trading
post ([game-economy.md](game-economy.md)).

## 2. How it works

### 2.1 Loading the recipes

`load_data_registries` (`src/engine/registries.rs:29`) reads, in this order: the grades
(`quality::load`, from `data/manufacturing.ron`), the tool rules (`tools::load`, from
`data/crafting/tools.ron`), then `RecipeRegistry::from_csv` (`crafting/mod.rs:125`) with
`with_tools` (`:162`) into the DataStore under `recipe_registry`. It runs at startup
(`src/engine/engine_boot.rs:157`) and again the first time the 3D world opens in a run
(`src/engine/world_load.rs:466`; `world_loaded` is never set back, so leaving and re-entering re-reads
nothing). An edited recipe file made before the world first opens reaches the crafting system when it
opens; after that it needs a restart. Every file goes through `embedded_data::load_data_or_embedded`: the data folder's copy
when this version can read all of it, else the copy built into the exe, with one log line (BUG-163).

`from_csv` uses the shared CSV reader (`humanity_core::data_parse::parse_csv`: `#` lines are
comments, columns are matched by the header). `Recipe::parse_ingredients` (`:64`) reads
`item:qty|item:qty`; a missing quantity is 1, and one that is not a whole number is 1 with a line in the
log. **An item id that ends in `_g` is a material counted in grams** (`steel_beads_g:3500` is 3.5 kg;
`crates/humanity-core/src/amount.rs`, which also words every amount a person sees, with its web copy
`web/shared/amount.js`), and every other id is counted each. An empty `station_required` means "by hand".

The recipe book keeps its own list, `GuiState.acting.craft_recipes`, read by
`load_crafting_recipes` (`src/gui/loaders.rs:1129`) from the same file once at startup
(`engine_boot.rs:148`); see section 6.

### 2.2 A hand craft, step by step

The page's Craft button sets `GuiState.acting.pending_craft_recipe`; once a frame
`frame_sim_requests::carry` (`src/engine/frame_sim_requests.rs:21`) moves it into the DataStore slot
`craft_request` (one recipe per frame). `CraftingSystem::tick` (`crafting/mod.rs:883`) finds the
player (the first entity with an `Inventory` and `Controllable`), queues the request, and checks it
the same tick (`:1272`):

1. **Unknown recipe:** logged and dropped.
2. **Skill gate** (`meets_skill_requirement`, `:862`): recipes at `skill_level` 0 or 1 are always
   allowed (otherwise a skill with no level-0 recipe could never be trained); from level 2 up, the
   crafter's level in `skill_required` must reach it. An entity with no `PlayerSkills` (a bot) is
   never blocked. This is the authoritative check; the page only greys the button.
3. **Station gate** (skipped in creative mode): the station id loses its `_0` to give a machine type
   (`stove_0` to `stove`), which must be in the `placed_machine_types` set; with no set (headless
   runs, no home) the gate stays open. Then power: a station with an electrical role needs at least
   one of its machines powered, counting only the machines where the player is, the home aboard or
   the planet build site they stand in (`station_unpowered_at`, `:640`). A station with no power role
   (a workbench) is never asked.
4. **Inputs** (skipped in creative mode): `plan_inputs` (`:552`) splits each input with
   `home_store::Draw::of`: the backpack first, then home storage, then, for a measure of tap water,
   the home's tanks. Home storage and the tanks count only at the player's own home aboard
   (`HomeStore::here`, `home_store.rs:85`): not on a planet's ground, not in open space, not as a
   guest on a shared ship (`not_here_reason`, `:136`, returns a word key for each). Anything short
   refuses the craft with a notice that names the shortfall.
5. **Hand tools** (skipped in creative mode): every tool the recipe needs must be in the backpack,
   or, for a tool kept at home (a canner), in home storage where it counts.
6. **Room for the result:** `outputs_fit` (`:723`) checks the backpack by volume, and by slots only
   for items with no volume; vehicle outputs need no room. When the result does not fit and home
   storage cannot take it, the craft is refused before anything is spent, with advice that works
   (a result bigger than the whole backpack says to craft it at home).
7. **Spend:** `consume_inputs` (`:569`) takes from the backpack and home storage (the engine takes the
   same out of the placed containers after the tick, `engine::stock_piles::take_consumed_home_stock`);
   tap water is drawn from the tanks (`fluids::draw_from_tanks`). Each tool loses one use
   (`Inventory::wear_item`); a tool whose uses reach its life breaks, with a notice.
8. **Cooking and preserving:** a dish's doneness or a preserving procedure's result is decided now,
   from the heat, time or method the card on the page chose (`cooking::start`, `preserving::start`).
   The models are [cooking.md](cooking.md) and [preserving.md](preserving.md).
9. **Start:** a recipe with `craft_time_sec` of 0 or less delivers at once; any other joins the queue
   as an `ActiveCraft` (`:449`).

**Creative mode** (free resources) skips steps 3 to 7. It comes from the play mode: the Dev and
Creative modes allow it, and in Normal the frame forces it off every frame
(`frame_sim_requests.rs:187-200`).

### 2.3 The queue

The queue is one list inside the system (`CraftingSystem::active_crafts`, `crafting/mod.rs:528`).
Hand crafts do not wait for one another: each one that passes the checks starts its own timer.

- **Time.** Timers run on game time (`time::scaled_dt`, the time-speed setting), so a craft at 10x
  finishes ten times sooner in wall-clock seconds.
- **Power holds.** A machine's batch stops while its own machine is unpowered; a hand craft stops
  while no machine of its station type is powered (`station_unpowered`, `:617`). One notice each,
  and the timer carries on when power returns.
- **Nothing is lost.** A finished craft whose result does not fit, and that home storage cannot
  take, waits at zero with one notice until there is room (`:1586-1627`).
- **Delivery** (`deliver_outputs`, `:1753`; `deliver_goods`, `:1799`): an output the vehicle-kit
  registry resolves as an assembled vehicle spawns as a `Vehicle` entity on a pad lane in front of
  the crafter (3 m out, lanes 3.5 m apart, 12 lanes, a lane counted free when no vehicle stands in it,
  `free_pad_lane`, `:1726`). A machine's other outputs go on the `home_stock_outputs` channel, which
  `engine::stock_piles::receive_machine_outputs` (`src/engine/stock_piles.rs:235`) files into the
  home's storage zone (the Barn). A hand craft's go into the backpack with their grade, and what the
  backpack cannot take goes to home storage with its grade (`home_store::HAND_MADE_TO_STORAGE`).
- **Credit** (`credit_craft`, `:832`): skill practice for `skill_required`, a base of
  `10 + 5 x skill_level` weighed by the recipe's difficulty against the crafter's level and by the
  grade
  (`skills::award_practice`, [skills.md](skills.md) section 3); a `craft_<recipe>` quest event and one
  make-event per unit made; a hammer sound for a craft finished in session. A burnt dish gives the
  practice but no quest credit, and its food outputs are lost.
- **Station watts.** A station draws its `StationLoad::active_watts` while a craft runs on it and
  `idle_watts` otherwise (`:1659-1690`).
- **For the save.** Every tick the system copies its list into the DataStore slot
  `active_crafts_export` as `CraftSave` values (`:413`), which the save reads; a load hands batches
  back through `restore_active_crafts` ([world-save-format.md](world-save-format.md)). Loading a save
  onto a running world raises `abort_active_crafts`, and the system drops what was in flight before
  taking the saved batches, so a rewound backpack cannot also receive the old batch's result.

### 2.4 Grades

`data/manufacturing.ron`'s `quality_levels` holds six grades, worst first, each with a score band, a
price multiplier, a durability multiplier and whether a vendor buys it:

| Grade | Score band | Price x | Durability x | Sold |
|---|---|---|---|---|
| Defective | 0.00 to 0.20 | 0 | 0 (breaks on first use) | no |
| Poor | 0.20 to 0.40 | 0.4 | 0.5 | yes |
| Standard | 0.40 to 0.60 | 1.0 | 1.0 | yes |
| Good | 0.60 to 0.80 | 1.5 | 1.3 | yes |
| Excellent | 0.80 to 0.95 | 2.5 | 1.8 | yes |
| Masterwork | 0.95 to 1.00 | 5.0 | 2.5 | yes |

`quality.rs` grades only **durable** goods (items with an `items.csv` durability: tools, weapons,
clothing, furniture); materials and food stay ungraded so a stack of planks never splits six ways.
A hand craft's score is `skill_factor + roll x 0.2 - 0.1`, clamped to 0..1 (`score`, `:152`), where
the skill factor runs from 0.45 at level 1 (`BEGINNER_FACTOR`, a design choice the module says is
not measured) to 1.0 at the level the skill's Master stage starts (`skill_factor`, `:141`), and the
roll comes from the system's seeded random stream (`sim_seed::CRAFTING`, BUG-333). Automated machines
turn out standard goods: the engine stamps a durable machine product with `standard()` when it files
it (`stock_piles.rs:250-256`). `ItemStack::quality` stores the grade as its index plus one; 0 means
ungraded. For food the same byte carries a dish's or a jar's state instead
(`cooking::craft_grade`).

A grade changes how long a tool lasts (`QualityLevels::durability`, `:88`) and what the trading post
pays (`price_multiplier`, `:98`, capped by the parts price: [game-economy.md](game-economy.md)).

### 2.5 Automated machines

A home machine whose data has `auto_recipe` is spawned with an `AutoRefine` component
(`humanity_core::ecs::components`, recipe id plus the optional `keep`); which machines exist and how
they are powered is [home-machines.md](home-machines.md). Each tick, for each `AutoRefine` machine
that has no batch running and is not `SwitchedOff` (`crafting/mod.rs:1092-1270`):

1. It looks for each input in its own feed vessel (`containers::vessel_units`: the refinery's drum of
   crude oil), in home storage (the `home_stock` map the engine mirrors from the placed containers
   before the tick) and, for tap water, the tanks. **Never the backpack** (BUG-150: the sawmill used
   to saw the logs the player had just stocked for a raft).
2. It rests when it already has `keep` of its first output on hand, counting the backpack and home
   storage together (counting is not taking).
3. A vehicle recipe also needs a free pad lane.
4. Then it spends, feed vessel first, then home storage, then tank water, and starts a batch whose
   crafter is the machine and whose `machine_id` is its `MachineInstanceId` (the entity changes at
   every respawn; the id does not).

A machine always uses real inputs, even in creative mode (creative turned machines into item
printers from the title screen, review of 2026-07-01), and each start re-checks the current stock so
two machines sharing an input cannot both spend it.

Each machine's state is decided once per tick as an `auto_lines::AutoLine` (working with a
percentage, starting, waiting for a named input, resting at its keep target, pad full, inventory
full, no home, unknown recipe, switched off), published under `auto_lines::LINES_KEY` for the Your
home page, with the English line made from it in `auto_craft_status` for the Avatar page's factory
lines. What a person sets on a machine (its recipe, keep target and switch) goes through
`home_actions` and is saved as `machine_settings` ([companion-play.md](companion-play.md)). What a
machine's vessel holds is kept across restarts by `machine_levels.rs`, so the refinery's drum is
still full after a restart.

### 2.6 The time away

When a save is loaded, `save_load::resume_home` hands the automated machines the game seconds the
player was away as an `away::AwayWork` (`crafting/away.rs:52`: the seconds, each machine's batch in
flight at the save, the home's spare power, the drone's hauls). On the first tick that the machines
exist and home storage is present, `run_away` (`:307`) runs them through it before the session
starts anything:

- It is event driven: it jumps from one moment something changes to the next (a batch finishing, ore
  landing, enough spare power for a waiting machine), and applies the session's start rules at each.
- Inputs are what was really there at that moment: home storage, what an earlier batch made, drone
  ore only from the moment it landed, tap water. Never the backpack.
- An electric machine works only on power the home could spare: the Usage meter's day average of
  what the home makes less what it uses (`day_power_balance`, `:87`), each machine charged what it
  really drew over its last game day, or the ship reactor's feed in the Station-supplied mode. A home
  that does not cover its own day runs no electric machine while away, and says so.
- A batch still running when the time runs out stays in the queue, where the player finds it. At most
  200,000 batches run in one return (`MAX_AWAY_BATCHES`, `:48`), a bound for broken data only.
- The player gets one notice: what the machines made, and which sat idle for want of power.

Hand crafts in flight at the save count down by the time away (`save_load::restored_crafts`) and
deliver on the first tick. The whole offline model is [offline-progression.md](offline-progression.md).

## 3. Data and modding

The step-by-step guide for adding a recipe is [docs/user/creating/recipe.md](../user/creating/recipe.md);
this section is the reference.

**`data/recipes.csv`** (393 recipes on 2026-12-11). One row per recipe; the system reads these
columns (`RecipeRow`, `crafting/mod.rs:176`):

| Column | Meaning |
|---|---|
| `id` | Unique key. A second row with the same id replaces the first (`tests/recipe_sources_lint.rs` refuses duplicates). |
| `name` | Display name. |
| `category` | Groups the recipe under a kind in the recipe book's kind picker; also matched by tool rules. Each category must sit in exactly one leaf of `data/crafting/categories.json`. |
| `inputs`, `outputs` | `item_id:qty` pairs joined by `|`. Ids are `data/items.csv` ids; one that ends in `_g` is counted in grams. An output may have a part (`gold_beads_g:0.16`): the part under one is kept until it makes a whole one (2026-12-22). |
| `craft_time_sec` | Game seconds. 0 or less is instant. |
| `station_required` | A machine's item id (`smelter_0`); its type is the id without `_0`. Empty: by hand. |
| `skill_required`, `skill_level` | The skill it trains (a `data/skills/skills.csv` id) and the level needed; 0 and 1 are free. |
| `description` | Shown on the page; the system does not read it. |

`schemas/recipe.toml` also documents `byproducts`, `xp_reward`, `power_required_watts`,
`temperature_required_c`, `failure_chance` and a `data/recipes/` folder of TOML recipes. **None of
these is read.** Byproducts are written as ordinary extra outputs instead (slag, wood ash, sawdust),
held to their sources by `tests/byproduct_use_lint.rs`; station power comes from the machine's data,
not the recipe.

**`data/crafting/tools.ron`** (`ToolRules`, `tools.rs:37`): `rules` give tools by station and,
optionally, category (the first match wins; recipes made by hand match none); `recipes` lists a
recipe's tools outright, overriding the rules (`[]` for none); `at_home` names tools kept in home
storage (the two canners). A recipe that makes a tool never needs that tool, so the first one can be
made. A tool's life is its `items.csv` `durability`.

**`data/manufacturing.ron`**: only `quality_levels` is read by crafting (section 2.4). The file's
header says it is "hot-reloadable"; it is read with the other registries, at startup and on world
entry.

**`data/machines/*.ron`**: a machine's `auto_recipe` (a recipe id) and `auto_keep` (how many of its
first output to keep on hand). Shipped: the fuel refinery (`refine_crude`), grain mill
(`grind_flour`, keep 20), sawmill (`saw_planks`, keep 40), refinery (`refine_rock`), vehicle assembler
(`assemble_rover`, keep 1) and workbench (`craft_hammer`, keep 2) in `home.ron`; the refinery and
workbench in `home_solo.ron`. A machine whose row says `works_as: ["smelter"]` runs that station's
recipes too, which is how the refinery took the smelter's place.

**`data/asteroids/rock.ron`** (2026-12-22, [ore-to-parts.md](ore-to-parts.md) section 4): the refinery's
recipes. They are worked out from the table, not written in `recipes.csv`: one a kind of rock, one with
the light metals too, and `refine_rock`, which is whichever of them has rock on hand (`Recipe::one_of`;
the batch takes the real one's name when it starts). `crates/humanity-systems/src/refining.rs`, hours by
the Machine speed setting (`Pace`).

**`data/containers/fluids.ron`** `tap`: which items are a measure of tap water, drawn from the tanks.

**When an edit takes effect:** recipe, tool and grade edits reach the crafting system when the world
first opens in a run, if made before that, and otherwise after a restart; the recipe book's list only
on the next start (section 6). The website's read-only
recipe browser reads `data/recipes.json`, made by `node scripts/gen-recipes-json.js`; the test
`the_web_mirror_names_the_same_tools` (`tools.rs:138`) fails when it is stale.

**Safe to change:** quantities, times, stations, skills, tools and grade numbers. Check with
`just validate-data`. Adding an input that nothing in the game gives the player fails
`tests/recipe_sources_lint.rs`; a recipe that sells back for more than it costs at the trading post
fails the economy checks ([game-economy.md](game-economy.md) section 5).

## 4. Interfaces

- **Registered** in `src/engine/sim_boot.rs:377` (`CraftingSystem::new()`); its channels are put in
  the DataStore by `crafting::register` (`crafting/mod.rs:439`, called at `sim_boot.rs:191`):
  `active_crafts_export`, `restore_active_crafts`, `away::AWAY_WORK` and
  `home_store::HAND_MADE_TO_STORAGE`.
- **Reads from the DataStore:** `recipe_registry`, `item_registry`, `quality_levels`,
  `skill_registry`, `fluid_table`, `vehicle_kit_registry`, `creative_mode`, `craft_request`,
  `cheat_stock_materials`, `placed_machine_types`, `stations_where`, `home_storage_here`, `home_stock`,
  `abort_active_crafts`, `game_time`.
- **Writes:** `home_stock_outputs` and `home_stock_hand_made` (filed by the engine after the tick),
  `auto_craft_status` and `auto_craft_lines`, `xp_grants` (through skills), `quest_events`,
  `sfx_events`, `player_notices` and the replies of `crate::notices` (a refusal is a reply shown at
  once; a craft finishing in time is the world's own line, BUG-258).
- **Engine:** `frame_sim_requests::carry` (the Craft button, the cooking and preserving cards, Dev's
  stock button); `stock_piles` (the `home_stock` mirror before the tick, taking what was spent and
  filing what was made after it); `save_load` (the save and the time away).
- **Pages:** Inventory's Crafting column (`src/gui/pages/crafting.rs` `draw_column`, with `cooking_panel.rs` and
  `preserving_panel.rs`), the Avatar page's factory lines (drawn by `src/gui/pages/inventory.rs`), the Your home page.
- **Dev tooling:** the Cheats page's "Stock all materials" (Dev mode with the cheats switch on; on Crafting until 2026-12-11) puts a full
  stack of every recipe input in the backpack; the dev IPC's `{"stock":"1"}` does the same
  (`src/engine/ipc.rs:1438`).

## 5. Rules that must stay true

- **A machine never takes from the backpack** (BUG-150). Held by
  `machine_inputs_tests::the_sawmill_saws_the_stored_logs_and_leaves_the_carried_ones_alone` and
  `through_the_time_away_the_machines_leave_the_backpack_alone`.
- **Nothing is spent for a craft that cannot finish, and nothing finished is thrown away.**
  `a_craft_with_no_room_is_refused_before_spending_anything`,
  `a_finished_craft_waits_for_room_instead_of_being_discarded`,
  `full_inventory_blocks_batch_start_without_consuming`.
- **Automation uses real inputs, in every mode, once.** `creative_mode_does_not_let_machines_print_items`,
  `two_machines_sharing_inputs_cannot_duplicate`, `in_flight_batch_survives_a_restart_without_doubling_up`,
  `world_rewind_aborts_in_flight_batches`.
- **A batch belongs to its machine by id, not entity.** `machine_despawned_mid_batch_still_delivers_to_home`,
  `a_restored_batch_holds_on_its_own_machines_power`.
- **Every tool a recipe needs can be had** (sold, in a start's kit, in a home's storage at the start,
  or made with tools that can be had): `tools::tests::every_required_tool_can_be_had`. Tools kept at
  home start at home: `the_tools_kept_at_home_start_at_home`.
- **Every recipe can be reached** from the game's real sources, and every category has a leaf in the kind picker:
  `tests/recipe_sources_lint.rs`. **Every byproduct is used and no recipe makes mass or multiplies an
  item:** `tests/byproduct_use_lint.rs`. **Every `skill_required` is a real skill:**
  `skills::skill_tests::every_recipe_skill_is_a_real_skill`.
- **The time away makes only what the stock and the spare power allowed:** `away_tests` (keep targets,
  drone ore from its landing, power the home could spare, the batch in flight at the save).
- **Grades:** `quality::tests` (bands cover 0 to 1, a beginner makes poor to standard work, a master
  good or better; defective breaks on first use and is not sold).

## 6. Limits and known gaps

- **The recipe book's queue is a picture, not the system's queue.** Pressing Craft adds a local
  progress bar timed in wall-clock seconds (`crafting.rs:899`, advanced in `draw`, `:92-106`; the
  code calls it "just a visual progress indicator"). It ignores the time speed, keeps running while
  the real craft is held for power or waits for room, ends when its own timer does, and would show a
  bar for a craft the system refused (the page checks ingredients, tools, skill, station, power and
  room first, from its own copies, so this is rare). Nothing on the page reads
  `active_crafts_export`. Not logged in BUGS.md as of 2026-12-11.
- **The page reads the recipe file itself, once.** `load_crafting_recipes` duplicates the registry's
  load and runs only at startup, so a recipe added after the game started but before the world first
  opens reaches the crafting system but appears on the page only after a restart.
- **One craft request per frame.** `craft_request` holds one recipe id; a second request in the same
  frame replaces the first.
- **Hand crafts hold for power by station type, not place.** The start check counts only the stations
  where the player is; the hold check during the craft (`station_unpowered`) counts any machine of
  that type anywhere.
- **The crafting system's notices are English** built in shared code that also compiles into the
  server (PRIORITIES TIER 0, NOW item 3); only `not_here_reason` returns a word key so far.
- **Every vehicle is built at the general workbench:** 30 of the 34 vehicle recipes name
  `workbench_0` on 2026-12-11.
- **A graded tool loses its grade and wear when equipped** and taken off again (BUG-475, open; the fix
  is loadouts rung 1, [loadouts.md](loadouts.md)).
- **A tool used from home storage is not worn** (preserving rung 2 will wear it there).
- **The schema promises more than the code reads** (section 3), and `ManufacturingSystem`
  (`crates/humanity-systems/src/manufacturing.rs`) is registered (`sim_boot.rs:389`) but nothing
  spawns the `ProductionFacility` entities it drives, so it does nothing; the rest of
  `manufacturing.ron` (production stages, assembly configs, waste products, pipelines) is read by
  nothing else. Its loader also looks for `assembly_lines` where the file says `assembly_configs`.
- **Smaller data gaps** (PRIORITIES, "Economy and crafting follow-ups", 2026-10-04, rechecked
  2026-12-11): a sterile
  bandage recipe yields 8 against the plain one's 5; `herbal_tea_0` and `brass_key_0` are named by
  data (`lock_types.ron`, `tech_tree.ron`) but are not items.

## 7. What is next

Written plans:

- **More forms of material, the recycler, and bigger printers** (rungs 4 to 7 of
  [ore-to-parts.md](ore-to-parts.md); its first three, real weights in grams, the refinery and the home's
  printers, are built). Recipes stay for hand crafts and for assembled things.
- **The right station for each vehicle class**, and real bills of materials for the `assemble_*` kit
  recipes (PRIORITIES, "Economy and crafting follow-ups").
- **The crafting system speaks in word keys and arguments** instead of English (PRIORITIES TIER 0,
  NOW item 3; [docs/crates/humanity-systems.md](../crates/humanity-systems.md)).
- **Cooking rung 2** (the pot cooks on the game clock) and later rungs: [cooking.md](cooking.md).
  **Preserving rung 2** (salting and fermenting on a long-process clock; wearing a canner used from
  storage): [preserving.md](preserving.md).
- **Smelting as an activity and slag's first uses**, then **maintenance and repair** so the
  workshop's parts have a recurring use ([activities.md](activities.md) section 4, order items 5 and
  6; slag in [slag.md](slag.md)).
- **Companion play's later rungs** (the home's view sent by a server, more actions):
  [companion-play.md](companion-play.md).

Suggestions (mine, not planned anywhere): let the recipe book's queue read `active_crafts_export`
and its recipe list read `recipe_registry`, which removes the second loader and the picture-only
queue together; trim `schemas/recipe.toml` to the columns the game reads.

## 8. Where to look

- `crates/humanity-systems/src/crafting/mod.rs`: `Recipe` (`:30`), `RecipeRegistry::from_csv`
  (`:125`), `CraftSave` (`:413`), `register` (`:439`), `CraftingSystem::tick` (`:883`), delivery
  (`:1753`, `:1799`).
- `crafting/tools.rs`: the tool rules and their tests. `crafting/quality.rs`: the grades.
- `crafting/home_store.rs`: where a hand craft's inputs come from and where its overflow goes.
- `crafting/away.rs`: machines through the time away. `crafting/auto_lines.rs`: each machine's state.
- `crates/humanity-systems/src/machine_levels.rs`: what a machine's vessel holds across a restart.
- `src/engine/registries.rs` (loading), `src/engine/frame_sim_requests.rs` (the Craft button),
  `src/engine/stock_piles.rs` (home storage in and out), `src/save_load.rs` (save and time away).
- `src/gui/pages/crafting.rs`, `cooking_panel.rs`, `preserving_panel.rs`; `src/gui/loaders.rs:1129`.
- Tests: the `#[cfg(test)]` modules in `crafting/mod.rs` (`crafting_end_to_end_tests`,
  `auto_refine_tests`, `vehicle_factory_tests`, `factory_review_fix_tests` and others),
  `crafting/away_tests.rs`, `crafting/home_store_tests.rs`, `crafting/machine_inputs_tests.rs`,
  `tests/recipe_sources_lint.rs`, `tests/byproduct_use_lint.rs`. Run them with `just test-lib crafting`.
