//! Render pipeline management — creates and caches wgpu render pipelines.

use super::camera::CameraUniforms;
use super::deferred_build::{Deferred, Polled};
use super::mesh::{instance_layout, prev_position_layout, vertex_layout};
use bytemuck::{Pod, Zeroable};

/// GPU-side object transform uniforms (matches shader ObjectUniforms).
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct ObjectUniforms {
    pub model: [[f32; 4]; 4],
    pub normal_matrix: [[f32; 4]; 4],
    /// Last frame's model matrix in this frame's render space, for the motion target
    /// (renderer/taa.rs `MotionBook`); the model itself for anything not known to have moved.
    pub prev_model: [[f32; 4]; 4],
}

/// GPU-side material uniforms (matches shader MaterialUniforms).
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct MaterialUniforms {
    pub base_color: [f32; 4],
    /// x = metallic, y = roughness, z = material_type, w = emissive strength.
    /// WARNING: w is REPURPOSED as a data channel by several material types
    /// (12: surface bitfield, 15: cloud shell ratio, 18: gas-giant palette
    /// index) - safe only because their shader branches never reach the
    /// generic emissive path. Never treat z/w as free space without checking
    /// the type dispatch in 90-fragment-main.wgsl. (The old comment here said
    /// "z/w unused", which is exactly how accidental-glow bugs get written.)
    pub params: [f32; 4],
    /// Second per-material data vector (clouds depth increment): the first
    /// 8 floats were fully subscribed, so per-planet physical data had no
    /// channel to the shader. Semantics are per-material-type; today only
    /// the cloud shell (type 15) uses it: x = slab BASE as a planet-radius
    /// multiple, y = slab TOP, z = planet radius in KM (converts the
    /// metre-expressed noise ladder into drawn-shell units), w = 1 when the
    /// dev coverage pin is active (cloud_weather then ignores the live
    /// MODIS placement so a verification vantage always has clouds).
    /// Zero (every other material) means "no data" - shader paths must
    /// treat 0 as absent, never as a value.
    pub params2: [f32; 4],
    /// How it takes light past its colour and gloss (renderer/surface_finishes.rs); zero = no finish.
    pub finish: super::surface_finishes::Packed,
    /// How raised it is, metres, and how fine up close (renderer/surface_relief.rs); zero = flat.
    pub relief: super::surface_relief::Rows,
}

/// PBR-lite render pipeline with three bind group layouts.
///
/// Since increment P3 of the frame-cost arc (docs/design/frame-cost-arc.md)
/// the megashader PSOs are one per (material CLASS, fixed-function STATE)
/// pair the draw loops actually use, and each is compiled from its class's
/// OWN fragment entry (`ShaderClass::fragment_entry`, the six `fs_*`
/// entries of `assets/shaders/pbr/90-fragment-main.wgsl`), so a wall
/// fragment never carries the terrain block and only the cloud shell's
/// fragments ever see the volumetric march. Never reach for these fields
/// directly from a draw loop: `opaque_for`, `transparent_for` and
/// `overlay_for` pick the PSO by the material's class (`shader_class`), so
/// a material can never be drawn by a pipeline whose fragment entry does
/// not contain its code.
pub struct Pipeline {
    /// SURFACE class (the procedural surfaces 0..11, the Sun 17 (its
    /// limb-darkened photosphere and Baumbach corona, renderer/sun_disc.rs),
    /// gas giant bands 18, textured meshes 19, screens 24), OPAQUE
    /// state: REPLACE blend, back-face cull, depth write. Walls, floors,
    /// props, machines, photoscanned trees, planet bodies that are not
    /// terrain.
    pub surface_render_pipeline: wgpu::RenderPipeline,
    /// Surface class, TRANSPARENT state (v0.456): alpha blend over the
    /// scene, double-sided, depth-TESTED but not written, so you see
    /// THROUGH it. Glass and windows, holograms, particles, the sun's
    /// blended core and its halo.
    pub surface_transparent_pipeline: wgpu::RenderPipeline,
    /// Surface class, OVERLAY state (v0.560): alpha blend, double-sided,
    /// depth WRITE into a depth the pass cleared first, so build-mode gizmos
    /// (corner orbs, the avatar, rings) sort among themselves yet draw ON
    /// TOP of the world, visible through walls and floors.
    pub surface_overlay_pipeline: wgpu::RenderPipeline,
    /// TERRAIN class (type 12), opaque state, CLASSIC per-object source:
    /// the uniform-sphere planet bodies and any other type-12 mesh drawn
    /// through the per-object path. The chunked terrain patches ride
    /// `patch_render_pipeline` (the same entry, batch object source).
    pub terrain_render_pipeline: wgpu::RenderPipeline,
    /// VEGETATION class (20 procedural plant, 21 cluster card, 22 baked
    /// bark), opaque state: the near-tree parts and garden plants.
    pub vegetation_render_pipeline: wgpu::RenderPipeline,
    /// GRASS class (23), opaque state: the planet's instanced sward and the ship's lawns
    /// (engine/lawns.rs). Nothing it compiles drops a pixel, so the card leaves out the blades
    /// behind others before they are lit.
    pub grass_render_pipeline: wgpu::RenderPipeline,
    /// The same blades with no colour, a hair farther off (`GRASS_BIAS`): drawn over all the
    /// lawns' patches before the first is lit (renderer/copies.rs), so that each pixel is lit once.
    pub grass_depth_pipeline: wgpu::RenderPipeline,
    /// Any solid thing for its depth alone, a hair farther off (`GRASS_BIAS`), before anything is lit (renderer/scene_share.rs).
    pub solid_depth_pipeline: wgpu::RenderPipeline,
    /// A SURFACE that leaves no dot out (`SOLID`, `is_solid`), so that the card leaves out its hidden dots before they are lit; and a
    /// plant or a baked bark that does not.
    pub solid_render_pipeline: wgpu::RenderPipeline,
    /// The grounds streets lie on (`PAVED`, `Material::paved`).
    pub paved_render_pipeline: wgpu::RenderPipeline,
    pub solid_plants_pipeline: wgpu::RenderPipeline,
    /// PEOPLE class (25 and 26: skin, eyes, clothes, hair), opaque state. The one entry that keeps the finishes
    /// (88-surface-finishes.wgsl): walls do not carry them.
    pub people_render_pipeline: wgpu::RenderPipeline,
    /// The same, blended: the soft fringe of card hair where no smoothing over time draws it.
    pub people_transparent_pipeline: wgpu::RenderPipeline,
    /// Hair's strips and cards with no colour, a hair farther off (`HAIR_BIAS`): drawn before people
    /// (`Renderer::draw_opaque_objects`), so that hair many strips deep is lit once a pixel.
    pub hair_depth_pipeline: wgpu::RenderPipeline,
    /// WATER class (16, the ocean shell), transparent state, compiled with
    /// the ocean branch kept (`HAS_OCEAN_BRANCH`): the sea from orbit and
    /// whenever `water_depth_write` is off.
    pub water_transparent_pipeline: wgpu::RenderPipeline,
    /// Water class, overlay state (alpha blend, no cull, depth WRITE): the
    /// sea while `water_depth_write` holds (v0.1060), so a near crest
    /// occludes the wave behind it. Selected through `overlay_for`.
    pub water_overlay_pipeline: wgpu::RenderPipeline,
    /// SHELL class (13 the Fresnel atmosphere fallback, 14 the scattering
    /// atmosphere), transparent state, compiled with the atmosphere branch
    /// kept (`HAS_ATMOSPHERE_BRANCH`). There is no shell overlay PSO:
    /// nothing routes an atmosphere through an overlay list, and a PSO
    /// nothing draws with would cost a compile at every boot and reload.
    pub shell_transparent_pipeline: wgpu::RenderPipeline,
    /// The two PSOs that bake the volumetric cloud march, the slowest two
    /// compiles of the set by far, built OFF the startup path since
    /// 2026-10-18 (see `CloudPsos` and renderer::deferred_build): `None`
    /// until a background thread finishes them, after which
    /// `transparent_for(Cloud)` and `cloud_screen_pipeline()` answer. Never
    /// read this directly from a draw loop; those two accessors are the API,
    /// and a draw that gets `None` skips the clouds for that frame.
    clouds: Deferred<CloudBuild>,
    /// True when this process compiles shaders with FXC and was not asked to
    /// try the cloud pair anyway (`fxc_clouds_requested`): the pair is never
    /// built, at boot or on a hot reload, and the frame draws no clouds.
    clouds_off: bool,
    /// THE SHADOW ATLAS VARIANT (shadows rung 1b, 2026-11-12, docs/design/local-light-shadows.md
    /// section 9): whether the PSOs that can read the shadow atlas (`ATLAS_TWINS`: the surface,
    /// vegetation and terrain colour PSOs) were compiled with `HAS_SHADOW_ATLAS` on. Rung 1 measured
    /// that the lookups cost the scene pass 0.2 to 1.0 ms with shadows OFF, because a shader's
    /// register count is set by its fullest path, taken or not; so while Room light shadows is Off
    /// (or low impact holds it off) these PSOs are the twins with the lookups compiled OUT. Either
    /// variant draws a correct picture at any level (with the atlas compiled in and the level Off the
    /// table says nothing is shadowed; with it out, nothing is looked up), so the switch is a
    /// background build that lands when it is ready, never a hitch.
    atlas_compiled: bool,
    /// What the frame last asked for (`want_shadow_atlas`): a hot reload or a scene-format switch
    /// builds this variant.
    atlas_wanted: bool,
    /// The other variant compiling in the background: which one it is, where it arrives and when it
    /// began. Dropping it cancels it (its result then has nowhere to go).
    atlas_build: Option<(bool, std::sync::mpsc::Receiver<AtlasTwins>, std::time::Instant)>,
    /// The two megashader modules the current PSOs were compiled from (boot or the last hot
    /// reload), and the scene format: the variant build compiles exactly the same shader. Held, not
    /// cached: replaced by every reload, and nothing is kept between runs.
    modules: (wgpu::ShaderModule, wgpu::ShaderModule),
    scene_format: wgpu::TextureFormat,
    /// Depth-only sun-shadow variant (v0.899): vs_main with no fragment,
    /// standard-z ortho depth into the 4096^2 shadow map. OPAQUE casters
    /// only - see `shadow_pipeline_alpha` and `shadow_for`.
    pub shadow_pipeline: wgpu::RenderPipeline,
    /// Alpha-cutout sun-shadow variant (v0.1106): identical state to
    /// `shadow_pipeline` plus the `fs_shadow` fragment stage, which mirrors
    /// the class entries' four cutout discards so a mostly-transparent
    /// caster stops casting a solid board. Kept SEPARATE rather than folded
    /// into `shadow_pipeline` because a fragment stage forfeits the
    /// depth-only double-rate rasterisation, and terrain meshes, ships,
    /// furniture and water are opaque and would pay it for nothing.
    /// `fs_shadow` is ONE union twin across every class (it carries no
    /// heavyweight storage, and the shadow pass has no class routing).
    pub shadow_pipeline_alpha: wgpu::RenderPipeline,
    /// Terrain-batch opaque variant (draw-batching increments 1+2):
    /// compiled from the BATCH shader module (per-instance attribute
    /// object source), group 1 is `patch_bind_group_layout`. Same
    /// blend/cull/depth as the opaque pipeline -- only where per-draw
    /// data comes from differs.
    pub patch_render_pipeline: wgpu::RenderPipeline,
    /// Shadow variant of the terrain-batch path (near-field patch casters
    /// render into the sun map without per-draw rebinds). ALWAYS carries the
    /// `fs_shadow` fragment stage (v0.1106): a patch's ground triangles and
    /// its tree cards share one index range, so this path cannot be split
    /// the way the classic one is.
    pub patch_shadow_pipeline: wgpu::RenderPipeline,
    /// The sun-shadow cache BAKE pass (performance plan increment 1,
    /// v0.1286): fullscreen triangle over the R16F slice atlas, fragment
    /// `fs_cloud_light_bake` fills one planet-fixed lattice point's sun
    /// optical depth. SAME pipeline layout as the march (the atlas rides
    /// the group-3 albedo slot when the march reads it), so no bind-group
    /// layout changes anywhere. Replaced the dead octa pipeline, whose
    /// `fs_cloud_octa` entry this fragment replaces in the shader.
    pub cloud_light_bake_pipeline: wgpu::RenderPipeline,
    /// The clouds' shade on what is under them (`fs_cloud_shade`, renderer/cloud_shade.rs).
    pub cloud_shade_pipeline: wgpu::RenderPipeline,
    // (The near-field screen cloud pass, "Cloud Screen Temporal", lives in
    // `clouds` with the cloud shell's PSO: `cloud_screen_pipeline()`.)
    /// The cloud PROFILE bake (perf increment 4, the far rung): fullscreen
    /// triangle into the RGBA8 profile atlas (mip 0), scissored by Rust to
    /// the scroll / fill / refresh / global rows of the frame
    /// (`fs_cloud_profile_bake`). Same layout as the march.
    pub cloud_profile_bake_pipeline: wgpu::RenderPipeline,
    /// The profile atlas's global-region mip chain (`fs_cloud_profile_mip`,
    /// one RGBA8 target = mip m, source = mip m - 1 at binding 14).
    pub cloud_profile_mip_pipeline: wgpu::RenderPipeline,
    /// The calibration table, stage 1 (`fs_cloud_profile_calib`: per
    /// archetype / seed / height row, the canonical cloud's cross-section
    /// point test into the mip-2 staging area).
    pub cloud_profile_calib_pipeline: wgpu::RenderPipeline,
    /// The calibration table, stage 2 (`fs_cloud_profile_calib_reduce`:
    /// the eight-seed mean into the mip-1 table).
    pub cloud_profile_calib_reduce_pipeline: wgpu::RenderPipeline,
    /// The fullscreen ADDITIVE emission pass (`fs_emission_pass`, 2026-09-27):
    /// light that lives above the cloud deck (the aurora), drawn after the
    /// cloud composite so the deck cannot paint over it. Colour blend One/One,
    /// alpha untouched, no depth attachment (the scene depth is READ, at group
    /// 1, to clip each ray). Its own layout: camera group 0 + the emission
    /// group (`emission_bind_group_layout`). See renderer::emission_pass.
    pub emission_pass_pipeline: wgpu::RenderPipeline,
    /// Group 1 of the emission pass ONLY: binding 1 the pass uniform, binding
    /// 2 the scene depth. The class PSOs' group 1 is the object uniform at
    /// binding 0; the two never meet because no class entry reads these.
    pub emission_bind_group_layout: wgpu::BindGroupLayout,
    /// The fullscreen ADDITIVE reflections pass (`fs_reflect`, 2026-12-22): what glossy surfaces
    /// mirror, read from the surface target the opaque passes left. Built as the emission pass is,
    /// with its own group 1 (`reflect_bind_group_layout`). See renderer::reflect.
    pub reflect_pipeline: wgpu::RenderPipeline,
    pub reflect_bind_group_layout: wgpu::BindGroupLayout,
    pub camera_bind_group_layout: wgpu::BindGroupLayout,
    pub object_bind_group_layout: wgpu::BindGroupLayout,
    /// Group-1 layout for the terrain-batch pipelines: one shared batch
    /// uniform (planet rotation). Per-patch data rides the instance-rate
    /// vertex attribute. No dynamic offsets -- the whole point.
    pub patch_bind_group_layout: wgpu::BindGroupLayout,
    pub material_bind_group_layout: wgpu::BindGroupLayout,
    /// Group 3 (v0.811): albedo texture + sampler for per-pixel planet
    /// imagery. Added to the SHARED layout (not a dedicated pipeline
    /// variant) because every scene pass reuses these three pipelines --
    /// a variant would have to be duplicated across opaque, transparent
    /// AND overlay flavors and threaded through all six draw loops anyway.
    /// The cost of sharing is one extra bind per draw, paid with a 1x1
    /// white fallback texture for everything that isn't a textured planet
    /// (the type-12 params.w flag keeps the shader from ever sampling it
    /// elsewhere). 4 bind groups is exactly wgpu's baseline max_bind_groups,
    /// so no device-limit risk (the v0.782 lesson).
    pub texture_bind_group_layout: wgpu::BindGroupLayout,
}

/// What one megashader hot-reload rebuilt, as COUNTED by
/// [`Pipeline::recreate_pipelines`] from its own slot tables. The reload log
/// line prints these so it can never again say "6 PSOs" while installing
/// thirteen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebuiltPipelines {
    /// PSOs whose fragment entry is a class entry or `fs_shadow` (or none,
    /// the depth-only shadow PSO): the fifteen registered in
    /// `PSO_REGISTRY`, one row per (class, state) the draw loops use.
    pub megashader: usize,
    /// The cloud fullscreen PSOs (`fs_cloud_*` entries), exempt from the
    /// registry because they never enter a class entry or frag_tail.
    pub cloud: usize,
    /// The emission pass PSO (`fs_emission_pass`), registry-exempt for the
    /// same reason.
    pub emission: usize,
    /// The reflections pass PSO (`fs_reflect`), exempt likewise.
    pub reflect: usize,
}

impl RebuiltPipelines {
    /// Every PSO the reload installed.
    pub fn total(self) -> usize {
        self.megashader + self.cloud + self.emission + self.reflect
    }
}

/// The two PSOs that bake the volumetric cloud march, which are the two
/// slowest compiles of the whole set (2026-10-18 boot rig, i7-8700K + RTX
/// 4070, DX12 with DXC: Cloud Transparent 8.99 s and Cloud Screen Temporal
/// 8.23 s, against 0.9 to 3.1 s for each of the other eighteen). They are the
/// only programs whose fragment entry reaches the march, and the boot sat
/// waiting about 6 s for them alone. Nothing on the way to a playable frame
/// needs a cloud, so `Pipeline::new` builds them on a background thread
/// started beside the others, and the frame draws no clouds until
/// `Pipeline::poll_clouds` installs them. A shader hot reload still builds
/// them inline, with the rest (see `recreate_pipelines` for why).
pub struct CloudPsos {
    /// CLOUD class (15), transparent state, compiled with the cloud branch
    /// kept (`HAS_CLOUD_BRANCH`): the ONE class pipeline whose fragment entry
    /// reaches the volumetric march, so the only one whose fragments pay for
    /// the march's per-invocation tables (the P1 finding). Registry row
    /// "PBR-lite Cloud Transparent Pipeline". Drawn through
    /// `Pipeline::transparent_for(ShaderClass::Cloud)`.
    transparent: wgpu::RenderPipeline,
    /// Near-field screen cloud pass (12d): fullscreen triangle at quarter
    /// res, per-pixel march + first-hit distance for the resolve pass's
    /// reprojection ("Cloud Screen Temporal Pipeline", registry-exempt).
    /// Drawn through `Pipeline::cloud_screen_pipeline()`.
    screen: wgpu::RenderPipeline,
}

