//! LANDMARKS: things on Earth that people know a place by, each a data file with a place (2026-12-26, docs/design/landmarks.md;
//! `data/landmarks/*.ron`). First a kit for BRIDGES: a straight line over the water, cut into parts, each part's road carried by
//! piers, a truss or pontoons. A landmark is built from its numbers by us, and stands in place of what the map draws there.
//!
//! A spot of a bridge is (metres along the line, metres to the left of it, metres over the water). The line bends with the planet:
//! over the Hood Canal's 2.4 km the water rises 11 cm above a straight one.

use std::collections::BTreeMap;
use std::path::Path;

use glam::{DVec3, Vec2};
use humanity_core::vertex::Vertex;
use serde::Deserialize;

use crate::house_mesh::HouseMesh;
use crate::osm_region::{latlon_to_dir_f64, region_meters_to_latlon, OsmRegion};

/// Where the files are, under `data/`.
pub const LANDMARKS_DIR: &str = "landmarks";
/// A road of the map belongs to a landmark that names it when all of it lies this near to the line, metres.
const ON_THE_LINE_M: f64 = 60.0;
/// The longest straight piece, metres: over it the water rises 2 mm above a straight line.
const PIECE_M: f32 = 300.0;
/// How far lines are painted over the road, how wide they are, and the gap between two pontoons, metres.
const PAINT_UP_M: f32 = 0.03;
const LINE_WIDE_M: f32 = 0.15;
const GAP_M: f32 = 0.4;
/// How thick columns and the truss's bars are, metres.
const COLUMN_M: f32 = 1.0;
/// The curb round a pontoon's top, wide and high, and what years of water have stained, from under the water to over it, metres.
const CURB_M: f32 = 0.35;
const STAINED_M: (f32, f32) = (-0.6, 0.35);
/// How wide a steel joint across the road is, and how far apart the bollards on a pontoon stand, metres.
const JOINT_M: f32 = 0.3;
const BOLLARDS_M: f32 = 18.0;
const BAR_M: f32 = 0.45;

/// A colour on a row of `data/ship/looks.ron`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Surface {
    pub look: String,
    pub colour: (u8, u8, u8),
}

/// What a face of a landmark is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Of {
    Concrete,
    Road,
    EdgeLine,
    MiddleLine,
    Steel,
    /// Concrete at the water, darkened and green.
    Stained,
    /// The posts and rails on the barriers, the joints across the road and the bollards: too fine to be drawn from afar.
    Fittings,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Surfaces {
    pub concrete: Surface,
    pub road: Surface,
    pub edge_line: Surface,
    pub middle_line: Surface,
    pub steel: Surface,
    pub stained: Surface,
    pub fittings: Surface,
}

impl Surfaces {
    pub fn of(&self, of: Of) -> &Surface {
        match of {
            Of::Concrete => &self.concrete,
            Of::Road => &self.road,
            Of::EdgeLine => &self.edge_line,
            Of::MiddleLine => &self.middle_line,
            Of::Steel => &self.steel,
            Of::Stained => &self.stained,
            Of::Fittings => &self.fittings,
        }
    }
}

/// What carries a part of a bridge's road. Heights are over the water, metres.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum Carries {
    /// Pairs of columns, down to `foot_m`.
    Piers { every_m: f32, foot_m: f32 },
    /// A steel truss along each edge, `high_m` over the road, on a pier at each end.
    Truss { high_m: f32, foot_m: f32 },
    /// Pontoons of `size_m` (long, wide, high) end to end, their tops `over_water_m` up. The road stands on them on pairs of
    /// columns; with `columns_every_m` 0 on walls.
    Pontoons { size_m: (f32, f32, f32), over_water_m: f32, columns_every_m: f32 },
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub long_m: f32,
    /// How high the road lies over the water where the part begins and where it ends.
    pub road_m: (f32, f32),
    pub on: Carries,
}

/// A bridge (`data/landmarks/<id>.ron`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bridge {
    pub id: String,
    pub name: String,
    /// The names of the map's roads it stands in place of.
    pub replaces: Vec<String>,
    /// Its two ends: latitude and longitude.
    pub line: ((f64, f64), (f64, f64)),
    pub deck_wide_m: f32,
    pub deck_thick_m: f32,
    pub barrier_m: (f32, f32),
    /// The steel rail on the barriers: how high over them, and a post every so many metres. (0, 0): none.
    pub rail_m: (f32, f32),
    pub parts: Vec<Part>,
    pub surfaces: Surfaces,
}

