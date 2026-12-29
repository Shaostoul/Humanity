//! WHAT STANDS IN A ROOM, AS BLOCKS (2026-12-23, docs/design/room-gi.md "Rung 2"): furniture, machines, plants and people
//! in the bounced light. It is darker under a table, behind a cupboard and in a crowd, and a red sofa throws a
//! little red on the wall beside it.
//!
//! The probes' rays used to see six bare walls. Now a grid of blocks a quarter of a metre wide lies round the eye
//! (96 x 32 x 96 of them: 24 m by 8 m by 24 m), and the rays walk through it (assets/shaders/room_blocks.wgsl).
//!
//! NOTHING IS KEPT FROM FRAME TO FRAME in the grid: it is emptied and filled again every frame, so a door that opens,
//! a chair that is moved and a person walking past are where they are drawn. That is cheap because a thing is not
//! its triangles but its SPOTS: one for each eighth of a metre of its surface, with the area it stands for and the
//! way that faces, worked out once when its mesh is made (`shape_of`). A person's spots each follow the joint they
//! hang on, so they sit and lie as the body does (`renderer::skinning::Skinning::spots_now`).
//!
//! BUDGET (stated before it was built): 0.2 to 0.4 ms on an RTX 4070 with the grid filled, 15 MB of video memory. The
//! levels of Bounced light detail say whether it runs (`DetailLevel::things`). Nothing is saved or sent.

use super::hand_in::TakesWork;
use std::collections::HashMap;

use glam::{Mat4, Vec3};

use humanity_core::vertex::Vertex;
use humanity_core::embedded_data::load_data_or_embedded;

/// Under the data folder.
pub const FILE: &str = "lighting/room_things.ron";
/// A block's width, metres, and how many there are each way. LOCKSTEP with room_blocks.wgsl.
pub const BLOCK_M: f32 = 0.25;
pub const BLOCKS: [u32; 3] = [96, 32, 96];
/// One spot for each cell this wide that a surface passes through, metres.
const CELL_M: f32 = BLOCK_M * 0.5;
/// A thing whose radius is over this is a building, not something in a room; one under the second is nothing to light.
const LARGEST_M: f32 = 8.0;
const SMALLEST_M: f32 = 0.12;
/// A mesh of this many triangles or fewer keeps them, and its spots are worked out at the size it is drawn: most
/// boxes are one unit cube, drawn at many sizes.
const FEW: usize = 64;
/// The most triangles looked at for one mesh; a finer one gives every second, third or tenth.
const LOOKED_AT: usize = 20_000;
/// The same for a person, whose spots are a block apart.
const LOOKED_AT_PERSON: usize = 2_000;
/// The most spots kept, of which the last are the people's; the most things and runs of 64 spots in one frame.
const SPOTS: usize = 1 << 18;
const PEOPLE_SPOTS: usize = 4096;
const THINGS: usize = 8192;
const RUNS: usize = 16384;

const COUNT: u64 = BLOCKS[0] as u64 * BLOCKS[1] as u64 * BLOCKS[2] as u64;
/// Video memory it holds once it has run.
pub const VRAM_BYTES: u64 = COUNT * 20 + (SPOTS * 32 + THINGS * 64 + RUNS * 8) as u64;

/// A point on a thing's surface: the mean of what is in one cell of it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Spot {
    pub at: [f32; 3],
    /// The joint a person's spot hangs on; 0 for everything else.
    pub joint: u32,
    /// The way it faces, as long as its area in square metres.
    pub face: [f32; 3],
    pub spare: f32,
}

/// What a mesh is in the blocks.
#[derive(Debug, Clone, Default)]
pub enum Shape {
    /// Nothing: a building, a planet, a body whose vertices the graphics card moves.
    #[default]
    None,
    /// Few triangles, as they are: their spots depend on the size it is drawn at.
    Faces(Vec<[Vec3; 3]>),
    Spots(Vec<Spot>),
}

