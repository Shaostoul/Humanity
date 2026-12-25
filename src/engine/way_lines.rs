//! LINES THAT SHOW THE WAY, the graphics half (2026-12-24, docs/design/surface-marks.md, "Lines that show the way"): a
//! bundle of thin colored lines on the sidewalks, one to each kind of place, each with a look of its own, over the
//! glowing stones. The operator, 2026-12-24, on photos of such floors: "Can we layer the lines and the art? We can make
//! the lines thinner too so more of the under art shows"; and "Instead of simple lines the line to the reactor could
//! be a lightning bolt effect."
//!
//! WHERE THEY LIE is worked out once, when the ship is read: a ring's streets are pieces between crossings, and a
//! line lies on the pieces of the shortest way (Dijkstra, 1959) to the nearest place of its kind, from every crossing
//! of each town's own Main Street and of the street round the ring past the town centres. So those streets carry the
//! whole bundle, a line forks off where its way does, and all the others stay calm. One number a piece says which
//! lines are on it and which way they lead, and the shader (87-way-lines.wgsl) draws them from that, corners too.
//! The line home is laid on your own computer only, and nobody else's knows.
//!
//! BUDGET (stated before it was built): under 0.1 ms of graphics time with a street underfoot, next to nothing overhead
//! (past half a metre a pixel they are left out); 21 KB for the ring nearest the eye, and nothing kept on the card.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use humanity_ship::ship_gen::{RingGrid, WaysRound};
use humanity_ship::sunline::Sunline;
use serde::Deserialize;

use crate::renderer::light;
use crate::engine::path_stones::glow_left;

/// Where a line leads.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum To {
    /// The nearest place of this name: a shared place (data/ship/shared_places.ron), a shared cell of the grid
    /// (data/ship/gen_rules.ron) or `tram`, a tram's stop (engine/street_ways.rs).
    Place(String),
    /// The person's own home.
    Home,
}

/// What a line is drawn as, by the shader's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Look {
    Arrows,
    Vine,
    Bolt,
    Rails,
    House,
}

/// One line, a row of `ways` in data/marks/paths.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub to: To,
    /// Its name in the app's words (data/i18n), which stands in the line.
    pub name: String,
    pub look: Look,
    pub glow: [f32; 3],
    pub by_day: [f32; 3],
    /// How much brighter the soft swell of light is that runs along it.
    #[serde(default)]
    pub swell: f32,
}

/// The bundle, `ways` in data/marks/paths.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ways {
    pub lines: Vec<Line>,
    /// How far across a town's own Main Street, across any other avenue and across a street round the ring each line lies, metres
    /// from its start.
    pub main_m: Vec<f32>,
    pub avenue_m: Vec<f32>,
    pub round_m: Vec<f32>,
    pub nits: f32,
    pub halves_h: f32,
    pub held: f32,
    /// How long until the next swell of light comes by.
    pub swell_s: f32,
    /// How far apart the names stand along a line, and the languages each is written in, one after the other.
    pub names_m: f32,
    pub languages: Vec<String>,
}

/// How high the picture of a name is, in dots of `WAY_DOT` metres (87-way-lines.wgsl).
pub const NAME_DOTS: u32 = 32;

/// A name as the shader draws it (engine/street_names.rs): `wide` columns of dots along the line, each from the letters' tops
/// down, 0 to 15.
#[derive(Debug, Clone, PartialEq)]
pub struct Name {
    pub wide: u32,
    pub dots: Vec<u8>,
}

impl Name {
    /// Six dots to a number of 24 bits, four numbers to a row.
    fn rows(&self) -> impl Iterator<Item = [f32; 4]> + '_ {
        let number = |c: &[u8], i: usize| c.chunks(6).nth(i).map_or(0, |six| six.iter().rev().fold(0u32, |n, d| n * 16 + u32::from(*d))) as f32;
        self.dots.chunks(24).map(move |c| std::array::from_fn(|i| number(c, i)))
    }
}

/// The most lines there can be: five pairs of light and dark side by side are no strong pattern yet (the finding of
/// 2026-12-23, B5).
const MOST: usize = 5;
/// The rows a line takes, after the head's one.
const LINE_ROWS: usize = 4;
/// A line on a piece of street is one byte: 0 not there; 1 on through it, 2 back through it; or to a door in it, at one of so many
/// places evenly along it, from its start, from its end or from both. Three bytes go into a number a 32-bit float holds.
const DOORS: u32 = 84;
const EACH: usize = 3;

