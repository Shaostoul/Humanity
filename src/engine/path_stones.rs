//! STONES LAID IN THE SIDEWALKS, the graphics half (2026-12-24, docs/design/surface-marks.md, "Glowing stones"), and
//! what is painted on the roads beside them ("Road lines"): what data/marks/paths.ron says, checked and packed for the
//! shader (assets/shaders/pbr/87-path-stones.wgsl), which works every stone out where it lies.
//!
//! EVERY STREET OF EVERY RING, and no list of them (the operator, 2026-12-24: "let's just do the whole ship, not
//! just the town. That way when we fly around everything looks stunning"). The streets stand on a regular lattice, a
//! town's own wider than the rest, as their lamps do (humanity_ship::street_lamps), so the shader is given the lattice as
//! it lies from the eye, once a frame, and works out from it which sidewalk a spot is on: the one underfoot and the one
//! overhead at the same cost. Nothing is sent: the stones come from the file, a town's pattern from its number and the glow from the ship's
//! hour, so everybody aboard sees the same.
//!
//! BUDGET (stated before it was built): under 0.1 ms of graphics time, with a whole ring in view too; no video
//! memory of its own beside some seventy rows at the end of the marks' buffer, made again every frame.

use glam::Vec3;
use humanity_ship::home_variety::seed_of;
use humanity_ship::ship_gen::RingGrid;
use humanity_terrain::planet_chunks::{grass_far_m, grass_layer_on};
use serde::Deserialize;
use std::collections::BTreeMap;

use crate::engine::path_art::{self, Among};
use crate::engine::path_colors::{self, Dye, Glow, Palette};
use crate::renderer::surface_marks::Layer;
use crate::renderer::lattice_noise::{lattice_hash, value_noise};
use crate::renderer::light;
use crate::engine::way_lines::{Name, Net, Places, Ways};

/// How thick the stones lie where (`path_pattern` in the shader, by number).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Pattern {
    Drifts,
    Swirls,
    Waves,
    Sunflowers,
    Mandalas,
}

/// The stones themselves, the file's `stones`: whatever street they lie in, whose palette (engine/path_colors.rs) colors them.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stones {
    pub cell_m: f32,
    pub stone_m: (f32, f32),
    pub nits: f32,
    pub bed: [f32; 3],
    pub bed_hides: f32,
    /// How much of the pattern's color the bed between its stones takes.
    pub bed_takes: f32,
    pub proud: f32,
    /// Of an average square that holds a stone (`add_up`), worked out once when the file is read.
    #[serde(skip)]
    pub sums: [f32; 4],
}

/// How brightly the streets glow, the file's `shines`: all of it round a town's centre, and `quiet` of it far from one; `reach_m`
/// off a good third of the difference is left, on a town's own street twice as far; and far from the centres any other street is up to
/// `differs` dimmer, from one stretch between two crossings to the next.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shines {
    pub quiet: f32,
    pub reach_m: f32,
    pub differs: f32,
}

/// Without a file every street is as bright as the next.
impl Default for Shines {
    fn default() -> Self {
        Self { quiet: 1.0, reach_m: 350.0, differs: 0.0 }
    }
}

impl Shines {
    fn check(&self) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.quiet) || !(0.0..=1.0).contains(&self.differs) || !(20.0..=5000.0).contains(&self.reach_m) {
            return Err("quiet and differs go from 0 to 1, and reach_m from 20 to 5000".into());
        }
        Ok(())
    }

    /// Of a ring's street `street` by path `path` in row `row`, so far along the ring and round it from the lowest point of its floor,
    /// 0 to 1: `path_lively` of the shader.
    pub fn lively(&self, g: &RingGrid, street: Street, (row, path): (i64, i64), (along, round): (f64, f64)) -> f32 {
        let group = g.ways_round().group();
        // A town's own shines twice as far along it, and is as bright all the way as its number does not matter.
        let own = street.runs_along() && g.ways_round().is_town(path);
        let off = [(along - centre_m(g)) * if own { 0.5 } else { 1.0 }, round - (round / group).round() * group].map(|v| (v / f64::from(self.reach_m)) as f32);
        let blocks = g.blocks as i64;
        // Its number, how far along it in stretches (whole in the middle of one), and the kind of street.
        let (number, at, kind) = if street.runs_along() {
            (path.rem_euclid(blocks), (along - g.round_path_x(0) - g.round_path_m / 2.0) / g.pair_pitch_m, 29)
        } else {
            (row, g.ways_round().evened(round) / g.block_pitch_m, 53)
        };
        let at = at - 0.5;
        let dim = |n: i64| lattice_hash((number * 1024 + if kind == 53 { n.rem_euclid(blocks) } else { n }) as i32, kind);
        let (first, past) = (at.floor() as i64, (at - at.floor()) as f32);
        let dim = dim(first) + (dim(first + 1) - dim(first)) * past * past * (3.0 - 2.0 * past);
        let quiet = self.quiet * (1.0 - if own { 0.0 } else { self.differs * dim });
        quiet + (1.0 - quiet) * (-off[0] * off[0] - off[1] * off[1]).exp()
    }
}

/// How far along a ring from its fore end the towns' centres are: the middle of the pair of rows that they stand in.
fn centre_m(g: &RingGrid) -> f64 {
    g.round_path_x(g.mid_pair()) + (g.pair_pitch_m + g.round_path_m) / 2.0
}

