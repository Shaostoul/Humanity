# Farming: the crop model, from seed to basket

**Status (2026-12-11):** BUILT. One `FarmingSystem` grows every crop in the home's grow machines
on the one game clock. Species data has loaded from `data/plants.csv` since v0.323; the "gardening
depth" rungs of 2026-09-26 added nutrients, light, pests and diseases, pollination, soil pH,
humidity, weeds, picking over a season and plants per unit; 2026-09-27 put crops on the one game
clock (the separate 10x crop multiplier is gone); 2026-10-05 heaters; 2026-10-12 sowing from the
backpack and the plain-words outlook; 2026-10-30 every step solved exactly (farm clock rung 1);
2026-10-31 each grow area on its own turn (rung 2); 2026-11-01 the code moved into the
`humanity-systems` crate; 2026-11-12 three levels per deep mechanism; 2026-11-21 the harvest
basket. Planned: farm clock rungs 3 and 4 ([farm-clock.md](farm-clock.md)). Not run by the
headless relay at all.
**Code:** `crates/humanity-systems/src/farming/` (18 modules, about 18,600 lines with their
inline tests, plus 14 test files of about 7,300 lines), `crates/humanity-core/src/ecs/components.rs` (the crop and soil components),
`crates/humanity-systems/src/grow_machines.rs` (which machines grow what). **Data:**
`data/plants.csv` (schema `schemas/plant.toml`), `data/garden/*.ron`, `data/life_support.ron`,
`data/gameplay/levels.json`. **Related:** [farm-clock.md](farm-clock.md) (stepping and turns),
[sim-frame-cost.md](sim-frame-cost.md) (its frame cost), [survival-garden.md](survival-garden.md)
(which crops a start garden needs), [ship-life-support.md](ship-life-support.md) (the air and water
loops the crops sit in), [offline-progression.md](offline-progression.md),
[../user/creating/plant.md](../user/creating/plant.md) (adding a plant, for modders), the crate
card [../crates/humanity-systems.md](../crates/humanity-systems.md).

This page replaces the abstract March 2026 farming spec in `docs/game/farming*` (bannered as
superseded): those files describe fields the code never had.

## 1. What it is for

The garden is the first loop of the game's survival life aboard the station: sow a seed, keep the
crop watered, lit, fed and free of pests, harvest food and seed, and sow again. It is also a
teaching tool. Every rate is a real one (each data file cites its sources), so a person who learns
to keep a tomato tower going in the game learns what keeps a real one going: Liebig's minimum,
integrated pest management, soil pH, pollination, critical weed periods.

Three readers use this page: a contributor changing the model (section 2 and section 5), a modder
changing crops and numbers (section 3), and an agent tracing a bug (sections 4 and 8).

## 2. How it works

### 2.1 The pieces

- **A crop** is an ECS entity carrying `CropInstance` (components.rs:422): `crop_def_id` (a
  plants.csv id), `growth_stage` (a stage name, String), `planted_at` (game seconds), `water_level`
  (0 dry to 1 saturated), `health` (0 to 100), `tower_id` (its grow area: a machine instance id
  such as `grow_bed_1`, or a tower design id such as `nutrition`), `tower_slot` (its cup, plot or
  shelf in that machine), and `health_seconds` / `growing_seconds` (the season health record, f64).
  Since 2026-10-12 every way the game plants sets `tower_id`; `None` is only a crop from an older
  save, which nothing draws.