impl Ways {
    pub(super) fn check(&self) -> Result<(), String> {
        let n = self.lines.len();
        let lanes = [&self.main_m, &self.avenue_m, &self.round_m];
        if n == 0 || n > MOST || lanes.iter().any(|l| l.len() != n) {
            return Err(format!("1 to {MOST} lines, and main_m, avenue_m and round_m have a place for each"));
        }
        let shares = self.lines.iter().flat_map(|l| l.glow.iter().chain(&l.by_day)).chain([&self.held]);
        if shares.into_iter().any(|v| !(0.0..=1.0).contains(v)) || lanes.into_iter().flatten().any(|m| !(0.0..=20.0).contains(m)) {
            return Err("glow, by_day and held go from 0 to 1, main_m, avenue_m and round_m from 0 to 20".into());
        }
        // At most one soft swell in 3 s, where three flashes a second are the limit.
        if !(0.0..=200.0).contains(&self.nits) || !(self.halves_h > 0.0 && self.halves_h.is_finite()) || !(3.0..=600.0).contains(&self.swell_s) || self.lines.iter().any(|l| !(0.0..=3.0).contains(&l.swell)) {
            return Err("nits goes from 0 to 200, halves_h is more than 0, swell_s goes from 3 to 600 and swell from 0 to 3".into());
        }
        if !(2.0..=100.0).contains(&self.names_m) || self.languages.len() > 4 {
            return Err("names_m goes from 2 to 100, and there are up to 4 languages".into());
        }
        Ok(())
    }

    /// Its rows for the shader (87-way-lines.wgsl says what each holds) at `hour` of the ship's day, `now_s` seconds into
    /// the program's run (None: no swell runs, for whoever asked for less motion).
    pub(super) fn rows(&self, day: &Sunline, hour: f32, now_s: Option<f64>, names: &[Option<Name>]) -> Vec<[f32; 4]> {
        self.rows_with(glow_left(day, hour, self.halves_h, self.held), now_s.map(|t| (t / f64::from(self.swell_s)).rem_euclid(1.0) as f32), names)
    }

    /// The same with `left` of its glow, and the swell so far on its way, 0 to 1.
    fn rows_with(&self, left: f32, swell: Option<f32>, names: &[Option<Name>]) -> Vec<[f32; 4]> {
        let mut out = vec![[self.lines.len() as f32, swell.unwrap_or(0.0), self.names_m, 0.0]];
        let mut name_at = 1 + LINE_ROWS * self.lines.len();
        let mut drawn = Vec::new();
        for (n, l) in self.lines.iter().enumerate() {
            let name = names.get(n).and_then(Option::as_ref);
            let sends = l.glow.map(|c| c * light::units(self.nits, l.glow) * left);
            out.push([sends[0], sends[1], sends[2], l.look as u32 as f32]);
            out.push([l.by_day[0], l.by_day[1], l.by_day[2], if swell.is_some() { l.swell } else { 0.0 }]);
            out.push([name_at as f32, name.map_or(0.0, |n| n.wide as f32), 0.0, 0.0]);
            out.push([self.main_m[n], self.avenue_m[n], self.round_m[n], 0.0]);
            drawn.extend(name.into_iter().flat_map(Name::rows));
            name_at = 1 + LINE_ROWS * self.lines.len() + drawn.len();
        }
        out.append(&mut drawn);
        out
    }
}

/// Where on a ring's streets the door of every place is, by the place's name: metres along the ring from its fore end, and
/// round it from the floor's lowest point.
pub type Places = HashMap<String, Vec<[f64; 2]>>;

/// Which lines lie on each piece of a ring's streets.
#[derive(Debug, Clone, PartialEq)]
pub struct Net {
    pairs: usize,
    /// First the pieces of the Main streets, one after the other, then those of the streets round the ring, block by block.
    pub pieces: Vec<[u8; 2 * EACH]>,
}

/// A ring's streets as crossings and the pieces between them.
#[derive(Clone, Copy)]
struct Streets {
    blocks: usize,
    pairs: usize,
    first_m: f64,
    /// How far apart the crossings are along the ring and round it, and how much of that is the crossing itself: round it as if a
    /// town's own street were as wide as the others, which `ways` tells it from.
    long_m: [f64; 2],
    wide_m: [f64; 2],
    ways: WaysRound,
}

/// The next step from a crossing: along which piece, on (or back), and whether the door is in it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Step {
    piece: usize,
    on: bool,
    door: Option<u8>,
}

