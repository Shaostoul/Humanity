# Ship geometry at kilometre scale, without voxels (read 2026-12-12)

**Research date: 2026-12-12** (Pacific). Every source listed at the end was read that day unless
its entry says otherwise; licences are given by the identifier or title line of their own licence
file or page. A scan under CLAUDE.md's "Every new tool gets compared before it is adopted". **The
recommendation in section 4 is this scan's proposal, not the operator's decision**, and adopting
any library named here still needs its dated finding in `docs/reference/findings/`.

**The question.** How should HumanityOS describe and render ships and their interiors that are
highly detailed, fast and kilometres long (Drum 1 is 250 m in radius and 2 km long; the mothership
is planned at 332 km with 246 drums of 1 km radius), so the operator can walk from his bedside
table to a hull kilometres away and see the whole ship from outside, without voxel or block
building? The operator, 2026-12-12: "we're wanting to avoid Space Engineers / Minecraft like voxel
building. There are definite limitations to the scale and shape. That's why we went with the
different planet design using triangles instead of squares, Like the 20 sided dice." Equally, an
AI builds the homestead and the ship by editing text data files while the operator walks around
in the running game, which reloads each file on save: the representation must be compact text,
deterministic, quick to rebuild only the touched part, and editable in Notepad and the build editor.

## The short answer

**Store recipes, never triangles, and make triangles the way the planet already does.** The text
is a parametric feature tree: named frames with f64 anchors, profiles revolved, lofted and swept
into surfaces, openings cut as 2-D outlines on those surfaces, kit pieces arrayed by rules, and
home designs placed by id. Each surface's parameter domain is split into triangular patches that
refine by screen error, built on worker threads and drawn through the existing patch arena with
one multi-draw-indirect call: the "20 sided dice" method applied to a cylinder instead of a
sphere. Hand-made detail (kit pieces, furniture) is instanced and gets its levels of detail from
meshoptimizer's cluster LOD, built in memory when a piece loads. Mesh booleans (Manifold, now
ported to pure Rust) and signed distance fields make small kit pieces; they are not how a shell is
stored. Every node has a stable id, so a saved edit is diffed by id and content hash and rebuilds
only the patches and instances it touches. The first rung: Drum 1's shell as revolved surfaces,
drawn through a generalised patch tree, live from `data/ship/drums.ron`.

## 1. What exists today

**The planet.** `crates/humanity-terrain/src/planet_chunks.rs` roots a patch tree in the 20 faces
of an icosahedron (`docs/design/planet-terrain.md`, 2.2 to 2.4). A patch is a triangular grid of
16 segments a side (256 triangles) and splits into four by normalised edge midpoints when its
screen error passes Settings "Terrain sharpness" (4 px by default); it splits only once its
children are built, so the view never has holes; a leaf budget (3,072) caps the work; builds run
on workers under a 4 ms deadline; skirts hide cracks between depths; every patch shares one buffer
drawn by one `multi_draw_indexed_indirect` (`src/renderer/patch_arena.rs`). No level of detail is
stored: any patch is regenerated from the source on demand. That is the property a ship needs.

**The ship and home data.** Zones are axis-aligned boxes; walls run corner to corner on a 5 cm
grid with openings along them; slabs make storeys; corridors are straight tubes; a few thousand
lines of RON (`docs/design/home-and-ship-structure.md`). The hull (`crates/humanity-ship/src/hull.rs`,
`data/blueprints/hull_profile.ron`) is a loft through stations around the cluster's box, with
greebles as primitive blocks, rectangular by construction. `sweep_profile` (`fibonacci.rs`) already
sweeps the profiles in `extrusion_profiles.ron` and `trim_profiles.ron`. habitat-generation.md
proposes that "a spine is a drum of infinite radius"; the master plan (3.2) rolls flat home designs
onto the drum, because a 55 m homestead built flat on a 250 m floor stands 1.51 m off it at its
edges, and its section 5 proposes tiers L0 to L4 (your rooms 3.0 ms, the neighbourhood 1.5, the
drum floor 1.0, spine, caps and exterior 0.5, other ships 0.1) in an 8.3 ms frame.

**Reload.** `hull_profile.ron` reloads live; `ship_structure.ron` and home designs need a restart;
a build-editor edit regenerates the whole ship (`rebuild_homestead`); the editor's Save drops comments.

