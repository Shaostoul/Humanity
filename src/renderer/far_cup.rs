//! THE LEAVES OF THE SHIPS OUT THERE (docs/design/ship-generator.md section 12.6, 2026-12-26): from the leaves of one
//! flower, whatever shape they have that day, all that the graphics card needs to show a hundred thousand of them.
//!
//! - THE LEAVES THEMSELVES, for a ship wide enough to see them on: corners and triangles, each corner with the way out of the
//!   film and how much of the star's light the leaves before it leave.
//! - PICTURES, for a ship a few pixels wide. A flower looks the same from every side round its ship, so all there is to see
//!   of it are pictures from a row of ways between straight ahead and straight behind. Each is two: the leaves on the near side
//!   of the ship and those on the far side, since the ship stands between them.
//! - SUMS, for a ship that is a spot: how much light it sends each of those ways, and how much light the leaves throw on the
//!   ship inside them.
//!
//! All of it is counted, not chosen: change the leaves and it is made anew. Lengths are in radii of the ship's widest ring,
//! light in what the film would send if the star shone square on it. The star is straight behind the ship: one with its
//! leaves out always has its stern to it, and leans a few degrees at most.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3, Vec4};

use super::far_ships::Corner;

/// A picture is this many points wide and high, and there are so many ways to look, evenly from ahead (0) to behind.
pub const SIDE: usize = 32;
pub const WAYS: usize = 24;
/// What a leaf leaves of the light of all that is behind it.
pub const THROUGH: f32 = 0.3;
/// How many crowns of leaves there may be, each in a colour of its own.
pub const CROWNS: usize = 3;
/// Rows of sums for each way (see `sums`), and of all, with one last for the light on the ship.
pub const A_WAY: usize = 7;
pub const ROWS: usize = WAYS * A_WAY + 1;
/// How many looks a point of a picture takes each way.
const LOOKS: usize = 4;

/// One leaf in the ship's own axes: x to the bow, from the middle of the ring that the leaves stand on. Rows of `across` + 1
/// corners from its foot to its end, metres, each with the way out of the film.
pub struct Leaf {
    pub crown: u8,
    pub across: usize,
    pub at: Vec<Vec3>,
    pub out: Vec<Vec3>,
}

pub struct Cup {
    pub corners: Vec<Corner>,
    /// The triangles in the order for looking into the cup, the outermost crown first, and then once more for looking at it
    /// from outside. All are turned so that their front is the outside.
    pub indices: Vec<u32>,
    /// How far the leaves reach round their middle (with a little room), and how far that is ahead of the ring they stand on.
    pub reach: f32,
    pub ahead: f32,
    /// The pictures, one way after another: each the near side's and beside it the far side's. Red, green and blue are the
    /// light of the three crowns, and the last is how much of what is behind they hide.
    pub pictures: Vec<[u8; 4]>,
    /// [`ROWS`] of them.
    pub rows: Vec<[f32; 4]>,
}

/// All the leaves together, in ring radii.
struct Leaves {
    at: Vec<Vec3>,
    out: Vec<Vec3>,
    /// The leaf each corner is on.
    of: Vec<usize>,
    solids: Vec<Solid>,
}

struct Solid {
    crown: usize,
    /// A ball round it.
    middle: Vec3,
    round: f32,
    faces: Vec<[usize; 3]>,
}

/// Where a line of sight meets a leaf: how far along the line, which leaf, the face, and how much of each corner's light that
/// place has.
struct Hit {
    far: f32,
    leaf: usize,
    face: [usize; 3],
    shares: Vec3,
}

impl Leaves {
    fn of(leaves: &[Leaf], ring_m: f32) -> Self {
        let mut all = Leaves { at: Vec::new(), out: Vec::new(), of: Vec::new(), solids: Vec::new() };
        for (n, l) in leaves.iter().enumerate() {
            let (first, row) = (all.at.len(), l.across + 1);
            // Its front is the side away from the ship's middle line.
            let away: f32 = l.at.iter().zip(&l.out).map(|(p, out)| Vec3::new(0.0, p.y, p.z).normalize_or_zero().dot(*out)).sum();
            let turned = away < 0.0;
            all.at.extend(l.at.iter().map(|p| *p / ring_m));
            all.out.extend(l.out.iter().map(|out| if turned { -*out } else { *out }));
            all.of.extend(l.at.iter().map(|_| n));
            let mut faces = Vec::new();
            for i in 0..l.at.len() / row - 1 {
                for a in (0..l.across).map(|j| first + i * row + j) {
                    let b = a + row;
                    faces.extend(if turned { [[a, b + 1, b], [a, a + 1, b + 1]] } else { [[a, b, b + 1], [a, b + 1, a + 1]] });
                }
            }
            let own = &all.at[first..];
            let middle = own.iter().sum::<Vec3>() / own.len() as f32;
            let round = own.iter().map(|p| p.distance(middle)).fold(0.0, f32::max);
            all.solids.push(Solid { crown: usize::from(l.crown).min(CROWNS - 1), middle, round, faces });
        }
        all
    }

