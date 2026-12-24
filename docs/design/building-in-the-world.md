# Building in the world: the rules a built piece follows

**Status (2026-12-11):** Built. The build loop has run since v0.746 (materials really taken,
completion advancing quests); the rules grew in 2026-09-25 to 2026-10-05: built stations serve
crafts (2026-09-25), electric stations join the power (2026-09-26), placement on the metre grid
with quarter turns and stacking, beds, chests, shelter, planet build sites and buildable solar
panels (2026-09-27), doors and windows set into walls (2026-09-28), fires that burn (BUG-153,
2026-10-05) and pieces the server keeps in a shared world (ship homes increment 5, 2026-10-05).
Dormant in the same folder: pipe routing (`routing.rs`) and the structural solver spike
(`solver.rs`, `structural.rs`), which nothing calls. Planned and not built: generated framing,
structural loads, destruction (the steps of [construction-architecture.md](construction-architecture.md)).
**Code:** `crates/humanity-systems/src/construction/` (the rules), `src/engine/build_place.rs`
(the piece in hand), `src/engine/planet_build.rs` (where you stand), `src/engine/shared_build.rs`
and `src/relay/handlers/shared_build.rs` (the shared world).
**Data:** `data/blueprints/basic.ron` (every buildable piece), `data/items.csv` (their
materials), `data/abilities.csv` (the Campfire ability's `builds` column).
**Related:** [build-editor.md](build-editor.md) (the editor's screen and controls: read it for how
a person places and edits), [construction-architecture.md](construction-architecture.md) (the
long plan), [shared-building.md](shared-building.md) and
[ship-homes-increment-5-plan.md](ship-homes-increment-5-plan.md) (building in a shared world),
[structure-pieces.md](structure-pieces.md) (stairs, ladders, elevators: the home structure, not
this loop), [game-clock.md](game-clock.md).

This document is about the RULES: what a build costs, where a piece may stand, how it rests,
what it does once built, and what happens to it later. The two ways a person builds (the B
editor over the home's design, and a blueprint in hand) are described, with their keys and
screens, in [build-editor.md](build-editor.md). Everything here applies to the blueprint in
hand; the B editor edits the home's structure files and does not go through this loop.

## 1. What it is for

The player builds real pieces in the world, from real materials: a foundation, walls, a roof,
a bed, a chest, a furnace, a solar panel, a campfire. A piece goes up as a scaffold, is finished
after its build time, and then does something: it shelters, stores, serves as a crafting
station, makes power, burns. The same rules hold aboard the ship, on a planet's ground and in a
server's shared world.

## 2. How it works

### The loop, step by step

1. **Choose a piece.** The Avatar page's Crafting section lists the blueprints; Build sets
   `GuiState.acting.pending_build` (`src/gui/pages/crafting.rs:492`) and `build_place::frame` puts the
   blueprint in hand (`BuildPlacing`). A building ability does the same from its cast: the
   Campfire ability's `builds` column names the `campfire` blueprint, and the engine publishes
   the cast spot in `abilities::BUILD_SPOT_SLOT` (`build_place::publish_cast_spot`).
2. **The ghost.** Each frame the engine works out where the piece would stand
   (`placement::placement_pose`, below) and shows a see-through ghost there, with a hint that
   says what is wrong: occupied, too few materials (naming every missing item, first-hour audit
   Friction 8), or not allowed here (the gate, below).
3. **The press.** E (`build_place::press_build_on`, `src/engine/build_place.rs:140`) asks, in
   order: may it go here (`shared_build::gate`)? is the spot already taken? are the materials
   there? Then it sends a `BuildRequest` (blueprint, the ghost's exact pose, the planet site or
   None for the home, the shared frame or None) into the `build_request` channel. The piece stays
   in hand for the next one.
4. **Begin.** The ConstructionSystem drains the channel and calls `construction::begin_build`
   (`crates/humanity-systems/src/construction/mod.rs:655`), the ONE path every build takes,
   abilities included. Its checks, every one before anything is taken:
   - an unknown blueprint is refused (`Err("Unknown blueprint ...")`);
   - a build for the server's shared world of a piece the server does not keep, or with nowhere
     to send it, is refused (`shared_build_refusal`);
   - a piece built only outdoors (a fire) aboard, under a roof, or where there is no breathable
     air is refused (`outdoors_refusal`), and so is a roof over such a piece
     (`roofs_over_outdoors_piece`), for the one reason that its smoke would fill the shelter;
   - the same box already standing there, finished or a scaffold, is refused
     (`placement::occupied`), so a double press never spends twice;
   - too few materials is refused, naming every item short.
5. **Pay.** Materials come from the backpack first, then the home's storage
   (`home_stock`), since v0.746 (`mod.rs:691-760`). On a planet only the pack counts: the home's
   storage is in orbit. A guest aboard someone else's ship also builds only from the pack (their
   home is put away; `crafting::home_store`). Blueprint builds are paid in every play mode,
   Creative and Dev included; the Dev page's "stock all materials" is how Dev builds freely.
6. **The scaffold.** An entity with the pose and a `Construction` (`progress`, `build_time`),
   plus a `PlanetSite` when it stands on a planet. Its status line ("Building Wood Wall...") goes
   to the `build_status` slot.
7. **Finish.** Each tick `progress += dt`, and at `build_time` the scaffold becomes a
   `Structure` (`blueprint_id`, `health`, `provides`, a stable `uid`). Finishing pushes the quest
   event `build_<id>`, practises the skills `build.<id>` then `build`
   (`data/skills/practice.json`), plays the placement sound and says "Wood Wall complete".
   A fire is lit as it finishes.
8. **Every tick after:** finished pieces get their uids (`uses::assign_uids`), fires burn
   (`fires::burn`), and built generators and electric stations are wired to the power
   (`wire_built_generators`, `wire_built_stations`).

### Where a piece stands: placement

`placement.rs` answers it for the ghost, and E builds exactly the ghost's pose:

- **The grid:** x and z snap to the metre grid (`GRID_M` 1 m; walls are 4 m, so a 4 m room lines
  up), laid aboard from the corner of the plot or shared space aimed into (`grid_corner`, 2026-12-23: a plot
  lies anywhere on the ring, and its house stands whole metres from its corner), from the ground point the look ray meets (`aim_point_on_ground`), kept 1.5 to 8 m away
  (`MIN_REACH_M`, `MAX_REACH_M`); looking level or up places it 4 m ahead (`DEFAULT_REACH_M`).
- **Turning:** quarter turns about the vertical (`quarter_turn`), R while placing.
- **Resting:** a blueprint with `mount: Floor` (the default) stands on the floor; one with
  `mount: OnTop` rests on the tallest FINISHED piece in its `snap_to` categories that its
  footprint overlaps by more than 5 cm, on the player's own storey (support bottom within
  `STOREY_STEP_M` 1 m of the floor aimed at): a roof on walls, a wall on a foundation. A scaffold
  holds nothing up.
