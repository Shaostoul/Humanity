# Enchantments: a basic magical set, tagged magic or tech (2026-12-08)

The operator, 2026-12-08: "Also, let's do a basic set of magical enchantments that could go on
various items." Earlier the same day: "For things impossible with technology we can use magic.
We're trying to avoid as much not theoretically sound technology for the time being."

`data/enchantments.csv` held 108 rows (FEATURES.md and STATUS.md say 133; the file never did),
written in one pass at v0.90.0 with a comment admitting the last 32 were "filling out the 80+
requirement with themed variants". No code reads it (grep: only docs mention it), and
docs/design/progression-skills-gear.md says not to build enchanting before base gear works, so
this was a data and schema pass only. Files: `data/enchantments.csv`, `schemas/enchantment.toml`.

## What was wrong

- **The file did not match its own schema.** Its header was a comment line, so a loader that skips
  `#` lines had no header at all, and it had 20 columns where the schema defines 22:
  `bonus_resistance_type` and `tags` were missing. Three rows had put a resistance type
  (`fire`, `physical`) where `special_effect` sits.
- **Every reagent but four did not exist.** 45 of the 49 reagent ids are not in data/items.csv
  (list below); only `feather_0`, `leather_0`, `sulfur_0` and `wool_0` were real.
- **Every status effect it named did not exist.** All 32 `special_effect` ids (`buff_lifesteal`,
  `debuff_burning`, ...) are absent from data/status_effects.csv, which names them plainly
  (`burning`, `regeneration`, `lucky`).
- **Magic and technology were mixed with no mark.** A wax coating cost mana and arcane dust; an
  energy barrier sat beside a rubber pad.
- **Names borrowed from other works**, and much of the list copied Minecraft's enchanting table.
- **Duplicates**: three fire wards, two life steals, two poison coatings, four speed boosts, three
  weight cuts, three storage expansions.

## What changed

- **Two new columns**, both defined in the schema: `flavor` (`magic` or `tech`, the idea of
  data/abilities.csv's flavor column) and `touches_real` (which real-world numbers the effect would
  change). The two missing schema columns were added and the header is a real row, in the schema's
  field order. 24 columns.
