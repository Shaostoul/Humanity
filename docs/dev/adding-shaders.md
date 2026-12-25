# Adding Shaders and Materials

**Checked against the code 2026-12-11:** `pbr_simple.wgsl` no longer exists; the megashader is 15
numbered parts under `assets/shaders/pbr/`, assembled in name order. Hot reload of those parts works
(the old "no live hot reload" line contradicted the doc's own hot-reload section). The megashader
builds 16 registered pipelines, not four, from six class entries. Material types run 0 to 30
(the next free number is 31; parts and types counted again 2026-12-23), the daylight fill light was retired in v0.1104, and group 3 now runs
to binding 15. The verify bar is `just verify-runtime`.

Almost everything lit in the 3D world goes through ONE shader program, the "megashader", assembled
from numbered WGSL parts. This doc is the how-to: where the parts are, how a material type finds
its code, how to add one, how to iterate live, the naga and FXC gotchas that have actually bitten,
and the verify bar. The design (why the shader is split into classes, every material type and
pipeline in depth) is [docs/design/materials-and-pipelines.md](../design/materials-and-pipelines.md);
the parts and their order are also in [docs/design/materials-and-pipelines.md](../design/materials-and-pipelines.md);
the rules every renderer change obeys are [docs/ai/renderer.md](../ai/renderer.md). WGSL is the
WebGPU shading language; naga is the shader translator wgpu uses; FXC and DXC are Microsoft's
older and newer HLSL compilers, which the DirectX 12 backend hands naga's output to.

## The megashader's parts

The list that matters, and its order, is `PBR_PARTS` in `src/renderer/shader_loader.rs:61`. The
parts are joined in that order into one source (`assembled_pbr_source`):

| Part | Holds |
|------|-------|
| `00-bindings-vertex.wgsl` | Every uniform and binding declaration (groups 0 to 3) and the vertex entry `vs_main` |
| `05-overrides.wgsl` | The `override` branch switches the pipelines set per class |
| `07-tone-curve.wgsl` | The one tone curve, its inverse, and `light_out`, what every scene shader writes through |
| `10-lighting-patterns.wgsl` | Lighting constants and helpers (the sun arrives through `CameraUniforms`) |
| `20-surface-detail.wgsl` | Close-range planet surface detail for type 12 (ocean waves, land texture) |
| `30-atmosphere.wgsl` | Analytic atmosphere scattering (type 14) |
| `40-clouds.wgsl`, `41-cloud-bodies.wgsl`, `45-cloud-temporal.wgsl` | The cloud march |
| `50-brdf.wgsl` | The lighting model (Cook-Torrance GGX), and the frosted film (type 27) |
| `80-fragment-shared.wgsl` | `frag_prologue` and `frag_tail`, shared by every class entry |
| `85-room-gi.wgsl` | The per-room light probes (also compiled by the probe update compute shader) |
| `86-shiny.wgsl` | What a model with its own metal and gloss (type 30) reflects |
| `90-fragment-main.wgsl` | The six class entries (`fs_surface` and the rest) and the shadow entry `fs_shadow` |
| `95-emission-pass.wgsl` | The fullscreen additive emission pass (aurora), a pass entry, not a material class |

The shipped exe compiles the copy built into it (`include_str!` of each part), so an edit reaches a
normal build only through `cargo build`. Hot reload (below) is how you iterate without one.

## Classes, types and pipelines

**Material uniforms.** Each material is `MaterialUniforms` (group 2): `base_color: vec4`,
`params: vec4` = (metallic, roughness, material_type, emissive_strength), and `params2: vec4`,
whose meaning depends on the type (zero means absent). Several types reuse a `params` slot for
something else (type 12 reads bits of `params.w`, for example): read the type's branch before
assuming a slot means what its name says.

**Six classes.** The material type space is cut into six shader classes (`ShaderClass`,
`src/renderer/pipeline.rs:2714`). Each class has its own fragment entry in `90-fragment-main.wgsl`
and its own pipelines, so a heavy branch (the cloud march) costs only the pipelines that can draw
it. `shader_class(material_type)` (`pipeline.rs:2866`) picks the class with the same half-open
bands the entries test (`>= 13.5 && < 14.5` is type 14), and
`shader_class_is_pinned_to_the_class_entries` keeps the two in step.

| Class (entry) | Material types |
|---------------|----------------|
| Surface (`fs_surface`) | 0 panel grid, 1 brushed metal, 2 concrete, 3 wood, 4 to 11 the other procedural surfaces, 17 the Sun, 18 gas giant bands, 19 textured mesh, 24 in-world screen, 25 character, 26 card hair, 27 frosted film, and any type no other class claims |
| Terrain (`fs_terrain`) | 12 planet surface and terrain patches |
| Shell (`fs_shell`) | 13 atmosphere shell (fallback), 14 scattering atmosphere |
| Cloud (`fs_cloud`) | 15 cloud deck |
| Water (`fs_water`) | 16 ocean shell |
| Vegetation (`fs_vegetation`) | 20 procedural plant, 21 cluster card, 22 baked bark, 23 grass strand |

Type 25 has no branch of its own: it takes the Surface entry's fall-through, the plain PBR look of
its base colour (`src/renderer/materials.rs:58-66`). Named constants for the newer types live in
`materials.rs` (`MATERIAL_TYPE_SCREEN`, `MATERIAL_TYPE_CHARACTER`, `MATERIAL_TYPE_HAIR`) and
`src/engine/fruiting_tent.rs` (`MATERIAL_TYPE_FILM`).

**Sixteen registered pipelines.** `PSO_REGISTRY` (`pipeline.rs:2938`) lists every pipeline built
from the megashader, by label, with its class, the entry it compiles and the switches compiled out
of it: nine class pipelines (Surface opaque, transparent and overlay; Terrain; Vegetation; Water
transparent and overlay; Shell; Cloud), the two sun-shadow pipelines, the two terrain-batch
pipelines, the skinned-surface pipeline and its two shadow twins. The test
`the_registry_covers_exactly_the_sixteen_megashader_psos` (`pipeline.rs:3653`) pins the count. The
six cloud fullscreen pipelines are exempt and absent, and the shadow atlas twins (`ATLAS_TWINS`)
answer with their base row. Building a megashader pipeline whose label is not registered panics at
boot (`pso_row`). Draw loops pick the pipeline by the object's class (`Pipeline::opaque_for`,
`transparent_for`, `overlay_for`).

