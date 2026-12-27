//! MARKS ON SURFACES, the graphics half (2026-12-23, docs/design/surface-marks.md): stains, scorches,
//! prints and scuffs, drawn onto whatever lies under them by the surface shader itself
//! (assets/shaders/pbr/87-marks.wgsl). Which marks there are is engine/marks.rs.
//!
//! HOW. Clustered decals (Persson 2013, "Practical Clustered Shading"; Sousa and Geffroy 2016, Doom's):
//! the marks are found by place in the forward pass, before the light is added up, so a mark changes the
//! colour, roughness and lean the light then sees. The clusters here are a hashed grid of 1 m cells in the
//! world, not of the view, because the marks lie still and small: a pixel reads one cell, and a pixel far
//! from any mark reads one number. The shapes are worked out, not pictures, so there is no video memory to
//! speak of and none repeats.
//!
//! MADE AGAIN EVERY FRAME, table and all. The render frame moves with the player and turns with the ship;
//! 512 marks take about 30 microseconds, so nothing is kept that could go stale.
//!
//! A mark may also be a PICTURE (`Shape::Art`, 2026-12-24): what a hand drew with chalk or a spray can. The pictures lie at the end of
//! the same buffer (surface_art.rs) and are written only when they were drawn again.
//!
//! BUDGET (stated before it was built): at most 0.3 ms of graphics time with prints all round the view,
//! 0.05 ms where there are none, 0.05 ms of processor time; 60 KB.

use super::hand_in::TakesWork;
use glam::{Quat, Vec3};
use serde::Deserialize;

/// The table's cells (`MARK_CELLS` in the shader) and a cell's side, metres.
const CELLS: usize = 4096;
/// How far a mark reaches above and below its plane, metres (the shader's 0.06).
const REACH_M: f32 = 0.06;
/// The most of one kind of number the packing holds: a cell's marks in 8 bits.
const PER_CELL: u32 = 255;

/// What a mark looks like from above; what each is: data/marks/kinds.ron.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Shape {
    Pool,
    Splash,
    Scorch,
    Sole,
    Foot,
    Scuff,
    /// A picture (surface_art.rs): `seed` says which, and it is as big as it was drawn.
    Art,
    /// Light through a piece of colored glass: `seed` is its color (living_strings.rs `dye_bits`), `left` a flower's shape.
    Light,
}

/// One kind of mark, a row of data/marks/kinds.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkKind {
    pub id: String,
    pub shape: Shape,
    pub size_m: (f32, f32),
    #[serde(default)]
    pub vary: f32,
    pub color: [f32; 3],
    pub hides: f32,
    pub darkens: f32,
    pub roughness: f32,
    pub sheen: f32,
    #[serde(default)]
    pub rim: f32,
    #[serde(default)]
    pub deep_m: f32,
    #[serde(default)]
    pub grain: f32,
    #[serde(default)]
    pub lasts_s: f32,
}

impl MarkKind {
    /// The kinds a file holds, or what is wrong with it.
    pub fn parse(text: &str) -> Result<Vec<Self>, String> {
        let kinds: Vec<Self> = ron::from_str(text).map_err(|e| e.to_string())?;
        if kinds.is_empty() || kinds.len() > 256 {
            return Err(format!("{} kinds: there must be 1 to 256", kinds.len()));
        }
        for (i, k) in kinds.iter().enumerate() {
            let shares = [k.vary, k.color[0], k.color[1], k.color[2], k.hides, k.darkens, k.roughness, k.sheen, k.rim, k.grain];
            if shares.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return Err(format!("{}: vary, color, hides, darkens, roughness, sheen, rim and grain go from 0 to 1", k.id));
            }
            let (w, l) = k.size_m;
            if !(0.01..=4.0).contains(&w) || !(0.01..=4.0).contains(&l) {
                return Err(format!("{}: size_m goes from 0.01 to 4", k.id));
            }
            if !(0.0..=0.5).contains(&k.deep_m) || !(k.lasts_s >= 0.0 && k.lasts_s.is_finite()) {
                return Err(format!("{}: deep_m goes from 0 to 0.5 and lasts_s from 0 up", k.id));
            }
            if kinds[..i].iter().any(|o| o.id == k.id) {
                return Err(format!("{} is there twice", k.id));
            }
        }
        Ok(kinds)
    }
}

