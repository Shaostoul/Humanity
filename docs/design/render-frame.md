# The render frame: every GPU pass the 3D world draws, in order

**Status (2026-12-11):** built, and the order below is read from the code at main `b1919a3f8`. The
float scene target and its one dither are built (2026-09-27), and the scene target has held light,
shown through one tone curve in the present pass, since 2026-12-22
([hdr-scene-target.md](hdr-scene-target.md)). Temporal
anti-aliasing is built (rung 1a and 1b, 2026-11-13); "Edges only" (rung 1c) is planned. The shadow
atlas is built (2026-11-10, GPU-driven casters 2026-11-13). The glow round bright lights is built
(rung 5b, 2026-12-23).
**Code:** `src/engine/frame_world_passes.rs` (the order), `src/renderer/celestial.rs`,
`scene_draw.rs`, `overlay_draw.rs`, `local_shadows.rs`, `taa.rs`, `scene_target.rs`,
`src/engine/frame_ui_paint.rs`, `src/engine/frame_tail.rs`. **Data:** none of its own; it reads the
Settings toggles (`data/gui/graphics_settings.ron`, `data/gui/shadow_levels.json`).
**Related:** [frame-loop.md](frame-loop.md) (the engine's stages around this one),
[materials-and-pipelines.md](materials-and-pipelines.md) (the shaders and pipelines each pass binds),
[hdr-scene-target.md](hdr-scene-target.md), [local-light-shadows.md](local-light-shadows.md),
[sun-cascades.md](sun-cascades.md), [mirrors.md](mirrors.md), [frame-cost-arc.md](frame-cost-arc.md),
[resource-budgets.md](resource-budgets.md), [renderer-roadmap.md](renderer-roadmap.md), and the
renderer rules in [docs/ai/renderer.md](../ai/renderer.md).

## 1. What it is for

A **pass** is one batch of GPU work that writes into a set of textures (its **targets**): a render
pass rasterises triangles, a compute pass runs a program over a grid. A frame of the 3D world is
about thirty of them. This document is the map: which pass runs when, what it writes, what it
reads, and which timer measures it. It is about the GPU. The engine's stages that build the draw
lists and call these passes are in [frame-loop.md](frame-loop.md) (the world passes are stage
`frame_world_passes` there).

Three words recur:

- The **scene target** (`renderer/scene_target.rs` `SceneTarget`): an `Rgba16Float` colour texture
  the size of the window that holds light. Every world pass draws into it; the **present pass** shows
  it on the window's swapchain image at the end, through the one tone curve, and egui (the app's
  pages and overlays) draws after that.
- The **motion target** (`taa::MOTION_FORMAT`, `Rgba16Float`): beside the scene colour in every
  opaque pass, it records where each pixel's surface was last frame, for temporal anti-aliasing.
- The **surface target** (`reflect::SURF_FORMAT`, `Rg32Uint`): the fourth target of every opaque pass,
  what the reflections pass must know of the surface in each pixel. The third is each surface's word on its
  light, for the near shade (`near_shade::SHARE_FORMAT`). Both are made, cleared and swapped with the motion
  target (`taa::SceneBuffers`).
- The **depth buffer** (`Renderer::depth_view`, `Depth32Float`, reverse-Z: cleared to 0.0, nearer is
  larger). One buffer, but **cleared three times a frame**: by the celestial pass (planet scale, far
  plane at 1e13 m), by the scene pass (the home and everything near), and by the overlay pass (the
  editor gizmos). So nothing after the scene pass can read the planet's depth.

## 2. How it works

### 2.1 The passes, in order (the main view, a frame with the world shown)

When a page covers the world, `frame_world_passes::run` only clears the swapchain image
(`acquire_surface_cleared`) and none of this runs.

