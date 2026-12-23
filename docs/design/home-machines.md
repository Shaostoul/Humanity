# Home machines: what stands in a home, laid out from data and run by the simulation

**Status (2026-12-12):** built. The data-driven layout dates from v0.427 (First-Playable
groundwork); ports and sized cables from v0.605; per-island power and water from v0.607 and
v0.608; the buildability report from v0.524; the ship's own machines split into
`data/machines/ship.ron` on 2026-10-03 (ship homes increment 1a); grow plots drawn at real spacing
on 2026-09-26, built off the main thread from 2026-09-27; the ship's reactor feed taps on
2026-09-27; measured day draw on 2026-10-22; whose a machine is (household or ship) on 2026-11-21;
screen walls on 2026-11-27; owner-set machine settings (companion play rung 2) on 2026-11-29; one
machine catalog with furniture apart, hand items moved into storage and home rows measured from the
design's trunk on 2026-12-12 ([minimum-home.md](minimum-home.md) rung 1). Checked against the code
2026-12-12 (sections 2.2, 2.3, 2.10, 3.1, 3.3, 3.5 and 5). Checked against the code 2026-12-20: section 2.1's table (`data/homes/starts.ron`). Checked against the code 2026-12-21: how a grow medium matches a machine (section 2.8, `data/garden/grow_media.ron`). Planned: runs that replace straight connections and are checked on their routed length
([spline-routing.md](spline-routing.md) rung 1), and the closed-loop test engine
([closed-loop-test.md](closed-loop-test.md), phase 2). Nothing here is dormant.
**Code:** `crates/humanity-ship/src/machines.rs` and `crates/humanity-ship/src/machines/`
(`catalog.rs`, `owner.rs`, `day_energy.rs`, `screen_walls.rs`); `src/engine/home_spawn.rs`,
`src/engine/home_meshes.rs`, `src/engine/plant_layout.rs`, `src/engine/plant_pass.rs`;
`crates/humanity-systems/src/grow_machines.rs`, `electrical.rs`, `plumbing.rs`, `ship_power.rs`,
`machine_levels.rs`, `home_actions/`.
**Data:** `data/machines/catalog.ron` (every type) and the four machine files beside it, `data/homes/starts.ron`, `data/garden/grow_media.ron`,
`data/plants_visual.ron`, plus the files listed in section 3.
**Related:** [utility-wiring.md](utility-wiring.md) (ports and cables),
[ship-life-support.md](ship-life-support.md) (air, water, the reactor),
[closed-loop-test.md](closed-loop-test.md), [conduits-node-graph.md](conduits-node-graph.md),
[home-grid.md](home-grid.md) (section 17, the earlier home docs' decisions),
[self-sufficiency.md](self-sufficiency.md), [grid-hierarchy.md](grid-hierarchy.md),
[in-world-screens.md](in-world-screens.md), [companion-play.md](companion-play.md),
[ship-homes-and-logistics.md](ship-homes-and-logistics.md).

## 1. What it is for

A home in HumanityOS is two halves: the building (walls, floors, rooms; its design file is
`data/homes/<kind>.ron`) and the machines that stand in it. "Machine" here means anything placed in
a home that is not part of the building: solar panels, batteries, a cistern, aeroponic towers, grow
beds, an air handler, a stove, but also beds, chairs, wardrobes, wall screens and mirrors.
Furniture is a machine with no power or water role.

The machines are what make a home self-sufficient or not. Each one is a row of data with real
figures (watts, litres a minute, kilograms of carbon dioxide a day), and the simulation runs them:
a panel follows the sun, a battery charges and discharges, a pump only moves water while it has
power, a grow light lights the crops nearest it. The pages read the same rows, so the Home page's
energy, water and food loops, the build editor's meters and the buildability report all describe
the home that is actually standing.

Two rules shape everything below:

- **Infinite-of-X.** A new kind of machine is a new catalog row, a new machine in a home is a new
  instance row. No Rust change.
- **No magic transmission** (the operator's rule, [utility-wiring.md](utility-wiring.md)). Power
  and water travel only through connections. A load that is not wired to a source does not run.

## 2. How it works

### 2.1 Which file a home loads

The live save records a start and a household (`humanity_systems::persistence::live_save::ActiveHome`).
`data/homes/starts.ron` names each household's machine file, and
`humanity_ship::machines::home_ron_path` (`machines.rs:1594`, native only) joins it to
`data/machines/`. `live_save::active_home_machines_path` is the call everyone uses. A household the
start lacks falls back to the start's first household; a start the file lacks falls back to the
default start (`Starts::household`).

| Start (`starts.ron`) | Household | Machine file |
|---|---|---|
| homestead (default, the only start) | Just you | `home_cell.ron` |

(Updated 2026-12-20: the cabin and apartment starts are gone, and the homestead's family of three
with them.) `home.ron` and `home_solo.ron` stay beside it as the two-storey test homes the engine's
tests furnish (`humanity_ship::test_homes::TWO_STOREY_HOUSEHOLDS`); no start offers them.

Every household file sets `ship_machines: Some("ship.ron")`, so `ship.ron` (the Commons' gardens,
fish tank, humidifiers and market stalls, the mess halls' tables, the respawn pods) is merged into
every household's layout.

### 2.2 Loading

1. `MachineHome::load` reads the one catalog, `data/machines/catalog.ron`
   (`MachineCatalog::load`, `machines/catalog.rs`), then the file, each from disk, else the copy
   built into the exe (`humanity_core::embedded_data`), so a fresh install with no data folder still
   has a home. The home's `catalog` is the catalog's types with the file's own `overrides` over
   them (`resolve_catalog`); it is never written to a file. A parse error logs a warning and
   returns `None`.
2. If the file names `ship_machines`, that file is loaded over the same catalog and merged
   (`merge_ship_machines`): its rows, arrays, screen walls, connections, loops and conduit graph
   are appended, and any override of the ship file's is applied where the household file overrides
   that type nothing. The ship's loop names and conduit node ids are remembered in `ShipPart`,
   because those carry no zone and the save must send exactly those back.
3. Every caller above the ship crate loads through `humanity_systems::grow_machines::load_home`,
   which also fills `MachineHome::grown`: each grow machine type's food a day, computed from its
   crops (section 2.8). A bare `load` leaves it empty.
4. A character who has edited their home outside the Dev mode has their own household rows in
   their save. `engine::own_home::machines_for_world` puts them in place of the file's household
   part with `MachineHome::set_household_rows` (`machines.rs:1881`); the catalog and the loops stay
   the data file's, so a later fix to a machine's figures reaches every character.

The layout is read at startup (`src/engine/engine_boot.rs:126`) and again whenever the live save's
home is built or its start changes (`save_slot::build_home`, `change_start`, through
`reload_household`). There is no hot-reload gate for `data/machines/` in
`src/engine/hot_reload_gates.rs`: a hand edit shows at the next start or home build.

### 2.3 Expanding and placing

`MachineHome::all_instances` (`machines.rs:3181`) is what everything iterates: the explicit
`instances`, then every `arrays` grid expanded row-major (ids `<id_prefix>_0`, `_1`, ...; rows step
along +z, columns along +x; every cell at the array's `rotation`, 0 unless it names one), then every screen wall expanded into one
screen per page (`screen_walls::expand`).

`MachineHome::placements` (`machines.rs:3104`) turns those into `PlacedMachine`s, the renderer-free
record of where each machine stands and what it looks like:

- An instance's `offset` x and z are **zone-local** metres from the `frame` of the ship zone it
  names (`zone`, "home" by default); y is up from that zone's floor. The home zone's frame is its
  design's trunk point (`HomeDesign::trunk`, from the home's corner; `ShipStructure::machine_frame`,
  since minimum-home rung 1, 2026-12-12), every other zone's is its min corner. So a home's
  machines ride its plot wherever the plot is on the ship (since increment 1a) and follow its trunk
  wherever the trunk stands in the home.
- `zone_world_pos` keeps the machine's whole footprint inside the zone box (`plan_half_extents`
  turns the footprint by the machine's yaw), measuring from the frame, and adds the zone's origin.
  A stale zone id falls back to "home", then to the first zone (`resolve_zone_rect`).
- A sphere is lifted by its radius so it rests on the floor. A screen resized in the editor
  (`screen_size_m`) gets a body that fits its picture and a pixel size that follows its shape
  (`body_size_for_display`, `screen_px_for_shape`).
- With no ship structure (`zones = None`) the older room-relative mode applies: the offset is from
  the named room's centre and a machine whose room is missing is skipped.

`room` on an instance is a label in a zone home (the room id it stands in, spelled as the home's
design spells it); the test `every_placed_machine_stands_inside_the_room_it_names` holds it true.

### 2.4 Spawning machines into the simulation

`src/engine/home_spawn.rs` makes one ECS entity per placed machine that has a live role
(`spawn_home_machine_entity`, `home_spawn.rs:140`). From the catalog row it attaches:
`HomeMachine`, `MachineInstanceId`, `MachineType`; for a power role a `PowerCircuit { island }` and
a `PowerGenerator` (solar or generator; a fuelled backstop also gets `BurnsFuels`), a
`PowerConsumer`, or a `Battery`; the water roles and `PlumbingCircuit` island; and one component per
behaviour flag (`Irrigator`, `GrowLight`, `PollinatorHive`, `Ventilator`, `Humidifier`,
`AirHandler`, `Co2Scrubber`, `SpaceHeater`, `HeatPump`, `FuelStove`, `Thermostat`, `HouseholdUse`),
a `Container` for a vessel, and an `AutoRefine` for a machine that runs a recipe by itself. A
machine with no live role (a chair, a tower) gets no entity.

It happens three ways:

- **In the menu**, `spawn_home_power_entities` (`home_spawn.rs:12`) spawns the entities without
  meshes, so the Home page reads live power before the world loads.
- **On world entry**, every `HomeMachine` entity is despawned and spawned again with its position.
- **On a build-editor edit**, `rebuild_machine_objects` (`home_meshes.rs:858`) re-places
  everything and `sync_machine_entities` (`home_meshes.rs:790`) diffs placements against live
  entities by instance id: a new machine is spawned, a removed one despawned (its owner-set
  settings forgotten), a moved one has its transform updated.

What a machine holds (a battery's charge, a tank's litres, a vessel's contents) is carried across
those respawns and across a restart by `humanity_systems::machine_levels`, keyed by instance id.

### 2.5 Islands and the ship's feed

`electrical_islands` and `water_islands` (`machines.rs:3006`, `:3013`) run a union-find over the
connections and conduit edges of one kind ("power" or "water"), walking through conduit nodes, and
number each connected group of machines. An unwired machine is its own island. Every entity gets
its island, so the simulation flows power and water per circuit, never globally.

`spawn_home_feed_taps` (`home_spawn.rs:85`) then gives every power island a feed tap to the ship's
reactor (`humanity_systems::ship_power`): islands holding any household machine are tapped as the
player's home (`PLAYER_HOME`), islands of ship machines only as the ship's (`SHIP_MACHINES`), and
each ship machine's entity is marked `ShipMachine` so the household's readouts leave it out. The
reactor and its ledger: [ship-life-support.md](ship-life-support.md), section 8.

### 2.6 Running

- **Power.** `ElectricalSystem` (`crates/humanity-systems/src/electrical.rs`) sums each island's
  generation and loads. Short of supply, it feeds loads in `priority` order (1 critical, 5 optional)
  and sheds the rest. A fuelled backstop genset runs only when its island is short and its
  batteries low, and only on a fuel its data names. In the default Station-supplied mode a tapped
  island counts the reactor as supply, so it sheds nothing, and its surplus goes back to the ship;
  in the Realistic mode the island lives on what it makes and stores. The mode is the
  `life_support` setting (`humanity_systems::life_support::Mode`).
- **Water.** `PlumbingSystem` (`plumbing.rs`) flows each plumbing island: a producer or consumer
  that needs power only flows while the same entity's `PowerConsumer` is enabled, and the net flow
  fills or drains the island's tanks. A `household_use` fixture's draw is the household's daily use
  of that kind of fixture, split among every such fixture in the zone (two showers share one day of
  showering).
- **Air, heat and the garden.** Air handlers, scrubbers, fans, humidifiers and heaters run from
  `life_support.rs`, `farming/humidity.rs` and `farming/heat.rs`; grow lights from
  `farming/lighting.rs`. Detail: [ship-life-support.md](ship-life-support.md).
- **Production.** A machine with `auto_recipe` runs that recipe against home storage through
  `CraftingSystem` while its inputs last, stopping at `auto_keep` of its first output.
- **The day record.** After it has decided who is shed, the electrical system calls
  `machines::day_energy::record_world` (`electrical.rs:475`): every placed machine's draw this tick
  (and what it asked for while shed) goes into a rolling record of its last 24 game hours, by
  instance id. A machine switched off by its owner asks for nothing.

What a person may set on a machine (what it makes and keeps, on or off, a thermostat's setpoint)
goes through one judge, `humanity_systems::home_actions::act`, from the walk-up card, the Mining
panel or the Your home page: [companion-play.md](companion-play.md).

### 2.7 The figures the pages show

All of these live on `MachineHome` and count **only the household's own machines** (section 2.9):

- `day_draw` (`machines.rs:2335`): a machine's average draw over a day and where the figure comes
  from (`DaySource`): `Measured` once the record holds a whole game day, `Estimated` (the data's
  `average_load_watts`) until then, or `Data` for a work station's idle draw, a battery, or a
  machine with no power role of its own.
- `utility_meters` (`machines.rs:2396`): power, water and data meters, generation against demand
  and a self-sufficiency share; power also shows a backstop's output apart, and in the
  Station-supplied mode what the reactor supplies and what goes back. The framing is teaching, never
  a penalty ([grid-hierarchy.md](grid-hierarchy.md), tier S2).
- `grow_light_report` (`machines.rs:2507`): whether the home's power headroom can carry its grow
  lights.
- `loop_meter_line`: the live line under each loop on the Home page (`HomeLoop::meter`).
- `buildability_report_in` (`machines.rs:2623`): "could you build and run this on Earth?" Its
  checks are Power source, Energy balance (with the battery carrying the night), Wiring (no
  connection to a missing machine), Conduits (every power run sized in copper for ampacity and at
  most 5% voltage drop at 120 V, auto-picking the cheapest that passes or checking a pinned `spec`),
  Power circuit (every load traces through wiring to a real source; a battery alone is not one),
  and Data links (every data run carries its demand over its length). Run lengths are straight lines
  in ship metres between the two machines.
- `ship_share` (`owner.rs`): the ship's machines' food, power and water, shown as the ship's.

Readers: the Construction page (`src/gui/pages/construction.rs`), the Home page
(`src/gui/pages/homes.rs`), `src/gui/pages/home_whose.rs`, and the time away
(`humanity_systems::crafting::away`). Your home's power, water and air widgets
(`src/gui/pages/your_home/systems.rs`, the Ship status page until 2026-12-18) show the live
readings the systems publish instead.

### 2.8 Grow machines and their plants

A **grow machine** is one whose catalog id a grow medium in `data/garden/grow_media.ron` matches
(exact, prefix or suffix). Every shipped medium names its machine exactly but the aeroponic towers
(a prefix): until 2026-12-20 the soil bed took every id ending in "_bed", so the catalog's hospital
bed counted as a potato bed (BUG-573). `home_meshes::publish_grow_plots` (`home_meshes.rs`)
publishes them to the farming system: where each stands, its plots, the floor area of one plot.

`grow_machines.rs` computes each type's food from what the shipped home plants in it (the
showcase, `data/world/showcase.ron`, else the medium's `default_crop`): each plot's plants at the
crop's spacing, times the cited per-plant yield, times the harvest item's mass. That figure replaces
any typed food stat on every card (`MachineHome::stats_for`).

Drawing the plants (`src/engine/plant_layout.rs`, pure geometry, unit tested):

1. `plot_rects` (`:59`) divides the footprint into the medium's `plots`, on the most nearly square
   grid whose cell count is exactly that; a `stacked` medium's plots are shelves, each the whole
   footprint, spaced up the height.
2. `plot_plants` (`:140`) lays one plot's plants in rows at the crop's real spacing, nudged by at
   most 15% of a pitch, with a stable seed so a rebuild never shuffles a bed. Above the per-plot cap
   (`plot_visual_cap` in `data/plants_visual.ron`, 128) it draws that many clumps, each widened by
   the square root of the plants it stands for, never taller.
3. `plot_draw_cap` (`:176`) lowers the cap for a heavy model so a plot stays within
   `plot_vertex_budget` (65,536 vertices).
4. `bake_copy` (`:201`) appends one copy of a stage model to a merged mesh, so a plot of 128 wheat
   clumps is one draw. `shelf_rack_geometry` (`:236`) draws a stacked machine as open shelving.

`src/engine/plant_pass.rs` builds that geometry on its own worker thread (`spawn`, `:152`):
`home_meshes::rebuild_plant_meshes` (`:1316`) decides which machines' crops changed (a signature
gate), the worker builds them, and the frame uploads finished machines about 3 ms at a time
(`PLANT_UPLOAD_BUDGET_MS`, `home_meshes.rs:1775`). A machine keeps its old plants until the new ones
are uploaded. Its own thread rather than rayon's pool, because the particle update borrows that pool
inside the frame.

### 2.9 Whose a machine is

`machines/owner.rs`: a row is the **ship's** when its layout links a ship file and the row stands in
any zone but "home" and "home-pod" (the household's pod under its plot, since 2026-12-18:
[home-grid.md](home-grid.md) section 3; `MachineHome::is_ship_zone`, checked against the code
2026-12-18); every other row is the **household's**. That is the same rule the save uses to
send a row back to `ship.ron`, so whose a machine is and which file holds it cannot disagree. A
household's food, loops, meters, grow-light meter and buildability report count only its own rows
(`instances_of(Owner::Household)`); the ship's are counted apart (`ship_share`). A wire from a
household machine to a ship machine is the household's. Decided by the operator on 2026-11-21
(the module quotes it); before that, the family home's food loop counted the Commons garden.

### 2.10 Saving

- **In the Dev play mode** the build editor's save writes the data files:
  `MachineHome::save` (`machines.rs:1839`) writes the household's part to its file, and
  `save_ship_part` writes the ship's rows to `ship.ron`. Outside Dev the ship's rows are read-only
  (`ShipPart::locked`, `is_locked`): the editor will not select them and the edit methods refuse.
- **In Normal and Creative** the character's edits are kept in their save, never in the shared data
  files (`src/engine/own_home.rs`): `household_rows` (the household's instances, arrays, screen
  walls, connections, conduit graph and payments) goes into `WorldSave::home`.
- A save keeps the file's leading comment block, writes no catalog (the types live in
  `catalog.ron`), writes the file's own `overrides` in sorted order (a `BTreeMap`), and never
  writes `paid`.
- Placing a machine in Normal mode takes one `<type>_0` item from the backpack or home storage
  (`engine::editor::pay_for_machine`, `placement_item_id`); removing it by any path gives it back
  (`own_home::refund_removed_machines`).

Also saved with the home: `machine_levels`, `machine_settings` (owner-set settings),
`machine_day_energy` (the day record) and `ship_supply` (the reactor ledger), all fields of
`humanity_systems::persistence::WorldSave`.

## 3. Data and modding

### 3.1 The machine files

`data/machines/<file>.ron`, RON (Rusty Object Notation, a text format Notepad can edit), one
`MachineHome` per file, and `data/machines/catalog.ron`, the one `MachineCatalog` they all name.
Comments in a file's leading block survive an editor save; comments inside the body do not.

The catalog has two maps (minimum-home rung 1, 2026-12-12): `machines` (88 types) and
`furniture` (21). Furniture has no port, no power and no running part (no storage, recipe,
irrigation, light, heat, screen or camera); `MachineCatalog::problems` refuses furniture that has
one and a machine filed under the "Furniture" palette group, and every piece of furniture is filed
under "Furniture" without writing it. Things a person picks up (a mug, a hammer, a towel) are not
catalog types at all: they are items (`data/items.csv`), kept in the home's storage
(`data/places/seed.json`). A machine file's `overrides` give a catalog type that home's own
figures (`home_solo.ron`'s 20: a smaller shower, sink, tank and the rest); an override never invents
a type (`override_problems`).

Top-level fields of `MachineHome` (`machines.rs:1020`):

| Field | What it holds |
|---|---|
| `ship_machines` | `Some("ship.ron")`: the ship file merged in at load. None: a self-contained file. |
| `overrides` | catalog types given this home's own figures, by id (`MachineDef`, whole); usually absent |
| `instances` | placed machines (`MachineInstance`) |
| `arrays` | grids of one type expanded at load (`MachineArray`) |
| `screen_walls` | walls of page screens expanded at load (`ScreenWall`, [in-world-screens.md](in-world-screens.md) section 6) |
| `connections` | `from`, `to` (instance ids), `kind` ("power", "water", "nutrient", "fuel", "data"), optional `spec` (a cable or medium id; None auto-picks) |
| `loops` | the Home page's energy, water, food and nutrient loops (`HomeLoop`): `name`, `demand`, `supply`, `closes`, `note`; the food loop's `food_demand_kcal` makes its verdict computed |
| `conduit_nodes`, `conduit_edges` | junction points and edges whose ends are a machine or a node ([conduits-node-graph.md](conduits-node-graph.md)); `grid_tie` marks a service entrance |

### 3.2 A machine type (`MachineDef`, `machines.rs:120`)

The fields that matter, all optional unless marked:

- `shape` (required): "box", "cylinder", "sphere" or "pyramid". `size` (required), metres: (width,
  height, depth) for a box or pyramid, (radius, height, _) for a cylinder, (radius, _, _) for a
  sphere. `color` (required): linear 0 to 1 RGB. `label`; `category` groups the build editor's
  palette (default "Machines"; shipped categories include Power, Water, Food, Life support, Kitchen,
  Furniture, Displays).
- `model`: a glTF model drawn instead of the shape (the shape is the fallback when it is missing),
  `model_yaw` turns it inside its box, `clears_skirting` lets it stand against the wall above a
  room's skirting.
- `power`: one of `Solar { peak_watts, average_watts }`, `Generator { watts, fuel_lph, fuels }`
  (0 litres an hour is a free source whose `watts` is its day average; more is a backstop genset),
  `Consumer { watts, priority, idle_watts, average_watts }` (`idle_watts` makes it a work station;
  `average_watts` is the estimate until it has a measured day), `Battery { capacity_wh,
  max_charge_w, max_discharge_w }`.
- `ports`: physical in and out ports by utility (`humanity_core::utilities::Port`). Without them,
  electrical ports are inferred from `power` (`derive_ports`); water ports must be declared.
  `storage`: bulk capacity per utility (litres for fluids). `outlet_media`: what a line leaving it
  carries (water leaving the purifier is `potable_water`), which picks the pipe markings.
- Behaviour flags, each spawning its component: `irrigates`, `lights_crops`, `pollinates_crops`,
  `ventilation_m3_h` (with `co2_setpoint_ppm`), `humidifies_l_h`, `dehumidifies_m3_h`,
  `scrubs_co2_kg_day`, `heats_w` (with `heat_setpoint_c`, `heat_setpoint_range_c`, `heat_cop` for a
  heat pump, `burns_fuel` for a stove, whose `combustion_air` has no default on purpose),
  `household_use`.
- Production and storage: `auto_recipe` (an id in `data/recipes.csv`) and `auto_keep`;
  `container_type` (an id in `data/containers/types.csv`); `level_gauge`.
- Use: `provides: Some("rest")` makes E sleep at it; `anchors` names rows of
  `data/characters/interactions.ron` (where a person sits, lies or works on it).
- Display: `screen`, `camera` and `camera_px` (default 640 x 360), `mirror`.
- `stats`: readouts on the info card. Some are still authored strings; a grow machine's food line is
  replaced by the computed figure.

### 3.3 A placed machine (`MachineInstance`, `machines.rs:854`)

`id` (unique across instances and array cells), `machine` (a catalog id), `room` (a label in a zone
home), `offset` (zone-local x, z from the zone's frame, the trunk in a home; y up from the zone floor), `rotation` (degrees about up; 0 faces
north, -z), `zone` (default "home"), and for a screen `screen_source` and `screen_size_m`.
`MachineArray` has `machine`, `room`, `origin`, `rows`, `cols`, `spacing` (x step, z step),
`rotation` (every cell's turn, degrees, default 0; 2026-12-19), `id_prefix` and `zone`.

### 3.4 Other files the machines read

| File | What for |
|---|---|
| `data/homes/starts.ron` | which household loads which machine file |
| `data/garden/grow_media.ron` | which machines grow crops, their plots, `stacked`, what may be sown (`takes`), the garden controls |
| `data/plants_visual.ron` | `plot_visual_cap`, `plot_vertex_budget`; hot-reloads (the plants rebuild next frame) |
| `data/towers/aeroponic_configs.ron` | a tower's shape (height, width, cups and their spiral, reservoir) and plantings |
| `data/items.csv` | `<type>_0` items that place a machine in Normal mode; fuel ids |
| `data/recipes.csv`, `data/containers/types.csv` | `auto_recipe`, `container_type` |
| `data/characters/interactions.ron` | interaction anchors |
| `data/piping/marking_schemes.ron`, `data/piping/pipe_materials.ron` | line colours and markings; cable sizes |
| `data/life_support.ron`, `data/garden/humidity.ron`, `data/ship_power.ron` | the air, heat and reactor figures |

### 3.5 How a modder adds a machine

1. **Define the type.** Add a row to `data/machines/catalog.ron`: under `machines` with shape,
   size, colour, label, category, and whichever of `power`, `ports`, `storage` and behaviour flags
   it needs; under `furniture` if it has none of those. Something a person carries is an item in
   `data/items.csv`, not a type. A home that needs different figures for it (a one-person shower)
   copies the whole definition into its own file's `overrides` and changes it there; a household
   never overrides a type the ship places (test below).
2. **Place it.** Add an `instances` row with a new `id`, the `machine` id, the `room` it stands in,
   an `offset` from the trunk (in the home's zone) and a `rotation`. For a grid, add an `arrays` row.
3. **Wire it.** Add `connections` from a source to it ("power", "water", ...). Leave `spec` out to
   let the report pick the cable.
4. **If it grows food**, add or extend a medium in `data/garden/grow_media.ron` that names its id
   (`match_exact`; a suffix also catches machines that grow nothing). **If players should place it in
   Normal mode**, add a `<type>_0` item to `data/items.csv`.
5. **Restart** the game (the file is not hot-reloaded), open the build editor (B) and read the
   buildability report and meters. Run `just validate-data`: it runs the machine tests whose names
   hold "parses" or "shipped".
6. In `home.ron` and `home_solo.ron`, the `loops` block states machine counts in prose ("8 solar
   panels"). Adding or removing a machine with a power, water, food or nutrient role makes that text
   wrong: update it (the file's header says so). Furniture is free.

Or do all of it in the build editor in the Dev play mode, which writes the same file.

## 4. Interfaces

- **Calls in:** the engine (world load, `home_meshes`, `home_spawn`, the editor in
  `src/engine/editor.rs` and `src/gui/pages/construction.rs`, `own_home`, `save_slot`, `crowd_walk`
  for furniture footprints), the pages (section 2.7), the simulation (`grow_machines`, `crafting::away`).
- **Calls out:** `humanity_core::utilities` (ports, cable and data-link checks),
  `crate::pipe_marking` (connection colours), `crate::starts` (household file),
  `humanity_core::embedded_data` (built-in copies).
- **ECS components** made from the data: section 2.4. **DataStore keys:** `machine_day_energy`
  (`day_energy::KEY`), the reactor's `ship_power` and its ledger, `water_status`.
- **Settings:** the `life_support` level (Station-supplied or Realistic), the play mode (Dev writes
  data files; Creative and Dev place machines free).
- **Dev IPC:** `{"select_machine":"<id>"}` selects a placed machine in the build editor and turns
  the editor's camera to it (`src/engine/ipc.rs`). The live power, water and air readings are the
  IPC's `home_systems` block (`src/engine/home_probe.rs`), which the dev MCP's `game_home_state`
  returns ([docs/ai/mcp.md](../ai/mcp.md)).
- **Relay:** none. `home_ron_path` is behind the `native` feature; the relay never loads a home's
  machines.

## 5. Rules that must stay true

Each with the test that holds it (in `crates/humanity-ship/src/machines.rs` unless named):

- The shipped files parse and every instance resolves: `parses_the_shipped_home_layout`,
  `home_solo_variant_parses_and_all_instances_resolve`.
- Every connection end is a real machine; removing a machine prunes its connections and conduit
  edges: `remove_instance_prunes_connections`, `buildability_flags_a_dangling_connection`.
- A generated id never collides with an array cell: `unique_id_avoids_array_expanded_cells`.
- A save round-trips and is deterministic, keeping the header: `save_round_trips_the_home_layout`,
  `save_is_deterministic`, `save_preserves_the_leading_design_header`.
- The ship's machines live in `ship.ron`, merge in, are read-only outside Dev, and keep their
  loops and conduit graph: `the_commons_machines_live_in_the_ship_file_and_merge_back_in`,
  `the_ships_machines_are_read_only_outside_the_dev_mode`,
  `the_ships_loops_and_conduit_graph_round_trip_to_the_ship_file`.
- A household counts only its own machines: `a_households_meters_count_only_its_own_machines_and_the_ships_are_the_ships`,
  `a_household_wire_to_a_ship_row_stays_with_the_household`; and in the systems crate
  `a_households_food_loop_excludes_the_commons_garden`.
- One catalog, three kinds: `crates/humanity-ship/src/machines/catalog_tests.rs` (the catalog
  refuses furniture that runs; every shipped file places and overrides only catalog types; an
  override wins in its own home only; the hand items are in the starting storage). No household
  overrides a type the ship places: `no_household_overrides_a_type_the_ship_places`. A save writes
  no catalog and keeps the overrides: `a_save_writes_no_catalog_and_keeps_the_overrides`.
- A home's rows are measured from its trunk: `a_homes_rows_are_measured_from_its_trunk`.
- Placement keeps a footprint inside its zone and lets thin pieces stand flush:
  `machine_clamps_into_its_zones_footprint_at_that_zones_origin`, `a_thin_piece_stands_flush_against_the_zones_edge`.
- Every machine stands in the room it names: `every_placed_machine_stands_inside_the_room_it_names`.
- Every automatic machine has an `auto_keep`: `every_automatic_machine_says_when_it_stops`.
- The shipped homes' power circuits are connected and their cables and data links sized:
  `buildability_seed_home_power_circuit_is_connected`, `buildability_seed_home_conduits_are_sane`,
  `home_solo_variant_power_circuit_is_connected`.
- The meters charge what the machines draw: `the_static_meters_charge_what_the_machines_draw`,
  `the_household_machines_charge_their_sourced_daily_energy`; the day record's hour equals the game
  clock's hour (`crates/humanity-systems/src/day_energy_tests.rs`).
- Screen walls name real pages, no page twice, and overlap nothing:
  `src/engine/screens/control_room_tests.rs`, `crates/humanity-ship/src/machines/screen_walls_tests.rs`.
- No piece stands in a doorway's clear zone in any shipped home:
  `crates/humanity-ship/src/doorway_tests.rs` `no_piece_stands_in_a_doorway` (BUG-315).
- The air and heat machines behave as their data says: `src/engine/crossing_tests/farming_life_support.rs`,
  `farming_heat.rs`, `farming_humidity.rs`.
- Plant layout rules: the unit tests in `src/engine/plant_layout.rs` and `src/engine/plant_pass.rs`.

## 6. Limits and known gaps

- **No hot reload** for `data/machines/`: a hand edit needs a restart or a home rebuild.
- **Straight-line runs.** The Conduits and Data links checks measure a straight line between the
  two machines, at a fixed 120 V ("per-connection voltage is a later increment", the code says).
  Routed length is spline-routing rung 1.
- **Array cells cannot turn**: every cell is at rotation 0. Dragging one in the editor first turns
  the whole array into ordinary instances (`detach_array_member`), which can then be turned.
- **Conduit nodes carry no zone.** They are ship-metre points clamped into the ship's bounds
  (`conduit_anchor`), so unlike machines they do not ride a home to another plot or follow its
  trunk. No shipped file uses any yet; the studio editor ([minimum-home.md](minimum-home.md) rung 3)
  measures them from the trunk too.
- **Loop text is prose** in `home.ron` and `home_solo.ron`: counts in a loop's `note` are not
  checked against the instances (the food loop's verdict is computed; the others' `closes` is
  authored).
- **Some card stats are authored strings** (`MachineStat`), not live readings.
- **Stale code comments** (code, not data): `machines.rs:4` says placement "lives in
  `lib.rs::load_world`" (it is `src/engine/home_meshes.rs` and `home_spawn.rs` now), and the
  `home_solo.ron` header says it is picked in Settings, where the start's household picks it now.
- No open bug in `docs/BUGS.md` names the machine layout (checked 2026-12-11). Fixed ones that
  shaped it: BUG-154 (only named fuels run a genset), BUG-155 (space heaters), BUG-433 (owner
  settings have one record).

## 7. What is next

Written plans:

- [spline-routing.md](spline-routing.md) section 18: rung 1 replaces `connections` and
  `conduit_edges` with runs and checks voltage drop on the routed length; rung 6 turns conduit nodes
  into tees and the service entrance.
- [closed-loop-test.md](closed-loop-test.md) section 13: the closed-loop test built on these
  systems, from one person to the fleet.
- [ship-life-support.md](ship-life-support.md) and [grid-hierarchy.md](grid-hierarchy.md): the
  fleet ledger as per-home rows summed, and the higher grid tiers.
- [minimum-home.md](minimum-home.md): the remaining furniture, kitchens and fixtures of the
  newer homes (section 15).

Suggestions (mine, not planned anywhere): a hot-reload gate for `data/machines/` in
`hot_reload_gates.rs`, and a test that compares the counts in a loop's note with the placed
machines.

## 8. Where to look

- `crates/humanity-ship/src/machines.rs`: the data model, load, merge, save, placement, islands,
  meters, buildability report; the tests at the bottom.
- `crates/humanity-ship/src/machines/owner.rs`: household or ship.
- `crates/humanity-ship/src/machines/day_energy.rs`: the rolling day record.
- `crates/humanity-ship/src/machines/screen_walls.rs` (+ `screen_walls_tests.rs`): walls of page screens.
- `crates/humanity-systems/src/grow_machines.rs`: computed food; `load_home`.
- `crates/humanity-systems/src/electrical.rs`, `plumbing.rs`, `ship_power.rs`, `life_support.rs`: running them.
- `crates/humanity-systems/src/machine_levels.rs`, `home_actions/`: what they hold, what a person sets.
- `src/engine/home_spawn.rs`: ECS entities, feed taps, the home's air space.
- `src/engine/home_meshes.rs`: placement, live sync, grow plots, plant rebuild and upload.
- `src/engine/plant_layout.rs`, `src/engine/plant_pass.rs`: plants at real spacing, built on a worker.
- `src/engine/own_home.rs`: the character's own home and payments.
- `src/engine/editor.rs`, `src/gui/pages/construction.rs`: the build editor's machine tools.
- `data/machines/`: the layouts. `data/homes/starts.ron`: which file a household loads.
