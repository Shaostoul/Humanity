# The body and its health: vitals, wounds, illness, treatment, falls, sleep and intake

**Status (2026-12-11):** built, in one body pass that runs every frame. The meters and their real-scale
clocks since v0.1005 (2026-07-27), on the one game clock since 2026-09-27, exact at any frame rate
since 2026-10-05 (BUG-164). Illness as water loss since 2026-10-05 (BUG-162); botulism and the
medbay since 2026-11-21. Wounds and healing by itself since 2026-10-12 (first-hour audit S8). Falls
since 2026-10-20. Sleep in a bed and the short rest since 2026-09-27. The intake ledger since
2026-11-20. Off levels for illness, body heat and death since 2026-11-11. Hours in stuffy or thin air
since 2026-12-22 (section 2.3; that part checked against the code 2026-12-23). **Dormant in the running
game:** burns (only the deferred `FireSystem` gives them), bites (no predator spawns with the shipped
data, section 6), `AgingSystem` (deferred), and every status-effect modifier except `speed` and
`energy_use`.
**Planned:** wounds by body region and the body's load (loadouts.md rungs 7 and 9), the field
lifeline and Hardcore (respawn-and-revival.md).

**Code:** `crates/humanity-systems/src/food.rs` (`FoodSystem`, the owner of the body's meters),
`wounds.rs`, `illness.rs`, `treatment.rs`, `medbay.rs`, `falls.rs`, `sleep.rs`, `status_effects.rs`,
`intake.rs`, `body_heat.rs`, `bad_air.rs`, `death_pack.rs`; `crates/humanity-core/src/ecs/components.rs` (`Vitals`,
`Health`, `StatusEffects`, `Dead`), `crates/humanity-core/src/physics/landing.rs`.
**Data:** `data/status_effects.csv` (schema `schemas/status_effect.toml`), `data/medical/wounds.ron`,
`illnesses.ron`, `treatments.ron`, `falls.ron`, `bad_air.ron`, `data/food_system.ron`, `data/food/item_profiles.ron`,
`data/rooms.ron` (the medbay room type), `data/gameplay/levels.json`.
**Related:** [body-heat.md](body-heat.md), [death-and-your-pack.md](death-and-your-pack.md),
[respawn-and-revival.md](respawn-and-revival.md), [movement-aboard.md](movement-aboard.md) (how the
walk reports a landing), [cooking.md](cooking.md), [preserving.md](preserving.md),
[quest-chains.md](quest-chains.md) section 2.6 (first aid), [loadouts.md](loadouts.md),
[creatures-and-combat.md](creatures-and-combat.md), [farm-animals.md](farm-animals.md).

## 1. What it is for

The player's character has a body that needs what a real body needs: food, water, rest, air and a
livable temperature. It can be hurt (a bite, a burn, a fall), fall ill (spoiled or raw food, a
badly canned jar), heal by itself over days, and be treated (a bandage, antibiotics, the medbay).
The numbers come from published human biology wherever a source exists, and each data file names
its sources. The point is teaching: a person who learns here that dehydration kills in about three
days and a ten-minute nap is the most refreshing one has learned something true.

Every part follows the house rule for deep systems (CLAUDE.md, "Dual modes"): a realistic level, a
softened default, and an Off level where turning the system off makes sense.

## 2. How it works

### 2.1 One owner, one pass

`FoodSystem::tick` (`food.rs`) owns every meter of the body: the `Vitals` component (satiation,
hydration, energy, oxygen, core temperature, waste) and `Health` (0 to 100 for the player). Wounds,
illness, treatment, the medbay, sleep and body heat are modules of data and rules that the food
system calls in its pass; none of them changes a meter itself. `MedicalSystem` was deleted on
2026-10-12 rather than registered, because it would have been a second system changing Health every
frame (`wounds.rs` module doc). The order of one tick:

1. **Requests.** Eat (`consume_request`), Drink (`drink_request`), Use a medical item
   (`use_item_request`), the medbay's treatment, Rest (a short nap), Sleep (a bed), Compost.
2. **Needs.** For each body with `Vitals` and `StatusEffects` that is not `Dead`: hunger, thirst
   (plus what an illness takes and what sweat takes), tiredness, breath, body heat, sustained
   acceleration (`flight::harm_per_sec` against the `crew` row of the flight data), and waste. Low
   meters apply conditions (`hungry`, `thirsty`, `fatigued`, `hypoxia`, `suffocation`, `unsanitary`).
3. **Wounds.** Injuries pushed onto the body since its last tick become wounds
   (`Wounds::take_injuries`); wounds take what they take (`Wounds::harm`).
4. **Status-effect damage and healing** from `status_effects.csv` (`damage_per_tick`,
   `healing_per_tick`, normalised by `tick_interval_s`).
5. **An illness's own harm** (`Illnesses::harm`, botulism today), then **healing by itself**
   (`Wounds::healing`), then the sum is applied to Health once, through `change_exactly`.
6. **Death.** If the player's health reached 0 this tick, the largest single drain this tick is the
   cause ("dehydration", "blood loss", "a fall"; "dehydration from Food Poisoning" when an illness
   was taking the water), `Dead { cause }` is inserted and the cause goes to the `player_death` slot
   for the death screen.
7. **Countdown.** Wounds that go bad roll their chance, healed wounds and passed illnesses are
   told, and every effect counts down (`StatusEffects::tick_with`).
8. **Spoilage** of food carried, in vessels and in home storage (see [preserving.md](preserving.md)).

### 2.2 Two clocks

The body's daily needs run on **game seconds** (`time::scaled_dt`), so the time-speed setting and a
night asleep move them with the crops: hunger, thirst, tiredness, waste, urine, starving,
dehydrating, illness, wounds and healing. What answers to this moment runs on **real seconds**:
breath, body heat, acceleration and timed buffs, because at 72x speed a held breath would otherwise
last half a real second. At time speed 1 the two agree. `StatusEffectDef::on_game_clock` says which
clock an effect counts: a `disease` or a `wound` row counts game seconds.

### 2.3 The meters (real scale)

All in `food.rs`; each constant carries its source in a comment there.

| Meter | Rate | Threshold | Harm when empty |
|---|---|---|---|
| Satiation | full to empty in 7 days | `hungry` below 25 | starvation: 100 health over 14 days |
| Hydration | full to empty in 2 days (about 50 mL a point, 2.5 L a day) | `thirsty` below 25 | dehydration: 100 health in 1 day |
| Energy | 75 points in 17 waking hours; nothing while asleep in a bed (BUG-337) | `fatigued` below 25 | none |
| Oxygen | runs down below 10.0 kPa of oxygen in the lungs (about 5,000 m up), faster the thinner the air: with no air at all, 5 s to `hypoxia` and 10 s to nothing in Realistic, four times as long in Station-supplied (`no_oxygen` in `data/medical/bad_air.ron`); above 6.1 kPa it stops at 25. Recovers 12 a second in good air | `hypoxia` below 50 | `suffocation`: 8 health a second |
| Core temperature | the Gagge two-node heat balance ([body-heat.md](body-heat.md)) | hypothermia below 35 C, heat exhaustion above 39 C | by level |
| Waste | fills in 3 days, plus 4 a meal | `unsanitary` above 75 | none |

**Hours in stuffy or thin air** (`bad_air.rs`, `data/medical/bad_air.ron`, since 2026-12-22;
[ship-life-support.md](ship-life-support.md) 12.6 has the sources). A body follows the air it is in:
two thirds of the way in a day for carbon dioxide, in a quarter of an hour for oxygen. Four lines,
each a status effect that lasts while the line is passed and goes slowly in good air:

| Effect | Comes on | What it does |
|---|---|---|
| `air_headache` | over 3,700 ppm of carbon dioxide | shown and said; it slows nothing |
| `air_tiredness` | over 5,900 ppm | energy runs down a quarter faster (`energy_use`) |
| `short_of_breath` | under 15.7 kPa of oxygen | walking 15% slower |
| `thin_air` | under 13.9 kPa of oxygen | walking 30% slower |

They are put on the body only in the Realistic level of Settings > Gameplay > Ship life support.
Station-supplied, the default, says so once as each line is passed and does nothing else.

A day's food is 2,000 kcal (`DAILY_KCAL`); a food puts back its grams (`item_profiles.ron`
`portions`) times its kcal, and the water it carries. A drink puts back its litres times its water
share. A new character starts at 80 satiation and hydration. Compost turns each 25 waste into one
fertilizer and draws off the home's urine tank by the person-day (the tank holds 13.3 person-days).