/// The spots of some triangles, each with the joint it follows: those that share a cell, a side (of six) and a joint
/// are one spot. A triangle wider than a cell is cut up first.
pub fn spots(faces: impl Iterator<Item = ([Vec3; 3], u32)>, cell: f32) -> Vec<Spot> {
    let mut held: HashMap<([i32; 3], u8, u32), (Vec3, Vec3, f32)> = HashMap::new();
    for ([a, b, c], joint) in faces {
        let (ab, ac) = (b - a, c - a);
        let whole = ab.cross(ac) * 0.5;
        let area = whole.length();
        if !(area > 1.0e-9 && area.is_finite()) {
            continue;
        }
        let axis = whole.abs().max_position();
        let side = axis as u8 * 2 + u8::from(whole[axis] < 0.0);
        let longest = ab.length().max(ac.length()).max((c - b).length());
        let cuts = ((longest / cell).ceil() as i32).clamp(1, 64);
        let step = 1.0 / cuts as f32;
        let part = step * step;
        let mut put = |u: f32, v: f32| {
            let p = a + ab * (u * step) + ac * (v * step);
            let key = (p / cell).floor().as_ivec3().to_array();
            let s = held.entry((key, side, joint)).or_default();
            s.0 += p * (area * part);
            s.1 += whole * part;
            s.2 += area * part;
        };
        for i in 0..cuts {
            for j in 0..cuts - i {
                put(i as f32 + 1.0 / 3.0, j as f32 + 1.0 / 3.0);
                if j + 1 < cuts - i {
                    put(i as f32 + 2.0 / 3.0, j as f32 + 2.0 / 3.0);
                }
            }
        }
    }
    let mut all: Vec<_> = held.into_iter().collect();
    all.sort_unstable_by_key(|(k, _)| *k);
    all.into_iter().map(|((_, _, joint), (at, face, area))| Spot { at: (at / area).to_array(), joint, face: face.to_array(), spare: 0.0 }).collect()
}

/// What a mesh is in the blocks, worked out where its vertices are still at hand (`Mesh::from_vertices`).
pub fn shape_of(vertices: &[Vertex], indices: &[u32], bounds: [f32; 4]) -> Shape {
    let n = indices.len() / 3;
    if n == 0 || !(bounds[3] > 0.0 && bounds[3] < LARGEST_M) {
        return Shape::None;
    }
    let at = |i: usize| indices.get(i).and_then(|&v| vertices.get(v as usize)).map_or(Vec3::ZERO, |v| Vec3::from(v.position));
    let face = |t: usize| [at(t * 3), at(t * 3 + 1), at(t * 3 + 2)];
    if n <= FEW {
        return Shape::Faces((0..n).map(face).collect());
    }
    Shape::Spots(some_of(n, LOOKED_AT, CELL_M, |t| (face(t), 0)))
}

/// The spots of `n` triangles, looking at no more than `most` of them and letting each stand for its share.
fn some_of(n: usize, most: usize, cell: f32, face: impl Fn(usize) -> ([Vec3; 3], u32)) -> Vec<Spot> {
    let every = n.div_ceil(most).max(1);
    let mut out = spots((0..n).step_by(every).map(face), cell);
    for s in &mut out {
        s.face = s.face.map(|f| f * every as f32);
    }
    out
}

/// A person's spots, each on the joint that moves it most.
pub fn person_shape(model: &humanity_core::skin_data::SkinnedModelData) -> Vec<Spot> {
    let mut faces: Vec<([Vec3; 3], u32)> = Vec::new();
    for prim in &model.primitives {
        let every = prim.indices.len().div_ceil(3 * LOOKED_AT_PERSON / model.primitives.len().max(1)).max(1);
        for t in prim.indices.chunks_exact(3).step_by(every) {
            let [Some(a), Some(b), Some(c)] = [0, 1, 2].map(|k| prim.vertices.get(t[k] as usize)) else { continue };
            let most = (0..4).max_by_key(|&k| (a.weights[k], 4 - k)).unwrap_or(0);
            // A triangle stands for the ones passed over by being that much larger about its middle.
            let p = [a, b, c].map(|v| Vec3::from(v.position));
            let mid = (p[0] + p[1] + p[2]) / 3.0;
            let grown = (every as f32).sqrt();
            faces.push((p.map(|q| mid + (q - mid) * grown), a.joints[most] as u32));
        }
    }
    spots(faces.into_iter(), BLOCK_M)
}

/// data/lighting/room_things.ron.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub wall_m: f32,
    pub lamp_m: f32,
    pub person: (f32, f32, f32),
    pub pictured: (f32, f32, f32),
}

impl Tuning {
    fn parse(text: &str) -> Result<Self, String> {
        let t: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let colours = [t.person.0, t.person.1, t.person.2, t.pictured.0, t.pictured.1, t.pictured.2];
        if !(0.01..=1.0).contains(&t.wall_m) || !(0.0..=2.0).contains(&t.lamp_m) || colours.iter().any(|c| !(0.0..=0.95).contains(c)) {
            return Err("wall_m goes from 0.01 to 1, lamp_m from 0 to 2 and every colour from 0 to 0.95".into());
        }
        Ok(t)
    }

    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |bytes| Self::parse(std::str::from_utf8(bytes).map_err(|e| e.to_string())?))
            .expect("the built-in data/lighting/room_things.ron reads (a test reads it)")
    }
}