| # | Pass (wgpu label) | Code | Writes | Reads | Timer |
|---|---|---|---|---|---|
| 1 | Star Pass | `frame_world_passes.rs:86`, `stars.rs` | scene colour, **cleared to black**; no depth | camera | `gpu.stars` |
| 2 | (CPU) lights and tiles | `set_point_lights`, `update_light_tiles` | group 0 bindings 1 to 3 | the frame's lights | `cpu.*` only |
| 3 | (CPU) TAA frame start | `taa.rs:409` `taa_begin_frame` | this frame's jitter, last frame's matrices, history kept or reset | camera, station offset | none |
| 4 | Shadow atlas: skinning, cull, Near Sun Shadow Pass, Room Light Shadow Pass, Partial Caster Shadow Pass | `local_shadows.rs:1207` `render_shadow_atlas` | the shadow atlas (depth), the transmittance atlas, the shadow table | the scene, see-through, ghost, people and celestial build lists | `gpu.skinning`, `gpu.shadow_near`, `gpu.shadow_local`, `gpu.shadow_partial` |
| 5a | Tree card cull (compute) | `celestial.rs:692`, `tree_card_cull.rs` | compact card index ranges, indirect draws | patch arena, camera and light uniforms | `gpu.card_cull` |
| 5b | Sun Shadow Pass | `celestial.rs:727` | the far sun map, 4096 x 4096 depth, standard Z (cleared to 1.0) | the celestial list | `gpu.shadow` |
| 5c | Sky-view table | `celestial.rs:939`, `sky_view.rs` | the sky-view table (group 3 binding 13) | atmosphere tables | `gpu.sky_view` |
| 5e | Cloud Light Bake, Cloud Shade, Cloud March, cloud resolve | `celestial.rs:1335` to `:1480`, `cloud_shade.rs`, `cloud_resolve.rs` | cloud sun-shadow atlas; the map of the clouds' shade, copied beside the sky's table; the quarter-size march pair; the half-size accumulation pair | noise, weather, last frame's accumulation | `gpu.cloud_light`, `gpu.cloud_shade`, `gpu.cloud_screen`, `gpu.cloud_resolve` |
| 5f | Celestial Pass | `celestial.rs:1507` | scene colour (loaded), motion (**cleared**), depth (**cleared**) | far sun map, shadow atlas, every group 0 and 3 texture | `gpu.celestial` |
| 5g | Cloud composite (camera outside the air) | `celestial.rs:1682`, `cloud_composite.rs` | scene colour, premultiplied over | depth, the accumulation | `gpu.cloud_composite` |
| 5h | Emission pass (camera below the aurora's floor) | `celestial.rs:1693`, `emission_pass.rs` | scene colour, additive | depth | `gpu.aurora` |
| 5i | Celestial Transparent Pass | `celestial.rs:1697` | scene colour (blended), motion mask; depth only for the sea inside the air | depth | `gpu.celestial_t` |
| 5j | Cloud composite (camera inside the air), then emission (above the floor) | `celestial.rs:1846`, `:1853` | scene colour | depth | as 5g, 5h |
| 6 | Sun visibility taps | `sun_glare.rs:323` `render_sun_vis_onto` | a 1 x 1 share of the Sun's disc seen | the celestial depth (64 taps) | `gpu.sun_vis` |
| 7 | Celestial Line Pass | `overlay_draw.rs:336` | scene colour | depth (test only) | `gpu.celestial_lines` |
| 7b | A flash of lightning (2026-12-23), while there is one | `lightning.rs` `render_flash_onto`, `lightning.wgsl` | scene colour, added | the celestial depth, the clouds' picture and how far off each begins | `gpu.lightning` |
| 8 | God rays | `scene_draw.rs:596`, `godrays.rs` | scene colour, screen blend | the celestial depth | `gpu.godrays` |
| 9 | The ground's distance (compute, 2026-12-23), while the near shade is on or there is something in the air | `view_distance.rs` `read_ground_distance`, `view_distance.wgsl` | how far off a planet's ground is, metres | the celestial depth, before row 11 clears it | `gpu.view_distance` |
| 10 | Room probe update (compute) | `engine/room_gi.rs` `before_scene`, `room_probes_gpu.rs` | the room probe atlas (group 0 binding 5) | the room table | `gpu.room_probes` |
| 11 | Scene Overlay Pass (despite the label, the opaque near scene) | `scene_draw.rs` `render_scene_onto`, `scene_share.rs` `hand_over_scene` | scene colour (loaded), motion (cleared only if no celestial pass ran), depth (**cleared**) | everything group 0 and 3 hold; compute-skins near bodies first. Since 2026-12-25 only what can be in view (`in_view.rs`), and cut into up to five passes after each other, written down and finished on as many cores; all are timed as one. Since 2026-12-26 a pass without colours goes before them, with every solid thing for its depth, so that what is hidden is never lit: the same picture dot for dot, and at 20:00 the scene took 22 ms in place of 36 in home 1's garden and 20 in place of 36 on the square (RTX 4070, 2560x1387, everything at its best). Showcase `depth_first` "0" leaves it out | `gpu.skinning`, `gpu.scene` |
| 11b | The far gardens' pictures (2026-12-21) | `frame_world_passes.rs` after `render_scene_onto`, `plant_impostors.rs` `render_impostors_onto` | scene colour, motion and depth (all loaded; depth written) | the picture arrays (its own group 1), the camera (group 0); its instances from `plot_gardens::impostor_instances`. Skipped when none are in reach or Far gardens is off | `gpu.impostors` |
| 11c | The near shade (2026-12-23): the scene's distances joined to the ground's (compute), the answers, then multiplied over | `view_distance.rs` `view_distance_scene`, `near_shade.rs` `render_near_shade_onto`, `near_shade.wgsl` | the distances and four smaller copies; a picture of answers; then scene colour, multiplied | the scene depth, each surface's word on its light (row 11's third target), the lamps | `gpu.view_distance`, `gpu.near_shade`, `gpu.near_shade_over` |
| 11c2 | Sky Cube (compute), then Reflections (2026-12-22) | `frame_world_passes.rs` after the near shade, `reflect.rs` `render_reflections_onto`, `sky_cube.rs` | the sky cube (only on a planet); then scene colour, added | the sky's picture; the surface target, motion, depth, the rooms and the ring (group 0), the sky cube, the rooms' pictures. Skipped with Surface reflections off | `gpu.sky_cube`, `gpu.reflect` |
| 11d | The sea near the eye (2026-12-23): a copy of the scene with its distances, then the water over it | `clear_water.rs` `render_clear_water_onto`, `scene_copy.rs`, `92-clear-water.wgsl` | the copy; then scene colour, motion, a depth picture of its own | the copy, the joined distances, and the camera and patch blocks kept from the planet's pass (`keep_for_clear_water`), which leaves the sea out while this runs | `gpu.scene_copy`, `gpu.clear_water` |
| 11e | Fountains (2026-12-24): the pool stepped and the drops flown (compute), the skin of the thrown water found at full and half size and evened out, then the pool over a copy of the scene and the thrown water over another | `moving_water/mod.rs` `render_moving_water_onto`, `moving_water/draw.rs`, `moving_water/*.wgsl` | the pool's cells; the bits in the air; four pictures of distances and thickness; then scene colour, motion, marks, depth, only the fountain's part of each | the copies, the joined distances, the camera's block, the lamps round it | `gpu.water_pool`, `gpu.water_thrown`, `gpu.water_skin`, `gpu.water_copy`, `gpu.water_look` |
| 12 | Film blur, then Transparent Pass, farthest first ([see-through-order.md](see-through-order.md)) | `scene_draw.rs:376`, `see_through.rs`, `film_blur.rs` | the film colour pyramid; then scene colour (blended), motion mask | scene colour and depth | `gpu.film_far`, `gpu.film_blur`, `gpu.transparent` |
| 12b | Light in the air (2026-12-23): the cells, their sums (compute), then laid over | `lit_air.rs` `render_lit_air_onto`, `lit_air.wgsl`, `lit_air_through.wgsl` | a flat picture of 160 x 90 x 64 cells, its sums front to back; then scene colour (blended) | what the surface shader binds, last frame's cells, depth, row 9b | `gpu.lit_air`, `gpu.lit_air_sums`, `gpu.lit_air_over` |
| 13a | With Render scale below Native, in 13's place: Upscale (compute), Upscale Stretch, Upscale Sharpen | `render_scale.rs` `upscale`, `upscale.wgsl` | the window-sized history, scene, depth, motion and distances; the two sets of pictures change places | the world-sized ones, last history and last depth | `gpu.taa` |
| 13 | TAA Resolve (compute) and TAA Sharpen | `taa.rs:644` `taa_resolve` | the history (ping-pong); the sharpened result back into the scene target | scene colour, motion, depth, last history | `gpu.taa` |
| 13b | Edges only (2026-12-23), in row 13's place when that is the anti-aliasing chosen: the edges found (compute), then smoothed | `edges_only.rs` `smooth_edges`, `edges_only.wgsl` | a copy of the light and a picture of edges; then scene colour | scene colour | `gpu.edges_only` |
| 14 | Overlay Pass (editor gizmos) | `scene_draw.rs:504` | scene colour, motion (loaded), depth (**cleared**) | none | `gpu.overlay` |
| 15 | World Line Pass | `overlay_draw.rs:53` | scene colour | depth (test only) | `gpu.lines` |
| 16 | Effects (2026-12-22): the particles' step (compute), then particles, surfaces, beams and trails together, farthest first | `overlay_draw.rs` `draw_effects_onto`, `particle_pool.rs`, `effect_shapes.rs` | scene colour, blended | depth (test, and read for soft edges) | `gpu.particles_sim`, `gpu.particles` (and `gpu.particles_one`, the one effect the effects row is measuring) |
| 16b | Bends: how far to push (half size), then the scene pushed. Skipped while nothing bends | `effect_bend.rs` | scene colour | a copy of the scene, depth | `gpu.bends` |
| 17a | Counting the light (compute) | `exposure.rs`, `exposure_meter.wgsl` | a histogram, read back frames later | scene target, motion target (what each pixel is) | `gpu.exposure` |
| 17b | The glow round bright lights (compute) | `bloom.rs` `encode_bloom`, `bloom.wgsl` | its own half-size and smaller pictures | scene target | `gpu.bloom` |
| 17c | A camera's blur (2026-12-23), only while a person has turned it on: motion, then focus | `camera_blur.rs` `render_camera_blur`, `camera_blur.wgsl` | half-size pictures of its own; then scene target | scene target, motion, the joined distances | `gpu.motion_blur`, `gpu.depth_of_field` |
| 17d | Present. With an effect's look on, into a picture the look then draws from; then the line round what can be used | `effect_looks.rs` `finish_scene`, `scene_target.rs` `present_scene`, `present.wgsl` | the swapchain image, through the look somebody chose ([picture-looks.md](picture-looks.md)) and the one tone curve | scene target, the glow, the sun visibility, the glare uniform; the depth, for lines and warmth | `gpu.present`, `gpu.look`, `gpu.outline` |
| 17e | The world on an HDR display (2026-12-23), only on one: the present once more, toward the display's brightest | `hdr_display.rs` `encode_hdr_world`, `present.wgsl` `fs_bright` | the swapchain image, in 16-bit light; 17d and 18 then draw into pictures of our own | as 17d | `gpu.hdr_display` |
| 18 | egui Render Pass | `frame_ui_paint.rs:94` | the swapchain image (loaded) | egui's textures | `gpu.ui` |
| 18b | The menus over the world, on an HDR display only | `hdr_display.rs` `show_menus`, `hdr_display.wgsl` | the ordinary picture, then the swapchain image | the menus' own picture | `gpu.hdr_display` |
| 19 | (queue) present to the screen | `frame_tail.rs:111` `queue.present` | the window | | `cpu.present_wait` |

