# Survival quest chains: water, food, warmth, air, cleanliness, first aid and rest

<!-- planned files: data/water/treatment_methods.ron -->

**Status (2026-12-22):** the plumbing (section 4.3, rung 0) and eleven quests are built, on
2026-11-20 and 2026-11-21: Water First; Food First with Grow Your Own, Cook It Through, Keep It, Dry It
and Can It; A Night's Sleep; Clean Hands; Ready for Accidents and When Water Leaves You. Section 4.3a
says which of their steps still wait, and for what. The rest of section 2 is design, and the next
piece is the Water chain (4.1), which needs a model of what is in the water (P5).

**Code:** `crates/humanity-systems/src/quests/` (the quests, their joins, objective kinds, readings and
chains), `crates/humanity-systems/src/intake.rs` (what the body took in over the last day),
`src/engine/quest_hooks.rs` (what the pages report), `src/gui/pages/quests.rs` with
`src/gui/pages/quests/chain_window.rs` (Avatar's Quests section), and `hud_quest` in
`src/gui/pages/hud.rs`.
**Data:** `data/quests/survival.ron` (the shipped steps, each fact's source beside it),
`data/quests/tutorial.ron` (Start Farming's join), `data/how_to/`,
`data/sim/routines/survival_week.ron` (the soak that plays every shipped chain to its end).

**Its neighbours:** [how-to.md](how-to.md) (the real procedures a quest step links),
[cooking.md](cooking.md) and [preserving.md](preserving.md) (the models behind Cook It Through, Dry
It and Can It), [body-and-health.md](body-and-health.md),
[progression-skills-gear.md](progression-skills-gear.md) and
[gameplay-loop-map.md](gameplay-loop-map.md) (the design bible).

**The record:** each fact's sources with the words quoted, what each source says where they
disagree, the steps as first designed where the building replaced them, and the build notes of
2026-11-20 and 2026-11-21 are word for word in
[the record](../history/2026-10-quest-chains.md), under the section numbers used here.

**The rule for facts:** a fact goes on a screen only after its own refutation pass (the house rule
for teaching data: a previous round of researched species records lost 48 of 60 on adversarial
review, almost all on the fields that can hurt someone). The facts of section 3 had theirs on
2026-10-30: [the finding](../reference/findings/2026-10-30-quest-chain-facts-review.md). Each rung
checks again the facts it ships.

**Checked against the code 2026-12-22**, when this document was split from its record. Corrected:
- `prerequisite` is gone, and `after` with its joins is what the code reads (1.1, 1.2, 1.4); the
  tracked quest, the chain window, the intake ledger and the kinds Drink, Keep, Learn, Cook and
  Preserve exist (1.5, 1.6, 2.10, 4.2);
- the meters are on Avatar's Status section, not `Inventory > Status`, and a home's air is on the Your
  home page, not `Home > Air` (section 2). The Garden left Avatar for Your home on 2026-12-20, and the
  shipped lines of Grow Your Own still say "press I, Garden", which opens Avatar (2.2);
- there is one start, the Homestead: the Cabin went on 2026-12-18 (1.3, 1.7);
- the Homestead is one plot of the generated ship since 2026-12-18. Its water comes from the ship's
  main, not from rain, and no start carries the wild nodes (berry bush, clay pit, sand pit, salt flat,
  fallen log), so every step that uses one waits for them (2.1, 2.4, 4.3a);
- `cook_canned_food` became Can Carrots and Can Potatoes, in the pressure canner (3.5);
- four rewards differ from the first design (2.1, 2.2, 2.7), and the skills list of 2026-11-15 has no
  `engineering` or `shelter_building`, which rewards still to be built name (section 2);
- a `Keep` streak keeps the game second it began, not a count of minutes (2.10);
- the nine changes the refutation pass asked for outside section 3 had not been made: they are now
  (3.7).

## Why

The operator, 2026-10-30:

> "Can you think up a bunch of useful quest chains? (I forget how we were differentiating
> quests/tasks.) They could be things like 'hydration' and a simple meter to watch for. Then
> branches could be like purify water with evaporation and another for reverse osmosis and so
> forth. Another one for food with its own branches."

The game teaches real survival skills through simulation (the two realities, `two-realities.md`). The body's needs
are already simulated at real scale: Hydration empties in about two days and then kills in about
one more, Satiation empties in about a week (`crates/humanity-systems/src/food.rs`, v0.1005 "REAL SCALE"). What the
game does not yet do is lead a player through *how* to meet those needs the way a person would have
to in life. These chains do that, one need at a time, with a branch for each real method.

## Quests, tasks and how-tos: which is which

The operator asked, so here it is in one place:

| Word | What it is | Which reality | Where it lives |
|---|---|---|---|
| **Quest** | The game's path: a story goal with steps the game checks, rewards (items, skill XP), and the HUD's quest line. | Sim only | Avatar's Quests section; `data/quests/*.ron`; `crates/humanity-systems/src/quests/` |
| **Task** | A person's own real to-do. The Tasks page also holds the learn-by-doing guide panel (`data/onboarding/quests.json`), which is platform onboarding, not gameplay. | Real only | Tasks page |
| **How-to** | A real procedure as data: steps, checks, safety notes, sources. The game can render one too. | Real, and Sim where the game models it | How-to page; `data/how_to/` |

Operator, 2026-08-16: "Quests is for gameplay stuff and Tasks is for not-game stuff". The join
between them is the how-to: a quest step can say **Learn: Boil water to make it safe to drink**,
which opens the real how-to (`docs/design/how-to.md`, "How it connects to the other pages", the
Quests row). Proposed here: finishing a quest can offer **Do it for real**, which adds the real
how-to to the person's Tasks when they press it (that page's Tasks row), and a quest never writes
to Tasks on its own.

## 1. How chains and branches work in the data

### 1.1 What the code does today

A quest is a `QuestDef` (`crates/humanity-systems/src/quests/mod.rs`): `id`, `name`, `description`,
ordered `steps`, item `rewards`, `xp_rewards`, `after` (what must be finished first, 1.4) and `starts`
(which starts it is offered to, empty for all). Each step has a `description` (the HUD line) and one
`QuestObjective` (`objectives.rs`): `Gather`, `Craft`, `Make`, `Harvest`, `Build`, `Travel`, `Talk`,
`Eat`, `Plant`, `View`, and since 2026-11-20 `Drink`, `Keep` and `Learn` (2.10), `Cook`
([cooking.md](cooking.md)) and `Preserve` ([preserving.md](preserving.md)), and since 2026-12-27 `Do`
(something the game notices by itself, one of `quests::ACTS`: a hello in chat or to one of the crew, a ride on the
tram, and since 2027-01-02 a mirror used, a look all round and the sky watched from a seat: `engine/doings.rs`). Two
marks came with a guest's first steps ("Around the Ship"): `needs_home` (it waits, no step done and nothing said, off the HUD and not
offered, while the player is a guest with no home aboard) and `shows_way` (the game leads the player to
where each step is done, once a step: `engine/quest_hooks.rs` `show_the_way`). That is a `Travel` step's place, and since 2027-01-02
any other step's `place` (`QuestStep::goes_to`), which only says where the line leads: doing it elsewhere counts as well. The player
switches the line off beside their quests (`settings.quest_way`), and loses nothing by it.

When a quest completes, `QuestSystem::tick` accepts **every** quest whose `after` names it and is now
met, and that is not already active or done, and posts one notice: "New quests: A, B and C." A quest
with `after: None` that is not an opening shows in the Avatar page's Quests section under Available,
where the player accepts it. An item reward the backpack has no room for goes to home storage, and
the completion notice says so.

Counting rules that matter for chains:

- Count steps (every kind but `Gather`, `Travel` and `Keep`) count events from the moment the quest was
  accepted, so a thing done early is not wasted.
- `Gather` counts what is carried plus what the home holds, live.
- `Travel` and `Keep` count only on their own step.

### 1.2 A branch is several quests naming the same quest

So a chain like Water is a tree in the data with no new machinery:

```
water_first                     (offered: after None)
  └── water_unsafe              (after water_first)
        ├── water_boil          (after water_unsafe)   these all start together
        ├── water_disinfect     (after water_unsafe)   when water_unsafe finishes;
        ├── water_filter        (after water_unsafe)   finishing one never cancels,
        ├── ...                                         hides or locks another
```

