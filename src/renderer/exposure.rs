//! EYES THAT ADAPT (2026-12-22, docs/design/lighting.md section 2.8): how much the scene's
//! light is multiplied by before the tone curve, found from the picture itself.
//!
//! EACH FRAME: the finished scene's light is counted into a histogram on the graphics card
//! (exposure_meter.wgsl), read back two or three frames later without waiting for it, and the
//! exposure walks toward what [`curve::Look`] asks for a view that bright (exposure_curve.rs has the
//! arithmetic, data/lighting/exposure.ron the numbers).
//!
//! PRE-EXPOSURE: the number is multiplied in by every shader that writes real light, before the
//! half-float write (`Camera::exposure`), not by the present: moonlight is under what a half
//! float holds well. Whatever keeps light from one frame to the next also keeps the exposure it was
//! written at, and is brought to the new frame's (anti-aliasing's history, the clouds').
//!
//! WHO HAS AN EYE: the window, and each camera screen (engine/screens/camera.rs keeps its own). A
//! mirror and a screenshot share the window's; the Maps page's pictures have none: the world is drawn at
//! 1, as at noon, and a plan of a ship's level at what its rooms' light asks for ([`Eyes::for_rooms`]).
//!
//! A CUT SNAPS: after a teleport, a rig's jump or world entry the first [`SNAP_READS`] readings are
//! taken whole, with no walk. THE REUSE SWITCH: easing is data kept across frames, so with
//! `humanity_core::reuse::enabled()` false every reading is taken whole.

#[path = "exposure_curve.rs"]
pub mod curve;
#[path = "eye_white.rs"]
pub mod white;
#[path = "eye_night.rs"]
pub mod night;
#[path = "eye_own.rs"]
pub mod own;

use super::hand_in::TakesWork;
use curve::{Look, BINS, LOG2_NITS, LUX_PER_UNIT};
use super::camera::Camera;
use super::scene_target::SceneTarget;
use super::street_light::StreetLight;
use super::Renderer;
use glam::Vec3;
use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

/// The brightness setting's range, stops either way.
pub const MAX_STOPS: f32 = 2.0;
/// The data file, under the data folder.
pub const LOOK_PATH: &str = "lighting/exposure.ron";
/// Readings in flight at once: the card finishes a frame one to three frames after it was sent.
const RING: usize = 4;
/// Readings taken whole after a cut: the ones already in flight are of the old view, and the first
/// of the new one is measured at the old exposure, where a very dark view may have rounded to black.
const SNAP_READS: u32 = 8;
/// The bins, what the whole picture weighs, and three colours: the sky's light under the Sun, under the Moon, and
/// the light in the eye's room (exposure_meter.wgsl).
const WORDS: usize = BINS + 1 + 9;
const BYTES: u64 = (WORDS * 4) as u64;

const FREE: u8 = 0;
const SENT: u8 = 1;
const READY: u8 = 2;

/// The counting pass, shared by every view.
pub struct MeterPass {
    pipeline: wgpu::ComputePipeline,
}

/// One view's eye: its exposure and its readings. The window has one, and so has each camera screen.
pub struct Eye {
    bins: wgpu::Buffer,
    params: wgpu::Buffer,
    ring: Vec<(wgpu::Buffer, Arc<AtomicU8>)>,
    next: Cell<usize>,
    /// This frame's exposure.
    now: f32,
    /// The latest reading, nits.
    nits: Option<f32>,
    /// The three colours that came with it.
    colours: [Vec3; 3],
    snap: u32,
}

