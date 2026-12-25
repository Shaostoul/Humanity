//! FLOWERS AT THE HOUSE (2026-12-25; docs/design/home-grid.md section 13.7): a box of them under every window that
//! looks out, and a tub on each side of every outside door.
//!
//! WHY. The operator, 2026-12-24: "We're living our entire lives on here so we want it to be fun lively beautiful
//! and morale boosting. Hence all the plants and art and animals."
//!
//! WHICH FLOWERS is one of a house's picks, as its roof is (`home_variety::FLOWERS_CHOICE`): the ship deals each home
//! a row of data/homes/finishes.ron's `flowers`, and a person picks their own on the Home page. One of the rows has no
//! flowers, and then no boxes stand there.
//!
//! WHERE THEY STAND is worked out from the building's own walls (`HomeStructure::planters`), so a new design has its
//! boxes too: under a window, on the side that is outdoors; beside a door, where there is room for a tub and it stands
//! in nobody's way. A home's never hang over the line into the next plot; a shared hall's may stand on the street it
//! is built along. They are only seen: nobody bumps into them, and nothing in them grows, drinks or is picked.
//!
//! WHAT THEY ARE MADE OF: a box, painted with the house's frames (`ShellPart::Trim`), and in it a mound of leaves with
//! the flowers on it, in colours of their own (`ShellPart::Flowers`), a mesh a colour. The mound's inside is a low dark
//! shape, so that a few hundred leaves over it look full. Near by a leaf is a leaf and a geranium's head six small
//! flowers; a home that stands as a copy of its design (plot_copies.rs) has a quarter of the leaves, each twice as
//! large, and heads of four sides, and one so far off that its frames are left out has none.
//!
//! WHAT IT COSTS: about 1,700 triangles a metre of box near by and 600 on a copy. A home has 3 to 5 m of them, so 5,000
//! to 8,000 near; the town hall, the mall and the commons 40 to 70 m each, 0.6 ms for all of them in view at the
//! 2.3 ns a triangle measured on the operator's card. Worked out, not measured yet.

use glam::Vec3;
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use crate::det_math::sin_cos;
use crate::home_exterior::{metre_box, plain_face, FRAME_LAP_M, FRAME_M};
use crate::home_fence::Chance;
use crate::home_structure::{merge, HomeStructure, InteriorWall, OpeningKind, ShellGroup, ShellPart};

type Mesh = (Vec<Vertex>, Vec<u32>);

/// One row of data/homes/finishes.ron's `flowers`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlowerRow {
    pub id: String,
    /// What a person reads for it.
    pub name: String,
    /// The flowers' colours, sRGB 0 to 255, each with how many of it there are against the others. None: no boxes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colours: Vec<((u8, u8, u8), u32)>,
    /// How wide one flower head is, centimetres.
    #[serde(default = "head_cm")]
    pub head_cm: f32,
    /// A head is a ball of many small flowers (a geranium's), not one open flower.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ball: bool,
    /// The colour of an open flower's middle, where it has one of its own (a daisy's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub middle: Option<(u8, u8, u8)>,
    /// How many flower heads a metre of box has.
    #[serde(default = "per_m")]
    pub per_m: f32,
    /// The leaves' colour.
    #[serde(default = "leaves")]
    pub leaves: (u8, u8, u8),
    /// How far the leaves hang down before the box, centimetres.
    #[serde(default)]
    pub hang_cm: f32,
}

fn head_cm() -> f32 {
    6.0
}
fn per_m() -> f32 {
    50.0
}
fn leaves() -> (u8, u8, u8) {
    (84, 128, 58)
}

impl FlowerRow {
    /// What is wrong with it, if anything.
    pub(crate) fn wrong(&self) -> Option<String> {
        let whole = |v: f32, lo: f32, hi: f32| v.is_finite() && (lo..=hi).contains(&v);
        if !whole(self.head_cm, 1.0, 15.0) {
            return Some(format!("a flower head must be 1 to 15 cm wide, not {}", self.head_cm));
        }
        if !whole(self.per_m, 0.0, 300.0) {
            return Some(format!("a metre of box holds up to 300 flower heads, not {}", self.per_m));
        }
        if !whole(self.hang_cm, 0.0, 40.0) {
            return Some(format!("the leaves hang up to 40 cm down, not {}", self.hang_cm));
        }
        None
    }
}

