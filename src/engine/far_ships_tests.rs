//! The ships out there, where the made-up fleet, the ship generator and the renderer meet: a ship's own plan stands where its
//! shape stood and is as bright (the rest of the tests: renderer/far_ships_tests.rs, humanity-ship's fleet).

use glam::Vec3;

use super::*;
use crate::renderer::far_ships::tests::{drawn_by_the_card, frame};
use crate::renderer::far_ships::twin::*;
use crate::renderer::test_gpu::{self, Ask};

/// The record's bits, and how many sizes and lengths of ring there are, are the shader's.
#[test]
fn a_records_parts_are_the_shaders() {
    use humanity_ship::fleet::{parts, MOST_LENGTHS, MOST_TIERS};
    assert_eq!([SPINE, MAST, SAIL, OURS], [parts::SPINE, parts::MAST, parts::SAIL, whose::OURS].map(u32::from));
    assert_eq!((crate::renderer::far_ships::TIERS, MOST_LENGTHS), (MOST_TIERS, 3));
    let ship = ShipRecord { seed: 5, pairs: 0b1010, length: 2, disc: 4, parts: 3, facing: 201, clock: 77, paint: 6, sail: 0x42, state: 1, ..Default::default() };
    let word = |i: usize| u32::from_le_bytes(ship.to_bytes()[i..i + 4].try_into().unwrap());
    let card = Ship::of([word(20), word(24), word(28), word(0)]);
    assert_eq!(card, Ship { pairs: 0b1010, length: 2, disc: 4, parts: 3, facing: 201, clock: 77, paint: 6, sail: 0x42, state: 1 });
}

/// Ships of the made-up fleet as the graphics card has them, each with its own plan: the first with one pair of rings, with
/// several, and with none, each without a disc, with one, and with a sail.
fn planned_ships() -> (FarFleet, Vec<(Look, Plan)>) {
    let fleet = FarFleet::make(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), 1000).unwrap();
    let mut kinds = std::collections::HashSet::new();
    let ships = fleet.ships.ships.iter().zip(fleet.looks()).filter(|(s, _)| is_there(s));
    let first = ships.filter(|(s, _)| kinds.insert((s.pairs.count_ones().min(2), s.disc > 0, s.parts)));
    let plans = first.map(|(s, look)| (look, plan_of(&fleet.files, s))).collect();
    (fleet, plans)
}

/// THE QUICK LOOK LEAVES OUT NO SHIP THAT COUNTS: with the whole list, whichever way one looks, the ship it names is the one a
/// slow look through all of them finds, the plans go to the same six, and all but a few hundred ships are let go at once.
/// Seen red 2026-12-26 with a quick no that is too narrow: at look 3 it named none, and there was ship 27,004.
#[test]
fn a_quick_look_finds_the_ships_a_slow_one_does() {
    let mut fleet = FarFleet::make(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), crate::gui::areas::world::ALL_SHIPS).unwrap();
    let a_m = f64::from(frame(Vec3::X, 1).inside[3]);
    fleet.work_out(&Now { a_m, turn: 1.0, axes: DMat3::IDENTITY, eye: DVec3::ZERO });
    // Our own ship has gone on a little since, and the eye is somewhere aboard.
    let now = Now { a_m, turn: 1.0 + 0.3 * STALE_RAD, axes: DMat3::IDENTITY, eye: DVec3::new(900.0, -2000.0, 300.0) };
    let there: Vec<(usize, Vec3)> = (0..fleet.at.len()).filter(|i| is_there(&fleet.ships.ships[*i])).map(|i| (i, fleet.at(i, &now))).collect();
    let mut named = 0;
    for (k, pixel) in (0..12).map(|k| (k, if k % 2 == 0 { 7e-4f32 } else { 1.2e-4 })) {
        // Toward a ship, and past it by up to a hundredth.
        let ahead = (there[k * 9001].1.normalize() + Vec3::new(0.0, 8e-4, -6e-4) * k as f32).normalize();
        fleet.named = None;
        fleet.look = 0;
        let quick = (0..LOOKS).filter_map(|_| fleet.looked_at(&now, ahead, pixel)).last();
        let mut best = (0.0f32, None);
        let mut large = Vec::new();
        for &(i, at) in &there {
            let far = at.length();
            let off = (at / far - ahead).length();
            let score = fleet.hull_m[i] / far / (1.0 + (off / NAMED_NEAR).powi(2));
            if off < NAMED_WITHIN && score > best.0 {
                best = (score, Some(i));
            }
            let wide = fleet.wide_m[i] / (far * pixel);
            if wide > PLAN_PX {
                large.push((wide * if at.dot(ahead) > 0.5 * far { 1.0 } else { 0.2 }, i));
            }
        }
        large.sort_by(|a, b| b.0.total_cmp(&a.0));
        assert_eq!(quick, best.1, "look {k}");
        assert_eq!(fleet.wanted, large.iter().take(NEAR).map(|l| l.1).collect::<Vec<_>>(), "look {k}");
        named += usize::from(quick.is_some());
        let kept = there.iter().filter(|(i, at)| may_count(*at, ahead, fleet.wide_m[*i], pixel)).count();
        assert!(kept < 600 + 2 * large.len(), "look {k}: {kept} ships looked at twice for {} large ones", large.len());
    }
    assert!(named > 6, "{named} of 12 looks found a ship");
}

