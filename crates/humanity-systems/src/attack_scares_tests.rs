//! What drives attackers off (`attack_scares`), in the attacks' own test yard: a horn over the door, and a lamp beside it.

use super::*;
use crate::attack_scares::{self, Scares};
use crate::attack_told::{Told, Worth};

/// How long one runs there, and rests, seconds; and how many times are enough.
const RUNS_S: f32 = 10.0;
const RESTS_S: f32 = 5.0;

/// The yard with a horn and a lamp on the shop's wall, on a supply that is there or is not, and two attackers of a kind that
/// dreads `dreads`, warned of. The door stands `strength`.
fn yard(dreads: Option<&str>, strength: f32, supply: bool) -> Scene {
    let mut s = guarded(supply);
    s.data.remove(attack_guns::KEY);
    s.data.insert(WAYS_KEY, ways(strength));
    let one = |id: &str, x: f32| {
        format!(
            r#"(id: "{id}", name: "n", machine: "test_gun", way: "shop", at: ({x:.1}, 2.6, 4.7), switch: ({x:.1}, 5.1), stand: ({x:.1}, 5.8), reach_m: 24.0,
            toward: (5.0, 0.0, 0.0), sound: "s", every_s: 1.0, drowns_steps: {}, rests_w: 2.0, works_w: 120.0)"#,
            id == "horn"
        )
    };
    let all = format!("(runs_s: {RUNS_S:.1}, rests_s: {RESTS_S:.1}, enough: 3, scares: [{}, {}])", one("horn", 5.0), one("lamp", 5.5));
    s.data.insert(attack_scares::KEY, Scares::from_ron(all.as_bytes()).expect("the test's scares read"));
    let mut jobs = jobs();
    for id in ["horn", "lamp"] {
        let job = format!(r#"(id: "scare_{id}", does: Scare("{id}"), work_s: 1.0, what: "w", why: "w", did: "attack.job.gun_on_did", practice: "door_work.scare", sound: none)"#);
        jobs.jobs.push(ron::from_str(&job).expect("the test's job reads"));
    }
    s.data.insert(attack_jobs::KEY, jobs);
    let kind = Sheet { dreads: dreads.map(String::from), ..one_that(&made(), |k| k.part("skin") == Some("bare") && k.part("mind") == Some("keen")) };
    s.start();
    s.now(|a| {
        let now = a.now.as_mut().unwrap();
        (now.kind, now.count) = (Some(kind), 2);
    });
    // Until it is known whether there is power.
    run(&mut s, 0.5);
    s
}

fn at(id: &str) -> Target {
    Target::Scare(id.into())
}