/// The pair as one build delivered it, with that build's own timings so the
/// install can say what the compile cost.
struct CloudBuild {
    psos: CloudPsos,
    /// (label, wall seconds) for each of the two PSOs.
    timings: [(&'static str, f32); 2],
    /// Wall seconds for the whole build (the two compile side by side).
    wall_s: f32,
}

/// What `Pipeline::poll_clouds` reports on the frame it installs the pair:
/// the boot timer records these as BACKGROUND spans, which are never added to
/// the time to playable.
#[derive(Debug, Clone, Copy)]
pub struct CloudsReady {
    /// From the build's start to the frame that installed it.
    pub waited: std::time::Duration,
    /// The background build's own wall time (the two compiles side by side).
    pub compile: std::time::Duration,
}

impl Pipeline {
    /// Create the PBR-lite pipeline set from the classic shader module plus
    /// the terrain-batch variant module (same source, batch OBJECT-SOURCE).
    ///
    /// `background_clouds`: true on native, where the two cloud PSOs
    /// (`CloudPsos`) compile on a background thread and this returns as soon
    /// as the other twenty are built; call `poll_clouds` once a frame to
    /// install them. False where there are no threads (wasm): everything is
    /// built here and the clouds are installed on return.
    ///
    /// `fxc`: this process compiles DX12 shaders with FXC (no DXC dlls beside
    /// the exe). Then the cloud pair is not built at all, unless
    /// `HUMANITY_FXC_CLOUDS=1` asks for it (see `fxc_clouds_requested`).
    pub fn new(
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        batch_shader: &wgpu::ShaderModule,
        background_clouds: bool,
        fxc: bool,
    ) -> Self {
        let clouds_off = fxc && !fxc_clouds_requested();
        if clouds_off {
            log::warn!(
                "[Pipelines] clouds are OFF for this run: shaders compile with FXC here (no \
                 dxcompiler.dll beside the exe), and FXC cannot compile the cloud march (it \
                 overflowed a 64 MiB thread stack after about 8 minutes, 2026-10-18). Put \
                 dxcompiler.dll beside the exe for clouds; HUMANITY_FXC_CLOUDS=1 tries FXC anyway."
            );
        }
        // Group 0: Camera uniforms + the UNCAPPED light list (v0.782). Lights
        // moved from fixed [8] uniform arrays to a read-only STORAGE buffer so
        // the count is data-driven -- no arbitrary light limit; the practical
        // ceiling is GPU fill cost, found empirically (F2 overlay shows the
        // live count). The old light0..7 uniform fields stay in CameraUniforms
        // (unused) so no byte offset anywhere shifts.
        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Camera Bind Group Layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: wgpu::BufferSize::new(
                                std::mem::size_of::<CameraUniforms>() as u64,
                            ),
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            // One GpuLight = 4 x vec4<f32> = 64 bytes.
                            min_binding_size: wgpu::BufferSize::new(64),
                        },
                        count: None,
                    },
                    // Light-tile lists (clustering L1b, v0.952): per-screen-tile
                    // counts + light indices from renderer/light_tiles.rs. The
                    // fragment loop reads only its tile's list when tiling is
                    // on (shadow_u.params2.z > 0 carries the tile pixel width).
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            min_binding_size: wgpu::BufferSize::new(4),
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            min_binding_size: wgpu::BufferSize::new(4),
                        },
                        count: None,
                    },
                    // Binding 4: environment regions (v0.1329, the operator ask
                    // "modularize/layer the params thing so we do not max it out").
                    // Positioned, sized environmental effects -- storms, fog banks,
                    // fires -- as an uncapped storage buffer of 48-byte records,
                    // exactly the shape v0.782 gave scene lights at binding 1. The
                    // alternative was another scalar squeezed into a leftover vector
                    // lane, which buys one feature and makes the next one harder.
                    // See renderer/env_regions.rs + docs/design/environment-fields.md.
                    wgpu::BindGroupLayoutEntry {
                        binding: 4,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            // ONE EnvRegion, not 4 bytes: bindings 2 and 3 above are
                            // u32 arrays, but this is an array of 48-byte structs and
                            // the smallest valid binding is one element. A 4 here is
                            // rejected against the shader type at pipeline creation.
                            min_binding_size: wgpu::BufferSize::new(
                                super::env_regions::ENV_REGION_BYTES as u64,
                            ),
                        },
                        count: None,
                    },
                    // Bindings 5-7: ROOM GI rung 1 (2026-09-27, docs/design/room-gi.md).
                    // The probe atlas (Rgba16Float: per-probe octahedral irradiance
                    // and depth-moment tiles), a bilinear clamp sampler, and the room
                    // table (a 64-byte header, then 160 bytes per room). Read by
                    // frag_tail's indirect term behind HAS_ROOM_GI; written only by
                    // the probe update's own compute pass. Built by
                    // `camera_bind_group` below, the one constructor, so no site can
                    // miss them.
                    wgpu::BindGroupLayoutEntry {
                        binding: 5,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 6,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 7,
                        // The vertex step reads it for the corners of glass (`pane_room`).
                        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            // The header and one room: the smallest valid table.
                            min_binding_size: wgpu::BufferSize::new(
                                super::room_probes::ROOMS_AT + super::room_probes::ROOM_BYTES,
                            ),
                        },
                        count: None,
                    },
                    // Bindings 8-10: THE SHADOW ATLAS (2026-11-10, renderer/local_shadows.rs,
                    // docs/design/local-light-shadows.md): the depth atlas holding the room lights'
                    // cube faces and spot views and the near sun view, its comparison sampler, and the
                    // table saying which light uses which views (vec4 rows). Read by frag_tail's light
                    // loop and sun_shadow_offset behind HAS_SHADOW_ATLAS. The atlas pass itself binds
                    // the 1x1 stand-in at 8 (the atlas is its depth attachment). Built by
                    // `camera_bind_group` below, the one constructor.
                    wgpu::BindGroupLayoutEntry {
                        binding: 8,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Depth,
                            // Its second layer: the small maps kept for every near lamp (renderer/kept_lamps.rs).
                            view_dimension: wgpu::TextureViewDimension::D2Array,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 9,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 10,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            // The header row: the smallest valid table.
                            min_binding_size: wgpu::BufferSize::new(16),
                        },
                        count: None,
                    },
                    // Binding 11: THE TRANSMITTANCE ATLAS (2026-11-13, renderer/shadow_transmit.rs):
                    // the same views at half the texels, where glass and frosted film write how much
                    // light gets through them. Read with textureLoad behind the table's per-view
                    // flag, so no sampler. The megashader's fragment stage samples 14 textures with
                    // it (2 here, 11 in group 3, this one; the device limit is 16).
                    wgpu::BindGroupLayoutEntry {
                        binding: 11,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    // Bindings 12-13: THE BLUR BEHIND A FROSTED FILM (2026-11-13,
                    // renderer/film_blur.rs): the colour pyramid of the scene behind the films and
                    // its sampler (linear between texels and levels). The fragment stage's fifteenth
                    // sampled texture of 16. Two layers since 2026-11-14 (the covered scene, the
                    // depth behind: film_blur.wgsl), so still one binding.
                    wgpu::BindGroupLayoutEntry {
                        binding: 12,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2Array,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 13,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    // The marks on surfaces (2026-12-23, renderer/surface_marks.rs): the fragment stage's
                    // seventh storage buffer of 8.
                    wgpu::BindGroupLayoutEntry {
                        binding: 14,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ],
            });

        // Group 1: Object uniforms (model + normal matrix) with dynamic offset.
        // FRAGMENT visibility added for the analytic atmosphere (v0.807): the
        // type-14 scattering branch recovers the shell's center + radius from
        // object.model per fragment, and wgpu validates shader-stage usage
        // against these flags at pipeline creation (boot-verify caught the
        // VERTEX-only layout as a startup panic -- the v0.782 lesson holds:
        // tests + naga cannot see pipeline-layout mismatches, only booting
        // can). Fragment-stage uniform buffers are a base WebGPU capability,
        // no device-limit risk.
        let object_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Object Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<ObjectUniforms>() as u64,
                        ),
                    },
                    count: None,
                }],
            });

        // Group 2: Material uniforms. VERTEX visibility added for the water
        // shell (v0.876): the type-16 vertex branch reads material.params.z
        // (type gate) + base_color.xyz (planet center) to Gerstner-displace
        // water vertices in planet-local space. Same v0.807 lesson as the
        // object layout below: widen the layout IN THE SAME COMMIT as the
        // shader-stage use, and boot-verify (naga/tests cannot see
        // pipeline-layout mismatches, only booting can).
        let material_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Material Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<MaterialUniforms>() as u64,
                        ),
                    },
                    count: None,
                }],
            });

        // Group 3: albedo texture + sampler (v0.811, per-pixel planet
        // imagery) PLUS the two shared tiling 3D cloud-noise volumes + their
        // repeat sampler (clouds increment 3). All entries are base WebGPU
        // capabilities under default limits (filterable 2D/3D textures,
        // filtering samplers; well under the 16-per-stage texture/sampler
        // caps), and the total bind-group count stays at 4 -- exactly wgpu's
        // baseline max_bind_groups, so no device-limit risk (v0.782 lesson).
        // The cloud volumes ride in the SAME group as the albedo because a
        // fifth group is not available and the volumes are engine-global
        // (every bind group built from this layout shares the same two
        // texture views, wired in renderer::mod).
        let texture_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Albedo Texture Bind Group Layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    // Cloud SHAPE volume: RGBA8 tiling Perlin-Worley +
                    // Worley octaves (renderer::cloud_noise::generate_shape;
                    // SHAPE_SIZE^3, 384 as of v0.1188). The layout is
                    // resolution-agnostic - only the D3 dimension matters here.
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D3,
                            multisampled: false,
                        },
                        count: None,
                    },
                    // Cloud DETAIL volume: RGBA8 tiling Worley octaves +
                    // ridged filament (renderer::cloud_noise::generate_detail;
                    // DETAIL_SIZE^3, 256 as of v0.1188).
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D3,
                            multisampled: false,
                        },
                        count: None,
                    },
                    // Repeat-all-axes sampler for the tiling volumes (the
                    // albedo sampler clamps V/W, so it cannot be reused).
                    wgpu::BindGroupLayoutEntry {
                        binding: 4,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    // Live weather map (v0.874): equirect RG8 - R = real cloud
                    // fraction from NASA GIBS, G = validity (0 -> the shader
                    // uses procedural coverage). Zero-filled until data lands.
                    wgpu::BindGroupLayoutEntry {
                        binding: 5,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    // Sun shadow map (v0.899): near-field ortho depth from
                    // the sun + comparison sampler + light matrix uniform.
                    wgpu::BindGroupLayoutEntry {
                        binding: 6,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Depth,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 7,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 8,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    // Ground PBR texture array (v0.907): 8 layers, colors
                    // 0..3 + normals 4..7, with its own repeat/aniso sampler
                    // (the albedo sampler clamps; tiling needs wrap).
                    wgpu::BindGroupLayoutEntry {
                        binding: 9,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2Array,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 10,
                        // The sea's points are moved by what it reads (pbr/94-sea-waves.wgsl).
                        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    // The far homes' pictures from above (ship generator rung 3b, 2026-12-22,
                    // renderer/plot_pictures.rs), three layers a garden. Only the ring floors' own
                    // materials carry them; every other group binds the ground array, unread. Until
                    // that day the atmosphere's two tables rode here and at 12, read by no shader
                    // of this layout (the sky-view pass has a layout of its own); 12 is the clouds' now.
                    wgpu::BindGroupLayoutEntry {
                        binding: 11,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2Array,
                            multisampled: false,
                        },
                        count: None,
                    },
                    // The clouds' bodies (renderer/cloud_bodies.rs), read by 41-cloud-bodies.wgsl: 15 sampled
                    // textures of the 16 a stage may have.
                    wgpu::BindGroupLayoutEntry {
                        binding: 12,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D3,
                            multisampled: false,
                        },
                        count: None,
                    },
                    // Sky-view LUT target (stage 3c): the per-frame distant-sky
                    // radiance table the near-surface sky samples. Gated by
                    // shadow_u.params2.y (stale when not near an atmosphere).
                    wgpu::BindGroupLayoutEntry {
                        binding: 13,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    // Tree-card sprite atlas (v0.961, billboard bake increment
                    // 2): 3x2 grid of side-on baked conifer sprites the
                    // type-12 tree-card branch textures its quads with.
                    // Gated by material.params.w bit 2 (atlas resident).
                    wgpu::BindGroupLayoutEntry {
                        binding: 14,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    // The sea's waves (renderer/sea_waves.rs): twelve layers of 256 by 256, the vertex
                    // stage moves the water by them and the fragment stage reads its slopes and foam.
                    wgpu::BindGroupLayoutEntry {
                        binding: 15,
                        visibility: wgpu::ShaderStages::VERTEX
                            | wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2Array,
                            multisampled: false,
                        },
                        count: None,
                    },
                ],
            });

        // Group 1 for the terrain-batch pipelines: ONE shared batch uniform
        // (the planet rotation). Per-patch data rides the instance-rate
        // vertex attribute (mesh::instance_layout), not a binding.
        // FRAGMENT visibility because the fragment-stage obj_* accessors
        // read the uniform too (the v0.807 lesson: widen the layout in the
        // same commit as the shader use, and boot-verify -- naga cannot see
        // pipeline-layout mismatches, only booting can).
        let patch_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Patch Batch Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        // One mat4x4<f32> = 64 bytes.
                        min_binding_size: wgpu::BufferSize::new(64),
                    },
                    count: None,
                }],
            });

        // Group 1 of the EMISSION PASS (2026-09-27, the aurora above the cloud
        // deck): the pass uniform and the scene depth it clips each ray at.
        // A layout of its own rather than a new binding in a shared one, so no
        // existing bind group changes shape (the v0.1029 every-site hazard does
        // not arise). Built once here and kept on `Pipeline` because
        // `recreate_pipelines` needs it for the hot-reload rebuild.
        let emission_bind_group_layout = Self::create_emission_bind_group_layout(device);
        let reflect_bind_group_layout = super::reflect::bind_group_layout(device);
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("PBR-lite Pipeline Layout"),
            bind_group_layouts: &[
                Some(&camera_bind_group_layout),
                Some(&object_bind_group_layout),
                Some(&material_bind_group_layout),
                Some(&texture_bind_group_layout),
            ],
            immediate_size: 0,
        });
        let emission_pipeline_layout =
            Self::additive_pass_layout(device, "Emission Pass Pipeline Layout", &camera_bind_group_layout, &emission_bind_group_layout);
        let reflect_pipeline_layout =
            Self::additive_pass_layout(device, "Reflections Pipeline Layout", &camera_bind_group_layout, &reflect_bind_group_layout);
        let patch_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Patch Batch Pipeline Layout"),
                bind_group_layouts: &[
                    Some(&camera_bind_group_layout),
                    Some(&patch_bind_group_layout),
                    Some(&material_bind_group_layout),
                    Some(&texture_bind_group_layout),
                ],
                immediate_size: 0,
            });

        let (
            MegashaderPsos {
                surface_render: surface_render_pipeline,
                surface_transparent: surface_transparent_pipeline,
                surface_overlay: surface_overlay_pipeline,
                terrain_render: terrain_render_pipeline,
                vegetation_render: vegetation_render_pipeline,
                grass_render: grass_render_pipeline,
                grass_depth: grass_depth_pipeline,
                solid_depth: solid_depth_pipeline,
                solid_render: solid_render_pipeline,
                paved_render: paved_render_pipeline,
                solid_plants: solid_plants_pipeline,
                people_render: people_render_pipeline,
                people_transparent: people_transparent_pipeline,
                hair_depth: hair_depth_pipeline,
                water_transparent: water_transparent_pipeline,
                water_overlay: water_overlay_pipeline,
                shell_transparent: shell_transparent_pipeline,
                shadow: shadow_pipeline,
                shadow_alpha: shadow_pipeline_alpha,
                patch_render: patch_render_pipeline,
                patch_shadow: patch_shadow_pipeline,
                // The cloud fullscreen PSOs come out of the SAME parallel
                // build as everything above (v0.1322). They used to be
                // compiled serially right here, which was 4.4 s of every boot.
                cloud_light_bake: cloud_light_bake_pipeline,
                cloud_shade: cloud_shade_pipeline,
                cloud_profile_bake: cloud_profile_bake_pipeline,
                cloud_profile_mip: cloud_profile_mip_pipeline,
                cloud_profile_calib: cloud_profile_calib_pipeline,
                cloud_profile_calib_reduce: cloud_profile_calib_reduce_pipeline,
                emission_pass: emission_pass_pipeline,
                reflect: reflect_pipeline,
            },
            clouds,
        ) = Self::build_all_pipelines(
            device,
            scene_format,
            shader,
            batch_shader,
            &pipeline_layout,
            &patch_pipeline_layout,
            &emission_pipeline_layout,
            &reflect_pipeline_layout,
            if clouds_off {
                CloudsWhen::Never
            } else if background_clouds {
                CloudsWhen::Background
            } else {
                CloudsWhen::Inline
            },
            // The atlas compiled IN at boot: the default level is Full, and a saved Off swaps in
            // the twins in the background on the first frame (`want_shadow_atlas`), so the boot
            // never waits for a variant.
            true,
        );

        Self {
            surface_render_pipeline,
            surface_transparent_pipeline,
            surface_overlay_pipeline,
            terrain_render_pipeline,
            vegetation_render_pipeline,
            grass_render_pipeline,
            grass_depth_pipeline,
            solid_depth_pipeline,
            solid_render_pipeline,
            paved_render_pipeline,
            solid_plants_pipeline,
            people_render_pipeline,
            people_transparent_pipeline,
            hair_depth_pipeline,
            water_transparent_pipeline,
            water_overlay_pipeline,
            shell_transparent_pipeline,
            clouds,
            clouds_off,
            atlas_compiled: true,
            atlas_wanted: true,
            atlas_build: None,
            modules: (shader.clone(), batch_shader.clone()),
            scene_format,
            shadow_pipeline,
            shadow_pipeline_alpha,
            patch_render_pipeline,
            patch_shadow_pipeline,
            cloud_light_bake_pipeline,
            cloud_shade_pipeline,
            cloud_profile_bake_pipeline,
            cloud_profile_mip_pipeline,
            cloud_profile_calib_pipeline,
            cloud_profile_calib_reduce_pipeline,
            emission_pass_pipeline,
            emission_bind_group_layout,
            reflect_pipeline,
            reflect_bind_group_layout,
            camera_bind_group_layout,
            object_bind_group_layout,
            patch_bind_group_layout,
            material_bind_group_layout,
            texture_bind_group_layout,
        }
    }

    /// Group 1 of the emission pass: binding 1 = `EmissionPassUniforms`
    /// (96 bytes, `emission_pass::EmissionPassUniforms`), binding 2 = the scene
    /// depth as a depth texture. Fragment-only: the vertex stage is the
    /// fullscreen triangle and reads nothing.
    fn create_emission_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Emission Pass Bind Group Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<super::emission_pass::EmissionPassUniforms>() as u64,
                        ),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        })
    }

    /// The pipeline layout of a fullscreen additive pass (the emission pass, the reflections): the
    /// SHARED camera group (so the pass reads the same camera uniform and storage buffers the
    /// megashader does: the aurora's ovals, the rooms' faces) plus its own
    /// group 1. Two groups, well inside the four-group baseline.
    fn additive_pass_layout(
        device: &wgpu::Device,
        label: &str,
        camera_bind_group_layout: &wgpu::BindGroupLayout,
        own_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> wgpu::PipelineLayout {
        device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(camera_bind_group_layout), Some(own_bind_group_layout)],
            immediate_size: 0,
        })
    }

    /// A fullscreen ADDITIVE pass: the emission pass (`fs_emission_pass`, 2026-09-27) and the
    /// reflections (`fs_reflect`, 2026-12-22). Fullscreen triangle
    /// (`vs_cloud_screen`, the same analytic-ray triangle the cloud passes use;
    /// never a shell mesh, whose chords sag and whose top would cap the
    /// emitting layer), colour blend One/One so
    /// light ADDS to whatever is behind it instead of replacing it, alpha left
    /// alone. No depth attachment: the fragment reads the scene depth itself
    /// and clips each ray, the way the cloud composite does.
    ///
    /// Registry-EXEMPT like the cloud fullscreen PSOs, and for the same reason:
    /// its entry is no class entry and reaches no material dispatch, so there
    /// is no shell branch for a permutation to switch off.
    fn build_additive_pass_pipeline(
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
        label: &str,
        fs_entry: &str,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_cloud_screen"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fs_entry),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: scene_format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::Zero,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::COLOR,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    /// One fullscreen-triangle cloud pipeline over the SHARED group
    /// layouts (camera/object/material/texture), parametrized by the
    /// fragment entry and its colour targets. Zero layout changes, so the
    /// v0.1029 every-site hazard never applies. No depth, no blending:
    /// every consumer writes its target outright. Cull NONE (a fullscreen
    /// triangle has one winding, but the march's inside-camera history
    /// wants the rule stated). Two pipelines are built from it:
    /// - the near-field SCREEN march (`fs_cloud_screen`, MRT: premultiplied
    ///   march + first-hit distance in km);
    /// - the sun-shadow cache BAKE (`fs_cloud_light_bake`, one R16F slice
    ///   atlas, increment 1).
    fn build_cloud_fullscreen_pipeline(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
        label: &str,
        fs_entry: &str,
        targets: &[Option<wgpu::ColorTargetState>],
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                // Fullscreen triangle: the fragment builds each pixel's ray
                // (march) or lattice point (bake) analytically. Never the
                // shell mesh - its coarse icosphere chords sag below a
                // ground camera and invert the rays (the under-deck vanish).
                entry_point: Some("vs_cloud_screen"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fs_entry),
                compilation_options: Default::default(),
                targets,
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    /// The near-field SCREEN cloud pass (12d two-regime architecture):
    /// fullscreen triangle into the quarter-res march pair, fragment =
    /// per-pixel march; the resolve pass reprojects from the MRT distance.
    fn build_cloud_screen_pipeline(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
    ) -> wgpu::RenderPipeline {
        Self::build_cloud_fullscreen_pipeline(
            device,
            shader,
            layout,
            "Cloud Screen Temporal Pipeline",
            "fs_cloud_screen",
            // MRT (12e): premultiplied march + first-hit distance in
            // km (R16F) for the resolve pass's reprojection.
            &[
                Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba16Float,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                }),
                Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::R16Float,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                }),
            ],
        )
    }

    /// The sun-shadow cache BAKE pass (increment 1): fullscreen triangle
    /// over the 15360x256 R16F slice atlas; the pass scissors it to the
    /// slices being refreshed this frame. The fragment derives (window,
    /// k, i, j) from its pixel position and writes that lattice point's
    /// far-rung sun optical depth in the red channel.
    fn build_cloud_light_bake_pipeline(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
    ) -> wgpu::RenderPipeline {
        Self::build_cloud_fullscreen_pipeline(
            device,
            shader,
            layout,
            "Cloud Light Bake Pipeline",
            "fs_cloud_light_bake",
            &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::R16Float,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        )
    }

    fn build_cloud_shade_pipeline(device: &wgpu::Device, shader: &wgpu::ShaderModule, layout: &wgpu::PipelineLayout) -> wgpu::RenderPipeline {
        Self::build_cloud_fullscreen_pipeline(device, shader, layout, "Cloud Shade Pipeline", "fs_cloud_shade", &[Some(super::cloud_shade::target())])
    }

    /// Rebuild EVERY PSO compiled from the megashader module (the ten
    /// registry PSOs of `build_all_pipelines` plus the six cloud fullscreen
    /// PSOs) from a NEW module while keeping every bind group layout object
    /// intact (v0.924 megashader hot-reload): the layouts are what live bind
    /// groups reference, so swapping only the pipelines means nothing else
    /// in the renderer needs recreating. Costs a few seconds of PSO compile,
    /// trivial next to the 3+ minute rebuild-and-reboot it replaces.
    ///
    /// Returns how many of each it installed, COUNTED from the slot tables
    /// below rather than typed by hand: the hot-reload log line printed "6
    /// PSOs rebuilt" for months while thirteen were, because the number was
    /// a literal nobody updated when the patch and cloud pipelines joined.
    pub fn recreate_pipelines(
        &mut self,
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        batch_shader: &wgpu::ShaderModule,
    ) -> RebuiltPipelines {
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("PBR-lite Pipeline Layout (hot-reload)"),
            bind_group_layouts: &[
                Some(&self.camera_bind_group_layout),
                Some(&self.object_bind_group_layout),
                Some(&self.material_bind_group_layout),
                Some(&self.texture_bind_group_layout),
            ],
            immediate_size: 0,
        });
        let patch_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Patch Batch Pipeline Layout (hot-reload)"),
                bind_group_layouts: &[
                    Some(&self.camera_bind_group_layout),
                    Some(&self.patch_bind_group_layout),
                    Some(&self.material_bind_group_layout),
                    Some(&self.texture_bind_group_layout),
                ],
                immediate_size: 0,
            });
        let emission_pipeline_layout = Self::additive_pass_layout(
            device,
            "Emission Pass Pipeline Layout",
            &self.camera_bind_group_layout,
            &self.emission_bind_group_layout,
        );
        let reflect_pipeline_layout = Self::additive_pass_layout(
            device,
            "Reflections Pipeline Layout",
            &self.camera_bind_group_layout,
            &self.reflect_bind_group_layout,
        );
        // The reload builds the two cloud PSOs INLINE, with the other
        // twenty, rather than in the background the way the boot does. A
        // reload is the shader A/B tool (scripts/probe-hot-ab.js captures on
        // the `[HotReload] megashader reassembled` line), and a cloud PSO
        // still compiling behind that line would be measured as the OLD
        // shader, or as no clouds at all: a check that cannot fail. So the
        // reload returns only once every PSO, the clouds included, is the
        // new module's.
        let (fresh, fresh_clouds) = Self::build_all_pipelines(
            device,
            scene_format,
            shader,
            batch_shader,
            &pipeline_layout,
            &patch_pipeline_layout,
            &emission_pipeline_layout,
            &reflect_pipeline_layout,
            if self.clouds_off { CloudsWhen::Never } else { CloudsWhen::Inline },
            // The variant the frame asks for: a reload installs it directly, and a variant build
            // still in flight (from the old module, perhaps for the old format) is cancelled.
            self.atlas_wanted,
        );
        if self.atlas_build.take().is_some() {
            log::info!("[Pipelines] a shader reload replaced the shadow atlas variant still compiling in the background");
        }
        self.atlas_compiled = self.atlas_wanted;
        self.modules = (shader.clone(), batch_shader.clone());
        self.scene_format = scene_format;
        // Each fresh PSO is paired with the field it replaces, and the pair
        // tables are what the returned counts are read from. The `&mut`
        // borrows are of DISJOINT fields, which Rust allows side by side.
        // The fresh set is a named struct (not a tuple) so a slot can only
        // ever be paired with the PSO of the same name.
        let megashader_slots = [
            (&mut self.surface_render_pipeline, fresh.surface_render),
            (&mut self.surface_transparent_pipeline, fresh.surface_transparent),
            (&mut self.surface_overlay_pipeline, fresh.surface_overlay),
            (&mut self.terrain_render_pipeline, fresh.terrain_render),
            (&mut self.vegetation_render_pipeline, fresh.vegetation_render),
            (&mut self.grass_render_pipeline, fresh.grass_render),
            (&mut self.grass_depth_pipeline, fresh.grass_depth),
            (&mut self.solid_depth_pipeline, fresh.solid_depth),
            (&mut self.solid_render_pipeline, fresh.solid_render),
            (&mut self.paved_render_pipeline, fresh.paved_render),
            (&mut self.solid_plants_pipeline, fresh.solid_plants),
            (&mut self.people_render_pipeline, fresh.people_render),
            (&mut self.people_transparent_pipeline, fresh.people_transparent),
            (&mut self.hair_depth_pipeline, fresh.hair_depth),
            (&mut self.water_transparent_pipeline, fresh.water_transparent),
            (&mut self.water_overlay_pipeline, fresh.water_overlay),
            (&mut self.shell_transparent_pipeline, fresh.shell_transparent),
            (&mut self.shadow_pipeline, fresh.shadow),
            (&mut self.shadow_pipeline_alpha, fresh.shadow_alpha),
            (&mut self.patch_render_pipeline, fresh.patch_render),
            (&mut self.patch_shadow_pipeline, fresh.patch_shadow),
        ];
        let mut megashader = megashader_slots.len();
        for (slot, fresh) in megashader_slots {
            *slot = fresh;
        }
        // The cloud pair goes into its holder, and `install_now` CANCELS a
        // boot build still in flight: its receiver is dropped here, so when
        // that build finishes (from the OLD module) its result has nowhere to
        // go and can never be installed over this one. A reload during the
        // background build is therefore neither lost nor installed twice
        // (renderer::deferred_build's tests pin both orders of the race).
        // The pair is destructured by name so a third deferred PSO cannot be
        // added without this count being revisited: one megashader PSO (the
        // cloud shell's) and one cloud fullscreen PSO (the screen march).
        let mut cloud = 0;
        if let Some(build) = fresh_clouds.into_ready() {
            let CloudPsos { transparent: _, screen: _ } = &build.psos;
            megashader += 1;
            cloud += 1;
            if self.clouds.install_now(build) {
                log::info!(
                    "[Pipelines] a shader reload replaced the cloud PSOs still compiling in the \
                     background; that older build will be dropped when it finishes"
                );
            }
        }
        // The cloud fullscreen PSOs follow the same hot-reload rule: new
        // module, same layouts, live bind groups intact. (They compile the
        // megashader module too, but through fs_cloud_* entries that are no
        // class entry and reach no material dispatch, so they take no
        // permutation: see the exemption note above PSO_REGISTRY.) They come
        // out of the same parallel build as the PSOs above since v0.1322, so
        // a reload no longer waits out serial compiles after the scope has
        // already closed; the single `[Pipelines]` line covers them all.
        let cloud_slots = [
            (&mut self.cloud_light_bake_pipeline, fresh.cloud_light_bake),
            (&mut self.cloud_shade_pipeline, fresh.cloud_shade),
            (&mut self.cloud_profile_bake_pipeline, fresh.cloud_profile_bake),
            (&mut self.cloud_profile_mip_pipeline, fresh.cloud_profile_mip),
            (&mut self.cloud_profile_calib_pipeline, fresh.cloud_profile_calib),
            (
                &mut self.cloud_profile_calib_reduce_pipeline,
                fresh.cloud_profile_calib_reduce,
            ),
        ];
        cloud += cloud_slots.len();
        for (slot, fresh) in cloud_slots {
            *slot = fresh;
        }
        // The emission pass follows the same rule (new module, same layouts),
        // so a shader edit to aurora_emission shows on the next hot reload.
        let emission_slots = [(&mut self.emission_pass_pipeline, fresh.emission_pass)];
        let emission = emission_slots.len();
        for (slot, fresh) in emission_slots {
            *slot = fresh;
        }
        self.reflect_pipeline = fresh.reflect;
        RebuiltPipelines { megashader, cloud, emission, reflect: 1 }
    }

    /// One far-rung pipeline (perf increment 4): fullscreen triangle over
    /// ONE `Rgba8Unorm` target (the profile atlas at some mip), blend None,
    /// the shared layout, parametrized by the fragment entry. The bake,
    /// the mip chain and the two calibration stages are all this shape;
    /// Rust chooses the attachment (mip view) and the scissor per pass.
    fn build_cloud_profile_pipeline(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
        label: &str,
        fs_entry: &str,
    ) -> wgpu::RenderPipeline {
        Self::build_cloud_fullscreen_pipeline(
            device,
            shader,
            layout,
            label,
            fs_entry,
            &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba8Unorm,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        )
    }

    /// The sun-shadow PSO a CLASSIC caster should draw with (v0.1106).
    /// `cutout` = this draw can discard fragments in `fs_shadow` (foliage,
    /// tree cards, anything carrying its own albedo texture); false takes the
    /// depth-only fast path. One accessor so the choice reads the same at
    /// every call site instead of two field names to keep straight.
    pub fn shadow_for(&self, cutout: bool) -> &wgpu::RenderPipeline {
        if cutout {
            &self.shadow_pipeline_alpha
        } else {
            &self.shadow_pipeline
        }
    }

    /// The OPAQUE-state PSO (REPLACE blend, back-face cull, depth write) a
    /// material of `class` must draw with (increment P3). The five opaque
    /// classes each have one: people, surfaces, vegetation, grass, terrain. The opaque
    /// draw loops (`Renderer::draw_opaque_objects`, the grass draw, the
    /// instanced batches) pick through this, one pass per class present,
    /// so a list mixing walls and garden plants binds each PSO once.
    ///
    /// A shell, cloud or water material in an OPAQUE list is a caller bug
    /// (those ride the transparent lists by construction): debug builds
    /// stop here naming the class, release builds draw it through the
    /// surface PSO, whose entry has no dispatch for the type, so it renders
    /// as the default look, visibly wrong and never silently absent.
    pub fn opaque_for(&self, class: ShaderClass) -> &wgpu::RenderPipeline {
        match class {
            ShaderClass::Surface => &self.surface_render_pipeline,
            ShaderClass::Terrain => &self.terrain_render_pipeline,
            ShaderClass::Vegetation => &self.vegetation_render_pipeline,
            ShaderClass::Grass => &self.grass_render_pipeline,
            ShaderClass::People => &self.people_render_pipeline,
            ShaderClass::Water | ShaderClass::Shell | ShaderClass::Cloud => {
                debug_assert!(
                    false,
                    "a {class:?}-class material was routed to an OPAQUE draw list; shells, \
                     clouds and water draw through the transparent lists only"
                );
                &self.surface_render_pipeline
            }
        }
    }

    /// The TRANSPARENT-state PSO (alpha blend, no cull, depth test, no depth
    /// write) a material of `class` must draw with (increment P2, one per
    /// class since P3). One accessor so every transparent draw loop picks
    /// the same way: the class comes from `shader_class(material_type)`,
    /// never from a field name typed at the call site, so a shell cannot be
    /// handed a pipeline whose entry lacks its code (the fragment would
    /// fall through to the default look, a white blended sphere where the
    /// sky should be). Terrain and vegetation have no transparent PSO
    /// because no transparent list ever carries them; one there is a caller
    /// bug, handled like the opaque case above.
    ///
    /// `None` for `Cloud` until the background cloud build is installed
    /// (`poll_clouds`, 2026-10-18): the caller SKIPS that object for the
    /// frame, so a cloud shell is simply not drawn until its PSO exists.
    /// Every other class answers `Some` from the first frame.
    pub fn transparent_for(&self, class: ShaderClass) -> Option<&wgpu::RenderPipeline> {
        match class {
            ShaderClass::Surface => Some(&self.surface_transparent_pipeline),
            ShaderClass::People => Some(&self.people_transparent_pipeline),
            ShaderClass::Water => Some(&self.water_transparent_pipeline),
            ShaderClass::Shell => Some(&self.shell_transparent_pipeline),
            ShaderClass::Cloud => self.clouds.ready().map(|b| &b.psos.transparent),
            ShaderClass::Terrain | ShaderClass::Vegetation | ShaderClass::Grass => {
                debug_assert!(
                    false,
                    "a {class:?}-class material was routed to a TRANSPARENT draw list; \
                     terrain, vegetation and grass are opaque and draw through opaque_for"
                );
                Some(&self.surface_transparent_pipeline)
            }
        }
    }

    /// The near-field screen cloud march PSO ("Cloud Screen Temporal"), or
    /// `None` until the background cloud build is installed. A frame that gets
    /// `None` runs NO near-field cloud pass and no cloud composite: the march
    /// targets would be read without ever having been written.
    pub fn cloud_screen_pipeline(&self) -> Option<&wgpu::RenderPipeline> {
        self.clouds.ready().map(|b| &b.psos.screen)
    }

    /// Whether the two cloud PSOs are installed (the frame draws clouds).
    pub fn clouds_ready(&self) -> bool {
        self.clouds.ready().is_some()
    }

    /// Install the background cloud build if it has finished. Call once a
    /// frame, before drawing; it never blocks (one `try_recv`). Returns the
    /// timings on the frame it installs, for the boot timer, and logs one
    /// `[Pipelines] clouds ready after N s, in the background` line then.
    pub fn poll_clouds(&mut self) -> Option<CloudsReady> {
        match self.clouds.poll() {
            Polled::Idle | Polled::StillWaiting => None,
            Polled::Installed { waited } => {
                let build = self.clouds.ready().expect("poll just installed it");
                let per_pso: Vec<String> = build
                    .timings
                    .iter()
                    .map(|(label, s)| format!("{} {s:.2}s", short_pso_label(label)))
                    .collect();
                log::info!(
                    "[Pipelines] clouds ready after {:.1} s, in the background ({:.1}s wall compiling: {})",
                    waited.as_secs_f32(),
                    build.wall_s,
                    per_pso.join(", ")
                );
                Some(CloudsReady {
                    waited,
                    compile: std::time::Duration::from_secs_f32(build.wall_s),
                })
            }
            Polled::Lost => {
                // The build thread died before sending: a PSO compile
                // panicked there (the panic hook has already written it to
                // game.log). Say so in the pipeline log's own words, because
                // the visible symptom is only "there are no clouds".
                log::error!(
                    "[Pipelines] the background cloud build ended without a result (a cloud PSO \
                     compile panicked on its thread; see the PANIC above). No clouds will draw \
                     until a shader hot reload rebuilds them."
                );
                None
            }
        }
    }

    /// Whether the PSOs that can read the shadow atlas have its lookups compiled in this frame
    /// (`atlas_compiled`; the Settings line says so, and the A/B rigs read it from the log).
    pub fn shadow_atlas_compiled(&self) -> bool {
        self.atlas_compiled
    }

    /// The variant the frame last asked for (the skinned surface PSO follows it).
    pub fn shadow_atlas_wanted(&self) -> bool {
        self.atlas_wanted
    }

    /// Whether the other variant is compiling in the background right now.
    pub fn shadow_atlas_building(&self) -> bool {
        self.atlas_build.is_some()
    }

    /// Ask for the shadow atlas lookups compiled in (`want`) or out, once a frame (the renderer's
    /// shadow atlas step, `render_shadow_atlas`). Installs a variant that finished compiling, then
    /// starts or cancels a background build as `atlas_step` decides. Cheap when nothing changes: one
    /// `try_recv` at most.
    pub fn want_shadow_atlas(&mut self, device: &wgpu::Device, want: bool) {
        self.atlas_wanted = want;
        if let Some((for_atlas, rx, started)) = self.atlas_build.as_ref() {
            match rx.try_recv() {
                Ok(twins) => {
                    let for_atlas = *for_atlas;
                    let waited = started.elapsed().as_secs_f32();
                    let wall = twins.wall_s;
                    self.install_atlas_twins(twins);
                    self.atlas_compiled = for_atlas;
                    self.atlas_build = None;
                    log::info!(
                        "[Pipelines] shadow atlas variant installed: lookups compiled {} (the seven surface, vegetation, grass and terrain PSOs in {wall:.1} s, landed {waited:.1} s after the request)",
                        if for_atlas { "in" } else { "out" }
                    );
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    log::warn!("[Pipelines] the shadow atlas variant build was lost (its thread ended without a result); the current PSOs stay");
                    self.atlas_build = None;
                }
            }
        }
        match atlas_step(self.atlas_compiled, want, self.atlas_build.as_ref().map(|b| b.0)) {
            AtlasStep::Nothing => {}
            AtlasStep::Cancel => {
                self.atlas_build = None;
                log::info!("[Pipelines] the shadow atlas variant build was cancelled: the level went back before it landed");
            }
            AtlasStep::Build(atlas) => self.atlas_build = Some(self.spawn_atlas_twins(device, atlas)),
        }
    }

    /// Compile the variant `atlas` of every `ATLAS_TWINS` PSO on a thread of its own (each compile on
    /// its own scoped worker, as `build_all_pipelines` does), from the modules the current PSOs came
    /// from, into the current scene format.
    fn spawn_atlas_twins(&self, device: &wgpu::Device, atlas: bool) -> (bool, std::sync::mpsc::Receiver<AtlasTwins>, std::time::Instant) {
        let (tx, rx) = std::sync::mpsc::channel();
        let device = device.clone();
        let (shader, batch_shader) = self.modules.clone();
        let scene_format = self.scene_format;
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("PBR-lite Pipeline Layout (shadow atlas variant)"),
            bind_group_layouts: &[Some(&self.camera_bind_group_layout), Some(&self.object_bind_group_layout), Some(&self.material_bind_group_layout), Some(&self.texture_bind_group_layout)],
            immediate_size: 0,
        });
        let patch_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Patch Batch Pipeline Layout (shadow atlas variant)"),
            bind_group_layouts: &[Some(&self.camera_bind_group_layout), Some(&self.patch_bind_group_layout), Some(&self.material_bind_group_layout), Some(&self.texture_bind_group_layout)],
            immediate_size: 0,
        });
        let spawned = std::thread::Builder::new().name("shadow-atlas-variant".into()).stack_size(COMPILE_STACK_BYTES).spawn(move || {
            let t = std::time::Instant::now();
            let at = |label: &'static str| atlas_label(label, atlas);
            let pbr = |label: &'static str, state: PsoState| Self::build_class_pso(&device, scene_format, &shader, &layout, label, state);
            let twins = std::thread::scope(|s| {
                let surface_render = spawn_compile(s, "surface render (variant)", || pbr(at("PBR-lite Surface Render Pipeline"), OPAQUE_STATE));
                let solid_render = spawn_compile(s, "solid render (variant)", || pbr(solid_label(SURFACE, atlas), OPAQUE_STATE));
                let paved_render = spawn_compile(s, "paved render (variant)", || pbr(paved_label(atlas), OPAQUE_STATE));
                let solid_plants = spawn_compile(s, "solid plants (variant)", || pbr(solid_label(PLANTS, atlas), OPAQUE_STATE));
                let surface_transparent = spawn_compile(s, "surface transparent (variant)", || pbr(at("PBR-lite Surface Transparent Pipeline"), TRANSPARENT_STATE));
                let surface_overlay = spawn_compile(s, "surface overlay (variant)", || pbr(at("PBR-lite Surface Overlay Pipeline"), OVERLAY_STATE));
                let terrain_render = spawn_compile(s, "terrain render (variant)", || pbr(at("PBR-lite Terrain Render Pipeline"), OPAQUE_STATE));
                let vegetation_render = spawn_compile(s, "vegetation render (variant)", || pbr(at("PBR-lite Vegetation Render Pipeline"), OPAQUE_STATE));
                let grass_render = spawn_compile(s, "grass render (variant)", || pbr(at("PBR-lite Grass Render Pipeline"), OPAQUE_STATE));
                let people_render = spawn_compile(s, "people render (variant)", || pbr(at("PBR-lite People Render Pipeline"), OPAQUE_STATE));
                let people_transparent = spawn_compile(s, "people transparent (variant)", || pbr(at("PBR-lite People Transparent Pipeline"), TRANSPARENT_STATE));
                let patch_render = spawn_compile(s, "patch render (variant)", || Self::build_patch_render(&device, scene_format, &batch_shader, &patch_layout, atlas));
                fn join(h: std::thread::ScopedJoinHandle<'_, wgpu::RenderPipeline>) -> wgpu::RenderPipeline {
                    h.join().unwrap_or_else(|_| panic!("a shadow atlas variant PSO compile panicked"))
                }
                AtlasTwins {
                    surface_render: join(surface_render),
                    solid_render: join(solid_render),
                    paved_render: join(paved_render),
                    solid_plants: join(solid_plants),
                    surface_transparent: join(surface_transparent),
                    surface_overlay: join(surface_overlay),
                    terrain_render: join(terrain_render),
                    vegetation_render: join(vegetation_render),
                    grass_render: join(grass_render),
                    people_render: join(people_render),
                    people_transparent: join(people_transparent),
                    patch_render: join(patch_render),
                    wall_s: 0.0,
                }
            });
            let twins = AtlasTwins { wall_s: t.elapsed().as_secs_f32(), ..twins };
            if tx.send(twins).is_err() {
                log::info!("[Pipelines] a shadow atlas variant finished after it was no longer wanted (or a reload replaced it); dropped");
            }
        });
        if let Err(e) = spawned {
            log::warn!("[Pipelines] could not start the shadow atlas variant build ({e}); the current PSOs stay");
        }
        log::info!("[Pipelines] compiling the shadow atlas variant in the background: lookups {}", if atlas { "in" } else { "out" });
        (atlas, rx, std::time::Instant::now())
    }

    /// Put a finished variant in place: each PSO into the field it replaces, by name.
    fn install_atlas_twins(&mut self, t: AtlasTwins) {
        let AtlasTwins { surface_render, solid_render, paved_render, solid_plants, surface_transparent, surface_overlay, terrain_render, vegetation_render, grass_render, people_render, people_transparent, patch_render, wall_s: _ } = t;
        self.surface_render_pipeline = surface_render;
        self.solid_render_pipeline = solid_render;
        self.paved_render_pipeline = paved_render;
        self.solid_plants_pipeline = solid_plants;
        self.surface_transparent_pipeline = surface_transparent;
        self.surface_overlay_pipeline = surface_overlay;
        self.terrain_render_pipeline = terrain_render;
        self.vegetation_render_pipeline = vegetation_render;
        self.grass_render_pipeline = grass_render;
        self.people_render_pipeline = people_render;
        self.people_transparent_pipeline = people_transparent;
        self.patch_render_pipeline = patch_render;
    }

    /// The OVERLAY-state PSO (alpha blend, no cull, depth WRITE) for a
    /// material of `class`. Two users: the editor gizmos (surface) and the
    /// water shell when `water_depth_write` is on (v0.1060). There is
    /// deliberately no shell, cloud, terrain, vegetation, grass or people overlay PSO:
    /// nothing routes those through an overlay list, and a PSO nothing
    /// draws with would cost a full compile at every boot and every hot
    /// reload for no pixel. One of those classes in an overlay list is a
    /// caller bug; it trips the debug assertion, and in release draws
    /// through the surface overlay PSO, whose entry has no dispatch for the
    /// type, so it renders as the default look (visibly wrong, never
    /// silently absent).
    pub fn overlay_for(&self, class: ShaderClass) -> &wgpu::RenderPipeline {
        match class {
            ShaderClass::Surface => &self.surface_overlay_pipeline,
            ShaderClass::Water => &self.water_overlay_pipeline,
            ShaderClass::Shell | ShaderClass::Cloud | ShaderClass::Terrain | ShaderClass::Vegetation | ShaderClass::Grass | ShaderClass::People => {
                debug_assert!(
                    false,
                    "a {class:?}-class material was routed to an OVERLAY list; only surfaces \
                     (gizmos) and the water shell ever draw with the overlay state"
                );
                &self.surface_overlay_pipeline
            }
        }
    }

    /// The terrain-batch OPAQUE PSO, compiled from the BATCH shader module
    /// (different module + pipeline layout from the classic set). Single-PSO
    /// helper so `build_all_pipelines` can compile it on its own thread.
    fn build_patch_render(
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        batch_shader: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
        atlas: bool,
    ) -> wgpu::RenderPipeline {
        // The registry row for this PSO (PSO_REGISTRY) names both the
        // fragment entry it compiles (the terrain class's, `fs_terrain`: the
        // planet-surface block and nothing else) and the switches compiled
        // out of it. Terrain patches never draw an atmosphere, cloud or
        // ocean shell, so the cloud march's per-invocation tables never
        // reach this pipeline's DXIL. `atlas` false builds its twin with the
        // shadow atlas compiled out too (`ATLAS_TWINS`).
        let label = atlas_label("Patch Batch Render Pipeline", atlas);
        let constants = pso_constants(label);
        let entry = pso_fragment_entry(label).expect("the patch render PSO compiles a class entry");
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: batch_shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(vertex_layout()), Some(instance_layout()), Some(prev_position_layout())],
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            },
            fragment: Some(wgpu::FragmentState {
                module: batch_shader,
                entry_point: Some(entry),
                // The scene colour and the motion target (opaque: all of it), renderer/taa.rs.
                targets: &super::taa::scene_targets(scene_format, wgpu::BlendState::REPLACE, true),
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                // Back-face cull, matching the classic opaque pipeline these
                // patches drew through until now (vegetation cards are
                // emitted double-sided, so they survive culling either way).
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Greater), // reverse-Z
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        })
    }

    /// The terrain-batch SHADOW PSO: STANDARD z (light ortho maps near->0),
    /// no cull (vegetation cards cast from both sides), and since v0.1106 the
    /// `fs_shadow` ALPHA-CUTOUT fragment stage with NO colour target.
    ///
    /// The patch path has no choice about paying for a fragment stage: a
    /// chunk's ground triangles and its sprite tree cards are one mesh in
    /// one index range, drawn together, so the only place the card's
    /// cutout can be applied is per-fragment. Before this, a 21x21 m card
    /// whose sprite is ~15-25% opaque cast a SOLID 21 m board - the dark
    /// rectangles the operator found lying on open grass. `targets: &[]`
    /// matches the shadow pass's empty `color_attachments`; fs_shadow
    /// returns nothing and only ever discards.
    fn build_patch_shadow(
        device: &wgpu::Device,
        batch_shader: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
    ) -> wgpu::RenderPipeline {
        // The registry row (PSO_REGISTRY) names `fs_shadow` as this PSO's
        // fragment entry and every switch as dead: fs_shadow never reaches
        // the three shells anyway, but the terrain module is compiled with
        // one consistent set of switches so the two patch PSOs can never
        // drift apart.
        let label = "Patch Batch Shadow Pipeline";
        let constants = pso_constants(label);
        let entry = pso_fragment_entry(label).expect("the patch shadow PSO always carries fs_shadow");
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: batch_shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(vertex_layout()), Some(instance_layout()), Some(prev_position_layout())],
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            },
            fragment: Some(wgpu::FragmentState {
                module: batch_shader,
                entry_point: Some(entry),
                targets: &[],
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    /// One CLASS PSO (a registry row with a colour target): the megashader's
    /// `vs_main` and the class's own fragment entry, in one of the three
    /// fixed-function states (`OPAQUE_STATE`, `TRANSPARENT_STATE`,
    /// `OVERLAY_STATE`). A plain function rather than a closure inside
    /// `build_all_pipelines` (2026-10-18) because the background cloud build
    /// calls it too, from a thread that owns its handles.
    fn build_class_pso(
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        pipeline_layout: &wgpu::PipelineLayout,
        label: &'static str,
        (blend, cull, depth_write): PsoState,
    ) -> wgpu::RenderPipeline {
        // Both the fragment ENTRY this PSO compiles and the branch switches
        // it compiles out are the registry's call (PSO_REGISTRY, keyed by
        // label): a surface PSO bakes fs_surface with every shell switch off,
        // the water PSO bakes fs_water with the ocean kept, the cloud PSO
        // bakes fs_cloud with the march kept, and so on. Switches the map
        // does not name keep the shader's `= true` default.
        let constants = pso_constants(label);
        let entry = pso_fragment_entry(label);
        assert!(entry.is_some() || label == SOLID_DEPTH, "{label}: a colour PSO compiles a class entry");
        // The scene colour and the motion target: all of it from a depth-writing PSO, the
        // responsive mask alone from a blended one (renderer/taa.rs `scene_targets`).
        let mut targets = super::taa::scene_targets(scene_format, blend, depth_write);
        let first = match label {
            GRASS_DEPTH | SOLID_DEPTH => GRASS_BIAS,
            HAIR_DEPTH => HAIR_BIAS,
            _ => 0,
        };
        if first != 0 {
            for t in targets.iter_mut().flatten() {
                t.write_mask = wgpu::ColorWrites::empty();
            }
        }
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(vertex_layout()), Some(instance_layout()), Some(prev_position_layout())],
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            },
            // With none it is drawn in a pass without colours.
            fragment: entry.map(|entry| wgpu::FragmentState {
                module: shader,
                entry_point: Some(entry),
                targets: &targets,
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: cull,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(depth_write),
                depth_compare: Some(wgpu::CompareFunction::Greater), // reverse-Z for far-field precision
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState { constant: first, ..Default::default() },
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        })
    }

    /// The VERTEX-SHADER SKINNING PSO (character animation rung 1, 2026-11-08;
    /// `renderer::skinning`): a People-class row of its own in PSO_REGISTRY, so it compiles the
    /// people class's fragment entry with the people class's permutation (the row derives both
    /// from the class, so it can never disagree with the people PSO), the opaque state, and
    /// `vs_skinned` (appended to the megashader by the caller) reading a skinned vertex buffer of
    /// its own layout. Built on the skinning path's background thread, never at boot, so it adds
    /// nothing to the shaders-and-pipelines boot span. `atlas` false builds its twin with the shadow
    /// atlas compiled out (`ATLAS_TWINS`), while Room light shadows is Off.
    pub(super) fn build_skinned_surface_pso(
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        pipeline_layout: &wgpu::PipelineLayout,
        attributes: &[wgpu::VertexAttribute],
        stride: u64,
        atlas: bool,
    ) -> wgpu::RenderPipeline {
        let label = atlas_label("PBR-lite Skinned Surface Render Pipeline", atlas);
        let (blend, cull, depth_write) = OPAQUE_STATE;
        let constants = pso_constants(label);
        let entry = pso_fragment_entry(label).expect("the skinned surface PSO compiles a class entry");
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_skinned"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: stride,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes,
                })],
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(entry),
                // The scene colour and the motion target (opaque), renderer/taa.rs.
                targets: &super::taa::scene_targets(scene_format, blend, depth_write),
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: cull,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(depth_write),
                depth_compare: Some(wgpu::CompareFunction::Greater), // reverse-Z, as every scene PSO
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        })
    }

    /// The two pipelines of single hairs (2026-12-25, renderer/strands.rs): `vs_strand` (appended to the megashader by
    /// the caller) makes every corner itself, a strip of triangles for each bit of a hair, seen from both sides. First
    /// the depth alone, nothing written to the picture; then (`colour`) the people class's shading where that depth
    /// stands, so what lies behind another hair costs no light. Built on their own background thread.
    pub(super) fn build_single_hairs_pso(
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        pipeline_layout: &wgpu::PipelineLayout,
        colour: bool,
        atlas: bool,
    ) -> wgpu::RenderPipeline {
        let label = if colour { atlas_label("PBR-lite Single Hairs Render Pipeline", atlas) } else { "Single Hairs Depth Pipeline" };
        let constants = pso_constants(label);
        let entry = pso_fragment_entry(label).expect("both have a fragment entry");
        let mut targets = super::taa::scene_targets(scene_format, OPAQUE_STATE.0, true);
        if !colour {
            targets.iter_mut().flatten().for_each(|t| t.write_mask = wgpu::ColorWrites::empty());
        }
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_strand"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(entry),
                targets: &targets,
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(!colour),
                // Reverse-Z, as every scene PSO.
                depth_compare: Some(if colour { wgpu::CompareFunction::Equal } else { wgpu::CompareFunction::Greater }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    /// The skinned SHADOW PSOs (2026-11-10, the shadow atlas: renderer/local_shadows.rs): the
    /// megashader with `vs_skinned` appended, drawn into a shadow map, so a middle body and the
    /// first-person body's unfolded twin cast like every other caster. The sun shadow PSOs' state
    /// (standard Z, `Less`, no culling, no bias, no colour target); `cutout` adds `fs_shadow` for the
    /// card hair's cut, exactly as `shadow_for` picks between the classic pair. Registered in
    /// PSO_REGISTRY like them, every switch off.
    pub(super) fn build_skinned_shadow_pso(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        pipeline_layout: &wgpu::PipelineLayout,
        attributes: &[wgpu::VertexAttribute],
        stride: u64,
        cutout: bool,
    ) -> wgpu::RenderPipeline {
        let label = if cutout { "Skinned Shadow Alpha Pipeline" } else { "Skinned Shadow Pipeline" };
        let constants = pso_constants(label);
        let entry = pso_fragment_entry(label);
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_skinned"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: stride,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes,
                })],
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            },
            fragment: entry.map(|entry| wgpu::FragmentState {
                module: shader,
                entry_point: Some(entry),
                targets: &[],
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &constants,
                    ..Default::default()
                },
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    /// The two cloud PSOs (`CloudPsos`), compiled side by side on two scoped
    /// workers with the large compile stack (`spawn_compile`). Used by both
    /// the inline path (inside `build_all_pipelines`' scope, as one of its
    /// workers) and the background thread, which passes `above_normal` (see
    /// `raise_this_threads_priority`) for both compiles.
    fn build_cloud_pair(
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        pipeline_layout: &wgpu::PipelineLayout,
        above_normal: bool,
    ) -> CloudBuild {
        let t = std::time::Instant::now();
        let (transparent, screen) = std::thread::scope(|s| {
            let screen = spawn_compile(s, "Cloud Screen Temporal Pipeline", || {
                if above_normal {
                    raise_this_threads_priority();
                }
                timed("Cloud Screen Temporal Pipeline", |_| {
                    Self::build_cloud_screen_pipeline(device, shader, pipeline_layout)
                })
            });
            let transparent = spawn_compile(s, "PBR-lite Cloud Transparent Pipeline", || {
                if above_normal {
                    raise_this_threads_priority();
                }
                timed("PBR-lite Cloud Transparent Pipeline", |l| {
                    Self::build_class_pso(device, scene_format, shader, pipeline_layout, l, TRANSPARENT_STATE)
                })
            });
            let transparent =
                transparent.join().unwrap_or_else(|_| panic!("cloud transparent PSO compile panicked"));
            let screen = screen.join().unwrap_or_else(|_| panic!("cloud screen PSO compile panicked"));
            (transparent, screen)
        });
        CloudBuild {
            psos: CloudPsos { transparent: transparent.0, screen: screen.0 },
            timings: [transparent.1, screen.1],
            wall_s: t.elapsed().as_secs_f32(),
        }
    }

    /// Start the two cloud PSOs on a BACKGROUND thread that outlives this
    /// call (2026-10-18), and hand back the holder that will receive them.
    /// The thread owns clones of the device, the module and the layout
    /// (wgpu handles are reference-counted, so a clone is a pointer copy and
    /// the compile sees exactly the objects the other twenty use).
    ///
    /// If a shader hot reload installs its own pair first, the holder drops
    /// this build's receiver; the thread notices when its send fails, logs it
    /// and drops the stale PSOs, so they can never be installed.
    fn spawn_cloud_build(
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        pipeline_layout: &wgpu::PipelineLayout,
    ) -> Deferred<CloudBuild> {
        let (tx, rx) = std::sync::mpsc::channel();
        let device = device.clone();
        let shader = shader.clone();
        let pipeline_layout = pipeline_layout.clone();
        std::thread::Builder::new()
            .name("cloud-psos".into())
            // The compiles run on its two scoped workers (each with the large
            // compile stack); this thread only waits for them and sends.
            .stack_size(COMPILE_STACK_BYTES)
            .spawn(move || {
                let build =
                    Self::build_cloud_pair(&device, scene_format, &shader, &pipeline_layout, true);
                let wall = build.wall_s;
                if tx.send(build).is_err() {
                    log::info!(
                        "[Pipelines] background cloud build finished in {wall:.1}s, but a shader \
                         reload had already installed newer cloud PSOs; this build was dropped"
                    );
                }
            })
            .expect("spawn the background cloud PSO build thread");
        Deferred::waiting(rx)
    }

    /// EVERY PSO compile shared by `new` and hot-reload's
    /// `recreate_pipelines`, in ONE thread scope (v0.1142): twenty here
    /// and the two cloud PSOs (`CloudPsos`) either here as well
    /// (`CloudsWhen::Inline`: hot reload, and builds without threads) or on a
    /// background thread started at the same moment (`CloudsWhen::Background`:
    /// the boot, since 2026-10-18). Measured 2026-08-15: `Pipeline::new` was
    /// 3.9 s of the 4.1 s shaders_and_pipelines boot span, because only the
    /// three PBR variants compiled in parallel (the 2026-07-12 scope) while
    /// the two sun-shadow and two terrain-patch PSOs compiled serially after
    /// them on the main thread. Each PSO bakes its fragment entry through
    /// Naga->DXIL, they are all independent, and `create_render_pipeline`
    /// takes `&self` on a Send+Sync Device, so all of them belong in the same
    /// scope: wall time falls toward the slowest single compile. Since P3
    /// each PSO compiles only its class's entry, so every non-cloud compile
    /// is a fraction of what the old whole-fs_main bake was; the per-PSO wall
    /// times are logged after every build so the cost of the split is a
    /// reading, not a guess (the P2 reload took 11.3 s for ten PSOs).
    ///
    /// The SAME mistake was still here for the six cloud fullscreen PSOs
    /// until v0.1322: they compiled one after another on the caller's thread
    /// right after this scope closed, and nothing but their position in the
    /// file made them serial. Measured on the 2026-09-19 boot rig
    /// (i7-8700K, RTX 4070, DXC, 4 boots): the scope finished its thirteen
    /// in 4.3 s wall, and then `Pipeline::new` spent a further 4.4 s on
    /// those six. That was 26 percent of a 16.8 s boot, spent on work the
    /// machine had eleven idle cores for. They are spawned here now.
    ///
    /// And once everything was in one scope, the bound was the longest
    /// SINGLE compile, which was the cloud pair: on the 2026-10-18 boot rig
    /// (three boots of v0.1516.0) the scope took 9.1 s wall, of which the
    /// eighteen other PSOs needed at most 3.1 s and the boot waited the rest
    /// for Cloud Transparent (8.99 s) and Cloud Screen Temporal (8.23 s). So
    /// the boot no longer waits for those two at all.
    fn build_all_pipelines(
        device: &wgpu::Device,
        scene_format: wgpu::TextureFormat,
        shader: &wgpu::ShaderModule,
        batch_shader: &wgpu::ShaderModule,
        pipeline_layout: &wgpu::PipelineLayout,
        patch_pipeline_layout: &wgpu::PipelineLayout,
        emission_pipeline_layout: &wgpu::PipelineLayout,
        reflect_pipeline_layout: &wgpu::PipelineLayout,
        clouds_when: CloudsWhen,
        atlas: bool,
    ) -> (MegashaderPsos, Deferred<CloudBuild>) {
        // ── Parallel PBR pipeline compile (boot-speed, 2026-07-12) ──
        // Every class PSO bakes its fragment entry into a backend PSO, which
        // on this GPU takes seconds of Naga->DXIL work apiece -- the dominant
        // cold-boot cost (measured via debug/boot_timing.json). They are
        // otherwise independent: same shader module + pipeline layout,
        // differing only in entry and blend / cull / depth-write. wgpu's
        // `Device` is `Send + Sync` and `create_render_pipeline` takes
        // `&self`, so the PSO compiles are sound to run CONCURRENTLY, cutting
        // the serial sum down toward the slowest single compile.
        // `std::thread::scope` lets the worker threads borrow the shared
        // `&device` / `&pipeline_layout` / `shader` without any 'static bound.
        //
        // Variant states (the three `*_STATE` consts, see `PsoState`):
        //  - Render (opaque): REPLACE blend, back-face cull, depth WRITE.
        //  - Transparent (v0.456): alpha blend, double-sided (no cull), no depth
        //    WRITE (glass doesn't occlude) but still depth-TEST.
        //  - Overlay (v0.560/563): alpha blend, no cull, depth WRITE (the pass
        //    clears depth first, so gizmos sort among themselves yet draw over
        //    the world -- visible through walls).
        //
        // Sun-shadow pipelines (v0.899; SPLIT IN TWO v0.1106): same vertex
        // path as the colour passes (so ocean vertex displacement casts
        // correctly), STANDARD z because the light ortho maps near->0, unlike
        // the reverse-Z main passes.
        //
        // Two PSOs, identical but for the fragment stage:
        //  - "Sun Shadow Pipeline": depth-only, `fragment: None`. Opaque
        //    casters (ships, furniture, props, water, untextured meshes) keep
        //    the double-rate depth-only rasterisation every desktop GPU gives
        //    a pixel-shader-free draw.
        //  - "Sun Shadow Alpha Pipeline": adds `fs_shadow`, which mirrors
        //    the class entries' cutout discards. Only cutout casters draw with it, so
        //    the fast path above is not lost engine-wide. Splitting rather
        //    than blanket-attaching is the standard arrangement (Eisemann,
        //    Schwarz, Assarsson & Wimmer, "Real-Time Shadows" 2011, ch. 2;
        //    Godot's SHADOW_CASTER alpha-scissor path).
        // `targets: &[]` matches the shadow pass's empty color_attachments.
        let make_shadow = |label: &'static str| -> wgpu::RenderPipeline {
            // Registered with every switch off in PSO_REGISTRY, and that is
            // a no-op for these two: fs_shadow never reaches the three
            // shells and vs_main reads no switch (the water shell's VERTEX
            // displacement rides this module untouched), so the constants
            // change nothing the backend keeps. They are named anyway so
            // every megashader PSO is compiled with an explicit permutation
            // rather than an implicit default. Whether the PSO has a
            // fragment stage at all is the registry's call too: `fs_shadow`
            // for the cutout variant, none for the depth-only one.
            let constants = pso_constants(label);
            let entry = pso_fragment_entry(label);
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(pipeline_layout),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(vertex_layout()), Some(instance_layout()), Some(prev_position_layout())],
                    compilation_options: wgpu::PipelineCompilationOptions {
                        constants: &constants,
                        ..Default::default()
                    },
                },
                fragment: entry.map(|entry| wgpu::FragmentState {
                    module: shader,
                    entry_point: Some(entry),
                    targets: &[],
                    compilation_options: wgpu::PipelineCompilationOptions {
                        constants: &constants,
                        ..Default::default()
                    },
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: None, // vegetation cards are two-sided
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        // The class PSOs, each in one of the three states. The SAME state for
        // every class PSO of one flavour, by construction: only the label
        // (and so the registry's entry and constant map) differs, which is
        // what makes routing by class a pure perf change with no blend /
        // cull / depth consequence.
        let pbr = |label: &'static str, state: PsoState| {
            Self::build_class_pso(device, scene_format, shader, pipeline_layout, label, state)
        };
        // Wall time per PSO, so the boot and reload logs can say what each
        // class's entry costs to bake (the doc's compile-time table reads
        // these lines).
        let t_all = std::time::Instant::now();
        // The background cloud build starts at the SAME moment as the scope
        // below, so it competes for the cores on equal terms and finishes
        // when it would have finished inside the scope; only now nothing
        // waits for it.
        let background_clouds = match clouds_when {
            CloudsWhen::Background => {
                Some(Self::spawn_cloud_build(device, scene_format, shader, pipeline_layout))
            }
            CloudsWhen::Inline | CloudsWhen::Never => None,
        };
        // The PSOs that can read the shadow atlas compile as the variant asked for (`ATLAS_TWINS`:
        // `atlas` false is the twin with the lookups compiled out, while Room light shadows is Off).
        let at = |label: &'static str| atlas_label(label, atlas);
        let (psos, inline_clouds, timings) = std::thread::scope(|s| {
            let surface_render =
                spawn_compile(s, "PBR-lite Surface Render Pipeline", || timed(at("PBR-lite Surface Render Pipeline"), |l| pbr(l, OPAQUE_STATE)));
            let surface_transparent = spawn_compile(s, "PBR-lite Surface Transparent Pipeline", || {
                timed(at("PBR-lite Surface Transparent Pipeline"), |l| pbr(l, TRANSPARENT_STATE))
            });
            let surface_overlay =
                spawn_compile(s, "PBR-lite Surface Overlay Pipeline", || timed(at("PBR-lite Surface Overlay Pipeline"), |l| pbr(l, OVERLAY_STATE)));
            let terrain_render =
                spawn_compile(s, "PBR-lite Terrain Render Pipeline", || timed(at("PBR-lite Terrain Render Pipeline"), |l| pbr(l, OPAQUE_STATE)));
            let vegetation_render =
                spawn_compile(s, "PBR-lite Vegetation Render Pipeline", || timed(at("PBR-lite Vegetation Render Pipeline"), |l| pbr(l, OPAQUE_STATE)));
            let grass_render = spawn_compile(s, "PBR-lite Grass Render Pipeline", || timed(at("PBR-lite Grass Render Pipeline"), |l| pbr(l, OPAQUE_STATE)));
            let grass_depth = spawn_compile(s, "PBR-lite Grass Depth Pipeline", || timed("PBR-lite Grass Depth Pipeline", |l| pbr(l, OPAQUE_STATE)));
            let solid_depth = spawn_compile(s, "PBR-lite Solid Depth Pipeline", || timed("PBR-lite Solid Depth Pipeline", |l| pbr(l, OPAQUE_STATE)));
            let solid_render = spawn_compile(s, "PBR-lite Solid Render Pipeline", || timed(solid_label(SURFACE, atlas), |l| pbr(l, OPAQUE_STATE)));
            let paved_render = spawn_compile(s, "PBR-lite Paved Render Pipeline", || timed(paved_label(atlas), |l| pbr(l, OPAQUE_STATE)));
            let solid_plants = spawn_compile(s, "PBR-lite Solid Plants Pipeline", || timed(solid_label(PLANTS, atlas), |l| pbr(l, OPAQUE_STATE)));
            let people_render =
                spawn_compile(s, "PBR-lite People Render Pipeline", || timed(at("PBR-lite People Render Pipeline"), |l| pbr(l, OPAQUE_STATE)));
            let people_transparent = spawn_compile(s, "PBR-lite People Transparent Pipeline", || {
                timed(at("PBR-lite People Transparent Pipeline"), |l| pbr(l, TRANSPARENT_STATE))
            });
            let hair_depth = spawn_compile(s, "PBR-lite Hair Depth Pipeline", || timed("PBR-lite Hair Depth Pipeline", |l| pbr(l, OPAQUE_STATE)));
            let water_transparent = spawn_compile(s, "PBR-lite Water Transparent Pipeline", || {
                timed("PBR-lite Water Transparent Pipeline", |l| pbr(l, TRANSPARENT_STATE))
            });
            let water_overlay =
                spawn_compile(s, "PBR-lite Water Overlay Pipeline", || timed("PBR-lite Water Overlay Pipeline", |l| pbr(l, OVERLAY_STATE)));
            let shell_transparent = spawn_compile(s, "PBR-lite Shell Transparent Pipeline", || {
                timed("PBR-lite Shell Transparent Pipeline", |l| pbr(l, SHELL_TRANSPARENT_STATE))
            });
            // The cloud pair, when it is built inline (hot reload, or no
            // threads to spare): one worker that compiles the two side by
            // side. Otherwise it is already running on its own thread.
            let inline_clouds = match clouds_when {
                CloudsWhen::Inline => Some(spawn_compile(s, "cloud pair", || {
                    Self::build_cloud_pair(device, scene_format, shader, pipeline_layout, false)
                })),
                CloudsWhen::Background | CloudsWhen::Never => None,
            };
            // The cloud FULLSCREEN PSOs (v0.1322). They used to compile one
            // after another on the main thread AFTER this scope closed, which
            // cost a measured 4.4 s of every boot -- half as much again as the
            // thirteen parallel ones put together took in wall time. Nothing
            // made them serial except where the code sat: they share the
            // module and the layout with everything above, take no
            // permutation, and depend on none of the others. So they spawn
            // here, and the whole build is bounded by its slowest single
            // compile instead of by a sum.
            let cloud_light_bake = spawn_compile(s, "Cloud Light Bake Pipeline", || {
                timed("Cloud Light Bake Pipeline", |_| {
                    Self::build_cloud_light_bake_pipeline(device, shader, pipeline_layout)
                })
            });
            let cloud_shade = spawn_compile(s, "Cloud Shade Pipeline", || {
                timed("Cloud Shade Pipeline", |_| Self::build_cloud_shade_pipeline(device, shader, pipeline_layout))
            });
            let cloud_profile_bake = spawn_compile(s, "Cloud Profile Bake Pipeline", || {
                timed("Cloud Profile Bake Pipeline", |l| {
                    Self::build_cloud_profile_pipeline(
                        device, shader, pipeline_layout, l, "fs_cloud_profile_bake",
                    )
                })
            });
            let cloud_profile_mip = spawn_compile(s, "Cloud Profile Mip Pipeline", || {
                timed("Cloud Profile Mip Pipeline", |l| {
                    Self::build_cloud_profile_pipeline(
                        device, shader, pipeline_layout, l, "fs_cloud_profile_mip",
                    )
                })
            });
            let cloud_profile_calib = spawn_compile(s, "Cloud Profile Calib Pipeline", || {
                timed("Cloud Profile Calib Pipeline", |l| {
                    Self::build_cloud_profile_pipeline(
                        device, shader, pipeline_layout, l, "fs_cloud_profile_calib",
                    )
                })
            });
            let cloud_profile_calib_reduce = spawn_compile(s, "Cloud Profile Calib Reduce Pipeline", || {
                timed("Cloud Profile Calib Reduce Pipeline", |l| {
                    Self::build_cloud_profile_pipeline(
                        device, shader, pipeline_layout, l, "fs_cloud_profile_calib_reduce",
                    )
                })
            });
            // The emission pass (2026-09-27): a small entry, in the same scope
            // for the same reason as the five above.
            let emission_pass = spawn_compile(s, "Emission Pass Pipeline", || {
                timed("Emission Pass Pipeline", |l| {
                    Self::build_additive_pass_pipeline(
                        device, scene_format, shader, emission_pipeline_layout, l, "fs_emission_pass",
                    )
                })
            });
            // The reflections pass (2026-12-22), likewise.
            let reflect = spawn_compile(s, "Reflections Pipeline", || {
                timed("Reflections Pipeline", |l| {
                    Self::build_additive_pass_pipeline(
                        device, scene_format, shader, reflect_pipeline_layout, l, "fs_reflect",
                    )
                })
            });
            let shadow = spawn_compile(s, "Sun Shadow Pipeline", || timed("Sun Shadow Pipeline", |l| make_shadow(l)));
            let shadow_alpha = spawn_compile(s, "Sun Shadow Alpha Pipeline", || timed("Sun Shadow Alpha Pipeline", |l| make_shadow(l)));
            let patch_render = spawn_compile(s, "Patch Batch Render Pipeline", || {
                timed("Patch Batch Render Pipeline", |_| {
                    Self::build_patch_render(device, scene_format, batch_shader, patch_pipeline_layout, atlas)
                })
            });
            // The last one too gets a worker of its own (2026-10-18). It used
            // to compile on THIS thread to keep it busy during the joins, but
            // the calling thread is the main thread at boot, whose stack is
            // the Windows default 1 MiB, and FXC recursion has overflowed even
            // a 2 MiB one (see COMPILE_STACK_BYTES).
            let patch_shadow = spawn_compile(s, "Patch Batch Shadow Pipeline", || {
                timed("Patch Batch Shadow Pipeline", |_| {
                    Self::build_patch_shadow(device, batch_shader, patch_pipeline_layout)
                })
            });
            fn join<'s, T>(h: std::thread::ScopedJoinHandle<'s, T>, what: &str) -> T {
                h.join().unwrap_or_else(|_| panic!("{what} PSO compile panicked"))
            }
            let surface_render = join(surface_render, "surface render");
            let surface_transparent = join(surface_transparent, "surface transparent");
            let surface_overlay = join(surface_overlay, "surface overlay");
            let terrain_render = join(terrain_render, "terrain render");
            let vegetation_render = join(vegetation_render, "vegetation render");
            let grass_render = join(grass_render, "grass render");
            let grass_depth = join(grass_depth, "grass depth");
            let solid_depth = join(solid_depth, "solid depth");
            let solid_render = join(solid_render, "solid render");
            let paved_render = join(paved_render, "paved render");
            let solid_plants = join(solid_plants, "solid plants");
            let people_render = join(people_render, "people render");
            let people_transparent = join(people_transparent, "people transparent");
            let hair_depth = join(hair_depth, "hair depth");
            let water_transparent = join(water_transparent, "water transparent");
            let water_overlay = join(water_overlay, "water overlay");
            let shell_transparent = join(shell_transparent, "shell transparent");
            let inline_clouds = inline_clouds.map(|h| join(h, "cloud pair"));
            let cloud_light_bake = join(cloud_light_bake, "cloud light bake");
            let cloud_shade = join(cloud_shade, "cloud shade");
            let cloud_profile_bake = join(cloud_profile_bake, "cloud profile bake");
            let cloud_profile_mip = join(cloud_profile_mip, "cloud profile mip");
            let cloud_profile_calib = join(cloud_profile_calib, "cloud profile calib");
            let cloud_profile_calib_reduce =
                join(cloud_profile_calib_reduce, "cloud profile calib reduce");
            let emission_pass = join(emission_pass, "emission pass");
            let reflect = join(reflect, "reflections");
            let shadow = join(shadow, "sun shadow");
            let shadow_alpha = join(shadow_alpha, "sun shadow alpha");
            let patch_render = join(patch_render, "patch render");
            let patch_shadow = join(patch_shadow, "patch shadow");
            let mut timings = vec![
                surface_render.1,
                surface_transparent.1,
                surface_overlay.1,
                terrain_render.1,
                vegetation_render.1,
                grass_render.1,
                grass_depth.1,
                solid_depth.1,
                solid_render.1,
                paved_render.1,
                solid_plants.1,
                people_render.1,
                people_transparent.1,
                hair_depth.1,
                water_transparent.1,
                water_overlay.1,
                shell_transparent.1,
                shadow.1,
                shadow_alpha.1,
                patch_render.1,
                patch_shadow.1,
                cloud_light_bake.1,
                cloud_shade.1,
                cloud_profile_bake.1,
                cloud_profile_mip.1,
                cloud_profile_calib.1,
                cloud_profile_calib_reduce.1,
                emission_pass.1,
                reflect.1,
            ];
            // An inline cloud pair is part of THIS build, so its two compiles
            // go on this build's line; a background one logs its own line
            // when it is installed (`poll_clouds`).
            if let Some(c) = inline_clouds.as_ref() {
                timings.extend_from_slice(&c.timings);
            }
            let psos = MegashaderPsos {
                surface_render: surface_render.0,
                surface_transparent: surface_transparent.0,
                surface_overlay: surface_overlay.0,
                terrain_render: terrain_render.0,
                vegetation_render: vegetation_render.0,
                grass_render: grass_render.0,
                grass_depth: grass_depth.0,
                solid_depth: solid_depth.0,
                solid_render: solid_render.0,
                paved_render: paved_render.0,
                solid_plants: solid_plants.0,
                people_render: people_render.0,
                people_transparent: people_transparent.0,
                hair_depth: hair_depth.0,
                water_transparent: water_transparent.0,
                water_overlay: water_overlay.0,
                shell_transparent: shell_transparent.0,
                shadow: shadow.0,
                shadow_alpha: shadow_alpha.0,
                patch_render: patch_render.0,
                patch_shadow: patch_shadow.0,
                cloud_light_bake: cloud_light_bake.0,
                cloud_shade: cloud_shade.0,
                cloud_profile_bake: cloud_profile_bake.0,
                cloud_profile_mip: cloud_profile_mip.0,
                cloud_profile_calib: cloud_profile_calib.0,
                cloud_profile_calib_reduce: cloud_profile_calib_reduce.0,
                emission_pass: emission_pass.0,
                reflect: reflect.0,
            };
            (psos, inline_clouds, timings)
        });
        // One line per build (boot and every hot reload): the wall time of
        // the whole scope, the serial sum, and each PSO's own compile. On a
        // boot the cloud pair is not on it (it is still compiling); its own
        // `[Pipelines] clouds ready after` line follows when it lands.
        let sum: f32 = timings.iter().map(|(_, s)| *s).sum();
        let per_pso: Vec<String> = timings
            .iter()
            .map(|(label, s)| format!("{} {s:.2}s", short_pso_label(label)))
            .collect();
        log::info!(
            "[Pipelines] {} PSOs compiled in {:.1}s wall ({:.1}s serial sum): {}",
            timings.len(),
            t_all.elapsed().as_secs_f32(),
            sum,
            per_pso.join(", ")
        );
        if background_clouds.is_some() {
            log::info!(
                "[Pipelines] the 2 cloud PSOs (Cloud Transparent, Cloud Screen Temporal) are still \
                 compiling in the background; no clouds draw until they land"
            );
        }
        let clouds = match (background_clouds, inline_clouds) {
            (Some(waiting), _) => waiting,
            (None, Some(built)) => Deferred::installed(built),
            // CloudsWhen::Never: nothing built, nothing pending, never ready.
            (None, None) => Deferred::empty(),
        };
        (psos, clouds)
    }
}

