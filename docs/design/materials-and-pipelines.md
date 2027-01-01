# Materials and pipelines: the megashader, its material types, classes, pipelines and bind groups

**Status (2026-12-11):** built; every count below was made in the code at main `b1919a3f8`. The
megashader's source was split into numbered parts on v0.973 (2026-07-26); its pipelines were cut by
material class in the frame-cost arc's P1 to P3 (2026-09-18); the skinned-body pipelines joined the
registry on 2026-11-08 and 2026-11-10; the shadow atlas twins on 2026-11-12. There are **32
material types (0 to 31)**, **7 shader classes** (the grass on its own since 2026-12-25), **18 registered megashader pipelines** (plus 8
shadow atlas twins and 7 registry-exempt fullscreen pipelines), **41 megashader parts** (`PBR_PARTS`, counted again 2026-12-31; types and files 2026-12-27), and **74 of
the 109 `.wgsl` files under `assets/shaders/` are loaded** (35 are loaded by nothing; section 2.9).
**Code:** `src/renderer/pipeline.rs`, `materials.rs`, `material_bind_groups.rs`, `shader_loader.rs`
(and `shader_loader/wgsl_eval.rs`), `assets/shaders/pbr/*.wgsl`. **Data:** none for the type space;
see section 3. **Related:** [render-frame.md](render-frame.md) (the passes that draw with these
pipelines), [docs/dev/adding-shaders.md](../dev/adding-shaders.md) (the step-by-step how-to),
[frame-cost-arc.md](frame-cost-arc.md) (why classes and switches exist, with the measurements),
`docs/design/shader-organization.md` (deleted; see "Earlier documents this replaces" at the end), and the rules in
[docs/ai/renderer.md](../ai/renderer.md).

## 1. What it is for

Almost everything lit in the 3D world (walls, terrain, trees, water, sky shells, clouds, people) is
drawn by ONE shader program, the **megashader**: one WGSL module (WGSL is the WebGPU shading
language; naga is the library wgpu uses to read and translate it). Which code a surface runs is
chosen by its **material type**, a number in its material uniform. This document is the design of
that arrangement: how the module is assembled, how a type finds its code, which **pipelines** (a
pipeline, or PSO, is a compiled shader plus fixed state: blending, culling, depth) exist, what each
**bind group** (a set of buffers and textures the shader reads, numbered 0 to 3) holds, which other
shaders are live, and how hot reload and the Windows shader compilers fit in.

## 2. How it works

### 2.1 One module, assembled from 28 parts

WGSL has no `#include`, so the module is the parts concatenated in name order:
`shader_loader::PBR_PARTS` (`shader_loader.rs:60`) embeds each with `include_str!`, and
`assembled_pbr_source()` joins them. The parts, with their size today:

