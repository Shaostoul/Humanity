//! Something in the controls of a part of the ship (`attack_controls`), in the attacks' own test yard: the shop's two doors and its
//! lamps hang on a cabinet that stands on the walk behind it.

use super::*;
use crate::attack_controls::{self, Cabinet, Cabinets, Controls};
use crate::attack_scares::{self, Scares};
use crate::attack_told::{self, Told, Worth};

#[path = "attack_opened_tests.rs"]
mod opened;

/// The shop's back door, and where a person stands at the cabinet, on the walk behind that.
const BACK: (f32, f32) = (3.0, 10.0);
const STAND: Vec3 = Vec3::new(6.0, 0.0, 11.0);
/// Seconds it takes to start again, that a shut door holds, and that a lamp takes to change.
const START_S: f32 = 6.0;
const GIVES_S: f32 = 1.5;
const FADE_S: f32 = 1.0;
const LOW: f32 = 0.3;
/// How long the attack is only one door, and how long before the crew pull the cable.
const WARNING_S: f32 = 20.0;
const INSIDE_S: f32 = 90.0;

fn cabinets() -> Cabinets {
    let all = format!(
        r#"(cabinets: [(id: "cab", place: "attack.place.market_cabinet", way: "shop", cable: (6.0, 0.7, 10.2), copy: (6.3, 1.4, 10.2), stand: (6.0, 11.0),
        start_s: {START_S:.1}, crew_h: 0.02, gives_s: {GIVES_S:.1}, low: {LOW:.1}, fade_s: {FADE_S:.1}, tricks: [
            (id: "opens", does: Opens, every_s: (3.0, 6.0), lasts_s: (1.0, 3.0), early: true),
            (id: "shuts", does: Shuts, every_s: (2.0, 5.0), lasts_s: (20.0, 40.0)),
            (id: "dims", does: Dims, every_s: (3.0, 6.0), lasts_s: (2.0, 5.0)),
            (id: "horn", does: Runs("horn"), every_s: (6.0, 9.0), lasts_s: (2.0, 3.0)),
        ])])"#
    );
    Cabinets::from_ron(all.as_bytes()).expect("the test's cabinet reads")
}

fn cabinet() -> Cabinet {
    cabinets().cabinets.remove(0)
}

/// The yard where only this can come, with the person at `STAND`.
fn yard() -> Scene {
    let mut s = made();
    let mut w = ways(60.0);
    w.ways[0].section = Some(held::section());
    s.data.insert(WAYS_KEY, w);
    s.data.insert(attack_controls::KEY, cabinets());
    let horn = r#"(runs_s: 10.0, rests_s: 5.0, enough: 3, scares: [(id: "horn", name: "n", machine: "test_gun", way: "shop", at: (5.0, 2.6, 4.7), switch: (5.0, 5.1), stand: (5.0, 5.8),
        reach_m: 24.0, toward: (5.0, 0.0, 0.0), sound: "s", every_s: 1.0, drowns_steps: true, rests_w: 2.0, works_w: 120.0)])"#;
    s.data.insert(attack_scares::KEY, Scares::from_ron(horn.as_bytes()).expect("the test's horn reads"));
    let mut all = schedule();
    all.attacks = vec![Row { id: "net".into(), comes: Comes::Controls("cab".into()), most: 0, warning_s: WARNING_S, inside_s: INSIDE_S, approach_s: 0.0, breach_s: 0.0, take_s: 0.0, retreat_s: 0.0, notice_m: 0.0, wants: String::new(), ..all.attacks[0].clone() }];
    s.data.insert(SCHEDULE_KEY, all);
    stand(&mut s, STAND);
    s
}

fn started() -> Scene {
    let mut s = yard();
    s.start();
    s
}

fn stand(s: &mut Scene, at: Vec3) {
    s.data.insert(PLAYER_FEET_KEY, at);
    s.ground(|g| g.people = vec![(ME, at)]);
}