/// Build one PSO and return it with its (label, wall seconds) so the
/// per-class compile cost is a logged reading. A plain function rather
/// than a closure so the scoped threads can call it without capturing
/// anything.
fn timed(
    label: &'static str,
    build: impl FnOnce(&'static str) -> wgpu::RenderPipeline,
) -> (wgpu::RenderPipeline, (&'static str, f32)) {
    let t = std::time::Instant::now();
    let pso = build(label);
    (pso, (label, t.elapsed().as_secs_f32()))
}

/// Stack for every thread that compiles a PSO: 64 MiB (2026-10-18). Found
/// that day: a release exe booted WITHOUT dxcompiler.dll + dxil.dll beside it
/// falls back to FXC, and after about ten minutes of FXC work the parallel
/// compile died with "thread '<unknown>' has overflowed its stack". A stack
/// overflow aborts the process, so the panic hook never saw it. The workers
/// had Rust's default 2 MiB. A bigger stack turned out NOT to be the fix for
/// that one: the culprit is the Cloud Transparent compile, which overflowed
/// at 64 MiB and at 1 GiB too, at the same point, so an FXC run no longer
/// builds the cloud pair (`fxc_clouds_requested`). The 64 MiB stays for every
/// compile thread as insurance for the deep-but-finite FXC compiles of the
/// others: on Windows Rust asks for it as a RESERVATION, so a thread commits
/// only what it touches, and the calling (main) thread compiles nothing. With
/// DXC (the normal case: release zips bundle it and the archives sit beside
/// it) nothing changes.
pub(super) const COMPILE_STACK_BYTES: usize = 64 * 1024 * 1024;

/// `HUMANITY_FXC_CLOUDS=1`: compile the two cloud PSOs even when this
/// process compiles shaders with FXC (no DXC dlls beside the exe). Without it
/// an FXC run leaves the clouds OFF, because FXC cannot compile the cloud
/// march: measured 2026-10-18, the Cloud Transparent compile overflowed its
/// thread's stack about 8.4 minutes in, at 64 MiB and again at 1 GiB, at
/// the same moment both times, so a bigger stack is not the fix (the 18
/// other PSOs and the first frame were fine). The overflow aborts the
/// process mid-play. A dev knob for retrying the FXC path after a shader or
/// compiler change.
fn fxc_clouds_requested() -> bool {
    std::env::var_os("HUMANITY_FXC_CLOUDS").is_some_and(|v| v == "1")
}

/// Spawn one scoped PSO compile thread, named after its PSO and with the
/// large compile stack (`COMPILE_STACK_BYTES`). Every compile in this file
/// goes through here, and the six screen passes of world_build.rs
/// `EffectPasses`; `std::thread::Scope::spawn` would give it 2 MiB.
pub(super) fn spawn_compile<'scope, 'env, T, F>(
    s: &'scope std::thread::Scope<'scope, 'env>,
    name: &str,
    f: F,
) -> std::thread::ScopedJoinHandle<'scope, T>
where
    F: FnOnce() -> T + Send + 'scope,
    T: Send + 'scope,
{
    std::thread::Builder::new()
        .name(format!("pso: {name}"))
        .stack_size(COMPILE_STACK_BYTES)
        // Below normal while the world is prepared beside the pages (renderer/world_build.rs).
        .spawn_scoped(s, move || {
            super::world_build::build_thread();
            f()
        })
        .unwrap_or_else(|e| panic!("could not start the compile thread for {name}: {e}"))
}

/// Run the calling thread one step above normal priority, for the background
/// cloud PSO compiles only (2026-10-18). Measured on the boot rig: at normal
/// priority the pair took 15.9 s instead of the 9 s it took inside the
/// startup scope, because once nothing waited for it it shared the cores
/// with the cloud-noise bake's twelve threads, the planet bakes and the first
/// frames of the world, and the clouds appeared about 6 s after the world
/// did. One step up (THREAD_PRIORITY_ABOVE_NORMAL) gives these two threads
/// their two cores whenever they are runnable and leaves the other ten to
/// everything else. A Windows call; a no-op elsewhere, and a failure to set it
/// only means the compile shares the cores as before.
fn raise_this_threads_priority() {
    // Not while a worker prepares the world beside a drawing frame: the frame's thread wins then
    // (renderer/world_build.rs; spawn_compile already put this thread below normal).
    if super::world_build::polite() {
        return;
    }
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(thread: isize, priority: i32) -> i32;
        }
        const THREAD_PRIORITY_ABOVE_NORMAL: i32 = 1;
        // SAFETY: GetCurrentThread returns a pseudo-handle for the calling
        // thread that needs no closing, and SetThreadPriority only reads it.
        unsafe {
            SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        }
    }
}