/// One thing as the shader reads it: what puts its spots in place, its colour, and what their areas are times.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct ThingGpu {
    rows: [[f32; 4]; 3],
    colour: [f32; 4],
}

/// The graphics card's side.
struct Gpu {
    spots: wgpu::Buffer,
    things: wgpu::Buffer,
    runs: wgpu::Buffer,
    heap: wgpu::Buffer,
    blocks: wgpu::Buffer,
}

pub struct RoomBlocks {
    /// The level of Bounced light detail wants them (engine/room_gi.rs, every frame).
    pub on: bool,
    /// Showcase pin `room_things` "0": the rooms are empty again (the red twin).
    pub off: bool,
    pub tuning: Tuning,
    /// This frame's grid: its corner in render space, its things and their runs of up to 64 spots.
    corner: Vec3,
    things: Vec<ThingGpu>,
    runs: Vec<[u32; 2]>,
    people: Vec<Spot>,
    /// Where each mesh's spots are in the buffer, by the mesh, its serial and the size it is drawn at (Faces only).
    /// reuse: site: with the switch off `begin` forgets them all, and every mesh is copied in again each frame.
    held: HashMap<(usize, u64, [i16; 3]), (u32, u32)>,
    used: usize,
    /// Spots not yet on the graphics card, and where they go.
    new: Vec<Spot>,
    new_at: usize,
    full: bool,
    gpu: Option<Gpu>,
    layout: wgpu::BindGroupLayout,
    fill: wgpu::ComputePipeline,
    pack: wgpu::ComputePipeline,
    group: Option<wgpu::BindGroup>,
}

