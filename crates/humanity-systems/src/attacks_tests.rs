//! Alien invasions rung 2 (docs/design/alien-invasions.md, section 10): one attack at one gate.
//! "Off gives none. Few gives one, with its warning first. It ends by itself, held or not."
//!
//! A yard (z 0 to 5) and a shop (z 5 to 10), 10 m wide, with a wall between them and a door 1 m wide
//! at x 7 to 8. They come out at the yard's far corner, and what they want is in the shop. The door
//! is a wall to them until it is forced, as the engine makes it (src/engine/attacks.rs).

use super::*;
use crate::ai::{AISystem, CreatureGround, PLAYER_FEET_KEY};
use crate::attack_guns::GunIs;
use crate::combat::damage::DamageEvent;
use crate::hit_feel::KEY_HITS;
use crate::notices;
use humanity_core::ecs::components::Wallet;
use humanity_ship::crowd_nav::{CrowdParams, FloorRect};
use humanity_ship::wall_collision::WallSegment;

/// What drives them off (rung 6c).
#[path = "attack_scares_tests.rs"]
mod scares;
#[path = "attack_machines_tests.rs"]
mod machines;
/// Those that eat metal (rung 8e).
#[path = "attack_stones_tests.rs"]
mod stones;
#[path = "attack_gifts_tests.rs"]
mod gifts;
#[path = "attack_notes_tests.rs"]
mod notes;
/// A part of the ship lost and taken back (rung 7a).
#[path = "attack_held_tests.rs"]
mod held;
#[path = "attack_watch_tests.rs"]
mod watch;
#[path = "attack_controls_tests.rs"]
mod controls;
#[path = "attack_growth_tests.rs"]
mod growth;

const DT: f32 = 1.0 / 20.0;
const WALL_Z: f32 = 5.0;
const HOUR: f64 = 3600.0;
/// Aboard, and nowhere near the yard.
const FAR: Vec3 = Vec3::new(500.0, 0.0, 500.0);

fn wall(a: (f32, f32), b: (f32, f32)) -> WallSegment {
    WallSegment { y0: 0.0, y1: 3.0, ..WallSegment::at_every_height(a, b, 0.05) }
}

fn schedule() -> Schedule {
    Schedule::from_ron(
        br#"(
        first_after_h: 10.0,
        enough_on: 1,
        drill: (first_after_h: 1000.0, warning_s: 10.0, out_s: 30.0),
        peaceful: (out_s: 10.0, forgotten_s: 90.0),
        levels: { drills: (share: 0.5, every_h: (8.0, 14.0)), few: (share: 0.5, every_h: (16.0, 28.0)), normal: (share: 0.9, every_h: (5.0, 10.0)) },
        attacks: [(
            id: "test", comes: Kind("hive_drone"), way: "shop", weight: 1.0, most: 6, sign: "attack.sign.yard_crate", wants: "attack.wants.food",
            warning_s: 20.0, approach_s: 30.0, breach_s: 60.0, inside_s: 60.0, take_s: 5.0, retreat_s: 30.0, notice_m: 8.0,
        )],
    )"#,
    )
    .expect("the test's schedule reads")
}

fn ways(strength: f32) -> Ways {
    Ways {
        ways: vec![Way {
            id: "shop".into(),
            zone: "mall".into(),
            place: "attack.place.mall_goods_door".into(),
            door: (7.5, WALL_Z),
            also_shut: vec![],
            outside: (7.5, 4.3),
            inside: (7.5, 5.8),
            from: (1.0, 1.0),
            goal: (2.0, 8.5),
            strength,
            mend_min: 30.0,
            seats: vec![(4.0, 9.0), (5.0, 9.0), (6.0, 9.0)],
            hurt_place: "attack.place.food_hall".into(),
            section: None,
            watch: None,
        }],
    }
}

fn jobs() -> attack_jobs::Jobs {
    attack_jobs::Jobs::from_ron(
        br#"(
        helped_pays: 25,
        hurt_most: 3,
        medic_min: 15.0,
        hurts: [(id: "bleeding", says: "attack.hurt.bleeding", worst: 3), (id: "bite", says: "attack.hurt.bite", worst: 2)],
        jobs: [
            (id: "first_aid", does: Treat(forgiving, ["bleeding", "bite"]), work_s: 5.0, what: "w", why: "w", practice: "care_work.first_aid", pays: 5, sound: none),
            (id: "press", does: Treat(realistic, ["bleeding"]), work_s: 5.0, what: "w", why: "w", practice: "care_work.first_aid", sound: none),
            (id: "dress", does: Treat(realistic, ["bleeding"]), work_s: 5.0, what: "w", why: "w", practice: "care_work.first_aid", pays: 5, sound: none),
            (id: "wash", does: Treat(realistic, ["bite"]), work_s: 5.0, what: "w", why: "w", practice: "care_work.first_aid", pays: 5, sound: none),
            (id: "brace", does: Brace(adds: 120.0, most: 8), work_s: 10.0, what: "w", why: "w", did: "attack.job.brace_did", practice: "door_work.brace", sound: hammer),
            (id: "gun_on", does: SwitchOn, work_s: 4.0, what: "w", why: "w", did: "attack.job.gun_on_did", practice: "door_work.gun_on", sound: none),
            (id: "gun_load", does: Load, work_s: 2.0, what: "w", why: "w", did: "attack.job.gun_load_did", practice: "gun.load", sound: none),
            (id: "gun_safe", does: Clear, work_s: 1.0, what: "w", why: "w", practice: "gun.clear", sound: none),
            (id: "gun_back", does: Clear, work_s: 1.0, what: "w", why: "w", did: "attack.job.gun_back_did", practice: "gun.clear", sound: none),
            (id: "patch", does: Mend(forgiving), work_s: 15.0, what: "w", why: "w", practice: "door_work.weld", pays: 15, sound: none),
            (id: "clean", does: Mend(realistic), work_s: 5.0, what: "w", why: "w", practice: "door_work.clean", sound: none),
            (id: "weld", does: Mend(realistic), work_s: 5.0, what: "w", why: "w", practice: "door_work.weld", pays: 15, sound: none),
            (id: "let_in", does: LetIn, work_s: 1.0, what: "w", why: "w", practice: "door_work.let_in", sound: none),
            (id: "nest_clear", does: Clean(forgiving), work_s: 2.0, what: "w", why: "w", practice: "door_work.nest", pays: 10, clears: true, sound: none),
            (id: "nest_soak", does: Clean(realistic), work_s: 2.0, what: "w", why: "w", practice: "door_work.nest", sound: none),
            (id: "nest_bag", does: Clean(realistic), work_s: 2.0, what: "w", why: "w", practice: "door_work.nest", pays: 10, clears: true, sound: none),
            (id: "net_unplug", does: Unplug, work_s: 1.0, what: "w", why: "w", did: "attack.job.net_unplug_did", practice: "cabinet_work.unplug", sound: none),
            (id: "net_start", does: Restart(forgiving), work_s: 2.0, what: "w", why: "w", did: "attack.job.net_start_did", practice: "cabinet_work.restart", clears: true, sound: none),
            (id: "net_check", does: Restart(realistic), work_s: 1.0, what: "w", why: "w", practice: "cabinet_work.restart", sound: none),
            (id: "net_start_clean", does: Restart(realistic), work_s: 2.0, what: "w", why: "w", did: "attack.job.net_start_did", practice: "cabinet_work.restart", clears: true, sound: none),
            (id: "net_keys", does: Restart(realistic), work_s: 1.0, what: "w", why: "w", practice: "cabinet_work.keys", sound: none),
            (id: "net_plug", does: Plug, work_s: 1.0, what: "w", why: "w", practice: "cabinet_work.unplug", pays: 15, sound: none),
            (id: "scare_drier", does: Scare("drier"), work_s: 1.0, what: "w", why: "w", did: "attack.job.scare_drier_did", practice: "door_work.scare", sound: none),
            (id: "scare_wet", does: Scare("water"), work_s: 1.0, what: "w", why: "w", practice: "door_work.scare", sound: none),
            (id: "scare_light", does: Scare("floodlight"), work_s: 1.0, what: "w", why: "w", practice: "door_work.scare", sound: none),
            (id: "mould_clear", does: Wipe(forgiving), work_s: 1.0, what: "w", why: "w", did: "attack.job.mould_did", practice: "mould_work.wipe", pays: 1, clears: true, sound: none),
            (id: "mould_water", does: StopWater, work_s: 1.0, what: "w", why: "w", did: "attack.job.mould_water_did", practice: "mould_work.water", pays: 5, sound: none),
            (id: "mould_dress", does: Dress, work_s: 1.0, what: "w", why: "w", practice: "mould_work.dress", sound: none),
            (id: "mould_wash", does: Wipe(realistic), work_s: 1.0, what: "w", why: "w", practice: "mould_work.wipe", clears: true, sound: none),
            (id: "mould_bag", does: Wipe(realistic), work_s: 1.0, what: "w", why: "w", did: "attack.job.mould_did", practice: "mould_work.wipe", pays: 1, sound: none),
        ],
    )"#,
    )
    .expect("the test's jobs read")
}

struct Scene {
    world: hecs::World,
    data: DataStore,
    attacks: AttackSystem,
    ai: AISystem,
}

impl Scene {
    /// Nobody is at the yard: the person is aboard, far off.
    fn new(strength: f32, level: Level) -> Scene {
        let mut data = DataStore::new();
        notices::register(&mut data);
        data.insert("damage_events", Mutex::new(Vec::<(u64, DamageEvent)>::new()));
        data.insert(KEY_HITS, Mutex::new(Vec::<Hit>::new()));
        let csv = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/creatures.csv")).expect("creatures.csv reads");
        data.insert("creature_registry", CreatureRegistry::from_csv(&csv).expect("creatures.csv parses"));
        data.insert(sim_seed::SLOT, 7u64);
        data.insert(SCHEDULE_KEY, schedule());
        data.insert(WAYS_KEY, ways(strength));
        data.insert(attack_jobs::KEY, jobs());
        data.insert(attack_jobs::CREW_KEY, ["Ada", "Ben", "Cho", "Dov", "Eve"].map(String::from).to_vec());
        data.insert(crate::harm::KEY, crate::harm::Harm::Combat);
        data.insert("skill_registry", crate::skills::shipped_for_tests());
        data.insert("xp_grants", Mutex::new(Vec::<crate::skills::SkillXPEvent>::new()));
        data.insert(AttackGround::KEY, AttackGround { level, runs: Runs::Alone, fighting: Fighting::Forgiving, people: vec![(ME, FAR)], places: BTreeMap::from([("mall".to_string(), Vec3::ZERO)]) });
        data.insert(PLAYER_FEET_KEY, FAR);
        register(&mut data);
        let mut world = hecs::World::new();
        // Strong, so several come.
        world.spawn((Controllable, Transform::default(), Health { current: 2500.0, max: 2500.0 }, Wallet { credits: 100 }));
        Scene { world, data, attacks: AttackSystem::default(), ai: AISystem::new() }
    }

    fn ground(&mut self, f: impl FnOnce(&mut AttackGround)) {
        let mut g = self.data.get::<AttackGround>(AttackGround::KEY).unwrap().clone();
        f(&mut g);
        self.data.insert(AttackGround::KEY, g);
    }