/// A bridge's line on a planet whose water lies `r` metres from its centre.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    from: DVec3,
    along: DVec3,
    left: DVec3,
    pub r: f64,
    pub long_m: f64,
}

impl Line {
    /// The spot `s` along, `t` to the left and `h` over the water.
    pub fn at(&self, s: f64, t: f64, h: f64) -> DVec3 {
        let turn = s / self.r;
        (self.from * crate::det_math::cos(turn) + self.along * crate::det_math::sin(turn)) * (self.r + h) + self.left * t
    }

    /// How far a spot, from the planet's centre, lies from it, metres.
    pub fn off(&self, p: DVec3) -> f64 {
        let (s, _) = self.find(p.normalize_or_zero());
        (p - self.at(s.clamp(0.0, self.long_m), 0.0, 0.0)).length()
    }

    /// Where a direction from the centre lies: metres along it and to its left.
    fn find(&self, d: DVec3) -> (f64, f64) {
        (d.dot(self.along) * self.r, d.dot(self.left) * self.r)
    }
}

impl Bridge {
    pub fn parse(text: &str) -> Result<Self, String> {
        let b: Bridge = ron::from_str(text).map_err(|e| e.to_string())?;
        let line = b.line(6_371_000.0);
        if !(line.long_m > 10.0 && line.long_m < 60_000.0) {
            return Err(format!("its ends are {:.0} m apart", line.long_m));
        }
        if b.parts.is_empty() || b.parts.iter().any(|p| !(p.long_m > 1.0)) || !(b.deck_wide_m > 1.0) || !(b.deck_thick_m > 0.1) {
            return Err("it needs parts over 1 m long and a deck".into());
        }
        if let Some(i) = (1..b.parts.len()).find(|i| (b.parts[*i].road_m.0 - b.parts[i - 1].road_m.1).abs() > 0.05) {
            return Err(format!("the road has a step where part {} begins", i + 1));
        }
        if b.rail_m.0 > 0.0 && b.rail_m.1 < 1.0 {
            return Err("the rail's posts stand 1 m apart at least".into());
        }
        let small = |c: &Carries| match *c {
            Carries::Piers { every_m, .. } => every_m < 3.0,
            Carries::Truss { high_m, .. } => high_m < 2.0,
            Carries::Pontoons { size_m, columns_every_m, .. } => size_m.0 < 5.0 || size_m.1 < 1.0 || columns_every_m != 0.0 && columns_every_m < 3.0,
        };
        if b.parts.iter().any(|p| small(&p.on)) {
            return Err("piers and columns stand 3 m apart at least, a truss is 2 m high, a pontoon 5 m long".into());
        }
        let before: f32 = b.parts[..b.parts.len() - 1].iter().map(|p| p.long_m).sum();
        if f64::from(before) >= line.long_m - 1.0 {
            return Err(format!("its parts are longer than its line of {:.0} m", line.long_m));
        }
        Ok(b)
    }

    pub fn line(&self, r: f64) -> Line {
        let (from, to) = (latlon_to_dir_f64(self.line.0 .0, self.line.0 .1), latlon_to_dir_f64(self.line.1 .0, self.line.1 .1));
        let along = (to - from * from.dot(to)).normalize_or_zero();
        let chord = (to - from).length();
        // The arc over a chord, to a tenth of a millimetre at 60 km.
        Line { from, along, left: from.cross(along), r, long_m: r * chord * (1.0 + chord * chord / 24.0) }
    }

    /// Its middle, a direction from the planet's centre.
    pub fn middle(&self) -> DVec3 {
        let l = self.line(1.0);
        l.at(l.long_m * 0.5, 0.0, 0.0)
    }

    /// Take the roads it stands in place of out of `region`.
    pub fn clear(&self, region: &mut OsmRegion) {
        let line = self.line(6_371_000.0);
        let (lat, lon) = (region.origin_lat, region.origin_lon);
        let on_it = |p: &(f32, f32)| {
            let (la, lo) = region_meters_to_latlon(lat, lon, p.0 as f64, p.1 as f64);
            let (s, t) = line.find(latlon_to_dir_f64(la, lo));
            t.abs() < ON_THE_LINE_M && s > -ON_THE_LINE_M && s < line.long_m + ON_THE_LINE_M
        };
        region.roads.retain(|r| {
            let named = r.bridge && r.name.as_deref().is_some_and(|n| self.replaces.iter().any(|x| x == n));
            !(named && r.points.iter().all(on_it))
        });
    }

