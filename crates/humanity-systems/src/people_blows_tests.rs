//! Who can strike whom on a server, and what comes of it.

use super::*;
use crate::abilities::AbilityRegistry;
use crate::attack_strikes::{ABILITIES_KEY, GEAR_KEY};
use crate::equipment::EquipmentRegistry;

const DT: f32 = 0.1;

fn data() -> DataStore {
    let mut d = DataStore::new();
    let read = |f: &str| std::fs::read(humanity_core::storage::data_dir().join(f)).unwrap();
    d.insert(GEAR_KEY, EquipmentRegistry::from_csv(&read("equipment.csv")).unwrap());
    d.insert(ABILITIES_KEY, AbilityRegistry::from_csv(&read("abilities.csv")).unwrap());
    d
}

fn rules() -> Rules {
    Rules::from_ron(&std::fs::read(humanity_core::storage::data_dir().join(FILE)).unwrap()).unwrap()
}

/// People on a server, each where they stand, all of them there for longer than anybody is safe.
struct Yard {
    people: People,
    at: Vec<Stands>,
    data: DataStore,
    rules: Rules,
}

impl Yard {
    fn new(at: &[(Who, Vec3)]) -> Yard {
        let mut y = Yard { people: People::default(), at: at.iter().map(|(who, feet)| up(*who, *feet)).collect(), data: data(), rules: rules() };
        y.wait(y.rules.safe_s + 0.5);
        y
    }

    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds / DT).round() as usize {
            self.people.step(self.at.iter().copied(), &self.rules, DT);
        }
    }

    fn hit(&mut self, by: Who, whom: Who, with: Option<With>, harm: Harm, wall: bool) -> Result<Blow, No> {
        self.people.strike(by, &Strike { whom, with }, harm, &self.data, |_, _| wall)
    }

    /// Bare hands, in Combat, with nothing in between.
    fn slap(&mut self, by: Who, whom: Who) -> Result<Blow, No> {
        self.hit(by, whom, None, Harm::Combat, false)
    }
}

/// Somebody up and about, and not at a home.
fn up(who: Who, feet: Vec3) -> Stands {
    Stands { who, feet, out: false, home: false, hurt_here: true }
}

fn axe() -> Option<With> {
    Some(With::Item("axe_0".into()))
}

/// THE SERVER'S OWN NUMBERS: a blow takes what the server's data says of what was struck with, in Combat, friend or
/// not. In Peaceful the same blow lands and takes nothing.
///
/// RED 2026-12-23 with each of: peaceful hurts; everything cuts.
#[test]
fn a_blow_takes_what_the_server_says_and_nothing_in_peaceful() {
    for harm in [Harm::Combat, Harm::Peaceful] {
        let mut y = Yard::new(&[(1, Vec3::ZERO), (2, Vec3::X * 1.5)]);
        let b = y.hit(1, 2, axe(), harm, false).unwrap();
        assert_eq!((b.on, b.by, b.cuts, b.hurts), (2, 1, true, harm == Harm::Combat));
        let row = y.data.get::<EquipmentRegistry>(GEAR_KEY).unwrap().get("axe_0").unwrap().damage;
        assert!((b.share - row / 100.0).abs() < 1e-6 && row > 5.0, "{} of {row}", b.share);
        y.wait(2.0);
        let b = y.hit(1, 2, None, harm, false).unwrap();
        assert!(!b.cuts && b.share < row / 100.0, "bare hands: {b:?}");
        assert_eq!(y.hit(1, 2, Some(With::Ability("no such thing".into())), harm, false), Err(No::Nothing));
    }
}

