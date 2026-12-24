# Creatures and combat: damage, hits, death, loot and creature behaviour as built

<!-- planned files: data/combat/strikes.csv -->

**Status (2026-12-11):** built and registered, but little of it is reachable in ordinary play.
`CombatSystem` (damage, armour, death, loot, corpse decay) since v0.760 and `AISystem` (predators
hunt the player and bite) since v0.761, both 2026-07-07; herds flee and kills train hunting since
v0.762; the F-key melee swing since v0.765 (2026-07-07); the Dev page's creature spawn since v0.777
(2026-07-08); a bite leaves wounds since 2026-10-12; Hostile wildlife as a level and Death Off since
2026-11-11; strikes train the weapon's skill since 2026-11-14; aboard, creatures walk round walls and
through open doors, bite only what they can reach, and can be spawned as attackers since 2026-12-22
([alien-invasions.md](alien-invasions.md) rung 1); hive drones attack the ship now and then since the
same day (its rung 2, section 2.7). **Not reachable today:** no hostile creature lives in the wild with
the shipped data (wolves were taken out of the wild spawns in v0.1025.1, 2026-07-28), so other fights
happen only with a creature placed from the Cheats page or a farm or forage creature the player attacks. **Dormant code:** the `herd` behaviour (no data maps to it) and the combat
system's own effect list. **Planned:** PvP arenas first, then PvE against non-humans (the operator,
2026-11-14), strikes and hit locations from data ([loadouts.md](loadouts.md) section 7).

**Code:** `crates/humanity-systems/src/combat/mod.rs` (`CombatSystem`, `player_swing`), `combat/damage.rs`
(`DamageEvent`, `DamageType`), `combat/effects.rs`, `crates/humanity-systems/src/ai/mod.rs` (`AISystem`,
`make_attacker`), `ai/hunt.rs` (the way to a target), `src/engine/creature_ground.rs` (where the walls are),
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
| A creature's bite | `ai/mod.rs`, the `attacking` state | 15% of the creature's max health, at most 25, every 1.5 s, always kinetic (`ai::Strikes::bite`); a species made from parts has its own (2.13) |

`CombatSystem::tick` (`combat/mod.rs`) then, for each hit on a living entity:

1. **Armour.** `resistance` is the target's `Armor` component entry for the damage type, clamped 0 to
   1; the hit is `amount * (1 - resistance)`. The player's `Armor` is rebuilt every frame from the
   worn gear's `armor_kinetic` ... `armor_radiation` columns, summed per type and capped at 0.85
   (`EquipmentRegistry::armor_from_worn`, `frame_settles.rs`). A creature carries `Armor` only when its species is
   made from parts (2.13): what its skin does about the kind of weapon (`blades`, `impact_weapons`) comes before
   the kind of damage, and below 0 it lets more through (`combat::stops`).
2. **A wound for a bite.** A non-player, kinetic hit above 0 on a body with `StatusEffects` (the
   player) pushes `Injury::Bite`, or `Injury::Cut` for claws, or nothing for a ram (`ai::Leaves`), which the food system turns into Bleeding and a Bite Wound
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
  same target serves the E collect, the swing and abilities (`combat::faced_creature`). A creature
  behind a wall, a shut door, a window, a floor or a built piece is not offered and so cannot be hit
  (`sight::ReachBlockers`, by height: you reach over a low fence), as it cannot bite you (BUG-667).
- **The swing** lands if that target is within the weapon's `range_m` (at least 1.5 m) plus 0.5 m;
  it can swing every 0.8 s. **An ability** lands within its `range_m` plus 0.5 m. Both are measured
  from your feet, where you are now (BUG-665), to the creature's.
- **A bite** lands when the creature is within half its body and 1.2 m of its target (`REACH_M`; 5 m
  until 2026-12-22) and, aboard, no wall, shut door or built piece stands between them. The creature
  turns to face what it bites.

### 2.3 Creatures