/// The kinds of street a ring has (data/ship/streets.ron says what they are laid in): along it, a town's own Main Street or
/// any other avenue; round it, between two rows of homes; and where those two cross one round it, squares as wide as they
/// are and as long as that is wide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Street {
    Main,
    Avenue,
    Round,
    MainCrossing,
    Crossing,
}

/// A row of plain stones that frames a bed, as masons finish a mosaic: how wide, metres, and their color, which does not glow.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Border {
    pub wide_m: f32,
    pub by_day: [f32; 3],
}

/// One sidewalk of every street of its kind, a row of the file's `sidewalks`: how far across the street its middle
/// is, as a lamp's row is (data/ship/street_lamps.ron), and its own pattern, or its town's.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sidewalk {
    pub street: Street,
    pub middle_m: f32,
    pub wide_m: f32,
    #[serde(default)]
    pub pattern: Option<Pattern>,
}

/// The first ring's first town, where the game begins: its palette lies on the whole of its Main Street and on every stretch of
/// street, from one crossing to the next, whose middle is so near the middle of the town.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FirstTown {
    pub palette: String,
    pub reach_m: f32,
}

/// Something painted on every street of its kind, a row of the file's `roads`: from and to across the street and along
/// it, metres from its start (below 0: back from its end), whole or cut into bars side by side and dashes one after the
/// other (how far apart, how wide or long).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paint {
    pub street: Street,
    pub across: (f32, f32),
    #[serde(default)]
    pub along: (f32, f32),
    #[serde(default)]
    pub bars: (f32, f32),
    #[serde(default)]
    pub dashes: (f32, f32),
    pub color: [f32; 3],
    pub hides: f32,
    #[serde(default)]
    pub worn: f32,
    #[serde(default = "matte")]
    pub rough: f32,
    /// What a reflector sends back to a lamp beside the eye: nits for each lux that falls on it.
    #[serde(default)]
    pub gives_back: f32,
}

fn matte() -> f32 {
    0.8
}

/// A strip of grass along every street of its kind: from and to across it, metres from its start.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strip {
    pub street: Street,
    pub across: (f32, f32),
}

/// The grass beside the streets, the file's `grass` (engine/street_grass.rs stands the tufts there).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grass {
    pub strips: Vec<Strip>,
    pub per_m2: f32,
    pub height_m: (f32, f32),
    /// They stand in patches, one kind in each.
    pub plants: Vec<Plant>,
    /// Its row of `glows` in data/plants_visual.ron.
    pub glow: String,
}

/// One kind of plant in the strips: its leaf by day, how tall it is beside the others, and the name of the color its edges and rib
/// glow in.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plant {
    pub leaf: [f32; 3],
    pub tall: f32,
    pub glow: String,
    /// That color, looked up when the file is read.
    #[serde(skip)]
    pub sends: [f32; 3],
}

/// How the grass is this frame: how strongly the brightest blades' own color shines with nobody near (scene units), and how thick (1
/// is all of it) and how far off tufts are drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrassNow {
    pub sends: f32,
    pub cover: f32,
    pub far_m: f32,
}

/// A strip along every street of its kind where people draw: from and to across it, metres from its start.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtStrip {
    pub street: Street,
    pub across: (f32, f32),
}

/// What people draw with there, chalk or paint.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtWith {
    /// Its row of data/marks/kinds.ron.
    pub kind: String,
    /// What share of each strip's places has a drawing of it.
    pub share: Vec<f32>,
    pub days: f32,
    pub wears_to: f32,
    pub glows: f32,
    pub nits: f32,
}

/// The drawings on the streets, the file's `art` (engine/street_art.rs lays them).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Art {
    pub strips: Vec<ArtStrip>,
    pub every_m: f32,
    pub clear_m: f32,
    /// Where one lies nothing of the later ones does.
    pub with: Vec<ArtWith>,
}

impl Art {
    fn check(&self) -> Result<(), String> {
        if self.strips.iter().any(|s| !(0.0 <= s.across.0 && s.across.0 < s.across.1 && s.across.1 <= 20.0)) {
            return Err("a strip's across goes from 0 to 20, the smaller first".into());
        }
        if !(4.0..=500.0).contains(&self.every_m) || !(0.0..=50.0).contains(&self.clear_m) {
            return Err("every_m goes from 4 to 500 and clear_m from 0 to 50".into());
        }
        for w in &self.with {
            let wrong = |what: &str| Err(format!("{}: {what}", w.kind));
            if w.share.len() != self.strips.len() {
                return wrong("share has one number for each strip");
            }
            if [w.wears_to, w.glows].iter().chain(&w.share).any(|v| !(0.0..=1.0).contains(v)) {
                return wrong("share, wears_to, glows and held go from 0 to 1");
            }
            if !(0.1..=1000.0).contains(&w.days) || !(0.0..=200.0).contains(&w.nits) {
                return wrong("days goes from 0.1 to 1000, and nits from 0 to 200");
            }
        }
        Ok(())
    }
}

impl ArtWith {
    /// What a white line of the drawings that glow sends out, in the light's units.
    pub fn sends(&self) -> f32 {
        light::units(self.nits, [1.0; 3])
    }
}

/// What a town may be dealt, a row of the file's `deals`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deal {
    pub pattern: Pattern,
    pub thick: (f32, f32),
}

