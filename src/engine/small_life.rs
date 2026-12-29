//! THE BUTTERFLIES AND THE BEES AT THE FLOWERS (2026-12-25; docs/design/home-grid.md section 13.7). Which kinds come, how
//! large each is, when and to how many of the flowers is `visitors` in data/ship/lawns.ron; the flowers are the lawns'
//! (src/engine/lawns.rs), which asks here where each visitor is.
//!
//! WHAT IT IS. A few of the flowers near the eye have a visitor, dealt by the flower's own place: always the same one at the same
//! flower. A butterfly sits on it, slowly opening its wings, flies a round and comes back; a bee does the same in small quick
//! rounds. Where it is follows from the clock and the flower alone (`Visit::now`), so nothing is kept, simulated, saved or
//! sent. It never leaves the ground its flower stands on, and so never goes through a wall. By day only, and none at a flower
//! that is not drawn: a home shut out of sight has none.
//!
//! THE BUDGET: `most` visitors a frame, each under 200 triangles: at 40 of them 0.02 ms on an RTX 4070 and next to no processor time.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};
use humanity_core::run_materials::srgb_to_linear;
use humanity_ship::lawns::{Flier, Visitor};
use humanity_terrain::plant_mesh::{Organ, PlantMeshBuilder};

use crate::renderer::lattice_noise::lattice_hash;

/// One visitor at its flower, ship metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Visit {
    /// The flower's foot, which says who comes, and its head, where they sit.
    pub foot: Vec3,
    pub head: Vec3,
    /// The ground the flower stands on: they stay over it.
    pub lo: Vec3,
    pub hi: Vec3,
}

/// Where a visitor is and how it holds itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pose {
    pub at: Vec3,
    /// Which way its head points, about the upright.
    pub yaw: f32,
    /// How far each wing stands up from flat, radians.
    pub wings: f32,
}

impl Visit {
    /// A number of its own, 0 to 1: the `n`th.
    pub fn own(&self, n: i32) -> f32 {
        lattice_hash((self.foot.x * 64.0).floor() as i32 + n * 7919, (self.foot.z * 64.0).floor() as i32 - n * 104_729)
    }

    /// Which of `kinds` comes to it.
    pub fn who(&self, kinds: &[Visitor]) -> Option<usize> {
        let mut left = self.own(0) * kinds.iter().map(|k| k.share).sum::<f32>();
        kinds.iter().position(|k| {
            left -= k.share;
            left < 0.0
        })
    }

    /// Where it is at `clock` seconds.
    pub fn now(&self, is: Flier, clock: f64) -> Pose {
        let quick = is == Flier::Bee;
        // Each round and the rest after it, and how much of that is rest.
        let every = if quick { 7.0 + 6.0 * self.own(1) } else { 16.0 + 10.0 * self.own(1) };
        let rest = if quick { 0.5 } else { 0.3 + 0.2 * self.own(2) };
        let share = ((clock / f64::from(every) + f64::from(self.own(3))).fract()) as f32;
        let heading = |v: f32| {
            let d = self.round(quick, (v + 0.004).min(1.0)) - self.round(quick, (v + 0.004).min(1.0) - 0.004);
            d.x.atan2(d.z)
        };
        if share < rest {
            // As it came down. A butterfly opens and closes its wings at leisure, a bee holds its own.
            let open = (clock * 1.1 + f64::from(self.own(4) * TAU)).rem_euclid(f64::from(TAU)) as f32;
            return Pose { at: self.head, yaw: heading(1.0), wings: if quick { 0.0 } else { 0.75 + 0.6 * open.sin() } };
        }
        let v = (share - rest) / (1.0 - rest);
        let beat = (clock * 7.0).fract() as f32 * TAU;
        Pose { at: self.head + self.round(quick, v), yaw: heading(v), wings: if quick { 0.0 } else { 0.35 + 0.85 * beat.sin() } }
    }

    /// How far from its flower it is, `v` of the way through its round: at both ends on it.
    fn round(&self, quick: bool, v: f32) -> Vec3 {
        let out = (PI * v).sin().max(0.0);
        let (wide, turns) = if quick { (0.18 + 0.3 * self.own(5), 2.0) } else { (0.4 + 0.5 * self.own(5), 1.2) };
        let way = if self.own(6) < 0.5 { -1.0 } else { 1.0 };
        let a = TAU * (self.own(7) + way * (turns + self.own(8)) * v);
        let high = if quick { 0.1 } else { 0.2 + 0.4 * self.own(9) };
        // A butterfly's way goes up and down as well.
        let bob = if quick { 0.02 } else { 0.09 } * (TAU * v * 13.0).sin();
        // What is left to the ground's edge bends its way before it gets there.
        let kept = |d: f32, lo: f32, hi: f32| {
            let room = (if d > 0.0 { hi } else { lo }).max(0.02);
            room * (d / room).tanh()
        };
        let (x, z) = (a.cos() * wide * out, a.sin() * wide * out);
        Vec3::new(kept(x, self.head.x - self.lo.x, self.hi.x - self.head.x), (high + bob) * out, kept(z, self.head.z - self.lo.z, self.hi.z - self.head.z))
    }
}

/// The turns of what `kind`'s mesh is drawn with at `pose`: a butterfly's is a wing with half its body, drawn once for each side; a
/// bee's is all of it.
pub(super) fn turns(is: Flier, pose: &Pose) -> Vec<Quat> {
    let yaw = Quat::from_rotation_y(pose.yaw);
    match is {
        Flier::Bee => vec![yaw],
        Flier::Butterfly => vec![yaw * Quat::from_rotation_z(pose.wings), yaw * Quat::from_rotation_z(PI - pose.wings)],
    }
}

