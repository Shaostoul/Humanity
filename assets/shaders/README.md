# Shaders

**Checked against the code 2026-12-11.** This folder ships beside the program in every release.
The design (material types, shader classes, pipelines, bind groups, hot reload, the Windows shader
compilers) is [docs/design/materials-and-pipelines.md](../../docs/design/materials-and-pipelines.md);
the passes that use these shaders, in frame order, are
[docs/design/render-frame.md](../../docs/design/render-frame.md); how to add a material is
[docs/dev/adding-shaders.md](../../docs/dev/adding-shaders.md).

All shaders are WGSL. Of the 73 `.wgsl` files here, 37 are loaded and 36 are loaded by nothing.

## The megashader: `pbr/`

Thirteen numbered parts, joined in name order into one module (`src/renderer/shader_loader.rs`
`PBR_PARTS`). It draws almost everything lit in the 3D world: walls and props, terrain, trees and
grass, water, the atmosphere and cloud shells, the Sun, people. A surface's look is picked by its
material type (0 to 27), not by a separate shader file. Saving a part while the game runs
hot-reloads it; at start the copy compiled into the program is used.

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
| `ssao.wgsl` | `ssao.rs` |
| `bloom.wgsl` | `bloom.rs` (built, never applied: bloom is dormant) |
| `cloud_resolve.wgsl`, `cloud_composite.wgsl` | `cloud_resolve.rs`, `cloud_composite.rs` |
| `sky_view_lut.wgsl` | `sky_view.rs` |
| `film_blur.wgsl` | `film_blur.rs` |
| `shadow_atlas_instanced.wgsl`, `shadow_atlas_cutout.wgsl`, `shadow_atlas_sway.wgsl`, `shadow_cull.wgsl` | `shadow_gpu.rs`, `local_shadows.rs` |
| `shadow_transmit.wgsl` | `shadow_transmit.rs` |
| `tree_card_cull.wgsl` | `tree_card_cull.rs` |
| `room_probes_update.wgsl` | `room_probes_gpu.rs` |
| `particles.wgsl`, `particle_sim.wgsl` | `particles.rs`, `particles_gpu.rs` |
| `stars.wgsl`, `star_halo.wgsl`, `galaxy_glow.wgsl` | `stars.rs` |

## Unused files (loaded by nothing)

`astro_turf`, `basic`, `carpet_tile`, `constellation_lines`, `drywall`, `earth`, `ghost_preview`,
`granite_tile`, `hexagon_marble`, `jupiter`, `mars`, `mercury`, `moon`, `neptune`, `orbit_ring`,
`particle`, `pbr`, `planet_clouds`, `planet_surface`, `plank_wood`, `pluto`, `polished_concrete`,
`procedural_material`, `rubber_flooring`, `saturn`, `star`, `steel`, `stone_sapphire`, `uranus`,
`venus`, and `procedural/` (`aperiodic`, `brick`, `concrete`, `fabric`, `metal`, `wood`).

Editing one of these changes nothing in the game. The planets, procedural floors and stars they once
drew are material types in the megashader and `stars.wgsl` today.
