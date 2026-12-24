//! The drills by their clock, and the fire drill (drills rung D1, docs/design/drills.md), in the attacks' own test yard: the fire is pretended
//! in the shop. The yard's door is where the smoke is, and the walk behind the shop has the meeting place.

use super::*;
use crate::attack_told::{self, Told, Worth, Yours};
use crate::drill_fire::{By, Fire, Leaving};

const SMALL_S: f32 = 30.0;
const CREW_S: f32 = 40.0;
const INSIDE_S: f32 = 80.0;
const WARNING_S: f32 = 10.0;
/// In the shop, in the yard past the smoke, in the walk, and at the meeting place there.
const SHOP: Vec3 = Vec3::new(5.0, 0.0, 8.0);
const YARD: Vec3 = Vec3::new(7.5, 0.0, 4.0);
const WALK: Vec3 = Vec3::new(3.0, 0.0, 10.6);
const MEET: Vec3 = Vec3::new(8.0, 0.0, 13.0);

fn fires(more: &str) -> Result<Fires, String> {
    let one = |id: &str, more: &str| format!(
        r#"(id: "{id}", way: "shop", place: "attack.place.provisions_market", from: (0.0, 5.0), to: (10.0, 10.0), burns: (2.0, 7.0), stand: (4.0, 7.0), smoke: [(7.5, 5.0)],
        smoke_says: "drill.place.door_by_the_tills", outs: [(3.0, 10.0)], bottle: (6.0, 9.0), meet: (8.0, 13.0), meet_says: "drill.place.food_hall_meeting", {more})"#
    );
    let more = if more.is_empty() { format!("small_s: {SMALL_S:.1}, crew_s: {CREW_S:.1}") } else { more.to_string() };
    Fires::from_ron(format!("(fires: [{}])", one("shop_fire", &more)).as_bytes())
}

/// The yard with the drills on, where a fire can be pretended in the shop, and `ME` in it.
fn yard(level: Level) -> Scene {
    let mut s = Scene::new(200.0, level);
    s.data.insert(drill_fire::KEY, fires("").expect("the test's fire reads"));
    let mut all = schedule();
    all.attacks.push(Row { id: "fire".into(), comes: Comes::Fire("shop_fire".into()), most: 0, warning_s: 60.0, inside_s: INSIDE_S, approach_s: 0.0, breach_s: 0.0, take_s: 0.0, retreat_s: 0.0, notice_m: 0.0, sign: String::new(), wants: String::new(), ..all.attacks[0].clone() });
    s.data.insert(SCHEDULE_KEY, all);
    s.ground(|g| (g.drills, g.people) = (Drills::NowAndThen, vec![(ME, SHOP)]));
    s
}

fn stand(s: &mut Scene, at: Vec3) {
    s.ground(|g| g.people = vec![(ME, at)]);
}

/// The yard with a fire drill under way, which somebody asked for.
fn called(mode: Fighting) -> Scene {
    let mut s = yard(Level::Few);
    s.ground(|g| g.fighting = mode);
    s.now(|a| a.ask = Some(Ask::Drill(Some(Practice::Fire))));
    s.tick();
    s.tick();
    assert_eq!(s.stage(), Some(Stage::Inside), "somebody is there, so it begins at once");
    s
}

fn run(s: &mut Scene, seconds: f32) {
    (0..(seconds / DT) as usize).for_each(|_| s.tick());
}

fn it(s: &Scene) -> Fire {
    s.now(|a| a.now.as_ref().and_then(|n| n.fire.clone())).expect("a fire is pretended")
}

fn mine(s: &Scene) -> Leaving {
    s.now(|a| a.part(ME).fire.leaving)
}

fn has_said(s: &Scene, words: &str) -> bool {
    notices::said(&s.data).iter().any(|n| n.contains(words))
}

fn bottle() -> Target {
    Target::Bottle("shop_fire".into())
}

fn flames() -> Target {
    Target::Flames("shop_fire".into())
}

/// What there is now: None, a real one, or which drill.
fn what(s: &Scene) -> Option<Option<Practice>> {
    s.now(|a| a.now.as_ref().map(|n| n.practice()))
}

/// Play on until something comes, for `most_h` at the most: how long that took, hours, and what it was. It is ended at once.
fn next(s: &mut Scene, most_h: f64) -> Option<(f64, Option<Practice>)> {
    let mut h = 0.0;
    while h < most_h {
        s.play_h(0.05);
        h += 0.05;
        if let Some(it) = what(s) {
            s.now(|a| a.ask = Some(Ask::Stop));
            s.tick();
            assert_eq!(what(s), None);
            return Some((h, it));
        }
    }
    None
}