    /// One step of the game: the yard with its door as the attack has it, the attack, the bodies. Where the shop is a part they can
    /// keep there is a walk behind it, and a door to that.
    fn tick(&mut self) {
        let mut walls = vec![
            wall((0.0, 0.0), (10.0, 0.0)),
            wall((10.0, 0.0), (10.0, 10.0)),
            wall((0.0, 10.0), (0.0, 0.0)),
            wall((0.0, WALL_Z), (7.0, WALL_Z)),
            wall((8.0, WALL_Z), (10.0, WALL_Z)),
        ];
        let w = self.data.get::<Ways>(WAYS_KEY).unwrap();
        // Broken in, or held open.
        let open = |at: (f32, f32)| self.now(|a| a.doors(w).iter().any(|(_, d, h)| *d == at && matches!(h, DoorHold::Forced | DoorHold::Open)));
        if !open((7.5, WALL_Z)) {
            walls.push(wall((7.0, WALL_Z), (8.0, WALL_Z)));
        }
        let walk = w.ways.iter().any(|w| w.section.is_some());
        if walk {
            walls.extend([wall((10.0, 10.0), (3.5, 10.0)), wall((2.5, 10.0), (0.0, 10.0)), wall((10.0, 10.0), (10.0, 15.0)), wall((10.0, 15.0), (0.0, 15.0)), wall((0.0, 15.0), (0.0, 10.0))]);
        }
        if !walk {
            walls.push(wall((10.0, 10.0), (0.0, 10.0)));
        } else if !open((3.0, 10.0)) {
            walls.push(wall((3.5, 10.0), (2.5, 10.0)));
        }
        self.data.insert(
            CreatureGround::KEY,
            CreatureGround {
                walls,
                floors: vec![(0.0, vec![FloorRect { min: (0.0, 0.0), max: (10.0, if walk { 15.0 } else { 10.0 }) }])],
                params: CrowdParams { accel: 20.0, turn_rate: 12.0, ..Default::default() },
                ..Default::default()
            },
        );
        self.attacks.tick(&mut self.world, DT, &self.data);
        self.ai.tick(&mut self.world, DT, &self.data);
    }

    /// Time played with nothing under way: the attack's own clock alone, a minute at a time.
    fn play_h(&mut self, hours: f64) {
        for _ in 0..(hours * 60.0) as usize {
            self.attacks.tick(&mut self.world, 60.0, &self.data);
        }
    }

    fn now<R>(&self, f: impl FnOnce(&mut Attacks) -> R) -> R {
        with(&self.data, f).unwrap()
    }

    fn stage(&self) -> Option<Stage> {
        self.now(|a| a.now.as_ref().map(|n| n.stage))
    }

    fn start(&mut self) {
        self.now(|a| a.ask = Some(Ask::Start));
        self.tick();
        assert_eq!(self.stage(), Some(Stage::Warning), "one starts when it is asked for");
    }

    /// Step until `stage`, or fail after `most_s`.
    fn until(&mut self, stage: Option<Stage>, most_s: f32) -> f32 {
        let mut t = 0.0;
        while self.stage() != stage {
            assert!(t < most_s, "not {stage:?} after {most_s} s, still {:?}: {:?}", self.stage(), self.now(|a| a.clone()));
            self.tick();
            t += DT;
        }
        t
    }

    /// The Use key at the door.
    fn press(&mut self) -> bool {
        self.press_at(Target::Door("shop".into()))
    }

    fn press_at(&mut self, target: Target) -> bool {
        let (w, j) = (self.data.get::<Ways>(WAYS_KEY).unwrap(), self.data.get::<attack_jobs::Jobs>(attack_jobs::KEY).unwrap());
        let mode = self.data.get::<AttackGround>(AttackGround::KEY).unwrap().fighting;
        self.now(|a| attack_jobs::start(a, ME, j, w, &target, mode))
    }

    /// Step until the work under way is done.
    fn work_done(&mut self) {
        let mut t = 0.0;
        while self.now(|a| a.part(ME).work.is_some()) {
            self.tick();
            t += DT;
            assert!(t < 20.0, "the work never ends: {:?}", self.now(|a| a.part(ME).work.clone()));
        }
    }

    /// What was felt since this was last asked.
    fn felt(&self) -> Vec<Hit> {
        std::mem::take(&mut *self.data.get::<Mutex<Vec<Hit>>>(KEY_HITS).unwrap().lock().unwrap())
    }

    fn hurt(&self) -> Vec<Hurt> {
        self.now(|a| a.hurt.clone())
    }

    fn credits(&self) -> i64 {
        self.world.query::<&Wallet>().iter().map(|w| w.credits).sum()
    }

    /// The skills practised so far.
    fn practised(&self) -> Vec<String> {
        self.data.get::<Mutex<Vec<crate::skills::SkillXPEvent>>>("xp_grants").unwrap().lock().unwrap().iter().map(|g| g.skill_id.clone()).collect()
    }

    fn creatures(&self) -> usize {
        self.world.query::<&humanity_core::ecs::components::Creature>().iter().count()
    }
}

/// OFF GIVES NONE, however long you play; and turning it Off ends one under way, takes its bodies out
/// of the world and leaves no door broken.
///
/// RED 2026-12-22 with one under way left alone by Off: still Inside, all six of them.
#[test]
fn off_gives_none_and_ends_one_under_way() {
    let mut s = Scene::new(60.0, Level::Off);
    for _ in 0..200 {
        s.play_h(1.0);
        assert_eq!(s.stage(), None, "an attack came with Attacks Off");
    }
    s.now(|a| a.ask = Some(Ask::Start));
    s.tick();
    assert_eq!(s.stage(), None, "Off means none, even asked for");

    let mut s = Scene::new(60.0, Level::Few);
    s.start();
    s.until(Some(Stage::Inside), 60.0);
    assert!(s.creatures() > 0);
    s.ground(|g| g.level = Level::Off);
    s.tick();
    assert_eq!((s.stage(), s.creatures()), (None, 0));
    let w = s.data.get::<Ways>(WAYS_KEY).unwrap();
    assert!(s.now(|a| a.doors(w).is_empty()), "no door stays held or broken");
}

/// FEW GIVES ONE, WITH ITS WARNING FIRST, and none in a new character's first ten hours: the warning
/// is said, and nothing is out while it lasts.
///
/// RED 2026-12-22, twice: the first time it ran, because the warning's end ended the approach in the
/// same step, so they broke a door from across the yard; and with the first hours' wait left out,
/// because the first then came by the level's own clock ("none came").
#[test]
fn few_gives_one_with_its_warning_first() {
    let mut s = Scene::new(60.0, Level::Few);
    let mut hours = 0.0;
    while s.stage().is_none() {
        s.play_h(0.1);
        hours += 0.1;
        assert!(hours < 11.0, "none came");
    }
    assert!(hours > 9.8, "one came after {hours:.1} h");
    assert_eq!(s.stage(), Some(Stage::Warning));
    let said = notices::take(&s.data, notices::WORLD);
    assert_eq!(said.len(), 1, "the warning is said once: {said:?}");
    let left = s.now(|a| a.now.as_ref().unwrap().left_s);
    assert_eq!(left, 20.0, "the whole of the warning is ahead");
    for _ in 0..(19.0 / DT) as usize {
        s.tick();
        assert_eq!((s.stage(), s.creatures()), (Some(Stage::Warning), 0), "nothing is out while the warning lasts");
    }
    s.until(Some(Stage::Approach), 2.0);
    assert!(s.creatures() > 0, "then they are out");
}

/// LEFT ALONE, IT ENDS BY ITSELF: they break the door, take what they came for and go, all of them,
/// before the sum of its lengths. The door is broken, and the crew have mended it half an hour on.
/// The next one is at least sixteen hours off.
///
/// RED 2026-12-22 with a body that is back where it came from never counted as gone: still in the
/// retreat after 60 s.
#[test]
fn left_alone_they_break_in_take_what_they_want_and_leave() {
    let mut s = Scene::new(60.0, Level::Few);
    s.start();
    s.until(Some(Stage::Breach), 40.0);
    let broke = s.until(Some(Stage::Inside), 30.0);
    assert!(broke > 2.0, "the door took {broke} s to break");
    let inside = s.until(None, 60.0);
    assert!((5.0..25.0).contains(&inside), "left after {inside} s inside");
    assert_eq!(s.creatures(), 0, "nothing is left behind");
    let w = s.data.get::<Ways>(WAYS_KEY).unwrap().clone();
    let (last, fought, next) = s.now(|a| (a.last, a.fought, a.next_in_s.unwrap()));
    assert_eq!((last, fought), (Some(Outcome::Took), 1));
    assert!((16.0 * HOUR..=28.0 * HOUR).contains(&next), "the next one in {:.1} h", next / HOUR);
    assert_eq!(s.now(|a| a.doors(&w).iter().map(|d| d.2).collect::<Vec<_>>()), [DoorHold::Forced]);
    s.play_h(0.55);
    assert!(s.now(|a| a.doors(&w).is_empty()), "the crew have mended it");
    let mut said = notices::take(&s.data, notices::WORLD);
    said.retain(|n| !n.starts_with("Hurt when the door gave") && !n.starts_with("The medics"));
    assert_eq!(said.len(), 3, "the warning, the end, the door mended: {said:?}");
}

/// EVERY BLOW ON THE DOOR IS SOMEBODY'S, and they take turns at it: each is felt at the door, with who
/// struck it and where they stood, so the one you hear is the one you see lean in. The door giving way
/// is felt once, after the last of them.
///
/// RED 2026-12-23 with the first one there always the one to strike: "1 of them strike".
#[test]
fn the_blows_on_a_door_are_struck_in_turn() {
    let mut s = Scene::new(400.0, Level::Few);
    s.start();
    s.until(Some(Stage::Breach), 40.0);
    s.felt();
    s.until(Some(Stage::Inside), 60.0);
    let mut felt = s.felt();
    let gave = felt.iter().position(|h| h.what == What::DoorGave).expect("the door giving way is felt");
    felt.truncate(gave + 1);
    assert!(felt.pop().is_some_and(|h| h.at.distance(Vec3::new(7.5, h.at.y, WALL_Z)) < 0.1));
    assert!(felt.len() >= 4 && felt.iter().all(|h| h.what == What::DoorHit && h.at.distance(Vec3::new(7.5, h.at.y, WALL_Z)) < 0.1), "{felt:?}");
    let mut who: Vec<_> = felt.iter().map(|h| h.by.expect("somebody struck it")).collect();
    assert!(felt.iter().all(|h| h.from.is_some_and(|f| f.distance(h.at) < 3.0)), "from beside the door: {felt:?}");
    who.sort();
    who.dedup();
    assert!(who.len() > 1, "{} of them strike", who.len());
}

/// A DOOR THAT HOLDS LONG ENOUGH IS HELD: they give up when the breach's time is over, and leave.
///
/// RED 2026-12-22 with the breach's own length left out: still at the door after 61 s.
#[test]
fn a_door_that_holds_long_enough_is_held() {
    let mut s = Scene::new(1.0e6, Level::Few);
    s.start();
    s.until(Some(Stage::Breach), 40.0);
    let at_it = s.until(Some(Stage::Retreat), 61.0);
    assert!(at_it > 59.0, "they tried for {at_it} s");
    s.until(None, 31.0);
    assert_eq!((s.now(|a| a.last), s.creatures()), (Some(Outcome::Held), 0));
    assert!(s.now(|a| a.broken.is_empty()));
}

