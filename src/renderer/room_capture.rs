//! ROOM PICTURES (2026-12-22, docs/design/renderer-roadmap.md section 4, rung 3b): what the glossy things
//! in a room mirror of it, furniture and all.
//!
//! The room's shell (85-room-gi.wgsl `gi_room_seen`) gives a chrome tap the walls' light and nothing that
//! stands before them. Here each room near you is drawn from its middle, the six ways round, into a small
//! cube; filtered for every roughness (assets/shaders/room_capture.wgsl); and read by the reflections pass
//! ([`super::reflect`]) through the room's own box, so its walls, floor and ceiling land exactly where
//! they are (Lagarde and Zanuttini 2012, "Local Image-based Lighting With Parallax-corrected Cubemaps"). The
//! boxes are the light probes' own rooms ([`super::room_probes::RoomBox`]).
//!
//! NEVER STALE FOR LONG, AND NO BOOKKEEPING. No picture asks what changed: they are drawn again in turn for
//! as long as you are near, a face at a time, every other turn the room you stand in. A face is drawn one
//! frame in [`IDLE_FRAMES`]; when a lamp changes, one every frame, beginning with the room you stand in.
//! With the Dev page's reuse switch off, the room you stand in is drawn whole on every frame and no other
//! room has a picture.
//!
//! WHAT A PICTURE LEAVES OUT. People and animals (they move faster than their turn comes round: the
//! rung that traces the screen has them). The lamps themselves: a glossy thing already shows each lamp's own
//! light (`shiny_lamp`, `evaluate_light`), and would show it twice. See-through things. The sky: where
//! nothing was drawn the alpha is 0, and the pass looks further.
//!
//! WHICH ROOMS. Closed or glass-roofed ones no longer than [`LONGEST_M`]: a street or a field is no box
//! to anything standing in it.

use std::collections::HashSet;

use glam::{Mat4, Vec3};

use super::{camera, room_probes::RoomBox, side_view::SideBuffers, RenderObject, Renderer};

/// Rooms farther from the eye than this have no picture.
pub const REACH_M: f32 = 25.0;
/// The longest side of a room that has one.
pub const LONGEST_M: f32 = 30.0;
/// How high over the floor a tall room's picture is taken from; a low room's from its middle. The shader's
/// `ROOM_PICTURE_EYE` (96-reflect.wgsl) is the same.
pub const EYE_M: f32 = 1.5;
/// How far a picture sees, out of the windows too.
const FAR_M: f32 = 60.0;
const NEAR_M: f32 = 0.05;
/// Frames between two faces while nothing changes.
pub const IDLE_FRAMES: u64 = 4;
/// Seconds a new picture takes to come in over the shell.
const FADE_S: f32 = 0.4;
/// The coarsest mip's side.
const LAST_SIDE: u32 = 4;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const UNIFORM_STRIDE: u64 = 256;
const MAX_MIPS: u32 = 8;

/// The mips of a picture `side` texels wide, the last `LAST_SIDE`.
pub fn mips(side: u32) -> u32 {
    (side.max(LAST_SIDE) / LAST_SIDE).ilog2() + 1
}

/// The video memory `rooms` pictures of `side` texels take, with the one being drawn.
pub fn bytes(side: u32, rooms: u32) -> u64 {
    let cube: u64 = (0..mips(side)).map(|m| 6 * 8 * ((side >> m) as u64).pow(2)).sum();
    // Depth, motion and the surface beside the face being drawn.
    let beside = (side as u64).pow(2) * (4 + 8 + 4 + 8);
    cube * (rooms as u64 + 1) + beside
}

/// Where a room's picture is taken from.
pub fn stand(room: &RoomBox) -> Vec3 {
    let mid = (room.min + room.max) * 0.5;
    Vec3::new(mid.x, room.min.y + (room.size().y * 0.5).min(EYE_M), mid.z)
}