**Exact at any frame rate (BUG-164).** A frame's share of a day's need is below an f32's step near
100, so every per-frame change goes through `change_exactly`, which carries what rounding held back
to the next frame (`BodyCarry`), and an effect's time left is an f64 (`ActiveEffect::remaining`).

### 2.4 Illness

An illness is a status effect of type `disease` with a row in `illnesses.ron`.

- **Food Poisoning** comes from eating spoiled food (always, and the food feeds a quarter) or raw
  food (by the profile's `raw_consumption_risk`, drawn from the run's seed when it set one,
  BUG-333). It does no harm of its own: it takes 1.5 L of water a day for its course (2 days
  Realistic), so the harm is dehydration when the player does not drink. Drinking while ill keeps
  only part of a drink's water (`drinks_while_ill`: oral rehydration solution all of it, juice,
  energy drinks, coffee and tea half, any other drink three quarters). Eating more bad food while ill does not restart it
  (`again_adds_h: 0`).
- **Botulism** comes from a home-canned jar with a risk (`preserving.rs`, food_system.ron
  `botulism_risk`). It takes 1 health a game hour; Realistic kills unless the medbay treats it,
  Forgiving takes half and never below a quarter of full health (`forgiving_floor: 0.25`).

Any illness stops healing by itself while it lasts.

