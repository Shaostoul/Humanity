//! MOVING WATER (2026-12-24, docs/design/water-effects.md): fountains, splashes and the pools they fall into.
//!
//! The thrown water is played back: how each bit of it flies was worked out once, by a simulation far finer than a
//! game could run (scripts/bake-water.js, data/water/pieces/), and is put on the true curved path that a turning ring gives
//! it (flight.rs). The pool it falls into is worked out as it happens (pool.rs), so whatever lands, wades or
//! blows on it moves it. What stands where is `data/water/fountains.ron`; what plays when is fountain.rs; the passes are
//! draw.rs.
//!
//! A room full of water (the flood hall, `data/water/flood.ron`) is worked out as it happens instead: room.rs.
//!
//! Nothing here is sent to anybody: each computer throws its own drops. Out of sight, or farther off than `FAR_M`, a
//! fountain costs nothing but its clock.

pub mod basin;
pub mod flight;
pub mod fountain;
mod draw;
pub(super) use draw::light_layout;
mod pieces;
mod pool;
pub mod room;

use std::sync::Arc;

use glam::{Mat4, Vec3};
use humanity_core::embedded_data::load_data_or_embedded;

use self::flight::Fall;
use self::fountain::{Fountains, Playback, Setup, FILE};
use super::camera::Camera;
use super::hand_in::TakesWork;
use super::Renderer;

/// Farther off than this a jet is thinner than a dot of the picture, metres.
const FAR_M: f32 = 120.0;
/// Farther off than this a room's water is neither worked out nor drawn, metres: it is no less work than near by.
const ROOM_FAR_M: f32 = 40.0;
/// The most fountains drawn in one frame: the nearest of them.
const MOST: usize = 4;

/// What a fountain is made of.
#[derive(Clone, Debug)]
pub enum Source {
    /// Its name in `data/water/fountains.ron`.
    Named(String),
    /// What somebody built (engine/home_water.rs). The same one from frame to frame while nothing on it changes.
    Built(Arc<Setup>),
}

impl PartialEq for Source {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Self::Named(a), Self::Named(b)) => a == b,
            (Self::Built(a), Self::Built(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// A fountain that stands somewhere, as the game says it does this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Fountain {
    /// Which one: the same number from frame to frame.
    pub id: u64,
    pub source: Source,
    /// How large it is beside the file's, 1 as it says there.
    pub size: f32,
    /// Whether its spouts are open; else its water lies still.
    pub runs: bool,
    /// From its own metres (x, z along the floor, y up, from its foot) to where the scene is drawn.
    pub into: Mat4,
    pub fall: Fall,
}

/// A room with water in it (room.rs), as the game says it is this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Hall {
    /// Which one: the same number from frame to frame.
    pub id: u64,
    pub def: Arc<room::Def>,
    pub now: room::Now,
    /// From the room's own metres (from its lowest corner) to where the scene is drawn.
    pub into: Mat4,
}

impl Hall {
    fn middle(&self) -> Vec3 {
        self.into.transform_point3(self.def.size() * 0.5)
    }
}

/// Its water between frames.
struct HallWater {
    id: u64,
    def: Arc<room::Def>,
    wider: f32,
    room: room::Room,
    blocks: draw::Blocks,
}

/// One thing a shader of the water's reads, for a bind group.
fn bound(binding: u32, resource: wgpu::BindingResource<'_>) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource }
}

/// What is made on a thread of its own the first time a fountain comes near.
struct Made {
    kit: draw::Kit,
    bits: draw::Bits,
    pieces: pieces::Pieces,
}

/// One fountain's water between frames.
struct Standing {
    id: u64,
    source: Source,
    size: f32,
    setup: Setup,
    cell_m: f32,
    playback: Playback,
    pool: Option<pool::Pool>,
    blocks: draw::Blocks,
    /// The box all of its water stays in, its own metres.
    lo: Vec3,
    hi: Vec3,
}

/// The renderer's own.
pub struct MovingWater {
    file: Fountains,
    /// The fountains of this frame, and how long it is, seconds (the engine says, every frame).
    pub now: Vec<Fountain>,
    pub dt: f32,
    /// The rooms with water in them.
    pub halls: Vec<Hall>,
    /// Which part of the bits is shown and how wide a pool's cells are, metres (Settings > Graphics > Effects).
    pub share: f32,
    pub cell_m: f32,
    made: Option<Made>,
    making: Option<std::sync::mpsc::Receiver<Made>>,
    room_kit: Option<draw::RoomKit>,
    making_room: Option<std::sync::mpsc::Receiver<draw::RoomKit>>,
    rooms: Vec<HallWater>,
    pictures: Option<draw::Pictures>,
    copy: super::scene_copy::SceneCopy,
    standing: Vec<Standing>,
}

