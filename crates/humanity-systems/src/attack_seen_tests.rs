//! Where a server's attackers are, as each person near is sent it (alien invasions rung 5c).

use super::*;
use crate::attacks::{Body, Stage};
use std::f32::consts::PI;

const ORIGIN: Vec3 = Vec3::new(4000.0, 60.0, -900.0);
const ADA: Who = 11;
const BEN: Who = 12;

/// `n` of them in a row, `apart` metres from each to the next, the first at the place's corner.
fn row(n: usize, apart: f32) -> (Attack, hecs::World) {
    let mut world = hecs::World::new();
    let bodies = (0..n).map(|i| {
        let at = Transform { position: ORIGIN + Vec3::X * apart * i as f32, ..Default::default() };
        Body { entity: Some(world.spawn((at, Health { current: 30.0, max: 45.0 }))), ..Body::new(BodyIs::Here) }
    });
    let bodies = bodies.collect();
    let now = Attack { row: "r".into(), way: "w".into(), drill: false, stage: Stage::Breach, left_s: 9.0, count: n as u32, kind: None, door: 1.0, braced: 0.0, forced: false, bodies, guns: BTreeMap::new(), scares: Default::default(), gifts: BTreeMap::new(), known: Default::default(), lost: false, nest_s: 0.0, open: BTreeMap::new(), controls: None, growth: None, fire: None, out_s: 0.0, let_in: false };
    (now, world)
}

fn of(now: &Attack, world: &hecs::World, hits: &[Hit], who: impl Fn(hecs::Entity) -> Option<Who>) -> Picture {
    Picture::of(now, world, ORIGIN, 5000, hits, who)
}

/// A PICTURE COMES OUT AS IT WENT IN: to the centimetre and a turn's 256th, twelve bytes for each of them and five for a
/// gun, as far as 250 m either way from the place's corner. One that is hardly alive is not dead. What is cut short,
/// or is something else, is no picture.
/// RED 2026-12-23 with health rounded to the nearest: one with 0.0004 left came out with none, which is dead.
#[test]
fn a_picture_comes_out_as_it_went_in() {
    let body = |index, at, facing, health| SeenBody { index, at, facing, speed: 6.9, health, doing: doing::STRUCK | doing::DOWN };
    let sent = Seen {
        whole: true,
        at_ms: 3_600_123,
        guns: vec![SeenGun { yaw: -3.1, pitch: 0.4, fired: 255 }, SeenGun { yaw: PI, pitch: -1.2, fired: 0 }],
        bodies: vec![body(0, Vec3::new(-250.0, 0.0, 250.0), 0.0, 1.0), body(299, Vec3::new(12.345, -3.21, 88.88), -0.1, 0.0004), body(7, Vec3::ZERO, PI, 0.0)],
    };
    let bytes = sent.bytes();
    assert_eq!(bytes.len(), 7 + 2 * 5 + 3 * 12);
    let read = Seen::read(&bytes).expect("it is whole");
    assert_eq!((read.whole, read.at_ms, read.guns.len(), read.bodies.len()), (true, 3_600_123, 2, 3));
    let same_way = |a: f32, b: f32, by: f32| wrapped(a - b).abs() < by;
    for (a, b) in sent.guns.iter().zip(&read.guns) {
        assert!(same_way(a.yaw, b.yaw, 0.0002) && same_way(a.pitch, b.pitch, 0.0002) && a.fired == b.fired, "{a:?} {b:?}");
    }
    for (a, b) in sent.bodies.iter().zip(&read.bodies) {
        assert!(a.index == b.index && a.doing == b.doing && a.at.distance(b.at) < 0.01 && same_way(a.facing, b.facing, 0.0125), "{a:?} {b:?}");
        assert!((a.health - b.health).abs() < 0.005 && (a.health > 0.0) == (b.health > 0.0) && (a.speed - b.speed).abs() < 0.06, "{a:?} {b:?}");
    }
    for cut in 0..bytes.len() {
        // Whole bodies fewer is a whole picture of fewer.
        assert_eq!(Seen::read(&bytes[..cut]).is_some(), cut >= 17 && (cut - 17) % 12 == 0, "cut to {cut}");
    }
    assert_eq!(Seen::read(&[&[2], &bytes[1..]].concat()), None, "another kind");
}

/// WHAT ONE IS ABOUT TO DO goes along, so on a server it calls and draws back as it does alone.
///
/// RED 2026-12-23 with only the hunt told: a blow and a leave were not.
#[test]
fn what_one_is_about_to_do_is_told() {
    let (now, mut world) = row(4, 2.0);
    let all = [AboutTo::Nothing, AboutTo::Hunt, AboutTo::Strike, AboutTo::Leave];
    for (b, about) in now.bodies.iter().zip(all) {
        world.insert_one(b.entity.unwrap(), about).unwrap();
    }
    let mut seen = Seen::read(&of(&now, &world, &[], |_| None).to(ADA, ORIGIN, REST_EVERY).unwrap().bytes()).unwrap();
    seen.bodies.sort_by_key(|b| b.index);
    assert_eq!(seen.bodies.iter().map(|b| about_to(b.doing)).collect::<Vec<_>>(), all);
}