/// `kind`'s mesh, at its real size, its head towards +z: vertices and indices.
pub(super) fn mesh(kind: &Visitor) -> (Vec<humanity_core::vertex::Vertex>, Vec<u32>) {
    let mut b = PlantMeshBuilder::new();
    let colours = kind.colours.map(|c| [c.0, c.1, c.2].map(srgb_to_linear));
    match kind.is {
        Flier::Butterfly => butterfly(&mut b, kind.size_mm * 0.0005, colours),
        Flier::Bee => bee(&mut b, kind.size_mm * 0.001, colours),
    }
    (b.vertices, b.indices)
}

/// A fore wing's outline and a hind wing's, as shares of the wing's length: out from the body, and forward.
const FORE: [(f32, f32); 7] = [(0.03, 0.1), (0.4, 0.44), (0.82, 0.64), (1.0, 0.56), (0.93, 0.28), (0.72, 0.04), (0.3, -0.06)];
const HIND: [(f32, f32); 7] = [(0.03, 0.02), (0.45, 0.0), (0.74, -0.18), (0.72, -0.48), (0.48, -0.7), (0.2, -0.6), (0.04, -0.28)];

/// The right half of a butterfly, its wing flat and `long` metres: the wings' colour, their edge's, and a spot's on each.
fn butterfly(b: &mut PlantMeshBuilder, long: f32, [wing, edge, spot]: [[f32; 3]; 3]) {
    b.set_organ(Organ::Leaf);
    for (outline, under) in [(FORE, 0.0), (HIND, -0.0006)] {
        let middle = outline.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0 / 7.0, m.1 + p.1 / 7.0));
        let at = |n: usize, share: f32, over: f32| {
            let p = outline[n % 7];
            [(middle.0 + (p.0 - middle.0) * share) * long, under + over, (middle.1 + (p.1 - middle.1) * share) * long]
        };
        for n in 0..7 {
            // The edge is as broad as a fifth of the wing at its rim, and there is none along the body.
            let inner = |k: usize| if (1..=4).contains(&(k % 7)) { 0.78 } else { 1.0 };
            b.tri2([middle.0 * long, under, middle.1 * long], at(n + 1, inner(n + 1), 0.0), at(n, inner(n), 0.0), wing);
            b.tri2(at(n, inner(n), 0.0), at(n + 1, inner(n + 1), 0.0), at(n + 1, 1.0, 0.0), edge);
            b.tri2(at(n, inner(n), 0.0), at(n + 1, 1.0, 0.0), at(n, 1.0, 0.0), edge);
        }
        let eye = |x: f32, z: f32, over: f32| [(middle.0 + 0.16 + x) * long, under + over, (middle.1 + z) * long];
        for over in [0.0003, -0.0003] {
            b.tri2(eye(-0.07, 0.0, over), eye(0.0, 0.08, over), eye(0.07, 0.0, over), spot);
            b.tri2(eye(-0.07, 0.0, over), eye(0.07, 0.0, over), eye(0.0, -0.08, over), spot);
        }
    }
    // Half its body.
    b.set_organ(Organ::Plain);
    let dark = [0.02, 0.016, 0.012];
    let (wide, high) = (0.05 * long, 0.05 * long);
    let along = [(0.4, 0.4), (0.12, 1.0), (-0.16, 0.8), (-0.55, 0.3)];
    for w in along.windows(2) {
        let ring = |(z, s): (f32, f32)| [[0.0, high * s, z * long], [wide * s, 0.0, z * long], [0.0, -high * s, z * long]];
        let (a, c) = (ring(w[0]), ring(w[1]));
        for k in 0..2 {
            b.tri2(a[k], a[k + 1], c[k + 1], dark);
            b.tri2(a[k], c[k + 1], c[k], dark);
        }
    }
}

/// A bee `long` metres from head to tail: its fore part's colour, its band's, and its tail's.
fn bee(b: &mut PlantMeshBuilder, long: f32, [fore, band, tail]: [[f32; 3]; 3]) {
    const SIDES: usize = 6;
    b.set_organ(Organ::Plain);
    // How far along it, how thick there, and the colour from there on.
    let dark = [0.012, 0.01, 0.008];
    let rings = [(0.5, 0.05, dark), (0.4, 0.15, dark), (0.28, 0.19, fore), (0.05, 0.25, dark), (-0.08, 0.24, band), (-0.2, 0.23, dark), (-0.34, 0.16, tail), (-0.5, 0.02, tail)];
    let round = |(z, r, _): (f32, f32, [f32; 3]), k: usize| {
        let a = TAU * k as f32 / SIDES as f32;
        [a.cos() * r * long, a.sin() * r * long, z * long]
    };
    for w in rings.windows(2) {
        for k in 0..SIDES {
            b.tri2(round(w[0], k), round(w[0], k + 1), round(w[1], k + 1), w[0].2);
            b.tri2(round(w[0], k), round(w[1], k + 1), round(w[1], k), w[0].2);
        }
    }
    // Its wings, up and back.
    b.set_organ(Organ::Leaf);
    for side in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| [side * x * long, y * long, z * long];
        let (root, front, tip, back) = (at(0.08, 0.2, 0.1), at(0.4, 0.42, 0.12), at(0.68, 0.46, -0.12), at(0.36, 0.34, -0.2));
        b.tri2(root, front, tip, [0.5, 0.5, 0.46]);
        b.tri2(root, tip, back, [0.42, 0.42, 0.4]);
    }
}

#[cfg(test)]
#[path = "small_life_tests.rs"]
mod tests;
