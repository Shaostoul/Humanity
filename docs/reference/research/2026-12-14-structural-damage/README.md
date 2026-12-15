# Damage to plates and frames, without voxels (read 2026-12-14)

**Research date: 2026-12-14** (Pacific). Every source listed at the end was read that day unless
its entry says "bibliographic only" (the record was checked through Crossref or a publisher page,
the paper itself was not read) or says it could not be fetched; licences are given by the
identifier or title line of their own licence file or page. A scan under CLAUDE.md's "Every new
tool gets compared before it is adopted". **The recommendation in section 6 is this scan's
proposal, not the operator's decision**, and adopting any library or tool named here still needs
its dated finding in `docs/reference/findings/`. Section 9 says plainly what was verified and what
was not.

**How loads are written here.** Every load is an impulse in newton-seconds spread over a loaded
area, a projectile's mass, speed and shape, or an energy in joules. This scan deliberately gives
no relation between an amount of explosive and the impulse it delivers, and leaves out demolition
and breaching charge procedures. Published plate-response physics turns an impulse into an
outcome; a game item carries its impulse and loaded radius as tuned data, never a recipe.

**The question.** The ship and its homes are moving to geometry described as recipes in text:
surfaces revolved, lofted or swept from 2-D profiles, each with a material and a thickness;
openings as 2-D outlines ("cuts") in a surface's own (u, v); ribs, stringers and trusses repeated
by rules; triangles made at draw time by the planet's patch tree
([the geometry scan](../2026-12-12-ship-geometry/README.md)). How should those plates and frames
take damage in real time, believably, and in a form a networked game can save, share and repair?
The operator, 2026-12-14: "Let's do our best to make everything look physically accurate.
Obviously we can't put this stuff to the test but, if the simulated design can even handle
deformation/damage way better than voxels and other methods, great. It'd be cool if a breaching
explosive would create a hole sized to the explosive vs the wall material. Then if steel for
example the metal tears/bears properly."

## The short answer

**Compute the gameplay outcome once, from published plate-response physics, and store it as a
record on the surface; let local simulation add only looks.** An event (an impulse over a loaded
radius, a projectile, a crush) meets a plate whose material, thickness and support spacing the
recipe already knows. A deterministic model picks the failure mode the impact-engineering
literature reports for that dimensionless load (a dish only; a dish with a hole about the size of
the loaded area, called capping; petals for ductile metal; tearing along the supports; shear
plugging; radial cracks and spall for brittle or thick material) and sizes it from the material's
strength, ductility and toughness. The result is a **damage record**: a hole outline in (u, v),
exactly like a cut; a displacement field (the dish, an inner dome, petal flaps); the ids of the
ribs and stringers cut or bent; a seed for cosmetic irregularity. The patch tree regenerates the
touched patches from it like any cut. The existing node-beam solver, upgraded to a real frame
solve, takes the cut and bent members and cascades; islands fall as rigid bodies; the hole's area
unseals the room's air. A record is a few hundred bytes, sent once per event; a welded repair is
another record. Full thin-shell fracture simulation (Pfaff et al. 2014) and continuum damage with
the material point method (CD-MPM, 2019) run offline in their papers and are not reproducible
bit for bit across machines, so they belong in the cosmetic layer near the camera and in offline
calibration (OpenCourant, the AGPL continuation of OpenRadioss), never in the shared state. NVIDIA
Blast is the best open reference for the support graph and stress solver. Voxel destruction
(Teardown) is declined. Rung 1 needs no new library: the record and its hole on one surface, on
top of the geometry scan's first rung.

## 1. What exists today

**The June plan.** [construction-architecture.md](../../../design/construction-architecture.md),
section (c): a quasi-static, event-driven support pass over a node-beam graph; utilization =
|load| / material limit from `materials.ron`; two-stage failure, permanent yield above a deform
threshold ("creaks and bends") and deletion above a break threshold ("snaps"); a bounded re-solve
so failures cascade; a flood fill from anchored nodes so every unsupported island becomes one
rapier rigid body, capped and merged; and a breach flipping the room's `EnclosedSpace` to
unsealed, so the atmosphere system decompresses it. Its blast step is "delete members/nodes inside
the blast radius", and its organic-hull path made a blast an SDF brush. The geometry scan has
since moved every shell to recipes and cuts, never SDFs (its section 3.3), so a damage cut
replaces that brush; everything else in (c) survives.

**The solver spike.** `crates/humanity-systems/src/construction/solver.rs` (v0.471, unit-tested,
run on no real geometry): nodes as f32 `Vec3`, anchored or carrying a load in newtons; members
with an axial capacity of yield strength times cross-section; a "Strained" state above 0.8
utilization; a cascade loop (at most one pass per member) that routes load and breaks overloads;
a breadth-first flood fill for islands; deterministic order. Its load routing is a heuristic:
each node sheds its load equally among the neighbours that are fewer hops from ground. Stiffness,
bending, member length and direction play no part, so it cannot tell a stiff column from a
slender tie, and it has no notion of a plate. `structural.rs` maps its verdict to
`Stable | Unstable | Collapsed` (its header still says strengths come from `data/materials.csv`;
the solver takes them as arguments).

**Material data.** `data/blueprints/materials.ron`: three structural entries (steel_frame,
wood_frame, composite_frame) with density, tensile, compressive and yield strength and elastic
modulus; the shell entries (drywall, steel panel, composite panel) carry density, tensile and
compressive strength only. `data/blueprints/wall_materials.ron`: density, tensile strength and a
default thickness (steel 0.06 m). `data/materials.csv` (about 150 materials) and
`data/chemistry/alloys.csv` (74 alloys): density and tensile strength with relative hardness.
Nowhere: elongation at break, fracture toughness, Poisson's ratio, strain-rate parameters,
failure strain or spall strength. The structure research of 2026-11-13
(`2026-11-13-mothership-sizes/F-structure-and-shielding.md`) works its allowable stress for an
S690QL plate; no such steel is in the data.

**The hull is thick.** The master plan's summary of that research puts Drum 1's steel at 14 cm for
air pressure alone and 17.5 cm with soil. The thin-plate experiments in section 2 used plates of a
few millimetres. Interior walls, panels, doors and bulkheads are thin plates; a 175 mm hull is a
different regime (section 2.4), and the model must switch between them.

**Air.** `crates/humanity-systems/src/atmosphere.rs`: `EnclosedSpace { volume_m3, atmosphere,
sealed, leak_rate }`, with `leak_rate` documented in m³/s, but `equalize` moves pressure toward
the outside by a fixed fraction per second when unsealed and by `leak_rate × 0.1 × dt` when
sealed. A hole's size does not enter. `DECOMPRESSION_DAMAGE` is 50 per second.