/// THE DRILLS TAKE TURNS, the fire drill first: the first after so many hours, and then one every so many. With Drills off there is none,
/// with Attacks off only the fire drill, and for somebody who is dead or badly hurt there is none until they are well.
#[test]
fn the_drills_take_turns_by_a_clock_of_their_own() {
    use Practice::{Attack, Fire};
    // Off, with only drills of attacks chosen: nothing real can come between.
    let mut s = yard(Level::Drills);
    let (first, it) = next(&mut s, 20.0).expect("the first one");
    assert!((4.9..5.2).contains(&first) && it == Some(Fire), "{it:?} after {first} h");
    let mut seen = Vec::new();
    for _ in 0..4 {
        let (h, it) = next(&mut s, 20.0).expect("another one");
        assert!((7.9..14.2).contains(&h), "after {h} h");
        seen.push(it);
    }
    assert_eq!(seen, [Some(Attack), Some(Fire), Some(Attack), Some(Fire)]);

    let mut s = yard(Level::Off);
    let only: Vec<_> = (0..3).map(|_| next(&mut s, 20.0).expect("one of a fire").1).collect();
    assert_eq!(only, [Some(Fire); 3], "with Attacks off");
    for level in [Level::Off, Level::Drills] {
        let mut s = yard(level);
        s.ground(|g| g.drills = Drills::Off);
        assert_eq!(next(&mut s, 60.0), None, "with Drills off");
    }

    // Turned up to Often it is felt at once, however long the next one still had.
    let mut s = yard(Level::Off);
    next(&mut s, 20.0).expect("the first one");
    s.ground(|g| g.drills = Drills::Often);
    for _ in 0..4 {
        let (h, it) = next(&mut s, 20.0).expect("another one");
        assert!((1.9..3.2).contains(&h) && it == Some(Fire), "{it:?} after {h} h, on Often");
    }

    let mut s = yard(Level::Off);
    s.ground(|g| g.unwell = true);
    assert_eq!(next(&mut s, 30.0), None, "nobody drills the hurt");
    s.ground(|g| g.unwell = false);
    assert!(next(&mut s, 0.2).is_some(), "it has waited for them");
}

/// NOBODY MEETS A REAL ATTACK BEFORE THE DRILL OF ONE, while the drills are on: the first is held as a drill when none has been, and the next
/// one is real. With the drills off it is real at once.
#[test]
fn the_first_real_attack_waits_for_the_drill_of_one() {
    let mut s = yard(Level::Few);
    // Nobody ever comes to where the fire drill is held, and the clock of the drills is far off.
    stand(&mut s, FAR);
    let mut late = s.data.get::<Schedule>(SCHEDULE_KEY).unwrap().clone();
    (late.drill.first_after_h, late.drill.every_h) = (500.0, (500.0, 600.0));
    s.data.insert(SCHEDULE_KEY, late.clone());
    let (h, it) = next(&mut s, 40.0).expect("the first");
    assert!((9.9..10.2).contains(&h) && it == Some(Practice::Attack), "{it:?} after {h} h");
    assert_eq!(next(&mut s, 40.0).expect("the second").1, None, "and that one is real");

    let mut s = yard(Level::Few);
    s.data.insert(SCHEDULE_KEY, late);
    s.ground(|g| g.drills = Drills::Off);
    assert_eq!(next(&mut s, 40.0).expect("the first").1, None, "with Drills off");
}

/// A FIRE DRILL WAITS UNTIL SOMEBODY IS THERE, and then begins with its alarm; when nobody has come for an hour, the other drill has its turn.
#[test]
fn a_fire_drill_waits_until_somebody_is_there() {
    let mut s = yard(Level::Off);
    stand(&mut s, FAR);
    assert_eq!(next(&mut s, 30.0), None, "nobody is there to have it with");
    stand(&mut s, SHOP);
    s.tick();
    s.tick();
    assert_eq!((what(&s), s.stage(), mine(&s)), (Some(Some(Practice::Fire)), Some(Stage::Inside), Leaving::Inside));
    assert!(has_said(&s, "Pretend there is a fire in the provisions market") && !has_said(&s, "seconds there is a fire drill"), "{:?}", notices::said(&s.data));

    let mut s = yard(Level::Drills);
    stand(&mut s, FAR);
    let (h, it) = next(&mut s, 20.0).expect("the other one");
    assert!((5.9..6.3).contains(&h) && it == Some(Practice::Attack), "{it:?} after {h} h");
}