/// EVERY ONE DOWN AT THE DOOR IS HELD TOO, there and then. The dead stay where they fell, to be
/// looted, as anything the person kills does.
///
/// RED 2026-12-22 with the dead still counted as about: the breach went on.
#[test]
fn it_is_over_when_none_is_left_standing() {
    let mut s = Scene::new(1.0e6, Level::Normal);
    s.start();
    s.until(Some(Stage::Breach), 40.0);
    let all: Vec<hecs::Entity> = s.now(|a| a.now.as_ref().unwrap().bodies.iter().filter_map(|b| b.entity).collect());
    for e in &all {
        s.world.get::<&mut Health>(*e).unwrap().current = 0.0;
        s.world.insert_one(*e, Dead::default()).unwrap();
    }
    s.tick();
    assert_eq!((s.stage(), s.now(|a| a.last)), (None, Some(Outcome::Held)));
    assert!(all.iter().all(|e| s.world.contains(*e)), "the dead lie where they fell");
}

/// NOBODY HAS TO BE THERE: with the person off the ship when they come out, or while they are about,
/// the crew deal with it, and nothing is broken.
///
/// RED 2026-12-22 with the check left out: they came out all the same.
#[test]
fn off_the_ship_the_crew_deal_with_it() {
    for away_from in [Stage::Warning, Stage::Breach] {
        let mut s = Scene::new(1.0e6, Level::Few);
        s.start();
        s.until(Some(away_from), 40.0);
        s.ground(|g| g.people.clear());
        s.until(None, 21.0);
        assert_eq!((s.now(|a| a.last), s.creatures()), (Some(Outcome::Crew), 0), "from the {away_from:?}");
        assert!(s.now(|a| a.broken.is_empty()));
        let clock = s.now(|a| a.next_in_s);
        s.play_h(40.0);
        assert_eq!(s.stage(), None, "none starts while the person is away (next was {clock:?})");
    }
}

/// CLOSED IN THE MIDDLE, IT GOES ON WHERE IT WAS: saved at the door and read back into a new world,
/// it is the same step, the same door, and as many of them, as hurt as they were.
///
/// RED 2026-12-22 with the bodies' health left out of the save's way back: 45 for 20.
#[test]
fn a_saved_attack_goes_on_where_it_was() {
    let mut s = Scene::new(500.0, Level::Normal);
    s.start();
    s.until(Some(Stage::Breach), 40.0);
    for _ in 0..40 {
        s.tick();
    }
    let hurt = s.now(|a| a.now.as_ref().unwrap().bodies[0].entity.unwrap());
    s.world.get::<&mut Health>(hurt).unwrap().current = 20.0;
    s.tick();
    let saved = serde_json::to_string(&for_save(&s.data)).unwrap();
    let before = s.now(|a| a.clone());

    let mut t = Scene::new(500.0, Level::Normal);
    restore(&t.data, &serde_json::from_str(&saved).expect("it reads back"));
    t.tick();
    let (was, is) = (before.now.unwrap(), t.now(|a| a.now.clone().unwrap()));
    assert_eq!((is.stage, is.count, is.here()), (Stage::Breach, was.count, was.here()));
    assert!((is.door - was.door).abs() < 1.0 && (is.left_s - was.left_s).abs() < 0.2, "{is:?} for {was:?}");
    assert_eq!(t.creatures(), was.here());
    let e = is.bodies[0].entity.expect("it is in the world");
    assert_eq!(t.world.get::<&Health>(e).unwrap().current, 20.0);
    assert!(t.world.get::<&Transform>(e).unwrap().position.distance(Vec3::from_array(was.bodies[0].at)) < 0.5, "where it stood");
    t.until(None, 200.0);
}

/// THEY COME OUT ON THIS SIDE OF THE WALLS, clear of each other, however many they are: in a row from
/// where they come out towards the door.
///
/// RED 2026-12-22 with the line they had first, across the way instead of along it: the first of six
/// started at z -1.25, past the wall.
#[test]
fn six_come_out_inside_the_yard_and_clear_of_each_other() {
    let mut s = Scene::new(1.0e6, Level::Normal);
    s.start();
    s.now(|a| a.ask = Some(Ask::Next));
    s.attacks.tick(&mut s.world, DT, &s.data);
    let at: Vec<Vec3> = s.now(|a| a.now.as_ref().unwrap().bodies.iter().map(|b| Vec3::from_array(b.at)).collect());
    assert_eq!(at.len(), 6);
    for (i, p) in at.iter().enumerate() {
        assert!((0.3..9.7).contains(&p.x) && (0.3..WALL_Z - 0.3).contains(&p.z), "one starts in a wall or past it, at {p:?}: {at:?}");
        assert!(at[..i].iter().all(|q| q.distance(*p) > 0.8), "two start in one place: {at:?}");
    }
}

/// HOW MANY COME follows how strong the defender is, at least one and never past the row's most.
///
/// RED 2026-12-22 with the share left out of `how_many`: 4 for 2.
#[test]
fn how_many_come_follows_the_defender() {
    let drone = points(45.0, ai::Strikes::bite(45.0).per_s());
    let bare = points(100.0, crate::combat::UNARMED_DAMAGE / crate::combat::SWING_S);
    let armed = points(100.0, 25.0 / crate::combat::SWING_S);
    assert_eq!(how_many(0.5, bare, drone, 6), 1);
    assert_eq!(how_many(0.5, armed, drone, 6), 2);
    assert_eq!(how_many(0.9, armed, drone, 6), 4);
    assert_eq!(how_many(0.9, armed * 100.0, drone, 6), 6);
}

/// THE SHIPPED FILES: they read, every attack's species, way in and words are there, and the built-in
/// copies are the same files.
///
/// RED 2026-12-22 with the way's `place` naming a word that is not there: "attack.place.nowhere has no
/// words".
#[test]
fn the_shipped_attacks_name_what_there_is() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let read = |f: &str| std::fs::read(data.join(f)).unwrap_or_else(|e| panic!("data/{f}: {e}"));
    let s = Schedule::from_ron(&read(SCHEDULE_FILE)).expect("the schedule reads");
    let w = Ways::from_ron(&read(WAYS_FILE)).expect("the ways in read");
    let kinds = CreatureRegistry::from_csv(&read("creatures.csv")).unwrap();
    let parts = Parts::load(&data).expect("the parts read");
    let cabinets = attack_controls::Cabinets::from_ron(&read(attack_controls::FILE)).expect("the cabinets read");
    let growths = Growths::from_ron(&read(attack_growth::FILE)).expect("the growths read");
    let en: serde_json::Value = serde_json::from_slice(&read("i18n/en.json")).unwrap();
    let said = |key: &str| key.split('.').try_fold(&en, |v, k| v.get(k)).is_some_and(|v| v.as_str().is_some_and(|w| !w.is_empty()));
    assert!(!s.attacks.is_empty());
    for r in &s.attacks {
        let (known, wants) = match &r.comes {
            Comes::Kind(id) => (kinds.get(id).is_some(), said(&r.wants)),
            Comes::Family(id) => (parts.family(id).is_some(), r.wants.is_empty()),
            Comes::Controls(id) => (cabinets.get(id).is_some_and(|c| c.way == r.way), r.wants.is_empty()),
            Comes::Growth(id) => (growths.get(id).is_some_and(|b| b.way == r.way && said(&b.place)), r.wants.is_empty()),
        };
        assert!(known, "{}: nobody is {:?}", r.id, r.comes);
        assert!(w.get(&r.way).is_some(), "{}: no way in {}", r.id, r.way);
        assert!(said(&r.sign) && wants, "{}: {} or {} has no words", r.id, r.sign, r.wants);
    }
    for way in &w.ways {
        assert!(said(&way.place) && said(&way.hurt_place), "{}: {} or {} has no words", way.id, way.place, way.hurt_place);
        assert!(way.section.as_ref().is_none_or(|s| said(&s.place) && !s.doors.is_empty() && !s.nests.is_empty()), "{}: {:?}", way.id, way.section);
    }
    // Every job says what it is and why, teaches something and has its thanks when it is counted.
    let jobs = attack_jobs::Jobs::from_ron(&read(attack_jobs::FILE)).expect("the jobs read");
    let practice: serde_json::Value = serde_json::from_slice(&read("skills/practice.json")).unwrap();
    for j in &jobs.jobs {
        assert!(said(&j.what) && said(&j.why), "{}: {} or {} has no words", j.id, j.what, j.why);
        assert!(practice["practices"].get(&j.practice).is_some(), "{}: {} teaches nothing", j.id, j.practice);
        // The last step of clearing a jam is the one that counts.
        let counted = match j.does {
            attack_jobs::Does::Brace { .. } | attack_jobs::Does::SwitchOn | attack_jobs::Does::Load | attack_jobs::Does::Scare(_) | attack_jobs::Does::Give(_) => true,
            attack_jobs::Does::Clear => jobs.at_a_gun(attack_jobs::Does::Clear).last() == Some(j),
            // Of the steps at a cabinet, the cable that stops it and the start that gets it clean.
            attack_jobs::Does::Unplug => true,
            attack_jobs::Does::Restart(_) => j.clears,
            // The water that lives on is stopped, and each patch counts once it is gone.
            attack_jobs::Does::StopWater => true,
            attack_jobs::Does::Wipe(mode) => jobs.wiping(mode).last() == Some(j),
            attack_jobs::Does::Mend(_) | attack_jobs::Does::Treat(..) | attack_jobs::Does::Clean(_) | attack_jobs::Does::LetIn | attack_jobs::Does::Plug | attack_jobs::Does::Dress => false,
        };
        assert_eq!(said(&j.did), counted, "{}: its thanks", j.id);
        if let attack_jobs::Does::Treat(_, hurts) = &j.does {
            assert!(hurts.iter().all(|h| jobs.hurts.iter().any(|k| k.id == *h)), "{} treats {hurts:?}", j.id);
        }
    }
    // Everybody who can be hurt has a seat to be taken to, and each way of being hurt has its words and
    // pays the same to treat in both modes.
    let crew = attack_jobs::crew_names(&read(attack_jobs::CREW_FILE)).expect("the crew read");
    assert!(crew.len() >= jobs.hurt_most as usize && !crew.iter().any(|n| n == "CB-7"), "a robot is not hurt: {crew:?}");
    assert!(w.ways.iter().all(|w| w.seats.len() >= jobs.hurt_most as usize));
    for h in &jobs.hurts {
        assert!(said(&h.says), "{}: {} has no words", h.id, h.says);
        let pays = |mode| jobs.treating(&h.id, mode).map(|j| j.pays).sum::<i64>();
        assert_eq!(pays(Fighting::Forgiving), pays(Fighting::Realistic), "{}", h.id);
    }
    let pays = |mode| jobs.mending(mode).map(|j| j.pays).sum::<i64>();
    assert_eq!(pays(Fighting::Forgiving), pays(Fighting::Realistic), "a mended door pays the same in both modes");
    let pays = |mode| jobs.cleaning(mode).map(|j| j.pays).sum::<i64>();
    assert_eq!(pays(Fighting::Forgiving), pays(Fighting::Realistic), "and so does a nest");
    let pays = |mode| jobs.wiping(mode).map(|j| j.pays).sum::<i64>();
    assert_eq!(pays(Fighting::Forgiving), pays(Fighting::Realistic), "and a patch of what grows");
    // The setting says the hours the file holds.
    for (level, key) in [(Level::Drills, "attacks_drills"), (Level::Few, "attacks_few"), (Level::Normal, "attacks_normal")] {
        let (from, to) = s.levels[&level].every_h;
        let words = en["gameplay"][key].as_str().expect("the level has its words");
        assert!(words.contains(&format!("{from} to {to} hours")), "gameplay.{key} does not say {from} to {to} hours: {words}");
    }
    for (file, bytes) in [SCHEDULE_FILE, WAYS_FILE, attack_jobs::FILE].map(|f| (f, read(f))) {
        let built_in = humanity_core::embedded_data::get_embedded(file).unwrap_or_else(|| panic!("{file} is not built in"));
        assert_eq!(built_in.as_bytes(), bytes, "{file}");
    }
}