### 2.5 Wounds and healing

An `Injury` (`Bite`, `Heat { dose_s }`, `Fall { impact_m_s }`) is pushed onto a body with
`wounds::injure`, which adds the non-saved `Injuries` component; the next body pass makes wounds of
them. Each wound is a status effect of type `wound` with a row in `wounds.ron`.

| Wound | Course (Realistic) | What it does |
|---|---|---|
| Bleeding (a bite) | 10 minutes | 36 health an hour (about 6 in all); stops healing; a Bandage or Medkit ends it |
| Bite Wound | 10 days | may go bad at 24 h: 16% uncared, 6% cared for |
| Burn, red skin / blistered / deep | 6 / 14 / 42 days | depth by seconds of fire at full intensity (1, 3, 10 s); 1 health a second in the fire; blistered and deep may go bad |
| Sprained Ankle / Broken Ankle / Broken Leg (a fall) | 14 / 42 / 84 days | walking at 0.75 / 0.4 / 0.3 speed |
| Infected Wound | 10 days | 0.3 health an hour; stops healing; Antibiotics end it (tag `bacterial`) |

**Care.** A Bandage, a Medkit or Antiseptic cleans and covers the wounds that can go bad
(`wound_care`, kept as long as the longest such wound); a new wound is not covered by an old
dressing.

**Healing by itself** (`Wounds::healing`): from no health to full in 21 ordinary days Realistic, 3
days Forgiving; 1.8 times as fast asleep in a bed; half as fast while Hungry or Thirsty; not at all
in a tick where anything took health, nor while bleeding, infected or ill.

### 2.6 Falls

