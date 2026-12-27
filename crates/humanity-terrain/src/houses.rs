//! HOUSES FROM THEIR FOOTPRINTS (2026-12-26, docs/design/whole-earth-maps.md, "Rung 8 in detail"): what the map knows of a
//! building, its outline and now and then a height, becomes a house with a pitched roof, siding, windows by storey and a door.
//! How houses look is data, one file a region (`data/buildings/`, `Style`).
//!
//! NOBODY'S REAL HOUSE. A house's look comes from its outline and from chance, dealt by where it stands (`house_id`), so it is
//! the same on every computer and every day, and neighbours differ. No photograph and no record of a real house goes into it.
//!
//! HOW. A home's outline nearly always has square corners (97 of 100 round Silverdale). It is turned so that its walls run
//! along two axes, and covered with the largest rectangles that fit in it, the largest first; each gets a roof with its ridge
//! along its longer side. Where two roofs run into each other the higher hides the lower, as on a real house with wings. An
//! outline with other corners gets a roof of one point if it bulges everywhere, and a flat one if not.
//!
//! TWO LAYERS. `far`: walls, roofs and a few lit windows, about as many triangles as the boxes it replaces, drawn as far as the
//! map's buildings are. `near`: the other windows, their frames, doors, eaves and gutters, laid on the first a finger's breadth
//! proud, for the houses round you. Nothing of `far` goes when `near` comes, so no house changes shape as you walk up to it.
//!
//! A house here is in metres of its own: x and y on the ground, z up from the ground at its door.

use crate::map_tiles::{e7_to_dir, tile_containing_dir};
use crate::osm_region::triangulate_ring;
use crate::planet_chunks::PatchId;
use glam::{Vec2, Vec3};
use serde::Deserialize;
use std::path::Path;

/// Where the regions' files are, under `data/`.
pub const STYLES_DIR: &str = "buildings";
/// The triangles a house is named by: sides of 6.7 m, so that one stands in each.
pub const HOUSE_DEPTH: u8 = 20;
/// Corners nearer than this to a line are on it, and a wall shorter is none, metres.
const LEAST_WALL_M: f32 = 0.25;
/// Walls whose lines lie nearer to each other are in one line, metres.
const ONE_LINE_M: f32 = 0.5;
/// An outline with more lines than this each way is too odd for the rectangles.
const MOST_LINES: usize = 14;
/// How thick a roof's edge is, and how far frames and panes stand out from a wall, metres.
const EDGE_M: f32 = 0.18;
const FRAME_OUT_M: f32 = 0.02;
const PANE_OUT_M: f32 = 0.035;
/// How high the floor lies over the ground, metres.
const FLOOR_UP_M: f32 = 0.2;

/// A colour houses are painted in.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Paint {
    /// A row of `data/ship/looks.ron`.
    pub look: String,
    pub colour: (u8, u8, u8),
    /// How often it is dealt beside the others.
    pub weight: f32,
}

/// How the houses of a region look (`data/buildings/<region>.ron`, where every number is explained).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Style {
    pub name: String,
    pub walls: Vec<Paint>,
    pub roofs: Vec<Paint>,
    pub trims: Vec<Paint>,
    pub doors: Vec<Paint>,
    pub big_walls: Vec<Paint>,
    pub big_roofs: Vec<Paint>,
    pub home_m2: (f32, f32),
    pub storey_m: f32,
    pub two_storeys: f32,
    pub two_from_m2: f32,
    pub hipped: f32,
    pub pitch: (f32, f32),
    pub eaves_m: f32,
    pub rake_m: f32,
    pub bay_m: (f32, f32),
    pub window_wide_m: (f32, f32),
    pub window_high_m: (f32, f32),
    pub sill_m: f32,
    pub windows: f32,
    pub frame_m: f32,
    pub door_m: (f32, f32),
    pub garage_from_m2: f32,
    pub garages: f32,
    pub garage_m: (f32, f32),
    pub lit: f32,
    pub lit_far: u8,
    pub lit_colour: (u8, u8, u8),
    pub lit_strength: f32,
    pub big_storey_m: f32,
    pub big_bay_m: f32,
    pub big_window_m: (f32, f32),
}