impl MeterPass {
    pub fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Exposure Meter Shader"),
            source: wgpu::ShaderSource::Wgsl(super::sun_glare::with_glare(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/exposure_meter.wgsl"))).into()),
        });
        Self {
            pipeline: device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("Exposure Meter Pipeline"),
                layout: None,
                module: &module,
                entry_point: Some("cs_meter"),
                compilation_options: Default::default(),
                cache: None,
            }),
        }
    }

    /// Count `scene` (light at `eye`'s exposure, with the view's own `motion` target) into a free reading
    /// of `eye`'s, under `sun` units of sunlight, with the Sun's `glare` in the lens (its uniform and the share of the disc in sight),
    /// and read the light round it from the sky's picture and the rooms' (`light`, and the texel of the eye's room); nothing when all are still on their way. Call [`Eye::sent`] once the encoder is submitted.
    pub fn encode(&self, device: &wgpu::Device, queue: &impl TakesWork, encoder: &mut wgpu::CommandEncoder, scene: &wgpu::TextureView, motion: &wgpu::TextureView, size: (u32, u32), eye: &Eye, look: &Look, sun: f32, glare: (&wgpu::Buffer, &wgpu::TextureView), light: (&wgpu::TextureView, &wgpu::TextureView, Option<[u32; 2]>), timer: Option<wgpu::ComputePassTimestampWrites<'_>>) -> bool {
        let (read, state) = &eye.ring[eye.next.get()];
        if state.load(Ordering::Acquire) != FREE {
            return false;
        }
        let [lo, hi] = LOG2_NITS;
        let room = light.2.map_or([-1.0, 0.0], |[x, y]| [x as f32, y as f32]);
        let params = [LUX_PER_UNIT / eye.now.max(f32::MIN_POSITIVE), lo, (BINS - 1) as f32 / (hi - lo), look.edge, look.empty_sky, held_back(sun, eye.now, look.sunlit_at(eye.now)), 0.0, 0.0, room[0], room[1], 0.0, 0.0];
        queue.write_buffer(&eye.params, 0, bytemuck::cast_slice(&params));
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Exposure Meter Bind Group"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(scene) },
                wgpu::BindGroupEntry { binding: 1, resource: eye.params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: eye.bins.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(motion) },
                wgpu::BindGroupEntry { binding: 4, resource: glare.0.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(glare.1) },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(light.0) },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::TextureView(light.1) },
            ],
        });
        encoder.clear_buffer(&eye.bins, 0, None);
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Exposure Meter Pass"), timestamp_writes: timer });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            // One pixel in sixteen, in groups of 8 x 8.
            pass.dispatch_workgroups(size.0.div_ceil(32), size.1.div_ceil(32), 1);
        }
        encoder.copy_buffer_to_buffer(&eye.bins, 0, read, 0, BYTES);
        true
    }
}

impl Eye {
    pub fn new(device: &wgpu::Device) -> Self {
        let buffer = |label: &str, size: u64, usage: wgpu::BufferUsages| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
        use wgpu::BufferUsages as U;
        Self {
            bins: buffer("Exposure Bins", BYTES, U::STORAGE | U::COPY_SRC | U::COPY_DST),
            params: buffer("Exposure Meter Params", 48, U::UNIFORM | U::COPY_DST),
            ring: (0..RING).map(|_| (buffer("Exposure Reading", BYTES, U::COPY_DST | U::MAP_READ), Arc::new(AtomicU8::new(FREE)))).collect(),
            next: Cell::new(0),
            now: 1.0,
            nits: None,
            colours: [Vec3::ZERO; 3],
            snap: SNAP_READS,
        }
    }

    /// This frame's exposure.
    pub fn exposure(&self) -> f32 {
        self.now
    }

    /// The latest reading, nits (None before the first).
    pub fn nits(&self) -> Option<f32> {
        self.nits
    }

    /// Take the next readings whole: the view was cut.
    pub fn cut(&mut self) {
        self.snap = SNAP_READS;
    }

    /// Whether the readings after a cut have all come: a rig's picture waits for it.
    pub fn settled(&self) -> bool {
        self.snap == 0
    }