| Part | Lines | Holds |
|---|---:|---|
| `00-bindings-vertex.wgsl` | 1,929 | uniform structs, every `@group` declaration, the vertex inputs, `vs_main` (wind, water displacement, TAA jitter and motion), the OBJECT-SOURCE block |
| `05-overrides.wgsl` | 102 | the eight `override` switches (section 2.4) |
| `07-tone-curve.wgsl` | 47 | the one tone curve, its inverse and `light_out`, what every scene shader writes through; also compiled in front of the present pass and every other module that touches the scene target (`renderer/tone_curve.rs`) |
| `08-sky-light.wgsl` | 234 | what the clouds leave of the Sun and the sky over a place |
| `09-ship-shade.wgsl` | 106 | the shade the ship's hull, rings and armor throw on each other over kilometres ([sun-cascades.md](sun-cascades.md), section 6) |
| `10-lighting-patterns.wgsl` | 424 | lighting constants, hashes and lattice noise, procedural patterns |
| `20-surface-detail.wgsl` | 1,529 | planet surface detail: ocean waves and land texture, ground material weights |
| `30-atmosphere.wgsl` | 451 | scattering, the sky-view hybrid, aerial perspective |
| `31-aurora.wgsl` | 375 | the aurora's curtains, `aurora_emission` |
| `40-clouds.wgsl` | 6,469 | the volumetric cloud march |
| `41-cloud-bodies.wgsl` | 1,373 | cloud primitives and their per-invocation tables |
| `42-cloud-far.wgsl` | 168 | clouds from far away: how thick the cover is from place to place |
| `45-cloud-temporal.wgsl` | 1,218 | the cloud fullscreen entries (`fs_cloud_screen` and five bake entries) |
| `50-brdf.wgsl` | 80 | Cook-Torrance BRDF, geometric specular anti-aliasing, `is_film` |
| `80-fragment-shared.wgsl` | 888 | `frag_prologue` and `frag_tail` (lighting, shadows, fog; the result is light) |
| `81-leaves.wgsl` | 226 | leaves and grass in the light: what shines off them and what comes through ([lighting.md](lighting.md), section 2.4e) |
| `82-from-above.wgsl`, `83-open-sky.wgsl` | 32, 143 | the view from above, and how much sky a place on a planet sees ([open-sky.md](open-sky.md)) |
| `84-ground-cover.wgsl` | 133 | rain, puddles and snow on what is open to the sky |
| `84-lasting-snow.wgsl` | 84 | snow that lies for weeks, by the place and the day of the year ([snow.md](snow.md)) |
| `85-room-gi.wgsl` | 621 | the room probe sample, and what a shiny thing sees of its room (also compiled by the probe update shader) |
| `86-shiny.wgsl` | 135 | what a model with its own metal and gloss reflects: its room, the ring's deck, a lamp's shape (type 30) |
| `87-art.wgsl` | 87 | marks whose shape is a picture, such as what a hand drew with chalk ([surface-marks.md](surface-marks.md)) |
| `87-floor-map.wgsl` | 195 | the floor map in the town square: each dot of the screen draws the lines of the plot it lies on (type 31) |
| `87-marks.wgsl` | 190 | stains, scorches and prints ([surface-marks.md](surface-marks.md)) |
| `87-path-art.wgsl` | 396 | what lies among a path's stones, and what each stone is made of ("Layers of the mosaic" there) |
| `87-road-paint.wgsl` | 86 | the roads' lines, crossings and reflectors, and what glowing grass shines far off ([surface-marks.md](surface-marks.md), "Road lines") |
| `87-path-stones.wgsl` | 386 | which street a spot is on, and the glowing stones in its sidewalks ("Glowing stones" there) |
| `87-way-lines.wgsl` | 296 | the colored lines on the sidewalks that show the way, with their names ("Lines that show the way" there) |
| `87-street-lamps.wgsl` | 147 | the light of the streets' lamps ([ship-generator.md](ship-generator.md), section 9) |
| `88-leaf-light.wgsl` | 231 | leaves and petals that glow ("Plants that glow" in [surface-marks.md](surface-marks.md)) |
| `88-skin-relief.wgsl` | 213 | skin up close: pores and fine lines ([surface-finishes.md](surface-finishes.md)) |
| `88-surface-finishes.wgsl` | 223 | skin, cloth, clear coats and eyes ([surface-finishes.md](surface-finishes.md)) |
| `89-surface-relief.wgsl` | 386 | raised ground, bark and joints ([surface-relief.md](surface-relief.md)) |
| `90-fragment-main.wgsl` | 3,006 | the six class entries and `fs_shadow` |
| `91-lived-in.wgsl` | 174 | what time leaves on a surface, worked out at the pixel ([surface-relief.md](surface-relief.md)) |
| `92-clear-water.wgsl` | 395 | the clear sea near you ([water-rendering.md](water-rendering.md), section 2.7) |
| `93-lakes.wgsl` | 119 | lakes, ponds and rivers (section 2.8 there) |
| `94-sea-waves.wgsl` | 140 | the sea's waves, read from the four squares of water worked out each frame ([sea-waves.md](sea-waves.md)) |
| `95-emission-pass.wgsl` | 152 | `fs_emission_pass`, the additive aurora pass |
| `96-reflect.wgsl` | 170 | `fs_reflect`, what a glossy surface mirrors, added in a full-screen pass ([renderer-roadmap.md](renderer-roadmap.md), section 4) |

Three modules are compiled from this source at start (`renderer/mod.rs:1235` to `:1246`):

- **the classic module**, used by every class pipeline;
- **the terrain-batch variant** (`shader_loader::batched_variant_of`): the text between
  `// BEGIN OBJECT-SOURCE` and `// END OBJECT-SOURCE` in part 00 is swapped for
  `BATCH_OBJECT_SOURCE`, so group 1 is one shared rotation uniform and each patch's translation and
  fade arrive on a per-instance vertex attribute;
- **the skinned module** (`skinning.rs:1274`): the source plus `assets/shaders/skinning_vs.wgsl`,
  which adds `vs_skinned` for middle-distance bodies.

### 2.2 Material types

A material's type is `material.params.z` (group 2), tested in half-open bands at plus or minus 0.5
(`>= 13.5 && < 14.5` is type 14). The space today, from `90-fragment-main.wgsl` and the constants in
`materials.rs` and `engine/fruiting_tent.rs`:

| Type | What | Class | Notes on the spare lanes |
|---:|---|---|---|
| 0 | panel grid (walls, floors; the default) | Surface | |
| 1 | brushed metal | Surface | |
| 2 | concrete | Surface | |
| 3 | wood | Surface | |
| 4 to 11 | glass, ice, water surface, leather, crystal, rust, moss, lava | Surface | |
| 12 | planet surface: terrain patches, sphere planet bodies, their sprite tree cards | Terrain | `params.w` a bit field (bit 0 textured, bit 1 surface detail, bit 2 sprite cards) |
| 13 | Fresnel atmosphere fallback dome | Shell | |
| 14 | scattering atmosphere | Shell | |
| 15 | cloud shell | Cloud | `params.w` shell ratio; `params2` slab base and top (planet-radius multiples), radius in km, coverage pin |
| 16 | ocean shell and its backstop | Water | displaced in `vs_main` |
| 17 | the Sun (photosphere and corona) | Surface | |
| 18 | gas giant bands | Surface | `params.w` palette (0 Jupiter to 3 Neptune) |
| 19 | textured mesh: photoscans, furniture, machines, decorations | Surface | `params.w` wind class (and foliage transmission when not 0) |
| 20 | procedural plant mesh | Vegetation | negative `params.w` = rigid |
| 21 | baked foliage cluster card | Vegetation | |
| 22 | baked bark | Vegetation | |
| 23 | grass strand (instanced) | Grass | per-instance data on vertex slot 1; `params.w` 1: a patch of a lawn aboard, a copy (`is_lawn`, `src/engine/lawns.rs`) |
| 24 | in-world screen | Surface | `params.w` brightness; `params2.y = 1` is a mirror's glass |
| 25 | character clothes, shoes, hats | People | `params2.x > 0.5`: a character pack texture (colour left, normal map right); `params2.y` the normal map on |
| 26 | card hair, brows, lashes | People | as 25, plus `params2.z` the alpha cut (its sign picks the opaque core or the blended fringe) and `params2.w` the texture's mean luminance |
| 27 | frosted film (a fruiting tent's cover) | Surface | `params2`: diffuse transmission, light transmittance, scatter spread, blur reach |
| 28, 29 | the ship seen from outside: flat zone colours, and its look | Surface | [ship-generator.md](ship-generator.md), `src/engine/zone_view.rs` |
| 30 | a model with its own metal, gloss and relief (2026-12-22) | Surface | the colour picture's alpha is how open the spot is; binding 11 holds relief x, relief y, roughness, metal, and where it glows in a second layer; `params2.x = 1` with a relief, `params2.yzw` the light it gives off; `base_color.a` under 1 is clear glass. [blender-models.md](blender-models.md) section 3 |
| 31 | the floor map in the town square (2026-12-23) | Surface | the colour picture is a dot a plot (its colour, what it is in the alpha, its light from afar below, three colours in the last row), binding 11 the mist; `base_color` a plot's and a street's sizes, `params.x` the scale, `params2` the pointed plot, its light, the mist's clock and strength. [ship-homes-and-logistics.md](ship-homes-and-logistics.md) 10.4 |
| 32 | lying snow (2026-12-26, [snow.md](snow.md)) | Surface | a surface of its own over the ground where snow is deeper than 3 cm: the ground cover's snow look on all of it, and single flakes that glitter; none under a roof |

`shader_class` sends any type outside the other classes' bands to Surface, and `fs_surface` gives a
type it does not test "the plain PBR look of its base_color" (`90-fragment-main.wgsl:1280`), so a new
number draws as a plain material until its branch exists. The material uniform's `params.w` and
`params2` are reused per type (the warning on `MaterialUniforms`, `pipeline.rs:22`): never treat a
lane as free without reading that type's branch.

### 2.3 Shader classes and their fragment entries

A heavyweight branch in a shader costs every pixel of every pipeline that compiles it, even when no
pixel takes it, because the GPU sizes a program for its fullest path (six moon terrain patches, the
cheapest type-12 fragment, with clouds off, measured 44.5 ms while every type shared one entry;
[frame-cost-arc.md](frame-cost-arc.md)).
So the type space is cut into **classes** (`pipeline.rs:2714` `ShaderClass`), each with its own
`@fragment` entry in `90-fragment-main.wgsl`, and each pipeline compiles only its class's entry:

| Class | Entry | Types | Opaque? |
|---|---|---|---|
| People | `fs_people` | 25, 26 (since 2026-12-25; the only entry that keeps `HAS_FINISHES`: in the walls' entry it cost 2.4 ms with nobody in sight) | yes, and the fringe of card hair blended |
| Surface | `fs_surface` | 0 to 11, 17, 18, 19, 24, 27 to 30, and any type no other class claims | yes |
| Terrain | `fs_terrain` | 12 | yes |
| Vegetation | `fs_vegetation` | 20 to 22 | yes |
| Grass | `fs_grass` | 23 | yes |
| Water | `fs_water` | 16 | no |
| Shell | `fs_shell` | 13, 14 | no |
| Cloud | `fs_cloud` | 15 | no |

`fs_grass` (2026-12-25) is the one opaque entry that never drops a pixel: it takes `frag_setup` alone, where the
others take `frag_prologue`, which is `frag_setup` and then the crossfade's discard (`dissolve`). While a program may
still drop a pixel, a card cannot tell what is hidden before the pixel is worked out, and blades stand one before
another many times over. A lawn's patches therefore come and go blade by blade in the vertex stage (`lawn_stands`).
Its test: `nothing_the_grass_reaches_drops_a_pixel`.

`fs_shadow` is one union entry for the alpha-cutout sun and atlas shadow pipelines: it repeats each
class entry's cutout discard (pinned by `pipeline::shadow_cutout_tests` and
`shadow_cutout::type_casts_cutout_shadow`). `shader_class(material_type)` (`pipeline.rs:2866`) maps a
type to its class with the same bands the entries test; every draw loop picks its pipeline with it
(`Pipeline::opaque_for`, `transparent_for`, `overlay_for`). The opaque loops walk classes in
`OPAQUE_CLASS_ORDER` (Surface, Vegetation, Grass, Terrain: cheap fragments first so the expensive terrain
behind them is rejected by depth). A material drawn through an entry without its branch renders the
default panel grid, with no error.

### 2.4 Override switches (permutations)

`05-overrides.wgsl` declares seven WGSL `override` booleans, all defaulting to `true`. Each pipeline
is compiled with the ones its class cannot use set to false (`pso_constants`), and naga folds the
dead branch away before the GPU compiler sees it:

| Switch | Kind | Live in |
|---|---|---|
| `HAS_ATMOSPHERE_BRANCH` | shell dispatch | Shell |
| `HAS_CLOUD_BRANCH` | shell dispatch | Cloud |
| `HAS_OCEAN_BRANCH` | shell dispatch | Water |
| `HAS_ROOM_GI` | feature (in the shared tail) | Surface, Vegetation, Grass |
| `HAS_SLAB_OCCLUSION` | feature | Surface, Vegetation, Grass |
| `HAS_ROOM_AMBIENT` | feature | Surface, Vegetation, Grass |
| `HAS_SHADOW_ATLAS` | feature | Surface, Vegetation, Grass, Terrain |
| `HAS_PAVING` | feature: the streets' stones, lines, paint and drawings | one pipeline alone, PBR-lite Paved Render (2026-12-26) |

A guard always puts the switch first: `if (HAS_X && type_test)`. Naga ignores an unknown constant key,
so `shader_loader::validate_wgsl` refuses a module that does not declare every switch as a `bool`
defaulting to `true` (`check_permutation_switches`).

### 2.5 The pipeline registry

`PSO_REGISTRY` (`pipeline.rs:2938`) names every pipeline compiled from a class entry or `fs_shadow`:
its label, class, entry and dead switches. A builder asks the registry for its constants and entry by
label, and an unregistered label panics at start. The 23 rows:

| Label | Class | Entry | State | Built by |
|---|---|---|---|---|
| PBR-lite Surface Render | Surface | `fs_surface` | opaque: replace, back-face cull, depth write | `build_all_pipelines` |
| PBR-lite Surface Transparent | Surface | `fs_surface` | transparent: alpha blend, no cull, depth test, no depth write | same |
| PBR-lite Surface Overlay | Surface | `fs_surface` | overlay: alpha blend, no cull, depth write (editor gizmos) | same |
| PBR-lite Terrain Render | Terrain | `fs_terrain` | opaque (sphere planet bodies, per-object type 12) | same |
| PBR-lite Vegetation Render | Vegetation | `fs_vegetation` | opaque | same |
| PBR-lite Grass Render | Grass | `fs_grass` | opaque | same |
| PBR-lite Grass Depth | none | `fs_grass_depth` | opaque, every colour write off, a hair farther off (`GRASS_BIAS`): the lawns' blades for their depth, before they are lit | same |
| PBR-lite Solid Render | Surface | `fs_surface`, `HAS_HOLES` off | opaque: a surface that leaves no dot out (`is_solid`), so the card leaves out what is hidden before it is lit (a trial, off) | same |
| PBR-lite Paved Render | Surface | `fs_surface`, `HAS_HOLES` off, `HAS_PAVING` on | opaque: the grounds streets lie on (`Material::paved`), with a twin without the shadow atlas; made of the Surface Render row (`PAVED`) | same |
| PBR-lite Solid Plants | Vegetation | `fs_vegetation`, `HAS_HOLES` off | opaque: a plant or a baked bark that leaves no dot out (`is_solid`), the same trial | same |
| PBR-lite Solid Depth | none | none (depth only) | opaque, in a pass without colours, a hair farther off: any solid thing, before anything is lit (`src/renderer/scene_share.rs`; a trial, off) | same |
| PBR-lite People Render | People | `fs_people` | opaque: skin, eyes, clothes, hair | same |
| PBR-lite People Transparent | People | `fs_people` | transparent: the fringe of card hair where no smoothing over time draws it | same |
| PBR-lite Hair Depth | none | `fs_hair_depth` | opaque, every colour write off, a hair farther off (`HAIR_BIAS`): hair's strips and cards for their depth, before people are lit | same |
| PBR-lite Water Transparent | Water | `fs_water` | transparent (the sea from orbit) | same |
| PBR-lite Water Overlay | Water | `fs_water` | overlay (the sea while `water_depth_write` holds) | same |
| PBR-lite Shell Transparent | Shell | `fs_shell` | premultiplied blend | same |
| PBR-lite Cloud Transparent | Cloud | `fs_cloud` | transparent | same, on a background thread |
| Sun Shadow | none | none (depth only) | standard Z into the sun map | same |
| Sun Shadow Alpha | none | `fs_shadow` | as above, with cutouts | same |
| Patch Batch Render | Terrain | `fs_terrain` | opaque, batch module | same |
| Patch Batch Shadow | none | `fs_shadow` | sun shadow, batch module | same |
| PBR-lite Skinned Surface Render | People | `fs_people` | opaque, skinned module | `build_skinned_surface_pso` (`pipeline.rs:1758`, from `skinning.rs` `spawn_vs_pso`) |
| Skinned Shadow | none | none | depth only, into the shadow maps | beside it |
| Skinned Shadow Alpha | none | `fs_shadow` | cutouts | beside it |
| Single Hairs Depth | none | `fs_strand_depth` | depth only, single hairs of somebody close | `build_single_hairs_pso` (from `strands.rs`) |
| PBR-lite Single Hairs Render | People | `fs_people` | where that depth stands, no depth write | beside it |

(Every label ends in " Pipeline" in the code.) Beside the registry:

- **The shadow atlas twins** (`ATLAS_TWINS`, `pipeline.rs:2503`): the eleven rows that keep
  `HAS_SHADOW_ATLAS` live each have a twin with it compiled out, installed while Room light shadows
  is Off and built on a background thread when the level crosses Off (`Pipeline::want_shadow_atlas`).
  A start builds only the variant asked for.
- **Exempt from the registry**, because their entries are no class entry: the three cloud fullscreen
  pipelines (`fs_cloud_screen`, `fs_cloud_light_bake`, `fs_cloud_shade`) and the emission
  pass (`fs_emission_pass`). The test `every_megashader_pso_builder_asks_the_registry` lists them.
- **At start**, `Pipeline::new` compiles 23 pipelines side by side on threads with 64 MiB stacks
  (`COMPILE_STACK_BYTES`) and leaves the cloud pair (Cloud Transparent and the cloud march) to a
  background thread; the frame draws no clouds until `poll_deferred_pipelines` installs them.

### 2.6 Bind groups 0 to 3

Four groups is wgpu's baseline maximum, so every group is full of unrelated things that share a
binding slot by necessity. The layouts are made once in `Pipeline::new` (`pipeline.rs:321` to `:752`).

**Group 0, the frame** (`camera_bind_group`, `pipeline.rs:4276`, the one constructor):

| Binding | Resource | What |
|---:|---|---|
| 0 | uniform `CameraUniforms` (992 bytes) | view-projection, eye, sun, packed lanes (vertex and fragment) |
| 1 | storage `scene_lights` | the uncapped light list, 64 bytes a light |
| 2, 3 | storage `tile_counts`, `tile_indices` | the 16 x 9 light tiles, 64 lights a tile (`light_tiles.rs`) |
| 4 | storage `env_regions` | environment regions, 48-byte records ([environment-fields.md](environment-fields.md)) |
| 5, 6, 7 | texture, sampler, storage | the room probe atlas and room table ([room-gi.md](room-gi.md)) |
| 8, 9, 10 | depth texture, comparison sampler, storage | the shadow atlas and its table |
| 11 | texture (non-filterable) | the transmittance atlas (glass and film) |
| 12, 13 | 2D array texture, sampler | the colour pyramid behind a frosted film |

**Group 1, the object.** For the classic module, one `ObjectUniforms` (model, normal matrix, last
frame's model: 192 bytes) at a dynamic offset in a buffer of 256-byte slots (`MAX_OBJECTS` 16,384).
The terrain-batch module binds one 64-byte rotation instead (`patch_bind_group_layout`), the skinned
pipelines their own group 1, the emission pass its own (uniform plus scene depth), and the reflections
pass its own (bindings 3 to 10: uniform, scene depth, surface target, motion, sky cube, sampler, which
room has which picture, the rooms' pictures).

**Group 2, the material:** one `MaterialUniforms` (`base_color`, `params` = metallic, roughness,
type, emissive or per-type data, `params2` = per-type data), vertex and fragment.

**Group 3, textures:** the material's albedo plus the engine-global set, 16 bindings:

| Binding | Resource | What |
|---:|---|---|
| 0, 1 | texture, sampler | the material's albedo (or a 1 x 1 white fallback) and its sampler (the shared one: u repeats, v clamps; or the bark's tiling sampler) |
| 2, 3, 4 | 3D textures, repeat sampler | cloud shape and detail noise volumes |
| 5 | texture | the live weather map (cloud fraction) |
| 6, 7 | depth texture, comparison sampler | the far sun shadow map; each material has a second group 3 with a dummy depth here, for the shadow pass that writes that map (`AlbedoBindGroup`) |
| 8 | uniform `ShadowUniforms` | the sun shadow matrix and frame parameters |
| 9, 10 | 2D array texture, sampler | the ground material layers |
| 11 | 2D array texture | the ring floor's far homes seen from above (`renderer/plot_pictures.rs`); every other material binds the ground array there, unread |
| 13 | texture | the sky-view table |
| 14 | texture | the tree card atlas (the cloud profile atlas for the cloud shell) |
| 15 | texture array of 12 (vertex and fragment) | the sea's waves |

What the fragment stage's layout uses against the limits the world's device asks for
(`wgpu::Limits::default()`, `gpu_choice.rs` `Tier::Standard`):
**14 of 16 sampled textures** (4 in group 0, 10 in group 3; binding 12 left the layout
2026-12-22), 7 of 16 samplers, 6 of 8 storage buffers, 4 of 12 uniform buffers. A new texture
binding therefore has two slots left; past them the next step is a texture binding array.

Every `create_bind_group` built from a layout must carry every binding of it: group 3 has several
creation sites, one of them built lazily when a textured material first loads
(`material_bind_groups.rs`, the v0.1029 to v0.1038 world-entry panic). `tests/bind_group_entry_lint.rs`
checks every site against its layout.

### 2.7 Vertex inputs

Slot 0 is the mesh's `Vertex` (position, normal, uv: 32 bytes, `crates/humanity-core/src/vertex.rs`);
slot 1 per-instance data (patch translation and fade, grass tiller transform; a 48-byte zero dummy
for classic draws); slot 2 the vertex's position last frame for the motion target (a compute-skinned
body's last pose, otherwise the mesh's own buffer again). A new draw site binds all three.

### 2.8 The other live shaders

Besides the 41 parts, these files under `assets/shaders/` are loaded, each by the module named:

| Shader | Loaded by | What |
|---|---|---|
| `skinning_vs.wgsl` | `skinning.rs` (appended to the megashader) | `vs_skinned` |
| `skinning.wgsl` | `skinning.rs`, `shadow_pool.rs` | compute skinning of near bodies |
| `taa.wgsl` | `taa.rs` | the TAA resolve (compute) and sharpen |
| `present.wgsl` | `scene_target.rs` | the present pass: clamp, glare, dither |
| `sun_vis.wgsl` | `sun_glare.rs` | the Sun's visibility taps |
| `godrays.wgsl` | `godrays.rs` | god rays |
| `near_shade.wgsl` | `near_shade.rs` | the dark close to things and contact shadows |
| `view_distance.wgsl` | `view_distance.rs` | how far off everything is |
| `hdr_display.wgsl` | `hdr_display.rs` | lays the menus, or a page, on an HDR display |
| `bloom.wgsl` | `bloom.rs` | the glow round bright lights (compute) |
| `sun_glare.wgsl` | `sun_glare.rs` | the shape of the Sun's glare, in front of the two that need it (`present`, `exposure_meter`) |
| `exposure_meter.wgsl` | `exposure.rs` | counts the picture's light for the eyes that adapt (compute) |
| `cloud_resolve.wgsl` | `cloud_resolve.rs` | cloud accumulation |
| `cloud_composite.wgsl` | `cloud_composite.rs` | cloud composite |
| `sky_view_lut.wgsl` | `sky_view.rs` | the sky-view table |
| `sky_cube.wgsl` | `sky_cube.rs` | the sky as a cube with a mip for each roughness (compute) |
| `room_capture.wgsl` | `room_capture.rs` | a room's picture filtered for each roughness (compute) |
| `film_blur.wgsl` | `film_blur.rs` | the colour pyramid behind a film (compute) |
| `shadow_atlas_instanced.wgsl` | `local_shadows.rs`, `shadow_gpu.rs` | the atlas fast path and plain draw sets |
| `shadow_atlas_cutout.wgsl`, `shadow_atlas_sway.wgsl` | `shadow_gpu.rs` | card-hair and swaying draw sets |
| `shadow_cull.wgsl` | `shadow_gpu.rs` | the GPU caster cull (compute) |
| `shadow_transmit.wgsl` | `shadow_transmit.rs` | partial casters into the transmittance atlas |
| `tree_card_cull.wgsl` | `tree_card_cull.rs` | the tree card cull (compute) |
| `room_probes_update.wgsl` | `room_probes_gpu.rs` (with `85-room-gi.wgsl`) | room probe update (compute) |
| `particle_pool.wgsl`, `particle_sprites.wgsl` | `particle_pool.rs` | every particle: its simulation (compute) and its drawing |
| `effect_surface.wgsl`, `effect_strip.wgsl` | `effect_shapes.rs` | effects' glowing surfaces, beams, bolts and trails |
| `effect_bend.wgsl` | `effect_bend.rs` | what bends the picture behind it |
| `effect_look.wgsl`, `effect_outline.wgsl` | `effect_looks.rs` | the finished picture's look, and the line round what can be used |
| `stars.wgsl`, `star_halo.wgsl`, `galaxy_glow.wgsl` | `stars.rs` | stars, halos, the Milky Way glow |

All are embedded with `include_str!` at compile time except the three star shaders, which
`stars.rs` reads from disk at start (`assets/shaders/` under the working folder, then beside the
exe) and replaces with an embedded copy when absent. Two more live outside `assets/`:
`src/gui/model_view/model_view.wgsl` and `model_view_blit.wgsl` (the model viewer widget). A few
shaders are WGSL strings in Rust: the billboard bake (`billboard_bake.rs` `BAKE_WGSL`), the line
pipeline (`line.rs` `LINE_SHADER`), and the star shaders' fallbacks.

### 2.9 The 36 unused files

These are under `assets/shaders/` and named by no `.rs` file, test, web page or script, and by no
data file except the coordination lane notes (`data/coordination/`) (checked 2026-12-11), so
nothing compiles them: `astro_turf`, `basic`, `carpet_tile`,
`constellation_lines`, `drywall`, `earth`, `ghost_preview`, `granite_tile`, `hexagon_marble`,
`jupiter`, `mars`, `mercury`, `moon`, `neptune`, `orbit_ring`, `particle`, `pbr`, `planet_clouds`,
`planet_surface`, `plank_wood`, `pluto`, `polished_concrete`, `procedural_material`,
`rubber_flooring`, `saturn`, `star`, `steel`, `stone_sapphire`, `uranus`, `venus`, and
`procedural/{aperiodic, brick, concrete, fabric, metal, wood}`. What they once drew is done today by
material types (planets by 12, 18 and the shells; the procedural floors by types 0 to 11) or by
`stars.wgsl` and the line pipeline. They still ship in every release (`scripts/lib/release-files.js`
copies `assets/shaders/` whole). Nothing here deletes them; that is the orchestrator's call.

### 2.10 Shader hot reload

- **What reloads:** the 28 megashader parts, nothing else. `Renderer::poll_shader_reload`
  (`renderer/mod.rs:2172`, called once a frame from `engine/frame_dev_ipc.rs:20`) checks once a
  second for a newer modification time among `assets/shaders/pbr/*.wgsl` (`pbr_parts_mtime`), found
  beside the exe or up its parent folders (`find_shaders_dir`). A modification-time poll, not a
  file watcher, because the watcher delivered no events through the rig's folder junction.
- **The gate:** the reassembled source and its batch variant each pass `validate_wgsl` (naga parse
  and full validation, every required entry point present, every switch declared, and
  `check_hlsl_expressible`, which refuses a function returning an array: naga accepts it and the
  DirectX 12 compilers do not, the v0.1101 boot failure). A rejected save logs
  `[HotReload] megashader REJECTED (old pipelines kept)` and the game carries on.
- **The rebuild:** `Pipeline::recreate_pipelines` rebuilds the registered pipelines it built, the
  cloud fullscreen pipelines and the emission pass with the layouts it already has, so every bind
  group stays valid and the world keeps running.
- **What it does not reach:** the three skinned pipelines (compiled from `boot_pbr_source()` in
  `skinning.rs`, not rebuilt by `recreate_pipelines`), and every shader in section 2.8 (compiled in).
- **At start the embedded copy wins.** `boot_pbr_source` uses the parts compiled into the exe; an
  edit made before launch is not seen until a part changes while the game runs. `HUMANITY_SHADERS_FROM_DISK=1`
  boots from the on-disk parts (refusing a tree that fails the gate), and `probe-sweep.js
  --reload-shaders` touches the rig's copy after world entry. Same-boot A/B measurement goes through
  `scripts/probe-hot-ab.js`.
- **Shared checkout warning:** a game whose exe sits under `C:\Humanity` polls the repo's own
  `assets/shaders/pbr/`, so saving a part there hot-reloads into that running game.
- `ShaderLoader`'s `load`, `watch`, `poll_changes` and `recompile` (a file watcher and a module map)
  have no caller; only `ShaderLoader::new` and `load_embedded_pbr` are used.

### 2.11 DXC and FXC on Windows

wgpu's DirectX 12 backend hands naga's HLSL output to one of Microsoft's compilers: **DXC** (the
newer one) when `dxcompiler.dll` sits beside the exe (`dxc_beside_exe`, `renderer/mod.rs:1016`;
loaded dynamically, v0.865), otherwise **FXC** (the older one, named explicitly so wgpu does not
load some other `dxcompiler.dll` from the search path, a copy the project never chose and whose
licence is not its to rely on). FXC spent 17 to 21 s of every start on the megashader and cannot compile the
cloud march at all (its thread overflowed a 64 MiB and a 1 GiB stack, BUG-204), so an FXC run builds
the other 18 pipelines and leaves the clouds off, saying so in `game.log`
(`HUMANITY_FXC_CLOUDS=1` tries anyway). Release zips carry DXC; `scripts/dxc-beside-exe.js` puts it
beside `target/release` for `just launch-bg`, and `scripts/tests/dxc-dlls.test.js` checks it. The
licence terms for shipping it are in
[2026-11-21-dxc-redistribution.md](../reference/findings/2026-11-21-dxc-redistribution.md).
Windows asks only for DirectX 12; other systems try Vulkan or Metal, then OpenGL
(`gpu_choice.rs` `backend_passes`), where none of this applies.