/// What a face of a house wears: which of the style's colours, or glass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Wears {
    Wall(u8),
    Roof(u8),
    Trim(u8),
    Door(u8),
    BigWall(u8),
    BigRoof(u8),
    Pane,
    /// A window that is lit at night.
    Lit,
}

impl Style {
    pub fn parse(text: &str) -> Result<Self, String> {
        let s: Style = ron::from_str(text).map_err(|e| e.to_string())?;
        let paints = [&s.walls, &s.roofs, &s.trims, &s.doors, &s.big_walls, &s.big_roofs];
        if paints.iter().any(|p| p.is_empty() || p.len() > 64 || p.iter().any(|c| !(c.weight > 0.0))) {
            return Err("every list of colours needs one at least, 64 at most, each with a weight over 0".into());
        }
        let sizes = [s.home_m2.0, s.storey_m, s.bay_m.0, s.window_wide_m.0, s.window_high_m.0, s.big_storey_m, s.big_bay_m, s.door_m.0, s.door_m.1];
        if sizes.iter().any(|m| !(*m > 0.2)) || !(0.0..=1.5).contains(&s.pitch.1) || s.pitch.0 < 0.0 {
            return Err("a storey, a bay, a window and a door are larger than 0.2 m, and a pitch is 0 to 1.5".into());
        }
        Ok(s)
    }

    /// The region's file. There is one yet; the second brings the rule for which stands where.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let p = data_dir.join(STYLES_DIR).join("pacific_northwest.ron");
        std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| Self::parse(&t)).map_err(|e| format!("{}: {e}", p.display()))
    }

    /// The colour a face wears, None for glass.
    pub fn paint(&self, w: Wears) -> Option<&Paint> {
        match w {
            Wears::Wall(i) => self.walls.get(i as usize),
            Wears::Roof(i) => self.roofs.get(i as usize),
            Wears::Trim(i) => self.trims.get(i as usize),
            Wears::Door(i) => self.doors.get(i as usize),
            Wears::BigWall(i) => self.big_walls.get(i as usize),
            Wears::BigRoof(i) => self.big_roofs.get(i as usize),
            Wears::Pane | Wears::Lit => None,
        }
    }
}

/// THE NAME OF A HOUSE: the triangle of the planet, `HOUSE_DEPTH` splits down, that holds the middle of its outline. It comes
/// from the map's own numbers alone, so it is the same whoever works it out, and a person's own game can keep by it what they
/// make of a house. `ring_e7` is the outline in ten-millionths of a degree.
pub fn house_id(ring_e7: &[(i32, i32)]) -> PatchId {
    let n = ring_e7.len().max(1) as i64;
    let sum = ring_e7.iter().fold((0i64, 0i64), |s, p| (s.0 + i64::from(p.0), s.1 + i64::from(p.1)));
    tile_containing_dir(e7_to_dir((sum.0 / n) as i32, (sum.1 / n) as i32), HOUSE_DEPTH)
}

/// Chance that falls the same every time for one house.
struct Dice(u64);

impl Dice {
    fn of(id: PatchId) -> Self {
        Dice(id.path ^ (u64::from(id.face) << 56))
    }

    /// 0 to 1, 1 left out (splitmix64).
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    fn between(&mut self, (a, b): (f32, f32)) -> f32 {
        a + (b - a) * self.roll()
    }

    fn deal(&mut self, paints: &[Paint]) -> u8 {
        let mut left = self.roll() * paints.iter().map(|p| p.weight).sum::<f32>();
        for (i, p) in paints.iter().enumerate() {
            left -= p.weight;
            if left < 0.0 {
                return i as u8;
            }
        }
        (paints.len() - 1) as u8
    }
}