**Already in the build.** rapier3d 0.22 with `enhanced-determinism` (the same bits on every
platform, per `Cargo.toml` and BUG-426), but its one user, `humanity_core::physics::PhysicsWorld`,
"is never constructed or stepped"; the `libm` crate for platform-independent maths; spade 2.15.1
(constrained Delaunay triangulation, Delaunay refinement, Voronoi extraction, "MIT OR
Apache-2.0"), which the geometry scan already uses to triangulate cuts.

## 2. What the impact-engineering literature says

This is the physics the outcome model must reproduce. Thin plates come first because most walls
are thin.

### 2.1 Thin ductile plates under a spread impulse: three failure modes

The best source read is the 25-year review by Yuen, Nurick, Langdon and Iyer (2017, accepted
manuscript), which restricts itself to monolithic metal plates, mostly mild steel:

- **Mode I, large inelastic deformation.** The plate dishes; the permanent mid-point deflection
  grows with impulse. **Modes Ia and Ib** are thinning (necking) at the supports over part or all
  of the edge, the precursor to tearing.
- **Mode II\*, then Mode II: tensile tearing at the supports.** Partial tearing, then complete
  tearing along the boundary. Past complete tearing the deflection *falls* as impulse rises.
- **Mode III: transverse shear at the supports.** The plate punches out with little dishing. The
  modes follow Menkes and Opat's explosively loaded beams (1973).
- **Supports decide when tearing starts.** The kind of support barely changes Mode I deflection,
  but built-in edges tear at the lowest impulse, welded edges next, and clamped edges (which let
  the plate pull in) last; sharp edges tear earlier than filleted ones.
- **Stiffeners** lower the deflection but start tearing at lower impulse, along the stiffener
  edges: "The locations of tearing were strongly dependent upon the stiffener location". That is
  how ribs and stringers should shape a hole in a stiffened panel.

**The dimensionless impulse.** For a rectangular plate of breadth B, length L, thickness t,
density ρ and quasi-static yield stress σ, Nurick and Martin (1989) define
φq = I / (2 t² (B L ρ σ)^½), with I the total impulse; in Mode I the deflection-to-thickness
ratio is a straight line in φq. The review's fit over 356 rectangular-plate tests is
δ/t = 0.506 φq − 0.158 (correlation 0.94); it and the 1989 line both predict the deflection
within one plate thickness 72% of the time and within two 92% of the time. The 699 circular-plate points
follow the same trend up to φ about 25 and rise above it beyond, where boundary thinning sets in.
The fits hold for Mode I only, mostly for strain-rate-sensitive mild steel, and the review points
to Jones (Structural Impact) for strain-rate effects. Localized loads use a modified parameter
with the loaded radius, given in the review and not needed here.

### 2.2 Localized loads: capping and petals

From the same review: a load over a small central area leaves a global dome with a smaller inner
dome on top. At higher impulse the centre thins and tears, then "caps": a disc leaves and the
plate keeps a central hole whose diameter is proportional to the diameter of the loaded area.
Past capping, radial cracks run out from the hole and the material between them folds back as
petals. Thicker plates under small loaded areas petal instead of capping, and once the loaded
diameter reaches about 0.4 of the plate's, tearing moves to the boundary instead. Rectangular
plates behave in the same form as circular ones. This is the operator's "hole sized to the
explosive vs the wall material": the hole follows the loaded area, the mode follows the
dimensionless impulse, and the plate's strength, thickness and supports decide where the line
between them falls.

The petalling analyses are Wierzbicki (1999) and Lee and Wierzbicki (2005, Part I dishing, Part II
discing and petalling), all bibliographic only. Per the abstract as quoted in a bibliographic
record found by search, Wierzbicki treats petalling under cylindro-conical projectiles and under
a localized explosion as similar modes, coupled through the petal's bent radius. Implementers read
both papers before fixing the petal rule.

### 2.3 Projectiles

Recht and Ipson (1963, bibliographic only) is the classic energy balance for perforation: above a
ballistic-limit speed set by the plate, the projectile leaves with a residual speed; below it, it
stops in or rebounds from the plate. That is the right shape for the game's firearms against walls.
For a spaceship's hull the relevant impacts are hypervelocity micrometeoroids and debris; NASA's
"Handbook for Designing MMOD Protection" (2009, NTRS record 20090010053, distribution PUBLIC) holds
the ballistic-limit equations for those (record found, handbook not read).

### 2.4 Thick plates, brittle materials and running cracks

- **Thick plates.** When a plate is thick compared with the loaded radius, the response is local:
  a crater on the loaded face and, when the compressive pulse reflects from the far face as a
  tension stronger than the material's dynamic tensile ("spall") strength, a layer breaking off
  the far face (spall; scabbing in concrete). Grady (1988) analyses spall strength (bibliographic
  only). By this reasoning (the scan's, not a source's), any hand-carried load on a 175 mm hull
  leaves a crater and perhaps inner spall, not a hole; that is physically right and must be shown
  on screen so it does not read as a bug.
- **Brittle materials** (glass, ceramic, stone, concrete) barely dish: radial cracks run from the
  loaded spot, a cone of crushed material forms, fragments fly. Graphics models start from O'Brien
  and Hodgins' separation tensor (1999, bibliographic only); Pfaff et al. (2014) note that plate
  glass needed time steps down to 2 × 10⁻⁶ s.
- **Running cracks in a stressed skin.** The drum's skin carries hoop stress from air pressure and
  spin at all times. Linear elastic fracture mechanics (Irwin 1957, bibliographic only): a crack
  of half-length a under membrane stress σ grows unstably once its stress intensity, proportional
  to σ√(πa), reaches the material's fracture toughness. So a hole small for its toughness stays a
  leak, while one past the critical size runs until a stiffener or a tougher seam stops it. That
  makes **fracture toughness the property that decides puncture versus unzipping**, makes ribs and
  stringers crack arresters, and costs one comparison per crack tip.

### 2.5 Strain rate and ductility

Steel is stronger at impact rates. NIST's NCSTAR 1-3D (Luecke et al., September 2005) measured
yield and tensile strength, total elongation and strain-rate sensitivity of structural steels at
rates up to about 400 per second, fitted a power law, and compared it with the Cowper-Symonds
form. The Johnson-Cook fracture model (Johnson and Cook 1985, bibliographic only) makes the strain
at fracture depend on strain, strain rate, temperature and pressure, per its title. These are the
numbers a tearing check needs: how far the metal stretches before it parts, at the rate it is
being stretched.

## 3. The candidates

Each: how it works, what it looks like, cost per event at our scale, whether two machines get the
same bits, and fit with the recipe model (damage as a record on a surface that becomes a cut
outline plus a deformation field, regenerated by the patch tree like any cut).

### 3.1 Analytic and empirical plate-response models

**How.** The relations of section 2 map (load, plate, supports, material) to a mode and its sizes.
Membrane strain estimated at the rim of the loaded area and at the panel's supports, compared with
the material's failure strain (raised for strain rate), decides tearing; an energy balance between
the load's work and the plate's bending, stretching and tearing sizes the dish, the petals and the
cracks; the toughness check of 2.4 decides whether cracks run.

**Looks.** As good as the generated geometry: a dished plate with an inner dome, a hole with torn
petals curled back, a tear following a rib line. It gets the trends right (more impulse: deeper
dish, then a cap, then petals, then an edge tear; thicker or tougher: less damage), which is what
a player reads. It cannot produce one unique chaotic tear path; the seed adds believable
irregularity.

**Cost per event.** A few dozen formulas and an outline polygon: microseconds, comfortably under
the 0.5 ms target. **Same bits?** Yes, written in f64 with `libm` and a fixed order; and only the
authority's output is stored. **Fit.** Native: its outputs are exactly an outline, a displacement
field and member states. **Weakness.** Fitted to millimetre-scale mild-steel tests; elsewhere it
extrapolates, so it must be calibrated per material class (3.8) and say when it is extrapolating.
**Open implementations.** Published methods, implemented from the papers.

### 3.2 A support graph and stress solver (NVIDIA Blast, our spike)

**How.** Blast: support chunks exactly cover an asset's volume, and a bond joins neighbours ("A
bond is represented by a surface centroid, an average surface normal, and the surface area");
"Damage behavior is completely defined by user-supplied “shader” functions" that lower bond and
chunk health; bonds at zero break, and island detection on the support graph splits the actor.
Its stress extension solves for bond impulses with linear and angular parts, with separate
tension, compression and shear limits, an iteration budget per frame and warm starting; the
bundled `stress.cpp` is a conjugate-gradient solve on the normal equations (CGNR) over
six-component bond quantities.

**Looks.** Correct-feeling collapse of frames and of pieces cut beforehand; holes are the shapes
of pre-fractured chunks. **Cost.** Per frame, linear in its iteration budget; built for real time.
**Same bits?** Not across machines as shipped: `stress.cpp` chooses a SIMD or a scalar path at run
time from the CPU's SSE, FMA3 and AVX support, and iteration stops at a tolerance (read from the
source; no determinism statement found in the documentation). **Fit.** Members as bonds fit the
rule-made arrays (a member id is a bond); plates as chunks do not fit cuts, since they need volumes
fractured in advance.

