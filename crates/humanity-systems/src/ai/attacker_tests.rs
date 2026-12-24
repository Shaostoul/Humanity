//! Alien invasions rung 1 (docs/design/alien-invasions.md, section 10): one attacker that behaves.
//! "With the door shut it never gets in; with it open it arrives by the door."
//!
//! Two rooms, 10 x 5 m each, with a wall between them at z = 5 and a doorway 1 m wide at x 7 to 8.
//! The attacker starts in one room and the player stands in the other, away from the doorway, so a
//! creature that went straight (as every one did until 2026-12-22) would go through the wall.
//!
//! RED, 2026-12-22, each seen to fail with one rule taken out: see the comment on each test.

use super::*;
use crate::combat::damage::DamageEvent;
use crate::livestock::{spawn_creature_at, CreatureRegistry};
use humanity_ship::crowd_nav::{CrowdParams, FloorRect, Footprint};
use humanity_ship::wall_collision::WallSegment;
use std::sync::Mutex;

pub(super) const DT: f32 = 1.0 / 30.0;
const WALL_Z: f32 = 5.0;
const DOOR: (f32, f32) = (7.0, 8.0);

fn wall(a: (f32, f32), b: (f32, f32)) -> WallSegment {
    WallSegment { y0: 0.0, y1: 3.0, ..WallSegment::at_every_height(a, b, 0.05) }
}

/// The two rooms, the door shut or open.
fn rooms(door_shut: bool) -> CreatureGround {
    let mut walls = vec![
        wall((0.0, 0.0), (10.0, 0.0)),
        wall((10.0, 0.0), (10.0, 10.0)),
        wall((10.0, 10.0), (0.0, 10.0)),
        wall((0.0, 10.0), (0.0, 0.0)),
        wall((0.0, WALL_Z), (DOOR.0, WALL_Z)),
        wall((DOOR.1, WALL_Z), (10.0, WALL_Z)),
    ];
    if door_shut {
        walls.push(wall((DOOR.0, WALL_Z), (DOOR.1, WALL_Z)));
    }
    CreatureGround {
        walls,
        floors: vec![(0.0, vec![FloorRect { min: (0.0, 0.0), max: (10.0, 10.0) }])],
        params: CrowdParams { accel: 20.0, turn_rate: 12.0, ..Default::default() },
        ..Default::default()
    }
}

pub(super) struct Scene {
    pub(super) world: hecs::World,
    pub(super) data: DataStore,
    ai: AISystem,
    player: hecs::Entity,
}

impl Scene {
    /// The player's feet are at `player_at`. Their entity's Transform stays where they last appeared,
    /// as it does in the game while they walk: beside the doorway, in the attacker's own room.
    pub(super) fn new(ground: CreatureGround, player_at: Vec3) -> Scene {
        let mut data = DataStore::new();
        data.insert("damage_events", Mutex::new(Vec::<(u64, DamageEvent)>::new()));
        let csv = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/creatures.csv")).expect("creatures.csv reads");
        data.insert("creature_registry", CreatureRegistry::from_csv(&csv).expect("creatures.csv parses"));
        data.insert(CreatureGround::KEY, ground);
        let mut world = hecs::World::new();
        let appeared = Vec3::new(9.0, EYE_HEIGHT_M, 1.0);
        let player = world.spawn((Controllable, Transform { position: appeared, ..Default::default() }, Health { current: 100.0, max: 100.0 }));
        data.insert(PLAYER_FEET_KEY, player_at);
        Scene { world, data, ai: AISystem::new(), player }
    }

    fn player_at(&self) -> Vec3 {
        *self.data.get::<Vec3>(PLAYER_FEET_KEY).unwrap()
    }

    fn spawn(&mut self, species: &str, at: Vec3) -> hecs::Entity {
        let def = self.data.get::<CreatureRegistry>("creature_registry").unwrap().get(species).expect("the species is in creatures.csv").clone();
        spawn_creature_at(&mut self.world, &def, None, at, [1.0; 3])
    }