**A branch never locks the others** (the operator's default for now). There is no `excludes`
field and none is proposed: doing the boiling branch does not close the filter branch, and the
player may do every branch, in any order, or none.

### 1.3 Chain roots are offered, not forced

Each chain's first quest has `after: None`, so it sits under Available in the Avatar page's Quests
section. The call made here: the opening (then First Steps; Around the Ship since 2027-01-02) does not auto-accept seven survival chains at
once, which would flood the HUD in a new player's first minutes. Available is where a player meets
them; the opening's last notice can point there.

### 1.4 Joins: "after any of these" (engine piece P1, built 2026-11-20)

Some quests make sense after *any* of several branches: "Water for Bad Days" (storing safe water)
belongs after the player has made water safe by whichever method they chose. One prerequisite cannot
say that, so `after` replaced it (`crates/humanity-systems/src/quests/after.rs`):

```ron
after: AnyOf(["water_boil", "water_disinfect", "water_filter", "water_sun", "water_distil", "water_ro"]),
// the other forms:  after: None   after: Quest("water_first")   after: AllOf([...])
```

When any quest completes, every quest whose `after` is now satisfied, and that is not active or done, is
accepted. `AllOf` is for capstones only (section 2.9). The shipped-quest test that checks every
objective's ids resolve (`shipped_quest_objective_ids_all_resolve`) also checks every id in `after`
names a quest.

A quest whose `after` was already met before it existed (one added in an update) is offered under
Available instead of starting by itself.

### 1.5 The HUD line with several quests running (engine piece P2, built 2026-11-20)

Once branches run side by side, the player needs to choose which one the HUD shows.
`QuestTracker::tracked` holds it, set by **Show on HUD** on an active quest in the Avatar page's
Quests section; the HUD shows the tracked one, else the most recently accepted (`hud_quest` in
`src/gui/pages/hud.rs`). It is saved with the tracker.

### 1.6 What the player sees of a chain

Clicking a quest opens its chain (`quests/chain.rs`, `quests/chain_window.rs`): normal play shows only
what the player has reached, and the Dev play mode with its cheats on shows every step of every
quest. So each quest's `description` must state the whole goal on its own, without leaning on later
steps, and no step's line should only make sense after reading a later one.

### 1.7 Rules for writing a step

- **The HUD line is at most 64 characters with its counter** ("text (3/6)"): about 55 characters of
  text. `every_step_of_every_shipped_quest_fits_the_hud_line` already holds every shipped quest
  to it. The lines in section 2 were counted to fit.
- **A line names what the game shows** (the key, page, button), as the opening does. A rename must
  not leave a line pointing at nothing: extend `every_step_of_the_opening_names_what_the_game_shows`
  to these chains when their data is written.
- **A method's own branch uses `Craft` with its recipe; a goal that any method meets uses `Make`
  or a reading.** "Boil it" must be boiled; "store 20 L of safe water" can be water made safe any
  way.
- **The game never teaches a result safer than life.** A treatment joins the game only when what it
  does in the game is no safer than what it does in life. That is why chemical disinfection and
  filters wait for the water contents model (P5) instead of shipping as "makes Purified Water".
- **Every chain works at every level of play.** Quests do not change with Settings > Gameplay; the levels
  they run under do (`data/gameplay/levels.json`): Illness (Off, Forgiving or Realistic), the Vitals
  drain, Cooking and Preserving (Simplified, Guided or Realistic), and Making things (Simplified or
  Realistic, `docs/design/how-to.md`). A step that counts a made thing counts it either way.
- **Each start can finish what it is offered.** A survival quest is offered only to starts whose home
  has what its steps use (`starts: Vec<String>`, empty for all). The openings are held to this by
  `every_shipped_home_has_what_the_starter_quests_need`; every shipped survival quest names
  `homestead`, the only start there is, and the soak plays each of them to its end there. A second
  start needs a test that reads each offered quest against each start's kit and machines (P10).

### 1.8 Cost

Quests are checked on the current step of each active quest, once a tick. The new kinds read a
few numbers (a vital, a home reading, a ledger total) and compare; the ledger updates on each
eat or drink event, never by scanning. Budget: under 0.01 ms a frame for the whole quest system
with every chain active, measured by the frame-cost spans when built. Network footprint: none in
the home world; on a server world quest progress stays the player's own (BUG-185: other players
are never sent anyone's quests).

## 2. The chains

How to read the tables:

- **Objective**: a kind that exists in `objectives.rs`, or **new** (defined in 2.10, not built yet).
- **Needs**: items, recipes, blueprints, machines. *exists* means it is in the game data today;
  *new* means it must be written; *fix* means it exists but section 3.5 found it teaches something
  the sources do not support. A wild node (a berry bush, a clay pit) that *exists* is in the data
  only: no start carries one yet (4.3a).
- **How-to**: *exists* (in `data/how_to/`), *planned* (named in `data/how_to/planned.json`), or
  *new* (to add to `planned.json`, then write). A Library guide is named as `library:<file>`.
- **Facts**: ids in section 3. A step marked **⚠ lethal** or **⚠ serious** shows its safety line
  on screen, worded as the How-to page words hazards ("Can kill you if done wrong", "Can seriously
  hurt you"), with the emergency number for the person's place (`docs/design/how-to.md`, "Safety,
  hazard, and the two reading views").
- **Built** under a quest's name: it ships, in `data/quests/survival.ron`, whose text and lines are the
  ones a player reads. Section 4.3a says what the steps left out wait for.
- **Rewards** were written before the skills list of 2026-11-15 (`data/skills/skills.csv`), which has no
  `engineering` or `shelter_building`: a quest still to be built takes a skill from that list.

### 2.1 Water (the hydration chain)

```
water_first  Water First
  └── water_unsafe  Water You Cannot Trust
        ├── water_boil        Boil It
        ├── water_disinfect   Disinfect It
        ├── water_filter      Filter It
        │     ├── water_filter_ceramic   Fire a Clay Filter
        │     └── water_filter_sand      Build a Sand Filter
        ├── water_sun         Let the Sun Do It            (sunlight and UV)
        ├── water_distil      Catch the Steam              (evaporation: pot still, solar still)
        │     └── water_reclaim          Every Drop Back   (the ship's reclaimer)
        ├── water_ro          Push It Through a Membrane   (reverse osmosis)
        └── water_rain        Water from the Sky           (collecting rain)
water_store  Water for Bad Days   after AnyOf(boil, disinfect, filter, sun, distil, ro)
```

**Where untreated water comes from** (new, part of P5): the homestead's cistern has a raw tap
before the purifier (rain catchment fills it; `data/machines/home_solo.ron` already routes rain
into `water_tank` and through `water_purifier`); a rain barrel the player builds (`water_rain`); a
stream or pond node in the world beside the existing forage nodes (`data/entities/wild_spawns.ron`);
and aboard the ship, the air handlers' condensate drain (the pipe media already name `condensate`,
`crates/humanity-ship/src/machines.rs`). And the emergency the chain prepares for: when the purifier has no power, the
home's taps deliver the cistern's water as it is, and the game says so the way a boil-water notice
would.

*That paragraph was written for the acre homestead. Since 2026-12-18 the one start is a plot on the
generated ship (`data/machines/home_cell.ron`): its taps draw on the ship's main through the header
tank `trunk_water`, its reserve tank and purifier stand in the pod below, and no start carries the
wild nodes. Which of those holds the raw tap is part of building P5.*

#### `water_first` Water First

**Built 2026-11-20:** steps 1 and 3 to 6. Step 2 waits for its how-to.

*Offered. The meter.* "Your body loses water all day, about two and a half litres in the game's
reckoning, and more in the heat. Learn the signs of drying out, take in a day's water, and keep
your Hydration up for a whole day."

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "See your Hydration: press I, Avatar > Status" | `View("vitals")` | exists | | W1 |
| 2 | "Learn: Drink enough water (How-to)" | `Learn("how_to:drink_enough_water")` | | new | W1, W2, W3 |
| 3 | "Fill a bottle at a water tank: E, then Fill" | `Gather(water_bottle_0, 1)` | water tank walk-up fill, exists | | |
| 4 | "Drink 2 bottles: press I, click one, then Drink" | `Drink(water_bottle_0, 2)` | exists | | |
| 5 | "Take in 2.5 L of water in one day" | `Keep(intake.water_l_24h >= 2.5)` | intake ledger (P3) | | W1, W4 |
| 6 | "Keep your Hydration above 60 for a whole day" | `Keep(vital.hydration >= 60, 24 h)` | | | W3 |

Reward: XP water_purification 20. The empty jerrycan (`water_jerrycan_empty_0`) this quest was to give
comes with `water_store`, which uses it: it is 24 L of a 65 L backpack, carried until put away.

Step 5 counts food's water as well as drinks (the food system already credits food's water,
`FoodSystem::water_points`), which is itself the lesson: about a fifth of the water people take in
comes from food (W1). Step 6 is the operator's "simple meter to watch for": from full, a day of the
game's drain leaves 50, so holding 60 means drinking through the day and before sleep. At time
speed 1 it is a real day of play; the night asleep passes faster (the sleep clock), and it counts.

#### `water_unsafe` Water You Cannot Trust

*After `water_first`. The hub.* "Water that has not been treated can carry germs, dirt or
chemicals, and no single treatment fixes all three. Find untreated water and learn what is in it
before you choose how to make it safe."

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Making Water Safe to Drink (Library)" | `Learn("library:making_water_safe_to_drink")` | exists | | W5, W6 |
| 2 | "Fill a bottle with untreated water" | `Keep(stock.untreated_water_l >= 0.5)` | untreated sources (P5) | | W17 |
| 3 | "Test it: E at the water with a Water Tester" | `Use(water_tester_0)` new | `water_tester_0` exists, its test is new | new: `test_water_you_found` | W18 |
| 4 | "Clear cloudy water: settle it, pour off the top" | `Craft(settle_water, 1)` | recipe new | exists (step of `boil_water_safe`) | W5 |

**⚠ lethal** on step 1's notice: "You cannot make water with fuel, chemicals or radioactive material
in it safe by boiling or disinfecting it" (W6). Rewards: XP water_purification 15.

#### `water_boil` Boil It

*After `water_unsafe`. The first branch built, because boiling is the one method whose game result
can be exactly as safe as life's: it kills every class of germ (W7).*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Boil water to make it safe (How-to)" | `Learn("how_to:boil_water_safe")` | | exists | W7, W8 |
| 2 | "Boil a bottle: Crafting > Boil Water" | `Craft(boil_water, 1)` | recipe new: untreated water, `cooking_pot_0` (tool), `stove_0`; clears every germ class | exists | W7, W8 |
| 3 | "Drink water you boiled yourself" | `Drink(water_bottle_0, 1)` with contents "boiled" | P5 | | |