/// WHO NEVER STRIKES A BLOW HOLDS THE DOOR AND IS CREDITED (rung 3a). A door that three of them break
/// when it is left alone holds while one person keeps bracing it; they are thanked and paid; bracing
/// taught them construction; and nobody was hit. One press goes on by itself, brace after brace.
///
/// RED 2026-12-22 with a brace that adds nothing: it gave, and they were inside.
#[test]
fn who_never_strikes_a_blow_holds_the_door_and_is_credited() {
    let mut left = Scene::new(200.0, Level::Few);
    left.start();
    left.until(None, 300.0);
    assert_ne!(left.now(|a| a.last), Some(Outcome::Held), "left alone, it breaks");
    assert_eq!(left.credits(), 100, "and who did nothing is paid nothing");
    assert!(!notices::said(&left.data).iter().any(|n| n.contains("thanks")), "{:?}", notices::said(&left.data));

    let mut s = Scene::new(200.0, Level::Few);
    s.start();
    assert!(s.press(), "it can be braced from the warning on");
    let w = ways(200.0);
    let mut presses = 1;
    while s.stage().is_some() {
        s.tick();
        assert!(!s.now(|a| a.doors(&w).iter().any(|(.., h)| *h == DoorHold::Forced)), "it gave: {:?}", s.now(|a| a.now.clone()));
        if s.now(|a| a.part(ME).work.is_none()) && s.press() {
            presses += 1;
        }
    }
    assert_eq!(s.now(|a| a.last), Some(Outcome::Held));
    assert!(presses < 4, "one press goes on by itself: {presses}");
    assert_eq!(s.credits(), 125, "thanked and paid, once");
    let said = notices::said(&s.data);
    assert!(said.iter().any(|n| n.contains("braces set: ") && n.contains("25 CR")), "{said:?}");
    assert!(s.practised().iter().all(|k| k == "construction") && !s.practised().is_empty(), "{:?}", s.practised());
}

/// A BLOW IS PAID THE SAME AS A JOB: whoever stopped them is thanked with the same 25 credits, and one
/// that is called off pays nobody.
///
/// RED 2026-12-22 with the pay left out: thanked in words, and still 100 credits.
#[test]
fn a_blow_is_paid_the_same_as_a_job() {
    let mut s = Scene::new(200.0, Level::Few);
    s.start();
    s.until(Some(Stage::Approach), 30.0);
    for h in s.world.query_mut::<(&mut Health, &Attacker)>() {
        h.0.current = 0.0;
    }
    s.until(None, 5.0);
    assert_eq!(s.credits(), 125, "{:?}", notices::said(&s.data));

    let mut off = Scene::new(200.0, Level::Few);
    off.start();
    assert!(off.press());
    for _ in 0..(12.0 / DT) as usize {
        off.tick();
    }
    off.now(|a| a.ask = Some(Ask::Stop));
    off.tick();
    assert_eq!((off.stage(), off.credits()), (None, 100));
}

/// A BRACED DOOR IS SHUT before they are out, holds no more braces than there is room for, and shows
/// how many it has.
///
/// RED 2026-12-22 with a door being braced not held: nothing held it.
#[test]
fn a_door_takes_only_so_many_braces() {
    let mut s = Scene::new(200.0, Level::Few);
    let (w, j) = (ways(200.0), jobs());
    s.now(|a| a.ask = Some(Ask::Start));
    s.tick();
    // A long warning, to brace in.
    s.now(|a| a.now.as_mut().unwrap().left_s = 500.0);
    assert!(s.now(|a| a.doors(&w).is_empty()), "nothing holds the door in the warning");
    assert!(s.press());
    s.tick();
    assert_eq!(s.now(|a| a.doors(&w).iter().map(|d| d.2).collect::<Vec<_>>()), [DoorHold::Shut], "somebody bracing it has it shut");
    for _ in 0..(200.0 / DT) as usize {
        s.tick();
    }
    let now = s.now(|a| a.now.clone()).unwrap();
    assert_eq!((now.door, now.braced), (200.0, 8.0 * 120.0), "eight of them, and no more");
    assert_eq!((attack_jobs::braces(&now, &j), s.now(|a| a.part(ME).did["brace"])), (8, 8));
    assert!(!s.press(), "there is no room for another");
    assert_eq!(s.now(|a| a.doors(&w).len()), 1, "and it stays shut");
}

/// THE BRACES TAKE THE BLOWS FIRST: one set on a door that is already damaged counts at once, and the
/// door is struck no further until it is worn through.
///
/// RED 2026-12-23 with every blow on the door: braced, it went on giving way.
#[test]
fn the_braces_take_the_blows_first() {
    let mut s = Scene::new(3000.0, Level::Few);
    let j = jobs();
    let door = |s: &Scene| s.now(|a| a.now.as_ref().map(|n| (n.door, attack_jobs::braces(n, &j)))).unwrap();
    s.start();
    s.until(Some(Stage::Breach), 60.0);
    while door(&s).0 > 2600.0 {
        s.tick();
    }
    assert!(s.press());
    while door(&s).1 == 0 {
        s.tick();
    }
    s.now(|a| attack_jobs::stop(a, ME));
    let damaged = door(&s).0;
    assert!(damaged < 2600.0, "{damaged}");
    while door(&s).1 == 1 {
        assert_eq!(door(&s).0, damaged, "the brace takes it");
        s.tick();
    }
    s.tick();
    assert!(door(&s).0 < damaged && s.stage() == Some(Stage::Breach), "and then the door does: {:?}", door(&s));
}

/// A BROKEN DOOR IS MENDED BY HAND, long before the crew come to it: one patch in the forgiving mode,
/// each step in its order in the realistic one, paid once, at the end. And with nobody at it the crew
/// mend it in their own time, as before.
///
/// RED 2026-12-22 with any step taken for the last one: in the realistic mode it was mended after one.
#[test]
fn a_broken_door_is_mended_by_hand() {
    for (mode, steps, skills) in [(Fighting::Forgiving, 1, vec!["welding"]), (Fighting::Realistic, 2, vec!["repair", "welding"])] {
        let mut s = Scene::new(200.0, Level::Few);
        s.ground(|g| g.fighting = mode);
        assert!(!s.press(), "a whole door needs nothing");
        s.now(|a| a.broken.push(Broken { way: "shop".into(), mended_in_s: 1800.0, steps: 0 }));
        for step in 1..=steps {
            assert_eq!(s.credits(), 100, "{mode:?}: not paid before it is mended");
            assert!(s.press(), "{mode:?}: step {step}");
            s.work_done();
        }
        assert!(s.now(|a| a.broken.is_empty()), "{mode:?}: mended after {steps}");
        assert_eq!(s.credits(), 115, "{mode:?}");
        assert_eq!(s.practised(), skills, "{mode:?}");
        assert!(notices::said(&s.data).iter().any(|n| n.starts_with("You have mended")), "{:?}", notices::said(&s.data));
    }
    let mut crew = Scene::new(200.0, Level::Few);
    crew.now(|a| a.broken.push(Broken { way: "shop".into(), mended_in_s: 1800.0, steps: 1 }));
    crew.play_h(0.6);
    assert!(crew.now(|a| a.broken.is_empty()));
    assert_eq!(crew.credits(), 100);
}

/// THE CREW AT A DOOR THAT GAVE ARE HURT, one for each attacker at it and three at the most, each
/// somebody else on a seat of their own; none are at a door that held. The medics see to them all
/// within the hour, whoever is bleeding first, and nobody dies of the wait. They do not vanish in front
/// of a person.
///
/// RED 2026-12-22 with every medic coming at once: all three at 900 s, for one after another.
#[test]
fn the_crew_at_a_door_that_gave_are_hurt_and_the_medics_come() {
    let mut held = Scene::new(200.0, Level::Few);
    held.start();
    assert!(held.press());
    while held.stage().is_some() {
        held.tick();
        if held.now(|a| a.part(ME).work.is_none()) {
            held.press();
        }
    }
    assert_eq!((held.now(|a| a.last), held.hurt()), (Some(Outcome::Held), vec![]), "it held");

    let mut s = Scene::new(200.0, Level::Few);
    s.start();
    s.until(Some(Stage::Inside), 200.0);
    let hurt = s.hurt();
    let here = s.now(|a| a.now.as_ref().unwrap().here());
    assert_eq!(hurt.len(), here.min(3), "{here} at the door: {hurt:?}");
    let different = |f: fn(&Hurt) -> String| hurt.iter().map(f).collect::<std::collections::BTreeSet<_>>().len();
    assert_eq!((different(|h| h.name.clone()), different(|h| h.seat.to_string())), (hurt.len(), hurt.len()), "{hurt:?}");
    let said = notices::said(&s.data);
    assert!(said.iter().any(|n| n.starts_with("Hurt when the door gave") && hurt.iter().all(|h| n.contains(&h.name)) && n.contains("the food hall")), "{said:?}");
    let first_bite = hurt.iter().position(|h| h.hurt == "bite").unwrap_or(hurt.len());
    assert!(hurt[first_bite..].iter().all(|h| h.hurt == "bite"), "whoever is bleeding first: {hurt:?}");
    assert!(hurt.windows(2).all(|w| w[0].medic_in_s < w[1].medic_in_s), "{hurt:?}");

    // A person beside them the whole time.
    s.until(None, 300.0);
    s.ground(|g| g.people = vec![(ME, Vec3::new(5.0, 0.0, 8.0))]);
    s.play_h(1.0);
    assert!(s.hurt().iter().all(|h| h.well_s.is_some()) && s.hurt().len() == hurt.len(), "all seen to and still there: {:?}", s.hurt());
    assert_eq!(notices::said(&s.data).iter().filter(|n| n.starts_with("The medics have seen to")).count(), hurt.len());
    assert_eq!(s.credits(), 100, "the medics' work pays nobody else");
    s.ground(|g| g.people = vec![(ME, Vec3::new(500.0, 0.0, 500.0))]);
    s.play_h(0.1);
    assert_eq!(s.hurt(), vec![], "gone once nobody is looking");
}

