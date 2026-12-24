//! Something that grows (`attack_growth`), in the attacks' own test yard: it starts by the yard's wall, in the wet of a crate, and the shop's
//! door is the only way out of there.

use super::*;
use crate::attack_growth::{self, Growth, Growths, Patch, SEEN};
use crate::attack_scares::{self, Scares};
use crate::attack_told::{self, Told, Worth};
use crate::species::Grow;

const WARNING_S: f32 = 20.0;
const INSIDE_S: f32 = 90.0;
const MOST: usize = 14;
const CREW_S: f32 = 28.0;
const FULL_S: f32 = 5.0;
const FADES_S: f32 = 10.0;

fn beds() -> Growths {
    let all = format!(
        r#"(growths: [(id: "bed", place: "attack.place.service_yard", way: "shop", family: "fungus_like", from: (0.3, 0.3), to: (9.7, 4.7), first: (5.0, 3.0),
        wet: (3.0, 0.3, 1.0), stand: (3.0, 1.6), most: {MOST}, soaked: 0.85, wet_least: 0.65, air: 0.6, dry: 0.4, settles_s: 30.0, full_s: {FULL_S:.1}, fades_s: {FADES_S:.1},
        crew_min: {:.4})])"#,
        CREW_S / 60.0
    );
    Growths::from_ron(all.as_bytes()).expect("the test's bed reads")
}

