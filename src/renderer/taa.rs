//! TEMPORAL ANTI-ALIASING, rung 1a of the renderer roadmap (2026-11-13; the plan of record is
//! docs/design/renderer-roadmap.md sections 2, 3 and 12, with the operator's answers of 2026-11-12:
//! Temporal on by default, native resolution, depth of field and motion blur off).
//!
//! WHAT IT DOES. The engine had no anti-aliasing in the 3D world: every edge stair-stepped and
//! everything thinner than a pixel (hair, grass, leaves, far railings, highlights on cloth)
//! shimmered as it moved. Now every frame is drawn a fraction of a pixel to one side (the JITTER,
//! a Halton 2,3 sequence of eight, added in `vs_main` after the view-projection), every opaque
//! pass writes where each surface was on the last frame (the MOTION target, beside the colour),
//! and a RESOLVE after the transparent pass blends the frame into a history carried from the
//! frame before, fetched through the motion and clipped to what the pixel's neighbourhood holds
//! now (assets/shaders/taa.wgsl, which names the papers). A contrast-adaptive SHARPEN writes the
//! result back into the scene target, so the overlay, the lines and the particles, which write
//! no motion and would trail, draw over the resolved picture unjittered, and the present copies
//! it to the screen as before.
//!
//! WHAT WRITES MOTION (section 2 of the plan): every opaque megashader PSO, through
//! [`scene_targets`] (`tests` below and `pipeline::PSO_REGISTRY`'s state column pin it):
//! - the camera, each pass with ITS previous view-projection (the scene pass clears depth, so one
//!   end-of-frame depth buffer cannot reproject the whole picture);
//! - the floating origin: on a planet render space is centred on the eye and turned with the
//!   planet, so every frame's previous matrices are re-expressed in this frame's render space
//!   through the locked body's placement ([`frame_delta`]); otherwise every pixel would streak;
//! - wind-moved vegetation (classes 19 to 23): the wind evaluated at the previous clock as well;
//! - the ocean: its displacement at the previous clock (the depth-writing water PSO);
//! - an object that moved: its previous model matrix, kept by mesh for meshes drawn once a frame
//!   ([`MotionBook`]); the bodies' skinning (near, middle) is rung 1a's second step (the doc says
//!   what is built).
//! The motion target is cleared each frame to the SKY SENTINEL (w = 0): those pixels reproject
//! by the camera's turn alone, exact for the stars, the sky and the clouds.
//!
//! THE REUSE SWITCH (CLAUDE.md's no-caches rule, 2026-10-30): the history is data kept across
//! frames, so with `humanity_core::reuse::enabled()` false it is discarded every frame and the
//! picture aliases exactly as Off does: the A/B the Dev page's "Turn off all reuse" exists for.
//! The per-object motion book is reuse too and is emptied with it.
//!
//! WHAT IS NOT JITTERED: the shadow passes (their own camera buffers), the cloud octahedral pass,
//! the off-screen views (camera screens and the hi-res screenshot, which do not use TAA: the
//! screens render at 10 Hz, the capture is supersampled already), and everything drawn after the
//! resolve.
//!
//! THE DETERMINISTIC CAPTURE MODE (section 3.9): a rig capture resets the history and waits for
//! [`SETTLE_FRAMES`] resolved frames before it reads the picture, so a capture does not depend on
//! the frames before it (`Renderer::taa_settled`).

use super::*;
use glam::{DMat4, DQuat, DVec3, Vec2, Vec4};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// Hashed alpha under Temporal: the hair's one pass, the far tree cards and the dithered
/// level-of-detail crossfades (rung 1b, 2026-11-13). A child of this module (its file sits beside
/// this one) so `renderer/mod.rs` stays inside its line budget (tests/file_size_ratchet.rs).
#[path = "hashed_alpha.rs"]
pub mod hashed_alpha;
/// Edges only, the simpler mode (rung 1c, 2026-12-23), which stands where the resolve does.
#[path = "edges_only.rs"]
pub mod edges_only;
// The world drawn smaller than the window, and built up to it by the resolve (render scale).
#[path = "render_scale.rs"]
pub mod render_scale;

/// The motion target's format: xy = UV offset from last frame, z = the responsive mask, w = the
/// sky sentinel (0 where nothing was drawn). Rgba16Float rather than the plan's Rg16Float: the
/// mask and the sentinel ride the same target instead of a third attachment (8 bytes a pixel; 30
/// MB at 2560 x 1440).
pub const MOTION_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The history's format: the resolved colour, and in alpha the history's weight (the Dev view).
pub const HISTORY_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// How many jitter positions the sequence cycles through (Halton 2,3, indices 1 to 8).
pub const JITTER_PHASES: u32 = 8;
/// The Anti-aliasing choices in Settings > Graphics, by id (words: `graphics.anti_aliasing_choice.<id>`).
/// "edges" is the simpler mode (`edges_only`).
pub const MODES: &[&str] = &["off", edges_only::MODE, "temporal"];
/// The operator's answer of 2026-11-12: Temporal on by default.
pub const DEFAULT_MODE: &str = "temporal";
/// A moderate sharpening by default (the plan's recommendation 2).
pub const DEFAULT_SHARPENING: f32 = 0.35;
/// The smallest share of the new frame in the blend: with eight jitter phases the history
/// averages about sixteen frames.
pub const BLEND_FLOOR: f32 = 1.0 / 16.0;
/// A camera that moves farther than this in one frame cut ([`camera_cut`]): the history is thrown
/// away (a teleport, a vantage jump, world entry).
pub const CUT_JUMP_M: f32 = 50.0;
/// Resolved frames a deterministic capture waits for after its reset: two full jitter cycles.
pub const SETTLE_FRAMES: u32 = 16;

/// The Dev page's view (0 the picture, 1 the motion target, 2 the history's weight, 3 the
/// responsive mask), a process-wide switch like the reuse switch: the page writes it, the resolve
/// reads it each frame.
static DEV_VIEW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The Dev page's TAA view (see `DEV_VIEW`).
pub fn dev_view() -> u32 {
    DEV_VIEW.load(std::sync::atomic::Ordering::Relaxed)
}

/// Set the Dev page's TAA view (the rig's showcase key `taa_view` too).
pub fn set_dev_view(v: u32) {
    DEV_VIEW.store(v.min(3), std::sync::atomic::Ordering::Relaxed);
}

/// Whether `id` names an anti-aliasing mode.
pub fn is_mode(id: &str) -> bool {
    MODES.contains(&id)
}

/// The radical inverse of `index` in `base`: the Halton sequence (1-based index; 0 gives 0).
pub fn halton(mut index: u32, base: u32) -> f32 {
    let mut f = 1.0_f32;
    let mut r = 0.0_f32;
    while index > 0 {
        f /= base as f32;
        r += f * (index % base) as f32;
        index /= base;
    }
    r
}

/// This frame's jitter in PIXELS, each axis in (-0.5, 0.5): +x to the right, +y down the screen.
/// Halton (2, 3) at indices 1 to 8, so the first offset is (0, -1/6).
pub fn jitter_px(frame: u32) -> Vec2 {
    jitter_of(frame, JITTER_PHASES)
}