## Adding a new material type

1. **Pick the next free number: 31** as of 2026-12-23. Grep the parts for `material_type >=` to see
   the bands; ranges are half-open floating bands (`>= 26.5 && < 27.5` is type 27).
2. **Decide its class.** A new surface look belongs in an existing class, usually Surface. A new
   heavyweight branch gets its own `override` switch in `05-overrides.wgsl`, lives in ONE class
   entry, and the switch is the first operand of its guard (`if (HAS_X && type_test)`); read the
   class-entry rule in renderer.md before adding one. If the type belongs outside Surface, extend
   `shader_class` and its band test in the same change.
3. **Add the branch** in that class's entry in `90-fragment-main.wgsl`: set `albedo`, `metallic`,
   `roughness`, `emissive_strength` (and the other values the entry hands to `frag_tail`) and fall
   through to the shared lighting, or `return` its light through `light_out` if the material is not a lit surface (never through the tone
   curve: the present pass applies that once, to the whole picture).
   If `shader_class` sends a type to an entry that lacks its branch, the material draws without it
   and no error is raised in a release build (renderer.md).
4. **Give it a named constant** beside the others in `src/renderer/materials.rs`, with a doc comment
   saying what it is, and update the type list in that file's comment.
5. **Create the material from Rust.** `renderer.add_material_full(base_color, metallic, roughness,
   material_type, emissive)` (`src/renderer/materials.rs:113`); `add_material_typed` when there is
   no emission, `add_textured_material` when it samples a texture, `add_material_like` when it
   needs `params2`. A real call: `src/engine/animation.rs:1082` makes a body's material with
   `MATERIAL_TYPE_CHARACTER`.
6. **Per-draw data beyond the three vec4s** is a bind-group change: think hard first (an unused
   `params2` lane, or packing into UV as type 12 does, is much cheaper).
7. **The two-place rule.** If the effect has a Rust-side mirror (the cloud regime tables have one
   in `src/renderer/clouds.rs`; the water heights have a CPU buoyancy twin), keep the constants
   numerically identical and locked by a test.

## Bind groups

The declarations are at the top of `00-bindings-vertex.wgsl`; the Rust layouts are in
`src/renderer/pipeline.rs` ("Camera", "Object", "Material" and "Albedo Texture" bind group
layouts, from line ~322).