fn scares() -> Scares {
    let one = |id: &str, z: f32, more: &str| format!(r#"(id: "{id}", name: "n", machine: "test_gun", way: "shop", at: (5.0, 2.6, 4.7), switch: ({z:.1}, 5.1), stand: ({z:.1}, 5.8), reach_m: 24.0, toward: (5.0, 0.0, 0.0), sound: "s", every_s: 1.0, rests_w: 2.0, works_w: 120.0, {more})"#);
    let all = [one("drier", 3.0, "damp: -0.12, runs_s: 40.0, rests_s: 3.0"), one("water", 4.0, "damp: 0.1"), one("floodlight", 5.0, "")];
    Scares::from_ron(format!("(runs_s: 60.0, rests_s: 5.0, enough: 3, scares: [{}])", all.join(", ")).as_bytes()).expect("the test's switches read")
}

/// The yard where only this can come, with the person in the shop.
fn yard(mode: Fighting) -> Scene {
    // A switch is nothing without its machine, which has power here.
    let mut s = guarded(true);
    s.data.remove(attack_guns::KEY);
    let mut w = ways(60.0);
    w.ways[0].section = Some(held::section());
    s.data.insert(WAYS_KEY, w);
    s.data.insert(attack_growth::KEY, beds());
    s.data.insert(attack_scares::KEY, scares());
    s.data.insert(species::KEY, Parts::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the parts read"));
    let mut all = schedule();
    all.attacks = vec![Row { id: "mould".into(), comes: Comes::Growth("bed".into()), most: 0, warning_s: WARNING_S, inside_s: INSIDE_S, approach_s: 0.0, breach_s: 0.0, take_s: 0.0, retreat_s: 0.0, notice_m: 0.0, wants: String::new(), ..all.attacks[0].clone() }];
    s.data.insert(SCHEDULE_KEY, all);
    s.ground(|g| g.fighting = mode);
    s
}

/// It has started, and is of a kind that needs the air this damp, goes after the shop this often, and dreads this.
fn started(mode: Fighting, damp: f32, seeks: f32, dreads: Option<&str>) -> Scene {
    let mut s = yard(mode);
    s.start();
    is_of(&s, damp, seeks, dreads);
    s
}

fn is_of(s: &Scene, damp: f32, seeks: f32, dreads: Option<&str>) {
    s.now(|a| {
        let kind = a.now.as_mut().unwrap().kind.as_mut().expect("it is of some species");
        kind.grows = Some(Grow { every_s: 4.0, reach_m: 1.2, seeks, damp, ..kind.grows.expect("one that grows") });
        kind.dreads = dreads.map(String::from);
    });
}

fn it(s: &Scene) -> Growth {
    s.now(|a| a.now.as_ref().and_then(|n| n.growth.clone())).expect("something grows there")
}

fn run(s: &mut Scene, seconds: f32) {
    (0..(seconds / DT) as usize).for_each(|_| s.tick());
}

fn spreads(s: &mut Scene) {
    s.until(Some(Stage::Inside), WARNING_S + 1.0);
    run(s, 25.0);
    assert!(it(s).patches.len() > 3, "it does not spread: {:?}", it(s));
}

fn switch(s: &mut Scene, id: &str) {
    assert!(s.press_at(Target::Scare(id.into())), "the {id} cannot be switched on: {:?}", s.now(|a| a.now.clone()));
    s.work_done();
}

fn has_said(s: &Scene, words: &str) -> bool {
    notices::said(&s.data).iter().any(|n| n.contains(words))
}

fn whole(s: &Scene) -> f32 {
    s.world.query::<(&Health, &Controllable)>().iter().map(|(h, _)| h.current).sum()
}

fn ended(s: &Scene) -> Option<Outcome> {
    s.now(|a| a.last)
}

/// WITH THE DRIER ON ALL OF IT GOES, of every kind, however little damp that needs, and with nobody near it: no patch is wiped away, nobody is
/// hurt, nothing walks in, and whoever pressed the switch is thanked. Without the drier it is there until its time is up.
///
/// RED 2026-12-23 with each of: the drier is too weak; it never shrinks.
#[test]
fn with_the_drier_on_all_of_it_goes() {
    for damp in [0.75, 0.65, 0.55] {
        let mut s = started(Fighting::Forgiving, damp, 0.0, None);
        let (health, credits) = (whole(&s), s.credits());
        assert!(has_said(&s, "Something is growing in the mall's service yard"), "{:?}", notices::said(&s.data));
        spreads(&mut s);
        switch(&mut s, "drier");
        let t = s.until(None, 30.0);
        assert!(t > FADES_S * 0.7, "{damp}: gone after {t} s, and no patch shrinks so quickly");
        assert_eq!((ended(&s), s.creatures(), whole(&s)), (Some(Outcome::Cleared), 0, health), "{damp}");
        assert_eq!(s.credits(), credits + 25, "{damp}: for having helped");
        assert!(has_said(&s, "nothing grows in the mall's service yard any more") && has_said(&s, "times the drier ran: 1"), "{:?}", notices::said(&s.data));
    }
    let mut s = started(Fighting::Forgiving, 0.75, 0.0, None);
    spreads(&mut s);
    run(&mut s, 40.0);
    assert!(it(&s).damp >= 0.75, "the water runs, and it stays damp: {:?}", it(&s));
}

/// WIPED AWAY WHERE IT IS DAMP IT COMES BACK, and nobody is paid for it; where it is dry it is gone, and that is paid. One press goes on from
/// one patch to the next beside it.
///
/// RED 2026-12-23 with each of: it does not come back; paid for what comes back; one press, one patch.
#[test]
fn wiped_away_where_it_is_damp_it_comes_back() {
    let mut s = started(Fighting::Forgiving, 0.65, 0.0, None);
    assert!(!s.press_at(Target::Patch(1)), "a trace of it: nobody would find that");
    run(&mut s, FULL_S);
    let credits = s.credits();
    assert!(s.press_at(Target::Patch(1)));
    s.work_done();
    let g = it(&s);
    assert!(g.patches.len() == 1 && g.patches[0].size < SEEN, "it is still damp there: {g:?}");
    assert_eq!((s.credits(), s.now(|a| a.part(ME).did.len())), (credits, 0));
    s.now(|a| {
        let now = a.now.as_mut().unwrap();
        (now.stage, now.left_s) = (Stage::Inside, INSIDE_S);
        let g = now.growth.as_mut().unwrap();
        (g.wet, g.damp) = (false, 0.5);
        g.patches = [(1, 30, 30, 100, 0), (2, 40, 30, 90, 0), (3, 49, 30, 100, 0), (4, 80, 30, 100, 0)].map(Patch::from).to_vec();
    });
    assert!(s.press_at(Target::Patch(1)));
    s.work_done();
    let left: Vec<u32> = it(&s).patches.iter().map(|p| p.id).collect();
    assert_eq!(left, [4], "one after another, as far as the next one is beside the last");
    assert_eq!((s.credits(), s.now(|a| a.part(ME).did["mould_clear"])), (credits + 3, 3));
    assert!(s.practised().iter().any(|p| p == "sanitation"));
    assert!(s.press_at(Target::Patch(4)));
    s.until(None, 6.0);
    assert_eq!((ended(&s), s.credits()), (Some(Outcome::Cleared), credits + 4 + 25));
    assert!(has_said(&s, "patches wiped away: 4"), "{:?}", notices::said(&s.data));
}

/// THE WATER FIRST, with Fighting on Realistic: while it runs no drier gets the place dry enough for a kind that needs little damp. With the
/// water off it does. What is worn comes before the first patch and is put on once, and wiping is two steps. On Forgiving there is no tap.
///
/// RED 2026-12-23 with each of: the water does not matter; the tap is offered on forgiving; still dressed for the next one.
#[test]
fn the_water_has_to_be_stopped_first() {
    let mut s = started(Fighting::Realistic, 0.55, 0.0, None);
    s.until(Some(Stage::Inside), WARNING_S + 1.0);
    switch(&mut s, "drier");
    run(&mut s, 20.0);
    let g = it(&s);
    assert!((g.damp - 0.65).abs() < 0.01 && g.patches.len() > 1, "the water runs, and yet {g:?}");
    let wet = Target::Wet("bed".into());
    assert!(s.press_at(wet.clone()));
    s.work_done();
    assert!(!it(&s).wet && !s.press_at(wet.clone()) && s.practised().iter().any(|p| p == "plumbing"));
    run(&mut s, 3.0);
    assert!(it(&s).damp < 0.45, "{:?}", it(&s));
    s.now(|a| a.now.as_mut().unwrap().growth.as_mut().unwrap().patches = [(7, 30, 30, 100, 0), (8, 38, 30, 100, 0)].map(Patch::from).to_vec());
    assert!(s.press_at(Target::Patch(7)));
    let doing = |s: &Scene| s.now(|a| a.part(ME).work.as_ref().map(|w| (w.job.clone(), w.at.clone())));
    let mut done: Vec<(String, Target)> = Vec::new();
    while let Some(now) = doing(&s) {
        if done.last() != Some(&now) {
            done.push(now);
        }
        s.tick();
    }
    let said: Vec<(&str, Target)> = done.iter().map(|(j, t)| (j.as_str(), t.clone())).collect();
    let (a, b) = (Target::Patch(7), Target::Patch(8));
    assert_eq!(said, [("mould_dress", a.clone()), ("mould_wash", a.clone()), ("mould_bag", a), ("mould_wash", b.clone()), ("mould_bag", b)]);
    s.until(None, 1.0);
    assert_eq!(ended(&s), Some(Outcome::Cleared));
    // The next time they put it on again.
    s.start();
    assert!(!s.now(|a| a.part(ME).dressed));
    let mut s = started(Fighting::Forgiving, 0.55, 0.0, None);
    assert!(!s.press_at(wet));
}

/// The yard with the shop's door standing open, one step of it.
fn with_the_door_open(s: &mut Scene) {
    let g = s.data.get::<CreatureGround>(CreatureGround::KEY).expect("a step has been made").clone();
    let walls = g.walls.into_iter().filter(|w| (w.a, w.b) != ((7.0, WALL_Z), (8.0, WALL_Z))).collect();
    s.data.insert(CreatureGround::KEY, CreatureGround { walls, ..g });
    s.attacks.tick(&mut s.world, DT, &s.data);
}

/// BEHIND A SHUT DOOR IT NEVER REACHES THE SHOP, not even a kind that is after it: it stays on the yard's floor, and off its walls. With the
/// door open it goes in, everybody is told so once, and it lies in the shop.
///
/// RED 2026-12-23 with each of: through a shut door; on top of each other; never through an open one; told of it again and
/// again; without end.
#[test]
fn behind_a_shut_door_it_never_reaches_the_shop() {
    let shop = held::section();
    let mut s = started(Fighting::Forgiving, 0.55, 0.8, None);
    s.until(Some(Stage::Inside), WARNING_S + 1.0);
    let mut most = 0;
    while s.stage() == Some(Stage::Inside) {
        s.tick();
        if s.stage().is_none() {
            break;
        }
        let g = it(&s);
        most = most.max(g.patches.len());
        assert!(g.patches.iter().all(|p| p.at.y < WALL_Z - 0.2 && p.at.x > 0.2 && p.at.x < 9.8 && p.at.y > 0.2), "in a wall or through it: {g:?}");
        assert!(!g.is_in(&shop) && !g.got_in);
        let near = g.patches.iter().enumerate().flat_map(|(i, p)| g.patches[..i].iter().map(move |q| p.at.distance(q.at))).fold(f32::MAX, f32::min);
        assert!(near > 0.35, "two lie on each other, {near} m apart");
    }
    assert!((MOST / 2..=MOST).contains(&most), "{most} patches at the most");
    assert!(!has_said(&s, "come through the goods door"));

    let mut s = started(Fighting::Forgiving, 0.55, 0.8, None);
    s.until(Some(Stage::Inside), WARNING_S + 1.0);
    let mut t = 0.0;
    while !it(&s).got_in {
        with_the_door_open(&mut s);
        t += DT;
        assert!(t < INSIDE_S, "the door stands open and it never goes in: {:?}", it(&s));
    }
    assert!(it(&s).is_in(&shop) && has_said(&s, "come through the goods door into the provisions market"), "{:?}", notices::said(&s.data));
    let said = notices::said(&s.data).len();
    (0..200).for_each(|_| with_the_door_open(&mut s));
    assert_eq!(notices::said(&s.data).len(), said, "once is enough");
}

/// IT ENDS BY ITSELF: when its time is up the crew dry the place and wipe it away, patch after patch, and are done in the time they need for as
/// many as there are. With nobody aboard they deal with it as with every attack.
///
/// RED 2026-12-23 with each of: the crew do it all at once; the crew never come; it waits for somebody.
#[test]
fn it_ends_by_itself() {
    let mut s = started(Fighting::Forgiving, 0.55, 0.0, None);
    let credits = s.credits();
    s.until(Some(Stage::Inside), WARNING_S + 1.0);
    let t = s.until(Some(Stage::Retreat), INSIDE_S + 1.0);
    assert!((t - INSIDE_S).abs() < 0.2 && has_said(&s, "the crew are drying the mall's service yard"), "after {t} s: {:?}", notices::said(&s.data));
    let mut left = it(&s).patches.len();
    let should = CREW_S / MOST as f32 * left as f32;
    let mut took = 0.0;
    while s.stage().is_some() {
        s.tick();
        took += DT;
        let now = s.now(|a| a.now.as_ref().map_or(0, |n| n.growth.as_ref().unwrap().patches.len()));
        assert!(now <= left && left - now <= 1, "from {left} to {now}");
        left = now;
    }
    assert!((took - should).abs() < 1.0, "{took} s for what takes {should}");
    assert_eq!((ended(&s), s.credits()), (Some(Outcome::CrewCleared), credits));
    assert!(has_said(&s, "The crew have cleaned the mall's service yard"), "{:?}", notices::said(&s.data));

    let mut s = started(Fighting::Forgiving, 0.55, 0.0, None);
    s.ground(|g| g.people.clear());
    s.until(None, WARNING_S + 1.0);
    assert_eq!(ended(&s), Some(Outcome::Crew));
}

/// WHAT IT DREADS: under a light it dreads it shrinks however damp it is, and one that does not dread it takes no notice; dry air it dreads
/// ends it in half the time. The water spray makes the air damper.
///
/// RED 2026-12-23 with each of: light does nothing; every kind dreads light; dry air it dreads is any dry air; the spray dries.
#[test]
fn what_it_dreads_ends_it_sooner() {
    let under = |dreads: Option<&str>| {
        let mut s = started(Fighting::Forgiving, 0.75, 0.0, dreads);
        spreads(&mut s);
        switch(&mut s, "floodlight");
        run(&mut s, FADES_S + 1.0);
        s.stage()
    };
    assert_eq!((under(Some("floodlight")), under(None)), (None, Some(Stage::Inside)));
    let dry = |dreads: Option<&str>| {
        let mut s = started(Fighting::Forgiving, 0.75, 0.0, dreads);
        spreads(&mut s);
        switch(&mut s, "drier");
        s.until(None, 30.0)
    };
    let (sooner, later) = (dry(Some("drier")), dry(None));
    assert!(sooner < later * 0.7 && later > 8.0, "{sooner} s and {later} s");
    let mut s = started(Fighting::Forgiving, 0.55, 0.0, None);
    s.now(|a| a.now.as_mut().unwrap().growth.as_mut().unwrap().wet = false);
    run(&mut s, 5.0);
    let before = it(&s).damp;
    switch(&mut s, "water");
    run(&mut s, 4.0);
    assert!(it(&s).damp > before + 0.03, "from {before} to {}", it(&s).damp);
}

/// A DRILL IS THE SAME WORK, AND LEAVES ALL AS IT WAS: nobody is paid, no attack is counted, and when its time is up it is over.
///
/// RED 2026-12-23 with a drill is cleaned up after.
#[test]
fn a_drill_of_it_leaves_all_as_it_was() {
    let drill = || {
        let mut s = yard(Fighting::Forgiving);
        s.now(|a| a.ask = Some(Ask::Drill(Some(Practice::Attack))));
        s.tick();
        assert_eq!((s.stage(), s.now(|a| a.now.as_ref().unwrap().drill)), (Some(Stage::Warning), true));
        assert!(has_said(&s, "holding a drill in the mall's service yard"), "{:?}", notices::said(&s.data));
        is_of(&s, 0.75, 0.0, None);
        s
    };
    let mut s = drill();
    let before = (s.credits(), s.now(|a| (a.fought, a.last)));
    run(&mut s, FULL_S);
    switch(&mut s, "drier");
    run(&mut s, 2.0);
    assert!(s.press_at(Target::Patch(1)));
    s.until(None, 20.0);
    assert_eq!((s.credits(), s.now(|a| (a.fought, a.last))), before);
    assert!(has_said(&s, "you got rid of all of it"), "{:?}", notices::said(&s.data));
    let mut s = drill();
    let t = s.until(None, WARNING_S + INSIDE_S + 2.0);
    assert!(t >= INSIDE_S - 0.2 && has_said(&s, "still growing in"), "after {t} s: {:?}", notices::said(&s.data));
    assert_eq!((s.credits(), s.now(|a| (a.fought, a.last))), before);
}

/// WHAT WAS SAVED GOES ON: every patch where it lay and as big as it was, how damp it is and whether the water runs.
///
/// RED 2026-12-23 with forgotten by a save.
#[test]
fn what_was_saved_grows_on() {
    let mut s = started(Fighting::Forgiving, 0.65, 0.2, None);
    spreads(&mut s);
    let saved = serde_json::to_string(&for_save(&s.data)).unwrap();
    let mut other = yard(Fighting::Forgiving);
    restore(&other.data, &serde_json::from_str(&saved).unwrap());
    let (a, b) = (it(&s), it(&other));
    assert_eq!((a.patches.len(), a.wet, a.got_in), (b.patches.len(), b.wet, b.got_in));
    assert!((a.damp - b.damp).abs() < 1e-3);
    for (p, q) in a.patches.iter().zip(&b.patches) {
        assert!(p.id == q.id && p.at.distance(q.at) < 0.01 && (p.size - q.size).abs() < 0.01, "{p:?} and {q:?}");
    }
    run(&mut other, 10.0);
    assert!(it(&other).patches.len() > b.patches.len() || b.patches.len() == MOST);
    let after = after_a_stop(s.now(|a| a.clone()), s.data.get::<Ways>(WAYS_KEY));
    assert!(after.now.is_none() && after.last == Some(Outcome::CrewCleared), "{after:?}");
}

/// ON A SERVER EVERYBODY SEES THE SAME, and little is said: the same patches where they lie, never a quarter of their size apart for longer
/// than the server waits with a word that can wait; each game says of itself whether it still grows, and is right. The word that names its
/// kind goes out whole when something happens; the others are short.
///
/// RED 2026-12-23 with a size is news.
#[test]
fn a_game_that_is_told_shows_the_same_growth() {
    let mut server = started(Fighting::Forgiving, 0.65, 0.2, None);
    let mut game = yard(Fighting::Forgiving);
    game.ground(|g| g.runs = Runs::Told);
    let told = |s: &Scene| s.now(|a| Told::of(a));
    let mut last = told(&server);
    let (mut words, mut whole, mut short, mut soon_s) = (0, 0, 0, None::<f32>);
    let mut tell = |game: &Scene, t: &Told, at_once: bool| {
        let text = serde_json::to_string(&if at_once { t.clone() } else { t.light() }).unwrap();
        let longest = if at_once { &mut whole } else { &mut short };
        *longest = text.len().max(*longest);
        let t: Told = serde_json::from_str(&text).unwrap();
        game.now(|a| attack_told::take(a, t, &game.data));
    };
    tell(&game, &last, true);
    let mut t = 0.0;
    while t < WARNING_S + 60.0 {
        server.tick();
        game.tick();
        t += DT;
        if (t - WARNING_S - 30.0).abs() < DT * 0.5 {
            switch(&mut server, "drier");
        }
        let now = told(&server);
        let waited = soon_s.map(|s| s + DT);
        let say = match now.worth(&last) {
            Worth::Nothing => false,
            Worth::Now => true,
            Worth::Soon => waited.is_some_and(|s| s >= 1.0),
        };
        soon_s = if now.worth(&last) == Worth::Soon && !say { Some(waited.unwrap_or(0.0)) } else { None };
        if say {
            tell(&game, &now, now.worth(&last) == Worth::Now);
            (words, last) = (words + 1, now);
        }
        let Some((a, b)) = [&server, &game].map(|s| s.now(|a| a.now.as_ref().and_then(|n| Some((n.growth.clone()?, attack_growth::thrives(n)))))).into_iter().collect::<Option<Vec<_>>>().map(|v| (v[0].clone(), v[1].clone())) else { break };
        if soon_s.is_none() {
            assert_eq!(a.0.patches.iter().map(|p| (p.id, p.steps)).collect::<Vec<_>>(), b.0.patches.iter().map(|p| (p.id, p.steps)).collect::<Vec<_>>(), "at {t:.1} s");
            let quarters = a.0.told().patches.iter().all(|p| p.size < SEEN || (p.size * 4.0).fract() == 0.0);
            assert!(quarters, "a size is told in quarters, or every moment of it would be news: {:?}", a.0.told());
            assert_eq!(a.1, b.1, "at {t:.1} s one says it grows: {:?} and {:?}", a.0.damp, b.0.damp);
            for (p, q) in a.0.patches.iter().zip(&b.0.patches) {
                assert!(p.at.distance(q.at) < 0.06 && (p.size - q.size).abs() < 0.26, "at {t:.1} s: {p:?} and {q:?}");
            }
        }
    }
    assert!((6..150).contains(&words) && whole < 4500 && (1..900).contains(&short), "{words} words in {t} s, the longest {whole} and {short} bytes");
}

/// BETWEEN TWO WORDS IT GROWS ON in a game that is only told of it, up to the next quarter and no further: that one is the server's to say.
///
/// RED 2026-12-23 with a told one stands still.
#[test]
fn between_two_words_it_grows_on() {
    let s = started(Fighting::Forgiving, 0.65, 0.2, None);
    let grow = s.now(|a| a.now.as_ref().and_then(|n| n.kind.as_ref()?.grows)).unwrap();
    let (beds, mut g) = (beds(), it(&s).told());
    let bed = beds.get("bed").unwrap();
    let first = g.patches[0].size;
    g.run_on(bed, &grow, 0.25);
    let then = g.patches[0].size;
    assert!((then - first - 0.25 / FULL_S).abs() < 1e-4, "{first} and then {then}");
    (0..100).for_each(|_| g.run_on(bed, &grow, 0.25));
    assert!((then..SEEN).contains(&g.patches[0].size), "{:?}", g.patches[0]);
}

/// A FILE THAT CANNOT WORK IS REFUSED, by its row's name, and so is a jobs file with which nobody could ever wipe it away.
///
/// RED 2026-12-23 with each of: a bad file is taken; jobs that cannot end it.
#[test]
fn a_bed_that_cannot_work_is_refused() {
    let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(attack_growth::FILE)).unwrap();
    assert!(Growths::from_ron(text.as_bytes()).is_ok());
    for (from, to) in [("most: 40", "most: 0"), ("full_s: 60.0", "full_s: 0.0"), ("wet_least: 0.65", "wet_least: 0.9"), ("first: (65.0, 43.3)", "first: (60.0, 43.3)")] {
        assert!(text.contains(from), "{from}");
        let wrong = Growths::from_ron(text.replace(from, to).as_bytes());
        assert!(wrong.as_ref().is_err_and(|e| e.contains("yard_mould")), "{to}: {wrong:?}");
    }
    let jobs = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(attack_jobs::FILE)).unwrap();
    for does in ["does: Dress", "does: StopWater", "does: Wipe(forgiving)"] {
        assert!(jobs.contains(does), "{does}");
        let wrong = attack_jobs::Jobs::from_ron(jobs.replacen(does, "does: Load", 1).as_bytes());
        assert!(wrong.is_err_and(|e| e.contains("grows away")), "without {does}");
    }
}

