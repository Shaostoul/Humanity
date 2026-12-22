# Farm animals: what a kept animal needs, what it gives, and how it is cared for

**Status (2026-12-11):** built. The homestead's starter animals and their yields on walk-up E since
v0.751 (closure ladder rung 7, 2026-07-07); fleeing predators since v0.762 the same day. Yields on the game clock, the herd's timers kept across
restarts and moved on by the time away, since 2026-09-27. Real daily feed and water from the home,
neglect, the Forgiving and Realistic levels, and a dead animal staying dead, since 2026-10-12
(first-hour audit S6). The Off level since 2026-11-11. The Home page's Animals card, as cards or a
table, since 2026-10-30. **Not built:** breeding (`GeneticsSystem` is deferred), slaughter and
butchering, a layer ration, day length for laying, animal illness other than neglect, real animal
models (they are box figures), and any web view of the herd.

**Code:** `crates/humanity-systems/src/livestock.rs` (the species registry, placement, the
`LivestockSystem`, collecting, the herd across restarts), `crates/humanity-systems/src/animal_care.rs`
(feed, water, neglect, the words), `src/engine/world_sim.rs` (the herd spawn), `src/engine/frame_settles.rs`
(the E collect), `src/engine/frame_look_env.rs` (the walk-up prompt), `src/gui/pages/herd.rs` (the
Animals card). **Data:** `data/creatures.csv` (schema `schemas/creature.toml`), `data/livestock/care.ron`,
`data/entities/livestock.ron`, `data/places/seed.json` (the starting Barn), `data/gameplay/levels.json`
(`animal_care`). **Related:** [offline-progression.md](offline-progression.md),
[companion-play.md](companion-play.md), [activities.md](activities.md) (`livestock`),
[creatures-and-combat.md](creatures-and-combat.md), [body-and-health.md](body-and-health.md),
[skills.md](skills.md).

## 1. What it is for

A homestead keeps animals, and keeping them teaches what it really takes: a laying hen eats about
110 g of grain and drinks a quarter of a litre a day and lays roughly one egg every 26 hours; a dairy
goat eats 2.1 kg of dry matter and drinks 8.4 L; left without water, an animal stops producing
within a day or two. The numbers are cited from extension services and papers in the data files'
own comments. The animals also feed the home's other loops: eggs and milk are food, wool is fibre.

## 2. How it works

### 2.1 Where the animals come from

At world entry `src/engine/world_sim.rs` spawns the herd from `data/entities/livestock.ron`: each row
places `count` animals of a `creatures.csv` species at a place of the home (`at`): the middle of a room
of its design, `Room("room-coop")`, or one of its machines, `Machine("tuber_field_1")`, scattered within
`spread` metres. Only a start with `Herd` in its `home_content` (`data/homes/starts.ron`) has any.