    pub(super) fn attacker(&mut self, species: &str, at: Vec3) -> hecs::Entity {
        let e = self.spawn(species, at);
        make_attacker(&mut self.world, e);
        e
    }

    pub(super) fn at(&self, e: hecs::Entity) -> Vec3 {
        self.world.get::<&Transform>(e).unwrap().position
    }

    pub(super) fn state(&self, e: hecs::Entity) -> String {
        self.world.get::<&AIBehavior>(e).unwrap().state.clone()
    }

    pub(super) fn bites(&self) -> usize {
        self.data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap().len()
    }

    pub(super) fn tick(&mut self) {
        self.ai.tick(&mut self.world, DT, &self.data);
    }
}

const ATTACKER_FROM: Vec3 = Vec3::new(2.0, 0.0, 2.0);
const PLAYER_IN: Vec3 = Vec3::new(2.0, 0.0, 8.0);

/// RED with the walls left out of the mesh and the straight move: it went through the wall at x = 2.
#[test]
fn with_the_door_shut_an_attacker_never_gets_in() {
    let mut s = Scene::new(rooms(true), PLAYER_IN);
    let a = s.attacker("hive_drone", ATTACKER_FROM);
    for _ in 0..(60.0 / DT) as usize {
        s.tick();
        assert!(s.at(a).z < WALL_Z, "through the wall or the shut door, at {:?}", s.at(a));
    }
    assert_eq!(s.bites(), 0, "nobody is bitten through a wall");
    assert_eq!(s.state(a), "patrolling", "it still wants in");
    assert!(s.at(a).z > 3.5, "it came up to the wall and waits there, not at {:?}", s.at(a));
}

/// RED with the crowd's paths left out (every chase walking straight, held by the walls): it never
/// reached the player's room. With the walls left out as well, it crossed at x = 2.
#[test]
fn with_the_door_open_it_comes_in_by_the_door() {
    let mut s = Scene::new(rooms(false), PLAYER_IN);
    let a = s.attacker("hive_drone", ATTACKER_FROM);
    let mut crossed = None;
    let mut before = s.at(a);
    for _ in 0..(20.0 / DT) as usize {
        s.tick();
        let now = s.at(a);
        if before.z < WALL_Z && now.z >= WALL_Z {
            crossed = Some(now.x);
        }
        before = now;
    }
    let x = crossed.expect("it reached the player's room");
    assert!(x > DOOR.0 && x < DOOR.1, "it crossed the wall at x = {x}, not in the doorway");
    assert_eq!(s.state(a), "attacking");
    assert!(s.bites() > 0, "and it bites");
}

/// The door opens while it waits: it comes in then, and not before. RED with the hunters aiming only
/// once (the mesh's build not compared): it stood outside the open door, still at z = 4.3.
#[test]
fn a_door_that_opens_lets_it_in_and_one_that_shuts_keeps_it_out() {
    let mut s = Scene::new(rooms(true), PLAYER_IN);
    let a = s.attacker("hive_drone", ATTACKER_FROM);
    for _ in 0..(5.0 / DT) as usize {
        s.tick();
    }
    assert!(s.at(a).z < WALL_Z);
    s.data.insert(CreatureGround::KEY, rooms(false));
    for _ in 0..(20.0 / DT) as usize {
        s.tick();
    }
    assert_eq!(s.state(a), "attacking", "at {:?}", s.at(a));
    // The player goes to the other room and the door shuts behind them.
    s.data.insert(CreatureGround::KEY, rooms(true));
    s.data.insert(PLAYER_FEET_KEY, ATTACKER_FROM);
    let had = s.bites();
    for _ in 0..(20.0 / DT) as usize {
        s.tick();
        assert!(s.at(a).z > WALL_Z, "through the shut door, at {:?}", s.at(a));
    }
    assert_eq!(s.bites(), had, "no bite through the shut door");
}

