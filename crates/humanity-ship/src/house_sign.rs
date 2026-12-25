//! A HOUSE NUMBER BY EVERY GATE (2026-12-25, docs/design/ship-homes-and-logistics.md question 19, 9): a small board on a
//! post beside each home's front walk, with the home's number and its address on it. How it looks, what it says and the very
//! shapes of its letters are data/ship/house_sign.ron.
//!
//! NO MESH A HOME. The board is one mesh and each letter one, so the homes' numbers are lists of places to draw them at: the
//! game adds the few signs near you to the copies it draws in one go (engine/house_signs.rs). Nothing is sent or saved.
//!
//! WHICH NUMBER: the one the map of homes shows ([`RingMap::numbers`](crate::home_cells::RingMap::numbers)), which every
//! computer counts from the ship's own files; or the ones the server wrote down on opening day, where it says so.

use std::collections::BTreeMap;
use std::path::Path;

use glam::{DQuat, DVec3, Vec3};
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use crate::det_math;
use crate::home_cells::{PlotKey, RingMap};
use crate::plot_copies::Cells;
use crate::ship_gen::{GenRules, ShipPlan};

pub const HOUSE_SIGN_FILE: &str = "ship/house_sign.ron";

/// How tall the letters' meshes are, metres: one drawn `t` tall is stretched `t / LETTER_M` times, which a copy holds to the
/// hundredth and up to 2.55 (renderer/copies.rs `CopyInstance::stretched`).
pub const LETTER_M: f32 = 0.1;

/// How far in front of the board the letters lie, metres: nobody sees it, and the two never flicker.
const PROUD_M: f32 = 0.004;

/// A copy's texture coordinates are the light of the lamps in its room (`plot_copies::lit`), and a sign has no room.
const NO_LAMP: [f32; 2] = [0.0; 2];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HouseSign {
    pub beside_m: f32,
    pub out_m: f32,
    pub drawn_m: f64,
    pub post_m: (f32, f32),
    pub board_m: (f32, f32, f32),
    pub number: Line,
    pub address: Line,
    pub number_says: String,
    pub address_says: String,
    pub board_look: String,
    pub letters_look: String,
    pub glow: f32,
    pub stroke: f32,
    pub apart: f32,
    pub letters: BTreeMap<char, Letter>,
}

/// One line of words on the board.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub tall_m: f32,
    pub up_m: f32,
}

/// A letter: its width, and its strokes, in a box 1 high whose lower left corner is (0, 0).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Letter(pub f32, pub Vec<Stroke>);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Stroke {
    Line(Vec<(f32, f32)>),
    /// Round a middle, so far to the side and up, from one share of a whole turn to another.
    Round((f32, f32), (f32, f32), (f32, f32)),
}

impl Stroke {
    /// The points it goes through.
    fn points(&self) -> Vec<(f32, f32)> {
        match self {
            Stroke::Line(p) => p.clone(),
            Stroke::Round((x, y), (across, up), (from, to)) => {
                let steps = ((to - from).abs() * 24.0).ceil().max(1.0) as u32;
                (0..=steps)
                    .map(|k| {
                        let (s, c) = det_math::sin_cos((from + (to - from) * k as f32 / steps as f32) * std::f32::consts::TAU);
                        (x + across * c, y + up * s)
                    })
                    .collect()
            }
        }
    }
}

type Mesh = (Vec<Vertex>, Vec<u32>);