impl Streets {
    fn of(g: &RingGrid) -> Self {
        let first_m = g.round_path_x(0) + g.round_path_m / 2.0;
        Self { blocks: g.blocks as usize, pairs: g.pairs as usize, first_m, long_m: [g.pair_pitch_m, g.block_pitch_m], wide_m: [g.round_path_m, g.path_around_m], ways: g.ways_round() }
    }

    /// The piece of Main street `m` past the street `k`, and that of the street `k` past Main street `m`.
    fn main(&self, m: usize, k: usize) -> usize {
        m * self.pairs + k
    }

    fn round(&self, m: usize, k: usize) -> usize {
        self.blocks * self.pairs + self.crossing(m, k)
    }

    fn crossing(&self, m: usize, k: usize) -> usize {
        m * (self.pairs + 1) + k
    }

    /// The crossings at the start and the end of a piece, and how long it is.
    fn ends(&self, piece: usize) -> (usize, usize, f64) {
        match piece.checked_sub(self.blocks * self.pairs) {
            None => {
                let (m, k) = (piece / self.pairs, piece % self.pairs);
                (self.crossing(m, k), self.crossing(m, k + 1), self.long_m[0])
            }
            Some(at) => {
                let (m, k) = (at / (self.pairs + 1), at % (self.pairs + 1));
                (at, self.crossing((m + 1) % self.blocks, k), self.long_m[1])
            }
        }
    }

    /// The pieces that meet at a crossing, and whether each starts there.
    fn at(&self, crossing: usize) -> impl Iterator<Item = (usize, bool)> + '_ {
        let (m, k) = (crossing / (self.pairs + 1), crossing % (self.pairs + 1));
        [
            (k < self.pairs).then(|| (self.main(m, k), true)),
            (k > 0).then(|| (self.main(m, k - 1), false)),
            Some((self.round(m, k), true)),
            Some((self.round((m + self.blocks - 1) % self.blocks, k), false)),
        ]
        .into_iter()
        .flatten()
    }

    /// The piece whose edge is nearest to a door, and which of the `DOORS` places along it the door is at.
    fn door(&self, [along, round]: [f64; 2]) -> (usize, u8) {
        // In crossings, from the first one.
        let (x, y) = ((along - self.first_m) / self.long_m[0], self.ways.evened(round) / self.long_m[1]);
        // How far it is from the edge of the nearest avenue, and of the nearest street round the ring.
        let off = [(y - y.round()).abs() * self.long_m[1] - self.wide_m[1] / 2.0, (x - x.round()).abs() * self.long_m[0] - self.wide_m[0] / 2.0];
        let on_main = off[0] < off[1];
        let (at, kind) = if on_main { (x, 0) } else { (y, 1) };
        let m = (if on_main { y.round() } else { y.floor() }).rem_euclid(self.blocks as f64) as usize % self.blocks;
        let k = (if on_main { x.floor() } else { x.round() }).clamp(0.0, (self.pairs - usize::from(on_main)) as f64) as usize;
        // The shares count from one crossing's edge to the next's.
        let edge = self.wide_m[kind] / 2.0;
        let share = ((at - at.floor()) * self.long_m[kind] - edge) / (self.long_m[kind] - 2.0 * edge);
        (if on_main { self.main(m, k) } else { self.round(m, k) }, (share * f64::from(DOORS)).clamp(0.0, f64::from(DOORS - 1)) as u8)
    }
}

