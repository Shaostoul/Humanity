# Planet terrain: from a planet file to the ground under your feet

<!-- planned files: data/maps/packs.ron -->

**Status (2026-12-11):** built. The chunked level-of-detail ground shipped 2026-07-11 (54 m
triangles), the 1 m ladder with the streamed tile tier in v0.875, the one shared height formula
on 2026-10-05 (BUG-156), the whole-Earth map packs (rung 2) and their road beds, building pads and
full detail near the camera (rung 2b) on 2026-11-09, the tree card floor on 2026-11-14 (BUG-301).
Planned: the rest of the whole-Earth rungs (the planet build, the downloader, a base layer that
replaces the shipped grids), voxel cliffs and caves. Dormant: the far tree sheet (default off; see
[planet-vegetation.md](planet-vegetation.md)) and `ElevationSource::Noise` (only tests use it).
**Code:** `crates/humanity-terrain/src/` (`planet_chunks.rs`, `drawn_surface.rs`, `planet_surface.rs`,
`planet_heightmap.rs`, `procedural_heightmap.rs`, `terrain_tiles.rs`, `water_patches.rs`,
`map_*.rs`, `map_build/`), driven by `src/engine/frame_sky_body.rs`; uploaded by
`src/renderer/patch_arena.rs`. **Data:** `data/planets/*.ron` and the `.bin` grids beside them,
`data/maps/levels.ron`, `data/maps/places.ron`, `data/maps/packs/*.hmpack`, `data/maps/packs.json`.
**Related:** [the crate card](../crates/humanity-terrain.md),
[whole-earth-maps.md](whole-earth-maps.md), [planet-vegetation.md](planet-vegetation.md),
[terrain-draw-batching.md](terrain-draw-batching.md), [terrain-detail.md](terrain-detail.md),
[voxel-terrain.md](voxel-terrain.md), [ocean.md](ocean.md),
[adding-planets-celestial.md](../dev/adding-planets-celestial.md),
[renderer.md](../ai/renderer.md).

## 1. What it is for

Every planet you can stand on is drawn from a small data file and a few grids of numbers, at a
detail that follows the camera: a whole continent from orbit, 0.4 m triangles at your feet. The
same numbers decide where your feet, the grass, the trees and anything you build stand, so what you
see and what you walk on can never disagree. Inside an installed map pack the real survey heights,
coastline, roads and buildings take over from the coarse grid.

The pipeline is pure data and maths in the terrain crate (no GPU), so the relay build compiles it,
tests run it headless, and the renderer only uploads what it hands over. The crate card's Rules
section is the short list of what must stay true; this document is the long version.

## 2. How it works

### 2.1 Two ways to draw a planet

A body with a `data/planets/<id>.ron` is drawn one of two ways, chosen each frame in
`src/engine/frame_sky_body.rs` (`run`):

- **The uniform sphere** (`planet_surface::build_surface_mesh`): the whole icosphere subdivided to
  one level chosen by the body's size on screen (`planet::lod_level_for_pixels`, Settings "Planets
  seen from space"). Flat-shaded faces, colour packed into the UV channel. Right for a body in the
  sky; useless for standing on (level 9 still has 13 km edges).
- **The chunked ground** (`planet_chunks`): a tree of small patches that refines only near the
  camera. It takes over when Settings "Ground detail around you" (`planet_chunked`, on by default)
  is on, the body has a height grid, and either its disc is wider than `px_per_level * 2^7` pixels
  (1,280 px at the default 10, `CHUNK_ACTIVATION_LADDER_LEVEL` 8) or the camera is within 1.5
  radii of its centre. Until the patches cover the whole visible surface (`Selection::fully_covered`)
  the uniform sphere keeps drawing, so the planet never blinks out.

### 2.2 The patch tree

The tree's roots are the 20 faces of an icosahedron. Each patch splits into four by normalized
edge midpoints, and its identity is a `PatchId` (face, depth, and a 64-bit path, 2 bits a level).
Each patch is a triangular grid of 16 segments a side (`PATCH_TESS`): 153 height samples, 256
triangles. On Earth one root edge spans 7,054 km, halved at each depth:

| Depth | Patch edge | Triangle edge | When it is reached |
|---|---|---|---|
| 9 | 13.8 km | 861 m | the tile tier starts being read (`TILE_MIN_DEPTH`) |
| 13 | 861 m | 54 m | the cap with no tile tier (`MAX_PATCH_DEPTH`) |
| 15 | 215 m | 13 m | trees appear as cards (`TREE_MIN_DEPTH`) |
| 20 | 6.7 m | 0.42 m | the cap with the tile tier, or inside a map pack near the camera (`TILE_MAX_PATCH_DEPTH`) |

`ChunkParams::max_depth_for` gives one patch its cap: 20 with the tile tier installed, else 13;
raised to `DeepTiles::max_depth` (20) for patches inside an installed map pack's tile within
`pack_detail.within_m` (100 m) of the camera; and raised to 15 within the tree card distance by
`tree_card_stage::CardFloor` (on a breathable body with the forest slider above zero), so the card
stage exists without the tile tier.

### 2.3 Choosing the patches each frame

`planet_chunks::select_patches_sticky` is a pure function: camera, frustum and "which patches are
built" in, a draw list and a build wish list out. In order:

1. Push the 20 roots that survive the two culls: the **horizon cull** (`horizon_culled`: a patch
   wholly behind the planet's limb costs nothing) and the **frustum cull** (planes moved into the
   planet's local frame). Built patches cull with their measured radial band; unbuilt ones with the
   planet-wide band or their parent's, padded 60 m.
2. Pop the patch with the largest **screen error** (its vertex spacing over its distance, in pixels,
   `screen_error_px`). It wants to split when the error exceeds the split threshold (Settings
   "Terrain sharpness", `terrain_split_px`, default 4) times 1.15, or times 0.7 if its children were
   drawn last frame. That hysteresis stops boundary patches flipping every frame.
3. **Restricted descent:** a patch splits only when every visible child is already built. Otherwise
   it requests the missing children and draws itself. The tree refines over a few frames with no
   holes.
4. **The leaf budget** (Settings "Ground pieces kept at once", `terrain_patch_budget`, default
   3,072) is checked before any request, so a saturated view converges to a fixed point instead of
   commissioning builds it can never draw; a split drawn last frame may run 5% over.
5. **Prefetch:** a patch above 0.55 of the threshold gets its children built early (at most
   `MAX_PREFETCH_REQUESTS`, 12), so camera motion crosses into meshes already there.
6. The wish list is sorted worst error first and capped at `MAX_BUILD_REQUESTS` (96). It is rebuilt
   every frame, so there is no queue to go stale.

While the camera is parked in surface mode and nothing changed (no builds, evictions, tile
arrivals or setting changes), the last selection is used again instead of a fresh walk of some
30,000 nodes (`selection_kept`). That is a reuse kept across frames, so the Dev page's "turn off all
reuse" switch disables it.

### 2.4 Building a patch

Builds run in `frame_sky_body.rs`: up to Settings "Terrain stream speed"
(`terrain_builds_per_frame`, default 64, shared by every body this frame) on a scoped burst of
worker threads (cores minus two), stopping at a 4 ms deadline after each worker's first build. Each
calls `planet_chunks::build_patch_mesh_at_density`:

1. **The lattice.** The 153 sample directions come from `map_tiles::lattice_from_corners`: four
   rounds of the tree's own normalized-midpoint subdivision, so a patch's vertices are exactly the
   corners of its depth+4 descendants and a map tile's height sample is a vertex, never a blend.
   Border directions are bit-identical between neighbours.
2. **The height**, per vertex, from `drawn_elevation_at_depth` (section 2.5).
3. **The position:** radius from `planet_surface::displaced_radius_f64` (or `_true` in bathymetric
   mode, where the ocean mask lets the seabed be real geometry), computed in f64, then stored as an
   f32 offset from the patch's f64 **anchor** (its centre direction times the radius). Offsets are
   a few kilometres at most, so f32 is sub-millimetre there.
4. **Shading:** smooth per-vertex normals (so quantization ledges melt), per-face colour from the
   real albedo grid where the planet has one (Earth: NASA Blue Marble) or the elevation and latitude
   band classifier, darkened by slope. The colour rides a flat-interpolated channel from the first
   vertex of each face, which lets faces share vertices (`emit_shared_grid_faces`, draw-batching
   increment 3).
5. **Skirts:** a vertical apron from every border edge, 15% of the patch edge deep (20 m to 80 km),
   which hides the crack where a neighbour of another depth disagrees.
6. **Tree cards** at depth 15 and deeper, appended last so the GPU card cull can find them
   ([planet-vegetation.md](planet-vegetation.md)).

The result is a `PatchMesh`: the mesh, its anchor, its measured radial band (for tight culling next
frame), the forest density its cards were baked at, and how many cards it carries.

### 2.5 Where the heights come from

`planet_chunks::drawn_elevation_at_depth` is **the one formula**. The mesher, the finest-depth field
(`drawn_elevation_normalized`), the drawn-surface sampler, the water shell's depth bake and the tree
and grass harvests all call it. Three copies of it once drifted apart and trees floated 35 m above
the Silverdale waterfront (BUG-156); there is now one. In order:

1. **The base**: `tile_or_base` reads the streamed tile tier at depth 9 and deeper when a tile is
   resident, else the planet's shipped grid.
   - **Earth's grid**, `data/planets/earth_heightmap.bin` (format `HOSHGT1`, `planet_heightmap.rs`):
     7,200 x 3,600 cells of 0.05 degree (about 5.5 km), box-averaged from NOAA ETOPO 2022 by
     `examples/build_earth_grid.rs`, quantized over -11,000 to 8,900 m, cell-centred, bilinear.
     When it loads, the planet's `sea_level` is overridden with the grid's true 0 m.
     It ships packed without loss, 27.8 MB for 51.8 (`packed_grid.rs`, written by
     `scripts/planet-grid.js`), like the four worlds' colours; a plain file is read as well.
   - **A body with no grid** (Moon, Mars, Pluto, Agartha, any mod) gets one synthesized at load
     (`procedural_heightmap::synthesize`: 1,024 x 512, fractal highlands plus stamped craters, from
     the RON's own seed and noise fields), so every body gets the chunked ground.
   - **The tile tier** (`terrain_tiles.rs`): optional 15 x 15 degree tiles at 15 arc-seconds (about
     460 m) in `data/planets/earth_tiles/`, built locally by `examples/build_earth_tiles.rs`. The
     camera's tile and its eight neighbours load on background threads; at most 14 stay resident
     (about 400 MB); samples are bicubic and fall back to the base grid when any tap is missing.
     Releases do not carry the tiles, and the folder in a fresh checkout is empty; only a folder
     that holds tile files counts as installed (BUG-287).
2. **Detail noise** (`DetailNoise`), on land only (fading in over the first 50 m above sea level):
   three base octaves (8, 4 and 2 km wavelengths, 17, 8.5 and 4.5 m) at every depth, and eleven
   fine octaves from 1 km down to 1 m, each switched on at the depth whose triangles can resolve it
   (depths 10 to 20). Seeded from the planet's `terrain_seed` only and sampled by position, so
   neighbouring patches agree; where tile data exists, the octaves it already carries are skipped.
3. **The map packs**: inside an installed pack, `map_ground::apply_normalized` replaces the result
   with the pack's ground (section 2.8). Past a pack's edge with no neighbour installed, the ground
   blends back to the base over `edge_blend_m` (2 km).

### 2.6 Handing patches to the renderer

On the frame thread, after the workers return (`frame_sky_body.rs`):

- **Upload:** `Mesh::planet_surface_vertices` turns the mesh into vertices, and
  `Renderer::patch_arena_upload` copies them into ranges of one shared vertex and index buffer (the
  patch arena, [terrain-draw-batching.md](terrain-draw-batching.md)). If the arena is as large as it may be and full, a
  classic per-patch mesh is made instead. `ChunkState::insert_built` records the patch with its real
  byte count.
- **Eviction:** `ChunkState::collect_evictions` drops the least recently used patches past
  `PATCH_CACHE_MAX_BYTES` (1,400 MiB, below the arena's size so the cache is always the limiter).
  The 20 roots stay pinned, and the patches the selection depended on without drawing
  (`Selection::required`) are stamped too, so a parent is never evicted out from under its view.
- **Draw:** each drawn patch becomes a `renderer::PatchDraw` (arena slot, position, fade). The
  position is composed in f64 (body render offset plus rotated anchor) and narrowed to f32 last.
  The list is sorted near to far, so the depth test rejects hidden far ground early, and handed to
  the renderer as `patch_draws` with the planet's rotation (`patch_batch_rot`) and its material
  (type 12, `fs_terrain` in `assets/shaders/pbr/90-fragment-main.wgsl`, which also carries the baked
  per-pixel albedo texture and the close-range ground materials from `data/ground/materials.ron`).
- **Crossfades:** a split or merge dissolves over 0.30 s (`FADE_SECONDS`) instead of popping: the
  outgoing and incoming patches draw with complementary dither masks (`classify_lod_swaps`,
  `ChunkState::fade_values`).

### 2.7 Standing on it

`drawn_surface::DrawnPatchSurface` answers "where does the drawn triangle sit here", which is what a
player sees, rather than "what does the elevation field say", which can differ by a metre between
lattice samples. It rebuilds a patch's lattice at the depth actually drawn, with the same formula,
and intersects a ray from the planet's centre with the flat triangle. Its users:

- the walk clamp: `frame_planet_walk.rs` calls `humanity_systems::surface_walk::walk_ground_radius`
  with the deepest drawn depth, which stands the feet on the drawn face within 40 m of the ground
  (`DRAWN_GROUND_MAX_ALT_M`) and on the finest field (`frame_lock::ground_radius_m`) above that;
- the grass and near-tree harvests ([planet-vegetation.md](planet-vegetation.md));
- building on a planet (`src/engine/planet_build.rs`, through the same walk floor), character feet
  (`src/engine/animation.rs`), and the rig readouts (`bed_probe.rs`, `tree_ground.rs`).

### 2.8 Water

The sea is drawn by two more quadtrees of the same patches, built by different rules
(`water_patches.rs`, driven by `src/engine/frame_water.rs`): a wave shell at exactly the sea radius,
undisplaced (the shader adds the wave height and `ocean_waves` is its CPU twin, so drawn equals
sampled), present only where `data/planets/earth_ocean_mask.bin` (`HOSOCM1`, connected ocean flooded
from the mid-Pacific by `scripts/build-ocean-mask.js`) says water; and a coarse backstop a few metres
under it. With the mask present the ground patches draw the true seabed. The design and its stages:
[ocean.md](ocean.md) and [sea-waves.md](sea-waves.md).

### 2.9 Map packs

The whole design, its licences and its rungs are in [whole-earth-maps.md](whole-earth-maps.md);
the parts the terrain pipeline touches:

- **The file** (`map_pack.rs`, `HOSMPAK1`): one per depth-6 patch (about 110 km). Every layer is cut
  into the data levels' tiles (6, 9 and 12) by the terrain's own key (`map_tiles`): land heights
  (GEDTM30) and seabed (ETOPO 2022) as 64-segment nested lattices, land cover (ESA WorldCover),
  OpenStreetMap water rings, ways and building footprints. No layer is edited with another's data,
  so a pack stays a collection of separate databases; they are joined only at run time.
- **At run time** (`map_ground.rs`): `src/engine/map_meshes.rs` reads the installed packs at world
  entry and publishes a `MapSet`; decoded tiles stay resident while the drawn patches need them
  (`MapSet::tick`). Inside a pack the ground is GEDTM30 land on the patch's own lattice,
  OpenStreetMap's water polygons decide land from water, the **shore band** joins them in one
  straight slope through the waterline (its numbers in `levels.ron`'s `shore` block), and the road
  beds and building pads (`map_beds.rs`) flatten the ground under each road piece and footprint. The
  built-over mask it publishes keeps trees and grass off roads and floors.
- **The districts**: `map_meshes.rs` also builds the roads, buildings and lake sheets of the level-9
  tiles near the camera on a worker (`osm_region::build_region_meshes`), every vertex standing on
  the same formula at the finest depth, and names the drawn packs for the OpenStreetMap credit.
- **The shipped packs**: `f00-320212.hmpack` and `f00-320230.hmpack` (about 42 and 40 MB), the
  "home" places in `data/maps/places.ron` (Silverdale, where the ship hangs, and Seattle Center).
  The desktop download carries them; the phone app fetches them when the Maps page needs them,
  checked against the SHA-256 in `data/maps/packs.json` (`src/map_packs/`, 2026-12-09).
- **The builder** (`map_build/`, feature `map-build`, never in the app): our own Rust reader of the
  OpenStreetMap PBF, GEDTM30, WorldCover and ETOPO files on the operator's data drive. `just
  map-packs` builds each pack twice, refuses one that differs byte for byte or fails its place's
  geography gates, then rewrites `data/maps/packs.json`.

## 3. Data and modding

| File | Format | What it holds | Reload |
|---|---|---|---|
| `data/planets/<id>.ron` | RON, `PlanetDef` (`planet.rs`) | one surface per `sol.json` body id (shipped: earth, moon, mars, pluto, agartha) | live: saving it reloads every planet (`engine::hot_reload_gates`) |
| `data/planets/earth_heightmap.bin` | `HOSHGT1`, packed (`packed_grid.rs`) | Earth's base heights | at world entry |
| `data/planets/<id>_albedo.bin` | `HOSALB1` (`planet_albedo.rs`), packed (`packed_grid.rs`) | real surface colour (Earth, Moon, Mars, Pluto) | at world entry |
| `data/planets/earth_ocean_mask.bin` | `HOSOCM1` | connected ocean | at boot (`engine_boot.rs`) |
| `data/planets/earth_tiles/N00E000.bin` | `HOSHGT1` per tile | optional 460 m tier, not shipped | streamed while playing |
| `data/maps/levels.ron` | RON (`map_levels.rs`) | data levels, lattice, road classes, shore band, `pack_detail`, `edge_blend_m` | at world entry |
| `data/maps/places.ron` | RON | named places, the home set, the builder's gates | when read (the Maps page's Planet view, the builder) |
| `data/maps/packs/*.hmpack` | `HOSMPAK1` | the map packs | at world entry |
| `data/maps/packs.json` | JSON | each pack's size and SHA-256, fetch sources | read when a pack is fetched or loaded |

The `PlanetDef` fields that shape terrain (units and defaults in `planet.rs`):

- `radius` (m), `terrain_seed` (the detail noise and the synthesized grid), `noise_frequency` and
  `noise_octaves` (the synthesized grid and the uniform sphere's noise).
- `surface_relief`: the height span as a fraction of the radius. Earth's 0.003123 is true scale
  (19,900 m over 6,371 km; the old 0.011 exaggerated it about 3.5 times and was removed in
  v0.883.2).
- `sea_level` (0 to 1 of the height span; overridden when a real grid loads), `has_water`,
  `breathable` (plants grow only where it is true, and the tree card floor is on:
  `PlanetDef::grows_plants`).
- `heightmap` and `albedo`: paths under `data/`; absent means synthesized heights and the band
  classifier's colours (`land_color`, `shore_color`, `highland_color`, `mountain_color`,
  `cap_color`, `basin_color`, `polar_cap_latitude`).

What a modder can change safely: any `PlanetDef` field (the Planet Tuner on the Dev page edits the
common ones live, [artificial-planet.md](artificial-planet.md)); a new body is a RON named after
its `sol.json` id ([adding-planets-celestial.md](../dev/adding-planets-celestial.md) is the how-to).
`levels.ron`'s shore numbers and `pack_detail` are safe to tune; its `levels`, `lattice_segments`
and `local_pack_depth` must match how the packs were built, so changing them means rebuilding the
packs. The grids and packs are written by the builders named above, never by hand.

Settings that steer the pipeline (Settings > Graphics, "Ground detail (on a planet)"):
`planet_chunked`, `terrain_split_px` (2 to 24), `terrain_patch_budget` (to 12,288),
`terrain_builds_per_frame` (to 64), `terrain_detail_distance`, `planet_surface_detail` (ocean waves
and land micro-texture in the shader), `water_detail_depth`. Defaults are in `src/config.rs`.

## 4. Interfaces

- **Who drives it:** `src/engine/frame_sky_body.rs` (selection, builds, uploads, draws; it also
  calls the near trees, grass and far tree sheet), `src/engine/frame_water.rs` (the water shells),
  `src/engine/map_meshes.rs` (publishes the map packs, `deep_tiles`, the districts),
  `src/engine/tree_card_stage.rs` (`floor_for`).
- **Who loads it:** `src/engine/net_route.rs` (`bake_planet_defs` reads each RON, its grid or a
  synthesized one, its albedo, and bakes the surface texture on a worker; `install_planet_defs`
  puts them in the engine), `src/engine/engine_boot.rs` (`TerrainTiles`, `OceanMask`).
- **Who stands on it:** `humanity_systems::surface_walk` (the walk floor), `src/engine/frame_lock.rs`
  (`ground_radius_m`), `src/engine/planet_build.rs` (building on a planet), `src/engine/animation.rs`.
- **What it hands the renderer:** `SurfaceMeshData` (via `Mesh::planet_surface_vertices`), arena
  uploads and `PatchDraw`s, `PatchSlot` (the arena range a patch holds).
- **The reuse switch** (`humanity_core::reuse::enabled()`, `HUMANITY_NO_REUSE=1` for rigs): with it
  off, the parked selection is never reused, the drawn patches built longest ago are rebuilt a few
  each frame (`reuse_off_rebuilds`), and the map packs publish a fresh generation every frame.
- **Dev IPC and rig switches:** the showcase keys `pack_depth` and `pack_within_m` (full detail in a
  pack), `card_floor`, `shore_probe`, `bed_probe` and `tree_ground` (readouts the probe rig judges);
  `HUMANITY_GROUND_BEDS=0` turns the road beds and building pads off (the red run).
- **Logs:** `[ChunkDiag]` (draws, saturation, depth histogram), `[PatchBatch]`, the "build budget
  saturated" line, `[Map] packs published`, `[MapGround]`.

## 5. Rules that must stay true

- **One height formula.** Everything that draws ground or stands something on it goes through
  `drawn_elevation_at_depth` (directly or through `DrawnPatchSurface`). Pinned by
  `drawn_surface_pack_tests.rs` (`the_drawn_surface_is_the_drawn_mesh_inside_a_map_pack`,
  `trees_stand_on_the_drawn_ground_in_the_shore_park`) and the probe rig's ground,
  shore and bed checks.
- **f64 at planet scale.** Positions and unit directions stay `DVec3` all the way to a sampler;
  narrowing happens only at a coarse-data boundary (the 5.5 km base grid) or last, as an
  anchor-relative offset. An f32 unit vector quantizes ground at 0.4 to 0.8 m and an f32 grid
  coordinate at 3.6 m; both happened (v0.1010, v0.1012). Detail: [renderer.md](../ai/renderer.md),
  "f32 at planet scale". Pinned in part by `anchor_precision_submeter_at_depth_cap`.
- **The same bits everywhere.** No std transcendental maths in the crate's non-test code: it calls
  `crate::det_math` (`tests/det_math_lint.rs`, BUG-426).
- **Neighbours agree.** Same-depth borders share bit-identical directions, and the detail noise is
  seeded by planet, not by patch (`same_depth_neighbor_borders_agree_submeter`,
  `fine_detail_deep_neighbor_borders_agree_submeter`, `determinism_same_patch_identical`).
- **No holes.** Restricted descent and the required list keep the cover complete
  (`restricted_descent_requests_missing_children_draws_parent`,
  `required_patches_are_reported_and_losing_one_collapses_the_cover`,
  `leaf_budget_saturates_gracefully`, `skirt_hangs_below_the_border`).
- **Map data rules:** a map tile's id is a `PatchId`, its levels are data, a height sample is a
  lattice vertex, a clip crossing is computed from the original edge, and nothing derived from the
  land layer is stored in a pack (the crate card's Rules; `map_tiles_tests.rs`, `map_ground_tests.rs`,
  `map_beds_tests.rs`).
- **No caches across runs.** Nothing here is baked to disk to speed a boot; every reuse across
  frames asks the reuse switch (`planet_chunks_reuse_tests.rs`, and `tests/reuse_switch_lint.rs`).
- **A per-frame budget.** Patch builds are bounded by a count and a 4 ms deadline; the near-tree
  and grass harvests have their own gates.
- **Prove it in pixels.** A change to patches, water or ground reaches the screen, so it is checked
  by booting into the world (`just verify-runtime`, `just probe-sweep`), never by `cargo check`
  alone.
- **Size.** `planet_chunks.rs` is held by `tests/file_size_ratchet.rs` (4,713 of 4,740 lines on
  2026-12-11): split a coherent cluster out as a `#[path]` child, as `near_trees.rs` and
  `water_patches.rs` were, rather than raising the budget.

## 6. Limits and known gaps

- **Heightmaps cannot overhang.** One radius per direction: no caves, tunnels, overhanging cliffs
  or digging ([voxel-terrain.md](voxel-terrain.md); nothing of it is built).
- **Coarse ground away from the camera without the tile tier.** With no tiles (every release) the
  cap is depth 13, 54 m triangles, except within 100 m inside an installed pack (depth 20) and
  within the tree card distance (depth 15). Inside a pack past 100 m the survey is drawn coarser
  than the buildings and roads stand on (BUG-156's third note; whole-earth-maps.md question 7 says
  when to widen the reach).
- **Only two map packs exist** (Silverdale and Seattle Center). Everywhere else is the 5.5 km grid
  plus noise. A river is one flat surface at its lowest shore point, not a surface that falls
  downstream; seawalls are not yet a stepped shore type.
- **Cracks are hidden, not stitched.** Skirts cover depth seams from outside; proper T-junction
  stitching is a documented follow-up in `planet_chunks.rs`, needed only if skirts ever show.
- **The near trees stand on the finest drawn depth**, not the patch drawn under each one, and do not
  re-harvest when a terrain tile arrives (BUG-156's other notes; [planet-vegetation.md](planet-vegetation.md)).
- **The water shells stay on the classic draw path** (alpha-blended, a few hundred draws), not the
  arena.
- **A planet RON reload leaks arena ranges (found 2026-12-11, not yet in BUGS.md).**
  `install_planet_defs` (`src/engine/net_route.rs:881-889`) empties every chunk state by calling
  `replace_mesh(entry.mesh, ..)` and pushing `entry.mesh` onto `planet_patch_free_slots`, but
  arena-backed patches carry `mesh == usize::MAX` and their range in `entry.slot`, which it never
  releases (compare the map-pack purge in `frame_sky_body.rs`, which handles both). Every Planet
  Tuner save or RON edit therefore strands the drawn patches' arena ranges and puts `usize::MAX`
  into the free-slot list, which an arena-overflow fallback could later pop as a mesh index.
- **Stale comments in code**: `planet_chunks.rs`'s detail-noise block still says Earth has about 4x
  vertical exaggeration (true scale since v0.883.2), and `NearTree::species` says "0 = fir, 1 = pine"
  (it is an index into `trees.ron`).

## 7. What is next

Written plans, in their own documents:

- **Whole-Earth maps** ([whole-earth-maps.md](whole-earth-maps.md), section 13): rung 3, the planet
  build (the whole planet, generalization, stepped seawalls); rung 4, the downloader
  (`data/maps/packs.ron`, Settings > Maps, the hardware notice, fetching by location); rung 5, a base
  layer that replaces `earth_heightmap.bin`, the ocean mask and the 15 degree tile tier; then one
  map for the Maps page, detail inserts (national lidar, fine bathymetry) and 3D buildings.
- **Voxel terrain** ([voxel-terrain.md](voxel-terrain.md)): prismatic voxels on the icosphere grid
  for cliffs, caves and digging.
- **Terrain character** ([terrain-detail.md](terrain-detail.md), notes of 2026-07-17, superseded for
  Earth's data by the map packs): plate boundaries driving the procedural detail, a cliff mask with
  edge-preserving sampling.
- **Draw batching** ([terrain-draw-batching.md](terrain-draw-batching.md), "Future increments"): GPU
  frustum culling of patches writing the indirect arguments.
- **The crate split** ([crate-split.md](crate-split.md)): `planet_chunks.rs` still mixes height maths
  with mesh building; splitting it is now a question of size.
- **BUG-156's open notes**, carried in PRIORITIES (the follow-ups list): re-grounding far trees on
  their own patch; the coarse ground inside survey regions.

Suggestion (this writer's, not a plan): fix the `install_planet_defs` purge to release arena slots
the way the map-pack purge does, with a test that reloads a planet and checks the arena's free bytes.

## 8. Where to look

- `crates/humanity-terrain/src/planet_chunks.rs`: the patch tree, selection, the one height formula,
  the mesher, `ChunkState` (cache, eviction, fades, reuse rebuilds). Tests at the bottom.
- `crates/humanity-terrain/src/drawn_surface.rs`: `DrawnPatchSurface`, `drawn_leaf_containing`.
- `crates/humanity-terrain/src/planet_surface.rs`: the uniform sphere, colours, displaced radius.
- `crates/humanity-terrain/src/planet.rs`: `PlanetDef`, the sky body's screen-size level of detail.
- `crates/humanity-terrain/src/planet_heightmap.rs`, `procedural_heightmap.rs`, `terrain_tiles.rs`,
  `planet_albedo.rs`, `ocean_mask.rs`: the grids and their file formats.
- `crates/humanity-terrain/src/water_patches.rs`: the water shell's patch meshes.
- `crates/humanity-terrain/src/map_tiles.rs`, `map_pack.rs`, `map_levels.rs`, `map_ground.rs`,
  `map_beds.rs`, `map_build/`: the whole-Earth map, its file, its run time and its builder.
- `crates/humanity-terrain/src/tree_card_stage.rs`: the card floor that raises the depth cap.
- `src/engine/frame_sky_body.rs`: the per-body driver. `src/engine/frame_water.rs`: the sea.
  `src/engine/map_meshes.rs`: packs in the world. `src/engine/net_route.rs`: loading the planets.
- `src/renderer/patch_arena.rs`: the shared buffers. `src/renderer/ground_textures.rs`: the close-range
  ground materials.
- Tests: `just test-lib --crate humanity-terrain` (all 290); `drawn_surface_pack_tests.rs`,
  `map_*_tests.rs`, `planet_chunks_reuse_tests.rs`, `crossing_tests.rs`; the simulation's
  `crates/humanity-systems/src/crossing_tests/drawn_surface_pack.rs`; the engine's
  `src/engine/crossing_tests/surface_walk_drawn_ground.rs`. In the running game: the `coast-*`,
  `map-road-slope`, `map-building-slope` and `park-home-marker` probe vantages.
