# Vehicles and flight: driving a vehicle, and the gravity a body feels aboard

**Status (2026-12-11):** Ground vehicles are built and in the running game: kits that deploy
into vehicles and are saved (v0.677, 2026-07-02), a vehicle assembler that rolls them out onto
a pad (v0.679), summoning a parked vehicle to drive itself to you (v0.680), taking the wheel with
E (v0.690) and a follow camera (v0.691), a starter car in every new home (v0.694, all
2026-07-02 to 07-03). The felt-gravity model (`flight.rs`, 2026-09-15) is built, computed every
frame and wired to harm the body and the crops, but **dormant in play**: nothing in the game
changes the fleet's thrust or spin, so it always reads a parked ship. Also dormant: the mech code
(torso twist, heat, jump jets) and the enter/exit commands in `VehicleSystem`, which nothing in
the engine sends. Not built: vehicle physics, collision, terrain following, fuel, flying craft,
a way down to a planet in Normal play. Proposed 2026-12-26: a shuttle for every player (section 8).
**Code:** `crates/humanity-systems/src/vehicles/mod.rs`, `crates/humanity-systems/src/flight.rs`,
`src/engine/frame_keys.rs` (enter and leave), `src/engine/frame_collide_drive.rs` (driving and the
follow camera), `src/engine/frame_look_env.rs` (which vehicle you face).
**Data:** `data/vehicles/kits.ron`, `data/items.csv`, `data/recipes.csv`, `data/ship/flight.ron`;
`schemas/vehicle.toml` describes a planned format that nothing reads.
**Related:** [docs/user/creating/vehicle.md](../user/creating/vehicle.md) (the modder guide),
[gravity-and-movement.md](gravity-and-movement.md) (the gravity design),
[leaving-the-ship.md](leaving-the-ship.md) (the proposal for getting down to a planet),
[game-clock.md](game-clock.md) (why a drive runs on real seconds).

## 1. What it is for

Two separate things share this document because both are about moving bodies through the
world:

- **Vehicles**: something you carry flat-packed, unpack on the ground and drive. Today that is
  a pickup truck, a rover and a 1975 Chevy Nova, drawn from boxes until real models exist.
- **Felt gravity**: the fleet's mothership is meant to spend most of its life under a gentle,
  continuous drive burn between stars, and a body aboard feels that thrust as gravity. This
  module is the one place that says how hard gravity pulls, and which way, so that a hard burn
  can hurt people, plants and animals without any scripted event.

"Flight" in the second sense is the fleet's drive, not a vehicle that flies. No vehicle flies.
The only free flight in the game is the Dev mode's F9 flight and Travel (developer tools, cheats
gated; `src/engine/frame_keys.rs:282`, `src/engine/frame_house_power.rs`), described in
[leaving-the-ship.md](leaving-the-ship.md).

## 2. How it works

### A vehicle's life

1. **A kit.** Each vehicle is two items in `data/items.csv`: the kit (category `vehicle`,
   subcategory `kit`) and the assembled vehicle (subcategory `motorized`). A row in
   `data/vehicles/kits.ron` ties them together (`VehicleKitDef`). The kit is made at a workbench
   from `data/recipes.csv`, or the assembled vehicle is printed at the dock (below).
2. **Deploy.** The Avatar page shows Deploy on a kit (`src/gui/pages/inventory.rs:1009`). It
   sets `GuiState.acting.pending_deploy_kit`, bridged into the `deploy_kit_request` channel
   (`src/engine/frame_sim_requests.rs:102`). `VehicleSystem::handle_deploy` looks the kit up in
   the registry first (an unknown kit costs nothing), takes the kit from the backpack (Creative
   deploys free), and spawns the vehicle 6 m in front of the camera at floor level, facing where
   you look. The entity is `Vehicle { item_id }`, `Transform`, `Velocity`, a `VehicleSeat`
   (`pilot`) and a `Name`. Deploying practises the `deploy_vehicle` skill.
