//! A strike on a server's attacker is judged by the server (alien invasions rung 5d).

use super::*;
use crate::attacks::{Body, Stage};
use humanity_core::ecs::components::Health;
use humanity_ship::wall_collision::WallSegment;
use std::collections::BTreeMap;

const ADA: Who = 11;
const BEN: Who = 12;
/// How fast the one that is struck runs past, metres in a step of a tenth of a second.
const A_STEP: f32 = 0.7;

struct Yard {
    world: hecs::World,
    data: DataStore,
    now: Attack,
    judge: Judge,
    at_ms: u32,
    /// Ada's body and Ben's.
    people: [hecs::Entity; 2],
}

/// One of them runs along x at 7 m/s, and has done for ten steps: it was at x 0 at 1000 ms, and is at 6.3 now, at 1900.
fn yard() -> Yard {
    let mut data = DataStore::new();
    let read = |f: &str| std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(f)).unwrap();
    data.insert(GEAR_KEY, EquipmentRegistry::from_csv(&read("equipment.csv")).unwrap());
    data.insert(ABILITIES_KEY, AbilityRegistry::from_csv(&read("abilities.csv")).unwrap());
    data.insert("damage_events", Mutex::new(Vec::<(u64, DamageEvent)>::new()));
    let mut world = hecs::World::new();
    let people = [world.spawn(()), world.spawn(())];
    let body = Body { entity: Some(world.spawn((Transform::default(), Health { current: 45.0, max: 45.0 }))), ..Body::new(BodyIs::Here) };
    let now = Attack { row: "r".into(), way: "w".into(), drill: false, stage: Stage::Inside, left_s: 9.0, count: 1, kind: None, door: 0.0, braced: 0.0, forced: true, bodies: vec![body], guns: BTreeMap::new(), scares: Default::default(), gifts: BTreeMap::new(), known: Default::default(), lost: false, nest_s: 0.0, open: BTreeMap::new(), controls: None, growth: None, fire: None, out_s: 0.0, let_in: false };
    let mut y = Yard { world, data, now, judge: Judge::default(), at_ms: 900, people };
    for i in 0..10 {
        y.step(Vec3::X * A_STEP * i as f32);
    }
    y
}

impl Yard {
    fn step(&mut self, at: Vec3) {
        self.at_ms += 100;
        self.world.get::<&mut Transform>(self.now.bodies[0].entity.unwrap()).unwrap().position = at;
        self.judge.remember(Some(&self.now), &self.world, self.at_ms);
    }

    fn strike(&mut self, who: Who, feet: Vec3, with: Option<With>, at_ms: u32) -> Result<(), No> {
        self.strike_the(0, who, feet, with, at_ms)
    }

    fn strike_the(&mut self, body: u16, who: Who, feet: Vec3, with: Option<With>, at_ms: u32) -> Result<(), No> {
        let striker = Striker { who, body: self.people[(who - ADA) as usize], feet };
        self.judge.strike(&mut self.now, striker, &Strike { body, with, at_ms }, &self.world, &self.data)
    }

    fn blows(&self) -> Vec<DamageEvent> {
        self.data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap().drain(..).map(|(_, e)| e).collect()
    }
}

fn axe() -> Option<With> {
    Some(With::Item("axe_0".into()))
}

/// SOMEBODY IS JUDGED BY WHAT THEY SAW: one that ran past them was in reach on their screen, though it is far off by now;
/// but never as it was longer ago than any screen can be behind.
/// RED 2026-12-23 with every blow judged by where they are now: "left: Err(TooFar) right: Ok(())" for one she had in front of her.
#[test]
fn a_strike_is_judged_by_what_was_seen() {
    // Beside where it was at 1500 ms, 3.5 m along: it is 4 m further on by now.
    let beside = Vec3::new(2.8, 0.0, 1.0);
    let mut y = yard();
    assert_eq!(y.strike(ADA, beside, None, 1900), Err(No::TooFar), "where it is now");
    assert_eq!(y.strike(ADA, beside, None, 1550), Ok(()), "where she saw it");
    // Beside where it was at first, 0.9 s ago.
    let mut y = yard();
    assert_eq!(y.strike(ADA, Vec3::new(0.6, 0.0, 1.0), None, 1000), Err(No::TooFar), "nobody is that far behind");
    assert_eq!(y.strike(ADA, Vec3::new(6.3, 0.0, 1.0), None, 99_999), Ok(()), "nor ahead: that is where it is now");
}