/// A window's sill is this high over its floor at least for a box to hang under it, metres.
const SILL_M: f32 = 0.5;
/// A box under a window: how tall it is, and how deep from the wall, metres.
const BOX_M: (f32, f32) = (0.18, 0.2);
/// A tub beside a door: how wide and deep it is, and how tall, metres.
const TUB_M: (f32, f32) = (0.38, 0.42);
/// From a door's frame to the tub beside it, metres.
const BESIDE_M: f32 = 0.08;
/// How far within the box's edge the mound of leaves begins, metres.
const BOARD_M: f32 = 0.018;
/// Leaves to a square metre of the mound.
const LEAVES_PER_M2: f32 = 850.0;
/// Of how many leaves one is drawn on a copy, twice as long and wide.
const ONE_IN: f32 = 4.0;
/// How far apart the mound's sections are, near by and on a copy, metres.
const SECTION_M: (f32, f32) = (0.11, 0.3);
/// How much of the leaves' light the mound's inside, between them, throws back.
const INSIDE: f32 = 0.42;

/// Where a box or a tub stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Planter {
    /// The middle of its back, by the wall, at the height of its rim.
    pub at: Vec3,
    /// The way along the wall, and the way out from it.
    pub along: Vec3,
    pub out: Vec3,
    /// How long it is along the wall, how tall, and how deep out from it, metres.
    pub size: Vec3,
}

impl Planter {
    /// The point `along` metres from its middle, `up` over its rim and `out` metres from the wall.
    fn point(&self, along: f32, up: f32, out: f32) -> Vec3 {
        self.at + self.along * along + Vec3::Y * up + self.out * out
    }
}

/// A wall's corner `a`, the way along it, its length and half its thickness with its frames.
fn line(wall: &InteriorWall) -> (Vec3, Vec3, f32, f32) {
    let (a, b) = (Vec3::new(wall.a.0, wall.base, wall.a.1), Vec3::new(wall.b.0, wall.base, wall.b.1));
    (a, (b - a).normalize_or_zero(), (b - a).length(), wall.resolved_thickness() * 0.5 + FRAME_M.1)
}