/// THE LIGHT ON OUR SHIP IS WHAT THE SKY SENDS: the whole list added up slice by slice, as the game does, is on every way a
/// surface can face what the ships send there one by one. It says how much that is.
#[test]
fn the_light_on_our_ship_is_what_all_the_ships_send() {
    let mut fleet = FarFleet::make(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), crate::gui::areas::world::ALL_SHIPS).unwrap();
    let mut f = frame(Vec3::new(0.8, 0.5, 0.3), fleet.ships.ships.len());
    (f.more[2], f.more[3]) = (fleet.cup.reach, fleet.cup.ahead);
    let now = Now { a_m: f64::from(f.inside[3]), turn: 1.0, axes: DMat3::IDENTITY, eye: DVec3::ZERO };
    let slices = fleet.work_out(&now);
    assert_eq!(slices.len(), SLICES, "none was worked out before");
    let round = fleet.shine(&f, &slices);
    let mut sent: Vec<(Vec3, Vec3)> = Vec::new();
    let mut of_sails = Vec3::ZERO;
    for (ship, p) in fleet.ships.ships.iter().zip(&fleet.at).filter(|(s, _)| is_there(s)) {
        let at = Vec3::new(p[0], p[1], p[2]);
        let light = sends(&f, &fleet.tables, look_of(ship), at);
        assert!(light.is_finite() && light.min_element() >= 0.0, "{ship:?} sends {light}");
        of_sails += if ship.has(humanity_ship::fleet::parts::SAIL) { light } else { Vec3::ZERO };
        sent.push((at.normalize(), light));
    }
    let all: Vec3 = sent.iter().map(|s| s.1).sum();
    let axes = [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z];
    let lux = |v: Vec3| v.dot(Vec3::new(0.2126, 0.7152, 0.0722)) * LUX_PER_UNIT;
    println!("{:.0} lux from all ways together, {:.0} of it from sails; on surfaces facing out, in, ahead, astern, up, down: {:.0?}", lux(all), lux(of_sails), axes.map(|n| lux(round.on(n))));
    assert!((200.0..4000.0).contains(&lux(all)));
    // Turned into the world's frame, it is the same light from the same side.
    let turn = Mat3::from_euler(glam::EulerRot::XYZ, 0.4, 1.3, -2.0);
    let rows = round.rows(turn).map(|m| Mat4::from_cols_array_2d(&m));
    let between = [Vec3::new(1.0, 1.0, 0.0), Vec3::new(0.0, -1.0, 1.0), Vec3::new(1.0, 1.0, -1.0), Vec3::new(-2.0, 1.0, 0.5)];
    for n in axes.into_iter().chain(between) {
        let n = n.normalize();
        let one_by_one: Vec3 = sent.iter().map(|(way, light)| *light * way.dot(n).max(0.0)).sum();
        assert!((lux(round.on(n)) / lux(one_by_one) - 1.0).abs() < 0.06, "facing {n}: {:.0} lux against {:.0}", lux(round.on(n)), lux(one_by_one));
        let v = (turn * n).extend(1.0);
        assert!((v.dot(rows[1] * v) * std::f32::consts::PI / round.on(n).y - 1.0).abs() < 1e-3, "facing {n}, turned");
    }
}