/// The file, or the built-in one while it does not read.
fn read() -> Fountains {
    load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Fountains::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
        .expect("the built-in water/fountains.ron reads (a test reads it)")
}

impl Default for MovingWater {
    fn default() -> Self {
        Self {
            file: read(),
            now: Vec::new(),
            dt: 0.0,
            halls: Vec::new(),
            share: 1.0,
            cell_m: 0.025,
            made: None,
            making: None,
            room_kit: None,
            making_room: None,
            rooms: Vec::new(),
            pictures: None,
            copy: Default::default(),
            standing: Vec::new(),
        }
    }
}

/// The box a setup's water stays in: its pool, the way of each jet, and the splash where it lands.
fn reaches(s: &Setup, fall: &Fall) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let mut take = |p: Vec3, by: f32| {
        lo = lo.min(p - by);
        hi = hi.max(p + by);
    };
    let level = s.pool.as_ref().map_or(0.0, |p| p.level_m);
    for c in s.pool.iter().flat_map(|p| p.span()) {
        take(Vec3::new(c.0, level, c.1), 0.15);
    }
    for j in s.spouts.iter().filter(|j| j.on) {
        let (at, speed) = (Vec3::from(j.at), Vec3::from(j.way).normalize_or(Vec3::Y) * j.speed_m_s);
        let lasts = fall.lands(at, speed, level, 12.0).unwrap_or(12.0);
        for i in 0..=24 {
            take(fall.flies(at, speed, lasts * i as f32 / 24.0).0, 0.5);
        }
        let foot = fall.flies(at, speed, lasts).0;
        take(foot, 1.6);
    }
    (lo, hi)
}

impl Standing {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, made: &Made, f: &Fountain, setup: &Setup, look: &fountain::Look, cell_m: f32) -> Self {
        let setup = &setup.sized(f.size);
        let mut playback = Playback::new(f.id as u32 ^ (f.id >> 32) as u32);
        // It has been running for as long as anybody can remember.
        if f.runs {
            playback.soak(setup, &f.fall);
        }
        for _ in 0..if f.runs { 160 } else { 0 } {
            playback.step(0.05, true, setup, look, &f.fall, &made.pieces);
        }
        let (lo, hi) = reaches(setup, &f.fall);
        Self {
            id: f.id,
            source: f.source.clone(),
            size: f.size,
            setup: setup.clone(),
            cell_m,
            playback,
            pool: setup.pool.as_ref().and_then(|p| pool::Grid::of(p, cell_m)).map(|g| pool::Pool::new(device, queue, &made.kit.steps, g)),
            blocks: draw::Blocks::new(device),
            lo,
            hi,
        }
    }

    /// Somebody changed it: what is in the air flies on, and a pool that has only another level drains or fills to that.
    fn take(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, made: &Made, f: &Fountain, setup: &Setup) {
        self.source = f.source.clone();
        self.setup = setup.sized(f.size);
        let grid = self.setup.pool.as_ref().and_then(|p| pool::Grid::of(p, self.cell_m));
        let kept = grid.as_ref().zip(self.pool.as_mut()).is_some_and(|(g, p)| p.take(g));
        if !kept {
            self.pool = grid.map(|g| pool::Pool::new(device, queue, &made.kit.steps, g));
        }
        (self.lo, self.hi) = reaches(&self.setup, &f.fall);
    }

    fn middle(&self, into: Mat4) -> Vec3 {
        into.transform_point3((self.lo + self.hi) * 0.5)
    }
}

/// Which part of the bits a fountain `far` metres off is shown with: all while a drop is a third of a dot, then the
/// fewer the smaller they are.
fn share_at(far: f32, dots: f32) -> f32 {
    (0.004 * dots / far.max(0.1) / 0.35).clamp(0.12, 1.0)
}

impl MovingWater {
    /// data/water/fountains.ron or a piece was saved.
    pub fn reread(&mut self) {
        self.file = read();
        self.standing.clear();
    }

    /// How a fountain sounds (engine/water_sound.rs).
    pub fn sound(&self) -> &humanity_core::audio::falling_water::Sound {
        &self.file.sound
    }