/// A PSO label without the "PBR-lite " prefix and " Pipeline" suffix, for
/// the compile-time log line ("Surface Render", "Sun Shadow Alpha").
fn short_pso_label(label: &str) -> &str {
    label
        .strip_prefix("PBR-lite ")
        .unwrap_or(label)
        .strip_suffix(" Pipeline")
        .unwrap_or(label)
}

/// Every PSO `build_all_pipelines` compiles from the megashader in its own
/// scope, by name: all of them but the two cloud PSOs (`CloudPsos`), which
/// travel separately because they may still be compiling when this set is
/// done. A named struct rather than a twenty-element tuple so `new` and
/// `recreate_pipelines` cannot pair a fresh PSO with the wrong slot: a tuple
/// of twenty identical types would let the water overlay land in the
/// surface overlay's field with no error anywhere, and the sea would then
/// draw through a pipeline whose entry has no ocean code.
///
/// The first fourteen are registry PSOs (the fifteenth, the cloud
/// shell's, is in `CloudPsos`); the next five are cloud fullscreen PSOs (the
/// sixth, the screen march, is in `CloudPsos`) and the last is the emission
/// pass, those six registry-EXEMPT (their `fs_cloud_*` / `fs_emission_pass`
/// entries are no class entry) but compiled from the same module in the
/// same parallel scope, because a PSO compile is a PSO compile and the
/// scheduler does not care which list a label came from. See the boot-cost
/// note on `build_all_pipelines` for why they stopped being serial.
struct MegashaderPsos {
    surface_render: wgpu::RenderPipeline,
    surface_transparent: wgpu::RenderPipeline,
    surface_overlay: wgpu::RenderPipeline,
    terrain_render: wgpu::RenderPipeline,
    vegetation_render: wgpu::RenderPipeline,
    grass_render: wgpu::RenderPipeline,
    grass_depth: wgpu::RenderPipeline,
    solid_depth: wgpu::RenderPipeline,
    solid_render: wgpu::RenderPipeline,
    paved_render: wgpu::RenderPipeline,
    solid_plants: wgpu::RenderPipeline,
    people_render: wgpu::RenderPipeline,
    people_transparent: wgpu::RenderPipeline,
    hair_depth: wgpu::RenderPipeline,
    water_transparent: wgpu::RenderPipeline,
    water_overlay: wgpu::RenderPipeline,
    shell_transparent: wgpu::RenderPipeline,
    shadow: wgpu::RenderPipeline,
    shadow_alpha: wgpu::RenderPipeline,
    patch_render: wgpu::RenderPipeline,
    patch_shadow: wgpu::RenderPipeline,
    cloud_light_bake: wgpu::RenderPipeline,
    cloud_shade: wgpu::RenderPipeline,
    cloud_profile_bake: wgpu::RenderPipeline,
    cloud_profile_mip: wgpu::RenderPipeline,
    cloud_profile_calib: wgpu::RenderPipeline,
    cloud_profile_calib_reduce: wgpu::RenderPipeline,
    /// The fullscreen additive emission pass (registry-exempt, 2026-09-27).
    emission_pass: wgpu::RenderPipeline,
    /// The fullscreen additive reflections pass (registry-exempt, 2026-12-22).
    reflect: wgpu::RenderPipeline,
}

/// When `build_all_pipelines` builds the two cloud PSOs (`CloudPsos`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CloudsWhen {
    /// On a background thread started beside the scope; the frame draws no
    /// clouds until `Pipeline::poll_clouds` installs them (the boot).
    Background,
    /// Inside the scope, with everything else (a hot reload, which must not
    /// return before every PSO is the new module's; and builds without
    /// threads).
    Inline,
    /// Not at all: this process compiles shaders with FXC, which cannot
    /// compile the cloud march (see `fxc_clouds_requested`). The frame
    /// draws no clouds for the whole run, and says so once in game.log.
    Never,
}

/// One variant of the PSOs `Pipeline` itself builds from `ATLAS_TWINS` (the skinned surface twin is
/// the skinning path's own, renderer/skinning.rs), compiled on the variant thread
/// (`Pipeline::spawn_atlas_twins`), with how long it took.
struct AtlasTwins {
    surface_render: wgpu::RenderPipeline,
    solid_render: wgpu::RenderPipeline,
    paved_render: wgpu::RenderPipeline,
    solid_plants: wgpu::RenderPipeline,
    surface_transparent: wgpu::RenderPipeline,
    surface_overlay: wgpu::RenderPipeline,
    terrain_render: wgpu::RenderPipeline,
    vegetation_render: wgpu::RenderPipeline,
    grass_render: wgpu::RenderPipeline,
    people_render: wgpu::RenderPipeline,
    people_transparent: wgpu::RenderPipeline,
    patch_render: wgpu::RenderPipeline,
    wall_s: f32,
}

/// THE SHADOW ATLAS TWINS (shadows rung 1b, 2026-11-12, docs/design/local-light-shadows.md section 9):
/// every registered PSO that keeps `HAS_SHADOW_ATLAS` live, beside the label of its twin with the
/// atlas compiled OUT, which the renderer installs while Room light shadows is Off (`Pipeline::
/// want_shadow_atlas`). A twin is its row's PSO in every other respect: `pso_row` answers a twin's
/// label with its base row, and `pso_constants` adds the one switch. Pinned to the registry by
/// `every_atlas_live_pso_has_a_twin_and_only_those`.
pub const ATLAS_TWINS: &[(&str, &str)] = &[
    ("PBR-lite Surface Render Pipeline", "PBR-lite Surface Render Pipeline (no shadow atlas)"),
    ("PBR-lite Surface Transparent Pipeline", "PBR-lite Surface Transparent Pipeline (no shadow atlas)"),
    ("PBR-lite Surface Overlay Pipeline", "PBR-lite Surface Overlay Pipeline (no shadow atlas)"),
    ("PBR-lite Terrain Render Pipeline", "PBR-lite Terrain Render Pipeline (no shadow atlas)"),
    ("PBR-lite Vegetation Render Pipeline", "PBR-lite Vegetation Render Pipeline (no shadow atlas)"),
    ("PBR-lite Grass Render Pipeline", "PBR-lite Grass Render Pipeline (no shadow atlas)"),
    ("PBR-lite People Render Pipeline", "PBR-lite People Render Pipeline (no shadow atlas)"),
    ("PBR-lite People Transparent Pipeline", "PBR-lite People Transparent Pipeline (no shadow atlas)"),
    ("Patch Batch Render Pipeline", "Patch Batch Render Pipeline (no shadow atlas)"),
    ("PBR-lite Skinned Surface Render Pipeline", "PBR-lite Skinned Surface Render Pipeline (no shadow atlas)"),
    ("PBR-lite Single Hairs Render Pipeline", "PBR-lite Single Hairs Render Pipeline (no shadow atlas)"),
];

/// The label to build for `label` in the variant `atlas`: itself with the atlas compiled in, its twin
/// (`ATLAS_TWINS`) without. Panics for a label with no twin asked for without the atlas: a PSO that
/// never reads the atlas has no second variant to build.
pub fn atlas_label(label: &'static str, atlas: bool) -> &'static str {
    if atlas {
        return label;
    }
    ATLAS_TWINS
        .iter()
        .find(|(base, _)| *base == label)
        .map(|(_, twin)| *twin)
        .unwrap_or_else(|| panic!("PSO {label:?} has no shadow atlas twin (ATLAS_TWINS, src/renderer/pipeline.rs)"))
}

/// What `Pipeline::want_shadow_atlas` does about the variant this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtlasStep {
    /// The PSOs in place are the wanted variant and nothing is building, or the wanted variant is
    /// already building.
    Nothing,
    /// The PSOs in place are the wanted variant again (the level went back) while the other one is
    /// still building: drop that build.
    Cancel,
    /// Start building this variant (replacing any build of the other).
    Build(bool),
}

/// The variant decision, pure so it is tested without a GPU: `compiled` is the variant in place,
/// `want` the one the level asks for, `building` the variant a background build is making, if any.
pub fn atlas_step(compiled: bool, want: bool, building: Option<bool>) -> AtlasStep {
    match (want == compiled, building) {
        (true, None) => AtlasStep::Nothing,
        (true, Some(_)) => AtlasStep::Cancel,
        (false, Some(b)) if b == want => AtlasStep::Nothing,
        (false, _) => AtlasStep::Build(want),
    }
}

/// A class PSO's fixed-function state: (blend, cull, depth write).
type PsoState = (wgpu::BlendState, Option<wgpu::Face>, bool);
/// REPLACE blend, back-face cull, depth write.
const OPAQUE_STATE: PsoState = (wgpu::BlendState::REPLACE, Some(wgpu::Face::Back), true);
/// Alpha blend, double-sided, depth test, no write.
const TRANSPARENT_STATE: PsoState = (wgpu::BlendState::ALPHA_BLENDING, None, false);
/// Alpha blend, double-sided, depth WRITE.
const OVERLAY_STATE: PsoState = (wgpu::BlendState::ALPHA_BLENDING, None, true);
/// The atmosphere shells' state (2026-10-21): PREMULTIPLIED alpha blend,
/// double-sided, depth test, no write. The air lets the Moon show through it
/// with its own transmittance while still hiding the stars, so a pixel on the
/// Moon's disc delivers the sky's light in front of it at a LOWER coverage
/// than the sky beside it; the straight blend's divide-and-clamp could not
/// carry that (30-atmosphere.wgsl, the end of atmosphere_scattering; fs_shell
/// premultiplies the fallback dome).
const SHELL_TRANSPARENT_STATE: PsoState = (wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING, None, false);

// ── SHADER PERMUTATIONS (increment P1 of the frame-cost arc,
//    docs/design/frame-cost-arc.md section 1) ──
//
// Every PSO in `build_all_pipelines` compiles the ONE megashader module, and
// the material dispatch (90-fragment-main.wgsl) reaches three heavyweight
// early-return branches: the atmosphere integrator (type 14), the
// volumetric cloud march (type 15) and the ocean shell (type 16). A branch a
// pipeline can never take still costs it. The cloud march declares
// per-invocation `var<private>` tables (2.9 KB of zero-initialised,
// dynamically indexed storage in 41-cloud-bodies.wgsl), and the backend must
// materialise that frame for EVERY fragment of every pipeline whose entry
// point can reach it: terrain patches included, which never draw a shell.
// Phase A of P1 measured that reach directly (numbers in the design doc).
//
// The fix is the industry-standard one (Unreal calls them material
// permutations, Unity shader variants): WGSL `override` switches declared in
// assets/shaders/pbr/05-overrides.wgsl guard the three dispatch sites, and
// each PSO is compiled with the switches its material class needs through
// `wgpu::PipelineCompilationOptions::constants`. Naga substitutes the values
// before the backend ever sees the source, so a switched-off branch reaches
// DXC as `if (false && ...)` and is folded away together with everything
// only it referenced. One authored source, no duplicated shader text.
//
// Since increment P3 the module also has one fragment ENTRY per material
// class (`ShaderClass::fragment_entry`), and each PSO compiles only the
// entry of the class it draws, so the split is structural as well as
// switched: a surface PSO's DXIL never contains the terrain block, a
// terrain PSO's never contains the vegetation family, and the three
// switches guard their dispatches inside their own class entries.
//
// THIS TABLE IS THE REGISTRY, and its scope is exact: EVERY PSO WHOSE
// FRAGMENT ENTRY IS A CLASS ENTRY OR `fs_shadow` (or that has no fragment
// stage but compiles the megashader's vertex stage: the depth-only shadow
// PSO). A builder asks `pso_constants(label)` for its map and
// `pso_fragment_entry(label)` for its entry; an unregistered label panics at
// boot, so a new PSO must declare its row here; and `permutation_tests`
// below pins the table against the shader source, so nobody can re-enable a
// branch on the terrain PSOs, switch one off on a pipeline that draws
// through it, or compile a class's PSO from another class's entry, without
// a red test.
//
// EXEMPT, by fragment entry name: the seven cloud fullscreen PSOs
// (`fs_cloud_screen`, `fs_cloud_light_bake`, `fs_cloud_shade`, `fs_cloud_profile_bake`,
// `fs_cloud_profile_mip`, `fs_cloud_profile_calib`,
// `fs_cloud_profile_calib_reduce`, all built through
// `build_cloud_fullscreen_pipeline`). They compile the same megashader
// module, but their entries are no class entry and reach no material
// dispatch (so no shell branch to switch off), and the cloud march is the
// program they exist to run, so a permutation would have nothing to remove.
// And the emission pass (`fs_emission_pass`, built by
// `build_additive_pass_pipeline`, 2026-09-27): the aurora above the cloud
// deck, a fullscreen additive pass that calls aurora_emission and no class
// dispatch; and the reflections pass (`fs_reflect`, the same builder,
// 2026-12-22), which reads what the class entries left. The test `every_megashader_pso_builder_asks_the_registry` lists
// them by name and fails on any other fragment entry compiled without the
// registry's map.

/// The three branch switches, by the exact `override` name the shader
/// declares (05-overrides.wgsl). A pipeline-constant key is the identifier
/// string when the declaration carries no `@id`.
pub const BRANCH_ATMOSPHERE: &str = "HAS_ATMOSPHERE_BRANCH";
pub const BRANCH_CLOUD: &str = "HAS_CLOUD_BRANCH";
pub const BRANCH_OCEAN: &str = "HAS_OCEAN_BRANCH";

/// The three SHELL switches, in declaration order. Each guards one shell
/// dispatch inside one class entry and is live in exactly one class.
pub const ALL_BRANCH_SWITCHES: &[&str] = &[BRANCH_ATMOSPHERE, BRANCH_CLOUD, BRANCH_OCEAN];

/// Room GI (rung 1, 2026-09-27, docs/design/room-gi.md): the per-room probe
/// sample in frag_tail's indirect term. A FEATURE switch, a second kind: it
/// guards a block in the SHARED tail rather than a dispatch in one class
/// entry, so it can be live in more than one class. It is live in exactly the
/// classes that draw the insides of rooms (surface: walls, floors, props,
/// machines, glass; vegetation: the garden's plants; grass, whose lawns lie up to its doors) and compiled out of the
/// terrain, water, shell and cloud pipelines, which never draw a fragment in a
/// room. The guard is `if (HAS_ROOM_GI && ...)`, switch first, like every other.
pub const FEATURE_ROOM_GI: &str = "HAS_ROOM_GI";

/// The floors between storeys (ship homes increment 7, lane L): a solid floor
/// slab keeps lamp light and sunlight on its own side. A FEATURE switch with
/// TWO guards, both on the room GI table's slab rows: the light loop in
/// frag_tail (each light's run of slabs, after its range reject) and
/// `sun_shadow_offset` (the sun against every slab, ahead of the shadow map,
/// so the tail's sun term and every in-entry `sun_shadow` call are blocked
/// alike). Live in the same classes as room GI, the ones that draw a home's
/// inside, and compiled out of the terrain, water, shell and cloud pipelines.
pub const FEATURE_SLAB_OCCLUSION: &str = "HAS_SLAB_OCCLUSION";

/// The room's ambient colour (2026-10-21, docs/design/room-gi.md): one colour
/// per room from its own lamps and windows, one texel of the probe atlas's
/// last row, in frag_tail's indirect term. A FEATURE switch with one guard in
/// frag_tail, inside room GI's block; live in the same classes as room GI and
/// compiled out of the terrain, water, shell and cloud pipelines.
pub const FEATURE_ROOM_AMBIENT: &str = "HAS_ROOM_AMBIENT";

/// The shadow atlas (2026-11-10, renderer/local_shadows.rs, docs/design/local-light-shadows.md):
/// the room lights' shadows and the near sun view. A FEATURE switch with TWO guards: the light loop
/// in frag_tail (a shadowed light's visibility, after its attenuation) and `sun_shadow_offset` (the
/// near sun view, multiplied into every sun term after the far map). Live in the classes that draw a
/// home's inside (surface, vegetation, grass) AND the terrain, because the near sun view is how a person or
/// a hut shades the ground under them; compiled out of the water, shell and cloud pipelines.
pub const FEATURE_SHADOW_ATLAS: &str = "HAS_SHADOW_ATLAS";