fn run(s: &mut Scene, seconds: f32) {
    (0..(seconds / DT) as usize).for_each(|_| s.tick());
}

fn it(s: &Scene) -> Controls {
    s.now(|a| a.now.as_ref().and_then(|n| n.controls.clone())).expect("something is in there")
}

fn cable() -> Target {
    Target::Cable("cab".into())
}

fn copy() -> Target {
    Target::Copy("cab".into())
}

/// The doors as they are held now.
fn doors(s: &Scene) -> Vec<((f32, f32), DoorHold)> {
    let w = s.data.get::<Ways>(WAYS_KEY).unwrap();
    s.now(|a| a.doors(w).into_iter().map(|(_, d, h)| (d, h)).collect())
}

fn does(s: &mut Scene, at: Target) {
    assert!(s.press_at(at.clone()), "nothing to do at {at:?}: {:?}", it(s));
    s.work_done();
}

fn has_said(s: &Scene, words: &str) -> bool {
    notices::said(&s.data).iter().any(|n| n.contains(words))
}

/// How brightly each of a row of lamps through the shop burns.
fn lamps(s: &Scene) -> Vec<f32> {
    let c = cabinet();
    s.now(|a| (0..6).map(|i| a.now.as_ref().and_then(|n| n.controls.as_ref()).map_or(1.0, |it| it.lamp(&c, i as f32 / 5.0))).collect())
}

/// IT ENDS WITHOUT A BLOW: unplugged, started again from the clean copy step by step, and plugged in again. From the moment the cable
/// is out it can do nothing more; whoever did it is paid and has learnt something, and nobody and nothing is hurt.
///
/// RED 2026-12-23 with it goes on unplugged.
/// Red again 2026-12-23 with no wait while it starts.
#[test]
fn it_ends_without_a_blow_once_the_cabinet_is_clean() {
    for (mode, steps) in [(Fighting::Forgiving, 1), (Fighting::Realistic, 3)] {
        let mut s = started();
        s.ground(|g| g.fighting = mode);
        let whole = |s: &Scene| s.world.query::<(&Health, &Controllable)>().iter().map(|(h, _)| h.current).sum::<f32>();
        let (before, credits) = (whole(&s), s.credits());
        assert!(has_said(&s, "Something is in the controls of") && has_said(&s, "network cabinet"), "{:?}", notices::said(&s.data));
        assert!(!s.press_at(copy()), "the cable first");
        s.until(Some(Stage::Inside), WARNING_S + 1.0);
        run(&mut s, 20.0);
        does(&mut s, cable());
        assert_eq!((s.stage(), it(&s).out, it(&s).within), (Some(Stage::Retreat), true, true));
        for step in 0..steps {
            let (mut waited, starting) = (0.0, it(&s).up_s > 0.0);
            while !s.press_at(copy()) {
                s.tick();
                waited += DT;
                assert!(waited < START_S + 0.5, "{mode:?}: nothing to do after step {step}: {:?}", it(&s));
                assert!(doors(&s).is_empty() && it(&s).out, "unplugged, and yet {:?}", doors(&s));
            }
            assert!(!starting || waited > START_S - 0.5, "{mode:?}: step {step} while it was still starting, after {waited} s");
            s.work_done();
        }
        while it(&s).up_s > 0.0 {
            assert!(!s.press_at(cable()) && !s.press_at(copy()), "it is on its way up");
            s.tick();
            assert!(doors(&s).is_empty());
        }
        does(&mut s, cable());
        s.until(None, 6.0);
        assert_eq!((s.now(|a| a.last), s.creatures(), whole(&s)), (Some(Outcome::Cleared), 0, before), "{mode:?}");
        assert_eq!(s.credits(), credits + 15 + 25, "{mode:?}: for the cabinet, and for having helped");
        assert!(s.practised().iter().any(|p| p == "networking") && s.now(|a| a.broken.is_empty()) && doors(&s).is_empty());
        assert!(has_said(&s, "It is over: the controls of") && has_said(&s, "cabinets started clean: 1"), "{:?}", notices::said(&s.data));
    }
}