/// data/marks/paths.ron.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paths {
    pub stones: Stones,
    /// The colors by their names, what the stones glow, and the streets' palettes of them. All but the first town's
    /// are dealt to the streets one after the other.
    pub colors: BTreeMap<String, Dye>,
    #[serde(default)]
    pub glow: Glow,
    pub palettes: Vec<Palette>,
    #[serde(default)]
    pub first_town: Option<FirstTown>,
    pub sidewalks: Vec<Sidewalk>,
    /// The row of plain stones set round every bed. Without it the pattern goes to the edge.
    #[serde(default)]
    pub border: Option<Border>,
    /// What else lies among the stones, and what they are made of (engine/path_art.rs).
    #[serde(default)]
    pub among: Option<Among>,
    pub shines: Shines,
    #[serde(default)]
    pub roads: Vec<Paint>,
    #[serde(default)]
    pub grass: Option<Grass>,
    #[serde(default)]
    pub ways: Option<Ways>,
    #[serde(default)]
    pub art: Option<Art>,
    pub towns: u32,
    pub deals: Vec<Deal>,
}

/// One ring as it lies from the eye: its fore end, metres along (what lies ahead of the eye is more), and how far
/// round its floor from the lowest point the eye is.
#[derive(Debug, Clone, Copy)]
pub struct RingHere<'a> {
    pub from_m: f64,
    pub round_m: f64,
    pub grid: &'a RingGrid,
    /// Where its places have their doors.
    pub doors: &'a Places,
}

/// Where the eye is among the rings of the ship: itself, the way along the ship and straight down from the axis, in the
/// render frame; how far it is from the axis; and how light its day is.
#[derive(Debug, Clone)]
pub struct Here<'a> {
    pub eye: Vec3,
    pub along: Vec3,
    pub down: Vec3,
    pub out_m: f64,
    pub rings: Vec<RingHere<'a>>,
    /// How much daylight falls on the streets.
    pub lux: f32,
    /// Which layers of the mosaic the person's graphics settings draw.
    pub layers: &'a [Layer],
    /// Where along the avenues the planted strips are paved instead (`openings_m` in data/ship/streets.ron): metres from the fore
    /// edge of the last street that crossed.
    pub open: &'a [(f32, f32)],
    /// Seconds since the program started, on the computer's own clock, for the light that runs along the lines; None for whoever asked for less motion.
    pub now_s: Option<f64>,
}

/// All kinds, by the shader's number.
const STREETS: [Street; 5] = [Street::Main, Street::Avenue, Street::Round, Street::MainCrossing, Street::Crossing];
/// The rows a ring takes, and each kind of street on it.
const RING_ROWS: usize = 5;
const STREET_ROWS: usize = 2;
/// The most sidewalks and paints there can be: every pixel of a street asks each of its kind.
const MOST_SIDEWALKS: usize = 8;
const MOST_PAINTS: usize = 32;
/// The rows a paint takes, and the places where the planted strips are paved, two to a row.
const PAINT_ROWS: usize = 4;
const OPEN_ROWS: usize = humanity_ship::streets::MOST_OPENINGS.div_ceil(2);
/// Where in the head the stones stand and, after them, how far the dusk is and the plants of the strips; and how many rows those take.
const STONE_ROWS: usize = 4;
const MOST_PLANTS: usize = 5;
const STONES_AT: usize = 4 + path_art::ROWS;
const PLANTS_AT: usize = STONES_AT + STONE_ROWS;
const HEAD_ROWS: usize = PLANTS_AT + 1 + MOST_PLANTS;
/// What the edges and ribs of a tuft a metre tall send, as square metres of one side of its blades that shone all over, each spot as
/// bright as `grass_glow` of the shader makes it: a test adds it up from the tuft that is drawn.
const GLOW_AREA: f32 = 0.0436;
/// The shader's PATH_HALO, PATH_HALO_WIDE, PATH_BED (which only tests ask), PATH_DIM, PATH_GAPS and PATH_LOOSE: a test compares
/// the light the shader makes with what these add up to.
const HALO: f32 = 0.3;
const HALO_WIDE: f32 = 0.15;
#[cfg(test)]
const BED: f32 = 0.18;
const DIM: f32 = 0.14;
const GAPS: f32 = 0.032;
const LOOSE: f32 = 0.38;

impl Stones {
    fn check(&self) -> Result<(), String> {
        if self.bed.iter().chain([&self.bed_hides, &self.bed_takes, &self.proud]).any(|v| !(0.0..=1.0).contains(v)) {
            return Err("bed, bed_hides, bed_takes and proud go from 0 to 1".into());
        }
        let (least, most) = self.stone_m;
        if !(0.01..=0.5).contains(&self.cell_m) || !(least > 0.0 && least <= most && most <= self.cell_m * 1.2 + 1.0e-6) {
            return Err("cell_m goes from 0.01 to 0.5, and stone_m from something up to 1.2 times cell_m".into());
        }
        if !(0.0..=200.0).contains(&self.nits) {
            return Err("nits goes from 0 to 200".into());
        }
        Ok(())
    }

