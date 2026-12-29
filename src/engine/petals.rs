//! THE PETALS UNDER A TREE IN FLOWER (2026-12-25; docs/design/home-grid.md section 13.7): they lie in the grass under it, thinner the
//! farther from its trunk, and now and then one comes down.
//!
//! Which trees: those that stand near the eye in a garden and are in flower by their row of data/plants_visual.ron
//! (`plot_gardens::blossoms`), in that row's colour. The lawns draw them (src/engine/lawns.rs), as copies of a few patches on the
//! grounds that something grows on. Where each lies follows from its place, and where a falling one is from the clock, so nothing is
//! simulated, saved or sent.
//!
//! THE BUDGET: 5,000 triangles a tree within `TO_M`, 0.01 ms; three or four such trees are the most that stand so close.

use std::f32::consts::TAU;

use glam::{EulerRot, Quat, Vec3};
use humanity_core::vertex::Vertex;
use humanity_terrain::plant_mesh::{Organ, PlantMeshBuilder};

use crate::renderer::lattice_noise::lattice_hash;

/// How far from the eye they are drawn, metres.
pub(super) const TO_M: f32 = 16.0;
/// How many are in the air under one tree.
pub(super) const FALLING: i32 = 9;
/// How many patches of them there are.
pub(super) const PATCHES: u32 = 3;
/// How many lie in a patch, half a metre square, and how long one is, metres (a cherry's is 12 to 18 mm).
const IN_A_PATCH: i32 = 22;
const LONG_M: f32 = 0.015;

/// A tree in flower.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Blossom {
    /// Its foot, ship metres.
    pub foot: Vec3,
    /// How far round its trunk its petals lie, and how high its crown is, metres.
    pub reach: f32,
    pub tall: f32,
    /// Its flowers' colour, linear.
    pub colour: Vec3,
}

impl Blossom {
    /// How many of the patches `away` from its trunk are there, 0 to 1.
    pub fn thick(&self, away: f32) -> f32 {
        ((1.0 - away / self.reach) * 2.2).clamp(0.0, 0.92)
    }

    /// The `n`th in the air, `clock` seconds in: where it is and how it lies.
    pub fn falling(&self, n: i32, clock: f64) -> (Vec3, Quat) {
        let own = |k: i32| lattice_hash((self.foot.x * 16.0).floor() as i32 + n * 911, (self.foot.z * 16.0).floor() as i32 + k * 7919);
        // Down from somewhere in the crown at about half a metre a second.
        let from = self.tall * (0.35 + 0.45 * own(0));
        let every = f64::from(from / (0.4 + 0.25 * own(1)));
        let down = (clock / every + f64::from(own(2))).fract() as f32;
        let (a, out) = (TAU * own(3), self.reach * 0.8 * own(4).sqrt());
        // It sways to and fro on its way, less as it comes to rest.
        let sway = (1.0 - down) * 0.35;
        let swing = TAU * (own(5) + down * (1.5 + 1.5 * own(6)));
        let at = Vec3::new(a.cos() * out + swing.sin() * sway, from * (1.0 - down), a.sin() * out + (swing * 0.8).cos() * sway);
        (self.foot + at, Quat::from_euler(EulerRot::YXZ, swing * 0.5, swing.sin() * 0.9, (swing * 1.3).cos() * 0.8))
    }
}

/// One petal lying at `at`, turned `yaw`, folded a little along its middle.
fn petal(b: &mut PlantMeshBuilder, at: Vec3, yaw: f32, long: f32, light: f32) {
    let turn = Quat::from_rotation_y(yaw);
    let p = |x: f32, y: f32, z: f32| (at + turn * (Vec3::new(x, y, z) * long)).to_array();
    let (foot, tip, left, right) = (p(0.0, 0.0, -0.5), p(0.0, 0.03, 0.5), p(-0.4, 0.16, 0.12), p(0.4, 0.16, 0.12));
    b.tri2(foot, left, tip, [light, light, light]);
    b.tri2(foot, tip, right, [light, light * 0.97, light * 0.98]);
}

/// One petal, to fall: white, and coloured by its copy.
pub(super) fn one() -> (Vec<Vertex>, Vec<u32>) {
    let mut b = PlantMeshBuilder::new();
    b.set_organ(Organ::Leaf);
    petal(&mut b, Vec3::ZERO, 0.0, LONG_M, 1.0);
    (b.vertices, b.indices)
}

/// The `n`th patch of them, half a metre square round its middle.
pub(super) fn patch(n: u32) -> (Vec<Vertex>, Vec<u32>) {
    let mut b = PlantMeshBuilder::new();
    b.set_organ(Organ::Leaf);
    for k in 0..IN_A_PATCH {
        let own = |i: i32| lattice_hash(k * 131 + n as i32 * 5003, i * 7919 + 17);
        let at = Vec3::new(own(0) - 0.5, 0.0, own(1) - 0.5) * 0.5 + Vec3::Y * 0.012 * own(2);
        petal(&mut b, at, TAU * own(3), LONG_M * (0.8 + 0.4 * own(4)), 0.82 + 0.18 * own(5));
    }
    (b.vertices, b.indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They come down from the crown to the ground beside the trunk without a jump, and start again up there.
    #[test]
    fn petals_come_down_from_the_crown() {
        let tree = Blossom { foot: Vec3::new(3.0, 0.5, 7.0), reach: 2.3, tall: 6.5, colour: Vec3::ONE };
        for n in 0..FALLING {
            let (mut before, mut again) = (tree.falling(n, 900.0).0, 0);
            for k in 1..1500 {
                let at = tree.falling(n, 900.0 + f64::from(k) * 0.02).0;
                assert!((0.5..=0.5 + 6.5 * 0.81).contains(&at.y), "a petal {} m up", at.y - 0.5);
                assert!(Vec3::new(at.x - 3.0, 0.0, at.z - 7.0).length() < 2.4, "a petal beside its tree");
                if at.y > before.y {
                    assert!(before.y < 0.52, "one went up again {} m over the ground", before.y - 0.5);
                    again += 1;
                } else {
                    assert!((at - before).length() < 0.08, "it jumps {} m", (at - before).length());
                }
                before = at;
            }
            assert!(again >= 2, "{again} came down in half a minute");
        }
        let first = |n: u32| patch(n).0[0].position;
        assert!(first(0) != first(1) && patch(0).1.len() / 3 * 100 < 10_000);
    }
}