/// EACH IS SENT WHAT THEY CAN SEE: the thirty nearest at every step, everybody within 250 m at every fifth, and which of
/// the two it is, so one that has gone is known to have. Somebody far off is told that there is nobody, and no more.
/// RED 2026-12-23 with all of them sent at every step: 84 where 30 should go.
#[test]
fn each_is_sent_the_nearest_at_every_step() {
    let (now, world) = row(100, 3.0);
    let p = of(&now, &world, &[], |_| None);
    let indexes = |s: &Seen| s.bodies.iter().map(|b| b.index).collect::<Vec<_>>();
    let near = p.to(ADA, ORIGIN, 1).expect("she is among them");
    assert!(!near.whole && indexes(&near) == (0..30).collect::<Vec<_>>(), "{:?}", indexes(&near));
    let all = p.to(ADA, ORIGIN, 5).unwrap();
    assert!(all.whole && all.bodies.len() == 84, "{} of them", all.bodies.len());
    assert!((all.bodies[1].at - Vec3::X * 3.0).length() < 1e-3 && (all.bodies[1].health - 30.0 / 45.0).abs() < 1e-3);
    let off = ORIGIN - Vec3::X * 400.0;
    assert_eq!(p.to(ADA, off, 1), None);
    assert_eq!(p.to(ADA, off, 5), Some(Seen { whole: true, at_ms: 5000, ..Seen::default() }));
    // As few as come now: all of them at every step, and it says so.
    let (six, world) = row(6, 3.0);
    let s = of(&six, &world, &[], |_| None).to(ADA, ORIGIN, 1).unwrap();
    assert!(s.whole && s.bodies.len() == 6 && s.bytes().len() == 79);
}

/// A BLOW IS TOLD TO EACH AS IT IS TO THEM: whom one bites is told for sure, another way, and everybody else sees it;
/// and only whoever brought one down has done so.
/// RED 2026-12-23 with a blow on her told to her as well as to the rest: "left: [1, 2, 12, 4] right: [1, 0, 12, 4]".
#[test]
fn a_blow_is_told_to_each_as_it_is_to_them() {
    let (mut now, mut world) = row(4, 2.0);
    let people = [(world.spawn(()), ADA), (world.spawn(()), BEN)];
    let e = |now: &Attack, i: usize| now.bodies[i].entity;
    let hit = |what, by, struck, share| Hit { by, struck, share, ..Hit::new(what, Vec3::ZERO) };
    let hits = [
        hit(What::DoorHit, e(&now, 0), None, 0.0),
        hit(What::Taken, e(&now, 1), Some(people[0].0), 0.045),
        hit(What::Given, Some(people[1].0), e(&now, 2), 0.3),
        hit(What::Shot, None, e(&now, 3), 0.1),
    ];
    let _ = world.insert_one(now.bodies[2].entity.unwrap(), Dead::default());
    (now.bodies[2].is, now.bodies[2].by) = (BodyIs::Down, vec![ADA, BEN]);
    let p = of(&now, &world, &hits, |e| people.iter().find(|(b, _)| *b == e).map(|(_, who)| *who));
    let doing = |who| p.to(who, ORIGIN, 1).unwrap().bodies.iter().map(|b| b.doing).collect::<Vec<_>>();
    use doing::*;
    assert_eq!(doing(ADA), [AT_DOOR, 0, DOWN | STRUCK, STRUCK]);
    assert_eq!(doing(BEN), [AT_DOOR, STRIKES, DOWN | BY_YOU, STRUCK]);
    assert_eq!(p.blows, [Blow { by: 1, on: ADA, share: 0.045 }]);
    // One that has gone is in nobody's picture.
    now.bodies[0].is = BodyIs::Gone;
    assert_eq!(of(&now, &world, &[], |_| None).to(ADA, ORIGIN, 1).unwrap().bodies[0].index, 1);
}

/// A GUN'S ROUNDS ARE EACH HEARD ONCE, though only the last byte of how many comes, and an older picture changes nothing.
/// RED 2026-12-23 with the count's way round from 255 to 0 not known: 511 rounds heard for 257.
#[test]
fn a_guns_rounds_are_heard_once() {
    let mut on = BTreeMap::from([("yard".to_string(), GunNow { fired: 254, ..GunNow::default() })]);
    let mut heard = 0;
    for (fired, so_far, times) in [(254, 254, 0), (1, 257, 1), (255, 257, 1), (1, 257, 1), (4, 260, 2)] {
        guns(&mut on, &[SeenGun { yaw: 1.0, pitch: 0.2, fired }], |id| heard += (id == "yard") as u32);
        assert_eq!((on["yard"].fired, heard), (so_far, times), "at {fired}");
        assert_eq!(on["yard"].toward, Some((1.0, 0.2)));
    }
    guns(&mut on, &[], |_| panic!("the word that it is off is still on its way"));
}