**⚠ serious** on step 2: scalds (the how-to's own safety note). Rewards: XP water_purification 25,
cooking 10.

#### `water_disinfect` Disinfect It

*After `water_unsafe`. Built with the contents model (P5), because the lesson is what bleach does
NOT do.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Disinfect water with bleach (How-to)" | `Learn("how_to:disinfect_water_with_bleach")` | | planned | W9, W10 |
| 2 | "Get plain unscented bleach" | `Gather(bleach_0, 1)` | item new | | W9 |
| 3 | "Disinfect a bottle: 2 drops, wait 30 minutes" | `Craft(disinfect_water_bleach, 1)` | recipe new; clears bacteria and viruses, not Cryptosporidium | planned | W9, W10 |
| 4 | "Treat water with chlorine dioxide tablets" | `Craft(disinfect_water_clo2, 1)` | item `chlorine_dioxide_tablet_0` new, recipe new | new: `disinfect_water_with_tablets` | W10, W11 |

**⚠ lethal** on steps 2 and 3: plain unscented bleach only, the dose for its strength, never mixed
with other cleaners (planned how-to `never_mix_cleaners`). Rewards: XP water_purification 25.

**From the refutation pass (W9):** 2 drops and 30 minutes are for clear water. The recipe and the how-to
need the double dose for cloudy, murky, coloured or very cold water.

#### `water_filter` Filter It

*After `water_unsafe`. Built with P5. Teaches the pore sizes and "filter, then disinfect".*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Filter water you are not sure of" | `Learn("how_to:filter_water_portable")` | | new | W12, W13 |
| 2 | "Get a portable filter (0.3 micron or finer)" | `Gather(water_filter_portable_0, 1)` | item new | | W12 |
| 3 | "Filter a bottle: Crafting > Filter Water" | `Craft(filter_water_portable, 1)` | recipe new; clears parasites and bacteria, not viruses | new | W12 |
| 4 | "Filter, then disinfect the same water" | `Keep(stock.safe_water_l >= 0.5)` | P5 | new | W13 |

Rewards: `chlorine_dioxide_tablet_0` 10; XP water_purification 25.

#### `water_filter_ceramic` Fire a Clay Filter

*After `water_filter`.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Dig clay at a clay pit: E" | `Gather(clay_raw_0, 4)` | `clay_raw_0` and the clay pit node exist | | |
| 2 | "Fire a pot filter: Crafting > Fire Clay Filter" | `Make(ceramic_water_filter_0, 1)` | item and recipe new, at `kiln_0` (exists); its clay body is still to find out (3.6) | new: `make_a_clay_pot_filter` | W14 |
| 3 | "Filter a bottle through your clay filter" | `Craft(filter_water_ceramic, 1)` | recipe new | new | W14 |

**From the refutation pass (W14):** the recipe must not clear viruses (the review found 1.3 to 1.9 log);
how much of the bacteria and parasites it clears is a game choice from the review's Table 1, labelled so.

Rewards: XP water_purification 20 (the skills list had no pottery skill then; it has `ceramics` now).

#### `water_filter_sand` Build a Sand Filter

*After `water_filter`. The operator's "sand-and-charcoal".*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Gather sand, gravel and charcoal" | `Gather(sand_0, 4)` | `sand_0`, `gravel_0`, `coal_0` (lump charcoal) exist; sand pit node exists | | |
| 2 | "Build a sand filter: Crafting > Structures" | `Build(slow_sand_filter)` | blueprint new (`barrel_0`, sand, gravel, charcoal) | new: `build_a_sand_filter` | W15 |
| 3 | "Pour untreated water through it" | `Craft(filter_water_sand, 1)` | recipe new; clears cloudiness, partly germs | new | W15, W16 |

The charcoal layer is the lesson inside the lesson: it improves taste and traps some chemicals, but
"trap, but do not kill" microorganisms (W16). Rewards: XP water_purification 20.

#### `water_sun` Let the Sun Do It

*After `water_unsafe`. Needs the sun-timed process (P6).*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Fill clear plastic bottles with cleared water" | `Gather(pet_bottle_clear_0, 2)` | item new (transparent PET; the game's water bottle is HDPE) | new: `disinfect_water_with_sunlight` | W19 |
| 2 | "Lay them in full sun for 6 hours" | `Craft(sodis_water, 1)` | recipe new, timed by sun on the spot (P6); 2 days when cloudy | new | W19 |
| 3 | "Treat a bottle with a UV pen" | `Craft(uv_treat_water, 1)` | item `uv_purifier_portable_0` new; clear water only | new | W20 |

Rewards: XP water_purification 20.

#### `water_distil` Catch the Steam

*After `water_unsafe`. The operator's "evaporation". The pot still is rung 1 with boiling; the
solar still waits for P6 and for its yield to be sourced.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Distil water with a pot and lid" | `Learn("how_to:distil_water_pot")` | | new | W21 |
| 2 | "Distil a bottle: Crafting > Distil Water" | `Craft(distil_water_pot, 1)` | recipe new: untreated or salty water, `cooking_pot_0`, `cup_0` (exists), `stove_0`; clears germs, salt, metals | new | W21 |
| 3 | "Build a solar still outdoors" | `Build(solar_still)` | blueprint new (`plastic_pellets_g`, a container, a stone), outdoors only | new: `build_a_solar_still` | W22 |
| 4 | "Collect water from your solar still" | `Make(water_bottle_0, 1)` from the still | P6; yield still to find out | new | W22 |

**From the refutation pass (W21):** distillation clears germs, salt and metals, never fuel or solvents, so
in P5's treatment table its cell for fuel and solvents is "no", not "partly".

**⚠ serious** on step 2: scalds and steam. Rewards: XP water_purification 30.

#### `water_reclaim` Every Drop Back

*After `water_distil`. The ship's version of the same physics: the space station recovers water
from urine by distilling it under vacuum (W23).*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: how a ship gets its water back" | `Learn("library:where_water_goes")` | exists | | W23 |
| 2 | "Build a water reclaimer" | `Build(water_reclaimer)` | machine new (vacuum distiller, power) | | W23 |
| 3 | "Recover 20 L of water from the reclaimer" | `Keep(home.reclaimed_water_l >= 20)` | reading new | | W23 |

The trade-off this teaches, and the game makes visible: the home's urine today goes to the garden
as nitrogen (`URINE_ITEM` in `food.rs`, `data/garden/nutrients.ron`); a reclaimer turns it into
water instead. The player chooses which, per day, on the reclaimer's card. Rewards: XP
engineering 30. Text that quotes NASA's figures uses the 2022 edition (W23).

#### `water_ro` Push It Through a Membrane

*After `water_unsafe`. Needs P5 (and power).*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Build a reverse osmosis unit" | `Build(ro_unit)` | machine new: membrane, pump pressure, power, a reject-water outlet | | W24 |
| 2 | "Make 10 L of drinking water with it" | `Keep(home.ro_permeate_l >= 10)` | reading new | | W24, W25 |
| 3 | "Send its reject water to the garden" | `Keep(home.ro_reject_to_garden_l >= 10)` | the reject outlet piped to irrigation | | W25 |

Step 3 is the closed-loop lesson: a typical unit sends five litres or more down the drain for each
litre it makes (W25), and in a home that collects every drop, that water is the garden's. Rewards:
XP engineering 25, water_purification 15.

#### `water_rain` Water from the Sky

*After `water_unsafe`.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Set up a rain barrel with a first flush" | `Learn("how_to:collect_rainwater_first_flush")` | | planned | W17 |
| 2 | "Build a rain barrel with a first flush diverter" | `Build(rain_barrel)` | blueprint new (`barrel_0`, `pipe_pvc_0`, diverter) | planned | W17 |
| 3 | "Collect 20 L of rain" | `Keep(home.rain_barrel_l >= 20)` | reading new; weather rain exists | | |
| 4 | "Make a bottle of rain safe to drink" | `Keep(stock.safe_water_l >= 0.5)` | P5 | | W17 |

Rewards: XP water_purification 20.

#### `water_store` Water for Bad Days

*After `AnyOf` the method branches. Teaches the emergency store and its upkeep.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Store water for an emergency (How-to)" | `Learn("how_to:store_water_for_an_emergency")` | | planned | W26, W27 |
| 2 | "Sanitise a jerrycan: Crafting > Sanitise" | `Craft(sanitise_container, 1)` | recipe new: `water_jerrycan_empty_0`, `bleach_0`, water (rung 1 ships without this step: no bleach yet) | planned `clean_a_water_container` | W28 |
| 3 | "Fill a 20 L jerrycan with safe water" | `Keep(stock.safe_water_l >= 20)` | exists (fill), P5 | | W26 |
| 4 | "Keep it somewhere cool and dark" | `Keep(home.stored_water_cool_l >= 20)` | storage zone reading new | | W27 |

One 20 L jerrycan is more than CDC's three-day store for one person (3 US gallons, about 11.4 L, for
drinking, cooking and brushing teeth, W26); the two-week store CDC asks for if possible is about 53 L.
The completion notice offers **Do it for real**: the real how-to with its six-monthly Repeat on the
person's Tasks and Calendar. Rewards: XP water_purification 30.

### 2.2 Food

```
food_first  Food First
  ├── food_grow      Grow Your Own        (existing Start Farming joins after it: AnyOf)
  ├── food_cook      Cook It Through
  ├── food_keep      Keep It
  │     ├── food_keep_dry      Dry It
  │     ├── food_keep_salt     Salt It
  │     ├── food_keep_ferment  Ferment It
  │     └── food_keep_can      Can It
  ├── food_balance   Eat Across the Plate
  └── food_forage    Wild Food, Carefully   (built last, after its own refutation pass)
```

#### `food_first` Food First

**Built 2026-11-20.**

*Offered. The meter.* "Your body runs on food energy. Food labels use 2,000 kcal a day as a
general guide, and your own need may be higher or lower. Watch your Satiation and eat a day's
worth."

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "See your Satiation: press I, Avatar > Status" | `View("vitals")` | exists | | F1 |
| 2 | "Read: Nutrition That Keeps You Working (Library)" | `Learn("library:nutrition_that_keeps_you_working")` | exists | | F1 |
| 3 | "Eat 2,000 kcal of food in one day" | `Keep(intake.kcal_24h >= 2000)` | P3 | | F1 |

The game's Satiation already runs on this number: a day's food at 2,000 kcal puts back a day's
hunger (`DAILY_KCAL`, `SATIATION_PER_KCAL` in `food.rs`). Rewards: `seed_lettuce_0` 5,
`seed_radish_0` 5; XP cooking 15.

#### `food_grow` Grow Your Own

**Built 2026-11-21.** *After `food_first`. Start Farming (`tutorial_farming_basics`) is not rebuilt: its
`after` is `AnyOf(["tutorial_first_habitat", "food_grow"])`, so it follows whichever the player did.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Plant a crop: press I, Garden, then Plant" | `Plant(any, 1)` | exists | planned `start_seeds_indoors` | |
| 2 | "Harvest a lettuce you grew: press I, Garden" | `Harvest(lettuce, 1)` | exists | | |
| 3 | "Eat the lettuce (rinse real produce under running water)" | `Eat(vegetable_lettuce_0, 1)` | exists | | F2 |

A lettuce, not a radish: a tower cup is one plant, and one radish plant yields 2.4 to 8.2 g
(`data/plants.csv` against the 300 g Radish of `data/items.csv`), so a radish cup's harvest is almost
never a whole item to eat. The Garden is on the Your home page since 2026-12-20, so the first two lines
need their words changed: I opens Avatar, which has no Garden.

Facts about each crop (days to harvest, light, water) are its row in `data/plants.csv`, sourced
row by row by the botanist; this chain cites none of its own. Rewards: XP farming 20.

#### `food_cook` Cook It Through

**Built 2026-11-21** with cooking rung 1 ([cooking.md](cooking.md)): steps 1 to 3. *After `food_first`.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Cook meat, fish and eggs safely (How-to)" | `Learn("how_to:cook_meat_to_a_safe_temperature")` | exists | exists | F2, F3 |
| 2 | "Get a food thermometer (kit or the ship's stores)" | `Gather(food_thermometer_0, 1)` | exists | | F3 |
| 3 | "Boil 2 eggs until firm: Crafting, Boil Eggs" | `Cook(egg_boiled_0, 2)`: counts only a dish cooked through and safe | exists | exists | F3 |
| later | "Wash your hands at a sink for 20 seconds" | `Use(provides "wash")` new | sink walk-up action new | new: `wash_your_hands` | C1 |
| later | "Put leftovers in the fridge within 2 hours" | `Store(cold, any cooked, 1)` new | the storage-zone event (E6) | | F4, F5 |

Eggs, not fish, because a homestead's first days have the kit's six eggs and no fish; Grill Fish
(`cook_fish`) cooks the raw fish of the ship's stores by the same model. The description carries CDC's
whole list, the 3-minute rest and the seafood exception (the refutation pass,
[finding](../reference/findings/2026-11-21-cooking-safety-facts.md)). **⚠ serious** on step 3:
undercooked meat, poultry, fish and eggs. Rewards: XP cooking 25.

#### `food_keep` Keep It

**Built 2026-11-20:** step 1. Step 2 waits for E6.

*After `food_first`. The hub for keeping food.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: The Chemistry of Keeping Food (Library)" | `Learn("library:the_chemistry_of_keeping_food")` | exists | | F5, F6 |
| 2 | "Put fresh food in the fridge" | `Store(cold, any produce, 1)` new | the `cold` zone exists (`food_system.ron` `temperature_zones`), its band needs the fix in 3.5 | | F5, F6 |

Rewards: XP cooking 10.

#### `food_keep_dry` Dry It

**Built 2026-11-21** with preserving rung 1 ([preserving.md](preserving.md)): steps 1 and 2. *After
`food_keep`.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Drying Food (Library)" | `Learn("library:drying_food")` | exists | | F7 |
| 2 | "Dry apples until leathery: Crafting, Dry Apples" | `Preserve(dried_apples_0, 2)`: a bag taken off before it is dry counts nothing | exists (`oven_0`) | | F7 |
| later | "Make jerky: heat it to 160 F first, then dry it" | `Craft(cook_jerky, 1)` | recipe exists; raw mutton is not sold and not in the kit | new: `dry_jerky_safely` | F8 |

**⚠ serious** on the jerky step, which also waits for a sourced dryness for jerky on the drying model.
Rewards: XP preserving 20 (the skill drying trains).

#### `food_keep_salt` Salt It

*After `food_keep`. Its facts were not found in the first pass (USDA FSIS refused automated reading,
section 3.6): built after a dated finding on salt curing, not before.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Salting, Curing and Smoking (Library)" | `Learn("library:salting_curing_and_smoking")` | exists | | still to find out |
| 2 | "Collect salt at a salt flat: E" | `Gather(salt_food_0, 1)` | node exists | | |
| 3 | "Salt and dry meat: Crafting > Dry Meat" | `Craft(cook_dried_meat, 1)` | exists | | F8 |