    /// Every fountain that runs, and every pipe that burst: where it is, and how strong its jets are together beside the town
    /// square's.
    pub fn running(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        let burst = self.halls.iter().filter(|h| h.now.pipe).map(|h| (h.into.transform_point3(h.def.pipe.at.into()), fountain::strength(h.def.pipe.wide_m, h.def.pipe.speed_m_s)));
        self.now.iter().filter(|f| f.runs).filter_map(|f| {
            let spouts = &self.setup(f)?.spouts;
            let one = |s: &fountain::Spout| fountain::strength(s.wide_m * f.size, s.speed_m_s * f.size.sqrt());
            Some((f.into.w_axis.truncate(), spouts.iter().filter(|s| s.on).map(one).sum()))
        }).chain(burst)
    }

    /// What a Spout that a person puts somewhere plays (engine/home_water.rs).
    pub fn made(&self) -> &fountain::Made {
        &self.file.made
    }

    fn setup<'a>(&'a self, f: &'a Fountain) -> Option<&'a Setup> {
        match &f.source {
            Source::Named(n) => self.file.setups.get(n),
            Source::Built(s) => Some(s),
        }
    }

    /// The wet spots beside the fountains (engine/marks.rs), each with the kind of mark it is, its place and up in render
    /// space, how many times that kind's own size, its seed, and how much of it is not dry yet, 0 to 1.
    pub fn wet(&self) -> impl Iterator<Item = (&str, Vec3, Vec3, f32, u16, f32)> {
        self.standing.iter().filter_map(|s| Some((s, s.setup.wets.as_ref()?, self.now.iter().find(|f| f.id == s.id)?))).flat_map(|(s, w, f)| {
            let up = f.into.y_axis.truncate();
            s.playback.spots.iter().map(move |p| {
                let left = 1.0 - (s.playback.clock - p.born) as f32 / w.dry_s.max(0.01);
                (w.mark.as_str(), f.into.transform_point3(p.at), up, s.size, p.seed, (1.6 * left).clamp(0.0, 1.0))
            })
        })
    }

    /// Whether a fountain is near enough to be drawn.
    fn near(&self, eye: Vec3) -> bool {
        self.now.iter().any(|f| f.into.w_axis.truncate().distance(eye) < FAR_M) || self.hall_near(eye)
    }

    /// Whether a room with water in it is.
    fn hall_near(&self, eye: Vec3) -> bool {
        self.halls.iter().any(|h| h.middle().distance(eye) < ROOM_FAR_M)
    }

    /// The video memory it holds now.
    pub fn vram_bytes(&self) -> u64 {
        self.made.as_ref().map_or(0, |m| m.bits.vram_bytes())
            + self.pictures.as_ref().map_or(0, |p| p.vram_bytes())
            + self.copy.vram_bytes()
            + self.standing.iter().filter_map(|s| s.pool.as_ref()).map(|p| p.vram_bytes()).sum::<u64>()
            + self.rooms.iter().map(|r| r.room.vram_bytes()).sum::<u64>()
    }
}

impl Renderer {
    fn water_eye(&self, camera: &Camera) -> draw::Eye {
        draw::Eye::new(camera.drawn_from(), camera.view_matrix(), camera.projection_matrix(), self.shift_ndc(), self.depth_size())
    }