/// ASKED FOR FROM SOMEWHERE ELSE it says where, and leaves time to go there. Whoever is not there when the alarm goes has nothing to do,
/// and it is over when the crew have put it out.
#[test]
fn asked_for_from_afar_it_leaves_time_to_go_there() {
    let mut s = yard(Level::Few);
    stand(&mut s, FAR);
    s.now(|a| a.ask = Some(Ask::Drill(Some(Practice::Fire))));
    s.tick();
    assert!(s.stage() == Some(Stage::Warning) && has_said(&s, "In 10 seconds there is a fire drill in the provisions market"), "{:?}", notices::said(&s.data));
    assert!(!s.press_at(bottle()), "nothing is pretended yet");
    let warned = s.until(Some(Stage::Inside), WARNING_S + 1.0);
    assert!(warned > WARNING_S - 0.5, "{warned} s");
    let t = s.until(None, INSIDE_S);
    assert!((CREW_S - 1.0..CREW_S + 1.0).contains(&t), "{t} s");
    assert!(has_said(&s, "the crew put the pretended fire out") && has_said(&s, "Nobody was in there"), "{:?}", notices::said(&s.data));
}

/// OUT BY A WAY THAT IS NO SMOKE, AND COUNTED at the meeting place, not before; it is over once the crew have put the fire out, and then
/// everything is as it was: health, pay, the door and the clock to the next real attack.
#[test]
fn whoever_gets_out_is_counted_at_the_meeting_place() {
    let mut s = called(Fighting::Forgiving);
    let before = s.now(|a| (a.next_in_s.map(|n| n.round()), a.broken.clone(), a.fought, a.last));
    let whole = s.world.query::<&Health>().iter().map(|h| h.current).sum::<f32>();
    let w = s.data.get::<Ways>(WAYS_KEY).unwrap().clone();
    assert_eq!((it(&s).inside, it(&s).counted, mine(&s)), (1, 0, Leaving::Inside));
    assert!(s.now(|a| a.doors(&w).is_empty()), "no door is held: the smoke is only pretended");
    run(&mut s, 5.0);
    stand(&mut s, WALK);
    run(&mut s, 1.0);
    assert_eq!((mine(&s), has_said(&s, "You are counted")), (Leaving::Out, false), "out, and nobody has counted them");
    stand(&mut s, MEET + Vec3::Y * 4.0);
    run(&mut s, 1.0);
    assert_eq!(mine(&s), Leaving::Out, "that is another floor");
    stand(&mut s, MEET);
    s.tick();
    s.tick();
    assert!(mine(&s) == Leaving::Counted && has_said(&s, "You are counted, 7 seconds after the alarm"), "{:?}", notices::said(&s.data));
    assert!(!has_said(&s, "where the smoke is"), "that was another way");
    assert_eq!(s.practised(), ["firefighting"]);
    // Whoever goes back in stays counted.
    stand(&mut s, SHOP);
    run(&mut s, 1.0);
    assert_eq!((mine(&s), it(&s).counted), (Leaving::Counted, 1));
    let t = s.until(None, INSIDE_S);
    assert!(t < CREW_S, "once the crew have put it out: {t} s more");
    assert!(has_said(&s, "Everybody who was in there was counted: 1.") && has_said(&s, "Try it at home"), "{:?}", notices::said(&s.data));
    assert_eq!(s.now(|a| (a.next_in_s.map(|n| n.round()), a.broken.clone(), a.fought, a.last)), before);
    assert_eq!((s.credits(), s.creatures(), s.world.query::<&Health>().iter().map(|h| h.current).sum::<f32>()), (100, 0, whole));
    assert!(s.now(|a| a.part(ME).fire.is_none()), "and nothing of it is left");
}

/// WHOEVER GOES OUT WHERE THE SMOKE IS IS TOLD, once, and can be counted all the same. Whoever stays in is waited for until its time is up.
#[test]
fn out_through_the_smoke_is_told() {
    let mut s = called(Fighting::Forgiving);
    stand(&mut s, YARD);
    run(&mut s, 3.0);
    let told = |s: &Scene| notices::said(&s.data).iter().filter(|n| n.starts_with("You went out where the smoke is")).count();
    assert_eq!((told(&s), mine(&s)), (1, Leaving::Out));
    stand(&mut s, MEET);
    run(&mut s, 1.0);
    assert_eq!((told(&s), mine(&s)), (1, Leaving::Counted));

    let mut s = called(Fighting::Forgiving);
    let t = s.until(None, INSIDE_S + 1.0);
    assert!(t > INSIDE_S - 1.0, "{t} s");
    assert!(has_said(&s, "Counted: 0 of the 1 who were in there."), "{:?}", notices::said(&s.data));
}