    /// The bridge as offsets from the water at its middle, by what they are made of, on a planet whose water lies `r` metres from
    /// its centre; and that point.
    pub fn mesh(&self, r: f64) -> (DVec3, BTreeMap<Of, HouseMesh>) {
        let line = self.line(r);
        let mut k = Kit { line, anchor: line.at(line.long_m * 0.5, 0.0, 0.0), out: BTreeMap::new() };
        let mut s0 = 0.0f32;
        for (i, p) in self.parts.iter().enumerate() {
            let s1 = if i + 1 == self.parts.len() { line.long_m as f32 } else { s0 + p.long_m };
            let road = |s: f32| p.road_m.0 + (p.road_m.1 - p.road_m.0) * ((s - s0) / (s1 - s0));
            self.deck(&mut k, (s0, s1), &road);
            self.under(&mut k, (s0, s1), &road, p.on);
            s0 = s1;
        }
        (k.anchor, k.out)
    }

    /// The road with its barriers and lines.
    fn deck(&self, k: &mut Kit, (s0, s1): (f32, f32), road: &dyn Fn(f32) -> f32) {
        let half = self.deck_wide_m * 0.5;
        let (high, thick) = self.barrier_m;
        let n = ((s1 - s0) / PIECE_M).ceil().max(1.0);
        for i in 0..n as i32 {
            let s = (s0 + (s1 - s0) * i as f32 / n, s0 + (s1 - s0) * (i + 1) as f32 / n);
            let h = (road(s.0), road(s.1));
            let slab = |from: f32, to: f32| [(h.0 + from, h.0 + to), (h.1 + from, h.1 + to)];
            k.block((Of::Road, Of::Concrete), s, (-half, half), slab(-self.deck_thick_m, 0.0));
            for side in [-1.0f32, 1.0] {
                let t = (side * half, side * (half - thick));
                k.block((Of::Concrete, Of::Concrete), s, (t.0.min(t.1), t.0.max(t.1)), slab(0.0, high));
                // The edge line of the lane, and one of the two down the middle.
                k.strip(Of::EdgeLine, s, side * (half - thick - 1.2), h);
                k.strip(Of::MiddleLine, s, side * 0.18, h);
            }
        }
        self.rails(k, (s0, s1), road);
        k.joint(s0.max(JOINT_M), half - thick, road);
    }

    /// The rail on both barriers: a post every so often, and two rails along them.
    fn rails(&self, k: &mut Kit, (s0, s1): (f32, f32), road: &dyn Fn(f32) -> f32) {
        let (up, every) = self.rail_m;
        if up <= 0.0 {
            return;
        }
        let middle = self.deck_wide_m * 0.5 - self.barrier_m.1 * 0.5;
        // From one place to the next, `n` of them.
        let pieces = |n: f32| (0..n.max(1.0) as i32).map(move |i| (s0 + (s1 - s0) * i as f32 / n.max(1.0), s0 + (s1 - s0) * (i + 1) as f32 / n.max(1.0)));
        let over = |s: f32| road(s) + self.barrier_m.0;
        for t in [-middle, middle] {
            for s in pieces(((s1 - s0) / every).round()) {
                k.block((Of::Fittings, Of::Fittings), (s.0, s.0 + 0.1), (t - 0.05, t + 0.05), [(over(s.0), over(s.0) + up - 0.05); 2]);
            }
            for s in pieces(((s1 - s0) / PIECE_M).ceil()) {
                for at in [up * 0.5, up] {
                    k.block((Of::Fittings, Of::Fittings), s, (t - 0.035, t + 0.035), [(over(s.0) + at - 0.07, over(s.0) + at), (over(s.1) + at - 0.07, over(s.1) + at)]);
                }
            }
        }
    }

