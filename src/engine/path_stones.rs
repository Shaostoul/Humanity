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
use humanity_ship::sunline::Sunline;
use humanity_terrain::planet_chunks::{grass_far_m, grass_layer_on};
use serde::Deserialize;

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

/// One kind of stones, a row of the file's `stones`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stones {
    pub id: String,
    pub cell_m: f32,
    pub stone_m: (f32, f32),
    pub glow: Vec<([f32; 3], f32)>,
    pub nits: f32,
    pub halves_h: f32,
    pub held: f32,
    pub by_day: Vec<[f32; 3]>,
    pub bed: [f32; 3],
    pub bed_hides: f32,
    pub proud: f32,
    /// Of an average square that holds a stone (`sums`), worked out once when the file is read.
    #[serde(skip)]
    pub sums: [f32; 4],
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

/// One sidewalk of every street of its kind, a row of the file's `sidewalks`: how far across the street its middle
/// is, as a lamp's row is (data/ship/street_lamps.ron), and its own pattern, or its town's.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sidewalk {
    pub street: Street,
    pub middle_m: f32,
    pub wide_m: f32,
    #[serde(default)]
    pub pattern: Option<Pattern>,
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
    pub color: [f32; 3],
    /// Its row of `glows` in data/plants_visual.ron.
    pub glow: String,
}

/// How the grass is this frame: the light its tips send with nobody near (scene units), and how thick (1 is all of it)
/// and how far off tufts are drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrassNow {
    pub sends: [f32; 3],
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
    pub halves_h: f32,
    pub held: f32,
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
            if [w.wears_to, w.glows, w.held].iter().chain(&w.share).any(|v| !(0.0..=1.0).contains(v)) {
                return wrong("share, wears_to, glows and held go from 0 to 1");
            }
            if !(0.1..=1000.0).contains(&w.days) || !(0.0..=200.0).contains(&w.nits) || !(w.halves_h > 0.0 && w.halves_h.is_finite()) {
                return wrong("days goes from 0.1 to 1000, nits from 0 to 200, and halves_h is more than 0");
            }
        }
        Ok(())
    }
}

impl ArtWith {
    /// What a white line of the drawings that glow sends out at `hour`, in the light's units.
    pub fn sends(&self, day: &Sunline, hour: f32) -> f32 {
        light::units(self.nits, [1.0; 3]) * glow_left(day, hour, self.halves_h, self.held)
    }
}

/// What a town may be dealt, a row of the file's `deals`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deal {
    pub stones: String,
    pub pattern: Pattern,
    pub thick: (f32, f32),
}

/// data/marks/paths.ron.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paths {
    pub stones: Vec<Stones>,
    pub sidewalks: Vec<Sidewalk>,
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
/// render frame; how far it is from the axis; and the ship's day with its hour.
#[derive(Debug, Clone)]
pub struct Here<'a> {
    pub eye: Vec3,
    pub along: Vec3,
    pub down: Vec3,
    pub out_m: f64,
    pub rings: Vec<RingHere<'a>>,
    pub day: &'a Sunline,
    pub hour: f32,
    /// Where along the avenues the planted strips are paved instead (`openings_m` in data/ship/streets.ron): metres from the fore
    /// edge of the last street that crossed.
    pub open: &'a [(f32, f32)],
    /// Seconds since the program started, on the computer's own clock, for the light that runs along the lines; None for whoever asked for less motion.
    pub now_s: Option<f64>,
}

/// All kinds, by the shader's number.
const STREETS: [Street; 5] = [Street::Main, Street::Avenue, Street::Round, Street::MainCrossing, Street::Crossing];
/// The rows a ring takes, and each kind of street on it.
const RING_ROWS: usize = 4;
const STREET_ROWS: usize = 2;
/// The most sidewalks and paints there can be: every pixel of a street asks each of its kind.
const MOST_SIDEWALKS: usize = 8;
const MOST_PAINTS: usize = 32;
/// The rows a paint takes, and the places where the planted strips are paved, two to a row.
const PAINT_ROWS: usize = 4;
const OPEN_ROWS: usize = humanity_ship::streets::MOST_OPENINGS.div_ceil(2);
/// How many colors a kind can have, and how many rows of the buffer it takes.
const COLORS: usize = 4;
const KIND_ROWS: usize = 5 + 2 * COLORS;
/// The glowing part of a tuft a metre tall, square metres of one side of its blades, each as bright as `grass_tip` of the
/// shader makes it at its height: a test adds it up from the tuft that is drawn.
const TIP_AREA: f32 = 0.09;
/// The shader's PATH_HALO, PATH_HALO_WIDE and PATH_BED: a test compares the light the shader makes with these sums.
const HALO: f32 = 0.3;
const HALO_WIDE: f32 = 0.2;
const BED: f32 = 0.18;

