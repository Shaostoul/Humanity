# Procedural trees: how a species row becomes a 3D tree, a card and a far stand

**Status (2026-12-11):** built. Trees generated from numbers instead of art (v0.1066, 2026-07-30), a
baked atlas card for every species (v0.1083), foliage as cluster cards with their own mipped sprites
(v0.1088), bark as its own mesh with a baked texture (v0.1089), crown forms split out (v0.1102) and
wood radii from published allometry (v0.1103, both 2026-08-03), the card stage present in every build
(BUG-301, 2026-11-14), the GPU card cull (2026-11-14) and tight card outlines (2026-11-15). Every
shipped species is procedural; no species row names a photoscan any more. Dormant: the far tree sheet
(built v0.1022, off by default since v0.1029). Not built: a level-of-detail ladder for the near
models, octahedral impostors, shrubs.
**Code:** `src/renderer/tree_mesh.rs` (the geometry kernel) with its child modules `tree_species.rs`,
`tree_allometry.rs`, `tree_cards.rs`; `src/renderer/billboard_bake.rs`; `src/renderer/tree_card_cull.rs`
with `assets/shaders/tree_card_cull.wgsl`; `src/engine/near_tree_models.rs`,
`src/engine/frame_near_trees.rs`, `src/engine/tree_card_stage.rs`; in the terrain crate
`tree_registry.rs`, `card_hull.rs`, `far_trees.rs`, `tree_card_stage.rs`.
**Data:** `data/vegetation/trees.ron` (no separate schema file; the Rust `TreeDef` is the schema).
**Related:** [planet-vegetation.md](planet-vegetation.md) (where trees stand on a planet, the harvest,
grass), [renderer.md](../ai/renderer.md) (the tree card stage rules), [the renderer crate card](../crates/humanity-renderer.md),
[foliage-wind-from-weather.md](foliage-wind-from-weather.md), [frame-cost-arc.md](frame-cost-arc.md).

This document is about how a tree is BUILT and DRAWN. Where a tree stands (the planet-fixed cell
grid, the species pick, the biome weight, standing it on the drawn ground, the harvest and its gate)
is the terrain side and lives in [planet-vegetation.md](planet-vegetation.md).

## 1. What it is for

A forest has to read as a forest at arm's length, from a hillside and from a plane, on every computer,
and it has to ship: the release bundle does not carry `assets/models/`, so a tree made of art would be
missing from every downloaded build. So a tree is made of numbers. One row of
`data/vegetation/trees.ron` describes a species in botanical terms (height, growth form, slenderness,
leaf outline, leaf area), and the code grows it: the same row, the same seed and the same height give
the same tree on every machine.

One tree is drawn three ways at three distances, and the work of this system is making them agree:

- a **near model**: real 3D wood, foliage and leaf cards, within 120 m by default;
- a **far card**: two crossed flat cards, textured with a picture of that same tree baked at world
  entry, out to the "silhouettes out to" distance;
- **nothing** past that (the far tree sheet that once covered 1.2 to 150 km is switched off).

A new contributor needs only this rule: the card is a photograph of the model, taken by the engine
itself, so a species added as a data row gets its model AND its card with no art.

## 2. How it works

### 2.1 Building one tree

Entry point: `tree_mesh::build_tree_and_cards(def, height_m, seed)` (`tree_mesh.rs:946`). It returns a
`TreeBuild` with three meshes and a list of card layers:

| Part | What it holds | Material type |
|---|---|---|
| `mesh` | leaves, blossoms, and any tube that is not bark (a palm rachis stays leaf-green) | 20, near-tree foliage |
| `wood` | bark tubes with real cylindrical UVs | 22, baked bark |
| `bake` | `mesh` plus a packed-colour copy of the wood, one self-contained mesh | 20 (used by the atlas bake and the procedural fallback) |
| `cards` | one `ClusterCards` mesh per foliage layer (leaf, blossom) | 21, baked cluster card |