    /// Get ready for this frame. Whether moving water will want the picture of distances (view_distance.rs).
    pub(super) fn moving_water_wanted(&mut self, camera: &Camera) -> bool {
        let flat = camera.projection_matrix().w_axis.w > 0.5; // orthographic: a drawing, not an eye
        let (scene_format, depth_format) = (self.scene_format(), self.depth_texture.format());
        let w = &mut self.moving_water;
        if flat || !w.near(camera.drawn_from()) {
            // Nobody near: give the memory back, all but what was slow to make.
            w.pictures = None;
            w.copy.drop_picture();
            return false;
        }
        if !w.hall_near(camera.drawn_from()) {
            w.rooms.clear();
        } else if let (Some(m), None) = (&w.made, &w.room_kit) {
            // The first room that comes near: what it needs besides.
            let rx = w.making_room.get_or_insert_with(|| {
                let (device, shared) = (self.device.clone(), m.kit.shared());
                let (camera, textures) = (self.pipeline.camera_bind_group_layout.clone(), self.pipeline.water_light_layout.clone());
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::Builder::new()
                    .name("water-room".into())
                    .spawn(move || {
                        let into = draw::Into { scene_format, depth_format, camera: &camera, textures: &textures };
                        let look = draw::look_source(&super::shader_loader::boot_pbr_source(), None);
                        drop(tx.send(draw::RoomKit::new(&device, &look, &into, &shared)));
                    })
                    .expect("a thread for the room's shaders");
                rx
            });
            if let Ok(kit) = rx.try_recv() {
                (w.room_kit, w.making_room) = (Some(kit), None);
            }
        }
        if w.made.is_some() {
            return true;
        }
        if let Some(rx) = &w.making {
            if let Ok(m) = rx.try_recv() {
                w.made = Some(m);
                w.making = None;
            }
            return w.made.is_some();
        }
        let (tx, rx) = std::sync::mpsc::channel();
        w.making = Some(rx);
        let (device, queue) = (self.device.clone(), self.queue.clone());
        let (camera, textures) = (self.pipeline.camera_bind_group_layout.clone(), self.pipeline.water_light_layout.clone());
        std::thread::Builder::new()
            .name("moving-water".into())
            .spawn(move || {
                let into = draw::Into { scene_format, depth_format, camera: &camera, textures: &textures };
                let kit = draw::Kit::new(&device, draw::look_source(&super::shader_loader::boot_pbr_source(), None), &into);
                let pieces = pieces::Pieces::read(&humanity_core::storage::data_dir());
                let _ = tx.send(Made { kit, bits: draw::Bits::new(&device, &queue, &pieces.bits), pieces });
            })
            .expect("a thread for the water's shaders");
        false
    }