## 3. Data and modding

- **The type space is code.** What a type looks like is a branch in a WGSL entry; there is no data
  file of material types. Which type a thing uses is often data: a room's floor and walls in
  `data/blueprints/homestead_layout.ron` (`material_type: 0` to `3`), a film's transmission and
  scatter in `data/garden/grow_media.ron`, the ground layers in `data/ground/materials.ron`
  (described in the ground textures code, `renderer/ground_textures.rs`).
- **Editing a shader** is editing text: the parts under `assets/shaders/pbr/` ship beside the exe in
  every release, and a save while the game runs hot-reloads (section 2.10). An edit made while the
  game is closed is ignored at the next start unless `HUMANITY_SHADERS_FROM_DISK=1` is set.
- **Safe to change:** the body of one type's branch inside its class entry, constants that no CPU
  twin mirrors. **Check first:** a constant with a Rust twin (many are pinned by lockstep tests that
  read the assembled source: about twenty files under `src/renderer/`, among them `water.rs`,
  `atmosphere.rs`, `clouds.rs`, `ground_textures.rs` and `lattice_noise.rs`), anything in `00-bindings-vertex.wgsl` (layouts must match the Rust side), the switches.

## 4. Interfaces

- **Material registration** (`materials.rs`): `add_material`, `add_material_typed`,
  `add_material_full`, `add_textured_material`, `add_material_with_albedo_view`, `bark_material`,
  `add_character_material`, `add_material_like`, and the `update_material_*` and
  `set_material_*` family. Type constants: `MATERIAL_TYPE_SCREEN`, `MATERIAL_TYPE_CHARACTER`,
  `MATERIAL_TYPE_HAIR` (`materials.rs`), `MATERIAL_TYPE_FILM` (`engine/fruiting_tent.rs`).