**The renderer** (wgpu 30). Built: the patch arena (range-allocated shared buffers, a per-patch
anchor as an instance attribute, multi-draw-indirect with a per-draw fallback), shadow casters by
`multi_draw_indexed_indirect_count` (`shadow_gpu.rs`), a range-allocated mesh pool for people,
instanced draws, an in-engine card baker (`billboard_bake.rs`), neighbours as baked shell groups.
Not built: meshlets, cluster LOD, octahedral impostors, compute culling of general meshes. Windows
runs Direct3D 12 only (`gpu_choice.rs`); phones may land on OpenGL ES 3.0, which has no compute
shaders. The draw-call cap is 1,024.

**Two numbers.** An f32 coordinate 332 km from its origin moves in steps of 2^-5 m, about 3 cm (at
2 km, 0.12 mm), so positions must be f64 anchors with small f32 offsets. A straight edge bent onto
radius r misses the curve by about L²/8r: 1 mm at 250 m allows 1.4 m edges near the eye (2.8 m at
1 km). Bending is a screen-error tessellation problem, not a fixed mesh.

## 2. What wgpu offers in December 2026

The WebGPU draft of 16 November 2026 has vertex, fragment and compute stages; the parts read name
no tessellation, geometry or mesh stage (renderer-roadmap.md, section 8, says the same). wgpu adds
indirect multi-draw (in use) and mesh shaders behind `Features::EXPERIMENTAL_MESH_SHADER`: fully
supported on Vulkan since v28, with Metal and DX12 completed in v30 (2026-07-01); since v27 every
`EXPERIMENTAL_*` feature needs unsafe code. So every technique must work as CPU or compute
generation feeding ordinary draws; mesh shaders may be an optional fast path, never a requirement.
Nanite-style software rasterisation needs 64-bit texture atomics, and Bevy's renderer that does it
runs only on Vulkan and Metal, which excludes this project's Windows path.

## 3. The candidates

### 3.1 Parametric feature modelling (lofted, swept, revolved, patterned)

**How.** A shape is a recipe: a 2-D profile plus an operation (extrude, sweep along a spline, loft
through sections, revolve about an axis) and patterns that repeat a feature. CAD kernels evaluate
recipes as exact surfaces and tessellate them for display.

**At km scale.** The best fit found. A drum is one revolved profile whatever its length;
curvature is exact; the source is tiny. Detail is chosen at draw time by tessellating each
surface's (u, v) domain to a screen error, which is the planet's patch tree with another
evaluation function: a hull 5 km away costs a few hundred triangles, the plate underfoot is exact
to a millimetre. Weak at free-form organic shapes and at fillets between arbitrary surfaces.

**As live text.** Ideal and already the house style (hull stations, trim profiles, corner-to-corner
walls). An edit changes one recipe; regenerating a patch takes microseconds. **On wgpu:** ordinary.

**Open implementations.** truck (RICOS, Rust; B-rep with NURBS, tessellation, booleans; crates.io
"Apache-2.0"; `truck-modeling` 0.6.0 of 2024-09-20). Fornjot (Rust, "Zero Clause BSD License") is
shut down and archived. csgrs (Timothy Schmidt, Rust, "MIT License") has extrude, revolve, sweep
and loft beside booleans. A full B-rep kernel is more than needed: the ship's surfaces are a few
analytic kinds (cylinder, disc, cone, loft, sweep) the project can evaluate itself, as it already
does sweep and loft. truck is the reference if NURBS lofts are wanted later.

### 3.2 Mesh booleans and CSG

**How.** Closed solids are added or subtracted (a door prism cut from a wall), producing a new
watertight mesh along the exact intersection curves.

**At km scale.** Good for local features on small solids, poor as a shell's representation. Cost
grows with triangles: manifold-rust's benchmark subtracts one 2-million-triangle sphere from
another in about 2.6 s, level with the C++ original. A boolean on a shell runs on one tessellation,
must be redone per level of detail, and leaves a fixed mesh. Openings are better cut as 2-D
outlines in the surface's parameter domain (CAD's trimming curves) and triangulated per patch by a
constrained Delaunay triangulation; spade, which does that, is already compiled in through
`parry3d` (2.15.1 in `Cargo.lock`).

**As live text.** A cut node is compact. Mesh booleans need robust arithmetic to be deterministic;
Manifold's stated goal is guaranteed manifold output. **On wgpu:** CPU only.