A creature is a row of `data/creatures.csv` (101 rows: animals, aliens, monsters, demons, robots,
spirits, and 9 rooted forage plants and resource nodes that use the same pipeline). The columns the
game reads: `health_base` (its `Health`), `weight_kg` (body size), `movement_speed` (the farm amble,
and how fast it chases and flees), `loot_table`, `ai_behavior`, `renewable_product`, and `type` and `hostility` (for hunting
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
  with the full set of components, regardless of Hostile wildlife. "Spawn as an attacker"
  (2026-12-22) puts it on the attackers' side, whatever its kind (`ai::make_attacker`); a rig does the
  same with the verb `{"spawn_creature":"hive_drone,6,attacker"}` (`engine/verbs.rs`), with or without a
  window. A species made from parts goes by its code (`"animal_like:12345,6,attacker"`; 2.13). The page's creature editor
  (`src/engine/frame_bridges_npc.rs`) sets health, tint and size, and a Hostile toggle that sets the
  behaviour to `predator` (on) or `passive` (off).

### 2.4 Behaviour (AISystem)

`AISystem::tick` (`ai/mod.rs`, registered at `sim_boot.rs:435`) snapshots every entity with
`Transform` and `Health`, decides a state, a target and a velocity for each living entity with
`AIBehavior`, then moves it (section 2.4.1) and lands bites. States
are strings on `AIBehavior::state`: `idle`, `wandering`, `fleeing`, `patrolling`, `hunting`,
`attacking`, `resting`.

| Behaviour | What it does |
|---|---|
| `passive` | wanders; flees when below 30% health and a predator or aggressive creature is within 30 m |
| `predator` | the nearest prey within 30 m (the player, or a creature whose behaviour is `passive` or `herd`): chases, bites what it can reach, rests 5 s once its prey is dead |
| `aggressive` | attacks the nearest body on another side within 30 m, else wanders |
| `herd` | flees aggressive and predator creatures within 30 m, keeps within 15 m of the herd's centre |
| `guard` | attacks a body on another side within 30 m, else stands |
| anything else (`stationary`) | idle |

**Sides.** A side is the `Faction` component's id. The player is on the ship's (`SHIP_SIDE`) without
carrying one; an attacker is given `ATTACKER_SIDE`. A creature with no side fights nobody and is
fought by nobody of the `aggressive` and `guard` kinds, so a species is never an enemy for what it is.

**Speeds.** A creature chases and flees at its species' `movement_speed`, never faster than the player
can run at their walking pace (Settings > Gameplay); with no species, 5.2 and 6 m/s. A guard comes on
at four fifths of it.

Wandering picks a point 2 to 10 m away for 3 to 8 s and walks to it at 1.6 to 2.4 m/s (slower for a
slower species), drawn from the run's
seed when it set one (`sim_seed::CREATURES`, BUG-333). Farm animals with no `AIBehavior` run from a
predator or aggressive creature within 12 m through the `LivestockSystem`.

**Where the player is.** A creature reads the player's feet (`ai::PLAYER_FEET_KEY`), which the engine
publishes every frame from the camera (`creature_ground::player_feet`), or from where they left their
body while the build editor or the character showroom has the camera. It never reads the player
entity's own `Transform`: that is their eye, 1.7 m up, and walking does not move it (BUG-664).

#### 2.4.1 Finding the way (2026-12-22)

Aboard, while a creature with `AIBehavior` is in the world, `engine/creature_ground.rs` puts what
stands in its way into the data store before the systems tick (`ai::CreatureGround`): the ship's
walls, the doors shut at that moment, the lifts' landing doors and ladder gates, the built pieces, the
furniture, and the floors of each storey a creature stands on. They are what the player's own walk
meets. `ai/hunt.rs` then does the rest:

- **A creature after something** walks the crowd's paths to it (`humanity_ship::crowd_nav`,
  [crowd-navigation.md](crowd-navigation.md)): round walls and furniture, through open doors, keeping
  clear of the others hunting with it. Creatures of one size after one target share a path mesh, at
  most four meshes at once; the mesh is kept while nobody nears its edge and nothing in it changes.
- **It brakes for whoever it bites.** With nothing between them it slows in time to stand at three
  quarters of its reach, by how hard it can brake (`accel` in `data/crowd/creatures.ron`), so it
  stops in front of you instead of running on through you. It matches somebody moving away, so
  walking off does not shake it.
- **A shut door is a wall.** An automatic door opens for people and for the home's animals, never for a
  hostile creature (`doors::animals_a_door_opens_for`, `ai::hostile`), so the creature goes to the
  nearest place to its target that it can reach and waits. When somebody opens the door the mesh is
  built again and it comes in.
- **A creature going anywhere else** (wandering, fleeing) goes straight and is stopped by the same
  walls the way the player is.
- **One storey.** It does not climb stairs or ladders, or ride a lift.
- **Off the ship** there is no ground and creatures go straight, as before.
- **Not solid to you yet.** Creatures keep off each other, but you can walk through one.

- **On an errand** (`ai::Errand`, rung 2): a creature that was sent somewhere walks the same paths to
  that spot and works there (`ai::WORKING`), and turns on somebody only when they come within the
  errand's own distance with nothing between them. An attack sends its bodies this way (2.7).

How they start, stop and turn is `data/crowd/creatures.ron`, read live.

### 2.5 Status effects in a fight

The body's status effects are the shared `StatusEffects` component and `data/status_effects.csv`
([body-and-health.md](body-and-health.md)): a bite's Bleeding and Bite Wound arrive that way, and
`speed` modifiers (a broken leg, being Thirsty) slow the player. `CombatSystem` also keeps its own
per-entity list (`active_effects`, `combat::effects::StatusEffect`, `apply_effect`), which ticks down
but which nothing fills.

### 2.6 What the player sees

- An animal of `data/creatures.csv` as a box figure (body, head, four legs) sized by weight and tinted by its spawn row; one made
  from parts with a body of its own (2.13).
- Facing a creature with no yield: "Wolf - 1-9 casts, F swings" (`animal_care::walk_up_lines`).
- The swing's status line ("Bare hands hits Wolf for 3", "Out of reach - step closer"), shown where
  ability results are (`ability_status`); loot as "+2 Raw Meat" with a note when the pack was full.
- Bites as wounds on the HUD and notices ("You are bitten. You are bleeding."), and the death screen
  with its cause.
- Settings > Gameplay > Hostile wildlife; the Dev page's spawn tool and creature editor.

### 2.7 An attack on the ship (2026-12-22, [alien-invasions.md](alien-invasions.md) rung 2)