/// NOBODY STRIKES further than they reach, through a wall, faster than their arm goes, themselves, or somebody who is
/// not there or has died; and the dead strike nobody.
///
/// RED 2026-12-23 with each of: it reaches anywhere; through walls; as fast as asked; the dead are struck.
#[test]
fn a_blow_that_could_not_land_does_not() {
    let mut y = Yard::new(&[(1, Vec3::ZERO), (2, Vec3::X * 1.5), (3, Vec3::X * 4.0)]);
    assert_eq!(y.slap(1, 3), Err(No::TooFar));
    assert_eq!(y.hit(1, 2, None, Harm::Combat, true), Err(No::Walled));
    assert_eq!(y.slap(1, 1), Err(No::Nobody));
    assert_eq!(y.slap(1, 9), Err(No::Nobody));
    assert_eq!(y.slap(9, 1), Err(No::Nobody));
    // None of these cost the arm anything.
    assert!(y.slap(1, 2).is_ok());
    assert_eq!(y.slap(1, 2), Err(No::TooSoon));
    y.wait(0.5);
    assert_eq!(y.slap(1, 2), Err(No::TooSoon), "0.5 s after the last, and an arm takes 0.8");
    y.wait(0.2);
    assert!(y.slap(1, 2).is_ok());
    y.wait(2.0);
    y.at[1].out = true;
    y.wait(0.1);
    assert_eq!(y.slap(1, 2), Err(No::Nobody), "she is dead");
    assert_eq!(y.slap(2, 1), Err(No::Nobody), "and strikes nobody");
}

/// PAST HALF WAY ROUND THE RING, where its numbers start again, somebody a step away is a step away: struck, seen to be struck, and
/// behind a wall that stands on either side of that line.
#[test]
fn a_blow_lands_across_the_line_half_way_round_the_ring() {
    let round = 14_592.0_f32;
    let (a, b) = (Vec3::new(5.0, 0.0, round / 2.0 - 0.7), Vec3::new(5.0, 0.0, 0.7 - round / 2.0));
    let mut y = Yard::new(&[(1, a), (2, b), (3, a - Vec3::Z * 4.0)]);
    assert_eq!(y.slap(1, 2), Err(No::TooFar), "on a ship that is no ring");
    y.people.round_m = Some(round);
    // A wall on this side of the line, then one on the other, each in the numbers of its own side.
    for wall in [round / 2.0 - 0.3, 0.3 - round / 2.0] {
        for (by, whom) in [(1, 2), (2, 1)] {
            let walled = |p: Vec3, q: Vec3| (p.z.min(q.z)..p.z.max(q.z)).contains(&wall) && (p - q).length() < 3.0;
            assert_eq!(y.people.strike(by, &Strike { whom, with: None }, Harm::Combat, &y.data, walled), Err(No::Walled), "{by} at {whom}, a wall at {wall}");
        }
    }
    let blow = y.slap(1, 2).unwrap();
    assert_eq!(y.people.near(3, &[blow], &y.rules), [blow], "and is seen from this side of it");
}

/// SOMEBODY WHO WALKS PAST is struck where they were seen a moment ago, and not where they were a second ago.
///
/// RED 2026-12-23 with each of: it reaches anywhere; only where they are now; where they were long ago.
#[test]
fn a_blow_reaches_somebody_where_they_were_seen() {
    let mut y = Yard::new(&[(1, Vec3::ZERO), (2, Vec3::X * 2.0)]);
    let walks = |y: &mut Yard, steps: usize| {
        for _ in 0..steps {
            y.at[1].feet.x += 5.0 * DT;
            y.wait(DT);
        }
    };
    // At a run, 5 m/s: 3.5 m off now, and seen at 2.0 to 3.0 m since.
    walks(&mut y, 3);
    assert!(y.slap(1, 2).is_ok());
    y.wait(DT);
    walks(&mut y, 7);
    assert_eq!(y.slap(1, 2), Err(No::TooFar), "a second later");
}

/// SAFE FOR A WHILE: nobody who has just come in, or is just up again, loses anything to another person; the blow is
/// only seen. After that they do.
///
/// RED 2026-12-23 with each of: hurt as they wake; hurt as they come in; the safe still strike.
#[test]
fn nobody_is_hurt_as_they_wake() {
    let mut y = Yard::new(&[(1, Vec3::ZERO), (2, Vec3::X)]);
    let safe = y.rules.safe_s;
    assert!((5.0..=30.0).contains(&safe));
    y.at[1].out = true;
    y.wait(20.0);
    y.at[1].out = false;
    y.wait(safe - 1.0);
    assert!(!y.slap(1, 2).unwrap().hurts, "just up again");
    y.at.push(up(3, Vec3::Z));
    y.wait(1.5);
    assert!(y.slap(1, 2).unwrap().hurts, "{safe} s later");
    y.wait(1.0);
    assert!(!y.slap(1, 3).unwrap().hurts, "just come in");
    // Nor do they hurt anybody meanwhile: coming in again is no way to strike and be safe.
    assert!(!y.slap(3, 1).unwrap().hurts, "just come in, and strikes");
    // Somebody who goes away and comes back is new.
    let two = y.at.remove(1);
    y.wait(0.1);
    y.at.push(two);
    y.wait(1.0);
    assert!(!y.slap(1, 2).unwrap().hurts, "back again");
}

