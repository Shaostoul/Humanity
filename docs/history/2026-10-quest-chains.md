# Survival quest chains: the facts' sources and the build record, 2026-10-30 to 2026-11-21

Moved here word for word on 2026-12-22 from [quest-chains.md](../design/quest-chains.md), the design
the quests are built from, when that document was split from its record (item 5 of the docs condense
pass in [docs-to-update.md](../ai/docs-to-update.md)). It holds each fact's sources with the words
quoted and the verdict of the refutation pass, what each source says where they disagree, the steps
as first designed where the building replaced them, the rungs as first planned, and the build notes.
The section numbers and the fact ids (W9, F10) are the design's own, so a reference finds both
halves. Only the link targets were changed, to work from this folder.

This is a record of those weeks and is not kept current. Where it and the design differ, the design
is right. It was checked against the code on 2026-12-22, and the design's opening lists what had
changed since. **The sources in section 3 are still the ones to cite:** when a quest, notice or how-to
is written, copy the source and its quoted words from here to beside the step, and check the page
again for a newer edition.

## Contents

- [The status line as it stood](#the-status-line-as-it-stood)
- [1. The code before joins, the tracked quest and the chain window](#1-how-chains-and-branches-work-in-the-data)
- [2. The steps as first designed, where the building replaced them](#2-the-chains)
- [3. Each fact's sources and verdict](#3-the-facts-each-chain-teaches-with-sources)
- [4. The work list as first planned, and what was built on 2026-11-20 and 2026-11-21](#4-the-engine-and-content-work-list-in-build-order)

## The status line as it stood

Status: **design, 2026-10-30; rung 0, P3 and the chains that need only them built 2026-11-20 (section 4.3a).** The
operator reviews this first, then `data/quests/*.ron` is written from it rung by rung (section 4).
Every fact in section 3 was read from its primary source on 2026-10-30 (the few that could not be
are marked so, and listed in 3.6), and **every one needs a refutation pass before it reaches a
screen** (the house rule for teaching data: a previous round of researched species records lost 48
of 60 on adversarial review, almost all on the fields that can hurt someone). Companions: `docs/design/how-to.md` (the real procedures a quest step links),
`docs/design/gameplay-loop-map.md` and `docs/design/progression-skills-gear.md` (the design bible),
`crates/humanity-systems/src/quests/` (the quest system as built).

**Checked against the code 2026-12-11:** the `Keep` readings are a code table
(`quests/readings.rs`), not `data/quests/readings.ron`; corrected in section 2.10's readings
paragraph and in the E2 row.

## 1. How chains and branches work in the data

### 1.1 What the code does today

As it was on 2026-10-30.

A quest is a `QuestDef` (`crates/humanity-systems/src/quests/mod.rs`): `id`, `name`, `description`, ordered
`steps`, item `rewards`, `xp_rewards`, and one `prerequisite: Option<String>`. Each step has a
`description` (the HUD line) and one `QuestObjective` (`objectives.rs`): `Gather`, `Craft`, `Make`,
`Harvest`, `Build`, `Travel`, `Talk`, `Eat`, `Plant`, `View`.

When a quest completes, `QuestSystem::tick` accepts **every** quest whose `prerequisite` names it
and that is not already active or done, and posts one notice: "New quests: A, B and C." A quest
with `prerequisite: None` that is not an opening shows in the Avatar page's Quests section under Available, where
the player accepts it (v0.748, `lib.rs`'s quest bridge).

Counting rules that matter for chains:

- Count steps (`Craft`, `Make`, `Eat`, `Plant`, `Harvest`, `Build`, `Talk`, `View`) count events
  from the moment the quest was accepted, so a thing done early is not wasted.
- `Gather` counts what is carried plus what the home holds, live.
- `Travel` counts only on its own step.

### 1.2 A branch is several quests naming the same prerequisite

So a chain like Water is a tree in the data with no new machinery:

```
water_first                     (offered: prerequisite None)
  └── water_unsafe              (prerequisite water_first)
        ├── water_boil          (prerequisite water_unsafe)   these all start together
        ├── water_disinfect     (prerequisite water_unsafe)   when water_unsafe finishes;
        ├── water_filter        (prerequisite water_unsafe)   finishing one never cancels,
        ├── ...                                                hides or locks another
```

### 1.3 Chain roots are offered, not forced

Each chain's first quest has no prerequisite, so it sits under Available in the Avatar page's Quests section. The
call made here: the openings (First Steps, and the Cabin's Settling In until it went with the cabin on
2026-12-18) do not auto-accept seven survival chains
at once, which would flood the HUD in a new player's first minutes. A quest can only have one
prerequisite, so a root could not follow both openings anyway. The Avatar page's Quests section's Available list is
where a player meets them; the opening's last notice can point there.

### 1.4 Joins: "after any of these" (new engine piece P1)

Some quests make sense after *any* of several branches: "Water for Bad Days" (storing safe water)
belongs after the player has made water safe by whichever method they chose. One `prerequisite`
cannot say that. The fix, changed outright (no compatibility shims before v1.0, CLAUDE.md):

```ron
// replaces `prerequisite: Option<String>`
after: AnyOf(["water_boil", "water_disinfect", "water_filter", "water_sun", "water_distil", "water_ro"]),
// the other forms:  after: None   after: Quest("water_first")   after: AllOf([...])
```

When any quest completes, every quest whose `after` is now satisfied, and that is not active or
done, is accepted (the same loop as today, with `AnyOf`/`AllOf` checked against
`completed_quests`). `AllOf` is for capstones only (section 2.9). The shipped-quest test that
already checks every objective's ids resolve (`shipped_quest_objective_ids_all_resolve`) also
checks every id in `after` names a quest.

### 1.5 The HUD line with several quests running (new engine piece P2)

The HUD shows the first active quest (`hud.rs`: `state.quests.iter().find(|q| !q.completed)`),
which is whichever was accepted first. Once branches run side by side, the player needs to choose:
`QuestTracker` gains `tracked: Option<String>`, set by a **Track** button on each active quest in
the Avatar page's Quests section; the HUD shows the tracked one, else the most recently accepted. Saved with the
tracker (it is already saved).

### 1.6 What the player sees of a chain

Another agent is building the view where developer mode shows every step of every quest and
normal play shows only the steps reached. So each quest's `description` must state the whole goal
on its own, without leaning on later steps, and no step's line should only make sense after
reading a later one.

### 1.7 Rules for writing a step

- **Every chain works in both modes.** Quests do not change with Settings > Gameplay; the modes
  they run under do: the Illness mode (Forgiving or Realistic, `systems::illness`), the Vitals
  drain slider, and Making things (Simplified or Realistic, `docs/design/how-to.md`). A step that
  counts a made thing counts it either way.
- **Each start can finish what it is offered.** A cabin has no stove and no garden. A survival
  quest is offered only to starts whose home has what its steps use (new field
  `starts: Vec<String>`, empty for all), and a test reads each offered quest against each start's
  kit and machines, the way `every_shipped_home_has_what_the_starter_quests_need` does for the
  openings.

## 2. The chains

#### `water_first` Water First

Rewards: `water_jerrycan_empty_0` 1 (used by `water_store`); XP water_purification 20.

#### `water_store` Water for Bad Days

One 20 L jerrycan is more than CDC's three-day store for one person (3 US gallons, about 11.4 L,
for drinking and sanitation, W26); the two-week store CDC asks for if possible is about 53 L. The
completion notice offers **Do it for real**: the real how-to with its six-monthly Repeat on the
person's Tasks and Calendar. Rewards: XP water_purification 30.

#### `food_grow` Grow Your Own

*After `food_first`. Overlaps the existing Start Farming (`tutorial_farming_basics`, after Build
First Habitat): rather than rebuild it, Start Farming's `after` becomes
`AnyOf(["tutorial_first_habitat", "food_grow"])`, so it follows whichever the player did.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Plant 3 crops: press I, Garden, then Plant" | `Plant(any, 3)` | exists | planned `start_seeds_indoors` | |
| 2 | "Harvest a crop you grew" | `Harvest(lettuce, 1)` | exists | | |
| 3 | "Rinse it under running water, then eat it" | `Eat(vegetable_lettuce_0, 1)` | exists | | F2 |

Built 2026-11-21 with lettuce, as designed, after a radish version failed in the soak: a tower cup
is one plant, one radish plant yields 2.4 to 8.2 g (`data/plants.csv` against the 300 g Radish of
`data/items.csv`), so a radish cup's harvest is almost never a whole item to eat. Step 1 is one crop
(`Plant(any, 1)`): Food First's seeds fill the tower's empty radish cup.

#### `food_cook` Cook It Through

*After `food_first`. Needs a food thermometer.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Learn: Cook meat to a safe temperature" | `Learn("how_to:cook_meat_to_a_safe_temperature")` | | new | F2, F3 |
| 2 | "Wash your hands at a sink for 20 seconds" | `Use(provides "wash")` new | sink walk-up action new | new: `wash_your_hands` | C1 |
| 3 | "Get a food thermometer" | `Gather(food_thermometer_0, 1)` | item new | | F3 |
| 4 | "Cook fish until it reads 145 F (63 C)" | `Make(fish_grilled_0, 1)` | exists; Realistic making checks the reading as a how-to step | new | F3 |
| 5 | "Put leftovers in the fridge within 2 hours" | `Store(cold, any cooked, 1)` new | the storage-zone event (E6) | | F4, F5 |

**⚠ serious** on step 4: undercooked meat, poultry and fish. Rewards: XP cooking 25.

Built 2026-11-21 with cooking rung 1 ([cooking.md](../design/cooking.md)), every step against what exists:
1 Learn the how-to (written, `data/how_to/food/cook_meat_to_a_safe_temperature.json`), 2 Gather the
food thermometer (`food_thermometer_0`, in the homestead kit and sold at the trading post), 3 Cook
(`Cook(egg_boiled_0, 2)`, the new objective that counts only a dish cooked through and safe):
"Boil 2 eggs until firm". Eggs, not fish, because a homestead's first days have the kit's six eggs
and no fish; Grill Fish (`cook_fish`) cooks the trading post's raw fish by the same model. The
hand-washing step waits for E4 (the sink's walk-up use) and the leftovers step for E6 (Store). The
description carries CDC's whole list, the 3-minute rest and the seafood exception (the refutation
pass, [finding](../reference/findings/2026-11-21-cooking-safety-facts.md)). Finished in the soak by
the_survival_chains_finish_in_the_soak.

#### `food_keep_dry` Dry It

*After `food_keep`. Rung 1: its recipes exist.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Drying Food (Library)" | `Learn("library:drying_food")` | exists | | F7 |
| 2 | "Dry fruit: Crafting > Dry Fruit" | `Craft(cook_dried_fruit, 1)` | exists (`oven_0`) | | F7 |
| 3 | "Make jerky: heat it to 160 F first, then dry it" | `Craft(cook_jerky, 1)` | exists | new: `dry_jerky_safely` | F8 |

**⚠ serious** on step 3. Rewards: XP cooking 20.

Built 2026-11-21 with preserving rung 1 ([preserving.md](../design/preserving.md)): 1 Learn the guide, 2
`Preserve(dried_apples_0, 2)` "Dry apples until leathery: Crafting, Dry Apples" (the old Dry Fruit,
now a procedure on the water curve; a bag taken off before it is dry counts nothing). The jerky step
waits: no trading post sells raw mutton and the kit carries none, and drying meat on the model waits
for a sourced jerky dryness. Rewards XP preserving 20 (the skill drying trains). Finished in the soak.

#### `food_keep_salt` Salt It

*After `food_keep`. Its facts were not found in this pass (USDA FSIS refused automated reading,
section 3.6): built after a dated finding on salt curing, not before.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 3 | "Salt and dry meat: Crafting > Dry Meat" | `Craft(cook_dried_meat, 1)` | exists, **fix** its "165 F for wild game" (3.5) | | F8 |

#### `food_keep_can` Can It

*After `food_keep`. The most dangerous keeping method: built after its recipes are fixed.*

| # | HUD line | Objective | Needs | How-to | Facts |
|---|---|---|---|---|---|
| 1 | "Read: Why Canning Has Rules (Library)" | `Learn("library:why_canning_has_rules")` | exists | | F10, F11 |
| 2 | "Can fruit in a boiling-water canner" | `Craft(can_fruit_water_bath, 1)` | `water_bath_canner_0` new, recipe new; `canning_jar_0` exists | planned `can_fruit_water_bath` | F11 |
| 3 | "Can vegetables in a pressure canner" | `Craft(can_vegetables_pressure, 1)` | `pressure_canner_0` new; **fix** `cook_canned_food` (3.5) | new: `pressure_can_vegetables` | F10, F11 |
| 4 | "Learn: Test home-canned jar seals" | `Learn("how_to:test_jar_seals")` | | exists | F12 |

**⚠ lethal** on steps 1 to 4: botulism; low-acid food only in a pressure canner, tested recipes
only, and "if in doubt, throw it out" (F10, F12; planned how-to `dispose_of_a_spoiled_jar`).
Rewards: XP cooking 30.

Built 2026-11-21 with preserving rung 1 ([preserving.md](../design/preserving.md)): 1 Learn the guide, 2
`Preserve(applesauce_jar_0, 1)` (Can Applesauce, boiling-water canner, pints 15 minutes at 0 to
1,000 ft), 3 `Preserve(canned_carrots_0, 1)` (Can Carrots, pressure canner vented 10 minutes, 25
minutes at 10 lb; `cook_canned_food`, potatoes and carrots at a bare stove, became Can Carrots and Can
Potatoes), 4 Learn the how-to. Only a jar that came out safe counts; a low-acid jar canned any other
way carries a botulism risk on the jar and counts nothing. The kit carries both canners, two jars, and
the apples and carrots. Rewards XP preserving 30. Finished in the soak. The facts and the refutation
pass: [finding](../reference/findings/2026-11-21-preserving-safety-facts.md).

### 2.4 Air in a sealed home

*Ship homes and the sealed homestead. The home already simulates its air (the model in
`crates/humanity-systems/src/atmosphere.rs`, its state `HomeAirState` in `crates/humanity-core/src/ecs/components.rs`; the CO2
percentage reaches the Home page as `air_co2_pct`), and a planted homestead's crops already hold it
near 465 ppm with the scrubber idle (the air loop's note in `data/machines/home_solo.ron`). So these
steps are easy in a home whose garden grows, and the lesson is what holds the air there: they are
hard in a home whose garden is bare or whose power is out.*

#### `rest_first` A Night's Sleep

25 is the game's `FATIGUED_THRESHOLD`, a game choice. Rewards: XP shelter_building 10.

### 2.10 The objective kinds these chains use that do not exist yet

| Kind | Shape | Counted from | Notes |
|---|---|---|---|
| **Keep** | `Keep { reading: String, min: Option<f32>, max: Option<f32>, hours: f32, at: Option<String> }` | the reading, checked on the current step only, on the game clock | `hours: 0` means reach once. `hours > 0` means hold without a break; leaving the band starts the count again. `at` names a destination (`destinations.ron`) the player must be in. Time away from the game neither counts nor breaks it. Progress is whole game minutes under `keep_<step>` in the existing progress map, so nothing new is saved. |

**The readings `Keep` names** are a table in code, `crates/humanity-systems/src/quests/readings.rs`
(as built 2026-11-20; this design first named a data file, `data/quests/readings.ron` (never made), which the
quest loader would have read as a quest file), with each reading's label a key in
`data/i18n/en.json`, so the Avatar page's Quests section can show "Hydration 62, keep it at 60 or more". The
sources are a fixed set in code, one match arm each, and the shipped-quest test refuses a reading
not in the list:

- `intake.*`: the rolling last 24 game hours of what the player took in: `water_l_24h`,
  `kcal_24h`, `vitamin_c_mg_24h`, later `protein_g_24h` (P3).

## 3. The facts each chain teaches, with sources

Every fact below: our own words, then the source (publisher, title, link), the source's own date,
the date we read it (all 2026-10-30), and the words that carry it. **Refutation pass: done
2026-10-30**, recorded in [the dated finding](../reference/findings/2026-10-30-quest-chain-facts-review.md): 38 confirmed, 19 corrected, 1 refuted in part
(W21), 3 unconfirmed (W22, A4, C3). Each fact ends with its verdict and a link to its entry there;
the text of a corrected or refuted fact is already the corrected wording, and the finding keeps
what changed and why. None of them goes into a quest, a notice or a how-to until that pass is
merged, and an UNCONFIRMED fact not until it is sourced and checked, exactly as a Curriculum topic
or a how-to moves from `sourced` to `verified`. The government sources (CDC, NIH, EPA, NASA,
OSHA, FEMA, NOAA, USDA, DHS) are public-domain works and are quoted as written; the others (the
National Academies, MedlinePlus's licensed encyclopedia, the University of Georgia's NCHFP,
university extension services, the Missouri Department of Conservation, the Red Cross, the NHS,
the journal article) are quoted only in short phrases.

The finding is the dated findings file the house rule asks for; the how-tos cite it through
`data/sources/registry.json`.

The facts themselves are in [the design](../design/quest-chains.md), under the same ids. Here, under
each id, are its sources and its verdict; ten facts that quote or point to their source in their own
text (W2, W4, W8, W18, W22, F6, H2, H8, A4, C3) have only the verdict.

### 3.1 Water

**W1. How much water a person takes in a day.**
- National Academies, "Report Sets Dietary Intake Levels for Water, Salt, and Potassium...",
  https://www.nationalacademies.org/news/report-sets-dietary-intake-levels-for-water-salt-and-potassium-to-maintain-health-and-reduce-chronic-disease-risk
  (last update 2004-02-11). Quotes: "approximately 2.7 liters (91 ounces) of total water"; "men
  average approximately 3.7 liters"; "About 80 percent"; "letting thirst be their guide".
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W1](../reference/findings/2026-10-30-quest-chain-facts-review.md#w1)).

**W2. Water counts from food.**
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W2](../reference/findings/2026-10-30-quest-chain-facts-review.md#w2)).

**W3. The signs of drying out.**
- MedlinePlus (US National Library of Medicine), "Dehydration",
  https://medlineplus.gov/ency/article/000982.htm (review date 2025-07-01). Quotes: "Darker yellow
  urine"; "Irritability or confusion"; "The person loses consciousness at any time."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W3](../reference/findings/2026-10-30-quest-chain-facts-review.md#w3)).

**W4. Drink more when you sweat.**
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W4](../reference/findings/2026-10-30-quest-chain-facts-review.md#w4)).

**W5. Clear cloudy water before treating it.**
- CDC, "How to Make Water Safe in an Emergency",
  https://www.cdc.gov/water-emergency/about/index.html (dated 2024-09-19). Quote: "Bring clear
  water to a rolling boil for 1 minute (at elevations above 6,500 feet, boil for 3 minutes)."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W5](../reference/findings/2026-10-30-quest-chain-facts-review.md#w5)).

**W6. Chemicals are a different problem.**
- W5's source. Quote: "You cannot make water containing fuel, toxic chemicals, or radioactive
  materials safe by boiling or disinfecting it."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W6](../reference/findings/2026-10-30-quest-chain-facts-review.md#w6)): EPA (2026) agrees.

**W7. Boiling kills every kind of germ.**
- CDC, "A Guide to Drinking Water Treatment and Sanitation for Backcountry and Travel Use",
  https://www.cdc.gov/healthywater/drinking/travel/backcountry_water_treatment.html (dated
  2025-01-30). Quote: "Boiling kills all types of germs, including viruses, bacteria, and parasites
  (like Cryptosporidium and Giardia)."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W7](../reference/findings/2026-10-30-quest-chain-facts-review.md#w7)).

**W8. How long to boil.**
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W8](../reference/findings/2026-10-30-quest-chain-facts-review.md#w8)): EPA writes "5,000 feet (1,000 meters)", its own figures not matching; the how-to's 1,000 m is the cautious reading.

**W9. Household bleach: what kind and how much.**
- W5's source. Quotes: "it will typically be between 5% and 9% sodium hypochlorite"; "Add 2 drops
  of bleach"; "Add ½ mL of bleach" (per gallon); "If the water is cloudy, murky, colored, or very
  cold, add double the amount of bleach listed below."; "Let the water stand for at least 30 minutes
  before you drink it."
- EPA, "Emergency Disinfection of Drinking Water",
  https://www.epa.gov/ground-water-and-drinking-water/emergency-disinfection-drinking-water (last
  updated 2026-02-24): 6% bleach 8 drops a gallon, 8.25% bleach 6 drops; "Double the amount of
  bleach if the water is cloudy, colored, or very cold."; "The water should have a slight chlorine
  odor."
- Ready.gov (FEMA), "Water", https://www.ready.gov/water (last updated 2021-02-22) gives a
  different strength and dose: "regular household liquid bleach that contains 5.25 to 6.0 percent
  sodium hypochlorite", "Add 1/8 teaspoon of bleach per gallon of water"; and "If it still does not
  smell of chlorine, discard it and find another source of water." See D2.
- **Refutation pass 2026-10-30: CORRECTED** ([finding W9](../reference/findings/2026-10-30-quest-chain-facts-review.md#w9)): added the double dose for cloudy, murky, coloured or very cold water (CDC, EPA), the ½ mL measure, and Ready.gov's smell check.

**W10. Bleach and iodine do not kill Cryptosporidium.**
- W5's source: "Iodine, tablets with iodine (tetraglycine hydroperiodide), or chlorine tablets kill
  most germs, but will not kill Cryptosporidium germs."
- W7's source: "Chlorine bleach and iodine kill bacteria and viruses but do not work well to kill
  parasites."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W10](../reference/findings/2026-10-30-quest-chain-facts-review.md#w10)): the Yellow Book agrees; iodine's medical limits found (3.6).

**W11. Chlorine dioxide does better against parasites.**
- W5's source: "Chlorine dioxide tablets will kill Cryptosporidium as long as you follow the
  instructions correctly."
- W7's source: "Chlorine dioxide tablets can kill the parasite Giardia and are somewhat effective
  at killing Cryptosporidium."
- W12's Yellow Book chapter: ClO2 kills waterborne pathogens "including Cryptosporidium oocysts, at
  practical doses and contact times"; tablets and drops "require prolonged contact time of several
  hours"; "relatively few data are available on the use of these products for different water
  conditions".
- **Refutation pass 2026-10-30: CORRECTED** ([finding W11](../reference/findings/2026-10-30-quest-chain-facts-review.md#w11)): the Yellow Book: kills Cryptosporidium at practical doses and contact times of several hours, with few data across water conditions; the game stays at partly, after the full wait.

**W12. What a filter's pore size catches.**
- W5's source: "Must have an absolute pore size of 1 micron or smaller to remove parasites (such as
  Giardia or Cryptosporidium)."; "Must have an absolute pore (hole) size of 0.3 micron or smaller
  to remove bacteria"; "Will not remove viruses".
- CDC Yellow Book 2026, Backer and Hill, "Water Disinfection for Travelers",
  https://www.cdc.gov/yellow-book/hcp/preparing-international-travelers/water-disinfection-for-travelers.html
  (dated 2025-04-23): "Ultrafilters with pore size of 0.01 µm should be effective for removing
  viruses, bacteria, and parasites."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W12](../reference/findings/2026-10-30-quest-chain-facts-review.md#w12)).

**W13. Filter, then disinfect.**
- W7's source: "The next best option is to filter water and then disinfect the filtered water."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W13](../reference/findings/2026-10-30-quest-chain-facts-review.md#w13)).

**W14. Clay pot filters.**
- CDC, "Preventing Diarrheal Disease in Developing Countries: Proven Household Water Treatment
  Options", https://stacks.cdc.gov/view/cdc/51530 (January 2010). Quote: "Drawbacks include unknown
  effectiveness against viruses, lack of residual protection that can lead to recontamination".
- Rao, Wells, Reynolds, Yoo, Kowalsky, DeFrance, Linden and Brown, "Systematic Review of the
  Microbiological Performance of Household Water Treatment Technologies", Environmental Science &
  Technology 59(41):21776-21789 (2025), doi:10.1021/acs.est.4c03494,
  https://pmc.ncbi.nlm.nih.gov/articles/PMC12550818/. Quote: "viral reductions at 1.9 (1.4–2.5)"
  (with additives). Its Table 1: plain ceramic, viruses, 1.3 (1.0–1.6) from 56 point estimates, 54
  of them in the laboratory.
- **Refutation pass 2026-10-30: CORRECTED** ([finding W14](../reference/findings/2026-10-30-quest-chain-facts-review.md#w14)): was "reduced viruses less than bacteria (1.9)"; now also plain ceramic 1.3 log, almost all from laboratory tests.

**W15. Sand filters.**
- W14's CDC source: "Benefits include turbidity removal, high flow rate, ease of use, long-life".
- W14's review: "GMF technology overall performed better for viral microbes (LRV = 4.5 [4.0–5.0])",
  a result the authors call unexpected. Its Table 1 splits the 4.5: 4.7 (4.2–5.2) from 72 laboratory
  point estimates, 1.7 (1.1–2.3) from 5 under typical operating conditions.
- **Refutation pass 2026-10-30: CORRECTED** ([finding W15](../reference/findings/2026-10-30-quest-chain-facts-review.md#w15)): was "did better against viruses than against bacteria (4.5)"; that figure is laboratory data, and typical household use gave 1.7 log.

**W16. Charcoal traps but does not kill.**
- W12's Yellow Book chapter: "GAC filters trap, but do not kill, microorganisms and they are
  generally not rated for microbe removal."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W16](../reference/findings/2026-10-30-quest-chain-facts-review.md#w16)).

**W17. Rainwater is not safe to drink as it falls off a roof.**
- CDC, "Collecting Rainwater and Your Health: An Overview",
  https://www.cdc.gov/drinking-water/about/collecting-rainwater-and-your-health-an-overview.html
  (dated 2024-07-23). Quotes: "Rainwater is not necessarily safe to drink without first removing
  germs and chemicals from it."; "bird poop on your roof can end up in your rainwater barrel or
  tank."; "Once rainwater falls, chemicals like asbestos, lead, or copper can get into the water.";
  "The device directs the first rainwater that falls during a storm away from your rainwater
  collection system."
- **Refutation pass 2026-10-30: CORRECTED** ([finding W17](../reference/findings/2026-10-30-quest-chain-facts-review.md#w17)): added the roof's chemicals (asbestos, lead, copper) and treating for what a test finds.

**W18. Test it rather than guess.**
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W18](../reference/findings/2026-10-30-quest-chain-facts-review.md#w18)).

**W19. Sunlight (SODIS).**
- W12's Yellow Book chapter: "exposed to sunlight for a minimum of 6 hours with intermittent
  agitation"; "Under cloudy weather conditions, water must be placed in the sunlight for 2
  consecutive days."; "travelers should clarify highly turbid water first."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W19](../reference/findings/2026-10-30-quest-chain-facts-review.md#w19)).

**W20. UV light needs clear water.**
- W7's source: "Portable units that deliver ultraviolet (UV) light can kill parasites, bacteria, and
  viruses in small amounts of clear water."; "UV light does not work well in cloudy water because
  small particles can block germs from the light."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W20](../reference/findings/2026-10-30-quest-chain-facts-review.md#w20)).

**W21. Distillation.**
- W9's Ready.gov page: "Distillation involves boiling water and then collection of only the vapor
  that condenses."; "boil the water for 20 minutes."; "The water that drips from the lid into the
  cup is distilled." Its "as well as heavy metals, salts and most other chemicals." is refuted for
  volatile chemicals by the next two sources.
- University of Nebraska-Lincoln Extension, Dvorak and Skipton, "Drinking Water Treatment:
  Distillation", G1493, https://extensionpubs.unl.edu/publication/g1493/html/view (revised December
  2013): volatile solvents and VOCs such as benzene and toluene with boiling points near or below
  water's "will vaporize along with the water as it is boiled in the distiller".
- Connecticut Department of Public Health, "Distillation treatment systems for private drinking
  water systems",
  https://portal.ct.gov/dph/knowledge-base/articles/environmental-health/drinking-water/distillation-treatment
  (dated 2026-06-17): distillation is "not effective at removing most volatile organic compounds".
- **Refutation pass 2026-10-30: REFUTED in part** ([finding W21](../reference/findings/2026-10-30-quest-chain-facts-review.md#w21)): Ready.gov's "most other chemicals" is contradicted by Nebraska Extension and Connecticut DPH for chemicals that boil with the water; the procedure is confirmed.

**W22. A solar still.**
- **Refutation pass 2026-10-30: UNCONFIRMED** ([finding W22](../reference/findings/2026-10-30-quest-chain-facts-review.md#w22)): still no yield from a reviewed source.

**W23. The space station recovers 98% of its water.**
- NASA, "NASA Achieves Water Recovery Milestone on International Space Station",
  https://www.nasa.gov/missions/station/iss-research/nasa-achieves-water-recovery-milestone-on-international-space-station
  (published 2023-06-20, last updated 2026-03-02). Quotes: "recovers water from urine using vacuum
  distillation"; "Before the BPA, our total water recovery was between 93 and 94% overall"; "Each
  crew member needs about a gallon of water per day for consumption, food preparation, and
  hygiene".
- A1's 2022 source, Table 3-31: "Potable Water Content kg/CM-d 3.217", "0.5 kg used for food
  preparation, 2.00 kg for drinking water, and an additional 0.717 kg added due to increased
  perspiration as a result of the increased exercise profile".
- **Refutation pass 2026-10-30: CORRECTED** ([finding W23](../reference/findings/2026-10-30-quest-chain-facts-review.md#w23)): the baseline figure now from NASA's 2022 edition.

**W24. Reverse osmosis.**
- EPA WaterSense, "Point-of-Use Reverse Osmosis Systems",
  https://www.epa.gov/watersense/point-use-reverse-osmosis-systems (last updated 2026-08-21).
  Quote: "RO is the process by which pressure forces water through a semi-permeable membrane,"
- W7's source: "Reverse osmosis filters remove parasites, bacteria, and viruses. They also remove
  salt from water."
- W12's Yellow Book chapter: "Only reverse osmosis can desalinate water for ocean travel."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W24](../reference/findings/2026-10-30-quest-chain-facts-review.md#w24)): quotation punctuation corrected.

**W25. RO wastes water.**
- W24's EPA page: "five gallons or more of reject water for every gallon of treated water
  produced"; "just 2.3 gallons of water or less down the drain for every gallon of treated water
  they produce."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W25](../reference/findings/2026-10-30-quest-chain-facts-review.md#w25)).

**W26. How much to store.**
- CDC, "How to Create an Emergency Water Supply",
  https://www.cdc.gov/water-emergency/about/how-to-create-and-store-an-emergency-water-supply.html
  (dated 2025-06-27). Quotes: "Store at least 1 gallon of water per person, per day for 3 days.";
  "Try to store a 2-week supply if possible."; "You can use this water during an emergency for
  drinking, cooking, brushing teeth, and other uses."; "Consider storing more water than this for
  pregnant women, people who are sick, pets, or if you live in a hot climate."
- **Refutation pass 2026-10-30: CORRECTED** ([finding W26](../reference/findings/2026-10-30-quest-chain-facts-review.md#w26)): CDC says drinking, cooking and brushing teeth ("drinking and sanitation" is Ready.gov's); more for some people.

**W27. How to keep it.**
- W26's source: "Do not use containers that were previously used to hold liquid or solid toxic
  chemicals, such as bleach or pesticides."; "Keep containers in a place with a cool temperature
  (50°F –70°F)."; "Replace water every six months."
- W9's Ready.gov page agrees on six months for water that is not commercially bottled.
- **Refutation pass 2026-10-30: CONFIRMED** ([finding W27](../reference/findings/2026-10-30-quest-chain-facts-review.md#w27)).

**W28. Sanitising a container.**
- W26's source: "mixing 1 teaspoon of unscented liquid household chlorine bleach in 1 quart (4
  cups) of water"; "Cover the container tightly and shake it well."; "Wait at least 30 seconds and
  then pour the sanitizing solution out of the container."
- **Refutation pass 2026-10-30: CORRECTED** ([finding W28](../reference/findings/2026-10-30-quest-chain-facts-review.md#w28)): CDC says cover and shake, not swish.

### 3.2 Food

**F1. 2,000 kcal is a guide, not a requirement.**
- FDA, "How to Understand and Use the Nutrition Facts Label",
  https://www.fda.gov/food/nutrition-facts-label/how-understand-and-use-nutrition-facts-label
  (content current as of 2024-03-05). Quotes: "2,000 calories a day is used as a general guide for
  nutrition advice."; "Your calorie needs may be higher or lower and vary depending on your age,
  sex, height, weight, and physical activity level."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F1](../reference/findings/2026-10-30-quest-chain-facts-review.md#f1)).

**F2. The four steps, and rinsing produce.**
- CDC, "Preventing Food Poisoning", https://www.cdc.gov/food-safety/prevention/index.html (dated
  2025-11-24). Quotes: "clean, separate, cook, and chill."; "Rinse fresh fruits and vegetables
  under running water."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F2](../reference/findings/2026-10-30-quest-chain-facts-review.md#f2)).

**F3. Safe internal temperatures.**
- F2's source. Quotes: "All poultry, including ground chicken and turkey": "165°F"; "Ground meats,
  such as beef and pork": "160°F"; "145°F (then allow the meat to rest for 3 minutes before carving
  or eating)"; "Fish with fins": "145°F or cook until the flesh is opaque and separates easily with
  a fork"; "Leftovers and casseroles": "165°F".
- **Refutation pass 2026-10-30: CORRECTED** ([finding F3](../reference/findings/2026-10-30-quest-chain-facts-review.md#f3)): "fish with fins"; the Celsius figures are our conversion.

**F4. Two hours out, one hour in the heat.**
- F2's source (as read: refrigerate within 2 hours; within 1 hour above 90°F; the "Danger Zone"
  between 40°F and 140°F).
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F4](../reference/findings/2026-10-30-quest-chain-facts-review.md#f4)).

**F5. Fridge and freezer.**
- FDA, "Are You Storing Food Safely?",
  https://www.fda.gov/consumers/consumer-updates/are-you-storing-food-safely (content current as
  of 2023-01-18). Quotes: "Keep the refrigerator temperature at or below 40° F (4° C)."; "The
  freezer temperature should be 0° F (-18° C)."; "While freezing does not kill most bacteria, it
  does stop bacteria from growing."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F5](../reference/findings/2026-10-30-quest-chain-facts-review.md#f5)).

**F6.**
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F6](../reference/findings/2026-10-30-quest-chain-facts-review.md#f6)): the description fix in 3.5 landed in BUG-216.

**F7. Drying.**
- NCHFP (University of Georgia), "Jerky", https://nchfp.uga.edu/how/dry/jerky (no page date; from
  So Easy to Preserve, 6th ed., 2014). Quote: "preheated to 140ºF".
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F7](../reference/findings/2026-10-30-quest-chain-facts-review.md#f7)).

**F8. Jerky: heat it before or after drying.**
- F7's source. Quotes: "allowing the internal temperature of the meat to reach 160ºF"; "necessary
  to eliminate disease-causing bacteria such as E. coli O157:H7, if present."
- University of Kentucky Cooperative Extension, Bastin and Norris, "Jerky Safety", FCS3-594,
  https://publications.ca.uky.edu/sites/publications.ca.uky.edu/files/FCS3594.pdf (issued March
  2017, citing USDA FSIS, "Jerky and Food Safety", 2016): USDA recommends "heating meat to 160°F
  and poultry to 165°F before the dehydrating process".
- **Refutation pass 2026-10-30: CORRECTED** ([finding F8](../reference/findings/2026-10-30-quest-chain-facts-review.md#f8)): the 165 °F poultry figure is now sourced (University of Kentucky Extension citing USDA FSIS); USDA heats before drying.

**F9. Sauerkraut.**
- NCHFP, "Sauerkraut", https://nchfp.uga.edu/how/ferment/sauerkraut (no page date; adapted from the
  USDA Complete Guide to Home Canning, revised 2015). Quotes: "add 3 tablespoons of salt"; "kraut
  will be fully fermented in about 3 to 4 weeks"; "At temperatures lower than 60ºF, kraut may not
  ferment."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F9](../reference/findings/2026-10-30-quest-chain-facts-review.md#f9)).

**F10. Low-acid food only in a pressure canner.**
- CDC, "Home-Canned Foods" (botulism prevention),
  https://www.cdc.gov/botulism/prevention/home-canned-foods.html (dated 2024-04-25). Quotes: "the
  only recommended method for canning low-acid foods"; "Home-canned vegetables, which are low-acid
  foods, are the most common cause of botulism outbreaks in the United States."; "You cannot see,
  smell, or taste the toxin that causes botulism."; "Use only recipes and cookbooks that follow the
  steps in the USDA guide."
- **Refutation pass 2026-10-30: CORRECTED** ([finding F10](../reference/findings/2026-10-30-quest-chain-facts-review.md#f10)): CDC's own words on the most common cause of outbreaks; figs and seafood added.

**F11. Why: the pH line and the canner's temperature.**
- NCHFP, "Ensuring Safe Canned Foods",
  https://nchfp.uga.edu/how/can/general-information/ensuring-safe-canned-foods (no page date;
  adapted from the USDA Complete Guide, revised 2015). Quotes: "Acid foods have a pH of 4.6 or
  lower."; "all low-acid foods should be sterilized at temperatures of 240° to 250°F"; "Botulinum
  spores are very hard to destroy at boiling-water temperatures".
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F11](../reference/findings/2026-10-30-quest-chain-facts-review.md#f11)).

**F12. Throw out a bad jar.**
- F10's source. Quotes: "The container is leaking, bulging, or swollen"; "The container looks
  damaged, cracked, or abnormal"; "If in doubt, throw it out! Never taste food to see if it's
  safe."
- **Refutation pass 2026-10-30: CORRECTED** ([finding F12](../reference/findings/2026-10-30-quest-chain-facts-review.md#f12)): added damaged or cracked containers and "Never taste food to see if it's safe."

**F13. Vitamin C.**
- CDC, National Report on Biochemical Indicators of Diet and Nutrition in the U.S. Population,
  "Vitamin C" (2026), https://www.cdc.gov/nutrition-report/media/pdfs/2026/06/Water-Soluble-Vitamin-C-508.pdf.
  Quotes: "scurvy, which can occur if intake is below 10 mg/d for many weeks"; "For men, this
  equates to 90 mg/d, with 75 mg being the appropriate daily amount for women".
- MedlinePlus, "Scurvy", https://medlineplus.gov/ency/article/000355.htm (review date 2025-07-03):
  "general weakness, anemia, gum disease" (its signs). (NIH ODS refused automated reading.)
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F13](../reference/findings/2026-10-30-quest-chain-facts-review.md#f13)).

**F14. Wild mushrooms.**
- CDC MMWR 75(20):258-263, Brandecker et al., "Amanita Species Mushroom Poisonings, Northern
  California, November 2025-March 2026", https://www.cdc.gov/mmwr/volumes/75/wr/mm7520a2.htm
  (2026-05-28). Quotes (both sentences continue past these words): "Edible and toxic Amanita species can be
  difficult to distinguish based on appearance alone"; "Amatoxins are not denatured by cooking or
  other methods of food preparation"
- **Refutation pass 2026-10-30: CONFIRMED** ([finding F14](../reference/findings/2026-10-30-quest-chain-facts-review.md#f14)): quotation punctuation corrected (both sentences continue).

**F15. Poison hemlock and wild carrot.**
- Missouri Department of Conservation, "Poison Hemlock" (field guide),
  https://mdc.mo.gov/discover-nature/field-guide/poison-hemlock (no page date). Quotes: "consume any
  part of this plant can be fatally poisoned"; "The sap can cause blistering and welts in contact
  with skin."; "consider all wild members of the carrot family as potentially fatally toxic."
- Missouri Department of Conservation, "Queen Anne's Lace (Wild Carrot)",
  https://mdc.mo.gov/discover-nature/field-guide/queen-annes-lace-wild-carrot (no page date): "The
  central floret of the entire cluster is usually purple." (D12).
- **Refutation pass 2026-10-30: CORRECTED** ([finding F15](../reference/findings/2026-10-30-quest-chain-facts-review.md#f15)): the purple floret is "usually" there, so its absence proves nothing; water hemlock added; gloves.

### 3.3 Warmth, air, cleanliness, first aid and rest

**H1. Hypothermia.**
- CDC, "Preventing Hypothermia", https://www.cdc.gov/winter-weather/prevention/index.html (dated
  2026-08-25). Quotes: "shivering, exhaustion, confusion, fumbling hands, memory loss, slurred
  speech, drowsiness."; "If it is below 95° F, get medical attention immediately!"
- **Refutation pass 2026-10-30: CONFIRMED** ([finding H1](../reference/findings/2026-10-30-quest-chain-facts-review.md#h1)).

**H2. What to do when help is not near.**
- **Refutation pass 2026-10-30: CORRECTED** ([finding H2](../reference/findings/2026-10-30-quest-chain-facts-review.md#h2)): added "Do not try to give beverages to an unconscious person." and skin-to-skin warming.

**H3. A fire extinguisher.**
- OSHA eTool, "Portable Fire Extinguishers: Fire Extinguisher Use",
  https://www.osha.gov/etools/evacuation-plans-procedures/emergency-standards/portable-extinguishers/use
  (no date shown). Quotes: "Aim low, pointing the extinguisher nozzle (or its horn or hose) at the
  base of the fire."; "Do not allow the fire, heat, or smoke to come between you and your
  evacuation path."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding H3](../reference/findings/2026-10-30-quest-chain-facts-review.md#h3)).

**H4. Smoke alarms.**
- US Fire Administration (FEMA), "Smoke alarms",
  https://www.usfa.fema.gov/prevention/home-fires/prepare-for-fire/smoke-alarms/ (last reviewed
  2026-10-13). Quotes: "Test smoke alarms every month"; "Put alarms on every level of the home.";
  "Choose interconnected smoke alarms so that when one sounds, they all sound."; "Get new smoke
  alarms every 10 years." The page's placement list: "in every bedroom, outside each separate
  sleeping area, and on every level of a home".
- **Refutation pass 2026-10-30: CORRECTED** ([finding H4](../reference/findings/2026-10-30-quest-chain-facts-review.md#h4)): USFA: in every bedroom, outside each sleeping area, and on every level.

**H5. Carbon monoxide.**
- CDC, "Carbon Monoxide (CO) Poisoning Basics", https://www.cdc.gov/carbon-monoxide/about/index.html
  (dated 2026-10-26). Quotes: "Carbon monoxide (CO) is an odorless, colorless gas that kills without
  warning."; "die from CO poisoning before they have symptoms."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding H5](../reference/findings/2026-10-30-quest-chain-facts-review.md#h5)).

**H6. Preventing it.**
- H5's source. Quotes: "Install battery-operated or battery back-up CO detectors near every
  sleeping area in your home."; "Only use generators outside, more than 20 feet away from any
  windows, doors, and vents."; "Never heat your house with a gas oven."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding H6](../reference/findings/2026-10-30-quest-chain-facts-review.md#h6)).

**H7. Heat stroke and heat exhaustion.**
- CDC, "Heat-Related Illnesses" (sheet CS280226),
  https://www.cdc.gov/natural-disasters/media/pdfs/2026/09/Heat_Related_Illness-NEWLOGO.pdf (served
  2026; the file's own metadata says 2017). Quotes: "High body temperature (103°F or higher)"; "Call
  911 right away-heat stroke is a medical emergency"; "Do not give the person anything to drink";
  "Sip water".
- **Refutation pass 2026-10-30: CONFIRMED** ([finding H7](../reference/findings/2026-10-30-quest-chain-facts-review.md#h7)): MedlinePlus differs on drinks (D10) and gives 104 °F (D6).

**H8.**
- **Refutation pass 2026-10-30: CORRECTED** ([finding H8](../reference/findings/2026-10-30-quest-chain-facts-review.md#h8)): added MedlinePlus: nothing by mouth for anyone vomiting or unconscious.

**A1. What a person breathes.**
- Ewert, Chen and Powell, "Life Support Baseline Values and Assumptions Document",
  NASA/TP-2015-218570/REV2 (February 2022), https://ntrs.nasa.gov/citations/20210024855, Table 3-31
  "Summary of Nominal Human Metabolic Interface Values". Quotes: "Carbon Dioxide Load kg/CM-d
  1.085"; "Oxygen Consumed kg/CM-d 0.895"; "Food Consumed; Energy Content MJ/CM-d 12.778"; "for a
  standard 82 kg crewmember with a respiratory quotient of 0.86".
- The 2018 edition, Anderson, Ewert and Keener, NASA/TP-2015-218570/REV1 (January 2018),
  https://ntrs.nasa.gov/citations/20180001338, Table 3-33, read again with each row kept whole:
  "- m Carbon Dioxide Load kg/CM-d 1.04 (1)"; "+ m Oxygen Consumed kg/CM-d 0.816 (1)";
  "+ m Potable Water Consumed 78 kg/CM-d 2.5 (1)". The earlier reading's rows were right; its
  respiratory quotient of 0.92 confirms them.
- **Refutation pass 2026-10-30: CORRECTED** ([finding A1](../reference/findings/2026-10-30-quest-chain-facts-review.md#a1)): the 2018 table was read correctly, but NASA's 2022 edition supersedes it.

**A2. Outside air.**
- NOAA Global Monitoring Laboratory, "Trends in Atmospheric Carbon Dioxide",
  https://gml.noaa.gov/ccgg/trends/ (updated 2026-10-09). Quote: "426.07 ppm".
- **Refutation pass 2026-10-30: CONFIRMED** ([finding A2](../reference/findings/2026-10-30-quest-chain-facts-review.md#a2)).

**A3. How much CO2 is too much.**
- NIOSH Pocket Guide, "Carbon dioxide", https://www.cdc.gov/niosh/npg/npgd0103.html (last
  reviewed 2019-10-30). Quotes: "TWA 5000 ppm (9000 mg/m3) ST 30,000 ppm (54,000 mg/m3)"; "40,000
  ppm".
- **Refutation pass 2026-10-30: CONFIRMED** ([finding A3](../reference/findings/2026-10-30-quest-chain-facts-review.md#a3)).

**A4. Plants take up CO2 while lit.**
- **Refutation pass 2026-10-30: UNCONFIRMED** ([finding A4](../reference/findings/2026-10-30-quest-chain-facts-review.md#a4)): not re-read in this pass.

**C1. Washing hands.**
- CDC, "About Handwashing", https://www.cdc.gov/clean-hands/about/index.html (dated 2024-02-16).
  Quotes: "for at least 20 seconds"; "contains at least 60% alcohol."; "Washing hands with soap and
  water is the best way to get rid of germs in most situations."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding C1](../reference/findings/2026-10-30-quest-chain-facts-review.md#c1)).

**C2. Sanitiser and dirty hands.**
- CDC, "About Hand Sanitizer", https://www.cdc.gov/clean-hands/about/hand-sanitizer.html (dated
  2024-03-12). Quotes: "Hand sanitizers may not be as effective when hands are visibly dirty or
  greasy."; "Hand sanitizers might not remove harmful chemicals, such as pesticides, and heavy
  metals like lead."; "Sanitizers do not get rid of all types of germs."
- **Refutation pass 2026-10-30: CONFIRMED** ([finding C2](../reference/findings/2026-10-30-quest-chain-facts-review.md#c2)): now from CDC's own page.

**C3. Urine on crops.**
- **Refutation pass 2026-10-30: UNCONFIRMED** ([finding C3](../reference/findings/2026-10-30-quest-chain-facts-review.md#c3)): WHO's PDF still refused.

**M1. Heavy bleeding.**
- MedlinePlus, "Bleeding", https://medlineplus.gov/ency/article/000045.htm (review date
  2025-10-14). Quotes: "Maintain pressure until the bleeding stops."; "Do not remove a dressing if
  it becomes soaked with blood."; "a tourniquet can be used until medical help arrives."
- DHS, "Stop the Bleed: Applying a Tourniquet",
  https://www.dhs.gov/sites/default/files/publications/STB_Applying_Tourniquet_08-06-2018_0.pdf
  (2018-08-06). Quotes: "place a tourniquet at least 2-3 inches from the wound"; "The tourniquet
  should be placed between the wound and the heart."; "Do not apply a tourniquet over a joint, such
  as an elbow, knee, wrist, or ankle."
- **Refutation pass 2026-10-30: CORRECTED** ([finding M1](../reference/findings/2026-10-30-quest-chain-facts-review.md#m1)): arm or leg only, padding, between the wound and the heart; the Stop the Bleed poster agrees.

**M2. Burns.**
- MedlinePlus, "Burns", https://medlineplus.gov/ency/article/000030.htm (review date 2026-04-09).
  Quotes: "not ice water"; "at least 5 to 30 minutes"; "The burn is caused by chemicals or
  electricity."
- American Red Cross Scientific Advisory Council, "Burn Cooling" advisory (approved June 2019),
  https://www.redcross.org/content/dam/redcross/docs/Burn%20Cooling%E2%80%94ADVISORY.pdf: "for a
  minimum of 10 minutes, ideally 20 minutes"; it advises against cooling beyond 40 minutes.
- NHS, "Burns and scalds", https://www.nhs.uk/conditions/burns-and-scalds/ (last reviewed
  2026-03-31): "Hold the burn or scald under cool running water for 20 minutes."
- **Refutation pass 2026-10-30: CORRECTED** ([finding M2](../reference/findings/2026-10-30-quest-chain-facts-review.md#m2)): was "at least 5 to 30 minutes"; now 20 minutes, which fits MedlinePlus, the Red Cross and the NHS, and never past 40.

**R1. Sleep.**
- CDC, "About Sleep", https://www.cdc.gov/sleep/about/index.html (dated 2024-05-15). Quote: "7 or
  more hours".
- **Refutation pass 2026-10-30: CONFIRMED** ([finding R1](../reference/findings/2026-10-30-quest-chain-facts-review.md#r1)).

**R2. When tiredness becomes impairment (2026-11-21).**
- Williamson A, Feyer A, "Moderate sleep deprivation produces impairments in cognitive and motor
  performance equivalent to legally prescribed levels of alcohol intoxication", Occup Environ Med
  57(10):649-655, October 2000, https://pmc.ncbi.nlm.nih.gov/articles/PMC1739867/ (abstract).
  Quote: "After 17-19 hours without sleep, corresponding to 2230 and 0100, performance on some
  tests was equivalent or worse than that at a BAC of 0.05%." The subjects ("39 subjects, 30
  employees from the transport industry and nine from the army") were kept awake 28 hours; the
  abstract's clock times put their waking at about 05:30 to 06:00.
- Tiredness at bedtime is real: sleep pressure builds through the waking day (Borbély 1982, "A two
  process model of sleep regulation", Hum Neurobiol 1(3):195-204, the homeostatic process).
- **Refutation pass 2026-11-21: CONFIRMED, two words tightened.** A separate read-only check read
  the abstract and matched the quotation character for character; it found nothing that puts
  impairment before 17 hours (Dawson and Reid 1997, Nature, could not be read: nature.com's
  robots.txt disallows ClaudeBot). Taken: "did as badly ... or worse" for the abstract's
  "equivalent or worse", and the Borbély citation's accent and issue. Noted, not taken: in the
  study 17 hours fell at 22:30, late in the body clock's day, so a line at 17 hours awake whatever
  the hour is a simplification; and the abstract cannot rule out smaller impairment before 17 hours.

### 3.4 Where the sources disagree

Updated by the refutation pass ([finding](../reference/findings/2026-10-30-quest-chain-facts-review.md#where-the-sources-disagree-the-designs-34-updated)).

- **D1. Chlorine dioxide and Cryptosporidium.** CDC's emergency page: kills it if the instructions
  are followed. CDC's backcountry page: "somewhat effective". CDC's Yellow Book: kills it at
  practical doses and contact times of several hours, with few data across water conditions (W11).
  The game: partly, and only after the full wait.
- **D2. Bleach strength and dose. Reconciled.** CDC's own table puts its 8 drops a gallon at "½ mL"
  and "a little less than ⅛ teaspoon"; EPA puts 16 drops at 1/4 teaspoon. Ready.gov's 1/8 teaspoon
  (about 0.62 mL, our arithmetic) is about a quarter more than CDC's ½ mL: the same dose band. CDC and
  EPA double it for cloudy or very cold water; Ready.gov and EPA check it by smell (W9). The game and
  the how-to use CDC's.
- **D3. Altitude for the longer boil.** CDC 6,500 ft; EPA "5,000 feet (1,000 meters)", which do not
  match each other; resolved in `boil_water_safe` by boiling longer from 1,000 m, the most cautious.
- **D4. Daily water.** National Academies 2.7 and 3.7 L, adequate intakes with no upper limit set;
  EFSA 2.0 and 2.5 L; both all sources. The step text gives the range.
- **D5. Sand filters and viruses. Resolved.** CDC 2010: unknown effectiveness. The 2025 review's 4.5
  log is laboratory data (4.7); under typical household use, 1.7 log from 5 estimates (W15). The
  game: partly.
- **D6. Heat stroke's temperature.** CDC's sheet lists 103 °F (39.4 °C) or higher as a sign;
  MedlinePlus gives above 104 °F (40 °C); NIOSH says it can rise to 106 °F or higher within 10 to 15
  minutes. The game's `heat_stroke` status at a 40 °C core (`data/status_effects.csv`) matches
  MedlinePlus; whether to warn between 39.4 and 40 °C is the body-heat owner's call.
- **D7. Cooling a burn. Resolved** (M2). MedlinePlus at least 5 to 30 minutes, the Red Cross at least
  10 and ideally 20 and never past 40, the NHS 20: the game teaches 20. They differ on a severe burn:
  MedlinePlus says not to put it in cold water; the Red Cross cools every thermal burn and watches
  for hypothermia.
- **D8. Jerky temperatures. Resolved** (F8). 160 °F for meat (NCHFP, USDA) and 165 °F for poultry
  (USDA, through the University of Kentucky). `cook_dried_meat` was corrected in BUG-216.
- **D9. What a person breathes. Resolved** (A1). NASA's editions: 2004 (0.835 kg oxygen, 0.998 kg CO2
  on 11.82 MJ, 70 kg), 2018 (0.816, 1.04), 2022 (0.895, 1.085 on 12.78 MJ, 82 kg, daily exercise).
  The game's air loop scales the 2004 figures by food energy, and per MJ they are within 1% of the
  2022 edition (our arithmetic), so its balance holds; text a player reads quotes the 2022 edition.
  The quest's "close to a kilogram of each" is true of all three.
- **D10. A drink in a heat emergency (new).** CDC's sheet: nothing to drink in heat stroke, sip water
  in heat exhaustion. MedlinePlus: an alert person may sip, and nobody vomiting or unconscious gets
  anything by mouth. The game follows CDC for heat stroke and adds MedlinePlus's rule (H8).
- **D11. When a soaked dressing means a tourniquet (new).** MedlinePlus: add another dressing and keep
  pressing; a tourniquet only if continuous pressure fails on life-threatening bleeding. DHS's Stop
  the Bleed poster: if pressure does not stop it and the dressing soaks through, apply a tourniquet.
  Same order, a different trigger; the full 2024 AHA and Red Cross first aid guideline would settle
  it (3.6).
- **D12. Wild carrot's purple floret (new).** Missouri's poison hemlock page: wild carrot "has" one;
  its wild carrot page: "usually". The game teaches "usually", and never the floret on its own (F15).
- **D13. Distillation and chemicals (new).** Ready.gov: removes "most other chemicals". Nebraska
  Extension and Connecticut's health department: not the volatile ones, which boil over with the
  water (W21). The game: distillation never clears fuel or solvents.

### 3.5 Existing game data the sources do not support (fix with the rung that touches it)

- **`purify_water`** (`data/recipes.csv`) turns `water_bottle_0`, which the item list calls
  "Purified drinking water", into `water_purified_0`: purified water purified again. Its input
  should be untreated water (P5). *(Still open on 2026-10-30: BUG-216 left it for P5.)*
- **`cook_canned_food`** cans potatoes and carrots, both low-acid, "at" `stove_0`. F10: low-acid
  food only in a pressure canner. It needs `pressure_canner_0` and a time from a tested recipe.
  `cook_soup` and `cook_stew` produce `canned_food_0`, which a pot of soup is not. *(BUG-216,
  2026-10-30: `cook_canned_food`'s description now says a pressure canner is needed, the recipe
  still sits at `stove_0` until `pressure_canner_0` exists; `cook_soup` and `cook_stew` now make soup
  and stew.)*
- **`cook_dried_meat`**: the "165 F for wild game" in its text (D8). *(Fixed in BUG-216: it now says
  160 F, poultry 165 F, which F8 supports.)*
- **`water_tester_0`** "Water quality analysis probe": what it detects is not said; real home tests
  differ by what they test for (W18, 3.6).
- **The `cold` storage zone** (`data/food_system.ron` `temperature_zones`) is described as
  "Refrigerator range" and runs from -1 to 8 °C. F5: a refrigerator at or below 4 °C (40 °F). The
  zone is a spoilage-rate band, so its upper edge may be a modelling choice, but the words teach 8 °C
  as a fridge; split the band at 4 °C or change the description. *(BUG-216 changed the description
  to say a real refrigerator holds 4 °C or below; the band is unchanged.)*

### 3.6 Still to find out (no number goes in until it is sourced and dated)

Updated by the refutation pass ([finding](../reference/findings/2026-10-30-quest-chain-facts-review.md#what-is-still-unknown-and-what-would-settle-it)).
Settled and removed from this list: iodine's medical limits (W10), distillation and chemicals (W21,
refuted), hand sanitiser on dirty or greasy hands (C2), the other burn-cooling times (M2), and the
poultry jerky temperature (F8). FSIS's and FoodSafety.gov's own charts were not needed: CDC's page
carries the list (F3).

- Salt curing: USDA FSIS's pages refused automated reading; read them by hand for `food_keep_salt`.
- General drying times and temperatures for fruit and vegetables from NCHFP or USDA (F7).

### 3.7 What the refutation pass changes outside this section

Section 2 and the top of this document were written before the pass; these lines follow from the
corrected facts and are the designer's to make (the pass edited section 3 only):

1. The status line at the top of this document still says every fact needs a refutation pass.
2. `water_store`'s note calls CDC's three-day store "for drinking and sanitation": CDC says drinking,
   cooking and brushing teeth (W26).
3. `water_disinfect` step 3 ("2 drops, wait 30 minutes") holds for clear water; the recipe and the
   how-to need the double dose for cloudy or very cold water (W9).
4. `water_distil` and P5: distillation clears germs, salt and metals, never fuel or solvents; the
   treatment table's cell for distillation against fuel and solvents is "no", not "partly" (W21).
5. `water_filter_ceramic`: its recipe must not clear viruses (1.3 to 1.9 log); how much of the
   bacteria and parasites it clears is a game choice from the review's Table 1, labelled so (W14).
6. `aid_burn` step 2 should name the 20 minutes (M2).
7. `warm_alarm` step 3 counts floors; USFA also asks for one in every bedroom and outside each
   sleeping area (H4).
8. `food_forage` step 3 should teach a player to leave both plants alone rather than to pick wild
   carrot: Missouri's advice for the inexperienced is to treat the whole family as deadly, and a smell
   test means crushing a plant whose sap blisters (F15). A judgement, recorded as one in the finding.
9. Text a player reads that quotes NASA's figures (`water_reclaim`, `air_first`) uses the 2022
   edition (A1, W23).

## 4. The engine and content work list, in build order

### 4.2 The engine pieces

The rows whose pieces are built, as first planned.

| Id | Piece | Where | Rung |
|---|---|---|---|
| **P1** | `after: None / Quest / AnyOf / AllOf` replaces `prerequisite` | `quests/mod.rs`, every `data/quests/*.ron` rewritten in the same commit (no shim) | 0 |
| **P2** | The tracked quest: `QuestTracker.tracked`, Track button, HUD reads it | `quests/mod.rs`, `gui/pages/quests.rs`, `hud.rs` | 0 |
| **E1** | `Drink` objective and the `drink_` event | `objectives.rs`, `food.rs` | 0 |
| **E2** | `Keep` objective, the readings table (`quests/readings.rs`, built as code, not the `data/quests/readings.ron` (never made) first planned), the `vital.*` readings, the game-clock streak | `objectives.rs`, `quests/mod.rs` (query `Vitals` with the tracker) | 0 |
| **E3** | `Learn` objective, `learn_` events from the How-to page and the Library reader | `objectives.rs`, `gui/pages/how_to/`, the Library reader | 0 |
| **P3** | The intake ledger: 24 hourly buckets of water, kcal and vitamin C taken in, saved with the player; the `intake.*` readings | `food.rs` (updated where food and drink are consumed), save | 1 (water), 2 (kcal), 4 (vitamin C) |
| **P10** | `starts` on `QuestDef` and the per-start test | `quests/mod.rs`, `engine/crossing_tests/quests_opening.rs` | 2 |

### 4.3 The rungs

As first planned, for the rungs that have been built in whole or in part.

- **Rung 0, the plumbing.** P1, P2, E1, E2 (vital readings), E3. Rewrite the existing quest files
  to `after`. Tests: the AnyOf join, the tracked HUD line, each kind red then green.
- **Rung 1, Water.** P3 (water), P5 (contents, two methods), the raw sources (cistern raw tap,
  ship condensate drain), the `waterborne_illness` row, recipes `settle_water`, `boil_water`,
  `distil_water_pot`, fix `purify_water`. Quests `water_first`, `water_unsafe` (without the tester
  step), `water_boil`, `water_distil` (pot still only), `water_store` (without the sanitise step).
  How-tos: new `drink_enough_water`, new `distil_water_pot`; give `boil_water_safe` the `sim`
  reality.
- **Rung 2, the body's other meters.** E4, E5, P8, P10, P3 (kcal). Quests `food_first`,
  `food_grow` (and Start Farming's AnyOf), `food_keep` (Learn only, without the Store step),
  `food_keep_dry`, `rest_first`, `clean_first`, `clean_compost`, `aid_first`, `aid_wound`,
  `aid_rehydrate`. How-tos: new `wash_your_hands`, `dry_jerky_safely`; planned
  `stop_heavy_bleeding`, `start_a_compost_pile`. Fix `cook_dried_meat`'s text.
- **Rung 4, the sun, the clay and the crock.** P6, P7, P3 (vitamin C). Items `pet_bottle_clear_0`,
  `uv_purifier_portable_0`, `ceramic_water_filter_0`, `fermenting_crock_0`, `sauerkraut_0` (with
  its food profile), `food_thermometer_0`; blueprints `slow_sand_filter`, `solar_still` (when its
  yield is sourced). Quests `water_sun`, `water_filter_ceramic`, `water_filter_sand`, the solar
  still steps of `water_distil`, `food_keep_ferment`, `food_cook`, `food_balance`. How-tos: new
  `disinfect_water_with_sunlight`, `make_a_clay_pot_filter`, `build_a_sand_filter`,
  `build_a_solar_still`, `make_sauerkraut`, `cook_meat_to_a_safe_temperature`.
- **Rung 5, machines and the sealed home.** Machines `ro_unit`, `water_reclaimer`; the `home.*`
  readings; the CO2 view key. Quests `water_ro`, `water_reclaim`, `air_first`, `air_scrub`,
  `air_plants`, `power_backup` (its placement rule), `aid_burn` (the cooling treatment row),
  `food_keep_can` (items `pressure_canner_0`, `water_bath_canner_0`; fix `cook_canned_food`,
  `cook_soup`, `cook_stew`; recipes `can_fruit_water_bath`, `can_vegetables_pressure`), and the
  capstone `self_reliant`. How-tos: planned `run_a_generator_safely`, `cool_a_burn`,
  `can_fruit_water_bath`, `dispose_of_a_spoiled_jar`; new `pressure_can_vegetables`.

### 4.3a Built 2026-11-20: the plumbing and the chains that need only it

What a new player meets now (`data/quests/survival.ron`, Homestead start only until P10): eight
offered or chained quests beside the opening (a few roots wait in the Avatar page's Quests section under Available), each
with its sourced facts in the data and refuted again before it shipped (2026-11-21: ten
corrections taken, among them the age bands for sleep, the sanitiser's "when soap and water are
not at hand", the doctor-first caution on oral rehydration salts, and EFSA's never-read 2.0 L
dropped from the water range).

Built: P1 (`after`, `quests/after.rs`), P2 (the tracked quest and "Show on
HUD"), P3 (the intake ledger, `intake.rs`, every nutrient the food data carries), E1 Drink, E2
Keep (`quests/readings.rs`: the readings are a code table and their words are en.json keys, not
a data/quests/readings.ron, which the quest loader would have read as a quest file), E3 Learn
(opening counts), and a Keep step's reading on its card. Quests: `water_first` (steps 1, 3 to 6),
`food_first`, `food_keep` (Learn only), `food_grow` (2026-11-21, with Start Farming's join),
`rest_first` (steps 1 and 3), `clean_first` (steps 1 and 3), `aid_first` (step 1), `aid_rehydrate`. Each is
finished in the headless sim runner (`the_survival_chains_finish_in_the_soak`, 70 game days).

Settled 2026-11-21 (the orchestrator's answers to rung 1's questions): Energy reaches the fatigue
line after 17 waking hours, not 16 (R2), so a regular sleeper ends each day tired and above it and
A Night's Sleep no longer tells people to nap (the soak holds the lowest Energy from the first
morning on at 25 or more: 28.7 at 22:40); a quest's item reward that the backpack has no room for
goes to home storage, said on the completion notice. "Plant this tower sowed nothing in the soak"
was a misreading, not a defect of the game or of the soak's act: the press did sow the radish cup
(checked alone, crops 4 to 5, radish in cup 8; and in the 30-day run the radish was harvested on
day 26, after which the run ended with 4 crops again, which read as nothing sown). What stalled was
Grow Your Own's Eat step: one radish plant yields 2.4 to 8.2 g, a small share of the 300 g Radish
item, so its harvest is almost never a whole item. Grow Your Own now eats a lettuce, as section
2.2 designed. The backpack's Plant needing a grow machine within reach is the game's rule
(first-hour audit F11): the soak's person does not walk, so it presses the Garden page's tower Plant.

The rows of its "Left for later rungs" table that changed since:

| Left | Waits for |
|---|---|
| `water_first`'s reward (the empty jerrycan) | `water_store`, which uses it (24 L of a 65 L pack, carried until put away: the soak has no act that puts things away) |
| `food_keep` step 2, `food_cook`'s hand-washing and leftovers steps | E4 (Use), E6 (Store); the rest of `food_cook` was built 2026-11-21 with cooking rung 1 (2.2) |
| `food_keep_dry` | nothing in the engine: its ingredients (apples, bananas, mutton) are not in a homestead's first weeks, so no soak can finish it yet; a start with them, or a later rung |
| `food_keep_salt` | its facts (3.6) and `cook_dried_meat`'s fix |
| `food_keep_ferment`, `food_keep_can`, `food_balance` | P7; the canners; vitamin C per food (the first twelve nutrition rows' vitamins are category estimates, so a vitamin C step would teach the data's guesses) |
| `food_forage` | P9 and its own refutation pass |
| `warm_first`, `warm_fire` (steps 1, 2, 4) | nothing in the engine; a soak act that walks the body to a destination (or a rig), so the outdoor Keep and the campfire can be proven finished |
| `air_*` | the `home.*` readings and the Home > Air view key (rung 5) |