/// What a model with its own metal and gloss reflects (material type 30, 2026-12-22, 86-shiny.wgsl):
/// its room, and the shape of the room's lamps. A FEATURE switch with TWO guards in frag_tail, the
/// light loop's and the indirect term's, both also behind `g_shiny`, which only type 30 sets. Live
/// in the surface pipelines alone, the class that draws such a model.
pub const FEATURE_ROOM_SPECULAR: &str = "HAS_ROOM_SPECULAR";

/// Skin, cloth, clear coats, eyes and hair (2026-12-23, renderer/surface_finishes.rs, 88-surface-finishes.wgsl). A FEATURE switch
/// whose guards in the shared fragment code all also ask the material whether it has a finish (hair always has). Live in the
/// surface pipelines alone, the class that draws people and what they wear.
pub const FEATURE_FINISHES: &str = "HAS_FINISHES";

/// Every feature switch (see `FEATURE_ROOM_GI`, `FEATURE_SLAB_OCCLUSION`, `FEATURE_ROOM_AMBIENT`,
/// `FEATURE_SHADOW_ATLAS`, `FEATURE_ROOM_SPECULAR`, `FEATURE_FINISHES`), in declaration order.
pub const ALL_FEATURE_SWITCHES: &[&str] =
    &[FEATURE_ROOM_GI, FEATURE_SLAB_OCCLUSION, FEATURE_ROOM_AMBIENT, FEATURE_SHADOW_ATLAS, FEATURE_ROOM_SPECULAR, FEATURE_FINISHES];

/// Whether a surface or a plant may leave a dot out (2026-12-25). It belongs to no class, so it is in none of the lists: every PSO keeps it
/// on but the solid ones (`SOLID`), each another's own with this one switch off.
pub const HOLES: &str = "HAS_HOLES";
/// Whether a surface can have the streets' stones, lines, paint and drawings on it (2026-12-26, 87-path-stones.wgsl). Like `HOLES` it belongs
/// to no class: one PSO alone keeps it (`PAVED`), for the grounds a street can lie on (`Material::paved`). In every surface's shader it cost
/// the whole of a picture, walls, chairs and leaves, far more than the streets themselves.
pub const PAVING: &str = "HAS_PAVING";
const SURFACE: &str = "PBR-lite Surface Render Pipeline";
const PLANTS: &str = "PBR-lite Vegetation Render Pipeline";
/// The PSOs for what leaves no dot out (`is_solid`): each with the one it is made of, its own name, and its name without the
/// shadow atlas.
const SOLID: [(&str, &str, &str); 2] = [
    (SURFACE, "PBR-lite Solid Render Pipeline", "PBR-lite Solid Render Pipeline (no shadow atlas)"),
    (PLANTS, "PBR-lite Solid Plants Pipeline", "PBR-lite Solid Plants Pipeline (no shadow atlas)"),
];

/// The PSO for the grounds streets lie on: the solid surface's, and the only one with `PAVING`; without the shadow atlas too.
const PAVED: (&str, &str, &str) = (SURFACE, "PBR-lite Paved Render Pipeline", "PBR-lite Paved Render Pipeline (no shadow atlas)");

fn paved_label(atlas: bool) -> &'static str {
    if atlas { PAVED.1 } else { PAVED.2 }
}

fn is_paved(label: &str) -> bool {
    label == PAVED.1 || label == PAVED.2
}

/// The label of the solid PSO made of `of`, with the shadow atlas compiled in or out.
fn solid_label(of: &str, atlas: bool) -> &'static str {
    let (_, with, without) = SOLID.iter().find(|s| s.0 == of).expect("a PSO that has a solid one");
    if atlas { *with } else { *without }
}

/// The PSO a solid one is made of, None for any other label.
fn made_of(label: &str) -> Option<&'static str> {
    SOLID.iter().chain([&PAVED]).find(|s| label == s.1 || label == s.2).map(|s| atlas_label(s.0, label == s.1))
}

/// The same; any other label is its own.
fn with_holes(label: &str) -> &str {
    made_of(label).unwrap_or(label)
}

/// Every switch the megashader declares: `ALL_SWITCHES`, `HOLES` and `PAVING`.
pub fn every_switch() -> impl Iterator<Item = &'static str> {
    ALL_SWITCHES.iter().copied().chain([HOLES, PAVING])
}

/// Every switch of a class, in declaration order: the shell
/// switches, then the feature switches. The permutation tests and
/// `shader_loader::validate_wgsl` require each one to exist with a `= true`
/// default, so every pipeline that does NOT name a switch keeps its code.
pub const ALL_SWITCHES: &[&str] = &[
    BRANCH_ATMOSPHERE,
    BRANCH_CLOUD,
    BRANCH_OCEAN,
    FEATURE_ROOM_GI,
    FEATURE_SLAB_OCCLUSION,
    FEATURE_ROOM_AMBIENT,
    FEATURE_SHADOW_ATLAS,
    FEATURE_ROOM_SPECULAR,
    FEATURE_FINISHES,
];

/// The fragment entry of the two alpha-cutout sun-shadow PSOs: ONE union
/// twin of the class entries' cutout discards (pinned to them by
/// `shadow_cutout_tests`), shared by every class because it carries no
/// heavyweight storage and the shadow pass has no class routing.
pub const SHADOW_FRAGMENT_ENTRY: &str = "fs_shadow";

/// The PSO that draws a lawn's blades for their depth alone, its entry, and how much farther off than they are it puts them:
/// depth is reversed, so less is farther, and this many of its last bits are a hundredth of a percent of the distance, 5 mm at
/// 50 m. Enough that the same blade drawn again for its colour is always the nearer, though the two are compiled apart.
pub const GRASS_DEPTH: &str = "PBR-lite Grass Depth Pipeline";
pub const GRASS_DEPTH_ENTRY: &str = "fs_grass_depth";
const GRASS_BIAS: i32 = -1000;
/// The PSO that draws a solid thing for its depth alone, as much farther off, with no fragment stage at all.
pub const SOLID_DEPTH: &str = "PBR-lite Solid Depth Pipeline";

/// The PSO that draws hair's strips and cards for their depth alone, its entry, and how much farther off than they are it puts
/// them (as `GRASS_BIAS`): a tenth of a millimetre at a metre, less than lies between two strips.
pub const HAIR_DEPTH: &str = "PBR-lite Hair Depth Pipeline";
pub const HAIR_DEPTH_ENTRY: &str = "fs_hair_depth";
const HAIR_BIAS: i32 = -1000;

// ── MATERIAL CLASSES (increment P2 of the frame-cost arc, six since P3, seven with the grass) ──
//
// P1 proved the floor sits under EVERY PSO that compiles a fragment with the
// cloud branch reachable: the Sahara's atmosphere shell, drawn through the
// classic transparent PSO, fell from 10.44 to 0.19 ms the moment cloud_layer
// was unreachable, and the screens den's interior walls were paying the
// same floor through the opaque PSO. So the material type space is cut into
// CLASSES, each class gets pipelines compiled from exactly the code its
// materials dispatch to (its own entry, with the switches it keeps), and the
// draw loops pick the pipeline by the class of the material in hand
// (`shader_class`, `Pipeline::opaque_for`, `transparent_for`,
// `overlay_for`). The atmosphere shell no longer shares a program with the
// cloud march; an interior wall no longer shares one with anything.

/// Which fragment ENTRY (and so which family of programs) a material draws
/// with. The classes are defined by the type tests in the entries of
/// 90-fragment-main.wgsl and nothing else: `shader_class` is pinned to them
/// by `shader_class_is_pinned_to_the_class_entries`, so the classifier cannot
/// drift from the WGSL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShaderClass {
    /// The plain surfaces: the procedural surfaces 0..11, the Sun 17 (its
    /// photosphere and corona), gas giant bands 18, textured meshes 19, screens 24, and the
    /// default look for any type nothing else claims. Entry `fs_surface`.
    /// Its pipelines fold all three shell branches away.
    Surface,
    /// The planet surface, type 12: terrain patches, the sprite tree cards
    /// baked into them, the far canopy sheet and orbital water. Entry
    /// `fs_terrain`, the only entry that carries the ground detail stack.
    Terrain,
    /// The vegetation family: 20 procedural plant, 21 cluster card, 22
    /// baked bark. Entry `fs_vegetation`.
    Vegetation,
    /// Blades of grass, type 23: the planet's sward and the ship's lawns.
    /// Entry `fs_grass`, the only one that never drops a pixel.
    Grass,
    /// The ocean shell, type 16 (`ocean_shell`). Entry `fs_water`, the only
    /// one that keeps `HAS_OCEAN_BRANCH`.
    Water,
    /// The atmosphere shells: 13 the Fresnel fallback, 14 the scattering
    /// atmosphere (`atmosphere_scattering`). Entry `fs_shell`, the only one
    /// that keeps `HAS_ATMOSPHERE_BRANCH`.
    Shell,
    /// The cloud shell, type 15 (`cloud_layer`), alone: the one class whose
    /// fragments genuinely run the march, so the only pipeline that pays
    /// for the march's per-invocation tables. Entry `fs_cloud`.
    Cloud,
    /// People: skin, eyes and clothes 25, hair 26. Entry `fs_people`, the
    /// only one that carries the finishes (88-surface-finishes.wgsl).
    People,
}

impl ShaderClass {
    /// Every class, in a fixed order (the `present` bookkeeping in the
    /// opaque draw loops indexes by this position).
    pub const ALL: [ShaderClass; 8] = [
        ShaderClass::Surface,
        ShaderClass::Terrain,
        ShaderClass::Vegetation,
        ShaderClass::Grass,
        ShaderClass::Water,
        ShaderClass::Shell,
        ShaderClass::Cloud,
        ShaderClass::People,
    ];

    /// The class's name as the PSO labels spell it ("PBR-lite Surface
    /// Render Pipeline").
    pub const fn name(self) -> &'static str {
        match self {
            ShaderClass::Surface => "Surface",
            ShaderClass::Terrain => "Terrain",
            ShaderClass::Vegetation => "Vegetation",
            ShaderClass::Grass => "Grass",
            ShaderClass::People => "People",
            ShaderClass::Water => "Water",
            ShaderClass::Shell => "Shell",
            ShaderClass::Cloud => "Cloud",
        }
    }

    /// The `@fragment` entry point in 90-fragment-main.wgsl that carries
    /// this class's material code (P3). A PSO of this class compiles this
    /// entry and no other, so its DXIL never holds another class's blocks.
    pub const fn fragment_entry(self) -> &'static str {
        match self {
            ShaderClass::Surface => "fs_surface",
            ShaderClass::Terrain => "fs_terrain",
            ShaderClass::Vegetation => "fs_vegetation",
            ShaderClass::Grass => "fs_grass",
            ShaderClass::People => "fs_people",
            ShaderClass::Water => "fs_water",
            ShaderClass::Shell => "fs_shell",
            ShaderClass::Cloud => "fs_cloud",
        }
    }

    /// The branch switches this class's pipelines keep ON, which since P3
    /// are exactly the switches its own entry guards a dispatch with (the
    /// other guards are not in the entry at all). Every switch appears in
    /// exactly one class's live set (pinned by the classifier test), so no
    /// two classes compile the same shell program.
    pub const fn live_branches(self) -> &'static [&'static str] {
        match self {
            ShaderClass::Surface | ShaderClass::Terrain | ShaderClass::Vegetation | ShaderClass::Grass | ShaderClass::People => &[],
            ShaderClass::Water => &[BRANCH_OCEAN],
            ShaderClass::Shell => &[BRANCH_ATMOSPHERE],
            ShaderClass::Cloud => &[BRANCH_CLOUD],
        }
    }

    /// The FEATURE switches this class's pipelines keep ON (frag_tail reads
    /// them, so every class compiles the guard and each class's permutation
    /// decides whether it folds away). Room GI and the floors between storeys
    /// live in the classes that draw room interiors.
    pub const fn live_features(self) -> &'static [&'static str] {
        match self {
            ShaderClass::Surface => &[FEATURE_ROOM_GI, FEATURE_SLAB_OCCLUSION, FEATURE_ROOM_AMBIENT, FEATURE_SHADOW_ATLAS, FEATURE_ROOM_SPECULAR],
            // All but the glossy models' switch: a coat's gloss is the finishes' own.
            ShaderClass::People => &[FEATURE_ROOM_GI, FEATURE_SLAB_OCCLUSION, FEATURE_ROOM_AMBIENT, FEATURE_SHADOW_ATLAS, FEATURE_FINISHES],
            ShaderClass::Vegetation | ShaderClass::Grass => &[FEATURE_ROOM_GI, FEATURE_SLAB_OCCLUSION, FEATURE_ROOM_AMBIENT, FEATURE_SHADOW_ATLAS],
            // The near sun view shades the ground under a person or a hut (the shadow atlas).
            ShaderClass::Terrain => &[FEATURE_SHADOW_ATLAS],
            ShaderClass::Water | ShaderClass::Shell | ShaderClass::Cloud => &[],
        }
    }

    /// The complement of `live_branches` + `live_features` over
    /// `ALL_SWITCHES`: what `pso_constants` switches OFF for a pipeline of
    /// this class. Spelled out per class (rather than computed) so it can be
    /// a `const` the registry table below reads at compile time.
    pub const fn dead_branches(self) -> &'static [&'static str] {
        match self {
            ShaderClass::Surface => &[BRANCH_ATMOSPHERE, BRANCH_CLOUD, BRANCH_OCEAN, FEATURE_FINISHES],
            ShaderClass::People => &[BRANCH_ATMOSPHERE, BRANCH_CLOUD, BRANCH_OCEAN, FEATURE_ROOM_SPECULAR],
            ShaderClass::Vegetation | ShaderClass::Grass => &[BRANCH_ATMOSPHERE, BRANCH_CLOUD, BRANCH_OCEAN, FEATURE_ROOM_SPECULAR, FEATURE_FINISHES],
            ShaderClass::Terrain => &[
                BRANCH_ATMOSPHERE,
                BRANCH_CLOUD,
                BRANCH_OCEAN,
                FEATURE_ROOM_GI,
                FEATURE_SLAB_OCCLUSION,
                FEATURE_ROOM_AMBIENT,
                FEATURE_ROOM_SPECULAR,
                FEATURE_FINISHES,
            ],
            ShaderClass::Water => &[
                BRANCH_ATMOSPHERE,
                BRANCH_CLOUD,
                FEATURE_ROOM_GI,
                FEATURE_SLAB_OCCLUSION,
                FEATURE_ROOM_AMBIENT,
                FEATURE_SHADOW_ATLAS,
                FEATURE_ROOM_SPECULAR,
                FEATURE_FINISHES,
            ],
            ShaderClass::Shell => &[
                BRANCH_CLOUD,
                BRANCH_OCEAN,
                FEATURE_ROOM_GI,
                FEATURE_SLAB_OCCLUSION,
                FEATURE_ROOM_AMBIENT,
                FEATURE_SHADOW_ATLAS,
                FEATURE_ROOM_SPECULAR,
                FEATURE_FINISHES,
            ],
            ShaderClass::Cloud => &[
                BRANCH_ATMOSPHERE,
                BRANCH_OCEAN,
                FEATURE_ROOM_GI,
                FEATURE_SLAB_OCCLUSION,
                FEATURE_ROOM_AMBIENT,
                FEATURE_SHADOW_ATLAS,
                FEATURE_ROOM_SPECULAR,
                FEATURE_FINISHES,
            ],
        }
    }

    /// Whether materials of this class draw in the OPAQUE lists (and so
    /// have an opaque PSO, `Pipeline::opaque_for`). The shells, the clouds
    /// and the water are alpha-blended and ride the transparent lists only.
    pub const fn draws_opaque(self) -> bool {
        matches!(self, ShaderClass::Surface | ShaderClass::Terrain | ShaderClass::Vegetation | ShaderClass::Grass | ShaderClass::People)
    }
}

/// The order the opaque draw loops walk the classes present in a list (one
/// pass per class, `Renderer::draw_opaque_objects`). Within a class the
/// list order is kept (the lists are built roughly front to back and the
/// terrain patches are sorted so), and across classes the cheap fragments
/// go first so the expensive ones behind them are z-rejected: a wall or a
/// tree in front of a planet body saves that body's terrain fragment.
/// Opaque draws with depth test and write resolve to the same image in any
/// order, so this is a cost choice, not a correctness one.
/// People go first: they are small and stand in front of what is round them.
pub const OPAQUE_CLASS_ORDER: [ShaderClass; 5] =
    [ShaderClass::People, ShaderClass::Surface, ShaderClass::Vegetation, ShaderClass::Grass, ShaderClass::Terrain];

/// Whether an opaque thing of this material type is a surface or a plant that leaves no dot out, whatever it shows: none of the kinds whose
/// blocks in `fs_surface` and `fs_vegetation` come to a `discard` (the Sun, photographed leaves, a film, deep snow under a roof; a card of leaves), held to the
/// shader by `nothing_the_grass_reaches_drops_a_pixel`. One that comes or goes (`RenderObject::fade`) leaves dots out too: the caller asks for that.
pub fn is_solid(material_type: f32) -> bool {
    let has_holes = |kind: f32| (kind - 0.5..kind + 0.5).contains(&material_type);
    matches!(shader_class(material_type), ShaderClass::Surface | ShaderClass::Vegetation) && ![17.0, 19.0, 21.0, 27.0, 31.0].into_iter().any(has_holes)
}

/// The class of a material, from its `material.params.z` type value, using
/// the SAME half-open bands the class entries test (`>= 13.5 && < 14.5` is
/// type 14, and so on). Pure, so a draw loop can call it per object without
/// touching the renderer, and so the test can sweep the whole type space.
pub fn shader_class(material_type: f32) -> ShaderClass {
    let t = material_type;
    if t >= 11.5 && t < 12.5 {
        ShaderClass::Terrain
    } else if t >= 12.5 && t < 14.5 {
        ShaderClass::Shell
    } else if t >= 14.5 && t < 15.5 {
        ShaderClass::Cloud
    } else if t >= 15.5 && t < 16.5 {
        ShaderClass::Water
    } else if t >= 19.5 && t < 22.5 {
        ShaderClass::Vegetation
    } else if t >= 22.5 && t < 23.5 {
        ShaderClass::Grass
    } else if t >= 24.5 && t < 26.5 {
        ShaderClass::People
    } else {
        ShaderClass::Surface
    }
}

/// One row of the pipeline registry: a PSO by label, the material class it
/// serves (None for the two sun-shadow PSOs, which serve every caster), the
/// fragment entry it compiles (None for the depth-only shadow PSO) and the
/// branch switches compiled OUT of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PsoRow {
    pub label: &'static str,
    pub class: Option<ShaderClass>,
    pub fragment: Option<&'static str>,
    pub dead: &'static [&'static str],
}

/// A row for a colour PSO of `class`: its entry and its dead set come from
/// the class, so a row cannot pair a label with another class's entry.
const fn class_row(label: &'static str, class: ShaderClass) -> PsoRow {
    PsoRow { label, class: Some(class), fragment: Some(class.fragment_entry()), dead: class.dead_branches() }
}

/// A row for a sun-shadow PSO, or the grass's or hair's depth: no class (every caster draws with it), the
/// union `fs_shadow` entry (the grass's and hair's have their own) or none, every switch off (a no-op the row
/// states explicitly rather than leaving to a default).
const fn shadow_row(label: &'static str, fragment: Option<&'static str>) -> PsoRow {
    PsoRow { label, class: None, fragment, dead: ALL_SWITCHES }
}

/// THE REGISTRY: every PSO `build_all_pipelines` compiles from the
/// megashader, by label, with the class it serves, the fragment entry it
/// compiles and the switches folded out of it. One row per
/// (class, fixed-function state) the draw loops use, plus the grass's depth and the shadow
/// PSOs; the six cloud fullscreen PSOs are exempt (see the banner above)
/// and are deliberately absent.
///
/// Row by row:
/// - Surface: opaque (walls, floors, props, machines, planet bodies that
///   are not terrain, photoscanned trees), transparent (glass, holograms,
///   particles, the sun's core and halo) and overlay (the editor gizmos).
///   `fs_surface`, every shell switch off.
/// - Terrain: the classic opaque PSO (uniform-sphere planet bodies) and the
///   two terrain-batch PSOs below. `fs_terrain`, every shell switch off.
/// - Vegetation: opaque (near-tree parts, garden plants). `fs_vegetation`,
///   every shell switch off.
/// - Grass: opaque, `fs_grass`, every shell switch off; and a row of no
///   class for its depth alone (`GRASS_DEPTH`), whose entry writes nothing.
/// - The solid things' depth (`SOLID_DEPTH`): no class and no fragment stage.
/// - People: opaque (skin, eyes, clothes, hair), transparent (the fringe of
///   card hair), and further down the skinned bodies and single hairs;
///   `fs_people`, every shell switch off; and hair's depth alone (`HAIR_DEPTH`).
/// - Water: transparent and, while `water_depth_write` holds, overlay.
///   `fs_water` with the ocean branch kept.
/// - Shell: transparent (the atmosphere shells). `fs_shell` with the
///   atmosphere branch kept. No overlay row: nothing routes an atmosphere
///   through an overlay list.
/// - Cloud: transparent, the cloud shell and nothing else. `fs_cloud` with
///   the march kept.
/// - The two sun-shadow PSOs: no class, `fs_shadow` for the cutout variant
///   and no fragment stage for the depth-only one, every switch off as a
///   stated no-op (fs_shadow never reaches the shells and vs_main reads no
///   switch, so the water's vertex displacement is untouched).
/// - The two terrain-batch PSOs draw planet-surface patches only (type 12
///   plus the sprite cards baked into the same meshes), never a shell:
///   `fs_terrain` and `fs_shadow`, every switch off.
pub const PSO_REGISTRY: &[PsoRow] = &[
    class_row("PBR-lite Surface Render Pipeline", ShaderClass::Surface),
    class_row("PBR-lite Surface Transparent Pipeline", ShaderClass::Surface),
    class_row("PBR-lite Surface Overlay Pipeline", ShaderClass::Surface),
    class_row("PBR-lite Terrain Render Pipeline", ShaderClass::Terrain),
    class_row("PBR-lite Vegetation Render Pipeline", ShaderClass::Vegetation),
    class_row("PBR-lite Grass Render Pipeline", ShaderClass::Grass),
    shadow_row(GRASS_DEPTH, Some(GRASS_DEPTH_ENTRY)),
    shadow_row(SOLID_DEPTH, None),
    class_row("PBR-lite People Render Pipeline", ShaderClass::People),
    class_row("PBR-lite People Transparent Pipeline", ShaderClass::People),
    shadow_row(HAIR_DEPTH, Some(HAIR_DEPTH_ENTRY)),
    class_row("PBR-lite Water Transparent Pipeline", ShaderClass::Water),
    class_row("PBR-lite Water Overlay Pipeline", ShaderClass::Water),
    class_row("PBR-lite Shell Transparent Pipeline", ShaderClass::Shell),
    class_row("PBR-lite Cloud Transparent Pipeline", ShaderClass::Cloud),
    shadow_row("Sun Shadow Pipeline", None),
    shadow_row("Sun Shadow Alpha Pipeline", Some(SHADOW_FRAGMENT_ENTRY)),
    class_row("Patch Batch Render Pipeline", ShaderClass::Terrain),
    shadow_row("Patch Batch Shadow Pipeline", Some(SHADOW_FRAGMENT_ENTRY)),
    // Character animation rung 1 (2026-11-08, renderer/skinning.rs): middle-distance bodies,
    // skinned in the vertex shader (`vs_skinned`), shaded as the near ones are. Built on its own
    // background thread by `build_skinned_surface_pso`, not by `build_all_pipelines`.
    class_row("PBR-lite Skinned Surface Render Pipeline", ShaderClass::People),
    // The shadow atlas (2026-11-10, renderer/local_shadows.rs): the skinned bodies the scene list
    // does not hold (the middle tier, the first-person body's unfolded twin) drawn into the shadow
    // maps, depth only and with fs_shadow for the card hair. Built beside the skinned surface PSO.
    shadow_row("Skinned Shadow Pipeline", None),
    shadow_row("Skinned Shadow Alpha Pipeline", Some(SHADOW_FRAGMENT_ENTRY)),
    // Single hairs up close (2026-12-25, renderer/strands.rs): a depth-only pass with an entry of its own, which lies in
    // strands_vs.wgsl and not in the megashader, then people's shading.
    PsoRow { label: "Single Hairs Depth Pipeline", class: None, fragment: Some("fs_strand_depth"), dead: ALL_SWITCHES },
    class_row("PBR-lite Single Hairs Render Pipeline", ShaderClass::People),
];

/// The registry row for one PSO label. Panics on a label that is not in
/// `PSO_REGISTRY`: a pipeline built from the megashader without a declared
/// row is exactly the silent regression this registry exists to prevent,
/// and the panic lands at first boot, where the boot-verify rig catches it.
/// A shadow atlas twin's label (`ATLAS_TWINS`) answers with its base row.
pub fn pso_row(label: &str) -> &'static PsoRow {
    let label = with_holes(label);
    let base = twin_base(label).unwrap_or(label);
    PSO_REGISTRY.iter().find(|r| r.label == base).unwrap_or_else(|| {
        panic!(
            "PSO {label:?} is not in PSO_REGISTRY (src/renderer/pipeline.rs): declare which \
             class it serves, which fragment entry it compiles and which branches it \
             compiles out"
        )
    })
}

/// The base label of a shadow atlas twin (`ATLAS_TWINS`), or None for any other label.
fn twin_base(label: &str) -> Option<&'static str> {
    ATLAS_TWINS.iter().find(|(_, twin)| *twin == label).map(|(base, _)| *base)
}

/// The pipeline constants for one registered PSO: each dead branch's
/// switch set to 0.0 (wgpu carries every override value as an f64; naga maps
/// it onto a `bool` override as `value != 0.0`). Switches not named in the
/// list keep the shader's `= true` default. A shadow atlas twin's list is its
/// base row's plus `HAS_SHADOW_ATLAS` off. A list of (name, value) pairs, the
/// shape wgpu 25 takes them in (`PipelineCompilationOptions::constants`).
/// Panics on an unregistered label (see `pso_row`).
pub fn pso_constants(label: &str) -> Vec<(&'static str, f64)> {
    let mut list: Vec<(&'static str, f64)> = pso_row(label).dead.iter().map(|name| (*name, 0.0)).collect();
    if !is_paved(label) {
        list.push((PAVING, 0.0));
    }
    if twin_base(with_holes(label)).is_some() {
        list.push((FEATURE_SHADOW_ATLAS, 0.0));
    }
    if made_of(label).is_some() {
        list.push((HOLES, 0.0));
    }
    list
}

/// The fragment entry one registered PSO compiles: its class's entry, the
/// union `fs_shadow`, or None for the depth-only shadow PSO. The builders
/// take their entry from here rather than typing it, so a class's PSO can
/// never be compiled from another class's entry. Panics on an unregistered
/// label (see `pso_row`).
pub fn pso_fragment_entry(label: &str) -> Option<&'static str> {
    pso_row(label).fragment
}

/// Shared by the two test modules below: what the tests need from the ONE
/// assembled megashader source, read the same way the compiler reads it.
#[cfg(test)]
mod source_tests_support {
    /// `src` with every `//` comment blanked to spaces, BYTE for byte, so an
    /// offset into the result is the same offset into the original and a
    /// function named in prose can never be mistaken for a call to it. (WGSL
    /// and this file's builders have no string literals containing `//`.)
    pub fn code_only(src: &str) -> String {
        let mut out = String::with_capacity(src.len());
        for line in src.split_inclusive('\n') {
            let Some(at) = line.find("//") else {
                out.push_str(line);
                continue;
            };
            out.push_str(&line[..at]);
            let rest = &line[at..];
            let (body, newline) = match rest.strip_suffix("\r\n") {
                Some(b) => (b, "\r\n"),
                None => match rest.strip_suffix('\n') {
                    Some(b) => (b, "\n"),
                    None => (rest, ""),
                },
            };
            // One space per BYTE (a comment may hold multi-byte glyphs).
            out.push_str(&" ".repeat(body.len()));
            out.push_str(newline);
        }
        out
    }

    /// Byte offset of the `}` that closes the `{` at `open`.
    pub fn matching_brace(code: &str, open: usize) -> usize {
        let mut depth = 0usize;
        for (i, b) in code.bytes().enumerate().skip(open) {
            match b {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return i;
                    }
                }
                _ => {}
            }
        }
        panic!("unbalanced braces after byte {open}");
    }

    /// The byte range `[start, end)` of the BODY (inside the braces) of the
    /// function `name` in comment-blanked `code`, located by its `fn name(`
    /// signature. Panics if the function is not defined exactly once.
    pub fn function_body(code: &str, name: &str) -> (usize, usize) {
        let sig = format!("fn {name}(");
        let sites: Vec<usize> = code.match_indices(&sig).map(|(p, _)| p).collect();
        assert_eq!(sites.len(), 1, "expected exactly one definition of `{sig}`, found {}", sites.len());
        let open = sites[0] + code[sites[0]..].find('{').expect("a function body opens a brace");
        (open + 1, matching_brace(code, open))
    }

    /// 1-based line number of byte offset `at` in `text`, for messages.
    pub fn line_of(text: &str, at: usize) -> usize {
        text[..at].matches('\n').count() + 1
    }
}