`crates/humanity-systems/src/attacks.rs` decides what happens; `src/engine/attacks.rs` is where it
meets the ship. In a server's world the server runs it and the game only shows it (2.12).

| Step | What happens | It ends when |
|---|---|---|
| Warning | A notice and the card on the HUD say what was noticed and how long is left; an amber lamp over the door; the ship's klaxon for 12 s | the time is up |
| Approach | They come out and walk to the door. The alarm shuts it and the doors beside it | the first is at the door, or the time is up |
| Breach | They strike it, each as hard as its kind does (`ai::Strikes::door_per_s`). It gives a little at each blow. The lamp is red | the door has nothing left, or the time is up and it held |
| Inside | The door is stuck open. They go to what they want, one after another | each has had its fill, or the time is up |
| Retreat | They leave the way they came, and turn on nobody | the last is back where it came from, or the time is up |

- **It always ends**, since every step has a longest length, and it only runs in played time. It is
  saved with the world and goes on where it was.
- **Who comes** is another species each time, made from parts (2.13), or always the same one where the row of
  `schedule.ron` names a creature of `creatures.csv`.
- **How many come** is worked out once, when the warning starts: a share of the person's own strength
  (the square root of health times damage a second), in bodies of the species' strength.
- **Off the ship** when they come out or while they are about, the crew deal with it.
- **A home is never a way in.** The ways in are places of the ship.
- **On the screen:** `pages/hud_attack.rs` (the card) and a ring on the door with its distance. The
  alarm is in words, light and sound together, and nothing flashes. The music's danger rises with it.
- **To try it:** Cheats > Attacks (start, next step, call it off), or a rig's `{"attack":"start"}`,
  `"next"` or `"stop"`. A recording's frames carry an `attack` block.

### 2.8 Helping without fighting (2026-12-22, [alien-invasions.md](alien-invasions.md) rungs 3a and 3b)

`crates/humanity-systems/src/attack_jobs.rs` knows what there is to do and does it;
`src/engine/attack_jobs.rs` is where a person meets it. A job is a row of `data/attacks/jobs.ron`.

- **Where:** at the inside of the door (`inside` in `ways_in.ron`), within 2.2 m and facing it. A card under
  the crosshair says what can be done and why it is done like that.
- **One press of the Use key starts it** and it goes on by itself. A second press, or stepping away, stops
  it. The key goes to a job before anything else but a vehicle.
- **Brace**, from the warning until the door gives: a brace stands 120 more, eight at most, and the blows wear
  them down before the door (`Attack.braced`). After one it goes on with the next. A door being braced, or braced, is shut in the warning too. Each brace is a
  steel bar drawn across the door.
- **Mend** a broken door: the rows of the person's mode (Settings > Gameplay > Fighting), one after another;
  the last one mends it. Sparks fly at the torn frame while it is ground or welded, and a plate is drawn there
  from the step that puts it on (`plate` in `jobs.ron`). The crew's own hour goes on meanwhile.
- **Thanks:** once an attack is over, whoever set a brace or stopped an attacker gets a notice of what they
  did and 25 CR, the same for either. A mended door pays 15 CR. Each job also trains its skill.
- **The hurt:** when a door gives, one of the crew for each attacker at it, three at most, is hurt
  (`hurt_some`), and is drawn on a chair at the way's `seats` (`seated`, for `gather` in
  `src/engine/animation.rs`), with a ring on the HUD. They are not entities of the world: `Attacks.hurt` holds
  who, how and which seat, and is saved. A person within 1.9 m and facing them treats them with the same key;
  the `Treat` rows for that hurt are the steps. The medics come by `medic_min`, the worst first. Whoever is
  well sits for a minute more, and is gone once nobody is within 25 m.
- **To try it:** a rig's `{"attack":"work"}` is the Use key at the door or at one of the hurt.

### 2.9 A drill (2026-12-22, [alien-invasions.md](alien-invasions.md) rung 3c)

An `Attack` with `drill` set, run by the same steps. What differs:

- **Its attackers carry `ai::Raider`.** `CombatSystem` does no damage to one and `AISystem` sends no damage
  from one: each blow is only noted on it, and `AttackSystem` reads the note. A raider who was struck is `out`
  and walks back; a person who was struck is out for `drill.out_s` (`Part.out_s`), is not noticed by the
  raiders and is offered no job at the door; the hurt they can still treat.
- **Its hurt are `acting`** and are not paid for. When it ends they get up (`attack_jobs::wait`), all but
  somebody whose treatment a person has begun and is still near.
- **When it is over** nothing is written down but that one was held (`drilled`): no broken door, no `fought`, no
  `last`, no pay, and `next_in_s` as it was.