/// THE HURT ARE TREATED BY HAND: once in the forgiving mode, each step in its order in the realistic
/// one, paid once, at the end; it teaches first aid, and somebody treated while the attack is on is
/// among what the ship thanks for. Somebody already seen to needs nothing.
///
/// RED 2026-12-22 with any step taken for the last one: Realistic bleeding was seen to after one.
#[test]
fn the_hurt_are_treated_by_hand() {
    for (mode, hurt, steps) in [(Fighting::Forgiving, "bleeding", 1), (Fighting::Realistic, "bleeding", 2), (Fighting::Realistic, "bite", 1)] {
        let mut s = Scene::new(200.0, Level::Few);
        s.ground(|g| g.fighting = mode);
        let ada = || Target::Hurt("Ada".into());
        assert!(!s.press_at(ada()), "nobody is hurt");
        s.start();
        s.now(|a| a.hurt.push(Hurt { name: "Ada".into(), hurt: hurt.into(), way: "shop".into(), seat: 0, steps: 0, medic_in_s: 900.0, well_s: None, acting: false }));
        for step in 1..=steps {
            assert_eq!(s.credits(), 100, "{mode:?} {hurt}: not paid before it is done");
            assert!(s.press_at(ada()), "{mode:?} {hurt}: step {step}");
            s.work_done();
        }
        assert!(s.hurt()[0].well_s.is_some(), "{mode:?} {hurt}: seen to after {steps}");
        assert!(!s.press_at(ada()), "and needs nothing more");
        assert_eq!((s.credits(), s.practised()), (105, vec!["first_aid".to_string(); steps]), "{mode:?} {hurt}");
        s.until(None, 400.0);
        let said = notices::said(&s.data);
        assert!(said.iter().any(|n| n.starts_with("You have seen to Ada")) && said.iter().any(|n| n.contains("people treated: 1")), "{said:?}");
        assert!(!said.iter().any(|n| n.starts_with("The medics have seen to Ada")), "{said:?}");
    }
}

/// Everything a drill must leave as it was, of the attacks and of the world.
fn as_it_was(s: &Scene) -> String {
    let a = s.now(|a| (a.broken.clone(), a.hurt.clone(), a.fought, a.last, a.next_in_s.map(|n| n.round()), a.part(ME).out_s, a.now.is_some()));
    let mut q = s.world.query::<(&Health, &Wallet)>();
    let people: Vec<_> = q.iter().map(|(h, w)| (h.current, w.credits)).collect();
    format!("{a:?} {people:?} {} creatures", s.creatures())
}

/// AFTER A DRILL NOTHING IS CHANGED: with raiders at the door and in the shop, a person among them and
/// struck, crew playing the hurt and one of them treated, the door, everybody's health, the pay and the
/// clock to the next real attack are what they were. No blow is dealt, so no wound comes of it; a hit
/// marks the person out, and then they are left alone and can do nothing at the door until the time is up.
///
/// RED 2026-12-22, twice: the first time it ran, because somebody treated in the drill kept their seat for
/// a minute after it; and with those who act hurt paid for like the rest: 105 credits for 100.
#[test]
fn after_a_drill_nothing_is_changed() {
    let mut s = Scene::new(200.0, Level::Few);
    s.play_h(2.0);
    let before = as_it_was(&s);
    s.now(|a| a.ask = Some(Ask::Drill));
    s.tick();
    assert!(s.now(|a| a.now.as_ref().is_some_and(|n| n.drill && n.left_s <= 10.0)), "one is called, and soon");
    s.until(Some(Stage::Approach), 11.0);
    s.tick();
    let raiders = s.world.query::<(&ai::Raider, &Name)>().iter().count();
    assert_eq!(raiders, s.now(|a| a.now.as_ref().unwrap().here()), "all of them are crew");

    // In their way, in the yard, with something to be hurt by.
    let me = Vec3::new(5.0, 0.0, 2.5);
    s.data.insert(PLAYER_FEET_KEY, me);
    s.world.query_mut::<(&mut Transform, &Controllable)>().into_iter().for_each(|(t, _)| t.position = me);
    let mut t = 0.0;
    while s.now(|a| a.part(ME).out_s) <= 0.0 {
        s.tick();
        t += DT;
        assert!(t < 40.0, "nobody marked them out");
    }
    let blows = |s: &Scene| s.data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap().len();
    assert_eq!(blows(&s), 0, "and it is no blow");
    assert!(!s.press(), "who is marked out can do nothing at the door");
    s.until(Some(Stage::Inside), 200.0);
    s.world.query_mut::<(&mut Transform, &Controllable)>().into_iter().for_each(|(t, _)| t.position = Vec3::splat(500.0));
    s.data.insert(PLAYER_FEET_KEY, Vec3::splat(500.0));
    s.now(|a| a.part_mut(ME).out_s = 0.0);
    let hurt = s.hurt();
    assert!(!hurt.is_empty() && hurt.iter().all(|h| h.acting), "{hurt:?}");
    assert!(s.press_at(Target::Hurt(hurt[0].name.clone())));
    s.work_done();
    s.until(None, 400.0);
    s.tick();
    assert_eq!(blows(&s), 0);
    assert_eq!(as_it_was(&s), before);
    let said = notices::said(&s.data);
    assert!(said.iter().any(|n| n.starts_with("The drill is over")) && said.iter().any(|n| n.starts_with("Well practised") && n.contains("people treated: 1")), "{said:?}");
    assert!(!said.iter().any(|n| n.contains("CR") || n.starts_with("The attack is over")), "{said:?}");
}

/// SOMEBODY BEING TREATED WHEN THE DRILL ENDS IS TREATED TO THE END, by a person who is marked out too:
/// the others who played the hurt get up, and so does this one when the person goes away instead. In the
/// realistic mode nobody is at them between two steps, and that does not end it either.
///
/// RED 2026-12-23, twice: with whoever is marked out kept from helping, and with everybody getting up when
/// the drill ended.
#[test]
fn a_treatment_goes_on_when_the_drill_ends() {
    for stays in [true, false] {
        let mut s = Scene::new(200.0, Level::Few);
        s.ground(|g| (g.fighting, g.people) = (Fighting::Realistic, vec![(ME, Vec3::new(5.0, 0.0, 8.0))]));
        s.now(|a| a.ask = Some(Ask::Drill));
        s.tick();
        s.until(Some(Stage::Inside), 200.0);
        let act = |name: &str, seat| Hurt { name: name.into(), hurt: "bleeding".into(), way: "shop".into(), seat, steps: 0, medic_in_s: 900.0, well_s: None, acting: true };
        s.now(|a| (a.hurt, a.part_mut(ME).out_s) = (vec![act("Ada", 0), act("Ben", 1)], 500.0));
        let ada = || Target::Hurt("Ada".into());
        assert!(s.press_at(ada()), "who is marked out can still help the hurt");
        s.work_done();
        s.until(None, 400.0);
        s.tick();
        let waits = |s: &Scene| s.hurt().iter().filter(|h| h.well_s.is_none()).map(|h| h.name.clone()).collect::<Vec<_>>();
        assert_eq!(waits(&s), ["Ada"], "one step done, and the person is still there");
        if stays {
            assert!(s.press_at(ada()));
            s.work_done();
            let said = notices::said(&s.data);
            assert!(said.iter().any(|n| n.starts_with("You have treated Ada")), "{said:?}");
        }
        s.ground(|g| g.people = vec![(ME, Vec3::new(500.0, 0.0, 500.0))]);
        s.tick();
        s.tick();
        assert_eq!((s.hurt(), s.credits()), (vec![], 100), "and then it is all as it was");
    }
}

/// A RAIDER WHO IS HIT WALKS BACK OUT, unhurt, and the drill is over once all of them are out.
///
/// RED 2026-12-22 with the hit marked and still taken off the health: somebody was hurt.
#[test]
fn a_raider_who_is_hit_is_out_of_the_drill() {
    let mut s = Scene::new(200.0, Level::Few);
    s.now(|a| a.ask = Some(Ask::Drill));
    s.tick();
    s.until(Some(Stage::Breach), 60.0);
    let mut combat = crate::combat::CombatSystem::new();
    let raiders: Vec<hecs::Entity> = s.world.query::<(hecs::Entity, &ai::Raider)>().iter().map(|(e, _)| e).collect();
    for e in &raiders {
        let feet = s.world.get::<&Transform>(*e).unwrap().position;
        let said = crate::combat::player_swing(&mut s.world, &s.data, *e, feet, &crate::combat::Weapon { damage: 1000.0, range: 2.0, ..crate::combat::Weapon::held(None, None) }, "Fists");
        assert!(said.contains("marked out"), "{said}");
    }
    s.felt();
    combat.tick(&mut s.world, DT, &s.data);
    let felt = s.felt();
    assert!(felt.len() == raiders.len() && felt.iter().all(|h| h.what == What::Given && h.struck.is_some_and(|e| raiders.contains(&e))), "each is felt, though it takes nothing: {felt:?}");
    for e in &raiders {
        assert!(s.world.get::<&Dead>(*e).is_err() && s.world.get::<&Health>(*e).is_ok_and(|h| h.current == h.max), "nobody is hurt");
    }
    s.tick();
    assert_eq!(s.stage(), Some(Stage::Retreat), "all of them are out");
    s.until(None, 60.0);
    let said = notices::said(&s.data);
    assert!(said.iter().any(|n| n.contains("held")) && said.iter().any(|n| n.contains(&format!("attackers stopped: {}", raiders.len()))), "{said:?}");
    assert_eq!((s.creatures(), s.credits()), (0, 100));
}

/// BLOWS ARE FORGOTTEN LITTLE BY LITTLE in Peaceful, while the attack goes on: whoever keeps away for a while can take as many
/// again.
///
/// RED 2026-12-23 with blows are never forgotten.
#[test]
fn in_peaceful_a_blow_is_forgotten_in_time() {
    let mut s = Scene::new(1.0e6, Level::Few);
    s.data.insert(crate::harm::KEY, Harm::Peaceful);
    s.start();
    s.until(Some(Stage::Breach), 60.0);
    // Where none of them comes.
    s.data.insert(PLAYER_FEET_KEY, FAR);
    s.now(|a| a.people.entry(ME).or_default().taken = 0.5);
    for _ in 0..(18.0 / DT) as usize {
        s.tick();
    }
    let left = s.now(|a| a.part(ME).taken);
    assert!(s.stage() == Some(Stage::Breach) && (left - 0.3).abs() < 0.01, "18 of the 90 seconds it takes: {left}");
}