/// The class entries <-> fs_shadow cutout mirror (v0.1106, per class since
/// P3).
///
/// A shader discard cannot be unit-tested from the CPU, so what IS testable
/// is that the entries and their shadow twin agree. Every check below reads
/// the ONE assembled megashader source and requires the same literal inside
/// the named class entry (or the shared prologue) and inside fs_shadow, so
/// changing a cutout threshold in one entry and forgetting the shadow twin
/// fails here instead of silently restoring the solid-board shadows this
/// pass removed. It also pins the DELIBERATE omission (the eye-distance card
/// discards must NOT appear in fs_shadow).
#[cfg(test)]
mod shadow_cutout_tests {
    use super::source_tests_support::{code_only, function_body, matching_brace};
    use super::super::shader_loader::assembled_pbr_source;
    use super::{ShaderClass, SHADOW_FRAGMENT_ENTRY};

    /// (class-entries side, fs_shadow side) of the assembled source.
    fn halves() -> (&'static str, &'static str) {
        let src = assembled_pbr_source();
        let at = src
            .find("fn fs_shadow")
            .expect("fs_shadow entry point missing from the megashader");
        (&src[..at], &src[at..])
    }

    /// The four cutouts, each identified by the exact expressions both sides
    /// must contain, and the function on the colour side that owns it: what
    /// the shared prologue leaves out for the LOD dither (every class runs it but
    /// the grass, which casts no shadow of its own), otherwise
    /// the one class entry whose material carries the cutout.
    const MIRRORED: &[(&str, &[&str])] = &[
        // 1. LOD crossfade dither, in the prologue the entries run first.
        (
            "dissolve",
            &[
                "let b = (f32(bayer_i) + 0.5) / 16.0;",
                "if (b >= lod_fade) { discard; }",
                "if (b < -lod_fade) { discard; }",
            ],
        ),
        // 2. Type 19 photoscanned foliage: a surface.
        (
            "fs_surface",
            &["material_type >= 18.5 && material_type < 19.5", "if (mesh_tex.a < 0.35) {"],
        ),
        // 3. Type 21 baked cluster card: vegetation.
        (
            "fs_vegetation",
            &["material_type >= 20.5 && material_type < 21.5", "if (cc_tex.a < 0.5) {"],
        ),
        // 4. Type 12 sprite tree card (6x8 atlas grid + resident bit): terrain.
        (
            "fs_terrain",
            &[
                "let pw_bits_card = u32(round(max(material.params.w, 0.0)));",
                "if ((pw_bits_card & 4u) != 0u) {",
                "(f32(tile % 6u) + u01) / 6.0,",
                "(f32(tile / 6u) + (1.0 - v01)) / 8.0,",
                "if (spr.a < 0.5) {",
            ],
        ),
    ];

    #[test]
    fn fs_shadow_mirrors_the_class_entry_cutouts() {
        let (colour, shadow) = halves();
        let code = code_only(colour);
        for (owner, needles) in MIRRORED {
            let (start, end) = function_body(&code, owner);
            let body = &colour[start..end];
            for needle in *needles {
                assert!(
                    body.contains(needle),
                    "{owner} no longer contains {needle:?} - if the cutout moved to another \
                     entry or changed, update fs_shadow and this table in the SAME edit"
                );
                assert!(
                    shadow.contains(needle),
                    "fs_shadow is missing the {owner} cutout {needle:?} - a \
                     mostly-transparent caster will cast a solid board again"
                );
            }
        }
        // The owners named above are the shared prologue and real class
        // entries, so a renamed entry cannot leave a needle unowned.
        for (owner, _) in MIRRORED {
            assert!(
                *owner == "dissolve" || ShaderClass::ALL.iter().any(|c| c.fragment_entry() == *owner),
                "{owner} is neither the prologue's nor a class entry"
            );
        }
        let (start, end) = function_body(&code, "frag_prologue");
        assert!(code[start..end].contains("dissolve(in);"), "the prologue leaves nothing out any more");
    }

    /// NOT ONE PIXEL OF GRASS IS DROPPED (2026-12-25): nothing `fs_grass` reaches, however far down, discards, so the card can
    /// leave out a hidden blade before it is lit. Every other opaque entry does reach one, or this test sees nothing.
    /// Seen red (2026-12-26) with the snow under a roof left out in the shared end: "a function the grass reaches drops pixels", "frag_tail"
    #[test]
    fn nothing_the_grass_reaches_drops_a_pixel() {
        let code = code_only(assembled_pbr_source());
        // Every function of the megashader and what it calls.
        let names: Vec<&str> = code.match_indices("fn ").filter(|(p, _)| *p == 0 || !code.as_bytes()[p - 1].is_ascii_alphanumeric()).filter_map(|(p, _)| code[p + 3..].split('(').next()).filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).collect();
        let drops = |code: &str, entry: &str| {
            let (mut seen, mut left) = (std::collections::BTreeSet::new(), vec![entry.to_string()]);
            while let Some(name) = left.pop() {
                if !seen.insert(name.clone()) {
                    continue;
                }
                let (start, end) = function_body(code, &name);
                let words: std::collections::BTreeSet<&str> = code[start..end].split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).collect();
                if words.contains("discard") {
                    return Some(name);
                }
                left.extend(names.iter().filter(|n| words.contains(**n)).map(|n| n.to_string()));
            }
            None
        };
        assert_eq!(drops(&code, "fs_grass"), None, "a function the grass reaches drops pixels");
        assert_eq!(drops(&code, super::GRASS_DEPTH_ENTRY), None);
        assert!(drops(&code, super::HAIR_DEPTH_ENTRY).is_some(), "hair's depth leaves out what its colour leaves out");
        for class in ShaderClass::ALL.into_iter().filter(|c| c.draws_opaque() && *c != ShaderClass::Grass) {
            assert!(drops(&code, class.fragment_entry()).is_some(), "{class:?} drops no pixel either: does this test still see a discard?");
        }
        // THE SOLID PIPELINES DROP NOTHING: with `HAS_HOLES` off, what is behind it is gone, and nothing is left that a surface or a plant
        // reaches.
        let gone = "if (HAS_HOLES) { discard; }";
        let (start, end) = function_body(&code, "dissolve");
        let back = "if (!HAS_HOLES) { return; }";
        assert!(code[start..end].trim_start().starts_with(back), "the fade is not left out first");
        let mut solid = code.clone();
        solid.replace_range(start..end, " return; ");
        let solid = solid.replace(gone, "");
        assert_eq!(drops(&solid, "fs_surface"), None, "a function a solid surface reaches still drops pixels");
        assert_eq!(drops(&solid, "fs_vegetation"), None, "a function a solid plant reaches still drops pixels");
        // And what they are drawn with has none of the kinds that would have: each `discard` left out stands in the block of a kind
        // `is_solid` refuses, or asks for the film's own two passes.
        let (start, end) = function_body(&code, "fs_vegetation");
        let body = &code[start..end];
        let card = body.find("if (material_type >= 20.5 && material_type < 21.5) {").expect("the cards of leaves");
        let card = card..matching_brace(body, card + body[card..].find('{').expect("a block"));
        assert!(body.matches(gone).count() == 1 && body[card].contains(gone), "a plant drops pixels outside the block of the cards");
        let (start, end) = function_body(&code, "fs_surface");
        let body = &code[start..end];
        let bands: Vec<(usize, usize, f32)> = body.match_indices("if (material_type >= ").filter_map(|(p, lead)| {
            let (_, rest) = body[p + lead.len()..].split_once(" && material_type < ")?;
            let high: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            let open = p + body[p..].find('{')?;
            Some((p, matching_brace(body, open), high.parse::<f32>().ok()? - 0.5))
        }).collect();
        let mut kinds: Vec<i32> = Vec::new();
        for (p, _) in body.match_indices(gone) {
            match bands.iter().filter(|(a, b, _)| p > *a && p < *b).last() {
                Some((_, _, kind)) => {
                    assert!(!super::is_solid(*kind), "type {kind} drops pixels and counts as solid");
                    kinds.push(*kind as i32);
                }
                None => assert!(body[..p].trim_end().ends_with("(film_mode == 1u)) {"), "a discard outside every kind's block"),
            }
        }
        kinds.dedup();
        assert_eq!(kinds, [19, 17, 31], "the kinds that drop pixels, as they stand in the entry");
        // Cloth and hair have an entry of their own, `fs_people`, which leaves hair's holes out.
        assert!([25.0, 26.0, 27.0].into_iter().all(|kind| !super::is_solid(kind)), "people, and a film");
        for kind in [0.0, 1.0, 4.0, 11.0, 18.0, 20.0, 22.0, 24.0, 28.0, 29.0, 30.0] {
            assert!(super::is_solid(kind), "type {kind} is solid");
        }
        for kind in [12.0, 13.0, 15.0, 16.0, 21.0, 23.0] {
            assert!(!super::is_solid(kind), "type {kind} is a card of leaves or another class");
        }
    }

    #[test]
    fn fs_shadow_omits_the_eye_distance_card_discards() {
        let (colour, shadow) = halves();
        let eye_gate = "card_dist < shadow_u.params.w";
        assert!(colour.contains(eye_gate), "the terrain entry lost its card LOD window");
        // Only inside a comment, never as code: the shadow of a card the EYE
        // has swapped for a 3D model belongs to the model, and gating it on
        // viewer distance makes shadows blink as the player walks.
        for line in shadow.lines() {
            let code = line.split("//").next().unwrap_or("");
            assert!(
                !code.contains("card_dist"),
                "fs_shadow must not gate casters on EYE distance: {}",
                line.trim()
            );
        }
    }

    /// The whole point of the split: `fs_shadow` exists as a real entry point
    /// and the megashader still validates with it present. (The assembled
    /// source is what both PSO sets compile, and the hot-reload gate parses
    /// this same string.)
    #[test]
    fn fs_shadow_is_a_declared_fragment_entry_point() {
        let src = assembled_pbr_source();
        let at = src
            .find(&format!("fn {SHADOW_FRAGMENT_ENTRY}(in: VertexOutput) {{"))
            .expect("fs_shadow must take VertexOutput and return nothing");
        // Whitespace-tolerant rather than "@fragment\nfn ...": this repo's
        // WGSL is checked out CRLF on Windows and LF on the Linux CI runner,
        // so a hardcoded newline would be a test that passes on one machine
        // and fails on the other.
        assert!(
            src[..at].trim_end().ends_with("@fragment"),
            "fs_shadow needs its @fragment attribute IMMEDIATELY above it - \
             naga silently accepts an attribute orphaned onto something else, \
             and the module then validates fine and dies at pipeline creation \
             with \"Unable to find entry point\" (the v0.876 lesson)"
        );
    }
}

/// The shader-permutation registry against the shader source (P1, P2, P3).
///
/// Four things must agree or a terrain fragment silently pays for the cloud
/// march again: the `override` declarations in 05-overrides.wgsl, the guards
/// on the three shell dispatches, the class entries those guards live in,
/// and PSO_REGISTRY. None of that is visible to the GPU-less test runner, so
/// every check reads the ONE assembled source (and this file's own text for
/// the builder wiring), the same way the cutout-mirror tests above do.
#[cfg(test)]
mod permutation_tests {
    use super::source_tests_support::{code_only, function_body, line_of, matching_brace};
    use super::super::shader_loader::{assembled_pbr_batch_source, assembled_pbr_source};
    use super::*;