/// THE FIRE IS PUT OUT WITH THE EXTINGUISHER, by whoever has it in their hands: in one go on Forgiving, and step by step on Realistic. They are
/// thanked, and taught, and paid nothing: it is practice.
#[test]
fn it_is_put_out_with_the_extinguisher() {
    for (mode, steps) in [(Fighting::Forgiving, 1), (Fighting::Realistic, 2)] {
        let mut s = called(mode);
        assert!(!s.press_at(flames()), "with nothing in their hands");
        assert!(s.press_at(bottle()));
        s.work_done();
        assert!(!s.press_at(bottle()), "they have it");
        assert!(s.press_at(flames()));
        s.work_done();
        assert_eq!((it(&s).out, it(&s).steps), (Some(By::Somebody), steps - 1), "{mode:?}");
        assert!(has_said(&s, "the pretended fire is out") && !s.press_at(flames()), "{mode:?}");
        stand(&mut s, WALK);
        s.tick();
        stand(&mut s, MEET);
        let t = s.until(None, 2.0);
        assert!(t < 1.0, "it is out and everybody is counted, so it is over: {t} s");
        let said = notices::said(&s.data);
        assert!(said.iter().any(|n| n.contains("put out while it was small")) && said.iter().any(|n| n.starts_with("Well practised: pretended fires put out: 1")), "{said:?}");
        assert_eq!((s.credits(), s.practised().len()), (100, steps as usize + 2), "{mode:?}: {:?}", s.practised());
    }
}

/// IT GROWS: after a while it is too big for an extinguisher, and the crew's. Whoever has begun by then goes on, and the crew let them.
#[test]
fn after_a_while_it_is_too_big() {
    let mut s = called(Fighting::Forgiving);
    s.press_at(bottle());
    s.work_done();
    run(&mut s, SMALL_S);
    assert!(!s.press_at(flames()) && !it(&s).small(), "{:?}", it(&s));
    s.until(None, INSIDE_S);
    assert!(has_said(&s, "the crew put the pretended fire out") && !has_said(&s, "put out while it was small"), "{:?}", notices::said(&s.data));

    let mut s = called(Fighting::Realistic);
    s.press_at(bottle());
    s.work_done();
    run(&mut s, SMALL_S - 2.5);
    assert!(s.press_at(flames()));
    s.work_done();
    assert_eq!(it(&s).out, Some(By::Somebody), "begun while it was small: {:?}", it(&s));

    let mut s = called(Fighting::Forgiving);
    s.press_at(bottle());
    s.work_done();
    run(&mut s, SMALL_S - 2.0);
    assert!(s.press_at(flames()));
    s.now(|a| a.now.as_mut().unwrap().out_s = CREW_S);
    s.work_done();
    assert_eq!(it(&s).out, Some(By::Somebody), "the crew do not take it from their hands");
}

/// NO REAL ATTACK, AND NONE OF ITS CLOCKS: with Attacks turned off it goes on, and none is held where a door is really broken. It can be ended at once.
#[test]
fn it_has_nothing_to_do_with_attacks() {
    let mut s = called(Fighting::Forgiving);
    s.ground(|g| g.level = Level::Off);
    run(&mut s, 2.0);
    assert_eq!(what(&s), Some(Some(Practice::Fire)));
    s.now(|a| a.ask = Some(Ask::Stop));
    s.tick();
    assert!(what(&s).is_none() && s.now(|a| a.part(ME).fire.is_none()));
    assert_eq!(drills_that_can(&s.data), [Practice::Fire], "Attacks are off");
    s.now(|a| a.ask = Some(Ask::Drill(Some(Practice::Attack))));
    s.tick();
    assert_eq!(what(&s), None);

    s.ground(|g| g.level = Level::Few);
    assert_eq!(drills_that_can(&s.data), Practice::ALL);
    let held = s.now(|a| a.drills.clone());
    s.now(|a| a.broken.push(Broken { way: "shop".into(), mended_in_s: 1800.0, steps: 0 }));
    assert_eq!(drills_that_can(&s.data), []);
    for kind in Practice::ALL {
        s.now(|a| a.ask = Some(Ask::Drill(Some(kind))));
        s.tick();
        assert_eq!((what(&s), s.now(|a| a.drills.clone())), (None, held.clone()), "{kind:?}, where the door is broken");
    }
}

