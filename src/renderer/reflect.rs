//! REFLECTIONS ON EVERY GLOSSY SURFACE (2026-12-22, docs/design/renderer-roadmap.md section 4, rung 3a).
//!
//! Until now a surface reflected lamps and the Sun as spots of light, a mirror drew its room again, and
//! nothing between the two reflected anything: a tiled floor, a painted panel or a chrome tap was lit
//! as chalk. Here every opaque surface gets the other half.
//!
//! HOW. Every opaque pass writes one more target beside its colour and its motion: the SURFACE target
//! ([`SURF_FORMAT`], 8 bytes a pixel, packed by `surf_pack` in 00-bindings-vertex.wgsl): the normal, the
//! roughness, the colour a mirror of it would have, how open the spot is and where it is. In the same
//! breath the surface lights itself as chalk, less what its gloss sends off (`surf_ambient`,
//! 86-shiny.wgsl). After the opaque scene, before anything see-through, one full-screen pass
//! (`fs_reflect`, 96-reflect.wgsl) adds what each glossy pixel mirrors: its room, from the picture taken
//! of it ([`super::room_capture`]) or from its bare faces, a ring's far side and ground, or the sky
//! ([`super::sky_cube`]).
//!
//! WHY A PASS, and not a few more samples in each surface: the megashader has no room for more pictures
//! (docs/ai/renderer.md), a pixel is shaded once here however many surfaces were drawn under it, and
//! the rung after this one (reflections traced on the screen) replaces what this pass reads, in this one
//! place.
//!
//! WHAT IT LEAVES OUT. People, and what stands on an open deck or a planet: the next rung. See-through
//! surfaces, which write no surface target: a model of clear glass keeps its own path (`shiny_ambient`).
//! Cloth, whose shine is its fibres' (`finish_ambient`; skin, a clear coat and an eye leave the pass their upper
//! layer, `finish_mirror`). Mirrors and camera screens, which draw without this pass and take that path too; the big
//! screenshot has it.
//!
//! THE LEVELS are data (data/gui/reflection_levels.json): how many rooms have a picture and how sharp.
//! Off (Settings > Graphics > Surface reflections, the showcase `reflections` "off"): the pass does not run
//! and every surface is drawn as before it; only a model with its own metal and gloss still
//! reflects its room, in its own shader.

use std::cell::Cell;

use glam::{Mat4, Vec3};

use serde::Deserialize;

use super::{lightning, room_capture, sky_cube, Camera, Renderer};

/// The levels' file (Settings > Graphics > Surface reflections).
pub const LEVELS_PATH: &str = "data/gui/reflection_levels.json";
/// The level a new player gets, and the one an unknown id falls back to.
pub const DEFAULT_LEVEL: &str = "high";

/// One level of Settings > Graphics > Surface reflections.
#[derive(Clone, Debug, Deserialize)]
pub struct ReflectionLevel {
    /// Its name is `graphics.surface_reflections_choice.<id>`.
    pub id: String,
    /// Whether surfaces reflect at all.
    #[serde(default = "yes")]
    pub on: bool,
    /// How many rooms near you have a picture of their own (0 = every room is an empty box).
    #[serde(default)]
    pub rooms: u32,
    /// Each face's side in texels: a power of two.
    #[serde(default = "least_side")]
    pub side: u32,
}

fn yes() -> bool {
    true
}

fn least_side() -> u32 {
    128
}

#[derive(Deserialize)]
struct LevelsFile {
    levels: Vec<ReflectionLevel>,
}

/// The levels from `text` (the file's contents), held to what the renderer can draw: a side of 32 to 512, a
/// power of two, and at most 32 rooms. With no file, or one that does not parse, the one level reflects
/// the sky and the bare rooms.
pub fn parse_levels(text: Option<&str>) -> Vec<ReflectionLevel> {
    let parsed = text.and_then(|t| match serde_json::from_str::<LevelsFile>(t) {
        Ok(f) => Some(f.levels),
        Err(e) => {
            log::warn!("[Reflections] {LEVELS_PATH} does not parse ({e}); Surface reflections offers one level");
            None
        }
    });
    let mut out: Vec<ReflectionLevel> = Vec::new();
    for mut l in parsed.unwrap_or_default() {
        if l.id.is_empty() || out.iter().any(|k| k.id == l.id) {
            continue;
        }
        l.side = l.side.clamp(32, 512).next_power_of_two().min(512);
        l.rooms = if l.on { l.rooms.min(32) } else { 0 };
        out.push(l);
    }
    if out.is_empty() {
        out.push(ReflectionLevel { id: DEFAULT_LEVEL.to_string(), on: true, rooms: 0, side: least_side() });
    }
    out
}