3. **Or have it printed at the dock** (2026-12-22, [ore-to-parts.md](ore-to-parts.md) section 5). The `dock_printer` is the
   ship's machine, on nobody's plot (`MachineDef::shared`), and is asked for a vehicle from the Workshop page like any
   other. What it finishes parks at the home's berth (`ToPark`, `sim_boot::park_arrivals`), and waits, saved, while the
   berth is full. A vehicle made by a machine that has a place of its own rolls out onto its pad in the first free lane
   (the v0.679 pad-lane model). Bills of materials weigh what the
   vehicle weighs (BUG-145, fixed v0.1455.0).
4. **Saved where it stands.** Every vehicle is written to the save as a
   `persistence::VehicleSave` (item id, position, yaw) and the save is authoritative on load:
   existing vehicles are cleared and the saved set respawned (`src/save_load.rs:284`, `:646`).
   A brand-new home with no vehicles gets the kits marked `starter: true` (`starter_vehicles` in
   `src/engine/sim_boot.rs`); today that is the Nova. Since 2026-12-20 (BUG-578) they park nose to
   tail at the home's berth on its street, the home design's `berth` (docs/design/home-grid.md
   section 12.10), once the world's build has the home on its plot (`park_arrivals`), and a vehicle
   on the berth goes with the home when it moves plots. Before, they stood at a fixed (14, 0, 10),
   which on the generated ship is the homestead's garden.
5. **Summon.** The Avatar page's Vehicles section lists every vehicle; Summon sets
   `summon_vehicle`, and `handle_summon` attaches a `VehicleRoute` to the spot in front of you.
   `tick_routes` drives it in a straight line at the kit's `speed_mps`, turning to face its way,
   and parks it within 4 m (the route is removed). A route is not saved: a vehicle saved mid-trip
   comes back parked. Follow puts the camera 9 m behind and 4 m above the moving vehicle until
   you touch a movement key or it arrives (`frame_collide_drive.rs`).
6. **Enter.** Facing a vehicle within 0.5 to 6 m inside a narrow cone shows "[E] drive Rover"
   (`frame_look_env.rs:92-131`). E seats you (`VehicleSeat::occupant_key = "player"`), cancels
   any self-drive route and sets `EngineState::driving_vehicle` (`frame_keys.rs:478-514`).
7. **Drive.** While driving (`frame_collide_drive.rs:84-170`): W is full throttle, S is 45%
   reverse, A and D turn the shared heading at 1.6 rad/s (so the mouse and the keys steer
   together), and the vehicle moves along the camera's flat forward at the kit's `speed_mps`.
   The camera rides the cab (wheel radius plus body and cabin height plus 0.35 m) and the
   player's own entity travels along, so saves and systems see you where the vehicle is.
   Distance driven practises the `drive` skill; the body's activity is `MET_DRIVING`. In a
   shared world the game declares it is driving that vehicle (`MoveDecl::Vehicle`,
   `src/engine/move_check.rs:167`) so the relay allows the vehicle's speed.
8. **Leave.** E again steps you out 2.2 m to the side at eye height and frees the seat.

The drive is motion a player watches, so it runs on real seconds at any clock speed (since
2026-10-04; [game-clock.md](game-clock.md)). The mining drone's trip, an errand off the map,
stays on the game clock.

### What `VehicleSystem` has that the game does not use

`VehicleSystem::tick` (`vehicles/mod.rs:191`) also handles `enter_vehicle` and `exit_vehicle`
commands, which move the `Controllable` component from the player to the vehicle and back, and
ticks `MechState` (torso twist up to 90 degrees each way, heat that disables weapons at 0.9 and
re-enables them at 0.5, jump jets burning 0.15 of a tank a second for 12 m/s per second of lift)
from a `mech_input` slot. Nothing in the engine writes `enter_vehicle`, `exit_vehicle` or
`mech_input`: entering and leaving are done in `frame_keys.rs` without moving `Controllable`, and
no mech kit exists. This code is dormant.

### Felt gravity

`flight.rs` is a pure function of its inputs (no ECS, testable without the engine):

- `FlightState` is what the fleet is doing: `thrust_g` along the ship's aft axis, `spin_g` at the
  occupant's radius in a rotating section, `dampeners_online`. The default is parked: no burn, no
  spin.