- **Levelling:** a piece standing on the ground that touches a finished piece of its own
  category with a top within `LEVEL_TOLERANCE_M` 0.3 m is made taller or shorter so the two tops
  meet (`level_top`, 2026-09-28), so a roof over walls on uneven ground leaves no sliver of sky.
- **One frame at a time:** the home frame aboard, or a planet build site; pieces are only ever
  compared with pieces in the same frame (`site::in_frame`).

### Building on a planet: build sites

A piece built on a planet stands in a build site (`site.rs`, 2026-09-27, the fix for BUG-102): a
flat frame pinned to the ground, its origin in the body's unrotated frame in f64, its axes
derived from the origin alone (`tangent_basis`). A new piece joins the site of the nearest piece
within `SITE_JOIN_M` 1 km, and the site you are "at" is the one with the nearest piece; across a
kilometre Earth's curvature drops 8 cm, so the flat frame is honest. Inside a site everything
works as aboard. The renderer draws a site piece with the same f64-to-f32 transform as the
terrain (`PlanetSite::render_pose`). Placing from the ground only: there is no second storey on a
planet yet.

### What a finished piece does

Which pieces do what is data (the blueprint's fields); what each use DOES is a small set of code:

| Blueprint field | What it does | Where |
|---|---|---|
| `provides: Some("shelter")` | Standing under a finished shelter roof with at least 3 of the 4 sides walled (`SHELTER_MIN_WALLS`) is "Sheltered": still air and nothing falling, fed to the body heat model as `EnvironmentContext::sheltered`. Joined roof tiles make one covered area. | `uses::shelter_at` |
| `provides: Some("rest")` | E sleeps: the night passes at 7,200x ([game-clock.md](game-clock.md)). Refused in a shared world. | `uses`, `sleep.rs`, `engine::built_uses` |
| `provides: Some("storage")` | A container in the Avatar page's places tree, filed under `uses::storage_path(uid)`, saved with home storage. A chest with anything in it cannot be taken down. | `uses`, `built_uses` |
| `provides: Some("respawn")` | E makes it where you wake after a death. Only a machine is one today (`respawn_pod`). | `uses::StructureUse::Wake` |
| `stations: [...]` | Once finished, it counts as that machine type for a recipe's station (a furnace is a smelter and a kiln, a crafting table a workbench), only where it stands: a furnace on Earth serves crafts at its site, never aboard. | `built_station_types_where`, `StationsWhere` |
| `power_watts`, `idle_watts`, `power_priority` | An electric station joins the power: aboard, the home's strongest island; on a planet, its own site's island, once something there makes power (until then it reads as a station with no power). | `wire_built_stations`, `site_power_island` |
| `generates: Some(Solar(...))` | A generator: aboard it offsets what the home draws from the ship's reactor; on a planet it powers its site. Only Solar or a fuel-free Generator. | `wire_built_generators` |
| `doorway: Some((width, height))` | One piece drawn and walked into as its parts: the wall either side, the lintel and the door leaf, which E swings a quarter turn open (`DoorOpen`). | `doorway::parts` |
| `window: Some((width, height, sill))` | A glazed opening; the glass is solid to walk into. | `doorway::window_parts` |
| `outdoors_only: true` | Only on a planet's open ground with breathable air, never under a roof, and no roof over it later. | `outdoors_refusal`, `roofs_over_outdoors_piece` |
| `burns: Some(...)` | A fire (below). | `fires.rs` |
| `shared: true` | In a shared world, kept by the server (below). | `shared.rs` |

Built pieces are solid: the walk is held out of them aboard (`build_place::built_piece_segments`,
v0.1400.0), and on a planet the walk stands on a finished piece's top within a 0.6 m step
(`planet_build::built_floor_radius`, 2026-10-20). Doors shut this frame block too.

### Fires (BUG-153, 2026-10-05)

A blueprint that `burns` is lit when finished, with the fuel it was built with (the campfire's
three Wood Logs, `fires::lit_when_finished`). It burns down on the game clock
(`fires::burn` with `time::scaled_dt`), so one 8 kg log lasts 40 game minutes
(`seconds_per_fuel: 2400`) at any time speed and through a night asleep. E puts one more fuel
item from the pack on (`fires::add_fuel`), up to `holds` (4); a log on a fire that is out lights
it again (a game choice: no tinder or spark is modelled). While it burns it radiates
`radiant_watts` (16 kW for the campfire) as a point source, and the body heat model takes it
into the mean radiant temperature (`fires::warmth_at`); a built piece between the fire and you
stops all of it. The sources for each number (the US Forest Service's fire-ring burn, NIST's
radiative fraction, NUREG-1805's point source model) are quoted in the header of
`construction/fires.rs`. Its flames, sparks, smoke and light are one effect, `data/effects/campfire.ron`,
played while it burns; the light falls on the planet's ground too (2026-12-23, BUG-153, vantage
`planet-campfire-night`).

### Taking a piece down

With a piece in hand, the attack-swing key (F by default) takes down the finished piece in view
within 8 m (`build_place::take_down_plan`, `take_down`). Every material comes back through the
same channel as "Take to backpack", so what does not fit goes to storage (a game choice: nothing
models what dismantling breaks). A fire gives back its stones and only the logs not yet burned
(`fires::materials_back`), so burning and dismantling cannot make logs. A chest that still holds
anything is refused.

### Building in a shared world

In a server's shared world the shell pieces marked `shared: true` (the foundations, the plain
walls, the fences, the window wall and the roof) are kept by the server instead of the builder's
save, and everyone near sees them. The contract both the relay and the game compile is
`construction/shared.rs`; the game's side is `src/engine/shared_build.rs`, the relay's
`src/relay/handlers/shared_build.rs`. In short:

- **Who may build where** (the operator, 2026-10-03 and 2026-10-05, as recorded in `shared.rs`):
  on your own plot; on someone else's only with a household permit its holder signed for you; in
  the ship's shared spaces only with the server's `can_edit_ship` rank. Admins and owners take
  down anything; whoever takes a piece down gets its materials back. The gate
  (`shared_build::gate`) asks the relay's questions first, so a refusal costs nothing.
- **Pay, then ask.** `begin_build` takes the materials, writes down what it took
  (`shared::Spent`), and puts a `SharedBuildIntent` in `shared::OUT_CHANNEL` instead of a
  scaffold. The scaffold appears when the relay says it kept the piece; a refusal gives back
  exactly what was written down.
- **Nobody is told who built what.** A player's copy of a piece says only whether it is their own
  (`SharedPiece::mine`); someone else's piece finishes quietly, earning this player no quest step,
  skill or sound.
- **Only stateless pieces are shared.** A door, chest, station, generator, bed or fire carries
  state the server does not keep, and the data test `shared_only_on_stateless_blueprints` fails if
  one is marked.

Offline, aboard, the gate is the plot rule of ship homes increment 1a: your own pieces, inside
your own plot; the Dev mode anywhere. On a planet's ground every piece is your own.

Design and history: [ship-homes-increment-5-plan.md](ship-homes-increment-5-plan.md) (as built)
and [shared-building.md](shared-building.md) (the first design, kept for its reasoning).