impl RoomBlocks {
    pub fn new(device: &wgpu::Device, shader: &wgpu::ShaderModule) -> Self {
        let part = |binding: u32, ty: wgpu::BufferBindingType| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let (read, write) = (wgpu::BufferBindingType::Storage { read_only: true }, wgpu::BufferBindingType::Storage { read_only: false });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Room Blocks BGL"),
            entries: &[part(0, wgpu::BufferBindingType::Uniform), part(13, read), part(14, read), part(15, read), part(16, write), part(17, write)],
        });
        let make = |entry: &str| {
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Room Blocks PL"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&pl),
                module: shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let (fill, pack) = (make("cs_fill"), make("cs_pack"));
        Self {
            on: false,
            off: false,
            tuning: Tuning::read(),
            corner: Vec3::ZERO,
            things: Vec::new(),
            runs: Vec::new(),
            people: Vec::new(),
            held: HashMap::new(),
            used: 0,
            new: Vec::new(),
            new_at: 0,
            full: false,
            gpu: None,
            layout,
            fill,
            pack,
            group: None,
        }
    }

    /// data/lighting/room_things.ron changed (engine/hot_reload_gates.rs).
    pub fn reread(&mut self) {
        self.tuning = Tuning::read();
    }

    /// Whether the rays meet anything but the walls this frame.
    pub fn live(&self) -> bool {
        self.on && !self.off
    }

    /// A new frame's grid round `eye`, whose blocks stay put in the home (`off` is where the home is drawn), so a
    /// walking eye does not make them flicker.
    pub fn begin(&mut self, eye: Vec3, off: Vec3, reuse: bool) {
        self.things.clear();
        self.runs.clear();
        self.people.clear();
        self.new.clear();
        if self.full || !reuse {
            self.held.clear();
            self.used = 0;
            self.full = false;
        }
        self.new_at = self.used;
        let half = Vec3::new(BLOCKS[0] as f32, BLOCKS[1] as f32, BLOCKS[2] as f32) * 0.5;
        self.corner = ((eye - off) / BLOCK_M - half).floor() * BLOCK_M + off;
    }

    /// Whether a ball about `centre` reaches into the grid.
    pub fn holds(&self, centre: Vec3, radius: f32) -> bool {
        let far = self.corner + Vec3::new(BLOCKS[0] as f32, BLOCKS[1] as f32, BLOCKS[2] as f32) * BLOCK_M;
        radius > SMALLEST_M && radius < LARGEST_M && centre.clamp(self.corner, far).distance(centre) < radius
    }

    /// One thing: mesh `id` (its serial says which mesh has that number now), where and how large it is drawn, and
    /// what it sends back of the light.
    pub fn put(&mut self, id: usize, serial: u64, shape: &Shape, at: (Vec3, glam::Quat, Vec3), colour: [f32; 3]) {
        if self.things.len() + 1 >= THINGS {
            return;
        }
        let (pos, turn, scale) = at;
        let (key, model, areas) = match shape {
            Shape::None => return,
            Shape::Faces(_) => ((scale * 64.0).round().to_array().map(|s| s as i16), Mat4::from_rotation_translation(turn, pos), 1.0),
            // The rows make a spot's face larger once; its area grows by the size twice.
            Shape::Spots(_) => ([64; 3], Mat4::from_scale_rotation_translation(scale, turn, pos), scale.abs().element_sum() / 3.0),
        };
        let (first, count) = match self.held.get(&(id, serial, key)) {
            Some(&run) => run,
            None => {
                let own;
                let list = match shape {
                    Shape::Faces(faces) => {
                        own = spots(faces.iter().map(|f| (f.map(|p| p * scale), 0)), CELL_M);
                        &own
                    }
                    Shape::Spots(list) => list,
                    Shape::None => return,
                };
                if self.used + list.len() > SPOTS - PEOPLE_SPOTS {
                    // Everything is copied in afresh next frame: what is no longer drawn makes room.
                    self.full = true;
                    return;
                }
                let run = (self.used as u32, list.len() as u32);
                self.new.extend_from_slice(list);
                self.used += list.len();
                self.held.insert((id, serial, key), run);
                run
            }
        };
        self.add(first, count, model, areas, colour);
    }

    /// People's spots, already where they are in the room.
    pub fn put_people(&mut self, spots: impl Iterator<Item = Spot>) {
        self.people.extend(spots.take(PEOPLE_SPOTS));
        let (n, c) = (self.people.len() as u32, self.tuning.person);
        if n > 0 {
            self.add((SPOTS - PEOPLE_SPOTS) as u32, n, Mat4::IDENTITY, 1.0, [c.0, c.1, c.2]);
        }
    }

    fn add(&mut self, first: u32, count: u32, model: Mat4, areas: f32, colour: [f32; 3]) {
        if self.runs.len() + count.div_ceil(64) as usize > RUNS {
            return;
        }
        let who = self.things.len() as u32;
        let rows = [model.row(0).to_array(), model.row(1).to_array(), model.row(2).to_array()];
        self.things.push(ThingGpu { rows, colour: [colour[0], colour[1], colour[2], areas] });
        let mut done = 0;
        while done < count {
            let n = (count - done).min(64);
            self.runs.push([first + done, who | (n << 16)]);
            done += n;
        }
    }

    /// What the update's uniform says of them: the grid's corner and whether there is one, then the tuning and the
    /// frame's number.
    pub fn params(&self, frame: u32) -> [[f32; 4]; 2] {
        let on = if self.live() { 1.0 } else { 0.0 };
        [self.corner.extend(on).to_array(), [self.tuning.wall_m, self.tuning.lamp_m, (frame % (1 << 20)) as f32, 0.0]]
    }

    /// The blocks the rays read: a few empty bytes until they have run once.
    pub fn blocks<'a>(&'a self, none: &'a wgpu::Buffer) -> &'a wgpu::Buffer {
        self.gpu.as_ref().map_or(none, |g| &g.blocks)
    }

    pub fn vram_bytes(&self) -> u64 {
        if self.gpu.is_some() { VRAM_BYTES } else { 0 }
    }

    /// This frame's things to the graphics card. True when the buffers were made just now: whoever reads the blocks
    /// binds them again.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &impl TakesWork, params: &wgpu::Buffer) -> bool {
        if !self.live() {
            return false;
        }
        let made = self.gpu.is_none();
        let gpu = self.gpu.get_or_insert_with(|| {
            let make = |label: &str, size: u64| {
                let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
                device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
            };
            Gpu {
                spots: make("Room Things Spots", SPOTS as u64 * 32),
                things: make("Room Things", THINGS as u64 * 64),
                runs: make("Room Things Runs", RUNS as u64 * 8),
                heap: make("Room Blocks Heap", COUNT * 16),
                blocks: make("Room Blocks", COUNT * 4),
            }
        });
        if made {
            self.group = None;
        }
        self.group.get_or_insert_with(|| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Room Blocks BG"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: params.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 13, resource: gpu.spots.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 14, resource: gpu.things.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 15, resource: gpu.runs.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 16, resource: gpu.heap.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 17, resource: gpu.blocks.as_entire_binding() },
                ],
            })
        });
        for (buffer, at, bytes) in [
            (&gpu.spots, self.new_at as u64 * 32, bytemuck::cast_slice::<_, u8>(&self.new)),
            (&gpu.spots, (SPOTS - PEOPLE_SPOTS) as u64 * 32, bytemuck::cast_slice(&self.people)),
            (&gpu.things, 0, bytemuck::cast_slice(&self.things)),
            (&gpu.runs, 0, bytemuck::cast_slice(&self.runs)),
        ] {
            if !bytes.is_empty() {
                queue.write_buffer(buffer, at, bytes);
            }
        }
        made
    }

    /// Before the update's pass: last frame's grid is emptied.
    pub fn clear(&self, enc: &mut wgpu::CommandEncoder) {
        if let (true, Some(gpu)) = (self.live(), self.gpu.as_ref()) {
            enc.clear_buffer(&gpu.heap, 0, None);
        }
    }

    /// In the update's pass, before its rays: this frame's grid.
    pub fn fill(&self, pass: &mut wgpu::ComputePass<'_>) {
        let (true, Some(group)) = (self.live(), self.group.as_ref()) else { return };
        pass.set_bind_group(0, group, &[]);
        if !self.runs.is_empty() {
            pass.set_pipeline(&self.fill);
            pass.dispatch_workgroups(self.runs.len() as u32, 1, 1);
        }
        pass.set_pipeline(&self.pack);
        pass.dispatch_workgroups((COUNT / 64) as u32, 1, 1);
    }
}