    /// The class-entries side of the assembled source (everything before
    /// fs_shadow: the shared parts, the prologue and tail, the six entries).
    fn class_entries_side() -> &'static str {
        let src = assembled_pbr_source();
        let at = src.find("fn fs_shadow").expect("fs_shadow missing");
        &src[..at]
    }

    /// Byte offsets of every WHOLE-WORD occurrence of `ident` in `code`: a
    /// match with an identifier character on either side (`cloud_layer_x`,
    /// `my_cloud_layer`) is a different name and is skipped.
    fn identifier_sites(code: &str, ident: &str) -> Vec<usize> {
        let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
        let bytes = code.as_bytes();
        let mut sites = Vec::new();
        let mut from = 0;
        while let Some(rel) = code[from..].find(ident) {
            let at = from + rel;
            let end = at + ident.len();
            let before_ok = at == 0 || !is_word(bytes[at - 1]);
            let after_ok = end >= bytes.len() || !is_word(bytes[end]);
            if before_ok && after_ok {
                sites.push(at);
            }
            // `ident` is ASCII, so one byte past its start is a char boundary.
            from = at + 1;
        }
        sites
    }

    #[test]
    fn the_megashader_declares_every_switch_defaulting_on() {
        // Both modules the boot compiles (classic + terrain-batch variant)
        // must carry the declarations: the batch substitution only swaps the
        // OBJECT-SOURCE block, and a switch missing from either module makes
        // naga silently ignore the constant for it (process_overrides
        // returns early on a module with no overrides), which would re-enable
        // the branch with no error anywhere.
        for (which, src) in [("classic", assembled_pbr_source()), ("batch", assembled_pbr_batch_source())] {
            for name in ALL_SWITCHES {
                let decl = format!("override {name}: bool = true;");
                assert!(
                    src.contains(&decl),
                    "{which} megashader lacks {decl:?} - every pipeline that does not \
                     name the switch relies on that `= true` default"
                );
            }
        }
    }

    /// (switch, the dispatch condition it guards, the function it makes
    /// dead, the class whose entry the guard must live in). The switch is
    /// written FIRST in the `&&` by convention, the one shape this test pins
    /// so every guard reads the same and can be found here; the operand
    /// order changes nothing about how a false constant folds the condition.
    const GUARDED_DISPATCHES: &[(&str, &str, &str, ShaderClass)] = &[
        (BRANCH_ATMOSPHERE, "material_type >= 13.5 && material_type < 14.5", "atmosphere_scattering", ShaderClass::Shell),
        (BRANCH_CLOUD, "material_type >= 14.5 && material_type < 15.5", "cloud_layer", ShaderClass::Cloud),
        (BRANCH_OCEAN, "material_type >= 15.5 && material_type < 16.5", "ocean_shell", ShaderClass::Water),
    ];

    #[test]
    fn each_shell_dispatch_is_guarded_by_its_switch_inside_its_class_entry() {
        // Comment-blanked, so a function named in prose is not a use of it,
        // and so the offsets below are offsets into the real source.
        let main = code_only(class_entries_side());
        for (switch, cond, func, class) in GUARDED_DISPATCHES {
            let guard = format!("if ({switch} && {cond}) {{");
            let at = main.find(&guard).unwrap_or_else(|| {
                panic!("no class entry guards the shell dispatch with {guard:?}")
            });
            // The guard must sit INSIDE the entry of the class whose
            // pipelines keep the switch (P3): that is what makes the split
            // structural. A guard in another entry would compile the shell
            // program into that class's PSOs too.
            let entry = class.fragment_entry();
            let (start, end) = function_body(&main, entry);
            assert!(
                at > start && at < end,
                "the {switch} guard is at line {} but must be inside {entry} (lines {}..{})",
                line_of(&main, at),
                line_of(&main, start),
                line_of(&main, end)
            );
            let after = &main[at + guard.len()..];
            let call = format!("return {func}(");
            // Since temporal anti-aliasing (2026-11-13) a class entry returns its colour through
            // `frag_out` (the motion target beside it), so the dispatch may be held a line first:
            // `let fo_c = {func}(...);` then `return frag_out(in, fo_c, ...)`.
            let held = format!("let fo_c = {func}(");
            let next_line = after.lines().nth(1).unwrap_or("").trim();
            assert!(
                next_line.starts_with(&call) || next_line.starts_with(&held),
                "the line after {guard:?} must be the {call:?} return (or {held:?}), found {next_line:?}"
            );
            let (needle, skip) = if next_line.starts_with(&call) { (call.as_str(), "return ".len()) } else { (held.as_str(), "let fo_c = ".len()) };
            // Where the guarded call's function name begins, as a byte offset
            // into `main`.
            let guarded_at = at
                + guard.len()
                + after.find(needle).expect("the call was found on the next line")
                + skip;

            // The bare token, not `return cloud_layer(`: EVERY whole-word use
            // of the function name before fs_shadow, minus its `fn`
            // definition, must be exactly one, and that one must be the
            // guarded dispatch. A `let c = cloud_layer(p, ff);` anywhere
            // else in an entry, the prologue, the tail or a helper they call
            // would make the branch reachable regardless of the switch.
            let uses: Vec<usize> = identifier_sites(&main, func)
                .into_iter()
                .filter(|&p| !main[..p].ends_with("fn "))
                .collect();
            let where_ = |p: &usize| {
                let line = line_of(&main, *p);
                let text = main[*p..].lines().next().unwrap_or("").trim();
                format!("line {line}: {text}")
            };
            assert_eq!(
                uses.len(),
                1,
                "{func} must be used in exactly ONE place before fs_shadow (the guarded \
                 dispatch inside {entry}), found {}:\n  {}",
                uses.len(),
                uses.iter().map(where_).collect::<Vec<_>>().join("\n  ")
            );
            assert_eq!(
                uses[0],
                guarded_at,
                "the one use of {func} must be the guarded dispatch, but it is at {}",
                where_(&uses[0])
            );
            assert!(
                main[uses[0] + func.len()..].trim_start().starts_with('('),
                "the one use of {func} must be a call"
            );
        }
    }

    /// Every `HAS_*` identifier a class entry's body reads. The shared
    /// prologue and tail must read none (they are compiled into every class).
    fn switches_read_by(code: &str, func: &str) -> Vec<String> {
        let (start, end) = function_body(code, func);
        let body = &code[start..end];
        let mut out: Vec<String> = Vec::new();
        for (p, _) in body.match_indices("HAS_") {
            let word: String = body[p..]
                .chars()
                .take_while(|c| c.is_ascii_uppercase() || *c == '_' || c.is_ascii_digit())
                .collect();
            if !out.contains(&word) {
                out.push(word);
            }
        }
        out
    }

    /// The registry's live sets ARE the switches the entries read (P3): a
    /// class keeps exactly the switches its own entry guards a dispatch
    /// with, and the code every class shares reads none. Proven red once by
    /// moving the ocean guard's `HAS_OCEAN_BRANCH && ` into fs_shell's
    /// atmosphere guard (the test named fs_shell and the extra switch), then
    /// restored.
    #[test]
    fn each_class_entry_reads_exactly_its_live_switches() {
        let code = code_only(class_entries_side());
        for class in ShaderClass::ALL {
            let entry = class.fragment_entry();
            let mut read = switches_read_by(&code, entry);
            // Whether a surface or a plant may drop a pixel is no class's: the solid pipelines turn it off (`SOLID`).
            let holes = read.iter().any(|s| s == super::HOLES);
            assert_eq!(holes, matches!(class, ShaderClass::Surface | ShaderClass::Vegetation), "{entry}: only a surface and a plant ask whether they may drop a pixel");
            read.retain(|s| s != super::HOLES);
            read.sort();
            let mut live: Vec<String> = class.live_branches().iter().map(|s| s.to_string()).collect();
            live.sort();
            assert_eq!(
                read, live,
                "{entry} reads the switches {read:?} but the {class:?} class keeps {live:?} live; \
                 the registry and the entry must agree"
            );
        }
        for shared in ["frag_prologue", "frag_setup", "dissolve"] {
            let read = switches_read_by(&code, shared);
            // A thing that fades in or out leaves dots out, so `dissolve` alone asks whether it may.
            let may: &[&str] = if shared == "dissolve" { &[super::HOLES] } else { &[] };
            assert_eq!(read, may, "{shared} is compiled into every class: these are all the switches it may read");
        }
        // The shared TAIL reads exactly the FEATURE switches (room GI's
        // indirect term, 2026-09-27) and never a shell switch: a shell
        // dispatch in the tail would compile the shell into every class.
        let mut read = switches_read_by(&code, "frag_tail");
        // The streets' stones are asked for here too, by the one PSO that has them (`PAVED`).
        assert!(read.iter().any(|s| s == super::PAVING), "frag_tail asks whether a street can lie there");
        read.retain(|s| s != super::PAVING);
        read.sort();
        let mut features: Vec<String> = ALL_FEATURE_SWITCHES.iter().map(|s| s.to_string()).collect();
        features.sort();
        assert_eq!(read, features, "frag_tail must read exactly the feature switches");
    }

    /// ROOM GI's switch (2026-09-27). The guard sits in frag_tail with the
    /// switch as its FIRST operand, the sampling entry point
    /// `room_gi_irradiance` is used exactly once before fs_shadow (the call on
    /// the guard's next line), and the switch is live in exactly the classes
    /// that draw room interiors (surface and vegetation) and compiled out of
    /// every other PSO. Seen fail first by writing the guard as
    /// `if (!under_sky && HAS_ROOM_GI)` (the guard search named the missing
    /// shape), then restored.
    #[test]
    fn the_room_gi_sample_is_guarded_by_its_switch_in_the_tail() {
        let main = code_only(class_entries_side());
        // A see-through fragment keeps the floor unless it is a frosted film (type 27, 2026-11-13) or a model's
        // glass, which mirrors its room (2026-12-24: without it a shower's panels were white with daylight).
        let guard = format!("if ({FEATURE_ROOM_GI} && !under_sky && !screen_emitter && (out_alpha >= 0.999 || film_t > 0.0 || ({FEATURE_ROOM_SPECULAR} && g_shiny))) {{");
        let sites: Vec<usize> = main.match_indices(&guard).map(|(p, _)| p).collect();
        assert_eq!(sites.len(), 1, "exactly one {guard:?}, found {}", sites.len());
        let (start, end) = function_body(&main, "frag_tail");
        assert!(sites[0] > start && sites[0] < end, "the room GI guard must be inside frag_tail");
        let next_line = main[sites[0] + guard.len()..].lines().nth(1).unwrap_or("").trim();
        assert!(
            next_line.contains("room_gi_irradiance("),
            "the line after the guard must call room_gi_irradiance, found {next_line:?}"
        );
        // Which room is asked by the surface's own side, never by the normal its bumps lean (BUG-801).
        assert!(
            next_line.contains("room_gi_irradiance(in.world_position, normalize(in.world_normal), normal)"),
            "the flat side comes before the bumped one, found {next_line:?}"
        );
        let (start, end) = function_body(&main, "room_gi_irradiance");
        assert!(
            main[start..end].contains("gi_pick_room(p, select(-flat_n, flat_n, dot(flat_n, n) >= 0.0))"),
            "room_gi_irradiance picks its room along the flat side"
        );
        let uses: Vec<usize> = identifier_sites(&main, "room_gi_irradiance")
            .into_iter()
            .filter(|&p| !main[..p].ends_with("fn "))
            .collect();
        assert_eq!(uses.len(), 1, "room_gi_irradiance must be called in exactly one place (the guarded one)");
        let owners: Vec<ShaderClass> =
            ShaderClass::ALL.iter().copied().filter(|c| c.live_features().contains(&FEATURE_ROOM_GI)).collect();
        assert_eq!(owners, vec![ShaderClass::Surface, ShaderClass::Vegetation, ShaderClass::Grass, ShaderClass::People]);
        for row in PSO_REGISTRY {
            let live = row.class.is_some_and(|c| owners.contains(&c));
            assert_eq!(!row.dead.contains(&FEATURE_ROOM_GI), live, "{}: room GI live = {live}", row.label);
        }
    }

    /// THE FLOORS BETWEEN STOREYS (ship homes increment 7, lane L): one switch,
    /// two guards, each with the switch as its FIRST operand.
    /// - The lamp guard sits in frag_tail's light loop AFTER the range reject
    ///   (a light out of range costs nothing more) and before the attenuation,
    ///   and the line after it calls `slab_blocks_light`.
    /// - The sun guard sits in `sun_shadow_offset`, ahead of the shadow map
    ///   (`sun_map_offset`), and that function never reads the map's switch
    ///   (`shadow_u.params.x`): a floor blocks the sun with sun shadows off.
    ///   Every sun-derived term reaches the sun through `sun_shadow_offset`
    ///   (the tail directly, the type-19 lobe and the three vegetation
    ///   transmission terms through `sun_shadow`), so `sun_map_offset` must be
    ///   called from exactly that one place: a term calling the map directly
    ///   would glow under a solid floor, the BUG-060 failure.
    /// - The switch is live in exactly the room GI classes (surface,
    ///   vegetation) and compiled out of every other PSO.
    /// Seen red first (2026-10-20) with the switch missing from
    /// `live_features` (Surface and Vegetation keeping room GI only): "left:
    /// [], right: [Surface, Vegetation]".
    #[test]
    fn the_floor_slab_tests_are_guarded_by_their_switch() {
        let main = code_only(class_entries_side());
        let s = FEATURE_SLAB_OCCLUSION;
        // (a) The lamp guard.
        let lamp = format!("if ({s} && scene_lights[i].cone_inner.z > 0.5) {{");
        let sites: Vec<usize> = main.match_indices(&lamp).map(|(p, _)| p).collect();
        assert_eq!(sites.len(), 1, "exactly one {lamp:?}, found {}", sites.len());
        let (t0, t1) = function_body(&main, "frag_tail");
        assert!(sites[0] > t0 && sites[0] < t1, "the lamp guard must be inside frag_tail");
        let tail = &main[t0..t1];
        let reject = t0 + tail.find("if (dist >= radius) { continue; }").expect("the light loop's range reject");
        let atten = t0 + tail.find("var attenuation").expect("the light loop's attenuation");
        assert!(
            reject < sites[0] && sites[0] < atten,
            "the lamp guard (line {}) must come after the range reject (line {}) and before the attenuation (line {})",
            line_of(&main, sites[0]),
            line_of(&main, reject),
            line_of(&main, atten)
        );
        let next = main[sites[0] + lamp.len()..].lines().nth(1).unwrap_or("").trim();
        assert!(next.contains("slab_blocks_light("), "the line after the lamp guard must call slab_blocks_light, found {next:?}");
        // (b) The sun guard.
        let sun = format!("if ({s} && room_gi.header.atlas.w > 0u) {{");
        let sites: Vec<usize> = main.match_indices(&sun).map(|(p, _)| p).collect();
        assert_eq!(sites.len(), 1, "exactly one {sun:?}, found {}", sites.len());
        let (o0, o1) = function_body(&main, "sun_shadow_offset");
        assert!(sites[0] > o0 && sites[0] < o1, "the sun guard must be inside sun_shadow_offset");
        let next = main[sites[0] + sun.len()..].lines().nth(1).unwrap_or("").trim();
        assert!(next.contains("slab_sun_blocked("), "the line after the sun guard must call slab_sun_blocked, found {next:?}");
        let body = &main[o0..o1];
        let map = o0 + body.find("sun_map_offset(").expect("sun_shadow_offset ends in the shadow map");
        assert!(sites[0] < map, "the floors are tested before the shadow map");
        assert!(
            !body.contains("shadow_u.params.x"),
            "sun_shadow_offset must not read the shadow map's switch: a floor blocks the sun with shadows off"
        );
        let (s0, s1) = function_body(&main, "sun_shadow");
        assert!(main[s0..s1].contains("sun_shadow_offset("), "sun_shadow goes through sun_shadow_offset");
        // (c) Each guarded function, and the map's half, has exactly one caller.
        for (func, owner) in [
            ("slab_blocks_light", "frag_tail"),
            ("slab_sun_blocked", "sun_shadow_offset"),
            ("sun_map_offset", "sun_shadow_offset"),
        ] {
            let uses: Vec<usize> =
                identifier_sites(&main, func).into_iter().filter(|&p| !main[..p].ends_with("fn ")).collect();
            assert_eq!(
                uses.len(),
                1,
                "{func} must be called in exactly one place (inside {owner}), found {} at lines {:?}",
                uses.len(),
                uses.iter().map(|p| line_of(&main, *p)).collect::<Vec<_>>()
            );
            let (b0, b1) = function_body(&main, owner);
            assert!(uses[0] > b0 && uses[0] < b1, "{func}'s one call must be inside {owner}");
        }
        // (d) Live in the room GI classes, off everywhere else.
        let owners: Vec<ShaderClass> =
            ShaderClass::ALL.iter().copied().filter(|c| c.live_features().contains(&s)).collect();
        assert_eq!(owners, vec![ShaderClass::Surface, ShaderClass::Vegetation, ShaderClass::Grass, ShaderClass::People]);
        for row in PSO_REGISTRY {
            let live = row.class.is_some_and(|c| owners.contains(&c));
            assert_eq!(!row.dead.contains(&s), live, "{}: slab occlusion live = {live}", row.label);
        }
    }

    /// THE ROOM'S AMBIENT COLOUR (2026-10-21): one switch, one guard, the
    /// switch its FIRST operand, inside room GI's block in frag_tail (after
    /// the probes' share is read, before the floor is applied), and the line
    /// after it adds `room_gi_ambient`, which is called nowhere else. Live in
    /// exactly the room GI classes (surface, vegetation), compiled out of
    /// every other PSO. Seen red first (2026-10-21) with the ambient guard with its switch second: "exactly one 'if (HAS_ROOM_AMBIENT && room_gi_weight(room_light.a) < 1.0) {', found 0".
    #[test]
    fn the_room_ambient_colour_is_guarded_by_its_switch_in_the_tail() {
        let main = code_only(class_entries_side());
        let s = FEATURE_ROOM_AMBIENT;
        let guard = format!("if ({s} && room_gi_weight(room_light.a) < 1.0) {{");
        let sites: Vec<usize> = main.match_indices(&guard).map(|(p, _)| p).collect();
        assert_eq!(sites.len(), 1, "exactly one {guard:?}, found {}", sites.len());
        let (t0, t1) = function_body(&main, "frag_tail");
        assert!(sites[0] > t0 && sites[0] < t1, "the ambient guard must be inside frag_tail");
        // The nearest room GI block above it (the far bars of a ship's roof have one of their own before it).
        let gi = t0 + main[t0..sites[0]].rfind(&format!("if ({FEATURE_ROOM_GI} && ")).expect("room GI's guard");
        let gi_end = matching_brace(&main, gi + main[gi..].find('{').expect("its block"));
        assert!(sites[0] > gi && sites[0] < gi_end, "the ambient guard must sit inside room GI's block");
        let next = main[sites[0] + guard.len()..].lines().nth(1).unwrap_or("").trim();
        assert!(next.contains("room_gi_ambient("), "the line after the guard must call room_gi_ambient, found {next:?}");
        let uses: Vec<usize> =
            identifier_sites(&main, "room_gi_ambient").into_iter().filter(|&p| !main[..p].ends_with("fn ")).collect();
        assert_eq!(uses.len(), 1, "room_gi_ambient must be called in exactly one place (the guarded one)");
        let owners: Vec<ShaderClass> =
            ShaderClass::ALL.iter().copied().filter(|c| c.live_features().contains(&s)).collect();
        assert_eq!(owners, vec![ShaderClass::Surface, ShaderClass::Vegetation, ShaderClass::Grass, ShaderClass::People]);
        for row in PSO_REGISTRY {
            let live = row.class.is_some_and(|c| owners.contains(&c));
            assert_eq!(!row.dead.contains(&s), live, "{}: the room ambient colour live = {live}", row.label);
        }
    }

    /// THE SHADOW ATLAS (2026-11-10, renderer/local_shadows.rs): one switch, two guards, the switch
    /// the FIRST operand of each.
    /// - (a) The room light guard inside frag_tail's light loop, after the attenuation is worked out
    ///   and before the light is added, its next line calling `local_light_visibility`.
    /// - (b) The near sun guard inside `sun_shadow_offset`, after the far map, its next line calling
    ///   `near_sun_visibility`, so every sun term (the tail's and each in-entry `sun_shadow`) sees the
    ///   near world.
    /// - (c) Each lookup has exactly that one caller.
    /// - (d) Live in the surface, vegetation and terrain classes (the terrain is the ground under a
    ///   person), compiled out of the water, shell and cloud PSOs and every shadow PSO.
    /// Seen red first (2026-11-10) with the switch left out of the terrain's live features (and put
    /// in its dead set): "left: [Surface, Vegetation] right: [Surface, Terrain, Vegetation]".
    #[test]
    fn the_shadow_atlas_is_guarded_by_its_switch() {
        let main = code_only(class_entries_side());
        let s = FEATURE_SHADOW_ATLAS;
        // (a) The room light guard.
        let lamp = format!("if ({s} && f32(i) < shadow_table[0].x) {{");
        let sites: Vec<usize> = main.match_indices(&lamp).map(|(p, _)| p).collect();
        assert_eq!(sites.len(), 1, "exactly one {lamp:?}, found {}", sites.len());
        let (t0, t1) = function_body(&main, "frag_tail");
        assert!(sites[0] > t0 && sites[0] < t1, "the room light guard must be inside frag_tail");
        let tail = &main[t0..t1];
        let atten = t0 + tail.find("var attenuation").expect("the light loop's attenuation");
        let add = t0 + tail.find("lo = lo + evaluate_light(light_dir").expect("the light loop's add");
        assert!(
            atten < sites[0] && sites[0] < add,
            "the room light guard (line {}) must come after the attenuation (line {}) and before the light is added (line {})",
            line_of(&main, sites[0]),
            line_of(&main, atten),
            line_of(&main, add)
        );
        let next = main[sites[0] + lamp.len()..].lines().nth(1).unwrap_or("").trim();
        assert!(next.contains("local_light_visibility("), "the line after the room light guard must call local_light_visibility, found {next:?}");
        // (b) The near sun guard.
        let sun = format!("if ({s} && shadow_table[0].z > 0.5) {{");
        let sites: Vec<usize> = main.match_indices(&sun).map(|(p, _)| p).collect();
        assert_eq!(sites.len(), 1, "exactly one {sun:?}, found {}", sites.len());
        let (o0, o1) = function_body(&main, "sun_shadow_offset");
        assert!(sites[0] > o0 && sites[0] < o1, "the near sun guard must be inside sun_shadow_offset");
        let map = o0 + main[o0..o1].find("sun_map_offset(").expect("the far map");
        assert!(map < sites[0], "the near sun view multiplies in after the far map");
        let next = main[sites[0] + sun.len()..].lines().nth(1).unwrap_or("").trim();
        assert!(next.contains("near_sun_visibility("), "the line after the near sun guard must call near_sun_visibility, found {next:?}");
        // (c) One caller each.
        for (func, owner) in [("local_light_visibility", "frag_tail"), ("near_sun_visibility", "sun_shadow_offset")] {
            let uses: Vec<usize> =
                identifier_sites(&main, func).into_iter().filter(|&p| !main[..p].ends_with("fn ")).collect();
            assert_eq!(uses.len(), 1, "{func} must be called in exactly one place (inside {owner}), found {}", uses.len());
            let (b0, b1) = function_body(&main, owner);
            assert!(uses[0] > b0 && uses[0] < b1, "{func}'s one call must be inside {owner}");
        }
        // (d) Live in the surface, vegetation and terrain classes, off everywhere else.
        let owners: Vec<ShaderClass> =
            ShaderClass::ALL.iter().copied().filter(|c| c.live_features().contains(&s)).collect();
        assert_eq!(owners, vec![ShaderClass::Surface, ShaderClass::Terrain, ShaderClass::Vegetation, ShaderClass::Grass, ShaderClass::People]);
        for row in PSO_REGISTRY {
            let live = row.class.is_some_and(|c| owners.contains(&c));
            assert_eq!(!row.dead.contains(&s), live, "{}: the shadow atlas live = {live}", row.label);
        }
    }

    /// WHAT A SHINY MODEL REFLECTS (2026-12-22, 86-shiny.wgsl): one switch, two guards in frag_tail,
    /// each with the switch first and `g_shiny` second, so a surface that is not a type 30 model runs
    /// not one instruction of it and draws the picture it always drew: the lamp loop's, whose other
    /// arm is the old add, and the indirect term's. `g_shiny` is set in one place, type 30's band.
    /// Live in the surface class alone.
    #[test]
    fn what_a_shiny_model_reflects_is_guarded_by_its_switch_and_its_type() {
        let main = code_only(class_entries_side());
        let s = FEATURE_ROOM_SPECULAR;
        let guard = format!("if ({s} && g_shiny) {{");
        let sites: Vec<usize> = main.match_indices(&guard).map(|(p, _)| p).collect();
        assert_eq!(sites.len(), 2, "exactly two {guard:?}, found {}", sites.len());
        let (t0, t1) = function_body(&main, "frag_tail");
        for (site, func) in sites.iter().zip(["shiny_lamp", "shiny_ambient"]) {
            assert!(*site > t0 && *site < t1, "both guards must be inside frag_tail");
            let end = matching_brace(&main, site + guard.len() - 1);
            // A clear coat (88-surface-finishes.wgsl) is a shiny surface of its own and calls them too.
            let coat = ["finish_light", "finish_mirror"].map(|f| function_body(&main, f));
            let uses: Vec<usize> = identifier_sites(&main, func)
                .into_iter()
                .filter(|&p| !main[..p].ends_with("fn ") && !coat.iter().any(|&(a, b)| p > a && p < b))
                .collect();
            assert_eq!(uses.len(), 1, "{func} must be called in exactly one place");
            assert!(uses[0] > *site && uses[0] < end, "{func} must be called inside its guard");
        }
        let set: Vec<usize> = main.match_indices("g_shiny = true;").map(|(p, _)| p).collect();
        assert_eq!(set.len(), 1, "g_shiny is set in one place");
        let band = main.find("if (material_type >= 29.5 && material_type < 30.5) {").expect("type 30's band");
        assert!(set[0] > band && set[0] < matching_brace(&main, band + main[band..].find('{').unwrap()), "inside type 30's band");
        let owners: Vec<ShaderClass> = ShaderClass::ALL.iter().copied().filter(|c| c.live_features().contains(&s)).collect();
        assert_eq!(owners, vec![ShaderClass::Surface]);
        #[cfg(feature = "native")]
        assert_eq!(shader_class(super::super::model_materials::MATERIAL_TYPE_MODEL), ShaderClass::Surface, "a model draws in the class that can reflect");
    }

    /// SKIN, CLOTH, COATS AND EYES (2026-12-23, 88-surface-finishes.wgsl): everything the shared fragment code asks of
    /// them is behind the switch and behind the material's own word that it has one, so every other surface
    /// runs two compares. Live in the people class alone: no wall carries them.
    #[test]
    fn finishes_are_guarded_by_their_switch_and_the_material() {
        let main = code_only(class_entries_side());
        let guards: Vec<(usize, usize)> = [format!("if ({FEATURE_FINISHES} && g_finish"), format!("if ({FEATURE_FINISHES} && material.finish[0].x > 0.5) {{")]
            .iter()
            .flat_map(|g| main.match_indices(g.as_str()).map(|(p, _)| p).collect::<Vec<_>>())
            .map(|p| (p, matching_brace(&main, p + main[p..].find('{').expect("a block"))))
            .collect();
        for func in ["finish_look", "finish_light", "finish_through", "finish_ambient"] {
            let uses: Vec<usize> = identifier_sites(&main, func).into_iter().filter(|&p| !main[..p].ends_with("fn ")).collect();
            assert!(!uses.is_empty(), "{func} is called");
            assert!(uses.iter().all(|u| guards.iter().any(|(a, b)| u > a && u < b)), "{func} is called outside its guard");
        }
        let owners: Vec<ShaderClass> = ShaderClass::ALL.iter().copied().filter(|c| c.live_features().contains(&FEATURE_FINISHES)).collect();
        assert_eq!(owners, vec![ShaderClass::People]);
        for t in [super::super::materials::MATERIAL_TYPE_CHARACTER, super::super::materials::MATERIAL_TYPE_HAIR] {
            assert_eq!(shader_class(t), ShaderClass::People, "people draw in the class that has finishes");
        }
    }

    /// The expected registry, PSO by PSO. A hand-written twin of
    /// PSO_REGISTRY so a row cannot be changed without this test naming the
    /// change: fourteen class rows over eight classes (the skinned row since
    /// 2026-11-08, the grass, single hairs and people since 2026-12-25), the grass's, the hair's and the single hairs' depth, two sun-shadow rows, two terrain-batch rows, two skinned shadow rows (the shadow
    /// atlas, 2026-11-10).
    const EXPECTED_ROWS: &[(&str, Option<ShaderClass>, Option<&str>)] = &[
        ("PBR-lite Surface Render Pipeline", Some(ShaderClass::Surface), Some("fs_surface")),
        ("PBR-lite Surface Transparent Pipeline", Some(ShaderClass::Surface), Some("fs_surface")),
        ("PBR-lite Surface Overlay Pipeline", Some(ShaderClass::Surface), Some("fs_surface")),
        ("PBR-lite Terrain Render Pipeline", Some(ShaderClass::Terrain), Some("fs_terrain")),
        ("PBR-lite Vegetation Render Pipeline", Some(ShaderClass::Vegetation), Some("fs_vegetation")),
        ("PBR-lite Grass Render Pipeline", Some(ShaderClass::Grass), Some("fs_grass")),
        ("PBR-lite Grass Depth Pipeline", None, Some("fs_grass_depth")),
        ("PBR-lite Solid Depth Pipeline", None, None),
        ("PBR-lite People Render Pipeline", Some(ShaderClass::People), Some("fs_people")),
        ("PBR-lite People Transparent Pipeline", Some(ShaderClass::People), Some("fs_people")),
        ("PBR-lite Hair Depth Pipeline", None, Some("fs_hair_depth")),
        ("PBR-lite Water Transparent Pipeline", Some(ShaderClass::Water), Some("fs_water")),
        ("PBR-lite Water Overlay Pipeline", Some(ShaderClass::Water), Some("fs_water")),
        ("PBR-lite Shell Transparent Pipeline", Some(ShaderClass::Shell), Some("fs_shell")),
        ("PBR-lite Cloud Transparent Pipeline", Some(ShaderClass::Cloud), Some("fs_cloud")),
        ("Sun Shadow Pipeline", None, None),
        ("Sun Shadow Alpha Pipeline", None, Some("fs_shadow")),
        ("Patch Batch Render Pipeline", Some(ShaderClass::Terrain), Some("fs_terrain")),
        ("Patch Batch Shadow Pipeline", None, Some("fs_shadow")),
        ("PBR-lite Skinned Surface Render Pipeline", Some(ShaderClass::People), Some("fs_people")),
        ("Skinned Shadow Pipeline", None, None),
        ("Skinned Shadow Alpha Pipeline", None, Some("fs_shadow")),
        ("Single Hairs Depth Pipeline", None, Some("fs_strand_depth")),
        ("PBR-lite Single Hairs Render Pipeline", Some(ShaderClass::People), Some("fs_people")),
    ];

    #[test]
    fn the_registry_covers_exactly_the_megashader_psos() {
        let labels: Vec<&str> = PSO_REGISTRY.iter().map(|r| r.label).collect();
        let expected: Vec<&str> = EXPECTED_ROWS.iter().map(|(l, _, _)| *l).collect();
        assert_eq!(labels, expected, "the registry's rows (or their order) changed");
        for (row, (label, class, entry)) in PSO_REGISTRY.iter().zip(EXPECTED_ROWS) {
            assert_eq!(row.class, *class, "{label}: class");
            assert_eq!(row.fragment, *entry, "{label}: fragment entry");
            assert_eq!(pso_fragment_entry(label), *entry, "{label}: pso_fragment_entry");
            let dead_expected = class.map_or(ALL_SWITCHES, |c| c.dead_branches());
            assert_eq!(row.dead, dead_expected, "{label}: dead set must be its class's (or all, for a shadow PSO)");
            if let Some(class) = class {
                // A class row compiles its class's entry, and its dead and
                // live sets partition the switch list: nothing is both,
                // nothing is neither.
                assert_eq!(row.fragment, Some(class.fragment_entry()), "{label}: entry must be the class's");
                for name in ALL_SWITCHES {
                    let live = class.live_branches().contains(name) || class.live_features().contains(name);
                    let is_dead = row.dead.contains(name);
                    assert!(
                        live != is_dead,
                        "{label}: {name} must be exactly one of live / dead for {class:?} \
                         (live = {live}, dead = {is_dead})"
                    );
                }
            }
            // Every dead name is a declared switch, and the map carries 0.0
            // (naga's bool mapping: value != 0.0) for exactly those names.
            let map = pso_constants(label);
            // The streets are no class's switch: `only_the_paved_pso_has_the_streets_in_it` is their test.
            assert_eq!(map.iter().filter(|(n, _)| *n != PAVING).count(), row.dead.len(), "{label}: one constant per dead branch");
            for name in row.dead {
                assert!(ALL_SWITCHES.contains(name), "{label}: {name} is not a declared switch");
                assert_eq!(map.iter().find(|(n, _)| n == name).map(|(_, v)| *v), Some(0.0), "{label}: {name} must be switched OFF (0.0)");
            }
        }
        // The opaque classes all compile every SHELL branch out: an opaque
        // fragment never enters a shell. The two that draw room interiors
        // keep room GI; the terrain PSOs switch it off as well, and keep only
        // the shadow atlas (2026-11-10: the near sun view shades the ground
        // under a person).
        let terrain_dead: Vec<&str> = ALL_SWITCHES.iter().copied().filter(|s| *s != FEATURE_SHADOW_ATLAS).collect();
        for (label, dead) in [
            ("PBR-lite Surface Render Pipeline", [BRANCH_ATMOSPHERE, BRANCH_CLOUD, BRANCH_OCEAN, FEATURE_FINISHES].as_slice()),
            ("PBR-lite People Render Pipeline", &[BRANCH_ATMOSPHERE, BRANCH_CLOUD, BRANCH_OCEAN, FEATURE_ROOM_SPECULAR]),
            ("PBR-lite Terrain Render Pipeline", terrain_dead.as_slice()),
            ("PBR-lite Vegetation Render Pipeline", &[BRANCH_ATMOSPHERE, BRANCH_CLOUD, BRANCH_OCEAN, FEATURE_ROOM_SPECULAR, FEATURE_FINISHES]),
            ("PBR-lite Grass Render Pipeline", &[BRANCH_ATMOSPHERE, BRANCH_CLOUD, BRANCH_OCEAN, FEATURE_ROOM_SPECULAR, FEATURE_FINISHES]),
            ("Patch Batch Render Pipeline", terrain_dead.as_slice()),
        ] {
            let map = pso_constants(label);
            assert_eq!(map.iter().filter(|(n, _)| *n != PAVING).count(), dead.len(), "{label}: {dead:?} off");
            assert!(dead.iter().all(|d| map.iter().any(|(n, _)| n == d)), "{label}: {dead:?} off");
        }
        // Every class that draws opaque has an opaque row and vice versa.
        for class in ShaderClass::ALL {
            let has_opaque_row = PSO_REGISTRY
                .iter()
                .any(|r| r.class == Some(class) && r.label.ends_with(" Render Pipeline"));
            assert_eq!(
                has_opaque_row,
                class.draws_opaque(),
                "{class:?}: draws_opaque() and the registry's opaque rows disagree"
            );
        }
    }

    /// The `@fragment` entry points the assembled module declares, in
    /// source order, read the way naga reads them (the attribute and the
    /// `fn` may be separated by whitespace only).
    fn declared_fragment_entries(src: &str) -> Vec<String> {
        let code = code_only(src);
        let mut out = Vec::new();
        for (p, _) in code.match_indices("@fragment") {
            let rest = code[p + "@fragment".len()..].trim_start();
            let Some(sig) = rest.strip_prefix("fn ") else {
                panic!("@fragment at line {} is not followed by `fn`", line_of(&code, p));
            };
            let name: String = sig.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            out.push(name);
        }
        out
    }

    /// The module's fragment entries are EXACTLY the class entries, the grass's and the hair's depth, the
    /// shadow twin and the exempt cloud passes: no fs_main lingering
    /// (a pipeline could compile it and silently pay the whole-fragment
    /// floor again), and no new colour entry without a class row.
    #[test]
    fn the_fragment_entries_are_the_class_entries_the_shadow_twin_and_the_exempt_passes() {
        for (which, src) in [("classic", assembled_pbr_source()), ("batch", assembled_pbr_batch_source())] {
            let mut declared = declared_fragment_entries(src);
            declared.sort();
            let mut expected: Vec<String> = ShaderClass::ALL.iter().map(|c| c.fragment_entry().to_string()).collect();
            expected.push(SHADOW_FRAGMENT_ENTRY.to_string());
            expected.push(GRASS_DEPTH_ENTRY.to_string());
            expected.push(HAIR_DEPTH_ENTRY.to_string());
            expected.extend(REGISTRY_EXEMPT_FRAGMENT_ENTRIES.iter().map(|s| s.to_string()));
            expected.sort();
            assert_eq!(
                declared, expected,
                "{which} megashader's @fragment entries are not the class entries + fs_shadow + \
                 the exempt cloud passes"
            );
            assert!(!src.contains("fn fs_main("), "{which}: fs_main must not exist any more (P3)");
        }
    }

    /// Every `if (HAS_X && material_type >= a && material_type < b)` guard
    /// in the class entries, as (switch, a, b), read out of the SHADER so
    /// the test cannot agree with a stale copy of the bands.
    fn guarded_dispatch_bands() -> Vec<(&'static str, f32, f32)> {
        let main = code_only(class_entries_side());
        let mut out = Vec::new();
        for switch in ALL_BRANCH_SWITCHES {
            let prefix = format!("if ({switch} && material_type >= ");
            let at = main
                .find(&prefix)
                .unwrap_or_else(|| panic!("no class entry has a guard reading {prefix:?}"));
            let rest = &main[at + prefix.len()..];
            let (lo, rest) = rest
                .split_once(" && material_type < ")
                .expect("a guard's band is `>= a && material_type < b`");
            let hi: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            out.push((*switch, lo.trim().parse().expect("band low"), hi.parse().expect("band high")));
        }
        out
    }

    /// The class of every shipped material type, by hand, so the
    /// classifier's answer for each is written down where a reader can see
    /// it and a change to `shader_class` is a visible diff here too.
    const EXPECTED_CLASS_BY_TYPE: &[(u32, ShaderClass)] = &[
        (0, ShaderClass::Surface),
        (1, ShaderClass::Surface),
        (2, ShaderClass::Surface),
        (3, ShaderClass::Surface),
        (4, ShaderClass::Surface),
        (5, ShaderClass::Surface),
        (6, ShaderClass::Surface),
        (7, ShaderClass::Surface),
        (8, ShaderClass::Surface),
        (9, ShaderClass::Surface),
        (10, ShaderClass::Surface),
        (11, ShaderClass::Surface),
        (12, ShaderClass::Terrain),
        (13, ShaderClass::Shell),
        (14, ShaderClass::Shell),
        (15, ShaderClass::Cloud),
        (16, ShaderClass::Water),
        (17, ShaderClass::Surface),
        (18, ShaderClass::Surface),
        (19, ShaderClass::Surface),
        (20, ShaderClass::Vegetation),
        (21, ShaderClass::Vegetation),
        (22, ShaderClass::Vegetation),
        (23, ShaderClass::Grass),
        (24, ShaderClass::Surface),
    ];

    /// The two shapes a class entry tests a type with: the chain arm
    /// `material_type < T.5` (types 0..11, whose arms are ordered so the
    /// lower bound is the previous arm) and the explicit band
    /// `material_type >= (T-1).5 && material_type < T.5` (everything else,
    /// including the switch-guarded shells).
    fn dispatch_literals(t: u32) -> [String; 2] {
        let hi = t as f32 + 0.5;
        let lo = t as f32 - 0.5;
        [
            format!("material_type < {hi:.1}"),
            format!("material_type >= {lo:.1} && material_type < {hi:.1}"),
        ]
    }

    /// THE CLASSIFIER IS PINNED TO THE WGSL (P2, per entry since P3).
    /// Three ways: every type inside a switch-guarded band goes to the class
    /// whose pipelines keep that switch; every shipped type's class is the
    /// hand table above AND that class's entry is the ONE entry whose body
    /// tests for the type; and the half-step band edges land where the
    /// entries' half-open tests put them. Proven red once by sending type
    /// 23 to Surface in `shader_class` (the test named type 23, fs_surface
    /// and fs_vegetation), then restored.
    #[test]
    fn shader_class_is_pinned_to_the_class_entries() {
        // (a) The guarded bands, read from the shader.
        let bands = guarded_dispatch_bands();
        assert_eq!(bands.len(), ALL_BRANCH_SWITCHES.len(), "one guarded band per switch");
        for (i, (sa, la, ha)) in bands.iter().enumerate() {
            for (sb, lb, hb) in bands.iter().skip(i + 1) {
                assert!(ha <= lb || hb <= la, "guard bands overlap: {sa} [{la}, {ha}) and {sb} [{lb}, {hb})");
            }
        }
        for (switch, lo, hi) in &bands {
            let mut t = *lo;
            while t < *hi {
                let class = shader_class(t);
                assert!(
                    class.live_branches().contains(switch),
                    "material type {t} is inside the {switch} band [{lo}, {hi}) but shader_class \
                     sends it to {class:?}, whose pipelines compile that branch OUT; it would \
                     render as the default look"
                );
                t += 0.5;
            }
        }

        // (b) Every shipped type: the hand table, and the entry bodies.
        let code = code_only(class_entries_side());
        let bodies: Vec<(ShaderClass, &str)> = ShaderClass::ALL
            .iter()
            .map(|c| {
                let (s, e) = function_body(&code, c.fragment_entry());
                (*c, &code[s..e])
            })
            .collect();
        assert_eq!(EXPECTED_CLASS_BY_TYPE.len(), 25, "types 0..=24 are the shipped type space");
        for (t, expected) in EXPECTED_CLASS_BY_TYPE {
            let got = shader_class(*t as f32);
            assert_eq!(got, *expected, "shader_class({t}) must be {expected:?}");
            let literals = dispatch_literals(*t);
            let owners: Vec<ShaderClass> = bodies
                .iter()
                .filter(|(_, body)| literals.iter().any(|l| body.contains(l.as_str())))
                .map(|(c, _)| *c)
                .collect();
            assert_eq!(
                owners,
                vec![*expected],
                "material type {t} must be dispatched by exactly one entry, {}'s, but the entries \
                 testing for it are {:?} (looked for {literals:?})",
                expected.fragment_entry(),
                owners.iter().map(|c| c.fragment_entry()).collect::<Vec<_>>()
            );
        }

        // (c) Band edges: the bands are half-open at .5, so t + 0.5 belongs
        // to type t + 1, and the space outside 0..24.5 is the default look.
        for (t, _) in EXPECTED_CLASS_BY_TYPE.iter().take(24) {
            let edge = *t as f32 + 0.5;
            let next = EXPECTED_CLASS_BY_TYPE[*t as usize + 1].1;
            assert_eq!(shader_class(edge), next, "the band edge {edge} belongs to type {}", t + 1);
        }
        assert_eq!(shader_class(-0.5), ShaderClass::Surface, "below the type space: the default look");
        assert_eq!(shader_class(24.5), ShaderClass::People);
        assert_eq!(shader_class(26.5), ShaderClass::Surface, "above people's two types: the default look");
        assert_eq!(shader_class(super::super::materials::MATERIAL_TYPE_SCREEN), ShaderClass::Surface);

        // (d) Each switch is live in exactly ONE class, the cloud switch's
        // class keeps nothing else, and the opaque classes keep none: the
        // march's per-invocation frame is charged to cloud-shell fragments
        // and to no other material. That is the number P2 exists to move.
        for switch in ALL_BRANCH_SWITCHES {
            let owners: Vec<ShaderClass> =
                ShaderClass::ALL.iter().copied().filter(|c| c.live_branches().contains(switch)).collect();
            assert_eq!(owners.len(), 1, "{switch} must be live in exactly one class, found {owners:?}");
        }
        assert_eq!(ShaderClass::Cloud.live_branches(), &[BRANCH_CLOUD], "the cloud class keeps only the march");
        for class in ShaderClass::ALL.iter().filter(|c| c.draws_opaque()) {
            assert!(class.live_branches().is_empty(), "{class:?} draws opaque and keeps no shell branch");
        }
        // `ShaderClass::ALL` is in discriminant order: the opaque draw
        // loops index their `present` table by `class as usize`.
        for (i, class) in ShaderClass::ALL.iter().enumerate() {
            assert_eq!(*class as usize, i, "ShaderClass::ALL must list the classes in discriminant order");
        }
        // Each class entry name is unique and starts with `fs_`.
        let mut entries: Vec<&str> = ShaderClass::ALL.iter().map(|c| c.fragment_entry()).collect();
        entries.sort();
        entries.dedup();
        assert_eq!(entries.len(), ShaderClass::ALL.len(), "two classes share a fragment entry");
        assert!(entries.iter().all(|e| e.starts_with("fs_")), "class entries are fs_* names");
    }

    #[test]
    #[should_panic(expected = "not in PSO_REGISTRY")]
    fn pso_constants_panics_on_an_unregistered_label() {
        let _ = pso_constants("Some Future Pipeline");
    }

    /// THE SHADOW ATLAS TWINS (shadows rung 1b, 2026-11-12): every registered PSO that keeps
    /// HAS_SHADOW_ATLAS live has a twin, and nothing else does (a PSO that can read the atlas without
    /// a twin would keep paying for the lookups at Off: the cost this rung removes); a twin is its
    /// base PSO in every respect but the one switch. Seen red first (2026-11-12) with the skinned
    /// surface row left out of ATLAS_TWINS: "the registry's atlas-live PSOs and ATLAS_TWINS differ",
    /// left six labels, right seven.
    #[test]
    fn every_atlas_live_pso_has_a_twin_and_only_those() {
        let live: Vec<&str> = PSO_REGISTRY.iter().filter(|r| !r.dead.contains(&FEATURE_SHADOW_ATLAS)).map(|r| r.label).collect();
        let bases: Vec<&str> = ATLAS_TWINS.iter().map(|(b, _)| *b).collect();
        assert_eq!(bases, live, "the registry's atlas-live PSOs and ATLAS_TWINS differ");
        for &(base, twin) in ATLAS_TWINS {
            assert_eq!(twin, format!("{base} (no shadow atlas)"), "{base}: the twin's label says what it is");
            assert_eq!(atlas_label(base, true), base);
            assert_eq!(atlas_label(base, false), twin);
            assert_eq!(pso_row(twin), pso_row(base), "{twin}: its row is its base's");
            assert_eq!(pso_fragment_entry(twin), pso_fragment_entry(base), "{twin}: the same fragment entry");
            let mut want = pso_constants(base);
            assert!(!want.iter().any(|(n, _)| *n == FEATURE_SHADOW_ATLAS), "{base}: the base keeps the atlas");
            want.push((FEATURE_SHADOW_ATLAS, 0.0));
            assert_eq!(pso_constants(twin), want, "{twin}: its base's constants plus the atlas off");
        }
    }

    /// Each solid PSO is the one it is made of but for the one switch, with the shadow atlas and without.
    #[test]
    fn a_solid_pso_is_anothers_without_its_holes() {
        for (of, atlas) in [(SURFACE, true), (SURFACE, false), (PLANTS, true), (PLANTS, false)] {
            let (solid, whole) = (solid_label(of, atlas), atlas_label(of, atlas));
            assert_eq!((pso_row(solid), pso_fragment_entry(solid)), (pso_row(whole), pso_fragment_entry(whole)));
            let mut want = pso_constants(whole);
            assert!(!want.iter().any(|(n, _)| *n == HOLES), "{whole} may leave dots out");
            want.push((HOLES, 0.0));
            assert_eq!(pso_constants(solid), want);
        }
        assert!(PSO_REGISTRY.iter().all(|r| made_of(r.label).is_none() && !pso_constants(r.label).iter().any(|(n, _)| *n == HOLES)), "nobody else gives it up");
    }

    /// ONLY THE STREETS' GROUNDS PAY FOR THE STREETS: one PSO alone can have their stones, lines, paint and drawings, the solid surface's in all
    /// else; and in the shared code whatever draws them is asked for behind the switch.
    ///
    /// Seen red (2026-12-26) with the switch off in the solid pipelines alone: "PBR-lite Surface Render Pipeline leaves the streets out".
    #[test]
    fn only_the_paved_pso_has_the_streets_in_it() {
        for atlas in [true, false] {
            let (paved, solid) = (paved_label(atlas), solid_label(SURFACE, atlas));
            assert_eq!((pso_row(paved), pso_fragment_entry(paved)), (pso_row(solid), pso_fragment_entry(solid)));
            let mut want = pso_constants(solid);
            want.retain(|(n, _)| *n != PAVING);
            assert_eq!(want.len() + 1, pso_constants(solid).len(), "{solid} leaves the streets out");
            assert_eq!(pso_constants(paved), want);
        }
        for r in PSO_REGISTRY {
            assert!(pso_constants(r.label).contains(&(PAVING, 0.0)), "{} leaves the streets out", r.label);
        }
        let code: String = code_only(crate::renderer::shader_loader::assembled_pbr_source()).split_whitespace().collect();
        assert_eq!(code.matches("path_stones(").count(), 2, "the function and one call");
        assert!(code.contains("if(HAS_PAVING){path=path_stones("), "the stones are asked for behind the switch");
        assert!(code.contains("if(shape==MARK_ART){if(!HAS_PAVING){continue;}"), "and so are the drawings");
    }

    #[test]
    #[should_panic(expected = "has no shadow atlas twin")]
    fn a_pso_that_never_reads_the_atlas_has_no_twin_to_build() {
        let _ = atlas_label("PBR-lite Water Transparent Pipeline", false);
    }

    /// The variant decision (`atlas_step`): build the wanted variant when the one in place differs,
    /// wait while that build runs, cancel it when the level goes back first, and do nothing when the
    /// one in place is wanted. Seen red first (2026-11-12) with the cancel arm answering Nothing: "a
    /// level that goes back cancels the build", left Nothing, right Cancel.
    #[test]
    fn the_atlas_variant_is_built_waited_for_and_cancelled() {
        // In place and wanted.
        assert_eq!(atlas_step(true, true, None), AtlasStep::Nothing);
        assert_eq!(atlas_step(false, false, None), AtlasStep::Nothing);
        // Off chosen: build the twins; Full chosen while they are out: build the atlas back in.
        assert_eq!(atlas_step(true, false, None), AtlasStep::Build(false));
        assert_eq!(atlas_step(false, true, None), AtlasStep::Build(true));
        // The wanted variant is already building: wait for it.
        assert_eq!(atlas_step(true, false, Some(false)), AtlasStep::Nothing);
        assert_eq!(atlas_step(false, true, Some(true)), AtlasStep::Nothing);
        // The level went back before the build landed: the PSOs in place are wanted again.
        assert_eq!(atlas_step(true, true, Some(false)), AtlasStep::Cancel, "a level that goes back cancels the build");
        assert_eq!(atlas_step(false, false, Some(true)), AtlasStep::Cancel, "a level that goes back cancels the build");
    }

    #[test]
    #[should_panic(expected = "not in PSO_REGISTRY")]
    fn pso_fragment_entry_panics_on_an_unregistered_label() {
        let _ = pso_fragment_entry("Some Future Pipeline");
    }

    /// Fragment entry points allowed to compile the megashader WITHOUT the
    /// registry's map, by name. These are the seven cloud fullscreen passes and
    /// the emission pass: their entries are no class entry and reach no
    /// material dispatch (so
    /// there is no shell branch to switch off), and the cloud march is the
    /// program they exist to run, so a permutation would have nothing to
    /// remove. Every other fragment entry compiled from the module must be
    /// wired to `pso_constants(label)` and `pso_fragment_entry(label)`. Add
    /// a name here ONLY for an entry that is not a class entry and cannot
    /// reach one; the banner above PSO_REGISTRY lists the same eight.
    pub(super) const REGISTRY_EXEMPT_FRAGMENT_ENTRIES: &[&str] = &[
        "fs_cloud_screen",
        "fs_cloud_light_bake",
        "fs_cloud_shade",
        "fs_cloud_profile_bake",
        "fs_cloud_profile_mip",
        "fs_cloud_profile_calib",
        "fs_cloud_profile_calib_reduce",
        // The fullscreen additive emission pass (2026-09-27, the aurora above
        // the cloud deck): a pass entry, not a class entry. It calls
        // aurora_emission and nothing in any material dispatch.
        "fs_emission_pass",
        // The fullscreen additive reflections pass (2026-12-22): it shades from the surface target,
        // not from a material.
        "fs_reflect",
    ];

    /// The one builder whose fragment entry is a PARAMETER rather than the
    /// registry's: `build_cloud_fullscreen_pipeline`, which every cloud PSO
    /// goes through. Its callers supply the entry, so the test checks every
    /// `"fs_..."` literal in the impl block against the exempt list: since
    /// P3 no registry entry is ever a literal inside `impl Pipeline` (the
    /// builders take theirs from `pso_fragment_entry`), so any other literal
    /// is a PSO routed around the registry.
    const PARAMETRIC_EXEMPT_BUILDERS: [&str; 2] = ["build_cloud_fullscreen_pipeline", "build_additive_pass_pipeline"];

    /// The fragment entry a PSO descriptor names.
    #[derive(Debug)]
    enum Entry<'a> {
        /// `entry_point: Some("fs_cloud_screen")`.
        Literal(&'a str),
        /// `entry_point: Some(entry)`: a variable the builder holds.
        Ident(&'a str),
    }

    /// The fragment entry of one `create_render_pipeline` descriptor, or
    /// None when it has no fragment stage. Relies on the vertex state
    /// preceding the fragment state, which every descriptor in this file
    /// does (so the first `entry_point:` after `fragment:` is the fragment's).
    fn fragment_entry(desc: &str) -> Option<Entry<'_>> {
        let frag = desc.find("fragment:")?;
        let ep = desc[frag..].find("entry_point: Some(")?;
        let arg_start = frag + ep + "entry_point: Some(".len();
        let arg_end = arg_start + desc[arg_start..].find(')')?;
        let arg = desc[arg_start..arg_end].trim();
        Some(match arg.strip_prefix('"').and_then(|a| a.strip_suffix('"')) {
            Some(literal) => Entry::Literal(literal),
            None => Entry::Ident(arg),
        })
    }

    /// The builders must actually ASK the registry, and this test must be
    /// able to FAIL for the likeliest regression: a new builder that
    /// compiles the megashader with default options, or one that types its
    /// own fragment entry. An adversarial review of the first version showed
    /// it could not (it asserted one spelling of "default", it compared
    /// counts a non-asking builder does not perturb, and its scan started
    /// after the cloud builders). So this version reads the WHOLE `impl
    /// Pipeline` block, finds every `create_render_pipeline` descriptor, and
    /// judges each on its own: every one of its `compilation_options:` sites
    /// is wired to `&constants` from `pso_constants(label)` AND its fragment
    /// entry is the `entry` from `pso_fragment_entry(label)` (or absent), OR
    /// its fragment entry is one of the exempt cloud entries above. Proven
    /// red by adding a builder spelled `compilation_options:
    /// Default::default()` with a class fragment entry (the reviewer's
    /// mutation), and again in P3 by typing `entry_point: Some("fs_surface")`
    /// into make_pbr (now build_class_pso; the test named the literal and the line), then
    /// restored.
    #[test]
    fn every_megashader_pso_builder_asks_the_registry() {
        let me = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/src/renderer/pipeline.rs"))
            .expect("pipeline.rs readable");
        // The scan window: the whole `impl Pipeline` block, cloud helpers
        // included, up to the registry banner (which keeps this test
        // module's own text out of it).
        let start = me.find("\nimpl Pipeline {").expect("impl Pipeline block");
        let end = me.find("// ── SHADER PERMUTATIONS").expect("registry banner");
        assert!(start < end, "the impl block must precede the registry banner");
        let region = &me[start..end];
        assert!(
            !region.contains("#[cfg(test)]"),
            "the scan window must hold builders only, never test text"
        );
        let code = code_only(region);
        const OPTIONS_KEY: &str = "compilation_options:";
        const REGISTRY_FORM: &str = "wgpu::PipelineCompilationOptions{constants:&constants,";

        let mut descriptors = 0usize;
        let mut sites_seen = 0usize;
        let mut registry_builders: Vec<&str> = Vec::new();
        let mut from = 0usize;
        while let Some(rel) = code[from..].find("create_render_pipeline(") {
            let at = from + rel;
            descriptors += 1;
            let open = at + code[at..].find('{').expect("a descriptor opens a brace");
            let close = matching_brace(&code, open);
            let desc = &code[at..=close];
            from = close;

            // The builder this descriptor belongs to: the nearest `fn` or
            // closure (`= |`) opening before it, named for the messages.
            let builder_start = [
                code[..at].rfind("\n    fn "),
                code[..at].rfind("\n    pub fn "),
                code[..at].rfind("= |"),
            ]
            .into_iter()
            .flatten()
            .max()
            .expect("a builder encloses every descriptor");
            // The `fn` patterns match starting AT the newline before the
            // signature; step past it so the line lookup lands on the
            // signature line, not the (blanked) doc comment above it.
            let name_from = builder_start + usize::from(code.as_bytes()[builder_start] == b'\n');
            let line_start = code[..name_from].rfind('\n').map_or(0, |p| p + 1);
            let builder_line = code[line_start..].lines().next().unwrap_or("");
            let builder_name = builder_line
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .filter(|w| !w.is_empty())
                .find(|w| !matches!(*w, "pub" | "fn" | "let" | "mut"))
                .unwrap_or("?");
            let builder_text = &code[builder_start..at];

            // Every stage's compilation options in this descriptor.
            let mut sites = Vec::new();
            let mut f = 0;
            while let Some(r) = desc[f..].find(OPTIONS_KEY) {
                sites.push(f + r);
                f = f + r + 1;
            }
            sites_seen += sites.len();
            assert!(!sites.is_empty(), "{builder_name}: a PSO descriptor with no compilation options?");
            // Whitespace-insensitive: the site must read
            // `wgpu::PipelineCompilationOptions { constants: &constants, ...`
            let registry_wired = |p: usize| -> bool {
                let tail: String = desc[p + OPTIONS_KEY.len()..]
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .take(REGISTRY_FORM.len())
                    .collect();
                tail == REGISTRY_FORM
            };
            let all_wired = sites.iter().all(|&p| registry_wired(p));
            let entry = fragment_entry(desc);

            if all_wired {
                // `&constants` must be the registry's map for THIS label,
                // not some other local, and the lookup must key on the PSO's
                // own label so the registry row and the PSO cannot disagree.
                assert!(
                    builder_text.contains("let constants = pso_constants(label);"),
                    "{builder_name}: wires `&constants` into its compilation options but never \
                     asks the registry for it (expected `let constants = pso_constants(label);` \
                     before the descriptor)"
                );
                assert!(
                    desc.contains("label: Some(label),"),
                    "{builder_name}: the registry lookup must key on the PSO's own label \
                     (`label: Some(label),`)"
                );
                // And the fragment ENTRY must be the registry's too (P3):
                // `let entry = pso_fragment_entry(label)` in the builder and
                // `entry_point: Some(entry)` in the descriptor, or no
                // fragment stage at all.
                assert!(
                    builder_text.contains("let entry = pso_fragment_entry(label)"),
                    "{builder_name}: asks the registry for its constants but not for its fragment \
                     entry (expected `let entry = pso_fragment_entry(label)` before the descriptor)"
                );
                match entry {
                    Some(Entry::Ident("entry")) | None => {}
                    Some(other) => panic!(
                        "{builder_name}: a registry PSO's fragment entry must be `Some(entry)` from \
                         pso_fragment_entry(label), found {other:?}"
                    ),
                }
                registry_builders.push(builder_name);
            } else {
                // Some stage compiles without the registry's map. Allowed
                // ONLY for an exempt fragment entry.
                match entry {
                    Some(Entry::Literal(name)) => assert!(
                        REGISTRY_EXEMPT_FRAGMENT_ENTRIES.contains(&name),
                        "{builder_name}: compiles the megashader for fragment entry {name:?} \
                         without asking the registry (pso_constants(label)); only these entries \
                         are exempt: {REGISTRY_EXEMPT_FRAGMENT_ENTRIES:?}"
                    ),
                    Some(Entry::Ident(param)) => assert!(
                        PARAMETRIC_EXEMPT_BUILDERS.contains(&builder_name),
                        "{builder_name}: compiles the megashader without the registry's map for \
                         a fragment entry held in a variable ({param}); only \
                         {PARAMETRIC_EXEMPT_BUILDERS:?} may do that, and only for the exempt pass \
                         entries"
                    ),
                    None => panic!(
                        "{builder_name}: compiles the megashader without asking the registry and \
                         has no fragment entry to be exempt by; wire it to pso_constants(label)"
                    ),
                }
            }
        }

        // Nothing slipped past the descriptor walk.
        assert!(descriptors >= 5, "expected at least the five known PSO descriptors, found {descriptors}");
        assert_eq!(
            sites_seen,
            code.matches(OPTIONS_KEY).count(),
            "a compilation_options site sits outside every PSO descriptor"
        );
        // `build_class_pso` was the `make_pbr` closure until 2026-10-18,
        // when the background cloud build needed to call it from its own
        // thread.
        for known in ["build_patch_render", "build_patch_shadow", "build_class_pso", "make_shadow"] {
            assert!(
                registry_builders.contains(&known),
                "{known} no longer asks the registry (or was renamed; update this list)"
            );
        }
        // Every registered label is built by some builder in the block.
        for row in PSO_REGISTRY {
            assert!(
                code.contains(&format!("\"{}\"", row.label)),
                "registry label {:?} is not built by any builder in impl Pipeline",
                row.label
            );
        }

        // The parametric exempt builder takes its entry from its callers, so
        // pin every `"fs_..."` literal in the block: since P3 a registry
        // entry is NEVER a literal here (the builders take theirs from
        // pso_fragment_entry), so every literal must be an exempt name, and
        // every exempt name must still be built.
        let mut fs_literals: Vec<(usize, &str)> = Vec::new();
        let mut f = 0;
        while let Some(r) = code[f..].find("\"fs_") {
            let p = f + r + 1;
            let e = p + code[p..].find('"').expect("an unterminated string literal?");
            fs_literals.push((p, &code[p..e]));
            f = e + 1;
        }
        for (p, lit) in &fs_literals {
            assert!(
                REGISTRY_EXEMPT_FRAGMENT_ENTRIES.contains(lit),
                "fragment entry {lit:?} (pipeline.rs line {}) is typed as a literal inside impl \
                 Pipeline; a registry PSO must take its entry from pso_fragment_entry(label), and \
                 only the exempt cloud entries may be literals",
                line_of(&me, start + *p)
            );
        }
        for name in REGISTRY_EXEMPT_FRAGMENT_ENTRIES {
            assert!(
                fs_literals.iter().any(|(_, l)| l == name),
                "exempt entry {name:?} is no longer built anywhere in impl Pipeline; \
                 remove it from the exempt list"
            );
        }
        // And the class entries the registry names are none of the exempt
        // ones (a class cannot be routed through the exempt builder).
        for class in ShaderClass::ALL {
            assert!(
                !REGISTRY_EXEMPT_FRAGMENT_ENTRIES.contains(&class.fragment_entry()),
                "{class:?}'s entry is in the exempt list"
            );
        }
    }
}