/// The view of face `f` from `eye`. A cube texture's axes are left-handed and the world's are not: the
/// picture is the world with z turned round, so every face is an ordinary view (no triangle turns its
/// back) and the reader turns z round again.
pub fn face_view(f: u32, eye: Vec3) -> camera::OffAxis {
    let (fwd, up) = match f {
        0 => (Vec3::X, Vec3::Y),
        1 => (Vec3::NEG_X, Vec3::Y),
        2 => (Vec3::Y, Vec3::Z),
        3 => (Vec3::NEG_Y, Vec3::NEG_Z),
        4 => (Vec3::NEG_Z, Vec3::Y),
        _ => (Vec3::Z, Vec3::Y),
    };
    camera::OffAxis {
        view: glam::camera::rh::view::look_to_mat4(eye, fwd, up),
        proj: super::mirror::off_axis_reverse_z(-NEAR_M, NEAR_M, -NEAR_M, NEAR_M, NEAR_M, FAR_M),
        eye,
    }
}

/// The rooms worth a picture, nearest first, the smallest of those the eye is in ahead.
pub fn wanted(rooms: &[RoomBox], eye: Vec3, most: usize) -> Vec<usize> {
    let mut out: Vec<(f32, f32, usize)> = rooms
        .iter()
        .enumerate()
        .take(super::room_probes::FACE_ROOMS as usize)
        .filter(|(_, r)| !r.open && r.size().max_element() <= LONGEST_M)
        .map(|(i, r)| (r.outside_distance(eye), r.volume(), i))
        .filter(|(d, _, _)| *d <= REACH_M)
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    out.into_iter().take(most).map(|(_, _, i)| i).collect()
}

/// One room's place among the pictures.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    /// Its place in the probes' list, and the box the picture was taken in (home frame).
    pub room: usize,
    pub bounds: (Vec3, Vec3),
    /// A picture is there.
    pub ready: bool,
    /// How far it has come in over the shell, 0 to 1.
    pub shown: f32,
    /// The exposure the picture was drawn at, which its reader takes out again.
    pub exposure: f32,
}

/// Give every wanted room a place: a room that left, or was rebuilt, gives its own up.
pub fn seat(slots: &mut [Option<Slot>], rooms: &[RoomBox], order: &[usize]) {
    for s in slots.iter_mut() {
        if s.as_ref().is_some_and(|k| !order.contains(&k.room) || rooms.get(k.room).is_none_or(|r| (r.min, r.max) != k.bounds)) {
            *s = None;
        }
    }
    for &room in order {
        if slots.iter().flatten().any(|k| k.room == room) {
            continue;
        }
        if let Some(free) = slots.iter_mut().find(|s| s.is_none()) {
            *free = Some(Slot { room, bounds: (rooms[room].min, rooms[room].max), ready: false, shown: 0.0, exposure: 1.0 });
        }
    }
}

/// Whose picture is drawn next: a room without one, nearest first; else, turn about, the nearest room and
/// each of the others.
pub fn next(slots: &[Option<Slot>], order: &[usize], turn: u64) -> Option<usize> {
    let place = |room: usize| slots.iter().position(|s| s.as_ref().is_some_and(|k| k.room == room));
    let seated: Vec<usize> = order.iter().filter_map(|&r| place(r)).collect();
    if let Some(&new) = seated.iter().find(|&&p| !slots[p].as_ref().is_some_and(|k| k.ready)) {
        return Some(new);
    }
    match seated.len() {
        0 => None,
        1 => Some(seated[0]),
        n if turn % 2 == 1 => Some(seated[1 + (turn / 2) as usize % (n - 1)]),
        _ => Some(seated[0]),
    }
}

/// The lamps as one number, whatever order they are listed in (the list is sorted by where you stand).
fn lamps_now(lights: &[super::light::RoomLight]) -> u64 {
    use std::hash::{Hash, Hasher};
    lights.iter().fold(0, |sum: u64, l| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        bytemuck::bytes_of(&super::light::gpu_packed(l)).hash(&mut h);
        sum.wrapping_add(h.finish())
    })
}

/// The room being drawn.
struct Work {
    slot: usize,
    room: usize,
    eye: Vec3,
    face: u32,
    /// The exposure its six faces are drawn at: the eye's when the first was.
    exposure: f32,
}

/// The textures at one level.
struct Textures {
    side: u32,
    rooms: u32,
    cubes: wgpu::Texture,
    /// The cube being drawn, with plain halved mips under it.
    drawn: wgpu::Texture,
    drawn_cube: wgpu::TextureView,
    faces: Vec<wgpu::TextureView>,
    buffers: SideBuffers,
    /// One bind group a mip: the halving (from mip m to m + 1).
    halves: Vec<wgpu::BindGroup>,
}