- **Beside it**, components added as each rung landed (kept separate so the struct literals
  elsewhere did not have to change): `CropSoil` (:522, the unit's N-P-K store and the share of its
  season need already drawn), `CropPollination` (:544, flowering and pollinated days),
  `CropPicking` (:561, a picked plant's days ripe and next pick), and the farm clock's `FarmArea`
  mark (`clock.rs`:198). `step_path::SownThisTick` marks a crop sown at the end of this tick.
- **A unit** is one `CropInstance`: a tower cup or a hand-planted crop holds one plant; a plot of a
  bed, tray or field holds as many as fit (section 2.15).
- **What belongs to the place, not the crop**, lives on the world's one `SoilMemory` (:589), keyed
  by grow-area tag and unit: the N-P-K left by the last crop (`units`), banked organic nitrogen
  (`organic`), pests (`pests`), soil pH (`ph`), each grow room's air (`rooms`), each hive's colony
  (`hives`), weeds (`weeds`) and the home's own air (`home_air`). A unit emptied by a harvest keeps
  all of it for the next crop sown there, which is why rotation and soil care matter.
- **The system** is `FarmingSystem` (`farming/mod.rs`:920), wrapped as `SharedFarm` and registered
  in `src/engine/sim_boot.rs`:369-371. The same instance sits in the DataStore under
  `farming::SHARED_KEY` (`"farming_system"`) so readers outside the tick (the Garden page, the plant
  meshes, the save) can bring it up to now.

### 2.2 One frame, and one run of the farm

`FarmingSystem::tick` (mod.rs:1219) is the frame. It moves every `planted_at` when the clock is
rebased to a shared world's host, drives the grow lights' power from their timer, takes a loaded
save's hand-over, decides which grow areas' turns this frame crossed (section 2.18), brings the
areas a waiting player command touches up to now, runs the commands, advances the due areas,
publishes the irrigation demand, and takes the `SownThisTick` markers off.

`FarmingSystem::run` (mod.rs:1510) is the farm's body: one step of the areas in its `clock::Scope`.
Its passes, in order, each timed as a `cpu.farm.*` stage:

1. **setup**: read the clock, the sun's hour at the home's longitude, the day length, the season,
   the weather (temperature, rain, damp), the water supply, creative mode, the nutrient, pest, pH
   and humidity data and their levels, the room layout, the life-support data; cut the step into
   light spans (`step_path::light_spans`).
2. **commands** (only the commands run): plant, plant tower, showcase tower, plant bed, dev stock
   seeds, water, fertilize, pest control, weed control, pH amendment.
3. **pollination**: the hand-pollinate and colony requests, then each indoor flowering crop's record.
4. **dev grow** (a command): every living crop to its last stage.
5. **picking**: the Clear request, each picked plant's window, plants whose window ended.
6. **harvest** (presses only): yield into the basket, seed back, overflow to vessels and home
   storage, the summary notices.
7. **crop_setup**: each plant's definition, stage list and pest hosts once per run.
8. **pest_tally**: each area's crops and the favour each pest finds there; each area's pressure
   stepped.
9. **weeds**: each soil area's cover and seed bank stepped.
10. **crops**: the per-crop loop (sections 2.3 to 2.8 below).
11. **air** (when this run steps the air): rooms, tents and the home's air, with fans, humidifiers,
    heaters, scrubbers and air handlers (section 2.11).
12. **apply**: soil records for crops ticking for the first time; notices.

### 2.3 A crop's stages

Stages are data, per species: plants.csv `growth_stages`, colon-separated (`seed:sprout:mature`).
A row without them uses `DEFAULT_GROWTH_STAGES` = seed, sprout, vegetative, flowering, fruiting,
harvest (components.rs:411). `dead` (`STAGE_DEAD`) is reserved for a crop whose health reached 0.

`stage_from_progress` (mod.rs:689): with n stages, the LAST (ripe, harvestable) stage is reached at
progress 1.0, exactly the plants.csv `growth_days`; the stages before share the time evenly, stage
i running from i/(n-1) to (i+1)/(n-1). A stage only moves forward (the running maximum of the
progress a step reached), except to `dead`. Reaching the last stage pushes a `crop_ripe` game event
for the notices.

A crop at its last stage is skipped by the crop loop from then on (its water and health freeze),
unless it is a picked crop still bearing through its window (section 2.14).

### 2.4 The growth clock: light, climate and health

A crop's age is `clock - planted_at`, in game seconds. The model runs a crop's clock faster or
slower by moving `planted_at`, the same device the offline catch-up uses.

**Light rate** (`light_growth_rate`, mod.rs:620), a multiple of the game clock:

| Case | Rate |
|---|---|
| Species with `needs_light` false (the fungi) | 1, lit or dark |
| Sun up (`solar::sun_factor` > 0, 06:00 to 18:00 on the solar dial) | 1 / `DAYLIGHT_FRACTION` = 2 |
| Dark: an outdoor field, or indoors with the lamps off | 0 (paused, no harm) |
| Dark, indoor area, grow lights on | `lamp_cover` x 2, where `lamp_cover` is the area's share of the lights (0 to 1, section 2.12) |

Why 2x while lit: `growth_days` are calendar days under a natural sky, so putting the whole day's
growth into its 12 lit hours makes a sun-only crop mature in exactly its `growth_days`. Indoor
areas get the sun too, through the homes' skylights. A grow light left on all night can therefore
double a crop's growth (no saturation yet: section 6).

**Climate factor** (`field_climate`, mod.rs:663), outdoor fields only (`is_field_area`: a tag
ending `_field`, or `_field_<n>`): off-season (the season is not in plants.csv `seasons`) x 0.25;
outside `temp_min_c..temp_max_c` x (1 - 0.05 per degree), floored at 0.2. A row cover adds its
warmth (section 2.9). Indoor areas read 1.

**Health factor**: `max(health / 100, 0.1)`.

The **effective progress** a stage reads is `age x climate x health factor / (growth_days x
86,400)`. A garden day is `SECONDS_PER_DAY` = 86,400 game seconds whatever the calendar's day
length. The time-speed setting is the only thing that makes crops faster in real time, and it
speeds everything the crop drinks and breathes too (test
`the_time_speed_grows_crops_with_the_clock_and_nothing_else_does`).

### 2.5 Water

Constants in mod.rs:509-529, all per game second:

- **Drying**: `DEHYDRATION_RATE` = 0.8 / 8 h: from full to the stress line in eight game hours.
- **Stress line**: `WATER_STRESS_THRESHOLD` = 0.2.
- **Rain** on an outdoor field: `RAIN_WATER_PER_S` = 1 / 5 h at full intensity, times the liquid
  share of the weather's precipitation (snow waters nothing).
- **Irrigation**: `outlook::WaterSupply::holds` (outlook.rs:83). When the tanks hold water and a
  machine with the `Irrigator` marker runs, a crop in a grow area is held at the area's slider
  ("garden_irrigation"), or at `DEFAULT_AUTO_IRRIGATION` = 0.8 when no slider is set. A dry cistern
  (under 2% of its capacity) or no running irrigator holds nothing.
- **Hand watering** (the "water_request" command): level to 1.0, +10 health, `HAND_WATER_L` = 2 L
  drawn from the tanks ("hand_water_draw_l"); refused when the tanks are empty.

`step_path::WaterPath` (step_path.rs:166) is all of it as one line through the step, clamped
between the irrigation's hold and full, so the step knows the exact moment the crop crosses the
stress line.

The water is real: each lived step adds `water_liters_per_day x plants in the unit x (1 + kept)`
to its area's irrigation draw, where `kept` is the water its tissue keeps (life_support.ron). The
tick publishes every area's draw plus the humidifiers' (`FarmClock::irrigation_l_day`) as
"irrigation_demand_lpm", litres per game minute, which the plumbing simulation draws from the tanks.

### 2.6 Health and its six caps

Health moves in a straight line toward a target (`step_path::health_slope`, step_path.rs:278):

| Regime | Slope (per game second) | Stops at |
|---|---|---|
| Water-stressed | `HEALTH_DECAY_RATE` = 100 / 2 h, down | 0, and the crop dies |
| Watered, below the ceiling | `HEALTH_RECOVERY_RATE` = 100 / 4 h, up | the ceiling |
| Watered, above the ceiling | `soil::NUTRIENT_DECLINE_RATE` = 100 / 20 h, down | the ceiling |

The **ceiling** is the lowest of six caps, each worked out once per crop per step (mod.rs:3086).
Every cap has a floor of 20 of 100 (the pH and air floors are set in their data files), so a
shortage, a pest, a bad pH, the wrong air or weeds stunt a
crop and never kill it. Only thirst and a sustained acceleration burn kill (the burn: the flight
model's felt g against the plants' tolerance, `flight::harm_per_sec`, on real seconds).

| Cap | Formula | Module, data |
|---|---|---|
| Nutrients | `20 + 80 x sufficiency` (section 2.7) | soil.rs, nutrients.ron |
| Pests and diseases | `100 x product(1 - max_health_loss x severity x pressure)` over the pests that eat this plant | pests.rs:629, pests.ron |
| Soil pH | `100 x (1 - 0.30 x pH units outside the window)`, Gentle takes half the loss | soil_ph.rs:417, soil_ph.ron |
| Humidity | green crop: up to 10% loss, full at 0.25 RH outside its window; fungus below its range: `(off / 0.47)^2` | humidity.rs:401, humidity.ron |
| Stale air (fungi only) | `100 x (1 - severity x 0.267 x (ppm - limit) / 1000)`, limit 1,000 ppm unless the species has its own | humidity.rs:429, humidity.ron |
| Weeds | `100 x (1 - max_loss x severity x cover x phase_share)` | weeds.rs:340, weeds.ron |

**Season health** (`season_health`, mod.rs:759) is `health_seconds / growing_seconds`: the
time-average of health over the growing season. The harvest reads it, not the health on harvest
day, so a drought the crop recovered from still costs yield. `step_path::walk` adds the exact
integral of health along the step's path.

### 2.7 Nutrients: N, P2O5 and K2O

Counted in grams of N, P2O5 and K2O (`Npk`, components.rs:476), the fertilizer-label convention.
The model is `soil.rs`; its header lists the loop in nine points. In short:

- **Season need** (`crop_season_need`, mod.rs:781): the expected harvest, `(yield_min + yield_max)
  / 2 x item kg x plants`, times the grams each kg removes. That removal is the crop's own plants.csv
  `removal_*_g_per_kg` column where filled, else its relative `nutrient_n/p/k` index times the
  anchor crop's published removal (tomato: 1.5 g N, 0.9 g P2O5, 4.0 g K2O per kg,
  `nutrients.ron` `demand_anchor`). A legume subtracts the share it fixes from the air
  (`n_fixed_pct`).