    /// All that a line from `p` along `d` (of length 1) meets, the nearest first (Moller and Trumbore's test).
    fn met(&self, p: Vec3, d: Vec3) -> Vec<Hit> {
        let mut hits = Vec::new();
        for (leaf, s) in self.solids.iter().enumerate() {
            if (s.middle - p).cross(d).length_squared() > s.round * s.round {
                continue;
            }
            for &face in &s.faces {
                let [a, b, c] = face.map(|i| self.at[i]);
                let (u, v, w) = (b - a, c - a, p - a);
                let n = d.cross(v);
                let det = u.dot(n);
                if det.abs() < 1e-12 {
                    continue;
                }
                let q = w.cross(u);
                let (x, y, far) = (w.dot(n) / det, d.dot(q) / det, v.dot(q) / det);
                if x >= 0.0 && y >= 0.0 && x + y <= 1.0 && far > 1e-4 {
                    hits.push(Hit { far, leaf, face, shares: Vec3::new(1.0 - x - y, x, y) });
                }
            }
        }
        hits.sort_by(|a, b| a.far.total_cmp(&b.far));
        hits
    }

    /// What such hits send together, crown by crown, when each corner sends its `light`, and how much of what is behind them
    /// they hide.
    fn seen<'a>(&self, light: &[f32], hits: impl Iterator<Item = &'a Hit>) -> [f32; 4] {
        let (mut sum, mut clear) = ([0.0; 4], 1.0);
        for h in hits {
            sum[self.solids[h.leaf].crown] += clear * h.shares.dot(Vec3::from(h.face.map(|i| light[i])));
            clear *= THROUGH;
        }
        sum[3] = 1.0 - clear;
        sum
    }

    /// How much of the star's light the leaves before it leave each corner: three looks toward the star, as far apart as the
    /// ships lean.
    fn shade(&self) -> Vec<f32> {
        let looks = [[0.08, 0.0], [-0.04, 0.07], [-0.04, -0.07]].map(|[y, z]| Vec3::new(-1.0, y, z).normalize());
        let left = |i: usize, star: Vec3| {
            let mut before: Vec<usize> = self.met(self.at[i], star).iter().map(|h| h.leaf).filter(|l| *l != self.of[i]).collect();
            before.sort_unstable();
            before.dedup();
            THROUGH.powi(before.len() as i32)
        };
        (0..self.at.len()).map(|i| looks.iter().map(|star| left(i, *star)).sum::<f32>() / 3.0).collect()
    }

    /// The triangles, the outermost crown's first: the one whose ends are farthest from the ship's middle line.
    fn outermost_first(&self) -> Vec<&Solid> {
        let far_out = |s: &Solid| s.faces.iter().flatten().map(|i| self.at[*i].y.hypot(self.at[*i].z)).fold(0.0, f32::max);
        let crowns: [f32; CROWNS] = std::array::from_fn(|c| self.solids.iter().filter(|s| s.crown == c).map(far_out).fold(0.0, f32::max));
        let mut order: Vec<&Solid> = self.solids.iter().collect();
        order.sort_by(|a, b| crowns[b.crown].total_cmp(&crowns[a.crown]));
        order
    }

    /// What there is to see from `way`: the picture of the leaves on the near side of the ship, and of those on the far side.
    /// Across a picture is the way the bow points as seen from there, up is -z.
    fn picture(&self, light: &[f32], way: usize, reach: f32, ahead: f32) -> [Vec<[f32; 4]>; 2] {
        const FINE: usize = SIDE * LOOKS;
        let (s, c) = angle(way).sin_cos();
        let place = |p: Vec3| {
            let p = p - Vec3::X * ahead;
            (Vec2::new(p.x * s - p.y * c, -p.z) / reach * 0.5 + 0.5) * FINE as f32 - 0.5
        };
        // How far a place is, less for a nearer one.
        let far = |p: Vec3| -(p.x * c + p.y * s);
        let mut looks: Vec<Vec<Hit>> = (0..FINE * FINE).map(|_| Vec::new()).collect();
        for (leaf, solid) in self.solids.iter().enumerate() {
            for &face in &solid.faces {
                let at = face.map(|i| self.at[i]);
                let [a, b, c] = at.map(place);
                let whole = (b - a).perp_dot(c - a);
                if whole.abs() < 1e-9 {
                    continue;
                }
                let (from, to) = (a.min(b).min(c).ceil().max(Vec2::ZERO), a.max(b).max(c).floor().min(Vec2::splat(FINE as f32 - 1.0)));
                for y in from.y as i32..=to.y as i32 {
                    for x in from.x as i32..=to.x as i32 {
                        let q = Vec2::new(x as f32, y as f32);
                        let shares = Vec3::new((b - q).perp_dot(c - q), (c - q).perp_dot(a - q), (a - q).perp_dot(b - q)) / whole;
                        if shares.min_element() >= 0.0 {
                            let p = at[0] * shares.x + at[1] * shares.y + at[2] * shares.z;
                            looks[y as usize * FINE + x as usize].push(Hit { far: far(p), leaf, face, shares });
                        }
                    }
                }
            }
        }
        let mut sides = [vec![[0.0; 4]; SIDE * SIDE], vec![[0.0; 4]; SIDE * SIDE]];
        for (i, hits) in looks.iter_mut().enumerate() {
            hits.sort_by(|a, b| a.far.total_cmp(&b.far));
            let near = |h: &&Hit| (0..3).map(|k| self.at[h.face[k]].y * h.shares[k]).sum::<f32>() > 0.0;
            let point = i / FINE / LOOKS * SIDE + i % FINE / LOOKS;
            let both = [self.seen(light, hits.iter().filter(near)), self.seen(light, hits.iter().filter(|h| !near(h)))];
            for (side, seen) in sides.iter_mut().zip(both) {
                for (sum, v) in side[point].iter_mut().zip(seen) {
                    *sum += v / (LOOKS * LOOKS) as f32;
                }
            }
        }
        sides
    }

    /// The light the leaves throw on the side of the ship inside them, crown by crown, as what a white one sends back of it.
    fn on_the_ship(&self, light: &[f32]) -> [f32; 3] {
        let (mut sum, mut n) = ([0.0; 3], 0.0);
        for (x, round) in [0.1, 0.4, 0.7].into_iter().flat_map(|x| (0..5).map(move |i| (x, i as f32 / 5.0 * TAU))) {
            let up = Vec3::new(0.0, round.cos(), round.sin());
            let side = Vec3::X.cross(up);
            // Evenly over what falls on a flat face: by the square root of the share, all round.
            for (i, j) in (0..4).flat_map(|i| (0..12).map(move |j| (i, j as f32 / 12.0 * TAU))) {
                let flat = ((i as f32 + 0.5) / 4.0).sqrt();
                let d = (Vec3::X * j.cos() + side * j.sin()) * flat + up * (1.0 - flat * flat).sqrt();
                let seen = self.seen(light, self.met(Vec3::X * x + up, d).iter());
                sum.iter_mut().zip(seen).for_each(|(a, b)| *a += b);
                n += 1.0;
            }
        }
        sum.map(|v| v / n)
    }
}