The harm is the speed the floor stops the body, not the height, so the same rule holds under the
ship's spin gravity, on the Moon and on Earth (`falls.rs`). Both walking models report it: aboard,
the renderer's `CameraController::update_first_person`; on a planet, `surface_move::radial_step`.
Both feed one `FallWatch` (`physics/landing.rs`), which ignores landings below 1 m/s
(`LANDING_M_S`), landings after dev flight, a teleport or driving, and landings in water. Once a
frame `src/engine/frame_bridges.rs:45` hands a landing to `falls::player_landed`, which pushes
`Injury::Fall`. [movement-aboard.md](movement-aboard.md) describes the walk itself.

`falls.ron` (speeds from published fall heights through v = sqrt(2 g h)): 6.26 m/s (a 2 m drop on
Earth) takes 2 health and sprains an ankle; 7.73 m/s (10 ft) takes 10 and breaks an ankle; 10.93
m/s (20 ft) takes 35 and breaks a leg; 13.39 m/s takes 60; 17.29 m/s (50 ft) takes 100. Straight
lines between points. Forgiving reads every landing at 0.7 of its speed.

### 2.7 Treatment and the medbay

**Use** (Avatar page): the items with a row in `treatments.ron` show a Use button
(`treatment::has_use`). A row restores `heals` health (Bandage 5, Medkit 30, Advanced Medkit 50),
ends the effects carrying a tag in `ends` (`bleeding`, `bacterial`, `toxin`), and may `cares`. An item
that would do nothing is kept, and its row says why in plain words (painkillers: "the game does not
model pain yet").

**The medbay** (`medbay.rs`): botulism's treatment. The main loop publishes each frame whether the
player stands in a room of type `medbay` (`crates/humanity-systems/src/medbay.rs`, `at_medbay`; path checked 2026-12-16); the Avatar page's
"Get treated" button or [E] in a medbay asks for it; the food system ends every illness whose row
says `medbay_treats`. Asked anywhere else, it is refused with words that say where to go.

### 2.8 Sleep and the short rest

- **A bed** (a built piece or home machine that `provides: "rest"`): `sleep::request`; the clock runs
  at 7,200x for 8 game hours (`SLEEP_HOURS`), about 4 real seconds, so every system lives through the
  night by its own rules (crops, crafts, the sun). The sleeper wakes with full energy and `rested`.
  In a shared world the host's clock wins and sleep is refused with a notice.
- **Rest button**: a 10-minute nap (Brooks and Lack 2006). It repays ten minutes of sleep and gives
  `refreshed` for 155 minutes, which holds off the fatigue slowdown unless energy is below 10.

### 2.9 Intake ledger

`intake.rs` keeps what the body took in over the last 24 game hours, in hourly buckets: water, kcal,
protein, carbohydrate, fat, fibre, vitamins (shares of the US FDA Daily Value) and minerals, written
in `consume` for what the body kept. Saved with the body (`BodySave::intake`). Read by the quests'
`intake.*` readings ("Take in 2.5 L of water in one day"). Nothing in the body reacts to a vitamin or
mineral shortfall yet.

### 2.10 Death and respawn

Summarised from [death-and-your-pack.md](death-and-your-pack.md): on respawn the body gets full
health, food, water and energy raised to at least 60, full oxygen, 37 C and its status effects
cleared (`src/engine/frame_settles.rs`, `pending_respawn`). Simplified keeps everything; Realistic
leaves the backpack where you fell; Off (`DeathMode::Off`) holds the player's health at 1
(`OFF_HEALTH_FLOOR`) in the food system and the combat system. Nothing of respawn-and-revival.md is
built.

### 2.11 What the player sees

The HUD's vitals rows (`vital_rows` in `src/gui/pages/hud.rs`), chosen by Settings' HUD survival
bars (Always, When low, Off = health only); one row for each wound and illness naming what helps
(`wounds::care_lines`), coloured by its `severity`. One-line notices on the `player_notices`
channel ("You are bitten. You are bleeding."). The Avatar page's Use and "Get treated" buttons.
The death screen with its cause. Words for illnesses are i18n keys (`illness.botulism.*`); the
older rows in `wounds.ron`, `treatments.ron` and `illnesses.ron` still carry English in the data.

## 3. Data and modding

| File | Format | What matters | Reload |
|---|---|---|---|
| `data/status_effects.csv` | CSV, `schemas/status_effect.toml` | `type` (a `disease` or `wound` counts game seconds), `duration_s` (a disease's or wound's Realistic course, game seconds), `stat_modifier` (`stat:value:op`; only `speed` and `energy_use` are read), `damage_per_tick`, `healing_per_tick`, `tick_interval_s`, `tags` (what medicine ends it) | loaded at startup and again at each world entry (`engine/registries.rs`, `world_load.rs:466`) |
| `data/medical/wounds.ron` | RON | `forgiving` shares (course 0.5, harm 0.5, goes bad 0.25), `healing` (21 / 3 days, asleep 1.8, slowed 0.5), `care`, `bite`, `burns`, one row per wound (`health_per_h`, `stops_healing`, `goes_bad`, `severity`, the words) | read once when the simulation is built (`FoodSystem::new`): restart the game |
| `data/medical/falls.ron` | RON | `harm` (m/s to health), `steps` (m/s to wound), `forgiving.speed_share` 0.7 | restart |
| `data/medical/illnesses.ron` | RON | `water_l_per_day`, `health_per_h`, `forgiving_floor`, `medbay_treats`, `drinks_while_ill` | restart |
| `data/medical/treatments.ron` | RON | `item`, `heals`, `ends` (tags), `cares`, `used`, `no_help` | restart |
| `data/food_system.ron`, `data/food/item_profiles.ron` | RON | nutrition profiles (kcal, water, raw risk, spoilage hours), which items are food, portions and drink litres | restart |
| `data/gameplay/levels.json` | JSON | the levels below | the file is read once a run (`gameplay_levels::file`); a level chosen in Settings applies within a frame |

Every one of these loads disk first with a copy built into the exe as the fallback
(`embedded_data::load_data_or_embedded`, BUG-163): a file this version cannot read is set aside, with
one log line, for the built-in copy. `status_effects.csv` refuses a row with a column it does not
declare (`deny_unknown_fields`).

**Safe to change:** any number in the medical files and any `duration_s`, `stat_modifier` (for
`speed`) or `tags` in `status_effects.csv`. A new wound is a `wound` row in the CSV plus a row in
`wounds.ron`; a new medicine is a `treatments.ron` row naming a tag. **Needs code:** a new kind of
`Injury`, a new stat the game should read, or a new illness that does something other than take
water or health.

### Levels (Settings > Gameplay)

| Setting (`levels.json` id) | Levels, gentlest first (default in bold) | What each does |
|---|---|---|
| Vitals drain (`vitals_drain`) | Off 0, Slow 0.5, **Real time 1**, Fast 2; a slider 0 to 3 | scales hunger, thirst, tiredness, illness water loss and sweat (`vitals_drain_scale`) |
| Illness and injury (`illness`) | Off, **Forgiving**, Realistic | Off: no illness, no wound, falls and burns take no health, anything already on the body heals at once. Forgiving: half the course and harm, a quarter of the chance to go bad, falls read at 0.7 of their speed. Realistic: the data as given |
| Body heat (`body_heat`) | Off, **Forgiving**, Realistic | see [body-heat.md](body-heat.md) |
| Death (`death`) | Off, **Simplified**, Realistic | see 2.10 |

With no setting published (headless tests, the relay) illness and body heat read as Realistic and
death as Simplified. In a server's shared world these levels are the server's
([server-rules.md](server-rules.md)).

## 4. Interfaces

- **Callers in:** the GUI and frame bridges write the request slots `consume_request`,
  `drink_request`, `use_item_request` (`treatment::USE_REQUEST_KEY`), `medbay_treatment_request`,
  `rest_request`, `sleep_request` (`sleep::request`, from `construction::uses` and
  `engine::built_uses`), `compost_request`. `engine::survival_env` publishes `environment_context`,
  `illness_mode`, `body_heat_mode`, `death_mode` each frame; `frame_save_editor.rs` publishes
  `vitals_drain_scale`. Anything that hurts a body calls `wounds::injure` (combat, fire, falls).
- **Calls out:** `player_notices` (one-line notices), `player_death` (the cause), quest events
  (`eat_*`, `drink_*`), skills practice (composting), `push_game_event` (newly hungry, thirsty or
  short of air), `time::request_speed_hold` (sleep).
- **Movement:** `src/engine/frame_move_setup.rs` folds the `speed` modifiers of the player's effects
  and worn gear into `CameraController::speed_multiplier`.
- **Save:** `Vitals`, `Health`, `StatusEffects`, `Dead { cause }`, the intake ledger and the urine
  tank are saved; `Injuries`, the body heat state (beyond the core) and the rounding carry are not.
- **Dev tooling (permanent):** `src/engine/body_probe.rs` reports health, wounds and landings over the
  dev IPC, and its showcase `illness` verb sets the Illness level; `scripts/verify-falls.js` (judged by
  `scripts/lib/falls-judge.js`) is the rig that watches a fall reach the body.

## 5. Rules that must stay true

- **One owner of the meters.** Every per-frame change to `Vitals` and the player's `Health` is made by
  `FoodSystem`. The one-off changes made elsewhere are a creature's blow (section 6), an ability's
  energy cost and healing (`abilities.rs`), respawn, and loading a save. A new harm pushes an
  `Injury` or a status effect; it never writes Health itself.
- **Exact at any frame rate.** Per-frame changes go through `change_exactly`; effect timers stay f64.
  `food_frame_rate_tests.rs`; `wounds_tests.rs::the_same_seconds_in_a_fire_do_the_same_harm_at_30_and_240_frames_a_second`.
- **Off means off.** `wounds_tests.rs::illness_and_injury_off_means_no_wound_no_illness_and_no_harm`,
  `death_off_means_the_player_cannot_die`; body heat Off in `body_heat_tests.rs`.
- **Every level is understood by its system.** `src/gui/gameplay_levels.rs`
  `every_level_is_understood_by_its_system`.
- **Every CSV column is a field.** `status_effects.rs` refuses unknown columns (BUG-162).
- **The shipped data holds together.** `wounds_tests.rs::the_shipped_wound_data_is_whole`; the food
  coverage tests in `food.rs` (every food has a profile, a portion and a water share).
- **A killing blow leaves no wound on the respawned body.** `a_killing_bite_leaves_no_wound_on_the_respawned_body`.
- **Seeded draws.** Illness from food and wounds going bad draw from `sim_seed::Stream` (BUG-333).
- **Falls through the real walk.** `src/gui/crossing_tests/wounds.rs` walks the renderer's camera
  controller off edges on Earth and the Moon.

## 6. Limits and known gaps

- **Burns cannot happen in play.** Only `FireSystem` (`fire.rs`) pushes `Injury::Heat`, and it is in
  `DEFERRED_SYSTEMS` (`tests/engine_wiring_lint.rs`). The built campfire (`construction/fires.rs`)
  warms the body but never burns it. Tests drive `FireSystem` directly.
- **Bites need a predator, and none spawns.** The wolves were removed from
  `data/entities/wild_spawns.ron` in v0.1025, and Hostile wildlife defaults to Off. Only a creature
  placed with the Dev page bites ([creatures-and-combat.md](creatures-and-combat.md)).
- **The combat system writes Health directly** (`combat/mod.rs`, `health.current - mitigated`), in
  f32 and outside the food system's carry, and so does an ability's healing. Both are one-off
  changes, which BUG-164's rule allows; the blow honours Death Off.
- **Only `speed` and `energy_use` are read** (`energy_use` since 2026-12-22, `food.rs`). Every other stat in `status_effects.csv` (`xp_gain` on Rested,
  `stamina_regen` on Well Fed, `max_hp`, `armor`, `hunger_rate`, `vision_range`) does nothing;
  `stackable`, `max_stacks` and `damage_type` are read but not acted on (the CSV header says so).
  Many rows (plague, flu, curses, spells) are never applied by anything.
- **What the game does not model yet**, said so in its own data: cooling a burn, splinting, a doctor
  for breaks, pain, allergies, vitamins and minerals in the body (the ledger records them; nothing
  reacts), long-term zero-g effects on bone and muscle (`food.rs`, deliberately not a per-second
  drain).
- **Region-less wounds.** A wound belongs to the whole body; a broken leg slows walking but does not
  stop a two-handed grip. Planned: loadouts.md rung 7.
- **The medical RON files need a restart** to apply an edit; `status_effects.csv` reloads on world
  entry. The schema's "Hot-reloadable: Yes" overstates both.
- **`AgingSystem` is deferred** (`aging.rs`, `data/aging_fitness.ron`): nothing has an age that
  advances.
- **Mixed word sources.** Botulism's words are i18n keys; the older medical rows hold English in the
  data, outside `data/i18n/en.json`.

## 7. What is next

Written plans:

- **Wounds by region, hit locations, per-region armour**: [loadouts.md](loadouts.md) section 7.6,
  rung 7 ("wounds gain a region"). **The body's load** (Pandolf energy into energy and body heat):
  rung 9.
- **Respawn and revival** (the field lifeline, Hardcore's costs): [respawn-and-revival.md](respawn-and-revival.md),
  designed 2026-11-03, nothing built, with questions for the operator in its section 9.
- **First aid teaching chains** (Dress a Wound, Cool a Burn, When Water Leaves You):
  [quest-chains.md](quest-chains.md) section 2.6.
- **Body heat's missing inputs** (shelter from built roofs, wet clothes): [body-heat.md](body-heat.md),
  "Not modelled yet".

Suggestions (this writer's, not plans): register `FireSystem` or give the campfire its own burn so
the burn data is reachable; let a creature's blow reach Health through the body pass, as its wound
already does; move the older medical rows' words into `en.json`.

## 8. Where to look

- `crates/humanity-systems/src/food.rs`: `FoodSystem::tick` (the body pass, from line 1064), the meter constants, `change_exactly`.
- `crates/humanity-systems/src/wounds.rs`: `Injury`, `injure`, `Wounds::take_injuries`, `harm`, `healing`, `going_bad`, `care_for`.
- `crates/humanity-systems/src/illness.rs`: `Mode` (the Illness and injury levels), `Illnesses::water_l`, `harm`.
- `crates/humanity-systems/src/treatment.rs`, `medbay.rs`: Use and the medbay.
- `crates/humanity-systems/src/falls.rs`: `Falls`, `player_landed`; `crates/humanity-core/src/physics/landing.rs`: `FallWatch`, `landing_speed`.
- `crates/humanity-systems/src/sleep.rs`: `tick`, `short_rest`.
- `crates/humanity-systems/src/status_effects.rs`: `StatusEffectDef`, `net_stat_multiplier`.
- `crates/humanity-systems/src/intake.rs`: `IntakeLedger`.
- `src/engine/survival_env.rs` (`publish_levels`), `frame_move_setup.rs` (speed), `frame_settles.rs` (respawn), `medbay.rs`, `body_probe.rs`.
- `src/gui/pages/hud.rs`: `vital_rows`, `draw_death_screen`.
- Tests: `crates/humanity-systems/src/wounds_tests.rs`, `illness_tests.rs`, `food_spoilage_tests.rs`, `food_frame_rate_tests.rs`, `body_heat_tests.rs`, the `nutrition_tests` in `food.rs`, `src/gui/crossing_tests/wounds.rs`, `scripts/verify-falls.js`.