### Saving and time away

Your own pieces are saved as `persistence::ConstructionSave` (blueprint, position, rotation,
scale, health, `provides`, the scaffold's progress, the `uid`, whether a door is open, the planet
site). A piece the server keeps never enters the save. While the game is closed
(`save_load::catch_up_world`, [offline-progression.md](offline-progression.md)) a scaffold's
progress moves on by the time away, capped at its build time so the ConstructionSystem's next
tick does the finishing (quest, skill and all); a fire burns its fuel down; one finished while
away is lit at the finish and has burned since (`FinishedWhileAway`). A scaffold the server keeps
grows by the server's clock, never by the save's time away.

## 3. Data and modding

`data/blueprints/basic.ron` is a RON list of `Blueprint`. It is read once at startup
(`src/engine/registries.rs:160`; if the file cannot be read the game uses the copy built into
the exe and logs it), so a change needs a restart. The relay reads the same file to judge shared
pieces. The fields, with units:

| Field | Meaning |
|---|---|
| `id`, `name`, `category` | identity; `category` is what other pieces' `snap_to` name (`foundation`, `wall`, `roof`, `furniture`, `machine`, `fire`) |
| `materials` | `[(item_id, count)]`, each id a row of `data/items.csv` |
| `build_time` | seconds from scaffold to finished |
| `size` | metres (x length, y height, z depth); the box drawn, rested on and walked into |
| `snap_to`, `mount` | what an `OnTop` piece rests on |
| `health` | the finished piece's health |
| `provides`, `stations`, `power_watts`, `idle_watts`, `power_priority`, `generates` | what it does (section 2's table) |
| `doorway`, `window` | metres: an opening in the piece |
| `outdoors_only`, `burns` (`fuel`, `seconds_per_fuel`, `holds`, `radiant_watts`) | a fire |
| `shared` | kept by the server in a shared world (only stateless pieces) |

The shipped file has 29 blueprints. Adding a piece is a row: a bunk or a hammock is any row with
`provides: Some("rest")`, a fireplace any row that `burns`. Safe to change: names, materials,
build times, sizes, the fire numbers. Pin by tests: every material is a real item, the file
parses, only stateless pieces are `shared`.

Other files in `data/blueprints/` (`construction.ron`, `structure_types.ron`, the homestead and
ship layouts) belong to the home's structure and the B editor, not to this loop:
[build-editor.md](build-editor.md), [structure-pieces.md](structure-pieces.md).

## 4. Interfaces

- **Channels:** `build_request` (`Mutex<Vec<BuildRequest>>`, the engine to the
  ConstructionSystem), `build_status` (the status line), `blueprint_registry`, `home_stock` (home
  storage counts), `shared::OUT_CHANNEL` (paid-for shared builds), `abilities::BUILD_SPOT_SLOT`.
- **Components:** `Construction`, `Structure`, `PlanetSite`, `DoorOpen`, `fires::FireFuel`,
  `FinishedWhileAway`, `shared::SharedPiece`; power: `MachineType`, `StationLoad`,
  `PowerConsumer`, `PowerCircuit`, `PowerGenerator`, `SolarPanel`.
- **Functions others call:** `begin_build`, `materials_missing`, `built_station_types_where`,
  `uses::shelter_at` (survival), `fires::warmth_at` (body heat), `uses::first_in_view` (the
  crosshair), `placement::placement_pose`, `placement::occupied`.
- **Events out:** quest event `build_<id>`, skill practice `build.<id>` / `build`, the sound
  `sfx.place_block`.
- **Dev IPC verbs** (`src/engine/ipc.rs:1446-1465`): `{"place":"<blueprint>@<x>,<z>,<turns>"}`
  builds aboard through E's own path; `{"take_down":"<piece_id>"}` takes down a piece the server
  keeps. The build editor's console verbs (`add_structure`, `rm_structure`) act on the home
  structure, not on blueprints.
- **Wire (shared world):** `shared::ToRelay`, `shared::FromRelay`, `Piece`, `Permit`, `Ranks`.

## 5. Rules that must stay true

- **One path for every build** (`begin_build`), and **every refusal before anything is taken.**
  Tests in `construction/mod.rs`: `build_refused_without_materials`,
  `a_duplicate_build_is_refused_and_costs_nothing`,
  `a_shared_request_for_a_piece_that_is_not_shareable_spends_nothing`.
- **Materials are real and taken backpack first:** `build_request_consumes_materials_and_completes`;
  on a planet only the pack: `a_planet_build_takes_what_the_player_carries`; a guest from the
  pack: `a_guest_builds_from_what_they_carry`.
- **The piece lands exactly at the ghost's pose:** `the_build_lands_exactly_at_the_ghosts_pose`.
- **A fire stays in the open:** `a_roof_is_never_built_over_a_campfire`,
  `a_campfire_is_never_built_under_a_roof_going_up`, `a_build_kept_by_the_server_meets_the_fire_rules_too`.
- **Stations and power stay in their frame:** `built_structures_serve_as_their_stations_once_finished`,
  `a_built_stove_joins_the_home_power_and_a_workbench_does_not`,
  `a_stove_built_on_a_planet_is_not_on_the_homes_grid`.
- **The shipped data holds:** `from_ron_parses_the_real_shipped_blueprint_catalog`,
  `every_blueprint_material_is_a_real_item`; `shared.rs`'s `shared_only_on_stateless_blueprints`.
- **The game's placement passes the relay's pose check:**
  `shared::tests::every_shareable_pose_the_placer_makes_passes_validate_pose`.
- **A shared build spends once and spawns nothing until the relay answers:**
  `a_shared_build_spends_once_pushes_an_intent_and_spawns_nothing`; someone else's piece earns
  nothing: `someone_elses_scaffold_finishes_quietly_and_mine_earns_its_reward`.
- **A take-down never loses a chest's contents:**
  `build_place::take_down_tests::take_down_finds_the_piece_in_view_and_keeps_a_full_chest`.
- **f64 for a site's origin**; only offsets of a few hundred metres pass through f32
  (`site.rs`, CLAUDE.md's planet-scale rule).

## 6. Limits and known gaps

- **A campfire is drawn as a plain box** under its flames: the piece has no model yet.
- **A scaffold grows on real seconds while you play** (`mod.rs:828`, `progress += dt`) **but on
  game seconds while you are away** (the time away times the time speed). At 1x they agree; at
  72x a build finishes 72 times sooner while the game is closed. Not logged as a BUG yet.
- **No second storey on a planet**, a built roof does not stop a climb from below, and aboard
  nothing stands on a built piece yet (PRIORITIES, the built-deck entry of 2026-10-20).
- **No structural loads.** Pieces never fail or fall; `health` is stored and nothing damages it.
  The solver spike (`solver.rs`, v0.471: load paths, breaking members, cascades, islands) and
  `structural.rs::analyze` have no caller ([kiss-pass.md](kiss-pass.md) lists the entry point).
- **Pipe routing is dormant.** `routing.rs` and `data/routing_rules.ron` have drawn nothing since
  v0.530 (2026-06-24); [kiss-pass.md](kiss-pass.md) proposes removing them unless a realistic
  routing mode is on the roadmap.
- **Taking down gives back every material** (a game choice), and nothing models wear.
- **The older construction pages were stale, and were deleted 2026-12-19** (named at the end of this doc). `docs/game/construction/README.md` (deleted) and
  `processes.md` said materials are not deducted (they have been since v0.746) and that an
  unknown blueprint is silently dropped (it is refused with a reason); `states.md` said
  rotation is always identity (quarter turns since 2026-09-27); README names a
  `data/blueprints/home_structure.ron` (removed) that does not exist. This document describes the loop as
  built.

## 7. What is next

Written plans:

- **The construction architecture** ([construction-architecture.md](construction-architecture.md),
  2026-06-15). Built: Step 1, the room-placement editor (v0.459, now the B editor:
  [build-editor.md](build-editor.md)), and the prototype it named first, the node-beam solver
  spike (`solver.rs`, v0.471), unwired. Not built: Step 2 (a framing generator turning a wall
  into studs, plates and headers), Step 3 (the solver over real framing, with an overlay), Step 4
  (destruction, debris and decompression), Step 5 (non-grid walls), Step 6 (a sculpted hull).
  That plan is about the home's structure; the blueprint pieces here would meet it at Steps 3
  and 4.
- **Stairs, ladders and elevators** as placeable structure: [structure-pieces.md](structure-pieces.md)
  (the home structure's palette).

Suggestions (this writer's, not decided): put the scaffold timer on the game clock, or say in the
code why a build is motion, so play and time away agree; and give `health` a consumer or remove
it under the KISS rule.

## 8. Where to look

- `crates/humanity-systems/src/construction/mod.rs`: `Blueprint`, `BuildRequest`, `begin_build`,
  `ConstructionSystem`, station and generator wiring; the loop's tests.
- `construction/placement.rs`: the grid, turning, resting, levelling, `occupied`.
- `construction/site.rs`: planet build sites.
- `construction/uses.rs`: E uses, shelter, chest storage, the look ray.
- `construction/doorway.rs`: doors and windows as parts.
- `construction/fires.rs`: fires, with the sources of their numbers.
- `construction/shared.rs`: the shared-world contract both builds compile.
- `construction/routing.rs`, `solver.rs`, `structural.rs`: dormant.
- `src/engine/build_place.rs`: the piece in hand, E and F, take-down, `built_piece_segments`.
- `src/engine/planet_build.rs`: where you stand, the ghost on a planet, `built_floor_radius`.
- `src/engine/built_uses.rs`: E at a bed, chest, door or fire.
- `src/engine/shared_build.rs`, `src/relay/handlers/shared_build.rs`: the shared world, both sides.
- `src/gui/pages/crafting.rs`: the blueprint list and Build.
- `src/save_load.rs`, `crates/humanity-systems/src/persistence.rs`: `ConstructionSave`, time away.
- `data/blueprints/basic.ron`: every buildable piece.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/game/construction.md`.

- `game/construction.md` (at 1e9c3e1c5): the early-2026 design law for construction (first written 2026-01-16).
- `game/construction/README.md` (at 10a6f884b): the abstract construction scope written in January 2026.
- `game/construction/states.md` (at 1e9c3e1c5): the construction state list written in January 2026.
- `game/construction/processes.md` (at 1e9c3e1c5): the construction process list as grounded on 2026-06-30.