impl HomeStructure {
    /// Where the flowers stand: a box under each window that looks out and a tub on each side of each door to the
    /// ground outside.
    pub fn planters(&self) -> Vec<Planter> {
        // A home says which of its walls are the house's outside; a shared hall's are any but its glass ones.
        let home = self.walls.iter().any(|w| w.part == ShellPart::Walls);
        let glass = |w: &InteriorWall| Self::material_color(w.exposed_material())[3] < 0.999;
        let outer = |w: &InteriorWall| if home { w.part == ShellPart::Walls } else { w.part == ShellPart::Fixed && !glass(w) };
        let roofed = |p: Vec3| self.floors.iter().any(|s| (s.roof_eaves.is_some() || s.greenhouse.is_some()) && s.contains(p.x, p.z));
        // Whose ground a spot is: a home's own plot alone; a hall's, or the streets round it, but never the plot after
        // it round the floor (its high z).
        let ours = |p: Vec3| p.z <= self.depth && (!home || (p.x >= 0.0 && p.x <= self.width && p.z >= 0.0));
        // Hens eat them.
        let hens = |p: Vec3| {
            let on = |from: f32, size: f32, v: f32| v >= from && v <= from + size;
            self.zones.iter().any(|z| z.room_type.as_deref() == Some("ranch") && on(z.origin.0, z.size.0, p.x) && on(z.origin.2, z.size.2, p.z))
        };
        let mut out = Vec::new();
        for (n, wall) in self.walls.iter().enumerate().filter(|(_, w)| outer(w)) {
            let (a, along, len, half) = line(wall);
            let side = Vec3::new(-along.z, 0.0, along.x);
            for (k, o) in wall.openings.iter().enumerate() {
                let mid = a + along * (o.at + o.width * 0.5);
                // Out of doors on one side of it and indoors on the other.
                let reach = |w: Vec3| mid + w * (half + BOX_M.1);
                let way = match [side, -side].map(|w| roofed(reach(w))) {
                    [false, true] => side,
                    [true, false] => -side,
                    _ => continue,
                };
                if !ours(reach(way)) || hens(reach(way)) {
                    continue;
                }
                let face = way * half;
                if o.kind == OpeningKind::Window && o.sill >= SILL_M {
                    // Its rim right under the frame of the sill, and as long as that.
                    let rim = o.sill + FRAME_LAP_M - FRAME_M.0 - 0.005;
                    out.push((n, Planter { at: mid + face + Vec3::Y * rim, along, out: way, size: Vec3::new(o.width + 2.0 * (FRAME_M.0 - FRAME_LAP_M), BOX_M.0, BOX_M.1) }));
                }
                if o.kind == OpeningKind::Door && wall.base + o.sill < 0.1 {
                    let off = FRAME_M.0 + BESIDE_M + TUB_M.0 * 0.5;
                    for s in [o.at - off, o.at + o.width + off] {
                        let (from, to) = (s - TUB_M.0 * 0.5, s + TUB_M.0 * 0.5);
                        // Clear of the wall's ends and of what else opens in it down there.
                        let blocks = |i: usize, p: &crate::home_structure::Opening| i != k && p.sill < TUB_M.1 + 0.3 && p.at - FRAME_M.0 < to && p.at + p.width + FRAME_M.0 > from;
                        if from < 0.0 || to > len || wall.openings.iter().enumerate().any(|(i, p)| blocks(i, p)) {
                            continue;
                        }
                        out.push((n, Planter { at: a + along * s + face + way * 0.02 + Vec3::Y * TUB_M.1, along, out: way, size: Vec3::new(TUB_M.0, TUB_M.1, TUB_M.0) }));
                    }
                }
            }
        }
        // None in another wall, where two meet in a corner.
        let clear = |n: usize, p: &Planter| {
            self.walls.iter().enumerate().filter(|(i, w)| *i != n && w.base < p.at.y && w.top() > p.at.y - p.size.y).all(|(_, w)| {
                let (a, along, len, half) = line(w);
                [-0.5, 0.0, 0.5].iter().flat_map(|x| [0.1, 0.5, 1.0].map(|z| p.point(p.size.x * x, 0.0, p.size.z * z))).all(|q| {
                    let off = Vec3::new(q.x - a.x, 0.0, q.z - a.z);
                    let s = off.dot(along);
                    s < -half || s > len + half || (off - along * s).length() > half
                })
            })
        };
        out.into_iter().filter(|(n, p)| clear(*n, p)).map(|(_, p)| p).collect()
    }

    /// The boxes and tubs of this body with `row`'s flowers in them, in the body's own metres: the boards, painted with the
    /// frames, then what is in them, a mesh a colour. `near`: as you see them close by, else as a copy has them.
    pub fn bake_flowers(&self, row: &FlowerRow, near: bool) -> Vec<ShellGroup> {
        if row.colours.is_empty() {
            return Vec::new();
        }
        let wood = Self::material_color(3);
        let (mut boxes, mut inside, mut green, mut middles) = (Mesh::default(), Mesh::default(), Mesh::default(), Mesh::default());
        let mut heads = vec![Mesh::default(); row.colours.len()];
        for (n, p) in self.planters().iter().enumerate() {
            let mut chance = Chance((n as u32 + 1).wrapping_mul(0x2f1b_3c6d));
            let flat = |along: f32| p.point(along * p.size.x * 0.5, -p.at.y, p.size.z * 0.5);
            merge(&mut boxes, metre_box(flat(-1.0), flat(1.0), p.at.y - p.size.y, p.size.y, p.size.z));
            let mound = Mound::of(p, row.hang_cm / 100.0, near, &mut chance);
            mound.inside(&mut inside);
            leaves_on(&mut green, &mound, near, &mut chance);
            heads_on(&mut heads, &mut middles, &mound, p, row, near, &mut chance);
        }
        let plain = |part: ShellPart, (vertices, indices): Mesh, colour: [f32; 3]| ShellGroup { part, vertices, indices, colour };
        let linear = |c: (u8, u8, u8)| [c.0, c.1, c.2].map(humanity_core::run_materials::srgb_to_linear);
        let mut out = vec![
            plain(ShellPart::Trim, boxes, [wood[0], wood[1], wood[2]]),
            plain(ShellPart::Flowers, inside, linear(row.leaves).map(|c| c * INSIDE)),
            plain(ShellPart::Flowers, green, linear(row.leaves)),
        ];
        out.extend(heads.into_iter().zip(&row.colours).map(|(m, (c, _))| plain(ShellPart::Flowers, m, linear(*c))));
        out.extend(row.middle.map(|c| plain(ShellPart::Flowers, middles, linear(c))));
        out.retain(|g| !g.indices.is_empty());
        out
    }
}