    /// Ask for the reading of what [`MeterPass::encode`] wrote into `encoder`, as soon as that is sent.
    pub fn ask(&self, encoder: &wgpu::CommandEncoder) {
        let (read, state) = &self.ring[self.next.get()];
        state.store(SENT, Ordering::Release);
        let state = state.clone();
        encoder.map_buffer_on_submit(read, wgpu::MapMode::Read, .., move |r| state.store(if r.is_ok() { READY } else { FREE }, Ordering::Release));
        self.next.set((self.next.get() + 1) % RING);
    }

    /// Start a frame: take the readings that have come, and walk `dt` seconds toward what they ask.
    /// `stops` is the person's own brightening (Settings), `held` a fixed exposure in place of all
    /// of it, `ease` false takes each reading whole.
    pub fn begin_frame(&mut self, look: &Look, dt: f32, stops: f32, held: Option<f32>, ease: bool) {
        // Oldest first: the ring's next slot is the one sent longest ago.
        for k in 0..RING {
            let (read, state) = &self.ring[(self.next.get() + k) % RING];
            if state.load(Ordering::Acquire) != READY {
                continue;
            }
            let counts: Vec<u32> = match read.slice(..).get_mapped_range() {
                Ok(v) => v.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect(),
                Err(_) => Vec::new(),
            };
            read.unmap();
            state.store(FREE, Ordering::Release);
            // A view of nothing but colours chosen for the screen has no light to read: what was found
            // before holds, and the reading has still come.
            let (counts, colours) = counts.split_at(counts.len().min(BINS + 1));
            for (to, from) in self.colours.iter_mut().zip(colours.chunks_exact(3)) {
                *to = Vec3::from_array([from[0], from[1], from[2]].map(f32::from_bits));
            }
            if let Some(n) = curve::meter(counts, look) {
                self.nits = Some(n);
            }
            if !counts.is_empty() {
                self.snap = self.snap.saturating_sub(1);
            }
        }
        let aim = self.nits.map(|n| look.exposure_for(n) * stops.exp2());
        self.now = match (held, aim) {
            (Some(h), _) => h,
            (None, Some(a)) if self.snap > 0 || !ease => a,
            (None, Some(a)) => look.step(self.now, a, dt),
            (None, None) => self.now,
        };
    }
}

impl Look {
    /// The numbers on disk, or the ones in the exe when the file does not read (the log says why).
    pub fn read() -> Self {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), LOOK_PATH, |bytes| {
            Self::parse(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)
        })
        .expect("the built-in data/lighting/exposure.ron reads (exposure_curve.rs tests)")
    }
}

/// Where it is asked how much light falls before an eye in the open: these metres ahead over the ground, straight on and
/// this part of that to either side, and this far under an eye standing up (on a ring's deck, half a metre over the deck however
/// high the eye is: from a balcony the street's lamps are below).
const BEFORE_M: [f32; 5] = [2.0, 5.0, 12.0, 28.0, 60.0];
const BESIDE: f32 = 0.35;
const UNDER_M: f32 = 1.2;

/// THE LIGHT ROUND AN EYE IN THE OPEN, over pi: where it is and over the ground before it, each place as much as it is lit.
/// An eye gets used to what it looks at, and a street's lamps light only the ground near them: counted at the eye alone,
/// between two lamps, the ship's town square at midnight was the amber sky's, and its yellow and red walls, which stand
/// in the lamps' light, came out green and purple (2026-12-25).
fn light_before(eye: Vec3, right: Vec3, up: Vec3, lamps: &[super::light::RoomLight], street: Option<&StreetLight>, open: [f32; 3], under: f32) -> Vec3 {
    let far = BEFORE_M[BEFORE_M.len() - 1] * (1.0 + BESIDE);
    let near: Vec<_> = lamps.iter().filter(|l| l.pos.distance_squared(eye) < (far + l.range).powi(2)).copied().collect();
    // The lamps along a ring's streets stand in no list (street_light.rs).
    let at = |p: Vec3| Vec3::from_array(super::particle_pool::light_at(p, &near, open)) + street.map_or(Vec3::ZERO, |s| s.at(p));
    // Level, however far up or down it looks.
    let ahead = up.cross(right);
    let mut sum = at(eye);
    for d in BEFORE_M {
        for side in [-BESIDE, 0.0, BESIDE] {
            sum += at(eye + (ahead + right * side) * d - up * under);
        }
    }
    sum / (1 + 3 * BEFORE_M.len()) as f32
}