/// A flat piece of a house, counter-clockwise from outside. A triangle has its third corner twice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub wears: Wears,
    pub corners: [Vec3; 4],
    /// Metres along it and up it.
    pub uv: [Vec2; 4],
}

impl Face {
    pub fn is_triangle(&self) -> bool {
        self.corners[2] == self.corners[3]
    }

    pub fn normal(&self) -> Vec3 {
        let [a, b, c, _] = self.corners;
        (b - a).cross(c - a).normalize_or_zero()
    }
}

/// A house, in its own metres round `corner`, the first of the ring it was built from.
#[derive(Clone, Debug, Default)]
pub struct House {
    pub corner: Vec2,
    pub far: Vec<Face>,
    pub near: Vec<Face>,
}

/// What the map knows of a building.
#[derive(Clone, Copy, Debug)]
pub struct Outline<'a> {
    pub id: PatchId,
    /// Metres east and north, either way round.
    pub ring: &'a [(f32, f32)],
    /// 0 when the map does not say.
    pub height_m: f32,
    pub levels: u8,
    /// How far under the ground at its door the walls go, metres.
    pub foot_m: f32,
}

/// An outline turned so that its longest wall runs along x, its inside to the left of each wall.
struct Plan {
    corner: Vec2,
    along: Vec2,
    ring: Vec<Vec2>,
    square: bool,
}

fn area(ring: &[Vec2]) -> f32 {
    (0..ring.len()).map(|i| ring[i].perp_dot(ring[(i + 1) % ring.len()])).sum::<f32>() * 0.5
}

/// `ring` without corners on a straight wall and without walls shorter than `LEAST_WALL_M`.
fn cleaned(mut ring: Vec<Vec2>) -> Vec<Vec2> {
    let mut i = 0;
    let mut kept = 0;
    while ring.len() > 3 && kept < ring.len() {
        let n = ring.len();
        i %= n;
        let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
        let (u, v) = (b - a, c - b);
        let long = u.length() * v.length();
        if u.length() < LEAST_WALL_M || u.perp_dot(v).abs() < 0.09 * long && u.dot(v) > 0.0 {
            ring.remove(i);
            kept = 0;
        } else {
            i += 1;
            kept += 1;
        }
    }
    ring
}

/// The values of `of` with those closer than `ONE_LINE_M` made one.
fn lines(of: &[f32]) -> Vec<f32> {
    let mut sorted = of.to_vec();
    sorted.sort_by(f32::total_cmp);
    let mut groups: Vec<Vec<f32>> = Vec::new();
    for v in sorted {
        match groups.last_mut().filter(|g| v - g[0] < ONE_LINE_M) {
            Some(g) => g.push(v),
            None => groups.push(vec![v]),
        }
    }
    groups.iter().map(|g| g.iter().sum::<f32>() / g.len() as f32).collect()
}

fn nearest(lines: &[f32], v: f32) -> f32 {
    lines.iter().copied().min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs())).unwrap_or(v)
}