/// NOBODY IS EVER SHUT IN: a door that is held shut gives way to whoever stands at it, after a moment, and none is shut with somebody
/// near. Ten minutes of it, with a person who walks from door to door and stays a while at each.
///
/// RED 2026-12-23 with each of: a door that never gives; shut in their face.
#[test]
fn nobody_is_ever_shut_in() {
    let mut s = yard();
    let mut all = s.data.get::<Schedule>(SCHEDULE_KEY).unwrap().clone();
    all.attacks[0].inside_s = 600.0;
    s.data.insert(SCHEDULE_KEY, all);
    s.start();
    let at = |d: (f32, f32)| Vec3::new(d.0, 0.0, d.1);
    let (mut held_s, mut longest, mut waited, mut gave, mut horn) = (0.0_f32, 0.0_f32, 0, 0, 0);
    let mut was: Vec<(f32, f32)> = Vec::new();
    for i in 0..(600.0 / DT) as usize {
        // Four seconds here, four there, four in the middle of the room.
        let t = i as f32 * DT;
        let person = match (t / 4.0) as usize % 3 {
            0 => at(BACK) - Vec3::Z * 1.0,
            1 => at((7.5, WALL_Z)) + Vec3::Z * 1.0,
            _ => Vec3::new(5.0, 0.0, 7.7),
        };
        let arrived = i % (4.0 / DT) as usize == 0;
        stand(&mut s, person);
        s.tick();
        let shut: Vec<(f32, f32)> = doors(&s).into_iter().filter(|(_, h)| *h == DoorHold::Shut).map(|(d, _)| d).collect();
        let near = |d: &(f32, f32), m: f32| at(*d).distance(person) < m;
        assert!(shut.iter().all(|d| was.contains(d) || !near(d, 2.9)), "one shut in their face at {t:.1} s");
        let mine = shut.iter().any(|d| near(d, 1.5));
        waited += u32::from(mine && arrived);
        gave += u32::from(!mine && held_s > 0.0 && !arrived);
        held_s = if mine { held_s + DT } else { 0.0 };
        longest = longest.max(held_s);
        horn += u32::from(s.now(|a| a.now.as_ref().unwrap().scares.on.is_some()));
        was = shut;
    }
    assert!(waited >= 10 && gave >= 10, "they came to {waited} shut doors, and {gave} gave way");
    assert!(longest <= GIVES_S + 2.0 * DT, "one held them for {longest} s");
    assert!(horn as f32 * DT > 30.0, "the horn sounded for {} s", horn as f32 * DT);
}

/// PLUGGED IN TOO SOON IT IS BACK, with Fighting on Realistic, and has to be got out from the start again: nobody is paid for that. On
/// Forgiving the cable stays out until it is clean.
///
/// RED 2026-12-23 with each of: paid each time it is back; still clean when it is not; too soon on forgiving.
#[test]
fn plugged_in_too_soon_it_is_back() {
    let mut s = started();
    does(&mut s, cable());
    assert!(!s.press_at(cable()), "on Forgiving it waits");
    s.ground(|g| g.fighting = Fighting::Realistic);
    let (credits, practised) = (s.credits(), s.practised().len());
    does(&mut s, copy());
    does(&mut s, cable());
    assert_eq!((s.stage(), it(&s).within, it(&s).out, it(&s).steps), (Some(Stage::Inside), true, false, 0));
    assert!(has_said(&s, "It is back"), "{:?}", notices::said(&s.data));
    assert_eq!((s.credits(), s.practised().len()), (credits, practised + 1), "for the check of the copy, and no more");
    // With the start done and the passes not: the same.
    does(&mut s, cable());
    does(&mut s, copy());
    does(&mut s, copy());
    run(&mut s, START_S + 0.1);
    assert!(!it(&s).within);
    does(&mut s, cable());
    assert_eq!((s.stage(), it(&s).within), (Some(Stage::Inside), true));
    let mut waited = 0.0;
    while doors(&s).is_empty() {
        s.tick();
        waited += DT;
        assert!(waited < 20.0, "and it goes on as before");
    }
}