**Open implementations.** Manifold (Emmett Lalish, C++, "Apache License, Version 2.0, January
2004"; OpenSCAD and Blender are among its listed users). manifold-rust (Lars Brubaker, a pure-Rust
port that says every C++ test is ported or covered; "Apache-2.0, matching the original Manifold
library."; 0.19.8 of 2026-12-09). manifold-csg (Zach Loafman, bindings to the C++ library,
crates.io "Apache-2.0"). csgrs ("MIT License"). Use manifold-rust for kit pieces and build-editor
solids, off the frame path.

### 3.3 Signed distance fields meshed to triangles

**How.** A shape is a function giving the distance to its surface, combined by min, max and smooth
blends, and meshed by sampling a grid: marching cubes, surface nets, or dual contouring, which
keeps sharp edges from stored intersection points and normals on an octree (Ju, Losasso, Schaefer
and Warren, SIGGRAPH 2002).

**At km scale.** The grid is the limit. Drum 1's shell alone (a 3.14 km² floor and two caps,
about 3.5 km²) is 3.5 × 10^10 surface cells at 1 cm, and the 2.2 cm carbon rim the master plan
sizes (3.16) needs cells under a centimetre to keep both faces. Octrees help, but work still
follows the surface at the finest level; the dual contouring paper's own introduction recounts flat
regions tiled by many small polygons and a uniform grid held to 64³.

**As live text.** Excellent: an expression tree is compact and deterministic. **On wgpu:** CPU or
compute meshing.

