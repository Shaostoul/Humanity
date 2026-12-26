# Plant impostors: a garden's trees seen from far off

Status: **rung 1 built 2026-12-21** (the gardens' lone plants, 72 to 600 m): the renderer side in
`src/renderer/plant_impostors.rs` with `assets/shaders/plant_impostor.wgsl` and
`assets/shaders/plant_impostor_bake.wgsl`, the gardens' side in `src/engine/plot_gardens.rs`
(`levels_at`, `prepare_pictures`, `draw_impostors`: since 2026-12-25 the far homes' trees are written by several cores, renderer/rows.rs). Checked against the code 2026-12-21. The
homestead and decks lane owns it (the gardens' far end, [home-grid.md](home-grid.md) rung 9). The technique was chosen by the fidelity review of
2026-12-20 (the homestead lane's notes, summarised in section 1), and the orchestrator settled the
binding question the same day (section 3). Planet trees can use the same baker later
([procedural-trees.md](procedural-trees.md) section 7 plans "a baked octahedral impostor").

## 1. Why

The gardens are drawn as real plant meshes at two levels: near within 30 m and far (a quarter of
each bed's clumps, every tree) out to 72 m (`src/engine/plot_gardens.rs`; the reaches `humanity_ship::gardens::NEAR_M` and `FAR_M`). Past
72 m a garden is its ground only, soil and grass with nothing standing on it. The steel ship's
twelve plots (56 since 2026-12-23) stood in one line along its axis, 74 m apart, so from any home ten of the eleven
other gardens were bare: from the middle one the farthest was about 590 m away, where a 2.5 m tree is still 4 px tall
and the rows of trees over the fences are what the eye expects to see.

What a 2030 release draws there, the review found, is an **impostor**: a picture of the real plant,
taken from many directions ahead of time, drawn on one camera-facing quad and lit live. Epic's
Nanite foliage is the true 2030 method, but it needs virtualized geometry this renderer lacks; engines
without it ship impostors, and our trees past a few hundred metres need them as well. Ruled out by
the same review: one impostor a whole garden (a plot is ten times wider than it is tall), the
planet tree cards (crossed cards read as a "+" seen from above, and the ring's floor tilts up into
view), and a third, sparser mesh level (shimmer, and 1,500 vertices a plant at 17,055 plots).

## 2. What it is

- **The capture: hemi-octahedral.** The upper half of the sphere of view directions is folded onto
  a square (the octahedral map of the upper hemisphere) and cut into 8 x 8 frames, each the plant
  seen from one direction, orthographic, 64 px a side: one 512 px square a plant. Each frame holds
  the plant's colour with its coverage, its surface normal in the plant's own frame, and its depth
  from the frame's centre plane, so the quad is lit live like the mesh and writes the plant's own
  depth (a tree in front of a fence hides it, and the fence hides the trunk behind it).
- **What gets one:** every lone plant a dealt garden plan stands in the ground (fig, orange, lemon,
  banana and apple in the steel ship's homes' gardens, raspberries too in its parks'), one picture
  for each look the plans use (`plot_gardens::picture_look`): a stage model's picture is the model
  the plant's growth quartile draws (`plant_pass::stage_model_name`), so the growths one model
  covers share it, and a recipe plant's is its crop at its own growth, which it grows with. Each is
  built exactly as the gardens build the plant: the plant pass's own
  `build_group` given one plant at the origin, so its stage model where it has one (pictured as
  it is, unturned, with its material's texture or its base colour) and its recipe where it has
  none, from one fixed seed, moved back to the origin from the spot its one-metre plot gave it.
  One of the planet's own trees (`planet_tree`, the blossoming cherry, 2026-12-25) is pictured from the tree itself: its
  leaves and wood in packed colours and its twigs' pictures, dark as the crown is deep (`PartColour::Twig`).
  The beds' crops are not in this rung (section 5).
- **The draw:** one quad a lone plant past the far level, out to `humanity_ship::gardens::PICTURE_M`, 600 m,
  standing where its far mesh stands and, for a stage model, turned and as tall as its far mesh
  (`plot_gardens::far_placement`, from the seed of the plant's slot in its garden's far job, the
  plant pass's own `slot_seed`, `spot_seed` and `model_turn`; `a_tree_s_picture_stands_as_its_far_mesh`
  holds the two together), so a far row of one tree is not a row of clones and a tree dissolves
  into a picture of itself, not of a twin turned another way. The quad's
  vertex stage picks the three frames nearest the view direction and blends them (no pop as the view
  turns), and moves the quad to face the eye about the plant's own up (the ring's floor turns
  plot to plot). The plants' pictures are layers of two texture arrays, colour and normal-depth, so
  every impostor is ONE instanced draw.
- **The hand-offs:** at 72 m the far mesh dissolves out over its last 12% while the impostor
  dissolves in, pixel by pixel through the same Bayer threshold the mesh levels use
  (`plot_gardens::levels_at`, `RenderObject::fade`); over the last 12% before 600 m the impostor
  dissolves out. A stage model's picture is that model, turned and placed as its far mesh; a
  recipe-built plant's picture comes from one seed and its far mesh from the plant's own, so in the
  8.6 m hand-off band it turns into a plant of the same kind and size, never into nothing.
- **The lighting:** the same terms the vegetation class gets in the scene pass, copied into the
  impostor's own shader with a test that keeps each copy equal to the megashader's (the repo's
  pattern for shared shader code, as `billboard_bake.rs`'s copy of the packed-colour decode): the
  key light from the ring's axis (`key_light_dir`), and the ambient floor. Both
  write light. The light from all round comes through its green as through a near leaf, and its picture is darker
  deep in the plant (2026-12-25, lighting.md 2.4e); the key light through its leaves and the room lights are left out. **No shadow yet** (rung 1b): the meshes' sun shadow lives in the megashader's group 3, and
  the far sun map is not bound to this pipeline, so a far tree casts none and takes none. Under
  the ring's light, which falls from the axis, a tree's shadow is a patch under its crown, a few
  pixels at 72 m; rung 1b binds the far sun map in group 1 if the vantages show the patch missed.
- **The bake:** one picture at a time, its 64 views drawn into two scratch targets and read back
  without waiting; on the frame the readback lands its mips are made view by view on the CPU, so a
  coarse level never mixes two views and keeps level 0's coverage (`billboard_bake::build_mip_chain`,
  5 levels, 512 px down to 32), and written into the picture's layer.

## 3. Its own pipeline, and the megashader's last slot

The megashader binds **15 of its 16 sampled textures**: group 0 holds 4 (the room GI pair, the
shadow atlas, the film), group 3 holds 11. The ship generator's rung 3b takes the sixteenth
(checked against the code 2026-12-22: it did not; it dropped two tables nothing read and added one,
so 14 are bound). The
orchestrator decided on 2026-12-20 that **the impostors get their own pipeline and bind group**, not
a megashader class: an impostor needs a vertex stage of its own anyway (choosing and blending the
frames, the depth offset), and it binds its own atlases on its one draw, where a megashader class
would bind them on every draw of every class and tie the two lanes' work together. A separate pass
is also how impostor systems ship. The next renderer step for the megashader's ceiling is texture
binding arrays: renderer work for later, not this lane's.

The impostor pipeline's layout is `[the camera's group 0, the impostor's group 1]`: the camera
uniform (view and last frame's view, the TAA jitter, the sun, the fill and the ring's axis) comes from
the group every scene pass already binds; group 1 holds the colour array, the normal-depth array and
their sampler (the far sun map joins them in rung 1b). It draws into the
scene targets like any opaque scene pipeline (`taa::scene_targets`, reverse-Z `Greater`, depth
written, the motion vector from last frame's view so TAA keeps it steady), in a pass of its own
straight after the scene pass, so its cost has its own line (`gpu.impostors`, `cpu.impostors`).

## 4. The budget (CLAUDE.md, the compute-budget rule)

| What | Rung 1 (the steel ship's 12 homes and 4 parks) | At the full ring (17,055 plots a ring) |
|---|---|---|
| Quads | up to 352 (every lone plant of the 16 plots' gardens) | the plots within 600 m, about 180, so about 6,500 |
| Draws a frame | 1 | 1 |
| GPU a frame | under 0.1 ms (each quad under 33 px tall); measured 0.012 to 0.029 ms (2026-12-22, RTX 4070, 2560 x 1440) | under 0.3 ms, measured as `gpu.impostors` before the ring grows |
| CPU a frame | under 0.5 ms; measured 0.22 to 0.42 ms, worst frame 1.6 ms, beside other programs' compiles (2026-12-22): the plots in reach, their fades, a 48 byte instance each, and a pass and submit of its own | under 0.5 ms, or a compute cull |
| Video memory | 2.8 MB a picture (two 512 px layers and their mips); at most 21 pictures (2026-12-25: the eleven trees and bushes with full crowns at their last stage, the coffee and the lemon at the one before it too; the banana, a recipe, at four growths; the palm and the cactus, stage models, the sunflower and the dandelion at one), about 59 MB; the test `the_far_gardens_want_few_pictures` holds it to 21 | the same: pictures are a model or a recipe at a growth, not a plot |
| The bake | about 1 ms of GPU a picture (64 views of one plant), one at a time after world entry, the readback never waited on; its mips a few ms of CPU on the frame it lands, inside `cpu.impostors` | the same |
| Network | none: cosmetic, drawn on each computer from the plans it already has | none |

Each plant's place in the pictures' list, its spot, turn and height are worked out once, when the
gardens, their plants or the recipes change (`plot_gardens::pictures_of`), and every frame with the
reuse switch off. Worked out every frame, as first written, they took the CPU line to 0.46 to
0.73 ms.

The bake is memory reused across frames, so it carries a version (the pictures' plant and growth
pairs, and the recipes' file) and obeys the Dev page's "turn off all reuse" switch: with it off the
pictures are baked again, one a frame, all the time (`humanity_core::reuse`).

**The simplified mode, and the setting.** Settings > Graphics > View distances has one row, "Far
gardens" (`far_gardens` in config.json), whose words say what it changes and what it costs: on, the
gardens' trees drawn as pictures out to 600 m (a picture's memory worked out beside it, the pass
measured as `gpu.impostors`); off, gardens past 72 m are their ground and beds only. The showcase
pin `impostors` ("0", "1", "auto") is its red twin for the rigs.

## 5. The rungs

1. **The gardens' lone plants, 72 to 600 m** (this page's sections 2 to 4), **built 2026-12-21**:
   the hemi-octahedral capture in the baker, `src/renderer/plant_impostors.rs` with its two
   shaders, the instances from the dealt gardens, the dissolve at both ends, the setting and its
   pin. 1b, the far sun map's shadow, follows if the vantages show it missed. Proof
   (2026-12-22): two vantages 14 m over p1 looking each way along the row, and one garden from 62,
   68 and 74 m, each with the pin at "auto" and at "0" in one boot: the trees stand in every garden
   down the row, the same trees in the same places before, during and after the dissolve, and bare
   ground with the pictures off; the frame costs from `game_frame_costs`. And
   `a_drawn_picture_is_the_plant`, which bakes and draws a plant with the real shaders and holds
   each pixel to a ray cast at it: the first build's every test passed and it drew no far plant at
   all, which only the game showed.
   **The copied homes' gardens hand over at 40 m** (built 2026-12-23, BUG-717): every home but the
   dozen drawn as themselves is a copy, the one across your street too, and its trees were these
   pictures at any distance, blocks from a few metres off. Within `COPY_PLANTS_M` its garden's far
   level stands there itself, beds' plants and all, laid on the home's own ground and turned over with
   it in the odd rows (the same vertices, an index buffer of their own); past it the pictures. Budget,
   stated before it was built: at most 0.5 ms of graphics time beside your own street, some six
   gardens. The probe's `planted` and `plant_triangles` say how many stand.
2. **The beds' tall crops**: corn and sunflower columns and the bean poles over the beds, one
   impostor a crop and growth, a quad a bed row. The low crops (lettuce, beet, strawberry) are under
   a pixel past 72 m and stay in the ground's colour.
3. **Past 600 m, and overhead**: the gardens' part of the ship generator's rungs 3b and 3c (its
   proxies from 350 m to 1.4 km and its top-down bake beyond, [ship-generator.md](ship-generator.md)
   rung 3): each plot's plants baked into its cover and height, with the shade under the canopies
   in a separate channel, since the light always falls from the axis. The ship generator's lane
   owns 3b and 3c; this lane hands it the plants.
4. **Planet trees**: the same baker for the planet's trees past the card range
   ([procedural-trees.md](procedural-trees.md) section 7), the procedural-trees owner's rung.

## 6. Open questions

- The frame size (64 px) and the 8 x 8 grid are the review's estimate: at the 72 m hand-off a
  2.5 m tree is 33 px tall, so a 64 px frame is twice what it needs; checked by eye at the vantages.
- No shipped game set in a turning habitat has published how it draws its far side; the ring's
  tilting floor is why the capture covers the whole upper half of the sphere and not a band round
  the horizon.
