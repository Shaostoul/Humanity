# Shadows from room lights, people and furniture

Written 2026-11-10 after the operator's report: "I've also noticed player characters and furniture
don't see to have shadows." This is the plan of record for every shadow the near world casts: from
the room lights, from the sun near you, and later from contacts and ray queries. Section 1 is what
cast what before it (measured from the rendered pixels), section 2 the whole feature as a 2030
release would build it, sections 3 to 8 its budgets and rules, section 9 the rungs, section 10 what
rung 1 built and measured. Code: `src/renderer/local_shadows.rs`; levels:
`data/gui/shadow_levels.json`; the small maps kept for every near lamp: `src/renderer/kept_lamps.rs`; shaders: `assets/shaders/pbr/00-bindings-vertex.wgsl` (the lookups)
and `80-fragment-shared.wgsl` (the light loop). Related plans: [sun-cascades.md](sun-cascades.md)
(the near sun ladder; its increment 1 is this file's near sun view),
[character-animation.md](character-animation.md) sections 8 and 17 (the bodies), and
[graphics-settings.md](graphics-settings.md) (the control's words and cost line).

**Checked against the code 2026-12-11:** the two clip-distance reasons rechecked for wgpu 30 (still
unavailable on DirectX 12), and rung 1c's "Next" marked built for the compute-skinned bodies.

## 1. What cast what before rung 1 (measured 2026-11-10)

Read from the code first, then settled on the drawn picture, because FEATURES.md and the skinning
code disagreed:

- **The room lights cast no shadows at all.** `light.rs` and the clustered light loop in
  `frag_tail` add every lamp's light with only a range window, a spot cone and the floors between
  storeys (`slab_blocks_light`); nothing tested whether anything stood between a lamp and a surface.
  Aboard the ship and in the homestead almost all light is room light, so nothing there (bodies,
  furniture, walls, machines) shaded anything: a lamp behind a wall even lit the next room.
- **The near world never reached the sun's shadow map.** The sun map is built in the celestial pass
  from the celestial list only (terrain, near trees, wave crests, the planet build pieces); the scene
  list, which holds the homes, the furniture and every person's body, goes only to the colour pass
  (`render_scene_onto`). sun-cascades.md found this for the home in September; it holds for bodies
  too. FEATURES.md's "near bodies are skinned into ordinary meshes so the sun shadow and every pass
  draw them" was wrong: the skinned meshes were in the wrong list for the sun map. The player's body
  on a planet stands in the scene list, so it cast no sun shadow on the sand either.
- **Card hair** had a cutout band in `fs_shadow` (type 26) that only the sun map could have used, and
  the sun map never drew a body.

The red captures, from the release build of main (3d52baad9) in the rig, one boot, the camera parked
identically for each pair (`scripts/probe-hot-ab.js`, same park, a figure added and removed by
showcase between captures):

| Vantage | What it shows | Before (main) |
|---|---|---|
| shadow-hall-chair-night | the homestead's ground hall at night, a warm lamp over a chair, a woman standing 1.7 m from the lamp | no shadow from the chair, the woman, the shelves or the table: section 10's table has the numbers |
| shadow-racks-noon | the mushroom room at noon, sun through the glass roof (the window case aboard), a woman among the racks | no sun shadow from the woman or the racks |
| shadow-planet-third | on the Sahara at 16:30, the player's own body in third person | no shadow on the sand |
| shadow-fp-racks-noon | first person, looking down in the racks room at noon | no shadow of your own body |

## 2. The whole feature (the 2030 version)

What a game released near 2030 does for shadows in rooms, in public literature and shipped engines
(Unreal Engine 5's virtual shadow maps and MegaLights, Unity HDRP's shadow atlas and cached
shadows, id Tech and Frostbite's cached atlases, NVIDIA's RTXDI from Bitterli et al. 2020):

1. **Shadow maps for local lights in one shared atlas.** Every shadowed light gets tiles in a single
   depth texture: a point light six cube faces (a tetrahedral four is the alternative; the cube keeps
   the face pick a major-axis test and wastes no corners), a spot light one perspective view. Each
   light's face size follows how much of the screen its reach covers and how important it is.
2. **A per-frame budget of shadowed lights**, the rest unshadowed and said so. A crowded deck with
   hundreds of lamps shadows the few that matter where you look; a lamp across the hall still lights
   its floor, without a shadow.
3. **The near sun in the same atlas** for the homes, furniture and bodies, laddered to the far map
   (sun-cascades.md's camera-centred clipmap).
4. **Soft edges by the light's real size**: percentage-closer filtering first, then contact-hardening
   soft shadows (PCSS, Fernando 2005) with each lamp's physical size from `light_types.ron`, so a
   chair leg's shadow is sharp where it meets the floor and soft a metre away.
5. **Reuse of static casters' depth, versioned**: the walls and furniture do not move, so each face
   keeps their depth until something in its view changes (a version the home bumps on every edit),
   and only the moving casters (people) are drawn each frame on top. Obeys the one reuse switch.
6. **Screen-space contact shadows** for what no map resolves: a short march in the depth buffer
   toward the sun and the strongest lamp, for feet on a floor and a cup on a table.
7. **Ray-traced shadows where the hardware has ray queries** (RTX 20 series and later, RX 6000 and
   later), first for the sun and the shadowed lamps with the maps as the fallback, then stochastic
   direct lighting (ReSTIR DI, MegaLights) so every lamp shadows with a fixed cost, which needs a
   temporal denoiser and so the temporal history the engine does not have yet.
8. **Virtual shadow maps** (16k virtual texels a face, pages resident only where the depth buffer
   needs them, cached by invalidation), replacing the fixed atlas and the sun cascades on hardware
   without ray queries.
9. **Every caster**: static structure, furniture and the model packs, every tier of person (near
   compute-skinned meshes, middle vertex-shader bodies, the far tier's baked animation), card hair
   and foliage through their alpha cut, the first-person body with its head (the eye camera's copy
   folds it away, the shadow's must not), and glass and tent film as coloured, partial casters.

Chosen for rung 1: (1), (2), (3) at one tile, (4) as PCF, (9) except glass and the far tier. The
rest are rungs (section 9). Every rung is a step of this one architecture: the atlas is what the
cached rung caches, what the PCSS rung filters, what the ray-traced rung falls back to.

## 3. Budgets

The plan's budgets (estimates; rung 1's measurements on the RTX 4070 are in section 10, and the RX 580
column stays an estimate until someone measures one). The operator's card is an RTX 4070 (504 GB/s);
the project's floor is an RX 580 (256 GB/s, about a third of the 4070's raster rate).

| What | RTX 4070, Full | RX 580, Simplified |
|---|---|---|
| Shadowed lights | 8 | 4 |
| Face size | 512 for the top two, 256 for the next two, 128 for the rest | 256, 128 |
| Near sun tile | 2048 over 32 m (1.6 cm texels) | 1024 over 24 m (2.3 cm texels) |
| Atlas | 4096 square, 64 MB | 2048 square, 16 MB |
| Its second layer (rung 2): a small map for each near lamp, and since 2027-01-01 the Sun's wide view | 152 lamps, 64 MB | 40 lamps, 16 MB |
| GPU: the faces | under 1 ms at the homestead (depth only, a few hundred draws) | about 1 ms |
| GPU: the near sun tile | under 0.3 ms | under 0.5 ms |
| GPU: sampling in the scene pass | 16 comparisons a shadowed light a pixel: under 0.6 ms at 2560 x 1440 | 4 comparisons: about 0.5 ms at 1080p |
| CPU: choosing lights, culling, drawing | under 1 ms | the same (it scales with the processor) |

The CPU side is the one to watch: each face is a separate draw list in rung 1, so the casters in a
light's reach are drawn up to six times. Measured (section 10), rung 1 is over the CPU line on Full
in the busiest rooms (about 1.5 to 1.8 ms) even after the fast path halved it, and the scene pass
paid for the lookup's code even at Off. Rung 1b made Off free and culls the casters whose shadow
cannot reach the view; it also found that the per-draw cost is the D3D12 calls themselves (a draw
replayed from a bundle costs about what a recorded one does), so only FEWER draws cut it: the cached
rung (rung 2) is what takes the walls and furniture out of the per-frame draws.

## 4. Infinite-of-x: a crowded deck with hundreds of lamps

- **Lamps**: choosing is linear in the lamps (a brightness and a reach test each, about 10 ns a lamp:
  2,048 lamps, the light buffer's ceiling, cost about 20 microseconds). What the GPU pays is
  proportional to the budget, never to the lamp count. The lamps past the budget are listed on the
  Settings page as lighting without shadows.
- **Casters**: first only those inside a shadowed lamp's reach or the near sun view are considered,
  then culled per face by its frustum, all by bounding sphere (`Mesh::bounds`, computed when a mesh
  is made; a skinned body a 2 m sphere about its middle), and a caster smaller than a texel at its
  distance is skipped. A face whose pyramid lies outside the camera's view is skipped whole (no
  visible surface can look it up). Only the casters a drawn view holds get an object uniform. A deck
  of 500 people: only those within a shadowed lamp's reach are drawn, and the middle tier's bodies
  through the vertex-shader skinning, as the colour pass draws them.
- **What the table costs**: one row a view and a quarter row a lamp, rewritten every frame.

## 5. Two modes, and Off

- **Full** (the default): eight lamps, edges that soften with distance, the near sun at 1.6 cm.
- **Simplified**: four lamps, a quarter of the memory, 4-comparison edges, equally hard everywhere.
- **Off**: no atlas at all; the lamps light without shadows and the near world casts no sun shadow,
  as before 2026-11-10. Low impact (`HUMANITY_LOW_IMPACT`, the rigs beside the operator's game) holds
  it off.
- The levels are data (`data/gui/shadow_levels.json`); a level is offered only if its numbers are
  real (no upscaled level labelled as more).

## 6. Settings > Graphics > Light and sky

- **Room light shadows** (Off, Simplified, Full): each level's line says how many lamps, the largest
  face, the near sun's texel size, the comparisons and its video memory, all from the level's own
  numbers. Under it, the measured cost (the two atlas passes' GPU time, the CPU stages, the atlas
  memory, `graphics_settings.ron`), the card's memory against the level, and what it did this frame
  ("Now: 6 of 23 room lights cast shadows (4 more in view without them)").
- **Sun shadows** (existing) now also switches the near sun view, and its cost line counts it.

## 7. The hardware notice

The atlas needs depth textures and comparison sampling, which every graphics card wgpu runs on has
(core WebGPU), so no card is refused; the hint says so. The memory is the notice that applies: the
line under the control names the card's own memory and the level's share, and warns past an eighth
(64 MB on a 512 MB card). The ray-traced rung will need ray queries and will say so where it is
offered: what it needs, what the card has, and that the maps work instead.

## 8. No caches across runs; reuse only versioned and behind the switch

Rung 1 keeps nothing across frames as worked-out data: every face is drawn again every frame. The
one thing read from the frame before is which lamps were shadowed (a 1.3x preference so a lamp at
the edge of the budget does not flicker), and it obeys `humanity_core::reuse::enabled()`
(`HUMANITY_NO_REUSE=1`, the Dev page's "Turn off all reuse"): off, the ranking starts fresh every
frame. The small kept maps (rung 2, 2026-12-23) are reused while nothing round their lamp has moved, and one of them, the
oldest, is drawn again every frame whatever has (2026-12-25); with the switch off all of them are drawn every frame.

The GPU-driven casters (2026-11-13, section 10) keep ONE thing across frames: the arena, each plain
caster's mesh copied into shared buffers, tagged by the serial the renderer gives a mesh on every
`add_mesh` and `replace_mesh`, so a replaced mesh is copied again. With the switch off the arena
forgets every range at the start of each frame and every mesh drawn is copied in again
(`ArenaBook::begin_frame`; listed in `humanity_core::reuse`). A mesh that was emptied or replaced leaves it at once
(`forget_replaced`), and one that has cast nothing for 300 frames when the arena is full (`let_idle_go`); before the arena grows past
768 MB, all goes that this frame has not asked for yet (`let_all_else_go`, once in 300 frames). The casters, the views and every
draw are worked out again every frame.

Rung 1b (2026-11-12) adds no reuse. A kept recording of each view's unchanged draws (a render
bundle, kept only while the draws were equal and behind the switch) was built and measured, and
taken out: a replayed draw cost about what a recorded one does (section 10). The shader variant of
(a) is not reuse either: the PSOs in place are the only ones held, rebuilt when the level crosses
Off.

## 9. The rungs

1. **The atlas** (built 2026-11-10, section 10): the budgeted lamps' cube faces and spot views, the
   near sun tile, every opaque caster, PCF, the Settings control.
1b. **The scene pass's share** (found 2026-11-11; built 2026-11-12, section 10): (a) at Off, the
   surface, vegetation and terrain PSOs are twins with `HAS_SHADOW_ATLAS` false, built in the
   background when the level crosses Off (no hitch: either variant draws a correct picture), so Off
   costs nothing (BUILT); (b) on, move the lookups out of `frag_tail` into a SHADOW MASK: a depth
   pre-pass, then one compute pass writing each pixel's visibility for the shadowed lights (8 lights
   in two RGBA8 targets) that the light loop reads with one texture fetch, the deferred shadow mask
   most forward renderers use; it also makes the mask the place where contact shadows (rung 4)
   land (NOT built: section 10 says why). And (c), on the CPU: fewer draws or cheaper ones. One
   draw per mesh per LIGHT with the face's four clip planes as clip distances is not possible on
   DirectX 12, which the game runs on Windows (written for wgpu 24, which had no `CLIP_DISTANCES`
   feature anywhere; rechecked 2026-12-11 for wgpu 30: naga 30 implements `enable clip_distances`
   and wgpu-hal 30.0.2 offers the feature on Vulkan, Metal and GL, but its DirectX 12 adapter never
   sets it, so the conclusion stands for a new reason);
   drawing the casters that lie wholly inside a face in one draw per mesh across the atlas was
   built, measured and taken out (it saved no draws: section 10), and so was replaying each view's
   unchanged draws from a render bundle (it saved 4 to 12%); what was kept is the shadow-caster cull,
   a caster drawn into a face only if its shadow can reach the view (BUILT).
1c. **GPU-driven casters** (built 2026-11-13, section 10): the plain casters' meshes in one arena, a
   compute pass culling every caster against every face by the same rule and writing the indirect
   arguments, ONE `multi_draw_indexed_indirect_count` per face; the per-draw loop on devices without
   the features, said in Settings. Next on this line: the compute-skinned bodies drawn from the
   own-mesh pool the same way (BUILT 2026-11-14, with the cutouts, the see-through sheets, the
   swaying classes and the middle tier's shadow pool: section 10), and the main scene pass going
   GPU-driven (not built).
2. **A small map kept for every near lamp** (built 2026-12-23, section 10): the walls, doors and furniture round
   each of the 152 nearest lamps (40 on Simplified) in the atlas's second layer, drawn again in turn, so no
   lamp shines through a wall. The rung was first written as cached depth under the few budgeted lamps, to raise
   their number to 16 or 32; since the graphics card draws the casters itself (rung 1c), a face costs so little
   that all lamps can have one, and what was missing was any shadow at all from the ninth lamp on.
2b. **Softer with distance** (built 2026-12-23, section 10): PCSS with the size each lamp is drawn at.
2d. **The sharp maps kept too** (built 2027-01-01, section 10; not yet measured in the game): a lamp that stands still over things that stand still need not draw its faces again every frame.
   In the halls under the homes they cost 3.3 to 4.7 ms on the RTX 4070 (`gpu.shadow_local`, [ship-network.md](ship-network.md) section 5) and as much on the
   town's square; the small kept maps 0.9 to 1.7.
   - **What stands still** is a book of each thing's shape and place (`src/renderer/standing.rs`, built): the same for 20 frames. Bodies, swaying plants, carts,
     trams and doors under way move, and so does whatever the book does not know yet.
   - **The count first** (built): `shadow.lamp_faces` and `shadow.lamp_faces_moving`, how many faces are drawn and how many have something in them that moves; with
     `shadow.lamp_triangles_still` and `shadow.lamp_triangles_moving`. The cull's compute pass has a timer of its own, `gpu.shadow_cull`: these say whether the rest pays.
   - **A picture of its own** (built, `src/renderer/still_faces.rs`): each face of each sharp lamp has one in a texture beside the atlas, with what stands still
     and nothing else. Every frame it is laid into the face's place in the atlas and only what moves is drawn on top. Glass and film are drawn for every picture
     as before: they are few.
   - **Nothing dearer than now** (built): at most six faces are drawn anew a frame, and until its turn comes a face is drawn as before. With reuse off everything
     is drawn every frame.
3. **Line lights (strips) and area lights**: shadowed from sample points along the strip, then the
   PCSS penumbra of the strip's length. Until then a strip of up to 3 m has a small kept map taken from its
   middle, and a longer one lights without shadows.
4. **Screen-space contact shadows** for the sun and the strongest lamp.
5. **The near sun ladder** (**built 2026-12-23**, sun-cascades.md section 5; first planned as its increment 2): more tiles out to 240 m, culling, blend
   bands. Glass and tent film as partial casters (its increment 4) were built ahead of it on
   2026-11-13, in the atlas's own faces and the near sun tile (section 10).
6. **Ray-traced shadows** where ray queries exist (wgpu's ray query feature), with the hardware
   notice; then stochastic many-light direct lighting once the engine has temporal history.
7. **Virtual shadow maps** on hardware without ray queries.

## 10. Built: rung 1 (2026-11-10, finished 2026-11-11)

- **`src/renderer/local_shadows.rs`**: the levels, the light choice (`select_lights`: brightness
  times the shader's own falloff at the eye and at three points ahead of it, 2, 4 and 8 m along the
  view, so the lamp over what you look at outranks a brighter one in the next room; lamps whose
  reach the view cannot see left out), each light's SHADOW REACH (`shadow_reach`: where its light
  has dropped to the level's `least_lux`, 2 lux at Full: about 11 m for a street's post lamp, 5.5 m for a
  ceiling panel, 3.2 m for a table lamp; casters past it are not drawn and the shader fades the shadow
  out over its last fifth. Until 2026-12-23 it was a twentieth of the light a metre away whatever the
  lamp, 5.3 m for a post), the views (`cube_face_view`, `spot_view`, `view_from_above` for the near sun view
  and, since 2026-12-22, for a wide one over a ring's deck, 128 m either side at 25 cm a texel, which
  the light in the shade there reads too: ship-generator.md section 9, 3f; each face a little over 90 degrees
  so its filter never leaves it), the Morton packing (`pack_tiles`), the per-view culling, the table
  (`pack_table`) and the draw (`render_shadow_atlas`), called from lib.rs before the celestial pass
  with the scene lists and the celestial build pieces.
- **Group 0 bindings 8-10**: the atlas, a comparison sampler and the table, in `camera_bind_group`
  (the one constructor). The atlas pass binds a 1x1 stand-in there (the atlas is its depth target).
- **The shaders**: `shadow_atlas_view` (normal offset and a pull toward the light in world units,
  16 bilinear comparisons on a Vogel disk or 4 on a square, clamped inside the tile),
  `local_light_visibility` (the cube face by major axis), `near_sun_visibility` (with Settings'
  shadow strength, as the far map). Behind a new feature switch, `HAS_SHADOW_ATLAS`, live in the
  surface, vegetation and terrain PSOs, off in water, shell and cloud.
- **The casters**: every opaque scene object (structure, furniture, model packs, compute-skinned near
  bodies), depth only or through `fs_shadow` for the cutouts (card hair, cluster cards); a surface
  that gives off light (a lamp's bulb, a screen) never casts, or every lamp would sit in its own
  fixture's shadow. The skinned bodies the scene list does not hold go through two new skinned
  shadow PSOs (`vs_skinned` into the atlas, depth only and with `fs_shadow`): the middle tier, and
  the first-person body's unfolded twin (`skin_shadow_only`, pushed by engine/animation.rs before the
  head is folded), so your shadow keeps your head.
- **The fast caster path** (2026-11-11): plain opaque surfaces (`takes_fast_path`: the surface
  class, no cutout, not the swaying type 19) draw through their own small shader
  (`assets/shaders/shadow_atlas_instanced.wgsl`), sorted by mesh within each view, one instanced
  draw per run, each instance its caster's matrix with the view's index in the spare w, the views'
  matrices in one storage array: no per-caster binding at all. Everything else keeps the classic
  path. The classic views' cameras share ONE buffer (a slot each, one upload a frame), and a view
  with no classic caster and no skinned body binds nothing classic. Showcase `shadow_fast` "0" is
  the red twin; the picture is the same (below).
- **Costs**: `gpu.shadow_near`, `gpu.shadow_local`, `gpu.shadow_cull` (since 2027-01-01 by itself), `cpu.shadow_near`, `cpu.shadow_local`,
  `vram.shadow_atlas`, on the Performance page's Shadows row and under the Settings control. The
  log line (`[Shadows] cpu this frame`) splits `cpu.shadow_local` into culling, uploads, the near
  bodies' skinning (which moved into this stage: the atlas needs this frame's vertices, so it is not
  new work), recording and submitting.
- **Showcase pins**: `local_shadows` ("0", a level id, "auto"), `near_levels` ("0", "auto"),
  `fp_shadow_twin` ("0") and `shadow_fast` ("0"), the red twins' switches; released between
  vantages by the rigs.

### Measured after (2026-11-11, RTX 4070, release build, the rig at 2560 x 1387)

(The two places below stood in the home deleted on 2026-12-18. Since 2026-12-23 `home-lamp-shadows-night`,
`town-square-night` and `street-lamps-night` stand in for them, and each checks itself: its `off_probe`
photographs the view again with the atlas off and fails when too little of the picture changes,
`scripts/lib/off-check.js`.)

Shadow presence, from the rendered pixels (`scripts/shadow-metrics.mjs`: the region the atlas makes
darker than the same frame with it off, same park, same boot; "before" is main at 3d52baad9 measured
inside that region; the floor, two off captures of one park, is 0.000% of the frame in every pair).
Captures: `sh2-F-pics` and `sh2-before` in the session scratchpad.

| Vantage | Shadow region | Darker by | Light kept there | Before (main) |
|---|---|---|---|---|
| shadow-racks-night (one lamp over the racks: the picture gate) | 2.32% | 32.5 codes | 0.115 | 1.000 |
| shadow-racks-noon (sun through the glass roof) | 3.65% | 68.2 codes | 0.473 | 1.000 |
| shadow-fp-racks-noon (your own shadow, head and all) | 4.11% | 62.0 codes | 0.515 | 1.000 |
| shadow-planet-third (the Sahara at 16:30) | 1.75% | 21.2 codes | 0.479 | 0.998 |
| shadow-hall-chair-night (about 40 lamps overlap: faint by physics) | 0.92% | 28.9 codes | 0.709 | 1.000 |

The racks gate of sun-cascades.md increment 1 (`scripts/home-shadow-metrics.mjs --gate`, atlas off
against on): the lowest shelf top at noon fell from 159.2 to 54.9 codes (linear 0.376 to 0.047)
while the open floor moved 0.02 codes. Its strict cap (the night capture plus 10%) still fails: with
the room's bounced light switched off (showcase `room_gi` "0") the shelf reads 0.0039 against the
night's 0.0009, so what remains is almost all the room GI, which no shadow map occludes (room GI's
own visibility test, rung 1 of that system, is skipped). Its planet hut check is stale: the vantage
now looks at the hut's inside wall, with no sand in frame; the floor under the roof itself went from
0.60 to 0.075 linear with the atlas on.

The fast path does not change the picture: against the classic path, the share of pixels more than 4
codes apart is the same as two captures of the fast path (the hall 1.18% against 1.17%, the racks at
night 0.41% against 0.42%, the crowd 2.90% against 2.93%: what moves in the scene).

CPU, `cpu.shadow_local` (ms; `cpu.shadow_near` adds 0.10 to 0.15):

| Vantage | WIP (classic, per-view camera writes) | Rung 1 Full | Rung 1 Simplified |
|---|---|---|---|
| shadow-hall-chair-night | 3.38 | 1.7 to 2.0 | 1.25 |
| shadow-racks-night | (not measured) | 1.6 to 2.2 | 1.2 to 2.3 |
| anim-crowd-near | 2.83 | 1.4 to 2.2 | 1.2 to 1.7 |
| home-overview-noon | 2.60 | 1.5 | 1.0 |
| mess-hall-counter | 1.80 | 1.0 | 0.7 |

GPU (ms): the atlas passes and the scene pass against main, and against this build with the
lookups compiled out (a hot-reload A/B: what the code costs when it never runs).

| Vantage | main: scene | lookups compiled out: scene | Off: scene | Full: atlas passes (near + rooms) | Full: scene | Simplified: scene | Full over main, all told |
|---|---|---|---|---|---|---|---|
| shadow-hall-chair-night | 11.54 | 11.52 | 12.51 | 0.10 + 0.28 | 13.36 | 13.01 | +2.2 |
| shadow-racks-night | 8.43 | (not run) | 9.10 | 0.19 + 0.21 | 9.74 | 9.59 | +1.7 |
| anim-crowd-near | 7.52 | 7.52 | 8.09 | 0.36 + 0.20 | 8.26 | 8.25 | +1.3 |
| home-overview-noon | 5.10 | 5.20 | 5.44 | 0.07 + 0.57 | 5.63 | 5.57 | +1.2 |
| mess-hall-counter | 8.15 | 8.16 | 8.82 | 0.05 + 0.12 | 9.14 | 9.05 | +1.2 |

Memory: 65.1 MB on Full (the 64 MB atlas, the fast path's 1 MB of instances, the table and the views), 17.1 MB on Simplified, 1.1 MB at Off (the fast path's buffers and the table, made at start so nothing is allocated mid-game). Main is the release build of 3d52baad9 (the rung 2b door and seat work since does not touch the renderer).

The CPU figures vary by about half a millisecond between runs of the same build (two runs of two captures each are given as a range). Where the time goes in the hall on Full, from the log line: culling the faces 0.13 to 0.18 ms, the uploads 0.42 to 0.47, the near bodies' skinning 0.13 (moved here, not new), recording the draws 0.76 to 1.09 (about a microsecond a draw: 1,040 draws for 4,660 caster instances), submitting 0.13. The ground hall's 147 lamps and dense structure are the worst case measured; the mess hall is at 1.0 ms.

**What the GPU numbers say.** The passes themselves are cheap. The scene pass is not: compiling the
room light's lookup into `frag_tail` costs the scene pass 0.2 to 1.0 ms (the hall 12.51 against 11.52 with the lookups compiled out, the crowd 8.09 against 7.52) even at Off, because a
shader's register count is set by its fullest path, taken or not; switched on, the sampling adds
0.2 to 0.85 ms more. Lighting the shadowed lights in a loop of their own was tried (2026-11-11) and
cost the same at Off and 1 ms more on; so was reading the view matrix column by column (kept: about
0.15 ms). The fix is a rung of its own (section 9, rung 1b).

### Built: rung 1b (2026-11-12/13)

All numbers: RTX 4070, release builds, the rig at 2560 x 1387, same park per vantage, the frame-cost
averages copied beside each capture (`HUMANITY_FRAME_COSTS=1`). "Main" is the release build of
1c4d2b908 (rung 1 merged). Captures and tables: `s1b-*` in the session scratchpad.

**(a) Off is free.** While the level is Off (or low impact holds it off) the surface, vegetation
and terrain PSOs (and the patch and skinned surface ones) are TWINS compiled with `HAS_SHADOW_ATLAS`
false (`pipeline.rs` `ATLAS_TWINS`, `atlas_label`; a twin is its registry row in every respect but
the one switch). `Pipeline::want_shadow_atlas`, called by `render_shadow_atlas` every frame, builds
the other variant on a background thread when the level crosses Off and installs it when it lands
(1.3 to 1.5 s in the rig); either variant draws a correct picture meanwhile, so there is no hitch.
A shader hot reload builds the variant the frame wants. Showcase `atlas_code` "1" keeps the lookups
in at Off (rung 1's state, the red twin). The scene pass (`gpu.scene`, ms), one boot of this build:

| Vantage | Off (twins) | lookups patched out of the source | Off with the lookups kept (rung 1) | Main: Off | Main: patched out |
|---|---|---|---|---|---|
| shadow-hall-chair-night | 11.94 | 11.94 | 13.15 | 13.27 | 12.05 |
| shadow-racks-night | 8.67 | 8.82 | 9.39 | 9.85 | 8.89 |
| mess-hall-counter | 8.41 | 8.47 | 9.24 | 9.37 | 8.53 |
| anim-crowd-near | 8.68 | 7.85 | 8.50 | 8.52 | 8.03 |
| home-overview-noon | 5.78 | 5.86 | 5.59 | 5.73 | 5.15 |

Where the scene holds still (the hall, the racks, the mess hall) Off now costs exactly what the
patched-out shader costs, and keeping the lookups costs 0.6 to 1.2 ms, as rung 1 measured. The crowd
(people walking) and the overview (the sky and terrain moving) vary by 0.5 to 0.8 ms between
captures of one park, more than the effect. The Settings line now says "Off costs nothing in the
scene pass" in words once the twins are in, and that the shading is still rebuilding for the second
or two before; the control's cost row also lists the scene pass (`Shares(["gpu.scene"])`), where
Simplified and Full sample the atlas.

**(b) The CPU.** Three ways were built and measured; one was kept.

- *Drawing the casters wholly inside a face in one draw per mesh across the atlas* (each view's
  matrix remapped onto its tile, so no triangle leaves its tile and the GPU does the same work as
  before): taken out, because it saved no draws. In the ground hall 928 draws with it against 925
  without (92 of them merged); in the crowd 1,236 against 1,248. The draws are mostly unique meshes
  (the home's walls, floors and furniture pieces), each in one or two faces and rarely wholly inside
  one, so a draw per mesh per view is already a draw per caster per view. The plan's "one draw per
  light with the face's clip planes as clip distances" was not possible on wgpu 24: there was no
  `CLIP_DISTANCES` feature and naga 24 left `enable clip_distances` unimplemented. (Rechecked
  2026-12-11 for wgpu 30: the feature exists on Vulkan, Metal and GL, but wgpu-hal 30.0.2's DirectX
  12 adapter does not offer it, so it is still not possible on the backend the game runs on
  Windows.)
- *Replaying each view's unchanged draws from a render bundle* (kept only while the draws were equal,
  behind the reuse switch): taken out, because a replayed draw costs about what a recorded one does.
  The smoothed splits: 0.72 microseconds a draw recorded (the hall, 870 draws) against 0.67 replayed
  (the crowd, 552 of 582 replayed); the medians of three alternations each moved `cpu.shadow_local`
  by 0.08 to 0.24 ms (4 to 12%). wgpu's bundles are replayed into the command list draw by draw, so
  the D3D12 calls per draw (the vertex and index buffer views, the root constants for the first
  instance and the draw itself) are paid either way; wgpu's validation was not the cost.
- *The shadow-caster cull* (KEPT, `shadow_reaches_view`): a caster is drawn into a lamp's face only
  if its shadow, out to the lamp's shadow reach, can fall inside the camera's view (the bounding form
  of Bittner et al., "Shadow Caster Culling for Efficient Shadow Mapping", I3D 2011: the sphere and
  the sphere at the reach, widening as the shadow does, tested against the view's planes). Fewer
  (caster, face) pairs means fewer draws, since most draws are one caster. Showcase `shadow_cull` "0"
  is its red twin. In these five views it leaves out 0 to 52 of the 1,000 to 4,000 (caster, face)
  pairs: the faces that miss the view were already skipped whole, and a room seen from above has
  most of its floor in view, so most shadows land where you look. `gpu.shadow_local` falls a little
  (the crowd 0.258 to 0.194 ms, the hall 0.281 to 0.267) and `cpu.shadow_local` moves within its
  noise (medians of three alternations, cull against none: the hall 3.35 / 2.77, the racks 2.47 /
  2.75, the mess hall 1.79 / 1.93, the crowd 2.12 / 1.73, the overview 2.31 / 2.67; other agents'
  compiles shared the machine). It costs tens of microseconds and pays where the camera faces away
  from the lamps that light it, so it stays.

  **So (b)'s target, about 1 ms, is not met at this rung**: `cpu.shadow_local` on Full is still 1.4
  to 2.9 ms (main, the same views, a quieter machine: the hall 1.95 to 2.21, the mess hall 1.38).
  The cost is about 0.7 microseconds of D3D12 calls a draw, and the busiest views hold 900 to 1,300
  draws that no culling at this level removes. Two things would: rung 2 (the static casters' depth
  kept per face, so the walls and furniture are not drawn every frame), or a shadow geometry arena
  (every caster mesh's vertices and indices copied once into shared buffers, so a view's draws need
  no buffer changes and can go out as ONE `multi_draw_indexed_indirect`, which the device already
  grants for the terrain). Rung 2 is the plan's next rung and removes more; the arena is the cheaper
  step if rung 2 waits.

The fast path's instances now copy each caster's matrix worked out once rather than once per view
(the uploads), and the log line's stage times carry a twenty-frame average beside the frame's own
(one frame's split swings by half on a busy machine).

**(d) The deferred shadow mask: not built, and why.** What Full costs the scene pass over Off is now
visible whole: 2.0 ms in the hall (13.94 against 11.94), 1.6 at the racks, 1.1 in the mess hall,
under 0.6 in the crowd and the overview; of the hall's 2.0, 1.2 is the lookup code's presence
(register pressure) and 0.8 the sampling. A mask would take both out of `frag_tail`, but it needs
the scene's depth before the scene is shaded, and the engine has no depth pre-pass: one would cost
roughly 10 to 15% of a 10 to 14 ms scene pass (1 to 2 ms, the opaque geometry drawn twice), plus the
mask's own compute pass (8 lights, 16 comparisons, 3.5 million pixels: an estimated 0.5 to 1 ms).
That is about what it would save, so it is not the measured win the brief asked for. It becomes one
when a depth pre-pass exists for its own sake (contact shadows, rung 4, need one too); measure the
pre-pass first, then the mask.

**(c) The racks gate, corrected.** `scripts/home-shadow-metrics.mjs --gate` compared the lowest shelf
at noon against the NIGHT capture plus 10%, which the room's bounced light fails whatever the shadows
do, and judged the planet hut against sand no longer in frame. It now compares each region with and
without the shadows (`--before-arm off --arm on` on one boot): the shelf must keep at most a quarter
of its unshadowed light, the hut's floor under half, the open floor within 2 codes. Main's captures:
red with both arms shadow-less (shelf keeps 0.959, hut 1.004: FAIL), green with the atlas on (shelf
0.120, hut 0.123, floor +0.02 codes: PASS); the old criteria on the same shaded captures still fail
(night cap 0.0016 against the shelf's 0.0463; the "sand" box, now the hut's wall, reads darker than
the floor).

**(d) The tents' covers (2026-11-13).** The racks' tents became frosted plastic covers
(`engine/fruiting_tent.rs`), and the gate's shelf box looks at the lowest shelf through a tent's
front: with the cover down the film's own lit veil, the same in both arms, hid the shadow (the shelf
"kept" 0.713 of its light). The `home-racks-*` vantages now hold the tents' doors rolled up
(showcase `tent_door` "up", released between vantages by `scripts/lib/showcase-pins.js`), and the
same-boot A/B passes again: shelf 0.203, floor +0.02 codes. The film casts no shadow of its own yet:
a frosted sheet passing some 80% of the light face-on is the "partial caster" of section 2's item 9, a rung of
its own (a transmittance atlas beside the depth atlas): built 2026-11-13, "Built: partial casters" below.

### Built: GPU-driven casters (2026-11-13)

The operator, told that the casters still cost 1.4 to 2.9 ms of the processor at Full: "The CPU
cost? Shouldn't shadows and all other renderer stuff be on the GPU?" The cost was the D3D12 calls a
draw (rung 1b, above), so the fix is fewer commands, and GPU-driven rendering is the standard way to
get them (Haar and Aaltonen, "GPU-Driven Rendering Pipelines", SIGGRAPH 2015; Wihlidal, "Optimizing
the Graphics Pipeline with Compute", GDC 2016; the base virtual shadow maps build on).

- **The arena** (`renderer/shadow_gpu.rs`, `ArenaBook` and `GpuCasters`): each plain caster's mesh
  (the fast path's casters) copied once, on the GPU, from its own buffers into ONE vertex buffer and
  ONE index buffer (the terrain arena's range allocator; 1 M vertices and 4 M indices to start;
  when one is full, whatever has cast nothing for 300 frames goes first, and only then it grows, by half and by 256 MB
  at the most, its old contents copied across; until 2026-12-25 nothing ever left it, BUG-816). Keyed by the serial the renderer gives a mesh slot on
  every `add_mesh` and `replace_mesh` (`Renderer::mesh_serials`): a replaced mesh is copied into a
  new range and its old range freed. `Mesh::from_vertices` now makes its buffers `COPY_SRC` so the
  GPU may copy them; a mesh made another way stays on the per-draw loop.
- **The cull** (`assets/shaders/shadow_cull.wgsl`, one compute pass of three dispatches): every
  caster against every drawn face (and the near sun tile) by the processor's own rule, written
  once more in the shader (`keeps`) and in Rust (`shadow_gpu::gpu_keeps`), held equal to
  `local_shadows::face_keeps` / `sun_keeps` by a test over 2,000 casters; each (face, mesh) with
  casters takes a run of the instance buffer and writes its `DrawIndexedIndirect` arguments, then
  the instances are written (each caster's model matrix with the face's index in its spare w, as
  the fast path's shader reads it). Timed under `gpu.shadow_local` with the room light pass.
- **The draw**: per face its viewport, its scissor and ONE `multi_draw_indexed_indirect_count` over
  its section of the argument buffer, through the fast path's own pipeline. The processor still
  picks the lights, packs the tiles and decides which faces need one: it tests a face's casters
  until the first one passes (the GPU draws them all), so a face gets its tile exactly when it did.
- **What stays on the per-draw loop**: cutouts and the swaying classes (their shapes come from the
  megashader), and the compute-skinned near bodies, whose vertices the skinning writes again every
  frame into the own-mesh pool, so an arena copy would be a frame stale. The pool already holds every
  near body in one set of buffers, so the bodies can be drawn from it the same way in a later step.
- **The fallback and its notice**: the path needs multi-draw indirect, its count variant and a first
  instance in indirect draws (`shadow_gpu::required_features`, asked of the adapter at start as the
  terrain's indirect draws are: requested only where offered, so no device is refused). Without
  them every caster goes through the per-draw loop as before, the boot log says which feature is
  missing, and Settings > Graphics says under Room light shadows, in words, what the card lacks and
  that the processor sends each draw instead (the shadows look the same). With them it says the
  card finds and draws the casters from its own list. Showcase `shadow_gpu` "0" is the red twin.
- **Also in this step**: the per-draw loop's casters are sorted by material and mesh in each face,
  so a run of one binds it once; the log line splits the processor's time into culling the faces,
  the uploads, the near bodies' skinning, the arena's copies and the cull's commands, recording and
  submitting, counts the classic draws (and how many are cutouts) and the skinned body draws, and is
  said again 4 s after the path changes; `cpu.span.shadow_atlas` gives the whole atlas's time on its
  own thread, which a busy machine does not inflate as it does the wall-clock stages.

**Measured** (2026-11-13/14, RTX 4070, release build, the rig at 2560 x 1387, one boot, the two
paths alternated three times per vantage (`shadow_gpu` "1" / "0"), medians of three; captures
`gs3-*` in the session scratchpad; other agents compiled during it, less than during `gs1`/`gs2`,
whose medians agree within 0.3 ms):

| Vantage | `cpu.shadow_local` per-draw loop | GPU-driven | thread time (`cpu.span.shadow_atlas`) loop / GPU | `gpu.shadow_local` loop / GPU | draws a frame loop / GPU |
|---|---|---|---|---|---|
| shadow-hall-chair-night | 2.52 | 1.54 (-39%) | 2.75 / 1.74 | 0.263 / 0.263 | 1,017 / 301 |
| shadow-racks-night | 1.88 | 1.07 (-43%) | 2.07 / 1.26 | 0.203 / 0.201 | |
| mess-hall-counter | 1.09 | 0.87 (-20%) | 1.21 / 0.99 | 0.118 / 0.124 | |
| anim-crowd-near | 1.44 | 1.29 (-10%) | 1.56 / 1.42 | 0.183 / 0.199 | 711 / about 260 |
| home-overview-noon | 2.85 | 1.65 (-42%) | 3.06 / 1.82 | 0.576 / 0.582 | |

`gpu.shadow_local` includes the cull's compute pass on the GPU-driven arm and is within 9% of the
loop's everywhere (the crowd's 0.183 to 0.199 is the largest; its three captures span 0.18 to 0.24).
The pictures are the same: the share of pixels more than 4 codes apart, GPU-driven against the
loop, is the share two captures of the GPU-driven path show (the hall 1.60% against 1.30%, the
person in it idling; the racks at night 0.50% against 0.50%; the crowd 2.92% against 2.91%; the sun
through the racks 1.35% against 1.44%), and a diff of the hall shows only the moving person and
anti-aliasing's edges. The racks gate (`home-shadow-metrics.mjs --gate`, atlas off against on)
passes on both paths: the shelf keeps 0.122 of its light on the GPU-driven path and 0.125 on the
loop, the hut's floor 0.123 and 0.124, the open floor moves 0.00 and 0.02 codes. With
`HUMANITY_NO_REUSE=1` the log shows 80 to 145 meshes copied into the arena every frame (0 with
reuse on, once the home is in), costing 0.43 to 0.53 ms.

**Where the processor's time goes now** (the hall, GPU-driven, smoothed): culling the faces 0.08 ms,
the uploads 0.3, the near bodies' skinning 0.12 (moved into this stage by rung 1, not shadow work),
the arena and the cull's commands 0.11, recording 0.9, submitting 0.2. The recording is now almost
all the per-draw loop's: 163 classic draws in the hall (106 of them cutouts, card hair and cluster
cards, the rest the classes the megashader's vertex stage moves) and the skinned bodies' draws
(13 in the hall; 400 to 570 a frame in the captures where the dev crowd's middle tier fills
the lit faces, each body drawn once per face it falls in). **So
the target, under 0.3 ms, is not met by this step**: the plain casters' draws are gone (933 casters
in 46 commands in the hall), and what is left is the casters this step left on the loop, plus the
fixed share (skinning, the uploads, the submit). The next steps, in the order they pay: the skinned
bodies drawn from the own-mesh pool and the middle tier's palettes the same way (the crowds); the
cutouts through the arena with their alpha read from a texture array; then the moving classes
(their vertex stage's sway written once more for the arena, lockstep-tested). Rung 2's kept static
depth would remove most of what is left of the plain casters' GPU work too.

### Built: partial casters, and the blur behind the film (2026-11-13)

The operator, approving the tent agent's three questions (frosted film as a partial caster, the
blur behind it, keeping it milky): "Let's give those a shot."

**Partial casters** (`renderer/shadow_transmit.rs`, `assets/shaders/shadow_transmit.wgsl`; section
2's item 9 and sun-cascades.md increment 4, built here instead of stochastic glass in `fs_shadow`):

- **The transmittance atlas**: beside the depth atlas, the same faces and tiles at half the texels
  (`TRANSMIT_DIVISOR`), `Rgba16Float`, group 0 binding 11. Each sheet writes what it lets through
  (rgb, combined by a multiply blend, so two sheets pass the product) and how far from the light it
  is (alpha, kept by a `Min` blend: metres from a lamp, or along the sunlight in the near sun tile),
  cleared to white and "nothing" each frame a sheet is drawn. Half the side because a sheet's shadow
  is a diffuser's, soft, and the lookup filters four texels; the depth atlas keeps its full size.
- **What a sheet passes** (`transmittance`, the CPU twin of `partial_transmittance`): a frosted film
  its material's `params2.y`, the share of a lamp's light it lets through face-on (0.8 for the tent,
  `light_transmittance` in `data/garden/grow_media.ron`), raised to 1/cos at a slant (Beer-Lambert,
  the film's own look), tinted by its colour scaled to its brightest channel; counted only on faces
  turned toward the light, because a cover is a closed shell the light enters once (its far side's
  shadow falls outside it, so what is behind a tent reads one sheet, not two: a known limit). Glass,
  any see-through pane of the procedural surface types (the shader's own pane rule: the home's roof
  and windows are drawn in type 1 at alpha 0.22 and 0.45, the vehicles' glass in type 4), passes
  (1 - F)^2 with Schlick's F at f0 0.04 (0.92 face-on, less toward grazing) on both faces, tinted
  toward its colour by its own opacity; a glass slab between storeys is two drawn sheets and so
  passes two panes' worth (0.85), a known limit. Water, holograms and glowing sheets cast nothing
  (`partial_of`).
- **The lookup** (`shadow_atlas_view` in 00-bindings-vertex.wgsl, `shadow_transmit_at`): where the
  point is lit and its view holds a sheet (the table's row 6 y, so a view without one never reads the
  atlas), the four transmittance texels round it, each passing everything unless its nearest sheet is
  nearer the light than the point by two texels, blended bilinearly (CPU twin `receiver_transmit`).
  The visibility returned carries how much; `g_shadow_tint` its colour, which the light loop and the
  sun term multiply into the light. So a person between the lamp and the tent, and the film itself,
  are not dimmed; the shelves inside are.
- **The casters**: the see-through list joins the caster lists as `CasterList::SeeThrough` (lib.rs),
  whose sheets alone cast: what else rides it at full opacity (mirrors, the tents' zipper tapes, an
  editor highlight) never cast and still does not (joined as a plain list, it took the racks gate's
  open floor at noon from 200 to 52 codes in both arms, sheets or none). A sheet near a shadowed
  light or in the near sun tile is drawn once per view it falls in, on the per-draw loop, through its
  own small pipeline (no megashader, no material groups). The GPU-driven path draws opaque casters
  only. A face with only a sheet in it gets its tile, as a face with an opaque caster does.
- **Costs**: `gpu.shadow_partial` (the pass), the atlas in `vram.shadow_atlas`: 32 MB at Full, 8 MB
  at Simplified (a 4096 or 2048 depth atlas has a 2048 or 1024 transmittance atlas at 8 bytes a
  texel), counted in each Room light shadows level's memory (Full now reads 96 MB) and said on a line
  of its own under the levels ("Of this level's 96 MB, 32 MB holds how much light gets through glass
  and frosted plastic"; first put inside the level's line, which the snapshot at 960 px showed running
  off the page). The fragment stage samples 14 textures with it, then 15 with
  the film blur's pyramid, of the device's 16. Showcase `partial_shadows` "0" is the red twin.

**The blur behind the film** (`renderer/film_blur.rs`, `assets/shaders/film_blur.wgsl`, `film_frost`
in 90-fragment-main.wgsl):

- **Why it grows with the gap**: a point of a frosted sheet passes on light from a cone behind it
  (half-angle atan of the film's `params2.z`, `scatter_spread` 0.15 in the data, a game choice), which
  meets a surface a gap g behind in a disc of radius g * 0.15: a mushroom touching the cover stays
  sharp, a bag 30 cm behind is a 4.5 cm blur, the back of the tent 50 cm behind 7.5 cm. Tried first
  at 0.36 (20 degrees): the shelves went to an even milk, shapes and all, against the look the
  cover's data asks for ("hides the shelves' detail but not their shapes"). The gap is held to the
  film's `blur_reach_m` (0.7 m, the cover's own depth; `film_gap`): past the cover's far side a
  sheet sees that far side, another milky sheet, which writes no depth, so unheld the room metres
  beyond made every tent's inside the widest blur and pulled the dark room round it in (the near
  tent's front read 20% darker at night than the same pixels sharp, measured with the pyramid shown
  directly through a hot-reload patch). Only the film's HAZE is blurred, its
  scattered share of what gets through (0.65 of 0.8 for the tent, 81%); the rest goes straight
  through and stays sharp.
- **How**: (1) the films' faces turned away from the eye are drawn first, as before, over the opaque
  scene (the camera's film mode FAR, a legacy uniform slot no shader read); (2) a COLOUR PYRAMID of
  the scene target (half size at its base, a 13-tap downsample per level, up to six levels; Jimenez,
  SIGGRAPH 2014, the colour pyramid HDRP's rough refraction reads), the base's alpha the view depth of
  the nearest surface; (3) the see-through pass with the film mode NEAR: each film's near faces pick
  the level whose texels match the disc on screen and blend four bilinear taps round it (a tent
  filter). TAA's history was the other candidate and is wrong: it holds the films themselves, a
  feedback loop. Settings > Graphics > Image > Blur behind frosted plastic (on by default), the
  pyramid's memory at the window's size beside it (about 10 MB at 2560 x 1440); off, a camera
  screen's re-render, an orthographic camera or no float scene target draw the film whole, as before.
- **A known limit**: see-through things behind a film (a window beyond a tent) are drawn after the
  pyramid, so through the film they show only at its straight-through share.
- **Costs**: `gpu.film_blur` (the far sides and the pyramid, only while a film is in view), the near
  sides inside `gpu.transparent`, `vram.film_blur`. Showcase `film_blur` "0" / "1" / "auto".
- **A known limit**: the blur is screen-space, so near a cover's outline it borrows what is beside
  the tent, not only what is behind its film: at night, with the dark room round the nearest tent,
  its front read 12% darker over the whole tent (a far tent among lit ones, unchanged: 0.0446
  against 0.0447). The fix is a coverage mask from the far-side pass, the taps weighted by it.

**Measured** (2026-11-14, RTX 4070, release build, the rig at 2560 x 1387, vantage
`film-racks-night` (the 25b pose, doors down), one boot, `same_park`, arms alternated, medians of
three; other agents compiled throughout, so the processor numbers are wall clock on a busy machine;
captures `fm-ab3` in the session scratchpad):

| | Simple, no partial casters (before) | Partial casters and the blur (after) |
|---|---|---|
| `gpu.shadow_partial` | 0 | 0.026 ms |
| `gpu.film_blur` (far sides and pyramid) | 0 | 1.05 ms |
| `gpu.transparent` | 4.49 ms | 3.99 ms (the far sides moved out) |
| see-through work in all | 4.49 ms | 5.04 ms (+0.55) |
| `gpu.scene` | 9.84 ms | 9.95 ms (within the 0.8 ms the arms wander) |
| `cpu.film_blur` | 0 | 1.1 to 1.3 ms (an encoder and a submit of its own) |
| `vram.film_blur` | 0 | 9.0 MB |
| `vram.shadow_atlas` | (the depth atlas, 64 MB at Full, plus buffers) | +32 MB, the transmittance atlas |

The light through the film, from the pixels: the centre of the nearest tent's front at night reads
linear 0.0084 without the partial casters and 0.0067 with them (blur off in both), 0.80 of it: the
film's 0.8. At noon (`film-racks-noon` alone on its boot, one alternation, captures `fm-ab4`):
`gpu.film_blur` 1.11 ms, `gpu.transparent` 4.54 to 4.01 ms, `gpu.shadow_partial` 0.024 ms. (Taken
after the night vantage on one boot, the noon capture showed no sun on the open floor, 52 codes
against 200 when it was the boot's first vantage: run each clock on a boot of its own.) The racks gate (`home-shadow-metrics.mjs --gate`, atlas off against on, partial casters
on and off) passes either way: the shelf keeps 0.209 / 0.210 of its light, the open floor moves
0.00 codes, the hut's floor keeps 0.124. Over the 0.5 ms budget planned for the blur: the far-side
pass shades the covers' backs through the full surface shader, which the see-through pass did
before (half of it moved, not added), and the processor's 1.1 to 1.3 ms is one more encoder and
submit; folding both into the see-through pass's own submit (the far sides through a second camera
group, since the film mode rides the camera uniform) is the next step.

### Built: the rest of the casters on the GPU, and the blur folded and edge-correct (2026-11-14)

The operator's question stands ("Shouldn't shadows and all other renderer stuff be on the GPU?"):
after the GPU-driven casters the processor still drew the cutouts, the skinned bodies and the
see-through sheets one draw at a time, uploaded every caster every frame, and the blur behind the
film cost an encoder and a submit of its own.

- **Draw sets** (`shadow_gpu::DrawSet`, `SetKind`): the cull (`shadow_cull.wgsl`) now writes each
  (view, batch) into its SET's run of the view's section of the argument buffer, a set being one
  pipeline over one vertex source, so each set of a face is ONE `multi_draw_indexed_indirect_count`.
  The sets: plain surfaces (the fast path's shader, now read at an 80-byte instance), card-hair
  cutouts of one material (`assets/shaders/shadow_atlas_cutout.wgsl`, `fs_shadow`'s type 26 branch
  written again and held equal to it by `the_cutout_sets_test_is_fs_shadows`; the material's albedo
  at group 1, the threshold in the instance's extra), and see-through sheets (drawn by
  shadow_transmit's own pipeline into the transmittance atlas: its 80-byte instance IS the cull's,
  the sheet's transmittance in the extra). A source is the arena, or a skinned body's own vertex and
  index buffers. The rule is the same `keeps` for every set; the processor tests the few casters of
  the non-plain sets per face (so a set is drawn, and its material bound, only where it has a caster)
  and stops at the first caster of a set that passes, as it did for the plain casters.
- **The skinned near bodies cast from the vertices the main view draws**: their meshes'
  `prev_vertex_buffer` marks them, and their set's source is their own output buffer (the own-mesh
  pool's, one source for every pooled body), skinned this frame by the compute pass that the same
  encoder records first. Never the arena: a copy keyed by the mesh's serial would hold last frame's
  pose (`a_skinned_body_casts_from_the_vertices_skinned_this_frame` draws both and sees the arena's
  shadow stay behind when a bone moves). Their bounds are the generous body sphere (`BODY_RADIUS_M`),
  culled on the GPU like any caster.
- **The caster upload writes only what changed** (`shadow_gpu::changed_runs`): the buffer's last
  contents are kept and compared caster by caster, and only the runs that differ are written (runs
  under eight apart joined). Versioned by its own contents, so it cannot go stale; with
  `humanity_core::reuse::enabled()` false every caster is written every frame, as before.
- **What still goes through the per-draw loop**: the swaying classes (photoscanned leaves, cluster
  cards, the wind classes: their shapes come from the megashader's vertex stage), the sprite tree
  cards (terrain), and the MIDDLE-TIER bodies and the first-person twin, which the main view skins in
  the vertex shader, so there are no skinned vertices to cast from (see what remains, below).
- **The blur behind the film, folded** (`film_blur.rs`): the far sides, the coverage and the pyramid
  are recorded into the see-through pass's own encoder and go with its one submit; the far sides bind
  a camera group of their own (`far_camera`, made with the others in `rebuild_camera_bind_groups`),
  because the film mode rides the camera uniform and one submit cannot hold two values of one
  buffer, and the films' object uniforms are the see-through list's own slots (one upload).
- **Edge-correct: a coverage mask** (the known "dark edges at night"). The films' faces are drawn
  once more, depth-tested against the scene and writing nothing but 1 into an `R8Unorm` mark at the
  render's size; the pyramid's base weighs each scene texel by that mark, texel by texel (a 4 x 4
  tent, `base_texel` its CPU twin), every level keeps colour times coverage in rgb and the coverage in
  alpha, and `film_frost` divides one by the other (`film_covered`, `covered_mean`): a NORMALIZED
  CONVOLUTION (Knutsson and Westin, CVPR 1993), so a texel no film covers weighs nothing however wide
  the disc. The depth behind moved to the pyramid's second layer (`texture_2d_array` at binding 12,
  still one of the stage's 16 textures). A bilinear tap was not used for the base: it would mix a
  covered texel's coverage with its uncovered neighbour's colour.
- **Only the screen the films cover**: `screen_rect` projects each film's bounding sphere (its view
  box's corners; one reaching the eye's plane takes the whole render) and `level_rect` carries the
  rectangle to each level, padded by the downsample's reach; every level is cleared whole (coverage
  0, which is what it is outside the films) and only that rectangle is shaded.
- **The red twins**: showcase `shadow_gpu_more` "0" puts the bodies, the card hair and the sheets
  back on the per-draw loop (the merged GPU-driven path); `film_v1` "1" gives the blur its own
  encoder and submit again, no coverage and the whole screen (the merged blur).

**Measured** (2026-11-14, RTX 4070, release build, the rig at 2560 x 1387, `same_park`; "new" the
four captures of this rung, "old" three of `shadow_gpu_more` "0" with `film_v1` "1", alternated,
medians; night vantages on one boot, noon on another; other agents compiled throughout, so every
capture was marked contaminated and the processor numbers are wall clock on a busy machine;
captures `s3-ab-night` and `s3-ab-noon` in the session scratchpad):

| Vantage | `cpu.shadow_local` old / new | thread (`cpu.span.shadow_atlas`) old / new | `gpu.shadow_local` old / new |
|---|---|---|---|
| shadow-hall-chair-night | 2.38 / 1.95 (-18%) | 2.83 / 2.43 | 0.272 / 0.273 |
| shadow-racks-night | 3.01 / 2.02 (-33%) | 3.60 / 2.55 | 0.213 / 0.214 |
| film-racks-night | 2.49 / 2.37 (-5%) | 3.05 / 2.97 | 0.275 / 0.274 |
| anim-crowd-near | 2.84 / 2.27 (-20%) | 3.12 / 2.75 | 0.250 / 0.218 |
| home-racks-noon | 2.01 / 1.67 (-17%) | 2.52 / 2.11 | 0.271 / 0.271 |
| film-racks-noon | 2.04 / 1.75 (-14%) | 2.62 / 2.26 | 0.273 / 0.271 |
| shadow-racks-noon | 1.44 / 1.35 (-7%) | 1.81 / 1.73 | 0.210 / 0.210 |
| home-overview-noon | 2.20 / 4.29 (see below) | 2.53 / 4.80 | 0.603 / 0.603 |

The overview is the one vantage where the new arms read higher, all four of them (3.8 to 5.0 ms),
but the arm with this rung's casters and the blur off read 2.24, and the frame's other processor
costs moved as much between arms there (`cpu.scene` 5.7 to 9.6 ms): it follows the blur being on, not
the casters, and wants a quiet-machine measurement before anything is concluded. Commands and draws
(the log line): the hall's 43 views in 59 commands of 5 sets (the merged path 43), its classic draws
242 to 230; the crowd's caster draws 793 to 520 to 610, the 148 near bodies' plain casters and their
hair (24 sets, most of them one hair material each) all on the GPU; the caster upload writes 0 to 37
of 700 to 960 casters a frame. **What is left on the per-draw loop**, so the 0.3 ms target is still not
met: in the hall and the racks the cutouts that SWAY (214 of the hall's 230 classic draws are
photoscanned leaves and cluster cards, not card hair), and in the crowd the middle tier's skinned
draws (about 540 a frame). The pictures are the same: the share of pixels more than 4 codes apart,
new against the per-draw loop (`shadow_gpu` "0") of one park, 1.89% in the hall against 0.96% between
two new captures (a moving person), 0.65% against 0.28% over the racks at night, 2.76% against 3.02%
in the crowd, and a diff of the tent racks shows only edges and the floating labels; the racks gate
passes (`shadow-metrics.mjs --gate`: the racks at night keep 0.434 of their light under the shadow;
`home-shadow-metrics.mjs --gate`, atlas off against on: the shelf keeps 0.202, the open floor moves
0.00 codes, the hut's floor keeps 0.124).

The blur behind the film, `cpu.film_blur` old / new: film-racks-night 0.89 / 0.98, film-racks-noon
0.79 / 0.80, shadow-racks-night 1.29 / 1.16, and where films are in the see-through list but none on
screen 0.91 / 0.005 (the hall) and 1.32 / 0.005 (the planet hut): the rectangle test stops it. **The
fold saved no processor time**: the instrumented log line (`[FilmBlur] cpu this frame`) splits it into
the setup 35 microseconds, the far sides of 14 films 160, the coverage 160 and the pyramid 620 to 700,
the pyramid costing that even over a 5 x 5 rectangle, so it is the six render passes, six bind groups
and six uploads a frame, not the submit the merged version blamed. **The GPU met its plan**: the blur's
own work (`gpu.film_blur`, the coverage and the pyramid) 0.098 ms over the tents at night (0.084 before,
the whole screen without coverage), 0.048 over the racks, 0.022 in the overview; the far sides
(`gpu.film_far`, the films' own shading the see-through pass did before) 0.89 ms. Against the films
drawn sharp (`film_blur` "0"), the nearest tent's whole front at night reads 8.9% darker with the merged
blur and 7.4% with this one, its upper front (where the shelves show through) 17.8% and 14.4%, the strip
along its outline 3% in both, and the far tents among lit ones 4.1% and 4.5% brighter: the coverage
removes what the outline borrowed from beside the tent (the GPU test proves it texel by texel), and
what is left is the blur moving the lit inside's light about, which a sharp drawing of the cover does
not do (it also draws a cover's faces unsorted).

**Next, in the order they pay**: the pyramid as ONE compute pass of six dispatches with its level
bind groups made with the pyramid and one upload of all six levels' numbers (the 0.62 ms); the
swaying classes on the GPU path (`wind_displace` written once more for an instanced cutout shader,
lockstep-tested like the hair: most of the hall's and the racks' remaining draws); the middle tier
compute-skinned once a frame into a shadow pool (the compute shader needs an output base separate
from its source's, `skinning.wgsl` `vertex_base` serves both today) and drawn as a skinned set (the
crowd's 540 draws).

### Built: the film pyramid as one compute pass, the swaying leaves and the middle tier on the GPU (2026-11-14, rung 4)

The three items above, in that order, and BUG-305 on the way.

- **The pyramid as one compute pass** (`film_blur.rs` `encode_pyramid`, `cs_base` and `cs_down` in
  `film_blur.wgsl`, the same arithmetic as `fs_base` and `fs_down`): a dispatch per level over the
  whole level, shading only the level's rectangle and writing 0 (coverage 0) everywhere else; one
  upload of all six levels' numbers into 256-byte slots; the level groups made with the pyramid (they
  hold only its own views, the sampler and the params buffer), the base group kept while the scene
  and depth views are the same ones (`TextureView` is Eq), the coverage group made once; with the
  reuse switch off every group is made again every frame. The pyramid gained `STORAGE_BINDING`
  (rgba16float storage writes are core WebGPU). Red twin: showcase `film_passes` "1", the six
  render passes (`encode_pyramid_passes`).
- **The swaying plants as sway sets** (`shadow_gpu::SetKind::Sway`,
  `assets/shaders/shadow_atlas_sway.wgsl`): types 19 to 22 (photoscanned meshes, procedural plants,
  cluster cards, baked bark), one indirect command per material a face. The wind is vs_main's own
  `wind_displace` copied verbatim (the file defines `camera`, `vs_model` and `vs_rot` for it; `vs_rot`
  is the inverse transpose, exact for the translate-rotate-scale matrices every caster is) and fed the
  per-draw loop's own wind and clock (`lit_uniform`'s `light7_cone_inner` and `sun_color.w`, written
  once a frame); the fragment test is fs_shadow's LOD dither and its type 19 and 21 cuts. The
  instance's extra carries the type, the wind class (`shadow_gpu::wind_class`, vs_main's selection
  twinned) and the LOD fade. A FINDING, not changed here: `lit_uniform` zeroes both the wind and the
  clock, so the room-light shadows of swaying plants, on either path, stand at the fallback breeze's
  lean at clock 0 and never sway; the sway sets keep exactly that, so the picture is unchanged.
- **The middle tier from a shadow pool** (`renderer/shadow_pool.rs`, a child module of
  local_shadows): each middle-tier or shadow-only body whose sphere reaches a shadow view is
  compute-skinned ONCE a frame into one pool buffer (the near bodies' `skinning.wgsl`, which gained an
  `out_base` separate from its source's `vertex_base` and a flag that skips the last-pose write;
  params 32 bytes), each person a range of it (`shadow_pool::plan`, grown to the largest crowd met,
  a power of two); its regions join the GPU path as plain and card-hair casters with a batch of their
  own each, the model matrix the palette's (`skinning::rows_to_model`), the bounds the body sphere.
  A body's regions are now ranges of ONE index buffer, so a body is one vertex source. The per-draw
  loop skips the draws taken (`Skinning::shadow_gpu`). Red twins: `shadow_gpu_sway` "0",
  `shadow_gpu_crowd` "0".
- **BUG-305, on the way** (merged to main on its own): an off-screen view (a hi-res screenshot, a
  camera screen) with a film in sight panicked in wgpu validation, because the coverage pass paired
  the window-sized mark with the view-sized depth. The blur now stands down in any off-screen view
  (`blur_fits`) and the coverage pass, `FilmBlur::encode_coverage`, refuses a depth of another size.
  A hi-res screenshot therefore shows films unblurred.

**Measured** (2026-11-14, RTX 4070, release build, the rig at 2560 x 1387, `same_park`; "new" four
captures of this rung, "old" three of its red twins together (`film_passes` "1", `shadow_gpu_sway`
"0", `shadow_gpu_crowd` "0": rung 3 as merged), alternated, medians; night on one boot, noon on
another). **The machine was NOT quiet**: the captures ran between about 10:05 and 10:25 Pacific, and three to
five other agents compiled throughout (the build slot showed two or three compiles running and up to nine waiting at
every check; every capture was marked contaminated), so these are wall-clock processor numbers on a
busy machine, with outliers of 7 to 11 ms in single captures that the medians absorb; captures
`s4-ab-night` and `s4-ab-noon` in the session scratchpad.

| Vantage | `cpu.shadow_local` old / new | `cpu.film_blur` old / new | `gpu.shadow_local` old / new |
|---|---|---|---|
| shadow-hall-chair-night | 1.73 / 1.47 (-15%) | 0.005 / 0.005 (no film on screen) | 0.307 / 0.309 |
| shadow-racks-night | 2.39 / 2.14 (-11%) | 2.33 / 0.70 | 0.252 / 0.257 |
| film-racks-night | 3.13 / 2.88 (-8%) | 1.31 / 0.65 (-50%) | 0.324 / 0.326 |
| anim-crowd-near | 2.06 / 1.83 (-11%) | 0.96 / 0.59 | 0.246 / 0.169 |
| home-racks-noon | 1.62 / 1.59 | 0.76 / 0.51 | 0.302 / 0.302 |
| film-racks-noon | 3.29 / 1.41 | 0.81 / 0.43 | 0.307 / 0.307 |
| shadow-racks-noon | 2.03 / 1.96 | 0.93 / 0.86 | 0.253 / 0.246 |
| home-overview-noon | 2.12 / 2.40 (noise: new 1.03 to 3.14) | 0.94 / 0.63 | 0.732 / 0.732 |
| planet-built-inside | 0.78 / 0.88 | 0.005 / 0.005 | 0.010 / 0.011 |

What moved: **the per-draw loop is empty** where it was busiest. The hall's 151 classic caster draws
(94 cutouts) went to 0, drawn instead as about 50 sway sets (one per leaf and card material) in 169
commands over its 43 views; the crowd's 453 to 483 skinned body draws and 14 cutouts went to 0, its
363 regions of 36 bodies drawn from the shadow pool (32 MB at that crowd) in a few sets. **The film
pyramid's own cost fell from 620 to 700 microseconds to about 200** (the `[FilmBlur]` log line:
setup 36, far sides of 14 films 180, coverage 150, pyramid 200, smoothed), which is most of
`cpu.film_blur`'s halving. **What did not move enough**: `cpu.shadow_local` fell 8 to 15% (the 0.3 ms
target is not met) and `cpu.film_blur` sits at 0.4 to 0.7 ms (target 0.2). The shadow split now reads
uploads 250 to 550 microseconds, recording the draws (the per-face set tests and about 170 indirect
commands) about 400, the submit about 250 and the GPU cull's commands 150: what is left is no longer
per-caster work but per-face and per-frame structure. The caster gathering for the new classes
(model matrices for about 200 swaying casters; the pool's gather of 500 middle draws) moved into
`cpu.shadow_near` (0.25 to 0.55 ms in the crowd), so the thread span (`cpu.span.shadow_atlas`) of
the crowd stayed level (2.36 / 2.46) while the hall's fell (2.08 / 1.91). GPU time is unchanged
everywhere except the crowd, where drawing the pool's copies is cheaper than skinning each body
again per face (0.246 to 0.169 ms).

**The pictures are the same**: the share of pixels more than 4 codes apart, new against old, sits
inside the share between two captures of one arm everywhere (the hall 1.9 to 2.1% against 1.6 to
1.8%, the racks at night 0.4 to 0.6% against 0.35 to 0.5%, the crowd 3.0 to 3.5% against 3.2 to
3.3%, the noon racks 1.1 to 1.3% against 0.5 to 1.1%, the films 7.2 to 7.8% against 7.1 to 8.1%,
which is the films' own temporal noise). The gates pass: `shadow-metrics.mjs --gate` (the racks at
night keep 0.423 of their light under the shadow), `home-shadow-metrics.mjs --gate` on/off (the
shelf keeps 0.201, the open floor moves 0.02 codes, the hut's floor keeps 0.123).

**Next, in the order they pay** (none of it per-caster any more): the uploads (the cull's views and
the shadow table each frame, `write_shadow_table`), the per-face set tests on the processor (one sway
set per material made the hall's set count 51: a bindless or texture-array albedo would make the
plants ONE set), the submit (the atlas's own encoder could ride the scene's, as the film blur's did),
and for the film blur the far sides and the coverage (two passes of 14 draws each; the coverage could
be a second target of the far-side pass). Then a quiet-machine re-measure, which this rung could not
get.

### Built: a small map kept for every near lamp (2026-12-23, rung 2)

**What was wrong.** Eight lamps had shadows. Every other one lit whatever its reach touched: the kitchen's ceiling
panel lit the bedroom's floor through the wall, and a shut door kept no light out. Only the floors between storeys
stopped it (`slab_blocks_light`).

**What is built** (`src/renderer/kept_lamps.rs`, `kept_light_visibility` in `00-bindings-vertex.wgsl`).

- The atlas has a second layer of the same size. A lamp has a slot in it: six faces of 128 texels, three by two. A
  4096 layer has room for 160 lamps, a 2048 one for 40. (Since 2027-01-01 152 on Full: the Sun's wide view has the
  layer's last corner, `src/renderer/wide_kept.rs`.)
- The lamps are the nearest, by how far the eye stands outside each one's light, none past 200 m. A lamp keeps its
  slot until another is 2 m nearer. It is known by its place in the home to the centimetre, so a home that
  moves in the frame's space (off the ship that space moves with you) keeps its maps; one that turns does not.
- **Nothing has to say that it moved.** The plan had been a version bumped by whatever moves; a home has doors, lids,
  machines, conveyors and plants, and the first one forgotten would have left a shadow standing in the air. So each frame
  looks at what stands round 16 of the lamps (8 on Simplified), in turn, from the frame's own list of things: which shapes, and
  where (`Round`, four sums whose order does not matter). A map whose surroundings are no longer what they were when it was
  drawn is drawn again, and so is one whose lamp's light goes farther or less far; the one drawn longest ago is drawn again
  whatever its surroundings say. In all at most 4 maps a frame (2 on Simplified), and up to three times as many that are new,
  nearest first. A door that shuts is in every map after 10 frames. (Until 2026-12-25 the 4 drawn longest ago were drawn again
  every frame, changed or not: 2.0 to 2.7 ms of the card's time in five places of the ship at 20:00, and 40 frames for a door,
  two seconds at 20 a second. Showcase `kept_lamps` "turn" is that, to compare. Measured on 2026-12-26 at home 1's garden, the Commons and
  the town square at 20:00, 2560 wide on an RTX 4070: 0.7 to 0.8 ms now, 2.0 to 2.5 ms the old way.)
- **What is in them**: everything opaque and everything with a cut shape that stands still. Bodies are not: at 30
  pictures a second or fewer their shadow would step. They have shadows from the budgeted lamps. Glass and film are
  not: they let the light through.
- **The lookup** works out the face and the depth itself from two rows of the table (the lamp's place and reach; its
  corner in the atlas), where a view of the sharp maps takes seven, and compares four times. A texel is 8 cm wide
  5 m off, so the edges are as coarse as that. The place asked about moves out along its surface by the texel, and
  toward the lamp by at most 2 cm: with more, a wall's own thickness was crossed and a line of light ran along the
  floor behind it.
- A lamp that has a sharp map this frame uses that one. Strips up to 3 m have a map from their middle; a longer strip
  still shines through walls (rung 3).
- Off on the picture: showcase `kept_lamps` "0".

**Measured** (RTX 4070, 2560 x 1440): 0.7 to 0.95 ms in all, on and off in one running game: on the
street at midnight, in a room at night and in the kitchen at noon. Drawing the maps again in turn (`gpu.shadow_kept`) is 0.5 to
0.9 ms of it.

**Tests** (`kept_lamps_tests.rs`): which lamps have maps and in what order they are drawn, with reuse on and off; a
home that moves and one that turns; lamps in one place; every slot inside the atlas; and on a graphics card a lamp
with a plate on each of its six sides, drawn into a slot that held something else and asked about 6,000 places
before, on and behind the plates.

### Built: shadows that soften with distance (2026-12-23, rung 2b)

**What was wrong.** Every edge was about 3 cm of blur wherever it fell. A chair's shadow under a ceiling panel looked
cut out of paper, and the leaves of a tree 10 m up drew hard lines on the grass.

**What is built** (`shadow_soft` in `00-bindings-vertex.wgsl`; Fernando 2005, "Percentage-Closer Soft Shadows").

- 16 looks round the place find what stands nearer the light. None: lit. Otherwise their mean distance says how wide
  the lamp's edge is seen past them, and 16 comparisons over a disk that wide say how much light is left.
- **No teeth on a wall nearly along the light** (2027-01-01). There a dot of the map is drawn out long, and the chin's shadow on a
  white coat under a high Sun had teeth 1 cm deep. The least blur, one dot elsewhere, grows there to 2.5 dots
  (`SHADOW_STEEP_DOTS`), with no more looks than before.
- **One number per view.** In a map from a lamp the blur is radius x (1 / blocker - 1 / receiver), and what the map
  stores is 1 - near / distance, so the blur is a plain multiple of the difference of two stored depths. The Sun's map
  stores metres, so it is there too. `local_shadows::spread` works the multiple out and the table carries it in a place
  each kind of view left free.
- **A surface does not shade itself.** Each place in the wide disk is compared at the depth the surface itself has
  there. On a flat surface a stored depth changes evenly over the map, so that is one slope a pixel, from the way the
  surface faces (its own, without the grain of its texture).
- **How large a lamp is** (`RoomLight::radius_m`): what it is drawn at. A bulb 9 cm, a 60 cm panel 34 cm, a spotlight's
  or flashlight's lens 2.5 cm, a screen its own size to half a metre; a strip a fifth of its length, for both ways,
  until rung 3. The Sun is half a degree across: 5 cm of blur 10 m from a leaf.
- The widest blur is 16 texels either way, or a thirty-second of the tile (16 cm on a floor 2.5 m under a lamp with
  512 texel faces). With temporal anti-aliasing the disk turns from pixel to pixel and frame to frame, and the frames
  put together make it smooth; without it the disk stays still and at most 6.4 texels wide.
- Not in the kept lamps' small maps (their texels are coarser than most of the blur), the wide view over a ring, the
  sky's views, or the light in the air.
- Level: `soft` in `data/gui/shadow_levels.json`, on in Full. Off on the picture: showcase `soft_shadows` "0".

**Measured** (RTX 4070, 2560 x 1440): 0.2 ms on the front promenade, 0.4 on the street at midnight,
0.5 to 1 ms in a room at night. Where Temporal anti-aliasing runs, each of the two steps takes 8 looks turned with the pixel and
the frame; 16, tried first, cost a room with eight lamps 5 ms and looked the same.

**Tests** (`soft_shadows_tests.rs`), on a graphics card: the edge under a sheet 1 m and 3 cm up against how much of a
round lamp a place there really sees, for a bulb and a panel; floors that lean up to 56 degrees and stay lit; and
the shader's numbers against the Rust ones.

### Built: a plainer shape where a map is coarse (2026-12-26, rung 2c)

**What was wrong.** In the back garden at 20:00 the lamps' maps took 6.9 ms of the card, and their size had nothing to do with it:
eight lamps, 36 faces of 128 to 512 points. It was triangles. A garden near you is one mesh of up to 600,000 corners and a tree
right before your eyes has 90,000 triangles of leaves, and each face drew all of them, though its points lie 0.4 to 1.6 cm apart for
every metre from the lamp.

**What is built** (`src/renderer/plainer_shapes.rs`). Every plant and garden already has a plainer shape, the one it is drawn with from
afar. Where a map's points are at least `coarse_from_m` apart (data/gui/shadow_levels.json, 2 cm) at the nearer half of the thing, it
casts with that one: as much of a thing as the map can show, the rule virtual shadow maps are drawn by (Karis, Stubbe and Wihlidal,
"A Deep Dive into Nanite Virtualized Geometry", SIGGRAPH 2021, choose their triangles by the map's own points). Close to a lamp and
in the Sun's near view (1.6 cm) a plant casts as fine as it is; the Sun's farther views take the plain shape always. Both shapes ask
the same question of the same sphere, so one of them casts into each view and never both, on the processor (`Shape::casts`) and on
the card (`right_shape` in `shadow_cull.wgsl`) alike. A shape no view of this frame wants is not copied into the arena.

- **Told every frame** (`tell_plainer_shapes`, `engine/home_meshes.rs`): `:near` casts as `:far`, `:close` and `:full` as `:plain`. A
  garden of which no plain mesh is made yet casts as it is drawn.
- **The red twin**: showcase `plainer_shapes` "0" (metres in place of the level's; "auto" the level's).
- **Measured** (2026-12-26, RTX 4070, 2560 wide, 20:00, against the same game with the pin at "0"): in home 1's garden 3.8 ms of graphics time less (lamps 1.9, the
  Sun's near views 1.2, its wide ones 1.2), on the Commons 0.9 (its Sun views 3.0), on the town square 0.6, which is within the scatter: no garden casts there. Plainer
  still, at 5 or 1 cm for everything, brought nothing beyond the scatter (up to 1.8 ms either way).

**Tests**: `a_thing_casts_with_one_of_its_two_shapes`, `what_has_no_plainer_shape_casts_as_it_is` (plainer_shapes.rs),
`the_card_casts_with_the_shape_the_processor_names` (shadow_gpu_tests.rs), `each_garden_mesh_knows_its_plainer_one` (plot_gardens.rs).

### Built: what stands still is drawn once for the sharp lamps (2027-01-01, rung 2d)

`src/renderer/still_faces.rs`. Measured before it on the town's square, highest graphics (RTX 4070, build c7fdf26758): 45 to 47 lamp faces drawn whole in every
picture, 28 to 31 million triangles of things that stand still, `gpu.shadow_local` 4.0 to 5.1 ms and 1.7 ms of the processor's time. What is left of it: not yet
measured.

- **What is kept.** For each face of a sharp lamp the depth of everything in it that stands still (`src/renderer/standing.rs`), in a texture as wide as the atlas: room for
  twice as many lamps as the level has sharp ones, so one that goes out of view, or whose faces change size with its rank, finds its own again. 36 MB on Full, 8 MB on
  Simplified; Settings > Graphics counts it with the shadow atlas.
- **How a face is drawn.** The picture is laid into the face's place in the atlas (one triangle that copies depths), then what moves is drawn on top: bodies, swaying
  plants, carts, trams, doors under way, glass. The shading is unchanged and sees the same depths. The graphics card's own sorting (`shadow_cull.wgsl`) knows a face that
  takes only what stands still and one that takes only the rest.
- **When a picture is true.** It carries the lamp's place, its cone, how far and how wide the face looks, and a sum of numbers, one for each thing that stands still in the
  lamp's light: its shape and where it stands. A door that begins to open is no longer in the sum, so in that very frame the face is drawn whole, as before. So a picture is
  right or it is not used.
- **Never much dearer.** At most six faces are made anew a frame, only for a lamp that has asked for the same picture twice running: a lamp in somebody's hand never has
  any. One whose light flickers keeps its reach, up to 15 % further than asked. One picture in 16 frames, the oldest, is made again whatever it says.
- **How to look at it.** `shadow.lamp_faces`, `shadow.lamp_faces_laid` and `shadow.lamp_faces_made` in the frame's counts; `gpu.shadow_still` is the time the new pictures
  take; showcase `{"still_faces":"0"}` draws everything for every picture again, as does "turn off all reuse".
- **The network carries nothing of it.** Budget on Full: under 1 ms for `gpu.shadow_local` and `gpu.shadow_still` together in the halls and on the square.

### Built: under the deck no lamp from over it counts (2027-01-01)

Measured in the town's goods store, 18 m under the gardens (RTX 4070, highest graphics, build c7fdf26758): 35 lamp faces in every picture, 47.9 million triangles in
them, `gpu.shadow_local` 5.9 ms. 15 million were one garden's leaves, drawn into 22 faces of lamps that stand in that garden, and leaves sway, so rung 2d could not
have kept them. Now the lamps over the deck are left out of the frame's lights while the eye is in the halls, the pods or the tram, and the shadow atlas is given
only what stands down there (`src/engine/closed_rooms.rs` `lamps_that_arrive`, `reached_of`), by the rule the scene itself has gone by since 2026-12-23. The ones
left are the hall's own, which face down and have one face each. Showcase `{"closed_rooms":"0"}` is its red twin. What is left of the cost: not yet measured.

### Written: a garden casts patch by patch (2027-01-02)

Those 15 million triangles were dear from the garden itself too, by night: 682,000 of them, all the plants of one plot in one mesh 24 m in radius, drawn whole into
each of the 22 faces that saw any of it, though a lamp there reaches nine metres. `crates/humanity-terrain/src/patches.rs` cuts such a mesh into patches of 5 m:

- **The same mesh, in another order.** The plants' worker puts its triangles patch by patch and notes where each patch lies; the picture on the screen draws the whole
  as before. Only what is both heavy (20,000 triangles and up) and wider than a patch is cut, so small plants and lone ones stay one piece.
- **Each patch is a caster by itself** (`Caster::patch` in `local_shadows.rs`), with its own sphere, so the tests that leave out what a lamp does not reach, and
  what casts nothing you can see, work on it: for the graphics card's own sorting and for the per-draw loop alike. Patches no view sees are not even asked.
- **No shadow changes**: the same triangles fall into the same places. Showcase `{"shadow_patches":"0"}` casts the whole garden again (the red twin); the two
  pictures must be alike.
- **Reckoned, not measured:** a face a quarter of the way round sees about 64 m² of a plot of 1,870, and with the patches that reach over its edge 10 to 15 % of it:
  1.5 to 2 million triangles in place of 15. The network carries nothing of it, and it holds no memory of its own.

**Considered and left out: leaves that stand still in a far map.** A leaf that sways by less than one point of the map could be kept with what stands still (rung 2d), or
its face drawn only when the leaves have gone one point. By the wind's own numbers a leaf of a plant 2 m tall goes up to 28 cm a second in a light breeze, and a face of
512 points has them 1.2 cm apart at 3 m: a point in one picture at 25 a second. Lamps in a garden stand among its plants, so nearly every such face would be drawn for
every picture all the same.

### Built: by day a lamp's shadows end where nobody sees them (2027-01-01, before rung 2d)

**What was wrong.** A lamp's sharp shadows went to where it still gives 2 lux, by day as by night. An eye closed for noon sees nothing of 2 lux, and yet
the lamps' shadows cost as much on the town's square at noon as at night: 3.8 of 51.7 ms, and 4.7 in home 1's garden (RTX 4070, highest graphics).

**What is built** (`src/renderer/least_light.rs`). They end where what the lamp still gives would be seen as less than `least_seen` of white
(data/gui/shadow_levels.json, a thousandth) by the eye as far as it is open now, if that is more than the level's own lux: 32 lux at noon, so a post lamp's
shadows go a little over 3 m. In a room, in a hall and by night it is the level's own 2. A camera screen that looks into a darker place has an eye of its own, and the widest open
one counts. Fewer lamps are then in view at all and their faces hold less. The small kept maps go as far as ever: they are what stops a lamp at a wall.

- **In steps** of half a doubling, down at once and up with slack, so the lamps' reach stands still while the eye only trembles: what rung 2d will keep stays true.
- **The red twin**: showcase `lamp_least` "0", the level's own lux whatever the eye sees.
- **Measured**: LEAST_LIGHT_MEASURED, in the next build.

**Tests** (`src/renderer/least_light_tests.rs`): `a_lamps_shadows_end_sooner_by_day_and_nowhere_else`, `the_least_light_goes_in_steps_with_slack`.

### Tried and left out: rays to the lamps (2026-12-27, rung 6)

Built whole on a branch (a ray query from each point to up to 6 lamps past the ones with sharp maps, against a tree of boxes over the solid things
within 60 m) and measured by turns with the maps in one running game at 20:00, 2560 x 1387, RTX 4070:

| Place | Scene, rays sent | Scene, maps, rays' code in the shader | Scene the evening before, no such code |
|---|---|---|---|
| Home garden | 27.7 to 29.6 ms | 28.0 to 29.1 | 22.5 to 23.4 |
| Commons | 30.1 to 31.4 | 30.0 to 30.9 | 22.7 to 24.7 |
| Main Street | 19.7 to 19.8 | 19.5 | 13.4 to 13.5 |
| Town square | 30.9 to 32.0 | 28.9 to 29.2 | 20.9 to 21.6 |

- **It looks the same as the maps.** In all four places a picture with rays differs from one with maps about as much as two with maps differ from each
  other (1.0 to 4.8 of 255 on average, against 1.0 to 4.3). Looked at closely, the far paving of the town square is worse: rays leave a faint pattern of dots.
- **It saves nothing.** Leaves and people are not in the boxes, so every map is still drawn (4.4 to 5.6 ms, the same with and without rays), and the
  processor has 0.3 to 1.2 ms more to do.
- **The scene took 6 to 8 ms more even with no ray sent.** The ray query in the one big surface shader is the cause: a build
  of the same week without it (film 4, 2026-12-27) takes 22.2 to 22.8 ms in the garden at 20:00, where the build with it took 27.7 to 29.6.

**When to look again:** when leaves can be in the boxes at no great cost, so that the maps go; and then in a pass of its own, never in the surface shader.

## 11. Questions only the operator can answer

1. **How many lamps should Full shadow?** Rung 1 shadows the 8 that matter most where you look
   (Simplified 4). The homestead's halls are lit by dozens of overlapping panels (40 lamps reach the
   ground hall's view), so a person under them casts many faint shadows rather than one dark one,
   which is what a real room lit that way looks like. Since rung 2 (2026-12-23) the lamps past the 8 have small
   maps of what stands still, so the number only decides how many lamps shade people. Recommendation: keep 8.
2. **Long strips (line lights) light without shadows until rung 3.** A shadow from a strip's midpoint
   would be wrong for a long strip; one of up to 3 m has its small map from there (rung 2). Recommendation: rung
   3's sampled strips for the rest.
3. **The default.** Full on every machine (the "max-graphics default" the other lighting controls
   use), Off in low impact. Recommendation: keep Full as the default; the Settings line warns where
   the 64 MB passes an eighth of a card's own memory.
4. **Off is free since rung 1b (2026-11-12, section 10)**, with no hitch (the twins compile in the
   background), and the Settings line says so. What is left is Full's cost while on: about 2 ms of
   the scene pass in the busiest hall (most of it the lookup code's register pressure) and about
   2 ms of the processor for the casters' draws there. Recommendation: rung 2 (the static casters'
   depth kept per face) next, which takes the walls and furniture out of the per-frame draws and so
   most of the processor cost; the shadow mask only after a depth pre-pass exists for its own sake.
   **Updated 2026-11-13**: the GPU-driven casters (section 10) took the processor's share in the
   hall from 2.5 to 1.5 ms; what is left is the casters still drawn one at a time (cutouts, the
   swaying classes, the skinned bodies) and a fixed 0.6 ms (skinning, uploads, submit).
   Recommendation now: carry the GPU-driven path to the skinned bodies and the cutouts first (they
   are most of what is left on the processor, and the crowds are where it grows), then rung 2,
   which saves GPU time rather than processor time once the draws are the GPU's own.
