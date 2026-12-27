//! A TOWN LAID FLAT (2026-12-26, docs/design/towns-on-earth.md section 4): its triangles, water, islands and streets from the
//! installed map packs, as flat shapes in metres east and north of the town's middle. A town hall lays it in its floor
//! (src/engine/town_halls.rs); nothing here knows of a floor, a scale or a colour, so that a page can draw the same map.
//!
//! The plane is the one that touches the planet at the town's middle, seen from its centre: every great circle is a straight
//! line in it, so a triangle's sides are straight and the clipper's cuts meet them exactly. A few kilometres from the middle
//! it is true to a part in a million.
//!
//! It is made once, off the frame: some thousand street pieces from a dozen tiles.

use crate::map_ground::MapSet;
use crate::map_pack::WaterRingKind;
use crate::map_tiles::{ancestor_at, clip_polyline, clip_ring, descendants_at, e7_to_dir, tile_containing_dir};
use crate::planet_chunks::{patch_corners, PatchId};
use crate::towns::Town;
use glam::DVec3;

/// The planet's radius the map packs reckon with, metres.
const R: f64 = 6_371_000.0;
/// How deep the thin lines cut the town's triangles, and the one you stand on is told: sides of about 430 m.
pub const LINES_DEPTH: u8 = 14;
/// How wide each is on the ground, metres: wide enough to be seen at a thousandth of the size, so no true widths.
const MAIN_M: f64 = 30.0;
const STREET_M: f64 = 13.0;
const LINE_M: f64 = 5.0;
const BORDER_M: f64 = 30.0;
/// How wide the glowing edge of the triangle you stand on is, as a share of the way to its middle.
const LIT_SHARE: f64 = 0.2;
/// The least important street drawn (`osm_region::road_full_width_m`): tertiary and residential. No driveways, no paths.
const LEAST_STREET: u8 = 3;
const LEAST_MAIN: u8 = 2;

/// What a shape of the map is, in the order they lie on each other, the lowest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    Land,
    Water,
    Island,
    Street,
    Main,
    Line,
    Border,
}

/// Flat triangles, counter-clockwise from above with east to the right and north up.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    pub points: Vec<(f32, f32)>,
    pub triangles: Vec<u32>,
}

/// A town laid flat.
#[derive(Clone, Debug)]
pub struct TownMap {
    pub id: String,
    /// The middle of its triangles, from the planet's centre.
    pub middle: DVec3,
    /// From there to the farthest corner, metres.
    pub reach_m: f32,
    pub layers: Vec<(Layer, Shape)>,
    plane: Plane,
}

/// The plane touching the planet at `up`.
#[derive(Clone, Copy, Debug)]
struct Plane {
    up: DVec3,
    east: DVec3,
    north: DVec3,
}

impl Plane {
    fn at(up: DVec3) -> Self {
        let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
        Plane { up, east, north: up.cross(east) }
    }

    fn to(&self, p: DVec3) -> (f64, f64) {
        let d = p.dot(self.up).max(1e-9);
        (R * p.dot(self.east) / d, R * p.dot(self.north) / d)
    }
}

impl Shape {
    fn quad(&mut self, q: [(f64, f64); 4]) {
        let n = self.points.len() as u32;
        self.points.extend(q.iter().map(|p| (p.0 as f32, p.1 as f32)));
        self.triangles.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }

    /// A strip `wide` metres across from `a` to `b`, and a little past both so that the next one meets it at a bend.
    fn strip(&mut self, a: (f64, f64), b: (f64, f64), wide: f64) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = (dx * dx + dy * dy).sqrt();
        if long < 0.05 {
            return;
        }
        let (h, past) = (wide * 0.5 / long, wide * 0.25 / long);
        let (a, b) = ((a.0 - dx * past, a.1 - dy * past), (b.0 + dx * past, b.1 + dy * past));
        let (nx, ny) = (-dy * h, dx * h);
        self.quad([(a.0 - nx, a.1 - ny), (b.0 - nx, b.1 - ny), (b.0 + nx, b.1 + ny), (a.0 + nx, a.1 + ny)]);
    }

    /// The inside of a ring, in level strips between its corners' heights. A ring the clipper cut may run back and forth along
    /// a tile's side with nothing between (`map_tiles::clip_ring`), which cutting off ears cannot take and this does not mind.
    fn fill(&mut self, ring: &[(f64, f64)]) {
        let mut ys: Vec<f64> = ring.iter().map(|p| p.1).collect();
        ys.sort_by(f64::total_cmp);
        ys.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        for y in ys.windows(2) {
            let (lo, hi, mid) = (y[0], y[1], (y[0] + y[1]) * 0.5);
            let mut sides: Vec<(f64, f64)> = Vec::new();
            for (i, a) in ring.iter().enumerate() {
                let b = ring[(i + 1) % ring.len()];
                if (a.1 > mid) != (b.1 > mid) {
                    let x = |y: f64| a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    sides.push((x(lo), x(hi)));
                }
            }
            sides.sort_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
            for s in sides.chunks_exact(2) {
                if s[1].0 + s[1].1 - s[0].0 - s[0].1 > 1e-3 {
                    self.quad([(s[0].0, lo), (s[1].0, lo), (s[1].1, hi), (s[0].1, hi)]);
                }
            }
        }
    }

    /// How much ground it covers, square metres (what lies on itself counted twice).
    pub fn area(&self) -> f64 {
        let at = |i: u32| self.points[i as usize];
        let one = |t: &[u32]| {
            let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
            (f64::from(b.0 - a.0) * f64::from(c.1 - a.1) - f64::from(c.0 - a.0) * f64::from(b.1 - a.1)) * 0.5
        };
        self.triangles.chunks_exact(3).map(one).sum()
    }
}