- **Group 0**: the camera uniforms, the uncapped light list and its tile lists, the environment
  regions, the room light probes, the shadow atlas and its table, shadow transmission, and the
  film's behind-view (bindings 0 to 13).
- **Group 1**: the object (model and normal matrix, dynamic offset).
- **Group 2**: the material uniforms.
- **Group 3**: textures. The megashader declares 0 albedo texture, 1 albedo sampler, 2 and 3 the
  cloud shape and detail volumes, 4 their repeating sampler, 5 the weather map, 6 to 8 the sun
  shadow map, its comparison sampler and its uniforms, 9 and 10 the ground texture array and its
  sampler, 13 the sky-view table, 14 the tree-card atlas, 15 the FFT ocean tile. The layout also
  holds 11 and 12, two atmosphere tables the megashader does not declare.

Every pipeline sharing the shader binds SOMETHING at each slot; a draw that uses no texture gets a
1x1 fallback. **If you add a binding**, update the WGSL declaration, the layout in `pipeline.rs`,
and every `create_bind_group` site built from that layout (for the albedo layout that includes
one built lazily in `src/renderer/material_bind_groups.rs` when a textured material loads, beside
the ones in `src/renderer/mod.rs`), and give it a neutral fallback so a build without the asset still boots.
`tests/bind_group_entry_lint.rs` (in `just lints` and CI) checks every site against its layout; it
exists because the lazy third site was missed once and every world entry panicked for ten releases
(v0.1029 to v0.1038). Also mind the device's limits: renderer.md lists how many sampled textures
and storage buffers a stage has left.

## Hot reload: edit the megashader live

Saving any part under `assets/shaders/pbr/` while the game runs reassembles the parts, validates
them, and rebuilds the megashader's pipelines in place; the running world (position, saves,
streamed terrain) is untouched. The full mechanism is
[docs/design/hot-reload.md](../design/hot-reload.md), "The PBR shader".

- **When it is on.** At boot the renderer looks for `assets/shaders/` beside the exe, up to six
  folders above it, or in the working folder (`find_shaders_dir`, `shader_loader.rs:434`). A
  checkout's `target/release/HumanityOS.exe` finds the repo's copy, and so does a rig (its `assets/`
  is a junction to the checkout). An install without shader sources simply has no hot reload. Look
  for `[HotReload] armed: polling part mtimes under ...` in `game.log`.
