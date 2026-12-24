//! A part of the ship lost and taken back (`attack_held`), in the attacks' own test yard: the shop behind the door they break is
//! the part they keep, and it has a door of its own at the back, onto a walk.

use super::*;
use crate::attack_held::{self, Section, OPEN_S};
use crate::attack_scares::{self, Scares};
use crate::attack_told::{Told, Worth};

/// The shop's back door, and seconds for a nest.
const BACK: (f32, f32) = (3.0, 10.0);
const NEST_S: f32 = 10.0;

pub(super) fn section() -> Section {
    Section {
        place: "attack.place.provisions_market".into(),
        from: (0.0, WALL_Z),
        to: (10.0, 10.0),
        doors: vec![BACK],
        middle: (3.0, 7.5),
        nests: vec![(2.0, 7.0), (6.0, 7.0)],
        nest_s: NEST_S,
        crew_h: 90.0 / 3600.0,
        clean_min: 1.0,
    }
}

/// Two of a kind that came to stay, or did not, warned of at the shop in `s`, with nobody near.
fn warned(mut s: Scene, stays: bool, dreads: Option<&str>) -> Scene {
    let mut w = ways(60.0);
    w.ways[0].section = Some(section());
    s.data.insert(WAYS_KEY, w);
    let kind = Sheet { stays, dreads: dreads.map(String::from), ..one_that(&made(), |k| k.part("skin") == Some("bare") && k.part("mind") == Some("keen")) };
    s.start();
    s.now(|a| {
        let now = a.now.as_mut().unwrap();
        (now.kind, now.count) = (Some(kind), 2);
    });
    s
}

fn yard(stays: bool) -> Scene {
    warned(made(), stays, None)
}

fn run(s: &mut Scene, seconds: f32) {
    (0..(seconds / DT) as usize).for_each(|_| s.tick());
}

/// The person stands at `at`.
fn stand(s: &mut Scene, at: Vec3) {
    s.data.insert(PLAYER_FEET_KEY, at);
    s.ground(|g| g.people = vec![(ME, at)]);
    s.world.query_mut::<(&mut Transform, &Controllable)>().into_iter().for_each(|(t, _)| t.position = at);
}

fn nests(s: &Scene) -> usize {
    s.now(|a| a.nests.len())
}

fn back_door(s: &Scene) -> Option<DoorHold> {
    let w = s.data.get::<Ways>(WAYS_KEY).unwrap();
    s.now(|a| a.doors(w).iter().find(|(_, d, _)| *d == BACK).map(|(.., h)| *h))
}

fn out_of_use(s: &Scene) -> usize {
    let w = s.data.get::<Ways>(WAYS_KEY).unwrap();
    s.now(|a| a.out_of_use(w).count())
}

/// All of them are struck down.
fn down(s: &mut Scene) {
    let all: Vec<hecs::Entity> = s.now(|a| a.now.as_ref().unwrap().bodies.iter().filter_map(|b| b.entity).collect());
    all.into_iter().for_each(|e| s.world.get::<&mut Health>(e).unwrap().current = 0.0);
    s.until(None, 5.0);
}

fn has_said(s: &Scene, words: &str) -> bool {
    notices::said(&s.data).iter().any(|n| n.contains(words))
}