impl Plan {
    fn of(ring: &[(f32, f32)]) -> Option<Self> {
        let corner = Vec2::from(*ring.first()?);
        let mut r: Vec<Vec2> = ring.iter().map(|p| Vec2::from(*p) - corner).collect();
        if area(&r) < 0.0 {
            r.reverse();
        }
        let r = cleaned(r);
        if r.len() < 3 || area(&r) < 2.0 {
            return None;
        }
        let wall = |r: &[Vec2], i: usize| r[(i + 1) % r.len()] - r[i];
        let longest = (0..r.len()).map(|i| wall(&r, i)).max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))?;
        let along = longest.normalize_or(Vec2::X);
        let ring: Vec<Vec2> = r.iter().map(|p| Vec2::new(along.dot(*p), along.perp_dot(*p))).collect();
        match Self::squared(&ring) {
            Some(ring) => Some(Plan { corner, along, ring, square: true }),
            None => Some(Plan { corner, along, ring, square: false }),
        }
    }

    /// The outline with every wall along one of the axes, when each nearly is and they take turns.
    fn squared(ring: &[Vec2]) -> Option<Vec<Vec2>> {
        let n = ring.len();
        if n % 2 != 0 {
            return None;
        }
        let level = |i: usize| {
            let w = ring[(i + 1) % n] - ring[i];
            let off = w.x.abs().min(w.y.abs());
            (off < 0.35 + 0.05 * w.length()).then_some(w.x.abs() > w.y.abs())
        };
        let runs: Vec<bool> = (0..n).map(level).collect::<Option<_>>()?;
        if (0..n).any(|i| runs[i] == runs[(i + 1) % n]) {
            return None;
        }
        // Where each wall's line lies: its y if it is level, else its x.
        let at = |i: usize| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            if runs[i] { (a.y + b.y) * 0.5 } else { (a.x + b.x) * 0.5 }
        };
        let of = |way: bool| lines(&(0..n).filter(|i| runs[*i] == way).map(at).collect::<Vec<_>>());
        let (ys, xs) = (of(true), of(false));
        let corner = |i: usize| {
            let (before, after) = ((i + n - 1) % n, i);
            let (level, plumb) = if runs[after] { (after, before) } else { (before, after) };
            Vec2::new(nearest(&xs, at(plumb)), nearest(&ys, at(level)))
        };
        let out = cleaned((0..n).map(corner).collect());
        (out.len() >= 4 && area(&out) > 2.0).then_some(out)
    }

    fn holds(&self, p: Vec2) -> bool {
        let n = self.ring.len();
        (0..n).fold(false, |inside, i| {
            let (a, b) = (self.ring[i], self.ring[(i + 1) % n]);
            inside != ((a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y))
        })
    }

    /// Whether it bulges at every corner.
    fn bulges(&self) -> bool {
        let n = self.ring.len();
        (0..n).all(|i| {
            let (a, b, c) = (self.ring[i], self.ring[(i + 1) % n], self.ring[(i + 2) % n]);
            (b - a).perp_dot(c - b) > 0.0
        })
    }

    /// The largest rectangles that fit in it, the one that covers the most first, until all of it is covered; of two that cover
    /// as much, the larger, so that a wing's roof runs on into the house's. Empty when it is not square or has too many walls.
    fn rectangles(&self) -> Vec<(Vec2, Vec2)> {
        let of = |f: fn(&Vec2) -> f32| {
            let mut v: Vec<f32> = self.ring.iter().map(f).collect();
            v.sort_by(f32::total_cmp);
            v.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
            v
        };
        let (xs, ys) = (of(|p| p.x), of(|p| p.y));
        let (nx, ny) = (xs.len() - 1, ys.len() - 1);
        if !self.square || nx.max(ny) >= MOST_LINES {
            return Vec::new();
        }
        let cell = |i: usize, j: usize| (xs[i + 1] - xs[i]) * (ys[j + 1] - ys[j]);
        let inside: Vec<Vec<bool>> =
            (0..nx).map(|i| (0..ny).map(|j| self.holds(Vec2::new((xs[i] + xs[i + 1]) * 0.5, (ys[j] + ys[j + 1]) * 0.5))).collect()).collect();
        let mut bare: Vec<Vec<f32>> = (0..nx).map(|i| (0..ny).map(|j| if inside[i][j] { cell(i, j) } else { 0.0 }).collect()).collect();
        let mut out = Vec::new();
        while out.len() < 16 {
            let mut best = (0.0f32, 0.0f32, [0usize; 4]);
            for i in 0..nx {
                for j in 0..ny {
                    // Grow to the right, and up as far as every column so far allows.
                    let mut top = ny;
                    let mut gain = vec![0.0f32; ny + 1];
                    for (k, column) in inside.iter().enumerate().skip(i) {
                        top = (j..top).find(|r| !column[*r]).unwrap_or(top);
                        if top == j {
                            break;
                        }
                        let mut sum = 0.0;
                        for r in j..top {
                            sum += bare[k][r];
                            gain[r + 1] += sum;
                            let whole = (xs[k + 1] - xs[i]) * (ys[r + 1] - ys[j]);
                            let more = gain[r + 1] - best.0;
                            if more > 1e-3 || more > -1e-3 && whole > best.1 {
                                best = (gain[r + 1], whole, [i, j, k + 1, r + 1]);
                            }
                        }
                    }
                }
            }
            let (gain, _, [i, j, k, r]) = best;
            if gain < 0.05 {
                break;
            }
            bare[i..k].iter_mut().for_each(|c| c[j..r].fill(0.0));
            out.push((Vec2::new(xs[i], ys[j]), Vec2::new(xs[k], ys[r])));
        }
        out
    }
}

