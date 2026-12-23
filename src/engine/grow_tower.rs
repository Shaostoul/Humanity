//! THE GROW TOWER'S BODY (2026-12-22): a column of stacked sections standing on its reservoir under a
//! cap, with a net cup for every plant it holds.
//!
//! WHY. A tower was drawn as a bare green cylinder, and its plants stood on its side with nothing under
//! them. The real one is a food-safe pipe with a port for each net cup, a pump in a reservoir at its
//! foot and a cap that lets the water back down over the roots (its bill of materials, `parts` in
//! data/towers/aeroponic_configs.ron). It is made here from that file's numbers and not modelled,
//! because the plants stand by the same numbers: `Helix::cup` says where a cup is for the column, for
//! what fills the cup and for the plant in it, so a tower edited in Notepad (taller, more cups,
//! another reservoir) stays whole.
//!
//! Pure geometry, base at y = 0 and centred on x and z, as every machine's body is.

use glam::Vec3;
use humanity_core::vertex::Vertex;
use std::f32::consts::{PI, TAU};

/// Where a tower's cups are, and how big its parts are, metres: data/towers/aeroponic_configs.ron's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Helix {
    pub slots: u32,
    pub turns: f32,
    pub height_m: f32,
    /// The column's own radius.
    pub radius_m: f32,
    /// The radius of a cup's mouth.
    pub cup_r: f32,
    /// The radius of the reservoir the column stands on.
    pub reservoir_r: f32,
}

/// How tall the reservoir is, metres: low, so the first cups are in reach of its lid.
const RESERVOIR_M: f32 = 0.25;
/// From the reservoir's lid to the lowest cup, and from the highest to the top of the cap.
const FOOT_ROOM_M: f32 = 0.1;
const HEAD_ROOM_M: f32 = 0.15;
/// One stacked section, about what a home printer or a cut of pipe makes.
const SECTION_M: f32 = 0.3;
/// How far a cup leans out of the column, radians: the 45 degrees the ports are cut at.
const CUP_LEAN: f32 = PI / 4.0;
/// How deep a cup goes into the column, in mouth radii: a 3 inch net cup is about as deep as wide.
const CUP_DEEP: f32 = 2.0;
/// How far the filling lies under the cup's rim, metres.
const FILL_DOWN_M: f32 = 0.008;
/// Sides of the column and of a cup.
const COLUMN_SIDES: u32 = 28;
const CUP_SIDES: u32 = 10;

type Mesh = (Vec<Vertex>, Vec<u32>);

impl Helix {
    pub fn of(c: &crate::gui::TowerConfig) -> Self {
        Helix {
            slots: c.slots.max(1),
            turns: c.helix_turns,
            height_m: c.height_m.max(0.6),
            radius_m: (c.diameter_m * 0.5).max(0.03),
            cup_r: (c.cup_m * 0.5).max(0.01),
            // A round tank of so many litres, `RESERVOIR_M` tall, never narrower than the column on it.
            reservoir_r: (c.reservoir_l.max(0.0) / 1000.0 / (PI * RESERVOIR_M)).sqrt().max(c.diameter_m * 0.5 + 0.015),
        }
    }

    /// The tower the catalog machine `machine` is ("aeroponic_tower_<a design's id>"), if it is one.
    pub fn of_machine(designs: &[crate::gui::TowerConfig], machine: &str) -> Option<Self> {
        let id = machine.strip_prefix("aeroponic_tower_")?;
        designs.iter().find(|t| t.id == id).map(Self::of)
    }

    /// The angle of cup `slot` round the column, radians from +x toward +z.
    pub fn angle(&self, slot: u32) -> f32 {
        slot as f32 / self.slots.max(1) as f32 * self.turns * TAU
    }

    /// Where the plant in cup `slot` stands, from the tower's foot: the middle of the cup's filling.
    pub fn cup(&self, slot: u32) -> Vec3 {
        let first = RESERVOIR_M + FOOT_ROOM_M;
        let y = first + slot as f32 / self.slots.max(1) as f32 * (self.height_m - HEAD_ROOM_M - first);
        self.outward(slot) * (self.radius_m + self.cup_r * 0.75) + Vec3::Y * y
    }

    fn outward(&self, slot: u32) -> Vec3 {
        let a = self.angle(slot);
        Vec3::new(a.cos(), 0.0, a.sin())
    }

    /// The way cup `slot` points: up and out.
    fn axis(&self, slot: u32) -> Vec3 {
        self.outward(slot) * CUP_LEAN.sin() + Vec3::Y * CUP_LEAN.cos()
    }

    /// The reservoir, the column's sections, its cap and its empty cups.
    pub fn body(&self) -> Mesh {
        let (r, tank, h) = (self.radius_m, self.reservoir_r, self.height_m);
        // The outline from the floor to the middle of the top, turned round the upright.
        let mut line = vec![(tank, 0.0), (tank, RESERVOIR_M - 0.015), (tank - 0.015, RESERVOIR_M), (r, RESERVOIR_M)];
        let top = h - 0.06;
        let sections = ((top - RESERVOIR_M) / SECTION_M).round().max(1.0) as u32;
        for k in 1..sections {
            // The lip where one section sits in the next.
            let y = RESERVOIR_M + (top - RESERVOIR_M) * k as f32 / sections as f32;
            line.extend([(r, y - 0.008), (r + 0.006, y - 0.005), (r + 0.006, y + 0.005), (r, y + 0.008)]);
        }
        line.extend([(r, top), (r + 0.012, top), (r + 0.012, top + 0.025), (0.0, h)]);
        let mut m = Mesh::default();
        turned(&mut m, Vec3::ZERO, Vec3::Y, &line, COLUMN_SIDES);
        for slot in 0..self.slots {
            let (axis, c) = (self.axis(slot), self.cup_r);
            // Its outside from deep in the column to the rim, and its inside back down to the filling.
            let foot = self.cup(slot) + axis * (FILL_DOWN_M - c * CUP_DEEP);
            let deep = c * CUP_DEEP;
            turned(&mut m, foot, axis, &[(c * 0.75, 0.0), (c, deep), (c - 0.004, deep), (c - 0.005, deep - FILL_DOWN_M)], CUP_SIDES);
        }
        m
    }