- **Fresh unit**: `FRESH_UNIT_SEASONS` = 1.5 seasons of need (a game choice: the first crop grows
  unfed, the second runs short about 40% of the way through, the third starts short).
- **Draw**: the crop draws its season need in step with its growth clock (`uptake_fraction`), so
  nothing in the dark and all of it by ripeness.
- **Sufficiency** (`sufficiency`, soil.rs:416): per nutrient, `store / (0.1 x need)` clamped to
  0..1 (`RESERVE_SEASONS` = 0.1); the crop's sufficiency is the minimum of the three (Liebig).
- **Fertilize** (the "fertilize_crop_request" command): compost (`fertilizer_0`) first, then the
  other fertilizers in nutrients.ron order. Stored urine (`urine_stored_0`, 10.9 g N a person-day,
  all available) may not go on within `withhold_days` = 30 of the harvest (the WHO's month).
  Compost's N is 7% available in its first season; the rest is banked as organic N and released at
  `organic_n_release.yearly_pct` = 0, 3.5, 2.0 percent of what remains per year
  (`release_organic`, solved exactly across year boundaries).
- **Legume credit** (`legume_credit_n`): a harvested legume leaves the fixed N in its roots and
  haulm, using `legume_harvest_n_share` = 0.55.
- **The feeder** (section 2.17) tops a unit up from home storage when its area's nutrient slider is
  set.
- **Notices**: once per area when its crops run short, once when the feeder's stock runs out.

### 2.8 Soil pH

`soil_ph.rs` (header, points 1 to 5). Each unit of a SOIL area has a pH that belongs to the unit
(`SoilMemory::ph`), starting at its medium's `start_ph` (garden loam 6.5). The medium is chosen by
the area's tag in `soil_ph.ron` `media`: towers (`aeroponic`) are HELD at 6.0 and never drift;
mushroom racks are not modelled; everything else is `soil`. Everything that moves pH is counted as
grams of calcium carbonate equivalent, turned into pH units by the medium's buffer (381.1 g/m2 per
pH unit) and the unit's area (`ph_shift`), and reacts first-order from a pending pool at its
half-life (`step_unit`). Nitrogen acidifies (urine 1.8 g CaCO3 per g N, compost 0, nitrification
half-life 14 days). The player corrects with lime, sulfur or wood ash per area ("soil_ph_request");
each button aims every planted unit at the middle of its crop's window, counting what is still
reacting. A hand-planted crop has no unit and its pH is not modelled.

### 2.9 Pests and diseases

`pests.rs` (header, the loop and its additions). Each grow area holds a pressure per pest, 0 to 1,
that belongs to the place. On the garden clock it grows logistically from a trickle of arrivals:
`dP/dt = (r P + a)(1 - P)`, solved exactly (`pests::grow`, pests.rs:424), with `r` scaled by the
area's host share and by how each host crop's conditions suit the pest (`favour`: temperature,
excess nitrogen, water stress, damp, season, humidity; `unfavoured_rate` = 0.25 otherwise). With no
host the pressure halves every `half_life` days (`decay`), which is why rotation works. Predators
released against a pest are solved together with its breeding (`grow_removed`).