/// How much of the Sun's light counts for what an eye under a sky takes for white: as much as level ground gets of it, so all of it
/// (the half [`super::Renderer::open_light`] takes) from 30 degrees up, and next to nothing when it sets. A low Sun lights only what
/// stands facing it; the ground, and an eye, get the sky's light. So the sky is the evening's white, and what the Sun
/// still reaches is golden, then red. Counted whole, eyes took the sunset's own orange for white: gray clouds before a
/// green sky (seen in the game 2026-12-26).
fn on_level_ground(up: Vec3, sun: Vec3) -> f32 {
    (2.0 * up.dot(sun.normalize_or_zero())).clamp(0.0, 1.0)
}

/// THE LIGHT THAT FALLS WHERE THE WINDOW'S EYE IS, for what it takes for white: the part the processor knows, taken as
/// the frame is counted. The sky's own light and what a room's walls send back come with the readings.
#[derive(Debug, Clone, Copy, Default)]
struct Falls {
    /// The lamps' light, and in the open the Sun's or a ring's, over pi ([`light_before`]).
    here: Vec3,
    /// In a room, or a yard: what its walls send back counts too.
    room: bool,
    /// The Moon's light while it leads; none where no sky is overhead. A room with a lid has the sky's light in what
    /// it sends back.
    sky: Option<Vec3>,
    /// How much of the sky's light counts as plain white (`eye_white.rs` `evening_at`); in `here` the Sun's does already.
    plain: f32,
}

/// `light` with so much of its colour gone, as bright as before.
fn plainer(light: Vec3, plain: f32) -> Vec3 {
    light.lerp(Vec3::splat(super::light::luminance(light.to_array())), plain)
}

impl Falls {
    /// All of it, with the colours of the latest reading.
    fn whole(&self, [sun, moon, room]: [Vec3; 3]) -> Vec3 {
        // Each sum is kept as its fourth root (`sky_term` in pbr/08-sky-light.wgsl).
        let sum = |c: Vec3| { let c = c.max(Vec3::ZERO); c * c * c * c };
        let sent_back = if self.room { room.max(Vec3::ZERO) / super::room_probes::GI_SCALE } else { Vec3::ZERO };
        let sky = self.sky.map_or(Vec3::ZERO, |m| sum(sun) * super::atmo_luts::SUN_UNITS + sum(moon) * m + super::atmo_luts::NIGHT_SKY);
        self.here + sent_back + plainer(sky, self.plain)
    }
}

/// What an eye makes of the light it gets, for the present pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    /// The light's own white becomes the screen's (eye_white.rs).
    pub white: white::Shown,
    /// The colour of things in the dark, and what tells how dark a pixel is (eye_night.rs); 0 last: never.
    pub night: [f32; 4],
    /// The light from which on it closes down on a thing by itself, and what is left of a doubling past it (eye_own.rs); the
    /// share of a colour that stays in the dark, and what a pixel's light is multiplied by to be its nits (eye_night.rs).
    pub own: [f32; 4],
    /// The same of what is much darker, by day (eye_own.rs `Dark::told`).
    pub dark: [f32; 4],
}

impl Seen {
    /// As a camera set for daylight sees it.
    pub const PLAIN: Self = Self { white: white::Shown::PLAIN, night: [0.0; 4], own: [0.0; 4], dark: [0.0; 4] };
}