- **Group 3 builders** (`material_bind_groups.rs`): `build_material_texture_bind_group`,
  `build_albedo_group_from_view`, `build_albedo_group_from_view_b14`.
- **Pipeline choice:** `pipeline::shader_class`, `Pipeline::opaque_for`, `transparent_for`
  (`None` while the cloud pair compiles), `overlay_for`, `pso_constants`, `pso_fragment_entry`,
  `pso_row`, `atlas_label`.
- **Shader source:** `shader_loader::assembled_pbr_source` (the one source every pipeline and every
  source-scanning test reads), `boot_pbr_source`, `batched_variant_of`, `validate_wgsl`,
  `required_entry_points`. `shader_loader/wgsl_eval.rs` runs pure WGSL functions on the CPU for
  lockstep tests.
- **Settings and switches:** `HUMANITY_SHADERS_FROM_DISK`, `HUMANITY_FXC_CLOUDS`; Room light shadows
  picks the atlas twin variant.

## 5. Rules that must stay true

- **Six class entries, no `fs_main`.** A heavyweight branch gets its own switch, lives in one entry,
  is off in every pipeline that cannot draw it, and its switch is the guard's first operand.
  `permutation_tests` (`pipeline.rs:3218`): `each_shell_dispatch_is_guarded_by_its_switch_inside_its_class_entry`,
  `each_class_entry_reads_exactly_its_live_switches`,
  `the_fragment_entries_are_the_class_entries_the_shadow_twin_and_the_exempt_passes`.