/// The player leans on the far side of the wall, well within a bite's reach. RED with
/// `CreatureGround::between` left out of `can_bite`: 7 bites landed through the wall in 10 s.
#[test]
fn nothing_is_bitten_through_a_wall() {
    let mut s = Scene::new(rooms(true), Vec3::new(3.0, 0.0, WALL_Z + 0.4));
    let a = s.attacker("hive_drone", Vec3::new(3.0, 0.0, WALL_Z - 0.4));
    for _ in 0..(10.0 / DT) as usize {
        s.tick();
    }
    let apart = s.at(a).distance(s.player_at());
    assert!(apart < 1.3, "the test means nothing unless they are close: {apart}");
    assert_eq!(s.bites(), 0);
}

/// An attacker is one for what it is doing: the same species with no side leaves the player alone,
/// two attackers do not fight each other, and they stand beside each other to bite. RED with every
/// creature of the species put on the attackers' side: the calm one attacked. RED with an attacker
/// that has stopped to bite left out of the crowd (as first written): the two stood 0.10 m apart.
#[test]
fn a_creature_is_an_attacker_by_its_side_and_never_by_its_species() {
    let mut s = Scene::new(rooms(false), PLAYER_IN);
    let calm = s.spawn("hive_drone", PLAYER_IN + Vec3::X * 1.0);
    let (one, two) = (s.attacker("hive_drone", ATTACKER_FROM), s.attacker("hive_drone", ATTACKER_FROM + Vec3::X));
    let targets_ok = |s: &Scene| {
        [one, two].iter().all(|e| s.world.get::<&AIBehavior>(*e).unwrap().target == Some(s.player.to_bits().into()))
    };
    for _ in 0..(15.0 / DT) as usize {
        s.tick();
        assert_ne!(s.state(calm), "attacking", "a creature on no side attacks nobody");
        assert!(targets_ok(&s), "an attacker went for something other than the player");
    }
    assert!(s.bites() > 0);
    let apart = s.at(one).distance(s.at(two));
    assert!(apart > 0.4, "two attackers stand in one another, {apart} m apart");
}

/// How far it goes in 1.5 s of open floor: its species' own speed, and never faster than the
/// player can run. RED with the old fixed 4 m/s: the drone went 6.0 m.
#[test]
fn it_moves_at_its_own_speed_and_never_faster_than_the_player_runs() {
    let gone = |species: &str, run: Option<f32>| {
        let open = CreatureGround { player_run_mps: run, params: CrowdParams { accel: 100.0, ..Default::default() }, ..Default::default() };
        let mut s = Scene::new(open, Vec3::new(25.0, 0.0, 0.0));
        let a = s.attacker(species, Vec3::ZERO);
        for _ in 0..45 {
            s.tick();
        }
        s.at(a).x
    };
    let (drone, crab) = (gone("hive_drone", None), gone("silicon_crab", None));
    assert!((9.0..=10.6).contains(&drone), "a hive drone runs at 7 m/s: {drone} m in 1.5 s");
    assert!((1.8..=2.3).contains(&crab), "a silicon crab walks at 1.5 m/s: {crab} m in 1.5 s");
    let held = gone("hive_drone", Some(4.0));
    assert!((5.2..=6.1).contains(&held), "with a player who runs at 4 m/s it is no faster: {held} m in 1.5 s");
}

/// Furniture turns it aside as it does everyone who walks. RED with the furniture left out of the
/// mesh and the straight move: it stood inside the table.
#[test]
fn it_goes_round_a_table() {
    let table = Footprint { centre: (2.0, 3.5), half: (1.0, 0.4), yaw: 0.0, y0: 0.0, y1: 0.8 };
    let mut ground = rooms(false);
    ground.walls.truncate(4); // one open room
    ground.furniture = vec![table];
    let mut s = Scene::new(ground, Vec3::new(2.0, 0.0, 6.0));
    let a = s.attacker("hive_drone", Vec3::new(2.0, 0.0, 1.0));
    for _ in 0..(10.0 / DT) as usize {
        s.tick();
        let p = s.at(a);
        assert!(!table.contains(p.x, p.z), "inside the table, at {p:?}");
    }
    assert_eq!(s.state(a), "attacking");
}