/// Every level, from the file, read once a run (a change to it takes effect at the next start).
pub fn levels() -> &'static [ReflectionLevel] {
    static LEVELS: std::sync::OnceLock<Vec<ReflectionLevel>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| {
        let text = std::fs::read_to_string(LEVELS_PATH).ok();
        if text.is_none() {
            log::warn!("[Reflections] {LEVELS_PATH} not found; Surface reflections offers one level");
        }
        parse_levels(text.as_deref())
    })
}

pub fn is_level(id: &str) -> bool {
    levels().iter().any(|l| l.id == id)
}

/// The level `id` names, or the default's for an id the file does not list.
pub fn level(id: &str) -> &'static ReflectionLevel {
    let all = levels();
    all.iter().find(|l| l.id == id).or_else(|| all.iter().find(|l| l.id == DEFAULT_LEVEL)).unwrap_or(&all[0])
}

/// How many rooms have a picture on the last frame, for Settings > Graphics to say.
static NOW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn rooms_now() -> u32 {
    NOW.load(std::sync::atomic::Ordering::Relaxed)
}

/// The surface target: two 32-bit words a pixel. With the colour, the motion and the near shade's share
/// that is 28 of the 32 bytes a pixel every WebGPU card gives (`max_color_attachment_bytes_per_sample`, which counts four
/// 8-bit channels as 8 bytes, so a target of integers is the tighter fit).
pub const SURF_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg32Uint;

/// GPU twin of `ReflectUniforms` in 96-reflect.wgsl. Seven vec4s, no padding.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ReflectUniforms {
    pub cam_pos: [f32; 4],
    pub cam_fwd: [f32; 4],
    pub cam_right: [f32; 4],
    pub cam_up: [f32; 4],
    pub flags: [f32; 4],
    pub sky_up: [f32; 4],
    pub sky_sun: [f32; 4],
}

/// The sky over the eye: its up, and the Sun's direction.
#[derive(Clone, Copy, Debug)]
pub struct SkyOver {
    pub up: Vec3,
    pub sun: Vec3,
}

/// The pass's view of a camera: `view` and `proj` as the scene is drawn (reverse Z, no jitter), `eye` where
/// it stands and `jitter` this frame's shift in NDC.
///
/// The ray through a point of the screen comes from the projection itself, so a lens shifted to one side
/// (a page beside the world) and a mirror's leaning one are right too.
pub fn uniforms(view: Mat4, proj: Mat4, eye: Vec3, jitter: [f32; 2], sky: Option<SkyOver>) -> ReflectUniforms {
    let row = |i: usize| view.row(i).truncate();
    let (right, up, fwd) = (row(0), row(1), -row(2));
    let p = proj.to_cols_array_2d();
    // clip.x = p00 x + p20 z and clip.w = -z, so one metre ahead lies at NDC p00 x - p20.
    let mid = [jitter[0] - p[2][0], jitter[1] - p[2][1]];
    let (on, over) = sky.map_or((0.0, SkyOver { up: Vec3::Y, sun: Vec3::X }), |s| (1.0, s));
    let sun = sky_cube::level_toward(over.sun, over.up);
    ReflectUniforms {
        cam_pos: [eye.x, eye.y, eye.z, 1.0 / p[0][0]],
        cam_fwd: [fwd.x, fwd.y, fwd.z, 1.0 / p[1][1]],
        cam_right: [right.x, right.y, right.z, p[2][2]],
        cam_up: [up.x, up.y, up.z, p[3][2]],
        // The scene pass is under the same sky: a person or a home on the ground.
        flags: [mid[0], mid[1], on, on],
        sky_up: [over.up.x, over.up.y, over.up.z, 0.0],
        sky_sun: [sun.x, sun.y, sun.z, 0.0],
    }
}

/// One entry of the pass's group.
fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty, count: None }
}