    /// Of an average square that holds a stone: the share it covers with none beside it, and among others; how bright it is
    /// with its halo, for each bit that it covers; and how unlike each other squares are (the mean square of their light over the
    /// square of the mean). A patch that repeats, added up spot by spot as `path_light` of the shader draws it from close by.
    fn add_up(&self) -> [f32; 4] {
        const N: usize = 16;
        const FINE: usize = 6;
        struct Stone {
            at: [f32; 2],
            r: f32,
            squash: f32,
            turn: (f32, f32),
            corner: [f32; 2],
            bright: f32,
        }
        let two = |c: (i32, i32), by: (i32, i32)| {
            let h = lattice_hash(c.0 + by.0, c.1 + by.1) * 4096.0;
            [h.floor() / 4096.0, h.fract()]
        };
        let all: Vec<Stone> = (0..N * N).map(|i| {
            let c = ((i % N) as i32, (i / N) as i32);
            let (look, nudge, shape, corner, glows) = (two(c, (101, -37)), two(c, (3, 71)), two(c, (-59, 211)), two(c, (17, -9)), two(c, (13, 401)));
            let r = 0.5 / self.cell_m * (self.stone_m.0 + (self.stone_m.1 - self.stone_m.0) * look[0].powf(0.65));
            Stone {
                at: nudge.map(|v| 0.5 + (v - 0.5) * 2.0 * LOOSE.min(0.85 - r)),
                r,
                squash: 0.7 + 0.3 * shape[0],
                turn: (shape[1] * std::f32::consts::TAU).sin_cos(),
                corner: corner.map(|v| v - 0.5),
                bright: DIM + (1.0 - DIM) * glows[0] * glows[0],
            }
        }).collect();
        let (mut covers, mut sends, mut by_stone) = ([0.0f32; 2], [0.0f32; 2], vec![0.0f32; N * N]);
        for i in 0..(N * FINE).pow(2) {
            let on = [i % (N * FINE), i / (N * FINE)].map(|v| (v as f32 + 0.5) / FINE as f32);
            let first = on.map(|v| (v - 0.5).floor() as i32);
            let four: [(usize, [f32; 2]); 4] = std::array::from_fn(|k| {
                let c = [first[0] + (k & 1) as i32, first[1] + (k / 2) as i32];
                let wrapped = c.map(|v| v.rem_euclid(N as i32) as usize);
                let s = wrapped[1] * N + wrapped[0];
                (s, [0, 1].map(|a| on[a] - c[a] as f32 - all[s].at[a]))
            });
            let dot = |d: [f32; 2]| d[0] * d[0] + d[1] * d[1];
            for (k, &(n, d)) in four.iter().enumerate() {
                let s = &all[n];
                let others = four.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, &(o, e))| {
                    let apart = (d[0] - e[0]).hypot(d[1] - e[1]).max(1.0e-3);
                    (dot(e) - all[o].r * all[o].r - dot(d) + s.r * s.r) / (2.0 * apart)
                });
                let inside = others.fold(9.0, f32::min);
                // Along its longest and across it.
                let (sn, cs) = s.turn;
                let (a, b) = ((d[0] * cs + d[1] * sn) / s.r, (d[1] * cs - d[0] * sn) / (s.r * s.squash));
                let l = dot(d).sqrt().max(1.0e-6);
                let e = d.map(|v| v / l);
                let corners = s.corner[0] * e[0] * (4.0 * e[0] * e[0] - 3.0) + s.corner[1] * e[1] * (3.0 - 4.0 * e[1] * e[1]);
                const SHARP: f32 = 0.88;
                let off2 = (a * a + b * b) * 0.8843 * (1.0 + 0.32 * SHARP * corners);
                let t = ((off2.sqrt() - SHARP) / (1.0 - SHARP)).clamp(0.0, 1.0);
                let whole = 1.0 - t * t * (3.0 - 2.0 * t);
                for (of, inside) in [9.0, inside].into_iter().enumerate() {
                    let cover = whole * (0.5 + (inside - GAPS) / 0.02).clamp(0.0, 1.0);
                    let past = ((off2.sqrt() - 1.0) * s.r * s.squash.sqrt()).max(GAPS - inside);
                    let halo = if past > 0.0 { HALO * (1.0 - past / HALO_WIDE).max(0.0).powi(2) } else { 0.0 };
                    let light = s.bright * (cover * (1.0 + (0.2 - 0.4 * off2.min(1.0)) * SHARP) + halo);
                    covers[of] += cover;
                    sends[of] += light;
                    if of == 1 {
                        by_stone[n] += light;
                    }
                }
            }
        }
        let squares = (N * N) as f32;
        let square = by_stone.iter().map(|v| v * v).sum::<f32>() / squares;
        let each = (FINE * FINE) as f32 * squares;
        [covers[0] / each, covers[1] / each, 0.5 * (sends[0] / covers[0] + sends[1] / covers[1]), square / (sends[1] / squares).powi(2)]
    }

    /// Their rows for the shader: `made` rows on from here is what they are made of, and `palettes` where the colors are, so many of
    /// them dealt.
    fn rows(&self, made: usize, palettes: usize, dealt: usize) -> [[f32; 4]; STONE_ROWS] {
        let b = self.bed;
        [
            [self.cell_m, self.stone_m.0, self.stone_m.1, made as f32],
            [b[0], b[1], b[2], self.bed_hides],
            [self.bed_takes, self.proud, palettes as f32, dealt as f32],
            self.sums,
        ]
    }
}