/// It brakes for whoever it bites: from a full run it stops in front of the player and stays there.
/// Seen in the running game, 2026-12-22, before it braked: it bit in passing, slid on through the
/// player and stood 0.4 m behind them. The walking numbers are the shipped file's.
#[test]
fn it_stops_in_front_of_who_it_bites() {
    let mut ground = rooms(false);
    ground.walls.truncate(4); // one open room
    ground.params = CrowdParams { accel: 14.0, turn_rate: 10.0, arrive_m: 0.2, personal_m: 0.0, wander: false, ..Default::default() };
    let mut s = Scene::new(ground, Vec3::new(5.0, 0.0, 8.5));
    let a = s.attacker("hive_drone", Vec3::new(5.0, 0.0, 0.8));
    let mut nearest = f32::MAX;
    for _ in 0..(4.0 / DT) as usize {
        s.tick();
        nearest = nearest.min(s.at(a).distance(s.player_at()));
    }
    assert!(s.bites() > 0, "it bites");
    assert!(nearest > 0.6, "it ran into the player: {nearest} m from the middle of them");
    assert!(s.at(a).z < s.player_at().z, "it stands in front, not at {:?}", s.at(a));
}

/// Somebody walking away at 4 m/s is caught by a drone that runs at 7 and bitten. RED with the
/// target's own speed left out of the braking: it slowed for where they were and never got there.
#[test]
fn it_catches_somebody_walking_away() {
    let open = CreatureGround { params: CrowdParams { accel: 14.0, turn_rate: 10.0, arrive_m: 0.2, ..Default::default() }, ..Default::default() };
    let mut s = Scene::new(open, Vec3::new(6.0, 0.0, 0.0));
    s.attacker("hive_drone", Vec3::ZERO);
    for _ in 0..(6.0 / DT) as usize {
        let on = s.player_at() + Vec3::X * 4.0 * DT;
        s.data.insert(PLAYER_FEET_KEY, on);
        s.tick();
    }
    assert!(s.bites() > 0, "it never caught them");
}

/// A HEAVY ONE CAN BE STEPPED ROUND: a blow lands only in front of it, and it turns no faster than its weight lets it. For whoever
/// stands behind it that is most of a second, and hardly any for a nimble one, besides the time it draws back.
#[test]
fn a_heavy_one_can_be_stepped_round() {
    let first_blow_s = |turns: f32| {
        let mut s = Scene::new(CreatureGround::default(), Vec3::new(0.0, 0.0, -1.0));
        let a = s.attacker("hive_drone", Vec3::ZERO);
        let strikes = Strikes { blow: 5.0, door: 5.0, every_s: 0.5, leaves: Leaves::Nothing };
        s.world.insert_one(a, Fights { speed_mps: 4.0, gathers: 6.0, turns, strikes, sense: Sense::default() }).unwrap();
        (1..90).find(|_| { s.tick(); s.bites() > 0 }).map(|n| n as f32 * DT).expect("it never struck")
    };
    let (heavy, nimble) = (first_blow_s(3.4), first_blow_s(12.0));
    let (heavy, nimble) = (heavy - crate::ai::WINDS_UP_S, nimble - crate::ai::WINDS_UP_S);
    assert!((0.6..=0.8).contains(&heavy) && (0.0..0.3).contains(&nimble), "a heavy one strikes behind it after {heavy:.2} s, a nimble one after {nimble:.2} s");
}