/// IN PEACEFUL A REAL ATTACK HURTS NOBODY, from the first blow to the last: somebody who stands in their way feels every
/// blow, loses no health, and once they have taken as many as would have killed them is left alone for a while; then it
/// begins again from none. Their own blows do nothing meanwhile. Attackers who have had enough walk out alive, and
/// it counts as having stopped them.
///
/// RED 2026-12-23 with each of: an attacker dies in peaceful; nobody rests; one that has had enough stays.
/// Red again 2026-12-23 with an attacker dies in peaceful.
#[test]
fn in_peaceful_an_attack_hurts_nobody() {
    let mut s = Scene::new(1.0e6, Level::Few);
    s.data.insert(crate::harm::KEY, Harm::Peaceful);
    s.start();
    let stands = Vec3::new(6.0, 0.0, 3.5);
    s.ground(|g| g.people = vec![(ME, stands)]);
    s.data.insert(PLAYER_FEET_KEY, stands);
    let me = s.world.query::<(hecs::Entity, &Controllable)>().iter().next().unwrap().0;
    s.world.insert(me, (Health { current: 100.0, max: 100.0 }, humanity_core::ecs::components::StatusEffects::default())).unwrap();
    s.until(Some(Stage::Approach), 30.0);
    let mut combat = crate::combat::CombatSystem::new();
    let mut frame = |s: &mut Scene| {
        s.tick();
        combat.tick(&mut s.world, DT, &s.data);
        assert_eq!(s.world.get::<&Health>(me).unwrap().current, 100.0);
        let taken: f32 = s.felt().iter().filter(|h| h.what == What::Taken).map(|h| h.share).sum();
        (taken, s.now(|a| (a.part(ME).out_s, a.part(ME).taken)))
    };
    let mut felt = 0.0;
    let mut t = 0.0;
    while s.now(|a| a.part(ME).out_s) <= 0.0 {
        felt += frame(&mut s).0;
        t += DT;
        assert!(t < 40.0, "they never had enough of it: {felt}");
    }
    assert!((1.0..1.6).contains(&felt), "a rest after {felt} of what would have killed them");
    assert!(s.world.get::<&humanity_core::ecs::components::StatusEffects>(me).unwrap().active.is_empty(), "no wound");
    assert!(notices::said(&s.data).iter().any(|n| n.contains("rest for 10 seconds")), "{:?}", notices::said(&s.data));
    frame(&mut s);
    let near: Vec<hecs::Entity> = s.world.query::<(hecs::Entity, &Attacker)>().iter().map(|(e, _)| e).collect();
    let strike = |s: &mut Scene| {
        for e in &near {
            let feet = s.world.get::<&Transform>(*e).unwrap().position;
            crate::combat::player_swing(&mut s.world, &s.data, *e, feet, &crate::combat::Weapon { damage: 1000.0, range: 2.0, ..crate::combat::Weapon::held(None, None) }, "Fists");
        }
    };
    strike(&mut s);
    frame(&mut s);
    assert!(near.iter().all(|e| s.world.get::<&Health>(*e).is_ok_and(|h| h.current == h.max)), "whoever rests strikes nobody");
    let (mut rested, mut while_resting) = (0.0, 0.0);
    loop {
        let (taken, (out_s, _)) = frame(&mut s);
        if out_s <= 0.0 {
            break;
        }
        while_resting += taken;
        rested += DT;
    }
    assert!((9.0..10.1).contains(&rested) && while_resting < 0.2, "{rested} s of rest, and {while_resting} taken in it");
    strike(&mut s);
    frame(&mut s);
    assert!(near.iter().all(|e| s.world.get::<&Dead>(*e).is_err() && s.world.get::<&Health>(*e).is_ok()), "none of them is dead");
    while s.stage().is_some() {
        frame(&mut s);
        t += DT;
        assert!(t < 100.0, "they never leave: {:?}", s.stage());
    }
    assert_eq!((s.now(|a| a.last), s.creatures(), s.credits()), (Some(Outcome::Held), 0, 125));
    assert_eq!(s.now(|a| a.part(ME).taken), 0.0, "and it is forgotten");
}

/// THE FIRST ONE IS A DRILL, before any real attack; with "Drills only" they all are, a real one under
/// way ends when that is chosen, and Off holds none. None is held at a door that is really broken: the
/// button for one says so first, and asking all the same does not count as having held one.
///
/// RED 2026-12-22 with the first drill left out: the first to come was a real attack.
#[test]
fn a_drill_comes_before_the_first_real_attack() {
    let mut s = Scene::new(200.0, Level::Few);
    let mut early = schedule();
    early.drill.first_after_h = 5.0;
    s.data.insert(SCHEDULE_KEY, early.clone());
    let kind = |s: &Scene| s.now(|a| a.now.as_ref().map(|n| n.drill));
    s.play_h(4.9);
    assert_eq!(kind(&s), None);
    let mut seen = Vec::new();
    for level in [Level::Few, Level::Drills] {
        s.ground(|g| g.level = level);
        for _ in 0..2 {
            let mut h = 0.0;
            while kind(&s).is_none() {
                s.play_h(0.02);
                h += 0.02;
                assert!(h < 40.0, "{level:?}: none after {h} hours");
            }
            seen.push(kind(&s).unwrap());
            s.now(|a| a.ask = Some(Ask::Stop));
            s.tick();
            assert_eq!(kind(&s), None);
        }
    }
    assert_eq!(seen, [true, false, true, true]);

    s.ground(|g| g.level = Level::Few);
    s.start();
    s.ground(|g| g.level = Level::Drills);
    s.tick();
    assert_eq!(kind(&s), None, "a real one ends when only drills are chosen");
    assert!(drill_can_be_held(&s.data));
    s.now(|a| a.broken.push(Broken { way: "shop".into(), mended_in_s: 1800.0, steps: 0 }));
    assert!(!drill_can_be_held(&s.data), "the only door is broken");
    let held = s.now(|a| a.drilled);
    s.now(|a| a.ask = Some(Ask::Drill));
    s.tick();
    assert_eq!((kind(&s), s.now(|a| a.drilled)), (None, held), "the door is broken");
    s.ground(|g| g.level = Level::Off);
    s.now(|a| a.ask = Some(Ask::Drill));
    s.tick();
    assert_eq!(kind(&s), None, "Off holds none");
}

/// The yard with a guard gun in its far corner, on a supply that is there or is not.
fn guarded(supply: bool) -> Scene {
    // The goods door's own strength (data/attacks/ways_in.ron).
    let mut s = Scene::new(800.0, Level::Normal);
    let guns = Guns::from_ron(
        br#"(guns: [(
            id: "g", name: "attack.gun.yard", machine: "test_gun", way: "shop", at: (9.5, 2.5, 0.5), rests_on: (5.0, 0.0, 4.0),
            cabinet: (9.0, 5.1), stand: (9.0, 5.8), reach_m: 50.0, arc_deg: 85.0, turn_deg_s: 60.0, settle_s: 0.5,
            rounds: 3, apart_s: 0.1, every_s: 2.0, hand_every_s: 0.8, lens_deg: 32.0, damage: 5.0, spread_deg: 0.5,
            holds: 60, hot_after: 45, cools_s: 60.0, jams_after: 70, rests_w: 20.0, works_w: 350.0,
        )])"#,
    );
    s.data.insert(attack_guns::KEY, guns.expect("the test's gun reads"));
    // Its machine, on an island of the ship's, with the ship's tap on it or without.
    s.data.insert(crate::ship_power::DATA_KEY, crate::ship_power::ShipPowerData::load());
    s.world.spawn((
        humanity_core::ecs::components::MachineInstanceId("test_gun".into()),
        humanity_core::ecs::components::PowerConsumer { draw_watts: 20.0, priority: 1, enabled: true },
        humanity_core::ecs::components::PowerCircuit { island: 3 },
    ));
    if supply {
        crate::ship_power::spawn_feed_taps(&mut s.world, crate::ship_power::SHIP_MACHINES, [3]);
    }
    s
}

/// What its machine draws, watts.
fn draws(s: &Scene) -> f32 {
    s.world.query::<(&humanity_core::ecs::components::MachineInstanceId, &humanity_core::ecs::components::PowerConsumer)>().iter().map(|(_, c)| c.draw_watts).sum()
}