- **Rules a loader or lint can hold** (written into the schema): a magic row uses the `enchanting`
  school, which is not a real skill (respawn-and-revival.md 4.5: "A lint refuses a fantasy row
  gated on one of the 20 real skills"); a tech row names a real skill from data/skills/skills.csv,
  costs no mana and spends no mana dust. Curses and flaws have no skill gate.
- **Rows**: 108 became 92. 37 kept their id, 49 were renamed (id and name together, CLAUDE.md's
  naming rule), 22 were removed, 6 were added. Every kept row changed (the new columns at least).
- **Reagents** now name only items that exist in data/items.csv. Magic rows spend `mana_dust_0`
  (an existing creature drop) plus one or two themed items that also exist (`fire_gland_0`,
  `produce_frost_blossom_0`, `lightning_shard_0`, `spirit_light_0`, `void_membrane_0`, ...). Tech
  rows spend real materials (`beeswax_0`, `steel_plate_0`, `rubber_sheet_0`, `coal_0`,
  `circuit_board_0`) or nothing (a sharpening uses a whetstone, it does not eat one).
- **Status effects** now use data/status_effects.csv's ids where one fits (20 rows); the other 10 ids
  (on 11 rows) were added to that file the same day (below).
- **`applicable_to`** now uses items.csv's own categories and `category/subcategory` pairs
  (`weapon/blade`, `weapon/ranged`, `weapon/defense` for shields, `tool/kitchen`,
  `decoration/jewelry`, `clothing/footwear`), plus `armor` (a worn item whose equipment.csv row
  gives armor: items.csv has no armor category) and `any`.
- **Small honesty fixes to numbers**: a flat damage bonus is counted once (in `bonus_damage`; four
  rows carried it as `damage:N:add`, three of them on top of the same `bonus_damage`); a tech row stopped promising what the technology cannot
  (a turbocharger 1.5 to 1.2 top speed, an engine tune-up 1.5 a level twice to 1.1 once); a
  sharpening, a heat treatment, spikes and a calibration no longer stack.
- **The basic set** (below) was given basic-friendly rarity and levels: `homing` rare level 14 to
  uncommon level 4, `deflection` rare 10 to uncommon 5, `lucky` rare 6 to uncommon 3,
  `night_vision` level 6 to 4, `swift_stride` level 5 to 4.

## Borrowed names and their replacements

The test: a coined word, a proper noun, or a name that is a known work's signature term (or copies
a known work's list of them) is replaced. A plain descriptive phrase ("Fire Ward", "Night
Vision") is not a borrowing even when some game also uses it. No mithril, adamantium, orichalcum,
eezo or similar was present (a search for those and two dozen other well-known invented materials,
netherite, beskar, dilithium, redstone and the like, found none).

| Found | From | Replacement |
|---|---|---|
| `glowstone_dust` (reagent) | Minecraft's Glowstone | `luminous_gel_0` |
| `vibranium_alloy`, "like vibranium plating" | Marvel | row is now Impact Gel (tech: a shear-thickening lining), `crystal_quartz_0` + `silk_cloth_0` |
| `adamantine_shard` | D&D's adamantine, close to Marvel's adamantium | `steel_ingot_0` (Armor Piercing is now tech) |
| `arcane_dust` (100 uses) | World of Warcraft enchanting material | `mana_dust_0` |
| `void_crystal` | World of Warcraft enchanting material | `void_membrane_0` |
| `prism_shard` | World of Warcraft's Prismatic Shard | `crystal_shard_0` |
| `heavy_stone` | World of Warcraft mining material | `produce_gravity_bloom_0`, `iron_ingot_0` |
| `fire_salt` | Skyrim's Fire Salts | `fire_gland_0` |
| `soul_gem`, row Soul Trap ("filling empty soul gems") | The Elder Scrolls | `spirit_essence_0`; Soul Trap removed |
| Void Storage | World of Warcraft feature | removed (folded into Expansion) |
| Soulbound | World of Warcraft binding term | Owner-Bound (`owner_bound`) |
| Sharpness, Efficiency, Fortune, Unbreaking, Mending, Silk Touch, Thorns, Knockback, Multishot, Bane of ..., Wither, Aquatic (Aqua Affinity's effect) | Minecraft's enchantments and effects, names and mechanics | Honed Edge (tech), Quick Work, Bountiful, folded into Hardened, removed, removed, Spiked (tech), folded into Heavy Blow, Threefold Shot, removed, Wasting, Unhindered |
| Vorpal | Lewis Carroll's coinage, D&D's vorpal sword | Fated Strike |
| Disintegrate, Chain Lightning, Holy Smite, Seeking | D&D spell and weapon-property names | Unmaking, Forked Lightning, Spirit-Quelling, Homing |
| Turbo Boost | Knight Rider (KITT) | Turbocharged (tech) |
| `phoenix_feather` | the Harry Potter wand core sense; weak, avoided anyway | `rebirth_ember_0` |
| `charged_quartz` | Applied Energistics' Charged Certus Quartz; weak, avoided anyway | `lightning_shard_0`, `storm_core_0` |

Renamed for plain words or to say what the row does (not borrowings): Auto-Repair to
Self-Restoring, Thermal Insulation to Insulated Lining, Shock Absorbing to Shock Padding, Fire /
Ice / Lightning / Poison / Shadow Imbue to Flame- / Frost- / Storm- / Venom- / Shadow-Wrapped,
Lifesteal to Life-Drinking, Bottomless Magazine to Never-Empty, Rapid Fire to Swift, Phase Shift
to Wavering, Second Wind to Spared, Precision to Calibrated, Reach Extend to Long Reach,
Multi-Tool to Many Forms, Magnetism to Gathering Pull (it pulls anything, not iron), Fuel
Efficiency to Engine Tuning, Stealth Drive to Muffled Drive, Shield Generator to Warding Shell,
Charisma Aura to Winning Presence, Speed Boost to Swift Stride, Breathing to Endless Breath,
Glamour to Shifting Look, Security to Owner's Seal, Sorting to Self-Sorting, Paranoia to False
Alarms (a curse should not borrow a medical word), Magnetic Curse to Beckoning, Berserker to
Reckless, Spelleater to Spell-Drinking, Recall to Faithful, Impact to Heavy Blow, Ice Ward to Frost
Ward, Antimagic to Spell-Hush.

## The 45 reagent ids that did not exist

`adamantine_shard air_crystal antitoxin_herb arcane_dust beast_fang blasting_powder blood_ruby
cat_eye_gem catalyst_0 chameleon_scale charged_quartz clockwork_gear cotton_0 diamond elastic_fiber
eternal_crystal fire_salt frost_crystal glowstone_dust gold_thread hawk_eye_gem heavy_stone
holy_water iron_ingot life_moss lodestone_chip lucky_clover mercury_vial mirror_shard null_stone
phoenix_feather prism_shard rubber_0 shadow_essence shadow_silk soul_gem spider_silk thorn_vine
titanium_plate venom_sac vibranium_alloy void_crystal wax_0 water_pearl weather_stone`

Each was mapped to an item that exists (several were near-misses: `iron_ingot` is `iron_ingot_0`,
`diamond` is `diamond_raw_0`, `venom_sac` is `venom_sac_0`, `wax_0` is `beeswax_0`, `rubber_0` is
`rubber_sheet_0`, `cotton_0` is `cloth_bolt_0` or `fiber_cotton_0`). **No reagent needs adding to
items.csv.** The magic reagents are creature drops (`mana_dust_0` and the themed ones) and alien
plants; whether those exist in a world with magic off is part of the operator's magic question.

## Status effects the file named that data/status_effects.csv did not have (added the same day)

`stealth` (camouflage, muffled_drive), `life_drain`, `wasting`, `spared`, `wavering`,
`spell_drinking`, `spell_hush`, `winning_presence`, `false_alarms`, `beckoning`. The same day's data
pass added all ten to data/status_effects.csv. A row there is pure data: the loader
(`crates/humanity-systems/src/status_effects.rs`) reads every column into a struct by header name and
needs no handler per id, and an effect does something only where code asks for it (the movement fold
reads `speed`, the treatment rules read the `bleeding`, `bacterial` and `toxin` tags). The ten rows
use neither, so they load and sit unused until the enchanting loader applies them: nine carry no
modifier (`none:0:none`), and Wasting carries `max_hp:-10:add` per stack, a stat no code folds yet.
None changes speed, which the relay's on-foot speed check would otherwise have to allow for. The 32 old
ids were otherwise mapped: `burning`, `slow`, `stunned`, `poisoned`,
`weakness`, `berserk`, `regeneration`, `vulnerable`, `bleeding`, `feather_fall`, `night_vision`,
`water_breathing`, `rested`, `lucky`, `cursed`, `hungry`.

## Flavor

70 magic, 22 tech. Tech: `waterproof` (wax), `shock_padding` (rubber), `camouflage` (a painted
pattern), `honed_edge` (sharpening), `armor_piercing` (a hardened tapered point), `fortification`
(riveted plates), `hardened` (heat treatment), `spiked`, `impact_gel` (shear-thickening lining),
`calibrated`, `insulated_lining`, `comfort`, `pockets`, `turbocharged`, `engine_tuning`,
`muffled_drive`, `reinforced_hull`, `auto_pilot`, `insulated_wiring`, and three flaws that are
physically possible (`fragile`, a hidden crack; `noisy`, loose parts; `decay`, rust or rot).
Everything else is magic, including the energy barrier (Warding Shell): by the operator's
2026-12-08 words, what physics does not allow is magic.

## Kept away from real numbers (touches_real)

| Mark | Rows |
|---|---|
| cooking | quick_work (kitchen tools are tools), calibrated, never_scorch, self_cleaning, keep_warm |
| food_keeping | preservation, keep_warm |
| crops | bountiful |
| nutrition | hungry |
| healing | life_drinking, regeneration |
| revival | spared (survives a killing blow), owner_bound (keeps the item after death) |
| body | weather_ward, spring_step (falls), shock_padding, comfort, insulated_lining |
| water | self_cleaning |
| air | endless_breath |
| power | luminous (light), keep_warm (heat), gravity_drive (motion) |

20 rows carry a mark. A marked row's numbers are game numbers and never feed the Library, the Real
Skills curriculum, the farming numbers or the Home page's self-sufficiency score (section 4.4).
Deliberately NOT added: a spoon that "detects poison" (silver does not; it would teach a myth).

## The basic set (tag `basic`): 23 rows, all magic, common or uncommon, level 5 or below

Rarity alone could not mark it (common and uncommon also hold the tech rows, the curses and
non-basic magic), so `tags` carries `basic`.

| Item kind | Basic enchantments |
|---|---|
| Melee weapons (blade, blunt, polearm) | Lasting Edge (blades and polearms), Flame-Wrapped, Frost-Wrapped, Storm-Wrapped |
| Ranged weapons (ranged, firearm) | Homing, Far-Flying, Flame-Wrapped, Frost-Wrapped, Storm-Wrapped |
| Armor | Warding, Fire Ward, Frost Ward, Deflection |
| Shields (weapon/defense) | Warding, Fire Ward, Frost Ward, Deflection |
| Tools | Quick Work, Long Reach, Gathering Pull |
| Kitchen utensils (tool/kitchen) | Never-Scorch, Self-Cleaning, Keep-Warm, Lasting Edge (knives) |
| Clothing | Weather Ward, Warding, Fire Ward, Frost Ward; footwear: Swift Stride, Spring Step; headwear and eyewear: Night Vision |
| Jewelry (decoration/jewelry) | Warding, Night Vision, Fire Ward, Frost Ward, Lucky |
| Any item | Luminous, Featherweight, Lucky |

New rows written for it: Lasting Edge, Far-Flying, Warding, Never-Scorch, Self-Cleaning, Keep-Warm.

## The 22 rows removed

Duplicates: `lightweight_armor` and `weightless` (Featherweight), `knockback` (Heavy Blow),
`swift_hands` (Swift), `vampiric` (Life-Drinking), `venomweave` (Venom-Wrapped), `blaze_ward`,
`frost_shield`, `storm_cloak` (the wards), `elemental_ward` (the four wards; one resistance column
cannot hold "all elements"), `cargo_expand` and `void_storage` (Expansion, which now also goes on
vehicles), `deepfreeze` (Preservation), `nitro` (Turbocharged; nitrous lasts seconds, not an
hour). Minecraft mechanics: `mending`, `unbreaking`, `silk_touch`. Not an enchantment: `power_drill`
(a power tool is an item) and `auto_harvest` (Gathering Pull covers pickup). Creature-type banes
the schema cannot express (no target-type column; there are no undead or beast creature types in
data/creatures.csv): `bane_of_undead` (folded into Spirit-Quelling), `bane_of_beasts`. Elder
Scrolls copy: `soul_trap`.

## The check

A scratch node check (not committed) reads the schema's own field list and enumerations and checks
the file: column count against the header, header against the schema's field order, unique
snake_case ids, integers and floats parse and are in range, every enumerated value allowed, every
`applicable_to` entry an items.csv category or pair, every reagent in items.csv with a positive
quantity, every conflict naming a row, the magic and tech rules, the basic-set rules, descriptions
under 120 characters with no comma, no dash, ASCII only. Result: 92 rows, 24 columns, no errors, 11
warnings (the 10 status effect ids above, `stealth` twice). Made to fail first: a copy with seven
planted faults (a bad flavor, a tech row with mana and the enchanting skill, a missing reagent, an
unknown subcategory, a duplicate id, a comma in a description, an extra column) failed with 29
errors naming all seven.

## For the operator to decide

1. **Magic itself** (respawn-and-revival.md section 4, M1 to M4): untouched. `flavor` filters
   whichever answer he gives; `touches_real` holds section 4.4 either way.
2. **One word for the flavor.** data/abilities.csv says `fantasy`, this file says `magic` (as
   asked). When BUG-233's filter is built, one word should serve both.
3. **Energy barriers.** Warding Shell is magic by his 2026-12-08 words, but abilities.csv's Energy
   Shield and status_effects.csv's `shield` ("Energy Shield") are tech, and respawn-and-revival.md
   4.5 calls Energy Shield "the fleet's own fiction". Which does he want?
4. **Winning Presence** makes people in the world friendlier and kinder in trade: magic acting on
   people's minds. Keep it, or remove it.
5. **Owner-Bound and Spared** change what death costs (section 5 of the same document); both are
   marked `revival`.

## Noticed outside this file (not changed)

- data/items.csv and data/creatures.csv carried names from other works: `mimic_tooth_0` (D&D's
  mimic), `balor_flame_0` and the creatures `balor` and `pit_fiend` (D&D's demons and devils),
  `soul_shard_0` (World of Warcraft's warlock reagent). Renamed the same day, ids, names and loot
  entries together: the creature `mimic` became `treasure_lurker` (Treasure Lurker) and its tooth
  `treasure_lurker_tooth_0`; `balor` became `demon_lord` (Demon Lord) and its flame
  `demon_lord_flame_0`; `pit_fiend` became `greater_demon` (Greater Demon, the words its own
  description already used); `soul_shard_0` became `spirit_crystal_0` (Spirit Crystal), in the loot
  of the eight creatures that drop it.
- `scripts/check-schema-paths.js` (in `just preflight`) fails on main with 105 "unresolved" paths:
  it still lists `crates/` as a prefix that "has not existed since the unified-binary merge", and
  resolves `src/...` only from the repo root, so every `crates/<crate>/src/...` path in schemas/
  is flagged. This pass did not change the enchantment schema's count (5 before, 5 after).