**Our spike** has the right shape (graph, two failure stages, bounded cascade, flood fill) and the
wrong load model (2.1 above). The real rung is a **linear-elastic frame solve**, the direct
stiffness method of structural analysis with six degrees of freedom per node, in f64 with a fixed
assembly order, then yield as a plastic hinge (reduced stiffness), break as removal, a bounded
cascade and the existing flood fill. Blast's solver, which works on the same six-component
quantities, is the reference to test it against. A sparse factorization (faer, crates.io "MIT", is
one candidate) gets its own comparison before adoption.

**Open implementations.** Blast SDK (NVIDIA, C++; version 5.0.6 of 29 May 2024 per its changelog;
licence file carries the BSD three-clause terms and "Copyright (c) 2016-2024 NVIDIA Corporation.
All rights reserved."; but its `PACKAGE-INFO.yaml` says "License Type : NVIDIA", which a finding
must settle). blast-stress-solver (Glavin Wiechert, Rust bindings to that solver with optional
rapier integration, crates.io "BSD-3-Clause", 0.4.1 of 2026-04-19); it ships prebuilt backends for
`aarch64-apple-darwin` and `wasm32-unknown-unknown` only and compiles the bundled C++ elsewhere on
Apple and Linux; Windows is not mentioned. Learn from Blast; build our own frame solve.

### 3.3 Thin-shell finite elements with tearing and adaptive remeshing

**How.** Pfaff, Narain, de Joya and O'Brien (SIGGRAPH 2014): a triangle shell with bending and
stretching plasticity, refined where cracks may start or advance and coarsened once stress is
relieved. Fracture is decided per vertex by a "separation strength", the stress relieved by
splitting along the best of 200 sampled planes, against an area toughness (the volume toughness
times the thickness), which unlike O'Brien and Hodgins' separation tensor does not depend on
triangle size; fracture substepping with local virtual physics updates lets several cracks open
per step; defect textures steer cracks.

**Looks.** The best published look for torn metal, paper and rubber and for shattering glass
domes, with undulating tear edges from plasticity at the crack tip. **Cost.** Their Table 1 gives
roughly 10 to 90 seconds per frame at 25 frames per second on a 2011 Xeon X5675; plate glass took
20 hours. **Same bits?** No in practice: remeshing and crack choices flip on tiny differences.
**Fit.** Output is a mesh, which would have to be fitted back into an outline and a field. Right
for studying what tears look like and, scaled down, for a cosmetic transient.