/// A SHIP'S OWN PLAN STANDS WHERE ITS SHAPE STOOD: seen from the bow, the side and the stern, the two cover the same of the
/// sky (its spokes as a veil, which says only how much of it they cover), but for what only a plan has: the docks, piers and mirrors at a disc's back and on the mast, half a square kilometer
/// on the largest ship and on the smallest.
#[test]
fn a_ships_own_plan_covers_what_its_shape_does() {
    const N: usize = 160;
    /// Square metres.
    const ONLY_ON_A_PLAN: f32 = 0.8e6;
    let f = frame(Vec3::X, 1);
    let (fleet, ships) = planned_ships();
    let t = &fleet.tables;
    assert!(ships.len() >= 5, "{} kinds of ship", ships.len());
    for (look, (corners, indices)) in &ships {
        let ship = Ship::of(*look);
        let mut o = shape_of(&f, t, &ship, Vec3::Y, 1.0);
        // No plan has leaves: they are drawn by themselves.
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
            let (mut both, mut only_shape, mut more) = (0, 0, 0.0);
            for (i, plan) in covered.iter().enumerate() {
                let step = |k: usize| ((k as f32 + 0.5) / N as f32 * 2.0 - 1.0) * wide;
                let shape = trace(&f, &fleet.cup, &o, Vec3::X * middle + u * step(i % N) + v * step(i / N), -eye, 0.0).w;
                let solid = shape > 0.99;
                both += usize::from(*plan && solid);
                only_shape += usize::from(!*plan && solid);
                more += if solid { 0.0 } else { f32::from(u8::from(*plan)) - shape };
            }
            println!("{ship:?} from {eye}: both {both}, only the shape {only_shape}, the plan {more:.0} more");
            assert!(both > 200, "{ship:?} from {eye}: the plan covers {both} of its shape");
            let cell = (2.0 * wide / N as f32).powi(2);
            assert!(only_shape < both / 20 && more.abs() * cell < ONLY_ON_A_PLAN, "{ship:?} from {eye}: both {both}, only the shape {only_shape}, the plan {more:.0} more");
        }
    }
}

/// THE CARD GOES FROM A SHIP'S SHAPE TO ITS OWN PLAN WITH THE SAME LIGHT: every kind of ship of the made-up fleet 150
/// pixels wide, before, halfway and after, sends the eye nearly as much, and with craft about it each of them is a spot more.
#[test]
fn the_card_draws_a_ships_own_plan_as_bright_as_its_shape() {
    let Some(gpu) = test_gpu::open(Ask::new("far ships")) else { return };
    let (fleet, ships) = planned_ships();
    let t = &fleet.tables;
    for (look, (corners, indices)) in &ships {
        let ship = Ship::of(*look);
        for sun in [Vec3::new(0.6, -0.7, 0.4), Vec3::new(-0.5, -0.3, 0.8)] {
            let mut f = frame(sun, 1);
            f.slices = [[0.0; 4]; SLICES];
            (f.more[2], f.more[3]) = (fleet.cup.reach, fleet.cup.ahead);
            let axes = axes_of(&f, &ship).transpose();
            let shape = shape_of(&f, t, &ship, axes * xyz(f.sun), 1.0);
            let far = 2.0 * bounds(&f, &shape)[1] / (150.0 * f.eye[2]);
            let mut light = |there: f32, craft: f32| {
                f.near[0] = [1.0, there, 0.0, 0.0];
                f.craft[0] = craft;
                let got = drawn_by_the_card(&gpu, &f, t, &fleet.cup, &[*look], &[[0.0, far, 0.0, 0.0, 0.0, 0.0]], Some((corners.as_slice(), indices.as_slice())));
                (got.pixels.iter().copied().sum::<Vec3>().x, got.craft)
            };
            let [before, halfway, after] = [0.0, 0.75, 1.0].map(|there| light(there, 0.0).0);
            println!("{ship:?}, the star at {sun}: {before} as a shape, {halfway} halfway, {after} from its plan");
            assert!((after / before - 1.0).abs() < 0.3 && (halfway / before - 1.0).abs() < 0.3, "{ship:?}, the star at {sun}: {before}, {halfway}, {after}");
            assert!(light(1.0, 12.0).1 > 3, "craft about {ship:?}");
        }
    }
}