impl Net {
    /// The lines of `ways` on a ring whose places have their doors at `places`, and the person's own home at `home` when it is
    /// there. `towns` stand evenly round it, each with its centre on a Main street of its own and by the ring's middle.
    pub fn lay(ways: &Ways, g: &RingGrid, towns: u32, places: &Places, home: Option<[f64; 2]>) -> Self {
        let s = Streets::of(g);
        let mut out = Net { pairs: s.pairs, pieces: vec![[0; 2 * EACH]; s.blocks * s.pairs + s.blocks * (s.pairs + 1)] };
        if s.blocks == 0 || s.pairs == 0 {
            return out;
        }
        // From every crossing of each town's own street, and of the street past the town centres.
        let middle = (g.mid_pair() as usize + 1).min(s.pairs);
        let own: Vec<usize> = (0..towns as usize).map(|t| (t * s.blocks + towns as usize / 2) / towns as usize % s.blocks).collect();
        // The streets that carry the whole bundle.
        let mut trunk = vec![false; out.pieces.len()];
        own.iter().for_each(|m| (0..s.pairs).for_each(|k| trunk[s.main(*m, k)] = true));
        (0..s.blocks).for_each(|m| trunk[s.round(m, middle)] = true);
        let from: Vec<usize> = own.iter().flat_map(|m| (0..=s.pairs).map(move |k| (*m, k))).chain((0..s.blocks).map(|m| (m, middle))).map(|(m, k)| s.crossing(m, k)).collect();
        for (n, line) in ways.lines.iter().enumerate() {
            let doors: Vec<(usize, u8)> = match &line.to {
                To::Place(name) => places.get(name).into_iter().flatten().map(|d| s.door(*d)).collect(),
                To::Home => home.into_iter().map(|d| s.door(d)).collect(),
            };
            let (far, steps) = s.steps(&doors, &trunk);
            let mut walk = |mut here: usize| {
                // Every step is nearer the door, so this ends.
                while let Some(step) = steps[here] {
                    let (first, last, _) = s.ends(step.piece);
                    let was = out.pieces[step.piece][n];
                    let now = joined(was, step);
                    out.pieces[step.piece][n] = now;
                    if was == now || step.door.is_some() {
                        break;
                    }
                    here = if step.on { last } else { first };
                }
            };
            from.iter().for_each(|c| walk(*c));
            // And from the person's own door, by the end of their street that is nearer.
            if let Some((piece, _)) = home.map(|h| s.door(h)) {
                let (first, last, _) = s.ends(piece);
                let on = far[last] < far[first];
                walk(if on { last } else { first });
                if out.pieces[piece][n] == 0 && far[first].min(far[last]) < u64::MAX {
                    out.pieces[piece][n] = if on { 1 } else { 2 };
                }
            }
        }
        out
    }

    /// Its rows for the shader: how many pairs of rows of homes, then two pieces a row.
    pub(super) fn rows(&self) -> Vec<[f32; 4]> {
        let number = |b: &[u8]| b.iter().rev().fold(0, |n, v| n * 256 + u32::from(*v)) as f32;
        let two = |c: &[[u8; 2 * EACH]]| std::array::from_fn(|i| c.get(i / 2).map_or(0.0, |p| number(&p[i % 2 * EACH..][..EACH])));
        std::iter::once([self.pairs as f32, 0.0, 0.0, 0.0]).chain(self.pieces.chunks(2).map(two)).collect()
    }
}

/// What a line on a piece is with this step too.
fn joined(was: u8, step: Step) -> u8 {
    let Some(place) = step.door else { return if step.on { 1 } else { 2 } };
    // From the start alone, from the end alone, or from both.
    let from = u32::from(!step.on);
    let both = was >= 3 && (u32::from(was) - 3) / DOORS != from;
    (3 + if both { 2 } else { from } * DOORS + u32::from(place)) as u8
}

impl Streets {
    /// How far every crossing is from the nearest of these doors, and the next step on the shortest way there. Of many
    /// ways as short it is the one that keeps to the streets of the `trunk`, which count as a hundredth shorter than they are.
    fn steps(&self, doors: &[(usize, u8)], trunk: &[bool]) -> (Vec<u64>, Vec<Option<Step>>) {
        let n = self.blocks * (self.pairs + 1);
        let (mut far, mut steps) = (vec![u64::MAX; n], vec![None; n]);
        let mut next = BinaryHeap::new();
        let cost = |piece: usize, m: f64| (m * if trunk[piece] { 990.0 } else { 1000.0 }) as u64;
        let mut seen = std::collections::HashSet::new();
        // A piece has room for one door of a line.
        for &(piece, place) in doors.iter().filter(|d| seen.insert(d.0)) {
            let (first, last, long) = self.ends(piece);
            let share = (f64::from(place) + 0.5) / f64::from(DOORS);
            for (crossing, on, d) in [(first, true, cost(piece, long * share)), (last, false, cost(piece, long * (1.0 - share)))] {
                if d < far[crossing] {
                    far[crossing] = d;
                    steps[crossing] = Some(Step { piece, on, door: Some(place) });
                    next.push(Reverse((d, crossing)));
                }
            }
        }
        while let Some(Reverse((d, here))) = next.pop() {
            if d > far[here] {
                continue;
            }
            for (piece, starts) in self.at(here) {
                let (first, last, long) = self.ends(piece);
                let there = if starts { last } else { first };
                let d = d + cost(piece, long);
                if d < far[there] {
                    far[there] = d;
                    // From there it is walked back when it starts here.
                    steps[there] = Some(Step { piece, on: !starts, door: None });
                    next.push(Reverse((d, there)));
                }
            }
        }
        (far, steps)
    }
}

#[cfg(test)]
#[path = "way_lines_tests.rs"]
mod tests;
