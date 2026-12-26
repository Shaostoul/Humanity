# The ship generator: every size from one order, colour-coded, side by side

**Status (2026-12-18):** rungs 0 and 1 built, and rung 2's first part (section 9): the generator, its
data and its tests, the Compare ships view on the Maps page, every size in 3D at full scale for
flying round with F9 (the operator's first goal), their materials (the second), and the player's
home on a cell of the 1,000,000 module's floor, the hand-built seed ship deleted (the third: section
9, rung 2), and rung 4's first part: the band roof's ribs, gutters and columns drawn as members at
their real sizes. The rest of rung 2 (walking the curved floor, the underside, the other rows), rung
3, the rest of rung 4 and rung 5 are planned. **2026-12-19:** the floor's grid is master plan
1.12's plot, 34 m along the axis and 55 m round the ring, and a ring is as long as its whole row
pairs (1.13); the steel ship (1.14, `data/ship/orders/steel_ship.ron`, its rings bare) is the world
ship, and the player's home stands on its first ring, turned onto the plot with a garden from the
street, over the hangars on the underside, its front open and one dry disc at its stern (master plan 1.18). The three colony modules' orders left the
data the same day (the sector car, Drum 1 train and the steel ship remain; the tests build the
three colony sizes in code to hold the generator to the master plan's tables).
**2026-12-23:** section 11 plans living at any plot of either ring; nothing of it is built.
**Code:** the `ship_gen` module in `crates/humanity-ship/src/ship_gen/` (`mod.rs` the order, the
rules and the plan; `sizing.rs` the master plan's arithmetic; `parts.rs` the layout; `tests.rs`
the master plan's numbers pinned; no GPU, no game); `src/gui/pages/maps/lineup_view.rs` (the
side-by-side view on the Maps page); `ship_gen/shell.rs` (rung 1: the plan's surfaces for the
patch tree, the cutaways, the lift openings) and `crates/humanity-ship/src/drums.rs` (the world's
ship, the lineup, the patch settings, each surface's material); `crates/humanity-core/src/surface_patches.rs`
(the patch tree, generalised from the planet's); `src/engine/zone_view.rs` (the zone view in the
world) and the flat zone-colour material, type 28 (`MATERIAL_TYPE_FLAT_ZONE`, 90-fragment-main.wgsl);
`crates/humanity-ship/src/ring_plots.rs` (rung 2: the world ship's plots, streets and shared places
on its first ring's grid).
**Data:** `data/ship/orders/<name>.ron` (one file per size), `data/ship/zone_kinds.ron` (every
kind of part and its colour), `data/ship/gen_rules.ron` (the rules' numbers). It reads
`data/ship/space_program.toml` (the per-person rows) and, from rung 2, `data/ship/shared_places.ron`
(the shared places on the ring) and the shipped homestead design's door (`data/homes/shipped/`).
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
  *Since 2026-12-19* (master plan 1.14, "Let's start with just the steel ship"): the player's home
  moves to the steel ship, two counter-turning S690QL steel rings 2,286 m in radius and 2,670 m long
  (17,055 homes each on 1.12's 34 x 55 m plots), a disc 4.7 km across at its stern, and the other
  material ships follow once it works. Built the same day: the steel ship, its homes on the plot,
  the hangars under them and a dry disc at each end (master plan 1.16); the colony orders removed.
  *Since 2026-12-20* (master plan 1.18): one disc a train, at the stern, the bow open.
  *Since 2026-12-23* the rings are 2,322.4 m in radius, so that eight town centres stand evenly round each (the operator:
  "Let's do 8. That way the drum divides evenly easily.").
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
| Zones and plots of the world ship | `crates/humanity-ship/src/ship_structure.rs` (`ShipZone.purpose`, `Plot`) | made by `ring_plots.rs` from the plan since rung 2 (section 9) |
| Colours as data | `data/rooms.ron`'s `default_color`, which the Maps page's ship view fills rooms with | `data/ship/zone_kinds.ron` works the same way |
| The per-person rows: bays, halls, works, parking | `data/ship/space_program.toml` | sizes the hubs and the locomotive |
| The f64 camera, labels that never overlap, the level picker, the cutaway | the Maps page (`src/gui/pages/maps/camera.rs`, `src/gui/widgets/label_placer.rs`, `ship_view.rs`, `src/engine/map_cut.rs`) | the lineup is drawn with these |
| One generator for drums and flat decks | habitat-generation.md ("a spine is a drum of infinite radius") | the order's `shape` field |

## 3. The order: what a size is made from

An order is a few lines. The steel ship, the world ship (comments shortened):

```ron
// data/ship/orders/steel_ship.ron
(
    name_key: "ship_gen.orders.steel_ship",
    // or Radius(r), as long as the rules allow; or HomesPerRing(n): the generator finds the smallest radius
    size: RadiusAndRows(radius_m: 2322.4, row_pairs: 36),
    rings_per_car: 2,                // rings come in pairs that spin opposite ways (3.17.2)
    cars: 1,                         // pairs in a train (Drum 1 is 3)
    // or Drum; front: what faces the open bow, Glazed or Steel (master plan 1.21)
    shape: Band(roof: Vaults(runs: Round(streets_per_vault: 3), rise_m: 36.0, spring_m: 30.0), front: Glazed),
    gravity_g: 1.0,
    shield: Bare,                    // or OnRing, or StillShell (master plan questions 18 and 31)
    hull_material: "steel_s690ql",   // an id in gen_rules.ron's hull_materials
    head: Mast,                      // or None, or Locomotive(diameter_m, parking)
    tail: Disc,                      // or None: one still disc past the last ring (master plan 1.18)
)
```

A bow (the mothership's) and a stern (the jump reactors and the main radiators) are planned heads
and tails, not yet in the order.

**The steel ship** (master plan 1.14, 2026-12-19), on 1.12's plot (34 m along the axis, 55 m round
the ring), the world ship: two bare rings of S690QL steel, 2,322.4 m in radius at the floor, each
2,670 m long (36 row pairs of 74 m and a path) with 256 plots round (64 blocks of four), 17,326
plots for homes a ring, a turn every 97 s (0.62 rpm). (Until 2026-12-23: 2,286 m and 63 blocks. Eight town centres
stand evenly round 64.) Since the same day the last row pair is the herds' pasture
(`data/ship/animal_sections.ron`, [ship-animals.md](ship-animals.md)), and since 2026-12-24 eight town centres
have their cells (`centres` in `data/ship/shared_places.ron`) and
three rows are kept free of homes for a race track, a sea and a stream (`kept_rows` in
`data/ship/gen_rules.ron`), so 16,005 homes stand on a ring. The tests in `tests.rs` pin these.

**Under the homes** (master plan 1.12, 2026-12-19): the underside is a hangar 55 m long under each
pair of facing homes, centred under the round path between them and running round the ring
(`gen_rules.ron`'s `stack.hangar_m`, the part `hangars`); between two hangars a 19 m strip under
the backs of each row pair's homes holds their lifts and pods (the part `underside`). Two pods
back to back take 16 m of it, so freight goes round the ring in the hangars, not in the strip
(home-grid.md 12.6; the strips' freight lanes were dropped 2026-12-22). At the ring's ends the hangars stop at the end
walls, 30.5 m long. They are 13 m tall, `stack.underside_m`, which is still home-grid.md section
7's proposal, not a decision. Not yet: walls between a hangar and its strips, and crossings under
the cross paths.

**The disc at the stern** (master plan 3.22.5, 1.14, 1.16 and 1.18; the order's `tail: Disc`): one
still disc past the steel ship's last ring, 30 m off it, 60 m deep, its rim 55 m past the rings' floor (4,755 m
across), and the bow open. One disc a train since 2026-12-20 (master plan 1.18, question 37, the
operator: "Also, let's only have one disc. That way one side of the ship is always open with a place
to see stars or the planet."); a dry disc stood at each end from 2026-12-19 until then. Since 1.16
no ship of the fleet carries shield water (the operator: "Let's go ahead and get rid of it. Since we
got rid of the main shields."), so the disc is its steel frame alone (`stern_disc.disc_frame`, 1.5 t
a square metre: 0.19 m of S690QL were it one plate, the size it had for 10 t/m2 of water), and there is
no skirt and no collar: the bow and the 80 m gap between the
rings are open. It is no air closure, since each ring's
own edge walls hold its air.

*Its back, built 2026-12-24* (`ship_gen/fittings.rs`; the sizes are the fleet study's,
`docs/reference/research/2026-12-23-mothership-family`): the main hub and its dome, eight piers with 16 berths
and 16 cranes, eight tanks of water and eight of liquid air, eight main engines, the repair bay, eight rows of
still homes, eight cooling blades, the thrusters, three dishes, the rails, the hatches, the painted figures and
the yard's 64 arms. **They are a list in data**, `gen_rules.ron`'s `discs.back`: a form (a box, a drum, a ball, a
dome, a dish, a track round the disc, a painted figure), its sizes, how many, how far out from the axis or the
rim, and which way round. A new thing is a new row there, a look in `drums.ron`'s `materials` and a name in
`en.json`. Budget, stated before it was built: under 20,000 faces, 0.1 ms a frame with the whole disc in view and
nothing from aboard. Not yet: ships at the berths, lights at night, the cranes at work, the disc standing still
while the rings turn, and what is inside it (the jump core, the reactors). Not seen in the game yet.

The ship is 5,515 m long without its mast and the cooling blades (6,770 from the tip of one to the tips of the
others) and 0.93 Gt without what fills the disc's tanks, 12 Mt: the hull 474 Mt, the floor and
soil 310, the roof 103, the disc's frame 27, the spine 14 and the air 5 (0.91 Gt until the ring had 64 blocks, 2026-12-23). Question 39's
roof, 2 m panes on round bars over deep arches, weighs 1,240 kg a square metre of roof, 1.32 t a
square metre of floor where the judgement before it was 0.3, and the hull carries what the roof
adds (1.14's hull to load 1.0): the hull carries 55.6 kPa, 722 mm of S690QL (5.67 t/m2), where
1.14 has 45.6 kPa and 592 mm, and the ship was 0.74 Gt (1.18: 0.72). Question 39 priced the bigger
panes at 0.79 to 0.84 Gt counting the thicker glass alone (`rib-view.js`); the generator counts
the bars and the deep arches as well. Every size is a value in `gen_rules.ron`'s `discs`. Raising `water_m` to 3.22.5's
10 m gives the disc its water back: a water face outward (`disc_water`), a skirt of water 120 m back
from the disc over the last ring and a 120 m collar over the gap between the rings, both 45 to 55 m
past the floor; then the ship is 5,525 m long, the disc, skirt and collar 240 Mt and the whole ship
1.15 Gt. The Compare ships form's "Head" row picks none, a mast or a locomotive, its "Tail" row none
or the disc.

**The spine, built 2026-12-23** (master plan 3.22.4, 1.19 and 1.26; `gen_rules.ron`'s `spine`): a
train that ends in a disc has one still tube down its axis, 300 m across with a wall of 0.35 m of
steel, from the disc to the first ring's open end, which a plate closes. It holds the disc and
carries the rings' pushes on one another while the ship turns to keep a planet in view. The hub, the
bearings, the spokes and the lifts to the axis stand round it, as far out from its skin as they stood
from the axis: so the hub is 360 m across, and the 111 spokes, 4 m wide, have 1,131 m to share where
they meet the bearing, not 188. The lifts to the axis are 37 a ring, as many as the rim asks for: 18 was all the
narrow bearing had room for. An order without a disc has no spine, nor has one whose rings are
narrower than 1 km. In the game it is a bar 7.5 degrees wide overhead from every floor, its skin polished steel
(`looks.ron`'s `mirror_steel`) because a fifth of the light sent down the axis glances along it. It
does not dim the floors: a mirror overhead shows the lit ground it hides. The spokes and lifts are
drawn too, dark as the roof's frame.

**The bow mast, built 2026-12-23** (master plan 1.26, whose table its sizes are; `head: Mast`,
`gen_rules.ron`'s `mast`, `ship_gen/mast.rs`): on the spine's bow end a cone narrows to a still tube
40 m across, 785 m long from the ring's open end. It goes through the middle of the turning mirror,
600 by 849 m and leaning 45 degrees, whose hole four struts cross from a collar on the mast; it
carries the jump field's far pole, a plain dark drum; and it ends in the observatory, four fifths of
a ball of glass 50 m across on round bars laid as even triangles, one whole pane dead ahead. A mast
needs a spine to stand on, so an order with a mast and no disc, or with rings narrower than 1 km, is
refused in plain words. Its weight, about 0.004% of the ship by 1.26, is not in the ship's figures.
What is not there yet: the light itself (the film, the beam, the mirror's cloud-bright look and the
shutters come with the sunlight's own rung, 3.22.9), so the mirror shows the dark sky; and the mirror
stands still while the game's floor does too, since nothing in the game shows the rings turning
against the ship's still parts. `film_deg` turns it round the mast. Nobody can walk out there yet.

**The five orders the generator began with** (derived by the sizing scripts; the 100,000 and
1,000,000 sizes by `colony-any-size.js`, which steps the radius by 5 m). Their figures were worked
for the 21 x 34 m cell and rings 1.2 radii long; the tests hold the generator to them on that cell.
On 1.12's plot the same orders hold about 2.5 times fewer homes a ring at a radius (the colony sizes
that name homes grow instead: the 1,000,000 module's rings to 12,160 m). The three colony orders
left `data/ship/orders/` on 2026-12-19, once the steel ship worked (1.14; the orchestrator's
approved plan, step 6): `tests.rs`'s `colony` builds them for the tests, and the shell's tests draw
them, so the master plan's tables stay pinned. The sector car and Drum 1 train remain as data:

| Order | Rings | Homes | Ring, radius x length | Spin | Length without its head | From |
|---|---|---|---|---|---|---|
| Sector car | 2 | 992 | 250 x 300 m | 1.89 rpm | 660 m | master plan 3.17.2 |
| Drum 1 train | 6 (3 cars) | 2,976 | 250 x 300 m | 1.89 rpm | 1,980 m, plus bow and stern | 3.17.2, 3.17.5 |
| Colony 10,000 | 2 | 15,882 | 1,000 x 1,200 m | 0.95 rpm | 2,480 m | 3.19.2 |
| Colony 100,000 | 2 | 100,000 | 2,465 x 2,958 m | 0.60 rpm | 5,996 m | `colony-any-size.js 50000` |
| Colony 1,000,000 | 2 | 1,000,790 | 7,765 x 9,318 m | 0.34 rpm | 18,716 m | `colony-any-size.js 500000` |

A new size is a new file in `data/ship/orders/`, never code (infinite-of-x).

**Where the player's home sits is data too:** `world_ship` in `data/ship/drums.ron` names the
order, `steel_ship` since 2026-12-19 (master plan 1.14; `colony_1m` before, 1.10). At that ring's
radius a 55 m plot sags about 163 mm below a straight line across it (derived: 55² / (8 x 2,322.4)),
against 1.51 m on Drum 1 (home-grid.md section 8's table), so a home built flat sits on it as on
gentle ground.

**The shapes.** `Drum` closes the ring with flat end caps held like a wheel, its air reaching the
axis. `Band` is his idea of 2026-12-16 (master plan 1.10 and 3.21): a ribbed glass roof close to
the floor, many vaults side by side with their valleys over the cross paths, the gutters on
columns, the ends of the ring open. Master plan 3.21 proposes `Band` for the 100,000 and
1,000,000 orders and `Drum` for the rest. The roof's `runs` says which way its vaults run, both
drawn from the same members (master plan 1.21, question 40, 2026-12-20, the operator: "I like the
sound of this."):
- **`Round(streets_per_vault: 3)`, the steel ship's and the default:** each vault runs round the
  ring and arches along the axis, its valleys over every third street (222 m apart on the steel
  ship: 11 valleys, 12 vaults; a short last stretch joins the vault before it, so no vault spans
  under half the pitch). The end vaults spring from the edge walls' inner faces, so the walls rise
  only to the gutters. A rib is a round bar every 2 m round the ring, centred on whole multiples
  of 2 m round the gutter's circle, arching along each vault (`Shape::Arches` with
  `VaultLayout::Round`); a gutter rings the ship over each valley street (`Shape::RingsAlong`),
  the columns stand in that street, and a deep arch runs along each vault over each column. Every
  home keeps part of its street to itself, its car berth and its gate's walk (`gen_rules.ron`'s
  `roof_column_clear_m`, metres round from each cell's start), so the columns stand evenly round,
  as many to a block as leaves them at least `roof_column_every_m` apart and every one outside
  those spans (`sizing::round_columns`: the spans, taken modulo the spacing, are where the first
  column may not stand, and it stands in the middle of the widest gap). On the steel ship 21, 22.8
  and 25.3 m cannot clear them, so they stand 28.5 m apart, eight a block, 504 to a valley and
  5,544 in all, the nearest 1.95 m from a berth on an even row (an odd row's homes stand turned half
  round since 2026-12-23, so their berths are elsewhere along the street and are not cleared yet:
  section 11.3, F5); a deep arch carries 28.5 m of roof, 1.36 times
  its share along (2026-12-21: 21 m apart put a column over the berth of every home whose street
  is a valley street, four of the twelve drawn). Seen from the floor the ribs run toward the ship's
  open ends, so the view along the ring passes between them rather than through them: 1.21 counts
  73% of the open end seen at 15 degrees up through the coated glass, where the vaults along the
  axis pass 19%.
- **`Along(blocks_per_vault: 1)`:** the vaults run along the axis, from edge wall to edge wall,
  each spanning one block round the ring between two cross paths (master plan 3.21.3).
The generator adds, for a `Band`:
- **the roof's parts:** columns, gutters, ribs, panes and the edge walls, each with its zone kind
  (glass is `hull`, the ribs and columns `structure`, the gutter rails `ways`). A rib stands on
  the glass's axis side, the panes hanging under it and the air pressing them up onto their seats
  (master plan 3.21.3). Along the axis, a rib is an arch over every vault, one every 2 m along the
  axis, centred on whole multiples of 2 m (`Shape::Arches`); the gutters run along the valleys 30
  m up, each a box beam and a rail; the columns stand every 21 m along each cross path from the
  gutter's foot to the floor. Their sections are in
  `gen_rules.ron`'s `structure`: ribs 0.4 by 0.9 m, gutters 2 by 1 m, columns 2 m square, each
  with the load it carries beside it (sized 2026-12-19 for the 225 m vault of 1.12's block; 0.3 by
  0.6 m and 1.5 m for 3.21.3's 142.8 m one);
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
     section 5; rung 2 here). The roof's are data since 2026-12-18 (`gen_rules.ron`'s
     `structure`), each beside the master plan's load it carries (rung 4).
3. **The floor.**
   - **Cells and bands:** cells by home-grid's rule, in bands: home bands, farm bands, the greenbelt
     and the landings (master plan 3.4; which band holds what is data).
   - **Shared cells:** about 6% of cells are shared, each with a kind: commons, park, stair, ramp,
     shaft. A cell's kind decides its zone colour. A kind may name a home design (`design`): a
     cell of it that the grid puts across Main Street from the drawn homes (the last column round,
     on a drawn pair's rows) stands as a plot of that design's kind, nobody's to claim, its front
     walk onto Main Street (`ring_plots.rs`, home-grid.md rung 9, 2026-12-20). On the steel ship
     those are four parks, on rows 23, 31, 39 and 47, drawn with the park's design (an orchard
     round a lawn) from `data/homes/shipped/`; a kind whose design is not built in leaves its cells
     soil and says so in the log.
4. **Ways** (paths, roads and rail).
   - **Topside:** round paths of 6 m or more and cross paths of 6.8 m, for people, bicycles,
     carts and an emergency vehicle (home-grid.md section 8).
   - **In the underside:** since master plan 1.12 (2026-12-19) a hangar under each pair of facing
     homes and, between the hangars, 19 m strips under the homes' backs for their lifts and pods;
     45 m clear spans under the bands with no homes, and boulevards on the edges of
     each neighbourhood of about 262 m (home-grid.md section 7).
   - **Trams along the ring** (home-grid.md 12.6; built 2026-12-22): a walker at 1.4 m/s takes 3.6
     minutes along a 300 m sector ring but 111 minutes along a 9.3 km ring (derived). So rings of 1
     km in radius and up have tram lines along their length on the underside's floor, one under
     every fourth cross path, Main Street's first (`gen_rules.ron`'s `trams`; the part
     `tram_lines`): 16 on the steel ship, 912 m apart (every third, 21 of them, on the 63 blocks it had until
     2026-12-23). Each stops under the middle row pair and the
     next, and every fourth pair outward, 10 stops a line, and a public stair stands over each of
     the 160 (`RingGrid::stop_cells`): the stair is the last plot before the line's cross path, or
     the one before it where a park or another shared cell stands there. The other shared cells do
     not move for them; the ring's other stairs stay evenly spread. A ring whose blocks four does
     not divide takes the largest number under four that does. The lines are the superstructure's
     transit line (mothership-superstructure.md, M2). Not yet: the stops and the cars.
   - **The underside's other ways** (home-grid.md 12.5 to 12.9; built 2026-12-22 as parts of the plan,
     `gen_rules.ron`'s `underside_ways`), on the rings that have trams:
     - a 3-hour **fire wall** round the ring along both edges of every hangar hall, so each hall and
       each strip of pods is a compartment of its own: 72 walls a ring on the steel ship
       (`fire_walls`);
     - the **round tram line** in a 14 m strip along the fore edge of the middle hall, under Street
       19 (`round_line`), which leaves 41 m of that hall;
     - a **road** through every hall along its edge, 7.3 m wide, 37 a ring (`hall_roads`), its limit
       25 km/h, where the spin makes a driver 9.5% heavier one way and 9% lighter the other;
     - a one-way **lane** with a footway under each cross path that has no tram, 42 a ring, 21
       running aft and 21 fore, turn about (`axis_lanes`, `RingGrid::axis_lanes`), 40 km/h.
     They show on the Maps page's ship lineup. They are not drawn in the world, since nobody can
     stand on the underside outside their own pod yet; when that opens they are drawn as members
     (`drums.ron`'s `members`) and the walls get their doors and shutters (home-grid.md 12.5).
5. **Lifts.**
   - **One per cell,** from the house down to the underside (home-grid.md section 4).
   - **Shared:** a helix ramp every so many blocks, and freight lifts at the landings sized for
     16 x 10 x 7.8 m, 250 t loads (home-grid.md sections 7 and 8).
   - **Spoke lifts** in each end cap, from the floor to the axis: four a cap at Drum 1
     (ship-geometry.md section 4). The count is judgement, scaled with the cap's size.
   - **Edge wall lifts** (home-grid.md 12.7; built 2026-12-22, `edge_wall_lifts`): on a ring with a
     glass roof the lifts to the axis start at the edge wall's top, so at the end where the ring
     meets its hub a shaft 3 m square climbs the wall's inside from the underside to the foot of
     each, beside it: 37 a ring on the steel ship, in the end street, which keeps 2.4 m to pass.
     Not yet drawn in the world.
   - **Spoke length:** 250 m at Drum 1 and 7.77 km at the 1,000,000 module (derived). The car's
     speed is data, and the ride time follows from it.
6. **Hubs.** The still part between the two rings of a pair: 60 m across and 40 m long at the
   sector car (3.17.3), with the docking collars, couplers, transfer cars, the pair's motors, the
   data room and the zero-g works. How hubs grow with the ring is judgement (`hub_scale`).
7. **The locomotive and its hangars.** The space program's bow rows, with its allowances (1.4 for
   circulation, 1.1 for structure) on a row it marks `net = true` (the bridge alone), on decks 15 m
   apart in a cylinder at 70% usable. Parking is 200 m2 a craft, one craft per 20 people (master
   plan 3.19.3; `colony-locomotive.js`):

   | Order | Bays and halls, gross | Parking, gross | The locomotive |
   |---|---|---|---|
   | Colony 10,000 | 50,800 m2 | 159,000 m2 (795 craft) | 200 m across, about 143 m long |
   | Colony 100,000 | 273,000 m2 | 1.0 km2 (5,000 craft) | 300 m across x about 386 m, or 500 m x about 139 m |
   | Colony 1,000,000 | 2.71 km2 | 10.0 km2 (50,040 craft) | 1 km across x about 347 m, or the craft berth in the end caps |

   *Corrected 2026-12-17 (rung 0):* this table, master plan 3.19.3 and `colony-locomotive.js` had
   applied the allowances to every row; the space program marks every bay row and the parking row
   `net = false`, their areas being the whole deck already. The generator reads the rows from the
   TOML and follows its flag.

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

**The materials look (goal 2, built 2026-12-18).** The operator's second goal: "Our second goal is
to get them to render with proper textures." The zone view has two looks, swapped with X or in
Settings, Graphics, "Ship look":
- **Zone colours,** above: flat and unlit, for reading the plan.
- **Materials,** the default: each surface drawn as what it is made of, in sunlight and shadow.
  What a surface is made of is `data/ship/drums.ron`'s `materials`, by its part's role; how each
  material looks is `data/ship/looks.ron`, one row a material. The gardens on the plots use the same
  rows: a garden plan's `ground` names the look it stands on (`mown_lawn`, `meadow`, `flower_bed` or `soil_on_steel_deck` today), so a new
  row here is also a ground a garden can name ([home-grid.md](home-grid.md) section 15, rung 9). A row
  holds:
  - its pattern: plates in a running bond (a steel hull's strakes), a grid of panels (glass panes
    in their frames, composite panels, radiators), mottle (grass and soil), smooth (water), or
    void (air, left out of the shell so a cut shows the space empty);
  - its colours, roughness and metallic;
  - the plate's size, the seam's width and how much plate to plate varies.

  A material that cannot stand bare has a `skin` in `drums.ron`: what holds it, drawn on every
  face of the part but a cut (where the material itself shows) and the faces its `shows` lists
  (`ship_gen::shell::Face`: inner, outer, side, cut; `Drums::face_material`). A shield's water is
  held in tanks, so from outside every ship is its shield tanks' wall, white thermal paint, and the
  water shows only where a cut opens them; a deck shows its grass and soil on top and its steel
  plate underneath. Why (2026-12-18): every order carries its water shield outside its hull, so
  the shield is the outermost layer, and its outside was drawn as deep water: the operator saw the
  ships as "dark, near-black blue cylinders with little plating visible". The white is a real
  thermal control paint's: AZ-93 gives back about 85% of sunlight (looks.ron cites it), where the
  grey hull paint gives back about 55%. A drums.ron edit that changes only what a face is made of
  rebuilds that face's patches (the zone view's reuse compares the materials as well as the
  shapes).

  The patterns are made on the graphics card (material type 29, `ship_look` in
  `90-fragment-main.wgsl`), from each vertex's place on its surface in metres
  (`ship_gen::shell::UV_WRAP_M`). Every line and plate is filtered by its size on screen, so a
  12 mm weld seam on a hull seen from kilometres away is part of the plate's grey, never a shimmer.
  Why made in the shader and not image textures: the ships are kilometres across, so an image
  would repeat thousands of times and show its grid from afar, while these never repeat and take
  no video memory. Scanned textures for the last metre under the eye are the next rung, a download
  the operator chooses. The glass lets the light through (its `alpha` in looks.ron), drawn in the
  transparent list with its frames solid. The Maps page's layer is always zone colours.
  (Checked against the code 2026-12-18: `engine/zone_view.rs`, `drums.rs`, `ship_gen/shell.rs`;
  again after the roof's members, the same day. The gardens' ground 2026-12-21:
  `crates/humanity-ship/src/gardens.rs`, `src/engine/plot_gardens.rs`.)

  The pattern's numbers ride in the material's `params2`, the second colour in its `w`. The shared
  shader tail reads a material with `params2.w` above zero as a body in the sky lit by its own sun
  (`is_sky_body`, for the Moon), so type 29 is kept out of that rule beside the cloud deck, and its
  Rust twin `key_lights::celestial_sun_for` with it. Before that, the first build drew every ship
  solid red: lit by a "sun" of (1012, 12, 2.5).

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
  - **The gap, written down 2026-12-17 (rung 0):** the website does not show the lineup yet.
    `humanity-ship` is a plain dependency of the root package, so the generator is in the `wasm`
    feature's build; it is pure Rust and reads its files through `std::fs`, which a browser build
    would replace with the files fetched. But nothing on the website loads a wasm module today: no
    page imports one (`src/wasm_entry.rs` has no loader), CI builds none, and this machine has no
    wasm32 target to check the build with. So the mirror waits for the website's first wasm
    loader. Until then the website's Maps page (`web/pages/maps.html`) has no Compare ships view.
    A route without wasm, if that loader stays far off: a test writes the generator's plans as
    JSON into `web/shared/`, checked fresh the way `check-library-fresh.js` checks the Library,
    and the website draws them. The rules stay in one place either way.

## 8. Budgets

- **Generating a plan:** under 25 ms for any order on one core (judgement, measured by a test).
  Grids are rules, so the 1,000,000 module costs about what the sector car does.
- **The 2-D lineup:** under 1 ms of CPU a frame for a few hundred shapes, and nothing on the GPU
  beyond the page itself.
- **The 3D zone view (rung 1 on):** one flat, unlit colour a surface, which costs less than the
  normal lit draw. It sits behind its own switch; with the switch off, the frame is the same, bit
  for bit. Bounded by data/ship/drums.ron (2026-12-18):
  - **Draws:** at most `max_leaves` (2,000) a frame.
  - **Roots:** every size together, whole, is 777 (tested at under half the leaves).
  - **Patch size:** about 20 KB a patch (357 points and 2,304 indices at grid 16), 32 KB on average with the members (2026-12-26).
  - **Video memory:** 54 to 80 MB in view on Main Street, up to 200 MB kept (three budgets' worth), held by `drums_the_patches_keep_to_their_memory`.
  - **CPU:** up to `build_ms` (2 ms) a frame while building, then the selection alone.
  - **Measured:** at the vantages in rung 1.
- **The world ship round the home (rung 3), measured 2026-12-22** on the RTX 4070 at 2560 x 1387,
  the whole frame's graphics time: 17.8 ms across the ring, 18.6 down the street, 16.5 toward the bow, 14.2 from 60 m above the home and 11.1 straight up, about 4.6 of it Earth's clouds, which nothing aboard shows. The ship's surfaces themselves
  (triangles and flat colour) take 1 to 5 ms of it, their patterns about 1, and their light the rest.
- **Memory:** a plan is kilobytes. The far field of a 15 km ring is ship-geometry's rung 6.
- **Network:** none. Orders are local data files. A server's generated ship will send its order,
  a few hundred bytes, never its triangles.
- **No caches across runs** (CLAUDE.md's no-caches rule):
  - Every load generates the plan again from its order.
  - The plan in memory is rebuilt whenever the order file's version changes.
  - It obeys the one "turn off all reuse" switch (`HUMANITY_NO_REUSE=1`; the reuse rule), and
    each place that keeps something says so where it is declared, with a `// reuse: site:` comment
    (the lineup's loaded plans, the zone view's shell and its built patches); `reuse.rs` keeps only
    the rule (checked against the code 2026-12-18: `tests/reuse_switch_lint.rs` fails a site list
    written back into it).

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
   - **Built 2026-12-17.** `crates/humanity-ship/src/ship_gen/`, the data above and
     `src/gui/pages/maps/lineup_view.rs`; 16 tests in `ship_gen/tests.rs`, each seen red (its
     header says how); `ship_gen_data_parses` runs in `just validate-data`; the snapshots are
     `maps_compare_ships` and `maps_compare_ships_fitted`. The calls made on the way, each
     changeable in data or code without a new design:
     - The sector car and the 10,000 module order a radius (250 m and 1 km, as 3.17 and 3.19 do);
       the 100,000 and 1,000,000 modules order homes and the generator searches the radius
       (2,465 m and 7,765 m). A search for 7,941 homes finds 995 m, not 1 km.
     - The 100,000 and 1,000,000 orders are bands with the glass roof (3.21's proposal); `shape:
       Drum` in the order makes them drums, and the tests pin both.
     - Radiators stand on each drum's outer end caps until rung 5 places them for good; a band's
       roof is its radiator, so a band has no separate radiator part.
     - A hub's inside is split into power, works and hangars by judgement (3.17.3 names what is
       there, not where).
     - The band's hull skin is worked at the hull radius with walls from the crown down to the
       hull: 2.18 m2 a m2 of floor. 3.21.7 used the floor radius and 66 m walls (989 km2 against
       the generator's 993 km2 at the 1,000,000 size).
     - The structure's mass is not reported until rung 4's solver sizes the members.
     - Corrections found by the tests: the steel wall of 3.19.2 (6.9 t/m2 at 355 MPa, not 7.0) and
       the locomotive (section 4.7), both noted in the master plan with the date.
     - **Cost:** a plan of any size is under 300 parts and generates in under 25 ms (both tested; under 10 until the ring of 64 paths, 2026-12-24);
       the view keeps the five plans between frames, tagged with the files' stamp (checked once a
       second, every frame with `HUMANITY_NO_REUSE=1`), and paints only what is on the canvas.
       No GPU work beyond the page's own shapes.
**The order of work (the operator, 2026-12-18, answering what needs models).** Verbatim, in order:
"Getting the ships to spawn as the simple colors in their full size close together so I can easily
look at them with the f9 dev flight cheat." Then: "Our second goal is to get them to render with
proper textures." Then: "Then we can start building the homestead design around a centralized
pillar for each home aka the elevator with utility lines." On models: "I'm fully open to creating
placeholder models just so we can get everything tested and in game. Simplicity is great.
Especially if we make it easy for people to modify the procedural shapes too." Plot size is open
(his wish: "possibly even 1597 by 987 per homestead", 47 x 47 cells), so a plot stays data, so many
cells across and along, never one size in code. Rung 2 below waits for the third goal.

1. **The shell in 3D, every size at full scale side by side.**
   - **Built 2026-12-18**, together with ship-geometry's rung 1:
     - **The shell** (`ship_gen/shell.rs`): every solid of revolution's faces from the plan in f64
       (rings, end caps, shields, the hull, the decks, the band's vault roof), the cutaways (whole,
       half along the axis, across), each surface with its plate's depth and, through
       `data/ship/drums.ron`'s `materials`, its material.
     - **The lift openings** in each end cap, cut exactly, with their walls.
     - **Faces that lie on one another settled exactly** (`resolve_coplanar_faces`). The plan's
       parts overlap: the radiators on an end cap's face, the cap over the layers' ends, the
       bearing inside the cap. Coplanar faces flickered against each other at the 10,000-home
       ring's edge. On each shared plane, cylinder or cut face:
       - **Two solids touch:** both faces go.
       - **Both faces point the same way:** the later part shows, as Maps paints it, and the other
         is cut back round it.
       A test checks every size and cut pair by pair.
     - **Stable keys** so a saved change rebuilds only the surfaces it touched.
     - **The patch tree** (`humanity_core::surface_patches`): split by screen error, f32 offsets
       from f64 anchors, skirts at the seams.
   - **The lineup** (`data/ship/drums.ron`'s `lineup`): every order in `data/ship/orders/` side by
     side along +z, smallest first, floors level with the world ship's floor, starting past its hull
     (since rung 2; it started past the hand-built ship's far end before); a new order file joins the
     row by itself. One ship alone where the home's ship stands, for rigs, with the `zone_view_ship`
     pin.
   - **The zone view in the world** (`src/engine/zone_view.rs`):
     - **Switching it:** the Z key steps your ship alone, every size beside it, cut in half, cut
       across (since rung 2 the world ship is always drawn, so there is no "off"; before it, Z
       stepped off, whole, half, across). The same choice is in Settings, Graphics, as "Ship zone
       view", with its cost. The Maps page has a "Ship zones"
       layer, and rigs have the `zone_view` and `zone_view_ship` showcase verbs.
     - **What it draws:** each surface in its zone kind's flat colour, unlit (material type 28),
       casting no shadow; or, in the materials look (goal 2, the X key, section 6), as what it is
       made of, lit and shadowed (material type 29, `data/ship/looks.ron`).
     - **Always**, "aboard" reaches the drawn ships' box, so flying among them keeps the ship's
       frame, and the scene's far plane reaches past the farthest drawn ship. Without that, the
       Render distance setting (500 m unless changed) cut every ship off a few hundred metres out,
       found at the first boot (2026-12-18); the setting's hint now says your ship always draws
       whole.
   - **Checks:** the shell's tests (patches on their surfaces, the cutaways, faces outward, the
     openings exact holes, keys, placement, the tree's budget), the lineup's, `just
     verify-runtime`, and a vantage per size (`zones-<size>-half`, `zones-steel-ship-floor`,
     `zones-lineup`), and `zones-steel-ship-across` for the section the home stands in, the hangar
     deck included (2026-12-19).
   - **Cost:** see section 8's zone view line.
2. **The floor, and the player's home on the 1,000,000 ring:**
   - **Built 2026-12-18 (the operator's third goal):** the hand-made seed ship is gone on his yes
     ("Yes, delete them"): `data/blueprints/ship_structure.ron` (removed; mothership-1, First Street, the
     cabin block, the districts), both 55 x 89 m homesteads, the cabin and apartment starts, the hull
     wrap (`hull.rs`, `hull_profile.ron`, the H key). In their place:
     - **The world ship's places** (`crates/humanity-ship/src/ring_plots.rs`), made again from the
       files at every load, on the game and the relay alike: the ship `drums.ron` names
       (`world_ship`: colony_1m when built, the steel ship since 2026-12-19) is planned, and its first ring's grid holds the seed ship's shared
       places (`data/ship/shared_places.ron`: the Commons with its mess hall, the town centre
       (General Services alone until 2026-12-22, home-grid.md rung 6), the mall on the next pair
       aft, and the South Commons),
       twelve homestead plots on the row pairs nearest halfway along (p1 nearest), each pair's
       street (its round path, read "Street N") and the spine (the cross path at the floor's lowest
       point, read "Main Street") joining every street. The town centre stands on the pair nearest
       halfway, the Commons four pairs fore (three until 2026-12-19, when a pair grew to 74 m) and the South Commons four aft, so both mess halls
       stand among the homes and none is more than four pairs from one (the five-minute walk rule,
       ship-homes-and-logistics.md 2.9). Open spans join zones a step apart (0.6 m or less) and the
       Maps levels merge floors within a step, because a place two cells round stands 0.24 m over
       the spine: the ring is walked from a home to its street, along Main Street and up to the
       Commons with no corridor between the ways. Each plot and place stands on the path's top at its far edge round, the
       floor's highest point under it (9 cm over the grass at column 0's far edge). The plots
       use the SHIPPED design's door, so every computer and the relay make the same ship hash.
       Since 2026-12-20 the park and commons cells across Main Street from the homes stand as plots
       too, four parks on the steel ship (section 4, "Shared cells").
     - **The home:** `data/homes/homestead.ron`, one person on one cell (21 x 34 m): a 5 x 8 m
       house round the pillar at the eye of the Fibonacci spiral (a 3 x 2 m command center holding
       the trunk's shaft, the command seat and the spiral stair's well, with a 1,600 kg lift's shaft
       just outside the back wall), four greenhouses, a hens' coop and open grass (minimum-home.md
       5.1, home-grid.md sections 3 and 4). The living room is a studio (a room type of its own:
       living, kitchen and bed, its station the wardrobe), the mirror over the wet corner's basin
       reflects and is the look editor's station, and the command seat has every page of the game
       round it on ten 36-inch screens (the acre bedroom's battlestation, in-world-screens.md
       section 6). Its household is `data/machines/home_cell.ron`: the furniture, the respawn pod by the
       lift, the greenhouses' beds and towers, and the ship's water main and 400 V feed where they
       come up the trunk (`trunk_water`, `trunk_power` in the catalog). One start.
     - **The home pod and the lift** (the same day, the end of goal 3): a pod under every home's plot,
       18 m down on the underside's floor (`data/ship/home_pod.ron`, `ring_plots::HomePod`, zone
       `pod-<plot>` after the shared places and the streets), the one under the home furnished by its
       household (zone `home-pod`): the workbench, smelter, electronics bench, mushroom cabinet,
       battery, CO2 scrubber, cistern, greywater recycler, composter and the stores, so First Steps
       is walked to its end in the home. The lift (`home_lift`, 1.0 m/s, home-grid.md section 4)
       stands in the pod and rises 18 m in a concrete shaft to the house; its stops are its own
       body's floors and those of every zone its shaft rises into (`lifts::stops_through`), and the
       footing lets the car carry its rider through the house's lift-room floor
       (`Footing::shaft_over`). The Maps page gains Basement 1, the pods' level.
     - **The zone view** draws the world ship always, round the home, in its materials; Z steps
       your ship alone, every size beside it (the row now starts past the world ship's hull), and
       the cuts. The glass is see-through (`looks.ron`'s `alpha`), and in the materials look the
       cells' layer is open floor (Void), so the homes stand on the soil.
     - **Why these calls:** column 0 of the even rows because cells at the same place round stand
       level, column 0 curves least, and one design then fits every plot without turning (the odd
       rows wait for a mirrored design); twelve plots, as the seed ship had; the generator's files
       are built into the exe (`embedded_data.rs`), so an install that unpacks only those copies
       still has its ship and its home.
   - Still to build: the underside's floor and lanes as places to walk (the pod's roller door stays
     shut), the spiral stair down the pillar, the opening over each lift's shaft in the house's floor (the car
     rides through it, and a landing's gate bars it while the car is away, but it is drawn whole; the
     deck under it is open since 2026-12-22: ship-geometry.md section 9, rung 1); walking the whole 9.3 km
     floor in f64 frames (the floor is flat under each zone today, fine near the lowest point;
     CLAUDE.md's planet-scale rule); the odd rows and the cells further round; coloured cells and
     other homes beyond the camera.
3. **The far side overhead:** the ring's far side as cluster levels of detail and impostors
   (ship-geometry.md rung 6). This is what makes the default home look grand, so it comes straight
   after the floor. **Planned 2026-12-19** (the operator: "Start rung 3 here"; the fidelity check
   the same day, with the `roof-floor-up` and `looks-steel-ship-floor` captures):
   - **What a real eye sees** on the steel ship, the far side 4.6 km overhead at 75 degrees of view
     (4.9 m a pixel): a plot is 7 x 11 pixels, a house 1 x 1.6, a street under a pixel, as from a
     small plane over a suburb at 15,000 ft. The cues, strongest first:
     - the plot grid, each plot a little different (identical plots read as wallpaper);
     - lights at night;
     - the greenhouses' glints;
     - the shade where things meet the ground;
     - the far roof's gutters as faint lines (its ribs average into a veil of about 20%).
     There is no haze: the 4.5 km between the two roofs is vacuum, so only 60 to 130 m of the path
     is air (it passes more than 98%). The contrast was lost in the glass: four uncoated panes, 8
     surfaces at 4% each, pass 72% a roof and 52% through both. Since question 40 (master plan
     1.21) every face is coated and three panes are bonded into one block, four surfaces passing
     about 99% straight through, and the shader draws the glass passing less the more slantwise
     it is seen (`ship_glass_pass`, the look's `surfaces` and `coated`).
   - **The technique for each distance**, as Epic's City Sample (2021) splits a city: geometry
     near, merged proxies in the middle, texture space far. Cluster geometry does not merge separate
     homes, and at a pixel a house it shimmers and wastes shading; octahedral impostors suit tall
     shapes, not plots ten times wider than they are tall. So:
     - under about 350 m: the meshes and the neighbours' baked shells, as today;
     - 350 m to 1.4 km (a plot 24 to 100 pixels): proxies;
     - beyond, the whole far side: a baked plot atlas read by the floor's own shader.
   - **3a, the sunline. Built 2026-12-19.** Lit by the real Sun's one direction, through the hull, the far
     floor faced away from it and drew black, and the floor under the home was lit by wherever the
     Sun stood round the station's orbit. Now the ship has its own light, `data/ship/sunline.ron`
     (`humanity_ship::sunline`), the shared day of master plan 3.13:
     - **The day:** 06:00 to 19:00 at the gardens' 28 mol a square metre a day: 598 umol a second,
       30% of full sun; about 32,000 lux in the colour of a noon on Earth (5,500 K, Sun and sky
       together; until 2026-12-25 a black body's at 6,500 K, a little pink on white stone).
     - **The evening:** to 22:00, the 3 hours before bedtime, at 10 lux and 2,700 K.
     - **The night:** 8 hours at a quarter of a lux and 2,200 K.
     - **How bright it is drawn:** the renderer has one fixed exposure and no eye adaptation yet
       (renderer-roadmap.md section 6), so each level is drawn as an eye adapted to it sees it, on
       the scale the planet's lights use: the day at 1.8 (the Sun's 2.5 through one roof of glass,
       0.72 of it through), the evening at 0.5, the night at 0.15, a little over the planet's
       moonless night (0.12). The first build drew the day at its physical share, 0.75, and the
       rig showed a dusk at noon (`.probe-rig/sweeps/20261220-090530`). Each level's lux stays in
       the file: the health rules are checked against it, and the renderer takes it with eye
       adaptation.
     - **Where it lights:** in the rings themselves, over their floor and between their ends, at the
       hour a person reads aboard, whichever side of the glass you look from (2026-12-23, BUG-726:
       until then only while the camera was inside, so from outside the Sun lit the floors straight
       through the hull). Two key lights are told to every surface, the ship's own and the Sun's or the
       Moon's, and each takes the one of the place it stands in (`renderer/ring_shade.rs`
       `RingLights`; 80-fragment-shared.wgsl `ring_up` and `stand_at`). Its direction
       at the camera is the ring's up there, which the shadow views take from 120 m before the glass inward.
       The near sun view reaches only 60 m toward the light, so the far side never shadows the floor.
       The camera uniform's two `ring_light` rows carry the ring's axis, and each surface has the
       light from its own up (`key_light_dir`), so the far side is lit like the floor underfoot. Inside a ring there is no Moon fill, and the construction
       editor's own sun still wins. Vantage `far-side-up`.
     - **By day the roof can be a sky (2026-12-25).** The ship comes with clear panes, the homes overhead and the stars in
       view, so at noon the brightest ground lies under a dark roof. Settings > Graphics > Light and sky > The ship's roof by
       day offers each row of `roofs` in `data/ship/sunline.ron`: with a pale sky or milk glass the panes are a little milky,
       as good greenhouse glass is, so that light reaches a plant's lower leaves too. A tenth of the day's light (`share`)
       then leaves them in every direction, in the row's colour, and the light straight down has what is left of
       the day's colour, warmer. A surface has it from overhead by how open it stands (`ring_env`), the pane itself shows it
       (`ring_sky`, for a look with `milky` in `looks.ron`), and it hides the stars as a day on Earth does
       (`sky_frame::under_panes`), so by day none are drawn. In the evening and at night the panes are clear. A pale sky costs
       what clear panes do: on an RTX 4070 at 2560 by 1387, everything at its best, noon took 0.1 ms less to 0.6 ms more of 35 to 43
       (the town square, Main Street, a kitchen, the Commons). Tests:
       `sunline_the_panes_are_a_sky_by_day_and_clear_at_night`, `the_roof_is_a_sky_from_under_it`,
       `under_shining_panes_there_are_no_stars`.
     - **Its shadows are as soft as it is wide (2026-12-25).** The lit strip is 300 m to either side of the axis, 2,286 m
       up, so a shadow's edge blurs by 13 cm for each metre between the thing and what its shadow falls on
       (`RingShade::strip_slope`; `shadow_soft` in 00-bindings-vertex.wgsl), in all the views that look down on the deck.
       The looks round a place lie the denser the nearer it, so a cup still stands on its own dark spot. It costs 0.4 to 0.8 ms
       in the same four places. Test:
       `under_the_strip_a_shadow_softens_with_the_height_of_what_casts_it`.
     - **Not yet:** the source drawn (a light strip on the axis, or lamps on the ribs: the discs' and
       hubs' pass, rung 5); the ring's own bounce as its ambient (a lit ring lights itself, the far
       side its sky); the crop light over the gardens brighter than over the paths (master plan
       3.18.1, case A).
   - **3b, the far floor. Built 2026-12-22.** Every cell of the ring but the dozen drawn as
     themselves shows its home and garden from straight above, on the floor it stands on. Texture-space
     far detail is how virtual texturing draws distant ground (Chen, "Adaptive Virtual Texture
     Rendering in Far Cry 4", GDC 2015).
     - **What each cell shows** (`humanity_ship::plot_floor`): a home cell a homestead with one of its
       recipe's gardens (`data/homes/variety/`), dealt by the same rule as the drawn plots; a park or
       commons its own design; the cells of the ways, bare grass. The odd rows are the same designs
       turned half round (mirrored until 2026-12-23), so every home has its street, and each cell is a little lighter,
       darker, warmer or cooler than the next (within 12%).
     - **The pictures** (`humanity_ship::plot_bake`): each garden on its design drawn once, straight
       down, by up to six worker threads (since 2026-12-25; one alone took 29 to 39 s, and until they are
       done the far floor is bare grass) from the same parts a near plot is drawn from (the shell with its
       glass, the ground, the beds, every plant). Three layers of 512 x 512 texels, 7 cm along and 11
       round: colour with the share of sky each spot sees, normal with roughness, and the light of the
       garden's own lamps (3d). The smaller
       copies widen the roughness by what the averaged normals lose (Toksvig), so a thousand far
       glass roofs glint as they should.
     - **How the shader finds them** (`ship_homes`, 90-fragment-main.wgsl): the floor's look is
       `homes_from_above`, pattern `Homes`: grass and soil, and over it the pictures, faded in from
       15 to 45 m from the eye (`drums.ron`'s `far_plots`; 60 to 120 m until 3c stood homes on
       them), since a flat picture underfoot would read as a carpet. The table, one texel a cell, rides the floor material's own albedo slot, which
       the ship look never read, so no storage buffer was needed; the pictures ride group 3 binding
       11. That floor's texture coordinates are its metres whole (`ShellSurface::whole_uv`), where
       every other surface's wrap each 3 km.
     - **The bindings:** 11 and 12 held the atmosphere's two tables, which no shader of that layout
       read; 11 is the pictures' now and 12 is gone, so the megashader uses 14 of its 16 sampled
       textures. When one more is ever needed than there is room for, the next step is texture
       binding arrays (one binding, many textures), not another slot.
     - **Reuse:** the pictures are baked in memory each run and never kept on disk; baked again when a
       file they come from changes, and every ten seconds or so with reuse switched off.
     - **Not yet:** the shared places' halls and yards on the other rows (the first rows' stand as
       themselves); the second ring's homes are dealt too, though nobody lives there yet.
   - **3c, the homes that stand on the far plots. Built 2026-12-22.** Every plot past the dozen drawn
     as themselves stands its own home, with walls, a roof and trees, on 3b's picture of it.
     - **What is drawn** (`humanity_ship::plot_copies`): the house its picture is dealt among its kind's
       (home-grid.md 13.3), from the same walls the home is built from, in the walls, roof and paint its
       picture is dealt (home-grid.md 13.1), bent to the curved floor. Four distances, each in
       `drums.ron`'s `far_plots`: as the near homes are, every bar of their greenhouses drawn, to 120 m
       (`bars_m`); the bars and frames as their share of the glass's colour, to 300 m (`whole_m`); the
       walls without openings too, to 1,500 m (`plain_m`), where a home is a few pixels tall; the
       picture alone past that. Each fades into the next over a tenth of the distance, one coming as the
       other goes. The picture stays under all of them, so the ground, the beds and the paths are the
       same at every distance; the home's own floor plate is left out, or it would lie over them.
     - **The trees** stand to 500 m (`trees_m`), as the near gardens' far trees do: a picture of the
       tree turned to the eye, on the spots its garden plan gives it (`plant_impostors`).
     - **How it is drawn** (`src/engine/plot_copies.rs`, `src/renderer/copies.rs`): the processor walks
       the cells in reach each frame, keeps those in view, and hands over one list of placements, 48
       bytes a home; each piece of a design is one instanced draw of the usual pipelines. The plan
       was a cull on the graphics card and one indirect draw. The cells in reach are few enough that
       choosing them on the processor is cheaper than the passes that would replace it, and it needs no
       second path through the renderer.
     - **The glass is clear** at every distance, near homes' and far (2026-12-22, `is_clear_pane`,
       80-fragment-shared.wgsl). A pane was lit as paint is, so it took 35 to 45% off what was behind it
       and gave nothing back: by day a house of glass was a house of black. Now it stops a tenth, and
       mirrors the open air's light by Fresnel's law, 4% face on and all of it edge on. It takes no
       light otherwise, so it asks for no shadow and for a lamp only where that lamp glints. Two other
       ways were tried for the far homes and dropped: glass drawn solid was a pale slab beside the
       clear, and none at all was the concrete floor under it.
     - **The order they are drawn in** is most of what they cost. What is nearest is drawn first, so
       what it hides is never worked out: the scene's own things, then the copies by distance, then the
       ship's floor and roof, which the homes stand in front of.
     - **Their rooms are lit at night** (`plot_copies::lit`): each corner of a far home's walls carries
       what its own lamps send it past the walls between, worked out once as the pictures are baked.
     - **The streets go on past the drawn ones:** the floor's shader paves the same strips between the
       plots, from where the near streets stop. Since 2026-12-24 a street is laid in bands, sidewalks, planted
       strips, road and grass (`data/ship/streets.ron`, home-grid.md 12.2), the near ones by `paved_ways.rs` and the far
       ones by the shader from the same file. The front walks and the paths of the shared places are laid in the look the
       zone type "street" names (`data/blueprints/zone_types.ron`; BUG-783: until then the near ones were bare steel,
       white at noon).
     - **Neighbours differ** as their pictures do: each plot's own garden and tone. The odd rows' homes stand
       half round to their own street: the same meshes, so the homes take half the memory they did while the odd
       rows' were mirror images (2026-12-23).
     - **Turning them off:** the showcase pin `standing_homes` "0", for measuring them.
     - **Not yet:** they cast no shadow, mirrors and camera screens leave them out, and within 15 m of
       your eye their floor is the plot's lawn: the flat picture under them, drawn that near, is a blur.
     - **Cost** (RTX 4070, 2560 x 1387, one boot of 2026-12-23, on against off, beside other builds):
       1.2 ms down the street, 1.6 on Main Street and 1.6 at the edge of a plot, two thirds of it the
       homes' own faces and the rest their glass. The plan was 0.25. Earlier that day, before the walls
       lost their inward copies, it was 1.4 to 2.7 over eight views, and no one distance took most of
       it: the homes within 120 m about 1.1 ms, those to 300 m 0.7, the plain ones past that 0.9 to 1.7.
       Over the first street 895 homes stand in view. Left to try: one face a pane, and a setting for
       how far they stand.
     - **The whole frame, before and after** (the same boot; before is this build with the homes left
       out and Earth's clouds always worked out): 21.4 to 19.0 ms on Main Street, 25.0 to 18.6 at the
       edge of a plot, 15.4 to 11.5 down the street. The clouds give back more than the homes take
       (below). The same Main Street view read 15.4 to 15.7 ms ten minutes later, every stage quicker
       at once, so only readings of one plan compare.
   - **3d, lights and variety.** Each plot's own tone and the design turned for the odd rows came
     with 3b. **The homes' own lamps, built 2026-12-22:** each garden's picture carries the light of
     the lamps its design places, by the falloff and colours the near homes' lamps are drawn with
     (`data/lighting/light_types.ron`), kept off by walls and dimmed by the glass over them: the pools
     on the grass by the gate, the walk and the seat, and the glow through the four greenhouses' roofs
     (`plot_bake`'s `light`, a third layer: 4.2 MB a garden in all). They burn day and night, as the
     near ones do. Not yet: light spilling through the houses' windows, and street lights, which the
     near streets do not have either.
   - **3e, the glass and the lines:** the near roof's panes reflecting the lit town (28% of it), a
     mirror at night. The ship look's lines fade to their average as they close from about 3 pixels
     apart to 2 (built 2026-12-22, `ship_line` and its twin `ship_looks::line_share`; a pixel is
     measured by `|dx| + |dy|`, not each axis alone): a box filter one pixel wide still let 27 to 40%
     of the grid's contrast through there, and that beat against the pixels as bands (the moiré seen
     in `roof-floor-up`).
   - **3f, the light in the shade, built 2026-12-22.** What the sunline does not reach had one fixed
     amount of light, 0.005, the floor meant for a hull in space, so at noon every house front, garden
     wall and column outside a room of the player's own was near black. Two lights are now worked out
     each frame for the hour (`humanity_ship::ring_shade`): the sunlit ground's from below, and the
     ring's far side's from overhead, seen through both roofs (its share, about a fifth at mid-ring,
     is a fixed sum over the plan's own radius, length and roof glass at load; what the floor
     reflects is the mean of 3b's pictures and its paved streets). A surface gets each by how far it
     faces it and by how much of it it can see (`ring_env`, `ring_visibility`, 80-fragment-shared.wgsl).
     - **What it can see** is one more view in the shadow atlas, looking down from just under the
       roof, 128 m either side of the eye at 25 cm a texel (`shadow_levels.json`'s `wide_tile` and
       `wide_extent_m`; renderer/local_shadows.rs): eight spots on a 4 m disc over the point for the
       overhead, eight 3 m out along the ground for the ground. The same view carries the sunline's
       shadows on past the near view's 16 m. Past it, and on Simplified, one figure (0.7) stands for
       it; a plant takes 0.6, its mesh and its far picture alike.
     - **Rooms:** a room with a lid keeps its own light alone. One with no lid (the gardens of a home
       with `open_roof`) has its lamps' light from its probes and the deck's from this, so its lid
       passes and reflects nothing in the probes (`RoomBox::open`). It is judged room by room: one body
       can hold a roofed hall and an open square, and a slab over half of a room or more closes it: over
       its own floor (`RoomInfo::roofed`), not its box, which in an L-shaped court holds the shops it wraps
       round. A walk over open ground is a stretch of it, not a tube: taken for one, the metre between
       a street and the mall was a dark room, and the mall's front, which faces it, near black.
     - **The ground's own colour** (`humanity_ship::ring_ground`): beside a street the light from below is
       the paving's, over twice the floor's average, and beside a lawn the lawn's. The ground 128 m
       round the eye is laid out in 4 m squares, 64 a side, each with what it sends up over that
       average, and a surface asks four places round the middle of what it faces, as far out as it is
       high. They ride in the shadow table after its views, and only the squares the eye's move
       brings in are worked out anew.
     - **A coat reflects the two lights** (`ring_gloss`, the fitted curve for a rough coat): a tenth to a
       thirtieth of them face on, far more at a grazing angle.
     - **Dark on purpose, not black:** the beams, columns and gutters are dark bronze. They were black
       for four reasons at once: the coat reflected nothing, the paint was darker than any bronze
       (2.4%, now 4.3%), the light from below was a garden's even over paving, and, most of it, they
       were told they see no ground at all. A spot counts as open ground where nothing stands
       over it a little way up from the deck, and at 0.6 m the spots round every column were inside the
       paving, which stood up to 1.06 m over the round deck there then. At 1.5 m (`RING_GROUND_M`,
       2026-12-23) the middle of a column over noon paving went from 0.0010 to 0.0129, and the foot of
       another from 0.0119 to 0.0211: 5 to 9% of the paving beside them, warm on the sides that face it.
     - **Night's light** is a twelfth of the day's.
     - **The roof's shade is counted once.** The sunline's strength already has the roof's ribs and
       glass taken out of it, so both views from above start under the roof: before, the ribs near
       the eye threw black stripes on the ground too, which walked along with it.
     - **No edge stands over the ground** since the floor is flat plates (section 11, F1): the walls that held
       up the streets' and plots' edges, up to 1.06 m over the round deck, are gone.
     - **Measured** (`street-shade-noon`, the light on the screen before the tone curve):
       at noon a garden wall in the shade went from 0.0022 to 0.0249, a
       neighbour's house front from 0.0036 to 0.0259 and a hall's concrete wall from 0.0029 to 0.0336,
       a ninth of the sunlit paving beside it (0.304); in the evening the house front from 0.0025 to
       0.0043; at midnight nothing moved.
     - **Cost** (RTX 4070, 2560 x 1387, one boot of 2026-12-23, on against off, beside other builds):
       2.0 ms down the street, 2.4 at the edge of a plot and 3.2 on Main Street, of which the wide
       view's draws are 0.4 to 0.8. The goal was 1 ms. Settings, Graphics, "Room light shadows" turns
       it down: the whole frame there is 11.5, 18.6 and 19.0 ms on Full, 9.6, 14.7 and 15.5 on
       Simplified, which gives the shade one even amount of light, and 8.5, 13.8 and 13.8 Off. The
       spots looked up are not what costs: four instead of eight, or the same eight with half the
       sums, changed nothing (15.4 to 15.7 ms, all four readings).
     - **Seen red** (2026-12-22): a roofed hall counted as open to the sky ("assertion `left == right`
       failed: hall, square, yard"), and the far side's light dimmed by one roof instead of two
       ("mid-ring 0.32400963, the tracer's 0.24").
     - **Earth's clouds, left out where the ship hides Earth, built 2026-12-23** (`RingSpace::hides`):
       4.5 to 5.8 ms of every frame went on clouds nobody aboard could see. They are left out only while
       the closed hull covers every way to Earth, with three degrees to spare, so they are worked out
       before its edge comes into view: 3.9 km up by the bow they were running 180 m before the first
       of Earth showed. Looked at in nine places: with the rule and without it Earth has its clouds
       from the open bow, outside it, under the ship and in the hangar. The switch `behind_deck` "1"
       always works them out, for measuring.
     - **From outside the front wall** the ring's homes stand in the same two lights (`ring_seen_from`).
     - **The strip has a length (2026-12-24).** The sunline was one point of the axis straight overhead, so a wall
       facing the bow or the stern had none of the ship's day, only the floor's light, green over gardens, and the
       disc's face was the darkest thing in the ship. A strip that shines evenly all round lights such a wall
       from its whole length in front of it: 18 to 32% of the floor's light down on the floor, 95% on the disc's
       face a third of the way out (`ring_along` in 80-fragment-shared.wgsl, in closed form, nothing sampled). How open
       the place is to the sky dims it as it dims the light from overhead; it has no shadows of its own. How
       much goes that way is `along` in data/ship/sunline.ron: 0 aims all of it at the floors, as master plan
       3.22.9 draws it. Which it is, is the operator's to choose by the pictures. Test:
       `a_wall_that_faces_along_the_ship_has_its_share_of_the_strips_light`.
     - **Not yet:** the light through leaves; a room's windows still take the strip as the one point overhead.
   - **3g, the Sun in through the open bow. Not built.** The world ship's front is glass, so by day real
     sunlight falls through it on part of the floor, and the Sun moves that patch along the ring. The deck's
     own light and Earth's are all that is there now. Planned: from a point along the Sun's direction to the
     bow's opening, lit where the way there stays clear of the floor and the disc at the stern, with an edge as
     soft as the Sun is wide (0.00465 of the distance); under the roof, less by its glass and ribs. Things in
     that patch need shadows from the Sun as well as from the deck's light: a second near view, drawn only while
     the Sun comes in. Whether it shines by the ship's night too is the operator's to say.
   - **Acceptance:** `far-side-up` shows every plot round the ring, about 7 x 11 pixels each, a
     green garden with a pale strip of house and greenhouses, thin streets, neighbouring plots
     differing in tone, faint gutter lines; crisp, never black, no moiré, no visible tiling; window
     points at night.
4. **The support structure as members:** ribs, stringers, columns and spokes with real sections,
   sized by the structural solver (ship-geometry.md rung 3).
   - **Built 2026-12-18: the band roof's members.** The ribs, gutters and columns are drawn at their
     real sizes, as box sections in dark bronze steel (`ship_gen::shell`'s MEMBERS,
     `SurfaceShape::Members`). Which parts are drawn as members is `drums.ron`'s `members` list.
     Each run is one surface of the patch tree, and a patch draws its members only once it is fine,
     each side at most `patches.member_side_per_width` (256) times their width; a coarse patch draws
     nothing, and its error is the members' width. So the tree splits toward the eye only where they
     would be about `split_px` pixels wide, never for a patch's size on screen
     (`PatchSurface::splits_by_angle`), and its empty patches do not count against the leaf
     budget, which counts draws (`PatchSurface::draws`); a fine patch draws and competes for the
     budget like any other. What is missing is built before what is only coarse (2026-12-21): a
     member patch has nothing standing in for it until it is built, while a finer patch of the glass
     or the floor only sharpens what is already drawn, so the members are built first; and the empty
     patches over them are never built or waited for. Before that the two were ranked together, half
     of the 3,000 patches built ahead of the last arch were finer glass, and a picture 8 s after a
     turn showed the deep arches ending in mid-air: 841 frames at 4 patches a frame, now 59
     (`drums_the_roof_near_the_eye_is_drawn_within_seconds`). The far glass still sharpens last:
     after a quarter turn on Main Street the far side's vaults show coarse blocks at 8 s, few at
     20 s and none at 40 s (measured 2026-12-22 at 25 to 30 frames a second). Since then each patch
     is measured once and kept (BUG-630), so choosing takes 1.7 ms a frame where it took 8.6 (one
     optimised run off the game, a still camera at the home). The 2 ms a frame allowed for building
     started before the choosing, which used it up, so one patch was built a frame; the clock now
     starts at the first build, and the far side is settled 1 to 2 s after the same turn (measured
     in the game 2026-12-22 at three spots, at 24 to 30 frames a second). A rib draws within about 230 m of the eye, a column within about 1.1 km, a gutter within about 1.5 km. Past that the glass's own lines carry the roof's
     frame: its panes are 2 m between the ribs with no mullions (question 39), a thin seam every 3
     m the other way, and the ribs are centred on its lines every 2 m, so the drawn rib covers the
     painted one. A turned vault (`SurfaceShape::RoundVault`) measures along the axis first, so
     the same look lays its bar lines along, under the turned ribs.
     - **Why dark (2026-12-20):** drawn white, the ribs 2 m apart merged into one bright sheet
       over each 194 m vault and hid the view out (the operator, with a night picture under the
       band roof: "Can we make the railings dark or something? While they're bright they make it
       almost impossible to see outside the roofs."). The frames of glasshouses and glass walls
       are dark wherever people look out through them, so the ribs, gutters, columns and the
       glass's own frame lines are dark bronze (`looks.ron`'s `dark_bronze_steel` and
       `glass_laminated`'s `second`); the 2 m pitch is structural and stays.
     - **Why the patch tree and not instancing:** the tree already chooses what is near the eye,
       culls it and reuses each built patch across a save, and a member patch is one more draw like
       any other; a fine rib patch holds at most about 13,000 vertices.
     - **Why the ribs stand on the glass's outside:** every pressure window seats its pane on the
       pressure side so the air presses it onto its frame (the Cupola, NASA's standard for glass),
       and the big glazed vaults hang their panes under outside steel ribs (Leipzig, master plan
       3.21.3, F34), which also carry the cradles that reach any pane.
     - **Checked by:** `ship_shell_roof_ribs_arch_over_each_vault_on_its_glass` (every rib point
       between 6 and 66 cm off the glass on its axis side, from the gutter to the crown, centred on
       the glass's lines), `ship_shell_roof_gutters_stand_on_columns_over_the_cross_paths` and
       `ship_shell_members_draw_near_the_eye_inside_the_budget` (the floor's tree fills its budget
       without members, and the members' empty patches take none of it; under 400 patches of members
       drawn). The rig vantages `roof-floor-up` and
       `roof-above-night` show them. Turned round the ring:
       `ship_shell_turned_vaults_arch_along_the_axis_between_their_valleys`,
       `ship_shell_turned_ribs_run_along_the_axis_on_their_glass`,
       `ship_shell_turned_gutters_ring_the_ship_over_every_third_street` and the generator's
       `ship_gen_the_steel_ships_vaults_run_round_the_ring` (the same roles both ways, the ribs'
       metres within 0.1%, the roof the deep arches carry within 0.1%), and the plots'
       `the_roofs_columns_stand_clear_of_every_drawn_homesteads_berth` (seen red with the columns
       every 21 m: four berths under a column).
   - **Still to build:** the solver that sizes the sections from the loads (the roof's numbers are
     the master plan's figures today); the hoop ribs and stringers inside the hull, the spokes and
     the bearing (the spokes are bars round the axis, so listing "spokes" in `members` draws them,
     not yet checked by eye); the mullions as geometry for the last metres under the eye.
   - **Built 2026-12-21 (question 40, master plan 1.21):** the vaults turned to run round the ring
     by default, 222 m along the axis over every third street (not question 29's 48 m over each row
     pair: 1.21 kept the 225 m span the ribs were sized for), the direction a field of the order's
     roof (`runs`), both ways drawn from the same members; the Maps page's lineup changes it with
     two buttons. The glass coated and laminated to four surfaces, drawn passing light by the angle
     it is seen at.
   - **Built 2026-12-22 (question 40, master plan 1.21): the glass front wall and its promenade.**
     An order's `front: Glazed` makes the first ring's fore edge wall glass from the grass to the
     wall's top, steel below. The Maps page's lineup changes it with two buttons.
     - **Bowed out, not flat:** a flat glass wall 30 m tall would need girders metres deep against
       the air. Bowed 4.5 m (`gen_rules.ron`'s `front_bow_of_height`, 0.15, the research's 10 m
       over 66 m), its upright round bars, one every 2 m, are pulled evenly along their length as
       the roof's ribs are. `sizing::front_wall` makes each as thick as that pull needs: 15 cm.
     - **What stands with it:** a beam round its top, which the end vault springs from, on a row of
       columns where the roof's columns stand round; and the end street paved from the glass to
       the first homes' plots (the part `promenade`). The ring starts 4.71 m farther aft, so
       the ship still starts at 0.
     - **Its weight:** 0.34 Mt of glass and bars in place of 2.4 Mt of steel (derived), counted
       with the roof. Not counted in the spin, where it is under 0.1%.
     - **Not yet:** walking to it (the bow is 1.3 km from the homes that are drawn, and the floor
       is walked only near them), the panes darkening when the bow faces the star (1.19), seats and
       rails, and the light it lets in.
     - **Checked by:** `ship_gen_the_first_rings_front_wall_is_glass_over_a_promenade` and
       `ship_shell_front_bars_follow_their_glass`.
   - **Long thin surfaces split along their length (2026-12-22).** A patch used to split both ways at
     every level, so an edge wall 30 m tall and 14 km round was cut into slivers, and the front's
     bars, 4.5 m deep, would have stood 512 patches deep. While a surface's patches are four times
     longer than wide or more, a split now makes four along the longer way
     (`ShellSurface::strips`); after that, quarters as before
     (`ship_shell_long_thin_surfaces_split_along_their_length`).
   - **Still to build:** the observatory dome on the bow mast's tip (1.21, decided, with the mast).
5. **Hubs, the locomotive, hangars, reactors, radiators and the stern;** cars that couple and
   uncouple (3.17.5).
   - **Built 2026-12-19:** the hangars under the homes (section 3) and the discs as dry plates.
     **2026-12-20:** one disc a train, at the stern (`tail: Disc`, the paragraph in section 3).
   - **Built 2026-12-24: what stands on the disc's back** (section 3): the hub, the docks, the drive, the
     tanks and the rest, a list in data.
   - **Still to build:** what is inside the disc (the jump core, its three reactors), and its frame sized
     from what it carries, in place of 1.16's kept 1.5 t/m2.

## 10. Risks

- **Two sources of truth: ended 2026-12-18.** The hand-made seed ship is deleted, and the world's
  places are made from the generator's plan (rung 2).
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

## 11. Living at any plot of either ring (planned 2026-12-23)

The operator, 2026-12-23: "Let's make every plot assignable." So a player can live on any of the ship's
33,154 homes, walk out of the door, and walk on round the ring. When this was written twelve homes could be
lived in, all in column 0. Homesteads leads the plots (who gets which, the claim, the saved home, the floor map that picks
one); this section is the ring under them. It was written after reading the code that moves, draws, serves and
saves; what it says stands there today was read at `2d3fd3fe42`, not measured.

### 11.1 The idea: ship metres are the floor laid flat, and only the picture is curved

Three ways were weighed:

- **Gravity toward the hull, everything in the ring's real metres.** The planets do this. Aboard, every wall,
  room, stair, lift, door and build check is a box square to the axes with y up, so each would have to learn to
  stand turned. Most of the game.
- **A frame for each column, the player moved from one to the next as they walk.** Everything that holds a
  place between frames (the camera, people, animals, vehicles, death packs, the walk's floor, other players'
  last places, the server's speed check) would have to be turned at each step across, on both sides of the wire.
- **The floor laid flat (chosen).** x runs along the ship as now, z is metres round the floor, y is metres over
  it. Every plot of both rings lies level on one plane, square to the axes. Walking, walls, lifts, building,
  the server and the saves go on in the flat numbers they use now, and column 0's do not change. The curve is
  put in where a thing is drawn, and taken out where the screen points at one.

It fits because a home is a flat, rigid thing. **The floor becomes a ring of flat plates**, one under each cell
and one under each cross path (315 round on the steel ship), each turned a little from the next: 1.38 degrees
between two homes, 0.79 between a home and a cross path. Within a plate, flat and curved are the same
thing, to the last digit. Between plates there is one turn and one step, both exact.

- **Nothing floats and nothing steps.** A plate meets its neighbours along their shared edge. Before,
  column 0 was level at Main Street, so its far edge stood 76 cm above the lowest grass, and the second cell of a
  shared place would have stood 2.08 m above its first. Laid flat, every cell round the ring is at one level.
- **Where the plates lie:** their edges on the round floor, a cell's middle 16.5 cm nearer the axis. The homes' own
  floors, y 0, are 6 cm over the grass and 1 cm over the ring's paving, so the paving never shows through a street's.
- **True down** leans at most 0.69 degrees from a home's own walls, at the plot's edge. The game leaves
  that out. At a joint the picture turns with the floor over half a second (`Camera::tilt`), so nobody sees a jump.
  The build editor's picture is drawn from the plate it looks at, wherever your body stands.
- **What it costs:** walls that stand at a joint lean toward each other, 7 cm at 3 m up; 18 m down, two
  neighbours' pods stand 43 cm further apart than the flat numbers say.

### 11.2 What stands in the way today, and the answer to each

| What | When this was written | Answer | Rung |
|---|---|---|---|
| **Gravity, and walking away from column 0** | Down is -y everywhere aboard. Past the last street a walker keeps the floor they had (`footing.rs` finds none), on an unseen level, while the drawn deck rises past eye height about 106 m from the lowest point | Down stays -y in the flat numbers. The ways run the whole way round, and what is drawn is turned plate by plate | F1, F2 |
| **Drawing** | One turn and one offset for everything aboard (`state::HomeFrame`), which most drawing already goes through. About ten places use the offset alone (sight lines, screens' aim, the room light's boxes, the editor's handles) | `HomeFrame` looks the plate up by z. The places that use the offset alone are put right one by one | F2, F7 |
| **Only twelve homes exist** | Every home is a row in a list, made at each load. The list is walked every frame in several places and compared pair by pair at the start: at 33,154 homes about 5 billion pairs | A home is a cell, worked out from the grid when asked for. The homes near you stand as themselves; the rest stay the standing homes and pictures they are now | F3 |
| **The odd rows' design** | Their street is on their other side. Far off they were drawn as mirror images; nobody could live in one | A half turn, not a mirror image: the same home facing its own street, so no word or model comes out backwards. What is written down is never turned, so a home that moves across the street is the same file: the design is turned as it goes on the plot and turned back as it is read out | F5 |
| **Building and saving on a turned floor** | Built pieces are kept in the plot's own metres, but the server checks them on the ship's 1 m grid. Vehicles, built pieces and a death pack are saved in ship metres | A plot is never turned in the flat numbers, except by the half turn. The check moves to the plot's own metres. Cross paths count as whole metres (8, drawn at 7.99) | F4, F5 |
| **The second ring** | Its homes are dealt and drawn, and it is not seen to turn. A plot, a street number and an address name no ring | The same flat plane, further along x. A place names its ring. Its plates take the turn between the rings, so it is seen to turn against yours once in 48 seconds | F6 |
| **f64 positions all the way** | Ship metres are f32 from p1's corner. Half way round the ring that is steps of 0.5 mm, coarser than the 0.1 mm gap the walk keeps from walls | The flat numbers are f64 on the wire and in the ring's own sums. Each game counts from the block its own home is in, and is moved to the block the person walks in | F4, F8 |
| **Travel between a far home and the town square** | On foot half way round is 85 minutes. Nothing carries anyone round yet | The floor map (every minute), Respawn, and the trams (home-grid.md 12.6), all Homesteads'. This section gives them the way from any cell to any other | F2 |
| **Addresses** | Street numbers come from the row pair alone, so they repeat in every column | Homesteads' words: ring, street, and the house number round it | F4 |
| **The server's lists** | At 33,154 homes, each move would look at every home's build frame, and joining could try every taken plot in turn | The cell a person is in is worked out from x and z, and so are the ones near them | F3, F4 |

**What will still not be true to life** after the last rung, said so nobody has to find it: down leaning the last
0.69 degrees at a plot's edge.

### 11.3 The rungs

Each leaves the game working, and one home works before the next twelve. **M** is mine, **H** is Homesteads'
(agreed with them 2026-12-23: section 10 of ship-homes-and-logistics.md points here for the floor). F1 to F4 come first,
because people are about to be invited. F5 went ahead of F3 on the orchestrator's word, since it doubles the homes.
F9 comes last.

- **F1, the floor in plates (M).** `humanity_ship::floor`: the plates of a ring from its grid, and the exact way
  from flat to ring metres and back, both rings, f64. The generator draws the ground as plates, and the far
  pictures, the standing homes, the lamp posts and the fences stand on them. The ship hangs in the world by p1's own
  plate, which is level (`ring_plots::floor_of`, `zone_view.rs` `World::at`). *Proof:* every cell's four corners meet its neighbours' within a millimetre or two; the pictures of a
  street before and after.
- **F2, walking right round (M).** The streets and cross paths run the whole ring. Everything drawn aboard is turned
  by its plate, the view eases over each joint, and the line you aim along bends with the floor. *Proof:* a
  scripted walk round a whole street back to its own door, in one booted game, the floor under the feet at every
  step, and pictures at a joint. Two people who look at each other across a joint, and what they hold, are drawn
  where they stand: other players go through the plates as everything else does.
- **F3, the homes near you as themselves (M, with H).** As many as today, chosen by where you are and not from a
  list, swapped as you walk without a hitch. The ship's check code covers the recipe, not a list of homes.
  *Proof:* the per-frame cost at column 0 and at column 126 the same.
  **The first half written 2026-12-23, seen in no game yet: the homes that stand follow you.** The nearest dozen to
  where you are stand whole (`data/ship/homes.ron`, `stand`), whichever street you are in. Once you have gone 12 m and others
  are nearer, a thread makes the next dozen ready, and one frame puts them in place: their walls, roofs, lamps
  and gardens, and what hides behind their walls (`src/engine/surroundings.rs`). Your own home is not drawn again for it.
  So that nobody sees a home change as it comes near, a plot is one of fourteen model homes (home-grid.md 13.1),
  the same far off, close by and as itself.
  **The second half, planned 2026-12-23, not built, and perhaps not needed: a list that moves with you.** It was planned
  because everything that asked the ship something went through the whole list. Since F4's work that same evening almost nothing
  does, so the whole ring may fit as one list; the game's own measurements decide. If they say no, the list holds only the
  columns near you:
  - `ring_plots::of_plan` makes the places of any columns it is asked for (F2). Your ship holds the columns you are
    in and next to, and your home's own, wherever that is. About 70 homes a column, with their streets.
  - Coming within half a cell of a column it does not hold, the game makes the next ship on another thread and
    swaps it in between two frames. Nothing that stands moves, because every place keeps its flat metres. How long the making
    takes is to be measured first. If it is under 2 ms it needs no thread.
  - The check code two games compare is the ship's as made for the two columns beside Main Street, always. It covers
    the grid, the rules and the shared places, and says nothing of where anybody stands.
  - The server holds no list. A cell answers for itself: whose it is, its box, its street and its door
    (`PlotKey` and the grid), for the claim, the speed check, what is near and the build frames.
  - Everything that walks the list each frame then walks about 210 homes instead of 33,154, and what it does with
    each is what it does today.
- **F4, a home at any cell of an even row (H the claim and the save, M the place).** One key for a home: ring, row,
  column. The game counts from the home's own block. *Proof:* one save lived in at column 0, then at column 126,
  with nothing in the home moved.
  **The place written 2026-12-23, seen in no game yet: any number of columns, one number in `data/ship/homes.ron`
  (`columns`).** Homes are given out from the town square outward. 48 columns are open since 2026-12-25 (two until then): 3,003 homes on
  the first ring. All 252 make 16,571 homes and shared cells and 9,046 rooms, nearly all of them stretches of street.
  - *What stood in the way was looking things up:* each room, door and home was looked for in the whole list, so the work grew with
    the square of the homes. `crates/humanity-ship/src/zone_finder.rs` notes once where every room is, by its name and by
    64 m squares of floor. The game keeps that until the ship changes (`BuildArea::ship_zones`).
  - *Working out the whole ship once* (every step the start, the maps and the server need, measured on GitHub's computers
    with optimised code; the game does not need them all at the start):

    | Columns | Homes | Before | After |
    |---|---|---|---|
    | 2 | 118 | 0.39 s | 0.37 s |
    | 12 | 792 | 0.48 s | 0.38 s |
    | 48 | 3,157 | 1.6 s | 0.67 s |
    | 126 | 8,272 | 7.2 s | 1.3 s |
    | 252 | 16,571 | 25.9 s | 2.4 s |

  - *Every frame* asks only what is near: the room you stand in, the floors creatures walk on, whose air you breathe, the lifts and
    ladders. The room light is given the rooms within 200 m of the eye (`src/engine/room_gi.rs`, `ShipRooms`).
  - *Directions* cross an open floor straight, without a stored line between every two doors on it
    (`route.rs`): a street has 500 doors with every column open.
  - *The server* looks for the room a player stands in and the places whose built pieces they see only near them, on every step
    they take (`ship_world.rs` `RoomFinder`, `build_frames.rs` `around`). The welcome of someone who joins names every shared
    place, and of the streets only those in view: all of them would be about 2 MB for each person. A street has one bench and
    one locker in all, not a pair at every home.
  - *What a column costs the server* (GitHub's computers, 2026-12-24; one person's step is what it works out when they move,
    several times a second for each person who walks; a welcome is what it sends to one who joins):

    | Columns | Memory held | Work to start | One person's step, before and after | A welcome, before and after |
    |---|---|---|---|---|
    | 2 | 45 MB | 0.13 s | 0.023 and 0.028 ms | 90 and 66 KB |
    | 12 | 56 MB | 0.15 s | 0.11 and 0.090 ms | 297 and 82 KB |
    | 48 | 74 MB | 0.23 s | 0.32 and 0.11 ms | 1,021 and 82 KB |
    | 126 | 97 MB | 0.40 s | 0.76 and 0.11 ms | 2.6 MB and 82 KB |
    | 252 | 103 MB | 0.67 s | 1.7 and 0.11 ms | 5.2 MB and 82 KB |

    So past a dozen columns more homes cost the server next to nothing.
  - *Homes coming into view* are not spoken of unless somebody has built in them: the server names only places with news, and no
    word means nothing was ever built there. Until then each was a message of its own: with twelve columns open a walk of a few
    hundred metres brought more than a hundred plots into view and took as many out, and the server's send queue holds 256
    messages for everybody together, so lists were lost and had to be asked for again. The list of all of them also went to
    every player every five seconds, about 3 KB (derived), or 1.6 GB a month for one person who never leaves.
  - *The other cross paths* are places too, as Main Street is, each named "Avenue" and its number outward from Main
    Street, the two sides taking turns: 1 is the first past it, 2 the first before it. A street stops at each and goes on past it, so without them no walk was found to a home past the first four
    columns. The crew are not told of them: every street meets every other on every avenue. Directions go on
    across the joint at the ring's far side, between columns 125 and 126, where the flat numbers start again.
  - *The Dev mode's Plots list* shows the twelve plots nearest yours, and any other by its name.
  - *The website's map* holds the two columns beside Main Street however many are open, and says so, because everyone who opens it
    downloads the file (`ring_plots::web_ship`).
  - **A park and a commons in every open column (written 2026-12-24, seen in no game yet).** Until now only the ones across Main Street
    could be walked into; anywhere else a person was stopped at the edge, about 640 of them with every column open. Each in
    an open column is a plot now, named by its kind and its cell (`park-r0-24-1`), and called by the address a home there would
    have: "Park, 3 Street 13". Which way it is open is one function's to say (`ring_plots::shared_cell_faces`): in the column
    before a cross path its front is on that path, a verge away. Anywhere else a home stands past its front, so that side takes the low
    wall and the side along its street is open instead, the same design with the two swapped
    (`HomeDesign::by_its_street`), turned half round in an odd row as a home is. So nothing opens straight onto a cross path
    from the column after it, where there is no verge to cross. The turn is the plot's own (`Plot::turned`), no longer read
    off its row, and the far floor's table says it a cell at a time. The few nearest stand whole (homes.ron `stand`, `shared`),
    and the rest are pictures and copies, as homes are.
- **F5, the odd rows (M).** `HomeDesign::half_turned` and the same for a household's rows, its garden and its built
  pieces; the pictures and standing homes follow. *Proof:* turned twice is the same file, and the turned home's
  shell is the home's shell, turned.
  **Written 2026-12-23, seen in no game yet.** `crates/humanity-ship/src/half_turn.rs` holds the turn and
  the two ways across it (`Plot::home_to_ship`, `Plot::ship_to_home`). An open column gives both rows of every street.
  A street has a verge along each side now, near and far. Each home's kerb is short of its plot's middle, so two
  homes that face each other never park abreast. *Left:* the wide roof's columns in the valley streets clear the even
  row's berths and gates alone, because the roof's width is still being decided.
- **F6, the second ring (M).** Its plates, its homes, its turning in the picture, and the way across at the hub
  (home-grid.md 12.7). *Proof:* a home lived in there, and the first ring seen turning past from its open end.
- **F7, room light, sight lines and screens on the plates next to yours (M).** They go wrong by up to 1.4
  degrees across a joint until then, which shows only when you look into a neighbour's rooms.
- **F8, small numbers all the way round (M).** The count moves with you from block to block, so the far side is as
  fine as home. The flat numbers also start again half way round, between columns 125 and 126. Walking over that line, being drawn
  there, directions, the room light, a friend a step past it, and who and what the server says is near are right already
  (`humanity_core::round_the_ring`), and so is a blow at somebody over it, with the walls on both sides asked about.
- **F9, the spin, felt and seen (M; asked for 2026-12-23).** Today aboard has one weight, 9.81 straight down
  (`gravity_m_s2`), and nothing turns the ring against the stars. The flat numbers know the axis, and which way and how fast the
  ring turns is `Floor::spin_rad_s` (over 0 is towards growing z, the way columns are counted; the second ring turns the
  other way), one number for a fountain, a dropped thing and the stars. So:
  - *Weight* is the spin squared times the distance from the axis: 9.79 m/s2 on the floor at a turn in 96 s, 1.3% less
    at the roof, 30 m up.
  - *Thrown and falling things first* get the push to the side: let go 20 m up, a thing lands 1.8 m to one side
    after 2.0 seconds.
  - *Walking* gets it in the realistic mode alone: 1.9% of your weight at a walk, 6.7% at a 5 m/s run.
  - *The stars* pass once in 96 s. They stand still with Reduce motion on, and a switch of its own does the same.
  *Proof:* a drop from 20 m lands where the sum in the stars' own frame, a straight line, says it does, to a centimetre.

**Budget.** The look-up of a plate is a division and two comparisons, for a few thousand things drawn a frame:
under 0.05 ms of processor time, nothing on the graphics card, nothing sent. F3 keeps the homes near you at
today's number, so the frame's cost does not grow with the number of homes.

**Nothing here needs the operator to choose.**

## 12. A test fleet: ship after ship until 8 billion people have a place (planned 2026-12-25, new rules 2026-12-26)

The operator, 2026-12-25: "Now imagine chilling in your own ship looking out into a sea of 160,000 ships. All real
places able to be visited with people living on them." Then: "We can start with fake ships for testing purposes. Like
of procedural ship gen and all that." And on 2026-12-26: "What if we just do a dynamic number of ships with the goal
being roughly 8 billion total crew. Just go down the list. Ship 1 is what we've been working on. 2 is random with
random crew size. 3, etc. Just keep going so by the time we get to the end the seed should just generate another
typical ship of random variables." And: "Okay, so the variety of colony ships allowed is the ring ships and disc ships
for the nestable ring ships."

Later every light is somebody's server with a ship of its own. Until then the generator fills the sky, for our own
tests: a switch on the Dev page (off, the first 10, the first 1,000, all), off as shipped, and the view says that the
ships are made up.

### 12.1 The list

- **Ship 1 is ours.** Ship n is made from the number n and nothing else, so any ship can be made without the ones
  before it. The list ends when the people on all of them come to the goal, 8 billion, which is a number in
  `data/ship/test_fleet.ron` as every share below is.
- **It comes to 120,356 ships** with the shares as shipped, 66,500 people a ship on average. (The test
  `the_list_ends_at_eight_billion_people_and_never_drifts` prints what the file gives now.)
- **Ring ships:** pairs of rings in the four sizes that stand one inside another with the same room between any two:
  16, 32, 48 and 64 blocks round (1.2, 2.4, 3.5 and 4.7 km across). One pair alone, or several nested, 15 mixes; each a
  third, two thirds or the whole of its full length. The full nest holds 62,326 homes, 235,000 people.
- **Disc ships:** one ship in ten is a disc alone, of one of the four sizes, with a small crew. Seven in ten ring ships
  have a disc docked, and three in four of all discs carry a sail.
- **Steel.** The material is a field of the record and a row in the file, so another joins without new code.
- **The last ship is as any other.** Every thousand in a row has the same people a ship within 15%, and a ship says
  nothing of the next one: 2.15% of neighbours are of one kind, 2.17% by chance.
- **The generator builds each of them.** It has no word for a nest yet, so every pair is an order of its own and their
  outsides are laid about one middle. A test asks for every order the file can make: none may be refused.

### 12.2 Where so many ships can be: not in a ball

A ball round our ship does not hold. A ship one kilometre higher falls behind by 9.4 km a day, so the edge of a ball
10,000 km in radius would be 94,000 km away after the first day.

What holds is a cloud in which **every ship's orbit takes exactly as long as ours, one day.** Each flies a slightly
long and slightly tilted orbit, with the two leanings turned the same way. Satellites that share one place over the
Equator are kept apart by this rule (D'Amico and Montenbruck, "Proximity Operations of Formation-Flying Spacecraft
Using an Eccentricity/Inclination Vector Separation", Journal of Guidance, Control, and Dynamics 29(3), 2006). Seen
along our path the whole fleet then turns like a wheel, once a day, and each ship slides forward and back along the
path by up to twice its distance from the middle.

- **How large it is** is one number in the file: 32,000 km ahead and behind. All ships fill it, however many there are:
  most in the middle, as many as the square of 1 less the square of how far out they are. In the middle 120,356 ships have
  about 300 km each. The cloud was as full at its edge as in the middle until its first look (2026-12-26): from the
  Earth it was an oval cut out of the sky. The numbers are chosen so that as much light falls on our ship as before.
- **A place** is three numbers: two for where on the wheel, one for how far ahead. Places are thrown at random, as
  stars look, on shells counted outward from the middle, which is ours. The first ten are the ten nearest. (A grid was
  tried on paper first, and one laid out like a sunflower's seeds: seen from their own middle both show rows.)
- **Nobody meets anybody, by one rule.** Two ships `d` apart on the wheel and `s` apart along the path come as close
  as the root of `d` squared plus (`s` less twice `d`, if that is more than nothing) squared, once a day. A place where
  that is under 140 km to any earlier one is thrown again. By true orbits (Kepler's equation solved, not the
  straight-line rule the wheel comes from) a test holds every pair of the list to 100 km over a whole day.
- **How it looks:** a long, flat, tilted lens that thins out toward its edge, 12,500 km to each side and 32,000 ahead
  and behind; half the ships are within 9,800 km. From inside it is a band across the sky, most ships ahead or astern, as the Milky Way is.
- **All of them are nearer to us than the Earth is**, and none comes closer to it than 29,000 km from its middle.
- **Fuel is left out** (operator, 2026-12-26: "We don't care about fuel usage yet."): holding the lens asks the outermost
  ships for about 125 m/s a year; our own ship's drives give 27.

### 12.3 What a ship is: one record of 32 bytes

`ShipRecord` (`crates/humanity-ship/src/fleet/`): its number (8 bytes; a server's ship puts the start of its id there),
its place (12: three whole numbers of centimetres), then a byte each for which of the four pairs it has, how long they
are, its disc's size, its material, its parts (spine, mast, sail), which way it faces, its clock, its paint, its sail
and its state, and two for its path.

- **Homes and people follow from the rings;** nothing is drawn as a crew. So the record of a ship that is somebody's
  says the truth about it as well.
- **A real ship takes a made-up one's place** by writing its record there. Nothing that draws, names or lights a ship
  asks which of the two it is; the `state` says so for the label. Ship 1's state is "ours": the world draws that one.
- **The path** says where its place comes from. 0 is the cloud. The other numbers are for rows of a file still to come,
  each a list of points with a time: a lane between two ships (12.8), or a formation. The operator, 2026-12-26: "we
  could have the fleet of flowers spell out HumanityOS in the sky while standing on Earth." By the orchestrator's sum
  that takes 133 ships as dots, 30 degrees wide from the ground. Neither is built; the field is there so that neither
  needs a new record.

### 12.4 Positions from the clock

In f64 on the processor, relative to our orbit's own turning frame, where ships move slowly (up to 1.3 km/s, and
at most 16 m/s against each other for each 100 km between them). Each frame works out one ship in 128 anew and writes its place relative to
the camera and how fast that changes; the graphics card adds the few seconds since, bent by the planet's pull and the
frame's own turn. The error of that is held under 5 m at any speed of the clock (a faster one works out more ships a
frame). Places are
kept relative to the camera, so rounding in f32 stays a ten-millionth of the distance: never a pixel.
Keeping places for 128 frames is a reuse: with "turn off all reuse" every ship is worked out every frame.

### 12.5 Three levels, chosen on the graphics card

A compute pass looks at every record once a frame, drops what is out of view and writes three short lists (points,
shapes, small craft), which are drawn with one indirect draw each. No ship costs the processor a draw but the six
nearest. The code: `assets/shaders/far_ships.wgsl`, `src/renderer/far_ships.rs`, `src/engine/far_ships.rs`; the plan's
mesh: `crates/humanity-ship/src/ship_gen/outside.rs`. (Checked against the code 2026-12-26.)

| Level | When | What is drawn |
|---|---|---|
| Point | under 3 pixels, fading out until 5 | a spot of 4 x 4 pixels whose shares always add up to one (cubic B-spline), so it neither twinkles nor steps as the view moves |
| Shape | from 3 pixels, fading in until 5; its leaves until 24 | one quad a ship, the same for all, on which each pixel looks along its line of sight for the ship's rings within rings, the ground inside, spine, disc, mast and sail, built from the record. That is a few square roots a pair, since all are round about one axis (ray-cast quads: Sigg and others, "GPU-Based Ray-Casting of Quadratic Surfaces", 2006). Triangles of a ship four pixels wide would flicker; this does not |
| The real plan | from 60 pixels, sail and all, when it is ready, the 6 most in view | the generator's own plans of the ship's own orders from outside, one mesh a ship, made on a background thread |

- **No step between levels, by one rule:** a point holds exactly the light its shape would send: each part's lit
  face, worked out in closed form from the sun, the view and the ship's axis, times its paint; for rings within rings
  the open end is added up from the innermost ring outward. A test adds up the shape's light, line of sight by line of
  sight, and compares. On paper, over all kinds with every disc and sail: 2% off on the whole.
- **The plan comes in under the shape,** in the same colors and turning the same way; then the shape goes. No plan has
  leaves: those are drawn by themselves (12.6). A test lays
  the plan's faces beside the shape and compares what they cover. 27 of 100 ships have no disc and are open right
  through, so the shape has their spokes, too: 112 bars of 4 m and 37 lifts of 6 m on the largest ring, far too
  thin to draw, so they are a veil that covers as much as they do.
- **An eye gets used to a ship it can see.** A sail in the star is a hundred times brighter than white paper by a street
  lamp, so in the first look (2026-12-26) every near ship was a white patch with stepped edges. From 8 to 40 pixels wide a
  ship is drawn darker, all its parts by as much, until its brightest part is a little over white paper at noon; a point
  keeps all its light and dazzles (`rests_on` in the shader). A ship wide enough for a shape also counts for the eye's meter,
  as the Earth does (`over_the_sky` in `renderer/far_ships.rs`): once a six-hundredth of the view is ships the eye goes by
  them, and they keep the colors of day.
- **What makes near ships beautiful is not built here.** Their sails, colors and lamps take what the flower's own rung
  brings (docs/design/mothership-master-plan.md 1.33).
- **Small craft** (`craft` in the file) fly round every ship over 8 pixels wide, twelve each, a spot of light each: half
  of them to another ship, pushing half the way and braking the other half, half out to wait a little way off and back.
  They are worked out from the clock alone, so nothing is kept or sent.
- **Light in real units.** Half of the ships are brighter than magnitude -6.4, which is brighter than Venus ever is; one
  in ten is brighter than -9.1. In the Earth's shadow a ship goes dark, and the shadow's edge is soft. Its own lamps
  shine when it is night aboard: each ship has its own clock.
- **Their light falls on our own ship,** from the same records by the same sums as the picture
  (`src/renderer/far_ships_sums.rs`): the processor adds up one slice of the ships a frame into nine sums a color,
  which give the light on a surface facing any way to within about 3%, and the scene's shader (`fleet_light` in `assets/shaders/pbr/80-fragment-shared.wgsl`) puts it on
  the hull, and on the floors and gardens of a ring as much of it as the open bow lets in, half at the first street and
  6% two ring radii behind it. That was some 60 lux on the first streets, by night as
  well, and 1 in the morning looked like day (the first look, 2026-12-26). **So the panes darken at night,** as a welder's glass
  does (decided for the star in master plan 1.19): they let in no more light than the ship has of its own at that hour, a
  quarter lux at night (a full Moon's), 10 in the evening, all of it by day (`panes` in `data/ship/sunline.ron`,
  `Sunline::panes_at`). From inside the ships themselves are seen as much darker. Left out: shadows in it.
- **The ships' light does not fall on the Earth's ground, on purpose** (decided 2026-12-26). By estimate it would be 28 lux at
  night, a hundred full Moons and more, and dark nights on the Earth matter more than that being right.
- **How much it is:** 625 lux from all ways together, 552 of it from 65,900 sails, so 115 to 195 lux on a surface, by the way it
  faces: a well lit hallway. (The test `the_light_on_our_ship_is_what_all_the_ships_send` prints it.)
  Since 26 December it is counted from the leaves themselves. What would
  make it less is fewer sails or a film that scatters less (`sail.share` and `film` in the file).
- **Behind a planet** a ship is hidden by the planet's depth, and it is drawn before the scene, so our own hull and
  roof cover it.

**How many show a shape,** worked out at 2560 across and 80 degrees wide, all round us, ships over so many pixels:

| Pixels | 1 | 3 | 5 | 8 | 20 | 40 | 60 | 100 |
|---|---|---|---|---|---|---|---|---|
| Hulls alone | 37,100 | 2,200 | 490 | 120 | 10 | 1 | 1 | 0 |
| With their sails | 73,200 | 25,000 | 9,600 | 2,600 | 180 | 20 | 3 | 0 |

Looking ahead along the path 32,500 are in view at once, to the side 5,800.

### 12.6 The leaves

Three in four of all discs have their flower out: 65,900 ships, and nine tenths of the light in the sky. Until the first
look (2026-12-26) it was one flat round of film behind the stern. Now it is the flower our own ship has, from the same data
(`data/ship/flower.ron`, Ship design's): three crowns of thirteen leaves on the still ring before the disc, as they stand
every day, cupped round the rings, 31 km across on a ship as large as ours and in the measure of its rings on any other.
`src/renderer/far_cup.rs` makes all of the following from the leaves, whatever shape the file gives them, each time the fleet
is made:

- **The leaves themselves,** from 16 pixels wide, all of them from 24: one mesh of 5,600 triangles for every ship, drawn
  with one indirect draw for the leaves on the far side of their ships and one for those on this side, the ship between
  them. Each corner knows how much of the star's light the leaves before it leave it, 0.3 for each. So there is light and
  shade from leaf to leaf, and along a leaf by how it bends.
- **Pictures** for ships of 3 to 24 pixels. A flower looks the same from every side round its ship, so 24 pictures from
  straight ahead to straight behind are all there is, 32 points wide, each twice: the near side's leaves and the far
  side's. 0.2 MB in all.
- **Sums** for a spot: how much light the leaves send each of the 24 ways, and, for each length of ship, how much of its side
  and of its end shows between them and how much of the far leaves it hides.
- **The light they throw on the rings inside them.** The disc and the leaves keep the star itself off the rings, which
  shine by their leaves' light instead, in its color.
- **Colors:** `sail.colors` in `data/ship/test_fleet.ron`, a row of three for each kind of flower, one for each crown. The
  first row is ours.

**Planned first, and not built:** the flower as octahedral impostors, 64 pictures of 128 points from all round, 4 MB for one
position of the leaves. Only about 250 flowers are ever wider than 16 pixels, so drawing their real leaves costs less than a
large set of pictures does and is right from every side. For the rings such a set would still buy the look of streets,
roofs and hull plates, on the ten or so hulls between 20 and 60 pixels: 45 MB, not planned now.

### 12.7 Budgets, before it is built

| With the whole list | Budget |
|---|---|
| Graphics card, all of it | 0.6 ms a frame: 0.15 the compute pass, 0.25 points, 0.2 shapes |
| Processor | 0.4 ms a frame on one core, no draw per ship |
| Switching on | under 1 s, on a background thread |
| Video memory | 16 MB. As built 10 MB: 40 bytes a ship, 20 a point, 8 a shape, 2 MB for craft; and up to 8 MB for each of the six plans |
| Memory | 25 MB |
| Network | nothing. A real fleet: 32 bytes a ship, 4 MB once, then what changes |
| A near ship's real plan | under 120,000 triangles and 8 MB for the largest nest |

Measured with none, 10, 1,000 and all, processor and graphics card apart, with the switch on the Dev page.

### 12.8 One module for ships and for craft on lanes

The craft of rung 3 of docs/design/mothership-master-plan.md (1.33, `craft.ron` and `lanes.ron`, not written yet) need the
same as a ship here: a place from the clock, a point, a shape, a mesh, and light that does not step. So they are to be
records on the same lists:

- a craft's record has the state "made up" or "real", a path that is a row of `lanes.ron`, and its `clock` as how far along
  it is when the clock starts;
- its shape is a row of `craft.ron`, chosen by a kind in place of the pairs of rings; the shader has one branch for it;
- the dozen craft round each near ship here are the stand-in until then and go when the lanes come.

### 12.9 The rungs

1. **The fleet as data:** `test_fleet.ron`, records, orders, places, names, people; its tests. No renderer.
2. **Points for the whole list,** the Dev page's switch, the mark in the view, the name of the ship you look at.
3. **Shapes.**
4. **The real plan for the nearest,** and small craft flying from ship to ship.
5. **The leaves** (12.6), and panes that darken at night (`panes` in `data/ship/sunline.ron`).

The first four had their first look in the game on 2026-12-26: all 120,356 ships cost the graphics card 0.4 ms of a
frame, 0.14 seen from the Earth, and the processor 1.6 (1.3 of it working out places), four times what 12.7 allows it.

The second look, the same day, with the leaves: 0.65 ms on the card aboard and outside, 0.1 from the Earth, up to 1.8 with one
ship filling the view; the processor 0.7 to 0.8, still twice what 12.7 allows. Main Street at 1 in the morning is as dark
with all ships as with none. What that look left to do:

- **Ships pale where nothing bright is in view.** The eye's meter counts only what writes the picture's alpha, and the ships
  wrote none, so it stayed open for the dark and took their colors for night colors (`by_night` in `present.wgsl`). Beside
  our own sunlit leaves the same ship kept its colors. Written since, not looked at: shapes, leaves and near ships write it.
- **Our own leaves, seen through the bow at night,** were as bright as by day: the panes held back the light of the other
  ships only. Written since, not looked at: from the streets our outside is seen in at most 60 times the ship's own light at
  that hour, 15 lux at night (`outside` in `data/ship/sunline.ron`). Its lamps and glowing veins are not held back, nor is
  the Earth.
- **The processor:** most of its share was a slow look through 15,000 ships a frame for the one looked at. Written since, not
  measured: a quick no for nearly all of them (`may_count`). The other half, 0.4 ms, is a pass and a submission of its own,
  which costs about as much as any other in the frame does.
- **The cloud from the Earth** keeps the outline of a lens in a wide view, though its edge thins out.
