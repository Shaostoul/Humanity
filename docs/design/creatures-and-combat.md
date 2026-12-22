# Creatures and combat: damage, hits, death, loot and creature behaviour as built

<!-- planned files: data/combat/strikes.csv -->

**Status (2026-12-11):** built and registered, but little of it is reachable in ordinary play.
`CombatSystem` (damage, armour, death, loot, corpse decay) since v0.760 and `AISystem` (predators
hunt the player and bite) since v0.761, both 2026-07-07; herds flee and kills train hunting since
v0.762; the F-key melee swing since v0.765 (2026-07-07); the Dev page's creature spawn since v0.777
(2026-07-08); a bite leaves wounds since 2026-10-12; Hostile wildlife as a level and Death Off since
2026-11-11; strikes train the weapon's skill since 2026-11-14. **Not reachable today:** no hostile
creature spawns with the shipped data (wolves were taken out of the wild spawns in v0.1025.1,
2026-07-28), so a fight happens only with a creature placed from the Dev page or a farm or forage
creature the player attacks. **Dormant code:** the `aggressive` and `guard` behaviours (they target
by faction and nothing has a faction), the `herd` behaviour (no data maps to it), and the combat
system's own effect list. **Planned:** PvP arenas first, then PvE against non-humans (the operator,
2026-11-14), strikes and hit locations from data ([loadouts.md](loadouts.md) section 7).

**Code:** `crates/humanity-systems/src/combat/mod.rs` (`CombatSystem`, `player_swing`), `combat/damage.rs`
(`DamageEvent`, `DamageType`), `combat/effects.rs`, `crates/humanity-systems/src/ai/mod.rs` (`AISystem`),
`crates/humanity-systems/src/livestock.rs` (`CreatureRegistry`, `behavior_type_for`, `spawn_creature_at`),
`crates/humanity-systems/src/abilities.rs` (offensive casts), `src/engine/world_sim.rs` (`spawn_wilds`),
`src/engine/frame_settles.rs` (the swing, loot and armour bridges), `src/engine/frame_look_env.rs`
(targeting). **Data:** `data/creatures.csv` (schema `schemas/creature.toml`), `data/entities/wild_spawns.ron`,
`data/equipment.csv`, `data/abilities.csv`, `data/medical/wounds.ron`, `data/keybinds.toml`,
`data/gameplay/levels.json` (`hostile_wildlife`). **Related:** [body-and-health.md](body-and-health.md),
[farm-animals.md](farm-animals.md), [progression-skills-gear.md](progression-skills-gear.md),
[loadouts.md](loadouts.md), [activities.md](activities.md), [skills.md](skills.md),
[respawn-and-revival.md](respawn-and-revival.md), [death-and-your-pack.md](death-and-your-pack.md),
[turret-defense-minigame.md](../game/turret-defense-minigame.md).

## 1. What it is for

One damage pipeline for everything that hurts anything: a player's swing, an offensive ability, a
predator's bite. Hits are events on one channel; one system applies armour, takes health, decides
death, rolls loot and clears corpses. Creatures are rows of data with a small behaviour state
machine. The operator's direction is that the game eventually supports every form of combat, with
PvP arenas first as the proving ground for gear (section 7).

## 2. How it works

### 2.1 The damage pipeline

A hit is `(entity bits, DamageEvent)` pushed onto the `damage_events` DataStore channel
(registered in `src/engine/sim_boot.rs`, beside `CombatSystem` at line 431). `DamageEvent` carries
`damage_type` (one of `Kinetic`, `Thermal`, `Energy`, `Chemical`, `Radiation`), `amount`,
`source_name` (for the death line) and `source_is_player` (gates loot). Three things push hits:

| Source | Where | Damage |
|---|---|---|
| The player's swing (F) | `combat::player_swing`, called from `src/engine/frame_settles.rs` | the held item's `damage` in `data/equipment.csv` (kinetic), or bare hands 3 |
| An offensive ability (keys 1 to 9) | `abilities.rs`, `AbilitySystem::cast` | the row's `damage_base`; `damage_type` fire and ice become thermal, lightning, psychic, holy and shadow energy, poison chemical, the rest kinetic |
| A creature's bite | `ai/mod.rs`, the `attacking` state | 15% of the creature's max health, at most 25, every 1.5 s, always kinetic |

`CombatSystem::tick` (`combat/mod.rs`) then, for each hit on a living entity:

1. **Armour.** `resistance` is the target's `Armor` component entry for the damage type, clamped 0 to
   1; the hit is `amount * (1 - resistance)`. The player's `Armor` is rebuilt every frame from the
   worn gear's `armor_kinetic` ... `armor_radiation` columns, summed per type and capped at 0.85
   (`EquipmentRegistry::armor_from_worn`, `frame_settles.rs`). Creatures carry no `Armor`.
2. **A wound for a bite.** A non-player, kinetic hit above 0 on a body with `StatusEffects` (the
   player) pushes `Injury::Bite`, which the food system turns into Bleeding and a Bite Wound
   ([body-and-health.md](body-and-health.md) section 2.5).
3. **Health.** `health.current -= mitigated`, held at the Death level's floor for the player (1 point
   when Death is Off, else 0).