The shipped homestead keeps 3 chickens in its coop's run, 8 x 5 m behind a 2 m fence, 2 m from its middle
at most (since 2026-12-22; the ring's homestead had none before). The file's 2 goats and 2 sheep stand by
the old acre's fields, which the ring's homestead does not have, so it has none of them: a row whose place
the home lacks is not placed, and the log says so. Goats and sheep aboard are the ring's pasture's
([ship-animals.md](ship-animals.md)). A row whose species has no `renewable_product` is skipped with a
warning.

Each animal is an entity with `Creature` (species id, anchor, wander range, amble speed, tint, body
size from its weight), `Transform`, `Name`, `Harvestable` (what it yields and its timer), `HerdSlot`
(a stable id such as `"chicken#0"`, the nth animal of that species in the list), `Health` (the
species' `health_base`) and `LootTable` (its `loot_table`, rolled if it is killed). A slot on the
save's lost list is not spawned again. Farm animals get no `AIBehavior`: the `LivestockSystem` moves
them, not the creature AI.

The Cheats page can place any species with `livestock::spawn_creature_at`, which gives a placed animal
the same components (without a herd slot).

### 2.2 Each frame: the LivestockSystem

`LivestockSystem::tick` (`livestock.rs`, registered in `src/engine/sim_boot.rs:404`):

1. **Care** (`animal_care::tick`, on game seconds): puts an `AnimalCare` component on every living
   farm animal whose species has a row in `care.ron`, then feeds, waters and ages each one (2.3).
2. **Regrowth for the rest**: any `Harvestable` without `AnimalCare` (a species with no care row, the
   forage plants in `wild_spawns.ron`) ages toward ready on the game clock. Dead animals stop.
3. **Movement** (real seconds): each animal eases toward a slowly orbiting point around its anchor (a
   Lissajous path, so the herd drifts rather than circling). A living predator or aggressive
   creature within 12 m overrides it: the animal runs straight away at twice its amble speed.

### 2.3 Feed, water and neglect (animal_care.rs)

Per animal, per tick of `dt` game seconds:

- **Feed** comes from home storage (the `home_stock` map the automated machines draw on), one whole
  item at a time into the animal's trough, in the order of its `eats` list. An item's dry matter is
  its mass (`items.csv`) times its `feeds` share (hay 0.86, grain 0.87). It eats
  `dry_matter_kg_day * dt / day` from the trough.
- **Water** comes from the home's water tanks (`fluids::draw_from_tanks`), a day's worth into its
  drinker at a time, and when the tanks are dry, from stored tap water (the fluid table's `tap` list).
- **Going short.** Each animal counts the hours it has been short of feed and of water
  (`hungry_h`, `thirsty_h`). Fed and watered, each count comes down by `recovery` hours for every
  hour cared for (Forgiving uses `forgiving_recovery`, 1.0), so a hen that went without for days takes
  weeks to lay again, as real hens do.
- **What it makes**: the share of a full yield is 1 up to `slows_h`, falling in a straight line to 0
  at `stops_h`, the lower of the feed and water shares (`Limits::production`). Its yield timer runs
  in f64 on `AnimalCare::product_s` at that share and is written to the `Harvestable`. (The old f32
  timer stopped counting at 60 frames a second after about three days, so a sheep's year of wool
  never grew.)
- **Sick and dead (Realistic only)**: at `sick_h` it makes nothing; at `dies_h` it gets
  `Dead { cause: "starved" }` or `"died of thirst"`, and its slot goes on the lost list.
- **Telling the player**: each state is told once per species, on the `player_notices` channel:
  "Your chickens have nothing to eat: put Corn Grain, ... in home storage", "Your goats have no
  water: the home's water tanks are empty", "A chicken is sick from going without: feed it soon or it
  will die".

### 2.4 Collecting

Facing an animal within 4 m (`frame_look_env.rs`: the nearest living creature inside the look cone)
shows `animal_care::walk_up_lines`: "[E] collect Egg (Chicken)" or "Chicken: Egg in 18 h", and for a
cared-for animal how it is and what it needs. E queues the collect; `frame_settles.rs` calls
`livestock::collect_into_pack`, which takes as much of the yield as the backpack's volume allows. What
does not fit stays at the animal as `LeftBehind`, still ready, and the next press takes it before the
timer restarts. A fresh yield trains its skill once (`collect.egg_0`, `collect.milk_0`,
`collect.wool_0` all train `animal_husbandry`, `data/skills/practice.json`) and reports a quest event.
An animal holds one yield until it is collected, so a ready animal does not pile up eggs.

### 2.5 Across restarts and time away

The save keeps each living herd animal's yield timer by slot (`livestock::herd_timers`), its care
(`CareSave`: trough, drinker, hours short, by slot) and the dead (`LostAnimal`). On load
(`src/save_load.rs`, around line 1593), when "Keep growing while away" counts the time away:

- each timer moves on by the time away times the share the animal was making when saved
  (`timers_after_away`, `animal_care::away_shares`), capped at ready;
- the first care tick after the load draws the time away's feed out of home storage. Water is taken
  as given, because the tanks do not refill offline. If storage ran short the animals come back
  hungry, but never past the point where they stop producing: **nothing sickens or dies because the
  player was away**. One notice says what they ate ("While you were away your animals ate 12 Hay from
  home storage").

The details of what moves while away are in [offline-progression.md](offline-progression.md).

### 2.6 What the player sees

- The box-figure animals (a body, a head and four legs, sized by weight and tinted by the placement
  row: `src/engine/frame_lists_world.rs`), grazing near the fields and fleeing predators. A dead
  animal lies on its side until the corpse is removed.
- The walk-up prompt and care line (2.4), and the notices (2.3).
- **Home page, Animals card** (`src/gui/pages/herd.rs`, from `animal_care::herd_rows` each frame): each
  animal's name ("Chicken 1"), condition, what it makes and when, and its feed and water a day; as
  cards or as a table (`widgets::view_toggle`). Hidden when the home keeps no animals that need care.
  The Your home page shows the same rows ([companion-play.md](companion-play.md)).
- Settings > Gameplay > Farm animals, with a hint read from the data (`animal_care::mode_hint`).

## 3. Data and modding

All four files load through `engine/registries.rs` (disk first, the built-in copy as fallback,
BUG-163), read at startup and once more the first time the 3D world opens in a run (`world_loaded` is never set back, so leaving and pressing Play again re-reads nothing): an edit made
before the world first opens is used when it opens, and otherwise needs a restart.

**`data/creatures.csv`** (schema `schemas/creature.toml`; 101 rows). What a farm animal reads:
`health_base`, `weight_kg` (body size), `movement_speed` (the amble is 0.35 of it, at least 0.2 m/s),
`loot_table` (`item:chance:min:max|...`), `ai_behavior` (a farm animal is `wander`, which maps to no
AI) and `renewable_product`, `item_id:amount:regrow_seconds` in game seconds:

| Species | Product | Why (the file's sources) |
|---|---|---|
| chicken | `egg_0:1:93600`, an egg every 26 h | egg formation 25.78 h in Oravka hens |
| duck | `egg_0:1:105120`, 300 a year | Khaki Campbell |
| goat | `milk_0:3:86400`, 3 L a day | Saanen and Alpine 305-day yields |
| sheep | `wool_0:8:31536000`, 8 x 0.4 kg once a year | USDA NASS fleece weight |
| cow | `milk_0:9:43200`, 9 L twice a day | NMSU Guide D-107 |

**`data/livestock/care.ron`**: `feeds` (item id to dry-matter share), `forgiving_recovery`, and per
species: `plural`, `dry_matter_kg_day`, `water_l_day`, `eats` (in feeding order), `feed` and `water`
limits (`slows_h`, `stops_h`, `sick_h`, `dies_h`, game hours), `recovery`. A species not listed needs
nothing. The daily amounts are sourced; the file says plainly that the hours to sickness and death are
the game's own choices.

| Species | Dry matter a day | Water a day | Feed: slows / stops / sick / dies (h) | Water: slows / stops / sick / dies (h) |
|---|---|---|---|---|
| chicken | 0.096 kg | 0.25 L | 24 / 96 / 240 / 504 | 8 / 24 / 48 / 72 |
| duck | 0.104 kg | 0.36 L | 24 / 96 / 240 / 504 | 8 / 24 / 48 / 72 |
| goat | 2.1 kg | 8.4 L | 12 / 96 / 336 / 720 | 12 / 48 / 96 / 144 |
| sheep | 1.6 kg | 3.5 L | 48 / 168 / 336 / 720 | 24 / 72 / 120 / 168 |
| cow | 19.1 kg | 83.3 L | 12 / 96 / 336 / 720 | 6 / 24 / 72 / 120 |

**`data/entities/livestock.ron`**: `creature`, `count`, `at` (`Room` or `Machine`, and its id), `spread`
(m, under half a pen's shorter side), `tint` (r, g, b). Placement only; the yield comes from the CSV.

**`data/places/seed.json`**: the starting Barn, which must hold 30 days of every starter species'
first feed (a test, section 5).

**Safe to change:** any number above; a new species is a CSV row plus a `care.ron` row plus a
`livestock.ron` row, with no code. Adding a feed is a `feeds` entry and a place in a species' `eats`.
**Careful:** a herd slot is the species and its running count down the list (`herd_slot`), so
lowering a `count`, or reordering two rows of the same species, makes a save's timers, care and dead
attach to different animals (or to none).

### Levels (Settings > Gameplay > Farm animals, `animal_care`)

| Level | What it does |
|---|---|
| Off | Animals take no feed or water from the home and always make their full yield. |
| **Forgiving** (default) | They eat and drink from the home; left without, they make less and then nothing, but the count stops at `stops_h`, so they never fall sick or die of it. |
| Realistic | Left without long enough, an animal falls sick (`sick_h`) and then dies (`dies_h`). |

With no level published (headless tests, the relay) it reads as Realistic. In a server's shared
world the level is the server's ([server-rules.md](server-rules.md)).

## 4. Interfaces

- **DataStore in:** `creature_registry`, `livestock_spawn_list`, `animal_care_data`
  (`animal_care::DATA_KEY`), `animal_care_mode` (published by `engine::survival_env::publish_levels`),
  `home_stock`, `item_registry`, `fluid_table`, `game_time` (through `time::scaled_dt`).
- **DataStore channels it owns:** `livestock_herd_restore` (saved timers waiting for the herd),
  `animal_care_restore` (saved care and the time away), `animal_care_lost` (the dead, saved).
- **Out:** `player_notices`, skills practice and quest events (from the E collect), water drawn from
  the tank entities, items taken from `home_stock`.
- **Save:** `WorldSave::herd`, `herd_care`, `herd_lost` (`crates/humanity-systems/src/persistence.rs`).
- **GUI:** `GuiState.world_people.herd` (`Vec<HerdRow>`), `livestock_notice`; the Your home page's view
  (`home_view::HomeView`) carries the same rows.
- **Combat:** a farm animal has `Health` and a `LootTable`, so F can kill it; its slot goes on the lost
  list with the cause "killed" ([creatures-and-combat.md](creatures-and-combat.md)).

## 5. Rules that must stay true

- **Nothing sickens or dies because the player was away.** `animal_care_tests.rs::the_time_away_feeds_from_storage_and_never_sickens`.
- **Forgiving only stops production.** `in_forgiving_neglect_only_stops_production`.
- **Off needs nothing.** `farm_animals_off_need_nothing_and_always_lay`.
- **A dead herd animal stays dead** across save and restore. `care_and_the_dead_survive_a_save_and_a_restore`.
- **Timers count at any frame rate** (f64). `a_sheeps_year_of_wool_counts_frame_by_frame`.
- **The starting Barn feeds the herd for 30 days** on each species' first feed. `the_starting_barn_feeds_the_herd_for_weeks`.
- **The shipped data resolves**: every species in `livestock.ron` exists and has a product, every
  product and loot item is a real item. `livestock.rs` tests `shipped_spawn_list_resolves_species_and_anchors`,
  `every_renewable_product_resolves_to_a_real_item`, `every_loot_drop_resolves_to_a_real_item`;
  `animal_care_tests.rs::the_shipped_care_data_holds_together`.
- **The coop's hens stay in their run**, on its floor and clear of its fences and its composter.
  `src/engine/world_sim_tests.rs::the_homesteads_three_hens_live_in_their_run`.
- **A full pack loses nothing.** `livestock.rs::a_yield_too_big_for_the_pack_is_taken_in_part`.
- **Every level is understood.** `src/gui/gameplay_levels.rs::every_level_is_understood_by_its_system`.

## 6. Limits and known gaps

- **No breeding.** Herd size is fixed by `livestock.ron`; `GeneticsSystem` is in `DEFERRED_SYSTEMS`.
- **No slaughter.** Products are renewable only; slaughter for meat is in scope (the operator's
  hunting and butchering decision, [activities.md](activities.md) section 6) and not built. Killing an
  animal with F rolls its loot, with no butchering step.
- **Diet simplified, said so in `care.ron`:** grain alone keeps a hen at full lay (no layer ration,
  calcium or protein); no day length (hens need about 14 hours of light); grain does not upset a
  ruminant; no extra water in heat.
- **No illness, injury or age** for animals beyond neglect sickness.
- **Predators do not hunt farm animals.** The creature AI's prey are the player and creatures with
  an AI behaviour of `passive` or `herd`; farm animals have no `AIBehavior`, so a predator ignores
  them, though they flee it. No predator spawns with the shipped data anyway
  ([creatures-and-combat.md](creatures-and-combat.md)).
- **Box figures**, no models or animation; no sound.
- **English in Rust.** The walk-up lines, notices and the Animals card's row text are built with
  `format!` in `animal_care.rs`, not read from `data/i18n/en.json` (the card's own labels are keys).
- **Native only.** No web page shows the herd.
- **Stale line elsewhere:** `docs/PRIORITIES.md` (the 2026-10-04 Library fact-check paragraph) still
  says farm animals have no feed or water needs; that part was built on 2026-10-12.

## 7. What is next

Written plans:

- **Slaughter and butchering, the aquaponics tank's fish**: in scope per the operator's 2026-11-14
  decision ([activities.md](activities.md) section 6; the `livestock`, `hunting_butchering` and
  `aquaponics` rows), with how graphic it looks under the dual-modes rule. No design yet.
- **Breeding**: only the deferred `GeneticsSystem` scaffold and the `seed_saving` activity row
  mention trait breeding; nothing is written for animals.
- **Other bodies wearing gear** (a pack saddle, a dog's harness): [loadouts.md](loadouts.md) rung 14.

Suggestions (this writer's): move the care words into `en.json`; let predators count farm animals as
prey once hostile AI respects the home's boundaries.

## 8. Where to look

- `crates/humanity-systems/src/livestock.rs`: `CreatureDef`, `CreatureRegistry`, `LivestockPlacement`, `spawn_creature_at`, `behavior_type_for`, `collect_into_pack`, `herd_timers`, `timers_after_away`, `LivestockSystem::tick`.
- `crates/humanity-systems/src/animal_care.rs`: `Mode`, `CareData`, `SpeciesCare`, `Limits`, `AnimalCare`, `tick`, `restore`, `walk_up_lines`, `herd_rows`.
- `src/engine/world_sim.rs`: the herd spawn (around line 425) and `spawn_wilds`.
- `src/engine/frame_look_env.rs` (target and prompt), `src/engine/frame_settles.rs` (collect), `src/save_load.rs` (resume with time away).
- `src/gui/pages/herd.rs`: the Animals card.
- Tests: `crates/humanity-systems/src/animal_care_tests.rs`, the tests in `livestock.rs`.