fn picture(sample_type: wgpu::TextureSampleType, view_dimension: wgpu::TextureViewDimension) -> wgpu::BindingType {
    wgpu::BindingType::Texture { sample_type, view_dimension, multisampled: false }
}

/// Group 1 of the pass (96-reflect.wgsl): its uniform, the scene's depth, surface and motion, the sky, the
/// rooms' pictures and which room has which.
pub fn bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("Reflections Bind Group Layout"),
        entries: &[
            entry(
                3,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<ReflectUniforms>() as u64),
                },
            ),
            entry(4, picture(wgpu::TextureSampleType::Depth, wgpu::TextureViewDimension::D2)),
            entry(5, picture(wgpu::TextureSampleType::Uint, wgpu::TextureViewDimension::D2)),
            entry(6, picture(wgpu::TextureSampleType::Float { filterable: false }, wgpu::TextureViewDimension::D2)),
            entry(7, picture(wgpu::TextureSampleType::Float { filterable: true }, wgpu::TextureViewDimension::Cube)),
            entry(8, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            entry(
                9,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(ROWS_BYTES),
                },
            ),
            entry(10, picture(wgpu::TextureSampleType::Float { filterable: true }, wgpu::TextureViewDimension::CubeArray)),
        ],
    })
}

/// Past this far up from where the clouds begin there is no cover (`CLOUD_MAP_TOP_M` in 08-sky-light.wgsl).
pub const CLOUD_TOP_M: f32 = 1500.0;
const ROWS_BYTES: u64 = 16 * super::room_probes::FACE_ROOMS as u64;

/// The reflections' state on the renderer.
pub struct Reflect {
    /// Settings > Graphics > Surface reflections: a level's id.
    pub level: String,
    /// The rig's showcase pin (`{"reflections":"off"}`): None follows Settings.
    pub pin: Option<String>,
    /// The rooms' pictures.
    pub rooms: room_capture::RoomCaptures,
    /// From the frame's start until its pass has run: the main view's opaque passes leave the mirror half
    /// of a glossy surface to it (`camera.taa_hash.w`).
    follows: Cell<bool>,
    /// The same for the big screenshot's own view.
    follows_view: Cell<bool>,
    cube: sky_cube::SkyCube,
    params: wgpu::Buffer,
    rows: wgpu::Buffer,
}

impl Reflect {
    pub fn new(device: &wgpu::Device, sky_table: &wgpu::TextureView) -> Self {
        let buffer = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
        };
        Self {
            level: DEFAULT_LEVEL.to_string(),
            pin: None,
            rooms: room_capture::RoomCaptures::new(device),
            follows: Cell::new(false),
            follows_view: Cell::new(false),
            cube: sky_cube::SkyCube::new(device, sky_table),
            params: buffer("Reflections Params", std::mem::size_of::<ReflectUniforms>() as u64),
            rows: buffer("Reflections Rooms", ROWS_BYTES),
        }
    }

    /// The level in force: the pin, else the setting.
    pub fn level_now(&self) -> &'static ReflectionLevel {
        level(self.pin.as_deref().unwrap_or(&self.level))
    }

    /// Whether the pass runs.
    pub fn wanted(&self) -> bool {
        self.level_now().on
    }

    /// The sky cube's (the rooms' pictures are `vram.room_pictures`).
    pub fn vram_bytes(&self) -> u64 {
        sky_cube::bytes()
    }
}

impl Renderer {
    /// The main view's frame begins (`taa_begin_frame`).
    pub(super) fn reflect_begin_frame(&self) {
        self.reflect.follows.set(self.reflect.wanted());
    }

    /// The big screenshot's own view begins (`engine/ipc.rs`): it gets the pass as the window does.
    pub fn reflect_begin_view(&self) {
        self.reflect.follows_view.set(self.reflect.wanted());
    }

    /// Whether the pass being drawn is followed by the reflections pass.
    pub(super) fn reflections_follow(&self) -> bool {
        if self.side_view_active() {
            false
        } else if self.offscreen_view_active() {
            self.reflect.follows_view.get()
        } else {
            self.reflect.follows.get()
        }
    }