/// The renderer's eyes: the counting pass, the numbers it follows and the window's eye.
pub struct Eyes {
    meter: MeterPass,
    look: Look,
    window: Eye,
    /// The eye of the off-screen view being drawn, while that view has one of its own.
    viewing: Option<Eye>,
    /// Dev pin (showcase `exposure`): every view is drawn at this, whatever it shows.
    pub pin: Option<f32>,
    /// Settings, as the window's frame began.
    gradual: bool,
    stops: f32,
    /// What the window's eye takes for white, and the light it finds that by.
    white: white::White,
    falls: Falls,
    /// Settings > Graphics > Image: eyes get used to a light's colour. Dev pin (showcase `eye_white`) over it.
    pub takes_white: bool,
    pub white_pin: Option<bool>,
    /// What it is used to seeing by. Settings > Graphics > Image: colours fade in the dark. Dev pin (showcase `night_sight`)
    /// over it.
    night: night::Night,
    pub loses_colour: bool,
    pub night_pin: Option<bool>,
    /// Dev pin (showcase `eye_own`): whether it closes down on bright things by itself, and opens for dark ones.
    pub own_pin: Option<[bool; 2]>,
    /// The widest open eye of an off-screen view in the last second, and how long ago it looked ([`Eyes::widest`]).
    views: Cell<(f32, f32)>,
    /// The last frame was a view of the world (not a page).
    seeing: Cell<bool>,
    /// How the world was drawn last frame (Settings > Graphics > Ship look); another way is a cut.
    drawn_as: u32,
}

impl Eyes {
    /// The nits this eye is used to by now.
    #[cfg(feature = "native")]
    pub(crate) fn used_to(&self) -> f32 {
        self.night.used_to()
    }

    pub fn new(device: &wgpu::Device, meter: MeterPass) -> Self {
        Self { meter, look: Look::read(), window: Eye::new(device), viewing: None, pin: None, gradual: true, stops: 0.0, white: Default::default(), falls: Falls::default(), takes_white: true, white_pin: None, night: Default::default(), loses_colour: true, night_pin: None, own_pin: None, views: Cell::new((0.0, 0.0)), seeing: Cell::new(false), drawn_as: 0 }
    }

    pub fn window(&self) -> &Eye {
        &self.window
    }

    pub(super) fn viewing(&self) -> Option<&Eye> {
        self.viewing.as_ref()
    }

    /// How the picture being shown is seen: with the window's white as the screen's, and with its colours fading where it is dark.
    /// A view with an eye of its own (a camera screen: a camera set for daylight) and a page's picture stay as they are.
    pub(super) fn sees(&self) -> Seen {
        if self.viewing.is_some() || !self.seeing.get() {
            return Seen::PLAIN;
        }
        let on = |pin: Option<bool>, chosen: bool| pin.unwrap_or(chosen);
        let exposure = self.window.exposure();
        let ([closes, opens], used_to) = (self.own_pin.unwrap_or([true; 2]), self.night.used_to());
        let [from, keeps] = if closes { self.look.own.told(exposure, used_to) } else { [0.0; 2] };
        let [left, nits] = self.night.told_colours(exposure, &self.look);
        Seen {
            white: if on(self.white_pin, self.takes_white) { self.white.shown(&self.look.white, exposure) } else { white::Shown::PLAIN },
            night: if on(self.night_pin, self.loses_colour) { self.night.told(exposure, &self.look) } else { [0.0; 4] },
            own: [from, keeps, left, nits],
            dark: if opens { self.look.own.dark.told(exposure, used_to) } else { [0.0; 4] },
        }
    }

    /// How far the widest open eye there is now is open: the window's, or a camera screen's that looks into a darker place. What
    /// this one does not see, nobody does.
    pub fn widest(&self) -> f32 {
        self.window.exposure().max(self.views.get().0)
    }

    /// The numbers it follows (`data/lighting/exposure.ron`).
    pub fn look(&self) -> &Look {
        &self.look
    }