- **When it comes:** `drill.first_after_h` in `schedule.ron`, before the first real attack; always, at the
  level `drills`; or when somebody asks (`Ask::Drill`: Settings > Gameplay, or a rig's `{"attack":"drill"}`). The button is
  greyed when none could be held (`attacks::drill_can_be_held`), as when the only door is really broken.
- **How it looks:** a raider is drawn with the people, not the creatures, as the wearer `raider` in
  `data/characters/characters.ron`. The card's title is "Drill", its edge stays amber, and it says that this is
  practice.

### 2.10 How a hit feels (2026-12-23, [alien-invasions.md](alien-invasions.md) section 14)

`crates/humanity-systems/src/hit_feel.rs` works out what a hit does; `src/engine/hit_feel.rs` is where it
reaches the person, once a frame after the systems. Everything it goes by is `data/combat/hit_feel.ron`.

- **Who says there was a hit:** `hit_feel::push` puts one in the `hits` channel. `CombatSystem` does for a blow
  given, taken or fatal (kinetic only: being cold is no blow), `player_swing` and the engine for a swing that meets
  nothing, `AttackSystem` for the blows on a door and the door giving way, `AISystem` for a raider's blow in a
  drill. In a server's world `engine/attackers.rs` does, for what the server says others did (`others`). `Feel::steps` adds the steps of anything heavy that is after somebody.
- **`DamageEvent.by`** is the entity that dealt the damage, so that a blow comes from somewhere.
- **The picture:** `Camera::hit_shift` moves where the world is drawn from (`drawn_from`, which every pass under
  `src/renderer/` asks), 5 cm at most. `position`, `effective_position` and the ways of looking never change, so
  the aim, the reach and the walk cannot. Theme > Movement > Camera shake scales it, Reduce motion
  takes it away.
- **The bodies:** a creature leans, gets lighter and falls over as it is drawn (`frame_lists_world.rs`), and it gets
  lighter only if the screen may flash now (`renderer/flash_guard.rs`, three a second for everything); a person
  makes a gesture (`AnimationRuntime::gesture`, [character-animation.md](character-animation.md) section 18).
- **What flies off:** `Feel::landed` is what landed in the last step, and `effects::hits` plays the line that `hit` in
  `data/effects_when.ron` has for each, at the middle of whoever was struck or at the door (`effects::landed`).
- **The ear:** `EngineState::pending_hit_sfx`, quieter the further off it is. The side it came from is not heard
  yet; a mark at the edge of the screen shows it (`pages/hud_hit.rs`).
- **To try it:** a rig's `{"hit":"taken,0.1"}` feels one hit of a tenth of full health, from 2 m ahead (also `given`,
  `missed`, `died`, `shot`, `others`, `door_hit`, `door_gave`, `step`), and `{"camera_shake":"0.5"}`. A recording's frames carry a
  `hit_feel` block.

### 2.11 The yard gun (2026-12-23, [alien-invasions.md](alien-invasions.md) rung 4)

A guard gun over the mall's service yard. `crates/humanity-systems/src/attack_guns.rs` turns it and fires it, called by
`AttackSystem` each step; `src/engine/attack_guns.rs` draws it and is where a person meets it. A gun is a row of
`data/attacks/guns.ron` with its machine and its cabinet in `data/machines/ship.ron`.

- **Off until somebody switches it on** at its cabinet, from the first warning: the job `gun_on` (2.8). On, it has a
  `GunNow` in `Attack.guns`, saved with the attack, and it is gone when the attack is.
- **Its power** is its machine's: `PowerConsumer.enabled`, which `ElectricalSystem` sets, says whether it has any, and it
  writes its own draw there, 350 W while it is on and 20 W otherwise.