`data/garden/pests.ron` holds 10 rows (7 pests: aphid, spider mite, cabbage caterpillar, slug,
Colorado potato beetle, whitefly, thrips; 3 diseases: gray mold, powdery and downy mildew) and 16
controls in the IPM order (`ControlKind`: Cultural, Mechanical, Biological, LeastToxic), counted
2026-12-11. A control is "pest_control_request" `(area, control id)`; it spends real water or
backpack items (free in creative mode). A row cover keeps a share of new arrivals out, warms the
crops under it (`cover_warming`) and shuts bees out. The player is told once when a pest crosses
`detect_at` (0.05), with the controls usable there, gentlest first.

### 2.10 Weeds

`weeds.rs` (header). Each SOIL area (soil_ph.ron's test: towers and racks have none) holds a weed
cover (0 to 1) and a seed bank (1.0 a typical field's; an outdoor field starts at 1.0, an indoor bed
at 0.25). The cover grows as `dW/dt = (r W + a)(1 - W)` with `a` = emergence x bank, through the
same exact solution as the pests; the bank runs down and fills with the seed of weeds left
standing. A crop's cap (section 2.6) is hardest in its CRITICAL PERIOD (`phase_share` 1; 0.25
before it, 0.5 after; default period 21% to 33% of `growth_days`, per-crop windows and losses in
`weeds.ron` `crops`, 13 rows). Controls ("weed_control_request"): Hoe (wears the backpack's hoe),
then Mulch (sawdust or bark, which ties up nitrogen as it rots, banked as organic N).

### 2.11 The air: humidity, carbon dioxide and heat

`humidity.rs` (header) and `heat.rs` (header) model each grow room's, each mushroom tent's and the
home's own air: water vapour (`dv/dt = S - n (v - v_home)`, solved exactly), carbon dioxide and
oxygen with ship life support, and warmth from heaters (`C dtheta/dt = Q + Q_in - G (theta -
theta_around) - G_coil theta`). The crops are sources: a growing, watered crop breathes
`water_liters_per_day x plants` into its room; a green crop takes in CO2 and gives out O2 in
proportion to that water and its light and health (`photo_s` from the step's path); a fungus's
substrate breathes CO2 at its species' rate. Exhaust fans, humidifiers and air handlers run on
controllers, and their power draw is written into their `PowerConsumer`. Outdoor fields use the
weather's air. The air drives the humidity and stale-air caps and the diseases' Humidity condition.
The loops themselves are [ship-life-support.md](ship-life-support.md); this page does not repeat
them.

### 2.12 Grow lights

`lighting.rs` (header). The engine publishes the grow machines as `GrowPlot`s ("grow_plots"). A
powered `GrowLight` covers `area_lit_m2 = watts x ppe / night_ppfd` of canopy, where `night_ppfd =
target_dli x 10^6 / 43,200 s`: a 100 W light at 2.30 umol/J and 17 mol/m2/day covers about 0.58
m2. It gives each indoor plot within `reach_m` (3 m) what it still lacks, nearest first; a plot's
need follows its crops' highest plants.csv `dli_target`. The lights' timer runs from sunset until
the day's light reaches `lamp_photoperiod_h` (18 h, leaving a dark period); `tick` sets each
light's draw every frame from it. A crop with no place is lit by the sun only.

### 2.13 Pollination

`pollination.rs` (header). A crop listed in `pollination.ron` (21 rows) that cannot set fruit alone
(`needs_help`) and grows indoors keeps a `CropPollination` record: garden days flowering, and how
many of them were pollinated, by a bumblebee hive with a working colony in reach, a hand
pollination still in effect ("pollinate_request", `Request::Hand`), or a pollination device (a
powered circulating fan, `devices`). An outdoor field needs none (wind and wild insects), unless a
row cover is over it. At harvest, `fruit_set = no_help + (1 - no_help) x pollinated / flowering`
(pollination.rs:301), and Gentle keeps half the loss (`kept`). A colony is introduced from a bought
item and works for `colony_life_days`, saved in `SoilMemory::hives`.

### 2.14 Harvest: yield, picking, the basket and seed

**Yield** (`picking::season_items`, picking.rs:342): `(yield_min + roll x (yield_max - yield_min))
x plants x scale`, where `roll` is uniform in [0, 1) and `scale = season health x fruit set`. The
linear shape is FAO Paper 33's crop-water production function with Ky = 1. Never rounded.

**Picking over a season** (`picking.rs`). `harvest_windows.ron` lists each crop as `Once` (35 rows)
or `Picked(window_days, every_days)` (24 rows: tomato, pepper, herbs, strawberry and more). A picked
crop gets a `CropPicking` when first ripe; its season splits into `round(window / every)` equal
shares, share k coming ripe `k x every_days` after it ripened. It keeps drinking, breathing and
taking stress while it bears, so an unwatered tomato stops bearing. Levels: Off (every crop
harvested once), Forgiving (ripe shares wait; the default), Realistic (a share passes over if not
picked before the next). The Clear button ("clear_crop_request") empties a plot early.

**The basket** (`basket.rs`). What a harvest picks is fractional items; `HarvestBasket` on the
player adds it to what it already holds of that produce, hands the whole items to the pack and keeps
the rest (under one item) for next time. A radish cup's 4 g thus adds up instead of rounding to
nothing. Saved in `WorldSave::harvest_basket`.

**Where it goes**: the pack, volume-gated; overflow to a compatible home vessel (the grain silo);
what neither takes to home storage ("home_stock_outputs").

**Seed**: a survival harvest returns `seed_<plant>_0` in proportion to what it harvested
(`seed_count`: 2 for a full season, fewer for a stressed or poorly set one, none from a crop that
set no fruit); a fungus returns none (its spawn is bought). Creative mode returns none and costs
none. A harvest also trains the Farming skill (a fungus, growing mushrooms), scaled by season
health, and pushes a `harvest_<plant>` quest event.

**Leaving the unit** (`vacate_unit`, mod.rs:825): the unit remembers what is left in its soil, plus
a legume's credit, and the crop is despawned.

### 2.15 Plants per unit

`units.rs`. A plot holds `max(1, floor(plot area / area_per_plant_m2))` plants. The engine
publishes each plot's floor area under "grow_plot_area_m2" (machine footprint over its plots); a
tower cup, a hand-planted crop or a crop with no spacing is one plant. The harvest, the season need,
the fresh store, the legume credit and the water all scale with it (a 666-plant wheat tray needs
and drinks 666 wheat plants' worth, mod.rs's own example).

### 2.16 Sowing and planting

- **From the backpack** (`sowing.rs`, "plant_request"): the seed goes into the nearest free place
  of a grow machine within `PLANT_REACH_M` = 5 m across the floor and `SAME_DECK_M` = 2 m up or
  down, of a kind that takes it (`grow_machines::GrowMedium::takes`, from `grow_media.ron`: green
  plants into beds, trays, fields and towers, a mushroom's spawn onto a rack). Nothing in reach
  plants nothing and the notice names the nearest machine with room.
- **Plant tower / plant bed** (the Garden page): fills a tower's cups or every plot of a bed type,
  idempotently (a live crop keeps its slot, a dead one is replaced), one seed per unit in survival.
- **Showcase tower** (dev): 50 cups of one species at staggered ages, no seed.
- A new crop starts at its first stage, water 1.0, health 100, on whatever soil its unit remembers
  (`spawn_in_remembered_soil`), marked `SownThisTick` so the step it was not there for neither
  dries nor ages it. A player's sowing (backpack, tower or bed, not the showcase) pushes a plant
  quest event.

### 2.17 Automation

- **Irrigation** holds each area at its target (section 2.5).
- **The feeder**: where an area's nutrient slider ("garden_nutrient", 0..1) is set, each step tops
  each unit up to `feed_target = need x 0.1 x (slider / 0.5)` plus the step's draw, one fertilizer
  at a time in nutrients.ron order (urine for N only, then compost), opening whole items from home
  storage ("home_stock") and dosing from the open one (`feed_open`). 0.5 holds exactly the reserve;
  more grows nothing faster. **An area whose slider is not set has no feeder**: its units mine down
  as in section 2.7.
- **Grow lights' timer**, **exhaust fans**, **humidifiers**, **heaters' thermostats** and **air
  handlers** (sections 2.11, 2.12).
- **Dev grow** ("cheat_grow_crops") and **dev stock seeds** are testing affordances.

### 2.18 The farm clock (stepping)

Summary of [farm-clock.md](farm-clock.md), which has the measurements:

- **Rung 1, built 2026-10-30** (`step_path.rs`): each step is cut where its regime changes
  (sunrise, sunset, the lamps' switch-off, the moment the water crosses the stress line, health
  landing on its ceiling or on zero, the growth factor's floor) and each piece is solved in closed
  form (`step_path::walk`), so a 30 fps and a 120 fps player grow the same garden. What is still
  first order in the step (the air, what pests and weeds read, the feeder's dose landing at the
  step's start) is listed there with its measured size.
- **Rung 2, built 2026-10-31** (`clock.rs`): each grow area advances once an interval (Settings >
  Gameplay > Garden updates: every frame, every second (default), minute or hour; "garden_update_s"),
  on one of 16 turns (slot 0 is the air's, which never waits more than a game second), by exactly
  the game time it owes. A player command brings the areas it touches up to now first; the Garden
  page and the plant meshes keep what they show within a second; the save writes what each area
  still owes (`WorldSave::farm_owed`) instead of advancing it. With the Dev page's "Turn off all
  reuse", a burn, or the interval at every frame, every area advances every frame.

### 2.19 Time away

`save_load::catch_up_world` (src/save_load.rs:1367) ages each living crop by the time away
(`planted_at -= away_secs`, real seconds away times the time-speed setting, uncapped), and soil pH
keeps reacting through `soil_ph::hand_away_secs`. Nothing else in the garden moves while away: not
water or health, pests, weeds, picking windows (so produce cannot pass over unseen), pollination
records or colonies. On the next step the soil draw catches up the whole away time in one go,
because the draw follows the growth clock. Design: [offline-progression.md](offline-progression.md).

## 3. Data and modding

Every data file loads disk-first with the copy built into the exe as a fallback
(`embedded_data::load_data_or_embedded` or each module's `load`), so a modded file wins and a
missing one still runs. **Reload:** `data/plants.csv` and `data/garden/nutrients.ron` are read by
`load_data_registries` (`src/engine/registries.rs`:49 and :57) at startup and again the first time the
3D world opens in a run (`src/engine/world_load.rs`:466; leaving and re-entering re-reads nothing), so an
edit made after the world has opened needs a restart; the other
`data/garden/*.ron` files are read once when the simulation boots (`src/engine/sim_boot.rs`:226-236),
so they need a restart. There is no live file watch.
`just validate-data` checks the loaders.

### 3.1 data/plants.csv

One row per species, 189 rows and 35 columns (counted 2026-12-11), unquoted CSV with `#` comments;
the schema is `schemas/plant.toml` and the modder's guide [plant.md](../user/creating/plant.md).
`PlantRegistry::from_csv` (mod.rs:252) reads **27** of the columns into `PlantDef`:

| Columns | Unit | What reads them |
|---|---|---|
| `id`, `name` | | everywhere |
| `growth_days` | days to the first ripe harvest | the growth clock, stages, nutrient draw, weeds' period |
| `water_liters_per_day` | L per plant per day | irrigation draw, the crops' breath |
| `nutrient_n`, `nutrient_p`, `nutrient_k` | relative index | season need where a removal column is blank |
| `removal_n_g_per_kg`, `removal_p2o5_g_per_kg`, `removal_k2o_g_per_kg` | g per kg harvested | season need (preferred) |
| `n_fixed_pct` | percent of N fixed from air | legume draw and credit |
| `ph_min`, `ph_max` | pH | the pH cap (soil only) |
| `temp_min_c`, `temp_max_c` | C | outdoor field climate factor only |
| `humidity_min`, `humidity_max` | RH 0..1 | the humidity cap |
| `yield_min`, `yield_max` | items of `harvest_item` per plant per season (fractional) | harvest roll, season need |
| `harvest_item` | items.csv id | what the harvest gives (else a `vegetable_`/`fruit_`/`grain_` prefix search) |
| `growth_stages` | colon list | stages (else the default six) |
| `seasons` | colon list | outdoor off-season factor |
| `needs_light` | text; only `false`/`no`/`0` turn it off | the light gate, skills, seed return |
| `area_per_plant_m2` | m2 per plant | plants per plot |
| `dli_target` | mol/m2/day | how much grow light a plot needs |
| `dli_min`, `dli_saturation` | mol/m2/day | the crop card's words only (not growth) |

Not read by the crop model: `description`, `type`, `seed_value`, `harvest_value`,
`skill_required`, `seed_source`, `companion_plants`, `adverse_plants`. A blank numeric cell reads
0, a blank text-parsed one reads "not sourced" (and a blank `needs_light` reads as needing light),
so a row is never silently dropped; the test
`shipped_plants_csv_parses_with_zero_dropped_rows` fails if one is.

### 3.2 data/garden and the other files

| File | Read by | What a modder changes |
|---|---|---|
| `garden/nutrients.ron` | soil.rs | the anchor crop's removal, each fertilizer's analysis and availability, urine's withholding days, compost's yearly release, the legume harvest share |
| `garden/pests.ron` | pests.rs | each pest's hosts, rates, favoured conditions, max health loss, indoor/outdoor; each control's kind, effect, cost; `detect_at`, `indoor_temp_c`, `excess_n_seasons` |
| `garden/soil_ph.ron` | soil_ph.rs, weeds.rs | media and which tags they match, start pH, buffer, fertilizer acidity, amendments, `loss_per_ph_unit`, floor |
| `garden/weeds.ron` | weeds.rs | growth and emergence, seed bank, critical periods and losses per crop |
| `garden/humidity.ron` | humidity.rs, heat.rs | room temperature, air changes, fan and humidifier setpoints, humidity and stale-air losses, the fungi's breath, the heat constants |
| `garden/lighting.ron` | lighting.rs | photon efficacy, target DLI, cup canopy, reach, photoperiod |
| `garden/pollination.ron` | pollination.rs | each crop's pollinator, flowering stages, unhelped set, hand interval; devices; colony life |
| `garden/harvest_windows.ron` | picking.rs | Once or Picked, window and interval per crop |
| `garden/grow_media.ron` | grow_machines.rs, sowing.rs | which machines grow, what each takes, plots, default crop |
| `garden/yields.ron` | tests only | the cited source for each row's yield and spacing (`unit_tests.rs` cross-checks it against plants.csv) |
| `garden/survival_garden.json` | `scripts/survival-garden.js` only | see [survival-garden.md](survival-garden.md) |
| `life_support.ron` | life_support.rs, the crop loop | what a crop keeps and exchanges per litre breathed |
| `food/crop_nutrition.ron` | grow_machines.rs, self_sufficiency.rs | calories per crop, for the machines' food figures (not the crop model) |

### 3.3 The levels (realistic and simplified)

Settings > Gameplay, rows in `data/gameplay/levels.json` (group "garden"). The value reaches the
farm through a DataStore channel each frame.

| Setting | Levels (new player's default first) | Channel | What it scales |
|---|---|---|---|
| Garden pests, diseases and weeds | Gentle 0.5, Off 0, Realistic 1 | "garden_pest_severity" | pest and disease damage, weed loss, the fungi's stale-air cap |
| Pollination | Gentle 0.5, Off, Realistic | "garden_pollination_severity" | the share of the unpollinated loss kept |
| Soil pH | Gentle 0.5, Off, Realistic | "garden_soil_ph_severity" | Off freezes drift and amendments; the cap's loss |
| Picking | Forgiving, Off, Realistic | "garden_picking_mode" | section 2.14 |
| Ship life support | Station supplied, Realistic | (life_support.rs) | who pays for the home's air and water |
| Garden updates | Every second, frame, minute, hour | "garden_update_s" | section 2.18 |

With no channel published (tests, headless tools) pests read 0.5, pollination and pH 1
(Realistic), picking Forgiving. Water, light and nutrients have no simplified level; creative mode
(a play mode with free resources) skips seed and fertilizer costs.

## 4. Interfaces

**Commands in** (DataStore channels registered in `src/engine/sim_boot.rs` and filled from the
Garden page and the backpack, mostly through `src/engine/frame_sim_requests.rs` and
`src/engine/garden_levels.rs`; each is taken only by the commands run, after the areas it touches
are brought up to now): "plant_request" (seed id), "plant_tower_request" (tower, plant
ids), "plant_bed_request" (area, plant, count), "showcase_tower_request", "stock_seeds_request",
"water_request", "fertilize_crop_request", "harvest_request", "harvest_many_request" (entity bits),
"clear_crop_request", "pest_control_request", "weed_control_request", "soil_ph_request",
"pollinate_request", "cheat_grow_crops".

**Settings and world in**: the channels in section 3.3, "garden_irrigation" and "garden_nutrient"
(per-area sliders), "creative_mode", "game_time", "weather", "plant_registry", "item_registry",
"grow_plots", "grow_plot_area_m2", "grow_instances", "garden_room_boxes", "home_stock", the water
status (`WaterSupply::now`), "flight_data" and "felt_gravity".

**Out**: "irrigation_demand_lpm", "hand_water_draw_l", "home_stock_outputs", each `GrowLight`'s and
fan's `PowerConsumer`, each air handler's `WaterProducer`, the home's `EnclosedSpace` atmosphere
(humidity, O2, CO2, temperature), the ship's oxygen ledger (`ship_power::record`), notices
(`crate::notices`: world lines and replies), the `crop_ripe` game event, quest events, skill
practice.

**Readers of the farm**: `src/engine/garden_mirror.rs` (the Garden page's data, rebuilt by area
when `versions.rs` says it changed), `src/engine/home_meshes.rs` (plant meshes, by stage and
health), `src/save_load.rs` (save and load: `WorldSave` `crops`, `crop_soil`, `crop_pollination`,
`crop_picking`, `soil_memory`, `farm_owed`, `harvest_basket`), `grow_machines.rs` and
`self_sufficiency.rs` (food figures), `src/engine/survival_env.rs` (the air the body feels), the
Settings page `src/gui/pages/settings_garden.rs`. The free functions `farming::settle`,
`settle_areas`, `settle_needed` and `owed` are the outside API (mod.rs:1072-1116).

## 5. Rules that must stay true

- **The clock is the only speed.** No separate crop multiplier; anything a crop uses runs on the
  same clock. (`the_time_speed_grows_crops_with_the_clock_and_nothing_else_does`, mod.rs tests.)
- **A crop ripens at exactly its `growth_days` under the sun alone.** (`a_crop_ripens_at_its_growth_days_and_not_before`,
  `a_natural_day_grows_a_crop_exactly_one_day`, `daylight_fraction_is_the_share_of_the_day_the_sun_is_up`.)
- **Darkness pauses, never harms.** (`darkness_pauses_a_crop_but_does_it_no_harm`, `mushrooms_grow_in_the_dark`.)
- **Only thirst and a burn kill.** Every cap has a 20 floor.
- **The yield follows season health, not harvest-day health.** (`healthy_crop_out_yields_a_stressed_one`,
  `season_health_remembers_a_drought_the_crop_recovered_from`.)
- **The same garden at any step length**, within rounding. (`step_tests.rs`, the farm clock's
  `clock_tests.rs`.)
- **Every plants.csv row loads.** (`shipped_plants_csv_parses_with_zero_dropped_rows`.)
- **Every shipped plant has a real harvest item.** (`every_shipped_plant_resolves_a_harvest_item`.)
- **No reuse escapes the switch.** Data kept for a round (pest hosts, the air layout) is rebuilt
  with "Turn off all reuse" (`what_is_kept_for_a_round_ends_where_working_it_out_every_run_ends`),
  and every write bumps `versions.rs`.
- **The basket loses nothing**: whole items handed over plus what it holds equal what was picked.
- **Numbers are cited in their data file**; the in-code constants that are game choices say so.

The tests, by file (counts of `#[test]` on 2026-12-11; each file's doc says how each was seen red):

| File | Guards |
|---|---|
| `mod.rs` (36) | the CSV loader and its columns; the full plant-grow-harvest loop, beds, towers, creative and survival seed costs, idempotent replant; harvest items; irrigation, its default, dry cistern; time speed; season health; light, sun, lamps, fungi |
| `step_tests.rs` (2) | the golden garden at 60 s, 600 s and 3,600 s ticks ends the same (with the air, within its stated bound) |
| `golden_tests.rs` (2) | the exact end state of a 756-crop garden after 200 ticks matches a recorded digest (`golden/farming_state.txt`); a frame longer than the interval runs the farm as one |
| `clock_tests.rs` (13) | turns, intervals, the reuse switch, commands and readers meeting crops at now, a burn once a frame, the frame cost, the six-hour and day measurements |
| `nutrient_tests.rs` (10) | Liebig cap, fertilizer ratios, slider runs a feeder (not speed), soil memory, compost's slow N, urine's withholding, legumes |
| `pest_tests.rs` (21) | pressure on hosts, monoculture, health cap, notices, controls and their costs, predators, rotation, row covers, greenhouse pests, save, step invariance |
| `soil_ph_tests.rs` (15) | drift from N, lime and sulfur with delays, caps, wood ash potash, levels, exact slicing, away time |
| `weed_tests.rs` (8) | soil areas only, critical period, hoe, mulch, nitrogen tie-up, Off, save |
| `humidity_tests.rs` (20) | FAO-56 formula, exact vapour balance, fans, humidifiers, tents, diseases by humidity, caps |
| `heat_tests.rs` (8) | heaters' steady state, thermostat, the home air the body reads, energy kept |
| `life_support_tests.rs` (16) | water balance across the two clocks, air handlers, CO2 and O2, stale air for mushrooms, CO2 fans |
| `picking_tests.rs` (14) | picks sum to the season, Once, Off, Realistic loss, seed return, mushrooms, basket fractions |
| `basket_tests.rs` (3) | fractions kept until they make an item, restore |
| `sowing_tests.rs` (10) | nearest place in reach, kinds, full home, irrigation, the outlook's words |
| `unit_tests.rs` (6) | plants per plot, wheat tray yield and need, tower cup, blank spacing, water scaling, sourced spacing and yields |
| inline in `soil.rs`, `pests.rs`, `pollination.rs`, `lighting.rs`, `step_path.rs`, `weeds.rs`, `basket.rs`, `versions.rs` | each module's pure functions |
| `src/engine/crossing_tests/farming_*.rs` | the same models through the engine's spawn and save code |

Run them with `just test-lib farming`.

## 6. Limits and known gaps

- **Indoor crops ignore the room's temperature.** The temperature window and the climate factor
  apply to outdoor fields only; a heater warms a room's air, humidity and pests but not its crops'
  growth ([BUGS.md](../BUGS.md), BUG-155, "Still open": a design call, because 17 crops' windows
  exclude the rooms' 21 C).
- **No light saturation.** A grow light on all night doubles growth for every species; `dli_min` and
  `dli_saturation` are shown on the card and read by nothing else.
- **Ky = 1 for every crop**: the yield response to stress has no per-crop factor.
- **A ripe once-harvested crop waits forever**: no overripening or spoilage on the plant (picked
  crops under Realistic do pass over).
- **Time away ages crops only** (and pH): a garden left dry is found as it was left, never dead
  of thirst; pests and weeds do not build while away.
- **No soil type per unit**: `FRESH_UNIT_SEASONS` is one game assumption for every unit.
- **Snow is not banked**: snow on a field waters nothing, then or when it would melt.
- **One severity for three ideas**: the pests setting also scales weeds and the fungi's stale-air
  cap (weeds.rs header gives the reason).
- **The headless relay does not run FarmingSystem**, so a server has no garden yet (farm clock rung
  4).
- **First-order errors left by rung 1** (the air a step late, the feeder's dose at the step's start)
  and the six-hour and day intervals not offered: measured in [farm-clock.md](farm-clock.md).
- **Words in code**: the farm's notices are English strings built in mod.rs and the modules, not
  keys in `data/i18n/en.json`. PRIORITIES TIER 0 item 3 names the same problem for the crafting
  notices ("a later rung: systems speak in keys and arguments") but not the farm's. The
  stressed-harvest notice (mod.rs:2496) still names "RF" as a cause, and no RF harm exists in the
  farm code today.

## 7. What is next

Written plans:

- **Farm clock rung 3** (events, crops computed when looked at) and **rung 4** (lazy homes on the
  server), and before them the turns' remaining fixed cost: [farm-clock.md](farm-clock.md),
  [../PRIORITIES.md](../PRIORITIES.md) TIER 0 item 11.
- **The starter survival garden** (the crops a fresh mothership start needs):
  [survival-garden.md](survival-garden.md), a design nothing reads yet.
- **Planet farming after the ship** (the operator, 2026-09-27: "spaceship first, planets after";
  ground farming in Silverdale): [../PRIORITIES.md](../PRIORITIES.md), the answered questions.
- **Next rungs named in the code**: a per-crop yield response factor (`picking.rs`,
  `season_items`); light saturation from the DLI columns (`light_growth_rate`'s comment); whether
  indoor crops should answer room temperature (BUG-155).

Suggestion (this page's, not a plan): give the garden's notices word keys in the same rung that
moves the crafting notices, and drop "RF" from the stressed-harvest notice.

## 8. Where to look

| File | What it holds |
|---|---|
| `farming/mod.rs` | `PlantDef`, `PlantRegistry`, `FarmingSystem` (`tick`, `run`, the commands, the crop loop), light and climate rates, stage rules, harvest, `vacate_unit`, `settle` |
| `farming/step_path.rs` | the exact step: light spans, `WaterPath`, `walk` |
| `farming/clock.rs` | the farm's own clock: turns, owed time, the air's slot, resume hand-over |
| `farming/soil.rs` | N-P-K: need, sufficiency, cap, feeder, organic N, legumes |
| `farming/soil_ph.rs` | pH units, reactions, amendments, cap |
| `farming/pests.rs` | pests, diseases, IPM controls, row covers |
| `farming/weeds.rs` | weed cover, seed bank, hoe and mulch |
| `farming/humidity.rs`, `farming/heat.rs` | the rooms' and home's air: vapour, CO2, warmth, fans, humidifiers |
| `farming/lighting.rs` | grow lights' cover and timer |
| `farming/pollination.rs` | flowering records, hives and colonies, hand pollination, fruit set |
| `farming/picking.rs` | harvest windows, the yield roll, seed return |
| `farming/basket.rs` | the harvest basket |
| `farming/units.rs` | plants per unit |
| `farming/sowing.rs`, `farming/outlook.rs` | sowing from the backpack; the wait and water in words |
| `farming/versions.rs` | change stamps for the Garden page's kept rows |
| `farming/fixtures.rs` | test helpers shared with the engine's crossing tests |
| `grow_machines.rs` | which machines grow, what each takes, their food figure |
| `humanity-core/src/ecs/components.rs` | `CropInstance`, `CropSoil`, `CropPollination`, `CropPicking`, `SoilMemory`, `Npk` and the air components |
| `src/engine/sim_boot.rs` | registration and the DataStore channels |
| `src/engine/garden_mirror.rs`, `src/gui/pages/inventory.rs` | the Garden page |
| `src/save_load.rs` | save, load, `catch_up_world` |

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/game/farming.md`.

- `game/farming.md` (at 1e9c3e1c5): the abstract farming spec of March 2026, written before any of it was built.
- `game/farming/README.md` (at 1e9c3e1c5): the index of that spec's folder, with its states and processes pages.
- `game/farming/states.md` (at 1e9c3e1c5): the crop state fields first planned (`biomass_index`, `root_index`, `canopy_index`, six stress accumulators, a nine-stage enum); none was built: the code keeps `CropInstance`, `CropSoil`, `SoilMemory` and the per-species stages of plants.csv.
- `game/farming/processes.md` (at 1e9c3e1c5): the March 2026 process spec (prepare_plot, transplant and prune were never built).
- `game/gardening.md` (at 1e9c3e1c5): the March 2026 idea of teaching real gardening through gameplay; the quests that teach it are in [quest-chains.md](quest-chains.md).
