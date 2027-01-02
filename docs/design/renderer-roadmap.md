# The renderer roadmap: what is missing, the 2030 technique for each, and the order

<!-- planned files: data/gui/render_scale_levels.json -->

Written 2026-11-12 for the operator's question of 2026-11-10: "Is there anything else renderer related
that we're missing?" This is the plan of record for the renderer gaps that no other plan owns.
Section 1 is what the renderer has and lacks, read from the code; section 2 the shared foundation
most of the gaps stand on (motion vectors, jitter, a thin G-buffer); sections 3 to 10 each gap as a
2030 release would build it, with how it fits this engine, its cost on the RTX 4070 and on an RX 580
class card, its Settings control, its simplified mode and its hardware notice; section 11 the
budgets together; section 12 the build order with rungs; section 13 the questions only the operator
can answer.

Plans this one leans on and does not repeat: [local-light-shadows.md](local-light-shadows.md)
(every near shadow; its shape is the model for this file), [sun-cascades.md](sun-cascades.md),
[room-gi.md](room-gi.md) (bounced light in rooms), [hdr-scene-target.md](hdr-scene-target.md) (the
float scene target and the one tonemap), [character-animation.md](character-animation.md) (bodies,
hair, the look), [graphics-settings.md](graphics-settings.md) (every control's words and cost line).
The upscaler scan with its licences quoted: [2026-11-12 upscalers and anti-aliasing](../reference/research/2026-11-12-upscalers-and-anti-aliasing/README.md).
Engine rules for anyone building a rung: [docs/ai/renderer.md](../ai/renderer.md).

**Checked against the code 2026-12-11:** section 1's constraints updated for the wgpu 30 upgrade
(2026-12-07): ray queries on DirectX 12, the HDR surface's colour spaces; the sampled-texture count
recounted from the pipeline layout (15 of 16, not 14); the claim that the clouds and room probes
ignore the reuse switch removed (they obey it since 2026-11-13). The table in section 1 is still
the reading of 2026-11-12 apart from its marked notes.

**Every cost below is an estimate unless it says measured.** The operator's card is an RTX 4070
(504 GB/s, about 29 TFLOPS) driving 2560 x 1440 at 120 frames a second, so 8.3 ms a frame; the
project's floor is an RX 580 (256 GB/s, about 6 TFLOPS, 4 or 8 GB) at 1920 x 1080. A full-screen pass
limited by memory traffic costs about the same on the RX 580 at 1080p as on the 4070 at 1440p; one
limited by arithmetic costs about 2.5 times as long. Measured today, for scale: the crowd vantage
(`anim-crowd-near`, fifty people indoors) spends 13.46 ms of graphics card time a frame, 7.57 of it in
the scene pass (graphics-settings.md); the homestead's ground hall's scene pass is 11.5 to 13.2 ms
(renderer.md). The game does not reach 120 frames a second there today, which is why upscaling
(section 3) is part of the first rung, not an afterthought.

## 0. Where this plan stands (checked against the code, 2026-12-22)

The operator, 2026-11-12: "Let's make sure we properly fully develop everything and include everything."
And on 2026-12-22, when a model's metal turned out to be lost: "I thought I asked you to fully implement
rendering, lighting, particles, etc. a long while ago? Let's make sure we have absolutely everything we
need to make the game look realistic and all kinds of cool not realistic visual effects."

He was right. Rungs 1a and 1b were built on 2026-11-13 and 14 and mirrors on 2026-11-21; then the plan
stopped, because `docs/PRIORITIES.md` never named it. It does now.

| Rung | State |
|---|---|
| 1a, 1b Temporal anti-aliasing, hashed alpha | **Built** |
| 1c Edges only | **Built** (2026-12-23): `edges_only.rs`, with the shares worked out in the shader, so no lookup pictures (section 3.5) |
| 2 Render scale and upscaling | **Built** (2026-12-23, [render-scale.md](render-scale.md)): our own, native resolution unless a person chooses otherwise |
| 0 A model file's own material | **Built 2026-12-22** for the home's machines and furniture ([blender-models.md](blender-models.md) section 3). Not yet: glow, see-through glass, plants and decorations |
| 3 Reflections | **Mirrors, 3a and 3b** (2026-12-22): every opaque surface, as much as it is smooth, reflects its room with the furniture in it, the ring's far side and ground, or a planet's sky (`96-reflect.wgsl`); a model's metal also shows its ceiling panels as squares (`86-shiny.wgsl`). People, and what stands on an open deck or a planet, wait for 3c; see-through glass and water still have their own |
| 4 Skin, cloth, clearcoat, eyes, teeth | **Built** (2026-12-23, [surface-finishes.md](surface-finishes.md)) but for light that crosses from one feature of a face to the next (it waits for rung 3b's targets) and teeth |
| 5 One tone curve | **Built** (2026-12-22): the scene target holds light and the present pass shows it ([hdr-scene-target.md](hdr-scene-target.md) section 8) |
| 5b Glow round bright lights (bloom) | **Built** (2026-12-22, section 6.2) |
| 5a Real light units, eye adaptation | **Built** (2026-12-22, [lighting.md](lighting.md) 2.1 and 2.8) |
| 5 The sky's real twilight (BUG-141) | **Built** (2026-12-22, [atmosphere-and-sky.md](atmosphere-and-sky.md) 2.2), rows O2 and O4 with it |
| 5c HDR output | **Built** (2026-12-23, [hdr-display.md](hdr-display.md)); not yet seen on an HDR display |
| 6 Decals | **Built** (2026-12-23, [surface-marks.md](surface-marks.md)): stains, scorches, prints and scuffs as shapes in data, laid on before the light. Pictures (posters, signs) are not built |
| 7 Surface relief | **Built** (2026-12-23, [surface-relief.md](surface-relief.md)): the near ground, bark, bricks, boards, slabs and panels; soft edges, detail at every size, and moss, soil, wear and dust by rule (2026-12-24). Stones as real shapes, whose outline shows, are not built |
| 8 Depth of field, motion blur, photo mode | **Built** (2026-12-23, [camera-blur.md](camera-blur.md)); both blurs are off until turned on |
| 9 Volumetric fog and smoke | **Built** (2026-12-23, [lit-air.md](lit-air.md)): dust, fog and a fire's smoke hold the light of lamps and the Sun |
| 9 Ambient occlusion indoors | **Built** (2026-12-23, [near-shade.md](near-shade.md)): corners, under furniture and at the foot of small things, for the ship and a planet's ground alike |
| 9 Colour grading | **Built** (2026-12-23, [picture-looks.md](picture-looks.md)): looks as data, laid on the light before the tone curve |
| 9 See-through things in their true order | **Built** (2026-12-23, [see-through-order.md](see-through-order.md)): farthest first, pane by pane, in place of an order-free blend |

**Everything is to be built, starting now** (the operator, 2026-12-22, on the list of what is missing:
"Let's implement everything. Keep blur off by default."). So depth of field and motion blur are choices a
person turns on. A session of its own has the plan since that day; a model's own material and reflections (rungs 0,
3a, 3b) are with the 3D models session, and `docs/design/visual-effects.md` with a third.

**Two gaps this plan did not list:**

- **A model file's own material.** The game read only a model's base colour picture, so its metal, gloss,
  relief and glow were dropped, and every machine model drew matt. This is rung 0, built the same day but
  for the glow. (Still only the first primitive of the first mesh.)
- **Particles are mostly unused.** `data/particles.ron` defines 15 effects; play uses seven (rain, snow,
  dust, sparks, drifting leaves, dive bubbles, space dust). Fire, smoke, explosion, engine exhaust,
  welding, healing, magic sparkle and bubbles are never started. The sprites are flat, take no light from
  lamps and cut hard edges where they meet a surface. **Closed the same week** (2026-12-22 and 23,
  [visual-effects.md](visual-effects.md)): effect files start all of them, and particles have pictures, soft edges and
  the light of the lamps near them.

**The order from here.** Rung 0 is built, with the room's shell for its metal to reflect. Then 3a and 3b, so
that metal outdoors has its sky, metal indoors shows what stands beside it, and floors can be polished; then 5 (one brightness, then bloom), 9's ambient occlusion, 6, 9's
volumetric fog, 4, 7, 8, 1c, 2, 5c. Upscaling moves back because he plays at native resolution. Nothing is
dropped.

**Nine more realism gaps** (a read of the code on 2026-12-22; costs are estimates). A star marks one that
has a design of its own elsewhere, which this plan had not named.

| # | What is missing | How | Cost | Needs |
|---|---|---|---|---|
| 1 | Furniture, crops and near trees sparkle far away and blur up close: a model's picture has no smaller copies (`src/renderer/materials.rs`, `mip_level_count: 1`) and is held to 1,024 pixels (`src/assets/mod.rs`) | **Built 2026-12-22 but for BC7** (`src/renderer/model_materials.rs`, `picture_levels`): smaller copies, 8x anisotropy, and leaves that keep their cover, for every model, plant and photographed tree. BC7: [blender-models.md](blender-models.md), rung 4 | about 0 ms, a third more picture memory before BC7 | Nothing |
| 2* | A lit campfire warms you, and since 2026-12-23 shows flames, sparks, smoke and light (one effect); the fire is not simulated | F3 to F6 of `docs/design/fire-props-and-combustion.md` | 0.3 to 0.6 ms | General particles (`docs/design/visual-effects.md`, block 2) |
| 3 | On a planet, rain falls through a roof: only the surface mode and the height stop it (`src/engine/frame_particles.rs`) | A height map from above; drops stop at it | about 0.1 ms | Nothing |
| 4 | **Built** (2026-12-23, [open-sky.md](open-sky.md)): each place on a planet is lit by the sky it sees, and sunlit ground lights what is over it. Light probes are not built | | | |
| 5* | **Built** (2026-12-23, [open-sky.md](open-sky.md)): rain wets what is open to the sky, fills hollows and dries; snow settles and melts | | | |
| 6 | Smoke, steam and dust ignore lamps and cut hard lines into walls | Soft edges, and light from the lamps | 0.2 to 0.6 ms | Block 2 |
| 7* | Clear glass bends nothing. The sea: **built** 2026-12-23 ([water-rendering.md](water-rendering.md) 2.7): it bends and mirrors what is there, with a net of light on a shallow bottom | The same copy of the scene, read by glass | 1.3 to 1.9 ms beside the sea | the ship's glass is another session's |
| 8* | Small objects seem to float (`docs/design/local-light-shadows.md`): **built** 2026-12-23 ([near-shade.md](near-shade.md)) | Contact shadows, a short march through the depth | 0.8 to 2.1 ms | nothing more: it works on the finished picture |
| 9 | **Built** (2026-12-23, [surface-marks.md](surface-marks.md)): grass leans away from feet, springs back, and keeps a path for some minutes | | | |

Row 1 joins rung 0, since both are about how a model's pictures are read. Rows 3, 4 and 5 are one piece of
work on one map, and come after rung 5. Unreal effects (teleports, shields, holograms, portals, cartoon
looks) and the building blocks both halves share: `docs/design/visual-effects.md`.

### 0a. Built, but not finished: outdoors

The operator, 2026-12-22, on the parts listed as working: "Can we make sure those are fully implemented? Not
missing anything that would make them even better?" A read of the code that day found all of them in play and
none of them finished. Ordered by how much a person would notice for the least work; costs are estimates.

| # | What is wrong or missing | How | Cost | Needs | How to tell it works |
|---|---|---|---|---|---|
| O5 | Thunderstorms had no lightning | Built 2026-12-23 ([lightning.md](lightning.md)): the cloud lit from inside, a bolt now and then, the land and the rain lit for a moment, and thunder that comes late | 0.9 ms over the sea, and only while there is a flash | nothing | a cloud glows from inside |
| O8 | **Built** 2026-12-24: Earth leans by its real tilt, and what hangs over it leans with it; every world has one calendar that the sky, the seasons, the weather and the crops all read ([game-clock.md](game-clock.md), "One calendar per world") | `cosmos::earth_equator`, `time::sky_seconds`, `solar::sun_over_ground` | 0 | nothing | noon Sun at 19 degrees in December: `the_noon_sun_is_low_in_december_and_high_in_june` |
| O9 | **Built** 2026-12-23 ([water-rendering.md](water-rendering.md) 2.5 and 2.7): daylight fails with depth and a lamp keeps its colours, the net of light, the bright circle overhead. Shafts under water are not built | | | | |
| O10 | **Built** (2026-12-23): people and furniture cast the Sun's shadow out to 240 m on a planet, 128 m on a ring's deck ([sun-cascades.md](sun-cascades.md) section 5); soft edges are I9 | `renderer/sun_steps.rs`, `data/gui/shadow_levels.json` | 0 to 2 ms | nothing | a person at 50 m has a shadow |
| O11 | Built 2026-12-23, off by default ([sea-waves.md](sea-waves.md)): the waves a wind raises, on four sizes of water, that turn with it, draw their crests together and break | done on the graphics card; the same water holds a swimmer | 0.1 ms, which the simpler water gives back | his word on which sea is the default, asked with both as pictures | no repeat seen from 150 m up |
| O12 | Lakes are flat sheets | Built 2026-12-23 ([water-rendering.md](water-rendering.md) 2.8), on the map's own sheets: no lake class in the mask was needed | 0.1 ms | nothing | a lake mirrors its shore and ripples, and its bottom shows |

Built 2026-12-22, with rung 5: O1, the clouds' shade on everything under them ([clouds.md](clouds.md)); O2, O3
and O7, the Moon leading by night, with shadows, lit clouds and a path on the sea; O4, the curved air and ozone
of a real twilight; O6, light shafts that stop at clouds ([lighting.md](lighting.md) 2.2,
[atmosphere-and-sky.md](atmosphere-and-sky.md) 2.2).

Also missing, smaller: distant rain curtains, rainbows, Saturn's rings, other planets' moons, haze coloured by
direction, waves that break on a shore. Constructed clouds ("Ultra") wait for increments 14 to 16 of the
environment program and its 4 ms limit; the far cloud rung for its own gates (BUG-079).

### 0b. Built, but not finished: indoors and at night

The same question for lamp shadows, bounced light, smooth edges and mirrors, read from the code on 2026-12-22.
Smooth edges are finished for the main view; mirrors have finished their first rung; lamp shadows and bounced
light work with limits a person meets. Costs are estimates.

| # | What is wrong or missing | How | Cost | Needs | How to tell it works |
|---|---|---|---|---|---|
| I1 | **Built** (2026-12-23): six places aboard photograph themselves with the light in question on and off and fail when too little changes: the home's lamps, its bounced light, its windows by day, the square, the street at night, a light you carry | `scripts/lib/off-check.js`, `off_probe` in `tests/visual/vantages.json` | 0 | nothing | the check goes red with the shadow maps off |
| I2 | **Built** (2026-12-23): a lamp's shadows go as far as its light is 2 lux (`shadow_reach`, `least_lux` in `data/gui/shadow_levels.json`): 11 m for a post lamp, where they stopped at 5.3 m | | | | a person 9 m from a post casts a shadow |
| I3 | **Built but for the sky** (2026-12-23): the mirror has the main view's smooth edges and hair, and the shadows of the lamps behind you. Windows in it are still black: no sky and no ring | The picture of the open air that rung 3a makes for metal | about 0 | 3a | the ring through the window in `home-mirror` |
| I4 | **Built** (2026-12-23): things that share one shape (doors, farm animals, vehicle parts) each keep their own movement (`MotionBook`), so they leave no trail | | | | an opening door leaves no trail |
| I5 | **Built** (2026-12-23, [room-gi.md](room-gi.md)): daylight comes in by the windows and open doors, and a lit room lights the next through its doorway | Openings in each room's box (`renderer/room_openings.rs`) | nothing above the noise | nothing | the kitchen at noon is brightest by its window |
| I6 | **Built** (2026-12-23, [lighting.md](lighting.md) "A light you carry"): the light key turns on the headlamp, flashlight or lantern you carry, a real beam with shadows that also lights the room by its bounce. Batteries do not run down, and other players do not see it yet | `engine/held_light.rs`, `data/lighting/held_lights.ron` | not measured yet | nothing | a beam and a shadow on a wall |
| I7 | **Built** (2026-12-23, [local-light-shadows.md](local-light-shadows.md) "A small map kept for every near lamp"): the 160 lamps nearest you (40 on Simplified) each have a small shadow map of the walls, doors and furniture round them, in a second layer of the atlas, drawn again in turn. A strip longer than 3 m still shines through walls | `renderer/kept_lamps.rs`, `data/gui/shadow_levels.json` | 0.7 to 0.95 ms, 64 MB | nothing | a dark room beside a lit one stays dark |
| I8 | Streets have no lamps, and near neighbours' gardens stay dark while far ones show their lamps | Street lamps and window glow (Colony spaceship, after the standing homes) | 0.2 to 0.5 ms | I7 to keep them out of rooms | pools of light on the street |
| I9 | **Built** (2026-12-23, [local-light-shadows.md](local-light-shadows.md) "Shadows that soften with distance"): on Full, a lamp's and the near Sun's shadows blur by how large the light is and how far the shadow falls | `shadow_soft` in `00-bindings-vertex.wgsl`, `data/gui/shadow_levels.json` | 0.2 to 1 ms | nothing | a chair leg's shadow is sharp only at the floor |
| I10 | **Built** (2026-12-23, [lighting.md](lighting.md) 2.4c): the 8 nearest screens each light the room with the mean colour of their picture, as a flat sheet that throws shadows; smooth surfaces show ceiling panels and screens in their own shape | `renderer/screen_light.rs`, `86-shiny.wgsl` | 0.1 to 0.6 ms | I7 | the room takes the screen's colour |
| I11 | **Built** (2026-12-23, [room-gi.md](room-gi.md) "Rung 2"): on High and Ultra, what stands in a room and who is in it block the bounced light and send some back in their own colour | `renderer/room_blocks.rs`, `room_blocks.wgsl`, `data/lighting/room_things.ron` | 0.6 ms | indoor contact shading | darker under a table |
| I12 | Ray-traced lamp shadows: **tried and left out, 2026-12-27** (no difference to be seen, 6 to 8 ms more, numbers in [local-light-shadows.md](local-light-shadows.md)) | Was: a choice for cards that can (his can): the pinned wgpu offers it on DirectX 12 as an experiment, with `dxcompiler.dll` beside the exe | 2 to 3 ms | a finding on that file's licence first | every lamp casts a shadow |

## 1. What the renderer has, and what it lacks (read from the code, 2026-11-12)

The coordinator's audit of 2026-11-10 (the journal) was checked against the code. It holds, with
four corrections (marked).

| Area | State | Evidence |
|---|---|---|
| Anti-aliasing | **none** (temporal anti-aliasing built 2026-11-13, rung 1a: section 12): no MSAA in the 3D world, no TAA, no FXAA or SMAA, no motion vectors, no render scale | every world pipeline `sample_count: 1`; `billboard_bake.rs`: "this engine has no MSAA anywhere"; only the Settings model preview (`gui/model_view/gpu.rs`) multisamples |
| Temporal history | clouds only, and indexed by direction, not screen | `45-cloud-temporal.wgsl`: "No previous view-proj plumbing, no disocclusion vectors" |
| Indirect specular (reflections) | **none anywhere except the water** (correction: not only indoors) | `80-fragment-shared.wgsl`: `ambient = albedo * indirect * ao`, diffuse only; outdoors a metal or a wet surface reflects no sky; room probes carry irradiance only (`room_probes.rs`); the water samples the sky table itself |
| Material lobes | one GGX lobe, foliage transmission, the hair's Marschner lobes, and since 2026-12-23 soft skin, cloth sheen and a clear coat; no anisotropy | `50-brdf.wgsl`, [surface-finishes.md](surface-finishes.md) |
| Material textures | the ground (colour and normal layers), garments and hair (colour and normal packed side by side); most surfaces are procedural types with one albedo slot | `00-bindings-vertex.wgsl`, `materials.rs` |
| Decals | `renderer/surface_marks.rs`, `87-marks.wgsl` | [surface-marks.md](surface-marks.md) |
| Light units | real since 2026-12-22: lamps in lumens, the Sun in lux; colour is RGB, not a temperature | `light.rs` (`units`), `data/lighting/light_types.ron` |
| Exposure | from the picture itself, by a histogram, since 2026-12-22 (until then fixed constants per shader) | `exposure.rs`, `data/lighting/exposure.ron` |
| White | from the light where the eye is, part of the way, since 2026-12-23 (until then every light kept its full colour) | `eye_white.rs`, the same file |
| Colour by night | fades below 5 nits and is gone at 0.005, since 2026-12-23 | `eye_night.rs`, the same file |
| Tonemap | once, in the present pass; the scene target holds light (built 2026-12-22; until then each shader tone-mapped its own output) | `pbr/07-tone-curve.wgsl`, `present.wgsl` |
| Bloom | built 2026-12-22 (the first version was never applied) | `bloom.rs`, `data/lighting/bloom.ron` |
| HDR display output | on a display in HDR, light up to its own brightest (2026-12-23, [hdr-display.md](hdr-display.md)); elsewhere the first sRGB format offered | `hdr_display.rs`, `data/lighting/hdr_display.ron` |
| Parallax, displacement | parallax with its own shade within 15 m (2026-12-23, [surface-relief.md](surface-relief.md)); no displacement | `89-surface-relief.wgsl`, `surface_relief.rs` |
| Depth of field, motion blur | both, off by default, and photo mode (2026-12-23, [camera-blur.md](camera-blur.md)) | `camera_blur.rs`, `photo_mode.rs` |
| Eyes, teeth, tongue | the generated eyeballs, drawn by the shader with an iris behind a cornea; teeth and tongue are "converted nowhere yet" | [surface-finishes.md](surface-finishes.md); character-animation.md, known limits |
| Ambient occlusion | the near shade (2026-12-23), over everything that is not see-through; it dims a pixel's light from everywhere and its strongest lamp's by their own shares; materials carry an albedo-based occlusion | `near_shade.rs`, [near-shade.md](near-shade.md) |
| Present | sun shadows with cascades, room light shadows (rung 1), light shafts, room GI rung 1, atmosphere, clouds, ocean, particles, the float scene target with one dither | the plans above |

### The constraints every rung lives in

- **A forward renderer** with six class entries, one per pipeline, and the H1 rule: a heavyweight
  branch costs every pixel of every pipeline that compiles it, so each new lobe gets its own
  `override` switch and lives in one class entry (renderer.md). Measure each new term with the rig's
  hot-reload A/B, compiled in and switched off against compiled out.
- **Sampled textures: 14 of the 16 a shader stage may use** (recounted 2026-12-22. wgpu counts the
  pipeline LAYOUT's entries, not the shader's declarations; the class pipelines' layout,
  `pipeline.rs` "PBR-lite Pipeline Layout", has four in group 0: the room light atlas, the shadow
  atlas, `shadow_transmit` and `film_behind`; and ten in group 3: albedo, two cloud volumes, the
  weather map, the sun shadow map, the ground array, the ring floor's far homes, the sky view, the
  tree atlas, the ocean spectrum. The two atmosphere tables left the layout that day: no
  megashader code read them, and the sky-view pass has a layout of its own. The emission depth
  is group 1 of the emission pass's own layout and does not count here). The limit is
  `wgpu::Limits::default()` (still 16 in wgpu 30), kept deliberately since v0.782 to v0.784 shipped
  unbootable on a limit. **Two bindings are left for every future feature that samples inside the
  megashader**, so this plan puts most new work in passes
  of its own and spends what is left on decals and (later) one more.
- **Storage buffers: 6 of 8 a stage** (lights, tile counts, tile indices, regions, room GI, the shadow
  table). **Colour attachments: 32 bytes a pixel** across all targets of a pass (the default).
- **No sampler LOD bias in wgpu** (`SamplerDescriptor` has clamps and anisotropy only), so a temporal
  upscaler's sharper texture reads are `textureSampleBias` in the shader.
- **Two depth spaces a frame**: `render_scene_onto` clears depth (reverse Z, `Depth32Float`) and draws
  the homes, furniture and bodies in their own, after the celestial pass drew the planet in its own.
  One end-of-frame depth buffer therefore cannot reproject the whole picture: each pass must write
  its own motion (section 2).
- **Ray queries are experimental in wgpu, and on DirectX 12 since the 2026-12-07 upgrade to wgpu
  30.** When this was written (wgpu 24) they were Vulkan only, and this engine runs DirectX 12 on
  Windows (`gpu_choice.rs`). wgpu-hal 30.0.2's DirectX 12 adapter offers
  `Features::EXPERIMENTAL_RAY_QUERY` when the card has ray tracing tier 1.1 and shader model 6.5
  (`dx12/adapter.rs`; the RTX 4070 qualifies, an RX 580 does not), and like every `EXPERIMENTAL_`
  feature it is only granted when the device is asked with the unsafe
  `ExperimentalFeatures::enabled()` token, whose own documentation warns of "UB-containing bugs".
  So the blocker for the ray-traced rungs is no longer the wgpu version: it is choosing to opt in
  to an experimental feature, plus the fallback every rung needs for cards without it. The engine
  asks for no ray-query feature today.
- **The tile light lists** are a 16 x 9 screen grid built on the processor, 64 lights a tile
  (`light_tiles.rs`); decals bin into the same grid (section 7).
- **No caches across runs; reuse only versioned and behind the switch.** A temporal history is
  data kept across frames. Every history in this plan (the anti-aliasing history, the reflection
  denoiser's, the room reflection captures) is thrown away every frame while the Dev page's "Turn off
  all reuse" is on (`HUMANITY_NO_REUSE=1`), so a smear that smells like stale data is ruled in or out
  with one click. The clouds and the room probes obey it too, since 2026-11-13 (commit 74bcb077f:
  `humanity_core::reuse::enabled()` in `cloud_temporal.rs`, `room_probes_gpu.rs` and the cloud
  history drop in `celestial.rs`).

## 2. The shared foundation: motion vectors, jitter and a thin G-buffer

Anti-aliasing, upscaling, the reflection denoiser, motion blur, the hair's single pass and later the
ray-traced shadows and volumetric fog all need the same three things. They are built once, in the
first rung (section 12).

1. **Motion vectors** (screen-space velocity, `Rg16Float`, 4 bytes a pixel), written as a second
   colour target by **every opaque pass**, celestial and scene, each with its own camera's previous
   matrices, because the scene pass clears depth. What moves on its own writes its own motion:
   - near bodies (compute-skinned): last frame's skinned positions kept beside this frame's (a second
     vertex buffer per near body, ping-ponged; the skinning pass already writes the first);
   - middle-tier bodies (vertex-shader skinning): last frame's bone palette kept beside this frame's
     (a second palette buffer; about 4 KB a body);
   - the far tier's baked animation: the previous frame index;
   - wind-moved foliage (classes 19 to 23): the wind evaluated at the previous time as well, in
     `vs_main`;
   - the ocean: its displacement at the previous time (the spectrum pass keeps the previous frame's
     displacement, in the water's own binding);
   - the floating origin: on the frame the origin moves (`floating_origin.rs`) the previous matrices
     are re-expressed in the new origin, or every pixel streaks for one frame.
   The velocity target is cleared to a sentinel meaning "sky": those pixels reproject by the camera's
   rotation alone, which is exact for the stars, the sky and the clouds (whose own history is
   already by direction).
2. **Jitter**: a sub-pixel offset added to the projection each frame (a Halton 2,3 sequence of 8 or
   16), removed again when the velocity is computed. The shadow passes, the cloud octahedral pass and
   the off-screen camera screens are not jittered.
3. **A thin G-buffer** for the passes that run after the opaque scene: the surface normal and
   roughness (`Rgb10a2Unorm`, octahedral normal) and the specular colour with an occlusion term
   (`Rgba8Unorm`), 8 bytes a pixel. With the colour (8) and the velocity (4) that is 20 of the 32 bytes
   a pass may write. It is what lets reflections be added after the forward pass in a pass of their
   own (section 4), instead of costing megashader bindings. Doom (2016) is the shipped reference for a
   clustered forward renderer that writes such a buffer beside its colour for screen-space work
   (Sousa and Geffroy, "The Devil is in the Details: idTech 666", SIGGRAPH 2016 Advances).

The local shadow plan's rung 1b proposes a depth pre-pass for its shadow mask. If it lands first,
the velocity can be written there instead of in the colour pass, and ground-truth ambient occlusion
(section 10) reads the same depth before the scene is shaded.

**Cost** (estimates): the extra targets are 15 MB (velocity) and 30 MB (thin G-buffer) at
2560 x 1440, 8 and 17 MB at 1080p. Writing them is about 0.1 ms on the 4070 with typical overdraw;
the doubled animation work (previous wind, previous palettes) adds up to 0.3 ms in a forest or a
crowd. Velocity adds two interpolants to every pipeline, which can raise the register count of the
fullest path (the H1 lesson): measured through the A/B before it is trusted.

## 3. Anti-aliasing and upscaling (first)

### 3.1 The 2030 technique

**Temporal anti-aliasing with temporal upscaling**, the standard of every current engine: each frame
renders at a jittered sub-pixel position, and a resolve blends it into a history reprojected through
the motion vectors, rejecting history that no longer matches. The published methods: Karis 2014
("High Quality Temporal Supersampling", SIGGRAPH Advances: the closest-depth velocity, the YCoCg
neighbourhood clamp, the reversible tonemap weighting); Salvi 2016 ("An Excursion in Temporal
Supersampling", GDC: variance clipping); Pedersen 2016 ("Temporal Reprojection Anti-Aliasing in
INSIDE", GDC); and the survey that collects them, Yang, Liu and Salvi 2020 ("A Survey of Temporal
Antialiasing Techniques", Computer Graphics Forum 39(2)). Upscaling is the same resolve fed a smaller
jittered image and accumulating into a display-sized history (Unreal's TAAU; AMD FSR 2 and 3).
Machine-learned upscalers (DLSS, XeSS, FSR 4) are the frontier, and none is open source (3.8).
Alongside it, **geometric specular anti-aliasing** (Kaplanyan et al. 2016, "Filtering Distributions of
Normals for Shading Antialiasing", HPG; Tokuyoshi and Kaplanyan 2019, I3D) widens the roughness where
the normal changes fast inside a pixel, so highlights on normal-mapped cloth and ground stop
sparkling; it costs a few instructions and helps with or without TAA.

### 3.2 How it fits this engine

- **The resolve** is one compute pass after the transparent list and before the overlay (labels,
  holograms), the line passes and the particles, which draw after it, unjittered. Particles draw after
  the resolve because a blended sprite writes no depth or motion and would trail (Bevy's TAA notes say
  the same). The present pass then reads the resolved image.
- **The input is light** (since 2026-12-22). The whole resolve works in a reversible squeeze of it
  (Karis 2014: divide by one plus the brightest channel, undone after; `squeeze` in `taa.wgsl`), so a
  spark far brighter than white does not ghost or crawl along every edge it touches.
- **History rejection**: Catmull-Rom history sampling, variance clipping in YCoCg, the closest of the
  3 x 3 depths' motion, and a reset on a camera cut (teleport, vantage jump, world entry, the rigs'
  parks): a jump of more than 50 m in one frame against both the home and the planet the camera is
  locked to (`taa::camera_cut`, BUG-583).
- **Blended surfaces that stay before the resolve** (glass, the water's surface, the hair fringe until
  3.3, the cloud composite's edge) write their alpha into a **responsive mask** that lowers the
  history's weight where they are (FSR 2's reactive mask idea).
- **Texture sharpness**: under TAA the textures are read with a small negative bias, and under
  upscaling with the bias `log2(render width / display width)`, through `textureSampleBias` (wgpu has
  no sampler bias). A contrast-adaptive sharpen after the resolve (written by us after AMD's published
  CAS idea) restores what the blend softens, with a strength slider.
- **The camera screens and the hi-res screenshot** do not use it: the screens render at 10 Hz into
  their own targets; the hi-res capture is already supersampled.

### 3.3 What it changes for the card hair and the alpha-tested foliage

- **Card hair** uses Scheuermann's two passes today (an opaque core at alpha 0.8 and up, a blended
  fringe in the transparent list) precisely because the engine has no MSAA and no TAA
  (character-animation.md). With TAA the fringe becomes **hashed alpha testing** (Wyman and McGuire
  2017, "Hashed Alpha Testing", I3D) in the same opaque pass: below the core each card fragment is
  kept or discarded by a stable hash against its alpha, the hash rotating with the jitter, and the
  resolve integrates the coverage into a soft edge (the common practice for hair cards in engines with
  TAA; Unreal's dithered opacity mask is the same idea). It gains: the fringe writes depth and motion (no ghost), casts into the
  shadow atlas with its true coverage, needs no sorting, and **the player's own fringe appears on a
  planet** (today their body stands in render space, which has no transparent list, so only the core
  is drawn: a known limit in character-animation.md). The two passes stay as the path when
  anti-aliasing is Off or "Edges only".
- **Alpha-tested foliage** (leaves, grass, the far cards) shimmers wherever a leaf is thinner than a
  pixel; TAA is what makes it stable, and with the wind's previous position (section 2) a swaying leaf
  does not ghost. Far foliage can then switch from a hard cut to hashed alpha, and level-of-detail
  crossfades can dither, both of which TAA turns into smooth blends.
- **The near-sun and room-light shadow edges** (PCF) and the cloud march's own jitter become calmer
  too; the shadow passes themselves are not jittered.

### 3.4 Budgets (estimates)

| What | RTX 4070, 2560 x 1440 | RX 580, 1920 x 1080 |
|---|---|---|
| Motion vectors and jitter (section 2) | 0.1 to 0.4 ms; 15 MB | 0.2 to 0.6 ms; 8 MB |
| TAA resolve with sharpen | 0.3 to 0.5 ms; history 59 MB (two `Rgba16Float` frames) | 0.5 to 0.8 ms; 33 MB |
| "Edges only" (SMAA 1x) instead | 0.2 to 0.4 ms; 15 MB | 0.3 to 0.5 ms; 17 MB |
| TAAU at Quality (renders 1707 x 960) | resolve 0.4 to 0.6 ms; history at display size (59 MB); **saves the pixel-bound share of the frame: up to 3 to 5 ms at the crowd vantage** | renders 1280 x 720; similar share saved |
| FSR 3.1 upscaler, if ported (3.8) | about 0.6 to 0.8 ms (AMD's published FSR 2 figure for an RX 6800, a card of the 4070's class, is 0.7 ms at 2560 x 1440 Quality); 134 MB working set (AMD's FSR 3 table) | 1.3 ms (AMD's published FSR 2 figure for an RX 590 at 1080p Quality); 75 MB |

The resolve's cost is mostly memory traffic (about 50 bytes a pixel), so the RX 580 pays about the
same at 1080p as the 4070 at 1440p. Plain TAA is lighter than FSR 2, whose published numbers (above)
bound it from above.

### 3.5 Modes

- **Temporal** (Full, the default): TAA with motion vectors and sharpening; hair in one pass with
  hashed alpha; the render scale offered.
- **Edges only** (Simplified): no history, so no ghosting and no softness; edges smooth, but thin
  hair, grass and highlights still shimmer, and the hair keeps its two passes. **Built 2026-12-23**
  (`edges_only.rs`, `edges_only.wgsl`) after Reshetov 2009 ("Morphological Antialiasing", HPG) and Jimenez
  et al. 2012 ("SMAA: Enhanced Subpixel Morphological Antialiasing", Eurographics): the contrast test, the
  corners kept, one of the two ways blended. The share of each pixel is worked out exactly where SMAA looks
  it up in two pictures, so nothing is copied from it. Its diagonal shapes are not there: a line at 45
  degrees is right as it is, one near it keeps a little of its steps. It takes Temporal's place in the frame,
  12 bytes a pixel (44 MB at 2560 x 1440) and gives back Temporal's 59. It costs 0.39 ms on the RTX 4070 at 2560 x 1440 (`gpu.edges_only`), as much as
  Temporal's `gpu.taa`.
- **Off**: as today. Low impact (`HUMANITY_LOW_IMPACT`) keeps Temporal: it is cheap and the rigs need
  their pictures to match the player's.

### 3.6 Settings > Graphics > Image (a new section)

The cost rows below follow `data/gui/graphics_settings.ron`'s kinds. An id the engine does not record
yet (`gpu.taa`, `gpu.smaa`, and in later sections `gpu.ssr`, `gpu.skin_scatter`, `gpu.present` and the
rest) gets its pass timer in the rung that adds the pass, before its row (graphics-settings.md's
checklist, step 2; the ratchet fails on an id nothing records).

- **Anti-aliasing** (Off, Edges only, Temporal). Hint, what you will see: "Smooths the stair-steps on
  edges. Temporal also steadies thin things that shimmer (hair, grass, leaves, far railings) by
  blending each frame with the last few; Edges only smooths edges without blending, so nothing trails
  but thin things still shimmer." Cost line: `Gpu(["gpu.taa"])` (or `gpu.smaa`), `Shares(["gpu.scene",
  "gpu.celestial"])` for the motion vectors, `Memory(["taa.history"])`.
- **Sharpening** (a slider, shown under Temporal): "Restores the crispness the blending softens; too
  much draws bright edges." `Gpu(["gpu.taa"])` (it runs inside the resolve).
- **Render scale** (**built 2026-12-23**, [render-scale.md](render-scale.md)), levels as data
  (`data/lighting/render_scale.ron`: Native, Quality 67%, Balanced 59%, Performance 50%): each level's line names the pixels it renders and the size it is
  shown at ("renders 1707 x 960, shown at 2560 x 1440"), computed from the window; the measured line
  shows the scene and surface passes at the current level, so picking each and reading the line
  compares them. A level that would render under 720 lines says it is blurry rather than hiding it.
  Offered only under Temporal (it needs the history).
- The page states plainly why DLSS, XeSS and FSR 4 are not offered: each is a binary that may not be
  modified (DLSS only on NVIDIA cards), and HumanityOS uses only open source for its core; that is
  this project's own rule, not a law, a patent or a platform holder's rule.

### 3.7 The hardware notice

Everything here is compute shaders and float storage textures, core on every card wgpu runs, so no
card is refused and the hint says so. The memory line names the card's own memory and the history's
share, warning past an eighth (as the shadow atlas does).

### 3.8 The open-source options (scan: [2026-11-12](../reference/research/2026-11-12-upscalers-and-anti-aliasing/README.md))

Our own TAA and TAAU in WGSL from the papers, with Bevy's TAA (Rust on wgpu, MIT or Apache-2.0) and
Playdead's (MIT) read as references, not copied. AMD's FSR 3.1 upscaler, whose source files are listed
in the MIT section of the AMD FSR SDK's otherwise binary-only licence, is the alternative to measure
against our TAAU before porting. FSR 4 (signed binary only), DLSS ("licensed for you to develop
applications only for their use in systems with NVIDIA GPUs") and XeSS ("provided in binary form only
... without modification") are not adopted. SMAA (MIT) is the Edges only mode. Quotations, dates and
what is unknown are in the scan.

### 3.9 Dev tooling and the reuse switch

- Showcase keys `taa` (off, smaa, temporal) and `render_scale`, the red twins: with `taa` off the
  picture must equal today's.
- **A deterministic capture mode**: the rigs' captures (and `visual-sweep`'s goldens) park the camera,
  reset the history and accumulate a fixed number of frames before capturing, so a capture does not
  depend on the frames before it (the present dither is spatial-only for the same reason).
- A Dev page view of the velocity target and the responsive mask (forever-dev rule: inspection tools
  are permanent).
- With "Turn off all reuse" on, the history is discarded every frame (the picture aliases, as Off),
  which is the A/B the switch exists for.

## 4. Reflections (second)

### 4.1 The 2030 technique

The industry ladder, every rung a fallback of the next: **ray-traced reflections** where the
hardware has ray queries (Unreal's Lumen: Wright, Narkowicz and Kelly 2022, "Lumen: Real-time Global
Illumination in Unreal Engine 5", SIGGRAPH Advances); **stochastic screen-space reflections** with
hierarchical depth tracing and a temporal denoiser (Stachowiak and Uludag 2015, "Stochastic
Screen-Space Reflections", SIGGRAPH Advances; Uludag 2014, "Hi-Z Screen-Space Cone-Traced Reflections",
GPU Pro 5); **parallax-corrected reflection captures** for what the screen does not show (Lagarde and
Zanuttini 2012, "Local Image-based Lighting With Parallax-corrected Cubemaps", SIGGRAPH), prefiltered
by roughness with the split-sum approximation (Karis 2013, "Real Shading in Unreal Engine 4", SIGGRAPH
course); and the **sky** for everything outdoors. Around them: specular occlusion (Lagarde and de
Rousiers 2014, "Moving Frostbite to Physically Based Rendering 3.0"; Jimenez et al. 2016, "Practical
Realtime Strategies for Accurate Indirect Occlusion") and multiple-scattering energy compensation so
rough metals keep their brightness (Kulla and Conty 2017, "Revisiting Physically Based Shading at
Imageworks"; Fdez-Aguera 2019, JCGT 8(1)).

### 4.2 How it fits this engine

- **A rooms-are-boxes advantage.** Lagarde's parallax correction projects a capture onto a box; this
  engine's rooms already are boxes to the probes (`room_probes.rs` traces each room's own box). So a
  room's reflection capture, projected onto its own box, is exact for its walls, floor and ceiling,
  and a fragment uses only its own room's capture, the same rule that keeps the room GI from leaking
  through walls.
- **The specular composite**, a full-screen pass after the opaque scene and before the transparent
  list, adds the indirect specular to the colour: for each pixel it reads the thin G-buffer, takes the
  screen-space reflection where one was found, else its room's capture, else the sky (where the pixel
  is under the sky), and multiplies by the split-sum's analytic environment term (Karis 2014, "Physically
  Based Shading on Mobile", no table), the specular occlusion (the room box, the ambient occlusion)
  and the haze transmittance written by the forward pass. Indirect specular only adds, so it can be
  added late; the megashader gains no binding, which section 1's budget needs.
- **The sky source** is a small prefiltered cube (6 faces of 64 x 64 with five roughness mips) rebuilt
  each frame from the sky-view table the engine already computes (Hillaire 2020): about 0.05 ms. It
  gives every outdoor metal, painted panel, wet rock and window its sky.
- **Room captures**: six faces of 256 (Full) or 128 (Simplified) rendered from the room's centre with
  the scene's static contents and its lamps, people left out, prefiltered into roughness mips. Kept
  across frames, so versioned: a capture is redrawn when its room's version changes (the home's edit
  counter, a lamp switched, a door opened) and on a schedule for the sun through windows (one face a
  frame), and every frame while the reuse switch is off. Resident only for the rooms near and in view,
  by a budget; the rest fall back to the room's ambient colour.
- **Screen-space reflections** (Full only): a depth pyramid (also useful for occlusion culling later),
  tracing at half resolution for rough surfaces and full for smooth ones, reusing the previous
  resolved frame through the motion vectors, denoised temporally with TAA's history and spatially.
  They catch the people and moving things the captures leave out. They see only the scene pass's
  depth space; a celestial-layer reflection (a planet seen through a window, reflected in a floor)
  falls back to the capture or the sky.
- **Glass and water**, which are blended and so miss the composite, read their reflections in their
  own class entries: the water keeps its sky (and gains its room's capture aboard), glass takes the
  room capture. That costs one binding in those entries (one is spare today, three once the two
  stale atmosphere-table slots leave the layout: section 1), or shares the
  sky cube's when the group 3 layout is split by class (a refactor worth its own rung when the
  bindings run out).
- **Ray-traced reflections** (rung 4) replace the screen-space trace where ray queries exist; they need
  DirectX 12 ray queries (wgpu 30 has them behind its experimental opt-in: section 1) and a scene
  representation for the rays (the room
  GI's rung 2 voxelizes each room's contents; triangles for the near scene).

### 4.3 Budgets (estimates)

| What | RTX 4070, Full | RX 580, Simplified |
|---|---|---|
| Thin G-buffer (section 2) | 30 MB; about 0.1 ms to write | 17 MB |
| Sky cube | 0.05 ms; 0.2 MB | the same |
| Room captures | 24 rooms resident at 256: about 100 MB; drawing a face 0.1 to 0.3 ms GPU and up to 0.3 ms CPU only while a room refreshes (nothing when nothing changed) | 12 rooms at 128: about 13 MB |
| Screen-space reflections | 1 to 2 ms (pyramid, trace, denoise); about 50 MB | off |
| The composite | 0.2 ms | 0.25 to 0.4 ms |
| **In all** | **about 1.3 to 2.5 ms; about 180 MB** | **about 0.3 to 0.5 ms; about 30 MB** |

### 4.4 Modes, Settings, hardware

- **Full**: sky, room captures at 256, screen-space reflections. **Simplified**: sky and room captures
  at 128, no screen-space trace (people are not reflected). **Off**: as today, the water alone
  reflects.
- **Settings > Graphics > Light and sky > Reflections** (Off, Simplified, Full): "Shiny things reflect
  what is around them: metal, polished floors, wet stone, windows. Full also reflects people and
  things that move, from what is on screen." Each level's line: the capture size, how many rooms are
  kept, its video memory (computed); measured `Gpu(["gpu.reflect_capture", "gpu.ssr",
  "gpu.reflect_composite"])`, `Memory(["reflect.captures"])`, and what it did this frame ("Now: 9
  rooms reflect, 2 waiting").
- **Hardware**: none past core for Off to Full; the memory warning past an eighth. The ray-traced level,
  when it exists, is offered only where the card has ray queries, and says so where it is greyed:
  what it needs (ray tracing hardware: an RTX 20 series, an RX 6000 series or newer), what this card
  has, and that Full works instead.

### 4.5 Planar mirrors (built 2026-11-21)

A MIRROR is not on the ladder above: a flat mirror is exact only from a second view of the scene,
and screen-space reflections cannot show what is behind the camera, which is everything a mirror in
front of you shows (you, first). So mirrors have their own pass: the scene drawn again from the eye
reflected in the glass's plane, through Kooima's generalized perspective projection whose near plane
is the glass, into a texture sized to the glass on screen, one mirror at a time (the nearest in
view), nothing drawn while none is in view. Mirrors are data (`MachineDef::mirror`); Settings >
Graphics > Light and sky > Mirror reflections (Off, Low, High). The whole design, its budget and its
later rungs: `docs/design/mirrors.md`. The ladder above still owns windows, polished floors, metal
and water.

## 5. Skin, cloth, clearcoat, eyes and teeth (third)

**Built 2026-12-23** as [surface-finishes.md](surface-finishes.md) says: the pre-integrated form for everyone, with an
on and off in Settings. Left of this section: screen-space scattering, anisotropy, teeth and tongue.

### 5.1 The 2030 technique

- **Skin**: screen-space subsurface scattering with a measured diffusion profile, separable (Jimenez
  et al. 2015, "Separable Subsurface Scattering", Computer Graphics Forum 34(6)) using Burley's
  normalized diffusion (Christensen and Burley 2015, "Approximate Reflectance Profiles for Efficient
  Subsurface Scattering", Pixar), as Unreal does; light through thin parts (ears, nostrils, fingers)
  from the shadow map's depth (Jimenez et al. 2010, "Real-Time Realistic Skin Translucency", IEEE CG&A);
  a two-lobe specular for skin's oily layer (d'Eon and Luebke 2007, GPU Gems 3 chapter 14). The
  forward-friendly simplified form is **pre-integrated skin** (Penner and Borshukov 2011, GPU Pro 2):
  the scattering folded into a function of the light angle and the surface's curvature.
- **Cloth**: the Charlie sheen lobe (Estevez and Kulla 2017, "Production Friendly Microfacet Sheen
  BRDF", Sony Imageworks) with Neubelt and Pettineo's visibility (2013, "Crafting a Next-Gen Material
  Pipeline for The Order: 1886"), the model glTF's `KHR_materials_sheen` and Google's Filament use;
  anisotropic highlights for satin and brushed metal.
- **Clearcoat**: a second, fixed-index GGX lobe over the base (Filament's model, glTF's
  `KHR_materials_clearcoat`) for lacquered wood, painted metal, car paint, varnish.
- **Eyes**: refraction through the cornea onto an iris set back in depth, a wet sclera with
  scattering, a specular highlight on the tear film, and a soft occlusion shell where the lids meet
  the eye (Jimenez, von der Pahlen et al., "Next-Generation Character Rendering", GDC 2013; shipped
  digital humans carry such a shell over each eye). **Teeth and tongue**: scattering, plus the mouth cavity's
  occlusion so the back teeth fall into shade.

### 5.2 How it fits this engine

- **Sheen and clearcoat** are lobes inside the light loop, each behind its own `override` switch, in
  the class entries that draw such materials (cloth is type 25; clearcoat goes where lacquered and
  painted materials draw), with their parameters (sheen colour and roughness, clearcoat amount and
  roughness) in the material's uniform as data, never per-item code. The H1 A/B measures each.
- **Pre-integrated skin** is a branch of the skin class: curvature from the screen derivatives of the
  normal (as the hair and cloth already take their frames), the falloff as an analytic fit, so no
  table and no binding.
- **Screen-space skin scattering** (Full): skin pixels write their diffuse light into a target of their
  own (8 bytes a pixel; with section 2's targets 28 of the 32 bytes) and the specular into the colour;
  two separable blur passes run over the skin pixels only (tile-classified), and the blurred diffuse is
  added back. The cost follows the skin on screen, not the number of people.
- **Thin-part transmission** reads the room light shadow atlas (local-light-shadows.md) and the near
  sun tile for the thickness between the light and the surface: a light behind an ear reddens it.
- **Eyes, teeth and tongue**: MakeHuman's eye meshes, teeth and tongue converted the way the bodies
  were (character-animation.md), an eye class branch for the cornea and iris, and the occlusion shell
  as a small blended mesh. Mostly content work; the shading costs little because eyes are small on
  screen.

### 5.3 Budgets (estimates)

| What | RTX 4070, Full | RX 580, Simplified |
|---|---|---|
| Sheen, clearcoat | under 0.1 ms each in a crowd (a few instructions a light, in their classes only) | the same share |
| Skin | screen-space scattering: 0.1 to 0.3 ms typical, 0.5 to 1 ms with a face filling the screen; 30 MB | pre-integrated: under 0.05 ms; nothing extra |
| Transmission | under 0.05 ms (atlas lookups for skin pixels) | the same |
| Eyes, teeth | under 0.05 ms; a few MB of meshes | the same |

### 5.4 Modes, Settings, hardware

- **Full**: screen-space scattering, transmission, sheen, clearcoat. **Simplified**: pre-integrated
  skin, transmission, sheen and clearcoat (they are cheap). There is no Off: sheen and skin are what
  the materials are; Simplified is the cheapest correct form.
- **Settings > Graphics > Light and sky > Skin and cloth** (Simplified, Full): "Full lets light soak
  into skin and spread under it, the softness real faces have; Simplified fakes the spread from how
  curved the skin is, which looks close from a distance." Measured `Gpu(["gpu.skin_scatter"])` and
  `Shares(["gpu.scene"])`, `Memory(["skin.diffuse"])`.
- **Hardware**: none past core.

## 6. Light in real units, exposure, bloom and HDR display

These four belong together, because each needs the scene target to hold linear light, which it has
since 2026-12-22 (hdr-scene-target.md section 8).

### 6.1 Photometric units and a physical camera

- **The 2030 technique** (Lagarde and de Rousiers 2014, "Moving Frostbite to Physically Based
  Rendering 3.0"): lamps in **lumens**, spot and profiled lamps in **candela** with measured photometric
  profiles (the IES LM-63 file format), the sun in **lux** (about 100,000 at noon in a clear sky), the
  sky and emissive surfaces (screens, lava) in **nits**, light colour as a **temperature in kelvin**;
  a **physical camera** (aperture, shutter, ISO folded into an exposure value) with **eye adaptation**
  from a luminance histogram, and pre-exposure (the exposure multiplied in before the float write) so
  half floats never overflow.
- **How it fits**: `light_types.ron` already carries each lamp's electrical watts; a per-type luminous
  efficacy (an LED panel about 100 to 150 lumens a watt, an incandescent about 15) gives its lumens,
  so the lamp's brightness and its power draw come from the same real numbers, which is the
  educational point. Every fixed exposure constant in the shaders (`ATMO_EXPOSURE`, the water's 15) is
  retired into the one camera. The histogram is a compute pass at quarter size.
- **Cost**: the histogram and adaptation about 0.05 ms (4070), 0.1 ms (RX 580); under 1 MB. The real
  cost is a re-tune of every lamp and the sky, once (question 6).
- **Settings > Image > Exposure** (Automatic, with an exposure compensation slider; Manual for photo
  mode): "Automatic adjusts to the light the way eyes do: stepping out of a dim room the day is too
  bright for a moment." `Free` (a number the shading uses) plus `Gpu(["gpu.exposure"])` for the
  histogram.

### 6.2 Bloom, brought back

- **The technique**: an energy-conserving bloom over a mip chain of the linear image, a 13-tap
  downsample and a tent upsample (Jimenez 2014, "Next Generation Post Processing in Call of Duty:
  Advanced Warfare", SIGGRAPH Advances), weak by default: it is the glow a real lens and eye give
  bright things, not a filter.
- **Built 2026-12-23**: `bloom.rs` and `bloom.wgsl`, a compute pass over the finished light just before
  the present, which mixes it in. No threshold: every pixel gives the same share away, so an evenly lit
  wall is unchanged. Its share, spread and ceiling are `data/lighting/bloom.ron`, read again when saved.
- **Cost**: 0.2 to 0.4 ms (4070), 0.3 to 0.6 ms (RX 580); about 10 and 6 MB.
- **Settings > Image > Glow around bright lights** (Off, a strength slider): measured `Gpu(["gpu.bloom"])`.

### 6.3 HDR display output

**Built 2026-12-23**: [hdr-display.md](hdr-display.md). The plan was a float swapchain in scRGB, the scene shown
toward the display's own brightest instead of toward 1.0, and the interface at the person's own white (Fry 2017, "High
Dynamic Range Color Grading and Display in Frostbite", GDC), and that is what was built. Two things came out simpler
than planned: wgpu 30 itself says whether the display is in HDR, its brightest and its white
(`Surface::display_hdr_info`), so there is no Windows code of ours; and the ordinary picture is still made beside it,
so screenshots and recordings did not have to change. It has not been seen on an HDR display yet.

## 7. Decals

Built 2026-12-23 another way than planned below ([surface-marks.md](surface-marks.md)): the shapes are worked
out instead of read from an atlas, and found through a hashed grid of the world instead of the light tiles.

- **The 2030 technique**: **clustered decals** evaluated in the forward pass before lighting, binned in
  the same grid as the lights, from one atlas (Persson 2013, "Practical Clustered Shading",
  SIGGRAPH course; Sousa and Geffroy 2016, Doom's decals), so a decal changes the colour, normal and
  roughness the lights then see (a wet patch is darker and shinier; a scuff breaks the highlight).
  Deferred screen-space decals (Persson 2011, "Volume Decals", GPU Pro 2) cannot change what the forward
  lighting already used, so they are not the fit here.
- **How it fits**: decal boxes join the light tile lists (`light_tiles.rs`), indexed in the same tile
  buffer (no new storage binding; a decal buffer can take the seventh); the atlas is one BC7 array
  texture (colour, and normal with roughness), the **first of the two spare bindings**. Decal kinds are
  data (`data/decals/*.ron`: spills, mud, scorch marks from the fire props, footprints, wear on
  thresholds, posters and signs people place), never code. Infinite-of-x: a tile keeps its nearest
  decals up to a cap, the rest are skipped and counted on the Settings line.
- **Cost**: 0.1 to 0.4 ms (4070) with a few decals a pixel; the atlas 4096 square with mips, colour
  and normal layers, about 42 MB (Full), 2048 and about 11 MB (Simplified, near decals only); the
  binning shares the light tiles' processor time (tens of microseconds for hundreds).
- **Settings > Light and sky > Surface marks** (Off, Simplified, Full): "Stains, wear, footprints and
  signs drawn onto surfaces." Computed atlas memory; `Shares(["gpu.scene"])`, `Cpu(["cpu.light_tiles"])`.
- **Hardware**: none past core.

## 8. Surface relief: parallax and displacement

**Built 2026-12-23** but for displacement: [surface-relief.md](surface-relief.md) says how, on what and how deep.

- **The 2030 technique**: virtualized geometry with real displacement for relief you can see the
  silhouette of (Karis, Stubbe and Wihlidal 2021, "Nanite: A Deep Dive", SIGGRAPH Advances; Unreal 5.3's
  displaced Nanite), and parallax occlusion mapping with self-shadowing for the sub-centimetre relief
  every engine still shades rather than models (Tatarchuk 2006, "Dynamic Parallax Occlusion Mapping
  with Approximate Soft Shadows", I3D).
- **How it fits**: WebGPU, and so wgpu, has no tessellation or geometry shaders, so displacement is
  done when meshes are built (a compute pass subdividing and displacing near ground and large relief,
  the way the terrain is already a displaced mesh) and parallax mapping in the fragment for the fine
  scale. The height data is the shared rung: the ground textures already derive one
  (`derive_height`); textured home materials carry one when they get textures. Parallax runs only
  within a distance (about 15 m) and only on materials with a height.
- **Cost**: parallax 0.2 to 0.8 ms (4070) depending on how much ground fills the view, 8 to 32 steps;
  Simplified 4 to 8 steps, 0.1 to 0.3 ms (RX 580); no extra memory beyond the heights.
- **Settings > Light and sky > Surface relief** (Off, Simplified, Full): "Gravel, cobbles, bark and
  brick look raised and cast tiny shadows instead of looking painted on." `Shares(["gpu.celestial",
  "gpu.scene"])` (the world surface pass and the scene pass).
- **Hardware**: none past core.

## 9. Depth of field and motion blur

Built 2026-12-23: [camera-blur.md](camera-blur.md) says how it works now. Below is the plan it was built from; the
timers are `gpu.depth_of_field` and `gpu.motion_blur`.

- **The technique**: both from Jimenez 2014 (the Call of Duty post-processing talk): a scatter-as-gather
  bokeh depth of field at half resolution, and per-object motion blur reconstructed from the motion
  vectors (McGuire et al. 2012, "A Reconstruction Filter for Plausible Motion Blur", I3D; Guertin,
  McGuire and Nowrouzezahrai 2014, "A Fast and Stable Feature-Aware Motion Blur Filter", HPG).
- **Realism note**: the eye refocuses wherever you look and does not smear a turning view the way a
  camera's shutter does, so in play both are a camera's look, not the eye's. Depth of field belongs to
  photo mode, cinematic views and in-world cameras; motion blur to fast objects (fan blades,
  propellers, wheels, a thrown thing) more than to the camera turning (question 4).
- **How it fits**: motion blur needs nothing past section 2's motion vectors; depth of field needs
  the linear image (after the one tonemap) and a focus distance (the thing under the crosshair, or
  photo mode's).
- **Cost**: depth of field 0.5 to 1 ms (4070), 1 to 2 ms (RX 580), about 15 MB; motion blur 0.3 to
  0.6 ms and 0.5 to 1 ms, about 5 MB.
- **Settings > Image > Depth of field** (Off, Photo mode and cutscenes only, Always) and **Motion blur**
  (Off, Moving things only, Everything, with a strength slider): measured `Gpu(["gpu.dof"])`,
  `Gpu(["gpu.motion_blur"])`. Motion blur's hint names that it can cause motion sickness and is off by
  default.
- **Hardware**: none past core.

## 10. Smaller gaps found on the way

- **Ambient occlusion for the scene layer** (built 2026-12-23, [near-shade.md](near-shade.md)): it needed no pass
  before the shading, for each surface writes down how much of its light came from everywhere. Still to come:
  the same answer for the mirrored light (specular occlusion).
- **Volumetric fog for room lights and smoke** (built 2026-12-23, [lit-air.md](lit-air.md)): froxel-based scattering (Wronski 2014, "Volumetric Fog",
  SIGGRAPH Advances; Hillaire 2015, "Physically Based and Unified Volumetric Rendering in Frostbite"),
  so lamps in dusty air and the fire props' smoke catch light; it needs temporal history, so after
  section 3. The fire props design (fire-props-and-combustion.md) sets the smoke's own budget.
- **Glass behind glass** (built 2026-12-23, [see-through-order.md](see-through-order.md)): every see-through thing
  is drawn farthest first, pane by pane, where the plan was an order-free blend (McGuire and Bavoil 2013, JCGT 2(2)),
  which averages colours and so loses a clear pane's one bright glint.
- **Colour grading** (built 2026-12-23, [picture-looks.md](picture-looks.md)): sums on the light just before the one
  tone curve rather than a look-up table, so a look is four numbers in a text file and the HDR output will show the same.

## 11. Budgets together (estimates)

| Gap | RTX 4070 at 2560 x 1440, Full | RX 580 at 1920 x 1080, Simplified | Video memory (Full / Simplified) |
|---|---|---|---|
| Motion vectors, jitter | 0.1 to 0.4 ms | 0.2 to 0.6 ms | 15 / 8 MB |
| Anti-aliasing | TAA 0.3 to 0.5 ms | SMAA 0.3 to 0.5 ms | 59 / 17 MB |
| Upscaling (Quality) | saves up to 3 to 5 ms where pixel-bound | saves a similar share | history at display size (counted above) |
| Reflections | 1.3 to 2.5 ms | 0.3 to 0.5 ms | 180 / 30 MB |
| Skin and cloth | 0.2 to 0.5 ms | under 0.1 ms | 30 / 0 MB |
| Exposure | 0.05 ms | 0.1 ms | under 1 MB |
| Bloom | 0.2 to 0.4 ms | 0.3 to 0.6 ms | 10 / 6 MB |
| HDR display | 0.05 ms | 0.05 ms | 30 to 45 / about 20 MB (only on an HDR display) |
| Decals | 0.1 to 0.4 ms | under 0.2 ms | 42 / 11 MB |
| Surface relief | 0.2 to 0.8 ms | 0.1 to 0.3 ms | none extra |
| Depth of field, motion blur (when on) | 0.8 to 1.6 ms | 1.5 to 3 ms | 20 MB |
| **Everything on, without depth of field and motion blur** | **about 2.5 to 6 ms** | **about 1.5 to 3 ms** | **about 400 / 100 MB** |

Read against today's frame: everything Full costs about what upscaling at Quality gives back where the
scene pass is pixel-bound, so the order (upscaling with the first rung) keeps the operator's 120
frames a second in reach while the picture gains. The video memory is about 3% of the 4070's 12 GB;
Simplified's 100 MB fits a 4 GB RX 580.

## 12. The build order, in rungs

Each rung boots and enters the world (`just verify-runtime`), measures its passes through the rig's
same-boot A/B, adds its Settings row with its cost line, and ships its red-twin showcase key.

1. **Temporal anti-aliasing** (sections 2 and 3). First, because upscaling, the hair's single pass,
   stable foliage, the reflection denoiser, volumetric fog and the ray-traced shadow plan's denoiser
   all depend on it.
   1a. Motion vectors from every opaque pass (bodies of all three tiers, wind, ocean, the floating
       origin), jitter, the resolve with sharpening, the responsive mask, the sky sentinel, particles
       and overlays after the resolve, geometric specular anti-aliasing, the deterministic capture
       mode, the reuse switch, the Dev page view; the Anti-aliasing and Sharpening controls.
   1b. Card hair to hashed alpha under Temporal (fixes the player's fringe on a planet); far foliage
       to hashed alpha and dithered crossfades.
   1c. Edges only (SMAA 1x) as the Simplified mode.

### Rung 1a as built (2026-11-13)

`src/renderer/taa.rs`, `assets/shaders/taa.wgsl`; engine rules in [docs/ai/renderer.md](../ai/renderer.md)
(Temporal anti-aliasing). What it contains, against section 2 and 3's plan:

- **Motion from every opaque pass.** Every scene pass carries the motion target beside its colour,
  and every megashader PSO takes its two targets from `taa::scene_targets` (a lint over the pipeline
  builders, `pipeline::taa_motion_tests`, fails on one without). The camera writes it through each
  pass's own previous view-projection; the FLOATING ORIGIN is folded into that matrix: the celestial
  pass's from the locked body's placement (`taa::frame_delta`; on a planet render space is centred on the
  eye and turned with the planet, so without it every pixel streaked), the scene pass's from the home's
  offset (the scene list is the home moved by the station offset; taking the planet's delta for it gave
  a parked room 4 pixels of false motion, caught in the Dev page's motion view); wind-moved vegetation evaluates the wind at the
  previous clock as well (`wind_displace`, moved out of `vs_main`); the ocean its displacement at the
  previous clock (the depth-writing water PSO); an object that moved its previous model matrix
  (`MotionBook`: kept for each thing drawn, by its mesh and where it stood, which includes every near body's region
  meshes, so a person's walk is in it). BODIES, all drawn tiers: a PREVIOUS PALETTE (`skin_upload_prev`)
  holds each person's rows from the last frame, found by their key, their placement carried into this
  frame's render space; the near tier's compute pass skins every vertex by it as well into a last-frame
  copy that its region meshes bind at vertex slot 2 (`mesh::prev_position_layout`; every other mesh
  binds its own buffer there), and the middle tier's `vs_skinned` skins by it directly. The FAR tier
  (baked animation, the plan's "previous frame index") does not exist in the engine yet; it writes
  motion through the same palette when it lands.
- **Deviation: the motion target is Rgba16Float, not Rg16Float.** z carries the responsive mask and w
  the sky sentinel, so neither needs an attachment of its own (8 bytes a pixel, 30 MB at 2560 x 1440).
- **Jitter**: Halton 2,3, eight phases, added in clip space after an unjittered `view_proj`, so every
  shader that reads `view_proj` for anything else is untouched. Not jittered: the shadow passes, the
  cloud octahedral pass, the off-screen views (camera screens, the hi-res capture), and everything
  drawn after the resolve.
- **The resolve and the sharpen** (section 3.2): a compute resolve after the transparent pass
  (closest-depth motion over the 3 x 3, a five-tap Catmull-Rom history fetch, variance clipping in
  YCoCg at gamma 1.25, a blend floor of 1/16 that rises with motion and under the responsive mask) and
  a contrast-adaptive sharpen as a fragment pass back into the scene target, so the target needs no
  storage usage. The overlay, the lines and the particles draw after it, unjittered. Karis's luminance
  weighting is in the shader behind one flag, off while the target holds display values (increment 5
  of hdr-scene-target.md turns it on).
- **The sky sentinel and the responsive mask** (section 2, 3.2): cleared motion (w = 0) reprojects
  through the celestial camera's turn alone; blended surfaces (glass, the water's surface, the
  atmosphere, the cloud shell) write their coverage into z with a Max blend.
- **The reuse switch**: with it off the history and the motion book are discarded every frame and the
  picture aliases as Off does. **The deterministic capture**: a rig window capture resets the history
  and waits `SETTLE_FRAMES` (16) resolved frames.
- **Geometric specular anti-aliasing** (Kaplanyan et al. 2016, Tokuyoshi and Kaplanyan 2019): where the surface normal turns fast inside a pixel the GGX lobe is widened by the normal's screen-space change (alpha squared plus min(2 x 0.25 x |dn|^2, 0.18)), taken in `frag_prologue` before any non-uniform branch and used by `evaluate_light`. It rides Temporal in 1a (`camera.taa.z`), so Off draws exactly the pre-1a picture; it uses the geometric normal, so normal-map sparkle is not yet filtered (a later refinement filters the mapped normal).
- **Dev page > Image**: the motion target, the history's weight and the responsive mask in place of the
  picture (showcase `taa_view`).
- **Settings > Graphics > Image**: Anti-aliasing (Off, Temporal; Temporal by default) and Sharpening
  (0.35 by default), with the cost rows of section 3.6 (`gpu.taa`, `vram.taa_history`, the motion's
  share of `gpu.scene` and `gpu.celestial`), the history's memory at the window's size against the
  card's own, and the vendor-upscaler sentence of section 3.6. No card is refused (section 3.7).

**Measured** (same boot, 2026-11-13, through `probe-hot-ab.js` with showcase-only arms alternating Off and Temporal three times each at one park per vantage (medians of three), the RTX 4070 at 2560 x 1387 (the rig window), GPU timestamps; CPU stages were wall-clock under other agents' compiles and are not quoted):

| Vantage | `gpu.taa` (Temporal) | `gpu.scene` Off / Temporal | `gpu.celestial` Off / Temporal | GPU passes summed, Off / Temporal |
|---|---|---|---|---|
| shadow-hall-chair-night (the ground hall) | 0.275 ms (0.274, 0.275, 0.276) | 13.47 / 13.46 | 0.09 / 0.09 | 19.53 / 19.79 |
| anim-crowd-near (fifty people) | 0.279 ms (0.278, 0.279, 0.282) | 8.74 / 8.79 | 0.06 / 0.06 | 15.35 / 15.66 |
| horizon-line-3km (a planet horizon) | 0.248 ms (0.249, 0.248, 0.246) | 0.46 / 0.46 | 8.85 / 8.97 | 29.51 / 29.88 |
| anim-look-face-female (hair close up) | 0.275 ms (0.282, 0.275, 0.275) | 9.41 / 9.40 | 0.06 / 0.06 | 15.52 / 15.77 |

The resolve and the sharpen together cost 0.25 to 0.28 ms at 2560 x 1387, under section 3.4's estimate of 0.3 to 0.5 ms, and the history holds 54.2 MiB (two Rgba16Float frames). The scene and world surface passes are the same in both arms within the run-to-run spread, as they must be: the motion target is written in both (the PSOs carry it whatever the mode), so this A/B prices the resolve, not the motion; the world surface pass's 0.12 ms at the horizon is the geometric specular anti-aliasing's derivatives (on only under Temporal) or noise. What the motion target costs against a build without it was NOT measured in one boot (two builds, two boots); section 2's estimate (about 0.1 ms, 30 MB here) stands until a rung measures it. Captures: Off against Temporal at all four vantages, the motion view and the history weight view (the session's scratchpad, named in the rung's report).

**What 1a leaves for 1b and 1c.** 1b: the card hair stays two passes (the opaque core and the blended
fringe, which writes only the responsive mask, so the fringe is held less in the history but still
trails a little and still cannot appear on the player's body on a planet); far foliage keeps its hard
alpha cut and the level-of-detail crossfade its Bayer dither. Both become hashed alpha under Temporal
in 1b. 1c: "Edges only" (SMAA 1x) is not in the modes list yet (`taa::MODES` is Off and Temporal), so
there is no Simplified mode for anti-aliasing until 1c. Also left: the motion target is written at Off
too (the PSOs have it whatever the mode; its cost at Off is the row above), the far tier's motion (no
far tier yet), and the camera screens stay without anti-aliasing by design (section 3.2).

### Rung 1b as built (2026-11-13)

`src/renderer/hashed_alpha.rs` (the CPU twin, its tests, the fringe skip); in the shaders
`00-bindings-vertex.wgsl` (`taa_hashed`, `taa_hash_threshold`), `80-fragment-shared.wgsl` (the
crossfade) and `90-fragment-main.wgsl` (the hair, the far cards); engine rules in
[docs/ai/renderer.md](../ai/renderer.md) (Hashed alpha). Against section 3.3:

- **The threshold.** Wyman and McGuire's hashed alpha test, with a screen-space hash in place of
  their object-space one: Jimenez's interleaved gradient noise (2014), spread evenly over every 3 x 3
  neighbourhood (the resolve's clip box, so a half-covered patch keeps its history), moved by
  (phase x 5 mod 8) / 8 with the jitter phase, so over the eight phases a still pixel takes one value
  in each eighth of [0, 1) and repeats every eight frames. `camera.taa_hash` (x the phase, y on) is a
  new row at the camera uniform's tail, stamped beside `taa`.
- **Card hair in one pass.** At or over the cut (0.8) a card fragment is solid as before; under it,
  kept where its alpha beats the threshold (never under 0.03, the fringe pass's own floor), so the
  expected coverage is exactly what the two passes blended. The fringe pass is left out of the main
  view (`Renderer::hashed_skips`, read from the same frozen flag the camera stamps, so the two never
  disagree). The fringe now writes depth and motion, needs no sorting, and **the player's own fringe
  shows on a planet** (vantage `taa-hair-planet-third` and its red twin `-two-pass`, scored by
  `scripts/hair-fringe-metrics.mjs`).
- **The far tree cards** (type 12): the sprite's alpha times the far band's coverage is tested
  against the threshold instead of a hard cut at 0.5, the band being the stage's last tenth before
  "Tree silhouette distance" (`CARD_FAR_BAND`), so the stage dissolves out instead of ending at a ring.
- **The level-of-detail crossfade** (terrain patches, the near trees fading in): the threshold in
  place of the 4 x 4 Bayer table; the rising and the falling level share it, so they cover each pixel
  exactly once and the resolve turns the dissolve into a blend.
- **Where it stays off**: anti-aliasing Off; the showcase `taa_hashed` "0" (the red twin: Temporal
  with rung 1a's picture); the reuse switch off (no history to average the pattern); the off-screen
  views (the camera screens and the hi-res capture draw the fringe pass as before); and the shadow
  passes: the Bayer table and the hard cuts stay in the `else` branches, which `fs_shadow` mirrors and
  `shadow_cutout_tests` reads.

**Measured** (same boot, 2026-11-13, `probe-hot-ab.js` with showcase-only arms alternating Temporal
hashed, Temporal two-pass (`taa_hashed` 0) and Off three times at one park per vantage, medians of
three, the RTX 4070 at 2560 x 1387, GPU timestamps; other agents compiled throughout, so CPU stages
are not quoted):

| Vantage | `gpu.scene` hashed / two-pass | `gpu.transparent` hashed / two-pass | `gpu.celestial` hashed / two-pass |
|---|---|---|---|
| anim-look-face-female (hair close up) | 9.409 / 9.399 | 0.670 / 0.751 | 0.063 / 0.063 |
| anim-crowd-near (fifty people) | 8.801 / 8.845 | 0.701 / 0.751 | 0.063 / 0.063 |
| taa-hair-planet-third (the player's hair on a planet) | 0.637 / 0.635 | 0.009 / 0.009 | 5.283 / 5.268 |
| fuji-forest-ground | 0.469 / 0.469 | (none) | 12.536 / 12.588 |
| fuji-forest-hillside | 0.467 / 0.467 | (none) | 7.497 / 7.513 |
| horizon-line-3km | 0.471 / 0.471 | (none) | 9.219 / 9.270 |

In the ship's rooms the hair now costs less: the fringe pass's 0.05 to 0.08 ms leaves the
transparent pass and the opaque pass absorbs the fringe within its spread. On a planet the player's
fringe, drawn now, adds about 0.015 ms to the world surface pass at a 35-degree close-up of the head.
The terrain and the forest read the same within the spread (the crossfade's threshold costs no more
than the Bayer table). One earlier run at a 20-degree lens over bare sand read about 0.1 ms more
in the world surface pass under hashed in all three repeats (5.13 against 5.01 ms) with no hair or
tree in the frame; the 35-degree run of the same park did not repeat it, so it is recorded here as
unexplained, not as a cost.

**Judged.** Stills: at the face close-up the hashed hair reads the same density and softness as the
two passes, and the lashes a little stronger (the blended pass drew them faintly). On the planet the
bob gains its soft outline: the head's covered area against the two-pass twin was +208, +362 and
+211 px of about 13,400 in the three repeats, where the control (Off against two-pass, the same hair
passes) read -216, +585 and -234. Motion: consecutive captures of the idling faces differed by mean
5.2 and 2.9 codes under hashed, 6.1 and 3.0 under two-pass and 22.7 and 5.7 at Off, so hashed alpha
adds no shimmer of its own; the crowd's walkers show no stipple on their hair.

**What 1b leaves.** The far tree cards could not be judged on screen: no sprite card drew at the
forest vantages in any arm, Off included, at the rig's settings (the near models stood to about
93 m and the slope beyond was bare), so that branch is proven by the twin and the shader validation
only. (Judged 2026-11-14 once BUG-301 put the stage back: no release had ever drawn it, because the
cards need depth-15 patches and only the tile tier reached them. At `fuji-forest-far` the cards thin
out over the last tenth under Temporal and run to a hard edge at Off, and the dissolve is still:
consecutive captures there differ by a mean of 0.07 codes under Temporal against 0.08 at Off. The
stage costs 7 to 10 ms of `gpu.celestial` at the forest vantages, so the forest rows of the table
above are frames without any card. The GPU card cull, `renderer/tree_card_cull.rs`, took 1.4 to 2.0 ms
of it back the same day; what is left is shading the cards that show, docs/ai/renderer.md.) The hair's sun and room-light shadows still cast the core alone (the shadow passes have no
history; section 3.3's "casts with its true coverage" needs a pattern that PCF, not a history,
averages). Stacked hair cards share one threshold per pixel, so two overlapping half-transparent
layers cover like one; Wyman and McGuire's object-space hash would decorrelate them, at the price of
white rather than evenly spread noise. The near trees' leaves (types 19 and 21) keep their hard cuts,
and the card-to-model hand-off at the hide radius stays a hard per-pixel line (a true crossfade there
needs the models to fade out over the same distance band). And 1c, "Edges only".
2. **Upscaling**: render scale as data, TAAU in the same resolve, the texture bias; then port one
   FSR 3.1 pass and compare it with our TAAU on the hair, foliage and crowd vantages against a 4x
   supersampled capture, and port the rest only if it wins.
3. **Reflections** (section 4).
   3, first: the room's own shell. **Built 2026-12-22** with rung 0: the light each spot of a room's six
       faces sends back, kept by the room probe pass (room-gi.md, "What a shiny thing sees"), read by a
       model with its own metal and gloss. A step of 3b's design (a room is a box, exact for its
       walls), and what a room without a capture will fall back to in place of one flat colour.
   3a. The thin G-buffer, the sky cube and the specular composite, with energy compensation: every
       outdoor metal and wet surface gains its sky. **Built 2026-12-22**, below.
   3b. Room captures, box-projected, budgeted. **Built 2026-12-22**, below; glass and water do not read
       them yet.
   3c. Screen-space reflections with the depth pyramid and the denoiser (Full).
   3d. Ray-traced reflections where ray queries exist. wgpu 30 has DirectX 12 ray queries behind
       its experimental opt-in (section 1), so this waits on deciding to opt in, not on wgpu.
4. **Skin and cloth** (section 5).
   4a. Sheen and clearcoat lobes as material data (and anisotropy for satin and brushed metal).
   4b. Pre-integrated skin and thin-part transmission through the shadow atlas.
   4c. Screen-space skin scattering (Full).
   4d. Eyes, teeth and tongue converted, with the eye shading and the occlusion shell.
5. **Light and image** (section 6), after hdr-scene-target.md's increments 5 and 6.
   5a. Photometric units and the physical camera with eye adaptation; the one re-tune.
   5b. Bloom rebuilt. **Built 2026-12-23.**
   5c. HDR display output.
6. **Decals** (section 7): clustered decals and their data; then the systems that place them.
7. **Surface relief** (section 8): parallax on the near ground, then on textured home materials, then
   displacement at mesh build.
8. **Depth of field and motion blur** (section 9), with photo mode.
9. **The smaller gaps** (section 10), the ambient occlusion first, alongside the local shadow plan's
   rung 1b.

### Rung 3a as built (2026-12-22)

Every opaque surface in the main view now has both halves of its light: as chalk in its own shader, less
what its gloss sends off, and what it mirrors in one full-screen pass. The code is `renderer/reflect.rs`
(the pass and its rules), `renderer/sky_cube.rs` with `sky_cube.wgsl`, `96-reflect.wgsl`, and
`surf_ambient` in `86-shiny.wgsl`.

- **The thin G-buffer is one target, not two:** `Rg32Uint`, 8 bytes a pixel, packed by hand (normal 24
  bits, roughness 8, the mirror's colour 24, openness 6, the place 2). wgpu counts four 8-bit channels as
  8 bytes toward the 32 a pass may write, so two targets of the plan's formats would have come to 28 with
  the colour and the motion; this comes to 24, and to 28 with the near shade's share (rung 9). The haze goes in
  the motion target's w: how much of the light gets to the eye, a share added to the mark the eye's meter
  reads there (`surf_seen`, 00-bindings-vertex.wgsl).
- **Where the light comes from:** the room's own six faces (the shell); the ring's far side and ground; or
  the sky cube, 128 texels a side with six mips, 1 MB, made every frame a planet's sky is in view, so
  there is nothing to go stale. It reads the sky's picture as `08-sky-light.wgsl` does: the Sun's sky, by night the
  Moon's with it, the clouds over the camera, a flash of lightning; and it is kept at the frame's exposure, for a
  moonless sky is less than a half float can hold.
- **A rough surface skips the pass.** From roughness 0.76 up the lobe is as wide as a light probe's own,
  so the light already on the surface says what it would mirror; its pixel is thrown away at once.
- **On a ring's deck the ground is mirrored by its own colour** where the ray comes down on it, from the
  same squares as the light in the shade (`ring_ground`, ship-generator.md 3f), so a post beside paving is
  paler in its lower half than one on a lawn. 3f's own shine on a coat (`ring_gloss`) is that same light:
  it is left out where this pass follows, or it would count twice.
- **In real units** since rung 5: a mirror shows the sky as bright as it is drawn beside it and as bright as it
  lights the ground, which until then were two numbers (15 against 3.6). Everything here is light, and the
  exposure is multiplied in once, as the pass writes it.
- **After the near shade** (rung 9), which dims only the light a surface had until then, and before the sea near
  the eye, whose copy of the picture has the reflections in it.
- **Skin, a clear coat and an eye** leave the pass their upper layer (2026-12-25, `finish_mirror` in
  `88-surface-finishes.wgsl`): an eye's wet has the room and its window in it, and a face in the shade the light of
  what stands before it, more of it toward its edges. Until then skin's shine was the light on it over again, the same
  from every side, which is why a face in the shade was flat. Cloth keeps the shine of its fibres.
- **Left as it was:** see-through surfaces (they write no surface target), mirrors and camera screens (no
  pass follows them), and everything with the setting off. In those a model with its own metal and gloss
  still reflects its room, in its own shader.
- **Settings > Graphics > Light and sky > Surface reflections**: levels from
  `data/gui/reflection_levels.json`, this rung alone at Low; showcase `reflections` with a level's id, or
  "auto".

- **Not yet right:** what stands between a surface outdoors and the sky. In a hut built on a planet, which has
  no room of its own in the ship's sense, a metal locker mirrors a sky its walls hide: 10 steps of 255
  brighter in a dark hut at noon. 3c's screen rays see the walls that are in the picture.

**Measured 2026-12-23** (RTX 4070, 2560 x 1387, off against on at eighteen spots in two boots, the graphics
card's own clock): the pass takes 0.23 to 0.69 ms in the home, the pod, the shops and on the ring's streets,
most where the ground is mirrored by its own colour, and 0.03 to 0.06 ms on a planet's ground, where nearly
everything is rough. The sky cube takes 0.02 ms. The scene
pass writes one more target and samples nothing for it: its time moved by less than it does between two runs
of the same setting. The target is 28 MB at this size and is kept with the setting off. The processor's share is under 1 ms; the PC was compiling through the whole run, so that
number is a ceiling and not a reading.

### Rung 3b as built (2026-12-22)

A glossy thing indoors mirrors its room with the furniture in it. The code is
`renderer/room_capture.rs` with `room_capture.wgsl`, `room_picture` in `96-reflect.wgsl`, and
`renderer/side_view.rs`, which the mirrors share (the scene drawn once more into buffers of its own).

- **The picture** is taken from the middle of the room, 1.5 m over the floor of a tall one, the six ways
  round, filtered into a mip for each roughness, and read through the room's own box, so its walls, floor
  and ceiling land where they are and the furniture close to where it is. What is near a surface is
  mirrored sharper than what is far.
- **No versions, a turn instead.** The plan kept each picture until something in its room changed, which
  needs every change in a room to say so. Built instead: the pictures are drawn again in turn, a face at a
  time, every other turn the room you stand in; a face one frame in four, and every frame while a lamp
  changes. Nothing can stay stale, and nothing has to be told.
- **A picture leaves out** people and animals (3c shows them from the screen), the lamps' own bodies (a
  glossy thing already shows each lamp's light and would show it twice), see-through things and the sky:
  where nothing was drawn, out of a window or through a glass roof, the pass looks at the ship's far side
  or the sky.
- **One exposure a picture:** its six faces are drawn over six frames or more, while the eye may be getting used
  to the light, so all six take the exposure of the first and the reader divides it out again.
- **Which rooms:** the nearest 16 within 25 m, closed or glass-roofed, no longer than 30 m. A street or a
  field is no box to what stands in it, and keeps the shell and the ring.
- **Levels** (`data/gui/reflection_levels.json`): Off; Low, 3a alone; Medium, 8 rooms at 128 pixels a
  side; High, 16 at 256, about 70 MB.

**Measured 2026-12-23**, in the same run: 0.09 to 0.18 ms of the graphics card's time spread over the frames at
High and 0.05 to 0.24 at Medium; 73 MB of video memory at High, 10 MB at Medium, none at Low. The mirror in the
wet room draws its own view (3 ms) either way. Seen in the pictures: the washer's chrome ring carries the
room's corner, door and edges, its dark door glass a faint room, and the fridge's lower doors the oak table in
front of them; with the setting off all of them are smooth colour.

## 13. Questions only the operator can answer

1. **Vendor upscalers.** DLSS, XeSS and FSR 4 are binaries that may not be modified (DLSS only on
   NVIDIA cards), so the open-source rule keeps them out of the core. Would you accept any of them as
   an optional, separately downloaded plugin for people who own that hardware? Recommendation: no
   before v1.0: our own temporal upscaling (and FSR 3.1's open source, if it measures better) works on
   every card, a plugin is a second path to maintain, and the Settings page says plainly why they are
   not offered.
2. **Temporal anti-aliasing as the default.** It steadies hair, grass and leaves but softens the picture
   slightly, and some players dislike that. Recommendation: Temporal on by default with a moderate
   sharpening, Edges only and Off one click away, each saying what it changes.
3. **The render scale default on your card.** Native keeps the most detail; Quality would likely bring
   the busy rooms back toward 120 frames a second. Recommendation: Native by default everywhere (the
   max-graphics default the other controls use), with the line showing the frame time so picking
   Quality and reading the line shows what it saves.
4. **Depth of field and motion blur in play.** Neither is how eyes see. Recommendation: both off in
   play by default; depth of field on in photo mode, cutscenes and in-world cameras; motion blur
   offered for moving things only, opt-in.
5. **HDR on your television.** Do you run Windows with HDR on for the TV you use as a monitor? It
   decides how soon HDR output is worth building and how it gets tested. Recommendation: build it as
   "Automatic" (on when Windows reports HDR on, the peak and the interface brightness read from Windows
   and adjustable), after the one tonemap and the photometric units.
6. **The photometric re-tune.** Real units change every lamp's number and, once, how every room and the
   sky look (brighter or dimmer where today's multipliers were guessed), and the lamps' brightness then
   follows their real watts. Recommendation: accept the one-time change, in one rung right after the
   one tonemap, with before-and-after captures of the canonical vantages for you to judge.

## His answers (operator, 2026-11-12)

- **Scope:** "Let's make sure we properly fully develop everything and include everything." Every gap in this plan is to be built, in the order above.
- **DLSS, XeSS or FSR 4 as an optional download:** "I agree with you." (No before v1.0.)
- **Temporal anti-aliasing on by default:** "Yes."
- **Render scale:** "I run my TV at 2560x1440 because it gets 120fps. 4k gets 60fps. I prefer the higher framerate. I prefer native resolution with no upscaling." So the default is native resolution with no upscaling; upscaling is built as a choice for cards that need it, its cost line showing what it saves.
- **Depth of field and motion blur:** "Agreed. Both off by default."
- **HDR display output:** "I don't but, I could. My brother's OLED on his laptop does HDR." Build it as Automatic (on when Windows reports HDR), testable on an HDR laptop; it stays in the plan, after the single tonemap.
- **The one-time re-tune when lights move to real units:** "Yes." With before-and-after captures of the standard viewpoints.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/native/renderer_architecture.md`.

- `native/renderer_architecture.md` (at 1e9c3e1c5): the 2026-03 renderer proposal (Rust engine, no Bevy).