impl Paths {
    /// What the file holds, or what is wrong with it.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut p: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        p.stones.check().map_err(|e| format!("stones: {e}"))?;
        p.stones.sums = p.stones.add_up();
        path_colors::check(&p.colors)?;
        for i in 0..p.palettes.len() {
            if p.palettes[..i].iter().any(|o| o.id == p.palettes[i].id) {
                return Err(format!("palettes: {} is there twice", p.palettes[i].id));
            }
            p.palettes[i].rows = p.palettes[i].made(&p.colors, &p.glow, p.stones.nits).map_err(|e| format!("palettes: {}: {e}", p.palettes[i].id))?;
        }
        if let Some(t) = &p.first_town {
            if p.palettes.iter().all(|q| q.id != t.palette) {
                return Err(format!("first_town: no palette is called {}", t.palette));
            }
            if !(0.1..=5000.0).contains(&t.reach_m) {
                return Err("first_town: reach_m goes from 0.1 to 5000".into());
            }
        }
        if !p.sidewalks.is_empty() && p.laid().1 == 0 {
            return Err("palettes: there is none left for the streets past the first town".into());
        }
        p.shines.check().map_err(|e| format!("shines: {e}"))?;
        if p.sidewalks.len() > MOST_SIDEWALKS {
            return Err(format!("{} sidewalks: there can be {MOST_SIDEWALKS}", p.sidewalks.len()));
        }
        if let Some(b) = p.border {
            if !(0.02..=0.2).contains(&b.wide_m) || b.by_day.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return Err("border: wide_m goes from 0.02 to 0.2, and by_day from 0 to 1".into());
            }
        }
        if p.sidewalks.iter().any(|s| !(0.1..=8.0).contains(&s.wide_m) || !(0.0..=20.0).contains(&s.middle_m)) {
            return Err("a sidewalk's wide_m goes from 0.1 to 8, and its middle_m from 0 to 20".into());
        }
        let within = p.border.map_or(0.0, |b| 2.0 * b.wide_m + 0.1);
        if let Some(s) = p.sidewalks.iter().find(|s| s.wide_m < within) {
            return Err(format!("border: a bed {} m wide has no room inside one so wide", s.wide_m));
        }
        if p.roads.len() > MOST_PAINTS {
            return Err(format!("{} rows of roads: there can be {MOST_PAINTS}", p.roads.len()));
        }
        if let Some(g) = &mut p.grass {
            for plant in &mut g.plants {
                plant.sends = path_colors::named(&p.colors, &plant.glow).map_err(|e| format!("grass: {e}"))?.glow;
            }
            g.check().map_err(|e| format!("grass: {e}"))?;
        }
        if let Some(w) = &p.ways {
            w.check().map_err(|e| format!("ways: {e}"))?;
        }
        if let Some(a) = &p.art {
            a.check().map_err(|e| format!("art: {e}"))?;
        }
        if let Some(a) = &p.among {
            a.check().map_err(|e| format!("among: {e}"))?;
        }
        for r in &p.roads {
            r.check().map_err(|e| format!("the paint from {} to {} m across a {:?} street: {e}", r.across.0, r.across.1, r.street))?;
        }
        if !(1..=64).contains(&p.towns) || p.deals.is_empty() {
            return Err("towns goes from 1 to 64, and there is one deal or more".into());
        }
        for d in &p.deals {
            let (least, most) = d.thick;
            if !(0.0 <= least && least <= most && most <= 0.95) {
                return Err(format!("deals: {:?}: thick goes from 0 up to 0.95", d.pattern));
            }
        }
        Ok(p)
    }

    /// The palettes in the order the shader has them, those that are dealt first, and how many those are.
    fn laid(&self) -> (Vec<&Palette>, usize) {
        let (mut all, asked): (Vec<_>, Vec<_>) = self.palettes.iter().partition(|p| self.first_town.as_ref().is_none_or(|t| t.palette != p.id));
        let dealt = all.len();
        all.extend(asked);
        (all, dealt)
    }

    /// Which deal each town of ring `ring` has, from the lowest point of its floor on round: by its number alone, so it
    /// is the same for everybody, and never its neighbor's while there are three or more to deal. The first ring's first
    /// town, where the game starts, has the first.
    fn dealt(&self, ring: usize) -> Vec<usize> {
        let (towns, n) = (self.towns as usize, self.deals.len());
        let mut out: Vec<usize> = Vec::with_capacity(towns);
        for t in 0..towns {
            let seed = seed_of(&["sidewalks", &ring.to_string(), &t.to_string()]);
            let first = if (ring, t) == (0, 0) { 0 } else { (seed % n as u64) as usize };
            // The last one lies next to the first.
            let taken = |d: usize| out.last() == Some(&d) || (t > 0 && t + 1 == towns && out[0] == d);
            out.push((0..n).map(|k| (first + k) % n).find(|d| !taken(*d)).unwrap_or(first));
        }
        out
    }

    /// Everything the shader is told this frame (87-path-stones.wgsl says what each row holds). Empty: no sidewalks. `nets`: which
    /// lines lie on each ring's streets, and `names` their names.
    pub fn rows(&self, here: &Here, grass: Option<&GrassNow>, nets: &[Net], names: &[Option<Name>]) -> Vec<[f32; 4]> {
        if (self.sidewalks.is_empty() && self.roads.is_empty()) || here.rings.is_empty() {
            return Vec::new();
        }
        let rings = here.rings.len();
        let streets_at = HEAD_ROWS + RING_ROWS * rings;
        let walks_at = streets_at + STREET_ROWS * STREETS.len() * rings;
        let paints_at = walks_at + self.sidewalks.len();
        // What the strips of grass shine lies with the paints.
        let shines: Vec<(Street, [[f32; 4]; PAINT_ROWS])> = self.grass.iter().zip(grass).filter(|(_, now)| now.sends > 0.0).flat_map(|(g, now)| g.strips.iter().map(move |s| (s.street, g.shines(s, now)))).collect();
        let towns_at = paints_at + PAINT_ROWS * (self.roads.len() + shines.len());
        let palettes_at = towns_at + self.towns as usize * rings;
        let (palettes, dealt) = self.laid();
        let ways_at = palettes_at + path_colors::ROWS * palettes.len();
        // Lines are seen from near only, so the nearest ring's are enough.
        let off = |r: &RingHere| r.from_m.max(-(r.from_m + r.grid.length_m)).max(0.0);
        let nearest = (0..rings).min_by(|a, b| off(&here.rings[*a]).total_cmp(&off(&here.rings[*b])));
        let ways = self.ways.as_ref().and_then(|w| nearest.and_then(|i| Some((i, w.rows(here.now_s, names), nets.get(i)?.rows()))));
        let table_at = ways.as_ref().map_or(0, |(_, w, _)| ways_at + w.len());
        let open_at = ways.as_ref().map_or(ways_at, |(_, _, table)| table_at + table.len());
        // What the stones are made of, and the pieces among them.
        let made_at = open_at + OPEN_ROWS;
        let made = self.among.as_ref().map_or_else(Vec::new, |a| a.made(here.layers));
        let tables_at = made_at + made.len();
        let mut out = Vec::with_capacity(tables_at + 128);
        out.push(here.eye.extend(here.out_m as f32).to_array());
        out.push(here.along.extend(rings as f32).to_array());
        out.push(here.down.extend(if ways.is_some() { ways_at as f32 } else { 0.0 }).to_array());
        out.push(self.border.map_or([0.0; 4], |b| [b.by_day[0], b.by_day[1], b.by_day[2], b.wide_m]));
        out.extend(self.among.as_ref().map_or([[0.0; 4]; path_art::ROWS], |a| a.head(here.layers, tables_at)));
        out.extend(self.stones.rows(if made.is_empty() { 0 } else { made_at - STONES_AT }, palettes_at, dealt));
        // How far the glows that wait for the dark have come, and what grows in the strips.
        let plants = self.grass.as_ref().map_or(&[][..], |g| &g.plants);
        let sends = grass.map_or(0.0, |g| g.sends);
        out.push([path_colors::woken(here.lux), plants.len() as f32, 0.0, 0.0]);
        out.extend((0..MOST_PLANTS).map(|i| plants.get(i).map_or([0.0; 4], |p| [p.sends[0] * sends, p.sends[1] * sends, p.sends[2] * sends, p.tall * p.tall])));
        for (i, r) in here.rings.iter().enumerate() {
            let g = r.grid;
            let ends = [r.from_m + g.margin_m, r.from_m + g.length_m - g.margin_m].map(|m| m as f32);
            out.push([ends[0], ends[1], g.radius_m as f32, (streets_at + STREET_ROWS * STREETS.len() * i) as f32]);
            out.push([g.blocks as f32, self.towns as f32, (towns_at + self.towns as usize * i) as f32, if ways.as_ref().is_some_and(|w| w.0 == i) { table_at as f32 } else { 0.0 }]);
            out.push([(r.from_m + centre_m(g)) as f32, self.shines.quiet, self.shines.reach_m, self.shines.differs]);
            out.extend(r.lattice());
        }
        // Each kind of street's sidewalks together, then its paint.
        let of = |k: Street| self.sidewalks.iter().filter(move |s| s.street == k);
        let on = |k: Street| self.roads.iter().filter(move |s| s.street == k).map(Paint::rows).chain(shines.iter().filter(move |s| s.0 == k).map(|s| s.1));
        let walks = |k: usize| (walks_at + STREETS[..k].iter().map(|s| of(*s).count()).sum::<usize>()) as f32;
        let paints = |k: usize| (paints_at + PAINT_ROWS * STREETS[..k].iter().map(|s| on(*s).count()).sum::<usize>()) as f32;
        for r in &here.rings {
            out.extend(STREETS.iter().enumerate().flat_map(|(k, s)| {
                [[s.wide(r.grid) as f32 * 0.5, s.long(r.grid) as f32 * 0.5, walks(k), walks(k + 1)], [paints(k), paints(k + 1), 0.0, 0.0]]
            }));
        }
        let all = STREETS.iter().flat_map(|k| of(*k));
        out.extend(all.map(|s| [s.middle_m, s.wide_m * 0.5, s.pattern.map_or(-1.0, |p| p as u32 as f32), 0.0]));
        for mut paint in STREETS.iter().flat_map(|k| on(*k)) {
            // A strip of grass along an avenue says how far on from it stands where it is paved. What is painted has its
            // roughness there.
            if paint[3][3] > 0.0 {
                // And how far back the plants are.
                paint[2][0] = (out.len() - PLANTS_AT) as f32;
                paint[3][1] *= (open_at - out.len()) as f32;
            }
            out.extend(paint);
        }
        for i in 0..rings {
            out.extend(self.dealt(i).into_iter().enumerate().map(|(t, d)| {
                let d = &self.deals[d];
                let own = self.first_town.as_ref().filter(|_| (i, t) == (0, 0)).map_or(0.0, |t| t.reach_m);
                [own, d.pattern as u32 as f32, d.thick.0, d.thick.1]
            }));
        }
        out.extend(palettes.iter().flat_map(|p| &p.rows));
        out.extend(ways.into_iter().flat_map(|(_, w, table)| w.into_iter().chain(table)));
        // From where a stretch of street starts, past the crossing.
        let past = here.rings[0].grid.round_path_m as f32;
        let open = |i: usize| here.open.get(i).map_or((0.0, 0.0), |o| (o.0 - past, o.1 - past));
        out.extend((0..OPEN_ROWS).map(|i| (open(2 * i), open(2 * i + 1))).map(|(a, b)| [a.0, a.1, b.0, b.1]));
        out.extend(made);
        out.extend(self.among.iter().flat_map(|a| a.tables(here.layers, tables_at)));
        out
    }
}