/// A HOME IS A SAFE PLACE, whosever it is: nobody there loses anything to another person, neither from the street nor from
/// somebody who stands beside them; and nobody strikes out of one.
///
/// RED 2026-12-23 with a home is a place like any.
#[test]
fn nobody_is_hurt_at_a_home() {
    let mut y = Yard::new(&[(1, Vec3::ZERO), (2, Vec3::X)]);
    for (homes, hurts) in [([false, false], true), ([false, true], false), ([true, false], false), ([true, true], false)] {
        (y.at[0].home, y.at[1].home) = homes.into();
        y.wait(1.0);
        assert_eq!(y.slap(1, 2).unwrap().hurts, hurts, "striker and struck at a home: {homes:?}");
    }
}

/// ONE THING AT A TIME: whoever asks for every ability there is at once is given one, and the next 0.8 s later. Between two an
/// arm still strikes.
///
/// RED 2026-12-23 with each of: all abilities at once; the arm waits for what is cast.
#[test]
fn abilities_do_not_all_come_at_once() {
    let mut y = Yard::new(&[(1, Vec3::ZERO), (2, Vec3::X)]);
    let mut all: Vec<String> = y.data.get::<AbilityRegistry>(ABILITIES_KEY).unwrap().defs.values().filter(|a| a.damage_base > 0.0).map(|a| a.id.clone()).collect();
    all.sort();
    assert!(all.len() > 20);
    let at_once = |y: &mut Yard| all.iter().filter(|id| y.hit(1, 2, Some(With::Ability(id.to_string())), Harm::Combat, false).is_ok()).count();
    assert_eq!(at_once(&mut y), 1);
    y.wait(0.5);
    assert_eq!(at_once(&mut y), 0, "half a second later");
    assert!(y.slap(1, 2).is_ok(), "an arm goes by itself");
    y.wait(0.3);
    assert_eq!(at_once(&mut y), 1);
}

/// NOT THROUGH A FLOOR: somebody a storey up or down is out of reach of any blow, however far it goes; on a stair they are not.
///
/// RED 2026-12-23 with each of: through the floor; not up a stair either.
#[test]
fn a_blow_stays_on_its_storey() {
    let mut y = Yard::new(&[(1, Vec3::ZERO), (2, Vec3::Y * 3.0), (3, Vec3::Y * -18.0), (4, Vec3::new(1.0, 0.8, 0.0))]);
    let bolt = || Some(With::Ability("lightning_bolt".into()));
    for (whom, lands) in [(2, Err(No::Walled)), (3, Err(No::Walled)), (4, Ok(()))] {
        assert_eq!(y.hit(1, whom, bolt(), Harm::Combat, false).map(|_| ()), lands, "number {whom}");
    }
}