/// The same with `phases` places in a cycle: a smaller world needs more (render_scale.rs).
fn jitter_of(frame: u32, phases: u32) -> Vec2 {
    let i = frame % phases.max(1) + 1;
    Vec2::new(halton(i, 2) - 0.5, halton(i, 3) - 0.5)
}

/// A pixel offset as the clip-space shift the vertex shader adds (`clip.xy += j * clip.w`): two
/// NDC units span the target, and NDC y points up while pixel rows go down.
pub fn jitter_ndc(px: Vec2, width: u32, height: u32) -> Vec2 {
    Vec2::new(2.0 * px.x / width.max(1) as f32, -2.0 * px.y / height.max(1) as f32)
}

/// THE CPU TWIN of the shader's `taa_motion` (00-bindings-vertex.wgsl): the motion a surface
/// writes, from its unjittered clip position now and on the last frame, as a UV offset
/// (now - then; UV x right, y down). A point behind the camera last frame gets an offset that
/// leaves the screen, so its history is rejected. Pinned to the WGSL by `the_shader_motion_is_the_twin`.
pub fn motion_uv(cur_clip: Vec4, prev_clip: Vec4) -> Vec2 {
    if prev_clip.w <= 1.0e-6 || cur_clip.w <= 1.0e-6 {
        return Vec2::new(2.0, 2.0);
    }
    let cur = Vec2::new(cur_clip.x, cur_clip.y) / cur_clip.w;
    let prev = Vec2::new(prev_clip.x, prev_clip.y) / prev_clip.w;
    (cur - prev) * Vec2::new(0.5, -0.5)
}

/// Whether last frame's history may be used this frame. Every condition that makes it wrong
/// discards it; the reuse switch off discards it every frame (CLAUDE.md, 2026-10-30).
pub fn history_kept(reuse_on: bool, had_history: bool, same_size: bool, reset_asked: bool, jumped: bool, was_on: bool) -> bool {
    reuse_on && had_history && same_size && !reset_asked && !jumped && was_on
}

/// Did the camera cut: jump farther than [`CUT_JUMP_M`] against everything it might stand on? The
/// home it may be aboard (`home_moved`, last frame's render space to this one's by how the home
/// moved) and the body it is locked to, if any (`body_moved`). Parked over a planet far from the home
/// it stands still against the planet while the home flies off by a kilometre a frame, which counted
/// as a cut every frame: no history was ever kept there, and a window capture waited for one for ever
/// (BUG-583, 2026-12-22).
pub fn camera_cut(eye: Vec3, eye_then: Vec3, home_moved: Mat4, body_moved: Option<Mat4>) -> bool {
    let jump = |moved: Mat4| (eye - moved.transform_point3(eye_then)).length();
    let least = body_moved.map_or(f32::INFINITY, jump).min(jump(home_moved));
    least > CUT_JUMP_M
}

/// Whether what was drawn before says nothing of this view: it was cut, and not `carried` here along a flight, which goes 180 m
/// between two pictures and more. Taken for cuts, those began the exposure anew at every picture: the Sun's glare had two sizes in
/// turn, thirty times a second, and no edge was smoothed (film 2, 2026-12-26).
pub fn view_jumped(cut: bool, carried: bool, body_changed: bool) -> bool {
    (cut && !carried) || body_changed
}

/// The transform that takes a point in THIS frame's render space to LAST frame's, for a world
/// placed by a body frame (`render = rot * body + render_off`, the celestial loop's placement):
/// `old = T(off_old) * R_old * R_new^-1 * T(-off_new) * new`. In f64 (the offsets are planet radii)
/// and cast at the end, where every term is small.
pub fn frame_delta(prev: (DVec3, DQuat), cur: (DVec3, DQuat)) -> Mat4 {
    let (off_o, r_o) = prev;
    let (off_n, r_n) = cur;
    let m = DMat4::from_translation(off_o) * DMat4::from_quat(r_o * r_n.inverse()) * DMat4::from_translation(-off_n);
    m.as_mat4()
}

/// THE PER-OBJECT MOTION BOOK: where everything drawn stood last frame, so what moved (a vehicle, a
/// held thing, a door, an animal of a herd) writes its own motion. Things that share one mesh carry no
/// name, so each is known by its place in the line, which is nearly always the same as last frame's,
/// and otherwise by being the nearest to where one stood (2026-12-23; until then a mesh drawn twice was
/// taken as still, and doors and farm animals left trails). Reuse data: emptied whenever the history
/// is discarded, so it obeys the reuse switch.
#[derive(Default)]
pub struct MotionBook {
    last: HashMap<usize, Drawn>,
    now: HashMap<usize, Drawn>,
}

/// Everything of one mesh drawn in a frame, in the order it was drawn.
#[derive(Default)]
struct Drawn {
    models: Vec<Mat4>,
    /// Where in last frame's line the next one is looked for: after the one found last.
    next: usize,
}

/// Of several alike, one that went farther than this in a frame counts as another, metres.
const SAME_THING_M: f32 = 1.0;
/// How far to either side of its place in the line a thing is looked for.
const LOOK_BESIDE: usize = 32;

impl MotionBook {
    /// The model matrix this thing had last frame, in this frame's render space (`new_from_old` takes
    /// last frame's render space to this one's), or `model` itself when it is not known. Records
    /// this frame's `model` for the next frame.
    pub fn prev_model(&mut self, mesh: usize, model: Mat4, new_from_old: Mat4) -> Mat4 {
        let now = self.now.entry(mesh).or_default();
        let first = now.models.is_empty();
        now.models.push(model);
        let Some(last) = self.last.get(&mesh) else { return model };
        // The only one of its shape is itself, however far it went.
        if first && last.models.len() == 1 {
            return new_from_old * last.models[0];
        }
        let here = model.w_axis.truncate();
        let off = |m: &Mat4| (new_from_old.transform_point3(m.w_axis.truncate()) - here).length_squared();
        let mut found = last.models.get(now.next).filter(|m| off(m) < 1.0e-6).map(|_| now.next);
        if found.is_none() {
            let (from, to) = (now.next.saturating_sub(LOOK_BESIDE), (now.next + LOOK_BESIDE).min(last.models.len()));
            let near = (from..to).map(|i| (off(&last.models[i]), i)).min_by(|a, b| a.0.total_cmp(&b.0));
            found = near.filter(|(d, _)| *d < SAME_THING_M * SAME_THING_M).map(|(_, i)| i);
        }
        let Some(i) = found else { return model };
        now.next = i + 1;
        new_from_old * last.models[i]
    }

    /// Frame boundary: what was drawn becomes last frame's; `keep` false forgets everything
    /// (a cut, the reuse switch off).
    pub fn turn(&mut self, keep: bool) {
        if !keep {
            self.last.clear();
            self.now.clear();
            return;
        }
        // A shape nothing drew this frame is forgotten; the lists change places, so their room is used again.
        self.now.retain(|_, d| !d.models.is_empty());
        std::mem::swap(&mut self.last, &mut self.now);
        for d in self.now.values_mut() {
            d.models.clear();
            d.next = 0;
        }
    }
}