/// One mark this frame, in the render frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    pub pos: Vec3,
    /// Its own frame to the render frame: +Y off the surface, +Z along it.
    pub turn: Quat,
    pub half: (f32, f32),
    /// Which row of the kinds.
    pub kind: u8,
    pub shape: Shape,
    /// The other foot: the shape mirrored.
    pub left: bool,
    pub seed: u16,
    /// 0 to 1: how much of it is left.
    pub strength: f32,
    /// What a white dot of a picture sends out, in the light's units (light.rs `units`).
    pub sends: f32,
}

/// A row of data/marks/levels.ron: Settings > Graphics > Surface marks.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarksLevel {
    pub id: String,
    pub reach_m: f32,
    pub most: usize,
    /// What the ship's sidewalks have beside their pattern, its border and the lines that show the way.
    pub art: Vec<Layer>,
}

/// A layer of the mosaic in the sidewalks (engine/path_art.rs), in the order in which they lie: strips of gold round the pattern;
/// leaves, flowers and fish cut from glass; small tiles for the ground; stones of glass, agate, gold and pearl; and the fine
/// drawing inside each stone and piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Layer {
    Gold,
    Pieces,
    Tiles,
    Looks,
    Detail,
    /// What moves along the lines that show the way (engine/living_lines.rs).
    Living,
}

impl Layer {
    #[cfg(test)]
    pub const ALL: [Self; 6] = [Self::Gold, Self::Pieces, Self::Tiles, Self::Looks, Self::Detail, Self::Living];

    /// The end of its words' key, `graphics.surface_marks_layer`.
    pub fn id(self) -> &'static str {
        ["gold", "pieces", "tiles", "looks", "detail", "living"][self as usize]
    }
}

/// The layers that every level but Off has: the pattern and its border, and the lines that show the way.
pub const LAYERS_ALWAYS: usize = 3;

/// The level a new player gets, and the one an unknown id falls back to.
pub const DEFAULT_LEVEL: &str = "full";

fn parse_levels(text: &str) -> Result<Vec<MarksLevel>, String> {
    let l: Vec<MarksLevel> = ron::from_str(text).map_err(|e| e.to_string())?;
    if !l.iter().any(|l| l.id == DEFAULT_LEVEL) {
        return Err(format!("there is no level called {DEFAULT_LEVEL}"));
    }
    match l.iter().find(|l| !(0.0..=200.0).contains(&l.reach_m) || l.most > MOST) {
        Some(l) => Err(format!("{}: reach_m goes from 0 to 200 and most from 0 to {MOST}", l.id)),
        None => Ok(l),
    }
}

/// The levels Settings offers, read once a run.
pub fn levels() -> &'static [MarksLevel] {
    static LEVELS: std::sync::OnceLock<Vec<MarksLevel>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), "marks/levels.ron", |b| parse_levels(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in marks/levels.ron reads (a test reads it)")
    })
}

/// The level `id` names, or the default's.
pub fn level(id: &str) -> &'static MarksLevel {
    let all = levels();
    all.iter().find(|l| l.id == id).or_else(|| all.iter().find(|l| l.id == DEFAULT_LEVEL)).expect("parse_levels wants the default")
}

/// The table's cell for a whole-metre place (`mark_cell` in the shader).
fn cell_of(x: i32, y: i32, z: i32) -> usize {
    (((x as u32).wrapping_mul(73_856_093)) ^ ((y as u32).wrapping_mul(19_349_663)) ^ ((z as u32).wrapping_mul(83_492_791))) as usize & (CELLS - 1)
}