/// The pictures' state on the renderer.
pub struct RoomCaptures {
    /// Every room's cube, or one empty one while there are none.
    pub view: wgpu::TextureView,
    empty: wgpu::Texture,
    textures: Option<Textures>,
    slots: Vec<Option<Slot>>,
    work: Option<Work>,
    turn: u64,
    frame: u64,
    /// The lamps as of the last frame ([`lamps_now`]), to tell whether one changes.
    seen: u64,
    /// Frames left in which a face is drawn every time.
    hurry: u32,
    uniforms: wgpu::Buffer,
    sampler: wgpu::Sampler,
    half: wgpu::ComputePipeline,
    filter: wgpu::ComputePipeline,
    /// A picture is being drawn (`draw_skinned_middle` leaves the people out).
    pub(super) drawing: bool,
}

fn cube_texture(device: &wgpu::Device, label: &str, side: u32, layers: u32, mip_level_count: u32, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers },
        mip_level_count,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

fn cubes_view(t: &wgpu::Texture) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor { label: Some("Room Pictures"), dimension: Some(wgpu::TextureViewDimension::CubeArray), ..Default::default() })
}

/// Six layers of one mip, from `base`.
fn faces_view(t: &wgpu::Texture, base: u32, mip: u32) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor {
        label: Some("Room Picture Faces"),
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        base_array_layer: base,
        array_layer_count: Some(6),
        base_mip_level: mip,
        mip_level_count: Some(1),
        ..Default::default()
    })
}

impl RoomCaptures {
    /// Every room's picture is of another hour (room_day.rs), or nothing may outlive its frame: each is drawn anew.
    pub(super) fn forget(&mut self) {
        self.slots.iter_mut().for_each(|s| *s = None);
        self.work = None;
    }

    pub fn new(device: &wgpu::Device) -> Self {
        let empty = cube_texture(device, "Room Pictures (none)", 1, 6, 1, wgpu::TextureUsages::empty());
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("Room Picture Shader"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let pso = |entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: None,
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        Self {
            view: cubes_view(&empty),
            empty,
            textures: None,
            slots: Vec::new(),
            work: None,
            turn: 0,
            frame: 0,
            seen: 0,
            hurry: 0,
            uniforms: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Room Picture Uniforms"),
                size: UNIFORM_STRIDE * MAX_MIPS as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("Room Picture Sampler"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            }),
            half: pso("cs_half"),
            filter: pso("cs_filter"),
            drawing: false,
        }
    }

    pub fn vram_bytes(&self) -> u64 {
        self.textures.as_ref().map_or(0, |t| bytes(t.side, t.rooms))
    }

    /// How many rooms have a picture now.
    pub fn ready(&self) -> usize {
        self.slots.iter().flatten().filter(|s| s.ready).count()
    }

