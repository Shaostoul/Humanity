# Ship geometry: shapes as recipes, levels, real structure and real damage

**Status (2026-12-18):** rung 1 built (section 9); rungs 2 to 6 are design. The direction comes
from the operator's answers of 2026-12-12 and 2026-12-14 (section 1). The technique comparison behind it is
[../reference/research/2026-12-12-ship-geometry/README.md](../reference/research/2026-12-12-ship-geometry/README.md);
the damage techniques are compared in
[../reference/research/2026-12-14-structural-damage/README.md](../reference/research/2026-12-14-structural-damage/README.md).
**Code:**
- **Built:** the surface patch tree, generalised from the planet's,
  `crates/humanity-core/src/surface_patches.rs`; the drum shell from the generator's plan,
  `crates/humanity-ship/src/ship_gen/shell.rs`; the world's ship file,
  `crates/humanity-ship/src/drums.rs`; drawn by `src/engine/zone_view.rs`.
- **Planned:** the structure solver that exists as a spike,
  `crates/humanity-systems/src/construction/solver.rs` and `structural.rs`.

**Data:**
- **Built:** `data/ship/drums.ron` (rung 1).
- **Planned:** member sections and material properties beside `data/blueprints/materials.ron`. **Related:** [live-building.md](live-building.md) (the
save-and-rebuild loop this plugs into), [construction-architecture.md](construction-architecture.md)
(the layered pipeline, loads and destruction this is the ship-scale boundary of),
[mothership-master-plan.md](mothership-master-plan.md) (the ship's sizes and decisions),
[ship-homes-and-logistics.md](ship-homes-and-logistics.md) (designs, plots, assembly),
[fire-props-and-combustion.md](fire-props-and-combustion.md) (fire and explosions as effects).

## 1. What was decided (the operator's words, dated)

- **No voxels** (2026-12-12): "we're wanting to avoid Space Engineers / Minecraft like voxel
  building. There are definite limitations to the scale and shape. That's why we went with the
  different planet design using triangles instead of squares, Like the 20 sided dice."
- **Physically accurate, damage included** (2026-12-14): "Let's do our best to make everything look
  physically accurate. Obviously we can't put this stuff to the test but, if the simulated design can
  even handle deformation/damage way better than voxels and other methods, great. It'd be cool if a
  breaching explosive would create a hole sized to the explosive vs the wall material. Then if steel
  for example the metal tears/bears properly."
- **Levels** (2026-12-14): "Okay, so let's assume the home level is 0 where the giant pastures and
  forests are. We should technically allow some multi-story buildings on the top side. Maybe homes
  are only 1-3 stories. Special buildings can be taller, like top side spaceship hangars or other
  logistics stuff."

He answered the proposal by building on it rather than declining it, so the recipe model below is
the direction. Its file format stays a proposal until rung 1 (section 9) is fenced; before v1.0 a
format changes outright (CLAUDE.md, no backwards compatibility).

## 2. The idea

The files say how to make each shape, never store its triangles or blocks. The game makes triangles
while it draws, small near the eye and large far away, the way the planet splits its 20 icosahedron
faces only where the view needs detail. The same splitting runs on any surface: a drum, an end cap,
a hull. A 2 km drum is one line of text and is round at every distance; a 332 km ship stays under
about 10,000 lines because classes and designs are named once and referenced.

## 3. The parts of a ship, and how each is written

| Part | Written as | Example |
|---|---|---|
| Superstructure: drum shell, end caps, spine, hull, shield shell | a surface from a 2-D profile: revolved, lofted through sections, swept or extruded; each has a material and a thickness or a stack of layers | "Drum 1: radius 250 m, 2 km, steel 17.5 cm" |
| Support structure: ribs, stringers, trusses, frames, bearings | a member kind with a real cross-section, repeated by a rule | "a rib ring every 25 m along Drum 1" |
| Rooms and buildings | today's designs (zones, walls corner to corner on a 5 cm grid, openings, storeys, stairs), authored flat and bent onto the floor | one bent homestead serves every homestead plot at that radius |
| Corridors, tunnels, pipes, cables, rails | a cross-section swept along a path | "this tunnel's profile along these points" |
| Doors, windows, hatches, lift shafts, bay doors | a cut: a 2-D outline on a surface | "a 4 m square on the fore cap, 240 m out" |
| Machines and furniture | today's machine files | |
| Hand-made shapes (statues, trees, one-off craft) | ordinary model files, placed like kit pieces | |
| Damage and repairs | a record on a surface (section 6) | "a breach here; a welded patch over it" |

Every piece has a stable id, so a save changes only what it names and a rebuild touches only that
part (the scan, 4.4). Collision and sight come from the same recipes, never from a drawn mesh at
some level of detail.

## 4. Levels: the top side is level 0

**Level 0 is the drum floor's top side**, where the pastures, forests and homes are. Up is toward
the spin axis; a body is placed by where it stands along the drum, its angle around it, and its
level. Heights are metres or storeys above level 0.

- **Homes are 1 to 3 storeys** (his "Maybe homes are only 1-3 stories", taken as the working limit).
- **Special buildings may be taller**: top-side hangars, logistics and freight buildings.
- **Below level 0**, negative levels between the floor and the hull hold industry, storage and
  water as armour (the radial layering of the master plan, 1.3). How deep that band is per drum
  class is data, decided with the drum's structure.
- **Each kind's limit is data**, never code (infinite-of-x): the maximum storeys or height sits on
  the kind's row, beside its plot size.

**What height does in a spinning drum** (computed: gravity is proportional to distance from the
axis, so on a 250 m floor it falls 0.4% a metre up):

| Height above level 0 | Gravity | What stands there |
|---|---|---|
| 0 m | 1.00 g | the floor, streets, pastures |
| 9.6 m (3 storeys of 3.2 m) | 0.96 g | the top of the tallest home |
| 50 m | 0.80 g | a tall hangar's roof |
| 100 m | 0.60 g | |
| 220 m | 0.12 g | the spine's surface and the sunline (radius 30 m) |

So a tall building's top floors are noticeably lighter, a dropped object drifts sideways as it falls
(Coriolis), and nothing can stand within the spine's 30 m radius. Full realism shows all of it;
simplified mode keeps 1 g everywhere.

**Two points this settles or leaves open:**

- **Top-side hangars serve craft that fly in air.** The air turns with the drum, so a craft with
  wings or rotors flies inside it like an aircraft. It reaches space through a craft-sized airlock
  in an end cap near the axis: just outside the 30 m spine the cap moves at about 6 m/s
  (0.198 rad/s x 30 m), where docking is ordinary, while the floor moves at 49.5 m/s and is no
  place to come back to from outside. Craft that fly on thrusters alone keep to the bow hangars
  (master plan 3.9), since thruster wash inside the drum is unsafe (1.3). Proposal.
- **The atrium apartment block is set aside** (2026-12-15: "Let's avoid the apartment block for
  now. Let's focus on the 1 story house for 1 person."), so its 4 storeys wait with it.
- **How deep the band below level 0 is, for Drum 1:** 20 m is proposed in
  [home-grid.md](home-grid.md) section 7 (a 5 m deck, 13 m clear, a 2 m floor zone). It moves the
  hull from 250 m out to 270 m.

## 5. Real structure

Everything is sized from real materials, so the ship looks like what an engineer would build:

- **Plates** carry their real thickness and material: Drum 1's steel is 17.5 cm (the sizes research,
  master plan 1.3), the shield shell's water sits in valved compartments (1.5). Panels between
  members are checked by the shell formulas the sizes research used: hoop stress from the spin, the
  air pressure and the floor's load.
- **Members** (ribs, stringers, trusses) have real cross-sections from a sections data file and
  become the node-beam graph of [construction-architecture.md](construction-architecture.md),
  section (c): utilization from the material's strengths, yield then snap, re-solved only on an
  edit or on damage, never every frame. Its spike is built and tested
  (`construction/solver.rs`), but it judges support by hops from an anchor; the damage scan
  (section 3.2) recommends replacing that with a real frame solve in f64, which the ship's arrays,
  the first real geometry it will see, need anyway.
- **The stress view** is the red-to-green overlay that design names, and an AI reads the same
  numbers through the dev tools, as it reads the home today.
- **Material data needed:** `materials.ron` has a few strengths, densities and elastic moduli,
  and not the hull's steel at all (the sizes research chose S690QL). Damage also needs, per
  material, the ultimate tensile strength, the elongation at break (how far it stretches before it
  tears), the fracture toughness (section 6), Poisson's ratio, how strength changes when loaded
  fast, and the spall strength. Each value comes from a published source, dated, like the botany
  data; the damage scan found no open source for toughness, and NIST NCSTAR 1-3D, a US government
  report, the best open one for steel.

## 6. Damage: holes sized to the load, metal that tears and bends

Damage is data, like everything else here. When something hits a surface, a **damage record** is
added to it:

```ron
(id: "d-0007", on: "hull-plate-12", at: (u: 0.412, v: 0.130),
 cause: Blast(energy_mj: 2.0, standoff_m: 0.0),
 outcome: (hole: Some(..), petals: [..], dish: (..), cracks: [..], members_cut: [..]),
 repaired_by: None)
```

(Illustrative, not a schema; the damage scan, section 6.2, drafts the full record.) The cause is
what happened: a blast, a projectile, a meteoroid, a crash, fire weakening steel, written as an
impulse over a loaded area, a projectile's mass, speed and shape, or a crush energy; items carry
tuned values, never a charge recipe. The **outcome model** computes, once, what that does to this
plate of this material and thickness between these supports, from published plate-response
physics, and writes it into the record. It runs at the authority (the server, or the game itself
offline); every client builds the geometry from the record and never re-runs the model. The
impact-engineering literature's modes (the damage scan, section 2):

- **Thin ductile metal** such as steel plate: a dish of bent metal; at a higher load a hole about
  the size of the loaded area (capping); past that, radial tears with the metal between them
  folded back as petals; for a load spread wide, tearing along the welded edges instead; or a
  sheared-out plug. The load against the plate's strength, ductility and thickness decides which,
  and how big. This is the operator's "hole sized to the explosive vs the wall material".
- **Thick plate** cratering instead: Drum 1's 17.5 cm skin, hit by anything a person can carry, is
  dented and may shed a layer from its inner face (spall), but does not hole. That is physically
  right, so the game says so on screen, or it reads as a bug.
- **Running cracks.** The drum's skin is always under hoop stress from its air and spin, so a hole
  past a critical size for the steel's fracture toughness keeps tearing until a rib, a stringer or
  a tougher seam stops it, while a smaller one stays a leak. Toughness decides puncture against
  unzipping, and the ribs are crack arresters as well as supports.
- **Brittle material** such as glass or concrete: radial cracks, a crushed centre and fragments,
  and past a threshold the whole pane shattered.
- **Members** the hole cuts or overloads leave the node-beam graph; the solver re-solves the part
  around them, so load moves to neighbours, which may yield or fail in turn. Pieces no longer held
  up become rigid bodies and fall (construction-architecture.md, section (c)).
- **The air**: the hole is an opening in the room's boundary, so the room's air leaks or the drum
  decompresses through it (the `EnclosedSpace` path that design already wires).

The patch tree then rebuilds only the patches under the record, like any cut: the hole's edge is
exact, the petals and the dish are geometry made from the record's numbers. A **repair** is another
record (a welded patch: material, thickness, outline) that closes the opening and restores the
members, which is a real skill to teach.

**Why this beats voxels:** a hole is any shape at any size, a bullet hole or a 4 m breach, with an
exact edge; steel bends and tears instead of blocks vanishing; each material behaves as itself; and
the whole event is one small record, cheap to save and to send.

**Multiplayer and the budget.** The outcome is deterministic and is what syncs: one record of a few
hundred bytes per event, never meshes. Purely visual detail (a tearing animation close to the eye,
sparks, smoke) runs locally and is never networked (CLAUDE.md, compute budget). Targets per event:
the outcome model well under a millisecond, the solver's re-solve bounded and on a worker, and the
rebuilt patches on screen within 250 ms, like any edit (section 8).

**Two modes.** Full realism: petals, dishing, cracks, progressive collapse, decompression.
Simplified: a clean hole sized the same way, no petals or cracks drawn, and only the members the
hole cuts fail.

**Calibration and libraries.** The model's coefficients are fitted offline against an explicit
finite-element code (OpenCourant, the AGPL continuation of OpenRadioss, which has the strain-rate
and spall failure models); a record outside the calibrated range is flagged in the inspection
panel. Full thin-shell tearing simulation and the material point method cannot give the same
result on every machine, so they may only add looks near the camera. NVIDIA Blast is the best open
reference for the support graph and stress solver, but its licence files disagree (a BSD
three-clause licence file beside a packaging file saying "License Type : NVIDIA"), so it gets a
dated finding before any of its code is used. Real explosives appear only as an impulse; the game
sizes outcomes from published structural-response physics and never teaches how to size a charge.

## 7. From text to triangles

As the geometry scan, section 4.2, proposes: the planet's patch tree generalised to any surface
(f64 evaluation with small f32 offsets from a per-patch anchor, split at the terrain's screen error,
built on workers, drawn from one arena); patches a cut or damage record touches are triangulated
exactly (spade, already compiled in through parry3d); bodies bent once per floor radius and
instanced; kit pieces instanced with cluster levels of detail built in memory each run (no caches
across runs, CLAUDE.md); each drum a visibility cell, drawn only from inside or through an opening.

## 8. A save rebuilds only its part

The live-building loop at ship scale (the geometry scan, 4.4): a save is parsed and diffed against
the last good tree by node id and content hash; a cut or damage record dirties the patches under it,
a frame its subtree, an array only its transforms, a design its one bent mesh. A save that does not
read leaves the last good build drawn and says why, never moving the file aside. Target: a saved
edit on screen in under 250 ms.

## 9. Rungs

1. **Drum 1's shell, the real way.** `data/ship/drums.ron`: the floor, two end caps, the 60 m spine,
   four spoke-lift openings per cap as cuts, each surface with its material and thickness; the patch
   tree generalised to surfaces; f64 frames; live on save, rebuilding only the touched patches.
   **Built 2026-12-18, for every size at once** (ship-generator.md, rung 1):
   - **Where the shell comes from:** the generator's plan (`ship_gen/shell.rs`), so Drum 1 is one
     order among the five; `drums.ron` names the world's ship and the lineup and holds the patch
     tree's settings and each part role's material and plate depth.
   - **The openings:** a spoke lift's passes through its cap and the cap's shield. It is clipped
     exactly in the disc's plane at any depth of the tree, its four walls drawn as one patch a cap.
   - **A ring's deck over a shaft, 2026-12-22** (`ship_gen/shafts.rs`, `Shell::open_shafts`). Where walls
     that rise through the whole deck close off a piece of floor, its top and its underside are open
     inside them, to the walls' middle lines. Nothing says it a second time: the hole is where the
     shaft is, moves within a second when somebody moves the shaft's walls, and the walls line it. A
     side left open, or a wall that stops inside the deck, opens nothing, and only walls that run along
     x or z count. The deck is clipped seen from straight above, where a shaft is a rectangle, exactly
     at any depth of the tree, as the discs are. The hole in a FLOOR over a shaft is that floor's own.
   - **Spoke lifts that fit:** the count is capped to what passes side by side round the bearing.
     The million-home rim asked for 124, more than fit, so the cap gives 18. Drum 1 keeps its four.
   - **Faces on one another:** two touching solids' shared faces are left out. Where two faces
     point the same way, the later part shows and the other is cut back round it.
   - **Positions:** f64 everywhere on the CPU, with f32 offsets from each patch's anchor.
   - **Live on save:** the files are checked once a second. A changed file rebuilds only the
     surfaces whose keys changed; with `HUMANITY_NO_REUSE=1`, everything is rebuilt.
   - **Kept patches:** built patches are kept between frames (`PatchCache` in
     `surface_patches.rs`). Past three budgets' worth, the ones no frame has used for 240 frames
     are let go. A frame uses what it draws and every patch it split on the way down, so nothing
     a view stands on is let go (BUG-579, 2026-12-20: a still camera's patches flickered).
   - **Not yet:** the 60 m spine as a solid. The hub's frame stands in its place, as the plan's
     `hub_frame`. The spine comes with the hubs, ship-generator.md rung 5.
2. **Levels and bent bodies.** Homes and buildings placed by along, angle and level; designs bent
   onto the floor; each kind's storey limit from data; gravity by height in full realism.
3. **Real structure.** Member kinds with sections, arrays of them, the solver upgraded to a real
   frame solve and run on the ship's members, the stress view, the material data with sources.
4. **Damage records.** The record and its hole on one surface (the damage scan's rung 1), a first
   outcome model for steel plate (dish and cap), decompression through the hole, members cut and
   re-solved, repair records.
5. **Tearing and cracking.** Petals and edge tearing for ductile metal, craters and spall for thick
   plate, running cracks stopped by stiffeners, cracks and shattering for brittle materials,
   falling pieces; the local looks near the camera. The damage scan's section 6.11 orders its seven
   rungs.
6. **Kits at scale, far fields.** Cluster levels of detail, impostors, the other drums.

The generator that writes these recipes for every size of ship from one short order, with the
colour-coded zone view and the side-by-side lineup, is planned in [ship-generator.md](ship-generator.md)
(2026-12-16); its 3D rungs ride on these.

Each rung is a piece of the final system; none is a stand-in to be thrown away.

## 10. Risks

The geometry scan's section 4.6 (cracks between patches on shells seen from both sides, walking
inside a drum, symmetry breaking on uneven ground, cold starts, missing GPU features on phones, f32
precision at a 332 km stern), and for damage: material data with no published source, solver
cascades that run away (the solver bounds its iterations), and debris counts that grow too large
(cap and merge pieces, construction-architecture.md).