/// ONE THAT CAME TO STAY KEEPS A ROOM WITH NOBODY IN IT: its doors shut, it is out of use, and they nest in it, one nest after
/// another and no more than there is room for. The crew take it back by themselves, and clean one nest away after another; then it
/// is in use again. Whoever stayed at home all the while is as they were.
///
/// RED 2026-12-23 with each of: the crew clean while it is lost; in use with a nest in it.
/// Red again 2026-12-23 with one nest and no more.
#[test]
fn one_that_came_to_stay_keeps_a_room_with_nobody_in_it() {
    let mut s = yard(true);
    let whole = |s: &Scene| s.world.query::<(&Health, &Controllable)>().iter().map(|(h, _)| h.current).sum::<f32>();
    let before = (whole(&s), s.credits());
    s.until(Some(Stage::Held), 200.0);
    assert_eq!((back_door(&s), out_of_use(&s), nests(&s)), (Some(DoorHold::Shut), 1, 0));
    assert!(has_said(&s, "stay and nest in it"), "{:?}", notices::said(&s.data));
    run(&mut s, NEST_S * 1.5);
    assert_eq!(nests(&s), 1, "{:?}", s.now(|a| a.now.clone()));
    s.until(Some(Stage::Retreat), 100.0);
    assert_eq!(nests(&s), 2);
    s.until(None, 60.0);
    assert_eq!((s.now(|a| a.last), back_door(&s), out_of_use(&s)), (Some(Outcome::TakenBack), None, 1));
    s.play_h(0.02);
    assert_eq!((nests(&s), out_of_use(&s)), (1, 1), "a minute for the first");
    assert!(!has_said(&s, "The nests are out of"));
    s.play_h(0.02);
    assert_eq!((nests(&s), out_of_use(&s)), (0, 0), "and one more for the second");
    assert!(has_said(&s, "The nests are out of"));
    assert_eq!((whole(&s), s.credits()), before);
    // Their time is up before the second is due: they have made all of them by then.
    let mut s = yard(true);
    s.until(Some(Stage::Held), 200.0);
    run(&mut s, NEST_S * 1.5);
    assert_eq!(nests(&s), 1);
    s.now(|a| a.now.as_mut().unwrap().left_s = 0.0);
    s.tick();
    assert_eq!((s.stage(), nests(&s)), (Some(Stage::Retreat), 2));
}

/// A KIND THAT CAME FOR SOMETHING ELSE TAKES IT AND GOES, and a drill never costs anybody a room.
///
/// RED 2026-12-23 with each of: every kind stays; a drill keeps it too.
#[test]
fn one_that_came_for_something_else_leaves() {
    let mut s = yard(false);
    while s.stage().is_some() {
        assert_ne!(s.stage(), Some(Stage::Held));
        s.tick();
    }
    assert_eq!((s.now(|a| a.last), nests(&s)), (Some(Outcome::Took), 0));
    let s = yard(true);
    let w = s.data.get::<Ways>(WAYS_KEY).unwrap();
    s.now(|a| {
        let now = a.now.as_mut().unwrap();
        assert!(attack_held::kept(now, &w.ways[0]).is_some());
        now.drill = true;
        assert!(attack_held::kept(now, &w.ways[0]).is_none());
    });
}

/// SOMEBODY WHO STANDS IN IT KEEPS IT OURS, without striking a blow: when their time is up they go.
///
/// RED 2026-12-23 with lost with somebody in it.
#[test]
fn somebody_who_stands_in_it_keeps_it_ours() {
    let mut s = yard(true);
    s.until(Some(Stage::Inside), 150.0);
    stand(&mut s, Vec3::new(9.0, 0.0, 9.0));
    while s.stage() == Some(Stage::Inside) {
        s.tick();
    }
    assert_eq!(s.stage(), Some(Stage::Retreat));
    s.until(None, 60.0);
    assert!(nests(&s) == 0 && s.now(|a| a.last) == Some(Outcome::Stopped), "{:?}", s.now(|a| a.last));
}

/// IT IS TAKEN BACK BY A FIGHT, with as many nests in it as they had built.
#[test]
fn it_is_taken_back_by_a_fight() {
    let mut s = yard(true);
    s.until(Some(Stage::Held), 200.0);
    run(&mut s, NEST_S * 1.5);
    down(&mut s);
    assert_eq!((s.now(|a| a.last), nests(&s), back_door(&s)), (Some(Outcome::TakenBack), 1, None));
}

/// IN PEACEFUL IT IS TAKEN BACK THE SAME AND NOBODY DIES: one that has had enough goes home by the door they broke, and the other
/// goes on nesting; when both have, the room is ours again well before the crew would have come, with the nests that are in it.
#[test]
fn in_peaceful_they_are_sent_home_from_it_alive() {
    let mut s = yard(true);
    s.data.insert(crate::harm::KEY, Harm::Peaceful);
    s.until(Some(Stage::Held), 200.0);
    let all: Vec<hecs::Entity> = s.now(|a| a.now.as_ref().unwrap().bodies.iter().filter_map(|b| b.entity).collect());
    let enough = |s: &mut Scene, e: hecs::Entity| s.world.get::<&mut Health>(e).unwrap().current = crate::harm::SPENT;
    enough(&mut s, all[0]);
    run(&mut s, NEST_S * 1.5);
    assert_eq!((s.stage(), s.now(|a| a.now.as_ref().unwrap().here()), nests(&s)), (Some(Stage::Held), 1, 1), "{:?}", s.now(|a| a.now.clone()));
    enough(&mut s, all[1]);
    s.until(None, 25.0);
    assert_eq!((s.now(|a| a.last), nests(&s), back_door(&s)), (Some(Outcome::TakenBack), 1, None));
    assert_eq!(s.world.query::<&Dead>().iter().count(), 0, "nobody died of it");
}