/// WHAT IT DOES COMES FROM THE SERVER'S OWN DATA, and whoever strikes is remembered, the last one last.
/// RED 2026-12-23 with nobody remembered for a blow: it was struck by nobody, not by two.
#[test]
fn what_a_blow_does_is_the_servers_to_say() {
    let mut y = yard();
    let by_it = Vec3::new(6.3, 0.0, 1.0);
    assert_eq!(y.strike(ADA, by_it, axe(), 1900), Ok(()));
    assert_eq!(y.strike(BEN, by_it, None, 1900), Ok(()));
    let (ada, ben): (u64, u64) = (y.people[0].to_bits().into(), y.people[1].to_bits().into());
    let of = |e: &DamageEvent| (e.amount, e.by, e.source_is_player);
    assert_eq!(y.blows().iter().map(of).collect::<Vec<_>>(), [(14.0, Some(ada), true), (crate::combat::UNARMED_DAMAGE, Some(ben), true)]);
    assert_eq!(y.now.bodies[0].by, [ADA, BEN]);
    y.at_ms += 5000;
    y.step(Vec3::X * 6.3);
    // Something that is in no file is as good as bare hands; an ability that is in none does nothing.
    let now = y.at_ms;
    assert_eq!(y.strike(ADA, by_it, Some(With::Item("sword_of_a_thousand".into())), now), Ok(()));
    assert_eq!(y.now.bodies[0].by, [BEN, ADA]);
    assert_eq!(y.strike(ADA, by_it, Some(With::Ability("smite_all".into())), now), Err(No::Nothing));
    // One reaches further, does more, and waits for itself alone.
    let far = Vec3::new(6.3, 0.0, 25.0);
    let fireball = || Some(With::Ability("fireball".into()));
    assert_eq!(y.strike(ADA, far, fireball(), now), Ok(()));
    assert_eq!(y.strike(ADA, far, fireball(), now), Err(No::TooSoon));
    assert_eq!(y.blows().iter().map(|e| e.amount).collect::<Vec<_>>(), [crate::combat::UNARMED_DAMAGE, 45.0]);
}

/// NOBODY STRIKES FASTER THAN THEIR ARM GOES, however often it is asked; and a message that was held up a little on its way
/// is let through.
/// RED 2026-12-23 with nobody held to the wait: "260 in 8 seconds".
/// Red again 2026-12-23 with all abilities at once.
#[test]
fn nobody_strikes_faster_than_their_arm_goes() {
    let mut y = yard();
    let at = Vec3::X * 6.3;
    let mut landed = 0;
    for _ in 0..80 {
        y.step(at);
        for _ in 0..5 {
            let now = y.at_ms;
            landed += y.strike(ADA, at, None, now).is_ok() as u32;
        }
    }
    assert!((10..=11).contains(&landed), "{landed} in 8 seconds");
    // Nor does anybody get by with many abilities at once: one, then the next when an arm would be ready again.
    let mut y = yard();
    let all = ["fireball", "ice_bolt", "lightning_bolt", "smite", "magic_missile"];
    let at_once = |y: &mut Yard| {
        let now = y.at_ms;
        all.iter().filter(|id| y.strike(ADA, at, Some(With::Ability(id.to_string())), now).is_ok()).count()
    };
    assert_eq!((at_once(&mut y), at_once(&mut y)), (1, 0));
    (0..8).for_each(|_| y.step(at));
    assert_eq!(at_once(&mut y), 1);
    // Evenly, one every 0.8 s; every other one 0.2 s late.
    let mut y = yard();
    for i in 1..=60 {
        y.step(at);
        if i % 16 == 2 || i % 16 == 8 {
            let now = y.at_ms;
            assert_eq!(y.strike(BEN, at, None, now), Ok(()), "at step {i}");
        }
    }
}

/// THERE HAS TO BE ONE THERE, that is up and still in it, with no wall between.
/// RED 2026-12-23 with no wall in the way of a blow: "left: Ok(()) right: Err(Walled)".
#[test]
fn there_has_to_be_one_to_strike() {
    let by_it = Vec3::new(6.3, 0.0, 1.0);
    let mut y = yard();
    assert_eq!(y.strike_the(1, ADA, by_it, None, 1900), Err(No::Nobody), "no such one");
    y.now.bodies[0].out = true;
    assert_eq!(y.strike(ADA, by_it, None, 1900), Err(No::Nobody), "out of the drill");
    y.now.bodies[0].out = false;
    let wall = WallSegment { y0: 0.0, y1: 3.0, ..WallSegment::at_every_height((0.0, 0.5), (10.0, 0.5), 0.05) };
    y.data.insert(CreatureGround::KEY, CreatureGround { walls: vec![wall], ..Default::default() });
    assert_eq!(y.strike(ADA, by_it, None, 1900), Err(No::Walled));
    y.data.insert(CreatureGround::KEY, CreatureGround::default());
    let e = y.now.bodies[0].entity.unwrap();
    let _ = y.world.insert_one(e, Dead::default());
    assert_eq!(y.strike(ADA, by_it, None, 1900), Err(No::Nobody), "dead");
    let _ = y.world.remove_one::<Dead>(e);
    assert!(y.blows().is_empty() && y.now.bodies[0].by.is_empty());
    assert_eq!(y.strike(ADA, by_it, None, 1900), Ok(()), "and none of those cost her a blow");
}