/// What this frame's passes stamp into the camera uniform (`Renderer::taa_camera`).
#[derive(Clone, Copy, Default)]
pub(super) struct FrameNow {
    /// Jitter and the history apply (the main view, between `taa_begin_frame` and the resolve).
    pub live: bool,
    /// The surfaces write how they moved: always while `live`, and without it when the motion blur asks
    /// (renderer/camera_blur.rs).
    pub moves: bool,
    pub jitter_ndc: [f32; 2],
    /// Last frame's unjittered view-projections, re-expressed in this frame's render space.
    pub prev_scene: Mat4,
    pub prev_cel: Mat4,
    /// This frame's unjittered celestial view-projection (the sky reprojection).
    pub cur_cel: Mat4,
    /// This frame's render space from last frame's, for the scene list and the celestial list
    /// (the motion book).
    pub scene_new_from_old: Mat4,
    pub cel_new_from_old: Mat4,
    /// The history is discarded this frame.
    pub reset: bool,
    /// The celestial pass's animation clock last frame (the wind and the waves at the previous
    /// time); `has_clock` false until there is one.
    pub prev_clock: f32,
    pub has_clock: bool,
    /// Hashed alpha replaces the hard cutouts and the hair's fringe pass (renderer/hashed_alpha.rs;
    /// `Renderer::taa_hashed`, frozen for the frame so the shader's flag and the fringe skip agree).
    pub hashed: bool,
    /// The jitter phase, 0 to JITTER_PHASES - 1 (the hashed-alpha threshold's stratum).
    pub phase: u32,
    /// The camera's exposure this frame.
    pub exposure: f32,
    /// How much finer than the pixels it is drawn in the world is shown (render_scale.rs): 0 at Native, 0.5 at half.
    pub finer: f32,
}

/// Last frame's camera, for the next frame's previous matrices.
#[derive(Clone, Copy)]
struct LastFrame {
    scene: Mat4,
    cel: Mat4,
    eye: Vec3,
    size: (u32, u32),
}

/// The anti-aliasing state the renderer owns.
pub struct Taa {
    /// Settings > Graphics > Anti-aliasing, by id (`MODES`).
    pub mode: String,
    /// The rig's showcase pin `taa` (an id of `MODES`); None = the setting.
    pub pin: Option<String>,
    /// Settings > Graphics > Sharpening, 0..1.
    pub sharpen: f32,
    /// Hashed alpha under Temporal (rung 1b, renderer/hashed_alpha.rs); the showcase `taa_hashed`
    /// "0" turns it off, the red twin (Temporal with the hair's two passes and the hard cuts).
    pub hashed: bool,
    /// Edges only's two passes and pictures, while that is the mode.
    pub edges: edges_only::EdgesOnly,
    /// How large the world is drawn, under Temporal.
    pub scale: render_scale::RenderScale,
    frame: u32,
    history: Option<[(wgpu::Texture, wgpu::TextureView); 2]>,
    /// The exposure the history was written at.
    history_exposure: Cell<f32>,
    cur: Cell<usize>,
    resolve_pso: Option<wgpu::ComputePipeline>,
    sharpen_pso: Option<(wgpu::RenderPipeline, wgpu::TextureFormat)>,
    params: Option<wgpu::Buffer>,
    sampler: Option<wgpu::Sampler>,
    last: Option<LastFrame>,
    body_now: Option<(DVec3, DQuat)>,
    body_last: Option<(DVec3, DQuat)>,
    /// Last frame's home transform, home to render (`taa_begin_frame`).
    home_last: Option<DMat4>,
    reset_asked: bool,
    /// The view goes along a flight (engine/flights.rs), one unbroken way: however far it came since the last frame is no cut.
    carried: bool,
    was_on: bool,
    pub(super) now: Cell<FrameNow>,
    /// The celestial clock this frame (recorded by the celestial pass, rotated at the next begin).
    pub(super) clock_now: Cell<Option<f32>>,
    clock_last: Option<f32>,
    /// Resolved frames since the last reset (the deterministic capture waits on it).
    settled: Cell<u32>,
    /// Whether this frame's motion target was cleared yet (the celestial pass clears it; a frame
    /// without one clears it in the scene pass).
    pub(super) motion_cleared: Cell<bool>,
    /// The window's `motion_cleared` while an off-screen view draws (renderer/view_depth.rs).
    pub(super) saved_cleared: Cell<bool>,
    pub(super) book: RefCell<MotionBook>,
}

impl Default for Taa {
    fn default() -> Self {
        Self {
            mode: DEFAULT_MODE.to_string(),
            pin: None,
            sharpen: DEFAULT_SHARPENING,
            hashed: true,
            edges: Default::default(),
            scale: Default::default(),
            frame: 0,
            history: None,
            history_exposure: Cell::new(1.0),
            cur: Cell::new(0),
            resolve_pso: None,
            sharpen_pso: None,
            params: None,
            sampler: None,
            last: None,
            body_now: None,
            body_last: None,
            home_last: None,
            reset_asked: true,
            carried: false,
            was_on: false,
            now: Cell::new(FrameNow::default()),
            clock_now: Cell::new(None),
            clock_last: None,
            settled: Cell::new(0),
            motion_cleared: Cell::new(false),
            saved_cleared: Cell::new(false),
            book: RefCell::new(MotionBook::default()),
        }
    }
}

impl Taa {
    /// The mode in force: the rig's pin, else the setting.
    pub fn mode_in_force(&self) -> &str {
        self.pin.as_deref().unwrap_or(&self.mode)
    }

    /// Video memory the history holds (two frames), for the Performance page and the Settings
    /// cost line (`vram.taa_history`).
    pub fn history_bytes(&self) -> u64 {
        self.history
            .as_ref()
            .map_or(0, |h| h.iter().map(|(t, _)| crate::renderer::gpu_costs::texture_bytes(t)).sum())
    }

    /// The bytes the history WOULD take at `width` x `height` (the Settings line, before it exists).
    pub fn history_bytes_at(width: u32, height: u32) -> u64 {
        2 * width as u64 * height as u64 * 8
    }
}

/// The colour targets of a megashader PSO that draws into the scene: the scene colour, the
/// motion target, and each surface's word on its light for the near shade (near_shade.rs), which an opaque PSO writes
/// and a blended one leaves as it is. `writes_depth` decides the motion: an opaque or depth-writing PSO writes all of
/// it (REPLACE), a blended one writes only the responsive mask (z), as the larger of what is there
/// and its own coverage. EVERY scene PSO takes its targets from here (`pipeline.rs` tests).
///
/// The fourth is the SURFACE target (renderer/reflect.rs): what the reflections pass must know of the
/// surface in each pixel, written and left as the near shade's is.
pub fn scene_targets(scene_format: wgpu::TextureFormat, blend: wgpu::BlendState, writes_depth: bool) -> [Option<wgpu::ColorTargetState>; 4] {
    let motion = if writes_depth {
        wgpu::ColorTargetState { format: MOTION_FORMAT, blend: None, write_mask: wgpu::ColorWrites::ALL }
    } else {
        let max = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Max };
        wgpu::ColorTargetState { format: MOTION_FORMAT, blend: Some(wgpu::BlendState { color: max, alpha: max }), write_mask: wgpu::ColorWrites::BLUE }
    };
    let near = wgpu::ColorTargetState {
        format: super::near_shade::SHARE_FORMAT,
        blend: None,
        write_mask: if writes_depth { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::empty() },
    };
    let surf = wgpu::ColorTargetState { format: super::reflect::SURF_FORMAT, ..near.clone() };
    [Some(wgpu::ColorTargetState { format: scene_format, blend: Some(blend), write_mask: wgpu::ColorWrites::ALL }), Some(motion), Some(near), Some(surf)]
}

