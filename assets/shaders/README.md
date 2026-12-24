# Shaders

**Checked against the code 2026-12-11.** This folder ships beside the program in every release.
The design (material types, shader classes, pipelines, bind groups, hot reload, the Windows shader
compilers) is [docs/design/materials-and-pipelines.md](../../docs/design/materials-and-pipelines.md);
the passes that use these shaders, in frame order, are
[docs/design/render-frame.md](../../docs/design/render-frame.md); how to add a material is
[docs/dev/adding-shaders.md](../../docs/dev/adding-shaders.md).

All shaders are WGSL. Of the 76 `.wgsl` files here, 40 are loaded and 36 are loaded by nothing.

## The megashader: `pbr/`

Fourteen numbered parts, joined in name order into one module (`src/renderer/shader_loader.rs`
`PBR_PARTS`). It draws almost everything lit in the 3D world: walls and props, terrain, trees and
grass, water, the atmosphere and cloud shells, the Sun, people. A surface's look is picked by its
material type (0 to 27), not by a separate shader file. Saving a part while the game runs
hot-reloads it; at start the copy compiled into the program is used.

**Every shader that draws the world writes light, not screen colours.** It ends with
`light_out(color)`, and the present pass shows the finished frame through the one tone curve. Both are
in `pbr/07-tone-curve.wgsl`, which is also compiled in front of `present`, `cloud_composite`,
`godrays`, `particle_sprites`, `effect_surface`, `effect_strip`, `plant_impostor`, `taa` and the three star
shaders. A colour picked by how it should look on screen goes through `tone_curve_inverse` first, or, for an
effect that both covers and glows, through `light_shown`.

## Other live shaders, and what loads them

All compiled into the program (an edit needs a rebuild), except the three star shaders, which
`src/renderer/stars.rs` reads from this folder at start.

| Shader | Loaded by (`src/renderer/`) |
|---|---|
| `skinning_vs.wgsl`, `skinning.wgsl` | `skinning.rs`, `shadow_pool.rs` |
| `taa.wgsl` | `taa.rs` |
| `present.wgsl` | `scene_target.rs` |
| `sun_vis.wgsl` | `sun_glare.rs` |
| `godrays.wgsl` | `godrays.rs` |
| `near_shade.wgsl` | `near_shade.rs` |
| `screen_light.wgsl` | `screen_light.rs` |
| `view_distance.wgsl` | `view_distance.rs` |
| `bloom.wgsl` | `bloom.rs` (built, never applied: bloom is dormant) |
| `cloud_resolve.wgsl`, `cloud_composite.wgsl` | `cloud_resolve.rs`, `cloud_composite.rs` |
| `sky_view_lut.wgsl` | `sky_view.rs` |
| `film_blur.wgsl` | `film_blur.rs` |
| `shadow_atlas_instanced.wgsl`, `shadow_atlas_cutout.wgsl`, `shadow_atlas_sway.wgsl`, `shadow_cull.wgsl` | `shadow_gpu.rs`, `local_shadows.rs` |
| `shadow_transmit.wgsl` | `shadow_transmit.rs` |
| `tree_card_cull.wgsl` | `tree_card_cull.rs` |
| `room_probes_update.wgsl` | `room_probes_gpu.rs` |
| `particle_pool.wgsl`, `particle_sprites.wgsl` | `particle_pool.rs` |
| `effect_surface.wgsl`, `effect_strip.wgsl` | `effect_shapes.rs` |
| `effect_bend.wgsl` | `effect_bend.rs` |
| `effect_look.wgsl`, `effect_outline.wgsl` | `effect_looks.rs` |
| `stars.wgsl`, `star_halo.wgsl`, `galaxy_glow.wgsl` | `stars.rs` |

## Unused files (loaded by nothing)

`astro_turf`, `basic`, `carpet_tile`, `constellation_lines`, `drywall`, `earth`, `ghost_preview`,
`granite_tile`, `hexagon_marble`, `jupiter`, `mars`, `mercury`, `moon`, `neptune`, `orbit_ring`,
`particle`, `pbr`, `planet_clouds`, `planet_surface`, `plank_wood`, `pluto`, `polished_concrete`,
`procedural_material`, `rubber_flooring`, `saturn`, `star`, `steel`, `stone_sapphire`, `uranus`,
`venus`, and `procedural/` (`aperiodic`, `brick`, `concrete`, `fabric`, `metal`, `wood`).

Editing one of these changes nothing in the game. The planets, procedural floors and stars they once
drew are material types in the megashader and `stars.wgsl` today.