/// Build a bind group for `camera_bind_group_layout`.
///
/// EVERY binding the layout declares is listed here, exactly once, and this is
/// the only place in the renderer that lists them. There used to be FOUR
/// hand-written copies, so adding binding 4 for the environment regions meant
/// finding and editing all four.
///
/// That is not a hypothetical cost. The v0.1029 incident was this exact shape
/// one layout earlier: a texture binding was added, two of three creation sites
/// were updated, and the missed one was built lazily when a textured material
/// loaded - so menu-only boots stayed green for TEN releases while every world
/// entry died on a wgpu validation error. A single constructor makes the class
/// of bug impossible rather than merely documented.
///
/// `camera` is a parameter because the shadow pass binds the light camera here.
/// It is a buffer BINDING rather than a buffer because the shadow atlas's views
/// share one buffer, each group binding its own slot of it (2026-11-11,
/// renderer/local_shadows.rs: one upload a frame instead of one per view); every
/// other caller passes `buffer.as_entire_buffer_binding()`.
/// The other four are always the same buffers; the shadow pass never reads the
/// lights storage buffer, but the layout requires something bound, so it shares
/// the main one.
pub fn camera_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    label: &str,
    camera: wgpu::BufferBinding<'_>,
    lights: &wgpu::Buffer,
    tile_counts: &wgpu::Buffer,
    tile_indices: &wgpu::Buffer,
    env_regions: &wgpu::Buffer,
    room_gi: &super::room_probes_gpu::RoomGi,
    shadows: ShadowAtlasBinding<'_>,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Buffer(camera) },
            wgpu::BindGroupEntry { binding: 1, resource: lights.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: tile_counts.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: tile_indices.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: env_regions.as_entire_binding() },
            // Room GI rung 1 (2026-09-27): the probe atlas, its sampler and
            // the room table (renderer/room_probes_gpu.rs).
            wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&room_gi.atlas_view) },
            wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::Sampler(&room_gi.sampler) },
            wgpu::BindGroupEntry { binding: 7, resource: room_gi.rooms_buf.as_entire_binding() },
            // The shadow atlas (2026-11-10): the atlas (or its 1x1 stand-in), its comparison
            // sampler and its table (renderer/local_shadows.rs).
            wgpu::BindGroupEntry { binding: 8, resource: wgpu::BindingResource::TextureView(shadows.atlas) },
            wgpu::BindGroupEntry { binding: 9, resource: wgpu::BindingResource::Sampler(shadows.sampler) },
            wgpu::BindGroupEntry { binding: 10, resource: shadows.table.as_entire_binding() },
            // The transmittance atlas beside it (2026-11-13, renderer/shadow_transmit.rs), or its stand-in.
            wgpu::BindGroupEntry { binding: 11, resource: wgpu::BindingResource::TextureView(shadows.transmit) },
            // The colour pyramid behind the films and its sampler (2026-11-13, renderer/film_blur.rs).
            wgpu::BindGroupEntry { binding: 12, resource: wgpu::BindingResource::TextureView(shadows.film_behind) },
            wgpu::BindGroupEntry { binding: 13, resource: wgpu::BindingResource::Sampler(shadows.film_sampler) },
            // The marks on surfaces (2026-12-23, renderer/surface_marks.rs).
            wgpu::BindGroupEntry { binding: 14, resource: shadows.marks.buffer().as_entire_binding() },
        ],
    })
}

/// What group 0 binds at 8-10 (2026-11-10, renderer/local_shadows.rs): the shadow atlas, its
/// comparison sampler and its table. The colour passes and the sun shadow pass bind the atlas itself
/// (`LocalShadows::colour_binding`); the atlas pass binds the 1x1 stand-in, because the atlas is its
/// own depth attachment and wgpu refuses a texture sampled and written in one pass.
pub struct ShadowAtlasBinding<'a> {
    pub atlas: &'a wgpu::TextureView,
    pub sampler: &'a wgpu::Sampler,
    pub table: &'a wgpu::Buffer,
    /// Binding 11: the transmittance atlas (renderer/shadow_transmit.rs), or its 1x1 stand-in.
    pub transmit: &'a wgpu::TextureView,
    /// Bindings 12-13: the colour pyramid behind the frosted films (renderer/film_blur.rs), or its
    /// 1x1 stand-in, and its sampler. Not the shadow atlas's, but read in the same tail of the
    /// frame and bound by the same callers, so it rides here rather than widen every call.
    pub film_behind: &'a wgpu::TextureView,
    pub film_sampler: &'a wgpu::Sampler,
    pub marks: &'a super::surface_marks::SurfaceMarks,
}

/// TEMPORAL ANTI-ALIASING'S MOTION LINT (2026-11-13, renderer/taa.rs): every megashader PSO that
/// draws colour into the scene takes its targets from `taa::scene_targets`, so it writes the motion
/// target (all of it when it writes depth, the responsive mask when it blends). A new opaque pass
/// built with a single colour target would write no motion: its surfaces would reproject by the
/// background's motion and smear. This scans the PIPELINE LIST (every builder in src/renderer that
/// asks the registry for a fragment entry) rather than trusting a list typed here.
#[cfg(test)]
mod taa_motion_tests {
    use super::source_tests_support::matching_brace;
    use super::*;

    /// The builders in `code` that compile a registry fragment entry with colour targets, each with
    /// whether its targets come from `scene_targets`. A builder whose targets are `&[]` (a shadow
    /// PSO) has no colour and is skipped.
    fn colour_builders(code: &str) -> Vec<(String, bool)> {
        let mut out = Vec::new();
        let mut at = 0;
        while let Some(i) = code[at..].find("fn ") {
            let start = at + i;
            at = start + 3;
            let name: String = code[start + 3..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            // '\u{7b}' is the opening brace: a bare one in a character literal would unbalance
            // `matching_brace` over this very module (seen 2026-11-13, "unbalanced braces").
            let Some(open_rel) = code[start..].find('\u{7b}') else { break };
            // A signature runs to its first brace; a `;` first is a declaration without a body.
            if code[start..start + open_rel].contains(';') {
                continue;
            }
            let open = start + open_rel;
            let close = matching_brace(code, open);
            let body = &code[open..close];
            if body.contains("pso_fragment_entry(") && body.contains("create_render_pipeline") {
                let flat: String = body.split_whitespace().collect();
                if !flat.contains("targets:&[],") {
                    out.push((name, flat.contains("scene_targets(")));
                }
            }
            at = close;
        }
        out
    }

    /// `code` without its `#[cfg(test)] mod` blocks (a test that quotes a builder is not one). The
    /// opening brace is searched for as `'{'`: a bare brace in a character literal would
    /// unbalance `matching_brace` over this very module (seen 2026-11-13, "unbalanced braces").
    fn strip_test_modules(code: &str) -> String {
        let mut out = String::new();
        let mut at = 0;
        while let Some(i) = code[at..].find("#[cfg(test)]") {
            let start = at + i;
            let after = &code[start + 12..];
            let trimmed = after.trim_start();
            if !trimmed.starts_with("mod ") {
                out.push_str(&code[at..start + 12]);
                at = start + 12;
                continue;
            }
            out.push_str(&code[at..start]);
            // `mod name;` (a module in a file of its own) has no body here: skip just the line.
            let semi = after.find(';').unwrap_or(usize::MAX);
            let brace = after.find('\u{7b}').unwrap_or(usize::MAX);
            if semi < brace {
                at = start + 12 + semi + 1;
                continue;
            }
            let open = start + 12 + brace;
            at = matching_brace(code, open) + 1;
        }
        out.push_str(&code[at..]);
        out
    }

    /// `code` with the inside of every string and character literal blanked to spaces (lengths and
    /// line breaks kept), so a brace in `"{"` or a character literal cannot unbalance
    /// `matching_brace` (seen 2026-11-13: "unbalanced braces" from the other test modules' `find`
    /// calls). Raw strings (`r#"..."#`) included; a lifetime (`'a`) is left alone.
    fn blank_literals(code: &str) -> String {
        // One pass over the source: line and block comments (nested), strings, raw and byte strings,
        // and character literals all blanked to spaces, so neither a quote in a comment nor a brace
        // in a literal can mislead the brace matching. Checked against every file in src/renderer
        // (a twin of this pass balanced all of them, 2026-11-13).
        let b = code.as_bytes();
        let mut out = b.to_vec();
        let blank = |out: &mut Vec<u8>, from: usize, to: usize| {
            for o in out.iter_mut().take(to).skip(from) {
                if *o != b'\n' && *o != b'\r' {
                    *o = b' ';
                }
            }
        };
        let ident = |k: usize| b[k].is_ascii_alphanumeric() || b[k] == b'_';
        let at = |k: usize| b.get(k).copied().unwrap_or(0);
        let mut i = 0;
        while i < b.len() {
            let c = b[i];
            if c == b'/' && at(i + 1) == b'/' {
                let mut j = i;
                while j < b.len() && b[j] != b'\n' {
                    j += 1;
                }
                blank(&mut out, i, j);
                i = j;
                continue;
            }
            if c == b'/' && at(i + 1) == b'*' {
                let (mut depth, mut j) = (1, i + 2);
                while j < b.len() && depth > 0 {
                    if b[j] == b'/' && at(j + 1) == b'*' {
                        depth += 1;
                        j += 2;
                    } else if b[j] == b'*' && at(j + 1) == b'/' {
                        depth -= 1;
                        j += 2;
                    } else {
                        j += 1;
                    }
                }
                blank(&mut out, i, j);
                i = j;
                continue;
            }
            if (c == b'r' || c == b'b') && (i == 0 || !ident(i - 1)) {
                let mut j = i + 1;
                if c == b'b' && at(j) == b'r' {
                    j += 1;
                }
                let mut hashes = 0;
                while at(j) == b'#' {
                    hashes += 1;
                    j += 1;
                }
                if at(j) == b'"' && (c == b'r' || at(i + 1) == b'r') {
                    let close: String = std::iter::once('"').chain(std::iter::repeat('#').take(hashes)).collect();
                    let body = j + 1;
                    let end = code[body..].find(&close).map_or(b.len(), |e| body + e);
                    blank(&mut out, body, end);
                    i = end + close.len();
                    continue;
                }
            }
            if c == b'"' {
                let mut j = i + 1;
                while j < b.len() && b[j] != b'"' {
                    j += if b[j] == b'\\' { 2 } else { 1 };
                }
                blank(&mut out, i + 1, j.min(b.len()));
                i = j + 1;
                continue;
            }
            if c == b'\'' {
                if at(i + 1) == b'\\' {
                    if let Some(e) = code[i + 2..].find('\'') {
                        blank(&mut out, i + 1, i + 2 + e);
                        i = i + 3 + e;
                        continue;
                    }
                }
                // One UTF-8 character then a quote is a character literal; anything else a lifetime.
                let lead = at(i + 1);
                let n = if lead >= 0xf0 { 4 } else if lead >= 0xe0 { 3 } else if lead >= 0xc0 { 2 } else { 1 };
                if at(i + 1 + n) == b'\'' {
                    blank(&mut out, i + 1, i + 1 + n);
                    i += 2 + n;
                    continue;
                }
            }
            i += 1;
        }
        String::from_utf8(out).unwrap_or_else(|_| code.to_string())
    }

    /// The scanner reports a builder that hands its PSO one colour target (a positive control, so a
    /// scanner that matches nothing cannot pass by accident).
    #[test]
    fn the_scanner_finds_a_builder_without_motion() {
        let synthetic = "fn build_new_pass(d: &D) -> P {\n    let entry = pso_fragment_entry(label);\n    d.create_render_pipeline(&Desc { fragment: Some(F { targets: &[Some(ColorTargetState { format: scene_format })] }) })\n}\n\
                         fn build_ok(d: &D) -> P {\n    let entry = pso_fragment_entry(label);\n    d.create_render_pipeline(&Desc { fragment: Some(F { targets: &super::taa::scene_targets(f, b, true) }) })\n}\n\
                         fn build_shadow(d: &D) -> P {\n    let entry = pso_fragment_entry(label);\n    d.create_render_pipeline(&Desc { fragment: Some(F { targets: &[], }) })\n}\n";
        let found = colour_builders(synthetic);
        assert_eq!(found, vec![("build_new_pass".to_string(), false), ("build_ok".to_string(), true)]);
    }

    /// Every colour PSO builder of the megashader writes the motion target. Seen red 2026-11-13 with
    /// `build_class_pso` handed its old single colour target: "build_class_pso builds a scene PSO
    /// without the motion target".
    #[test]
    fn every_scene_pso_writes_motion() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("src/renderer");
        let mut builders = Vec::new();
        for e in std::fs::read_dir(&dir).expect("src/renderer").flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("rs") {
                continue;
            }
            let code = strip_test_modules(&blank_literals(&std::fs::read_to_string(&p).expect("read")));
            for (name, ok) in colour_builders(&code) {
                assert!(ok, "{name} ({}) builds a scene PSO without the motion target: take its targets from taa::scene_targets", p.display());
                builders.push(name);
            }
        }
        builders.sort();
        // The three that exist today: the class PSOs (opaque, transparent, overlay, the clouds), the
        // terrain batch and the vertex-skinned bodies. Fewer means the scanner lost one.
        for want in ["build_class_pso", "build_patch_render", "build_skinned_surface_pso", "build_single_hairs_pso"] {
            assert!(builders.iter().any(|b| b == want), "{want} not found among {builders:?}");
        }
    }

    /// The motion each fixed-function state writes: a depth-writing PSO (opaque, overlay) all four
    /// channels, replaced; a blended one only the responsive mask, as the larger value.
    #[test]
    fn the_motion_follows_the_state() {
        let f = wgpu::TextureFormat::Rgba16Float;
        for (state, writes_all) in [(OPAQUE_STATE, true), (OVERLAY_STATE, true), (TRANSPARENT_STATE, false), (SHELL_TRANSPARENT_STATE, false)] {
            let (blend, _, depth_write) = state;
            let t = super::super::taa::scene_targets(f, blend, depth_write);
            let colour = t[0].as_ref().expect("colour");
            assert_eq!(colour.blend, Some(blend));
            // The surface target (renderer/reflect.rs): an opaque PSO writes it, a blended one never.
            let surf = t[3].as_ref().expect("every scene PSO has the surface target");
            assert_eq!((surf.format, surf.blend), (super::super::reflect::SURF_FORMAT, None));
            assert_eq!(surf.write_mask, if writes_all { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::empty() });
            // So with its word on its light, for the near shade (renderer/near_shade.rs).
            let near = t[2].as_ref().expect("every scene PSO has the near shade's target");
            assert_eq!((near.format, near.blend, near.write_mask), (super::super::near_shade::SHARE_FORMAT, None, surf.write_mask));
            let motion = t[1].as_ref().expect("every scene PSO has the motion target");
            assert_eq!(motion.format, super::super::taa::MOTION_FORMAT);
            if writes_all {
                assert_eq!(motion.write_mask, wgpu::ColorWrites::ALL);
                assert_eq!(motion.blend, None);
            } else {
                assert_eq!(motion.write_mask, wgpu::ColorWrites::BLUE, "a blended surface writes only the responsive mask");
                assert_eq!(motion.blend.map(|b| b.color.operation), Some(wgpu::BlendOperation::Max));
            }
        }
    }
}