- `felt_gravity(state, dampener)` adds thrust and spin as perpendicular vectors (a drum spun on
  the thrust axis), so the magnitude is the hypotenuse and "down" inside a spinning drum leans
  away from the floor by `atan(thrust / spin)`: about 2.9 degrees at the 0.05 g cruise, 78.7
  degrees in a 5 g evasion burn, when the floor is effectively a wall.
- The inertial dampeners cancel up to `thrust_cancel_g` of the THRUST term and bill
  `watts_per_g` for what they cancel. Sized for cruise (0.15 g), they erase the cruise lean
  entirely and are simply outmatched by a 5 g burn, so the drama needs no special case. `raw_g`
  is what the structure feels (dampeners protect occupants, not the hull); `felt_g` is what a
  body feels.
- `harm_per_sec(tolerance, felt_g)` is zero up to `safe_g`, then linear, reaching `harm_per_sec`
  at `harm_g` and climbing past it.

Wiring, every frame: the engine keeps `EngineState::flight` and `flight_data` (loaded at boot,
`src/engine/engine_boot.rs:362`), computes `felt_gravity` into the frame's `BodyPlace`
(`src/engine/frame_bridges.rs:58`), and `survival_env` publishes it as the `felt_gravity`
DataStore slot and puts `felt_g` into the body's `EnvironmentContext::g_load` aboard
(`src/engine/survival_env.rs:222-229`, `:271`). The FoodSystem harms the body with the `crew`
row (`food.rs:1490`), and the farm harms crops with the `plant` row
(`farming/mod.rs:1031-1037`, on real seconds a frame at a time). Nothing writes `flight` after
boot, so in play the felt gravity from the drive is always 0 and nobody is harmed.

## 3. Data and modding

### `data/vehicles/kits.ron` (RON list of `VehicleKitDef`)

| Field | Unit | Meaning |
|---|---|---|
| `kit_item` | id | the kit's `items.csv` id (consumed on deploy) |
| `vehicle_item` | id | the assembled vehicle's `items.csv` id |
| `display_name` | text | the vehicle's name in the world |
| `body_m` | m (length, height, width) | the body box |
| `cabin_m` | m | the cabin box |
| `cabin_offset_x` | m | cabin forward (+) or back (-) of the body centre |
| `wheel_radius_m` | m | four wheels at the body's corners |
| `speed_mps` | m/s, default 6 | driving and self-driving speed |
| `starter` | bool, default false | parked ready in a brand-new home |

Shipped: `truck_pickup_0` (8 m/s), `rover_0` (6 m/s), `car_nova_1975_0` (12 m/s, the starter).
The file is read once at startup (`src/engine/registries.rs:229`, through
`embedded_data::load_data_or_embedded`; a file that cannot be read falls back to the built-in
copy and says so in `game.log`), so a change needs a restart. Adding a vehicle is a row here plus
its two `items.csv` rows and, optionally, a recipe: the step-by-step guide is
[docs/user/creating/vehicle.md](../user/creating/vehicle.md). The relay reads the same file to
know each vehicle's speed (`src/relay/handlers/move_check.rs:446`).

### `data/ship/flight.ron` (`FlightData`)

- `drives`: `id`, `label`, `cruise_thrust_g`, `max_thrust_g`, `description`. Shipped:
  `fusion_torch` (0.05 g cruise, 5 g most) and `chemical_maneuvering` (0, 0.3 g).
- `dampener`: `thrust_cancel_g` 0.15, `watts_per_g` 40,000.
- `tolerances`: `id`, `safe_g`, `harm_g`, `harm_per_sec`. Shipped: `crew` (1.5, 4.0, 2.0 health
  a second), `plant`, `livestock`.

Read at boot by `FlightData::load`. A missing or broken file is not fatal: it gives no drives and
no tolerance rows, so nobody is harmed (it fails safe on purpose, since its job is to decide when
to damage the player). The file's header table and comments explain why `cruise_thrust_g` must
stay small (a high cruise tilts every rotating habitat past usable) and why raising the dampener
above about 0.5 g would quietly ruin the design.

### `schemas/vehicle.toml`

A schema for a richer format (mass, acceleration, fuel, hull points, shields, thrusters, terrain
types) in a `data/vehicles.csv` (never made) that does not exist, with Rapier physics, kira audio and GLTF
models. Nothing loads it. The modder guide says to ignore it; treat it as a written plan, not a
description of the game.