/// The box a mark can be seen in, in the render frame.
fn bounds(m: &Mark) -> (Vec3, Vec3) {
    let (x, y, z) = (m.turn * Vec3::X * m.half.0, m.turn * Vec3::Y * REACH_M, m.turn * Vec3::Z * m.half.1);
    let r = x.abs() + y.abs() + z.abs();
    (m.pos - r, m.pos + r)
}

/// The buffer the shader reads (its layout: 87-marks.wgsl): `marks` oldest first, `kinds` as the file has
/// them. No marks is one row of zeros.
pub fn pack(marks: &[Mark], kinds: &[MarkKind]) -> Vec<[u32; 4]> {
    if marks.is_empty() || kinds.is_empty() {
        return vec![[0; 4]];
    }
    // Each mark's cells, no cell twice for one mark (two of its places can hash to the same).
    let mut pairs: Vec<(usize, u32)> = Vec::with_capacity(marks.len() * 8);
    for (i, m) in marks.iter().enumerate() {
        let (lo, hi) = bounds(m);
        let (lo, hi) = (lo.floor().as_ivec3(), hi.floor().as_ivec3());
        let from = pairs.len();
        for x in lo.x..=hi.x {
            for y in lo.y..=hi.y {
                for z in lo.z..=hi.z {
                    let c = cell_of(x, y, z);
                    if !pairs[from..].iter().any(|p| p.0 == c) {
                        pairs.push((c, i as u32));
                    }
                }
            }
        }
    }
    // Sorted by cell, and in a cell the later marks last, so a fresh one lies over an old one.
    pairs.sort_unstable();
    let mut table = vec![0u32; CELLS];
    let mut numbers: Vec<u32> = Vec::with_capacity(pairs.len());
    for run in pairs.chunk_by(|a, b| a.0 == b.0) {
        let n = run.len().min(PER_CELL as usize);
        table[run[0].0] = ((numbers.len() as u32) << 8) | n as u32;
        numbers.extend(run[..n].iter().map(|p| p.1));
    }
    let mut out = Vec::with_capacity(1 + CELLS / 4 + kinds.len() * 3 + marks.len() * 3 + numbers.len() / 4 + 1);
    out.push([marks.len() as u32, kinds.len() as u32, 0, 0]);
    out.extend(table.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]));
    let f = |v: [f32; 4]| v.map(f32::to_bits);
    for k in kinds {
        out.push(f([k.color[0], k.color[1], k.color[2], k.hides]));
        out.push(f([k.darkens, k.roughness, k.sheen, k.rim]));
        out.push(f([k.deep_m, k.grain, 0.0, 0.0]));
    }
    for m in marks {
        out.push(f([m.pos.x, m.pos.y, m.pos.z, m.half.0]));
        out.push(f(m.turn.to_array()));
        let what = u32::from(m.kind) | (m.shape as u32) << 8 | u32::from(m.left) << 16 | (u32::from(m.seed) & 0x7fff) << 17;
        out.push([m.half.1.to_bits(), what, m.strength.to_bits(), m.sends.to_bits()]);
    }
    out.extend(numbers.chunks(4).map(|c| std::array::from_fn(|i| c.get(i).copied().unwrap_or(0))));
    out
}

/// The sidewalks' stones after the marks (engine/path_stones.rs `rows`): where they start stands in the first row.
fn add_paths(rows: &mut Vec<[u32; 4]>, paths: &[[f32; 4]]) {
    (rows[0][2], rows[0][3]) = (u32::from(!paths.is_empty()), rows.len() as u32);
    rows.extend(paths.iter().map(|r| r.map(f32::to_bits)));
}

/// The buffer on the graphics card.
pub struct SurfaceMarks {
    buffer: wgpu::Buffer,
    /// Whether anything was drawn last frame: an empty frame after an empty frame writes nothing.
    any: bool,
    pub count: usize,
    /// Whether the pictures lie in it.
    pub has_art: bool,
}