- **Whom it fires at by itself:** the bodies of the attack under way and nobody else, the one nearest the door first, for as long as
  it can see it (`CreatureGround::between`, the floor's walls and shut doors). In a drill a round marks a raider out. It
  holds its fire while the player or any `Creature` that is no `Attacker` is in its line (`GunNow.held_s`).
- **What it hits:** each round has a chance, the share of its spread the body fills at that distance (`hit_share`); one that
  hits is a kinetic `DamageEvent` with no player as its source, so nobody is given the kill. What is hit leans away
  from it (2.10, `shot`).
- **Seen and heard:** the mount and the gun turn as `GunNow` says, it kicks back at each round, a lamp on it and on the
  cabinet is green while it guards and dark when it cannot, and the attack's card says how it is. While it fires
  (`attack_guns::firing`: from the first round of a burst to just after the last) the effect `firing` of
  `data/effects_when.ron` names for it burns at its muzzle.
- **By hand (4b):** the Use key at the cabinet, with nothing to do to the gun, puts the person at its controls
  (`EngineState.at_gun`). `hands` runs before the systems: it gives what the head turned to the gun as a wish
  (`GunNow.hand`), finer by as much as the lens sees less, puts the body's own look back, and hands the strike key
  over as fire. `look_through` makes the camera the gun's just before the passes and `look_back` undoes it after them, so
  nothing else ever sees the camera moved. By hand each round flies its own line inside the spread and hits the first
  body on it. Walking off, dying or a cut in its power ends it.
- **Looked after (4c), on Realistic only:** `GunNow` counts rounds, heat and rounds to the next jam (`wear`, `cool`), and
  `stuck` is why it does not fire. The jobs are `Does::Load` and the steps of `Does::Clear` in `jobs.ron`. On Forgiving `cool`
  puts it right every step, so changing the setting half way never leaves it stuck.
- **To try it:** `{"attack":"work"}` is the Use key at the cabinet too, `{"gun":"x,y,z"}` points it and `{"gun":"fire"}` fires a
  burst while somebody is at its controls, and an `attack` block carries `guns`.

### 2.12 An attack on a server (2026-12-23, [alien-invasions.md](alien-invasions.md) rung 5)

The server runs `AttackSystem`, `AISystem` and `CombatSystem` ten times a second in a small world of its own
(`ShipAttacks`, `src/relay/handlers/attacks.rs`), which holds the attackers and a body for everybody who is on. A
person's game runs none of it (`AttackGround.runs` is `Told`) and shows what it is told.

| What goes over | How | Read by |
|---|---|---|
| How it stands (`Told`), and each person's own part (`Yours`) | `game_attack`, when it is worth it (`Told::worth`) | `engine/attack_events.rs` |
| What happened (`News`), and the blows on one person (`blows`) | the same message, once | the same |
| Where the attackers near one person are (`attack_seen::Seen`) | bytes, ten times a second, down their own connection | `engine/attackers.rs` |
| Work asked for, or stopped | `game_attack_work` | `ShipAttacks::work` |
| Whom somebody struck, with what and when (`Strike`) | `game_attack_strike` | `attack_strikes::Judge` |
| Which other person somebody struck, and with what (`people_blows::Strike`) | `game_strike_person` | `people_blows::People`; what landed comes back as `game_struck` to whoever is near (`src/engine/people_blows.rs`) |
| How somebody aims a gun | `game_attack_aim`, ten times a second while they are at it | `ShipAttacks::aim` |
| Whether somebody has died, and what they had in their hands | `game_attack_down` | `ShipAttacks::down`; the hands are lent meanwhile, on a Combat server (`handlers/lending.rs`, game-modes.md 7.7) |

- **What they walk on:** `ai::ShipGround`, from the ship the server already loads: its walls, floors, furniture and doors,
  with the doors opening for people by the game's own rule. Built once; each step asks for what is near the attackers.
- **On a person's screen** each attacker is an ordinary creature with `attack_seen::Theirs` on it. The behaviour system leaves
  those alone and `CombatSystem` never takes health from one: a blow on it is felt and asked for (`Attacks.strikes`). It moves by the
  buffer other people move by (`net::sync::SnapshotBuffer`). When the server says it is dead it is this game's own again, and falls,
  lies there and gives what it carried like any other.
- **A blow on the person** becomes a `DamageEvent` in their own game (`attack_told::land`), so their armour, wounds and
  death work as they always do.
- **Pictures are read before words.** The server sends where they are first, then what happened, so the last one to fall
  is seen to fall before the word that it is all over takes the rest away.
- **An owner** starts one, holds a drill and ends either under Admin (`data/admin/actions.json`, `src/relay/admin/attacks.rs`).
- **To try it:** the tests in `src/engine/attack_events_tests.rs` run a server and several games on lines of their own.

### 2.13 Peaceful and Combat (2026-12-23, [game-modes.md](game-modes.md) section 7)

`harm.rs` (`Harm::from_store`) says which it is: the person's own setting, or the server's. In Peaceful, and only for blows of
a fight (`harm::on_a_person`: an attacker's or another person's, never a wolf's):

- **`CombatSystem`** takes no health and leaves no wound, and counts the blow in `Part.taken`. An attacker never goes below
  `harm::SPENT` of its health.
- **`AttackSystem`** lets a person whose `taken` has reached 1 rest for `schedule.ron` `peaceful.out_s`, the way a drill marks them
  out, and sends an attacker that is at `SPENT` home. When they are all out the attack is over.
- **The server** refuses `air.hole` and closes what holes there are (`handlers/gameplay_rules.rs` `close_holes`).

### 2.14 Species made from parts (2026-12-23, [alien-invasions.md](alien-invasions.md) rung 6)

`crates/humanity-systems/src/species.rs` makes one from the files in `data/species/`: a part from each of its family's
lists, by weight and by which parts go together, then a size from its body's range. What comes out is its `Sheet`.

- **A code is a species.** The same code and files make the same sheet on every computer, to the last digit.
- **Its numbers follow from its size:** health, blow and how far its legs reach, by the rules in `rules.ron`; its parts multiply
  them. Its speed is what those legs can do: the ground covered while a foot is down, in the time it is down (`down`, a share of
  each step, in the body's and the movement's parts). A hand and the gun aim at the middle of its body (`Shape::middle`).
- **There are always two kinds of answer to it at least** (`Kind`): fighting it well, hiding from it, the place, or a way to
  end it without a fight. One with fewer is thrown away and drawn again.
- **In the world** it is a creature like any other, with `Armor` (its skin), `ai::Fights` (its blow and its speed) and
  `Shape` (the boxes it is drawn with: how long, wide and high, and how many pairs of legs).
- **In an attack** (`Attack::kind`) its sheet is saved, and sent to everybody at every new step. Its parts change how far
  off it turns on you, how long it keeps at the door, how long it stays inside, and how much of the wave has to be lost
  before the rest go home. The last five species met are remembered (`Attacks::met`), and the next is not like them.
- **Whoever comes could get in** (`attacks::gets_in`): a kind that, left alone, would not have the door down and what it came
  for in the time it has is not sent. Without that, more than a quarter of attacks on somebody with bare hands were only a
  noise at the door.
- **It notices people by one sense** (`ai::Sense`, `ai/senses.rs`; the list `senses`): eyes see only what is ahead and through no wall; ears hear
  all round, somebody who runs from 2.5 times as far as somebody who walks, and hardly anybody who stands still; and one feels steps through
  walls. Whoever strikes it is noticed, and it keeps after somebody for a few seconds after it has lost them.
- **What it dreads drives it off** (`attack_scares.rs`, `data/attacks/scares.ron`): a horn, a floodlight and a water spray over the
  goods door, each with a switch inside. One runs at a time, for 30 s, and then rests for 45. The third time a kind is driven off it goes.
- **What it wants draws it off** (`attack_gifts.rs`, `data/attacks/gifts.ron`): food or jerrycans of water put down on a mark in the yard. Each
  takes one and goes home, and the crew give the same thanks as for a fight.
- **What is known of a kind** (`attack_notes.rs`): each list says when people learn which part of it a kind has, and what can be done about
  those parts is on the attack's card. The ship keeps it with the last twelve kinds, and about half of the attacks are by one of them.
- **It draws back before every blow** (`ai::AboutTo`, `ai::WINDS_UP_S`, 0.45 s), and calls as it does (`src/engine/creature_voices.rs`):
  that it has found somebody, is about to strike, is hurt, goes home, dies. The sounds are the `voice.` rows of `data/sounds.toml`, played
  slower and so deeper the heavier it is. A creature of `data/creatures.csv` has no calls and strikes as before.
- **To try it:** Cheats > A species made from parts draws one, shows its sheet and its code, and puts one in front of you.

### 2.15 A part of the ship lost, and the watch (2026-12-23, [alien-invasions.md](alien-invasions.md) rung 7)

- **The watch** (`crates/humanity-systems/src/attack_watch.rs`): the crew who stand behind a way in, one for each of its `watch.posts`. Each is an entity
  with `OnWatch`, on the ship's side, that the behaviour system sends to its post by an `Errand` which keeps it in the section. It is in the world only
  while somebody is within 60 m or an attack is on at that door, and has no `AIBehavior` while it stands at its post with nothing on. At no health
  it is not dead: it loses its side, so nobody goes for it, and walks to the seats, where `attack_jobs` has it as one of the hurt.
- **A section** (`attack_held.rs`): the room behind a way in. When their time inside is up and nobody of the ship is in it, a kind that `stays` keeps it
  (`Stage::Held`) until the last of them is down or driven off, or for `crew_h` hours. The nests stay in `Attacks.nests` until each is
  cleaned away, and the section is out of use until then: its lamps, trading posts and doors go by `Attacks::out_of_use`.
- **Thanks** go to a person for each attacker that is down in their own world, but not for those that only the watch struck (`Body.crew`).

### 2.16 An attack with nobody in it (2026-12-23, [alien-invasions.md](alien-invasions.md) rung 8a)

`crates/humanity-systems/src/attack_controls.rs`. A schedule row with `comes: Controls("...")` has no bodies: `Attack.controls` says whether it is still
in the cabinet, whether the cable is out, and what it is doing to which door or lamp now. `Attacks::doors` holds those doors, the lamps of the
section burn by `Controls::lamp` (one smooth line per lamp, so nothing it does can flash), and the scares it runs are the ones a person switches on. The three jobs
are rows of `jobs.ron` (`Unplug`, `Restart`, `Plug`). What the cabinet looks like while it goes on is `src/engine/attack_controls.rs`.

A row that somebody comes in can have a cabinet too (`opened_by`, rung 8c). `Attack::nobody` tells the two apart. While `Attack::is_opened` and no brace is on the
door, `Attacks::doors` holds it open, and whoever reaches it walks in (`let_in`: the door is not broken, and stays open until they have gone). When the last of
them is gone, `left_in_it` makes what is left in the cabinet an attack of the row whose `comes` is that cabinet.

### 2.17 Machines (2026-12-23, [alien-invasions.md](alien-invasions.md) rung 8b)

A family is a file in `data/species/families/` that names its lists of parts. A list says at its top which families its parts are for (`families:`), so two
families can have a list each for one slot, or share one (`moves`).

- **It runs down.** A part with `runs_s` says for how many seconds it lasts. `Attack.out_s` counts them from the end of the warning, `Attack::charge` is what is
  left, `tired` slows it in the last quarter, and at none they turn for home. `gets_in` leaves out a kind that would be empty before it is at the goods. On a server the count is not sent:
  every game counts for itself.
- **It is hard.** A body plan with `made: true` has `blocks`: each a box or a drum, fixed to one bone, its edges cut off and drawn in the look its own look names as
  `edge`. `grown/made.rs` makes them. A part of the species adds blocks to a plan or takes them away (`when`, `without`).
- **What is heard and seen of a blow** on it is by family: `heard_on` in `data/combat/hit_feel.ron`, `hit_on` in `data/effects_when.ron`. Crew who play one in
  a drill are flesh, and are heard and seen as that.

### 2.18 Something that grows (2026-12-23, [alien-invasions.md](alien-invasions.md) rung 8d)

`crates/humanity-systems/src/attack_growth.rs`. A schedule row with `comes: Growth("...")` has no bodies either: `Attack.growth` holds the patches (a place on the floor and
a size), how damp the place is and whether the water runs. Its species is of a family whose parts have `spreads`, `damp` and `mat` instead of a body, and
`Sheet.grows` is what they make together. Each step the damp goes towards what the water, the drier and the crew make of it, each patch grows or shrinks by it, and a ripe one makes another beside it,
never through a wall (`CreatureGround`), a shut door or a machine. The jobs are rows of `jobs.ron` (`Wipe`, `StopWater`, `Dress`).
`src/engine/attack_growth.rs` draws the patches and the puddle, puts the marks up and says what to do at one.

### 2.19 Those that eat metal (2026-12-23, [alien-invasions.md](alien-invasions.md) rung 8e)

Three lines a part of a species can have. With `eats` a kind pushes `What::DoorEaten` in place of `DoorHit` and the door is held `Shut`, not `Struck`, so it does not shake; the door itself loses as
much as `strikes.door` says. `follows` names a row of `data/attacks/scares.ron`: while that one is on, whoever is within its reach with no wall between is `Body.lured`, goes to the row's `toward` and
does not work at the door (`attack_scares.rs`). `learnt: Lured` is when people learn of it. A row of `data/attacks/gifts.ron` with `each` is counted by that much of a thing: grams, for scrap.
A block of a body with `point` is a crystal (`crates/humanity-animation/src/grown/made.rs`), and `veils`, `lines` and `metal` in a skin's `shell` paint one (`grown/skin/shell.rs`).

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
- **`data/crowd/creatures.ron`**: how creatures walk when they are after somebody (2.4.1).
- **`data/attacks/schedule.ron`**, **`data/attacks/ways_in.ron`**, **`data/attacks/jobs.ron`** and
  **`data/attacks/guns.ron`**: when the
  ship is attacked, by what, how strong and for how long; where; what a person can do about it without
  fighting; and the guns that guard it. Each file says what its numbers are.
- **`data/species/`**: the parts species are made from (2.13). `parts/origin.ron` explains every line a part can have. A
  file of one's own beside the others adds parts, or takes the place of the one with the same id.
- **`data/combat/hit_feel.ron`**: how a hit feels (2.10), read again as soon as it is saved.
- **Hardcoded today** (`ai/mod.rs`, `combat/mod.rs`): how far a creature notices and
  reaches, bite damage and cooldown (but for a species made from parts), corpse decay, bare hands' 3 damage and 1.5 m, the 0.8 s swing.
  [loadouts.md](loadouts.md) rung 8 moves the strike numbers to data.

**Safe to change:** any creature's numbers, loot or behaviour column; a new creature is a CSV row; a
new den is a `wild_spawns.ron` row (a predator row stays dormant at the default Off). **Needs code:**
a new behaviour, a new damage type, ranged weapons, anything aimed.

### Levels (Settings > Gameplay > Attacks, `attacks`)

| Level | What it does |
|---|---|
| Off | no attacks; one under way ends at once and leaves nothing broken |
| Drills only | a drill (2.9) in every 8 to 14 hours played, the first after five; nothing real comes |
| **Few** (default) | one in 16 to 28 hours played, at half your strength; the first after ten hours |
| Normal | one in 5 to 10 hours played, at nine tenths of it |

At Few and Normal a drill comes first, after five hours played, and nobody meets a real attack before it.

The hours and shares are `data/attacks/schedule.ron`'s.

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
  `wild_spawn_list`, `creature_ground` and `creature_walk` (2.4.1), `player_feet` (2.4), `attack_schedule`, `attack_ways`, `attack_ground` and `attacks` (2.7), `equipment_registry`, `item_registry`, `ability_request`, `ability_status`.
- **Components:** `Health`, `Armor`, `Dead`, `LootTable`, `Creature`, `AIBehavior`, `Velocity`,
  `Transform`, `Name`, `Controllable` (the player), `StatusEffects` (a body that can be wounded),
  `HerdSlot` (excludes the herd from hunting practice), `Faction` (a side: only an attacker carries one).
- **Functions:** `combat::player_swing`, `wounds::injure`, `livestock::spawn_creature_at`,
  `behavior_type_for`, `skills::practice_with(data, "landed_strike", skill, None)`,
  `skills::practice(data, "hunt_kill", None)`.
- **Order:** `AbilitySystem`, then `CombatSystem`, then `AttackSystem`, then `AISystem` (`sim_boot.rs`), so a bite
  pushed this frame is resolved next frame.
- **Network:** only an attack on the ship is the server's (2.12). Other creatures and other hits run in each player's local
  simulation, and in the headless sim runner, which shares `sim_boot`.

## 5. Rules that must stay true

- **One damage pipeline.** Every hit goes through `damage_events` and `CombatSystem`; the only other
  writers of a creature's health are the Dev page's creature editor and the deferred fire system.
- **Loot is the killer's.** Drops reach the pack only from the player's killing blow.
  `combat/mod.rs` test `player_combat_death_records_cause_and_wolf_kills_grant_no_loot`.
- **Armour mitigates, corpses decay.** `armor_mitigates_and_corpses_decay`; the cap,
  `economy/mod.rs::armor_from_worn_sums_and_caps`.
- **A channel hit kills and drops loot.** `channel_hit_kills_and_drops_loot`.
- **The swing refuses what is out of reach.** `player_swing_hits_in_range_and_refuses_otherwise`.
- **Nothing is hit through a wall or a shut door.** `a_creature_behind_a_wall_is_not_the_one_you_face`,
  and at the shipped home's front door `you_do_not_hit_an_attacker_through_the_shut_front_door`.
- **An ability reaches from where you are.** `an_ability_reaches_from_where_the_player_is`.
- **Predators hunt the player and bite.** `ai/mod.rs::predator_hunts_the_player_and_bites`.
- **A shut door keeps a creature out, and an open one is how it comes in.**
  `ai/attacker_tests.rs::with_the_door_shut_an_attacker_never_gets_in`,
  `with_the_door_open_it_comes_in_by_the_door`,
  `a_door_that_opens_lets_it_in_and_one_that_shuts_keeps_it_out`; at the shipped home's own front door,
  `engine/creature_ground.rs::an_attacker_stays_outside_the_home_until_a_door_opens`.
- **A door opens for the hens and never for a hostile creature.**
  `engine/doors.rs::a_door_opens_for_the_hens_and_never_for_an_attacker_or_a_wolf`.
- **Nothing is bitten through a wall.** `nothing_is_bitten_through_a_wall`.
- **An attacker is one by its side, never by its species.**
  `a_creature_is_an_attacker_by_its_side_and_never_by_its_species`.
- **No creature outruns the player.** `it_moves_at_its_own_speed_and_never_faster_than_the_player_runs`.
- **Farm animals flee living predators.** `livestock.rs::livestock_flee_living_predators`.
- **Hostile wildlife Off, Few, Normal** spawn none, a share, all. `src/engine/world_load_tests.rs::hostile_wildlife_off_few_and_normal`
  (it plants its own wolf row, since the shipped file has none).
- **Death Off holds the player at 1 health** against a blow. `wounds_tests.rs::death_off_means_the_player_cannot_die`.
- **Every loot item is real.** `livestock.rs::every_loot_drop_resolves_to_a_real_item`.
- **Registered, not deferred.** `tests/engine_wiring_lint.rs` checks each `impl System` is either
  registered in `sim_boot.rs` or listed in `DEFERRED_SYSTEMS`; `CombatSystem` and `AISystem` left that
  list in v0.760 and v0.761.

## 6. Limits and known gaps

- **No hostile creature in the wild** (section 3). The only ones in normal play are an attack's (2.7). The wolves return "once hostile AI respects
  interior/zone boundaries" (`wild_spawns.ron`): walls and doors hold them since 2026-12-22, zones do
  not, so an open front door still lets one in.
- **A creature keeps the height it was spawned at**: no stairs, no falling, no climbing (2.4.1).
- **The walls are not there while the player is off the ship**: a hunting creature left aboard then
  goes straight, through walls, until the player is back.
- **`herd` is unreachable from data.** **Predators ignore farm animals**, which have no `AIBehavior`. The
  crew has no side yet, so an attacker goes only for the player.
- **Hits are by distance and facing only**, with walls and shut doors in the way (2.2): no aim, no hit location, no block or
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
- **The animals are box figures** with no steps and no calls of their own; only what is made from parts has them (2.13). A hit on any
  of them is seen and heard (2.10).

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
  parts in data, an attack from warning to clean-up. Its rung 1 is sections 2.4 and 2.4.1 here and rung 2,
  one attack at one gate, is 2.7. Rungs 3a and 3b,
  bracing and mending the door and treating the hurt, are 2.8, and 3c, the drill, is 2.9. How a hit feels is
  2.10, and rung 4a, a gun that guards, is 2.11.
- **Point defense:** [turret-defense-minigame.md](../game/turret-defense-minigame.md). The yard gun (2.11) is its first
  piece; building one yourself and defending the hull are unbuilt.
- **Sensing** for creatures and players: [detection-sensing.md](detection-sensing.md), a design, unbuilt.

Suggestions (this writer's): remove `CombatSystem::active_effects` and `combat/effects.rs` under the
KISS rule, or wire them to `StatusEffects`; give hostile AI the home's zone boundaries before the
wolves come back.

## 8. Where to look

- `crates/humanity-systems/src/combat/mod.rs`: `player_swing`, `CombatSystem::tick`, `is_hunted_animal`; tests at the bottom.
- `crates/humanity-systems/src/combat/damage.rs`: `DamageEvent`, `DamageType`.
- `crates/humanity-systems/src/ai/mod.rs`: `AISystem::tick`, `tick_predator` and the other behaviours, `make_attacker`, the constants at the top; test `predator_hunts_the_player_and_bites`. `ai/hunt.rs`: `CreatureGround`, the hunts and their meshes. `ai/attacker_tests.rs`: the two rooms and the door.
- `src/engine/creature_ground.rs`: the walls, shut doors, furniture and floors handed to it each frame.
- `crates/humanity-systems/src/livestock.rs`: `CreatureDef`, `loot_entries`, `behavior_type_for`, `spawn_creature_at`, `WildSpawnList`.
- `crates/humanity-systems/src/abilities.rs`: offensive casts, `combat_damage_type`.
- `crates/humanity-systems/src/economy/mod.rs`: `EquipmentRegistry::armor_from_worn`.
- `src/engine/frame_settles.rs`: the swing, loot and armour bridges. `src/engine/frame_look_env.rs`: the target. `src/engine/world_sim.rs`: `spawn_wilds`. `src/engine/frame_bridges_npc.rs`: the creature editor.
- `src/engine/sim_boot.rs:417-435`: registration and the channels. `tests/engine_wiring_lint.rs`: `DEFERRED_SYSTEMS`.