/// THE CREW END IT WHEN NOBODY DOES: when its time is up they pull the cable, and after a while they have it clean. With nobody aboard
/// they deal with it as with every attack.
///
/// RED 2026-12-23 with each of: the crew never come; the crew take the thanks; it waits for somebody.
#[test]
fn the_crew_end_it_when_nobody_does() {
    let mut s = started();
    let credits = s.credits();
    s.until(Some(Stage::Inside), WARNING_S + 1.0);
    let t = s.until(Some(Stage::Retreat), INSIDE_S + 1.0);
    assert!((t - INSIDE_S).abs() < 0.2 && it(&s).by_crew && has_said(&s, "the crew have unplugged"), "after {t} s: {:?}", notices::said(&s.data));
    let t = s.until(None, 200.0);
    assert!((t - (0.02 * 3600.0 + START_S)).abs() < 1.0, "after {t} s");
    assert_eq!((s.now(|a| a.last), s.credits()), (Some(Outcome::CrewCleared), credits));
    assert!(has_said(&s, "The crew have the controls of"), "{:?}", notices::said(&s.data));
    // Somebody comes after the crew have pulled it, and does the rest: then it was that person who ended it.
    let mut s = started();
    s.until(Some(Stage::Retreat), WARNING_S + INSIDE_S + 2.0);
    does(&mut s, copy());
    run(&mut s, START_S + 0.1);
    does(&mut s, cable());
    s.until(None, 6.0);
    assert_eq!((s.now(|a| a.last), s.credits()), (Some(Outcome::Cleared), credits + 15 + 25));
    let mut s = started();
    s.ground(|g| g.people.clear());
    s.until(None, WARNING_S + 1.0);
    assert_eq!(s.now(|a| a.last), Some(Outcome::Crew));
}

/// A DRILL IS THE SAME WORK, AND LEAVES ALL AS IT WAS: nobody is paid, no attack is counted, and when its time is up it is over.
///
/// RED 2026-12-23 with a drill leaves work.
#[test]
fn a_drill_leaves_all_as_it_was() {
    let drill = || {
        let mut s = yard();
        s.now(|a| a.ask = Some(Ask::Drill(Some(Practice::Attack))));
        s.tick();
        assert_eq!((s.stage(), s.now(|a| a.now.as_ref().unwrap().drill)), (Some(Stage::Warning), true));
        assert!(has_said(&s, "holding a drill") && !has_said(&s, "Something is in the controls"), "{:?}", notices::said(&s.data));
        s
    };
    let mut s = drill();
    let before = (s.credits(), s.now(|a| (a.fought, a.last)));
    does(&mut s, cable());
    does(&mut s, copy());
    run(&mut s, START_S + 0.1);
    does(&mut s, cable());
    s.until(None, 6.0);
    assert_eq!((s.credits(), s.now(|a| (a.fought, a.last))), before);
    assert!(has_said(&s, "The drill is over: you got it out"), "{:?}", notices::said(&s.data));
    let mut s = drill();
    s.until(Some(Stage::Inside), 11.0);
    let t = s.until(None, INSIDE_S + 10.0);
    assert!(t >= INSIDE_S - 0.2 && has_said(&s, "it was still in the controls"), "after {t} s: {:?}", notices::said(&s.data));
    assert_eq!((s.credits(), s.now(|a| (a.fought, a.last))), before);
}