- **The registry is exact.** `the_registry_covers_exactly_the_sixteen_megashader_psos`,
  `every_megashader_pso_builder_asks_the_registry`, `every_atlas_live_pso_has_a_twin_and_only_those`.
- **The classifier matches the entries.** `shader_class_is_pinned_to_the_class_entries`.
- **The cutouts match `fs_shadow`.** `shadow_cutout_tests` and `cutout_type_bands_match_the_shader`.
- **Every opaque scene pipeline writes motion.** `taa_motion_tests::every_scene_pso_writes_motion`.
- **The assembled source validates,** with and without the batch swap:
  `embedded_pbr_shader_parses_and_validates`, `batched_variant_parses_and_validates`.
- **Bind groups carry every binding** (`tests/bind_group_entry_lint.rs`) and **every scene
  pipeline uses the scene format** (`tests/scene_format_lint.rs`).
- **No shader or pipeline cache across runs** (CLAUDE.md): make the cold path fast instead.
- **Verify by booting and entering the world** (`just verify-runtime`); `cargo check` cannot see a
  bind group or limit mismatch.
- **`90-fragment-main.wgsl` is the shared tail of every branch:** more than two or three agents in
  the same branch at once is a correctness hazard ([docs/ai/renderer.md](../ai/renderer.md)).