The material numbers are the megashader's type space (`src/renderer/materials.rs:48-55`). Every plant
face carries its colour packed into the UV channel and an organ tag in spare bits
(`humanity_terrain::plant_mesh::PlantMeshBuilder`, shared with the crop generator), which is why the
wood needed its own mesh before it could sample a real texture.

The steps inside one build:

1. **Growth form picks the crown builder.** `def.form` is `conifer`, `broadleaf`, `umbrella` or `palm`
   (`tree_mesh.rs:1108-1118`); an unknown form falls back to broadleaf so a new row always renders.
   The four builders live in `tree_species.rs`. Every form must push one `Twig` record per
   foliage-bearing limb, because the cards are planned from that list (three forms silently failed to
   until v0.1102; the gate is below).
2. **The stem and the limbs.** `trunk` (`tree_mesh.rs:1163`) draws one continuous leader with a root
   flare, returning spine samples; laterals are shed from those samples at their own height and
   thickness. `limb` (`tree_species.rs:32`) is the recursion: a limb extends as a curved spine (it
   droops toward the tip), welds a collar onto its parent's surface, then either spawns children with
   less vigour or carries foliage on the outer two generations. This is the annual-increment shape the
   crop design settles on ([procedural-plants.md](procedural-plants.md)), so the canopy is a shell of
   leaves rather than a solid block.
3. **How thick the wood is, in metres.** `tree_allometry.rs` sizes every radius from published
   relations: elastic similarity (diameter grows as height to the 3/2), the forestry slenderness ratio
   (height over breast-height diameter, per form or per species via `slenderness`), and the pipe model
   (wood cross-section conserved across a fork). Palms have no secondary thickening, so their diameter
   exponent is 0. The module header cites each source. Before it, a 22 m fir had a trunk 1.9 times too
   fat and its branch tips 13 times too fat.
4. **Leaves at real leaf size, and cards along the twigs.** Each foliage-bearing twig gets a SLEEVE of
   square cards (`emit_cluster_cards`, `tree_mesh.rs:1727`; card placement in `tree_cards.rs`): cards
   spaced along the twig at the golden angle (137.5 degrees) and tilted off the twig's plane so a tuft
   is not a box. Card size is fitted so the crown reaches the species' `target_lai` (leaf area index:
   one-sided leaf area per square metre of ground the crown shades; real broadleaf crowns run 3 to 5).
   A card carries a baked ambient-occlusion value (how deep in the crown it sits) in the integer part
   of its UV (`encode_card_uv`, `tree_mesh.rs:1623`), so no vertex format changed.
5. **The triangle budget.** A whole tree, wood plus blades plus cards, is held under `MAX_TRIS` = 8,600
   triangles (`tree_mesh.rs:105`), cards under `CARD_TRI_BUDGET` = 3,400 (`:1541`). Because the right
   foliage density depends on the species and on how the recursion's coin flips landed for this
   variant, `build_accepted` (`:992`) builds up to four times, measures leaf and wood triangles, and
   rescales the density knob toward 96% of the ceiling, keeping the largest candidate that fits. With
   cards present, the geometric blades become a close-range detail layer sized as a fraction
   (`near_blade_tri_frac`) of the card layer.
6. **Bark texture.** `bake_bark_rgba` (`tree_mesh.rs:796`) bakes one 512 px bark tile per species
   (`BARK_PX`); `bark_tile_m` derives metres per tile from the species height (0.30 to 1.0 m). Each limb
   draws its bark with ONE azimuthal repeat count from root to tip, so plate size never steps at a ring.

A mesh is built once per (species, variant) at the species' nominal height; per-tree height jitter is
the instance scale. With 8 species of 3 variants that is 24 meshes for the whole planet.

### 2.2 Baking the cards

`billboard_bake.rs` renders model parts side-on, orthographically, into transparent RGBA sprites:
UNLIT albedo plus coverage alpha, because baking light in would freeze one sun angle into every card.