    /// What fills the cups, clay pebbles, a disc in each, for a tower whose foot is at `at`.
    pub fn filling(&self, at: Vec3) -> Mesh {
        let mut m = Mesh::default();
        for slot in 0..self.slots {
            turned(&mut m, at + self.cup(slot), self.axis(slot), &[(self.cup_r - 0.005, 0.0), (0.0, 0.004)], CUP_SIDES);
        }
        m
    }
}

/// Add the surface `line` makes turned about `axis` through `foot`: each point is (metres from the
/// axis, metres along it), in order, seen from the side that lies left of the line going up.
fn turned((v, ix): &mut Mesh, foot: Vec3, axis: Vec3, line: &[(f32, f32)], sides: u32) {
    // Two directions across the axis: with the axis upright they are x and z.
    let across = if axis.z.abs() < 0.9 { Vec3::Z.cross(axis) } else { Vec3::X.cross(axis) }.normalize();
    let along = across.cross(axis);
    let (p, q) = if axis.y > 0.999 { (Vec3::X, Vec3::Z) } else { (across, along) };
    for w in line.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        let slope = Vec3::new(y1 - y0, r0 - r1, 0.0).normalize_or_zero();
        if slope == Vec3::ZERO {
            continue;
        }
        let first = v.len() as u32;
        for k in 0..=sides {
            let u = k as f32 / sides as f32;
            let (s, c) = (u * TAU).sin_cos();
            let round = p * c + q * s;
            let normal = (round * slope.x + axis * slope.y).to_array();
            for (r, y, t) in [(r0, y0, 1.0), (r1, y1, 0.0)] {
                v.push(Vertex { position: (foot + round * r + axis * y).to_array(), normal, uv: [u, t] });
            }
        }
        for k in 0..sides {
            let (b0, t0, b1, t1) = (first + 2 * k, first + 2 * k + 1, first + 2 * k + 2, first + 2 * k + 3);
            // A ring closed to a point has one triangle a side, not two.
            if r0 > 0.0 {
                ix.extend([b0, t0, b1]);
            }
            if r1 > 0.0 {
                ix.extend([b1, t0, t1]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Vec<crate::gui::TowerConfig> {
        crate::gui::load_tower_configs(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))
    }

    fn corners(m: &Mesh) -> Vec<Vec3> {
        m.0.iter().map(|v| Vec3::from(v.position)).collect()
    }

    /// A TOWER IS WHAT ITS FILE SAYS: as tall as its height, no wider at the floor than its reservoir,
    /// every face turned outward, few enough triangles for sixteen in a room, and its tank holding its
    /// litres.
    #[test]
    fn a_shipped_tower_is_as_its_file_says() {
        let all = shipped();
        assert_eq!(all.len(), 2, "the two shipped towers");
        for c in &all {
            let h = Helix::of(c);
            let m = h.body();
            let at = corners(&m);
            let top = at.iter().map(|p| p.y).fold(0.0, f32::max);
            assert!((top - c.height_m).abs() < 1e-3 && at.iter().all(|p| p.y > -1e-4), "{}: {top} m tall of {}", c.id, c.height_m);
            let litres = PI * h.reservoir_r * h.reservoir_r * RESERVOIR_M * 1000.0;
            assert!((litres - c.reservoir_l).abs() < c.reservoir_l * 0.2, "{}: a tank of {litres:.0} L for {}", c.id, c.reservoir_l);
            for t in m.1.chunks_exact(3) {
                let [a, b, d] = [0, 1, 2].map(|k| at[t[k] as usize]);
                let face = (b - a).cross(d - a);
                let said = Vec3::from(m.0[t[0] as usize].normal);
                assert!(face.dot(said) > 0.0, "{}: a face turned away from its normal at {a}", c.id);
            }
            assert!(m.1.len() / 3 < 6000, "{}: {} triangles", c.id, m.1.len() / 3);
        }
    }

    /// EVERY PLANT STANDS IN A CUP: each slot's plant stands where its cup's filling lies, inside the
    /// cup's rim, outside the column, clear of the tank below and the cap above, and no two cups touch.
    #[test]
    fn every_plant_stands_in_a_cup_of_its_own() {
        for c in &shipped() {
            let h = Helix::of(c);
            let foot = Vec3::new(3.0, 1.0, -2.0);
            let fill = corners(&h.filling(foot));
            let per = fill.len() / h.slots as usize;
            for s in 0..h.slots {
                let stands = foot + h.cup(s);
                let disc = &fill[s as usize * per..(s as usize + 1) * per];
                assert!(disc.iter().all(|p| p.distance(stands) < h.cup_r), "{} cup {s}: its filling lies round the plant", c.id);
                let p = h.cup(s);
                assert!(p.y > RESERVOIR_M + h.cup_r && p.y < h.height_m - 0.06 - h.cup_r, "{} cup {s} at {} m", c.id, p.y);
                assert!(Vec3::new(p.x, 0.0, p.z).length() > h.radius_m, "{} cup {s} is outside the column", c.id);
                for o in 0..s {
                    let gap = h.cup(o).distance(p) - 2.0 * h.cup_r;
                    assert!(gap > 0.0, "{}: cups {o} and {s} run into each other by {:.0} mm", c.id, -gap * 1000.0);
                }
            }
        }
    }
}
