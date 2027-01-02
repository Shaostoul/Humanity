//! WHERE AM I, AND WHICH WAY (2027-01-01, docs/design/ship-network.md step 1f): every hall's number on its walls, and before every avenue a board over the
//! road with a picture of a crate, one of a tram, and an arrow beside each. Pictures, for nobody has to read a language to
//! find the tram. How they look is data/ways/signs.ron; which way an arrow points is worked out from where the cargo hall and the stops are.

use std::collections::BTreeMap;
use std::path::Path;

use glam::{DVec3, Vec3};
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use super::{plates, Builder, Halls, Shapes, Space};
use crate::house_sign::{HouseSign, Letter, Stroke, LETTER_M};
use crate::ways::loads::Loads;
use crate::ways::lowest::{Lowest, Side, Under, LANE_DOOR_M};
use crate::ways::{HALL_ROAD, LANE};

pub mod stops;

pub const SIGNS_FILE: &str = "ways/signs.ron";
/// How far the paint lies before what it is on.
const PROUD_M: f32 = 0.008;
const THICK_M: f32 = 0.05;
/// How thick a plate is that says how high and how heavy.
const PLATE_M: f32 = 0.012;
/// The red ring on it, from its middle to the middle of the stroke, as a share of the plate.
const RING: f32 = 0.42;
/// How far over a door its picture hangs: over the lamp there.
const OVER_DOOR_M: f32 = 1.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    pub ink: String,
    pub tall_m: f32,
    pub up_m: f32,
    /// The middle of the first along a cell, and from one to the next.
    pub every_m: (f32, f32),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boards {
    pub face: String,
    pub ink: String,
    pub up_m: f32,
    pub picture_m: f32,
    pub edge_m: f32,
    pub before_m: f32,
    pub aft_m: f32,
    pub rod: (String, f32),
    pub number_m: f32,
}

/// The signs that say how high and how heavy a thing may be: white with a ring, as on roads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub face: String,
    pub ring: String,
    pub ink: String,
    pub size_m: f32,
}

/// data/ways/signs.ron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signs {
    pub numbers: Numbers,
    pub boards: Boards,
    pub limits: Limits,
    pub letters: BTreeMap<char, Letter>,
    pub stroke: f32,
    pub pictures: BTreeMap<String, Vec<Stroke>>,
    /// What hangs in a tram stop.
    pub stops: stops::StopSigns,
    /// The digits, from house_sign.ron, with the letters above.
    #[serde(skip)]
    digits: Option<HouseSign>,
    /// The heaviest that a hall's road and a lane carry, tonnes (loads.ron).
    #[serde(skip)]
    most_t: [Option<f64>; 2],
}

/// Which way an arrow points for who reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Arrow {
    Left,
    Right,
    On,
}