**Open implementations.** ARCSim 0.3.1 (Narain, Samii, Pfaff and O'Brien, C++), the reference
implementation: "This code is made publicly available for non-profit use under the condition that
any publication cite the following two papers." Not an open-source licence: read the paper, do not
use the code.

### 3.4 Ductile fracture for animation, and real-time FEM fracture

O'Brien, Bargteil and Hodgins (SIGGRAPH 2002) extend the 1999 brittle tetrahedral method to plastic
yielding, which "requires only a simple to implement modification that is computationally
inexpensive"; offline. Parker and O'Brien (SCA 2009, best paper) describe a corotational
tetrahedral FEM for deformation and fracture "in a real-time gaming context", shipped on Xbox 360,
PS3 and PC: proof that real-time FEM fracture can ship, running on each client with no shared
outcome. **Same bits?** No. **Fit.** Volumetric tetrahedra, not shells; cosmetic at most. **Open
implementations.** None found; the paper's page lists the engine's commercial uses.

### 3.5 Brittle fracture: boundary elements, Voronoi, fracture modes

- **Boundary elements.** Hahn and Wojtan (SIGGRAPH 2015) track crack fronts on the surface only;
  their 2016 fast approximations report "just over 16 minutes" for one scene and about 22 minutes
  instead of 13 hours for another. Offline. Code: FractureBEM and its replacement FractureRB
  (David Hahn, C++, "GNU GENERAL PUBLIC LICENSE Version 2, June 1991"; no "or later" wording found
  in the README or the source header read).
- **Voronoi pre-fracture.** Cells around seed points, broken along cell faces: cheap, generic
  looking. In this model, a 2-D Voronoi diagram in the pane's (u, v) around the impact point,
  seeded from the record, made by spade (already compiled in): deterministic, and right for glass
  and tile.
- **Fracture modes.** Sellán, Luong, Mattos Da Silva, Ramakrishnan, Yang and Jacobson (SIGGRAPH
  Asia 2022) precompute a shape's lowest-energy fracture modes by a sparsified eigenvalue problem,
  so "any realtime impact can be projected onto our modes to obtain impact-dependent fracture
  patterns without the need for any online crack propagation simulation." The authors' code:
  "This code is released free for academic, non-commercial, non-military use." The method is
  published; bevy_fracture_modes (Thomas Brittain, Rust, "MIT OR Apache-2.0", 0.0.0 of
  2026-09-04, 38 downloads) reimplements it and is too young to judge.
- Glondu, Marchal and Dumont (2013, modal brittle fracture), Müller, Chentanez and Kim (2013,
  real-time fracture with volumetric approximate convex decompositions) and Pauly et al. (2005,
  meshless) are further methods, bibliographic only.

**Fit.** Cosmetic shatter of panes, tiles and masonry kit pieces; the shared outcome stays a hole
outline plus crack polylines.

### 3.6 Continuum damage and the material point method (MPM)

**How.** CD-MPM (Wolper, Fang, Li, Lu, Gao and Jiang, 2019) evolves a continuum damage field with
a phase-field equation on MPM particles and a background grid, "requiring little additional
computational overhead" over plain MPM; AnisoMPM (2020) adds directional damage for wood and
fibre composites. **Looks.** Excellent tearing, crumbling and soft fracture. **Cost.** The grid
must be finer than the plate: three cells across a 6 mm wall means 2 mm cells, about 750,000
cells for one square metre of wall (the scan's arithmetic), per event, on the GPU; fine for one
panel, impossible ship-wide. **Same bits?** No: GPU reductions and atomics vary. **Fit.**
Cosmetic, near the camera, later. **Open implementations.** slosh (Sébastien Crozet, dimforge,
Rust GPU MPM, crates.io "Apache-2.0", 0.10.0 of 2026-11-02; needs the Slang compiler; its README
says its list of MPM uses does not imply slosh implements them); nexus (dimforge, GPU
multiphysics, "MIT OR Apache-2.0", 0.7.0 of 2026-10-11); sparkl (dimforge, Rust MPM, GitHub
"Apache-2.0", last pushed 2024-07-29); Taichi (Python and C++, GitHub "Apache-2.0") as a research
reference.

### 3.7 Position-based dynamics (PBD and XPBD)

**How.** XPBD (Macklin, Müller and Chentanez 2016) adds compliance so stiffness no longer depends
on iteration count and time step, and keeps a total Lagrange multiplier per constraint that
"provides useful information on the total constraint force, and can be used to drive force
dependent effects (e.g.: breakable joints)"; their chain test shows force errors of 6%, 2% and
0.5% at 50, 100 and 1,000 iterations. **Looks.** Good for sheets, flaps and breakable frames;
steel's stiffness needs many substeps. **Same bits?** On the CPU with one binary and a fixed order,
yes; on the GPU, no. **Fit.** The right tool for the cosmetic transient: petals curling back and a
torn sheet settling, started from the record and ending at its shape. **Open implementations.**
PositionBasedDynamics (Jan Bender and contributors, C++, "The MIT License (MIT)", 2.2.0 of
2022-12-13); avian (Joona Aalto, Rust, "MIT OR Apache-2.0", 0.8.0 of 2026-10-20), which replaced
bevy_xpbd ("Deprecated, use `avian3d` instead."); both as references.

### 3.8 Explicit finite elements as an offline calibration tool

OpenCourant (GitHub README): "an open-source explicit finite element solver for simulating
crashes, impacts, explosions, and other highly nonlinear dynamic events. It is the community
continuation of OpenRadioss"; Fortran and C++; reads LS-DYNA input decks; its source has
Johnson-Cook and spalling failure models (`starter/source/materials/fail/johnson_cook/`,
`.../fail/spalling/`); latest build tag 2026-10-11. **Use:** a developer runs representative plates
once, offline (each wall material and thickness, each support spacing, a sweep of impulses and
loaded radii), fits the outcome model's coefficients, and commits them as data with provenance. It
is never linked into the exe. A committed coefficient table is authored data, rebuilt only when
someone reruns the study, so it is not a cache under the no-caches rule.

### 3.9 Proprietary engines: references only

Unreal Engine's Chaos Destruction (its landing page read; the geometry-collection pages render in
the browser and could not be read automatically, so nothing about its internals is claimed here).
Havok: "High-performance CPU based rigid body dynamics, collision detection, and destruction for
games" (its `llms.txt`), licensing not stated there. Neither is open; the open-source rule excludes
them as core technology.

### 3.10 Voxel destruction (Teardown): declined, a negative finding

The operator declined voxels for ships (geometry scan, 3.8). For damage in particular: a grid
imposes its resolution on the hole, and a 6 mm plate is thinner than any practical voxel, so it is
either a slab of voxels or missing; dishing, petals and a tear along a rib cannot be represented.
And sharing it is heavy: Teardown's creator Dennis Gustafsson told 80.lv (17 March 2026) "We knew
from the start that we couldn't synchronize destruction by sending voxel data over the network -
it's simply too much data." Teardown's voxel size was not found in a primary source and is not
claimed. **Do not propose voxels for damage again.**

### 3.11 At a glance

| Technique | Looks | Cost per event | Same bits on two machines | Fits the record | Role |
|---|---|---|---|---|---|
| Plate-response models | right trends, generated detail | microseconds | yes (f64, libm, fixed order) | native | **gameplay outcome** |
| Frame solve on members | correct load paths | milliseconds, local subgraph | yes on the CPU | native (member ids) | **gameplay outcome** |
| Blast stress solver | correct collapse | real time | no (runtime SIMD choice) | members yes, plates no | reference |
| Thin-shell FEM, remeshing | best tearing | 10 to 90 s per frame | no | lossy | study; scaled-down cosmetic |
| Tet FEM fracture | good, volumetric | real time (2009, small) | no | poor | none |
| Boundary elements | best brittle | minutes to hours | no | poor | none |
| Voronoi in (u, v) | generic shards | trivial | yes (seeded) | native | cosmetic panes |
| Fracture modes | impact-dependent shards | trivial at run time | yes on the CPU | fair | later, kit pieces |
| CD-MPM | excellent crumbling | GPU, one panel | no | lossy | 2030 cosmetic |
| XPBD sheets | good flaps | about a millisecond (estimate) | CPU yes | seeded from the record | **cosmetic transient** |
| Explicit FE (OpenCourant) | engineering grade | hours, offline | n/a | n/a | **calibration** |
| Voxels | blocky | n/a | needs lockstep | no | declined |

**Why this is the 2030 answer, not a placeholder.** In a networked world the shared state must be
small, deterministic and decided once; every shipped destruction system read here (Blast's bond
graph, Teardown's determinism, Parker and O'Brien's client-side FEM) separates what everyone must
agree on from what each screen may elaborate. The 2030 change is how much the screen can
elaborate (GPU shells and MPM near the camera), which is exactly the layer this design leaves open.
The analytic outcome model is the authoritative layer of that architecture, not a cheaper stand-in
for a simulation that will never be shared.

## 4. Material properties and open data

| Property | Used for | In the data today | Where to get it |
|---|---|---|---|
| Density | everything | yes | existing data |
| Elastic modulus E | frame stiffness, spall, shells | 3 structural entries | handbooks; Wikidata P5480 (107 items) |
| Poisson's ratio ν | frame and shell stiffness | none | handbooks; Wikidata P5593 (460 items) |
| Yield strength | dimensionless impulse, hinges | 3 entries | NCSTAR 1-3D (steels); Wikidata P5529 (9 items) |
| Ultimate tensile strength | tearing, snapping | most entries | existing data |
| Elongation at break, failure strain | tearing check, petal and crack lengths | none | NCSTAR 1-3D (steels); Wikidata P5811 (13 items) |
| Fracture toughness (metals), fracture energy (brittle) | running cracks, crack lengths | none | no open database found; per-material papers; Charpy energy (in NCSTAR) is only an empirical proxy |
| Strain-rate parameters (Cowper-Symonds D and q, or Johnson-Cook) | strength and failure at impact rates | none | NCSTAR 1-3D (structural steels); Johnson and Cook 1985 (three metals, paywalled) |
| Spall strength | thick plates, brittle far faces | none | Grady 1988 and per-material papers |

Sources assessed:

- **NIST NCSTAR 1-3D**, "Mechanical Properties of Structural Steels" (Luecke, McColskey, McCowan,
  Banovic, Fields, Foecke, Siewert and Gayle, September 2005): yield and tensile strength, total
  elongation and strain-rate sensitivity up to about 400 per second, Charpy impact energy, for the
  World Trade Center investigation's structural steels. A US Government work; a search of its text
  found no copyright notice. The best open source found for steel at impact rates.
- **Wikidata**: "All structured data (i.e. the main, Property, Lexeme, and EntitySchema
  namespaces) is released into the public domain under Creative Commons Zero." It has the
  properties but almost no values (the counts above, by SPARQL on 2026-12-14), and no fracture
  toughness property was found. A negative finding: not a usable source today.
- **Materials Project**: a search reports its legacy terms page as Creative Commons Attribution 4.0
  (page not read); its elastic constants are computed by density functional theory for ideal
  crystals; it has no yield, ductility or toughness for engineering alloys. Low value here.
- **MIL-HDBK-5J** (31 January 2003; a later notice found by search cancels it and names MMPDS as a
  replacement): historically the open US source for aerospace metals. Its distribution statement
  could not be checked (everyspec.com refused automated reading). **MMPDS** is sold (an SAE listing
  was found). **MatWeb** is proprietary; its robots.txt states "Content-Signal:
  search=yes,ai-train=no,use=reference"; its terms were not read. None is a source for shipped data.
- **Papers.** Johnson and Cook's tables and similar are numeric facts; whether copying values from
  a paywalled paper into an AGPL data file is fine is a legal question for a dated finding, per
  CLAUDE.md, before any such value ships.

**The gap, plainly.** For every material a wall or hull can be made of, the game lacks elongation
at break, fracture toughness, Poisson's ratio, strain-rate parameters and spall strength, and lacks
the hull steel itself. No open database supplies toughness. Proposal: new columns with a source and
date on every value, following the pattern of `2026-12-08-items/materials.md`; NCSTAR first for
steels; a finding on taking values from papers; a plain "estimated" marker where a value is a
class estimate rather than a measurement.

## 5. Open implementations

| Name | Publisher | Language | Licence (its own words) | Latest seen | Use here |
|---|---|---|---|---|---|
| Blast SDK | NVIDIA | C++ | BSD three-clause text, "Copyright (c) 2016-2024 NVIDIA Corporation. All rights reserved."; `PACKAGE-INFO.yaml`: "License Type : NVIDIA" | 5.0.6, 29 May 2024 | learn from |
| blast-stress-solver | Glavin Wiechert | Rust bindings, C++ | "BSD-3-Clause" (crates.io) | 0.4.1, 2026-04-19 | compare against |
| PhysX (GPU FEM cloth) | NVIDIA | C++, CUDA | `physx/`: "Apache License 2.0" (README); licence file "Apache License Version 2.0, January 2004" | 5.13.0 (`version.txt`) | reference only (CUDA) |
| ARCSim | Narain, Samii, Pfaff, O'Brien | C++ | "publicly available for non-profit use" (page) | 0.3.1 | not open: paper only |
| FractureRB | David Hahn | C++ | "GNU GENERAL PUBLIC LICENSE Version 2, June 1991" | pushed 2025-03-24 | learn from |
| fracture-modes | Sellán et al. | Python | "free for academic, non-commercial, non-military use" (README) | pushed 2022-12-20 | not open: paper only |
| bevy_fracture_modes | Thomas Brittain | Rust | "MIT OR Apache-2.0" (crates.io) | 0.0.0, 2026-09-04 | watch |
| fracture-graph | peakoshi | Rust | "MIT OR Apache-2.0" (crates.io) | 0.1.0, 2026-12-04 (2 downloads) | watch |
| slosh | Sébastien Crozet (dimforge) | Rust, GPU | "Apache-2.0" (crates.io) | 0.10.0, 2026-11-02 | later cosmetic |
| nexus | Sébastien Crozet (dimforge) | Rust, GPU | "MIT OR Apache-2.0" (crates.io) | 0.7.0, 2026-10-11 | later cosmetic |
| sparkl | dimforge | Rust | "Apache-2.0" (GitHub) | pushed 2024-07-29 | superseded in practice |
| PositionBasedDynamics | Jan Bender and contributors | C++ | "The MIT License (MIT)" | 2.2.0, 2022-12-13 | XPBD reference |
| avian | Joona Aalto | Rust | "MIT OR Apache-2.0" (crates.io) | 0.8.0, 2026-10-20 | reference |
| rapier3d | Sébastien Crozet (dimforge) | Rust | "Apache-2.0" (crates.io) | 0.36.1, 2026-10-10 (the project holds 0.22) | debris bodies |
| spade | Stefan Altmayer | Rust | "MIT OR Apache-2.0" (crates.io) | 2.15.1, 2026-03-24 (compiled in) | hole outlines, Voronoi |
| faer | Sarah Quiñones | Rust | "MIT" (crates.io) | 0.24.4, 2026-06-24 | frame-solve candidate |
| OpenCourant | OpenCourant community | Fortran, C++ | "GNU AFFERO GENERAL PUBLIC LICENSE", "Version 3, 19 November 2007" | build tag 2026-10-11 | offline calibration |
| Taichi | Taichi developers | Python, C++ | "Apache-2.0" (GitHub) | pushed 2026-10-05 | research reference |

## 6. Recommendation (proposal)

### 6.1 Two layers

| Layer | What it holds | Where it runs | Shared? |
|---|---|---|---|
| Outcome | mode, hole outline, displacement field, member states, crack polylines, seed | the authority (the server, or the local game offline), once per event | yes: the record |
| Looks | sparks, dust, shards, a short sheet simulation as petals fold, smoke | each machine, near its camera | never |

The record is the truth. Clients never re-run the outcome model; they regenerate geometry from the
record. Cosmetic simulation may differ between screens but always ends at the record's shape, so
no screen contradicts the shared state.

### 6.2 The record

An illustrative sketch, not a schema:

```ron
(
    id: "dmg-000731",
    on: "deck-3/bulkhead-12",             // a surface id from the recipe
    at: (u_mm: 1250, v_mm: 880),          // centre in the surface's own (u, v)
    load: Blast(item: "breach-charge-a"), // impulse and loaded radius live in the item's data
    plate: (material: "steel_bulkhead", thickness_mm: 8, panel: (b_mm: 600, l_mm: 2400), edge: Welded),
    outcome: (
        model: "plate-v1",                // the model that decided it; never re-run on old records
        mode: Petals(count: 5),
        hole: [(u_mm: 1310, v_mm: 880), (u_mm: 1290, v_mm: 921) /* ... */],
        dish: (depth_mm: 41, radius_mm: 300, inner_depth_mm: 17, inner_radius_mm: 90),
        petals: [(deg_x10: 0, length_mm: 64, fold_deg_x10: 1150) /* one per petal */],
        cracks: [],
        members: [(id: "deck-3/stiffeners/41", state: Bent(capacity_pct: 62))],
        extrapolated: false,
        seed: 0x5f3a91c2,
    ),
)
(
    id: "patch-000732",
    repairs: "dmg-000731",
    kind: WeldedPlate(material: "steel_bulkhead", thickness_mm: 10),
    outline: [/* covers the hole with an overlap */],
    weld: (kind: "fillet", quality_pct: 85),
)
```

Every number in the outcome is an integer (millimetres, tenths of a degree, percent), so a record
hashes to the same bytes everywhere and survives a Notepad edit. Records live in the ship's or
home's state file, beside the recipe, never in the recipe: the design stays the design, the damage
is what happened to this copy of it.

### 6.3 The outcome model, step by step

1. **Load.** An impulse and loaded radius from the item's data; a projectile's mass, speed,
   diameter and nose shape; or a crush energy. Items hold tuned values, never a charge recipe.
2. **Plate.** Material, thickness and the panel between supports, all known from the recipe: the
   rib and stringer arrays give the panel's edges and their kind (welded, bolted, free).
3. **Regime.** Thin (membrane and bending) or thick (local), from the thickness against the panel
   span and the loaded radius.
4. **Thin ductile.** The dimensionless impulse gives the Mode I dish (2.1) and the inner dome for a
   localized load (2.2). Membrane strain at the loaded rim and at the supports, against the
   failure strain raised for strain rate, picks the mode: dish only; cap (a hole about the loaded
   diameter, scaled by a calibrated material factor); petals (count from the energy minimum,
   lengths where the tearing energy runs out); boundary tear along the panel edges (welded edges
   tear first, 2.1); or shear plug. Coefficients come from calibration (3.8).
5. **Thin brittle.** Radial crack count and lengths from the load's energy against fracture
   energy, a crushed disc at the centre, and, above a threshold, the whole pane shattered into
   seeded Voronoi cells in (u, v).
6. **Thick.** A crater on the loaded face; inner spall when the reflected tension passes spall
   strength; a hole only if the projectile's or load's energy perforates (2.3).
7. **Running cracks.** Each crack tip is checked against toughness under the panel's working
   membrane stress (hoop stress from pressure and spin); a running crack extends to the next
   stiffener or seam, which can arrest it (2.4).
8. **Members.** A rib or stringer whose axis crosses the hole is cut at the crossings; one inside
   the dish beyond yield strain is stored as bent, with reduced capacity. Both feed the frame solve
   (6.5).
9. **Extrapolation flag.** Set when the plate, material or load lies outside the calibrated range,
   shown in the inspection panel.

The model is pure f64 with `libm`, iterates in id order, and draws all irregularity from the
record's seed, so golden-record tests can demand identical bytes on the desktop and the relay
build.

### 6.4 From record to triangles

The patch tree treats the hole outline exactly like a cut: patches it touches are triangulated by
spade's constrained Delaunay triangulation, so the edge is exact at every depth. The displacement
field (dish, inner dome) is evaluated in f64 at each vertex, and its curvature joins the screen
error so a dished plate refines where it bends. The plate's thickness becomes visible at the hole:
the rim gets a torn edge (a strip with seeded jaggedness on the scale of the thickness). Each
petal is a small generated surface (the plate's thickness swept along a curl set by its fold
angle). Cut members end in torn stubs; bent members follow the same field. A record dirties only
the patches under its outline's bounding rectangle, through the geometry scan's dependency map
(its 4.4), and editing a record in Notepad reloads like editing a cut.

### 6.5 Members, collapse and debris

The arrays that place ribs, stringers and trusses also generate the node-beam graph (nodes at
crossings, members carrying their kit's section and material), so the June plan's Layer 2 comes
from the same recipes as the geometry. After an event, cut members are removed and bent ones
weakened; the frame solve finds new utilizations, yields and breaks cascade within a bounded number
of passes (which may play out over several frames as a visible collapse), and the existing flood
fill finds islands. Islands above a mass threshold (data) become gameplay rigid bodies in rapier,
which finally gives `PhysicsWorld` a user, synced at the low state rate like other moving bodies;
smaller pieces are cosmetic. The record stores the final member states, so clients never repeat
the solve.

### 6.6 Air

The hole's area (and each running crack's opening) replaces the room's fixed leak fraction with
flow through an opening: choked orifice flow at a pressure ratio like 1 atmosphere to vacuum. That
is a change to `atmosphere.rs` (one more input per breach), and rooms re-detect as the June plan
says. A patch record closes the area again.

### 6.7 Local cosmetic detail

On each machine, near the camera: sparks, dust, fragments, smoke under the fire-props budgets; for
petals and torn sheets, a short XPBD sheet simulation on the hole's neighbourhood, started from the
undamaged plate, driven toward the record's final shape and frozen into it after about a second.
Far away, the record's shape appears directly. This is the layer where the 2030 techniques arrive
(GPU shell FEM or MPM where the device has compute shaders), under the hardware-notice rule: a
device that cannot run it says so and shows the record's shape.

### 6.8 Saving, syncing and repairing

- **Save:** records and patches in the state file, in RON, by id and content hash; nothing
  generated is saved.
- **Sync:** the authority sends a record once per event (typically a few hundred bytes, under
  1 KB); clients regenerate. Records arriving in id order rebuild byte-identical geometry.
- **Repair:** a patch record (a welded plate of a chosen material and thickness covering the hole)
  restores the seal and most of the strength; a later event on a patched area sees the weld as a
  seam, which tears first (2.1: welded edges tear before clamped ones). Repair history stays
  visible.
- **Many hits:** above a count per region, overlapping records merge into one outline (a 2-D
  polygon union, its library chosen in its own comparison).

### 6.9 Two modes

**Full realism** (as above) and **simplified**, a world rule chosen by the server like the
simplified vitals: the same record, but a round hole of the same area, no petals, no running
cracks, members cut only inside the hole, fewer debris bodies. Separately, each player's graphics
setting chooses how much cosmetic detail they see, saying what it changes and costs (per the
graphics-settings rule); it never changes the shared outcome.

### 6.10 Budgets (targets to measure, not readings)

| Item | Target |
|---|---|
| Outcome model, one event, on the authority | under 0.5 ms CPU |
| Frame solve and cascade, one event, local subgraph up to 2,000 members | under 5 ms CPU on a worker |
| Regeneration after an event | the patch tree's own 4 ms worker deadline; hole on screen within 100 ms |
| Network per event | one record, under 1 KB; a repair under 200 bytes; nothing per frame |
| Gameplay debris | islands above the mass threshold, at most 16 live at first (data), low state rate |
| Cosmetic per frame | sparks, dust, shards under 0.5 ms GPU; sheet transient under 1.5 ms CPU, at most 2 at once, about 1 s each |
| Memory | about 1 KB per record; a few thousand triangles per regenerated hole |

### 6.11 The rungs, in order

1. **Records and holes on one surface.** Built on the geometry scan's first rung (surfaces through
   the patch tree); interior walls follow when they become surfaces. The record type, a dev verb to
   place an impulse, the dish and capping modes, the hole as a cut, area-based air leak, save and
   reload, live reload on edit. Tests: one record regenerates byte-identical patches; the leak
   scales with the outline's area; a record survives a round trip through its text.