/// The triangle of the planet the thin lines draw that holds `dir`.
pub fn small_triangle(dir: DVec3) -> PatchId {
    tile_containing_dir(dir, LINES_DEPTH)
}

impl TownMap {
    /// Lay `town` flat. None while it has no triangle, or no installed pack holds any of them.
    pub fn of(set: &MapSet, town: &Town) -> Option<Self> {
        let patches = town.patches();
        let corners: Vec<DVec3> = patches.iter().flat_map(patch_corners).collect();
        let middle = corners.iter().copied().sum::<DVec3>().try_normalize()?;
        let plane = Plane::at(middle);
        let flat = |ds: &[DVec3]| -> Vec<(f64, f64)> { ds.iter().map(|d| plane.to(*d)).collect() };
        let reach_m = flat(&corners).iter().map(|p| (p.0 * p.0 + p.1 * p.1).sqrt()).fold(0.0, f64::max) as f32;
        let (mut land, mut water, mut island) = (Shape::default(), Shape::default(), Shape::default());
        let (mut street, mut main, mut line, mut border) = (Shape::default(), Shape::default(), Shape::default(), Shape::default());
        let finest = set.levels.finest();
        let mut found = false;
        for t in &patches {
            land.fill(&flat(&patch_corners(t)));
            // The tiles the packs keep their shapes in: those in the triangle, or the one it lies in, cut to it.
            let whole = t.depth <= finest;
            let tiles = if whole { descendants_at(*t, finest) } else { ancestor_at(*t, finest).into_iter().collect() };
            for tile in tiles {
                let Some(pack) = set.pack_with(&tile) else { continue };
                found = true;
                for r in pack.water(tile.path).unwrap_or_default() {
                    let ds: Vec<DVec3> = r.points.iter().map(|p| e7_to_dir(p.0, p.1)).collect();
                    let ds = if whole { ds } else { clip_ring(t, &ds).map(|c| c.points).unwrap_or_default() };
                    // An island lies on whatever water is round it. (A lake on an island is not drawn; no town has one yet.)
                    let on = if matches!(r.kind, WaterRingKind::Island) { &mut island } else { &mut water };
                    on.fill(&flat(&ds));
                }
                for w in pack.ways(tile.path).unwrap_or_default().iter().filter(|w| w.class <= LEAST_STREET && !w.tunnel) {
                    let ds: Vec<DVec3> = w.points.iter().map(|p| e7_to_dir(p.0, p.1)).collect();
                    let pieces = if whole { vec![ds] } else { clip_polyline(t, &ds).into_iter().map(|c| c.points).collect() };
                    let (on, wide) = if w.class <= LEAST_MAIN { (&mut main, MAIN_M) } else { (&mut street, STREET_M) };
                    for piece in &pieces {
                        flat(piece).windows(2).for_each(|s| on.strip(s[0], s[1], wide));
                    }
                }
            }
            for small in descendants_at(*t, t.depth.max(LINES_DEPTH)) {
                let c = patch_corners(&small);
                let centre = (c[0] + c[1] + c[2]).normalize();
                for k in 0..3 {
                    let (a, b) = (c[k], c[(k + 1) % 3]);
                    let over = (a + b) * 0.5;
                    let outside = !town.holds((over + (over - centre) * 0.02).normalize());
                    let (on, wide) = if outside { (&mut border, BORDER_M) } else { (&mut line, LINE_M) };
                    on.strip(plane.to(a), plane.to(b), wide);
                }
            }
        }
        let layers = vec![
            (Layer::Land, land),
            (Layer::Water, water),
            (Layer::Island, island),
            (Layer::Street, street),
            (Layer::Main, main),
            (Layer::Line, line),
            (Layer::Border, border),
        ];
        found.then(|| TownMap { id: town.id.clone(), middle, reach_m, layers, plane })
    }

    /// Where the place `dir` lies on the map, metres east and north of its middle.
    pub fn at(&self, dir: DVec3) -> (f32, f32) {
        let p = self.plane.to(dir);
        (p.0 as f32, p.1 as f32)
    }

    /// The edge of the triangle `t` as it glows when you stand on it: a band along its sides, inside it, so that its streets and
    /// its shore stay to be seen.
    pub fn lit(&self, t: &PatchId) -> Shape {
        let c = patch_corners(t).map(|d| self.plane.to(d));
        let m = ((c[0].0 + c[1].0 + c[2].0) / 3.0, (c[0].1 + c[1].1 + c[2].1) / 3.0);
        let inner = c.map(|p| (p.0 + (m.0 - p.0) * LIT_SHARE, p.1 + (m.1 - p.1) * LIT_SHARE));
        let mut out = Shape::default();
        (0..3).for_each(|k| out.quad([c[k], c[(k + 1) % 3], inner[(k + 1) % 3], inner[k]]));
        out
    }
}

#[cfg(test)]
#[path = "town_map_tests.rs"]
mod tests;