/// A house being built: its plan and what is laid on it so far.
struct Build {
    along: Vec2,
    far: Vec<Face>,
    near: Vec<Face>,
}

/// A wall seen from outside: from its left end `a` along `dir`, `long` metres.
#[derive(Clone, Copy)]
struct Wall {
    a: Vec2,
    dir: Vec2,
    long: f32,
}

impl Build {
    /// A spot of the plan turned back to east and north.
    fn turned(&self, p: Vec3) -> Vec3 {
        let q = self.along * p.x + self.along.perp() * p.y;
        q.extend(p.z)
    }

    fn face(&self, wears: Wears, corners: [Vec3; 4], uv: [Vec2; 4]) -> Face {
        Face { wears, corners: corners.map(|p| self.turned(p)), uv }
    }

    /// A rectangle on `wall`, `out` metres proud of it: from `x0` to `x1` along it and `z0` to `z1` up it.
    fn on_wall(&self, wears: Wears, wall: Wall, (x0, x1): (f32, f32), (z0, z1): (f32, f32), out: f32) -> Face {
        let off = -wall.dir.perp() * out;
        let at = |x: f32, z: f32| (wall.a + wall.dir * x + off).extend(z);
        let uv = |x: f32, z: f32| Vec2::new(x, z);
        self.face(wears, [at(x0, z0), at(x1, z0), at(x1, z1), at(x0, z1)], [uv(x0, z0), uv(x1, z0), uv(x1, z1), uv(x0, z1)])
    }

    /// Something framed on a wall: the frame and what is in it.
    fn framed(&self, wears: Wears, trim: Wears, wall: Wall, x: (f32, f32), z: (f32, f32), frame: f32) -> [Face; 2] {
        // A door's frame goes no lower than the door.
        let under = if matches!(wears, Wears::Pane | Wears::Lit) { frame } else { 0.0 };
        [
            self.on_wall(trim, wall, (x.0 - frame, x.1 + frame), (z.0 - under, z.1 + frame), FRAME_OUT_M),
            self.on_wall(wears, wall, x, z, PANE_OUT_M),
        ]
    }