impl HouseSign {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(HOUSE_SIGN_FILE);
        Self::from_ron(&std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?)
    }

    pub fn from_ron(text: &str) -> Result<Self, String> {
        let s: HouseSign = ron::from_str(text).map_err(|e| format!("{HOUSE_SIGN_FILE}: {e}"))?;
        let bad = |why: String| Err(format!("{HOUSE_SIGN_FILE}: {why}"));
        let (wide, high, thick) = s.board_m;
        if !(s.post_m.0 > 0.0 && wide > 0.05 && thick > 0.0 && high > 0.0 && s.post_m.1 > high && s.drawn_m >= 0.0 && s.glow >= 0.0) {
            return bad("the post is taller than the board, and every size is over 0".into());
        }
        for (name, l) in [("number", s.number), ("address", s.address)] {
            if !(0.005..=LETTER_M * 2.55).contains(&l.tall_m) {
                return bad(format!("{name}: letters are 0.005 to {} m tall", LETTER_M * 2.55));
            }
        }
        if !(s.stroke > 0.0 && s.stroke < 0.5 && s.apart >= 0.0) || s.letters.values().any(|l| !(l.0 > 0.0)) {
            return bad("stroke is between 0 and 0.5, apart 0 or more, and every letter has a width".into());
        }
        // Whatever a line can say has its letters, so no sign has a gap where one is missing.
        let said = [&s.number_says, &s.address_says].map(|t| fill(t, "0123456789", "", "")).concat();
        match said.chars().find(|c| !s.letters.contains_key(c)) {
            Some(c) => bad(format!("letters has no '{c}', which a line says")),
            None => Ok(s),
        }
    }

    /// The post and the board, standing at the origin and up +y, the board's face toward -x: the street.
    pub fn board_mesh(&self) -> Mesh {
        let ((post, top), (wide, high, thick)) = (self.post_m, self.board_m);
        let mut mesh = Mesh::default();
        let p = post / 2.0;
        // The post goes a little way into the ground and ends behind the board.
        box_into(&mut mesh, Vec3::new(0.0, -0.1, -p), Vec3::new(post, top - 0.02, p));
        box_into(&mut mesh, Vec3::new(-thick, top - high, -wide / 2.0), Vec3::new(0.0, top, wide / 2.0));
        mesh
    }

    /// Letter `l`, `LETTER_M` tall, flat and facing -x: its lower left corner at the origin, to its right +z.
    pub fn letter_mesh(&self, l: &Letter) -> Mesh {
        let mut mesh = Mesh::default();
        let half = self.stroke / 2.0;
        for stroke in &l.1 {
            let p: Vec<glam::Vec2> = stroke.points().into_iter().map(glam::Vec2::from).collect();
            let sides: Vec<glam::Vec2> = p.windows(2).map(|w| (w[1] - w[0]).normalize_or_zero().perp() * half).collect();
            for (w, n) in p.windows(2).zip(&sides) {
                flat(&mut mesh, &[w[0] + *n, w[0] - *n, w[1] - *n, w[1] + *n]);
            }
            // Round ends, and round corners where two straights meet.
            let (Some(first), Some(last)) = (sides.first(), sides.last()) else { continue };
            fan(&mut mesh, p[0], *first, std::f32::consts::PI);
            fan(&mut mesh, p[p.len() - 1], -*last, std::f32::consts::PI);
            for ((at, a), b) in p[1..].iter().zip(&sides).zip(&sides[1..]) {
                let turn = det_math::atan2(a.perp_dot(*b), a.dot(*b));
                // Turning left opens the right-hand side.
                fan(&mut mesh, *at, if turn > 0.0 { -*a } else { *a }, turn);
            }
        }
        mesh
    }
}

/// `says` with the numbers in it.
fn fill(says: &str, number: &str, house: &str, street: &str) -> String {
    says.replace("{number}", number).replace("{house}", house).replace("{street}", street)
}

/// A flat many-sided face of a letter, in its box's shares; which way round its corners go does not matter.
fn flat((v, i): &mut Mesh, corners: &[glam::Vec2]) {
    let first = v.len() as u32;
    // Seen from the street, +z is to the right and +y up, and x points away.
    v.extend(corners.iter().map(|p| Vertex { position: [0.0, p.y * LETTER_M, p.x * LETTER_M], normal: [-1.0, 0.0, 0.0], uv: NO_LAMP }));
    for k in 1..corners.len() as u32 - 1 {
        let left = (corners[k as usize] - corners[0]).perp_dot(corners[k as usize + 1] - corners[0]) > 0.0;
        let (b, c) = if left { (k, k + 1) } else { (k + 1, k) };
        i.extend([first, first + b, first + c]);
    }
}

/// A slice of a disc round `at`, from the edge at `from` round by `turn`.
fn fan(mesh: &mut Mesh, at: glam::Vec2, from: glam::Vec2, turn: f32) {
    let steps = (turn.abs() / 0.6).ceil() as u32;
    let edge = |k: u32| {
        let (s, c) = det_math::sin_cos(turn * k as f32 / steps as f32);
        at + glam::Vec2::new(from.x * c - from.y * s, from.x * s + from.y * c)
    };
    if steps > 0 {
        flat(mesh, &std::iter::once(at).chain((0..=steps).map(edge)).collect::<Vec<_>>());
    }
}

/// A box from `lo` to `hi`, its outside drawn.
fn box_into((v, i): &mut Mesh, lo: Vec3, hi: Vec3) {
    for axis in 0..3 {
        for (side, sign) in [(lo, -1.0f32), (hi, 1.0)] {
            let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
            let mut normal = [0.0; 3];
            normal[axis] = sign;
            let first = v.len() as u32;
            for (p, q) in [(lo, lo), (hi, lo), (hi, hi), (lo, hi)] {
                let mut at = [0.0; 3];
                (at[axis], at[a], at[b]) = (side[axis], p[a], q[b]);
                v.push(Vertex { position: at, normal, uv: NO_LAMP });
            }
            i.extend((if sign > 0.0 { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] }).map(|k| first + k));
        }
    }
}