impl Paint {
    fn check(&self) -> Result<(), String> {
        let shares = self.color.iter().chain([&self.hides, &self.worn, &self.rough]);
        if shares.into_iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err("color, hides, worn and rough go from 0 to 1".into());
        }
        if !(0.0..=20.0).contains(&self.across.0) || !(self.across.1 > self.across.0 && self.across.1 <= 20.0) {
            return Err("across goes from one place to a further one, 0 to 20".into());
        }
        if ![self.along.0, self.along.1].iter().all(|v| v.abs() <= 500.0) || !(0.0..=500.0).contains(&self.gives_back) {
            return Err("along stays within 500 m, and gives_back goes from 0 to 500".into());
        }
        for (what, (apart, each)) in [("bars", self.bars), ("dashes", self.dashes)] {
            if (apart, each) != (0.0, 0.0) && !(apart >= 0.1 && each > 0.0 && each < apart && apart <= 500.0) {
                return Err(format!("{what} lie 0.1 m apart or more, each less than that"));
            }
        }
        Ok(())
    }

    fn rows(&self) -> [[f32; 4]; PAINT_ROWS] {
        let c = self.color;
        [
            [self.across.0, self.across.1, self.along.0, self.along.1],
            [self.bars.0, self.bars.1, self.dashes.0, self.dashes.1],
            [c[0], c[1], c[2], self.hides],
            [self.worn, self.rough, self.gives_back, 0.0],
        ]
    }
}