    /// The roof over a rectangle of the plan whose eaves lie `eaves` up: `pitch` up for each metre in, running `over.0` out at
    /// its eaves and `over.1` at its gables; a hip has eaves all round.
    #[allow(clippy::too_many_arguments)]
    fn roof(&mut self, (lo, hi): (Vec2, Vec2), eaves: f32, pitch: f32, hip: bool, turn: bool, over: (f32, f32), roof: Wears, wall: Wears, trim: Wears) {
        let (mid, size) = ((lo + hi) * 0.5, hi - lo);
        // Along the ridge and across it, turned a quarter where the ridge runs along y.
        let along_y = if (size.x - size.y).abs() < 0.15 * size.max_element() { turn } else { size.y > size.x };
        let (a, h) = if along_y { (size.y * 0.5, size.x * 0.5) } else { (size.x * 0.5, size.y * 0.5) };
        let at = |s: f32, t: f32, z: f32| if along_y { Vec3::new(mid.x - t, mid.y + s, z) } else { Vec3::new(mid.x + s, mid.y + t, z) };
        let from = if along_y { mid.y } else { mid.x };
        let hip = hip && a >= h;
        let (e, r) = (over.0, if hip { over.0 } else { over.1 });
        let (low, high) = (eaves - pitch * e, eaves + pitch * h);
        // Half the ridge, and how long a slope is.
        let g = if hip { a - h } else { a + r };
        let slant = Vec2::new(h + e, high - low).length();
        for s in [1.0f32, -1.0] {
            let p = |x: f32, t: f32, z: f32| at(x * s, t * s, z);
            let u = |x: f32| from + x * s;
            let slope = [p(-a - r, -h - e, low), p(a + r, -h - e, low), p(g, 0.0, high), p(-g, 0.0, high)];
            let uv = [Vec2::new(u(-a - r), 0.0), Vec2::new(u(a + r), 0.0), Vec2::new(u(g), slant), Vec2::new(u(-g), slant)];
            let down = Vec3::Z * EDGE_M;
            let under = |c: [Vec3; 4]| [c[1] - down, c[0] - down, c[3] - down, c[2] - down];
            let edge = |c: [Vec3; 4]| [c[0] - down, c[1] - down, c[1], c[0]];
            let strip = |long: f32| [Vec2::ZERO, Vec2::new(long, 0.0), Vec2::new(long, EDGE_M), Vec2::new(0.0, EDGE_M)];
            self.far.push(self.face(roof, slope, uv));
            self.near.push(self.face(trim, under(slope), uv));
            self.near.push(self.face(trim, edge(slope), strip(2.0 * (a + r))));
            if hip {
                let top = p(-g, 0.0, high);
                let end = [p(-a - e, h + e, low), p(-a - e, -h - e, low), top, top];
                let uv = [Vec2::ZERO, Vec2::new(2.0 * (h + e), 0.0), Vec2::new(h + e, slant), Vec2::new(h + e, slant)];
                self.far.push(self.face(roof, end, uv));
                self.near.push(self.face(trim, [end[1] - down, end[0] - down, top - down, top - down], uv));
                self.near.push(self.face(trim, edge(end), strip(2.0 * (h + e))));
            } else {
                // The gable, and the edge of the roof over it.
                let top = p(-a, 0.0, high);
                let uv = [Vec2::new(0.0, eaves), Vec2::new(2.0 * h, eaves), Vec2::new(h, high), Vec2::new(h, high)];
                self.far.push(self.face(wall, [p(-a, h, eaves), p(-a, -h, eaves), top, top], uv));
                let (left, right, peak) = (p(-a - r, h + e, low), p(-a - r, -h - e, low), p(-a - r, 0.0, high));
                self.near.push(self.face(trim, [left - down, peak - down, peak, left], strip(slant)));
                self.near.push(self.face(trim, [peak - down, right - down, right, peak], strip(slant)));
            }
        }
    }
}