/// How a scene pass opens what goes beside the colour (`Renderer::motion_attachments`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionLoad {
    Clear,
    ClearIfFirst,
    Load,
}

/// What every scene pass writes beside its colour, at the size of the depth buffer it goes with (the window's, or an
/// off-screen view's scratch): the motion target, the near shade's word on each surface's light, and the surface
/// target (renderer/reflect.rs). One value, so the three are always made, swapped and dropped together.
#[derive(Clone)]
pub(super) struct SceneBuffers {
    pub motion: wgpu::Texture,
    pub motion_view: wgpu::TextureView,
    pub near: wgpu::Texture,
    pub near_view: wgpu::TextureView,
    pub surf: wgpu::Texture,
    pub surf_view: wgpu::TextureView,
}

impl SceneBuffers {
    pub(super) fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let make = |label: &str, format: wgpu::TextureFormat| {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            (texture, view)
        };
        let (motion, motion_view) = make("TAA Motion Target", MOTION_FORMAT);
        let (near, near_view) = make("Near Shade Target", super::near_shade::SHARE_FORMAT);
        let (surf, surf_view) = make("Surface Target", super::reflect::SURF_FORMAT);
        Self { motion, motion_view, near, near_view, surf, surf_view }
    }

    pub(super) fn fits(&self, width: u32, height: u32) -> bool {
        self.motion.width() == width && self.motion.height() == height
    }

    pub(super) fn bytes(&self) -> u64 {
        [&self.motion, &self.near, &self.surf].map(crate::renderer::gpu_costs::texture_bytes).iter().sum()
    }
}

/// The params uniform (taa.wgsl `TaaParams`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct TaaParams {
    size: [f32; 4],
    ctl: [f32; 4],
    sky_reproj: [[f32; 4]; 4],
    /// x = this frame's exposure over the one the history was written at (renderer/exposure.rs).
    light: [f32; 4],
}

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/taa.wgsl"));

/// The module's source: the shared tone curve (the views' colours, the guard) and taa.wgsl.
fn shader_source() -> String {
    super::tone_curve::with_curve(SHADER)
}

impl Renderer {
    /// Whether temporal anti-aliasing runs this frame.
    pub fn taa_on(&self) -> bool {
        self.taa.mode_in_force() == "temporal"
    }

    /// Ask for the history to be thrown away on the next frame (a camera cut the renderer cannot
    /// see: a vantage jump, world entry) and the deterministic capture's count restarted.
    pub fn taa_reset(&mut self) {
        self.taa.reset_asked = true;
    }

    /// Resolved frames since the last reset: a deterministic capture waits for [`SETTLE_FRAMES`].
    /// Always "settled" while TAA is off (nothing to wait for).
    pub fn taa_settled(&self) -> bool {
        !self.taa_on() || self.taa.settled.get() >= SETTLE_FRAMES * self.world_phases() / JITTER_PHASES
    }

    /// The celestial loop's placement of the body the player is locked to, this frame
    /// (engine/planet_build.rs `note_body`): the floating origin's frame-to-frame change.
    pub fn taa_note_body(&mut self, render_off: DVec3, rot: DQuat) {
        self.taa.body_now = Some((render_off, rot));
    }

    /// Before a frame: the view comes along a flight's way from where the last one was ([`view_jumped`]).
    pub fn view_carried(&mut self) {
        self.taa.carried = true;
    }

    /// Start a frame: this frame's jitter, last frame's matrices in this frame's render space, and
    /// whether the history survives. `home` is where the ship stands in render space this
    /// frame, ship to render (the engine's `HomeFrame::ship`: the scene list is the home's contents put
    /// there), so the scene pass's last frame
    /// is re-expressed by how the home moved and turned; the people in the scene list who
    /// stand in the planet's render space ride the motion book (their last model, carried the same
    /// way), not this matrix. Measured 2026-11-13: taking the planet's frame delta for the whole
    /// scene list (whenever the player was frame-locked and not riding) gave the parked crowd
    /// vantage's walls 4 pixels of motion they did not have.
    /// render space (the player on the ground, not aboard): it moves with the body frame too.
    pub fn taa_begin_frame(&mut self, camera: &Camera, home: DMat4) {
        let on = self.taa_on();
        let moves = on || self.camera_blur.wants_motion();
        let size = self.world_size();
        let reuse = humanity_core::reuse::enabled();
        // The floating origin: last frame's render space from this frame's.
        let delta = match (self.taa.body_last, self.taa.body_now) {
            (Some(p), Some(c)) => Some(frame_delta(p, c)),
            _ => None,
        };
        let body_changed = self.taa.body_last.is_some() != self.taa.body_now.is_some();
        let cel_old_from_new = delta.unwrap_or(Mat4::IDENTITY);
        // The home: render = home_then * p last frame and home * p now, so last frame's render
        // space is this one's taken back into the home and out again by last frame's transform.
        let scene_old_from_new = match self.taa.home_last {
            // In 64 bits: the plates of the ring's floor turn about its axis, kilometres off.
            Some(h) => (h * home.inverse()).as_mat4(),
            None => Mat4::IDENTITY,
        };
        self.taa.home_last = Some(home);
        let cur_scene = camera.view_projection_matrix();
        let cur_cel = camera.celestial_projection() * camera.view_matrix();
        let eye = camera.drawn_from();
        let cut = self.taa.last.is_some_and(|l| camera_cut(eye, l.eye, scene_old_from_new.inverse(), delta.map(|d| d.inverse())));
        let jumped = view_jumped(cut, std::mem::take(&mut self.taa.carried), body_changed);
        let kept = history_kept(
            reuse,
            self.taa.last.is_some() && (self.taa.history.is_some() || !on),
            self.taa.last.is_some_and(|l| l.size == size),
            self.taa.reset_asked,
            jumped,
            self.taa.was_on,
        );
        let (prev_scene, prev_cel) = match self.taa.last {
            Some(l) if kept => (l.scene * scene_old_from_new, l.cel * cel_old_from_new),
            _ => (cur_scene, cur_cel),
        };
        self.taa.book.borrow_mut().turn(kept && moves);
        // The bodies' previous palette (renderer/skinning.rs): the middle tier's placement rows ride
        // the scene list's render space.
        self.skin_upload_prev(scene_old_from_new.inverse(), kept && moves);
        if !kept {
            self.taa.settled.set(0);
        }
        self.taa.frame = self.taa.frame.wrapping_add(1);
        let j = if on { jitter_ndc(jitter_of(self.taa.frame, self.world_phases()), size.0, size.1) } else { Vec2::ZERO };
        let prev_clock = self.taa.clock_now.take().or(self.taa.clock_last);
        self.taa.clock_last = prev_clock;
        self.taa.now.set(FrameNow {
            live: on,
            moves,
            jitter_ndc: [j.x, j.y],
            prev_scene,
            prev_cel,
            cur_cel,
            scene_new_from_old: scene_old_from_new.inverse(),
            cel_new_from_old: cel_old_from_new.inverse(),
            reset: !kept,
            prev_clock: prev_clock.unwrap_or(0.0),
            has_clock: prev_clock.is_some() && kept,
            hashed: on && self.taa.hashed && reuse,
            phase: self.taa.frame % JITTER_PHASES,
            exposure: camera.exposure,
            finer: 1.0 - size.1 as f32 / self.config.height.max(1) as f32,
        });
        if jumped || self.taa.reset_asked {
            self.eyes.cut();
        }
        self.taa.motion_cleared.set(false);
        self.reflect_begin_frame();
        self.taa.last = Some(LastFrame { scene: cur_scene, cel: cur_cel, eye, size });
        self.taa.body_last = self.taa.body_now.take();
        self.taa.reset_asked = false;
        self.taa.was_on = moves;
        let edges = self.taa.mode_in_force() == edges_only::MODE;
        self.taa.edges.prepare(&self.device, edges.then_some(size));
        frame_costs::set_vram("vram.edges_only", self.taa.edges.vram_bytes());
        if on {
            self.ensure_taa_resources((self.config.width.max(1), self.config.height.max(1)));
        } else if self.taa.history.is_some() {
            // Off: give the history's memory back (Settings says what Off costs: nothing).
            self.taa.history = None;
        }
    }