Still not built (2026-11-21, preserving rung 1's finding): the one complete, sourced home salt-by-weight
procedure found is a dry-cured country ham (University of Kentucky ASC-213: 8 lb salt and 2 lb sugar per
100 lb, below 40 F for about 60 days, at least 4% salt and 18% weight lost), which needs the long-process
clock (P7); no primary source gives a safe dry-salt ratio for shelf-stable home salt fish; and salt comes in
500 g containers, so salt by weight needs a measured unit. Rung 2 of [preserving.md](preserving.md).

#### `food_keep_ferment` Ferment It

*After `food_keep`. Needs the long room-temperature process (P7).*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Fermenting Vegetables (Library)" | `Learn("library:fermenting_vegetables")` | exists | new: `make_sauerkraut` | F9 |
| 2 | "Harvest or buy 2 cabbages" | `Gather(vegetable_cabbage_0, 2)` | exists | | |
| 3 | "Pack cabbage and salt in a crock under brine" | `Craft(ferment_sauerkraut, 1)` | `fermenting_crock_0` new; recipe new, salt by the source's ratio | new | F9 |
| 4 | "Ferment it 3 to 4 weeks at 21 to 24 C" | `Make(sauerkraut_0, 1)` | P7: the crock's clock runs on game time, at the room's temperature | new | F9 |

The salt item is a 500 g container (`salt_food_0`), and the source's ratio is 3 tablespoons to 5 lb
of cabbage, so the recipe either works in large batches or salt gets a smaller unit; the recipe's
quantities are derived from the ratio and say so. Rewards: XP cooking 25.

#### `food_keep_can` Can It

**Built 2026-11-21** with preserving rung 1 ([preserving.md](preserving.md)). *After `food_keep`. The most
dangerous keeping method.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Why Canning Has Rules (Library)" | `Learn("library:why_canning_has_rules")` | exists | | F10, F11 |
| 2 | "Can applesauce in boiling water: Crafting, Can Applesauce" | `Preserve(applesauce_jar_0, 1)`: pints, 15 minutes at 0 to 1,000 ft | `water_bath_canner_0`, `canning_jar_0` exist | planned `can_fruit_water_bath` | F11 |
| 3 | "Can carrots in the pressure canner: Crafting, Can Carrots" | `Preserve(canned_carrots_0, 1)`: vented 10 minutes, then 25 minutes at 10 lb | `pressure_canner_0` exists | new: `pressure_can_vegetables` | F10, F11 |
| 4 | "Learn: Test home-canned jar seals (How-to)" | `Learn("how_to:test_jar_seals")` | | exists | F12 |

**⚠ lethal** on steps 1 to 4: botulism; low-acid food only in a pressure canner, tested recipes
only, and "if in doubt, throw it out" (F10, F12; planned how-to `dispose_of_a_spoiled_jar`).
Only a jar that came out safe counts; a low-acid jar canned any other way carries a botulism risk on
the jar and counts nothing. The kit carries two jars, the apples and the carrots, and the two canners
wait in the home's storage. The facts and the refutation pass:
[finding](../reference/findings/2026-11-21-preserving-safety-facts.md). Rewards: XP preserving 30.

#### `food_balance` Eat Across the Plate

*After `food_first`. Needs the intake ledger's vitamins (P3). The game's food data already carries
vitamins as shares of the FDA Daily Values (`data/food_system.ron`), and nothing reads them over
days yet.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: How Your Body Works (Library)" | `Learn("library:how_your_body_works")` | exists | | F13 |
| 2 | "Get 90 mg of vitamin C in one day" | `Keep(intake.vitamin_c_mg_24h >= 90)` | P3 | | F13 |
| 3 | "Keep that up for 3 days running" | `Keep(intake.vitamin_c_mg_24h >= 90, 72 h)` | P3 | | F13 |

90 mg is the higher of the two adult allowances (men 90, women 75, F13), so it is enough for any
adult. A deficiency illness (scurvy) is not modelled and this chain does not need it; if one is
added later it follows F13's "below 10 mg a day for many weeks", not a game-paced shortcut.
Rewards: XP cooking 20, medicine 10.

#### `food_forage` Wild Food, Carefully

*After `food_first`. Built LAST, after its own refutation pass and after the identification model
(P9). This is where teaching data has hurt before: the 2026 species review refuted most records on
toxicity and lookalikes.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Identifying Wild Plants (Library)" | `Learn("library:identifying_wild_plants")` | exists | | F14, F15 |
| 2 | "Pick berries at a berry bush: E" | `Gather(<berry item>, 5)` | berry bush node exists; its species must be named | | |
| 3 | "Tell poison hemlock from wild carrot" | `Identify(conium_maculatum)` new | P9; both plants in the world | new: `tell_hemlock_from_wild_carrot` | F15 |

**From the refutation pass (F15):** step 3 should teach a player to leave both plants alone rather than to
pick wild carrot. Missouri's advice for the inexperienced is to treat the whole family as deadly, and a
smell test means crushing a plant whose sap blisters. A judgement, recorded as one in the finding.

The chain never rewards eating a wild plant or mushroom the player has not identified, and in
Realistic mode a wrong identification poisons. Wild mushrooms get the quest's completion notice
(F14: deadly and edible ones can look alike, and cooking does not make the deadly ones safe), not a
step, because "do not eat it" is not a thing the game can count. **⚠ lethal** throughout.

### 2.3 Warmth and fire

```
warm_first  Keep Warm
  ├── warm_fire          Make a Fire
  ├── warm_alarm         Smoke Alarms
  ├── warm_heat_safely   Heat Without Poison     (carbon monoxide)
  └── warm_cool          Too Hot
```

#### `warm_first` Keep Warm

*Offered (homestead starts: the cold is outside the hull or outdoors).* "Your core is about 37 C.
Below 35 C is hypothermia, and it is an emergency. Learn its signs and keep your core warm on a
cold walk."

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "See your body temperature: Avatar > Status" | `View("vitals")` | exists | | H1 |
| 2 | "Read: Cold and Hypothermia (Library)" | `Learn("library:cold_and_hypothermia")` | exists | new: `warm_someone_with_hypothermia` | H1, H2 |
| 3 | "Walk out to the fields" | `Travel(outdoor_fields)` | exists | | |
| 4 | "Keep your core above 36 C outdoors for 1 hour" | `Keep(vital.body_temp_c >= 36, 1 h, at outdoor_fields)` | `systems::body_heat` exists; clothing exists | | H1 |

**⚠ lethal** on step 2's notice (hypothermia signs and what to do). Rewards: `sleeping_bag_0` 1;
XP shelter_building 15.

#### `warm_fire` Make a Fire

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Gather 3 logs at a fallen log: E" | `Gather(wood_log_0, 3)` | exists | | |
| 2 | "Build a campfire outdoors: Crafting > Structures" | `Build(campfire)` | exists (BUG-153 campfire, outdoors only) | | |
| 3 | "Learn: Use a fire extinguisher (How-to)" | `Learn("how_to:use_a_fire_extinguisher")` | | planned | H3 |
| 4 | "Make a fire extinguisher: Crafting" | `Craft(craft_fire_extinguisher, 1)` | exists | planned | H3 |

**⚠ serious** on step 3. Rewards: XP fire_making 25.

#### `warm_alarm` Smoke Alarms

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Test your smoke alarms (How-to)" | `Learn("how_to:test_smoke_alarms")` | | planned | H4 |
| 2 | "Build a smoke detector: Crafting" | `Craft(assemble_smoke_detector, 1)` | exists | | H4 |
| 3 | "Fit one on every floor of your home" | `Keep(home.smoke_alarm_floors_missing <= 0)` | reading new; detector placement new | | H4 |

**From the refutation pass (H4):** step 3 counts floors only; the US Fire Administration also asks for an
alarm in every bedroom and outside each sleeping area.

Rewards: XP engineering 15.

#### `warm_heat_safely` Heat Without Poison

*Carbon monoxide comes from heating and from burning fuel, so it lives in this chain.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Test a carbon monoxide alarm (How-to)" | `Learn("how_to:test_co_alarm")` | | planned | H5, H6 |
| 2 | "Build a CO alarm: Crafting" | `Craft(assemble_co_alarm, 1)` | item `co_alarm_0` and recipe new | planned | H6 |
| 3 | "Fit it near where you sleep" | `Keep(home.co_alarm_by_beds >= 1)` | reading new; placement new | | H6 |

**⚠ lethal** on every step: carbon monoxide has no smell or colour, and a sleeping person can die
of it before any symptom (H5). Rewards: XP engineering 20.

#### `warm_cool` Too Hot

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: When Heat Becomes Dangerous (Library)" | `Learn("library:when_heat_becomes_dangerous")` | exists | new: `cool_someone_with_heat_stroke` | H7, H8 |
| 2 | "Work outdoors on a hot day and stay below 38 C" | `Keep(vital.body_temp_c <= 38, 2 h, at outdoor_fields)` | `body_heat` and weather exist | | H7 |

**⚠ lethal** on step 1: heat stroke is an emergency; call for help, cool the person, and give them
nothing to drink (H7). Rewards: XP shelter_building 15.

### 2.4 Air in a sealed home

*Ship homes and the sealed homestead. The home already simulates its air (the model in
`crates/humanity-systems/src/atmosphere.rs`, its state `HomeAirState` in
`crates/humanity-core/src/ecs/components.rs`; the CO2 percentage reaches Your home as `air_co2_pct`),
and a planted homestead's crops hold it near 465 ppm with the scrubber idle (measured on the acre's
one-person household, the air loop's note in `data/machines/home_solo.ron`; today's plot has no figure
of its own yet). So these steps are easy in a home whose garden grows, and the lesson is what holds
the air there: they are hard in a home whose garden is bare or whose power is out.*

```
air_first  Every Breath
  ├── air_scrub    Scrub the Air
  └── air_plants   Let the Garden Breathe
```

#### `air_first` Every Breath

"Each person breathes in close to a kilogram of oxygen a day and breathes out about the same of
carbon dioxide. In a sealed home, something has to take the carbon dioxide out."

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "See your Oxygen: press I, Avatar > Status" | `View("vitals")` | exists | | A1 |
| 2 | "See your home's air: Your home > Air" | `View("home_air")` | view key new on the Your home page's air widget | | A1, A2 |
| 3 | "Keep CO2 under 0.5% for a whole day" | `Keep(home.co2_pct <= 0.5, 24 h)` | reading new from `HomeAirState` | | A3 |

0.5% is NIOSH's limit for a worker's average over a working day (A3): a ceiling, not a comfort
target. A home target is still to find out (3.6) and replaces it when sourced. Rewards: XP
engineering 15. Text that quotes NASA's figures uses the 2022 edition (A1).

#### `air_scrub` Scrub the Air

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Check the CO2 scrubber is running: E at it" | `Use(provides "co2_scrub")` new | home scrubber exists (`data/machines/`) | | A1 |
| 2 | "Keep CO2 under 0.5% for 3 days" | `Keep(home.co2_pct <= 0.5, 72 h)` | | | A3 |

#### `air_plants` Let the Garden Breathe

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Plant 4 crops under the grow lights" | `Plant(any, 4)` | exists | | A4 |
| 2 | "See how much CO2 the garden takes: Your home > Air" | `View("home_air")` | | | A4 |