    /// What carries the road from `s0` to `s1`.
    fn under(&self, k: &mut Kit, (s0, s1): (f32, f32), road: &dyn Fn(f32) -> f32, on: Carries) {
        let half = self.deck_wide_m * 0.5;
        let below = |s: f32| road(s) - self.deck_thick_m;
        // A pair of columns at `s` under a beam across.
        let pair = |k: &mut Kit, s: f32, foot: f32| {
            let c = COLUMN_M * 0.5;
            let top = below(s);
            if top - foot < 0.3 {
                return;
            }
            let beam = (top - 1.0).max(foot);
            let both = |a: f32, b: f32| [(a, b), (a, b)];
            k.block((Of::Concrete, Of::Concrete), (s - c * 1.2, s + c * 1.2), (-half + 0.4, half - 0.4), both(beam, top));
            for t in [-half * 0.6, half * 0.6] {
                k.block((Of::Concrete, Of::Concrete), (s - c, s + c), (t - c, t + c), both(foot, beam));
            }
        };
        // `n` of them spread evenly, the first and last half a gap from the ends.
        let spread = |every: f32| {
            let n = ((s1 - s0) / every).round().max(1.0);
            (0..n as i32).map(move |i| s0 + (s1 - s0) * (i as f32 + 0.5) / n)
        };
        match on {
            Carries::Piers { every_m, foot_m } => spread(every_m).for_each(|s| pair(k, s, foot_m)),
            Carries::Truss { high_m, foot_m } => {
                pair(k, s0 + 1.0, foot_m);
                pair(k, s1 - 1.0, foot_m);
                // Bars between knots: one row at the road, one `high_m` over it, half a panel on.
                let n = ((s1 - s0) / high_m).round().max(2.0);
                let step = (s1 - s0) / n;
                let low = |i: f32| (s0 + step * i, road(s0 + step * i));
                let top = |i: f32| (s0 + step * (i + 0.5), road(s0 + step * (i + 0.5)) + high_m);
                for t in [-half - BAR_M, half + BAR_M] {
                    for i in 0..n as i32 {
                        let i = i as f32;
                        k.bar(t, low(i), low(i + 1.0));
                        k.bar(t, low(i), top(i));
                        k.bar(t, top(i), low(i + 1.0));
                        if i + 1.0 < n {
                            k.bar(t, top(i), top(i + 1.0));
                        }
                    }
                }
            }
            Carries::Pontoons { size_m: (long, wide, high), over_water_m, columns_every_m } => {
                let n = ((s1 - s0) / long).round().max(1.0);
                let each = (s1 - s0) / n;
                for i in 0..n as i32 {
                    let from = s0 + each * i as f32;
                    let level = (over_water_m - high, over_water_m);
                    let (s, half) = ((from + GAP_M * 0.5, from + each - GAP_M * 0.5), wide * 0.5);
                    k.block((Of::Concrete, Of::Concrete), s, (-half, half), [level, level]);
                    // What the water has stained, a finger proud; a curb along both edges; and bollards beside it.
                    k.block((Of::Stained, Of::Stained), (s.0 - 0.02, s.1 + 0.02), (-half - 0.02, half + 0.02), [STAINED_M; 2]);
                    for side in [-1.0f32, 1.0] {
                        let t = (side * half, side * (half - CURB_M));
                        k.block((Of::Concrete, Of::Concrete), s, (t.0.min(t.1), t.0.max(t.1)), [(over_water_m, over_water_m + CURB_M); 2]);
                        let posts = ((s.1 - s.0) / BOLLARDS_M).floor().max(1.0);
                        for j in 0..posts as i32 {
                            let (at, t) = (s.0 + (s.1 - s.0) * (j as f32 + 0.5) / posts, side * (half - CURB_M - 0.35));
                            k.block((Of::Fittings, Of::Fittings), (at - 0.2, at + 0.2), (t - 0.2, t + 0.2), [(over_water_m, over_water_m + 0.55); 2]);
                        }
                    }
                    if i > 0 {
                        k.joint(from, half.min(self.deck_wide_m * 0.5 - self.barrier_m.1), road);
                    }
                }
                if columns_every_m > 0.0 {
                    spread(columns_every_m).for_each(|s| pair(k, s, over_water_m));
                } else {
                    k.block((Of::Concrete, Of::Concrete), (s0, s1), (-half + 0.3, half - 0.3), [(over_water_m, below(s0)), (over_water_m, below(s1))]);
                }
            }
        }
    }
}

/// A spot of a bridge: along, to the left, over the water.
type Spot = (f32, f32, f32);

/// A bridge being built.
struct Kit {
    line: Line,
    anchor: DVec3,
    out: BTreeMap<Of, HouseMesh>,
}

impl Kit {
    /// A flat piece, its corners counter-clockwise from outside, `uv` in metres.
    fn face(&mut self, of: Of, corners: [Spot; 4], uv: [Vec2; 4]) {
        let p = corners.map(|c| self.line.at(c.0 as f64, c.1 as f64, c.2 as f64) - self.anchor);
        let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero().as_vec3().to_array();
        let m = self.out.entry(of).or_default();
        let n = m.vertices.len() as u32;
        m.vertices.extend((0..4).map(|i| Vertex { position: p[i].as_vec3().to_array(), normal, uv: uv[i].to_array() }));
        m.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }

    /// A body of six faces: its lower four corners and its upper four, each counter-clockwise from above, beginning at the right
    /// of its start. `of.0` is its top.
    fn body(&mut self, of: (Of, Of), c: [Spot; 8]) {
        let flat = |p: Spot| Vec2::new(p.0, p.1);
        let side = |p: Spot| Vec2::new(p.0, p.2);
        let end = |p: Spot| Vec2::new(p.1, p.2);
        let mut put = |of: Of, i: [usize; 4], uv: &dyn Fn(Spot) -> Vec2| self.face(of, i.map(|i| c[i]), i.map(|i| uv(c[i])));
        put(of.0, [4, 5, 6, 7], &flat);
        put(of.1, [3, 2, 1, 0], &flat);
        put(of.1, [0, 1, 5, 4], &side);
        put(of.1, [2, 3, 7, 6], &side);
        put(of.1, [3, 0, 4, 7], &end);
        put(of.1, [1, 2, 6, 5], &end);
    }

    /// A block from `s.0` to `s.1` and `t.0` to `t.1`; `h` its foot and head where it begins and where it ends.
    fn block(&mut self, of: (Of, Of), s: (f32, f32), t: (f32, f32), h: [(f32, f32); 2]) {
        let ring = |a: f32, b: f32| [(s.0, t.0, a), (s.1, t.0, b), (s.1, t.1, b), (s.0, t.1, a)];
        let (low, high) = (ring(h[0].0, h[1].0), ring(h[0].1, h[1].1));
        self.body(of, [low[0], low[1], low[2], low[3], high[0], high[1], high[2], high[3]]);
    }

    /// A line painted on the road at `t`; `h` is the road's height where it begins and ends.
    fn strip(&mut self, of: Of, s: (f32, f32), t: f32, h: (f32, f32)) {
        let (a, b) = (t - LINE_WIDE_M * 0.5, t + LINE_WIDE_M * 0.5);
        let c = [(s.0, a, h.0 + PAINT_UP_M), (s.1, a, h.1 + PAINT_UP_M), (s.1, b, h.1 + PAINT_UP_M), (s.0, b, h.0 + PAINT_UP_M)];
        self.face(of, c, c.map(|p| Vec2::new(p.0, p.1)));
    }

    /// A steel joint across the road at `s`, `half` metres to both sides.
    fn joint(&mut self, s: f32, half: f32, road: &dyn Fn(f32) -> f32) {
        let (a, b) = (s - JOINT_M * 0.5, s + JOINT_M * 0.5);
        // Over the lines painted on the road.
        let up = 1.5 * PAINT_UP_M;
        let c = [(a, -half, road(a) + up), (b, -half, road(b) + up), (b, half, road(b) + up), (a, half, road(a) + up)];
        self.face(Of::Fittings, c, c.map(|p| Vec2::new(p.0, p.1)));
    }

    /// A steel bar at `t` between two knots (along, over the water), the first the nearer to the start.
    fn bar(&mut self, t: f32, a: (f32, f32), b: (f32, f32)) {
        let half = BAR_M * 0.5;
        let along = Vec2::new(b.0 - a.0, b.1 - a.1).normalize_or(Vec2::X);
        let n = along.perp() * half;
        let ring = |up: f32| {
            let (p, q) = ((a.0 + n.x * up, a.1 + n.y * up), (b.0 + n.x * up, b.1 + n.y * up));
            [(p.0, t - half, p.1), (q.0, t - half, q.1), (q.0, t + half, q.1), (p.0, t + half, p.1)]
        };
        let (low, high) = (ring(-1.0), ring(1.0));
        self.body((Of::Steel, Of::Steel), [low[0], low[1], low[2], low[3], high[0], high[1], high[2], high[3]]);
    }
}

/// Every landmark of `data/landmarks`, by file name. One that does not read is left out, with why in the log.
pub fn load(data_dir: &Path) -> Vec<Bridge> {
    let Ok(dir) = std::fs::read_dir(data_dir.join(LANDMARKS_DIR)) else { return Vec::new() };
    let mut files: Vec<_> = dir.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "ron")).collect();
    files.sort();
    let read = |p: &std::path::PathBuf| std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|t| Bridge::parse(&t));
    let mut out = Vec::new();
    for p in &files {
        match read(p) {
            Ok(b) => out.push(b),
            Err(e) => log::warn!("[Landmarks] {}: left out: {e}", p.display()),
        }
    }
    out
}

#[cfg(test)]
#[path = "landmarks_tests.rs"]
mod tests;