    /// How far to one side the view being drawn is drawn, in NDC: this frame's jitter, or nothing. A pass that
    /// shoots its own ray through a pixel and compares it with the depth there takes this off the pixel first
    /// (cloud_composite.wgsl, pbr/95-emission-pass.wgsl): the depth is that of the ground this far to the side,
    /// and at a planet's rim a third of a pixel is tens of kilometres (BUG-703).
    pub(super) fn shift_ndc(&self) -> [f32; 2] {
        let f = self.taa.now.get();
        // A mirror's reflection is averaged with the glass it is seen on, so it takes a step of its own
        // pixels. Another off-screen view is shown as it is drawn, and takes none.
        let j = if !f.moves {
            Vec2::ZERO
        } else if self.mirror_view_active() {
            let (w, h) = (self.depth_texture.width(), self.depth_texture.height());
            if f.live { jitter_ndc(jitter_px(self.taa.frame), w, h) } else { Vec2::ZERO }
        } else if self.offscreen_view_active() {
            Vec2::ZERO
        } else {
            Vec2::from(f.jitter_ndc)
        };
        j.into()
    }

    /// Stamp this frame's jitter and previous matrices into a camera uniform about to be written
    /// for a colour pass. `celestial` picks the celestial pass's previous matrix. Off-screen views
    /// and every pass after the resolve get none (no jitter, no motion).
    pub(super) fn taa_camera(&self, u: &mut camera::CameraUniforms, celestial: bool) {
        let f = self.taa.now.get();
        u.prev_view_proj = u.view_proj;
        u.taa = [0.0, 0.0, 0.0, u.sun_color[3]];
        // The reflections pass follows this one: glossy surfaces leave it their mirror half.
        let mirrored = if self.reflections_follow() { 1.0 } else { 0.0 };
        u.taa_hash = [0.0, 0.0, 0.0, mirrored];
        if !f.moves {
            return;
        }
        let j = self.shift_ndc();
        // The mirror's own step (`shift_ndc`) takes the hashed hair with it; nothing reads its motion.
        // Another off-screen view takes neither.
        if self.mirror_view_active() {
            if !f.live {
                return;
            }
            u.taa = [j[0], j[1], 2.0, u.sun_color[3]];
            u.taa_hash = [f.phase as f32, if f.hashed { 1.0 } else { 0.0 }, 0.0, mirrored];
            return;
        }
        if self.offscreen_view_active() {
            return;
        }
        u.prev_view_proj = if celestial { f.prev_cel } else { f.prev_scene }.to_cols_array_2d();
        u.taa = [j[0], j[1], if f.live { 2.0 } else { 1.0 }, u.sun_color[3]];
        // Hashed alpha (rung 1b): the phase picks the threshold's stratum; the flag is the same one
        // `hashed_skips` reads, so the hair's core draws the fringe exactly when its pass is left out.
        u.taa_hash = [f.phase as f32, if f.hashed { 1.0 } else { 0.0 }, f.finer, mirrored];
    }

    /// The celestial pass's colour uniform (`render_celestial_onto`): the celestial camera with this
    /// frame's jitter, the celestial pass's previous view-projection and the animation clock LAST
    /// frame (the wind and the waves are evaluated at both clocks), the clock being the one the pass
    /// stamps into sun_color.w (`time_s`, or the dev cloud-clock pin).
    pub(super) fn celestial_colour_uniform(&self, camera: &Camera, time_s: f32) -> camera::CameraUniforms {
        let clock = if self.cloud_clock_pin >= 0.0 { self.cloud_clock_pin } else { time_s };
        let mut u = camera.celestial_uniforms();
        self.taa_camera(&mut u, true);
        u.taa[3] = self.taa_celestial_clock(clock);
        // The lamps' box, beside the light count `render_celestial_onto` writes after this.
        u.lamp_reach = self.lamp_reach;
        u
    }

    /// The celestial pass's clock this frame, stamped as the previous clock (taa.w) and recorded
    /// for the next frame. `clock` is what the pass writes to sun_color.w.
    pub(super) fn taa_celestial_clock(&self, clock: f32) -> f32 {
        if self.offscreen_view_active() {
            return clock;
        }
        self.taa.clock_now.set(Some(clock));
        let f = self.taa.now.get();
        if f.moves && f.has_clock { f.prev_clock } else { clock }
    }

    /// The previous model matrix for one object about to be uploaded (`upload_object_uniforms`):
    /// recorded only for the main view's colour passes (`list`: Some(celestial?)), the object's
    /// own model otherwise.
    pub(super) fn taa_prev_model(&self, mesh: usize, model: Mat4, list: Option<bool>) -> Mat4 {
        let f = self.taa.now.get();
        match list {
            Some(celestial) if f.moves && !self.offscreen_view_active() => {
                let nfo = if celestial { f.cel_new_from_old } else { f.scene_new_from_old };
                self.taa.book.borrow_mut().prev_model(mesh, model, nfo)
            }
            _ => model,
        }
    }