/// The shape the leaves lie on: sections across the box, each from the wall over the top to the front and down before it.
struct Mound {
    sections: Vec<[Vec3; 6]>,
    /// How many steps each section has: 4, and one more where the leaves hang down.
    steps: usize,
    area: f32,
}

impl Mound {
    /// The mound in `p`, its leaves hanging up to `hang` metres down before it.
    fn of(p: &Planter, hang: f32, near: bool, chance: &mut Chance) -> Self {
        let (half, deep) = (p.size.x * 0.5 - BOARD_M, p.size.z);
        let high = 0.05 + 0.3 * deep;
        let n = (2.0 * half / if near { SECTION_M.0 } else { SECTION_M.1 }).round().max(2.0) as usize;
        let sections = (0..=n)
            .map(|i| {
                let across = 2.0 * i as f32 / n as f32 - 1.0;
                let end = across * across * across * across;
                let h = high * chance.within(0.75, 1.2) * (1.0 - 0.85 * end);
                let down = hang * chance.within(0.35, 1.0);
                [(0.0, 0.0), (0.92 * h, 0.25 * deep), (h, 0.6 * deep), (0.62 * h, 0.98 * deep), (0.0, deep + 0.035), (-down, deep + 0.03)].map(|(up, out)| p.point(across * half, up, out))
            })
            .collect();
        Self { sections, steps: if hang > 0.0 { 5 } else { 4 }, area: 2.0 * half * (0.95 * deep + 1.4 * high + 0.7 * hang) }
    }

    /// The four corners of the piece between sections `i` and `i + 1` at step `j`, and the way it faces, out of the mound.
    fn piece(&self, i: usize, j: usize) -> ([Vec3; 4], Vec3) {
        let (a, b) = (&self.sections[i], &self.sections[i + 1]);
        let corners = [a[j], b[j], b[j + 1], a[j + 1]];
        let normal = (corners[2] - corners[0]).cross(corners[3] - corners[1]).normalize_or(Vec3::Y);
        // Its sections run along the wall one way or the other; outward is up, or away from where the last step began.
        let out = Vec3::Y + (a[4] - a[0]).normalize_or_zero();
        (corners, if normal.dot(out) < 0.0 { -normal } else { normal })
    }

    /// The dark shape itself.
    fn inside(&self, mesh: &mut Mesh) {
        for i in 0..self.sections.len() - 1 {
            for j in 0..self.steps {
                let (corners, normal) = self.piece(i, j);
                plain_face(mesh, corners, normal);
            }
        }
    }

    /// Somewhere on it, and the way it faces there. Hardly ever right by the wall, where nobody sees it.
    fn spot(&self, chance: &mut Chance) -> (Vec3, Vec3) {
        let within = |v: f32, n: usize| {
            let k = (v as usize).min(n - 1);
            (k, v - k as f32)
        };
        let n = self.sections.len() - 1;
        let (i, u) = within(chance.next() * n as f32, n);
        let (j, v) = within(chance.within(0.35, self.steps as f32), self.steps);
        let ([a, b, c, d], normal) = self.piece(i, j);
        (a.lerp(b, u).lerp(d.lerp(c, u), v), normal)
    }
}