#[cfg(feature = "native")]
impl super::Renderer {
    /// This frame's things for the blocks, from the list of what is drawn, in render space (engine/room_gi.rs, before
    /// the probes' update). What gives off light is left out: a lamp's glass would shade the lamp. In a `hall` on a planet
    /// they are put in the hall's own axes, as its rooms are.
    pub(crate) fn gather_room_things(&mut self, objects: &[super::RenderObject], hall: Option<super::room_stands::Stands>, eye: Vec3, off: Vec3) {
        let stands = hall.unwrap_or(super::room_stands::Stands::ABOARD);
        let (eye, off) = (stands.place(eye), if hall.is_some() { Vec3::ZERO } else { off });
        let Self { room_gi, meshes, materials, mesh_serials, skinning, .. } = self;
        let blocks = &mut room_gi.blocks;
        if !blocks.live() || room_gi.off {
            return;
        }
        let _cost = humanity_core::frame_costs::stage("cpu.room_probes");
        blocks.begin(eye, off, humanity_core::reuse::enabled());
        let pictured = blocks.tuning.pictured;
        for o in objects {
            let Some(mesh) = meshes.get(o.mesh) else { continue };
            if matches!(mesh.shape, Shape::None) {
                continue;
            }
            let [x, y, z, r] = mesh.bounds;
            let centre = stands.place(o.position + o.rotation * (o.scale * Vec3::new(x, y, z)));
            if !blocks.holds(centre, r * o.scale.abs().max_element()) {
                continue;
            }
            let Some(mat) = materials.get(o.material).filter(|m| super::local_shadows::casts(m)) else { continue };
            if !super::pipeline::shader_class(mat.material_type).draws_opaque() {
                continue;
            }
            let picture = mat.albedo_bind_group.as_ref().map_or([1.0; 3], |drawn| drawn.mean.unwrap_or([pictured.0, pictured.1, pictured.2]));
            let colour = [0, 1, 2].map(|k| (mat.base_color[k] * picture[k]).clamp(0.0, 0.95));
            blocks.put(o.mesh, mesh_serials.get(o.mesh), &mesh.shape, (stands.place(o.position), stands.turn.inverse() * o.rotation, o.scale), colour);
        }
        if let Some(sk) = skinning.as_ref() {
            let near = blocks.corner + Vec3::new(BLOCKS[0] as f32, BLOCKS[1] as f32, BLOCKS[2] as f32) * (BLOCK_M * 0.5);
            let people = sk.spots_now(|at| stands.place(at).distance(near) < BLOCKS[0] as f32 * BLOCK_M);
            blocks.put_people(people.into_iter().map(|s| Spot { at: stands.place(s.at.into()).into(), face: stands.way(s.face.into()).into(), ..s }));
        }
    }
}

/// The mean of a picture's colours as light (8 bits a colour, with alpha), its clear parts left out: about a thousand
/// of its pixels are looked at. None when it is all clear.
pub fn picture_mean(rgba: &[u8]) -> Option<[f32; 3]> {
    let n = rgba.len() / 4;
    let every = n.div_ceil(1024).max(1) | 1;
    let mut sum = [0.0f32; 4];
    for px in rgba.chunks_exact(4).step_by(every) {
        let there = px[3] as f32 / 255.0;
        for k in 0..3 {
            let c = px[k] as f32 / 255.0;
            sum[k] += there * if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        }
        sum[3] += there;
    }
    (sum[3] > 0.0).then(|| [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]])
}

#[cfg(test)]
#[path = "room_blocks_tests.rs"]
pub(super) mod tests;