    /// The motion, near shade and surface attachments a scene pass adds beside its colour, in that order. `Clear` (the
    /// celestial opaque pass, the first of every view) clears them to the sky sentinel and to nothing;
    /// `ClearIfFirst` (the scene opaque pass) clears them only when no pass did yet this view (a frame with no
    /// celestial pass); `Load` keeps what is there.
    pub(super) fn motion_attachments(&self, how: MotionLoad) -> [Option<wgpu::RenderPassColorAttachment<'_>>; 3] {
        let clear = match how {
            MotionLoad::Clear => {
                self.taa.motion_cleared.set(true);
                true
            }
            MotionLoad::ClearIfFirst => !self.taa.motion_cleared.replace(true),
            MotionLoad::Load => false,
        };
        [&self.beside.motion_view, &self.beside.near_view, &self.beside.surf_view].map(|view| {
            Some(wgpu::RenderPassColorAttachment {
                view, depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: if clear { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) } else { wgpu::LoadOp::Load },
                    store: wgpu::StoreOp::Store,
                },
            })
        })
    }

    /// The history textures, the two pipelines, the params buffer and the sampler, made when TAA
    /// first runs and the history remade at a new size.
    fn ensure_taa_resources(&mut self, size: (u32, u32)) {
        let fits = self.taa.history.as_ref().is_some_and(|h| h[0].0.width() == size.0 && h[0].0.height() == size.1);
        if !fits {
            let make = |label: &str| {
                let t = self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: HISTORY_FORMAT,
                    usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                });
                let v = t.create_view(&wgpu::TextureViewDescriptor::default());
                (t, v)
            };
            self.taa.history = Some([make("TAA History A"), make("TAA History B")]);
            let mut f = self.taa.now.get();
            f.reset = true;
            self.taa.now.set(f);
            self.taa.settled.set(0);
        }
        if self.taa.resolve_pso.is_none() || self.taa.params.is_none() {
            let module = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("TAA Shader"),
                source: wgpu::ShaderSource::Wgsl(shader_source().into()),
            });
            self.taa.resolve_pso = Some(self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("TAA Resolve Pipeline"),
                layout: None,
                module: &module,
                entry_point: Some("cs_resolve"),
                compilation_options: Default::default(),
                cache: None,
            }));
            self.taa.params = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("TAA Params"),
                size: std::mem::size_of::<TaaParams>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.taa.sampler = Some(self.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("TAA History Sampler"),
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }));
        }
        let fmt = self.scene_format();
        if self.taa.sharpen_pso.as_ref().is_none_or(|(_, f)| *f != fmt) {
            let module = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("TAA Sharpen Shader"),
                source: wgpu::ShaderSource::Wgsl(shader_source().into()),
            });
            let pso = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("TAA Sharpen Pipeline"),
                layout: None,
                vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_full"), buffers: &[], compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs_sharpen"),
                    // The scene's alpha stays what the world's passes wrote (exposure_meter.wgsl reads it).
                    targets: &[Some(wgpu::ColorTargetState { format: fmt, blend: None, write_mask: wgpu::ColorWrites::COLOR })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            });
            self.taa.sharpen_pso = Some((pso, fmt));
        }
    }

    /// THE RESOLVE: blend this frame into the history and write the sharpened result back into
    /// the scene target. Call after the transparent pass and before the overlay, the lines and
    /// the particles. Ends the frame's jitter: every pass after it draws unjittered. With a smaller world
    /// the scene's view is another one afterwards: ask `scene_view` again.
    pub fn taa_resolve(&mut self) {
        let f = self.taa.now.get();
        let mut ended = f;
        (ended.live, ended.moves) = (false, false);
        self.taa.now.set(ended);
        if self.world_is_smaller() {
            self.upscale(&f);
            return;
        }
        if !f.live {
            self.smooth_edges();
            return;
        }
        let (Some(history), Some(resolve), Some((sharpen, _)), Some(params), Some(sampler)) = (
            self.taa.history.as_ref(),
            self.taa.resolve_pso.as_ref(),
            self.taa.sharpen_pso.as_ref(),
            self.taa.params.as_ref(),
            self.taa.sampler.as_ref(),
        ) else {
            return;
        };
        let _cost = frame_costs::stage("cpu.taa");
        let (w, h) = (self.config.width.max(1), self.config.height.max(1));
        let read = self.taa.cur.get();
        let write = 1 - read;
        // The sky's reprojection: last frame's celestial matrix after this frame's inverse.
        let sky = f.prev_cel * f.cur_cel.inverse();
        let p = TaaParams {
            size: [w as f32, h as f32, 1.0 / w as f32, 1.0 / h as f32],
            ctl: [if f.reset { 1.0 } else { 0.0 }, self.taa.sharpen.clamp(0.0, 1.0), dev_view() as f32, BLEND_FLOOR],
            sky_reproj: sky.to_cols_array_2d(),
            light: [f.exposure / self.taa.history_exposure.replace(f.exposure), 0.0, 0.0, 0.0],
        };
        self.queue.write_buffer(params, 0, bytemuck::bytes_of(&p));
        // Bind groups are made per frame (a few microseconds): nothing here can go stale when the
        // scene target, the depth or the motion target is remade.
        let resolve_bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("TAA Resolve BG"),
            layout: &resolve.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(self.scene.view()) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&self.beside.motion_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&self.depth_view) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&history[read].1) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&history[write].1) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(sampler) },
                wgpu::BindGroupEntry { binding: 6, resource: params.as_entire_binding() },
            ],
        });
        let sharpen_bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("TAA Sharpen BG"),
            layout: &sharpen.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&self.beside.motion_view) },
                wgpu::BindGroupEntry { binding: 6, resource: params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(&history[write].1) },
            ],
        });
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("TAA Encoder") });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("TAA Resolve Pass"),
                timestamp_writes: self.compute_pass_timer("gpu.taa"),
            });
            pass.set_pipeline(resolve);
            pass.set_bind_group(0, &resolve_bg, &[]);
            pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("TAA Sharpen Pass"),
                timestamp_writes: self.pass_timer("gpu.taa"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: self.scene.view(), depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(sharpen);
            pass.set_bind_group(0, &sharpen_bg, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.hand_in(encoder);
        self.taa.cur.set(write);
        self.taa.settled.set(self.taa.settled.get().saturating_add(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The jitter sequence is Halton (2, 3), indices 1 to 8, centred on the pixel. Seen red
    /// 2026-11-13 with `jitter_px` indexing from 0 (the first offset came out (-0.5, -0.5), a
    /// corner, and the eight positions were not the published table).
    #[test]
    fn the_jitter_is_halton_2_3_in_pixels() {
        let base2 = [0.5, 0.25, 0.75, 0.125, 0.625, 0.375, 0.875, 0.0625];
        let base3 = [1.0 / 3.0, 2.0 / 3.0, 1.0 / 9.0, 4.0 / 9.0, 7.0 / 9.0, 2.0 / 9.0, 5.0 / 9.0, 8.0 / 9.0];
        for i in 0..8u32 {
            assert!((halton(i + 1, 2) - base2[i as usize]).abs() < 1e-6, "halton({}, 2)", i + 1);
            assert!((halton(i + 1, 3) - base3[i as usize]).abs() < 1e-6, "halton({}, 3)", i + 1);
            let j = jitter_px(i);
            assert!((j.x - (base2[i as usize] - 0.5)).abs() < 1e-6 && (j.y - (base3[i as usize] - 0.5)).abs() < 1e-6, "phase {i}: {j:?}");
            assert!(j.x.abs() < 0.5 && j.y.abs() < 0.5, "inside the pixel");
        }
        // Eight phases, then it repeats.
        assert_eq!(jitter_px(3), jitter_px(3 + JITTER_PHASES));
        // The mean of a full cycle is near the pixel's centre (a biased cycle would shift the image).
        let mean = (0..8).map(jitter_px).fold(Vec2::ZERO, |a, b| a + b) / 8.0;
        assert!(mean.length() < 0.07, "mean {mean:?}");
        // In NDC: a whole pixel to the right on a 2560-wide target is 2/2560; a pixel DOWN is negative y.
        let n = jitter_ndc(Vec2::new(1.0, 1.0), 2560, 1440);
        assert!((n.x - 2.0 / 2560.0).abs() < 1e-9 && (n.y + 2.0 / 1440.0).abs() < 1e-9, "{n:?}");
    }

    /// PARKED OVER A FAR PLANET IS NO CUT (BUG-583, 2026-12-22): a camera locked 48,000 km over a
    /// turning planet keeps its place over the ground while the home, 57 AU away, moves 993 m a
    /// frame against it. A jump against both (a teleport) is a cut still, and so is one against the
    /// home with no planet about. Seen red 2026-12-22 with the jump measured against the home alone:
    /// "parked over the planet".
    #[test]
    fn bug_583_parked_over_a_far_planet_is_no_cut() {
        // The planet's placement that keeps its point `p` under a camera at `eye`, turned by `a`.
        let eye = Vec3::new(0.0, 50.0, 0.0);
        let p = DVec3::new(3.0e7, 6.1e7, 1.2e7);
        let placed = |p: DVec3, a: f64| (eye.as_dvec3() - DQuat::from_rotation_y(a) * p, DQuat::from_rotation_y(a));
        let body_moved = |to: DVec3| Some(frame_delta(placed(p, 1.0), placed(to, 1.000_001)).inverse());
        let home_flies = Mat4::from_translation(Vec3::new(993.255, 0.0, 0.0));
        assert!(!camera_cut(eye, eye, home_flies, body_moved(p)), "parked over the planet");
        assert!(camera_cut(eye, eye, home_flies, body_moved(p + DVec3::X * 1_000.0)), "a jump over the ground");
        assert!(camera_cut(eye, eye, home_flies, None), "a jump with no planet about");
        assert!(view_jumped(true, false, false) && !view_jumped(true, true, false), "along a flight's way the same step is no cut");
        assert!(view_jumped(true, true, true), "another body under the view is one all the same");
        // Aboard, over a planet turning under the ship: still against the home, so no cut either.
        assert!(!camera_cut(eye, eye, Mat4::IDENTITY, body_moved(p + DVec3::X * 1_000.0)), "riding the home");
        assert!(!camera_cut(eye, eye - Vec3::X * 49.0, Mat4::IDENTITY, None), "a fast move is no cut");
    }

    /// A known moved object: a point 1 m to the right of where it stood last frame, seen by a
    /// still camera, writes exactly the screen motion its two projections differ by, in UV;
    /// worked out here independently, through the viewport transform in pixels. Seen red
    /// 2026-11-13 with the y factor written +0.5 (the motion pointed up for a thing moving down).
    #[test]
    fn a_moved_objects_motion_is_its_screen_motion() {
        let mut cam = Camera::new();
        cam.aspect = 16.0 / 9.0;
        let vp = cam.view_projection_matrix();
        let (w, h) = (2560.0_f32, 1440.0_f32);
        let to_px = |c: Vec4| Vec2::new((c.x / c.w * 0.5 + 0.5) * w, (0.5 - c.y / c.w * 0.5) * h);
        let fwd = cam.view_matrix().inverse().transform_vector3(-Vec3::Z).normalize();
        let then = cam.drawn_from() + fwd * 10.0;
        for step in [Vec3::X, Vec3::Y * -0.5, Vec3::new(0.3, 0.2, -2.0)] {
            let now = then + step;
            let (c_now, c_then) = (vp * now.extend(1.0), vp * then.extend(1.0));
            let mv = motion_uv(c_now, c_then);
            let px = to_px(c_now) - to_px(c_then);
            assert!((mv.x * w - px.x).abs() < 1e-2 && (mv.y * h - px.y).abs() < 1e-2, "step {step:?}: motion {:?} px vs screen {px:?}", mv * Vec2::new(w, h));
            // The history is fetched where it was: uv(now) - motion = uv(then).
            let uv_then = to_px(c_then) / Vec2::new(w, h);
            let fetched = to_px(c_now) / Vec2::new(w, h) - mv;
            assert!((fetched - uv_then).length() < 1e-5);
        }
        // Moved through the object book: last frame's model comes back for a mesh drawn once.
        let mut book = MotionBook::default();
        let a = Mat4::from_translation(then);
        let _ = book.prev_model(7, a, Mat4::IDENTITY);
        book.turn(true);
        let b = Mat4::from_translation(then + Vec3::X);
        assert_eq!(book.prev_model(7, b, Mat4::IDENTITY), a, "a mesh drawn once remembers where it was");
        // Behind the camera last frame: leaves the screen, so the history is rejected.
        assert!(motion_uv(Vec4::new(0.0, 0.0, 0.5, 1.0), Vec4::new(0.0, 0.0, 0.5, -1.0)).x >= 1.0);
    }

    /// Three doors of one shape: the one that opens is known by where it stood, whichever of the others is
    /// drawn beside it, and one that was not there last frame is taken as still.
    #[test]
    fn things_of_one_shape_each_keep_their_own_movement() {
        let at = |x: f32, turned: f32| Mat4::from_rotation_translation(glam::Quat::from_rotation_y(turned), Vec3::new(x, 1.0, 0.0));
        let frame = |book: &mut MotionBook, doors: &[Mat4]| -> Vec<Mat4> {
            book.turn(true);
            doors.iter().map(|m| book.prev_model(9, *m, Mat4::IDENTITY)).collect()
        };
        let mut book = MotionBook::default();
        let shut = [at(0.0, 0.0), at(4.0, 0.0), at(8.0, 0.0)];
        assert_eq!(frame(&mut book, &shut), shut, "nothing is known of a thing never drawn: still");
        // The middle one starts to open: its leaf turns and slides a little.
        let ajar = at(4.05, 0.1);
        assert_eq!(frame(&mut book, &[shut[0], ajar, shut[2]]), shut, "the opening door remembers where it was");
        // It turns on the spot.
        let wider = at(4.05, 0.2);
        assert_eq!(frame(&mut book, &[shut[0], wider, shut[2]]), [shut[0], ajar, shut[2]]);
        // The first goes out of view and another comes in before the last.
        let (more, new) = (at(4.1, 0.3), at(6.0, 0.0));
        assert_eq!(frame(&mut book, &[more, new, shut[2]]), [wider, new, shut[2]], "each is known by where it stood");
        // A herd on the move, its first animal gone.
        let cow = |i: usize, step: f32| at(i as f32 * 2.0 + step, 0.0);
        let herd: Vec<Mat4> = (0..300).map(|i| cow(i, 0.0)).collect();
        let _ = frame(&mut book, &herd);
        let moved: Vec<Mat4> = (1..300).map(|i| cow(i, 0.2)).collect();
        assert_eq!(frame(&mut book, &moved), herd[1..], "every animal of a herd keeps its own");
    }

    /// With the reuse switch off the history is thrown away EVERY frame, whatever else holds, and
    /// the motion book forgets too. Seen red 2026-11-13 with `history_kept` ignoring `reuse_on`.
    #[test]
    fn the_history_is_discarded_with_the_reuse_switch_off() {
        for had in [false, true] {
            for same in [false, true] {
                for asked in [false, true] {
                    for jumped in [false, true] {
                        for was_on in [false, true] {
                            assert!(!history_kept(false, had, same, asked, jumped, was_on));
                        }
                    }
                }
            }
        }
        assert!(history_kept(true, true, true, false, false, true), "and kept when nothing is wrong");
        assert!(!history_kept(true, true, false, false, false, true), "a resize discards it");
        assert!(!history_kept(true, true, true, true, false, true), "a cut discards it");
        assert!(!history_kept(true, true, true, false, true, true), "a jump discards it");
        assert!(!history_kept(true, true, true, false, false, false), "turning it on starts fresh");
        let mut book = MotionBook::default();
        let _ = book.prev_model(1, Mat4::from_translation(Vec3::X), Mat4::IDENTITY);
        book.turn(false);
        assert_eq!(book.prev_model(1, Mat4::IDENTITY, Mat4::IDENTITY), Mat4::IDENTITY, "the book forgets with the history");
    }

    /// The floating origin: a point still on the planet, placed by last frame's and this frame's
    /// body frames, maps from this frame's render space to last frame's through `frame_delta`,
    /// with the planet turned and the eye walked 3 m (planet-radius offsets, so f64 matters).
    #[test]
    fn the_floating_origin_reexpresses_last_frames_space() {
        let r = 6_371_000.0_f64;
        let body_pt = DVec3::new(10.0, r + 2.0, -30.0);
        let rot_o = DQuat::from_rotation_y(0.3);
        let rot_n = DQuat::from_rotation_y(0.3 + 7.3e-5 / 120.0);
        let eye_o = DVec3::new(0.0, r + 1.7, 0.0);
        let eye_n = eye_o + DVec3::new(3.0, 0.0, 0.0);
        let off_o = -(rot_o * eye_o);
        let off_n = -(rot_n * eye_n);
        let old = (rot_o * body_pt + off_o).as_vec3();
        let new = (rot_n * body_pt + off_n).as_vec3();
        let m = frame_delta((off_o, rot_o), (off_n, rot_n));
        let back = m.transform_point3(new);
        assert!((back - old).length() < 2e-3, "old {old:?} vs mapped {back:?}");
    }

    /// The shader's motion is the CPU twin's formula, so the test above speaks for the GPU.
    #[test]
    fn the_shader_motion_is_the_twin() {
        // The working copy is CRLF on Windows: read it the way the compiler does, line by line.
        let src = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl")).replace("\r\n", "\n");
        let at = src.find("fn taa_motion(").expect("taa_motion in 00-bindings-vertex.wgsl");
        let body = &src[at..at + src[at..].find("\n}\n").expect("end of taa_motion")];
        let flat: String = body.split_whitespace().collect();
        assert!(flat.contains("(cur-prev)*vec2<f32>(0.5,-0.5)"), "the shader's motion must be (now - then) * (0.5, -0.5): {body}");
        assert!(flat.contains("<=1.0e-6"), "and reject a point behind the camera: {body}");
    }

    /// FAINT SPECKS ARE LEFT, EDGES AND PRINT ARE SHARPENED (2026-12-23), by the real pass on the graphics card.
    /// Every other pixel a few hundredths off is what is left of a look that was averaged; made 2.6 times as strong
    /// it drew a weave on every wall in the shade.
    #[cfg(feature = "native")]
    #[test]
    fn faint_specks_are_left_and_edges_are_sharpened() {
        use super::super::{atmo_luts::f32_to_f16_bits as half, test_gpu};
        use wgpu::util::DeviceExt;
        let Some(gpu) = test_gpu::open(test_gpu::Ask::new("sharpening test")) else {
            println!("no GPU adapter; skipping the sharpening test");
            return;
        };
        let (device, queue) = (&gpu.device, &gpu.queue);
        // Specks of 3 in 100 on the left, a step from 0.2 to 0.5 on the right.
        const SIZE: (u32, u32) = (32, 16);
        const OUT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
        let light = |x: u32, y: u32| match x {
            0..16 => 0.4 * (1.0 + if (x + y) % 2 == 0 { 0.015 } else { -0.015 }),
            16..24 => 0.2,
            _ => 0.5,
        };
        let bytes: Vec<u8> = (0..SIZE.0 * SIZE.1).flat_map(|i| [light(i % SIZE.0, i / SIZE.0); 4]).flat_map(|v: f32| half(v).to_le_bytes()).collect();
        let size = wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 };
        let of = |format: wgpu::TextureFormat, usage: wgpu::TextureUsages| wgpu::TextureDescriptor {
            label: Some("sharpening test"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        };
        let seen = device.create_texture_with_data(queue, &of(HISTORY_FORMAT, wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST), Default::default(), &bytes);
        let out = device.create_texture(&of(OUT, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC));
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(shader_source().into()) });
        let pso = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_full"), buffers: &[], compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs_sharpen"), targets: &[Some(OUT.into())], compilation_options: Default::default() }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let params = TaaParams {
            size: [SIZE.0 as f32, SIZE.1 as f32, 1.0 / SIZE.0 as f32, 1.0 / SIZE.1 as f32],
            ctl: [0.0, 1.0, 0.0, 0.0],
            sky_reproj: Mat4::IDENTITY.to_cols_array_2d(),
            light: [1.0, 0.0, 0.0, 0.0],
        };
        let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::bytes_of(&params), usage: wgpu::BufferUsages::UNIFORM });
        let (seen, target) = (seen.create_view(&Default::default()), out.create_view(&Default::default()));
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pso.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&seen) },
                wgpu::BindGroupEntry { binding: 6, resource: params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(&seen) },
            ],
        });
        let read = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(512 * SIZE.1), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &target, depth_slice: None, resolve_target: None, ops: Default::default() })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pso);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(512), rows_per_image: None };
        encoder.copy_texture_to_buffer(out.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &read, layout }, size);
        queue.submit([encoder.finish()]);
        read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the picture maps"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
        let got = read.slice(..).get_mapped_range().expect("mapped");
        // Back to the values the pass was given: light over (0.25 + light).
        let at = |x: usize| {
            let light = f32::from_le_bytes(got[8 * 512 + x * 16..][..4].try_into().expect("four bytes"));
            light / (0.25 + light)
        };
        let specks = (at(8) - at(9)).abs() / (light(8, 8) - light(9, 8)).abs();
        assert!((specks - 1.0).abs() < 0.1, "specks come out {specks} times as strong");
        let (dark, bright) = (at(23), at(24));
        assert!(dark < 0.19 && bright > 0.51, "a step from 0.2 to 0.5 comes out {dark} to {bright}");
    }
}