/// WHO HEARS OF IT: the one struck always; whoever struck never, who felt it already; whoever stands near sees the nearest few;
/// and nobody far off hears a thing.
///
/// RED 2026-12-23 with each of: whoever struck hears it again; heard from afar; a brawl is told whole.
#[test]
fn only_whoever_is_near_hears_of_a_blow() {
    let r = rules();
    let mut at: Vec<(Who, Vec3)> = (0..30).map(|i| (100 + i, Vec3::new(i as f32, 0.0, 3.0))).collect();
    at.extend([(1, Vec3::ZERO), (2, Vec3::X), (3, Vec3::X * 5.0), (4, Vec3::X * (r.seen_m + 5.0))]);
    let y = Yard::new(&at);
    let blow = |on, by| Blow { on, by, share: 0.1, kind: DamageType::Kinetic, cuts: false, hurts: false };
    let one = [blow(2, 1)];
    assert_eq!(y.people.near(2, &one, &r), one);
    assert_eq!(y.people.near(3, &one, &r), one);
    assert_eq!((y.people.near(1, &one, &r).len(), y.people.near(4, &one, &r).len(), y.people.near(9, &one, &r).len()), (0, 0, 0));
    // A brawl: everybody of the row strikes the next, and one of them strikes number 3.
    let mut brawl: Vec<Blow> = (0..29).map(|i| blow(101 + i, 100 + i)).collect();
    brawl.push(blow(3, 129));
    let told = y.people.near(3, &brawl, &r);
    assert_eq!((told.len(), told[0].on), (r.most + 1, 3), "their own first: {told:?}");
    assert!(told[1..].iter().all(|b| (b.on as f32 - 105.0).abs() <= 5.0), "then the nearest to where they stand: {told:?}");
}

/// The file's numbers are held within reason.
#[test]
fn numbers_out_of_reason_are_refused() {
    for bad in ["(safe_s: -1.0, seen_m: 40.0, most: 8)", "(safe_s: 10.0, seen_m: 9000.0, most: 8)", "(safe_s: 10.0, seen_m: 40.0, most: 0)", "(safe_s: 10.0)"] {
        assert!(Rules::from_ron(bad.as_bytes()).is_err(), "{bad}");
    }
    assert_eq!(rules(), Rules::default(), "what a server goes by without the file is what the file says");
}

/// A game with another person in it, `ahead` metres before the player's eye.
fn game(harm: Harm, ahead: f32) -> (hecs::World, DataStore, hecs::Entity, hecs::Entity) {
    use humanity_core::ecs::components::{Controllable, Health, Name, OtherPerson, StatusEffects, Transform};
    let mut d = data();
    d.insert(crate::harm::KEY, harm);
    d.insert("damage_events", std::sync::Mutex::new(Vec::<(u64, crate::combat::damage::DamageEvent)>::new()));
    d.insert("player_death", std::sync::Mutex::new(None::<String>));
    d.insert(crate::hit_feel::KEY_HITS, std::sync::Mutex::new(Vec::<crate::hit_feel::Hit>::new()));
    d.insert(crate::ai::PLAYER_FEET_KEY, Vec3::ZERO);
    crate::attacks::register(&mut d);
    let mut world = hecs::World::new();
    let eye = Vec3::Y * humanity_core::ecs::components::EYE_HEIGHT_M as f32;
    let me = world.spawn((Controllable, Transform { position: eye, ..Default::default() }, Health { current: 100.0, max: 100.0 }, StatusEffects::default()));
    let ben = world.spawn((OtherPerson(12), Name("Ben".into()), Transform { position: eye + Vec3::X * ahead, ..Default::default() }));
    (world, d, me, ben)
}

fn tick(world: &mut hecs::World, d: &DataStore) {
    use humanity_core::ecs::systems::System;
    crate::combat::CombatSystem::new().tick(world, DT, d);
}

/// THE STRIKE KEY AT ANOTHER PERSON asks the server and decides nothing itself: the blow is felt at once, and said to have
/// hurt nobody in Peaceful. Out of reach it asks nothing.
///
/// RED 2026-12-23 with each of: the game decides for itself; it says nothing of peaceful; struck at their eyes.
#[test]
fn a_swing_at_another_person_is_the_servers_to_judge() {
    use crate::combat::{player_swing, Weapon};
    use crate::hit_feel::{Hit, What, KEY_HITS};
    let axe = |d: &DataStore| Weapon::held(d.get(GEAR_KEY), Some("axe_0"));
    for harm in [Harm::Peaceful, Harm::Combat] {
        let (mut world, d, _, ben) = game(harm, 1.5);
        let said = player_swing(&mut world, &d, ben, Vec3::ZERO, &axe(&d), "Axe");
        assert!(said.contains("Ben") && said.contains("Nobody is hurt") == (harm == Harm::Peaceful), "{said}");
        tick(&mut world, &d);
        assert_eq!(crate::attacks::with(&d, |a| std::mem::take(&mut a.at_people)).unwrap(), [(12, Some(With::Item("axe_0".into())))]);
        let felt: Vec<Hit> = std::mem::take(&mut *d.get::<std::sync::Mutex<Vec<Hit>>>(KEY_HITS).unwrap().lock().unwrap());
        assert!(felt.len() == 1 && felt[0].what == What::Given && felt[0].struck == Some(ben), "{felt:?}");
        assert!(felt[0].at.distance(Vec3::X * 1.5) < 1e-4, "at their feet: {:?}", felt[0].at);
    }
    let (mut world, d, _, ben) = game(Harm::Combat, 3.5);
    player_swing(&mut world, &d, ben, Vec3::ZERO, &axe(&d), "Axe");
    tick(&mut world, &d);
    assert!(crate::attacks::with(&d, |a| a.at_people.is_empty()).unwrap());
}