/// NO BLOW COMES WITHOUT A WARNING: one that is made from parts draws back before each, the first too, for as long as it takes to step
/// away; whoever has stepped away by then is not hit. It says what it is about to do all the while: go for somebody, strike,
/// go home. A creature of data/creatures.csv strikes as it always did.
///
/// RED 2026-12-23 three times: with nothing said before a blow, with one of creatures.csv drawing back as well, and with it not
/// said that one is leaving.
#[test]
fn it_draws_back_before_every_blow() {
    let strikes = Strikes { blow: 5.0, door: 5.0, every_s: 1.2, leaves: Leaves::Nothing };
    let fights = Fights { speed_mps: 4.0, gathers: 6.0, turns: 9.0, strikes, sense: Sense::default() };
    let scene = |fights: Option<Fights>, off_m: f32| {
        let mut s = Scene::new(CreatureGround::default(), Vec3::new(0.0, 0.0, off_m));
        let a = s.attacker("hive_drone", Vec3::ZERO);
        s.world.insert_one(a, AboutTo::default()).unwrap();
        if let Some(f) = fights {
            s.world.insert_one(a, f).unwrap();
        }
        (s, a)
    };
    let about = |s: &Scene, a| *s.world.get::<&AboutTo>(a).unwrap();
    // The person stands still: before each blow it has said so for as long as it draws back.
    let (mut s, a) = scene(Some(fights), 6.0);
    let (mut said_s, mut hunted, mut blows) = (0.0, false, 0);
    for _ in 0..(8.0 / DT) as usize {
        s.tick();
        hunted |= about(&s, a) == AboutTo::Hunt;
        if s.bites() > blows {
            blows = s.bites();
            assert!((WINDS_UP_S - 2.5 * DT..WINDS_UP_S + 2.5 * DT).contains(&said_s), "blow {blows} was said {said_s:.2} s before");
            said_s = 0.0;
        } else if about(&s, a) == AboutTo::Strike {
            said_s += DT;
        }
    }
    assert!(hunted && blows >= 3, "{blows} blows");
    // They step away as soon as it draws back.
    let (mut s, a) = scene(Some(fights), 6.0);
    for _ in 0..(6.0 / DT) as usize {
        s.tick();
        if about(&s, a) == AboutTo::Strike {
            let away = s.player_at() + Vec3::Z * 5.5 * DT;
            s.data.insert(PLAYER_FEET_KEY, away);
        }
    }
    assert_eq!(s.bites(), 0, "it struck somebody who had stepped away");
    // It goes home.
    let home = Errand { to: Vec3::ZERO, facing: Vec3::ZERO, near_m: 0.5, notice_m: 0.0, past_walls: false, deafened: false, leaves: true, within: None };
    s.world.insert_one(a, home).unwrap();
    s.tick();
    assert_eq!(about(&s, a), AboutTo::Leave);
    let first_s = |fights| {
        let (mut s, _) = scene(fights, 1.0);
        (1..200).find(|_| { s.tick(); s.bites() > 0 }).expect("it never struck") as f32 * DT
    };
    assert!(first_s(None) + 0.3 < first_s(Some(fights)), "one of creatures.csv waits too");
}

/// A RAIDER'S BLOW IN A DRILL IS FELT LIKE ANY OTHER, from where they stand, and takes nothing.
///
/// RED 2026-12-23 with the raider's blow not said: nothing was felt in 10 s.
#[test]
fn a_blow_in_a_drill_is_felt_and_takes_nothing() {
    use crate::hit_feel::{Hit, What, KEY_HITS};
    let mut s = Scene::new(rooms(true), Vec3::new(2.0, 0.0, 3.5));
    s.data.insert(KEY_HITS, Mutex::new(Vec::<Hit>::new()));
    let a = s.attacker("hive_drone", ATTACKER_FROM);
    s.world.insert_one(a, super::Raider::default()).unwrap();
    for _ in 0..(10.0 / DT) as usize {
        s.tick();
    }
    let felt = s.data.get::<Mutex<Vec<Hit>>>(KEY_HITS).unwrap().lock().unwrap().clone();
    assert!(!felt.is_empty() && felt.iter().all(|h| h.what == What::Taken && h.by == Some(a) && h.share == super::PRACTICE_SHARE), "{felt:?}");
    assert!(felt.iter().all(|h| h.from.is_some_and(|f| (0.2..2.5).contains(&f.distance(h.at)))), "from where they stand: {felt:?}");
    assert_eq!(s.bites(), 0);
}