Crops take carbon dioxide in while lit (`data/life_support.ron`, from NASA crop measurements; A4 is
that file's citation and is re-read before this ships). Rewards: XP farming 15.

### 2.5 Clean hands and waste

```
clean_first  Clean Hands
  └── clean_compost  Waste Becomes Soil
```

#### `clean_first` Clean Hands

**Built 2026-11-20:** steps 1 and 3. Step 2 waits for E4 and the sink's walk-up.

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Handwashing and Hygiene (Library)" | `Learn("library:handwashing_and_hygiene")` | exists | new: `wash_your_hands` | C1, C2 |
| 2 | "Wash your hands at a sink for 20 seconds" | `Use(provides "wash")` new | sink walk-up new | new | C1 |
| 3 | "Keep your Waste meter under 75 for 3 days" | `Keep(vital.waste <= 75, 72 h)` | exists (Compost clears it) | | |

75 is the game's `UNSANITARY_THRESHOLD`, a game choice, said so on the step. Rewards: `soap_bar_0`
2; XP medicine 10.

#### `clean_compost` Waste Becomes Soil

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Your First Compost (Library)" | `Learn("library:your_first_compost")` | exists | planned `start_a_compost_pile` | |
| 2 | "Compost your waste: press I, then Compost" | `Make(fertilizer_0, 1)` | exists; the Compost action must report `make_` events (P8) | | |
| 3 | "Draw off a day of stored urine for the garden" | `Make(urine_stored_0, 1)` | exists, P8 | | C3 |

Rewards: XP farming 15.

### 2.6 First aid

```
aid_first  Ready for Accidents
  ├── aid_wound      Dress a Wound
  ├── aid_burn       Cool a Burn
  └── aid_rehydrate  When Water Leaves You
```

#### `aid_first` Ready for Accidents

**Built 2026-11-20:** step 1.

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: First Aid Until Help Arrives (Library)" | `Learn("library:first_aid_until_help_arrives")` | exists | | M1 |
| 2 | "Learn: Stop heavy bleeding (How-to)" | `Learn("how_to:stop_heavy_bleeding")` | | planned | M1 |
| 3 | "Keep 2 bandages in your pack" | `Gather(bandage_0, 2)` | exists | | |

**⚠ lethal** on step 2. Rewards: `bandage_0` 2; XP medicine 15.

#### `aid_wound` Dress a Wound

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Next time you are hurt: press I, Bandage, Use" | `Use(bandage_0)` new | exists: a bandage is used only when it helps (`systems::treatment`) | | M1 |

A step that waits for the next real wound (a bite, a burn from the campfire, a fall). It blocks
nothing, because branches never lock each other. Practising on a hurt crewmate is a later rung
(treating others is new). Rewards: XP medicine 20.

#### `aid_burn` Cool a Burn

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Cool a burn (How-to)" | `Learn("how_to:cool_a_burn")` | | planned | M2 |
| 2 | "Next burn: cool it under a running tap" | `Use(provides "wash")` while burned | treatment row new (cool water on a burn wound) | planned | M2 |

**From the refutation pass (M2):** step 2 should name the 20 minutes.

**⚠ serious** on both. Rewards: XP medicine 20.

#### `aid_rehydrate` When Water Leaves You

**Built 2026-11-20:** all four steps.

*Rung 1: everything exists (BUG-162's oral rehydration).*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: When Food or Water Makes You Sick" | `Learn("library:when_food_or_water_makes_you_sick")` | exists | | W3 |
| 2 | "Learn: Mix an oral rehydration packet (How-to)" | `Learn("how_to:mix_ors_packet")` | | exists | (its own sources) |
| 3 | "Mix oral rehydration salts: Crafting" | `Craft(mix_ors, 1)` | exists | exists | |
| 4 | "Drink it: press I, click it, then Drink" | `Drink(ors_solution_0, 1)` | exists | | |

Rewards: `ors_sachet_0` 2; XP medicine 15.

### 2.7 Rest

#### `rest_first` A Night's Sleep

**Built 2026-11-20:** steps 1 and 3. Step 2 waits for E5.

*Offered. The Energy meter.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "See your Energy: press I, Avatar > Status" | `View("vitals")` | exists | | R1 |
| 2 | "Sleep a full night in a bed: E at the bed" | `Sleep(7 h)` new | exists (`systems::sleep`) | | R1 |
| 3 | "Go 2 days without feeling fatigued" | `Keep(vital.energy >= 25, 48 h)` | exists | | |

25 is the game's `FATIGUED_THRESHOLD`, a game choice. Energy reaches it after 17 waking hours (R2), so a
regular day ends tired and above it, and nobody has to nap. Reward: XP fitness 10.

### 2.8 Power: one branch onto the existing chain

Power Systems (`tutorial_power_grid`, `data/quests/tutorial.ron`) exists and is not rebuilt. One
branch joins it:

#### `power_backup` Backup Power, Safely

*After `tutorial_power_grid`.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Run a portable generator safely" | `Learn("how_to:run_a_generator_safely")` | | planned | H6 |
| 2 | "Get a portable generator" | `Gather(generator_portable_0, 1)` | exists | | |
| 3 | "Set it outside, 6 m from doors and windows" | `Build(generator_pad)` | placement rule new: outdoors, at least 6.1 m (20 ft) from any opening | | H6 |

**⚠ lethal** on every step. Rewards: XP engineering 20.

### 2.9 The capstone

#### `self_reliant` Self-Reliant

*`after: AllOf(["water_store", "food_keep", "warm_first", "air_first", "clean_first", "aid_first",
"rest_first"])`.* One step: `Keep(every vital in its healthy band, 72 h)`, a composite reading
(`vital.all_ok`). Rewards: a title for the profile and XP leadership 50. Built last.

### 2.10 The objective kinds these chains use

`Drink`, `Keep` and `Learn` are built (2026-11-20). `Use`, `Sleep`, `Store` and `Identify` are not.

| Kind | Shape | Counted from | Notes |
|---|---|---|---|
| **Drink** | `Drink { item_id: Option<String>, quantity: u32 }` | a `drink_<item>` event, pushed in `food.rs` where a drink is actually consumed (beside the `eat_` push) | `objectives.rs` already says "Drinking is not eating". The smallest piece here. |
| **Keep** | `Keep { reading: String, min: Option<f32>, max: Option<f32>, hours: f32, at: Option<String> }` | the reading, checked on the current step only, on the game clock | `hours: 0` means reach once. `hours > 0` means hold without a break; leaving the band, or `at`, starts the count again. `at` names a destination (`destinations.ron`) the player must be in. Time away from the game neither counts nor breaks it. The game second the streak began is kept under `keep_since_<step>` in the existing progress map, so nothing new is saved. |
| **Learn** | `Learn { page: String }` | a `learn_<page>` event when the How-to page opens a how-to (`how_to:<id>`) or the Library reader opens a guide (`library:<file>`) during play | Opening counts. Finishing a game run of a how-to is a later kind, **Practise**, when the how-to increments give runs in the game. |
| **Use** | `Use { item_id: Option<String>, provides: Option<String>, quantity: u32 }` | `use_<item>` when an item is actually applied (`systems::treatment` keeps an item that would do nothing, so it counts only real use), or a tool is used at a thing (a water tester at water); `use_<provides>` when a walk-up use runs (`built_uses`: a sink's "wash", a scrubber) | |
| **Sleep** | `Sleep { hours: u32 }` | a `sleep_<whole hours>` event on waking (`systems::sleep`) | Counts a single sleep of at least that long. |
| **Store** | `Store { zone: String, item: Option<String>, quantity: u32 }` | a `store_<zone>_<item>` event when food goes into a container of that storage zone | Rung 3. |
| **Identify** | `Identify { species: String }` | the identification model (P9) | Rung 6. |

**The readings `Keep` names** are a table in code, `crates/humanity-systems/src/quests/readings.rs`, with
each reading's label a key in `data/i18n/en.json`, so the Avatar page's Quests section can show
"Hydration 62, keep it at 60 or more". The sources are a fixed set in code, one match arm each, and
the shipped-quest test refuses a reading not in the list. Built: `vital.hydration`,
`vital.satiation`, `vital.energy`, `vital.oxygen`, `vital.waste`, `vital.body_temp_c`,
`intake.water_l_24h`, `intake.kcal_24h` and `intake.protein_g_24h`. The whole set the chains need:

- `vital.*`: `hydration`, `satiation`, `energy`, `oxygen`, `body_temp_c`, `waste` (the `Vitals`
  component); `vital.all_ok` (every vital outside its warning threshold).
- `intake.*`: the rolling last 24 game hours of what the player took in: `water_l_24h`,
  `kcal_24h`, `protein_g_24h`, `vitamin_c_mg_24h` (P3).
- `stock.*`: litres carried plus kept at home, by what is in them: `safe_water_l`,
  `untreated_water_l` (P5).
- `home.*`: `co2_pct` (`HomeAirState`), `rain_barrel_l`, `reclaimed_water_l`, `ro_permeate_l`,
  `ro_reject_to_garden_l`, `stored_water_cool_l`, `smoke_alarm_floors_missing`, `co_alarm_by_beds`
  (each added with the quest that needs it).

## 3. The facts each chain teaches, with sources

Each fact is in our own words. Its id is its heading in
[the finding](../reference/findings/2026-10-30-quest-chain-facts-review.md) (for example
[W9](../reference/findings/2026-10-30-quest-chain-facts-review.md#w9)), which gives the verdict and why.
Its source (publisher, title, link, the source's own date) and the words that carry it are under the
same id in [the record](../history/2026-10-quest-chains.md); "W5's source" below means the source
listed there. **Copy those words beside the step** when a quest or notice is written, as
`data/quests/survival.ron` does; a how-to carries its sources in its own file, each naming a publisher
of `data/sources/registry.json`. Read the page again first: CDC's emergency water page (W5) was
re-dated in December 2026, and `boil_water_safe` already cites the new edition.

The pass of 2026-10-30 read all 61 facts there were again: 38 confirmed, 19 corrected, 1 refuted in part
(W21) and 3 unconfirmed (W22, A4, C3). R2 came on 2026-11-21 with its own check. The text below is
already the corrected wording, and an UNCONFIRMED fact goes nowhere until it is sourced and
checked, exactly as a Curriculum topic or a how-to moves from `sourced` to `verified`.

Government sources (CDC, NIH, EPA, NASA, OSHA, FEMA, NOAA, USDA, DHS) are public-domain works and may
be quoted as written. The others (the National Academies, MedlinePlus's licensed encyclopedia, the
University of Georgia's NCHFP, university extension services, the Missouri Department of
Conservation, the Red Cross, the NHS, the journal article) are quoted only in short phrases.

### 3.1 Water

**W1. How much water a person takes in a day.** The US National Academies found that adequately
hydrated women take in about 2.7 L of total water a day and men about 3.7 L, about four fifths from
drinks and one fifth from food, and that most healthy people meet their needs by letting thirst
guide them; very active people and people in hot climates may need more. The European Food Safety
Authority's figures are lower (2.0 L women, 2.5 L men, all sources; already cited in `food.rs` at
`HYDRATION_PER_LITRE`). The game drains 2.5 L a day at rest (Jequier and Constant 2010, also cited
there). The step text says "authorities give 2 to 3.7 litres a day from all sources, food
included" and does not pick one. (As shipped the step gives the National Academies' figures alone: D4.)

**W2. Water counts from food.** Same source as W1: "the other 20 percent is derived from food."

**W3. The signs of drying out.** Thirst, a dry or sticky mouth, not urinating much, darker yellow
urine, dry cool skin, headache, muscle cramps; severe: very dark or no urine, confusion, dizziness,
a fast heartbeat, fast breathing, sunken eyes, shock. Get emergency help if the person loses
consciousness.

**W4. Drink more when you sweat.** W1's source: "those who are very physically active or who live
in hot climates may need to consume more water". The game already takes sweat out of Hydration
(`body_heat::HeatOutcome::sweat_l`).

**W5. Clear cloudy water before treating it.** CDC: bring *clear* water to the boil; filter cloudy
water through a clean cloth, paper towel or coffee filter, or let it settle and draw off the clear
water (the existing how-to `boil_water_safe` carries the second half with its own citation).

**W6. Chemicals are a different problem.** Neither boiling nor disinfecting makes water with fuel,
toxic chemicals or radioactive material safe. **⚠ lethal, on screen.**

**W7. Boiling kills every kind of germ.** Viruses, bacteria and parasites, Cryptosporidium and
Giardia included.

**W8. How long to boil.** A rolling boil for 1 minute; 3 minutes above 6,500 feet (CDC). The EPA's
line is 5,000 feet, and the existing how-to resolves the disagreement by boiling longer from 1,000
m (its step `height`). Aboard, the home's air is held at 101.3 kPa (`target_pressure_kpa` in
`data/hvac.ron`), sea-level pressure, so 1 minute; on a planet surface, the player's height. W5's quote; W7's source: "At elevations above 6,500 feet, boil for 3
minutes."

**W9. Household bleach: what kind and how much.** Plain unscented household bleach of 5% to 9%
sodium hypochlorite: 2 drops per litre or quart of clear water, 8 drops (about ½ mL) per gallon;
twice that if the water is cloudy, murky, coloured or very cold; stir, then wait at least 30 minutes
before drinking. For 1% bleach, 10 drops per litre. The water should smell slightly of chlorine; if
it does not, dose again and wait 15 minutes more, and if it still does not, do not drink it.
**⚠ lethal, on screen** (wrong product or dose).

**W10. Bleach and iodine do not kill Cryptosporidium.** Chlorine and iodine kill most germs but
not Cryptosporidium, and do not work well against parasites in general.

**W11. Chlorine dioxide does better against parasites.** Chlorine dioxide tablets kill Giardia,
and kill Cryptosporidium only when the product's instructions are followed, which means waiting
several hours. CDC's pages differ on how reliably (D1), and there is little data on cloudy or cold
water, so the game takes the cautious reading: partly, and only after the full wait.

**W12. What a filter's pore size catches.** An absolute pore size of 1 micron or smaller removes
parasites; 0.3 micron or smaller removes bacteria and parasites; neither removes viruses.
Ultrafilters of about 0.01 micron remove viruses too.

**W13. Filter, then disinfect.** When boiling is not possible, filter the water and then disinfect
the filtered water.

**W14. Clay pot filters.** CDC lists ceramic pot filters among household treatments shown to cut
diarrhoea, with drawbacks: unknown effectiveness against viruses, no lasting protection so the water
can be contaminated again, the need to keep the filter and its container clean, and slow flow. A
2025 systematic review found they take out viruses poorly: a mean of 1.3 log (about 95%) for plain
ceramic and 1.9 log with silver or metal-oxide additives, almost all from laboratory tests. A clay
filter does not make water safe from viruses.

**W15. Sand filters.** CDC lists the household slow sand filter: it clears cloudiness, flows well
and lasts, with unknown effectiveness against viruses and the same recontamination risk. The 2025
review found high virus removal in the laboratory (4.7 log) but only 1.7 log in the few
measurements under typical household use, and the lowest bacteria removal of any method it compared
(1.9 log). A sand filter clears cloudiness and some germs; the water still needs disinfecting (D5).

**W16. Charcoal traps but does not kill.** Activated charcoal filters trap microorganisms without
killing them and are generally not rated to remove microbes.

**W17. Rainwater is not safe to drink as it falls off a roof.** Germs (bird droppings, for one)
and chemicals that get into it once it falls (asbestos, lead or copper) wash in; a first flush diverter
sends the first rain of a storm away from the store; if you drink, cook or bathe with it, test it
regularly for germs and chemicals and treat it for what is found. Killing germs does not take out
lead.

**W18. Test it rather than guess.** W17's source: "If you drink, cook, or bathe with rainwater, test
it regularly for germs and chemicals." What a home kit can and cannot tell you is still to find
out (3.6).

**W19. Sunlight (SODIS).** Clear plastic bottles laid on their side in sunlight for at least 6
hours, shaken now and then; 2 days running under cloud; clear very cloudy water first.

**W20. UV light needs clear water.** Portable UV kills parasites, bacteria and viruses in small
amounts of clear water; cloudy water shields germs from it.

**W21. Distillation.** Boil the water and collect only the vapour that condenses: with a cup hung
under an upturned pot lid, boil for 20 minutes; the water that drips into the cup is distilled.
Distillation removes germs, salts and heavy metals. It does not remove chemicals that boil off with
the water, such as solvents and some pesticides: they condense back into the cup. Never count on a
pot still for water with fuel or solvents in it (CDC already says boiling cannot make
fuel-contaminated water safe, W6).

**W22. A solar still.** Same physics as W21 with the sun as the heat. How much water one makes in
a day is **still to find out** (3.6): no yield number goes into the game until it is sourced.
**UNCONFIRMED: no quest, notice or how-to uses this until it is sourced and checked.**

**W23. The space station recovers 98% of its water.** Its Urine Processor recovers water from
urine by vacuum distillation; a brine processor then evaporates the water left in the brine with
warm dry air; total recovery rose from 93 to 94% to 98%. Each crew member needs about a gallon a
day for drinking, food and hygiene. NASA's life support baseline (2022 edition) gives each crew
member 2.00 kg of drinking water and 0.5 kg for preparing food a day, plus 0.717 kg more for the
sweat of a daily exercise regime (3.217 kg in all; the 2018 edition gave 2.5 kg).

**W24. Reverse osmosis.** Pressure forces water through a semi-permeable membrane; RO filters
remove parasites, bacteria and viruses, and salt; the EPA lists lead, VOCs, PFAS and arsenic among
what they can potentially remove. Of portable methods, only RO desalinates.

**W25. RO wastes water.** A typical point-of-use unit sends five gallons or more of reject water
down the drain for each gallon it makes; a WaterSense-labelled one, 2.3 or less.

**W26. How much to store.** At least 1 gallon (3.8 L) per person per day for 3 days, for drinking,
cooking and brushing teeth (Ready.gov: "for several days", for drinking and sanitation); a 2-week
supply if possible; more for pregnant women, people who are sick, pets, or a hot climate.

**W27. How to keep it.** Food-grade containers; never a container that held toxic chemicals;
somewhere cool (50 to 70 °F, 10 to 21 °C) and out of direct sunlight; replace it every six months.

**W28. Sanitising a container.** Wash with soap and rinse; mix 1 teaspoon of unscented household
bleach (5 to 9%) in 1 quart of water in the container; cover it tightly and shake it well; wait at
least 30 seconds; pour it out; let it air-dry. **⚠ serious** (bleach).

### 3.2 Food

**F1. 2,000 kcal is a guide, not a requirement.** Food labels use 2,000 kcal a day as a general
guide; a person's need may be higher or lower with age, sex, height, weight and activity. (The
game's `DAILY_KCAL` cites the same figure from 21 CFR 101.9(d)(9).)

**F2. The four steps, and rinsing produce.** Clean, separate, cook, chill; wash hands at least 20
seconds; rinse fresh fruit and vegetables under running water.

**F3. Safe internal temperatures.** Poultry 165 °F (74 °C); ground meat 160 °F (71 °C); whole
cuts of beef, veal, lamb and pork 145 °F (63 °C), then 3 minutes' rest; fish with fins 145 °F, or
until the flesh is opaque and flakes with a fork; leftovers and casseroles 165 °F. (Celsius figures
are our conversion; CDC gives Fahrenheit only. FoodSafety.gov's chart and FSIS refuse automated
reading; CDC's page carries the same list.) **⚠ serious, on screen.**

**F4. Two hours out, one hour in the heat.** Refrigerate perishable food within 2 hours, within 1
hour if it was above 90 °F (32 °C); bacteria multiply fast between 40 and 140 °F (4 and 60 °C).

**F5. Fridge and freezer.** The fridge at or below 40 °F (4 °C), the freezer at 0 °F (−18 °C), checked
with an appliance thermometer; freezing stops bacteria growing but does not kill most of them.

**F6.** The game's storage zones already slow spoilage by temperature
(`FoodData::spoilage_multiplier_at`); F5 is what the fridge's temperature must be, and the `cold`
zone's band does not yet match it (3.5).

**F7. Drying.** Dehydrators and ovens dry at about 140 °F (60 °C). (The general drying facts beyond
the jerky source were not read from a primary source in that pass; apples were on 2026-11-21: 3.6.)

**F8. Jerky: heat it before or after drying.** Heat the meat to an internal 160 °F (71 °C),
poultry to 165 °F (74 °C), because drying alone may not kill E. coli O157:H7 or Salmonella. USDA
heats it before drying; NCHFP also allows heating the dried strips in a 275 °F oven afterwards. Then
dry at 130 to 140 °F; never sun-dry meat. **⚠ serious, on screen.**

**F9. Sauerkraut.** About 3 tablespoons of canning salt to 5 pounds of cabbage; ferment at 70 to
75 °F (21 to 24 °C) for about 3 to 4 weeks, or 5 to 6 weeks at 60 to 65 °F; below 60 °F it may not
ferment, above 75 °F it may go soft; keep the cabbage under brine with a plate and weights.

**F10. Low-acid food only in a pressure canner.** Low-acid foods (pH above 4.6: all fresh
vegetables, figs, meats, poultry, fish, seafood and some tomatoes) must be canned in a pressure
canner, the only recommended method; a boiling-water canner does not protect against botulism.
Home-canned vegetables are the most common cause of botulism outbreaks in the US. You cannot see,
smell or taste the toxin. Use only recipes that follow the USDA guide. **⚠ lethal, on screen.**

**F11. Why: the pH line and the canner's temperature.** Acid foods are pH 4.6 or lower; low-acid
foods are sterilised at 240 to 250 °F (116 to 121 °C), which pressure canners reach at 10 to 15 PSIG;
botulinum spores are very hard to destroy at boiling-water temperatures.

**F12. Throw out a bad jar.** A container that leaks, bulges or is swollen, looks damaged, cracked
or abnormal, or spurts liquid or foam when opened, and food that is discoloured, mouldy or smells
bad. Never taste it to find out. "If in doubt, throw it out!" **⚠ lethal.**

**F13. Vitamin C.** Adults need 90 mg a day (men) or 75 mg (women), 35 mg more for smokers; scurvy
can occur when intake stays below 10 mg a day for many weeks; good sources include orange juice,
grapefruit juice, peaches, sweet red peppers and papayas.

**F14. Wild mushrooms.** Edible and deadly Amanita mushrooms can be hard to tell apart by looks
alone; cooking does not destroy amatoxins; symptoms are delayed, often more than 6 hours. **⚠
lethal, on screen.**

**F15. Poison hemlock and wild carrot.** Eating any part of poison hemlock can kill, and its sap
can blister skin, so handle it only in gloves. Its stems are smooth, often waxy, and spotted or
mottled with purple; wild carrot's are hairy without purple marks. Wild carrot's flower cluster
usually has one purple floret in the centre and poison hemlock's florets are all white, but a missing
purple floret does not mean hemlock. Poison hemlock's leaves smell musty. Common water hemlock,
probably the most toxic plant in North America, is another lookalike. The state's advice: if you are
not experienced at identifying plants, treat every wild member of the carrot family as possibly
deadly. **⚠ lethal, on screen.**

### 3.3 Warmth, air, cleanliness, first aid and rest

**H1. Hypothermia.** Signs in adults: shivering, exhaustion, confusion, fumbling hands, memory loss,
slurred speech, drowsiness; below 95 °F (35 °C), get medical help at once. (The game's
`hypothermia` status starts at a 35 °C core: they agree.) **⚠ lethal, on screen.**

**H2. What to do when help is not near.** A warm room; wet clothing off; warm the centre of the
body (chest, neck, head, groin) first, with an electric blanket or skin to skin under loose dry
layers; warm drinks for someone awake but no alcohol, and never a drink for someone unconscious; CPR
even if the person seems dead; then medical help as soon as possible. H1's source: "Warm the center
of the person's body"; "do not give alcoholic drinks"; "Do not try to give beverages to an
unconscious person."; "Perform CPR, even if the person appears dead."

**H3. A fire extinguisher.** Pull the pin, aim low at the base of the fire, squeeze, sweep side to
side; back away in case it flares again; get out if the extinguisher empties or the fire grows
past its first stage, and never let the fire come between you and the way out. **⚠ serious.**

**H4. Smoke alarms.** Test every month; one in every bedroom, outside each sleeping area, and on
every level, the basement included; interconnected if possible; replace 9-volt batteries at least
yearly; replace the alarm every 10 years.

**H5. Carbon monoxide.** It has no smell or colour; common symptoms are headache, dizziness,
weakness, upset stomach, vomiting, chest pain and confusion; sleeping people can die before they
have symptoms; furnaces, generators and charcoal grills make it. **⚠ lethal, on screen.**

**H6. Preventing it.** Battery or battery-backup CO alarms near every sleeping area, batteries
checked each spring and autumn; generators only outdoors, more than 20 feet (6.1 m) from windows,
doors and vents; never heat the home with a gas oven. **⚠ lethal.**

**H7. Heat stroke and heat exhaustion.** Heat stroke: a body temperature of 103 °F (39.4 °C) or
higher, hot red dry or damp skin, a fast strong pulse, confusion, passing out: call the emergency
number, move the person somewhere cooler, cool them with cool cloths or a bath, and give them
nothing to drink. Heat exhaustion: heavy sweating, cold pale clammy skin, a fast weak pulse,
nausea, cramps: move somewhere cool, loosen clothes, cool wet cloths, sip water; get help if
vomiting, worse, or lasting more than an hour. **⚠ lethal, on screen.**

**H8.** H7 meets the hydration chain: in heat stroke you give the person nothing to drink (CDC),
and nobody who is vomiting or unconscious gets anything by mouth (MedlinePlus, "Heat emergencies",
https://medlineplus.gov/ency/article/000056.htm, review date 2025-10-14, which otherwise lets an alert
person sip a drink: D10). So the Water chain's "drink more in the heat" (W4) never appears without
H7 beside it in the warmth chain's text.

**A1. What a person breathes.** NASA's life support baseline (2022 edition) for an 82 kg crew
member who exercises daily: 0.895 kg of oxygen in and 1.085 kg of carbon dioxide out a day, on
12.78 MJ of food. (The 2018 edition gave 0.816 and 1.04; the game's 2004 figures, 0.835 and 0.998
on 11.82 MJ, scale to within 1% of the 2022 edition per unit of food energy, our arithmetic: D9.)

**A2. Outside air.** The monthly mean at Mauna Loa for September 2026 was 426.07 ppm of CO2
(0.043%).

**A3. How much CO2 is too much.** NIOSH's recommended limit is 5,000 ppm (0.5%) averaged over a
work shift and 30,000 ppm for 15 minutes; 40,000 ppm (4%) is immediately dangerous to life or
health; symptoms include headache, dizziness, restlessness and breathing difficulty.

**A4. Plants take up CO2 while lit.** The crop gas-exchange figures are the NASA measurements
already cited row by row in `data/life_support.ron`; not re-read in this pass.
**UNCONFIRMED: no quest, notice or how-to uses this until it is sourced and checked.**

**C1. Washing hands.** Wet, lather, scrub at least 20 seconds, rinse, dry; before, during and after
preparing food, before eating, after the toilet; soap and water is best, and a sanitiser should be
at least 60% alcohol.

**C2. Sanitiser and dirty hands.** Hand sanitiser does not work as well on visibly dirty or greasy
hands, does not remove chemicals such as pesticides or lead, and does not kill every germ: soap and
water first.

**C3. Urine on crops.** WHO's 2006 guidelines on excreta use set storage times and a gap between
fertilising with urine and harvest; the game's `data/garden/nutrients.ron` cites an earlier
reading. The WHO PDF refused automated reading on 2026-10-30: re-read before this step ships.
**UNCONFIRMED: no quest, notice or how-to uses this until it is sourced and checked.**

**M1. Heavy bleeding.** Press directly on the wound with a sterile bandage, clean cloth or even
clothing until it stops; raise the part when you can; if a dressing soaks through, add another on
top and keep pressing. If pressure does not stop life-threatening bleeding from an arm or leg, a
tourniquet goes 2 to 3 inches above the wound, between the wound and the heart, never over a joint,
over clothing or padding, with the time noted for the responders. Get emergency help for severe
bleeding, and always after a tourniquet. **⚠ lethal, on screen.**

**M2. Burns.** Cool a burn under cool running water for 20 minutes, never ice or ice water, and not
past 40 minutes; watch a large burn or a small child for getting too cold, and do not soak a severe
burn in cold water. Take off jewellery and clothing near the burn unless it is stuck. Never butter,
oil, ice or household remedies; do not break blisters; call the emergency number for a burn the size
of a palm or larger, a full-thickness burn, a chemical or electrical burn, signs of shock, smoke
breathed in, or when unsure. **⚠ serious.**

**R1. Sleep.** Adults 18 to 60 need 7 or more hours a night; 61 to 64, 7 to 9; 65 and older, 7 to 8.
(`systems::sleep` cites the AASM consensus, Watson et al. 2015, to the same 7 hours.)

**R2. When tiredness becomes impairment (2026-11-21).** The game's Energy reaches its fatigue line
(25, a game choice) after 17 waking hours (`ENERGY_DECAY_PER_SEC`, food.rs), so a regular day of
16 hours awake ends tired and not fatigued; until then it reached the line at 16 hours and A Night's
Sleep told people to nap.

### 3.4 Where the sources disagree

What each source says is in [the finding](../reference/findings/2026-10-30-quest-chain-facts-review.md#where-the-sources-disagree-the-designs-34-updated)
and the record. What the game does:

| Id | The question | What the game does |
|---|---|---|
| D1 | Does chlorine dioxide kill Cryptosporidium? (W11) | Partly, and only after the full wait. |
| D2 | Bleach strength and dose (W9) | CDC's dose, in the game and the how-to. The three agencies' doses turned out to be the same band. |
| D3 | The altitude for the longer boil (W8) | Boil longer from 1,000 m, the most cautious (`boil_water_safe`). |
| D4 | Daily water (W1) | The step text gives a range. As shipped it gives the National Academies' two figures only: EFSA's own page was never read. |
| D5 | Sand filters and viruses (W15) | Partly. |
| D6 | Heat stroke's temperature (H7) | The `heat_stroke` status starts at a 40 °C core (`data/status_effects.csv`), as MedlinePlus has it. CDC lists 39.4 °C as a sign. **Open:** whether to warn between 39.4 and 40 °C, the body-heat owner's call. |
| D7 | Cooling a burn (M2) | 20 minutes. On a severe burn MedlinePlus says not to put it in cold water, and the Red Cross cools every thermal burn and watches for hypothermia. |
| D8 | Jerky temperatures (F8) | 160 °F for meat and 165 °F for poultry. |
| D9 | What a person breathes (A1) | The air loop scales NASA's 2004 figures by food energy, which holds its balance; text a player reads quotes the 2022 edition. "Close to a kilogram of each" is true of every edition. |
| D10 | A drink in a heat emergency (H8) | CDC's rule for heat stroke (nothing to drink), and MedlinePlus's beside it: nobody vomiting or unconscious gets anything by mouth. |
| D11 | When a soaked dressing means a tourniquet (M1) | MedlinePlus: add another dressing and keep pressing; a tourniquet only if continuous pressure fails on life-threatening bleeding. DHS's poster uses one once a dressing soaks through. **Open** until the full 2024 AHA and Red Cross guideline is read (3.6). |
| D12 | Wild carrot's purple floret (F15) | "Usually", and never the floret on its own. |
| D13 | Distillation and chemicals (W21) | Distillation never clears fuel or solvents. |

### 3.5 Existing game data the sources do not support (fix with the rung that touches it)

Still open:

- **`purify_water`** (`data/recipes.csv`) turns `water_bottle_0`, which the item list calls
  "Purified drinking water", into `water_purified_0`: purified water purified again. Its input
  should be untreated water (P5).
- **`water_tester_0`** "Water quality analysis probe": what it detects is not said; real home tests
  differ by what they test for (W18, 3.6).
- **The `cold` storage zone** (`data/food_system.ron` `temperature_zones`) runs from -1 to 8 °C. F5: a
  refrigerator at or below 4 °C (40 °F). Its description says since BUG-216 that a real refrigerator
  holds 4 °C or below. The zone is a spoilage-rate band, so its upper edge may be a modelling choice;
  splitting it at 4 °C goes with Keep It's Store step.

Fixed: `cook_dried_meat`'s temperatures, and `cook_soup` and `cook_stew`, which made canned food
(BUG-216, 2026-10-30); and `cook_canned_food`, which canned potatoes and carrots at a bare stove and is
now Can Carrots and Can Potatoes, in the pressure canner by a tested recipe (2026-11-21).

### 3.6 Still to find out (no number goes in until it is sourced and dated)

- A solar still's yield per day (W22). Searched again: only a July 2025 medRxiv preprint, not peer
  reviewed (about 0.3 to 0.6 L a day), which is a lead to its cited sources. Jackson and van Bavel
  (Science, 1965, science.org refuses automated reading) and the US Army survival manual ATP 3-50.21
  would settle it, read by hand.
- WHO's 2006 excreta guidelines (C3): the PDF still refuses automated reading; read by hand before
  `clean_compost` step 3 ships.
- The crop gas-exchange citations in `data/life_support.ron` (A4): re-read before `air_plants`.
- The full 2024 AHA and American Red Cross Guidelines for First Aid (Circulation, doi
  10.1161/CIR.0000000000001281; refused): settles D11 and confirms the burn-cooling minimum.
- A number for chlorine dioxide's wait (W11): the Yellow Book says "several hours"; a product label
  or its EPA registration gives the recipe's figure.
- What clay body and firing a clay pot filter needs, and how long a sand filter's biological layer
  takes to mature.
- What home water test kits detect (coliform bacteria kits, test strips) and how long they take.
  CDC's rainwater page says to ask the local health department what to test for.
- Salt curing. Partly found on 2026-11-21: a dry-cured country ham (`food_keep_salt` above); no primary
  source gives a safe dry-salt ratio for shelf-stable home salt fish. USDA FSIS's pages refused
  automated reading and wait to be read by hand.
- General drying times and temperatures for vegetables from NCHFP or USDA (F7). Apples and the oven's
  temperature were sourced on 2026-11-21
  ([finding](../reference/findings/2026-11-21-preserving-safety-facts.md)).
- A home CO2 comfort target (A3 is a workplace limit); ASHRAE or a health agency.
- How much water is too much (water intoxication), for the hydration chain's notice. The National
  Academies set no upper limit for water; a clinical source on hyponatremia gives the warning signs.
- The illness and its odds from drinking untreated water of each kind: these are **game choices**
  where no source gives a per-drink chance, labelled so in the data, as the food poisoning odds
  are today.
- Where the ship's condensate stands as drinking water (the condensate source in 2.1): what is in
  air-handler condensate, from a primary source, before it is set as a source's contents.

### 3.7 What the refutation pass changes outside this section

The pass listed nine changes that follow from the corrected facts, for the designer to make. All nine
were made on 2026-12-22: the status line at the top, and a corrected sentence or a note "From the
refutation pass" in `water_disinfect`, `water_filter_ceramic`, `water_distil`, `water_reclaim`,
`water_store`, `food_forage`, `warm_alarm`, `air_first` and `aid_burn`.

## 4. The engine and content work list, in build order

### 4.1 The first chain to build: Water, rungs 0 and 1

Water first, for three reasons. Dehydration is the deadliest clock in the game and in life (the
game empties Hydration in two days and kills in about one more, `food.rs`). The meter, the drinking,
the vessels and a sourced how-to (`boil_water_safe`) already exist. And boiling is the one method
whose game result can be made exactly as safe as life's, so the first slice teaches nothing false.

Rung 0 is built, and so is Water First. The next are P5 and rung 1's other quests.

### 4.2 The engine pieces

A file named without its folder is in `crates/humanity-systems/src/`.

| Id | Piece | Where | Rung | State |
|---|---|---|---|---|
| **P1** | `after: None / Quest / AnyOf / AllOf` | `quests/after.rs` | 0 | built 2026-11-20 |
| **P2** | The tracked quest: `QuestTracker::tracked`, Show on HUD, the HUD reads it | `quests/mod.rs`, `src/gui/pages/quests.rs`, `src/gui/pages/hud.rs` | 0 | built 2026-11-20 |
| **E1** | `Drink` objective and the `drink_` event | `quests/objectives.rs`, `food.rs` | 0 | built 2026-11-20 |
| **E2** | `Keep` objective, the readings table, the `vital.*` readings, the game-clock streak | `quests/objectives.rs`, `quests/readings.rs`, `quests/mod.rs` | 0 | built 2026-11-20 |
| **E3** | `Learn` objective, `learn_` events from the How-to page and the Library reader | `quests/objectives.rs`, `src/engine/quest_hooks.rs` | 0 | built 2026-11-20 |
| **P3** | The intake ledger: 24 hourly buckets of what the body took in, saved with the player; the `intake.*` readings | `intake.rs`, written where food and drink are consumed (`food.rs`) | 1 (water), 2 (kcal), 4 (vitamin C) | built 2026-11-20 for every nutrient the food data carries; there is no vitamin C reading yet |
| **P5** | **Water contents**: what is in a stack of water (cloudiness, bacteria, viruses, Giardia, Cryptosporidium, salt, metals, fuel and solvents), carried with the stack the way food's age clock is, blended worst-first when stacks join; tanks hold contents too; sources set them; a treatment recipe names a method in `data/water/treatment_methods.ron` (what it removes, per class, each cell cited to section 3); drinking rolls the illness for what is left (game odds, labelled); the card shows "Untreated", "Boiled", "Filtered", and what a tester has found; a plain toggle shows contents without a tester (the gear-gated rule, CLAUDE.md). The `stock.*` readings. | `fluids.rs`, `inventory`, `crafting`, `illness`, `data/water/`, `data/medical/illnesses.ron` (a `waterborne_illness` row) | 1 (with only boil and distil, which clear every germ class), 3 (every other method) | not built |
| **E4** | `Use` objective: `use_<item>` from `treatment` and tool uses, `use_<provides>` from `built_uses` | `objectives.rs`, `treatment.rs`, `src/engine/built_uses.rs` | 2 | not built |
| **E5** | `Sleep` objective, `sleep_<h>` on waking | `objectives.rs`, `sleep.rs` | 2 | not built |
| **P8** | The Compost action reports `make_` events for what it makes | where `food.rs` drains `compost_request` | 2 | not built |
| **P10** | `starts` on `QuestDef` and the per-start test | `quests/mod.rs`, `crates/humanity-systems/src/crossing_tests/machines.rs` | 2 | `starts` built; the test waits for a second start (1.7) |
| **E6** | `Store` objective, the storage-zone event | `objectives.rs`, inventory moves | 3 | not built |
| **P6** | The sun-timed process: a recipe whose timer advances only while its spot gets direct sun (the weather's cloud and the sun model the solar panels already read) | `crafting`, weather | 4 | not built |
| **P7** | Long room-temperature processes: a crock's clock on game time, its room's temperature gating it | `crafting`, home air temperature | 4 | not built; [preserving.md](preserving.md) rung 2 needs it first |
| **P9** | Identification: plant cards show their features; picking which plant it is; a wrong pick in Realistic mode poisons | flora, items, illness | 6 | not built |

### 4.3 The rungs

Each rung is shippable on its own, and **each rung's facts get their refutation pass before its
data is written** (a critic agent against the section 3 sources; merged results move the fact to
verified). Each new objective kind ships with a test made to fail first (a `Keep` streak that does
not reset when the reading leaves its band; a `Drink` that counts eating), per
`feedback_checks_that_cannot_fail`.

- **Rung 0, the plumbing. Built 2026-11-20:** P1, P2, E1, E2 (vital readings), E3, and the quest files
  rewritten to `after`.
- **Rung 1, Water.** Built: P3 and `water_first` (all but its Learn step). To build: P5 (contents, two
  methods), the raw sources (the home's raw tap, ship condensate drain), the `waterborne_illness`
  row, recipes `settle_water`, `boil_water`, `distil_water_pot`, fix `purify_water`. Quests
  `water_unsafe` (without the tester step), `water_boil`, `water_distil` (pot still only),
  `water_store` (without the sanitise step). How-tos: new `drink_enough_water`, new
  `distil_water_pot`; give `boil_water_safe` the `sim` reality.
- **Rung 2, the body's other meters.** Built: P3 (kcal), `food_first`, `food_grow` with Start Farming's
  join, `food_keep` (Learn only), `food_keep_dry` with apples, `aid_rehydrate`, and the steps of
  `rest_first`, `clean_first` and `aid_first` that need nothing new. To build: E4, E5, P8, P10's test,
  `clean_compost`, `aid_wound`, and the steps left out. How-tos: new `wash_your_hands`,
  `dry_jerky_safely`; planned `stop_heavy_bleeding`, `start_a_compost_pile`.
- **Rung 3, more ways to make water safe.** P5's other methods; items `bleach_0`,
  `chlorine_dioxide_tablet_0`, `water_filter_portable_0`; the water tester's test (and its
  finding, 3.6); recipes `disinfect_water_bleach`, `disinfect_water_clo2`, `filter_water_portable`,
  `sanitise_container`; blueprint `rain_barrel`. Quests `water_disinfect`, `water_filter`,
  `water_rain`, the tester step of `water_unsafe`, the sanitise step of `water_store`. E6 and the
  Store steps. The warmth chain: `warm_first`, `warm_fire`, `warm_alarm`, `warm_heat_safely`
  (items `co_alarm_0`, recipe `assemble_co_alarm`), `warm_cool`. How-tos: planned
  `disinfect_water_with_bleach`, `clean_a_water_container`, `collect_rainwater_first_flush`,
  `use_a_fire_extinguisher`, `test_smoke_alarms`, `test_co_alarm`, `never_mix_cleaners`; new
  `disinfect_water_with_tablets`, `filter_water_portable`, `warm_someone_with_hypothermia`,
  `cool_someone_with_heat_stroke`.
- **Rung 4, the sun, the clay and the crock.** Built early: `food_cook`, its how-to and
  `food_thermometer_0`, with cooking rung 1. To build: P6, P7, a vitamin C reading. Items
  `pet_bottle_clear_0`, `uv_purifier_portable_0`, `ceramic_water_filter_0`, `fermenting_crock_0`,
  `sauerkraut_0` (with its food profile); blueprints `slow_sand_filter`, `solar_still` (when its
  yield is sourced). Quests `water_sun`, `water_filter_ceramic`, `water_filter_sand`, the solar
  still steps of `water_distil`, `food_keep_ferment`, `food_balance`. How-tos: new
  `disinfect_water_with_sunlight`, `make_a_clay_pot_filter`, `build_a_sand_filter`,
  `build_a_solar_still`, `make_sauerkraut`.
- **Rung 5, machines and the sealed home.** Built early: `food_keep_can`, both canners and the canning
  recipes, with preserving rung 1. To build: machines `ro_unit`, `water_reclaimer`; the `home.*`
  readings; the CO2 view key. Quests `water_ro`, `water_reclaim`, `air_first`, `air_scrub`,
  `air_plants`, `power_backup` (its placement rule), `aid_burn` (the cooling treatment row), and the
  capstone `self_reliant`. How-tos: planned `run_a_generator_safely`, `cool_a_burn`,
  `can_fruit_water_bath`, `dispose_of_a_spoiled_jar`; new `pressure_can_vegetables`.
- **Rung 6, wild food.** P9, its own species refutation pass (toxicity and lookalikes first),
  then `food_forage` and the how-to `tell_hemlock_from_wild_carrot`.

### 4.3a Built 2026-11-20: the plumbing and the chains that need only it

What a new player meets now (`data/quests/survival.ron`, the Homestead start): eleven offered or
chained quests beside the opening (a few roots wait in the Avatar page's Quests section under
Available), each with its sourced facts in the data and refuted again before it shipped. Eight came
on 2026-11-20 and 2026-11-21; Cook It Through came with cooking rung 1, and Dry It and Can It with
preserving rung 1, both on 2026-11-21. Each is finished in the headless sim runner
(`the_survival_chains_finish_in_the_soak` in `src/engine/frame_sim_tests.rs`, 70 game days).

Left for later rungs, and what each waits for:

| Left | Waits for |
|---|---|
| `water_first` step 2 (Learn `drink_enough_water`) | the how-to, to write and refute |
| `water_first`'s reward (the empty jerrycan) | `water_store`, which uses it (24 L of a 65 L pack, carried until put away) |
| `water_unsafe`, `water_boil`, `water_distil`, `water_store` | P5 (water contents), the raw sources, the new recipes (rung 1 of this plan) |
| every other water branch | P5's other methods, P6, new items and machines (rungs 3 to 5) |
| `food_keep` step 2, `food_cook`'s hand-washing and leftovers steps | E4 (Use), E6 (Store) |
| `food_keep_dry`'s jerky step | raw mutton a player can get, and a sourced dryness for jerky |
| `food_keep_salt` | P7, salt by weight, and the wild nodes for its salt flat ([preserving.md](preserving.md) rung 2) |
| `food_keep_ferment`, `food_balance` | P7; vitamin C per food (the first twelve nutrition rows' vitamins are category estimates, so a vitamin C step would teach the data's guesses) |
| `food_forage` | P9, its own refutation pass, and the wild nodes |
| `warm_first`, `warm_fire` (steps 1, 2, 4) | outdoor ground on the generated ship: the `outdoor_fields` destination and the fallen logs were placed for the acre; then a soak act that walks the body to a destination (or a rig), so the outdoor Keep and the campfire can be proven finished |
| `warm_fire` step 3, `warm_alarm`, `warm_heat_safely` | the planned how-tos; placement readings; `co_alarm_0` |
| `warm_cool` | a weather reading: "on a hot day" is not checkable yet |
| `air_*` | the `home.*` readings and a view key for the home's air on Your home (rung 5) |
| `clean_first` step 2, `clean_compost`, `aid_wound`, `aid_burn` | E4 (Use) and the sink walk-up; P8 (compost's make events) |
| `aid_first` steps 2 and 3 | the planned how-to `stop_heavy_bleeding`; a way to get cloth for bandages in the first days |
| `rest_first` step 2 | E5 (Sleep) |
| `power_backup`, `self_reliant` | the placement rule; every chain |
| anything that collects from a wild node (berries, clay, sand, salt, logs) | the nodes of `data/entities/wild_spawns.ron` stand where the seed ship was, and no start carries them (`home_content: []` in `data/homes/starts.ron`; `quest_ore_comes_from_nodes_a_player_can_walk_to` is ignored for the same reason) |

### 4.4 Calls made here (each can be overruled in one line)

1. Chain roots are offered in the Avatar page's Quests section, not chained after the opening (1.3).
2. `after` replaces `prerequisite` outright, with `AnyOf` and `AllOf` (1.4).
3. Keep streaks run on the game clock, reset when the reading leaves its band, and pause while the
   game is not running (2.10).
4. Water quality is carried by the water itself (P5), not by separate "untreated" items: one fluid
   per vessel stays true, and what is in it is the stack's state, the way food's age is. Rung 1
   builds this real model with two methods rather than a placeholder item to be thrown away.
5. A treatment joins the game only when its game result is no safer than life's (1.7).
6. The reclaimer makes the urine trade-off (water or nitrogen) the player's choice on its card
   (2.1, `water_reclaim`).
7. Wild food is built last, after its own refutation pass (2.2).

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/game/quest_engine_architecture.md`.

- `game/quest_engine_architecture.md` (at 1e9c3e1c5): a plan-to-quest compiler (player plans turned into quest graphs), never built and in no current plan.