/// AND BY WHAT THEY DREAD, with nobody hurt: once they are in there it is the horn in there that can be sounded, and not the one
/// over the yard; and after three times they have had enough.
///
/// RED 2026-12-23 with the horn outside will do.
#[test]
fn it_is_taken_back_with_a_horn() {
    let mut s = guarded(true);
    s.data.remove(attack_guns::KEY);
    let one = |inside: bool, z: f32, reach_m: f32| {
        format!(
            r#"(id: "horn", name: "n", machine: "test_gun", way: "shop", inside: {inside}, at: (5.0, 2.6, {z:.1}), switch: (5.0, 10.1), stand: (5.0, 10.8), reach_m: {reach_m:.1},
            toward: (5.0, 0.0, 0.0), sound: "s", every_s: 1.0, rests_w: 2.0, works_w: 120.0)"#
        )
    };
    let all = format!("(runs_s: 10.0, rests_s: 5.0, enough: 3, scares: [{}, {}])", one(false, 4.7, 23.0), one(true, 9.7, 24.0));
    s.data.insert(attack_scares::KEY, Scares::from_ron(all.as_bytes()).expect("the test's scares read"));
    let mut jobs = jobs();
    jobs.jobs.push(ron::from_str(r#"(id: "scare_horn", does: Scare("horn"), work_s: 1.0, what: "w", why: "w", did: "attack.job.gun_on_did", practice: "door_work.scare", sound: none)"#).unwrap());
    s.data.insert(attack_jobs::KEY, jobs);
    let mut s = warned(s, true, Some("horn"));
    let reaches = |s: &Scene| s.now(|a| s.data.get::<Scares>(attack_scares::KEY).unwrap().here(a.now.as_ref().unwrap(), "horn").unwrap().reach_m);
    assert_eq!(reaches(&s), 23.0);
    s.until(Some(Stage::Held), 200.0);
    assert_eq!(reaches(&s), 24.0);
    s.now(|a| a.now.as_mut().unwrap().left_s = 3600.0);
    let mut electricity = crate::electrical::ElectricalSystem::new(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    let (mut presses, mut t) = (0, 0.0);
    while s.stage().is_some() {
        if s.stage() == Some(Stage::Held) && s.now(|a| a.part(ME).work.is_none()) && s.press_at(Target::Scare("horn".into())) {
            presses += 1;
        }
        electricity.tick(&mut s.world, DT, &s.data);
        s.tick();
        t += DT;
        assert!(t < 180.0, "they stay: {:?}", s.now(|a| a.now.clone()));
    }
    assert_eq!((presses, s.now(|a| a.last)), (3, Some(Outcome::TakenBack)));
    assert_eq!(s.credits(), 125, "and whoever sounded it is paid as any other");
}

/// A DOOR OF IT CAN BE OPENED FOR A MOMENT, AND THEY DO NOT COME OUT: with somebody in plain sight outside, none of them goes
/// further than its doorway; and it shuts again by itself.
///
/// RED 2026-12-23 with each of: never shut again; they come out after you.
#[test]
fn a_door_of_it_opens_for_a_moment_and_they_do_not_come_out() {
    let mut s = yard(true);
    s.until(Some(Stage::Held), 200.0);
    run(&mut s, 5.0);
    stand(&mut s, Vec3::new(BACK.0, 0.0, 12.5));
    let door = Target::Kept("shop".into(), 0);
    assert!(s.press_at(door.clone()));
    s.work_done();
    assert_eq!(back_door(&s), Some(DoorHold::Open));
    assert!(!s.press_at(door.clone()), "it is open");
    let furthest = |s: &Scene| s.now(|a| a.now.as_ref().unwrap().bodies.iter().map(|b| b.at[2]).fold(0.0, f32::max));
    let (mut t, mut far) = (0.0, 0.0_f32);
    while back_door(&s) == Some(DoorHold::Open) {
        s.tick();
        t += DT;
        far = far.max(furthest(&s));
    }
    assert!((t - OPEN_S).abs() < 0.5 && far < BACK.1 + 1.1, "open for {t} s, and one went to {far}");
    assert_eq!((s.stage(), s.press_at(door)), (Some(Stage::Held), true));
}

/// A NEST IS CLEANED AWAY BY WHOEVER LIKES, in one piece of work or step by step as in life, for the same pay, and it teaches
/// them to; but not while they are still in there.
#[test]
fn a_nest_is_cleaned_away_by_whoever_likes() {
    for (mode, steps) in [(Fighting::Forgiving, 1), (Fighting::Realistic, 2)] {
        let mut s = yard(true);
        s.until(Some(Stage::Held), 200.0);
        run(&mut s, NEST_S * 1.5);
        let nest = Target::Nest("shop".into(), 0);
        assert!(nests(&s) == 1 && !s.press_at(nest.clone()));
        down(&mut s);
        s.ground(|g| g.fighting = mode);
        for _ in 0..steps {
            assert!(nests(&s) == 1 && s.press_at(nest.clone()), "{mode:?}");
            s.work_done();
        }
        // 25 of it for taking the room back.
        assert_eq!((nests(&s), out_of_use(&s), s.credits()), (0, 0, 135), "{mode:?}");
        assert!(s.practised().iter().any(|p| p == "sanitation"), "{:?}", s.practised());
        assert!(!s.press_at(nest), "there is nothing left to do");
    }
}

/// A GAME CLOSED AND OPENED AGAIN FINDS IT AS IT WAS: theirs, with them in it, its nests and its shut doors. A server that was
/// stopped finds it taken back, with the nests still there.
#[test]
fn a_game_closed_and_opened_finds_it_as_it_was() {
    let mut s = yard(true);
    s.until(Some(Stage::Held), 200.0);
    run(&mut s, NEST_S * 1.5);
    let saved = serde_json::to_string(&for_save(&s.data)).unwrap();
    let left_s = s.now(|a| a.now.as_ref().unwrap().left_s);
    let mut again = yard(true);
    restore(&again.data, &serde_json::from_str(&saved).unwrap());
    again.tick();
    assert_eq!((again.stage(), nests(&again), back_door(&again), out_of_use(&again), again.creatures()), (Some(Stage::Held), 1, Some(DoorHold::Shut), 1, 2));
    assert!((again.now(|a| a.now.as_ref().unwrap().left_s) - left_s).abs() < 0.2);
    let after = after_a_stop(s.now(|a| a.clone()), s.data.get::<Ways>(WAYS_KEY));
    assert!(after.now.is_none() && after.last == Some(Outcome::TakenBack) && after.nests.len() == 1, "{after:?}");
}

/// A SERVER SAYS AT ONCE when a nest is there, and that a door was opened; and nothing of its clocks.
#[test]
fn a_server_says_at_once_when_a_nest_is_there() {
    let mut s = yard(true);
    s.until(Some(Stage::Held), 200.0);
    let told = |s: &Scene| s.now(|a| Told::of(a));
    let before = told(&s);
    run(&mut s, 2.0);
    assert_eq!(told(&s).worth(&before), Worth::Nothing);
    run(&mut s, NEST_S);
    let nest = told(&s);
    assert_eq!(nest.worth(&before), Worth::Now);
    s.now(|a| a.now.as_mut().unwrap().open.insert(0, OPEN_S));
    let open = told(&s);
    assert_eq!(open.worth(&nest), Worth::Now);
    run(&mut s, 2.0);
    assert_eq!(told(&s).worth(&open), Worth::Nothing);
}

/// A SECTION NOBODY COULD USE IS REFUSED: a nest outside it, or no time for one.
#[test]
fn a_wrong_section_is_refused() {
    let shipped = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(WAYS_FILE)).unwrap();
    assert!(Ways::from_ron(shipped.as_bytes()).unwrap().ways.iter().any(|w| w.section.is_some()));
    for (was, wrong) in [("nests: [(47.5, 36.3)", "nests: [(37.5, 36.3)"), ("nest_s: 120.0", "nest_s: 0.0"), ("middle: (50.5, 36.3)", "middle: (50.5, 56.3)")] {
        assert!(shipped.contains(was) && Ways::from_ron(shipped.replacen(was, wrong, 1).as_bytes()).is_err(), "{wrong} was taken");
    }
}