**Open implementations.** Fidget (Matt Keeter, Rust, a JIT evaluator meshing by Manifold Dual
Contouring; "Mozilla Public License Version 2.0"). fast-surface-nets (bonsairobo, Rust, "MIT OR
Apache-2.0"; about 20 million triangles a second on one core by its README). Verdict: for small
organic fittings made as kit pieces, never the shell.

### 3.4 Subdivision surfaces and geodesic subdivision

**How.** Catmull-Clark (quads) and Loop (triangles) refine a coarse cage toward a smooth limit
surface. Geodesic subdivision splits an icosahedron's triangles onto a sphere: the planet.

**At km scale.** Smooth hulls from a tiny cage, refined by screen error; but hard edges need
creases, cylinders are only approximated, and a limit surface has no simple (along, around)
coordinates to place interiors against. Geodesic subdivision is right for spheres (tanks, domes)
and already exists (`icosphere.rs`, the planet tree). A cylinder needs no geodesic grid: its domain
is a flat rectangle, split into triangles the same way.

**As live text.** A cage is compact but hard to write with intent: a vertex list, not a description.
**On wgpu:** no hardware tessellation, so CPU or compute.

**Open implementations.** OpenSubdiv (Pixar, C++) is under the "TOMORROW OPEN SOURCE TECHNOLOGY
LICENSE 1.0", Apache 2.0 whose "Section 6 ("Trademarks") is different."; it would need its own
finding. hexasphere (OptimisticPeach, Rust; "either the MIT license, or the Apache License").
Loop subdivision is short to write ourselves; keep it as a later surface kind for organic parts.

### 3.5 Kits, greebles and shape grammars

**How.** A library of modular pieces (panels, ribs, trusses, pipes, hatches, furniture) placed by
rules: arrays along a frame axis, split grammars that divide a facade or volume into floors, bays
and tiles with a piece in each (CGA shape: Müller, Wonka, Haegler, Ulmer and Van Gool, SIGGRAPH
2006), and seeded variation.

**At km scale.** This is how big structures look detailed: memory is one mesh per piece plus a
transform per instance, and 2,000 rib rings are one instanced draw. Weak at unique hero shapes and
at hiding repetition; each piece needs its own levels of detail.

**As live text.** Excellent: "a rib ring every 25 m along Drum 1" is one line, and an edited array
only recomputes transforms. `structure_types.ron`'s shapes, the extrusion profiles and the hull's
greeble rows are early kits. **On wgpu:** instancing and indirect draws, both in use.

**Open implementations.** CGA is a published method, implemented from the paper. Pieces are
parametric RON (a pipe is a circle swept along a polyline) or glTF for hand-made detail.

### 3.6 Virtualized geometry (meshlet clusters, a LOD DAG, streaming)

**How.** Nanite (Karis, Stubbe and Wihlidal, SIGGRAPH 2021) splits a mesh into clusters of about
128 triangles, groups neighbours, simplifies each group with its border locked, splits again and
repeats, building a directed acyclic graph. At run time each region draws the coarsest clusters
whose error projects under a pixel, so choices never crack; clusters stream, are culled on the GPU,
and tiny triangles are rasterised in software.

**At km scale.** The 2030 technique for dense authored meshes (renderer-roadmap.md names it): cost
follows pixels, not scene size. But it starts from triangle meshes. Parametric surfaces do not need
it, since re-tessellation already gives them continuous LOD; kit pieces and furniture do. With no
caches across runs, the DAG is built in memory every run (fast at kit size; measure it).

**As live text.** Neutral: derived data, never in the text. **On wgpu:** the DAG, compute culling
and multi-draw-indirect run on core wgpu; mesh shaders and software rasterisation are extras.

**Open implementations.** meshoptimizer (Arseny Kapoulkine, C and C++, "MIT License"; v1.3 of
2026-09-25) builds meshlets, simplifies with attributes, and its `clusterlod.h` builds cluster LOD
hierarchies, with a DAG hierarchy builder since v1.2 (2026-06-30). The meshopt crate (Gary
Wihlidal's Rust bindings, "MIT OR Apache-2.0", 0.7.0 of 2026-10-17) exposes it as
`clusterlod::clod_build` and `clod_build_hierarchy`. Bevy's meshlet renderer (Rust on wgpu, Bevy
"dual-licensed under either" MIT or Apache-2.0; 0.20.1 of 2026-10-28) needs preprocessed meshes,
64-bit texture atomics and Vulkan or Metal, and its docs say it carries more base overhead than
Bevy's standard renderer. Verdict: meshopt's cluster LOD for kit pieces; Bevy as a design reference.

### 3.7 Hierarchical LOD, impostors and baked far fields

**How.** Hierarchical LOD merges distant objects into one simplified mesh per region. An
octahedral impostor (Ryan Brucks, 2018) is a card sampling views captured on an octahedral grid,
blending the nearest three, with depth for parallax.

**At km scale.** Essential at the far end (L2's merged roofs, L3 drum classes, L4 ships); weak up
close and for interiors. Because the surfaces are parametric, an L3 drum silhouette is simply the
coarsest patch level, so impostors are needed only for the fleet.

**Under the no-caches rule.** Every bake happens in memory at run time, is tagged with its
source's content hash, is rebuilt when that changes, and obeys the "turn off all reuse" switch
(off: rebake on a schedule or draw the real geometry). The tree card baker is the precedent.
**On wgpu:** render to texture.

**Open implementations.** Godot-Octahedral-Impostors (wojtekpil, Godot shaders, "MIT license" on
its page) as a method reference; our own `billboard_bake.rs`.

### 3.8 Voxels and blocks: declined (a negative finding)

Declined by the operator, in the words quoted at the top. At this scale a block grid imposes its
axes, so a 250 m floor becomes a staircase unless blocks are smaller than the eye can see, and
shapes off the grid (a lofted bow, a cone, a drum seen at an angle) suffer most. Memory and meshing
follow volume, or surface at the grid's resolution: Drum 1's air is 3.93 × 10^8 m³, 3.1 × 10^9
cells at 0.5 m, and a 332 km ship's 246 bulk drums hold about 10^12 m³. **Do not propose block or
voxel building for ships again.** The prismatic voxels of `docs/design/voxel-terrain.md` (sparse
overlays for digging and caves in natural ground) are a different domain and are not affected.

## 4. Recommendation (proposal)

### 4.1 The layers

| Layer | What it is | Kept where |
|---|---|---|
| Frames | f64 anchors; Flat, Drum { radius } (a spine is a drum of infinite radius), Loft | text |
| Surfaces | revolve, loft, sweep, extrude, plane; later sphere and Loop subdivision | text |
| Cuts | 2-D outlines in a surface's (u, v): doors, windows, bays, hatches, shafts | text |
| Bodies | today's home and zone designs, authored flat, placed in a frame | text (exists) |
| Kits and rules | pieces (parametric RON or glTF), arrays, split rules, seeded variation | text, mesh files |
| Generated | patches, bent bodies, kit LOD clusters, silhouettes, fleet impostors | memory only |

A sketch of the shape (illustrative, not a schema):

```ron
(
    id: "drum-1",
    frame: Drum(radius_m: 250.0, length_m: 2000.0, anchor: (0.0, 0.0, 0.0)),
    surfaces: [
        (id: "floor", kind: Revolve(profile: "drum-floor"), material: "soil-bed"),
        (id: "fore-cap", kind: Disc(inner_m: 30.0), at_m: 0.0, material: "steel"),
    ],
    cuts: [
        (id: "fore-lift-1", on: "fore-cap", outline: Rect(w: 4.0, h: 4.0), at: (r_m: 240.0, deg: 0.0)),
    ],
    arrays: [
        (id: "hull-ribs", kit: "rib_ring_a", along_m: (0.0, 2000.0), every_m: 25.0),
    ],
    places: [
        (id: "n1", design: "neighbourhoods/n-mixed-a", at: (along_m: 120.0, deg: 0.0)),
    ],
)
```

### 4.2 From text to triangles

- **Surfaces: the planet's patch tree, generalised.** `select_patches_sticky` takes any surface
  whose (u, v) domain is split into triangular roots, evaluated in f64 with f32 offsets from a
  per-patch anchor, with the same screen error, restricted descent, budget, workers and arena. A
  patch a cut touches is triangulated by spade, so the hole's edge is exact at every depth.
- **Bodies, bent.** A design is generated flat by today's code, its edges split to the chord error,
  its vertices mapped into the drum frame. A cylinder is symmetric, so a design bent once at a floor
  radius is identical at every plot at that radius, in every drum of the class: one bent mesh,
  instanced by rotation.
- **Kits.** Instanced; levels of detail from meshopt's cluster LOD, built when the piece loads
  (tagged by its file's hash, obeying the reuse switch); culled by compute, drawn by
  multi-draw-indirect, with the arena's per-draw fallback.
- **Far.** L3 is the coarsest patches, instanced per drum class; L4 is impostors baked in memory.
- **Visibility cells.** The opaque shield shell and end caps make each drum interior a cell: draw
  the one the camera is in, plus what a portal (a spoke lift, an open hatch) shows. Across 246
  drums this is the largest single saving.
- **Collision and sight** come from the same recipes, never from a render mesh at some LOD.

### 4.3 Budgets per frame (targets to measure, not readings)

| Item | Target |
|---|---|
| GPU for ship geometry, L0 to L3 | 6.0 ms of 8.3 (master plan, section 5) |
| Surface patches | the planet's budget: 3,072 patches of 256 triangles, about 0.8 million |
| Kit triangles after cluster LOD | about 1.5 million on an RTX 4070 at Full; a quarter at Simplified |
| Triangle size | split at 4 px of error like the terrain; aim for 8 or more pixels a triangle |
| Draw records for the ship | under 100 a frame (the cap is 1,024) |
| CPU patch selection; patch builds | under 0.3 ms; the planet's 4 ms worker deadline |
| One saved edit to pixels | under 250 ms |
| The whole 332 km ship as text | under 10,000 lines (classes and designs referenced by id) |

### 4.4 A small edit rebuilds only its part

The watcher reports the save; the file is parsed and diffed against the last good tree by node id
and a per-node content hash (FNV-1a, as `ship_hash` already uses). A dependency map turns changes
into work: a cut dirties the patches under its domain rectangle, a frame its subtree, an array only
its transforms, a home design its one bent mesh. Workers rebuild and new arena ranges replace old.
On a parse or validation error the game keeps drawing the last good build and says why on screen
(the registry hot reload's pattern), never moving a file aside while someone types in it. With the
reuse switch off everything is rebuilt on every change, which checks the dependency map. Outputs
are assembled in id order and randomness is seeded from node ids, so rebuilds are byte-identical.

Two duties follow. The editor's Save should rewrite only the changed node's span, so comments
survive. And by the GUI-first rule the build editor's console verbs should cover frames, surfaces,
cuts and arrays, or the gap is logged in `docs/design/in-app-ops.md`.

### 4.5 The first rung

**Drum 1's shell, the real way.** `data/ship/drums.ron` (named in the master plan's section 4)
holds Drum 1 (250 m radius, 2,000 m long): its floor, two end caps, the 60 m spine, and four
spoke-lift openings per cap as cuts. The patch tree is generalised to surfaces and drawn through
the arena; frames are f64; the file is watched; an edit rebuilds only the patches it touches, and
the count is logged. Tests: byte-identical output for the same file; shared patch edges agree at
equal depth; cut edges are exact; moving one cut rebuilds only its patches. Later rungs: bent homes
(the master plan's rung 2), kits with cluster LOD, impostors. It is a genuine rung: every later
layer plugs into its frames and patch path, and nothing in it is thrown away.

### 4.6 Risks, and what to measure first

- **Cracks on thin shells seen from both sides.** Skirts hide planet cracks from above; a hull
  plate is seen from inside and out, so the planet's documented follow-up, edge stitching, is
  likely needed. Cuts crossing patch borders at different depths must split shared edges alike.
- **Walking in a drum is not a geometry problem.** habitat-generation.md's three risks (the sign
  inversion, the controller split, the Y-axis spin assumption) remain, and wall collision must
  become curved.
- **Symmetry breaks** where the ground inside a drum is uneven; bent instances then become one mesh
  per plot.
- **Cold starts.** In-memory LOD and impostor builds happen every run.
- **GPU features.** Experimental ones stay optional; the base path is vertex, compute and indirect,
  with the per-draw loop where those are missing (OpenGL ES 3.0 phones have no compute).
- **Precision.** Any f32 in ship coordinates jitters by centimetres at a 332 km stern.

Measure first: patches, triangles, GPU and selection milliseconds at three vantages (on Drum 1's
floor beside the home, on the axis looking aft, 5 km outside); the time from saving a moved cut to
seeing it; a jitter check with the camera at the 332 km stern.

## 5. Licences at a glance

| Library | Publisher | Licence (its own words) | Rust | Role |
|---|---|---|---|---|
| manifold-rust | Lars Brubaker | "Apache-2.0, matching the original Manifold library." | pure Rust | kit pieces |
| Manifold | Emmett Lalish | "Apache License, Version 2.0, January 2004" | C++ | reference |
| manifold-csg | Zach Loafman | "Apache-2.0" (crates.io) | bindings | not needed |
| csgrs | Timothy Schmidt | "MIT License" | Rust | alternative |
| truck | RICOS | "Apache-2.0" (crates.io) | Rust | NURBS reference |
| Fornjot | Hanno Braun | "Zero Clause BSD License" | Rust | archived |
| Fidget | Matt Keeter | "Mozilla Public License Version 2.0" | Rust | organic pieces |
| fast-surface-nets | bonsairobo | "MIT OR Apache-2.0" | Rust | organic pieces |
| spade | Stefan Altmayer | "Licensed under either of" Apache-2.0 or MIT | Rust | cuts (compiled in) |
| OpenSubdiv | Pixar | "TOMORROW OPEN SOURCE TECHNOLOGY LICENSE 1.0" | C++ | avoid; needs a finding |
| hexasphere | OptimisticPeach | "either the MIT license, or the Apache License" | Rust | spheres |
| meshoptimizer | Arseny Kapoulkine | "MIT License" | C/C++ | cluster LOD |
| meshopt | Gary Wihlidal | "MIT OR Apache-2.0" | bindings | Rust door to it |
| Bevy (meshlet) | Bevy contributors | "dual-licensed under either" MIT or Apache-2.0 | Rust, wgpu | design reference |
| Godot-Octahedral-Impostors | wojtekpil | "MIT license" (page) | Godot | method reference |

**Nothing recommended is blocked by its licence.** MIT, Apache-2.0, MPL-2.0 and 0BSD are usually
read as compatible with the project's AGPL-3.0-or-later, but that reading is not a finding; each
adoption gets its dated finding. OpenSubdiv's modified Apache licence would need real study, and
the scan avoids it.

## Sources

All read 2026-12-12 unless marked.

- Manifold README and licence (licence text dated January 2004). https://github.com/elalish/manifold,
  https://raw.githubusercontent.com/elalish/manifold/master/LICENSE
- manifold-rust README and crates.io record (0.19.8, 2026-12-09). https://github.com/larsbrubaker/manifold-rust,
  https://crates.io/api/v1/crates/manifold-rust
- manifold-csg crates.io record and owner (0.5.1, 2026-12-12). https://crates.io/api/v1/crates/manifold-csg
- csgrs README and licence (copyright 2025). https://github.com/timschmidt/csgrs,
  https://raw.githubusercontent.com/timschmidt/csgrs/main/LICENSE
- truck README; `truck-modeling` crates.io record (0.6.0, 2024-09-20). https://github.com/ricosjp/truck,
  https://crates.io/api/v1/crates/truck-modeling
- Fornjot README (archived). https://github.com/hannobraun/fornjot
- Fidget README and licence (copyright 2022 to 2026). https://github.com/mkeeter/fidget,
  https://raw.githubusercontent.com/mkeeter/fidget/main/LICENSE.txt
- fast-surface-nets README. https://github.com/bonsairobo/fast-surface-nets-rs
- Ju, Losasso, Schaefer, Warren, "Dual Contouring of Hermite Data", SIGGRAPH 2002 (first page read).
  https://www.cs.rice.edu/~jwarren/papers/dualcontour.pdf
- OpenSubdiv licence. https://raw.githubusercontent.com/PixarAnimationStudios/OpenSubdiv/release/LICENSE.txt
- hexasphere README. https://github.com/OptimisticPeach/hexasphere
- spade README and crates.io owner. https://github.com/Stoeoef/spade
- Müller, Wonka, Haegler, Ulmer, Van Gool, "Procedural Modeling of Buildings", SIGGRAPH 2006, ACM
  TOG 25(3), DOI 10.1145/1141911.1141931; read through the SIGGRAPH History Archives record,
  https://history.siggraph.org/?p=113547 (the ACM page refused automated reading).
- meshoptimizer README, licence, releases (v1.3 2026-09-25, v1.2 2026-06-30, v1.1 2026-04-02),
  `demo/clusterlod.h`. https://github.com/zeux/meshoptimizer,
  https://raw.githubusercontent.com/zeux/meshoptimizer/master/LICENSE.md,
  https://api.github.com/repos/zeux/meshoptimizer/releases,
  https://raw.githubusercontent.com/zeux/meshoptimizer/master/demo/clusterlod.h
- meshopt crate (0.7.0, 2026-10-17) and its `clusterlod` docs. https://github.com/gwihlidal/meshopt-rs,
  https://crates.io/api/v1/crates/meshopt, https://docs.rs/meshopt/latest/meshopt/clusterlod/index.html
- Bevy meshlet module, README licence section, releases (0.20.1, 2026-10-28).
  https://github.com/bevyengine/bevy/blob/main/crates/bevy_pbr/src/meshlet/mod.rs,
  https://github.com/bevyengine/bevy, https://api.github.com/repos/bevyengine/bevy/releases
- Karis, Stubbe, Wihlidal, "A Deep Dive into Nanite Virtualized Geometry", SIGGRAPH 2021 Advances
  in Real-Time Rendering: course page read, https://advances.realtimerendering.com/s2021/index.html;
  the 16 MB slides were not downloaded, and the summary leans on `clusterlod.h`, which cites them.
- Brucks, "Octahedral Impostors", 2018, https://shaderbits.com/blog/octahedral-impostors (did not
  render for automated reading; the method is as the Godot implementation states it).
  Godot-Octahedral-Impostors README, https://github.com/wojtekpil/Godot-Octahedral-Impostors
- wgpu changelog (v30.0.0 2026-07-01; v31.0.0 and v31.0.1 2026-12-04) and licence.
  https://github.com/gfx-rs/wgpu/blob/trunk/CHANGELOG.md, https://raw.githubusercontent.com/gfx-rs/wgpu/trunk/LICENSE.MIT
- WebGPU, W3C Candidate Recommendation Draft, 16 November 2026 (first half read). https://www.w3.org/TR/webgpu/
- Project files: `docs/design/planet-terrain.md`, `home-and-ship-structure.md`, `ship-superstructure.md`,
  `habitat-generation.md`, `mothership-master-plan.md` (3.1, 3.2, 3.16, 4, 5), `renderer-roadmap.md`
  (section 8), `maps-zoom-to-anything.md` (5.1, 5.6), `voxel-terrain.md`, `hot-reload.md`;
  `crates/humanity-ship/src/hull.rs`, `data/blueprints/hull_profile.ron`, `extrusion_profiles.ron`,
  `trim_profiles.ron`; `src/renderer/patch_arena.rs`, `shadow_gpu.rs`, `mesh_pool.rs`, `gpu_choice.rs`;
  `crates/humanity-terrain/src/planet_chunks.rs`; `Cargo.toml`, `Cargo.lock`.