    /// The reader's table: by a room's place in the probes' list, its layer plus how far its picture has
    /// come in (under 1), or -1 for a room without one; then what turns the picture back into light.
    pub fn rows(&self) -> [[f32; 4]; super::room_probes::FACE_ROOMS as usize] {
        let mut out = [[-1.0; 4]; super::room_probes::FACE_ROOMS as usize];
        for (layer, s) in self.slots.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| (i, s))) {
            if let Some(row) = out.get_mut(s.room).filter(|_| s.ready) {
                row[0] = layer as f32 + s.shown.clamp(0.0, 1.0) * 0.999;
                row[1] = 1.0 / s.exposure;
            }
        }
        out
    }

    fn release(&mut self) {
        if self.textures.take().is_some() {
            self.view = cubes_view(&self.empty);
            humanity_core::frame_costs::set_vram("vram.room_pictures", 0);
        }
        self.slots.clear();
        self.work = None;
    }

    /// The textures for `rooms` pictures of `side` texels.
    fn fit(&mut self, device: &wgpu::Device, side: u32, rooms: u32) {
        if self.textures.as_ref().is_some_and(|t| (t.side, t.rooms) == (side, rooms)) {
            return;
        }
        self.release();
        let (n, storage) = (mips(side), wgpu::TextureUsages::STORAGE_BINDING);
        let cubes = cube_texture(device, "Room Pictures", side, rooms * 6, n, storage | wgpu::TextureUsages::COPY_DST);
        let drawn = cube_texture(device, "Room Picture Drawn", side, 6, n, storage | wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let halves = (1..n)
            .map(|m| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Room Picture Half"),
                    layout: &self.half.get_bind_group_layout(0),
                    entries: &[
                        wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&faces_view(&drawn, 0, m)) },
                        wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&faces_view(&drawn, 0, m - 1)) },
                    ],
                })
            })
            .collect();
        let faces = (0..6)
            .map(|f| {
                drawn.create_view(&wgpu::TextureViewDescriptor {
                    label: Some("Room Picture Face"),
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer: f,
                    array_layer_count: Some(1),
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        self.view = cubes_view(&cubes);
        self.textures = Some(Textures {
            side,
            rooms,
            drawn_cube: drawn.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() }),
            cubes,
            drawn,
            faces,
            buffers: SideBuffers::new(device, side, side),
            halves,
        });
        self.slots = vec![None; rooms as usize];
        humanity_core::frame_costs::set_vram("vram.room_pictures", bytes(side, rooms));
    }

    /// The six faces are drawn: their mips, and the picture filtered from them into `layer`'s cube.
    fn finish(&self, device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, layer: u32, timer: Option<wgpu::ComputePassTimestampWrites<'_>>) {
        let Some(t) = self.textures.as_ref() else { return };
        let n = mips(t.side);
        // The mirror's mip is the picture as it was drawn.
        encoder.copy_texture_to_texture(
            t.drawn.as_image_copy(),
            wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: 0, z: layer * 6 }, ..t.cubes.as_image_copy() },
            wgpu::Extent3d { width: t.side, height: t.side, depth_or_array_layers: 6 },
        );
        let groups: Vec<wgpu::BindGroup> = (1..n)
            .map(|m| {
                let row = [(t.side >> m) as f32, m as f32 / (n - 1) as f32, t.side as f32, 0.0];
                queue.write_buffer(&self.uniforms, UNIFORM_STRIDE * m as u64, bytemuck::bytes_of(&row));
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Room Picture Filter"),
                    layout: &self.filter.get_bind_group_layout(0),
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &self.uniforms, offset: UNIFORM_STRIDE * m as u64, size: wgpu::BufferSize::new(16) }),
                        },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&t.drawn_cube) },
                        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                        wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&faces_view(&t.cubes, layer * 6, m)) },
                    ],
                })
            })
            .collect();
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Room Picture Filter"), timestamp_writes: timer });
        for (pso, sets) in [(&self.half, &t.halves), (&self.filter, &groups)] {
            pass.set_pipeline(pso);
            for (k, group) in sets.iter().enumerate() {
                pass.set_bind_group(0, group, &[]);
                let tiles = (t.side >> (k + 1)).div_ceil(8);
                pass.dispatch_workgroups(tiles, tiles, 6);
            }
        }
    }
}