/// Play one attack to its end with the ship's electricity running, switching the gun on in the warning:
/// how it ended, how many were stopped, and the rounds fired and landed.
fn play_guarded(s: &mut Scene, switch_on: bool) -> (Option<Outcome>, usize, u32, u32) {
    let mut electricity = crate::electrical::ElectricalSystem::new(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let mut combat = crate::combat::CombatSystem::new();
    s.start();
    if switch_on {
        s.press_at(Target::Gun("g".into()));
    }
    let (mut down, mut fired, mut hits) = (0, 0, 0);
    for _ in 0..(300.0 / DT) as usize {
        electricity.tick(&mut s.world, DT, &s.data);
        s.tick();
        combat.tick(&mut s.world, DT, &s.data);
        let Some(now) = s.now(|a| a.now.clone()) else { break };
        down = now.bodies.iter().filter(|b| b.is == BodyIs::Down).count();
        if let Some(g) = now.guns.get("g") {
            (fired, hits) = (g.fired, g.hits);
            assert_eq!(draws(s), 350.0, "on, it draws what it works with");
        }
    }
    assert!(s.now(|a| a.now.is_none()), "it ended");
    (s.now(|a| a.last), down, fired, hits)
}

/// WITH POWER THE GUN STOPS THE WAVE, AND WITHOUT IT DOES NOTHING. The same six, the same door, nobody
/// there: with the gun on they never get in; with no supply, or with nobody to switch it on, they do.
/// Whoever switched it on is thanked for helping; and it draws its standby again when it is over.
/// RED 2026-12-23 with the gun firing whether it has power or not: without power it stopped all five of them, with 54 rounds.
#[test]
fn a_gun_with_power_stops_them_and_one_without_does_not() {
    let mut s = guarded(true);
    let (how, _, fired, hits) = play_guarded(&mut s, true);
    assert_eq!(how, Some(Outcome::Held), "with power: {fired} rounds, {hits} hits");
    // Six of 45, at 5 a round.
    assert!(hits >= 54 && fired >= hits, "{hits} of {fired}");
    assert!(s.now(|a| a.now.is_none()) && draws(&s) == 20.0, "off again: {} W", draws(&s));
    assert_eq!(s.credits(), 125, "whoever switched it on has helped");
    let seen = s.felt().iter().filter(|h| h.what == crate::hit_feel::What::Shot && h.struck.is_some()).count();
    assert!(seen >= 20, "what is hit is seen to be: {seen}");

    let mut s = guarded(false);
    let (how, down, fired, _) = play_guarded(&mut s, true);
    assert!(how == Some(Outcome::Took) && down == 0 && fired == 0, "without power: {how:?}, {down} down, {fired} rounds");
    let mut s = guarded(true);
    let (how, down, ..) = play_guarded(&mut s, false);
    assert!(how == Some(Outcome::Took) && down == 0, "nobody switched it on: {how:?}, {down} down");
}

/// IT FIRES AT NOBODY ELSE: not the person, in the yard's corner, nor an animal that walked in; and not
/// through the wall at one who is in the shop.
/// RED 2026-12-23 with walls not asked about: nine rounds "through a wall", not one.
#[test]
fn a_gun_fires_at_attackers_it_can_see_and_at_nobody_else() {
    let mut s = guarded(true);
    let hen = {
        let species = s.data.get::<CreatureRegistry>("creature_registry").unwrap().get("chicken").expect("a chicken").clone();
        crate::livestock::spawn_creature_at(&mut s.world, &species, None, Vec3::new(5.0, 0.0, 2.0), [1.0; 3])
    };
    s.start();
    s.press_at(Target::Gun("g".into()));
    s.until(Some(Stage::Breach), 60.0);
    // They are in the shop, and the door is shut behind them.
    s.now(|a| {
        let now = a.now.as_mut().unwrap();
        now.door = f32::MAX;
    });
    let inside: Vec<hecs::Entity> = s.now(|a| a.now.as_ref().unwrap().bodies.iter().filter_map(|b| b.entity).collect());
    for e in &inside {
        s.world.get::<&mut Transform>(*e).unwrap().position = Vec3::new(3.0, 0.0, 8.0);
    }
    s.tick();
    let fired = |s: &Scene| s.now(|a| a.now.as_ref().map_or(0, |n| n.guns["g"].fired));
    let before = fired(&s);
    for _ in 0..(5.0 / DT) as usize {
        for e in &inside {
            if let Ok(mut t) = s.world.get::<&mut Transform>(*e) {
                t.position = Vec3::new(3.0, 0.0, 8.0);
            }
        }
        s.tick();
    }
    assert_eq!(fired(&s), before, "through a wall");
    let whole = |e: hecs::Entity| s.world.get::<&Health>(e).map(|h| h.current >= h.max).unwrap_or(false);
    let person = s.world.query::<(hecs::Entity, &Controllable)>().iter().next().map(|(e, _)| e).unwrap();
    assert!(whole(hen) && whole(person));
}

/// IN A DRILL ITS ROUNDS ARE PAINT: everybody is marked out, and nobody has lost any health.
/// RED 2026-12-23 with a drill's rounds like any other: none of the six was marked out.
#[test]
fn a_gun_marks_raiders_out_and_hurts_nobody() {
    let mut s = guarded(true);
    s.now(|a| a.ask = Some(Ask::Drill));
    s.tick();
    assert!(s.now(|a| a.now.as_ref().is_some_and(|n| n.drill)));
    s.press_at(Target::Gun("g".into()));
    let (mut out, mut t) = (0, 0.0);
    while let Some(n) = s.now(|a| a.now.as_ref().map(|n| n.bodies.iter().filter(|b| b.out).count())) {
        out = n;
        for (h, _) in s.world.query::<(&Health, &Attacker)>().iter() {
            assert!(h.current >= h.max, "{} of {}", h.current, h.max);
        }
        s.tick();
        t += DT;
        assert!(t < 200.0, "the drill never ends");
    }
    assert_eq!(out, 6, "marked out");
    assert!(s.data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap().is_empty());
}

/// One of the attack put at `at` and held there, and the rest taken out of it.
fn one_at(s: &mut Scene, at: Vec3) -> hecs::Entity {
    let e = s.now(|a| {
        let now = a.now.as_mut().unwrap();
        now.bodies.truncate(1);
        now.bodies[0].at = at.to_array();
        now.bodies[0].entity.unwrap()
    });
    s.world.get::<&mut Transform>(e).unwrap().position = at;
    e
}

/// Its controls held on `at` for `seconds`, asking for bursts all the while: the rounds fired and landed.
fn hold_on(s: &mut Scene, target: Option<Vec3>, at: Vec3, seconds: f32) -> (u32, u32) {
    let (yaw, pitch) = attack_guns::toward(Vec3::new(9.5, 2.5, 0.5), at);
    let count = |s: &Scene| s.now(|a| a.now.as_ref().map_or((0, 0), |n| (n.guns["g"].fired, n.guns["g"].hits)));
    let before = count(s);
    for _ in 0..(seconds / DT) as usize {
        if let Some(t) = target {
            one_at(s, t);
        }
        s.now(|a| a.now.as_mut().unwrap().guns.get_mut("g").unwrap().hand = Some(attack_guns::Hand { who: ME, yaw, pitch, fire: true }));
        s.tick();
    }
    let after = count(s);
    (after.0 - before.0, after.1 - before.1)
}

/// BY HAND IT FIRES WHERE IT POINTS, and more often than by itself: at one it points at every round lands, and past
/// them none does. It teaches gunnery. Let go of, it guards by itself again.
/// RED 2026-12-23 with every round of it landing wherever it points: it hit them while it pointed 2.5 m beside them.
#[test]
fn by_hand_a_gun_hits_what_it_points_at() {
    let mut s = guarded(true);
    s.start();
    s.press_at(Target::Gun("g".into()));
    s.until(Some(Stage::Approach), 60.0);
    s.tick();
    let at = Vec3::new(2.0, 0.0, 3.0);
    // The middle of a hive drone's body, on its legs: as high as it is across.
    let middle = at + Vec3::Y * 0.24 * crate::species::Shape::ANIMAL.middle();
    let by_itself = {
        let mut t = guarded(true);
        t.start();
        t.press_at(Target::Gun("g".into()));
        t.until(Some(Stage::Approach), 60.0);
        let before = t.now(|a| a.now.as_ref().unwrap().guns["g"].fired);
        for _ in 0..(4.0 / DT) as usize {
            t.tick();
        }
        t.now(|a| a.now.as_ref().unwrap().guns["g"].fired) - before
    };
    // The time to turn there, then four seconds of it.
    hold_on(&mut s, Some(at), middle, 3.0);
    let (fired, hits) = hold_on(&mut s, Some(at), middle, 4.0);
    assert!(fired >= 12 && fired > by_itself + 4, "{fired} by hand, {by_itself} by itself");
    assert_eq!(hits, fired, "at 8 m every round of it lands");
    assert!(s.practised().contains(&"gunnery".to_string()), "{:?}", s.practised());

    hold_on(&mut s, Some(at), Vec3::new(2.0, 0.2, 0.5), 2.0);
    let (fired, hits) = hold_on(&mut s, Some(at), Vec3::new(2.0, 0.2, 0.5), 3.0);
    assert!(fired >= 6 && hits == 0, "2.5 m beside them: {hits} of {fired}");

    let hits = |s: &Scene| s.now(|a| a.now.as_ref().map_or(0, |n| n.guns["g"].hits));
    let before = hits(&s);
    for _ in 0..(6.0 / DT) as usize {
        one_at(&mut s, at);
        s.tick();
    }
    assert!(hits(&s) > before, "let go of, it goes on by itself");
}

/// BY ITSELF IT NEVER FIRES THROUGH ONE OF OURS: with a hen or a person in its line it holds its fire, and says so.
/// RED 2026-12-23 with nobody's badge asked for: it fired 15 rounds more with "a hen in the way".
#[test]
fn a_gun_does_not_fire_through_one_of_ours() {
    for hen in [true, false] {
        let mut s = guarded(true);
        s.start();
        s.press_at(Target::Gun("g".into()));
        s.until(Some(Stage::Approach), 60.0);
        s.tick();
        let (at, between) = (Vec3::new(2.0, 0.0, 3.0), Vec3::new(2.9, 0.0, 2.7));
        if hen {
            let species = s.data.get::<CreatureRegistry>("creature_registry").unwrap().get("chicken").expect("a chicken").clone();
            crate::livestock::spawn_creature_at(&mut s.world, &species, None, between, [1.0; 3]);
        } else {
            s.data.insert(PLAYER_FEET_KEY, between);
        }
        one_at(&mut s, at);
        let before = s.now(|a| a.now.as_ref().unwrap().guns["g"].fired);
        for _ in 0..(4.0 / DT) as usize {
            one_at(&mut s, at);
            s.tick();
        }
        let g = s.now(|a| a.now.as_ref().unwrap().guns["g"].clone());
        assert_eq!(g.fired, before, "a hen in the way: {hen}");
        assert!(g.held_s > 0.0, "and it says so");
    }
}

/// AIMED BY A PERSON IT STOPS FOR NOBODY (game-modes.md, section 7): its rounds hit whoever stands in the way instead of the
/// attacker behind them. One on a person is told of, and takes nothing in a drill. One on a hen hurts it in Combat, and in
/// Peaceful or a drill does not. Whoever holds it does not shoot themselves.
///
/// RED 2026-12-23 with each of: by hand it passes through ours; paint hurts; a hen dies in peaceful; it shoots whoever holds
/// it.
#[test]
fn aimed_by_hand_a_gun_hits_whoever_is_in_its_way() {
    use crate::harm::Harm;
    let (at, between) = (Vec3::new(2.0, 0.0, 3.0), Vec3::new(2.9, 0.0, 2.7));
    for (ask, harm, hurts) in [(Ask::Start, Harm::Combat, true), (Ask::Start, Harm::Peaceful, false), (Ask::Drill, Harm::Combat, false)] {
        for hen in [false, true] {
            let mut s = guarded(true);
            s.data.insert(crate::harm::KEY, harm);
            s.data.remove(PLAYER_FEET_KEY);
            s.now(|a| a.ask = Some(ask));
            s.tick();
            s.press_at(Target::Gun("g".into()));
            s.until(Some(Stage::Approach), 60.0);
            s.tick();
            let friend = if hen {
                let species = s.data.get::<CreatureRegistry>("creature_registry").unwrap().get("chicken").expect("a chicken").clone();
                crate::livestock::spawn_creature_at(&mut s.world, &species, None, between, [1.0; 3]);
                None
            } else {
                let t = Transform { position: between + Vec3::Y * humanity_ship::wall_collision::EYE_HEIGHT_M, ..Default::default() };
                Some(s.world.spawn((Controllable, Person(7), t, Health { current: 100.0, max: 100.0 })))
            };
            // At the hen itself, which is low; at the attacker, past the legs of the person.
            let point = if hen { between + Vec3::Y * 0.15 } else { at + Vec3::Y * 0.12 };
            hold_on(&mut s, Some(at), point, 3.0);
            s.now(|a| a.on_ours.clear());
            s.data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap().clear();
            let (fired, hits) = hold_on(&mut s, Some(at), point, 4.0);
            let what = format!("{ask:?}, {harm:?}, a hen: {hen}");
            assert!(fired >= 12 && hits == 0, "{what}: {hits} of {fired} went past");
            // A round is dealt by nobody; what the attacker beside them strikes is not counted.
            let struck = s.data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap().iter().filter(|(_, d)| d.by.is_none()).count();
            let told = s.now(|a| std::mem::take(&mut a.on_ours));
            if friend.is_some() {
                assert_eq!((told.len(), struck), (fired as usize, 0), "{what}");
                // Whether Peaceful lets it hurt is asked where it is told (people_blows.rs), and a drill's paint never does.
                assert!(told.iter().all(|b| b.on == 7 && b.by == ME && b.cuts && b.hurts == (ask == Ask::Start) && (b.share - 0.05).abs() < 1e-6), "{what}: {told:?}");
            } else {
                // A hen is smaller than what its rounds spread over there: some go past it, into the floor.
                assert!(told.is_empty() && struck <= fired as usize && if hurts { struck >= 4 } else { struck == 0 }, "{what}: {struck} of {fired}");
            }
        }
    }
    // Whoever holds it is hit by none of it, wherever they stand.
    let mut s = guarded(true);
    s.start();
    s.press_at(Target::Gun("g".into()));
    s.until(Some(Stage::Approach), 60.0);
    s.data.insert(PLAYER_FEET_KEY, between);
    hold_on(&mut s, Some(at), at + Vec3::Y * 0.12, 3.0);
    let (fired, hits) = hold_on(&mut s, Some(at), at + Vec3::Y * 0.12, 3.0);
    assert!(hits == fired && fired > 6 && s.now(|a| a.on_ours.is_empty()), "{hits} of {fired}");
}

/// ON REALISTIC SOMEBODY LOOKS AFTER THE GUN: out of rounds it stops until it is loaded, jammed until the jam is
/// cleared, step by step, and too hot until it is cooler. ON FORGIVING it needs nobody, whatever it needed before.
/// RED 2026-12-23 with a gun that fires on when it is empty: nine rounds from a gun with four in it.
#[test]
fn a_gun_is_looked_after_on_realistic_and_never_on_forgiving() {
    let mut s = guarded(true);
    s.ground(|g| g.fighting = Fighting::Realistic);
    s.start();
    let gun = || Target::Gun("g".into());
    assert!(s.press_at(gun()));
    s.until(Some(Stage::Approach), 60.0);
    let now = |s: &Scene| s.now(|a| a.now.as_ref().unwrap().guns["g"].clone());
    // So many seconds of one of them standing where it sees them: the rounds it fired, and how it is then.
    let run = |s: &mut Scene, seconds: f32| {
        let before = now(s).fired;
        for _ in 0..(seconds / DT) as usize {
            one_at(s, Vec3::new(2.0, 0.0, 3.0));
            s.tick();
        }
        (now(s).fired - before, GunIs::of(Some(&now(s))))
    };
    let set = |s: &mut Scene, left: u32, heat: f32, jams_in: u32| {
        s.now(|a| {
            let g = a.now.as_mut().unwrap().guns.get_mut("g").unwrap();
            (g.left, g.heat, g.jams_in) = (left, heat, Some(jams_in));
        })
    };
    set(&mut s, 60, 0.0, 900);
    assert!(run(&mut s, 3.0).0 >= 3 && !s.press_at(gun()), "full, cold and clean it fires, and needs nothing");

    set(&mut s, 4, 0.0, 900);
    assert_eq!(run(&mut s, 6.0), (4, GunIs::Empty));
    assert!(s.press_at(gun()), "it can be loaded");
    s.work_done();
    assert!(now(&s).left > 50 && !s.press_at(gun()), "{:?}", now(&s));
    assert!(run(&mut s, 3.0).0 >= 3, "and it goes on");

    set(&mut s, 60, 0.0, 2);
    assert_eq!(run(&mut s, 4.0), (2, GunIs::Jammed));
    for step in ["gun_safe", "gun_back"] {
        assert!(s.press_at(gun()));
        assert_eq!(s.now(|a| a.part(ME).work.as_ref().map(|w| w.job.clone())).as_deref(), Some(step));
        assert_eq!(now(&s).fired, { run(&mut s, DT); now(&s).fired }, "nobody's hands are in one that fires");
        s.work_done();
    }
    assert!(run(&mut s, 3.0).0 >= 3, "cleared, it goes on");
    let did = s.now(|a| a.part(ME).did.clone());
    assert_eq!((did.get("gun_load"), did.get("gun_back"), did.get("gun_safe")), (Some(&1), Some(&1), None), "a jam counts once");

    // One more round makes it too hot, and it is half cold after half of a minute.
    set(&mut s, 60, 0.999, 900);
    assert_eq!(run(&mut s, 4.0), (1, GunIs::Hot));
    assert!(!s.press_at(gun()), "nothing to do but wait");
    s.now(|a| a.now.as_mut().unwrap().guns.get_mut("g").unwrap().heat = 0.52);
    assert!(run(&mut s, 6.0).0 >= 3, "cooler, it goes on");

    s.now(|a| {
        let g = a.now.as_mut().unwrap().guns.get_mut("g").unwrap();
        (g.left, g.jammed, g.resting, g.heat) = (0, true, true, 1.0);
    });
    s.ground(|g| g.fighting = Fighting::Forgiving);
    assert!(run(&mut s, 4.0).0 >= 3 && !s.press_at(gun()), "on Forgiving it needs nobody: {:?}", now(&s));
    assert_eq!((now(&s).left, now(&s).jammed), (60, false));
}

// ── Species made from parts (rung 6a) ───────────────────────────────────

/// A strong person against a species of the test's own parts (`species::tests::few`).
fn made() -> Scene {
    let mut s = Scene::new(60.0, Level::Few);
    let mut all = schedule();
    all.attacks[0].comes = Comes::Family("f".into());
    s.data.insert(SCHEDULE_KEY, all);
    s.data.insert(species::KEY, species::tests::few());
    s
}

/// A species of those parts that `is` what a test needs.
fn one_that(s: &Scene, is: impl Fn(&Sheet) -> bool) -> Sheet {
    let parts = s.data.get::<Parts>(species::KEY).unwrap();
    (0..1000).filter_map(|c| parts.make("f", c)).find(|k| is(k)).expect("one there is")
}

/// EACH REAL ONE IS OF ANOTHER SPECIES, drawn in the warning and kept to the end: its bodies have its health and its
/// name, how many come follows how strong one of it is, and the last five are remembered, through a save too. A drill is
/// held as some species, and is not remembered.
/// RED 2026-12-23: with a drill remembered, "a drill is nobody met".
#[test]
fn each_attack_is_of_a_species_of_its_own() {
    let mut s = made();
    let mut met: Vec<Sheet> = Vec::new();
    for i in 0..8 {
        s.start();
        let now = s.now(|a| a.now.clone()).unwrap();
        let kind = now.kind.clone().expect("it is of a species");
        let ours = points(2500.0, crate::combat::UNARMED_DAMAGE / crate::combat::SWING_S);
        assert_eq!(now.count, how_many(0.5, ours, kind.points(), 6), "attack {i}");
        s.until(Some(Stage::Approach), 30.0);
        s.tick();
        let bodies: Vec<(f32, String)> = s.world.query::<(&Health, &Name, &Attacker)>().iter().map(|(h, n, _)| (h.max, n.0.clone())).collect();
        assert_eq!(bodies, vec![(kind.health, kind.name(None)); now.count as usize]);
        met.push(kind);
        s.now(|a| a.ask = Some(Ask::Stop));
        s.until(None, 60.0);
        s.now(|a| a.broken.clear());
    }
    let kept = s.now(|a| a.met.clone());
    assert_eq!(kept.iter().map(|m| m.kind.clone()).collect::<Vec<_>>(), met[3..], "the last five, the newest last");
    assert!(met.windows(2).all(|w| w[0].parts != w[1].parts));

    s.start();
    s.now(|a| {
        let saved: Attacks = serde_json::from_str(&serde_json::to_string(a).unwrap()).unwrap();
        assert_eq!((&saved.met, &saved.now), (&a.met, &a.now), "a save keeps them");
        a.ask = Some(Ask::Stop);
    });
    s.until(None, 60.0);
    let before = s.now(|a| a.met.clone());
    s.now(|a| a.ask = Some(Ask::Drill));
    s.tick();
    assert!(s.now(|a| a.now.as_ref().is_some_and(|n| n.drill)), "a drill is held");
    assert_eq!(s.now(|a| a.met.clone()), before, "a drill is nobody met");
}

/// SOME HAVE HAD ENOUGH before the last of them is down: a wary kind goes once a quarter of what it came with is lost,
/// whoever is still well with it; a keen one never; and in a drill, where nobody is hurt, neither.
/// RED 2026-12-23: with none giving up, a wary one went on with 0.3 lost.
#[test]
fn a_wary_kind_goes_when_a_quarter_of_it_is_lost() {
    for (mind, lost, goes) in [("wary", 0.2, false), ("wary", 0.3, true), ("keen", 0.9, false)] {
        let mut s = made();
        s.start();
        let kind = one_that(&s, |k| k.part("mind") == Some(mind));
        s.now(|a| {
            let now = a.now.as_mut().unwrap();
            (now.kind, now.count) = (Some(kind.clone()), 4);
        });
        s.until(Some(Stage::Approach), 30.0);
        s.tick();
        for (h, _) in s.world.query_mut::<(&mut Health, &Attacker)>() {
            h.current = h.max * (1.0 - lost);
        }
        s.tick();
        s.tick();
        assert_eq!(s.stage() == Some(Stage::Retreat), goes, "{mind}, {lost} lost: {:?}", s.stage());
        assert!(s.now(|a| a.now.as_ref().unwrap().bodies.iter().all(|b| b.is != BodyIs::Down)), "all of them still stand");
    }
}

/// WHOEVER COMES COULD GET IN. Left alone, every one of a dozen in a row has the door down and what it came for: a kind
/// that is too weak for the door, or has no time to take anything, is not sent to it.
/// RED 2026-12-23: with anybody sent, the fourth was held by the door alone.
#[test]
fn whoever_comes_gets_in_when_nobody_does_anything() {
    let mut s = made();
    s.data.insert(WAYS_KEY, ways(600.0));
    for i in 0..12 {
        s.start();
        let kind = s.now(|a| a.now.as_ref().unwrap().kind.clone()).unwrap();
        // Where the first of them is every second, for when it goes wrong.
        let (mut t, mut went) = (0.0, Vec::new());
        while let Some(now) = s.now(|a| a.now.clone()) {
            assert!(t < 250.0, "attack {i} never ends: {went:?}");
            if let Some(b) = now.bodies.first().filter(|_| went.len() as f32 <= t) {
                went.push((now.stage, now.left_s.round(), [b.at[0], b.at[2]], b.took_s));
            }
            s.tick();
            t += DT;
        }
        assert_eq!(s.now(|a| a.last), Some(Outcome::Took), "attack {i}: {kind:?}\n{went:.1?}");
        s.now(|a| (a.broken.clear(), a.hurt.clear()));
    }
}

/// HOW LONG IT KEEPS AT IT IS ITS OWN: one that cannot be long out of water has half as long at the door, and one that
/// looks for a nest is twice as long inside.
/// RED 2026-12-23: with one patience for all, 60 s at the door; with one time to take things, 5 s.
#[test]
fn a_kind_has_its_own_time_at_the_door_and_inside() {
    let mut took = Vec::new();
    // Where each of them is every second, for when it goes wrong.
    let mut went = Vec::new();
    for mind in ["keen", "wary"] {
        let mut s = made();
        s.start();
        let kind = one_that(&s, |k| k.part("mind") == Some(mind) && k.part("body") == Some("tall"));
        s.now(|a| {
            let now = a.now.as_mut().unwrap();
            (now.kind, now.count) = (Some(kind.clone()), 2);
        });
        s.until(Some(Stage::Breach), 60.0);
        let left = s.now(|a| a.now.as_ref().unwrap().left_s);
        let whole = 60.0 * if mind == "wary" { 0.5 } else { 1.0 };
        assert!((left - whole).abs() < 0.2, "{mind}: {left} s at the door");
        s.now(|a| a.ask = Some(Ask::Next));
        s.until(Some(Stage::Inside), 5.0);
        let (mut most, mut t) = (0.0f32, 0.0);
        while s.stage() == Some(Stage::Inside) {
            t += DT;
            if t % 1.0 < DT {
                went.push(s.now(|a| a.now.as_ref().map_or(Vec::new(), |n| n.bodies.iter().map(|b| (b.is, [b.at[0], b.at[2]], b.took_s)).collect())));
            }
            most = s.now(|a| a.now.as_ref().map_or(0.0, |n| n.bodies.iter().map(|b| b.took_s).fold(0.0, f32::max))).max(most);
            s.tick();
        }
        took.push(most);
    }
    assert!((took[0] - 5.0).abs() < 0.2 && (took[1] - 10.0).abs() < 0.2, "{took:?} s for what they came for\n{went:.1?}");
}

/// A SERVER SENDS THE SPECIES WITH EVERY NEW STEP and not with the numbers of every second, and whoever is told has it
/// all the while.
/// RED 2026-12-23: with what was told last not kept, None.
#[test]
fn a_word_of_the_numbers_leaves_the_species_out() {
    use crate::attack_told::{self as told, Told, Worth};
    let mut s = made();
    s.start();
    let kind = s.now(|a| a.now.as_ref().unwrap().kind.clone());
    let first = s.now(|a| Told::of(a));
    let mut there = Attacks::default();
    told::take(&mut there, first.clone(), &s.data);
    assert_eq!(there.now.as_ref().unwrap().kind, kind);
    s.now(|a| a.now.as_mut().unwrap().door -= 5.0);
    let next = s.now(|a| Told::of(a));
    assert!(next.worth(&first) == Worth::Soon);
    let light = serde_json::to_string(&next.light()).unwrap();
    assert!(!light.contains("mass_kg") && light.len() < 600, "{light}");
    told::take(&mut there, serde_json::from_str(&light).unwrap(), &s.data);
    let now = there.now.unwrap();
    assert_eq!((now.door, &now.kind), (55.0, &kind));
}