/// What the boards of a hall's block say: one before each avenue, read going on round the ring and going back, each its picture and its arrow.
pub type Says = [Vec<(&'static str, Arrow)>; 2];

/// The doors of a hall's block behind which a tram stops: the plate, the door's middle from the plate's edge and its top, millimetres, and
/// whether it is in the hall's aft wall.
pub type Stops = Vec<(i64, i64, i64, bool)>;

/// What a board can lead to: its picture, its hall and where it is round the ring.
pub type Leads = Vec<(&'static str, usize, f64)>;

impl Signs {
    pub fn load(data_dir: &Path, halls: &Halls) -> Result<Signs, String> {
        let text = std::fs::read_to_string(data_dir.join(SIGNS_FILE)).map_err(|e| format!("data/{SIGNS_FILE}: {e}"))?;
        let mut s: Signs = ron::from_str(&text).map_err(|e| format!("data/{SIGNS_FILE}: {e}"))?;
        let mut digits = HouseSign::load(data_dir)?;
        digits.letters.extend(s.letters.clone());
        s.digits = Some(digits);
        let loads = Loads::load(data_dir)?;
        s.most_t = [HALL_ROAD, LANE].map(|way| loads.most_t(way));
        for id in [&s.numbers.ink, &s.boards.face, &s.boards.ink, &s.boards.rod.0, &s.limits.face, &s.limits.ring, &s.limits.ink] {
            halls.made(id).ok_or_else(|| format!("data/{SIGNS_FILE}: halls.ron has no '{id}'"))?;
        }
        for p in ["cargo", "tram", "arrow"] {
            s.pictures.get(p).ok_or_else(|| format!("data/{SIGNS_FILE}: no picture '{p}'"))?;
        }
        s.stops.check(halls, &s.pictures)?;
        if s.numbers.every_m.1 < 1.0 || s.numbers.tall_m <= 0.0 || s.boards.picture_m <= 0.0 || s.limits.size_m <= 0.0 {
            return Err(format!("data/{SIGNS_FILE}: a size that is no size"));
        }
        Ok(s)
    }

    /// The places the boards lead to: the cargo hall, whose way in is at `cargo`, and every door of a tram stop.
    pub fn leads(low: &Lowest, cargo: Vec3) -> Leads {
        let stops = low.through.iter().map(|t| ("tram", if t.side == Side::Fore { t.strip } else { t.strip + 1 }, (t.opening.z[0] + t.opening.z[1]) * 0.5));
        std::iter::once(("cargo", low.middle_hall, f64::from(cargo.z))).chain(stops).collect()
    }

    /// What the boards before the avenues at both ends of hall `hall`'s block `block` say.
    pub fn says(low: &Lowest, leads: &Leads, hall: usize, block: i64) -> Says {
        let on = (block + 1) * low.floor.per();
        [(on, 1.0), (on - low.floor.per(), -1.0)].map(|(avenue, way)| {
            let z = low.floor.plate(avenue).middle();
            let around = low.floor.round_m();
            // So far on for who reads it, the shorter way round.
            let ahead = |to: f64| ((to - z) * way + around * 0.5).rem_euclid(around) - around * 0.5;
            ["cargo", "tram"]
                .into_iter()
                .filter_map(|what| {
                    let far = |l: &&(&str, usize, f64)| (low.halls[l.1][0] - low.halls[hall][0]).abs() + ahead(l.2).abs();
                    let to = leads.iter().filter(|l| l.0 == what).min_by(|a, b| far(a).total_cmp(&far(b)))?;
                    let arrow = match low.under(avenue) {
                        _ if to.1 == hall => (ahead(to.2) > -low.cell_m().1).then_some(Arrow::On)?,
                        // (Who goes on round the ring has the ship's aft end on the left.)
                        Under::Lane { .. } => if (to.1 > hall) == (way > 0.0) { Arrow::Left } else { Arrow::Right },
                        _ => Arrow::On,
                    };
                    Some((what, arrow))
                })
                .collect()
        })
    }

    /// The doors to a tram in the walls of hall `hall`'s block `block`, each with its picture over it.
    pub fn stops(low: &Lowest, hall: usize, block: i64) -> Stops {
        let mm = |m: f64| (m * 1000.0).round() as i64;
        let first = plates(low, block).start;
        plates(low, block)
            .flat_map(|n| {
                let z = low.floor.plate(n).z;
                low.through
                    .iter()
                    .filter(move |t| (if t.side == Side::Fore { t.strip } else { t.strip + 1 }) == hall)
                    // (From the plate's edge, the ring's whole round taken off.)
                    .map(move |t| (t, ((t.opening.z[0] + t.opening.z[1]) * 0.5 - z[0]).rem_euclid(low.floor.round_m())))
                    .filter(move |(_, mid)| *mid < z[1] - z[0])
                    .map(move |(t, mid)| (n - first, mm(mid), mm(t.opening.top_m), t.side == Side::Fore))
            })
            .collect()
    }

    /// The signs of hall `hall` in the block `block`, in the same frame as the hall's own shapes.
    pub fn shapes(&self, halls: &Halls, low: &Lowest, hall: usize, block: i64, says: &Says, stops: &Stops) -> Shapes {
        let mut b = Builder::new(halls, low, Space::Hall(hall), block);
        let wide = b.wide;
        let number = (hall + 1).to_string();
        let (n, o) = (&self.numbers, &self.boards);
        let cells: Vec<i64> = plates(low, block).filter(|k| matches!(low.under(*k), Under::Cell(_))).collect();
        for &k in &cells {
            b.stand_on(k);
            let long = b.long;
            for at in (0..).map(|i| n.every_m.0 + n.every_m.1 * i as f32).take_while(|z| *z < long - 2.0) {
                for (x, normal) in [(PROUD_M, Vec3::X), (wide - PROUD_M, Vec3::NEG_X)] {
                    self.write(&mut b, &n.ink, &number, Vec3::new(x, n.up_m, at), normal, n.tall_m);
                }
            }
        }
        let start = plates(low, block).start;
        for &(plate, mid, top, aft) in stops {
            b.stand_on(start + plate);
            let (x, normal) = if aft { (wide, Vec3::NEG_X) } else { (0.0, Vec3::X) };
            let (half, foot, z) = (o.picture_m * 0.5 + o.edge_m, top as f32 * 0.001 + OVER_DOOR_M, mid as f32 * 0.001);
            let face = x + normal.x * THICK_M;
            slab(&mut b, &o.face, Vec3::new(x.min(face), foot, z - half), Vec3::new(x.max(face), foot + half * 2.0, z + half));
            let from = Vec3::new(face, foot + o.edge_m, z) + normal * PROUD_M - Vec3::Y.cross(normal) * (o.picture_m * 0.5);
            self.picture(&mut b, &o.ink, &self.pictures["tram"], from, normal, o.picture_m);
        }
        // Over the door by which a lane leaves the hall: what goes through there.
        for k in plates(low, block) {
            let Under::Lane { aft } = low.under(k) else { continue };
            let leads_on = if aft { hall + 1 < low.halls.len() } else { hall > 0 };
            if !leads_on {
                continue;
            }
            b.stand_on(k);
            let (x, normal) = if aft { (wide, Vec3::NEG_X) } else { (0.0, Vec3::X) };
            let at = Vec3::new(x, LANE_DOOR_M as f32 + OVER_DOOR_M + self.limits.size_m * 0.5, b.long * 0.5);
            self.limits_at(&mut b, low.lane.clear_m, self.most_t[1], at, normal, self.limits.size_m);
        }
        let (Some(first), Some(last)) = (cells.first(), cells.last()) else { return b.out };
        for (rows, (plate, way)) in says.iter().zip([(*last, 1.0_f32), (*first, -1.0)]) {
            if rows.is_empty() {
                continue;
            }
            b.stand_on(plate);
            let z = if way > 0.0 { b.long - o.before_m } else { o.before_m };
            // (The last hall is the others turned half round.)
            let x = if b.turned { o.aft_m } else { wide - o.aft_m };
            let (w, h) = (o.picture_m * 2.25 + o.edge_m * 2.0, (o.picture_m + o.edge_m) * (rows.len() + 1) as f32 + o.edge_m);
            slab(&mut b, &o.face, Vec3::new(x - w * 0.5, o.up_m, z - THICK_M * 0.5), Vec3::new(x + w * 0.5, o.up_m + h, z + THICK_M * 0.5));
            for side in [-1.0, 1.0] {
                let at = x + side * (w * 0.5 - 0.2);
                slab(&mut b, &o.rod.0, Vec3::new(at - 0.012, o.up_m + h, z - 0.012), Vec3::new(at + 0.012, o.rod.1.max(o.up_m + h), z + 0.012));
            }
            // It is read by who comes along toward the avenue.
            let normal = Vec3::new(0.0, 0.0, -way);
            let right = Vec3::Y.cross(normal);
            for (k, (what, arrow)) in rows.iter().enumerate() {
                let foot = o.up_m + h - (o.edge_m + o.picture_m) * (k + 1) as f32;
                let from = Vec3::new(x, foot, z) + normal * (THICK_M * 0.5 + PROUD_M) - right * (w * 0.5 - o.edge_m);
                self.picture(&mut b, &o.ink, &self.pictures[*what], from, normal, o.picture_m);
                let turned: Vec<Stroke> = self.pictures["arrow"].iter().map(|s| turn(s, *arrow)).collect();
                self.picture(&mut b, &o.ink, &turned, from + right * (o.picture_m * 1.25), normal, o.picture_m);
            }
            // Its lowest row is how high and how heavy a thing may be on this road.
            let middle = Vec3::new(x, o.up_m + o.edge_m + o.picture_m * 0.5, z) + normal * (THICK_M * 0.5);
            self.limits_at(&mut b, low.road.clear_m, self.most_t[0], middle, normal, o.picture_m);
            // Who comes out of the avenue reads on its back which hall this is.
            let tall = (h - o.edge_m * 2.0).min(o.number_m);
            let at = Vec3::new(x, o.up_m + (h - tall) * 0.5, z) - normal * (THICK_M * 0.5 + PROUD_M);
            self.write(&mut b, &o.ink, &number, at, -normal, tall);
        }
        b.out
    }

    /// How high and how heavy, side by side with their middle at `at` on a wall that faces `normal`.
    fn limits_at(&self, b: &mut Builder, clear_m: f64, most_t: Option<f64>, at: Vec3, normal: Vec3, size: f32) {
        let (l, right) = (&self.limits, Vec3::Y.cross(normal));
        let ring = [Stroke::Round((0.5, 0.5), (RING, RING), (0.0, 1.0))];
        for (side, says) in [(-0.625, Some(format!("{clear_m:.1} m"))), (0.625, most_t.map(|t| format!("{t:.0} t")))] {
            let Some(says) = says else { continue };
            let middle = at + right * (side * size);
            let corner = (right.abs() + Vec3::Y) * (size * 0.5);
            let (back, front) = (middle - corner, middle + corner);
            slab(b, &l.face, back.min(back + normal * PLATE_M), front.max(front + normal * PLATE_M));
            let face = middle + normal * (PLATE_M + PROUD_M);
            self.picture(b, &l.ring, &ring, face - right * (size * 0.5) - Vec3::Y * (size * 0.5), normal, size);
            let tall = size * self.tall_in_the_ring(&says);
            self.write(b, &l.ink, &says, face - Vec3::Y * (tall * 0.47), normal, tall);
        }
    }

    /// How tall `text` is written in the ring round it, as a share of the plate: as long as it goes across without touching the ring.
    fn tall_in_the_ring(&self, text: &str) -> f32 {
        let within = 2.0 * (RING - self.stroke * 0.5) * 0.92;
        // The corners of what is written lie on that circle.
        let long = self.long(text);
        (within / (1.0 + long * long).sqrt()).min(0.34)
    }

    /// How long `text` is, as a share of how tall.
    fn long(&self, text: &str) -> f32 {
        let Some(d) = &self.digits else { return 0.0 };
        text.chars().filter_map(|c| d.letters.get(&c)).map(|l| l.0 + d.apart).sum::<f32>() - d.apart
    }

    /// `text` with its middle at `at`, its foot there, facing `normal`.
    fn write(&self, b: &mut Builder, ink: &str, text: &str, at: Vec3, normal: Vec3, tall: f32) {
        let Some(d) = &self.digits else { return };
        let letters: Vec<&Letter> = text.chars().filter_map(|c| d.letters.get(&c)).collect();
        let right = Vec3::Y.cross(normal);
        let mut from = at - right * (self.long(text) * 0.5 * tall);
        for l in letters {
            paint(b, ink, &d.letter_mesh(l), from, normal, tall);
            from += right * ((l.0 + d.apart) * tall);
        }
    }

    fn picture(&self, b: &mut Builder, ink: &str, strokes: &[Stroke], from: Vec3, normal: Vec3, tall: f32) {
        if let Some(d) = &self.digits {
            paint(b, ink, &d.drawn(strokes, self.stroke), from, normal, tall);
        }
    }
}

/// The arrow's stroke turned from up to where it points.
fn turn(s: &Stroke, to: Arrow) -> Stroke {
    let at = |(x, y): (f32, f32)| match to {
        Arrow::On => (x, y),
        Arrow::Left => (1.0 - y, x),
        Arrow::Right => (y, 1.0 - x),
    };
    match s {
        Stroke::Line(p) => Stroke::Line(p.iter().copied().map(at).collect()),
        Stroke::Round(middle, size, part) => Stroke::Round(at(*middle), *size, *part),
    }
}

/// A letter's mesh (`HouseSign::letter_mesh`: flat, facing -x, +z to its right), `tall` metres, its lower left corner at `from`.
fn paint(b: &mut Builder, ink: &str, (v, ix): &(Vec<Vertex>, Vec<u32>), from: Vec3, normal: Vec3, tall: f32) {
    let (slot, colour) = b.halls.goes_in(ink);
    let (right, times) = (Vec3::Y.cross(normal), tall / LETTER_M);
    let corner = DVec3::new(b.origin.x, b.low.y, b.z0);
    let facing = (b.pose.turn * normal.as_dvec3()).as_vec3().to_array();
    let put: Vec<Vertex> = v
        .iter()
        .map(|p| {
            let at = from + right * (p.position[2] * times) + Vec3::Y * (p.position[1] * times);
            Vertex { position: (b.pose.point(corner + at.as_dvec3()) - b.origin).as_vec3().to_array(), normal: facing, uv: colour.unwrap_or_default() }
        })
        .collect();
    let (out, oix) = b.out.entry(slot).or_default();
    let base = out.len() as u32;
    out.extend(put);
    oix.extend(ix.iter().map(|i| base + i));
}

fn slab(b: &mut Builder, of: &str, lo: Vec3, hi: Vec3) {
    for axis in 0..3 {
        for (at, sign) in [(lo, -1.0_f32), (hi, 1.0)] {
            let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
            let mut normal = Vec3::ZERO;
            normal[axis] = sign;
            let mut corners = [(lo, lo), (hi, lo), (hi, hi), (lo, hi)].map(|(p, q)| {
                let mut c = at;
                (c[u], c[w]) = (p[u], q[w]);
                c
            });
            if sign < 0.0 {
                corners.reverse();
            }
            b.face(of, &corners, normal, |p| [p[u], p[w]]);
        }
    }
}

#[cfg(test)]
#[path = "signs_tests.rs"]
mod tests;