/// How far round from straight ahead a way is.
fn angle(way: usize) -> f32 {
    way as f32 / (WAYS - 1) as f32 * PI
}

/// A way's rows: the light of the near side's leaves, and of the far side's as it comes through them; for a ship of each length
/// (none for a disc alone, then `long`, in ring radii) what of the far side's it hides, and how much of its side shows; and how
/// much shows of the end turned this way. Light in shares of the square of `reach`.
fn sums([near, far]: &[Vec<[f32; 4]>; 2], way: usize, reach: f32, ahead: f32, long: [f32; 3]) -> [[f32; 4]; A_WAY] {
    const N: usize = 8;
    let (s, c) = angle(way).sin_cos();
    // The far side as it comes through the near one, and how much of the ship does.
    let through: Vec<Vec4> = near.iter().zip(far).map(|(n, f)| (Vec4::from(*f) * (1.0 - n[3])).truncate().extend(1.0 - n[3])).collect();
    let all = |side: &mut dyn Iterator<Item = Vec4>| (side.sum::<Vec4>() * (2.0 / SIDE as f32).powi(2)).truncate().extend(0.0).to_array();
    // The picture before a place of the ship, between its four points.
    let at = |x: f32, y: f32, z: f32| {
        let q = ((Vec2::new((x - ahead) * s - y * c, -z) / reach * 0.5 + 0.5) * SIDE as f32 - 0.5).clamp(Vec2::ZERO, Vec2::splat(SIDE as f32 - 1.001));
        let (i, part) = (q.x as usize + q.y as usize * SIDE, q.fract());
        through[i].lerp(through[i + 1], part.x).lerp(through[i + SIDE].lerp(through[i + SIDE + 1], part.x), part.y)
    };
    let mean = |place: &dyn Fn(f32, f32) -> Vec4| {
        let step = |i: usize| (i as f32 + 0.5) / N as f32;
        (0..N * N).map(|i| place(step(i / N), step(i % N))).sum::<Vec4>() / (N * N) as f32
    };
    let mut rows = [[0.0; 4]; A_WAY];
    rows[0] = all(&mut near.iter().map(|p| Vec4::from(*p)));
    rows[1] = all(&mut through.iter().copied());
    for (l, long) in [0.0, long[0], long[1], long[2]].into_iter().enumerate() {
        let side = mean(&|a, b| at(a * long, (1.0 - (b * 2.0 - 1.0).powi(2)).sqrt(), b * 2.0 - 1.0));
        let end = mean(&|a, b| at(if c > 0.0 { long } else { 0.0 }, a.sqrt() * (b * TAU).cos(), a.sqrt() * (b * TAU).sin()));
        rows[2 + l] = ((side * (2.0 * long * s) + end * (PI * c.abs())) / (reach * reach)).truncate().extend(side.w).to_array();
        rows[A_WAY - 1][l] = end.w;
    }
    rows
}

