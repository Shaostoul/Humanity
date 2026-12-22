# Planet vegetation: trees and grass on a planet's surface

**Status (2026-12-11):** built. Trees from a planet-fixed cell grid (v0.897), real 3D trees near the
player (v0.911), the species list as data with procedural trees that ship (v0.1066), a baked card
for every species (v0.1083), grass as instanced strands (v0.1090 to v0.1108), trees and grass
standing on the drawn ground (v0.1091, v0.1097, BUG-156 on 2026-10-05), the card stage in every
build (BUG-301, 2026-11-14), and the card cost cut by a GPU cull and tight outlines (2026-11-14,
2026-11-15). Dormant: the far tree sheet (built v0.1022, off by default since v0.1029). Not built:
shrubs, trees you can cut down, an impostor tier for far forests.
**Code:** `crates/humanity-terrain/src/` (`near_trees.rs`, `near_tree_gate.rs`, `tree_registry.rs`,
`tree_card_stage.rs`, `card_hull.rs`, `far_trees.rs`, `grass.rs`, `grass_fields.rs`,
`grass_mesh.rs`, and the card bake inside `planet_chunks.rs`); `src/engine/frame_near_trees.rs`,
`near_tree_models.rs`, `tree_card_stage.rs`, `tree_ground.rs`, and the grass block of
`frame_sky_body.rs`; on the renderer side `src/renderer/tree_mesh.rs`, `tree_species.rs`,
`tree_allometry.rs`, `tree_cards.rs`, `billboard_bake.rs`, `tree_card_cull.rs`.
**Data:** `data/vegetation/trees.ron`, `data/lod/categories.ron`.
**Related:** [planet-terrain.md](planet-terrain.md) (the ground they stand on),
[vegetation-cards-every-species.md](vegetation-cards-every-species.md),
[procedural-plants.md](procedural-plants.md), [frame-cost-arc.md](frame-cost-arc.md),
[renderer.md](../ai/renderer.md) (the tree card stage),
[the crate card](../crates/humanity-terrain.md).

## 1. What it is for

A planet that looks like the real one needs forests and fields, at every distance, without the
cost of drawing millions of trees or the memory of storing where each one stands. So nothing about a
wild tree or a blade of grass is stored: every one is derived from where it is on the planet, the
same way every time, on every computer. One tree is three things at three distances (a real 3D
model near you, a flat card baked into the ground patch farther out, nothing past the card distance)
and the hard part of this system is making the three agree, so a tree never changes species, height
or place as you walk toward it and never vanishes between two of them.

Scope: wild vegetation on a planet's surface. Garden and homestead crops are a different system
(`plant_mesh.rs` driven by `data/plants_visual.ron`; their design is
[procedural-plants.md](procedural-plants.md), which says so at its top). `plant_mesh.rs` is shared
only as a geometry helper: the grass tiller mesh and the tree builder use it.

## 2. How it works

### 2.1 Where a tree stands: the planet-fixed stream

The planet is divided into latitude and longitude cells of `TREE_CELL_RAD` (3.45e-5 radians, about
220 m at the equator; `planet_chunks.rs`). Each cell `(ix, iy)` seeds a small xorshift random
stream from its indices and a fixed salt, and draws exactly six random words per tree, in order,
before any test. How many trees a cell holds is `near_trees::trees_in_cell`: `TREES_PER_CELL` (800)
times the forest density, rounded, times the cosine of the cell's latitude, rounded again (so the
density per square kilometre stays the same toward the poles). None of it runs on a world people
cannot breathe on: `PlanetDef::grows_plants` (its file's `breathable`) is asked first, by the grass and
the far trees too (BUG-605, 2026-12-22: the Moon's grey ground passed rule 4 in places and grew
trees). Then, per tree:

1. **Position** from words 0 and 1 (a point inside the cell), as an f64 unit direction.
2. **Height above sea level** from the terrain's elevation at depth 20, with the map packs' ground
   applied. A tree needs at least 6 m above the sea and at most `TREELINE_M` (1,700 m, a global
   placeholder treeline). No trees on the polar caps (the harvest stops above about 86 degrees of
   latitude).
3. **Not on built ground:** inside an installed map pack, a point whose built-over weight exceeds
   0.35 (roads, buildings) grows no tree.
4. **Biome as a density weight:** `veg_biome_weight` reads the surface colour at that point (the
   real imagery on Earth) and returns 0 to 1 from two colour ratios; the tree survives only if its
   index in the cell is below `count x weight`, so half-green ground keeps half its trees. Below
   `VEG_WEIGHT_MIN` (0.05) nothing grows.
5. **Species** from `pick_tree_species` (section 3): a weighted pick among the species whose
   latitude, elevation and region gates pass, rolled from word 5.
6. **Looks:** yaw from word 2, height from the species' `height_m` jittered by `height_jitter`
   (word 3), shape variant 0 to 2 from word 5.

Two streams walk this grid and they must name the same trees: the card bake in the patch builder
and the near-model harvest. Both call the same functions (`trees_in_cell`, `pick_tree_species`,
`veg_biome_weight`, the same built-over threshold), and the forest density is passed into both as
an argument read once per frame, never read from a global by each (v0.1111: two roundings had
disagreed in a third of northern cells, leaving cards with no model that still cast shade).

### 2.2 Cards: the forest past the models

Patches of depth 15 and deeper (`TREE_MIN_DEPTH`, 215 m patches; [planet-terrain.md](planet-terrain.md))
bake their cells' trees into their own mesh as **sprite cards** (`build_patch_mesh_at_density`, the
vegetation pass): each tree is two crossed square cards, framed so the baked tree's base sits on the
drawn lattice (`sprite_card_frame`, using the footprint the bake measured), drawn with its species
and variant's tile of the card atlas. The cards are the last thing in the patch mesh, so they ride
the patch arena with the ground and appear or vanish with their patch. The patch records the
density it baked at (`PatchMesh::tree_density`) and its card count.