2. **Material columns with sources.** Elongation, toughness or fracture energy, Poisson's ratio,
   strain-rate parameters and spall strength on every wall and hull material, the hull steel
   entry, `just validate-data` checks.
3. **The full outcome model.** Petals, boundary tears along support lines, shear plugs, brittle
   cracks and seeded Voronoi shatter, thick-plate craters and spall, running cracks with
   stiffeners as arresters, the extrapolation flag; a calibration rig with golden records.
4. **Members.** Arrays generate the graph; damage cuts and bends members; the direct stiffness
   frame solve in f64 replaces the hop heuristic (the spike's tests stay as the contract); islands
   become rapier bodies; the debris cap and the gameplay or cosmetic split.
5. **Projectiles and repair.** Ballistic-limit perforation for the weapons' projectiles; patch
   records and welding; micrometeoroids as a later load kind.
6. **Offline calibration.** OpenCourant runs per material class; coefficient tables committed with
   provenance; the tool's dated finding.
7. **Cosmetic transient.** XPBD sheets near the camera; later a GPU shell or MPM path with the
   hardware notice.

Each is a rung of the real thing: the record and its regeneration path are never thrown away, the
outcome model only gains modes, and the solver upgrade replaces one function.

### 6.12 In the app and in Notepad

By the GUI-first rule the build editor or the Dev page should show the records on a surface (the
outline highlighted, the mode, the inputs, the extrapolated flag), place a test event, add a patch
and delete a record, with the same verbs on the console; until built, the gap goes in
`docs/design/in-app-ops.md`. By the moddable rule, records, coefficients, material values and each
item's impulse and loaded radius are all in text files Notepad can edit and the game reloads.

## 7. Risks, and what to measure first

- **Extrapolation.** The fits are mostly mild steel a few millimetres thick; the hull, aluminium,
  composites and wood need calibration, and until then the flag must show.
- **Expectations.** A hand-carried load on a 175 mm hull should make a crater, not a hole. Right,
  but surprising: the inspection panel must say why (plate thickness, mode).
- **Solver scale.** A drum has thousands of ribs; the frame solve must work on a local subgraph
  with the rest as boundary conditions, and that cut can distort load paths.
- **Many overlapping records** on one wall; the merge rule and its polygon union need a pick.
- **Crack lines crossing patch borders** at different depths must split shared edges alike (the
  geometry scan's risk applies to every hole edge).
- **Air** is a fixed-rate blend today; orifice flow is new work in `atmosphere.rs`.
- **rapier** is held at 0.22 and dormant; debris bodies wake it, so its upgrade question returns.
- **Doc drift.** If adopted, `construction-architecture.md` section (c) needs a dated update (damage
  cuts replace the SDF brush; the frame solve replaces the routing heuristic).

Measure first: outcome time and record size per event; event to visible hole; byte equality of
golden records on the desktop and the relay build; frame-solve time at 500, 2,000 and 10,000
members.

## 8. Licences at a glance

| Item | Licence (its own words) | Status for this project |
|---|---|---|
| Blast SDK | BSD three-clause text; `PACKAGE-INFO.yaml` "License Type : NVIDIA" | likely compatible; the mismatch needs a finding |
| blast-stress-solver | "BSD-3-Clause" | as Blast |
| PhysX | "Apache License 2.0" | compatible reading; CUDA-only parts unusable |
| ARCSim | "publicly available for non-profit use" | not open source: avoid code |
| fracture-modes | "free for academic, non-commercial, non-military use" | not open source: avoid code |
| FractureRB | "GNU GENERAL PUBLIC LICENSE Version 2, June 1991" | GPL-2.0-only cannot combine with AGPL-3.0 unless "or later" applies: learn from, never link |
| OpenCourant | "GNU AFFERO GENERAL PUBLIC LICENSE", "Version 3, 19 November 2007" | same family as the project; a separate offline tool anyway |
| Rust crates named | "MIT", "Apache-2.0", "MIT OR Apache-2.0", "BSD-3-Clause" | usually read as compatible with AGPL-3.0-or-later; each adoption gets its finding |
| Yuen et al. 2017 manuscript | CC BY-NC-ND 4.0 (repository notice) | cited and summarized, not copied |
| Wikidata | CC0 | free to use, but nearly empty for these properties |
| NCSTAR 1-3D | US Government work, no copyright notice found | the best open steel source; confirm in the finding |

**Nothing recommended is blocked by its licence.** The recommended path implements published
methods and uses compiled-in or permissive crates; the non-open codes (ARCSim, fracture-modes) and
the GPL-2.0 code are read, never used.

## 9. What was verified, and what was not

**Read on 2026-12-14:** the Blast licence file, PhysX README licence lines, `PACKAGE-INFO.yaml`,
Blast's changelog, introduction and stress-solver pages; the bundled `stress.cpp` (CGNR, runtime
SIMD choice) inside the blast-stress-solver crate, extracted to the scratchpad, never run, then
deleted; the ARCSim page; the Pfaff et al. 2014 paper (fracture criterion, Table 1, glass time
step); the O'Brien 2002 and Parker and O'Brien 2009 pages; the Hahn and Wojtan pages, repositories
and 2016 paper's timings; the fracture-modes README and the Breaking Good abstract; the Yuen et al.
2017 review; NCSTAR 1-3D's abstract and strain-rate sections; the XPBD paper; the CD-MPM and
AnisoMPM abstracts; OpenCourant's README, licence, release list and code paths; every crates.io
record listed; Wikidata's licensing page and property counts; the 80.lv interview; Havok's
`llms.txt`; the Chaos landing page; the NTRS record; the project files in the sources.

**Bibliographic only:** Nurick and Martin 1989 (both parts); Menkes and Opat 1973;
Teeling-Smith and Nurick 1991; Nurick and Shave 1996; Nurick, Gelman and Marshall 1996;
Wierzbicki 1999; Lee and Wierzbicki 2005 (both parts); Recht and Ipson 1963; Johnson and Cook
1985; Grady 1988; Irwin 1957; O'Brien and Hodgins 1999; Müller, Chentanez and Kim 2013; Glondu et
al. 2013; Pauly et al. 2005; Jones, Structural Impact.

**Could not verify:** Chaos internals (pages render client-side); the Materials Project terms
(search summary only); MIL-HDBK-5J's distribution statement (everyspec.com refused); MatWeb's
terms; Teardown's voxel size; whether FractureRB may be used under a later GPL; Windows support of
blast-stress-solver; any timing for XPBD at steel stiffness (the "about a millisecond" in 3.11 is
an estimate). Every budget in 6.10 is a target, not a reading.

## Sources

All read 2026-12-14 unless marked.

- Yuen, Nurick, Langdon, Iyer, "Deformation of thin plates subjected to impulsive load: Part III,
  an update 25 years on", Int. J. Impact Eng. 107 (2017) 108-117, DOI 10.1016/j.ijimpeng.2016.06.010;
  accepted manuscript, https://eprints.whiterose.ac.uk/159056/
- Nurick, Martin, "Deformation of thin plates subjected to impulsive loading: a review", Parts I and
  II, Int. J. Impact Eng. 8 (1989) 159-170 and 171-186, DOIs 10.1016/0734-743X(89)90014-6 and
  10.1016/0734-743X(89)90015-8 (bibliographic only).
- Menkes, Opat, "Broken beams", Experimental Mechanics 13 (1973) 480-486, DOI 10.1007/BF02322734
  (bibliographic only).
- Teeling-Smith, Nurick, Int. J. Impact Eng. 11 (1991) 77-91, DOI 10.1016/0734-743X(91)90032-B;
  Nurick, Shave, 18 (1996) 99-116, DOI 10.1016/0734-743X(95)00018-2; Nurick, Gelman, Marshall,
  18 (1996) 803-827, DOI 10.1016/S0734-743X(96)00026-7 (bibliographic only).
- Wierzbicki, "Petalling of plates under explosive and impact loading", Int. J. Impact Eng. 22
  (1999) 935-954, DOI 10.1016/S0734-743X(99)00028-7; Lee, Wierzbicki, "Fracture prediction of thin
  plates under localized impulsive loading", Parts I and II, 31 (2005) 1253-1276 and 1277-1308,
  DOIs 10.1016/j.ijimpeng.2004.07.010 and .011 (bibliographic only).
- Recht, Ipson, "Ballistic Perforation Dynamics", J. Appl. Mech. 30 (1963) 384-390,
  DOI 10.1115/1.3636566 (bibliographic only).
- Arnold, Christiansen et al., "Handbook for Designing MMOD Protection", NASA, 2009, NTRS
  20090010053, https://ntrs.nasa.gov/citations/20090010053 (record only).
- Grady, "The spall strength of condensed matter", J. Mech. Phys. Solids 36 (1988) 353-384,
  DOI 10.1016/0022-5096(88)90015-4 (bibliographic only).
- Irwin, "Analysis of Stresses and Strains Near the End of a Crack Traversing a Plate", J. Appl.
  Mech. 24 (1957) 361-364, DOI 10.1115/1.4011547 (bibliographic only).
- Johnson, Cook, "Fracture characteristics of three metals subjected to various strains, strain
  rates, temperatures and pressures", Eng. Fract. Mech. 21 (1985) 31-48,
  DOI 10.1016/0013-7944(85)90052-9 (bibliographic only).
- Luecke et al., NIST NCSTAR 1-3D, "Mechanical Properties of Structural Steels", September 2005,
  https://nvlpubs.nist.gov/nistpubs/Legacy/NCSTAR/ncstar1-3d.pdf
- Jones, "Structural Impact", Cambridge University Press, 1989 (bibliographic only, through its
  reviews).
- Pfaff, Narain, de Joya, O'Brien, "Adaptive Tearing and Cracking of Thin Sheets", ACM TOG 33(4)
  110 (2014), https://objf.ai/papers/Pfaff-ATC-2014-07/ and its PDF; ARCSim page,
  https://objf.ai/resources/ARCSim/
- O'Brien, Bargteil, Hodgins, "Graphical Modeling and Animation of Ductile Fracture", SIGGRAPH
  2002, DOI 10.1145/566570.566579, https://objf.ai/papers/Obrien-GMA-2002-08/; O'Brien, Hodgins,
  "Graphical modeling and animation of brittle fracture", SIGGRAPH 1999, DOI 10.1145/311535.311550
  (bibliographic only).
- Parker, O'Brien, "Real-Time Deformation and Fracture in a Game Environment", SCA 2009,
  https://objf.ai/papers/Parker-RTD-2009-08/
- Hahn, Wojtan, SIGGRAPH 2015 and 2016 project pages, https://pub.ista.ac.at/~wojtan/projects/2015_Hahn_HRBFwBE/,
  https://pub.ista.ac.at/~wojtan/projects/2016_Hahn_FastFracture/ (and the 2016 paper's PDF);
  https://github.com/david-hahn/FractureBEM, https://github.com/david-hahn/FractureRB (licence files).
- Sellán et al., "Breaking Good: Fracture Modes for Realtime Destruction", arXiv 2111.05249,
  https://arxiv.org/abs/2111.05249; README, https://github.com/sgsellan/fracture-modes
- Glondu, Marchal, Dumont, IEEE TVCG 19 (2013) 201-209, DOI 10.1109/TVCG.2012.121; Müller,
  Chentanez, Kim, ACM TOG 32 (2013), DOI 10.1145/2461912.2461934; Pauly et al., ACM TOG 24 (2005)
  957-964, DOI 10.1145/1073204.1073296 (all bibliographic only).
- Wolper et al., "CD-MPM", ACM TOG 38 (2019), DOI 10.1145/3306346.3322949; "AnisoMPM", ACM TOG 39
  (2020), DOI 10.1145/3386569.3392428 (abstracts through the Semantic Scholar API).
- Macklin, Müller, Chentanez, "XPBD: Position-Based Simulation of Compliant Constrained Dynamics",
  MIG 2016, DOI 10.1145/2994258.2994272; PDF, https://matthias-research.github.io/pages/publications/XPBD.pdf
- NVIDIA PhysX repository (README, root and `physx/` licences, `blast/` folder, `VERSION.md`,
  `PACKAGE-INFO.yaml`, `PACKAGE-LICENSES/blast-sdk-LICENSE.md`), https://github.com/NVIDIA-Omniverse/PhysX;
  Blast documentation, https://nvidia-omniverse.github.io/PhysX/blast/index.html, its introduction,
  stress-solver page and changelog.
- blast-stress-solver crate 0.4.1 (README, `build.rs`, bundled `stress.cpp`), https://crates.io/crates/blast-stress-solver
- OpenCourant README, licence, `RELEASES.md`, releases, https://github.com/OpenCourant/OpenCourant
- crates.io records: slosh3d, nexus3d, avian3d, bevy_xpbd_3d, rapier3d, parry3d, spade, faer,
  libm, fenris, femto, bevy_fracture_modes, fracture-graph, https://crates.io/api/v1/crates/<name>;
  slosh README, https://github.com/dimforge/slosh; GitHub records for sparkl, Taichi and
  PositionBasedDynamics (licence file).
- Gustafsson interview, 80.lv, 17 March 2026,
  https://80.lv/articles/teardown-developer-breaks-down-multiplayer-and-voxel-destruction-tech
- Havok, https://www.havok.com/llms.txt; Unreal Engine Chaos Destruction landing page,
  https://dev.epicgames.com/documentation/en-us/unreal-engine/chaos-destruction-in-unreal-engine
- Wikidata licensing, https://www.wikidata.org/wiki/Wikidata:Licensing; property search and
  SPARQL counts, https://query.wikidata.org/
- Materials Project and MIL-HDBK-5J: search results only (legacy.materialsproject.org/terms;
  everyspec.com refused); MatWeb robots.txt, https://www.matweb.com/robots.txt
- Project files: `docs/design/construction-architecture.md` (a, c, e, f); the
  [geometry scan](../2026-12-12-ship-geometry/README.md); `crates/humanity-systems/src/construction/solver.rs`,
  `structural.rs`, `atmosphere.rs`; `data/blueprints/materials.ron`, `wall_materials.ron`;
  `data/materials.csv`; `data/chemistry/alloys.csv`; `docs/design/mothership-master-plan.md`;
  `docs/reference/research/2026-11-13-mothership-sizes/F-structure-and-shielding.md`; `Cargo.toml`;
  `Cargo.lock`.