impl Cup {
    /// `ring_m`: the radius of the widest ring of the ship these leaves are for. `long`: how long ships of the three lengths are
    /// from end to end, in radii of their own.
    pub fn of(leaves: &[Leaf], ring_m: f32, long: [f32; 3]) -> Cup {
        let all = Leaves::of(leaves, ring_m);
        let shade = all.shade();
        let light: Vec<f32> = shade.iter().zip(&all.out).map(|(s, out)| s * out.x.abs()).collect();
        let ends = all.at.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
        let ahead = 0.5 * (ends.0 + ends.1);
        let reach = 1.07 * all.at.iter().map(|p| p.distance(Vec3::X * ahead)).fold(0.0, f32::max);

        let corner = |i: usize| Corner {
            at: all.at[i].to_array(),
            out: [all.out[i].x, all.out[i].y, all.out[i].z, 0.0].map(|v| (v * 127.0).round() as i8),
            what: [all.solids[all.of[i]].crown as u8, (shade[i] * 255.0).round() as u8, 0, 0],
        };
        let order = all.outermost_first();
        let faces = |s: &&Solid| s.faces.iter().flatten().map(|i| *i as u32).collect::<Vec<u32>>();
        let indices = order.iter().flat_map(faces).chain(order.iter().rev().flat_map(faces)).collect();

        let (mut pictures, mut rows) = (Vec::with_capacity(2 * SIDE * SIDE * WAYS), Vec::with_capacity(ROWS));
        for way in 0..WAYS {
            let sides = all.picture(&light, way, reach, ahead);
            for line in (0..SIDE).flat_map(|y| sides.iter().map(move |side| &side[y * SIDE..][..SIDE])) {
                pictures.extend(line.iter().map(|p| p.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)));
            }
            rows.extend(sums(&sides, way, reach, ahead, long));
        }
        let [a, b, c] = all.on_the_ship(&light);
        rows.push([a, b, c, 0.0]);
        Cup { corners: (0..all.at.len()).map(corner).collect(), indices, reach, ahead, pictures, rows }
    }
}

#[cfg(test)]
#[path = "far_cup_tests.rs"]
pub(crate) mod tests;