## 4. Interfaces

- **DataStore channels:** `deploy_kit_request` (`Mutex<Option<String>>`), `summon_vehicle`
  (`Mutex<Option<u64>>`, entity bits), `vehicle_kit_registry` (`VehicleKitRegistry`),
  `creative_mode`, `camera_position` / `camera_forward` / `camera_yaw` (where a vehicle deploys),
  `flight_data` and `felt_gravity` (read by food and farming). Dormant: `enter_vehicle`,
  `exit_vehicle`, `mech_input`.
- **Components** (`humanity_core::ecs::components`): `Vehicle`, `VehicleSeat`, `VehicleRoute`,
  `Velocity`, `Name`; `EnvironmentContext::g_load`.
- **Engine state:** `EngineState::driving_vehicle`, `targeted_vehicle`, `follow_vehicle`,
  `flight`, `flight_data`; `GuiState.acting.pending_deploy_kit`, `pending_summon_vehicle`,
  `pending_follow_vehicle`, `vehicles` (the Inventory list), `vehicle_prompt`.
- **Systems:** `VehicleSystem` is registered in `src/engine/sim_boot.rs:401`; the crafting system
  spawns factory vehicles; the save writes and restores them.
- **Wire:** `MoveDecl::Vehicle { vehicle }` (`crates/humanity-ship/src/moves.rs:139`), the
  relay's move check.
- **Drawing:** `src/engine/frame_lists_world.rs:40-75` draws each vehicle as a body box, a cabin
  box and four wheels from its kit's proportions.

## 5. Rules that must stay true

- **Look up before you take.** An unknown kit costs nothing; one kit makes exactly one vehicle,
  however often the request repeats. Tests (`vehicles/mod.rs`, `deploy_tests`):
  `unknown_kit_is_refused_and_nothing_is_consumed`,
  `one_kit_cannot_become_two_vehicles_across_repeated_requests`,
  `deploy_without_the_kit_in_survival_is_refused`, `creative_mode_deploys_without_consuming`.
- **The shipped kits parse and name real items**, each with a positive speed:
  `kit_registry_parses_the_shipped_data_file`, `shipped_kits_have_transit_speeds`.
- **A vehicle you watch drives at its real speed at any clock speed:**
  `a_summoned_vehicle_drives_at_its_real_speed_whatever_the_clock_speed`; and arrives and parks:
  `summoned_vehicle_drives_to_the_player_and_parks`; summoning validates its target:
  `summon_validates_its_target`.
- **The driver wins over a self-drive route** (entering and every driving frame remove it).
- **Cruise is boring and a 5 g burn is deadly**, by the shipped numbers (`flight.rs`,
  `data_tests`): `ordinary_cruise_harms_nobody`, `a_five_g_burn_really_does_kill_a_crop`,
  `the_shipped_flight_data_parses_and_is_sane`.
- **Dampeners flatten the cruise lean and cannot save you from an evasion burn**, never bill for
  thrust that is not there, never invert it, never protect the hull (`flight.rs`, `tests`):
  `a_cruise_sized_array_flattens_the_floor_completely`,
  `the_same_array_cannot_save_you_from_an_evasion_burn`,
  `dampeners_never_overshoot_into_negative_thrust`, `dampeners_do_not_protect_the_structure`.
- **A bad tolerance row never puts NaN into health:** `a_degenerate_tolerance_row_is_survivable`.
- **The body's and the crops' g-load paths read the same number:** `food.rs`
  `g_load_wiring_tests`; `farming/clock_tests.rs` (the burn harming crops on real seconds).

## 6. Limits and known gaps