/// THE SHIPPED ONES CAN BE DEALT WITH: every kind there can be shrinks in what the ship's drier can do, with the water off on Realistic; none
/// lives on air as dry as that, and the wettest kind goes while the water still runs.
///
/// RED 2026-12-23 with a drier not worth the wait.
#[test]
fn the_ships_drier_is_enough_for_every_kind() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let read = |f: &str| std::fs::read(data.join(f)).unwrap();
    let (beds, all) = (Growths::from_ron(&read(attack_growth::FILE)).unwrap(), Scares::from_ron(&read(attack_scares::FILE)).unwrap());
    let (parts, w) = (Parts::load(&data).unwrap(), Ways::from_ron(&read(WAYS_FILE)).unwrap());
    let drier = all.scares.iter().find(|s| s.damp < 0.0).expect("there is a drier");
    for b in &beds.growths {
        let way = w.get(&b.way).expect("its way in");
        assert!(way.section.is_some(), "there is something behind it to get into");
        assert!(parts.family(&b.family).is_some());
        // How long until the air is as dry as it gets, against the water that runs.
        let per_s = -drier.damp - 1.0 / b.settles_s;
        let runs_s = all.runs_s(&drier.id);
        assert!(per_s > 0.0 && (b.soaked - b.dry) / per_s < runs_s * 0.75, "{}: {:.0} s of {runs_s}", b.id, (b.soaked - b.dry) / per_s);
        let mut least = std::collections::BTreeSet::new();
        for code in 0..600 {
            let k = parts.make(&b.family, code).unwrap();
            let g = k.grows.expect("it grows");
            assert!(g.damp > b.dry + 0.1 && g.damp <= b.soaked - 0.05, "{code}: {g:?}");
            // What a server says of the damp, in steps of 5 in 100, tells the same.
            assert!((g.damp * 20.0 - (g.damp * 20.0).round()).abs() < 1e-3, "{code}: {g:?}");
            assert!(g.every_s < b.full_s && g.reach_m > 0.6, "{code}: {g:?}");
            least.insert((g.damp * 100.0).round() as u32);
        }
        let least: Vec<f32> = least.into_iter().map(|d| d as f32 / 100.0).collect();
        assert!(least.len() == 3 && least[0] < b.air && least[1] > b.air && least[1] >= b.wet_least && least[2] > b.wet_least, "three kinds of answer: {least:?}");
    }
}