/// The leaves on `mound`, their tips hanging.
fn leaves_on(green: &mut Mesh, mound: &Mound, near: bool, chance: &mut Chance) {
    let (share, large) = if near { (1.0, 1.0) } else { (1.0 / ONE_IN, 2.0) };
    for _ in 0..(mound.area * LEAVES_PER_M2 * share).round() as usize {
        let (at, out) = mound.spot(chance);
        let normal = (out + Vec3::Y * 0.25 + chance.way() * 0.55).normalize_or(out);
        let way = Vec3::NEG_Y * 0.8 + chance.way();
        let way = (way - normal * way.dot(normal)).normalize_or(normal.any_orthonormal_vector());
        let long = chance.within(0.05, 0.07) * large;
        let wide = long * 0.72;
        let middle = at + out * chance.within(0.004, 0.028);
        let (tip, side, fold) = (way * (long * 0.5), normal.cross(way) * (wide * 0.5), normal * (wide * 0.12));
        crate::home_exterior::smooth_face(green, [middle - tip, middle + side - fold, middle + tip, middle - side - fold], [[0.0; 2]; 4], [normal; 4]);
    }
}

/// The flower heads on `p`'s `mound`, each in the mesh of its colour, and the `middles` of those that have one of their own.
fn heads_on(heads: &mut [Mesh], middles: &mut Mesh, mound: &Mound, p: &Planter, row: &FlowerRow, near: bool, chance: &mut Chance) {
    let all: u32 = row.colours.iter().map(|c| c.1).sum();
    let r = row.head_cm / 200.0;
    // As many a metre as the row says in a box, and in a tub as many to its depth.
    for _ in 0..((p.size.x - 2.0 * BOARD_M) * row.per_m * p.size.z / BOX_M.1).round() as usize {
        let (at, out) = mound.spot(chance);
        let at = at + out * chance.within(0.02, 0.05);
        let mut left = (chance.next() * all as f32) as u32;
        let colour = row.colours.iter().position(|c| {
            let here = left < c.1;
            left = left.saturating_sub(c.1);
            here
        });
        let Some(mesh) = colour.and_then(|c| heads.get_mut(c)) else { continue };
        let up = (out + Vec3::Y * 0.35 + chance.way() * 0.35).normalize_or(out);
        if !near {
            flower(mesh, at, up, r, 4, 0.5, chance.next());
        } else if !row.ball {
            flower(mesh, at, up, r, if row.head_cm < 3.0 { 4 } else { 6 }, 0.3, chance.next());
            if row.middle.is_some() {
                flower(middles, at + up * (r * 0.08), up, r * 0.32, 4, 0.2, chance.next());
            }
        } else {
            // A ball of six: one on top and five round it.
            let side = up.any_orthonormal_vector();
            let other = up.cross(side);
            for k in 0..6 {
                let (s, c) = sin_cos(k as f32 * std::f32::consts::TAU / 5.0);
                let way = if k == 5 { up } else { (up * 0.6 + side * c + other * s).normalize_or(up) };
                flower(mesh, at + way * (r * 0.55), way, r * 0.55, 4, 0.35, chance.next());
            }
        }
    }
}

/// A flower `r` metres across its half at `at`, open toward `up`, of `petals` petals, its edge as much of `r` lower than its
/// middle as `drop` says. `turn`, 0 to 1, is how it is turned.
fn flower(mesh: &mut Mesh, at: Vec3, up: Vec3, r: f32, petals: u32, drop: f32, turn: f32) {
    let side = up.any_orthonormal_vector();
    let other = up.cross(side);
    let base = mesh.0.len() as u32;
    let mut put = |p: Vec3, n: Vec3| mesh.0.push(Vertex { position: p.to_array(), normal: n.to_array(), uv: [0.0; 2] });
    put(at, up);
    let step = std::f32::consts::TAU / petals as f32;
    // A petal is as wide as the way to the next at its end, so that together they are one round flower.
    for k in 0..petals {
        let (s, c) = sin_cos((k as f32 + turn) * step);
        let way = side * c + other * s;
        put(at + way * r - up * (r * drop), (up + way * drop).normalize_or(up));
    }
    mesh.1.extend((0..petals).flat_map(|k| [base, base + 1 + k, base + 1 + (k + 1) % petals]));
}

#[cfg(test)]
#[path = "window_flowers_tests.rs"]
mod tests;