Because the selection's own depth cap without the tile tier is 13, the **card floor**
(`tree_card_stage::CardFloor`, BUG-301) raises the cap to 15 within the "silhouette" distance, so
the card stage exists in every build. The renderer's card cutoff is the smaller of that setting and
the reach the selection actually built (`far_trees::effective_card_far_m`), so it never promises
cards on ground that was not refined.

In the shader (type 12, the card branch of `fs_terrain`) a card discards inside the hide radius,
where a real model stands, and past the far cutoff. Two measures keep the cards affordable:
`card_hull` draws each card as a fitted polygon of up to 6 vertices around its tree's visible
texels instead of the full square (2026-11-15), and `src/renderer/tree_card_cull.rs` runs a compute
pass per card-bearing patch that keeps only the cards inside the kept window and the view (or the
sun's shadow box) and draws them through indirect draws in the original near-to-far order
(2026-11-14).

### 2.3 Near trees: real 3D models

`src/engine/frame_near_trees.rs` (`draw_near_trees`) runs when the ground is chunked, the model
distance is above 1 m and the camera is less than 2.5 km above the planet's sea-level sphere:

1. **The harvest** (`near_trees::near_tree_instances_at_density`) walks the cells in the disc of the
   model distance plus 60 m, nearest cell first, applies the gates of section 2.1 exactly as the
   bake does, and stands each surviving tree on the **drawn** ground: `DrawnPatchSurface` at the
   deepest drawn depth, sunk a quarter of the root flare's radius so a trunk on a slope shows no
   daylight. It collects the whole disc, sorts by true distance and only then truncates to the
   draw budget plus 256 (`near_tree_harvest_cap`), so the cap keeps the nearest trees.
2. **When it re-runs** (`near_tree_gate::near_tree_recompute_reason`): after 12 m of movement
   (eagerly), or when the drawn depth, the density, the reach or the cap changed (at most every
   0.25 s). The reason goes to the `[NearTree] recompute` log line.
3. **The draw plan** (`near_trees::NearTreeDrawPlan`), per tree nearest first: out of range, over
   the budget (Settings "3D models within" and the model budget), on screen (colour pass), or off
   screen (shadow caster only, so a tree behind you still shades the ground in front).
4. **The hide radius** (`ModelCoverage`) is the distance to the nearest tree that got no model,
   less an 8 m overlap, capped at the model distance. It is handed to the renderer as
   `tree_card_hide_m`, a promise that every card inside it has a model standing on it. Three proxies
   for it broke before this one (BUG-068).
5. **The meshes** come from `src/engine/near_tree_models.rs` (`ensure_near_tree_models`): each
   procedural species and variant is built once by `renderer::tree_mesh::build_tree_and_cards`
   (crown forms in `tree_species.rs`, trunk and branch radii in `tree_allometry.rs`, foliage cards
   in `tree_cards.rs`) and kept in the decoration mesh cache; the same models are then baked side-on
   into the card atlas (`billboard_bake.rs`, 6 x 8 tiles of 256 px), which also publishes each
   tile's footprint (`tree_registry::set_card_footprint`) and alpha outline (`card_hull::set_tile_alpha`)
   for the card emitter. Each drawn tree is a `RenderObject` in the celestial list, positioned in
   f64 and narrowed last; new trees dissolve in over 0.35 s.

### 2.4 The far tree sheet (dormant)

`far_trees::build_far_tree_sheet` builds one mesh of clump cards from 1.2 to 150 km out, from the
same cells thinned by a stride (every cell to 10 km, every fourth to 40 km, every sixteenth to
150 km), on a worker, when the camera has moved 1 km (`frame_sky_body.rs`, Earth only). Off by
default since v0.1029 because from altitude the clumps read as "black squares in a grid" (the
operator, twice); it stays behind Settings "Far tree sheet (experimental)" for comparison until the
impostor work replaces it.

### 2.5 Grass

Grass is not baked into the patches. It is a near-field layer of instanced **tillers** (a tuft of
blades), harvested on the CPU and drawn in one instanced draw:

- **The stream** (`grass.rs`, `near_grass_instances`): planet-fixed cells of `GRASS_CELL_RAD`
  (about 3 m) with the same six-randoms-per-item discipline, and position-keyed fields
  (`grass_fields.rs`: clumping, height, dryness) at an 8 m scale, so the sward looks the same from
  every harvest. Two populations, tussocks and a short filler that grows where the tussocks are
  thin.
- **How much:** the authored quantity is leaf area (`GRASS_TARGET_LAI`, 3.11, inside the measured
  range for turf), from which the tiller count is derived. Density ramps from full within 6 m, to
  about a third at 12 m, to zero at the draw distance (22 m by default).
- **Gates:** the same 6 m to 1,700 m height band and biome weight as the trees, and a built-over
  threshold of 0.6 (grass may grow to the kerb; a canopy over a lane may not). Its colour is the
  ground's own colour at that spot.
- **Two clocks:** the harvest runs inline on the frame thread (it must see the same tile tier the
  patches saw) after 4 m of movement or a drawn-depth change, at most every 0.4 s, and only within
  60 m of the ground; it returns a superset for any camera within 6 m. Every frame a live gate
  (`grass_live_emerge`) picks what is drawn from the real camera distance, so moving never pops a
  ring of grass. Each drawn tiller becomes a `renderer::mesh::GrassInstance` (48 bytes: position,
  local up and height, yaw, sway phase, packed colour) passed to `Renderer::set_grass_instances`.
- **The mesh** (`grass_mesh.rs`): one shared unit-height tiller. The detail setting changes blades
  per tiller and segments per blade, and the builder widens the blades to keep leaf area the same,
  so turning detail down costs sharpness, never cover.

## 3. Data and modding

**`data/vegetation/trees.ron`** (RON, `tree_registry::TreeDef`): the species list. Eight rows ship,
all procedural (empty `model`): fir and pine (conifers, global), oak, birch, sakura and momiji
(broadleaf; sakura and momiji are region-locked around Fuji), acacia (umbrella) and palm. Three
variants each, 24 of the atlas's 48 tiles. The fields that decide placement:

| Field | Meaning |
|---|---|
| `id`, `display` | name in code and on screen |
| `model` | a glTF base name under `assets/models/plants/`, or empty for a procedural tree (the release does not ship `assets/models/`, so procedural is what ships) |
| `variants` | shape variants; each takes one atlas tile |
| `height_m`, `height_jitter` | mean height (m) and the fraction it varies by |
| `weight` | relative pick chance among the species whose gates pass |
| `lat_min_deg`, `lat_max_deg`, `elev_min_m`, `elev_max_m` | where it grows (degrees north, metres above sea level; the global 6 m floor and 1,700 m treeline apply on top) |
| `region_lat_deg`, `region_lon_deg`, `region_radius_km` | an optional region lock; radius 0 means global |
| `form` | `conifer`, `broadleaf`, `umbrella` or `palm`: which crown builder draws it |
| `trunk_color`, `leaf_color`, `blossom_color`, `blossom_frac` | linear RGB and the share of blossom clusters |
| `slenderness` | height over trunk diameter; 0 uses the form's law |
| `clusters` | the cluster-card foliage block (leaf area target, card sizes and coverage) |
| `leaf_*` | the leaf outline the bake stamps into the card sprite, in field-guide terms (the file's header documents each) |

**It needs a restart.** The terrain crate reads it once into a process-wide registry
(`tree_registry::registry`, the disk copy first, the copy compiled into the exe if the file is
missing or broken, which the log says), because the card bake and the harvest must see identical
rows. The renderer's bake reads the leaf fields from the same file separately.

What a modder can change safely: add a row (a new species gets a tile automatically:
`tree_registry::tile_of` is a pure function of row order, and past 48 tiles extra species draw as
coloured cards with a logged error); tune heights, colours, gates and weights. Reordering rows
reassigns atlas tiles and changes which species a cell picks, which is safe but changes the forest
everywhere.

**`data/lod/categories.ron`**: the default distances per size category (grass, shrub, tree);
the tree row's `model_m` (120 m) and `card_m` (1,500 m) match the shipped model and silhouette
distances. Compiled in: a change needs a rebuild.

**Settings** (Settings > Graphics, "Detail distances by item type", stored in the config file;
defaults in `src/config.rs`): `tree_density` ("Trees: forest density", 0 to 1, default 0.6, 0 is no
trees), `tree_model_distance` (default 120 m), `near_tree_budget` (default 256 models),
`veg_tree_card_m` (default 1,500 m), `grass_density` (cover, 0 to 3, default 1, 0 is no grass),
`grass_detail` (0 to 1, default 0.6, 0 turns the layer off), `grass_far_m` (default 22 m),
`grass_harvest_cap` (default 200,000); under "Experimental", `far_tree_sheet` (default off). All
apply live.

## 4. Interfaces

- **Inputs from the terrain:** the drawn leaf set (`ChunkState::last_drawn`, its deepest depth), the
  elevation source (heightmap, detail noise, tile tier, ocean mask), the planet's albedo, the map
  packs' snapshot (`map_ground::snapshot`, for the ground and the built-over mask).
- **Called by:** `src/engine/frame_sky_body.rs` (grass, the far sheet, and the call into
  `frame_near_trees::draw_near_trees`); the patch builder (cards); `src/engine/tree_card_stage.rs`
  (`floor_for`, the per-frame card counter).
- **Handed to the renderer:** cards inside the patch meshes (the arena), `tree_card_hide_m` and
  `tree_card_far_m`, `RenderObject`s for near trees with a colour-pass skip range for the
  shadow-only ones (`celestial_colour_skip`), `GrassInstance`s, the atlas bake request.
- **Dev IPC and rig:** `{"tree_ground":"1"}` writes `debug/tree_ground.json` (every near tree's base
  against the drawn ground; `src/engine/tree_ground.rs`), judged by the probe rig's `ground_probe`
  check (`scripts/lib/tree-ground-check.js`); `card_hull` and `card_floor` pin the outline and the
  floor for A/B captures; every screenshot's done file carries a `tree_cards` count, and probe-sweep
  fails a vantage below its `min_tree_cards`.
- **The reuse switch** (`humanity_core::reuse::enabled()`): with it off, the near-tree harvest runs
  every frame, a tree model that failed to load is tried again every 3 s, and the grass tiller mesh
  is rebuilt every frame.
- **Logs:** `[NearTree] recompute` (with the reason), `[NearTree] gates` (why an empty harvest was
  empty), `[TreeHandoff]`, `[TreeCards]` (1 Hz), `[Grass] harvest` (and a warning when the cap cut
  the field's rim), `[FarTrees]`, `[TreeAtlas]`.

## 5. Rules that must stay true

- **The two tree streams name the same trees:** same cell stream, six randoms before any gate, the
  shared count and gates, density passed in. Pinned by
  `the_card_bake_and_the_model_harvest_agree_on_which_trees_exist`,
  `the_shared_count_is_the_bake_rounding_and_the_old_harvest_rounding_diverged`,
  `the_frame_loop_sources_the_density_once_for_both_streams` (`near_trees.rs`) and
  `pick_is_deterministic` (`renderer/tree_mesh.rs`).
- **The hide radius is the nearest uncovered tree**, never a proxy (BUG-068):
  `the_card_hide_radius_never_outruns_the_models`, `a_culled_tree_with_no_mesh_still_shrinks_the_hide_radius`.
- **Everything stands on the drawn ground**, through `DrawnPatchSurface` and the one height formula
  (BUG-156): `trees_stand_on_the_drawn_ground_beside_the_silverdale_waterfront` and the rig's
  ground check (`scripts/tests/tree-ground-check.test.js`).
- **The card stage exists without the tile tier** (BUG-301):
  `a_game_without_the_tile_tier_still_has_a_card_stage`.
- **Grass is position-keyed and its harvest a superset**, so it never rings:
  `grass_appear_distances_are_not_a_ladder`, `near_grass_density_matches_a_real_sward`.
- **Zero means off** for forest density, grass cover and grass detail
  (`density_zero_harvests_and_bakes_no_trees_on_real_ground`).
- **Cards sit on the ground:** `sprite_card_frame_puts_the_tree_on_the_ground`; the atlas size in
  code matches the shader (`atlas_tile_constants_match_the_shader`); conifer needles are drawn
  undistorted (`conifer_sprays_are_drawn_undistorted`).
- **Species are data** (infinite-of-x): a new tree is a row, never a code branch.
- **Each harvest states its cost** and runs on a gate; anything new per frame gets a budget.

## 6. Limits and known gaps

- **Trees cannot be cut down or planted.** A wild tree is re-derived from a hash wherever you look;
  there is no record of a removed one (named in `near_trees.rs`'s header).
- **No shrubs or ground plants** other than grass: `categories.ron` has a shrub row, and nothing
  draws it.
- **The near trees stand on the finest drawn depth**, not on the patch drawn under each one, and do
  not re-harvest when a terrain tile arrives (BUG-156's open notes); far models can sit off a
  coarser patch by its level-of-detail error.
- **One global treeline** (1,700 m) and a 6 m shore floor, whatever the species rows say.
- **Grass costs a long frame when it harvests:** about 16 ms at the default settings, measured in
  `grass.rs`, every 4 m of walking.
- **Far forest:** past the card distance there is nothing unless the experimental sheet is on.
- **Leftovers of the photoscan path:** the glTF branch for species with a `model` is still in the
  frame loop (`TREE_MODEL_H`) though no shipped row names a model, and `NearTree::species` is
  documented as "0 = fir, 1 = pine" though it is a row index into `trees.ron`.

## 7. What is next

Written plans:

- **A near-tree level-of-detail ladder and impostor handoff** (PRIORITIES, "B. The frame cost arc,
  remaining rungs"): the measured cost of near trees is on-screen fragment work, about 0.47 ms per
  visible model, so a cheaper representation between the model and the card is the next rung; the
  far tree sheet's replacement is the same impostor work (`frame_sky_body.rs`'s note on the sheet).
- **BUG-156's open notes** (PRIORITIES, the follow-ups list): re-ground each far tree on the patch
  drawn under it.
- **Grass**: time-slice the harvest across frames, and draw far tillers with a cheaper mesh rung
  (both written in `grass.rs`, on `near_grass_instances` and `GRASS_FAR_M`).
- **Shrubs and animals** get their stages when their content exists (`categories.ron`'s header).

Suggestions (this writer's, not plans): record felled trees per cell so the stream can skip them,
which is what cutting trees would need; take per-species treelines from `elev_max_m` instead of the
global 1,700 m.

## 8. Where to look

- `crates/humanity-terrain/src/near_trees.rs`: the shared count, the harvest, the draw plan and the
  hide radius. Tests at the bottom.
- `crates/humanity-terrain/src/planet_chunks.rs`: `TREE_CELL_RAD`, `TREES_PER_CELL`, `TREELINE_M`,
  `veg_biome_weight`, `pick_tree_species`, `sprite_card_frame`, and the card bake in
  `build_patch_mesh_at_density`.
- `crates/humanity-terrain/src/tree_registry.rs`: the species rows, the atlas tiles, the footprints.
- `crates/humanity-terrain/src/tree_card_stage.rs`, `card_hull.rs`, `far_trees.rs`: the card floor
  and counter, the card outlines, the far sheet and the card reach.
- `crates/humanity-terrain/src/near_tree_gate.rs`: when the harvest re-runs.
- `crates/humanity-terrain/src/grass.rs`, `grass_fields.rs`, `grass_mesh.rs`: the grass stream, its
  fields and its mesh.
- `src/engine/frame_near_trees.rs`, `near_tree_models.rs`, `tree_card_stage.rs`, `tree_ground.rs`:
  the frame side.
- `src/renderer/tree_mesh.rs` (with `tree_species.rs`, `tree_allometry.rs`, `tree_cards.rs`),
  `billboard_bake.rs`, `tree_card_cull.rs` (and `tree_card_cull_tests.rs`), `mesh.rs`
  (`GrassInstance`): the renderer side.
- Tests: `just test-lib --crate humanity-terrain`, plus `just test-lib renderer::tree_mesh::` after
  a change to `tree_registry` or `plant_mesh` (the crate card says why); in the running game the
  `fuji-forest-ground` and `silverdale-home-marker` probe vantages.