/// ON A SERVER everybody is told the same, and each of their own part: a game that is told how it stands shows the same fire and the same person,
/// its clock runs on between two words, and nothing is sent for a clock alone.
#[test]
fn a_server_tells_how_it_stands() {
    let mut s = called(Fighting::Realistic);
    s.press_at(bottle());
    s.work_done();
    let (told, yours) = s.now(|a| (Told::of(a), Yours::of(a, ME)));
    let sent: Told = serde_json::from_str(&serde_json::to_string(&told).unwrap()).unwrap();
    let mine: Yours = serde_json::from_str(&serde_json::to_string(&yours).unwrap()).unwrap();
    assert_eq!((&sent, &mine), (&told, &yours));
    assert!(mine.fire.bottle && mine.fire.leaving == Leaving::Inside);
    run(&mut s, 1.0);
    let (later, still) = s.now(|a| (Told::of(a), Yours::of(a, ME)));
    assert!(matches!(later.worth(&told), Worth::Nothing) && !still.is_new(&yours), "only its clocks have run");
    s.press_at(flames());
    s.work_done();
    stand(&mut s, WALK);
    s.tick();
    let (later, now) = s.now(|a| (Told::of(a), Yours::of(a, ME)));
    assert!(!matches!(later.worth(&told), Worth::Nothing) && now.is_new(&yours), "it is out, and they are too");
    let _ = attack_told::take_yours;
}

/// BETWEEN TWO WORDS a game that is told runs the same clock on, and it stands still there too while somebody is putting the fire out.
#[test]
fn a_game_that_is_told_runs_the_same_clock() {
    let mut s = called(Fighting::Forgiving);
    let mut game = yard(Level::Few);
    game.ground(|g| g.runs = Runs::Told);
    let hears = |s: &Scene, game: &Scene| {
        let told = s.now(|a| Told::of(a));
        game.now(|a| attack_told::take(a, told, &game.data));
    };
    let both = |s: &mut Scene, game: &mut Scene| {
        run(s, 5.0);
        run(game, 5.0);
        let (there, here) = (it(s).small_s, it(game).small_s);
        assert!((there - here).abs() < 0.2, "{there} s there and {here} s here");
        here
    };
    hears(&s, &game);
    assert!(both(&mut s, &mut game) < SMALL_S - 4.0);
    s.press_at(bottle());
    s.work_done();
    assert!(s.press_at(flames()));
    hears(&s, &game);
    let had = it(&game).small_s;
    assert_eq!(both(&mut s, &mut game), had);
}

/// A SAVE KEEPS IT, and which drills there have been.
#[test]
fn a_save_keeps_the_drill() {
    let mut s = called(Fighting::Realistic);
    s.press_at(bottle());
    s.work_done();
    let was = s.now(|a| a.clone());
    let is: Attacks = serde_json::from_str(&serde_json::to_string(&was).unwrap()).unwrap();
    assert_eq!((&is.now, &is.drills, is.next_drill_in_s, is.people[&ME].fire), (&was.now, &was.drills, was.next_drill_in_s, was.people[&ME].fire));
    assert!(is.held(Practice::Fire) == 1 && is.people[&ME].fire.bottle);
}

/// A FILE THAT MAKES NO SENSE is refused: a fire outside its own floor, a meeting place inside it, no way out, and times that cannot be.
#[test]
fn a_fire_that_makes_no_sense_is_refused() {
    let ok = "small_s: 30.0, crew_s: 40.0";
    assert!(fires(ok).is_ok());
    let text = |from: &str, to: &str| {
        let all = r#"(fires: [(id: "a", way: "shop", place: "p", from: (0.0, 5.0), to: (10.0, 10.0), burns: (2.0, 7.0), stand: (4.0, 7.0), smoke: [(7.5, 5.0)], smoke_says: "s", outs: [(3.0, 10.0)], bottle: (6.0, 9.0), meet: (8.0, 13.0), meet_says: "m", small_s: 30.0, crew_s: 40.0)])"#;
        assert!(all.contains(from), "{from}");
        Fires::from_ron(all.replace(from, to).as_bytes())
    };
    assert!(text("small_s: 30.0", "small_s: 30.0").is_ok());
    for (from, to) in [("burns: (2.0, 7.0)", "burns: (2.0, 4.0)"), ("stand: (4.0, 7.0)", "stand: (14.0, 7.0)"), ("bottle: (6.0, 9.0)", "bottle: (6.0, 12.0)"), ("meet: (8.0, 13.0)", "meet: (8.0, 9.0)"), ("outs: [(3.0, 10.0)]", "outs: []"), ("smoke: [(7.5, 5.0)]", "smoke: []"), ("small_s: 30.0", "small_s: 0.0"), ("crew_s: 40.0", "crew_s: 20.0")] {
        assert!(text(from, to).is_err(), "{to} is taken");
    }
}