/// Somebody who watches the lamps from step to step.
struct Eye {
    was: Vec<f32>,
    /// When each last turned from getting brighter to getting darker or back, and which way it goes since.
    turned: Vec<(Vec<f32>, bool)>,
    t: f32,
    lowest: f32,
}

impl Eye {
    fn new(s: &Scene) -> Eye {
        Eye { was: lamps(s), turned: vec![(Vec::new(), false); 6], t: 0.0, lowest: 1.0 }
    }

    fn step(&mut self, s: &mut Scene) {
        s.tick();
        self.t += DT;
        let now = lamps(s);
        // The steepest a smooth step is: one and a half times its mean.
        let most = 1.5 * (1.0 - LOW) * DT / FADE_S + 1e-4;
        for (i, (a, b)) in self.was.iter().zip(&now).enumerate() {
            assert!((a - b).abs() <= most, "lamp {i} went from {a} to {b} at {:.2} s: {:?}", self.t, s.now(|a| a.now.clone()));
            self.lowest = self.lowest.min(*b);
            let (turns, up) = &mut self.turned[i];
            if a != b && (b > a) != *up {
                *up = b > a;
                turns.push(self.t);
                assert!(turns.iter().rev().take_while(|t| self.t - **t < 1.0).count() <= 3, "lamp {i} flickers: {turns:?}");
            }
        }
        self.was = now;
    }

    fn run(&mut self, s: &mut Scene, seconds: f32) {
        (0..(seconds / DT) as usize).for_each(|_| self.step(s));
    }

    fn work(&mut self, s: &mut Scene, at: Target) {
        assert!(s.press_at(at.clone()), "nothing to do at {at:?}: {:?}", it(s));
        while s.now(|a| a.part(ME).work.is_some()) {
            self.step(s);
        }
    }
}

/// NO LAMP FLASHES, whatever is done and whatever it does: none changes quicker than from one end to the other in `fade_s`, and none
/// flickers. Unplugged they are all low; as it starts they come up one after another.
///
/// RED 2026-12-23 with each of: the lamps jump; the lamps jump up again; all at once; it does it all from the start.
#[test]
fn no_lamp_flashes() {
    let mut s = started();
    s.ground(|g| g.fighting = Fighting::Realistic);
    let mut eye = Eye::new(&s);
    while s.stage() == Some(Stage::Warning) {
        eye.step(&mut s);
    }
    assert_eq!(eye.lowest, 1.0, "one door is all, before the alarm's time is up");
    eye.run(&mut s, 40.0);
    assert!(eye.lowest < LOW + 0.01, "it never dimmed them: {}", eye.lowest);
    eye.work(&mut s, cable());
    eye.run(&mut s, FADE_S * 6.0);
    assert!(eye.was.iter().all(|l| (l - LOW).abs() < 1e-3), "unplugged: {:?}", eye.was);
    // Too soon, out again, started, and too soon once more.
    eye.work(&mut s, cable());
    eye.run(&mut s, 10.0);
    eye.work(&mut s, cable());
    eye.work(&mut s, copy());
    eye.work(&mut s, copy());
    eye.run(&mut s, START_S * 0.5);
    let half = eye.was.clone();
    assert!(half[0] > 0.99 && half[5] < LOW + 0.01 && half.windows(2).all(|w| w[0] >= w[1]), "one after another: {half:?}");
    eye.run(&mut s, START_S * 0.5 + 0.2);
    assert!(eye.was.iter().all(|l| *l == 1.0), "{:?}", eye.was);
    eye.work(&mut s, cable());
    eye.run(&mut s, 20.0);
    // And to its end by the crew.
    while s.stage().is_some() {
        eye.step(&mut s);
        assert!(eye.t < 600.0, "it never ends");
    }
    assert!(eye.was.iter().all(|l| *l == 1.0));
}