/// The most marks a level can ask for, and room for them with every number a big pile needs.
const MOST: usize = 1024;
pub(super) const BYTES: u64 = 256 * 1024;
/// The room after them for the pictures marks can be (surface_art.rs).
pub const ART_BYTES: u64 = 8 * 1024 * 1024;
/// After those, the leaves that glow (engine/leaf_lights.rs): so many rows. LOCKSTEP with 88-leaf-light.wgsl `LEAF_LIGHTS_AT`.
pub const LEAF_LIGHT_ROWS: usize = 256;
#[cfg(all(test, feature = "native"))]
pub(crate) const LEAF_LIGHTS_AT: u64 = (BYTES + ART_BYTES) / 16;
/// After those, where snow lies for weeks (engine/lasting_snow.rs `rows`): so many rows. LOCKSTEP with 84-lasting-snow.wgsl `LASTING_SNOW_AT`.
pub const LASTING_SNOW_ROWS: usize = 3 + 144 * 73 / 4;
pub(crate) const LASTING_SNOW_AT: u64 = (BYTES + ART_BYTES) / 16 + LEAF_LIGHT_ROWS as u64;

impl SurfaceMarks {
    pub fn new(device: &wgpu::Device) -> Self {
        // Zeroed at creation: no marks.
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Surface Marks"),
            size: (LASTING_SNOW_AT + LASTING_SNOW_ROWS as u64) * 16,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { buffer, any: false, count: 0, has_art: false }
    }

    pub fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }

    /// This frame's marks, oldest first (a later one lies over an earlier), and its sidewalks' stones. Should they
    /// need more room than there is, the oldest marks are left out.
    pub fn set(&mut self, queue: &impl TakesWork, marks: &[Mark], kinds: &[MarkKind], paths: &[[f32; 4]]) {
        self.count = marks.len();
        if marks.is_empty() && paths.is_empty() && !self.any {
            return;
        }
        let mut n = marks.len();
        let mut rows = pack(marks, kinds);
        while (rows.len() + paths.len()) as u64 * 16 > BYTES {
            n = n * 3 / 4;
            rows = pack(&marks[marks.len() - n..], kinds);
        }
        self.count = n;
        self.any = n > 0 || !paths.is_empty();
        add_paths(&mut rows, paths);
        queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&rows));
    }
}

impl super::Renderer {
    /// Whether streets can lie on what wears the material at `idx`.
    pub fn set_paved(&mut self, idx: usize, paved: bool) {
        if let Some(mat) = self.materials.get_mut(idx) {
            mat.paved = paved;
        }
    }

    /// The pictures marks can be (surface_art.rs `pack`), after everything that is made again every frame.
    pub fn set_surface_art(&mut self, rows: &[[u32; 4]]) {
        self.queue.write_buffer(&self.surface_marks.buffer, BYTES, bytemuck::cast_slice(rows));
        self.surface_marks.has_art = true;
    }

    /// Which leaves glow, and how (engine/leaf_lights.rs `table`).
    pub fn set_leaf_lights(&mut self, rows: &[[f32; 4]]) {
        debug_assert!(rows.len() <= LEAF_LIGHT_ROWS);
        self.queue.write_buffer(&self.surface_marks.buffer, BYTES + ART_BYTES, bytemuck::cast_slice(rows));
    }

    /// Where snow lies for weeks on this day (engine/lasting_snow.rs `rows`).
    pub fn set_lasting_snow(&mut self, rows: &[[u32; 4]]) {
        debug_assert!(rows.len() <= LASTING_SNOW_ROWS);
        self.queue.write_buffer(&self.surface_marks.buffer, LASTING_SNOW_AT * 16, bytemuck::cast_slice(rows));
    }

    /// This frame's marks (engine/marks.rs), oldest first, and its sidewalks' stones (engine/path_stones.rs `rows`).
    pub fn set_surface_marks(&mut self, marks: &[Mark], kinds: &[MarkKind], paths: &[[f32; 4]]) {
        self.surface_marks.set(&self.queue, marks, kinds, paths);
    }
}

#[cfg(test)]
#[path = "surface_marks_tests.rs"]
mod tests;