/// ANOTHER PERSON'S BLOW IN COMBAT takes health, leaves an open wound if it was struck with a thing, and names them on the
/// death screen if it was the last.
///
/// RED 2026-12-23 with each of: no wound; killed by a ben.
#[test]
fn another_persons_blow_wounds_and_is_named() {
    use crate::combat::damage::DamageEvent;
    use humanity_core::ecs::components::{Dead, Health};
    let blow = |amount: f32, with: Option<With>, ben: hecs::Entity| DamageEvent { damage_type: DamageType::Kinetic, amount, source_name: Some("Ben".into()), source_is_player: true, by: Some(ben.to_bits().into()), with };
    for (with, wounds) in [(None, 0), (Some(With::Item(String::new())), 1)] {
        let (mut world, d, me, ben) = game(Harm::Combat, 1.5);
        let strike = |world: &mut hecs::World, amount: f32| {
            d.get::<std::sync::Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap().push((me.to_bits().into(), blow(amount, with.clone(), ben)));
            tick(world, &d);
        };
        strike(&mut world, 14.0);
        assert_eq!(world.get::<&Health>(me).unwrap().current, 86.0);
        let left = world.get::<&crate::wounds::Injuries>(me).map_or(0, |i| i.pending.len());
        assert_eq!(left, wounds, "with {with:?}");
        strike(&mut world, 90.0);
        assert!(world.get::<&Dead>(me).is_ok());
        assert_eq!(d.get::<std::sync::Mutex<Option<String>>>("player_death").unwrap().lock().unwrap().as_deref(), Some("struck down by Ben"));
    }
}

/// WHOM A SWING GOES FOR: another person in reach, unless there is a creature and they are only beside it or behind it.
/// Nobody through a wall, and nobody who is not drawn.
///
/// RED 2026-12-23 with each of: beside it is in the way; behind it is in the way; blocked and still struck.
#[test]
fn a_swing_goes_for_whoever_is_in_the_way() {
    use crate::combat::faced_person;
    use humanity_core::ecs::components::Transform;
    let eye = Vec3::Y * humanity_core::ecs::components::EYE_HEIGHT_M as f32;
    let (mut world, _, _, ben) = game(Harm::Combat, 1.5);
    let at = |world: &hecs::World, creature: Option<hecs::Entity>| faced_person(world, eye, Vec3::X, creature, |_| false, |_| false);
    assert_eq!(at(&world, None), Some(ben));
    assert_eq!(faced_person(&world, eye, Vec3::X, None, |e| e == ben, |_| false), None, "somebody blocked");
    assert_eq!(faced_person(&world, eye, Vec3::X, None, |_| false, |_| true), None, "through a wall");
    assert_eq!(faced_person(&world, eye, Vec3::NEG_X, None, |_| false, |_| false), None, "behind the player");
    let creature = world.spawn((Transform { position: Vec3::X * 2.0, ..Default::default() },));
    assert_eq!(at(&world, Some(creature)), Some(ben), "in front of it");
    world.get::<&mut Transform>(ben).unwrap().position = eye + Vec3::new(1.5, 0.0, 0.7);
    assert_eq!(at(&world, Some(creature)), None, "beside it");
    world.get::<&mut Transform>(ben).unwrap().position = eye + Vec3::X * 2.6;
    assert_eq!(at(&world, Some(creature)), None, "behind it");
}