/// WHAT WAS SAVED GOES ON: how the cabinet stands, and what it was doing. A server that was stopped finds it dealt with.
///
/// RED 2026-12-23 with forgotten by a save.
#[test]
fn what_was_saved_goes_on() {
    let mut s = started();
    s.until(Some(Stage::Inside), WARNING_S + 1.0);
    while it(&s).tricks.len() < 2 {
        s.tick();
    }
    let again = |s: &Scene| {
        let saved = serde_json::to_string(&for_save(&s.data)).unwrap();
        let mut other = yard();
        restore(&other.data, &serde_json::from_str(&saved).unwrap());
        other.tick();
        other
    };
    let other = again(&s);
    assert_eq!((other.stage(), it(&other).within, it(&other).out), (Some(Stage::Inside), true, false));
    assert_eq!(doors(&other).len(), doors(&s).len());
    does(&mut s, cable());
    does(&mut s, copy());
    let mut other = again(&s);
    assert!(it(&other).out && !it(&other).within && it(&other).up_s > START_S - 0.3, "{:?}", it(&other));
    run(&mut other, START_S);
    does(&mut other, cable());
    other.until(None, 6.0);
    assert_eq!(other.now(|a| a.last), Some(Outcome::Cleared));
    let after = after_a_stop(s.now(|a| a.clone()), s.data.get::<Ways>(WAYS_KEY));
    assert!(after.now.is_none() && after.last == Some(Outcome::CrewCleared) && after.broken.is_empty() && after.nests.is_empty(), "{after:?}");
}

/// ON A SERVER EVERYBODY SEES THE SAME: the same doors held and the same lamps low, told at once when that changes and never for a
/// clock. What the server does not say goes on by itself.
///
/// RED 2026-12-23 with each of: a clock is news; its clocks stand still.
#[test]
fn a_game_that_is_told_shows_the_same() {
    let mut server = started();
    let mut game = yard();
    game.ground(|g| g.runs = Runs::Told);
    let told = |s: &Scene| s.now(|a| Told::of(a));
    let mut last = told(&server);
    let tell = |game: &Scene, t: &Told| {
        let t: Told = serde_json::from_str(&serde_json::to_string(t).unwrap()).unwrap();
        game.now(|a| attack_told::take(a, t, &game.data));
    };
    tell(&game, &last);
    let (mut words, mut t) = (0, 0.0);
    let mut pulled = false;
    while t < 90.0 {
        server.tick();
        game.tick();
        t += DT;
        if t > 60.0 && !pulled {
            pulled = server.press_at(cable());
        }
        let now = told(&server);
        match now.worth(&last) {
            Worth::Nothing => {}
            Worth::Soon => panic!("a number of it moved: {:?}", now.now),
            Worth::Now => {
                tell(&game, &now);
                (words, last) = (words + 1, now);
            }
        }
        let mut both = [doors(&server), doors(&game)];
        both.iter_mut().for_each(|d| d.sort_by(|(a, _), (b, _)| a.0.total_cmp(&b.0)));
        assert_eq!(both[0], both[1], "at {t:.1} s");
        let off = lamps(&server).iter().zip(lamps(&game)).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(off < 0.12, "{off} apart at {t:.1} s: {:?} and {:?}", it(&server), it(&game));
    }
    assert!(pulled && it(&game).out && (6..200).contains(&words), "{words} words in {t} s");
}