/// Step for `seconds`, with the ship's electricity running.
fn run(s: &mut Scene, seconds: f32) {
    let mut electricity = crate::electrical::ElectricalSystem::new(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
    for _ in 0..(seconds / DT) as usize {
        electricity.tick(&mut s.world, DT, &s.data);
        s.tick();
    }
}

/// How far the nearest of them is from the door, and how much the door still stands.
fn door(s: &Scene) -> (f32, f32) {
    s.now(|a| {
        let now = a.now.as_ref().unwrap();
        let far = |b: &Body| Vec2::new(b.at[0] - 7.5, b.at[2] - WALL_Z).length();
        (now.bodies.iter().filter(|b| b.is == BodyIs::Here).map(far).fold(f32::MAX, f32::min), now.door)
    })
}

fn scares(s: &Scene) -> ScaresNow {
    s.now(|a| a.now.as_ref().unwrap().scares.clone())
}

/// IT KEEPS OFF ONE THAT DREADS IT, AND NO OTHER. The same yard, the same two at the door: while the horn sounds, those
/// that dread it go back to where they came from and the door is let be, and they come again when it stops. A kind that
/// dreads something else goes on as if nothing were heard.
///
/// RED 2026-12-23 with whatever dreads anything dreading all of it: one that dreads the lamp was driven off by the horn.
#[test]
fn it_keeps_off_a_kind_that_dreads_it_and_no_other() {
    for (dreads, goes) in [(Some("horn"), true), (Some("lamp"), false), (None, false)] {
        let mut s = yard(dreads, 5000.0, true);
        s.until(Some(Stage::Breach), 60.0);
        assert!(s.press_at(at("horn")));
        s.work_done();
        run(&mut s, 6.0);
        let (far, stood) = door(&s);
        run(&mut s, 2.0);
        let (still, stands) = door(&s);
        assert_eq!((far > 4.0 && still > 4.0, stands == stood, scares(&s).driven), (goes, goes, goes as u32), "{dreads:?}: {far} m off, {stood} to {stands}");
        run(&mut s, RUNS_S);
        let (back, after) = door(&s);
        assert!(back < 1.5 && after < stands, "{dreads:?}: it has stopped, and they are {back} m off");
    }
}

/// AFTER THE THIRD TIME THEY HAVE HAD ENOUGH AND LEAVE, nobody hurt and the door still standing; whoever pressed the switch
/// is thanked and paid as for any other help. In a drill whoever plays them goes too.
///
/// RED 2026-12-23 with the times not counted: still there after four.
#[test]
fn driven_off_three_times_they_leave() {
    for drill in [false, true] {
        let mut s = yard(Some("horn"), 5000.0, true);
        s.now(|a| a.now.as_mut().unwrap().drill = drill);
        s.until(Some(Stage::Breach), 60.0);
        let mut pressed = 0;
        while s.stage() == Some(Stage::Breach) {
            pressed += s.press_at(at("horn")) as u32;
            run(&mut s, 2.0);
            assert!(pressed <= 3, "drill {drill}: still there after {pressed} times: {:?}", scares(&s));
        }
        assert_eq!((pressed, s.stage(), scares(&s).driven), (3, Some(Stage::Retreat), 3), "drill {drill}");
        assert!(s.now(|a| a.now.as_ref().unwrap().bodies.iter().all(|b| b.is == BodyIs::Here)));
        s.until(None, 60.0);
        assert_eq!(s.credits(), if drill { 100 } else { 125 });
        assert!(drill || s.now(|a| a.last) == Some(Outcome::Held));
        run(&mut s, 0.1);
        assert_eq!(draws(&s), 2.0, "off again");
    }
}

/// ONE RUNS AT A TIME, AND THEN IT RESTS. While the horn sounds the lamp cannot be switched on; when it stops the lamp can at
/// once, and the horn only after its rest. Without power its time stands still and it drives off nobody.
///
/// RED 2026-12-23 with no rest after a run: the horn could be switched on again at once.
#[test]
fn one_runs_at_a_time_and_needs_power() {
    let mut s = yard(Some("horn"), 5000.0, true);
    assert!(s.press_at(at("horn")), "in the warning already");
    s.work_done();
    run(&mut s, 1.0);
    assert_eq!((scares(&s).runs(), draws(&s)), (Some("horn"), 120.0));
    assert!(!s.press_at(at("lamp")) && !s.press_at(at("horn")));
    run(&mut s, RUNS_S - 0.5);
    assert_eq!((scares(&s).on, draws(&s)), (None, 2.0));
    assert!(!s.press_at(at("horn")), "it rests");
    run(&mut s, RESTS_S);
    assert!(s.press_at(at("horn")), "it has rested");
    s.now(|a| attack_jobs::stop(a, ME));
    assert!(s.press_at(at("lamp")));

    let mut s = yard(Some("horn"), 5000.0, false);
    s.until(Some(Stage::Breach), 60.0);
    assert!(s.press_at(at("horn")));
    s.work_done();
    run(&mut s, RUNS_S + 2.0);
    let now = scares(&s);
    assert!(now.on.as_ref().is_some_and(|(_, left_s)| *left_s > RUNS_S - 0.5) && now.runs().is_none(), "{now:?}");
    assert!(now.driven == 0 && door(&s).0 < 1.5, "{now:?}, {} m from the door", door(&s).0);
}

/// WHO HAS READ THE NOTES KEEPS MORE OF THE DOOR. Two people do the same thing: they press what is known to drive this kind off, and
/// where nothing is known of that, the horn first and then the lamp. This kind dreads the lamp, and one of the two knows it.
///
/// RED 2026-12-23 with the same: less of the door was left with the notes read than without.
#[test]
fn whoever_read_the_notes_keeps_more_of_the_door() {
    let play = |known: bool| {
        let mut s = yard(Some("lamp"), 5000.0, true);
        if known {
            s.now(|a| a.now.as_mut().unwrap().known.insert("dreads".into()));
        }
        // The kinds of the test's own files have no such list: this one learns it as the shipped ones do.
        s.now(|a| a.now.as_mut().unwrap().kind.as_mut().unwrap().parts.push(species::Had { slot: "dreads".into(), id: "lamp".into(), name: "n".into(), says: String::new(), answers: Vec::new() }));
        s.until(Some(Stage::Breach), 60.0);
        let mut first = true;
        while s.stage() == Some(Stage::Breach) {
            let knows = s.now(|a| crate::attack_notes::shown(a.now.as_ref().unwrap(), "dreads", Fighting::Realistic));
            let pick = if knows || !first { "lamp" } else { "horn" };
            first &= !s.press_at(at(pick));
            run(&mut s, 1.0);
        }
        s.now(|a| a.now.as_ref().map(|n| (n.stage, n.door))).unwrap()
    };
    let ((with, left_with), (without, left_without)) = (play(true), play(false));
    assert_eq!((with, without), (Stage::Retreat, Stage::Retreat), "both have driven them off in the end");
    assert!(left_with > left_without + 50.0, "{left_with} with the notes, {left_without} without");
}

/// A WALL BETWEEN AND IT IS NOT MINDED: those who are in the shop already go on with what they came for, however loud it is
/// in the yard.
///
/// RED 2026-12-23 with the wall between them not looked for: driven off through it.
#[test]
fn behind_a_wall_it_is_not_minded() {
    let mut s = yard(Some("horn"), 1.0, true);
    s.until(Some(Stage::Inside), 90.0);
    run(&mut s, 5.0);
    let inside = |s: &Scene| s.now(|a| a.now.as_ref().unwrap().bodies.iter().map(|b| b.at[2]).fold(f32::MAX, f32::min));
    assert!(inside(&s) > WALL_Z + 1.0, "they are in: {}", inside(&s));
    s.now(|a| {
        let now = a.now.as_mut().unwrap();
        now.scares.on = Some(("horn".into(), RUNS_S));
        now.left_s = 60.0;
    });
    run(&mut s, 2.0);
    assert_eq!((scares(&s).runs(), scares(&s).driven), (Some("horn"), 0));
    assert!(inside(&s) > WALL_Z + 1.0, "none of them has gone: {}", inside(&s));
}

/// A SERVER SENDS A WORD WHEN ONE STARTS AND WHEN IT STOPS, and none for the seconds between.
#[test]
fn a_server_tells_when_it_starts_and_stops() {
    let mut s = yard(Some("horn"), 5000.0, true);
    s.now(|a| a.now.as_mut().unwrap().left_s = 100.0);
    run(&mut s, 1.0);
    let told = |s: &Scene| s.now(|a| Told::of(a));
    let before = told(&s);
    s.now(|a| a.now.as_mut().unwrap().scares.on = Some(("horn".into(), RUNS_S)));
    run(&mut s, 0.5);
    let on = told(&s);
    assert_eq!(on.worth(&before), Worth::Now);
    run(&mut s, 3.0);
    assert_eq!(told(&s).worth(&on), Worth::Nothing);
    run(&mut s, RUNS_S);
    assert_eq!(told(&s).worth(&on), Worth::Now);
}

/// A FILE WITH A NUMBER NONE COULD RUN WITH IS REFUSED, and says which.
#[test]
fn a_wrong_file_is_refused() {
    let shipped = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(attack_scares::FILE)).unwrap();
    let all = Scares::from_ron(shipped.as_bytes()).expect("the shipped file reads");
    let same = |a: &attack_scares::Scare, b: &attack_scares::Scare| (&a.id, &a.way, a.inside) == (&b.id, &b.way, b.inside);
    assert!(!all.scares.is_empty() && all.scares.iter().all(|s| all.scares.iter().filter(|t| same(s, t)).count() == 1), "two of one kind in one place");
    for (was, wrong, says) in [("reach_m: 12.0", "reach_m: 0.0", "water"), ("enough: 3", "enough: 0", "enough"), ("every_s: 60.0", "every_s: -1.0", "floodlight")] {
        let e = Scares::from_ron(shipped.replacen(was, wrong, 1).as_bytes()).expect_err(wrong);
        assert!(shipped.contains(was) && e.contains(says), "{wrong}: {e}");
    }
}