    /// The exposure for a picture of lamp-lit rooms with their roof taken off, where `sun` units of
    /// sunlight fall on the floors: worked out, not measured, because a plan is drawn once and kept.
    pub fn for_rooms(&self, sun: f32) -> f32 {
        rooms_exposure(&self.look, sun)
    }

    /// The window's view was cut (a teleport, world entry): its next readings are taken whole.
    pub fn cut(&mut self) {
        self.window.cut();
    }

    /// The off-screen view `Renderer::eyes_begin_view` began is drawn: its eye back.
    pub fn end_view(&mut self) -> Option<Eye> {
        self.viewing.take()
    }

    /// Whether the window shows the world: on a page there is no view to settle.
    pub fn seeing(&self) -> bool {
        self.seeing.get()
    }

    /// A page covers the window this frame.
    pub fn shut(&self) {
        self.seeing.set(false);
    }

    /// Whether the window's exposure has found its view after a cut. A held one always has.
    pub fn settled(&self) -> bool {
        self.pin.is_some() || self.window.settled()
    }
}

#[cfg(test)]
#[path = "exposure_tests.rs"]
mod tests;

/// A lamp-lit room's light on its floor, lux.
const ROOM_LUX: f32 = 300.0;

fn rooms_exposure(look: &Look, sun: f32) -> f32 {
    let lux = (sun * LUX_PER_UNIT).max(ROOM_LUX);
    // What a middling floor under it shows.
    look.exposure_for(0.3 * lux / std::f32::consts::PI)
}

/// Whether an exposure walks to what a view asks for, or takes it at once.
/// reuse: site: the walk starts from the last frame's exposure; with the switch off each reading is
/// taken whole, so a frame's exposure depends on nothing but the view.
fn eases(gradual: bool) -> bool {
    gradual && humanity_core::reuse::enabled()
}

/// How many times brighter sunlight of `sun` units is than an exposure of `e` draws it (`sun_shown` in
/// 80-fragment-shared.wgsl): 1 while nothing is held back.
fn held_back(sun: f32, e: f32, most: f32) -> f32 {
    (sun / std::f32::consts::PI * e / most).max(1.0)
}

impl Renderer {
    /// Start the window's frame, `dt` seconds after the last: what its light is multiplied by, for
    /// the frame's camera. `gradual` and `stops` are Settings > Graphics > Image; `drawn_as` is any
    /// number that changes when the same world is suddenly drawn another way.
    pub fn eyes_begin_frame(&mut self, dt: f32, gradual: bool, stops: f32, drawn_as: u32) -> f32 {
        self.eyes.seeing.set(true);
        // A camera screen draws its picture every few frames, not every one.
        let (widest, ago) = self.eyes.views.get();
        self.eyes.views.set(if ago < 1.0 { (widest, ago + dt.max(0.0)) } else { (0.0, 0.0) });
        if std::mem::replace(&mut self.eyes.drawn_as, drawn_as) != drawn_as {
            self.eyes.cut();
        }
        self.eyes.gradual = gradual;
        self.eyes.stops = if stops.is_finite() { stops.clamp(-MAX_STOPS, MAX_STOPS) } else { 0.0 };
        let Eyes { look, window, pin, gradual, stops, white, falls, night, .. } = &mut self.eyes;
        let whole = window.snap > 0 || !eases(*gradual);
        window.begin_frame(look, dt, *stops, *pin, eases(*gradual));
        white.step(falls.whole(window.colours), dt, &look.white, whole);
        if let Some(n) = window.nits {
            night.step(n, dt, look, whole);
        }
        window.exposure()
    }

    /// Start an off-screen view that has an eye of its own (None: its first picture, `dt` seconds
    /// after its last one). [`Eyes::end_view`] gives the eye back.
    pub fn eyes_begin_view(&mut self, eye: Option<Eye>, dt: f32) -> f32 {
        let mut eye = eye.unwrap_or_else(|| Eye::new(&self.device));
        eye.begin_frame(&self.eyes.look, dt, self.eyes.stops, self.eyes.pin, eases(self.eyes.gradual));
        let e = eye.exposure();
        if e >= self.eyes.views.get().0 {
            self.eyes.views.set((e, 0.0));
        }
        self.eyes.viewing = Some(eye);
        e
    }