- **Nothing produces a g-load in play.** `EngineState::flight` stays at its default, so the burn
  consequences are tested but never felt. The ship's orbit is closed-form kinematics with no
  forces ([gravity-and-movement.md](gravity-and-movement.md), "Nothing can currently PRODUCE a
  g-load"): a flight plan with thrust over time has to be authored first.
- **The `livestock` tolerance row is read by nothing** outside the data test: animals take no
  harm from g-load (the design's "one genuinely new mechanism",
  [gravity-and-movement.md](gravity-and-movement.md)).
- **The dampener draws no power.** `data/ship/flight.ron` says the array is "wired as a
  priority-1 PowerConsumer so the electrical sim sheds it first", but no code makes it a power
  consumer; `dampener_watts` is computed and read by nothing.
- **Driving is arcade movement, not physics.** The vehicle slides in the flat plane at a fixed
  speed: no acceleration, no terrain following (its height never changes), no collision with
  walls, built pieces or other vehicles, no fuel. A summoned vehicle drives in a straight line
  through anything.
- **One seat.** Every vehicle has one `pilot` seat; the occupant is the string `"player"`, not a
  person's key. Vehicles are not shared with other players in a shared world.
- **Boxes, not models.** Vehicles are drawn from `kits.ron` proportions.
- **No way down for Normal play.** In Normal mode nobody can leave the ship; the Dev page's
  Travel and Land and F9 flight are the only ways off (PRIORITIES, "A gap the Normal-mode default
  exposes", 2026-10-05). [leaving-the-ship.md](leaving-the-ship.md) is a proposal, undecided.
- **The mech code is dormant** and no mech kit exists.
- **Stale comments:** `VehicleRoute`'s doc (`crates/humanity-core/src/ecs/components.rs:917-920`)
  still says it drives "on game time"; it has run on real seconds since 2026-10-04.
  `schemas/vehicle.toml` names `vehicles/mod.rs` as applying Rapier forces, which it does not.
- **Every vehicle is built at `workbench_0`**, and the `assemble_*` kit recipes lack real bills
  of materials (PRIORITIES, "Economy and crafting follow-ups", 2026-10-04).

## 7. What is next

Written plans:

- **Getting down to a planet:** [leaving-the-ship.md](leaving-the-ship.md) proposes a scheduled
  fleet shuttle to a field, with twelve questions for the operator. Undecided.
- **The gravity arc:** [gravity-and-movement.md](gravity-and-movement.md) sets the order: author
  the burn state (a flight plan), then the g-load consumers already wired, then lateral momentum
  and the locomotion toolkit (mag boots first). Its section "Interstellar travel: no FTL, decided
  2026-09-15" records the travel decision.
- **A vehicle bay:** [decision-briefs.md](decision-briefs.md) Brief 1 (zones replacing the
  assembler machine), absorbed by [ship-superstructure.md](ship-superstructure.md). Not answered.
- **Vehicle stations and kit costs:** the right station per vehicle class, and real bills of
  materials for the `assemble_*` recipes (PRIORITIES, "Economy and crafting follow-ups").

Suggestions (this writer's, not decided): wire the dampener's draw as the power consumer its data
file describes before any burn is authored, so a burn is a power crisis from its first day; and
either use `MechState` or remove it under the KISS rule once a mech design exists or is declined.

## 8. A shuttle for every player (a proposal, 2026-12-26)

<!-- planned files: data/ships/kinds/shuttle.ron -->

The operator, 2026-12-25: "This is also a good opportunity to figure out a personal transport craft for each player. Like a shuttle. Combat
worthy but, no teleportation."

Everything below follows from one list of numbers, `SHUTTLE` in
[shuttle.js](../reference/research/2026-12-23-mothership-family/shuttle.js), which also draws the sheet (`node shuttle.js <folder>`: from
the side, from above, cut open with four people in it). Nothing is built. Sources and judgements are in
[the study's README](../reference/research/2026-12-23-mothership-family/README.md).

**What it is.** One to four people, a cabin you can stand up in, a lock with a door on each side and a docking ring on the roof, one bay
for whatever the trip needs. It drops out of the hatch under your home, flies round the fleet, lands on a planet and comes back.

| | | Why so |
|---|---|---|
| Size | 17 x 10.9 m, 8.5 m high on its legs | An F-22's size: it stands in the 55 x 55 m hangar (13 m high) with room to walk round it, fits a visitors' berth (19 x 13.6 m), and the arm under the ring can catch it |
| Weight | 20 t empty, 3 t in the bay, 85 t of fuel | An eighth is kept in hand for what a first sketch forgets |
| Main engines | 4 x 230 kN, methane and oxygen, two on each side of the ramp | Real engines of today's kind, with no reactor: one that has just run is deadly to stand near for days, and this craft lives under a home. If one fails, its opposite shuts off too |
| Landing engines | 8 x 45 kN in the flanks, tipped outward | As on the Dragon capsule: no holes in the heat shield. Six still hold it up |
| Speed it can gain or lose | 5.6 km/s with a full bay | Enough to go down to Mars and come up again without help |
| Push | 0.9 g with full tanks, 4 g nearly empty | 4 g is what a rested person bears for minutes, chest first |
| Air and food | four people for 7 days, or one for four weeks | |

**Where it goes, in real time.** It has no jump. Between the stars it rides in its hangar while the ship's disc jumps.

| Trip | Speed changes | Fuel | How long, and what it needs |
|---|---|---|---|
| Round the fleet, 60 m/s out and back | 120 m/s | 0.9 t | Minutes to hours. Dropped from the hatch it leaves at the rim's 152 m/s for nothing |
| Ship to Earth's ground, slowed by the air | 2.8 km/s | 27 t | 5 hours down, then 6 passes through the thin top of the air: 27 hours in all. The shield reaches 1,500 °C |
| The same, slowed by its engines | 5.2 km/s | 75 t | 8 hours, and it lands with nearly empty tanks |
| Low orbit to the Moon's ground and up | 3.7 km/s | 42 t | By itself |
| Low orbit to Mars's ground and up | 4.9 km/s | 68 t | By itself |
| Earth's ground to the ship | 9.4, then 5.1 km/s | two fillings | **Not by itself.** A booster gives the first 3.8 km/s and flies back; the shuttle does the rest to low orbit, fills up there and climbs to the ship |

- **Earth is the honest exception.** No craft of this size with real engines climbs from Earth to an orbit 35,870 km up alone ([leaving-the-ship.md](leaving-the-ship.md) 2.4).
  So the way home from Earth is a place you go to: a pad with a booster, and a filling station in low orbit. Both are things for players to build, run and defend.
  **Simplified mode:** fuel lasts, and it flies up from anywhere by itself. The screen says that this part is not real.
- **Fuel is worth something.** Making one full tank takes 655 MWh, 3.7 hours of all the power the ship uses on an ordinary day. A hop round the fleet takes a hundredth of that.

**The seats turn with the push,** by themselves. Under main engines you are pressed into the backrest. When it hovers you sit upright. On the way into a planet's air the belly
brakes at 1.5 g, and the seat tips back until you lie on your back. A small arrow shows where the push comes from, and "less movement" keeps the view level.

**Fit to fight,** by real rules:
- **Point defense:** two turrets, on the back and at the tail, each a 50 kW beam of light, the class the Army has put on a truck. At 10 km it burns through 3 mm of aluminum in 4 seconds, at 50 km in a minute and a half. So near things die fast, and distance protects.
- **Heat is the limit.** Two thirds of that power stay aboard as warmth, 200 kW, nearly forty times what the craft's coolers can shed. So water boils away instead: 40 minutes of fire, and the battery lasts 10 without a pause. A heat gauge tells you when to stop and turn away.
- **The bay** (3.4 x 2.4 x 2.2 m, 3 t) holds one thing at a time: a cargo box, a launcher with eight missiles, a rescue room with two beds, mining drones, a grapple for salvage. It opens to the tail as a ramp and to the roof as doors, and swapping takes minutes in a hangar.
- **Armor:** 35 kg/m2 round the cabin alone, behind an outer skin that breaks up grit first. The tanks behind the seats are the thickest shield there is. The rest of the hull may be holed and still get you home.
- **What it may fire at** stays as decided: things that are not people, and sport by consent. On a Peaceful server the launcher stays in the hangar and point defense shoots only at debris.

**One file, one craft, everywhere.** The hull is nine cross sections. Change them, the fins or the colors and the picture, the weight, the reach and the heat follow:

```ron
// data/ships/kinds/shuttle.ron (planned): the sizes in metres, x from the tail to the nose
(
    name: "Shuttle", people: 4, long: 17.0, legs: 0.95, nose_radius: 2.0,
    //      x,   half width, belly, top, how square
    hull: [(0.0, 3.70, 0.75, 3.50, 0.60), (1.2, 4.15, 0.45, 3.95, 0.60), (5.0, 4.45, 0.10, 4.30, 0.65), /* six more */],
    fins: (foot: (0.1, 4.6), root: 3.6, up: 3.9, out: 2.0, tip: (0.0, 1.7)),
    main: (count: 4, push_kn: 230, burn_s: 370), lift: (count: 8, push_kn: 45, burn_s: 320, tipped_deg: 12),
    fuel_t: 85, days: 7, point_defense: (count: 2, light_kw: 50, water_kg: 200),
    bay: (size: (3.4, 2.4, 2.2), most_t: 3.0, takes: ["cargo_box", "launcher", "rescue_room", "drones", "grapple"]),
    paint: (hull: "#eceae4", belly: "#2c313a", band: "#b4442c"),
)
```

A second kind is a second file: the four-seater the size of a small helicopter that a hangar spot starts with ([master plan](mothership-master-plan.md), "Private craft") flies round the
fleet but lands nowhere with air, and the 12-seat craft comes after the shuttle. The same file draws it in the line round the ship, in the
arrival film's traffic, in the hangar under a home and in a fight ([master plan 1.33](mothership-master-plan.md)).

**What it costs to run.** Near you about 6,000 triangles, far away a few hundred, past 2.5 km a point of light. Each game works out a coasting shuttle's place from its last burn and the clock,
so only burns are sent, about 60 bytes each; hovering, docking and fighting send 10 small updates a second to those within sight; a walking person sends 15 today. Flames and glow are never sent.

| Rung | What is built | Checked by |
|---|---|---|
| 1 | The file, the model made from it, and one parked in the hangar under your home. You can walk in, sit down, change its colors | Standing in the hangar |
| 2 | The same model in the line round the ship and in the arrival film | The film's own rungs |
| 3 | It flies: out of the hatch, round the ship, back to the arm or the harbor. Pilot helps on by default | A round trip, by hand and by itself |
| 4 | The bay, the box and the rescue room; fuel and air that run down | A delivery between two rings |
| 5 | Point defense, heat, the launcher | A drill against drones |
| 6 | Down to a planet: passes, glow, landing; the booster and the filling station for the way up from Earth | Silverdale and back |

**What this changes.** "Small craft jump" (2026-11-03) no longer holds for the players' own craft. Open: whether the ride that brings a newcomer
([game-setting-and-intro.md](game-setting-and-intro.md), the arrival's first step) still comes out of a jump. Recommended: no, it comes from the line round the ship, as everybody's does.

## 9. Where to look

- `crates/humanity-systems/src/vehicles/mod.rs`: kits, deploy, summon, transit, the dormant
  enter/exit and mech code; tests `deploy_tests`, `transit_tests`.
- `crates/humanity-systems/src/flight.rs`: `FlightData`, `FlightState`, `felt_gravity`,
  `harm_per_sec`; tests `tests`, `data_tests`.
- `src/engine/frame_keys.rs:478-514`: E enters and leaves.
- `src/engine/frame_collide_drive.rs`: driving and the follow camera.
- `src/engine/frame_look_env.rs:92-131`: the vehicle you face and its prompt.
- `src/engine/frame_lists_world.rs:40-75`: vehicles drawn.
- `src/engine/sim_boot.rs`: starter vehicles made (`starter_vehicles`) and parked at the home's
  berth, with what the dock printed (`park_arrivals`); `src/engine/home_plot.rs`: carried with the home (`carry_berth_vehicles`).
- `src/save_load.rs:284`, `:646`: vehicles saved and restored.
- `crates/humanity-systems/src/crafting/mod.rs` (`deliver_outputs`): a finished vehicle, on its machine's pad or to the berth.
- `src/gui/pages/inventory.rs`: Deploy, the Vehicles section, Summon and Follow.
- `src/engine/frame_bridges.rs:58`, `src/engine/survival_env.rs:222`: felt gravity into the body.
- `crates/humanity-systems/src/food.rs:1490`, `farming/mod.rs:1031`: its two consumers.
- `data/vehicles/kits.ron`, `data/ship/flight.ron`, `schemas/vehicle.toml`.