## 6. Limits and known gaps

- **Two sampled-texture slots left** in the fragment layout (14 of 16, checked against the code
  2026-12-22): group 3 binding 11 is the ring floor's far homes
  ([ship-generator.md](ship-generator.md) rung 3b) or, for a type 30 model, its surface picture, or for the floor map its mist (no
  material is two of them), and binding 12 is gone. The two held the
  atmosphere's tables, which no megashader code read.
- **The classifier test pins types 0 to 24 only** (`EXPECTED_CLASS_BY_TYPE`, "types 0..=24 are the
  shipped type space"); types 25 to 31 ship and fall to Surface by default, untested by that table (type 30's class is
  held by `what_a_shiny_model_reflects_is_guarded_by_its_switch_and_its_type`).
- **Hot reload misses the skinned pipelines,** and an edit made before a start is ignored without
  `HUMANITY_SHADERS_FROM_DISK=1`.
- **Under FXC the clouds are off with no word on screen,** only a `game.log` line; CLAUDE.md's
  hardware notice rule asks for a message where the person meets it.
- **Stale comments in the code** a newcomer will meet: the `PSO_REGISTRY` doc says "Thirteen rows"
  and `RebuiltPipelines` "the thirteen" (16 today); `MaterialUniforms.params2` says only the cloud
  shell uses it; `materials.rs` calls 17 and 18 "gas giant bands" (17 is the Sun); the
  `shader_loader.rs` header says every `assets/shaders/*.wgsl` reloads; `renderer/mod.rs:1223` names
  `pbr_simple.wgsl`, which no longer exists.