/// One sign that stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    /// Its post's foot, in the ring's frame (`plot_copies::Stood::foot`), and how it is turned, as its home is.
    pub foot: DVec3,
    pub turn: DQuat,
    pub from_eye_m: f64,
    pub number: u32,
    pub plot: PlotKey,
}

/// One letter of a sign: which mesh (`Signs::meshes`), where from the post's foot, and how many times `LETTER_M` tall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Set {
    pub mesh: usize,
    pub at: Vec3,
    pub times: f32,
}

/// The signs of a whole ship: what they are made of, and every home's number.
#[derive(Debug, Clone)]
pub struct Signs {
    pub sign: HouseSign,
    /// The board, then each letter in the file's order.
    pub meshes: Vec<Mesh>,
    /// The board's paint and the letters', each with how rough it is.
    pub paints: [([f32; 3], f32); 2],
    /// A post's foot from the middle of its plot's edge along the street, before the home is turned.
    foot: DVec3,
    /// Each ring's columns, and its homes' numbers, row by row (`RingMap::numbers`).
    rings: Vec<(u64, Vec<u32>)>,
}

impl Signs {
    /// The signs of the homes of `plan`, whose front walks end at `door` of a home's own plan (`HomeDesign::door`).
    pub fn new(sign: HouseSign, plan: &ShipPlan, rules: &GenRules, door: (f32, f32), paint: impl Fn(&str) -> ([f32; 3], f32)) -> Signs {
        let letters = sign.letters.values().map(|l| sign.letter_mesh(l));
        Signs {
            meshes: std::iter::once(sign.board_mesh()).chain(letters).collect(),
            paints: [paint(&sign.board_look), paint(&sign.letters_look)],
            foot: DVec3::new(f64::from(door.0 - sign.out_m), 0.0, f64::from(door.1 + sign.beside_m) - rules.grid.cell_around_m / 2.0),
            rings: plan.rings.iter().zip(0..).map(|(r, n)| (r.grid.cells_around, RingMap::of(rules, &r.grid, n, Vec::new(), |_| true).numbers())).collect(),
            sign,
        }
    }

    /// Every sign near enough to `eye` to be drawn, on ring `ring` whose homes are `cells`. `written`: the numbers as the
    /// server wrote them down, where it told of them.
    pub fn near(&self, ring: usize, cells: &Cells, eye: DVec3, written: Option<&[u32]>, mut take: impl FnMut(Standing)) {
        let Some((cols, counted)) = self.rings.get(ring) else { return };
        let numbers = written.filter(|w| w.len() == counted.len()).unwrap_or(counted);
        // A home is told by its middle, at most this far from its sign.
        const FROM_THE_MIDDLE_M: f64 = 40.0;
        cells.near(eye, self.sign.drawn_m + FROM_THE_MIDDLE_M, |home| {
            let (row, col) = home.cell;
            let Some(&number) = numbers.get((row * cols + col) as usize).filter(|n| **n > 0) else { return };
            let foot = home.foot + home.turn * self.foot;
            let from_eye_m = foot.distance(eye);
            if from_eye_m < self.sign.drawn_m {
                take(Standing { foot, turn: home.turn, from_eye_m, number, plot: PlotKey::at(ring as u64, row, col, *cols) });
            }
        });
    }

    /// The letters of the sign of home `number` at `plot`.
    pub fn letters(&self, number: u32, plot: PlotKey) -> Vec<Set> {
        let s = &self.sign;
        let says = |t: &str| fill(t, &number.to_string(), &plot.house().to_string(), &plot.street().to_string());
        let mut sets = Vec::new();
        for (line, words) in [(s.number, says(&s.number_says)), (s.address, says(&s.address_says))] {
            let row = |c: char| s.letters.range(..=c).count();
            let known: Vec<(usize, f32)> = words.chars().filter_map(|c| Some((row(c), s.letters.get(&c)?.0))).collect();
            let wide: f32 = known.iter().map(|(_, w)| w + s.apart).sum::<f32>() - s.apart;
            // As tall as the file says, or less where the line would not fit between the board's edges.
            let times = (line.tall_m.min((s.board_m.0 - 0.04) / wide.max(0.01)) / LETTER_M * 100.0).floor().max(1.0) / 100.0;
            let tall = times * LETTER_M;
            let mut z = -wide * tall / 2.0;
            for (mesh, w) in known {
                sets.push(Set { mesh, at: Vec3::new(-s.board_m.2 - PROUD_M, line.up_m, z), times });
                z += (w + s.apart) * tall;
            }
        }
        sets
    }
}

#[cfg(test)]
#[path = "house_sign_tests.rs"]
mod tests;