    /// Read `data/lighting/exposure.ron` again (a save to it, engine/hot_reload_gates.rs).
    pub fn reread_exposure_look(&mut self) {
        self.eyes.look = Look::read();
        log::info!("{LOOK_PATH}: {:?}", self.eyes.look);
    }

    /// A plan of a ship's level (the Maps page) is a picture of its rooms: exposed for their lamps, or for
    /// the daylight that falls in where the roof is taken off.
    pub fn expose_rooms(&self, camera: &mut Camera) {
        let (_, colour, strength) = self.cloud_ref_sun();
        camera.exposure = self.eyes.for_rooms(strength * super::light::luminance(colour));
        camera.sunlit = self.eyes.look().sunlit_at(camera.exposure);
    }

    /// Count `scene`'s light for `eye`, before the glow and the tone curve; true when it was
    /// (then [`Eye::sent`] after the submit).
    pub(super) fn encode_meter(&self, encoder: &mut wgpu::CommandEncoder, scene: &SceneTarget, eye: &Eye) -> bool {
        // While the Moon leads, what is held back is what the Sun lights: the Moon itself.
        let sun = if self.leading_moon().is_some() { super::key_lights::CELESTIAL_SUN_I } else { self.cloud_ref_sun().2 };
        self.eyes.meter.encode(&self.device, &self.queue, encoder, scene.view(), &self.beside.motion_view, scene.size(), eye, &self.eyes.look, sun, (self.present.glare_buffer(), self.present.sun_vis_view()), (&self.sky_view.target_view, &self.room_gi.atlas_view, self.room_gi.eye_texel()), self.compute_pass_timer("gpu.exposure"))
    }

    /// Count the window's light. Call when the world is drawn and before the marks, the lines and the
    /// particles: their colours are chosen for the screen and nothing says so in the motion target.
    pub fn count_light(&mut self, camera: &Camera) {
        let (room, outside, [sky, moon @ ..]) = (self.room_gi.eye_texel().is_some(), self.room_gi.eye_outside(), self.sky_told(1.0));
        let lamps: Vec<_> = self.room_gi.eye_lamps().iter().filter_map(|&i| self.cur_lights.get(i).copied()).collect();
        let mut open = if outside { self.open_light() } else { [0.0; 3] };
        // A ring's light comes from all along it, and in empty space there is no ground.
        let mut plain = 0.0;
        if sky > 0.0 && self.ring_shade_now().is_none() {
            let sun = Vec3::from_array(self.cur_sun.0);
            plain = self.eyes.look.white.evening_at(camera.up.dot(sun.normalize_or_zero()));
            open = plainer(Vec3::from_array(open) * on_level_ground(camera.up, sun), plain).to_array();
        }
        let eye = camera.drawn_from();
        let here = if outside {
            let under = self.ring_shade.map_or(UNDER_M, |s| (s.eye_m - 0.5).max(0.0));
            light_before(eye, camera.right(), camera.up, &lamps, self.street_light().as_ref(), open, under)
        } else {
            Vec3::from_array(super::particle_pool::light_at(eye, &lamps, open))
        };
        self.eyes.falls = Falls { here, room, sky: (outside && sky > 0.0).then(|| Vec3::from_array(moon)), plain };
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Exposure Encoder") });
        // How much of the Sun the finished world leaves in sight, for the glare the eye counts.
        self.encode_sun_vis_scene(&mut encoder);
        let counted = self.encode_meter(&mut encoder, &self.scene, self.eyes.window());
        if counted {
            self.eyes.window().ask(&encoder);
        }
        self.queue.hand_in(encoder);
    }
}