## 7. What is next

Written plans: the renderer roadmap's later rungs add material lobes as data (4a: sheen, clearcoat,
anisotropy), decals and surface relief ([renderer-roadmap.md](renderer-roadmap.md) sections 5, 7, 8
and 12); [hdr-scene-target.md](hdr-scene-target.md) increment 5 moves the tone curve out of
`frag_tail`. [procedural-plants.md](procedural-plants.md) is a design for crop visuals, unbuilt.

Suggestions (mine, not plans): delete the 36 unused files and the unused `ShaderLoader` methods
(KISS), with a lint that every file under `assets/shaders/` is named by a `.rs` file; extend
`EXPECTED_CLASS_BY_TYPE` to 27.

## 8. Where to look

- `src/renderer/pipeline.rs`: layouts, `ShaderClass`, `shader_class`, the switches, `PSO_REGISTRY`,
  `ATLAS_TWINS`, `build_all_pipelines`, `recreate_pipelines`, and the tests named in section 5.
- `src/renderer/materials.rs`: material slots, type constants, the type list comment.
- `src/renderer/material_bind_groups.rs`: group 3 entry lists.
- `src/renderer/shader_loader.rs`: `PBR_PARTS`, assembly, the batch variant, `validate_wgsl`.
- `src/renderer/mod.rs`: module creation at start (`:1222`), `dxc_beside_exe`, `poll_shader_reload`.
- `src/renderer/skinning.rs`: the skinned module and its three pipelines.
- `src/renderer/shadow_cutout.rs`: which types cut out in the shadow pass.
- `assets/shaders/pbr/`: the 28 parts; `assets/shaders/README.md`: the short list of live files.
- `crates/humanity-core/src/vertex.rs`: `Vertex`, `SkinnedVertex`.
- Tests: `pipeline.rs` (`permutation_tests`, `shadow_cutout_tests`, `taa_motion_tests`),
  `shader_loader.rs` tests, `tests/bind_group_entry_lint.rs`, `tests/scene_format_lint.rs`.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 10a6f884b:docs/design/shader-organization.md`.

- `shader-organization.md` (at 10a6f884b): the 2026-07-26 split of the megashader's source into numbered parts and the 2026-09-18 class table. It answered the operator's question "Is there any particular reason you didn't break each shader down to its own file? Wouldn't a bunch of individual shader files be better than a single monolithic file?": one shader program, its source in parts, as this document describes.