4. **Death** at 0 health: `Dead` is inserted. A player's carries the cause ("killed by a Wolf") and
   the cause goes to the `player_death` slot for the death screen; a player drops no loot here (the
   Realistic death pack is [death-and-your-pack.md](death-and-your-pack.md)'s). A creature killed by the
   player trains `hunting` when it is a wild animal (`type` animal, `hostility` passive or neutral,
   not one of the home's herd), then its `LootTable` rolls: each entry drops by its chance, a count
   between min and max. The drops go onto `loot_drops` **only when the player landed the killing
   blow**; `frame_settles.rs` puts them in the pack by volume and notes what did not fit.
5. **Corpses.** Every `Dead` ages by the tick's `dt`; a dead creature (an entity with `Creature`) is
   despawned after 20 s (`CREATURE_DECAY_S`) and lies on its side until then. A dead player is never
   despawned; respawn removes the marker.

### 2.2 Hit detection

There is no ray, projectile or body collision. A hit is decided by distance and facing:

- **The player's target** (`frame_look_env.rs`): the nearest living `Creature` 0.3 to 4 m from the
  camera whose direction is within the look cone (dot product with the view of at least 0.8). The
  same target serves the E collect, the swing and abilities.
- **The swing** lands if that target is within the weapon's `range_m` (at least 1.5 m) plus 0.5 m;
  it can swing every 0.8 s. **An ability** lands within its `range_m` plus 2 m.
- **A bite** lands when the creature is within 5 m (`ATTACK_RANGE`) of its target, with no facing or
  line-of-sight test.

### 2.3 Creatures

A creature is a row of `data/creatures.csv` (101 rows: animals, aliens, monsters, demons, robots,
spirits, and 9 rooted forage plants and resource nodes that use the same pipeline). The columns the
game reads: `health_base` (its `Health`), `weight_kg` (body size), `movement_speed` (the farm amble
only), `loot_table`, `ai_behavior`, `renewable_product`, and `type` and `hostility` (for hunting
practice). `behavior_type_for` maps `ai_behavior` to the state machine:

| `ai_behavior` (rows) | Behaviour | Gets `AIBehavior`? |
|---|---|---|
| `hunt` (10: wolf, lion, polar bear, ...) | `predator` | yes |
| `ambush`, `swarm` (17) | `aggressive` | yes |
| `guard`, `patrol` (20) | `guard` | yes |
| `stationary` (9: berry bush, ore outcrop, ...) | `stationary` (idles) | yes |
| `wander`, `flee`, `follow` (45) | `passive` | no: moved by the farm amble ([farm-animals.md](farm-animals.md)) |

**Where creatures come from:**

- **Wild spawns** (`spawn_wilds` in `src/engine/world_sim.rs`, at world entry) from
  `data/entities/wild_spawns.ron`: each row scatters `count` of a species within `radius` of `pos`.
  A predator or aggressive row spawns only when Hostile wildlife is above Off, as
  `ceil(count * share)` and at least one. The shipped file holds only forage plants and resource
  nodes; its wolf row is commented out (v0.1025.1: a hunting pack walked into the ship interior and
  killed a player at spawn).
- **The homestead herd** (passive; [farm-animals.md](farm-animals.md)).
- **The Cheats page** (`livestock::spawn_creature_at`, v0.777, moved from the Dev page 2026-12-11): any species in front of the player,
  with the full set of components, regardless of Hostile wildlife. Its creature editor
  (`src/engine/frame_bridges_npc.rs`) sets health, tint and size, and a Hostile toggle that sets the
  behaviour to `predator` (on) or `passive` (off).

### 2.4 Behaviour (AISystem)

`AISystem::tick` (`ai/mod.rs`, registered at `sim_boot.rs:435`) snapshots every entity with
`Transform` and `Health`, decides a state, a target and a velocity for each living entity with
`AIBehavior`, then moves it (`position += velocity * dt`, facing its travel) and lands bites. States
are strings on `AIBehavior::state`: `idle`, `wandering`, `fleeing`, `patrolling`, `hunting`,
`attacking`, `resting`.

| Behaviour | What it does |
|---|---|
| `passive` | wanders; flees at 6 m/s when below 30% health and a predator or aggressive creature is within 30 m |
| `predator` | the nearest prey within 30 m (the player, or a creature whose behaviour is `passive` or `herd`): chases at 5.2 m/s, attacks within 5 m, rests 5 s once its prey is dead |
| `aggressive` | attacks the nearest creature of another faction within 30 m, else wanders |
| `herd` | flees aggressive and predator creatures within 30 m, keeps within 15 m of the herd's centre |
| `guard` | attacks another faction within 30 m, else stands |
| anything else (`stationary`) | idle |

Wandering picks a point 2 to 10 m away for 3 to 8 s and walks to it at 1.6 m/s, drawn from the run's
seed when it set one (`sim_seed::CREATURES`, BUG-333). Farm animals with no `AIBehavior` run from a
predator or aggressive creature within 12 m through the `LivestockSystem`.

### 2.5 Status effects in a fight

The body's status effects are the shared `StatusEffects` component and `data/status_effects.csv`
([body-and-health.md](body-and-health.md)): a bite's Bleeding and Bite Wound arrive that way, and
`speed` modifiers (a broken leg, being Thirsty) slow the player. `CombatSystem` also keeps its own
per-entity list (`active_effects`, `combat::effects::StatusEffect`, `apply_effect`), which ticks down
but which nothing fills.

### 2.6 What the player sees

- Creatures as box figures (body, head, four legs) sized by weight and tinted by their spawn row.
- Facing a creature with no yield: "Wolf - 1-9 casts, F swings" (`animal_care::walk_up_lines`).
- The swing's status line ("Bare hands hits Wolf for 3", "Out of reach - step closer"), shown where
  ability results are (`ability_status`); loot as "+2 Raw Meat" with a note when the pack was full.
- Bites as wounds on the HUD and notices ("You are bitten. You are bleeding."), and the death screen
  with its cause.
- Settings > Gameplay > Hostile wildlife; the Dev page's spawn tool and creature editor.

## 3. Data and modding

`creatures.csv`, `wild_spawns.ron`, `equipment.csv` and `abilities.csv` all load through
`engine/registries.rs` (disk first, the built-in copy as fallback, BUG-163), read at startup and once more the first time the 3D world opens in a run (`world_loaded` is never set back, so leaving and pressing Play again re-reads nothing): an edit made before
the world first opens is used when it opens, and otherwise needs a restart.

- **`data/creatures.csv`** (header at line 53): see 2.3. `loot_table` is
  `item:chance:min:max|...`, chance written as a percentage in the file (`raw_poultry:100:1:2`) and
  resolved against `items.csv` by exact id, then `{id}_0`. `health_base` sets how many hits it takes.
- **`data/entities/wild_spawns.ron`**: `creature`, `count`, `pos` (x, z), `radius`, `tint`. Rows are
  appended, never inserted: a row's index turns its scatter, so an insert moves every row below it
  (the file's own warning).
- **`data/equipment.csv`**: `armor_kinetic` ... `armor_radiation` (0 to 1, summed and capped at 0.85),
  `damage`, `damage_type` (read but the swing is always kinetic), `range_m`, `skill` (which skill a
  landed strike trains; empty is `unarmed`), `grip`. A held item with `damage` 0 is not a weapon.
- **`data/abilities.csv`**: an offensive row has `damage_base` above 0 and no healing or `builds`.
- **`data/keybinds.toml`**: `attack_swing = ["F"]`.
- **Hardcoded today** (`ai/mod.rs`, `combat/mod.rs`, `frame_settles.rs`): detect and attack ranges,
  speeds, bite damage and cooldown, corpse decay, bare hands' 3 damage and 1.5 m, the 0.8 s swing.
  [loadouts.md](loadouts.md) rung 8 moves the strike numbers to data.

**Safe to change:** any creature's numbers, loot or behaviour column; a new creature is a CSV row; a
new den is a `wild_spawns.ron` row (a predator row stays dormant at the default Off). **Needs code:**
a new behaviour, a new damage type, ranged weapons, anything aimed.

### Levels (Settings > Gameplay > Hostile wildlife, `hostile_wildlife`)

| Level | `value` | What it does |
|---|---|---|
| **Off** (default) | 0 | no predator or aggressive wild spawns; switching to Off despawns them at once (`frame_save_editor.rs`) |
| Few | 0.34 | about a third of each pack, never fewer than one |
| Normal | 1 | every pack as `wild_spawns.ron` holds it |

Turning it up takes effect when the wild creatures are next spawned: when the world first opens in a run (`world_load.rs`, `world_sim::build`) or when the home changes under the running world, a save switch or a plot of another kind (`refresh_home_content`). With the shipped data all three levels spawn the
same creatures, because no hostile row is active. Death (Off, Simplified, Realistic) also governs
combat: see [body-and-health.md](body-and-health.md) section 3.

## 4. Interfaces

- **DataStore channels:** `damage_events` (`Vec<(u64, DamageEvent)>`, in), `loot_drops`
  (`Vec<(String, u32)>`, out), `player_death` (the cause), `death_mode`, `creature_registry`,
  `wild_spawn_list`, `equipment_registry`, `item_registry`, `ability_request`, `ability_status`.
- **Components:** `Health`, `Armor`, `Dead`, `LootTable`, `Creature`, `AIBehavior`, `Velocity`,
  `Transform`, `Name`, `Controllable` (the player), `StatusEffects` (a body that can be wounded),
  `HerdSlot` (excludes the herd from hunting practice). `Faction` exists and nothing inserts it.
- **Functions:** `combat::player_swing`, `wounds::injure`, `livestock::spawn_creature_at`,
  `behavior_type_for`, `skills::practice_with(data, "landed_strike", skill, None)`,
  `skills::practice(data, "hunt_kill", None)`.
- **Order:** `AbilitySystem`, then `CombatSystem`, then `AISystem` (`sim_boot.rs:417-435`), so a bite
  pushed this frame is resolved next frame.
- **Network:** neither the relay nor the network protocol carries creatures or hits (no match in
  `src/net/`, `src/relay/` or `crates/humanity-protocol/`): combat runs only in each player's local
  simulation, and the headless sim runner, which shares `sim_boot`.

## 5. Rules that must stay true

- **One damage pipeline.** Every hit goes through `damage_events` and `CombatSystem`; the only other
  writers of a creature's health are the Dev page's creature editor and the deferred fire system.
- **Loot is the killer's.** Drops reach the pack only from the player's killing blow.
  `combat/mod.rs` test `player_combat_death_records_cause_and_wolf_kills_grant_no_loot`.
- **Armour mitigates, corpses decay.** `armor_mitigates_and_corpses_decay`; the cap,
  `economy/mod.rs::armor_from_worn_sums_and_caps`.
- **A channel hit kills and drops loot.** `channel_hit_kills_and_drops_loot`.
- **The swing refuses what is out of reach.** `player_swing_hits_in_range_and_refuses_otherwise`.
- **Predators hunt the player and bite.** `ai/mod.rs::predator_hunts_the_player_and_bites`.
- **Farm animals flee living predators.** `livestock.rs::livestock_flee_living_predators`.
- **Hostile wildlife Off, Few, Normal** spawn none, a share, all. `src/engine/world_load_tests.rs::hostile_wildlife_off_few_and_normal`
  (it plants its own wolf row, since the shipped file has none).
- **Death Off holds the player at 1 health** against a blow. `wounds_tests.rs::death_off_means_the_player_cannot_die`.
- **Every loot item is real.** `livestock.rs::every_loot_drop_resolves_to_a_real_item`.
- **Registered, not deferred.** `tests/engine_wiring_lint.rs` checks each `impl System` is either
  registered in `sim_boot.rs` or listed in `DEFERRED_SYSTEMS`; `CombatSystem` and `AISystem` left that
  list in v0.760 and v0.761.

## 6. Limits and known gaps

- **No hostile creature in normal play** (section 3). The wolves return "once hostile AI respects
  interior/zone boundaries" (`wild_spawns.ron`); that work is not started.
- **No pathfinding, no collision.** Creatures walk straight through walls and keep their spawn height;
  that is how the wolves reached the ship interior. Crowd walking for people lives elsewhere
  (`humanity_ship::crowd_nav`); the behaviour-tree and flow-field stubs were removed in the
  2026-11-29 [kiss-pass.md](kiss-pass.md).
- **`aggressive` and `guard` never attack**: both target `nearest_different_faction`, and no creature
  or player has a `Faction` (the dev editor's comments say so). Only `predator` fights. **`herd` is
  unreachable from data.** **Predators ignore farm animals**, which have no `AIBehavior`.
- **The AI's speeds are constants** (1.6, 5.2, 6 m/s), not the species' `movement_speed`.
- **Hits are by distance and facing only**: no aim, no line of sight, no hit location, no block or
  dodge, one whole-body armour value per damage type, and every swing is kinetic whatever the weapon's
  `damage_type`.
- **Creature effects are unused**: `CombatSystem::active_effects` and `apply_effect` have no caller.
  The doc comments of `combat/damage.rs` and `combat/effects.rs` name `data/damage_types.csv` (never made) and
  `data/effects.csv` (never made), which do not exist.
- **The creature schema does not match the data.** `schemas/creature.toml` describes `strength`,
  `agility`, `faction_id`, `model_id`, `abilities`, `rideable` and more that `creatures.csv` lacks, and
  omits `renewable_product`, which it has. Of the CSV, `stamina_base`, `mana_base`, `size_category`,
  `movement_types`, `diet`, `habitat_biomes`, `domesticable` and `spawn_weight` are parsed and unused.
- **No butchering, no ranged weapons, no PvP, no arena.** The `combat` activity row says "No arena,
  sport bout or PvP mode exists yet" ([activities.md](activities.md)).
- **BUG-233 (open):** fourteen fantasy spells are castable by every player in every world with nothing
  saying they are magic; the fix waits on the operator's answer on magic
  ([respawn-and-revival.md](respawn-and-revival.md) section 4).
- **Burns and the fire system** are deferred ([body-and-health.md](body-and-health.md) section 6).
- **Box figures** with no animation or sound.

## 7. What is next

Written plans, summarised:

- **The operator's direction (2026-11-14, [activities.md](activities.md) section 6):** "Eventually we
  want to support all forms of combat. We want to have PvP arenas. We want to have strictly PvE content
  that is humans vs nonhumans to symbolize a united humanity." PvP comes first because it "allows us
  to get better at combat and helps us balance/test gear before we have PvE properly working." Point
  defense covers debris and invasions, with human raiders only as drills.
- **The Arena is a simulation (the operator, 2026-12-22):** "We'd treat any arena combat as simulation, not
  "real-world" combat. Like a holodeck or VR sim so it can appear a gorey/destructive as it would normally
  but, "not real" to the fleet." So every weapon, walker and craft can be used in it, and nothing in a match
  reaches the ship, its air or a real body. The rules that follow from it, and what a loss costs (nothing,
  recommended), are in [ship-life-support.md](ship-life-support.md) 13.7.
- **[ROADMAP.md](../ROADMAP.md) (future items):** an armory with a firing range and an arena (zone
  types added 2026-06-30, interiors not populated), gated behind the peaceful survival, construction
  and economy loop; a non-LLM tactical combat AI trained by self-play, no design work started.
- **[loadouts.md](loadouts.md) section 7 and its rungs:** strikes as data (`data/combat/strikes.csv`),
  energy into damage through a calibration file, mechanisms (blunt, cut, pierce, ballistic) read by
  Realistic mode, striking surfaces (a spiked shin), hit locations and per-region coverage with wounds
  that carry a region (rung 7), strikes from the body (rung 8), exosuits (rung 10). Forgiving keeps
  today's whole-body rule.
- **[progression-skills-gear.md](progression-skills-gear.md) (2026-07-07):** skills gate and scale,
  gear extends, abilities activate, all through one `stat:value:op` grammar; its rungs 4 (armour on
  equip) and 9 (weapon damage columns read once `CombatSystem` registers) are both built. Its
  "Current state" list predates the combat arc and is stale.
- **[respawn-and-revival.md](respawn-and-revival.md):** recommends spells as an Arena sport rather
  than in the fleet's world; designed, not built.
- **Invasions:** [alien-invasions.md](alien-invasions.md) (direction decided 2026-12-22): species drawn from
  parts in data, an attack from warning to clean-up, and rungs that start from this page's gaps.
- **Point defense:** [turret-defense-minigame.md](../game/turret-defense-minigame.md), an idea, unbuilt.
- **Sensing** for creatures and players: [detection-sensing.md](detection-sensing.md), a design, unbuilt.

Suggestions (this writer's): remove `CombatSystem::active_effects` and `combat/effects.rs` under the
KISS rule, or wire them to `StatusEffects`; give hostile AI the home's zone boundaries before the
wolves come back; use the species' `movement_speed` for the AI's speeds.

## 8. Where to look

- `crates/humanity-systems/src/combat/mod.rs`: `player_swing`, `CombatSystem::tick`, `is_hunted_animal`; tests at the bottom.
- `crates/humanity-systems/src/combat/damage.rs`: `DamageEvent`, `DamageType`.
- `crates/humanity-systems/src/ai/mod.rs`: `AISystem::tick`, `tick_predator` and the other behaviours, the constants at the top; test `predator_hunts_the_player_and_bites`.
- `crates/humanity-systems/src/livestock.rs`: `CreatureDef`, `loot_entries`, `behavior_type_for`, `spawn_creature_at`, `WildSpawnList`.
- `crates/humanity-systems/src/abilities.rs`: offensive casts, `combat_damage_type`.
- `crates/humanity-systems/src/economy/mod.rs`: `EquipmentRegistry::armor_from_worn`.
- `src/engine/frame_settles.rs`: the swing, loot and armour bridges. `src/engine/frame_look_env.rs`: the target. `src/engine/world_sim.rs`: `spawn_wilds`. `src/engine/frame_bridges_npc.rs`: the creature editor.
- `src/engine/sim_boot.rs:417-435`: registration and the channels. `tests/engine_wiring_lint.rs`: `DEFERRED_SYSTEMS`.