impl Grass {
    fn check(&self) -> Result<(), String> {
        let (least, most) = self.height_m;
        if self.strips.len() > MOST_SIDEWALKS || self.strips.iter().any(|s| !(s.across.0 >= 0.0 && s.across.1 >= s.across.0 + 0.05 && s.across.1 <= 20.0)) {
            return Err(format!("up to {MOST_SIDEWALKS} strips, each 5 cm across or more, from 0 to 20"));
        }
        if !(1.0..=400.0).contains(&self.per_m2) || !(least >= 0.02 && least <= most && most <= 1.5) {
            return Err("per_m2 goes from 1 to 400, and height_m from 0.02 up to 1.5".into());
        }
        if !(1..=MOST_PLANTS).contains(&self.plants.len()) || self.plants.iter().any(|p| p.leaf.iter().any(|v| !(0.0..=1.0).contains(v)) || !(0.3..=1.5).contains(&p.tall)) {
            return Err(format!("1 to {MOST_PLANTS} plants, whose leaf goes from 0 to 1 and tall from 0.3 to 1.5"));
        }
        Ok(())
    }

    /// Of the brightest light a tip can send, how much a tuft `bright` beside the others (0 to 1) sends where a foot has
    /// lit it by `step` (0 to 1), when that is `times` as bright.
    pub fn glows(times: f32, bright: f32, step: f32) -> f32 {
        bright * (1.0 + (times - 1.0) * step) / times
    }

    /// How bright the tufts are beside the brightest: from 1 down to this, evenly.
    pub const DIMMEST: f32 = 0.55;

    /// How bright the tufts of a stretch of street (its row and its path) are so far across it and along it, metres from its
    /// start, 0 to 1: strong in some patches and hardly at all in others. `grass_patches` of the shader is the same.
    pub fn patches((across, along): (f64, f64), (row, path): (i64, i64)) -> f32 {
        let (seed, across, along) = (lattice_hash(row as i32, path as i32), across as f32, along as f32);
        let large = value_noise(along * 0.55 + 311.0 * seed, across * 1.1 + 7.0);
        let small = value_noise(along * 2.3 + 97.0 * seed, across * 2.9 + 41.0);
        let t = ((0.6 * large + 0.4 * small - 0.38) / 0.34).clamp(0.0, 1.0);
        0.08 + 0.92 * t * t * (3.0 - 2.0 * t)
    }