    /// What lights the sky and the ground the glossy things outdoors mirror, as 08-sky-light.wgsl has it.
    fn cube_sky(&self, camera: &Camera, over: SkyOver) -> sky_cube::CubeSky {
        let eye = camera.drawn_from();
        let ahead = sky_cube::level_toward(over.sun, over.up);
        let (_, colour, strength) = self.celestial_light;
        let leads = self.moon.map_or(over.sun, |m| m.dir);
        let [[.., known], _, [x, y, z, base]] = self.cloud_shade_rows(eye);
        let height = (eye - Vec3::new(x, y, z)).length();
        let [flash @ .., power] = self.lightning.row();
        let to = Vec3::from(flash) - eye;
        let on_level = 0.5 * (to.normalize_or_zero().dot(over.up).max(0.0) + 1.0) * power / to.length_squared().max(lightning::NEAREST_M.powi(2));
        sky_cube::CubeSky {
            day: Vec3::from(colour) * (strength * leads.normalize_or_zero().dot(over.up).max(0.0) / std::f32::consts::PI),
            moon: self.moon.map(|m| (Vec3::from(m.above), sky_cube::level_in_cube(m.dir, over.up, ahead))),
            flash: Vec3::from(lightning::COLOR) * on_level,
            // Among the clouds and over them there is less and less of a cover (`cloud_shade`).
            clouds: known * (1.0 - ((height - base) / CLOUD_TOP_M).clamp(0.0, 1.0)),
            snow_m: camera.cover[0][2],
            exposure: camera.exposure,
        }
    }

    /// Add what the glossy surfaces of this view mirror, onto `view`: after the opaque scene, before the
    /// see-through things. `sun_dir` is the celestial pass's. Every pass after it draws its own whole light.
    pub fn render_reflections_onto(&self, camera: &Camera, sun_dir: Vec3, view: &wgpu::TextureView) {
        if !self.reflections_follow() {
            return;
        }
        let main = !self.offscreen_view_active();
        if main { &self.reflect.follows } else { &self.reflect.follows_view }.set(false);
        let _cost = humanity_core::frame_costs::stage("cpu.reflect");
        let eye = camera.drawn_from();
        let body = self.frame_body_sphere;
        let up = (eye - Vec3::new(body[0], body[1], body[2])).normalize_or_zero();
        let sky = (self.sky_view_uniform.is_some() && body[3] > 0.0 && up != Vec3::ZERO && sun_dir != Vec3::ZERO)
            .then(|| SkyOver { up, sun: sun_dir.normalize() });
        // The celestial pass and the scene pass share the view and the shift; the depth is the scene's.
        let now = self.taa.now.get();
        let jitter = if main && now.live { now.jitter_ndc } else { [0.0; 2] };
        let u = uniforms(camera.view_matrix(), camera.projection_matrix(), eye, jitter, sky);
        self.queue.write_buffer(&self.reflect.params, 0, bytemuck::bytes_of(&u));
        self.queue.write_buffer(&self.reflect.rows, 0, bytemuck::cast_slice(&self.reflect.rooms.rows()));
        NOW.store(self.reflect.rooms.ready() as u32, std::sync::atomic::Ordering::Relaxed);
        // The rooms and the ring the pass reads are in the camera's own group.
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&self.colour_uniform(camera)));
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Reflections Bind Group"),
            layout: &self.pipeline.reflect_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 3, resource: self.reflect.params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&self.depth_view) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&self.beside.surf_view) },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&self.beside.motion_view) },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(&self.reflect.cube.view) },
                wgpu::BindGroupEntry { binding: 8, resource: wgpu::BindingResource::Sampler(&self.reflect.cube.sampler) },
                wgpu::BindGroupEntry { binding: 9, resource: self.reflect.rows.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 10, resource: wgpu::BindingResource::TextureView(&self.reflect.rooms.view) },
            ],
        });
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Reflections Encoder") });
        if let Some(s) = sky {
            self.reflect.cube.encode(&self.queue, &mut encoder, &self.cube_sky(camera, s), self.compute_pass_timer("gpu.sky_cube"));
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Reflections Pass"),
                timestamp_writes: self.pass_timer("gpu.reflect"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view, depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline.reflect_pipeline);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_bind_group(1, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit(std::iter::once(encoder.finish()));
    }
}

#[cfg(test)]
#[path = "reflect_tests.rs"]
pub(super) mod tests;