Step 4 must run before step 5f (the terrain under a person reads this frame's near sun view), step
5a after the patch uniforms are written and before step 5b, and steps 6 to 9 before step 11 (they
need the planet's depth, which step 11 clears). Each function's own doc comment states its place.

### 2.2 What the celestial pass draws

`render_celestial_onto` (`celestial.rs:73`) is the far world at planet scale, with its own far plane
and its own camera uniform packing (lanes poked by byte offset into `CameraUniforms`). Inside step
5f, in this order: the classic opaque list through `draw_opaque_objects` (one walk per material
class, cheapest fragments first, `pipeline::OPAQUE_CLASS_ORDER`); the batched terrain patches, one
multi-draw indirect carrying each patch's ground and then its kept tree cards
(`draw_patches_main`); and the instanced grass sward in one draw. Step 5i draws the atmosphere
shells, the cloud shell, the sea and the Sun's blended core, grouped by planet layer band
(`renderer/celestial_order.rs`, never by class), with the sea last whenever the camera is inside the
air or under water. Its cloud passes are summarised here only; the sun cache's contract is in
[cloud-sun-shadow-cache.md](cloud-sun-shadow-cache.md).

### 2.3 Shadows: two maps

- **The far sun map** (step 5b): 4096 square over plus or minus 1,500 m around the eye
  (`SUN_SHADOW_MAP_SIZE`, `SUN_SHADOW_EXTENT_M`, `renderer/mod.rs:165`), drawn from the celestial
  list only. It is group 3 binding 6.
- **The shadow atlas** (step 4): one square depth texture whose side comes from the Room light
  shadows level, holding the budgeted room lights' cube faces and spot views and the near sun tile,
  drawn from the scene lists. It is group 0 bindings 8 to 10, with the transmittance atlas (glass
  and frosted film letting part of the light through) at binding 11.

Which casters draw into which, the fast path, the GPU-driven draw sets and the measured costs are in
[local-light-shadows.md](local-light-shadows.md) and the shadow section of
[docs/ai/renderer.md](../ai/renderer.md). The near sun ladder's plan is
[sun-cascades.md](sun-cascades.md), whose increment 1 is the atlas's near sun tile.

### 2.4 Colour, tone mapping and the present

**The scene target holds light** (2026-12-22): linear radiance in the render's own units, where white
paper facing the noon Sun is about 0.8 and the Sun's disc about 36,000. Every scene shader writes it
through `light_out`, and every blend in the scene adds light as light adds. The present pass
(`present.wgsl` `fs_main`) mixes in **the glow** (`bloom.rs`: 4 parts in 100 of every pixel's light
land round it), adds the Sun's glare, puts the sum through the **one tone curve**
(`tone_curve`, an ACES fit: 7.24 and up shows as white), applies the **one dither** for the 8-bit
write, and encodes sRGB when the swapchain format asks.

The curve, its inverse and `light_out` are written once, in `assets/shaders/pbr/07-tone-curve.wgsl`:
a part of the megashader, and compiled in front of every other module that needs it
(`renderer/tone_curve.rs` `with_curve`, which also holds the CPU twin). Something whose colour was
chosen by how it looks on screen (a star's brightness, a map line, a particle, the zone colours) goes
through `tone_curve_inverse`, so the present shows the colour that was chosen. The cloud buffers
between the march and the composite hold shown brightness, because their averaging works in 0 to 1;
`cloud_composite.wgsl` turns the result back into light. Temporal anti-aliasing averages in a
reversible squeeze of its own (`taa.wgsl` `squeeze`), so one bright pixel cannot outweigh its
neighbours. `tests/tone_curve_lint.rs` refuses a second copy of the curve and a scene shader that
applies it.

### 2.5 Temporal anti-aliasing in the frame

Jitter and motion are stamped only into the main view's colour passes before the resolve (steps 5f,
5i, 11, 12, through `Renderer::colour_uniform` and the celestial pass's own write). The resolve (step
13) blends the frame into the history and sharpens it back into the scene target, so steps 14 to 16
draw unjittered over a resolved picture and write no motion. The rules for a new pass are in
[docs/ai/renderer.md](../ai/renderer.md), "Temporal anti-aliasing".

### 2.6 Off-screen views

Some frames draw the world more than once. Each **off-screen view** re-runs a subset of the passes
above into targets of its own, swapping in its own depth and motion buffers (`view_depth.rs`
`begin_view_depth`, `scene_target.rs` `begin_view_scene`, `mirror.rs` `mirror_begin`), and takes no
jitter. Which passes run is `engine/ipc.rs` `ViewPasses`:

| View | When | Passes | Timers |
|---|---|---|---|
| Camera screens | `engine/frame_load_screens.rs`, before the live passes, 10 Hz | `SceneOnly`: stars, then the opaque, transparent and overlay lists and the ring lines | `gpu.screen_*` |
| Mirror reflection | `engine/mirrors.rs` `render`, before the live passes, while a mirror is in view | the scene and transparent passes only, into the mirror's own target | `gpu.mirror_*` |
| A room's picture (2026-12-22) | `room_capture.rs` `draw_room_pictures`, after the mirrors: one face in turn, one frame in four, and every frame while a lamp changes; none at Surface reflections Off or Low | the opaque scene pass only, into a cube of its own; after the sixth face that cube is filtered (compute) | `gpu.room_pictures`, `gpu.room_pictures_filter` |
| Hi-res screenshot | `engine/ipc.rs` `capture_hires_screenshot` | `Everything`, at any size | as the main view |
| Maps world layer | `engine/map_view.rs` | `SkyOnly` (the star sky alone) in the solar-system band, otherwise `Everything` | as the main view |
| Maps plan tile | `engine/map_tiles.rs` | `Plan`: the scene objects on black | `gpu.map_tile_*` |

The camera screens skip the celestial and cloud passes on purpose: the cloud history is fitted to
the player's camera, and a second pose would poison it (the `SceneOnly` doc comment).

## 3. Data and modding

This system has no data file of its own. What a person can change lives in Settings > Graphics,
whose controls are rows in `data/gui/graphics_settings.ron` (text, editable, each with its cost line;
[graphics-settings.md](graphics-settings.md)), and the shadow atlas levels in
`data/gui/shadow_levels.json` (atlas side, lights, near sun tile and extent, taps; read at start, so a
change takes effect at the next start). The frame reads these each frame in
`frame_world_passes.rs` (lines 314 to 372): terrain detail distance,
tree silhouette distance, sun shadows, room light shadows level, frosted plastic, far gardens, shadow strength,
god ray intensity, water clarity, the near shade's level, anti-aliasing mode and sharpening. A slider at 0
skips its pass entirely (god rays).

The order of the passes is code, not data, and is not something to mod.

## 4. Interfaces

- **Called by:** `src/lib.rs:1185` calls `frame_world_passes::run`, then `frame_ui_paint::run` and
  `frame_tail::run` ([frame-loop.md](frame-loop.md)).
- **Calls into the renderer:** the public `Renderer` methods in the table's Code column.
- **The frame cost timers.** A GPU timer is a pair of timestamp queries around one pass,
  `Renderer::pass_timer("gpu.<id>")` or `compute_pass_timer`, read back a frame late through the
  query ring in `src/renderer/gpu_costs.rs` (at most 64 timed passes a frame). A CPU timer is a
  scope, `humanity_core::frame_costs::stage("cpu.<id>")`, at the top of each pass function. Both
  publish into `humanity_core::frame_costs`, which the Dev page's Performance tab shows; on an
  adapter with no timestamp queries `gpu.x` reads `cpu.x`. An off-screen view publishes under its
  own ids (`SceneView` in `gpu_costs.rs`). How the costs were cut and what each pass is allowed:
  [frame-cost-arc.md](frame-cost-arc.md) and [resource-budgets.md](resource-budgets.md).
- **The reuse switch** (`humanity_core::reuse::enabled()`; the Dev page's Performance tab, "Turn off
  all reuse"; `HUMANITY_NO_REUSE=1` for a rig). Each renderer reuse below asks it and, when it is
  off, works its result out again every frame:

| Reuse | Where it asks | With the switch off |
|---|---|---|
| TAA history and the motion book | `taa.rs:412` | discarded every frame (the picture aliases like Off) |
| Hashed alpha | `hashed_alpha.rs:117` | off (nothing would average the pattern) |
| Shadow atlas light ranking | `local_shadows.rs:1250`, `:1674` | ranking starts fresh (no hysteresis) |
| Shadow atlas caster arena | `local_shadows.rs:1265`, `shadow_gpu.rs:459` | every mesh copied in again |
| Cloud accumulation | `celestial.rs:448`, `cloud_resolve.rs:44` | dropped every frame |
| Cloud sun-shadow atlas | `cloud_temporal.rs:755`, `:496` | baked whole every frame |
| Film blur bind groups | `film_blur.rs:646` | made again every frame |
| The rooms' pictures | `room_capture.rs` `draw_room_pictures` | only the room you stand in has one, drawn whole every frame |
| Room probe residency | `room_probes_gpu.rs:882`, `room_probes.rs:1537` | every room re-seeded |
| Atmosphere tables | `mod.rs:2418` | generated and uploaded every frame (66 ms measured, the switch's largest cost) |
| Grass tiller mesh | `mod.rs:2310` | rebuilt every frame |
| Constellation lines | `stars.rs:2441`, `frame_world_passes.rs:65` | rebuilt every frame |
| Skinning's previous palette | `skinning.rs:187` | this frame's rows used (nobody moves on their own) |

  Every site declares itself with a `// reuse: site:` comment; `tests/reuse_switch_lint.rs` fails one
  that does not. Engine-side reuses (near trees, sky bodies, water lists) are in the engine stages.

## 5. Rules that must stay true

- **Every scene pipeline is built for the scene format** (`Renderer::scene_format`), never the
  swapchain's. `tests/scene_format_lint.rs`.
- **Every pass that draws before the resolve and writes depth writes the motion target**, through
  `taa::scene_targets`. `pipeline::taa_motion_tests::every_scene_pso_writes_motion`.
- **What a glossy surface mirrors is added once.** While the reflections pass follows
  (`camera.taa_hash.w`, set by `Renderer::reflections_follow`), an opaque surface packs itself into the
  surface target and leaves its mirror half out; in every other view it draws that half itself.
  `reflect::tests::the_mirror_half_is_added_once`.
- **A new pass that needs the planet's depth runs before the scene pass** (steps 6 to 9); after it,
  the depth buffer holds the near scene, then the gizmos.
- **The cloud shell and the patch draws read uniform buffers the card cull reads too:** the cull is
  dispatched after they are written and before the sun pass (`card_cull_dispatch`).
- **The animation clock is pinned at the celestial call site** for deterministic captures
  (`tests/rig_pin_lint.rs`).
- **One present bind group site** (`PresentPass::bind`), and every `create_bind_group` carries every
  binding of its layout (`tests/bind_group_entry_lint.rs`).
- **Verify a change to any of this by booting and entering the world** (`just verify-runtime`, or
  `node scripts/probe-sweep.js --only <vantage>`); a passing `cargo check` proves nothing about
  device limits or bind groups ([docs/ai/renderer.md](../ai/renderer.md)).

## 6. Limits and known gaps

- **Three depth spaces** mean no single end-of-frame depth buffer: motion must come from every pass,
  and post effects that want the planet's depth must run early.
- **The overlay pass clears depth when it draws.** So, while gizmos are on screen, the ring lines
  and particles after it test against the gizmos' depth rather than the scene's (read from
  `scene_draw.rs:533` and `overlay_draw.rs`; noticed while writing this, not verified at runtime).
- **The camera screens show no planet or clouds** (the `SceneOnly` reason above); a per-camera cloud
  history is a later rung of [in-world-screens.md](in-world-screens.md).
- **Many encoders, few submits (2026-12-25).** Most passes create their own command encoder and hand it in to the frame's queue
  (`renderer/hand_in.rs`), which finishes them on other cores and sends them together, in the order they came. What reaches
  for the bare queue instead (a readback, the pages, a texture) makes a submit of its own;
  [concurrency-roadmap.md](concurrency-roadmap.md), "Step 2 in detail".

## 7. What is next

Written plans only:
- [renderer-roadmap.md](renderer-roadmap.md) section 12: rung 1c (Edges only), 2 (upscaling), 3
  (reflections), 4 (skin and cloth), 5c (HDR display), 6 to 9.
- [local-light-shadows.md](local-light-shadows.md) rung 2 (kept static depth).

Suggestion (mine, not a plan): a lint or a startup log line that lists the passes in the order they
were recorded each frame, so this table can be checked against the code mechanically.

## 8. Where to look

- `src/engine/frame_world_passes.rs`: the order of the passes (start here).
- `src/renderer/celestial.rs`: the planet-scale pass and everything inside it (sun map, clouds,
  terrain, shells).
- `src/renderer/scene_draw.rs`: the scene, transparent and overlay passes, god rays.
- `src/renderer/overlay_draw.rs`: lines, particles, celestial lines.
- `src/renderer/local_shadows.rs`, `shadow_gpu.rs`, `shadow_pool.rs`, `shadow_transmit.rs`: the
  shadow atlas.
- `src/renderer/taa.rs`, `hashed_alpha.rs`: temporal anti-aliasing.
- `src/renderer/scene_target.rs`, `assets/shaders/present.wgsl`, `sun_glare.rs`: the scene target,
  the present and the glare.
- `src/renderer/view_depth.rs`, `mirror.rs`, `src/engine/ipc.rs` (`render_view_onto`): off-screen
  views.
- `src/renderer/gpu_costs.rs`, `crates/humanity-core/src/frame_costs.rs`: the timers.
- `crates/humanity-core/src/reuse.rs`: the reuse switch.
- `src/engine/frame_ui_paint.rs`, `frame_tail.rs`: egui and the present to the screen.
- Tests: `tests/scene_format_lint.rs`, `tests/bind_group_entry_lint.rs`, `tests/reuse_switch_lint.rs`,
  `tests/rig_pin_lint.rs`, `src/renderer/scene_target_tests.rs`, `pipeline.rs` `taa_motion_tests`.

## Measured before the light's landing (2026-12-28)

RTX 4070 and i7-8700K, 2560x1387, High clouds, background window; the night walk's build (aa0848027d) against the light's (183d7c0eba),
same places, one game after the other. Every place was read twice in a row; the second reading of each is given here.

| Place | Frame before, ms | Frame after, ms | Scene on the card before, ms | After, ms |
|---|---|---|---|---|
| Kitchen, noon | 51.5 | 53.2 | 28.3 | 11.3 |
| Upstairs bedroom, noon | 55.9 | 45.9 | 35.7 | 26.6 |
| Main Street, 20:00 | 50.6 | 45.4 | 31.3 | 22.0 |
| Garden, 20:00 | 58.8 | 48.8 | 39.1 | 28.3 |
| Town square, 20:00, busy | 59.5 | 53.5 | 39.2 | 28.8 |
| Silverdale from 30 m, 9:00 | 73.6 | 71.3 | 1.7 | 2.9 |

- The processor now sets the pace at all six: it no longer waits for the card (`present_wait` 7 to 12 ms before, 0.2 to 0.4 after, at the
  four places where it waited). That is why the kitchen's 17 ms less on the card give no more frames.
- **What costs more:** over Silverdale the clouds took 12.1 ms of the card before and 20.3 after (`cloud_screen`, `cloud_shade`,
  `cloud_light`). The sky was not the same: the older build showed gray haze there and no cloud at all.
- **Silverdale's ground was still loading** in all four readings: 6,400 to 11,300 pieces of it were drawn, about 12,000 once it stands
  (the game's log, 25 seconds). Loaded whole it is no faster: 79 ms a picture two minutes later, at 8:36 and under more cloud.

## Measured aboard, before the crowd and the sidewalks were made cheaper (2027-01-01)

RTX 4070 (12 GB, 7.6 GB in use) and i7-8700K, 2560x1387, every graphics setting at its highest (High clouds), background window, build
c7fdf26758, the ship **without its spine**. Milliseconds of one picture: `HUMANITY_FRAME_COSTS=1`, `scripts/probe-hot-ab.js`, one
running game, the arms one after the other with the shipped state between them.

| Place | Whole picture | Card |
|---|---|---|
| Town square, noon (home 125, 1.75, -7; game hour 20.15) | 55 to 64 | 48 to 54 |
| Garden, noon | 53 to 55 | 52 to 53 |
| Town square, 18:00 aboard (game hour 2.15), before the people are there | 47 to 49 | 46 |
| The same, with the people | 56 to 57 | 54 to 55 |

Where the card's 53 ms go on the town square at noon: the ship's own floors and walls 16.6, the copies of the far homes 6.9, glass and
all that is seen through 5.2, the street lamps' shadows 4 to 5, leaves 2.8, skinning 2.2 to 3.0, the Sun's near shadows 1.6, shade
before the light 1.4. The town's people add 8 ms in the evening.

The ship's floors and walls taken apart: what is left of the row when one part is left out, neighbours 16.5 to 16.7.

| Left out | Row, ms | So that part costs |
|---|---|---|
| All paving | 8.9 | 7.8 |
| The sidewalks (stones, sand, cut pieces) | 10.6 | 6.0 |
| Only their single stones | 12.7 | 3.9 |
| Street paint | 15.4 | 1.2 |
| Cut pieces in the sidewalks | 16.0 | 0.7 |
| Close-up detail within 10 m | 15.9 | 0.8 |
| Lamps | 15.4 | 1.2 |
| Shade asked before the Sun | 15.4 | 1.2 |
| The ring's round light | 16.2 | 0.4 |
| Marks and wear | 16.2 | 0.4 |
| The town's tiles | 16.6 | nothing to measure |

Where the processor's time goes at 18:00 with the people, of a whole picture of 46 ms (`scripts/where-time-goes.js`, main thread):
people 21 % (their hair 9.4, feet 3.4, loose cloth 3.0), handing work to the card 13 %, lawns 7.2 %, living lines 6.8 %.

## Windows' memory manager (2027-01-02)

Every picture asks for memory and gives it back many thousand times, mostly inside wgpu. In a fresh game that was a fifth of the main
thread's time, in one that had loaded its shaders again a third. So both programs ask Windows for its newer memory manager, the "segment
heap": one line in `crates/windows.manifest`, which `build.rs` and `crates/humanity-first/build.rs` put in. Windows reads it when it starts
the program, and for a release that is the small one, whose word counts for the game it loads.

Measured 2027-01-02, 05:50 to 06:21, RTX 4070 and i7-8700K, 2560x1387, highest graphics, High clouds, in the background, nothing else running.
It is the same program both times; the newer manager's line was put into a copy. Ms a whole picture, three readings each:

| | Square, noon, older | Newer | Home 1 to Earth, older | Newer |
|---|---|---|---|---|
| Fresh game | 45.0, 44.6, 45.5 | 44.9, 44.7, 44.8 | 39.2, 38.3, 35.7 | 31.6, 31.1, 31.4 |
| After 36 stops at twelve places | 44.3, 44.7, 44.6 | not measured | 35.0, 35.0, 40.4 | not measured |
| After the shaders were loaded again | 54.9, 52.0, 52.8 | 44.8, 45.2, 44.2 | 45.3, 44.0, 44.8 | 30.9, 31.3, 31.4 |

- **At the square the card sets the pace** (44 ms), so there a fresh game gains nothing. In home 1 the processor does.
- **The last row** is eight quick reloads with the older manager (half a second each, nothing compiled) and five whole ones with the newer
  (42 to 46 s each), so the newer had the harder test. The manager's share of the main thread's time was 32 to 34 % after it with the older one, 11 to 14 %
  with the newer.
- **Going about costs nothing** with either: 36 stops, and 79 in another game the same night. What made games slow during development was loading
  the shaders again. A player never does.
- **Memory:** 10.9 GB set aside after the reloads with the newer one, 12.2 with the older (which had gone round twelve places first).

It works from Windows 10 version 2004 on; an older Windows keeps the manager it has. The other choices and their licences:
`docs/reference/research/2027-01-02-allocators/`. Asking for less is the real mend, and goes on by itself.