- **How it detects a change.** Once a second at most, `Renderer::poll_shader_reload`
  (`src/renderer/mod.rs:2172`, called each frame from `src/engine/frame_dev_ipc.rs:20` once the
  world's renderer exists) compares the newest part's modification time with the last one seen. It
  is a time poll, not a watcher, because `notify` delivered no events through the rigs' NTFS
  junctions.
- **The boot still uses the built-in copy.** The baseline is the parts' time at boot, so edits made
  BEFORE you started the game do not show until you save a part again. `HUMANITY_SHADERS_FROM_DISK=1`
  boots from the disk parts instead (`boot_pbr_source`, `shader_loader.rs:198`); the rigs use it.
- **A broken save is refused.** The source goes through `validate_wgsl` (it parses, every required
  entry point exists, the branch switches are declared and used), and so does the terrain-batch
  variant; on failure the log says `[HotReload] megashader REJECTED (old pipelines kept)` and
  nothing changes. Fix the file and save again.
- **It blocks the frame** while the pipelines compile: seconds with DXC (`dxcompiler.dll` and
  `dxil.dll` beside the exe; `scripts/dxc-beside-exe.js` puts them there), much longer on the FXC
  fallback. Success logs `[HotReload] megashader reassembled + N PSOs rebuilt (...)`.
- **Only the PBR parts reload.** Every other shader is compiled into the exe with `include_str!`
  and changes only with a rebuild.

## naga / FXC gotchas (each has shipped a broken build; do not rediscover them)

- **Cannot pass `array<f32, N>` across function boundaries.** naga's HLSL backend generates code
  FXC rejects (X3017 "cannot convert from 'float[7]' to 'float'"), and it fails at PIPELINE
  CREATION at app boot, not at build time. Local arrays indexed inside one function are fine;
  accumulate with scalar locals in a single loop instead of returning arrays (see the comment above
  `cloud_regime` in `40-clouds.wgsl`, the v0.893 incident).
- **`textureSampleLevel`, not `textureSample`, inside non-uniform control flow.**
  Implicit-derivative sampling is only legal in uniform control flow; anything inside a raymarch
  loop, a per-type branch's loop, or after a `discard` path must sample with an explicit LOD.
  Single-mip textures (weather map, mesh textures) always use `textureSampleLevel(..., 0.0)`.
- **An insertion between an `@vertex`/`@fragment` attribute and its `fn` silently orphans the
  attribute** (adding a `const` there, for example). naga then validates a module with no entry
  points and every pipeline dies at first boot. `validate_wgsl` refuses a module missing any
  required entry (`required_entry_points`), and the tests
  `embedded_pbr_shader_parses_and_validates` and `validate_wgsl_rejects_broken_and_entryless_sources`
  pin it.
- **naga silently ignores an unknown `override` key**, so a renamed switch quietly turns a branch
  back on everywhere. Keep `permutation_tests` (`pipeline.rs`) and the switch check in
  `validate_wgsl` passing.
- **Uniform struct padding.** Keep vec4 packing: the codebase packs scalars into `.x/.y/.z/.w` of
  vec4s rather than adding loose f32 fields. Never reorder or remove fields of `CameraUniforms`:
  several old slots are reused as flags (`light0_cone_inner.x` carries the FFT-ocean flag), and a
  shifted byte offset breaks every reader.
- **Device limits are not validated by tests.** v0.782 to v0.784 shipped unbootable: a storage
  buffer passed naga and every test, but the device had been requested with downlevel limits.
  Limits now come from `wgpu::Limits::default()` with the adapter's real texture and buffer sizes
  (`src/renderer/gpu_choice.rs`, `Tier::limits`); a feature that needs more must check at runtime
  and say so on screen when the hardware cannot run it.

## The verify bar (non-negotiable)

`cargo check`, `cargo test` and naga validation do NOT catch pipeline-creation failures,
device-limit rejections, FXC backend errors or a lazily built bind group. For ANY renderer,
pipeline, bind-group or shader change:

1. `cargo build --features native --release`.
2. **`just verify-runtime`**: it boots the release exe in a portable rig, ENTERS THE WORLD by
   autopilot (the in-place exe refuses autopilot when a real identity exists) and fails on any
   `PANIC`. A boot that reaches the menu is not the bar: v0.1029 to v0.1038 booted clean and
   panicked on world entry. For a visual check at one spot, the probe rig:
   `node scripts/probe-sweep.js --only <vantage> --exe target/release/HumanityOS.exe`.
3. `node scripts/warnings-ratchet.js relay` (the relay build must never regress from a
   native-side change).

How the rigs share the machine, and when they wait: [docs/ai/game-boots.md](../ai/game-boots.md).
For hot-reload iteration, the screenshot protocol and the overlays are in
[performance-profiling.md](performance-profiling.md).

## Other shaders

Separate passes with their own WGSL live in `assets/shaders/`, each compiled into the exe by
`include_str!` from a file under `src/renderer/`: `bloom.wgsl`, `taa.wgsl`, `present.wgsl`,
`near_shade.wgsl`, `view_distance.wgsl`, `godrays.wgsl`, `stars.wgsl`, `star_halo.wgsl`, `sun_vis.wgsl`,
`particle_pool.wgsl`, `particle_sprites.wgsl`, the `effect_*.wgsl` files, `sky_view_lut.wgsl`, `cloud_composite.wgsl`, `cloud_resolve.wgsl`, the shadow
atlas and culling shaders, `skinning.wgsl`, `room_probes_update.wgsl` and others. The same verify
bar applies. **Many older files in `assets/shaders/` are named by no code** (2026-12-11: the
per-body shaders such as `earth.wgsl` and `jupiter.wgsl`, the construction-material family such as
`plank_wood.wgsl` and `granite_tile.wgsl`, `ghost_preview.wgsl`, `pbr.wgsl`, `basic.wgsl`):
editing one changes nothing. A shader is live only if a `.rs` file names it. `assets/shaders/README.md`
describes an older binding convention that the megashader does not follow; trust this doc and
`pipeline.rs`.

When in doubt whether to extend the megashader or add a pipeline: a new SURFACE look is a material
type; a new PASS (a post effect, a different vertex format) is a new pipeline in `src/renderer/`.
