//! The ships out there, where the made-up fleet, the ship generator and the renderer meet: a ship's own plan stands where its
//! shape stood and is as bright (the rest of the tests: renderer/far_ships_tests.rs, humanity-ship's fleet).

use glam::Vec3;

use super::*;
use crate::renderer::far_ships::tests::{drawn_by_the_card, frame, some_tables};
use crate::renderer::far_ships::twin::*;
use crate::renderer::test_gpu::{self, Ask};

/// The record's bits are the shader's.
#[test]
fn a_records_parts_are_the_shaders() {
    assert_eq!([DISC, SPINE, MAST, SAIL, BAND], [parts::DISC, parts::SPINE, parts::MAST, parts::SAIL, parts::BAND].map(u32::from));
}

/// Ships of the made-up fleet as the graphics card has them, each with its own plan: the first of every kind.
fn planned_ships() -> Vec<(Look, Plan)> {
    let fleet = FarFleet::make(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), 1000).unwrap();
    let mut kinds = std::collections::HashSet::new();
    let ships = fleet.ships.ships.iter().zip(fleet.looks());
    ships.filter(|(s, _)| kinds.insert((s.parts, s.rings > 2))).map(|(s, look)| (look, plan_of(&fleet.files, s.seed))).collect()
}

/// A SHIP'S OWN PLAN STANDS WHERE ITS SHAPE STOOD: seen from the bow, the side and the stern, the two cover the same of the
/// sky, but for the little things only a plan has.
#[test]
fn a_ships_own_plan_covers_what_its_shape_does() {
    const N: usize = 160;
    let (f, t) = (frame(Vec3::X, 1), some_tables());
    let ships = planned_ships();
    assert!(ships.len() >= 5, "{} kinds of ship", ships.len());
    for (look, (corners, indices)) in &ships {
        let ship = Ship::of(*look);
        let mut o = shape_of(&f, &t, &ship, Vec3::Y, 1.0);
        // No plan has a sail: the shape's stays, alone.
        o.sail = 0.0;
        let [middle, wide] = bounds(&f, &o);
        for eye in [[1.0, 0.3, 0.1], [0.1, 1.0, 0.2], [-0.8, 0.5, 0.4]] {
            let eye = Vec3::from(eye).normalize();
            let (u, v) = eye.any_orthonormal_pair();
            // The plan's faces laid on a grid across the line of sight.
            let on = |c: &Corner| {
                let p = Vec3::from(c.at) - Vec3::X * middle;
                glam::Vec2::new(p.dot(u), p.dot(v)) / wide * (N as f32 / 2.0) + N as f32 / 2.0 - 0.5
            };
            let mut covered = vec![false; N * N];
            for face in indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| on(&corners[face[i] as usize]));
                let (lo, hi) = (a.min(b).min(c).ceil().max(glam::Vec2::ZERO), a.max(b).max(c).floor().min(glam::Vec2::splat(N as f32 - 1.0)));
                for y in lo.y as i32..=hi.y as i32 {
                    for x in lo.x as i32..=hi.x as i32 {
                        let p = glam::Vec2::new(x as f32, y as f32);
                        let sides = [(b - a).perp_dot(p - a), (c - b).perp_dot(p - b), (a - c).perp_dot(p - c)];
                        if sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0) {
                            covered[y as usize * N + x as usize] = true;
                        }
                    }
                }
            }
            let (mut both, mut only_shape, mut only_plan) = (0, 0, 0);
            for (i, plan) in covered.iter().enumerate() {
                let step = |k: usize| ((k as f32 + 0.5) / N as f32 * 2.0 - 1.0) * wide;
                let shape = trace(&f, &o, Vec3::X * middle + u * step(i % N) + v * step(i / N), -eye, 0.0).w > 0.0;
                both += usize::from(*plan && shape);
                only_shape += usize::from(!*plan && shape);
                only_plan += usize::from(*plan && !shape);
            }
            println!("{ship:?} from {eye}: both {both}, only the shape {only_shape}, only the plan {only_plan}");
            assert!(both > 200, "{ship:?} from {eye}: the plan covers {both} of its shape");
            assert!(only_shape + only_plan < both / 10, "{ship:?} from {eye}: both {both}, only the shape {only_shape}, only the plan {only_plan}");
        }
    }
}

/// THE CARD GOES FROM A SHIP'S SHAPE TO ITS OWN PLAN WITH THE SAME LIGHT: every kind of ship of the made-up fleet 150
/// pixels wide, before, halfway and after, sends the eye nearly as much, and with craft about it each of them is a spot more.
#[test]
fn the_card_draws_a_ships_own_plan_as_bright_as_its_shape() {
    let Some(gpu) = test_gpu::open(Ask::new("far ships")) else { return };
    let t = some_tables();
    for (look, (corners, indices)) in &planned_ships() {
        let ship = Ship::of(*look);
        for sun in [Vec3::new(0.6, -0.7, 0.4), Vec3::new(-0.5, -0.3, 0.8)] {
            let mut f = frame(sun, 1);
            f.slices = [[0.0; 4]; SLICES];
            let axes = axes_of(&f, &ship).transpose();
            let shape = shape_of(&f, &t, &ship, axes * xyz(f.sun), 1.0);
            let far = 2.0 * bounds(&f, &shape)[1] / (150.0 * f.eye[2]);
            let mut light = |there: f32, craft: f32| {
                f.near[0] = [1.0, there, 0.0, 0.0];
                f.craft[0] = craft;
                let got = drawn_by_the_card(&gpu, &f, &[*look], &[[0.0, far, 0.0, 0.0, 0.0, 0.0]], Some((corners.as_slice(), indices.as_slice())));
                (got.pixels.iter().copied().sum::<Vec3>().x, got.craft)
            };
            let [before, halfway, after] = [0.0, 0.75, 1.0].map(|there| light(there, 0.0).0);
            println!("{ship:?}, the star at {sun}: {before} as a shape, {halfway} halfway, {after} from its plan");
            assert!((after / before - 1.0).abs() < 0.3 && (halfway / before - 1.0).abs() < 0.3, "{ship:?}, the star at {sun}: {before}, {halfway}, {after}");
            assert!(light(1.0, 12.0).1 > 3, "craft about {ship:?}");
        }
    }
}