/// How much is left at `hour` (a 24-hour dial) of a glow that the day fills, 0 to 1: all while the day's light falls on it, then
/// down to `held` of it, half of the way every `halves_h`, and there until the next day fills it.
pub(super) fn glow_left(day: &Sunline, hour: f32, halves_h: f32, held: f32) -> f32 {
    let lit = day.light_at(hour).lux / day.day.lux.max(1.0e-3);
    let dark_h = (hour - (day.dusk_h - day.ramp_h * 0.5)).rem_euclid(24.0);
    lit.max(held + (1.0 - held) * 0.5f32.powf(dark_h / halves_h)).min(1.0)
}

impl Stones {
    fn check(&self) -> Result<(), String> {
        let shares = self.by_day.iter().flatten().chain(&self.bed).chain(self.glow.iter().flat_map(|(c, s)| c.iter().chain([s])));
        if shares.chain([&self.bed_hides, &self.proud, &self.held]).any(|v| !(0.0..=1.0).contains(v)) {
            return Err("glow, held, by_day, bed, bed_hides and proud go from 0 to 1".into());
        }
        let (least, most) = self.stone_m;
        if !(0.01..=0.5).contains(&self.cell_m) || !(least > 0.0 && least <= most && most <= self.cell_m) {
            return Err("cell_m goes from 0.01 to 0.5, and stone_m from something up to cell_m".into());
        }
        let all: f32 = self.glow.iter().map(|g| g.1).sum();
        if !(1..=COLORS).contains(&self.glow.len()) || (all - 1.0).abs() > 0.01 {
            return Err(format!("glow holds 1 to {COLORS} colors whose shares make 1, not {all}"));
        }
        if self.by_day.len() != self.glow.len() {
            return Err(format!("by_day has a color for each of glow's: {}, not {}", self.glow.len(), self.by_day.len()));
        }
        if !(0.0..=200.0).contains(&self.nits) || !(self.halves_h > 0.0 && self.halves_h.is_finite()) {
            return Err("nits goes from 0 to 200, and halves_h is more than 0".into());
        }
        Ok(())
    }

    /// How much of its glow is left at `hour`.
    pub fn glow_left(&self, day: &Sunline, hour: f32) -> f32 {
        glow_left(day, hour, self.halves_h, self.held)
    }

    /// The average glow color, and the average by day.
    fn color(&self) -> [[f32; 3]; 2] {
        let of = |c: &dyn Fn(usize) -> [f32; 3]| std::array::from_fn(|i| self.glow.iter().enumerate().map(|(k, g)| c(k)[i] * g.1).sum());
        [of(&|k| self.glow[k].0), of(&|k| self.by_day[k])]
    }

    /// Of an average square that holds a stone: the share it covers; the light it sends with its halo; that and what
    /// the bed takes up; and how unlike each other squares are (the mean square over the square of the mean). The sums
    /// of `path_stone` and `path_halo` in the shader.
    fn add_up(&self) -> [f32; 4] {
        const N: usize = 12;
        let mid = |i: usize| (i as f32 + 0.5) / N as f32;
        let wide = HALO_WIDE * self.cell_m;
        let (mut area, mut light, mut square) = (0.0, 0.0, 0.0);
        for i in 0..N * N * N {
            let (a, b, g) = (mid(i % N), mid(i / N % N), mid(i / N / N));
            let r = (self.stone_m.0 + (self.stone_m.1 - self.stone_m.0) * a * a * a) * 0.5 + 0.0015 * b;
            let round = r * r * (0.65 + 0.35 * b);
            let covers = std::f32::consts::PI * round / (self.cell_m * self.cell_m);
            let halo = HALO * (0.6667 * r * wide + wide * wide * 0.16667) / round;
            let sends = covers * (0.18 + 0.82 * g * g) * (1.0 + halo);
            area += covers;
            light += sends;
            square += sends * sends;
        }
        let n = (N * N * N) as f32;
        [area / n, light / n, light / n * (1.0 + BED), square / n / (light / n).powi(2)]
    }