/// THE SHIPPED CABINET CAN BE REACHED, AND CAN DO NO HARM: it stands outside the room that hangs on it, a hand's reach from where a
/// person stands; what it runs is something there is, and nothing on it can fire; an attack in the schedule gets into it, and has
/// nobody in it. A file with a lamp that would flash, or with a door that never gives way, is refused.
///
/// RED 2026-12-23 with a lamp that flashes is taken.
#[test]
fn the_shipped_cabinet_can_be_reached_and_can_do_no_harm() {
    let read = |f: &str| std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(f)).unwrap();
    let text = read(attack_controls::FILE);
    let all = Cabinets::from_ron(text.as_bytes()).expect("the shipped cabinets read");
    let ways = Ways::from_ron(read(WAYS_FILE).as_bytes()).unwrap();
    let scares = Scares::from_ron(read(attack_scares::FILE).as_bytes()).unwrap();
    let schedule = Schedule::from_ron(read(SCHEDULE_FILE).as_bytes()).unwrap();
    assert!(!all.cabinets.is_empty());
    for c in &all.cabinets {
        let way = ways.get(&c.way).expect("its way in is there");
        let section = way.section.as_ref().expect("and has a part of the ship behind it");
        let stand = Vec3::new(c.stand.0, 0.0, c.stand.1);
        assert!(!section.holds(Vec3::ZERO, stand), "{}: whoever works at it stands in the room it shuts", c.id);
        for p in [c.cable, c.copy] {
            let far = Vec2::new(p.0 - stand.x, p.2 - stand.z).length();
            assert!((0.5..1.2).contains(&far) && (0.4..1.8).contains(&p.1), "{}: {p:?} is {far} m off", c.id);
        }
        assert!(attack_controls::doors(way).count() >= 2);
        for t in &c.tricks {
            if let attack_controls::Does::Runs(id) = &t.does {
                assert!(scares.scares.iter().any(|s| s.id == *id && s.way == c.way), "{}: there is no {id} at {}", c.id, c.way);
            }
        }
        assert!(c.tricks.iter().any(|t| t.early) && !c.tricks.iter().all(|t| t.early), "{}: first one thing, then all of it", c.id);
        assert!(schedule.attacks.iter().any(|r| r.comes == Comes::Controls(c.id.clone()) && r.way == c.way && r.most == 0), "nothing gets into {}", c.id);
        assert_ne!(crate::words::t_dyn(&c.place).to_string(), c.place, "words for where it stands");
    }
    for (was, wrong) in [("fade_s: 1.5", "fade_s: 0.2"), ("gives_s: 1.5", "gives_s: 0.0"), ("lasts_s: (6.0, 14.0)", "lasts_s: (1.0, 14.0)"), ("low: 0.3", "low: 1.3"), ("every_s: (12.0, 30.0)", "every_s: (12.0, 3.0)")] {
        assert!(text.contains(was) && Cabinets::from_ron(text.replacen(was, wrong, 1).as_bytes()).is_err(), "{wrong} was taken");
    }
}

/// IT CAN COME ONLY WHERE THERE IS SUCH A CABINET, and a schedule that has an attack with bodies and no time for them is refused.
///
/// RED 2026-12-23 with into a cabinet there is not.
#[test]
fn it_comes_only_where_there_is_such_a_cabinet() {
    let mut s = yard();
    s.data.insert(attack_controls::KEY, Cabinets { cabinets: Vec::new() });
    s.now(|a| a.ask = Some(Ask::Start));
    s.tick();
    assert_eq!(s.stage(), None, "there is nothing to get into");
    let text = |comes: &str| {
        format!(
            r#"(first_after_h: 10.0, enough_on: 1, drill: (first_after_h: 1.0, every_h: (8.0, 14.0), often_h: (2.0, 4.0), share: 0.5, warning_s: 10.0, out_s: 30.0), peaceful: (out_s: 10.0, forgotten_s: 90.0),
            levels: {{ few: (share: 0.5, every_h: (16.0, 28.0)), normal: (share: 0.9, every_h: (5.0, 10.0)) }},
            attacks: [(id: "a", comes: {comes}, way: "shop", weight: 1.0, sign: "attack.sign.yard_crate", warning_s: 20.0, inside_s: 60.0)])"#
        )
    };
    assert!(Schedule::from_ron(text(r#"Controls("cab")"#).as_bytes()).is_ok(), "{:?}", Schedule::from_ron(text(r#"Controls("cab")"#).as_bytes()));
    assert!(Schedule::from_ron(text(r#"Kind("hive_drone")"#).as_bytes()).is_err());
}
