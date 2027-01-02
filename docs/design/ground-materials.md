# Ground materials: what the planet's surface is made of up close

**Status (2026-12-11):** Built: five close-range ground materials (grass, dirt, rock, sand from CC0
scans, and a procedural forest floor) in one 2048 x 2048 texture array, chosen per pixel from the
satellite imagery and the slope (PBR ground v0.907, 2026-07-20; the material table v0.1101,
2026-08-02; the classifier's test rewritten on 2026-08-03), fading in as the camera comes within a
few metres. Not built: a choice of texture size or any graphics setting for these textures, a
video memory meter for them, snow, mud or wet ground as materials, stochastic tiling, and ground
materials on any world but Earth. Since 2026-12-23 the height in each colour layer is also what the
near ground is raised by ([surface-relief.md](surface-relief.md)).

**Code:** `src/renderer/ground_textures.rs` (bake, upload, tests), `assets/shaders/pbr/20-surface-detail.wgsl`
(`ground_material_weights`, `ground_detail`, the `GROUND_*` tables), `assets/shaders/pbr/90-fragment-main.wgsl`
(`fs_terrain`, the call site near line 1739), `crates/humanity-terrain/src/planet_surface.rs` (the
imagery grade). **Data:** `data/ground/materials.ron`, `assets/textures/ground/` (the scans and
`manifest.json`), `data/planets/earth.ron` (`albedo`, `heightmap`). **Related:**
[planet-terrain.md](planet-terrain.md) (the ground's shape), [planet-vegetation.md](planet-vegetation.md)
(grass and trees standing on it), [terrain-detail.md](terrain-detail.md), [lighting.md](lighting.md),
[water-rendering.md](water-rendering.md) (layer 8 of the same array), [renderer-roadmap.md](renderer-roadmap.md)
section 8 (surface relief), [graphics-settings.md](graphics-settings.md).

## 1. What it is for

From orbit Earth's colour is the satellite picture, and that is right. Walking on it, the same
picture is a smear of one colour per 10 km. The ground materials put real surface structure under
your feet (blades, soil, stone, grains, leaf litter) without changing what the place looks like from
above: the satellite picture still decides the colour and which material a place is, and the
materials add only the structure, relief and roughness a photograph of that ground would show.

## 2. How it works

### 2.1 The layers of the ground's look

1. **The imagery.** Earth's colour is `data/planets/earth_albedo.bin`, a 4096 x 2048 grid from NASA
   Blue Marble Next Generation (public domain) built by `scripts/build-earth-albedo.js`, graded
   (`planet_surface::grade_albedo`) and baked to a per-pixel texture (v0.811) when the planet ships
   both a heightmap and an albedo grid (`src/engine/net_route.rs:848`). That is Earth only today;
   Mars, the Moon and Pluto ship albedo grids but no heightmap.
2. **Procedural fine relief.** `land_detail_factor` (`20-surface-detail.wgsl`) adds two or three
   octaves of luminance variation, and fine relief octaves of 2, 0.8 and 0.32 m bend the normal
   close up. Each fades out by its own screen footprint, so the view from orbit is unchanged.
3. **The ground materials** (this document): the texture array below, blended per pixel.

Layers 2 and 3 run only when the "Surface detail" setting is on (the value-2 bit of the type-12
material's `params.w` bit field), the fragment is not water and not a far tree card (`fs_terrain`,
`90-fragment-main.wgsl:1739`). How far they reach scales with "Fine ground detail distance".

### 2.2 The texture array

`ground_textures::bake_all` (`src/renderer/ground_textures.rs:1058`) runs on a background thread
started before the GPU device exists (`pages_gpu.rs`), and `upload` (:1117) creates one Rgba8Unorm
2D array called "Ground PBR Array" during renderer start-up (`src/renderer/mod.rs:1643`). Every layer
is 2048 x 2048 (`SIZE`) with a full mip chain of 12 levels; the array is as deep as the highest
layer index used plus one (11 today):

| Layers | Holds |
|---|---|
| 0 to 3 | colour: grass, dirt, rock, sand |
| 4 to 7 | normals: grass, dirt, rock, sand |
| 8 | the ocean wave tile, generated at load, not a material ([water-rendering.md](water-rendering.md)) |
| 9, 10 | forest litter colour, normal |

A colour layer's RGB is an albedo MULTIPLIER, normalized by its geometric mean so it never brightens
or darkens the imagery on average (v0.1101, fixing v0.907), and its alpha is a height derived from
the scan itself (`derive_height`, :392: the high-passed luminance, since a photographed ground
carries its own crevice shading). A normal layer's alpha is perceptual roughness, widened per mip by
the Toksvig method so distant ground does not sparkle. The sampler repeats, filters linearly and
uses 16x anisotropy. A material whose files are missing bakes a neutral layer that is an exact no-op;
an install with no scan files at all gets a 1 x 1 array.

### 2.3 How a pixel picks its materials

`ground_detail` (`20-surface-detail.wgsl:775`) first undoes the imagery grade (`ground_ungrade`,
:607), because the classifier's thresholds were measured on the raw Blue Marble colours. Then
`ground_material_weights` (:732) splits the pixel between the five materials:

- **rock** by steepness: weight rises from slope 0.20 to 0.50 of `1 - N.up` (roughly 37 to 60
  degrees);
- **forest litter** where the flat ground is green and dark (a closed canopy);
- **grass** where it is green and not under canopy, plus 45% of dry, warm mid-luminance land
  (prairie and stubble);
- **sand** where it is warm (red over blue) and bright, and not green;
- **dirt** takes whatever is left.

Snowy imagery (luminance 0.50 to 0.68) fades the materials out and keeps the pure photograph. The
weights are blended by height (`GROUND_BLEND_DEPTH`), so stones and leaves interlock instead of
cross-fading; each material is sampled by triplanar projection in the camera-anchored 64 m domain at
its `tile_m`, plus a macro sample at 8 x the tile to break visible repeats. The whole layer fades in
against a 4 m presence octave (`GROUND_PRESENCE_M`), so at a distance the result is bit-identical to
no detail and nothing pops at a terrain LOD split. The result is an albedo multiplier, a perturbed
normal, a roughness and an ambient occlusion factor (v0.1104) that the lighting ending uses
([lighting.md](lighting.md)).

### 2.4 The materials and their sources

| Material | Source | Tile |
|---|---|---|
| grass | ambientCG Grass001 (CC0) | 2 m |
| dirt | ambientCG Ground048 (CC0) | 2 m |
| rock | ambientCG Rock035 (CC0) | 4 m |
| sand | ambientCG Ground033 (CC0) | 2 m |
| forest_litter | procedural, `forest_litter_layer` (:670): broadleaf, needle and twig shapes over humus | 2 m |

`assets/textures/ground/manifest.json` records each scan's page, download address, licence and check
sum: the 2048 x 2048 JPGs as ambientCG gives them, colour and OpenGL-convention normal maps only
(roughness, AO and displacement stayed in the source archives). Since 2027-01-02; before that they
were PNGs made from the same JPGs, 84 MB instead of 64.

### 2.5 What it costs

One texture size ships and there is no setting for it. By arithmetic (not a meter reading):
2048 x 2048 x 4 bytes x 4/3 for the mips x 11 layers is about 246 MB (235 MiB) of video memory. The
graphics settings' memory meters (`gpu_costs.rs`) do not count this array, and no row of
`data/gui/graphics_settings.ron` names it, which falls short of the rule that every graphics choice
says what it costs. The bake's CPU time is in the start-up log (`[GroundTex] ... materials baked
into ... layers ... in ... ms`), and the upload is the `ground_textures_upload` boot phase.

## 3. Data and modding

`data/ground/materials.ron` is the source of truth; its header documents every field. The game
reads the file on disk at start, falling back to the copy compiled into the exe (and saying so in
the log, BUG-133); there is no live reload, so a change shows at the next start.

**Changing a material** (tint, roughness, tile, contrast): edit its entry. Fields the shader also
holds (`color_layer`, `normal_layer`, `tile_m`, `height_contrast`, `normal_strength`,
`tint_strength`, the tint's chromaticity) must be copied into the matching `GROUND_*` tables in
`20-surface-detail.wgsl:416-445`, or the lockstep test `shipped_ground_materials_match_the_shader`
fails. Fields the bake alone uses (`detail_gain`, `chroma_keep`, `base_roughness`,
`roughness_range`) need only the RON.

**Adding a material**:

1. Put its colour and normal pictures (JPG or PNG) in `assets/textures/ground/` (or name a `procedural` generator in
   `ground_textures.rs`), and record the source and licence in `manifest.json`.
2. Append an entry to `materials.ron` with the next free layer pair (11, 12 next; never renumber,
   never use 8). `tile_m` must divide 64 (1, 2, 4, 8, 16, 32 or 64), enforced by
   `shipped_ground_materials_parse`.
3. Bump `GROUND_MAT_COUNT` and extend every `GROUND_*` table in `20-surface-detail.wgsl` (seven of
   them: colour layer, normal layer, tile, height contrast, normal strength, tint strength, tint
   colour; the RON header still says "four").
4. Give it a weight in `ground_material_weights`. The return type `GroundWeights` has room for five
   (a `vec4` and one float, a struct because DXC rejects returning an array), so a sixth material
   needs a new field there and in `ground_detail`'s blend.
5. Run `just validate-data` and the ground tests (`just test-lib ground_textures`).

Because steps 3 and 4 are shader edits, a material is not yet addable by a text editor alone.

## 4. Interfaces

- `ground_textures::material_table()`: the parsed table, for anything that needs the materials.
- `ground_textures::OCEAN_LAYER` (8) and the shader's `GROUND_LAYER_OCEAN`: the water's wave tile
  shares the array.
- `ground_detail` returns `GroundDetail { albedo_mul, normal, roughness, ao, presence }` to
  `fs_terrain`.

## 5. Rules that must stay true

- **Layers are append-only.** An index never moves and 8 is the ocean's.
- **`tile_m` divides 64**, the camera-anchor modulus, or the texture jumps when the anchor snaps.
- **The multiplier is energy-neutral**: the imagery decides brightness and colour; a material adds
  structure (`color_multiplier_is_energy_neutral_for_dark_and_bright_materials`).
- **Classification runs on raw imagery, colour on graded imagery**, never the other way round (the
  v0.1101 defect that made forest litter unreachable everywhere).
- **Only graded planets reach the classifier.** `ground_ungrade` is applied unconditionally, which is
  sound only because every planet that reaches it was graded; the test
  `only_graded_planets_can_reach_the_ground_classifier` fires the day a dry planet gets a heightmap.
- **At distance the result equals no detail**, so LOD changes cannot pop.

## 6. Limits and known gaps

- **Earth only.** The classifier's thresholds were measured on Earth's imagery; another world needs
  its own measurements, and the graded-planet tripwire above.
- **No texture size choice, no memory meter, no setting** (2.5).
- **Five materials.** No snow, ice, mud, wet ground, gravel, asphalt or farmland; snowy imagery shows
  the photograph instead.
- **Visible tiling** is reduced by the macro sample, not removed.
- **The relief does not change the outline** ([surface-relief.md](surface-relief.md)).
- **Grass texture and grass blades** are separate systems; the deferred note in
  `20-surface-detail.wgsl` about matching them to one clump field is not done.
- **Stale header**: `materials.ron` says to extend "the four" WGSL tables; there are seven.

## 7. What is next

Written directions, not this writer's plans: stochastic tiling (Heitz and Neyret 2018, named as the
direction in `20-surface-detail.wgsl`). Suggestions (this writer's, not
recorded plans): a "Ground textures" graphics setting with sizes as data and each level's video
memory stated, and the array counted in the memory meter.

## 8. Where to look

- The wrong material in a place: `ground_material_weights` and the test
  `imagery_classifier_puts_the_right_material_under_each_biome` (and `the_snow_gate_does_not_switch_off_the_desert`).
- Ground too bright, too dark or too flat: the bake (`bake_material`, `derive_height`) and the tests
  `dark_material_keeps_its_contrast`, `heavy_tailed_material_does_not_flat_top`.
- Sparkle or shimmer far away: the Toksvig mips (`toksvig_widens_roughness_monotonically`,
  `normal_mip_chain_stays_unit_and_gains_roughness`).
- A material missing in a build: the log line from `note_builtin_copy`, and
  `missing_material_bakes_a_neutral_no_op`.