    /// Which of its plants grows at a spot (across and along its street, metres from its start): one kind in each patch of some 2.4 m,
    /// whose ends are ragged. `grass_plants` of the shader is the same.
    pub fn plant(&self, (across, along): (f64, f64), (row, path): (i64, i64)) -> &Plant {
        let (seed, across, along) = (lattice_hash(row as i32, path as i32), across as f32, along as f32);
        let on = along / 2.4 + 0.9 * (value_noise(along * 0.9 + 211.0 * seed, across * 1.6 + 3.0) - 0.5);
        let pick = lattice_hash(on.floor() as i32, (seed * 4096.0) as i32 + 77);
        &self.plants[((pick * self.plants.len() as f32) as usize).min(self.plants.len() - 1)]
    }

    /// The average color they glow in.
    pub fn mean(&self) -> [f32; 3] {
        std::array::from_fn(|k| self.plants.iter().map(|p| p.sends[k]).sum::<f32>() / self.plants.len().max(1) as f32)
    }

    /// The glowing leaf over a square metre of ground, half of it facing any one way, as bright as the brightest.
    fn leaf(&self) -> f32 {
        let (a, b) = self.height_m;
        // A height is a + (b - a) times the square of a die (street_grass.rs): the mean of its square.
        let squared = a * a + a * (b - a) * (2.0 / 3.0) + (b - a) * (b - a) * 0.2;
        0.5 * self.per_m2 * squared * GLOW_AREA * (1.0 + Self::DIMMEST) * 0.5
    }

    /// A strip's rows for the shader: as a paint's, with what the ground sends in for the tufts that are not drawn.
    fn shines(&self, s: &Strip, now: &GrassNow) -> [[f32; 4]; PAINT_ROWS] {
        [[s.across.0, s.across.1, 0.0, 0.0], [0.0, now.far_m, 0.0, now.cover.min(1.0)], [0.0; 4], [0.0, f32::from(s.street.runs_along()), 0.0, self.leaf()]]
    }
}

impl GrassNow {
    /// Its light, `strength` (Settings) of it, where its plants' average color is `mean`; and as much of it as the person's grass
    /// settings draw.
    pub fn at(glow: Option<&humanity_terrain::plant_mesh::PlantGlow>, mean: [f32; 3], strength: f32, (cover, detail): (f32, f32)) -> Self {
        let sends = glow.map_or(0.0, |g| light::units(g.nits, mean) * strength);
        Self { sends, cover: if grass_layer_on(cover, detail) { cover } else { 0.0 }, far_m: grass_far_m() }
    }
}

impl RingHere<'_> {
    /// Where its streets lie, for the shader: from the eye to the middle of the nearest town's own street round the ring, how far
    /// it is from one of those to the next, how long a block is, and half of what they are wider than the others; then along
    /// the ring to the middle of the nearest street round it, how far apart those lie, and which of each it is.
    fn lattice(&self) -> [[f32; 4]; 2] {
        let (g, ways) = (self.grid, self.grid.ways_round());
        let town = (self.round_m / ways.group()).round();
        let first = g.round_path_x(0) + g.round_path_m / 2.0 + self.from_m;
        let street = (-first / g.pair_pitch_m).round();
        [
            [town * ways.group() - self.round_m, ways.group(), ways.block(), (ways.town - ways.path) / 2.0],
            [first + street * g.pair_pitch_m, g.pair_pitch_m, street, town * ways.every as f64],
        ]
        .map(|row| row.map(|v| v as f32))
    }
}

impl Street {
    /// Whether it runs along the ring, as a Main street does, and is counted across it.
    pub fn runs_along(self) -> bool {
        self != Street::Round
    }

    /// How wide it is on a ring.
    pub fn wide(self, g: &RingGrid) -> f64 {
        match self {
            Street::Main | Street::MainCrossing => g.town_path_m,
            Street::Avenue | Street::Crossing => g.path_around_m,
            Street::Round => g.round_path_m,
        }
    }

    /// How long a stretch of it is, or a crossing.
    pub fn long(self, g: &RingGrid) -> f64 {
        match self {
            Street::Main | Street::Avenue => g.pair_pitch_m - g.round_path_m,
            Street::Round => g.block_pitch_m - g.path_around_m,
            Street::MainCrossing | Street::Crossing => g.round_path_m,
        }
    }

    /// Where stretch `row` along the ring by cross path `path` starts, metres along the ring from its fore end and round it from
    /// the floor's lowest point: of a street round the ring the one from that path to the next. None: no such stretch is
    /// there, or the path is of the other kind.
    pub fn starts(self, g: &RingGrid, row: i64, path: i64) -> Option<(f64, f64)> {
        let ways = g.ways_round();
        let last = g.pairs as i64 - i64::from(matches!(self, Street::Main | Street::Avenue));
        let is = match self {
            Street::Main | Street::MainCrossing => ways.is_town(path),
            Street::Avenue | Street::Crossing => !ways.is_town(path),
            Street::Round => true,
        };
        if !(0..=last).contains(&row) || !is {
            return None;
        }
        let (edge, wide) = ways.path(path);
        // Cross path 0's middle is the lowest point.
        let (along, round) = (g.round_path_x(row as u64), edge - ways.path(0).1 / 2.0);
        Some(match self {
            Street::Main | Street::Avenue => (along + g.round_path_m, round),
            Street::Round => (along, round + wide),
            Street::MainCrossing | Street::Crossing => (along, round),
        })
    }
}

#[cfg(test)]
#[path = "path_stones_tests.rs"]
pub(super) mod tests;