    /// Its rows for the shader, with this much of its glow left.
    fn rows(&self, left: f32) -> [[f32; 4]; KIND_ROWS] {
        let with = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        let [c, by_day] = self.color();
        let mut out = [[0.0; 4]; KIND_ROWS];
        out[0] = [self.cell_m, self.stone_m.0, self.stone_m.1, light::units(self.nits, c) * left];
        out[1] = with(self.bed, self.bed_hides);
        out[2] = with(by_day, self.proud);
        out[3] = self.sums;
        out[4] = with(c, 0.0);
        let mut upto = 0.0;
        for k in 0..COLORS {
            let of = k.min(self.glow.len() - 1);
            upto += self.glow[of].1;
            out[5 + k] = with(self.glow[of].0, upto);
            out[5 + COLORS + k] = with(self.by_day[of], 0.0);
        }
        out
    }
}

impl Paths {
    /// What the file holds, or what is wrong with it.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut p: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for i in 0..p.stones.len() {
            let s = &p.stones[i];
            s.check().map_err(|e| format!("{}: {e}", s.id))?;
            if p.stones[..i].iter().any(|o| o.id == s.id) {
                return Err(format!("{} is there twice", s.id));
            }
            p.stones[i].sums = s.add_up();
        }
        if p.sidewalks.len() > MOST_SIDEWALKS {
            return Err(format!("{} sidewalks: there can be {MOST_SIDEWALKS}", p.sidewalks.len()));
        }
        if p.sidewalks.iter().any(|s| !(0.1..=8.0).contains(&s.wide_m) || !(0.0..=20.0).contains(&s.middle_m)) {
            return Err("a sidewalk's wide_m goes from 0.1 to 8, and its middle_m from 0 to 20".into());
        }
        if p.roads.len() > MOST_PAINTS {
            return Err(format!("{} rows of roads: there can be {MOST_PAINTS}", p.roads.len()));
        }
        if let Some(g) = &p.grass {
            g.check().map_err(|e| format!("grass: {e}"))?;
        }
        if let Some(w) = &p.ways {
            w.check().map_err(|e| format!("ways: {e}"))?;
        }
        if let Some(a) = &p.art {
            a.check().map_err(|e| format!("art: {e}"))?;
        }
        for r in &p.roads {
            r.check().map_err(|e| format!("the paint from {} to {} m across a {:?} street: {e}", r.across.0, r.across.1, r.street))?;
        }
        if !(1..=64).contains(&p.towns) || p.deals.is_empty() {
            return Err("towns goes from 1 to 64, and there is one deal or more".into());
        }
        for d in &p.deals {
            let (least, most) = d.thick;
            if p.kind(d).is_none() {
                return Err(format!("no stones are called {}", d.stones));
            }
            if !(0.0 <= least && least <= most && most <= 0.95) {
                return Err(format!("{}'s thick goes from 0 up to 0.95", d.stones));
            }
        }
        Ok(p)
    }

    /// Which kind of stones a deal is of.
    fn kind(&self, d: &Deal) -> Option<usize> {
        self.stones.iter().position(|s| s.id == d.stones)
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
        let streets_at = 3 + RING_ROWS * rings;
        let walks_at = streets_at + STREET_ROWS * STREETS.len() * rings;
        let paints_at = walks_at + self.sidewalks.len();
        // What the strips of grass shine lies with the paints.
        let shines: Vec<(Street, [[f32; 4]; PAINT_ROWS])> = self.grass.iter().zip(grass).filter(|(_, now)| now.sends != [0.0; 3]).flat_map(|(g, now)| g.strips.iter().map(move |s| (s.street, g.shines(s, now)))).collect();
        let towns_at = paints_at + PAINT_ROWS * (self.roads.len() + shines.len());
        let kinds_at = towns_at + self.towns as usize * rings;
        let ways_at = kinds_at + KIND_ROWS * self.stones.len();
        // Lines are seen from near only, so the nearest ring's are enough.
        let off = |r: &RingHere| r.from_m.max(-(r.from_m + r.grid.length_m)).max(0.0);
        let nearest = (0..rings).min_by(|a, b| off(&here.rings[*a]).total_cmp(&off(&here.rings[*b])));
        let ways = self.ways.as_ref().and_then(|w| nearest.and_then(|i| Some((i, w.rows(here.day, here.hour, here.now_s, names), nets.get(i)?.rows()))));
        let table_at = ways.as_ref().map_or(0, |(_, w, _)| ways_at + w.len());
        let open_at = ways.as_ref().map_or(ways_at, |(_, _, table)| table_at + table.len());
        let mut out = Vec::with_capacity(open_at + OPEN_ROWS);
        out.push(here.eye.extend(here.out_m as f32).to_array());
        out.push(here.along.extend(rings as f32).to_array());
        out.push(here.down.extend(if ways.is_some() { ways_at as f32 } else { 0.0 }).to_array());
        for (i, r) in here.rings.iter().enumerate() {
            let g = r.grid;
            let ends = [r.from_m + g.margin_m, r.from_m + g.length_m - g.margin_m].map(|m| m as f32);
            out.push([ends[0], ends[1], g.radius_m as f32, (streets_at + STREET_ROWS * STREETS.len() * i) as f32]);
            out.push([g.blocks as f32, self.towns as f32, (towns_at + self.towns as usize * i) as f32, if ways.as_ref().is_some_and(|w| w.0 == i) { table_at as f32 } else { 0.0 }]);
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
                paint[3][1] *= (open_at - out.len()) as f32;
            }
            out.extend(paint);
        }
        for i in 0..rings {
            out.extend(self.dealt(i).into_iter().map(|d| {
                let d = &self.deals[d];
                let kind = kinds_at + KIND_ROWS * self.kind(d).unwrap_or(0);
                [kind as f32, d.pattern as u32 as f32, d.thick.0, d.thick.1]
            }));
        }
        out.extend(self.stones.iter().flat_map(|s| s.rows(s.glow_left(here.day, here.hour))));
        out.extend(ways.into_iter().flat_map(|(_, w, table)| w.into_iter().chain(table)));
        // From where a stretch of street starts, past the crossing.
        let past = here.rings[0].grid.round_path_m as f32;
        let open = |i: usize| here.open.get(i).map_or((0.0, 0.0), |o| (o.0 - past, o.1 - past));
        out.extend((0..OPEN_ROWS).map(|i| (open(2 * i), open(2 * i + 1))).map(|(a, b)| [a.0, a.1, b.0, b.1]));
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
        if self.color.iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err("color goes from 0 to 1".into());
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

    /// The glowing leaf over a square metre of ground, half of it facing any one way, as bright as the brightest.
    fn leaf(&self) -> f32 {
        let (a, b) = self.height_m;
        // A height is a + (b - a) times the square of a die (street_grass.rs): the mean of its square.
        let squared = a * a + a * (b - a) * (2.0 / 3.0) + (b - a) * (b - a) * 0.2;
        0.5 * self.per_m2 * squared * TIP_AREA * (1.0 + Self::DIMMEST) * 0.5
    }

    /// A strip's rows for the shader: as a paint's, with what the ground sends in for the tufts that are not drawn.
    fn shines(&self, s: &Strip, now: &GrassNow) -> [[f32; 4]; PAINT_ROWS] {
        let [r, g, b] = now.sends;
        [[s.across.0, s.across.1, 0.0, 0.0], [0.0, now.far_m, 0.0, now.cover.min(1.0)], [r, g, b, 0.0], [0.0, f32::from(s.street.runs_along()), 0.0, self.leaf()]]
    }
}

impl GrassNow {
    /// Its light by the ship's hour, `strength` (Settings) of it, and as much of it as the person's grass settings draw.
    pub fn at(glow: Option<&humanity_terrain::plant_mesh::PlantGlow>, day: &Sunline, hour: f32, strength: f32, (cover, detail): (f32, f32)) -> Self {
        let sends = glow.map_or([0.0; 3], |g| {
            let lit = day.light_at(hour).lux / day.day.lux.max(1.0e-3);
            let awake = g.awake(lit, (hour - (day.dusk_h - day.ramp_h * 0.5)).rem_euclid(24.0));
            g.color.map(|c| c * light::units(g.nits, g.color) * awake * strength)
        });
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