    /// Group 3 for the water: `seen` is what it bends (draw.rs `light_layout`).
    fn water_light_group(&self, seen: &wgpu::TextureView) -> wgpu::BindGroup {
        use wgpu::BindingResource as R;
        let bound = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water_light"),
            layout: &self.pipeline.water_light_layout,
            entries: &[
                bound(0, R::TextureView(seen)),
                bound(1, R::Sampler(&self.albedo_sampler)),
                bound(6, R::TextureView(&self.shadow_map_view)),
                bound(7, R::Sampler(&self.shadow_comparison_sampler)),
                bound(8, self.shadow_uniform_buffer.as_entire_binding()),
                bound(13, R::TextureView(&self.sky_view.target_view)),
            ],
        })
    }

    /// The lamps that light a fountain most.
    fn water_lamps(&self, at: Vec3) -> Vec<draw::Lamp> {
        let mut lit: Vec<(f32, draw::Lamp)> = self
            .cur_lights
            .iter()
            .map(|l| {
                let light = l.color.map(|c| c * l.intensity);
                (super::light::falloff(l.pos.distance(at), l.range) * light.iter().sum::<f32>(), draw::Lamp { at: l.pos, reach_m: l.range, light })
            })
            .filter(|l| l.0 > 0.0)
            .collect();
        lit.sort_by(|a, b| b.0.total_cmp(&a.0));
        lit.into_iter().take(draw::LAMPS).map(|l| l.1).collect()
    }

    /// Take every fountain on by this frame and draw those in sight over `view`. Call when everything that is not
    /// see-through is drawn and its distances are read (`view_distance_scene`), before what is see-through.
    pub fn render_moving_water_onto(&mut self, camera: &Camera, view: &wgpu::TextureView) {
        let _cost = humanity_core::frame_costs::stage("cpu.moving_water");
        let eye = self.water_eye(camera);
        let mut w = std::mem::take(&mut self.moving_water.standing);
        let water = &mut self.moving_water;
        let (dt, cell_m) = (water.dt.clamp(0.0, 0.25), water.cell_m);
        let near = |f: &&Fountain| f.into.w_axis.truncate().distance(eye.at) < FAR_M;
        let same = |f: &Fountain, s: &Standing| f.id == s.id && f.size == s.size && (f.source == s.source || matches!((&f.source, &s.source), (Source::Built(_), Source::Built(_))));
        w.retain(|s| s.cell_m == cell_m && water.now.iter().filter(near).any(|f| same(f, s)));
        let (Some(made), true) = (&water.made, water.near(eye.at)) else {
            humanity_core::frame_costs::set_vram("vram.moving_water", water.vram_bytes());
            return;
        };
        for f in water.now.iter().filter(near) {
            let Some(setup) = water.setup(f) else { continue };
            match w.iter_mut().find(|s| s.id == f.id) {
                None => w.push(Standing::new(&self.device, &self.queue, made, f, setup, &water.file.look, cell_m)),
                Some(s) if s.source != f.source => s.take(&self.device, &self.queue, made, f, setup),
                Some(_) => {}
            }
        }
        // The nearest first; what is out of sight only has its clock go on.
        let mut seen: Vec<(f32, usize, usize, [u32; 4], Vec<fountain::Press>)> = Vec::new();
        for (i, s) in w.iter_mut().enumerate() {
            let Some(n) = water.now.iter().position(|f| f.id == s.id) else { continue };
            let f = &water.now[n];
            let presses = s.playback.step(dt, f.runs, &s.setup, &water.file.look, &f.fall, &made.pieces);
            if let Some(part) = eye.sees(f.into, s.lo, s.hi) {
                seen.push((s.middle(f.into).distance(eye.at), i, n, part, presses));
            }
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        seen.truncate(MOST);
        let halls = water.halls_seen(&self.device, &self.queue, &eye);
        if !seen.is_empty() || !halls.is_empty() {
            water.copy.fit(&self.device, eye.size);
            if water.pictures.as_ref().is_none_or(|p| p.size() != eye.size) {
                water.pictures = Some(draw::Pictures::new(&self.device, eye.size));
            }
        }
        // What bends and mirrors looks at the picture with the sea's own functions (92-clear-water.wgsl), which go by the
        // camera's block: straight up there, and how many steps a mirrored ray may take.
        let mut u = self.transparent_uniform(camera, false);
        let first = seen.first().map(|s| self.moving_water.now[s.2].into).or_else(|| halls.first().map(|h| self.moving_water.halls[h.1].into));
        if let Some(into) = first {
            let up = into.y_axis.truncate().normalize_or(Vec3::Y);
            u.sea = [[up.x, up.y, up.z, 1.0e6], [0.0, self.moving_water.file.look.mirror_steps as f32, 0.0, 0.0]];
            self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&u));
        }
        // Farthest first: the nearer is drawn over it.
        let nearest = seen.first().map_or(f32::MAX, |s| s.0);
        let (beyond, before): (Vec<_>, Vec<_>) = halls.into_iter().partition(|h| h.0 >= nearest);
        self.draw_halls(eye, view, &beyond);
        for (_, i, n, part, presses) in seen.iter().rev() {
            let s = &mut w[*i];
            let water = &self.moving_water;
            let (f, look) = (&water.now[*n], &water.file.look);
            let (Some(made), Some(pictures), Some(far)) = (&water.made, &water.pictures, self.view_distance.view()) else { break };
            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("moving_water") });
            if let Some(p) = &mut s.pool {
                let ways = pool::Ways { pull: f.fall.pull.max(0.1), ripples_last_s: look.ripples_last_s, drag: look.drag, foam_lasts_s: look.foam_lasts_s };
                p.step(&self.queue, &mut encoder, &made.kit.steps, dt, presses, ways, self.compute_pass_timer("gpu.water_pool"));
            }
            let middle = s.middle(f.into);
            let shot = draw::Shot {
                blocks: &s.blocks,
                into: f.into,
                fall: f.fall,
                pool: s.pool.as_ref(),
                rim_m: s.setup.rim_m(),
                playing: &s.playback.playing,
                room: None,
                clock: s.playback.clock,
                share: water.share.clamp(0.05, 1.0) * share_at(middle.distance(eye.at), eye.dots()),
                lamps: self.water_lamps(middle),
                look,
                dt,
                part: *part,
            };
            let onto = draw::Onto {
                eye,
                scene: view,
                beside: [&self.beside.motion_view, &self.beside.near_view, &self.beside.surf_view],
                depth: &self.depth_view,
                far,
                camera: &self.camera_bind_group,
                textures: &|v| self.water_light_group(v),
                timer: &|id| self.pass_timer(id),
                fly_timer: self.compute_pass_timer("gpu.water_thrown"),
            };
            draw::draw(&self.device, &self.queue, &mut encoder, &made.kit, &made.bits, pictures, &water.copy, &shot, onto);
            self.queue.hand_in(encoder);
        }
        self.draw_halls(eye, view, &before);
        self.moving_water.standing = w;
        humanity_core::frame_costs::set_vram("vram.moving_water", self.moving_water.vram_bytes());
    }

    /// Take the water of the rooms `halls` on (each how far off, which of them, and the part of the picture it is in) and draw
    /// it, the farthest first.
    fn draw_halls(&mut self, eye: draw::Eye, view: &wgpu::TextureView, halls: &[(f32, usize, [u32; 4])]) {
        let mut rooms = std::mem::take(&mut self.moving_water.rooms);
        for (_, n, part) in halls.iter().rev() {
            let water = &self.moving_water;
            let hall = &water.halls[*n];
            let Some(h) = rooms.iter_mut().find(|r| r.id == hall.id) else { continue };
            let (Some(made), Some(kit), Some(pictures), Some(far)) = (&water.made, &water.room_kit, &water.pictures, self.view_distance.view()) else { break };
            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("water_room") });
            h.room.step(&self.queue, &mut encoder, &kit.steps, &hall.def, &hall.now, water.dt.clamp(0.0, 0.25), &|| self.compute_pass_timer("gpu.water_room"));
            let shot = draw::Shot {
                blocks: &h.blocks,
                into: hall.into,
                fall: Fall { turn: hall.now.axis * hall.now.turns, pull: hall.now.pull().length() },
                pool: None,
                rim_m: 0.0,
                playing: &[],
                room: Some(draw::RoomShot { kit, room: &h.room, def: &hall.def }),
                clock: 0.0,
                share: water.share.clamp(0.05, 1.0),
                lamps: self.water_lamps(hall.middle()),
                look: &water.file.look,
                dt: water.dt,
                part: *part,
            };
            let onto = draw::Onto {
                eye,
                scene: view,
                beside: [&self.beside.motion_view, &self.beside.near_view, &self.beside.surf_view],
                depth: &self.depth_view,
                far,
                camera: &self.camera_bind_group,
                textures: &|v| self.water_light_group(v),
                timer: &|id| self.pass_timer(id),
                fly_timer: self.compute_pass_timer("gpu.water_thrown"),
            };
            draw::draw(&self.device, &self.queue, &mut encoder, &made.kit, &made.bits, pictures, &water.copy, &shot, onto);
            self.queue.hand_in(encoder);
        }
        self.moving_water.rooms = rooms;
    }
}