/// `outline` as a house of `style`. None for a ring that is no building.
pub fn build(outline: &Outline, style: &Style) -> Option<House> {
    let plan = Plan::of(outline.ring)?;
    let mut dice = Dice::of(outline.id);
    let size = area(&plan.ring);
    let mut b = Build { along: plan.along, far: Vec::new(), near: Vec::new() };
    let n = plan.ring.len();
    let walls: Vec<Wall> = (0..n)
        .map(|i| {
            let (a, to) = (plan.ring[i], plan.ring[(i + 1) % n]);
            Wall { a, dir: (to - a).normalize_or(Vec2::X), long: (to - a).length() }
        })
        .collect();
    let up_walls = |b: &mut Build, wears: Wears, top: f32| {
        for w in &walls {
            let face = b.on_wall(wears, *w, (0.0, w.long), (-outline.foot_m, top), 0.0);
            b.far.push(face);
        }
    };
    if size > style.home_m2.1 {
        // A shop, a school, a hall: its walls, a flat roof and a row of windows a storey.
        let (wall, roof, trim) = (Wears::BigWall(dice.deal(&style.big_walls)), Wears::BigRoof(dice.deal(&style.big_roofs)), Wears::Trim(dice.deal(&style.trims)));
        let storeys = f32::from(outline.levels.max(1));
        let top = if outline.height_m > 2.0 { outline.height_m } else { storeys * style.big_storey_m + 0.6 };
        up_walls(&mut b, wall, top);
        flat_roof(&mut b, &plan.ring, top - 0.3, roof)?;
        let (wide, high) = style.big_window_m;
        for w in &walls {
            let bays = ((w.long - 1.5) / style.big_bay_m).floor();
            for s in 0..(top / style.big_storey_m) as i32 {
                let z = s as f32 * style.big_storey_m + 0.9;
                for k in 0..bays as i32 {
                    let x = (k as f32 + 0.5) * w.long / bays;
                    let wears = if dice.roll() < style.lit { Wears::Lit } else { Wears::Pane };
                    let faces = b.framed(wears, trim, *w, (x - wide * 0.5, x + wide * 0.5), (z, z + high), style.frame_m);
                    b.near.extend(faces);
                }
            }
        }
        return Some(House { corner: plan.corner, far: b.far, near: b.near });
    }

    let shed = size < style.home_m2.0;
    let (wall, roof) = (Wears::Wall(dice.deal(&style.walls)), Wears::Roof(dice.deal(&style.roofs)));
    let (trim, door) = (Wears::Trim(dice.deal(&style.trims)), Wears::Door(dice.deal(&style.doors)));
    let two = dice.roll() < style.two_storeys && size >= style.two_from_m2;
    let storeys = match (outline.levels, outline.height_m) {
        _ if shed => 1.0,
        (l, _) if l > 0 => f32::from(l.min(4)),
        (_, h) if h > 2.0 => (h / (style.storey_m + 0.6)).round().clamp(1.0, 4.0),
        _ => 1.0 + f32::from(u8::from(two)),
    };
    let eaves = if shed { 2.2 } else { storeys * style.storey_m + FLOOR_UP_M };
    let (pitch, hip, turn) = (dice.between(style.pitch), dice.roll() < style.hipped, dice.roll() < 0.5);
    let over = if shed { (0.15, 0.15) } else { (style.eaves_m, style.rake_m) };
    up_walls(&mut b, wall, eaves);
    let rectangles = plan.rectangles();
    if !rectangles.is_empty() {
        for r in rectangles {
            b.roof(r, eaves, pitch, hip, turn, over, roof, wall, trim);
        }
    } else if plan.bulges() {
        // One point over the middle, as far up as the pitch takes the wall nearest to it.
        let mid = plan.ring.iter().sum::<Vec2>() / n as f32;
        let near = walls.iter().map(|w| w.dir.perp_dot(mid - w.a)).fold(f32::MAX, f32::min);
        let top = mid.extend(eaves + pitch * near.max(0.5));
        for w in &walls {
            let (a, to) = (w.a.extend(eaves), (w.a + w.dir * w.long).extend(eaves));
            let slant = Vec2::new(w.dir.perp_dot(mid - w.a), top.z - eaves).length();
            let peak = Vec2::new(w.dir.dot(mid - w.a), slant);
            let face = b.face(roof, [a, to, top, top], [Vec2::ZERO, Vec2::new(w.long, 0.0), peak, peak]);
            b.far.push(face);
        }
    } else {
        flat_roof(&mut b, &plan.ring, eaves, roof)?;
    }

    // THE FRONT: the longest wall, or as often the longest across from it when it is not much shorter.
    let long = |i: &usize| walls[*i].long;
    let first = (0..n).max_by(|i, k| long(i).total_cmp(&long(k)))?;
    let across = (0..n).filter(|i| walls[*i].dir.dot(walls[first].dir) < -0.9).max_by(|i, k| long(i).total_cmp(&long(k)));
    let front = match across {
        Some(i) if long(&i) > 0.6 * long(&first) && dice.roll() < 0.5 => i,
        _ => first,
    };
    // What the ground floor's windows make room for: (wall, from, to).
    let mut taken: Vec<(usize, f32, f32)> = Vec::new();
    let mut put_door = |b: &mut Build, wears: Wears, i: usize, x: f32, (wide, high): (f32, f32)| {
        let faces = b.framed(wears, trim, walls[i], (x - wide * 0.5, x + wide * 0.5), (0.05, 0.05 + high), style.frame_m);
        b.near.extend(faces);
        taken.push((i, x - wide * 0.5 - 0.3, x + wide * 0.5 + 0.3));
    };
    let garage = style.garage_m.0 + 1.2;
    let mut front_from = 0.0;
    if !shed && size >= style.garage_from_m2 && dice.roll() < style.garages {
        // In a wing of its own that looks the same way, else at the front's left end where there is room beside it.
        let wing = (0..n).filter(|i| *i != front && walls[*i].dir.dot(walls[front].dir) > 0.9 && long(i) >= garage).max_by(|i, k| long(i).total_cmp(&long(k)));
        if let Some(i) = wing {
            put_door(&mut b, trim, i, long(&i) * 0.5, style.garage_m);
        } else if long(&front) >= garage + 5.0 {
            put_door(&mut b, trim, front, garage * 0.5, style.garage_m);
            front_from = garage;
        }
    }
    let room = long(&front) - front_from;
    if room > style.door_m.0 + 0.6 {
        let x = front_from + room * dice.between((0.3, 0.7));
        put_door(&mut b, door, front, x, (style.door_m.0, if shed { 1.9 } else { style.door_m.1 }));
    }
    if shed {
        return Some(House { corner: plan.corner, far: b.far, near: b.near });
    }

    // WINDOWS, one kind for a house, in bays of one width.
    let (bay, wide, high) = (dice.between(style.bay_m), dice.between(style.window_wide_m), dice.between(style.window_high_m));
    let mut far_lit = 0;
    for (i, w) in walls.iter().enumerate() {
        let bays = ((w.long - 0.4) / bay).round().max(0.0);
        if w.long < wide + 0.8 || bays < 1.0 {
            continue;
        }
        for s in 0..storeys as i32 {
            let z = s as f32 * style.storey_m + FLOOR_UP_M + style.sill_m;
            for k in 0..bays as i32 {
                let x = (k as f32 + 0.5) * w.long / bays;
                let (x0, x1) = (x - wide * 0.5, x + wide * 0.5);
                let (there, lit) = (dice.roll() < style.windows, dice.roll() < style.lit);
                if !there || s == 0 && taken.iter().any(|t| t.0 == i && x1 > t.1 && x0 < t.2) {
                    continue;
                }
                let [frame, pane] = b.framed(if lit { Wears::Lit } else { Wears::Pane }, trim, *w, (x0, x1), (z, z + high), style.frame_m);
                b.near.push(frame);
                if lit && far_lit < style.lit_far {
                    far_lit += 1;
                    b.far.push(pane);
                } else {
                    b.near.push(pane);
                }
            }
        }
    }
    Some(House { corner: plan.corner, far: b.far, near: b.near })
}

/// A flat lid over `ring`, `z` up. None for a ring that crosses itself.
fn flat_roof(b: &mut Build, ring: &[Vec2], z: f32, wears: Wears) -> Option<()> {
    let of: Vec<(f32, f32)> = ring.iter().map(|p| (p.x, p.y)).collect();
    for t in triangulate_ring(&of)?.chunks_exact(3) {
        let c = [t[0], t[1], t[2], t[2]].map(|i| ring[i as usize]);
        let face = b.face(wears, c.map(|p| p.extend(z)), c);
        b.far.push(face);
    }
    Some(())
}

#[cfg(test)]
#[path = "houses_tests.rs"]
mod tests;