impl Renderer {
    /// Draw this frame's share of the room pictures from the scene's opaque list (home frame, as the
    /// mirrors'). `lamps` are the meshes lamps are drawn with.
    pub fn draw_room_pictures(&mut self, opaque: &[RenderObject], eye: Vec3, lamps: &[usize], dt: f32) {
        let level = self.reflect.level_now();
        // A hall on a planet has none yet: they are drawn along the ship's axes (its shiny things mirror its six faces).
        if level.rooms == 0 || self.room_gi.off || self.room_gi.on_stage || self.room_gi.on_a_planet || self.scene_format() != FORMAT {
            self.reflect.rooms.release();
            return;
        }
        let _cost = humanity_core::frame_costs::stage("cpu.room_pictures");
        self.reflect.rooms.fit(&self.device, level.side, level.rooms);
        let rooms: Vec<RoomBox> = self.room_gi.own_rooms().to_vec();
        // reuse: site: the rooms' pictures: with the switch off none outlives its frame, and the room
        // you stand in is drawn whole on every one.
        let reuse = humanity_core::reuse::enabled();
        let order = wanted(&rooms, eye, if reuse { level.rooms as usize } else { 1 });
        let lamps_seen = lamps_now(&self.cur_lights);
        let r = &mut self.reflect.rooms;
        if !reuse {
            r.forget();
        }
        seat(&mut r.slots, &rooms, &order);
        for s in r.slots.iter_mut().flatten().filter(|s| s.ready) {
            s.shown = (s.shown + dt / FADE_S).min(1.0);
        }
        if std::mem::replace(&mut r.seen, lamps_seen) != lamps_seen {
            // The room you stand in from its first face, now; a lamp that flickers changes on every frame,
            // and must not start it over each time.
            if r.hurry == 0 {
                r.work = None;
                r.turn += r.turn % 2;
            }
            r.hurry = 12;
        }
        r.frame += 1;
        let new = r.slots.iter().flatten().any(|s| !s.ready);
        let faces = match (reuse, new || r.hurry > 0 || r.frame % IDLE_FRAMES == 0) {
            (false, _) => 6,
            (true, true) => 1,
            (true, false) => 0,
        };
        r.hurry = r.hurry.saturating_sub(1);
        for _ in 0..faces {
            self.draw_room_face(opaque, &rooms, &order, lamps);
        }
        if !reuse {
            self.reflect.rooms.slots.iter_mut().flatten().for_each(|s| s.shown = 1.0);
        }
    }

    /// One face of the picture being drawn, beginning the next one when there is none; the last filters it.
    fn draw_room_face(&mut self, opaque: &[RenderObject], rooms: &[RoomBox], order: &[usize], lamps: &[usize]) {
        let exposure = self.eyes.window().exposure();
        let r = &mut self.reflect.rooms;
        // The room being drawn may have left, or been rebuilt, since its first face.
        let still = r.work.as_ref().is_some_and(|w| r.slots[w.slot].as_ref().is_some_and(|s| s.room == w.room && stand(&rooms[w.room]) == w.eye));
        if !still {
            r.work = next(&r.slots, order, r.turn).and_then(|slot| {
                let room = r.slots[slot].as_ref()?.room;
                Some(Work { slot, room, eye: stand(&rooms[room]), face: 0, exposure })
            });
            r.turn += 1;
        }
        let (Some(w), Some(t)) = (r.work.as_ref(), r.textures.as_ref()) else { return };
        let (slot, face, view, exposure) = (w.slot, w.face, face_view(w.face, w.eye), w.exposure);
        let (buffers, target) = (t.buffers.clone(), t.faces[face as usize].clone());
        let vp: Mat4 = view.proj * view.view;
        let mut left_out: HashSet<usize> = self.skin_body_meshes();
        left_out.extend(lamps);
        left_out.extend(&self.mirror.eye_only);
        let mut objects = self.cull_to_view(opaque, vp);
        objects.retain(|o| !left_out.contains(&o.mesh));
        let mut camera = camera::Camera::new();
        camera.position = view.eye;
        camera.aspect = 1.0;
        camera.far = FAR_M;
        camera.off_axis = Some(view);
        // Drawn as the window's eye sees it: a wall screen follows the light round it, a mirror's glass holds
        // what it showed at that exposure.
        camera.exposure = exposure;
        camera.sunlit = self.eyes.look().sunlit_at(camera.exposure);
        if !self.side_view_begin(&buffers, &target, wgpu::Color::TRANSPARENT) {
            return;
        }
        self.reflect.rooms.drawing = true;
        self.render_scene_onto(&camera, &objects, &target, super::gpu_costs::SceneView::Room);
        self.reflect.rooms.drawing = false;
        self.side_view_end();
        if face < 5 {
            if let Some(w) = self.reflect.rooms.work.as_mut() {
                w.face += 1;
            }
            return;
        }
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Room Picture Encoder") });
        self.reflect.rooms.finish(&self.device, &self.queue, &mut encoder, slot as u32, self.compute_pass_timer("gpu.room_pictures_filter"));
        self.queue.hand_in(encoder);
        self.reflect.rooms.work = None;
        if let Some(s) = self.reflect.rooms.slots[slot].as_mut() {
            s.ready = true;
            s.exposure = exposure;
        }
    }
}

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/room_capture.wgsl"));

#[cfg(test)]
#[path = "room_capture_tests.rs"]
mod tests;