- **Cluster sprites** (`bake_cluster_sprites`, `billboard_bake.rs:929`): one sprite per (species,
  layer) whose layer is used (the blossom layer only when `blossom_frac` is above 0; today 7 leaf
  sprites and sakura's blossom). The sprite geometry is drawn by `leaf_shape::sprite_geometry`, which
  stamps the species' real leaf outline from the `leaf_*` fields of its row. Rendered at
  `CLUSTER_BAKE_PX` 2048, box-downsampled to `CLUSTER_SPRITE_PX` 512 (the only anti-aliasing a cutout
  gets; the engine has no MSAA), with a mip chain whose alpha is rescaled per level so coverage does
  not thin out with distance. Each sprite is its own texture behind the per-material albedo slot,
  never an atlas tile: a 2D atlas cannot be mipped without tile bleed, and changing a binding type
  would be the v0.1029-v0.1038 layout incident class.
- **The tree atlas** (`bake_tree_atlas_from_registry`, `:400`): one 256 px tile (`ATLAS_TILE_PX`) per
  (species, variant), in a 6 x 8 grid (`ATLAS_COLS`/`ATLAS_ROWS` in `tree_registry.rs`), 1536 x 2048
  texels at group 3 binding 14, no mips. Each tile bakes the `bake` mesh plus the cluster cards
  textured with their sprites, so the far card shows the crown the near model shows. The tile index
  is a PURE FUNCTION of the registry (`tree_registry::tile_of`, `tree_registry.rs:340`), so the card
  emitter on background patch-build threads and the GPU bake agree with no ordering between them.
  Each tile also publishes its framing (`set_card_footprint`: frame size, baked height, base offset,
  so a card's trunk base lands on the ground) and its alpha, from which `card_hull::set_tile_alpha`
  fits the convex outline of at most 6 vertices the far card is drawn as.
- **Same tree, same seed.** The near-model loader and the bake both call the builder with
  `t.height_m` and the seed `variant * 2_654_435_761`. If those ever diverged, the card would be a
  different tree from the model it hands off to.

When it runs: `ensure_near_tree_models` (`src/engine/near_tree_models.rs:42`) is called from the
near-tree block every frame and is idempotent (every branch is a cache lookup). On the first frame in
the world it builds every procedural mesh, uploads the card layers and the wood, then bakes the atlas
once per session (`tree_atlas_attempted`). The showcase key `"bake":"trees"` re-runs the atlas bake
and writes every tile to `debug/bakes/tileNN_<id>_vN.png` (`src/engine/ipc.rs`), the way to look at
the tiles without a rig.

### 2.3 The ranges of detail

| Range | From | To (default) | What draws | Who decides |
|---|---|---|---|---|
| Near models | the camera | `tree_model_distance` (120 m), and no more than `near_tree_budget` (256) models | the 3D tree: foliage, wood, card layers | `src/engine/frame_near_trees.rs` |
| Hand-off | | the hide radius: the distance to the nearest tree that got no model, less 8 m (`TREE_CARD_HANDOFF_OVERLAP_M`), capped at the model distance | cards discard inside it | `near_trees::ModelCoverage` (BUG-068) |
| Far cards | the hide radius | `veg_tree_card_m` (1,500 m), clamped to the reach the terrain actually built (`far_trees::effective_card_far_m`); the last tenth dissolves (`hashed_alpha::CARD_FAR_BAND`) | two crossed atlas cards per tree, baked into depth-15 terrain patches | the patch builder, `fs_terrain`, `tree_card_cull.rs` |
| Far sheet (off) | 1.2 km | 150 km | one flat-coloured clump card per thinned cell | `far_trees::build_far_tree_sheet`, Settings "Far tree sheet (experimental)" |
| Beyond | | | no trees | |

Near models are drawn only while the ground is chunked, the model distance is above 1 m and the camera
is less than 2.5 km above the planet's sea-level sphere; the set is cleared above 4 km
(`frame_near_trees.rs:201`, `:687`). Cards exist only on patches of depth 15 and deeper
(`TREE_MIN_DEPTH`, about 215 m across); the card floor raises the selection's depth cap so that ground
exists in every build ([renderer.md](../ai/renderer.md), "The tree card stage needs depth-15 ground").

### 2.4 Drawing

- **Near models.** Each drawn tree is two to four `RenderObject`s (foliage, wood, up to two card
  layers) in the CELESTIAL list, positioned in f64 and narrowed last. A tree new to the set dissolves
  in over 0.35 s. An off-screen tree inside the range goes to a shadow-only tail of the list
  (`celestial_colour_skip`), so a tree behind you still shades the ground in front. Wind bends them in
  the vertex stage (`wind_displace`, see [foliage-wind-from-weather.md](foliage-wind-from-weather.md)).
- **Far cards.** Type 12's card branch in `fs_terrain` (`assets/shaders/pbr/90-fragment-main.wgsl:1499`)
  samples the atlas, discards inside the hide radius and past the cutoff, and lights the card with
  `canopy_ndl_mean` (`10-lighting-patterns.wgsl:149`), the mean sun term of a crown of randomly
  oriented leaves, so a card is not lit as a plate facing the sky. Cluster cards carry the crown-depth
  shading (`crown_depth_shade`), which is duplicated verbatim into the bake shader.
- **The card cull** (`tree_card_cull.rs`, 2026-11-14): the cards are the tail of each patch mesh; one
  compute workgroup per card-bearing patch keeps the faces whose bounding sphere meets the kept window
  and the view (or the sun's shadow box), writing them into indirect draws in the original near-to-far
  order. The rules, the measurements and the outline rung are in [renderer.md](../ai/renderer.md); do
  not repeat them here.

### 2.5 The per-frame budget

Each number below is a dated measurement on the operator's RTX 4070 at 2560 x 1440, not a live figure;
the Settings page prints the live cost of each control from the GPU timers
(`data/gui/graphics_settings.ron`).

- **Geometry per tree:** at most 8,600 triangles (wood, blades and cards together), so 256 near models
  are at most about 2.2 million triangles.
- **Near models:** about 0.47 ms of GPU time per model ON screen, and nothing measurable for
  off-screen ones (frame-cost-arc.md, V1 outcome, 2026-09-18). The cost is fragment work on screen,
  which is why culling had nothing left to give and a level-of-detail ladder is the next rung.
- **Far cards:** 5.0 to 7.0 ms of the world surface pass after the cull, of which 3.0 to 5.7 ms is
  shading the card pixels that show; 1.0 to 1.5 ms of the sun shadow pass; the cull itself 0.02 ms
  (2026-11-14, default 1,500 m), measured before the outline rung landed; the six-vertex outline was
  then the cheapest arm at three of four vantages ([renderer.md](../ai/renderer.md)).
- **World entry:** the cluster sprites took about 90 ms when they were baked every frame by mistake
  (BUG-059); they are now baked once at entry, plus once more inside the atlas bake (section 6).
- **Memory:** the atlas is 1536 x 2048 RGBA8 (12 MB); a cluster sprite is 1 MB plus a third for mips.

## 3. Data and modding

`data/vegetation/trees.ron`, RON, one row per species, deserialized into `TreeDef`
(`crates/humanity-terrain/src/tree_registry.rs`). The file's own header documents every field; the
ones that matter:

| Field | Meaning, units |
|---|---|
| `id`, `display` | stable name, shown name |
| `model` | glTF base name under `assets/models/plants/`; EMPTY means procedural (all 8 shipped rows are empty) |
| `variants` | shape variants, each one atlas tile (all rows ship 3) |
| `height_m`, `height_jitter` | nominal height in metres, per-tree jitter fraction |
| `weight`, `lat_min_deg`..`elev_max_m`, `region_*` | where it grows and how often: read by the placement side ([planet-vegetation.md](planet-vegetation.md)) |
| `form` | `conifer`, `broadleaf`, `umbrella`, `palm` |
| `trunk_color`, `leaf_color`, `blossom_color` | linear RGB 0 to 1. A trunk's is what its bark sends back on the whole, furrows and all, from measured trees since 2026-12-25 (the top of the file says which); `bake_bark_rgba` gives its picture just that mean |
| `blossom_frac` | share of foliage clusters that are blossom (sakura 0.82, the rest 0) |
| `slenderness` | height over breast-height diameter; 0 uses the form's value (conifer 44, broadleaf 35, umbrella 28, palm 36) |
| `clusters` | optional card foliage: `target_lai`, per-layer `size_m`, `coverage`, `cards_per_sleeve`, `sleeve_spacing_m`, `sprite_elements`, `sprite_runs`, plus the bloom and blade-share fields |
| `leaf_shape`, `leaf_aspect`, `leaf_widest_frac`, `leaf_tip_frac`, `leaf_lobes`, `leaf_needle_*` | the outline of one leaf in field-guide terms, read at BAKE time by `billboard_bake::leaf_shape` |

**A garden's tree has no bark picture** (2026-12-25): its wood and its leaves are one mesh of material type 20, which carries
colours and no place on a picture. The shader works its bark out (`81-leaves.wgsl` `bark_at`): furrows a centimetre and a half
apart that branch at every size, with finer ones on the ridges, real depth up close, and what is finer than a pixel gone over
into its own mean, so that a trunk is as light from afar as close by. Before, the pattern was made for a forest's giants, a cell of it
26 cm wide and 62 cm tall: a garden's whole trunk stood inside one, like a snake's skin. Every trunk has furrows so far; a cherry's
smooth bark with its crosswise lines waits for the leaves' own pictures (docs/design/lighting.md 2.4e), which can hold bark too.

Reloading: **restart needed.** The registry is a `OnceLock` read once per run (disk first, the copy
built into the exe otherwise, with a log line when the built-in copy served; `tree_registry.rs:260`).
The meshes, sprites and atlas are a pure function of the code and this file, so the reuse switch does
not rebuild them: building again would build the same thing (the note on `ensure_near_tree_models`).

What a modder can safely change:

- **Add a species:** a new row with `model: ""`. It gets a mesh, cards and an atlas tile with no code.
  The atlas holds 48 tiles; the shipped rows use 24. Past 48, the overflowing species get no tile and
  draw as plain coloured cards, with an error line naming the fix (`tree_registry.rs`, `tile_bases`).
- **Retune a species:** heights, colours, slenderness, leaf outline and cluster numbers are all safe.
  Two fields have rules: `leaf_aspect` for the two needle families is derived from the needle length
  and angle (state it wrong and every needle is stretched; `conifer_sprays_are_drawn_undistorted`
  gates it), and a layer's `coverage` must match what the bake measures (the `[Cluster]` log line
  prints both).
- **Not data yet:** bark tile size (derived from height in `bark_tile_m`, the comment says a
  per-species `bark_scale_m` is the honest long-term home) and the triangle ceilings.

## 4. Interfaces

- **Called by the engine:** `ensure_near_tree_models` (mesh cache and atlas bake) and `draw_near_trees`
  (`frame_near_trees.rs:152`) from the celestial draw loop; `tree_card_stage.rs` (engine) builds the
  card floor and the `[TreeCards]` counter.
- **Read by the terrain crate's patch builder:** `tree_registry::tile_of`, `card_footprint_table`, and
  the `card_hull` outline table, to emit each card face.
- **Renderer fields this system publishes:** `tree_card_hide_m` (the hide promise), `tree_card_far_m`,
  `celestial_colour_skip`, `tree_atlas_ready`.
- **Settings keys** (`src/config.rs`): `tree_model_distance` (default 120, ceiling 2,000),
  `near_tree_budget` (256, ceiling 8,192), `veg_tree_card_m` (1,500, clamped 100 to 8,000),
  `tree_density` (0.6), `far_tree_sheet` (false). Labels are `graphics.*` keys in `data/i18n/en.json`.
- **Showcase keys (dev IPC):** `bake` = `trees` (dump the atlas), `card_cull`, `card_sun_hide`,
  `card_hull`, `card_floor` (each `"0"` is the red twin; [renderer.md](../ai/renderer.md)).
- **Log lines:** `[Bake]` (parse and bake times, card outlines), `[Cluster]`, `[NearTree]` and
  `[TreeHandoff]` (1 Hz), `[TreeCards]` (1 Hz), `[TreeAtlas]` (registry overflow).

## 5. Rules that must stay true

- **The card is the model.** Near loader and bake use the same height and seed; the atlas tiles bake
  WITH the cluster cards. Breaking either makes a tree change as you walk toward it.
- **Every species, every variant fits the triangle budget and spends it:**
  `every_species_variant_fits_and_spends_the_triangle_budget` (`tree_mesh.rs`).
- **Every form emits cards when given a `clusters` block:**
  `every_form_emits_cards_when_given_a_cluster_block`.
- **Wood radii are plausible in metres, not only in ratio:** `tree_radii_are_botanically_plausible`
  (`tree_allometry.rs`). The other radius gates are scale-free and cannot catch a doubled tree.
- **Geometry gates read what was drawn:** `no_branch_pokes_out_the_back_of_its_parent`,
  `bark_uv_repeats_are_continuous_along_every_limb`, `bark_tile_scales_with_species`.
- **A tuft is not a box:** `cluster_cards_in_one_tuft_are_not_a_box` (`tree_cards.rs`).
- **Lockstep with the shaders:** `atlas_tile_constants_match_the_shader` (the atlas grid),
  `crown_depth_shade_is_identical_in_the_bake_shader`; the card UV decode in `decode_card_uv`, the
  type-21 branch of `90-fragment-main.wgsl` and the bake shader must agree exactly, as must
  `CLUSTER_ALPHA_CUTOFF` (0.5).
- **The hide radius is a promise:** every card inside it has a model standing on it
  (`the_card_hide_radius_never_outruns_the_models`, `a_culled_tree_with_no_mesh_still_shrinks_the_hide_radius`
  in `crates/humanity-terrain/src/near_trees.rs`).
- **The card stage exists without the tile tier:** `a_game_without_the_tile_tier_still_has_a_card_stage`.
- **The cull matches its CPU twin and keeps the draw order:** the seven tests in
  `src/renderer/tree_card_cull_tests.rs` (one needs a GPU), and the outline tests in
  `crates/humanity-terrain/src/card_hull_tests.rs`.
- **A failed model is retried with the reuse switch off:**
  `with_reuse_off_failed_tree_models_are_tried_again_on_a_schedule` (`near_tree_models.rs`).
- Renderer work on any of this is verified by booting into the world (`just verify-runtime`; its
  `fuji-forest-ground` vantage requires a minimum card count).

## 6. Limits and known gaps

- **Settings words and cost are stale.** The "3D models within" hint in `data/i18n/en.json` still says
  "real scanned trees" and "Each model is 120,000 to 190,000 triangles", and the budget's computed cost
  line uses 155,000 triangles a model (`src/gui/pages/settings/graphics.rs:634`). A procedural tree is
  at most 8,600. The comments on `tree_model_distance` and `NEAR_TREE_BUDGET_MAX` in `src/config.rs`
  carry the same photoscan figures.
- **The cost row points at the wrong pass.** `graphics_settings.ron` gives `tree_model_distance` and
  `near_tree_budget` the cost of `gpu.scene`, but near trees draw in the celestial list, whose time is
  `gpu.celestial` (the V1 measurement read it there).
- **Dead photoscan path.** `near_tree_models.rs:55` still hardcodes the six fir and pine photoscans and
  parses and uploads them whenever `assets/models/` is present (a dev checkout), though no species row
  names them, so nothing draws them; `frame_near_trees.rs:363` keeps a matching `TREE_MODEL_H` table.
  That is an Infinite-of-X and KISS gap as well as wasted world-entry time.
- **The cluster sprites are baked twice at world entry:** once for the card materials
  (`near_tree_models.rs:118`) and again at the top of `bake_tree_atlas_from_registry`. Deterministic,
  so the result is right; only the time is spent twice.
- **No middle of the ladder.** A tree is the full 8,600-triangle model or a flat card, nothing between.
- **One side view.** Each tile is baked from one side; trees are yaw-randomized, so a card never shows
  the crown from above, which is part of why far forest reads poorly from altitude.
- **The atlas has no mips** (tile bleed), so far cards rely on the hashed dissolve and TAA.
- **Forests stop at the card distance.** The far sheet that covered beyond it read as "black squares in
  a grid" from altitude (the operator, twice) and has been off since v0.1029.
- **Restart to see a data edit** (section 3).

## 7. What is next

Written plans:

- **A near-tree level-of-detail ladder and impostor handoff** (docs/PRIORITIES.md, "B. The frame cost
  arc, remaining rungs";
  [frame-cost-arc.md](frame-cost-arc.md) section 3(b)): three decimated levels per species (100, 25 and
  6 percent of the triangles) chosen by projected screen height, then a baked octahedral impostor
  (pictures from many directions) beyond the distance where a card cannot be told from the mesh,
  reusing `billboard_bake.rs` and the existing hide radius.
- **Cheaper far cards** ([renderer.md](../ai/renderer.md), the measured section): a depth prepass for
  card overdraw and a lower-detail card set for the sun pass.
- **Long-range forest** to replace the far sheet: "the instancing/impostor arc" in the
  `far_tree_sheet` comment in `src/config.rs`, and "impostors replacing the rejected far-tree card
  sheet" in [procedural-plants.md](procedural-plants.md)'s scope note; no design document yet.
- **Cards for any model** (decorations, mods): [billboard-bake-generalization.md](billboard-bake-generalization.md)
  (its atlas description predates the 6 x 8 grid; the decoration rung is unbuilt).

Suggestions (mine, not plans): correct the Settings words and the cost row (section 6); delete the
photoscan list or derive it from rows that name a model; bake the cluster sprites once and hand them to
the atlas bake; move bark scale into the species row.

## 8. Where to look

- `src/renderer/tree_mesh.rs`: `build_tree_and_cards`, the density fit, tubes, welds, flare, cards, bark bake; 49 tests.
- `src/renderer/tree_species.rs`: the four crown builders and `limb`.
- `src/renderer/tree_allometry.rs`: wood radii in metres, with sources.
- `src/renderer/tree_cards.rs`: where each foliage card sits and faces.
- `src/renderer/billboard_bake.rs`: cluster sprites, the atlas bake, leaf outlines (`leaf_shape`), leaf colour variation (`leaf_colour`); 26 tests.
- `src/renderer/tree_card_cull.rs`, `tree_card_cull_tests.rs`, `assets/shaders/tree_card_cull.wgsl`: the GPU card cull.
- `src/renderer/hashed_alpha.rs`: the far cards' dissolve band.
- `src/engine/near_tree_models.rs`: the once-per-run mesh build and the bake trigger.
- `src/engine/frame_near_trees.rs`: the per-frame near-tree draw and the hide radius.
- `src/engine/tree_card_stage.rs` and `crates/humanity-terrain/src/tree_card_stage.rs`: the card floor and counter.
- `crates/humanity-terrain/src/tree_registry.rs`: `TreeDef`, the registry, atlas tiles, footprints.
- `crates/humanity-terrain/src/card_hull.rs`: the fitted card outlines.
- `crates/humanity-terrain/src/far_trees.rs`: the dormant far sheet and the card reach clamp.
- `data/vegetation/trees.ron`: the species.
- Older documents that cover parts: [vegetation-cards-every-species.md](vegetation-cards-every-species.md)
  (the v0.1083 brief that gave every species a card; shipped), [billboard-bake-generalization.md](billboard-bake-generalization.md)
  (the baker's first design, 2026-07-26).