impl MovingWater {
    /// The rooms in sight, the nearest first, each with its water: how far off, which, and the part of the picture it is in.
    /// The bare queue only for a room new in sight: reaching for it waits for every pass so far (renderer/hand_in.rs).
    fn halls_seen(&mut self, device: &wgpu::Device, queue: &impl TakesWork, eye: &draw::Eye) -> Vec<(f32, usize, [u32; 4])> {
        // Twice as wide cells as the design where a pool's are (Settings > Graphics > Effects).
        let wider = (self.cell_m / 0.025).clamp(0.7, 4.0);
        let Some(kit) = &self.room_kit else { return Vec::new() };
        self.rooms.retain(|r| r.wider == wider && self.halls.iter().any(|h| h.id == r.id && Arc::ptr_eq(&h.def, &r.def)));
        let mut seen: Vec<_> = (0..).zip(&self.halls).filter_map(|(n, h)| {
            let far = h.middle().distance(eye.at);
            Some((far, n, eye.sees(h.into, Vec3::ZERO, h.def.size()).filter(|_| far < ROOM_FAR_M)?))
        }).collect();
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        seen.truncate(1);
        for (_, n, _) in &seen {
            let h = &self.halls[*n];
            if self.rooms.iter().all(|r| r.id != h.id) {
                self.rooms.push(HallWater { id: h.id, def: h.def.clone(), wider, room: room::Room::new(device, queue.bare(), &kit.steps, &h.def, wider, &h.now), blocks: draw::Blocks::new(device) });
            }
        }
        seen
    }
}

/// Every shader of the moving water by what it draws, put together as the game does. LOCKSTEP with who builds it: draw.rs, pool.rs, room.rs.
#[cfg(all(test, feature = "native"))]
pub(super) fn sources(surface: &str) -> Vec<(&'static str, String)> {
    use draw::{look_source, APART, FLY, SKIN, WATER};
    use room::{ROOM, SEEN, SHOWN, STEPS};
    let look = look_source(surface, None);
    vec![
        ("the pool", pool::WGSL.to_owned()),
        ("the thrown water", [WATER, APART, FLY].concat()),
        ("its skin", [WATER, SKIN].concat()),
        ("a room's steps", format!("{ROOM}\n{STEPS}")),
        ("a room's picture", format!("{WATER}\n{ROOM}\n{SHOWN}")),
        ("a room's skin", format!("{WATER}\n{ROOM}\n{SKIN}\n{SEEN}")),
        ("a room's look", draw::room_look_source(&look)),
        ("the look", look),
    ]
}

#[cfg(all(test, feature = "native"))]
mod apart_tests;
#[cfg(all(test, feature = "native"))]
#[path = "tests.rs"]
mod tests;
