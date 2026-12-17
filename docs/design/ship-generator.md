# The ship generator: every size from one order, colour-coded, side by side

<!-- planned files: src/gui/pages/maps/lineup_view.rs data/ship/zone_kinds.ron data/ship/gen_rules.ron
data/ship/drums.ron data/ship/orders/ -->

**Status (2026-12-16):** plan; nothing of it is built. Written for the orchestrator to dispatch
from, rung by rung (section 9). The operator will start the build after the usage reset of
2026-12-17, and the player's home defaults onto the 1,000,000 module (master plan 1.10).
**Code (planned):** a `ship_gen` module in `crates/humanity-ship/src/` (the generator: no GPU, no
game, tested on its own); `src/gui/pages/maps/lineup_view.rs` (the side-by-side view on the Maps
page); from rung 1, a flat zone-colour pass in the renderer.
**Data (planned):** `data/ship/orders/<name>.ron` (one file per size), `data/ship/zone_kinds.ron`
(every kind of part and its colour), `data/ship/gen_rules.ron` (the rules' numbers). It reads
`data/ship/space_program.toml` (the per-person rows) and `data/homes/` (the home designs).
**Related:** [ship-geometry.md](ship-geometry.md) (the recipes this writes),
[habitat-generation.md](habitat-generation.md) (one generator, a curvature parameter),
[home-grid.md](home-grid.md) (the cells, paths, lifts and underside),
[mothership-master-plan.md](mothership-master-plan.md) sections 3.17 to 3.19 (the sizes),
[maps-zoom-to-anything.md](maps-zoom-to-anything.md) sections 5.6 and 5.7 (the ship on the map).
**The arithmetic:** [the sizing research](../reference/research/2026-12-15-ship-sizing/README.md),
whose scripts this generator ports to Rust.

## 0. In short

- **One generator, every size.** A short **order** (homes per ring, how many rings, the ring's
  shape, where the shield goes, the hull's material) goes in. A **ship plan** comes out: every ring,
  hull, rib, cell, path, lift, hangar and radiator as a named part with a zone kind. The plan
  becomes ship-geometry's recipes, and the recipes become triangles. Nothing in it is drawn by hand,
  and every number the rules use is in a data file that Notepad can edit.
- **Five orders to begin with**, the master plan's sizes: the sector car, Drum 1 as three cars,
  and the colony module at 10,000, 100,000 and 1,000,000 homes (section 3).
- **The zone view** paints every part flat in its kind's colour, unlit, so what is what reads from
  far away. A part too small to see takes its parent's colour; it never just vanishes (section 6).
- **The lineup** shows the orders side by side on the Maps page, at true scale or each fitted to
  the width, with a scale bar, names and figures (section 7). It is a view on an existing page,
  not a new page.
- **The player's home defaults onto the 1,000,000 colony module** (the operator, 2026-12-16: "so
  it looks as grand as possible"; master plan 1.10). So the 3D rungs build that ring first (section 9).
- **Rung 0 needs no renderer and no game boot:** the generator plus a 2-D side-view lineup drawn
  by the Maps page. Rung 0 can be dispatched now. The 3D rungs follow ship-geometry's rungs.

## 1. What he asked (2026-12-16)

> "Let's plan for the orchestrator a procedural ship generation with ribbing and other support
> structure, housing, roads, elevators, hangars, etc. at the different sizes. It'd be cool to see
> simple side by side comparisons. We can just simply color code things so what's what is easy to
> tell at super long distances."

The same day he was shown a chat sketch of the lineup: side views of the five sizes in flat zone
colours, at true scale or each fitted. Section 7 is the real version of that sketch.

## 2. What exists, and what this reuses (do not rebuild)

| What | Where | What the generator does with it |
|---|---|---|
| The sizes, and the rules behind them | master plan 3.17 to 3.19; the scripts `ring-sizes.js`, `colony-module.js`, `colony-locomotive.js`, `colony-any-size.js`, `ring-shapes.js` | ports the arithmetic to Rust; its tests pin the plan's numbers (section 9, rung 0) |
| The grid: 34 x 21 m cells in blocks of four, 6 m paths, about 6% shared cells | home-grid.md section 8 | lays the floor of every ring by the same rule |
| The stack: 5 m deck, 13 m underside, 2 m floor zone, then the hull | home-grid.md section 7 | the radii of the floor, deck, underside and hull |
| One lift per cell; shared ramps; freight lifts at the landings | home-grid.md sections 4 and 8; `crates/humanity-ship/src/lifts.rs` (lifts as data) | places them by rule |
| Shapes written as recipes, not triangles | ship-geometry.md section 3 (planned; rung 1 is `data/ship/drums.ron`) | its output, from rung 1 |
| Zones and plots in today's ship | `crates/humanity-ship/src/ship_structure.rs` (`ShipZone.purpose`, `Plot`) | untouched until rung 2 (section 9) |
| The hull wrap round today's seed ship | `crates/humanity-ship/src/hull.rs` | stays for the seed ship; generated ships get recipe hulls |
| Colours as data | `data/rooms.ron`'s `default_color`, which the Maps page's ship view fills rooms with | `data/ship/zone_kinds.ron` works the same way |
| The per-person rows: bays, halls, works, parking | `data/ship/space_program.toml` | sizes the hubs and the locomotive |
| The f64 camera, labels that never overlap, the level picker, the cutaway | the Maps page (`src/gui/pages/maps/camera.rs`, `src/gui/widgets/label_placer.rs`, `ship_view.rs`, `src/engine/map_cut.rs`) | the lineup is drawn with these |
| One generator for drums and flat decks | habitat-generation.md ("a spine is a drum of infinite radius") | the order's `shape` field |

## 3. The order: what a size is made from

An order is a few lines. A colony module of 100,000 homes:

```ron
// data/ship/orders/colony_100k.ron
(
    name: "Colony module, 100,000",
    homes_per_ring: 50000,           // the generator finds the smallest radius that holds them
    rings: 2,                        // rings come in pairs that spin opposite ways (3.17.2)
    cars: 1,                         // pairs in a train (Drum 1 is 3)
    shape: Band(roof: Vaults(span_m: 142.8, rise_m: 36, spring_m: 30)),  // master plan 3.21
    // or Drum(length_over_radius: 1.2), or Deck (a spine)
    gravity_g: 1.0,
    shield: OnRing,                  // or StillShell (question 18 of the master plan)
    hull_material: "carbon_t700s_composite",   // an id in the materials data
    head: Locomotive(parking: InLocomotive),   // or InEndCaps; or Bow for the mothership
    tail: None,                      // or Stern (the jump reactors and the main radiators)
)
```

**The five orders to begin with** (derived by the sizing scripts; the 100,000 and 1,000,000 sizes
by `colony-any-size.js`, which steps the radius by 5 m):

| Order | Rings | Homes | Ring, radius x length | Spin | Length without its head | From |
|---|---|---|---|---|---|---|
| Sector car | 2 | 992 | 250 x 300 m | 1.89 rpm | 660 m | master plan 3.17.2 |
| Drum 1 train | 6 (3 cars) | 2,976 | 250 x 300 m | 1.89 rpm | 1,980 m, plus bow and stern | 3.17.2, 3.17.5 |
| Colony 10,000 | 2 | 15,882 | 1,000 x 1,200 m | 0.95 rpm | 2,480 m | 3.19.2 |
| Colony 100,000 | 2 | 100,000 | 2,465 x 2,958 m | 0.60 rpm | 5,996 m | `colony-any-size.js 50000` |
| Colony 1,000,000 | 2 | 1,000,790 | 7,765 x 9,318 m | 0.34 rpm | 18,716 m | `colony-any-size.js 500000` |

A new size is a new file in `data/ship/orders/`, never code (infinite-of-x).

**Where the player's home sits is data too:** the starts file, `data/homes/starts.ron`, names the
order, and it defaults to `colony_1m` (master plan 1.10). At that ring's radius a 34 m plot sags
only about 19 mm below a straight line, against 578 mm on Drum 1 (derived, as home-grid.md section
8's table), so a home built flat sits on it as on level ground.

**The shapes.** `Drum` closes the ring with flat end caps held like a wheel, its air reaching the
axis. `Band` is his idea of 2026-12-16 (master plan 1.10 and 3.21): a ribbed glass roof close to
the floor, many vaults side by side with their valleys over the cross paths, the gutters on
columns, the ends of the ring open. Master plan 3.21 proposes `Band` for the 100,000 and
1,000,000 orders and `Drum` for the rest. The generator adds, for a `Band`:
- **the roof's parts:** columns on the cross paths, gutters, ribs, panes and the edge walls, each
  with its zone kind (glass is `hull`, the ribs and columns `structure`, the gutter rails `ways`);
- **the figures of 3.21:** the pull per metre, each rib's and column's load, the air, the skin to
  shield.

## 4. What the generator makes, layer by layer

Every layer is a rule with its numbers in `data/ship/gen_rules.ron`. Each number below is marked:
from a design doc, **derived** (this doc's own arithmetic), or **judgement** (a starting value for
the structural solver or the operator to correct).

1. **The rings and the shell.**
   - **Size:** the radius is the smallest that holds the order's homes on the grid, and the length
     is 1.2 radii. Short rings spin stably, and 1.3 radii is the most allowed (3.17.1).
   - **Spin and end caps:** the spin gives 1 g at the floor. Two end caps close each ring.
   - **Hull thickness:** each material's thickness comes from the drum-limits formula the master
     plan uses: t = qR / (sigma - rho g R), at half the material's strength.
   - **A material that cannot do the job is refused,** and the lineup says so on screen with the
     reason. Even high-strength steel, worked at half its strength, cannot carry its own spinning
     weight past about 4.5 km radius (derived), so the 1,000,000 module cannot be steel. A material is never silently swapped.
2. **The support structure,** shaped so that structure follows the paths and a rib never crosses a
   home:
   - **Hoop ribs** under every round path between row pairs: one every 48 m along the ring (two
     21 m rows and a 6 m path; derived from home-grid.md section 8).
   - **Stringers** along the ring under every cross path between blocks: one every four 34 m cells
     and a path of 6 m or more, round the floor (142.8 m at Drum 1, where the path is 6.8 m).
   - **Deck columns:** a column at every home's core (home-grid.md section 7).
   - **The rest:** spokes in the end caps, the hub's bearing ring and the couplers.
   - **Member sections are judgement** until the structural solver sizes them (ship-geometry.md
     section 5; rung 2 here).
3. **The floor.**
   - **Cells and bands:** cells by home-grid's rule, in bands: home bands, farm bands, the greenbelt
     and the landings (master plan 3.4; which band holds what is data).
   - **Shared cells:** about 6% of cells are shared, each with a kind: commons, park, stair, ramp,
     shaft. A cell's kind decides its zone colour.
4. **Ways** (paths, roads and rail).
   - **On level 0:** round paths of 6 m or more and cross paths of 6.8 m, for people, bicycles,
     carts and an emergency vehicle (home-grid.md section 8).
   - **In the underside:** freight lanes about 20 m wide between the columns, 45 m clear spans under
     the bands with no homes, and boulevards on the edges of each neighbourhood of about 262 m
     (home-grid.md section 7).
   - **Rail along the ring:** a walker at 1.4 m/s takes 3.6 minutes along a 300 m sector ring but
     111 minutes along a 9.3 km ring (derived). So rings past about 1 km get rail along their
     length, and the number of lines is judgement (`rail_every_m`). The rail is the superstructure's
     transit line (mothership-superstructure.md, M2).
5. **Lifts.**
   - **One per cell,** from the house down to the underside (home-grid.md section 4).
   - **Shared:** a helix ramp every so many blocks, and freight lifts at the landings sized for
     16 x 10 x 7.8 m, 250 t loads (home-grid.md sections 7 and 8).
   - **Spoke lifts** in each end cap, from the floor to the axis: four a cap at Drum 1
     (ship-geometry.md section 4). The count is judgement, scaled with the cap's size.
   - **Spoke length:** 250 m at Drum 1 and 7.77 km at the 1,000,000 module (derived). The car's
     speed is data, and the ride time follows from it.
6. **Hubs.** The still part between the two rings of a pair: 60 m across and 40 m long at the
   sector car (3.17.3), with the docking collars, couplers, transfer cars, the pair's motors, the
   data room and the zero-g works. How hubs grow with the ring is judgement (`hub_scale`).
7. **The locomotive and its hangars.** The space program's bow rows, times 1.4 for circulation and
   1.1 for structure, on decks 15 m apart in a cylinder at 70% usable. Parking is 200 m2 a craft,
   one craft per 20 people (master plan 3.19.3; `colony-locomotive.js`):

   | Order | Bays and halls, gross | Parking, gross | The locomotive |
   |---|---|---|---|
   | Colony 10,000 | 77,600 m2 | 244,900 m2 (795 craft) | 200 m across, about 220 m long |
   | Colony 100,000 | 419,000 m2 | 1.54 km2 (5,000 craft) | 300 m across x 594 m, or 500 m x about 214 m |
   | Colony 1,000,000 | 4.16 km2 | 15.4 km2 (50,000 craft) | 1 km across x about 534 m, or the craft berth in the end caps |

   The order's `parking` field picks where the craft go. At the 1,000,000 size, the end caps,
   15.5 km across, have the room (derived).
8. **Power, heat, water and works.** From master plan 3.18's zone table, for every ring:
   - **Power:** a core reactor, substations and the mesh's lines.
   - **Heat:** radiators at 6.2 m2 a kilowatt (3.18.4). They are the biggest thing seen from
     outside: 5.5 km2 for the 10,000 module and about 345 km2 for the 1,000,000 module.
   - **Water, air and waste:** the tanks and the treatment plants.
   - **Works:** in the underside and the hubs (3.18.7).

**What a plan holds.** Grids are rules, not lists. "Cells on this band, on this grid" is one part,
whether the band holds 400 homes or 400,000. So the 1,000,000 module's plan stays at a few hundred
parts, and the triangles are made only where the camera looks (ship-geometry.md section 2).

## 5. The figures each plan reports

Each plan reports the same figures, so the lineup can compare them in one table:
- **Size:** homes; the radius, length and spin of each ring; the length and width of the whole
  ship.
- **Hull:** the material and its thickness, or the reason the material was refused.
- **Mass by kind:** hull, shield, floor and soil, air, structure.
- **Power and heat:** the draw, all-on and on average, near a star and with food under lamps; the
  radiator area.
- **Spin-up:** the energy and the time.
- **Floor:** the drum floor per person.

## 6. The zone view: the colour key

**The colours are data.** `data/ship/zone_kinds.ron` gives every kind its name, its default
colour, and what it covers, the way `data/rooms.ron` colours rooms. Notepad edits them, and the
running game reloads them.

**The proposed defaults.** The hues are those of Okabe and Ito's colour set, "Color Universal Design
(CUD)" (jfly.uni-koeln.de/color, 2002, modified 2008), whose heading calls it a "Set of colors that
is unambiguous both to colorblinds and non-colorblinds". The page gives the set only as an image
(its Fig. 16). The hex values below are the ones commonly reproduced from it, written from memory:
**rung 0 reads them from the figure before they ship.** Brown, white and the two greys are
judgement, added to the set's hues so that the key has a colour for each of its eleven kinds.

| Kind (id) | Colour | What it covers |
|---|---|---|
| Homes and gardens (`homes`) | bluish green, #009E73 | cells with a home, their gardens and glass |
| Farms, parks and greenbelt (`open_land`) | yellow, #F0E442 | bands and cells with no home |
| Hull and shield (`hull`) | blue, #0072B2 | the pressure hull, the end caps, the shield water |
| Structure (`structure`) | mid grey, #8C8C8C | ribs, stringers, deck columns, spokes, bearings |
| Ways and lifts (`ways`) | white, #FFFFFF | paths, underside lanes and boulevards, rail, lifts, ramps, spoke lifts |
| Hangars and docks (`hangars`) | orange, #E69F00 | bays, hangars, docking collars, parking, airlocks |
| Works and stores (`works`) | brown, #8B5A2B | industry, processing, underside storage |
| Water, air and waste (`life_support`) | sky blue, #56B4E9 | tanks, treatment, air plants |
| Power and data (`power`) | reddish purple, #CC79A7 | reactors, substations, the mesh, data rooms |
| Heat (`heat`) | vermilion, #D55E00 | radiators, heat stores |
| Still parts (`still`) | light grey, #C8C8C8 | hubs, the frames of the locomotive and the stern |

**How the colours stay readable far away.**
- **Flat and unlit.** The zone view ignores the Sun and shadow, so a ring in Earth's shadow still
  shows its colours. This is the Maps page's Map light idea, taken all the way.
- **Small parts merge, never vanish.** A part smaller than about 2 pixels on screen takes its
  parent's colour: ribs read as hull, cells as their band. A whole ring smaller than about 4 pixels
  becomes the Maps page's icon, with its name.
- **Edges.** Each shape has a 1-pixel edge in a darker shade of its own colour, so two kinds that
  touch stay apart.
- **Colour is never the only cue.** The legend is always on screen, and clicking a kind in it shows
  that kind alone, with every other kind greyed out. Picking a part names it, so the view works for
  anyone who cannot tell two colours apart.
- **See inside.** The hull can be shown whole, cut in half along the axis, or cut across at one
  place (the Maps page's cutaway, maps-zoom-to-anything.md 5.7). The half cut shows the floor, the
  deck and the underside in profile, the way the chat sketch did.

**How far each part reads** (derived by `zone-view-distances.js`). The arithmetic assumes the
operator's screen: 2,560 pixels across, with a 60 degree view (the view angle is judgement). A part
reads as a coloured shape at about 20 pixels and is still a dot of its colour at 2:

| Part | Size | A shape to | A dot to |
|---|---|---|---|
| a path between homes | 6 m | 733 m | 7 km |
| a home cell | 21 m along | 3 km | 26 km |
| a sector pair's hub | 60 m across | 7 km | 73 km |
| a sector car | 660 m long | 81 km | 807 km |
| Drum 1 as three cars | 1,980 m long | 242 km | 2,420 km |
| a 100,000 module ring | 4.97 km across | 607 km | 6,075 km |
| the 1,000,000 module pair | 18.7 km long | 2,289 km | 22,891 km |

So the zone view tells rings, hubs, the locomotive and the radiators apart from hundreds of
kilometres away, the 1,000,000 module from thousands, and single homes from a few kilometres.

## 7. The lineup: every size side by side

- **Where:** the Maps page, as a view named **Compare ships**, beside Planet, Solar System, Galaxy,
  Night Sky and the ship view. It is not a new page (the operator, 2026-12-10: "I want to avoid as
  many duplicate pages as possible."). It uses the page's f64 camera, its labels that never overlap
  and its scale bar.
- **What it shows:**
  - every order in `data/ship/orders/`, side by side along one line, in zone colours;
  - two modes: **True scale** (everything to one scale bar) and **Each fitted** (each size to the
    width, with its own scale bar);
  - under each ship, its figures from section 5;
  - the legend, with the click-to-show-one-kind cue from section 6.
- **Changing an order in the app:** a small panel beside the lineup edits an order's fields and
  saves the file; the plan rebuilds at once. The rule is GUI-first, and the same file stays editable
  in Notepad. This panel is a form, not a second editor. From rung 2, when a generated ship can be
  walked, editing it moves into the construction editor's ship mode (habitat-generation.md, the
  operator's decision of 2026-09-15: keep developing the existing construction editor, no second one).
- **Rung 0 draws the lineup in 2-D:** side views cut along the axis, painted by the page's own
  painter from the ship plan. No renderer work. From rung 1 the same view can show 3D renders of
  the recipes in the zone view.
- **The website:**
  - **Rule:** the website's Maps page mirrors the lineup (dual-UI parity).
  - **How:** rung 0 first checks whether `humanity-ship` builds under the `wasm` feature. If it
    does, the website runs the same generator. If it does not, rung 0 writes the gap and the reason
    into this section, never silently.
  - **Never:** a second generator written in JS. Two copies of the rules would drift apart.

## 8. Budgets

- **Generating a plan:** under 10 ms for any order on one core (judgement, measured by a test).
  Grids are rules, so the 1,000,000 module costs about what the sector car does.
- **The 2-D lineup:** under 1 ms of CPU a frame for a few hundred shapes, and nothing on the GPU
  beyond the page itself.
- **The 3D zone view (rung 1 on):** one flat, unlit colour a surface, which costs less than the
  normal lit draw. It sits behind its own switch; with the switch off, the frame is the same, bit
  for bit.
- **Memory:** a plan is kilobytes. The far field of a 15 km ring is ship-geometry's rung 6.
- **Network:** none. Orders are local data files. A server's generated ship will send its order,
  a few hundred bytes, never its triangles.
- **No caches across runs** (CLAUDE.md's no-caches rule):
  - Every load generates the plan again from its order.
  - The plan in memory is rebuilt whenever the order file's version changes.
  - It obeys the one "turn off all reuse" switch (`HUMANITY_NO_REUSE=1`; the reuse rule) and is
    listed in `crates/humanity-core/src/reuse.rs`.

## 9. Rungs

Each rung is a piece of the final system, never a stand-in to throw away.

0. **The generator and the 2-D lineup.** No renderer and no game boot, so it can be dispatched now.
   - **The generator:** the `ship_gen` module, which reads an order and writes a plan, with the
     plan's figures (section 5).
   - **The data:** the five orders, `zone_kinds.ron` and `gen_rules.ron`, with loaders hooked into
     `just validate-data`.
   - **Tests that pin the master plan's numbers:**
     - homes: 496 a sector ring, 2,976 on Drum 1, 7,941 a 1 km ring, 50,000 at 2,465 m and 500,395
       at 7,765 m;
     - spins: 1.89, 0.95, 0.60 and 0.34 rpm;
     - the hull thicknesses of 3.19.2;
     - steel refused at the 1,000,000 size, with its reason;
     - rib and stringer spacing at Drum 1 (48 m and 142.8 m);
     - a plan of a few hundred parts at the 1,000,000 size.
   - **Red first:** each test is seen failing before it passes.
   - **The lineup:** Compare ships on the Maps page, both modes, the legend with its show-one-kind
     cue, the figures, and the order panel.
   - **Words and colours:** every word by i18n key, every control with a hint, the page's own
     colours from theme tokens, the zone colours from data.
   - **The palette:** its hex values read from the source figure.
   - **The website mirror,** or the gap written down (section 7).
   - **Proof:** `just snapshot` of the view.
1. **The shell in 3D, the 1,000,000 ring first** (the player's home goes there).
   - **The recipes:** the plan writes ship-geometry's recipes. This rides on ship-geometry's rung 1
     (`data/ship/drums.ron`, the drum shell the real way) and waits for it.
   - **The zone view:** a Maps layer, a toggle in the world, and a showcase verb `zone_view` for
     rigs, with the three cutaways.
   - **Checks:** `just verify-runtime`, and a vantage per size.
2. **The floor, and the player's home on the 1,000,000 ring:**
   - cells, paths, lifts, ramps and the underside's lanes;
   - near the camera, the real home designs from `data/homes/`, and coloured cells beyond;
   - the starts file points at `colony_1m`, and the player's home stands on its cell there;
   - walking the 9.3 km floor in f64 frames (CLAUDE.md's planet-scale rule).
   - **A proposal for this rung, the operator's to decide when it comes:** the hand-made seed ship's
     places (the Commons, the mess hall) become cells and buildings on the generated ring, so the
     ship has one source instead of two.
3. **The far side overhead:** the 15 km ring's far side as cluster levels of detail and impostors
   (ship-geometry.md rung 6). This is what makes the default home look grand, so it comes straight
   after the floor.
4. **The support structure as members:** ribs, stringers, columns and spokes with real sections,
   sized by the structural solver (ship-geometry.md rung 3).
5. **Hubs, the locomotive, hangars, reactors, radiators and the stern;** cars that couple and
   uncouple (3.17.5).

## 10. Risks

- **Two sources of truth until rung 2.** The hand-made seed ship (`data/blueprints/ship_structure.ron`)
  and the generated orders describe ships separately. Rung 2's proposal ends that.
- **The parked minimum-home branch** (`refs/heads/home-data-model`) edits many files in
  `crates/humanity-ship/src/`, its `lib.rs` among them. Rung 0 adds a new module and touches
  existing files only to register it, so expect a one-line merge in `lib.rs`. Dispatch it in its own
  worktree from main.
- **The Rust port could drift from the scripts.** The tests pin the scripts' numbers, and a changed
  rule changes the scripts and this doc in the same change.
- **Judgement numbers:** rib and stringer sections, hub scaling, rail spacing, spoke lift counts and
  the view angle are starting values. Each is marked as judgement in `gen_rules.ron`.
- **The hull materials** for the big rings rest on the drum-limits finding's strengths. Master plan
  3.20 (2026-12-16) sets which materials suit which size, from the materials research.
