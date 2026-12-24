//! What is learnt of a kind (`attack_notes`), kinds that come back, and a pack that is led, in the attacks' own test yard.

use super::*;
use crate::attack_notes::{answers, shown};
use crate::species::{Leader, Learnt};

/// The yard, where the skin of a kind is learnt when one is struck and its mind when one turns on somebody. Kinds that were here
/// before come `again` that often.
fn yard(again: f32) -> Scene {
    let mut s = made();
    s.ground(|g| g.fighting = Fighting::Realistic);
    s.data.insert(species::KEY, species::tests::few_learnt(&[("skin", Learnt::Struck), ("mind", Learnt::Turned)], again));
    s
}

fn known(s: &Scene) -> Vec<String> {
    s.now(|a| a.now.as_ref().unwrap().known.iter().cloned().collect())
}

/// How many notes were said.
fn noted(s: &Scene) -> usize {
    notices::said(&s.data).iter().filter(|n| n.starts_with("Noted")).count()
}

/// Body `i`, as it is in the world.
fn body(s: &Scene, i: usize) -> hecs::Entity {
    s.now(|a| a.now.as_ref().unwrap().bodies[i].entity).expect("it is out")
}

fn hurt_it(s: &mut Scene, e: hecs::Entity, by: f32) {
    s.world.get::<&mut Health>(e).unwrap().current -= by;
}

/// End the one under way, with nothing broken.
fn stop(s: &mut Scene) {
    s.now(|a| a.ask = Some(Ask::Stop));
    s.until(None, 60.0);
    s.now(|a| a.broken.clear());
}

/// EACH THING IS LEARNT WHEN IT SHOWS, AND NOT BEFORE: nothing while they are only noticed, how they look as soon as they are
/// out, the skin when one is struck, how they hunt when one turns on somebody. What one does not see at once is told, once. The
/// answers a person reads are those of what is known, and with Fighting on Forgiving all of them.
///
/// RED 2026-12-23 with the skin known before anybody had struck one.
#[test]
fn each_thing_is_learnt_when_it_shows() {
    let mut s = yard(0.0);
    s.start();
    s.now(|a| a.now.as_mut().unwrap().count = 1);
    let parts = s.data.get::<Parts>(species::KEY).unwrap().clone();
    let kind = one_that(&s, |k| k.part("skin") == Some("bare") && k.part("mind") == Some("keen"));
    s.now(|a| a.now.as_mut().unwrap().kind = Some(kind));
    let read = |s: &Scene, mode| s.now(|a| {
        let (known, unknown) = answers(a.now.as_ref().unwrap(), Some(&parts), mode);
        (known.iter().map(|a| a.says.clone()).collect::<Vec<_>>().join(""), unknown)
    });
    assert_eq!((known(&s), read(&s, Fighting::Realistic)), (Vec::new(), (String::new(), 2)));
    assert_eq!(read(&s, Fighting::Forgiving).1, 0, "all of it is told");
    s.until(Some(Stage::Approach), 30.0);
    (0..40).for_each(|_| s.tick());
    assert_eq!((known(&s), noted(&s)), (vec!["arm".to_string(), "body".into()], 0), "nobody is told what anybody sees");
    let e = body(&s, 0);
    hurt_it(&mut s, e, 1.0);
    s.tick();
    assert_eq!((known(&s), noted(&s)), (vec!["arm".to_string(), "body".into(), "skin".into()], 1));
    let (said, left) = read(&s, Fighting::Realistic);
    assert!(said.ends_with('c') && said.len() == 2 && left == 0, "{said}, {left}");
    assert!(s.now(|a| !shown(a.now.as_ref().unwrap(), "mind", Fighting::Realistic)));
    // Somebody stands in front of it.
    let at = s.world.get::<&Transform>(e).unwrap().position + Vec3::Z * 1.5;
    s.data.insert(PLAYER_FEET_KEY, at);
    s.ground(|g| g.people = vec![(ME, at)]);
    (0..60).for_each(|_| s.tick());
    assert!(known(&s).contains(&"mind".to_string()), "{:?}", known(&s));
}

/// A KIND THAT COMES AGAIN IS KNOWN: with what was learnt of it, from the warning on, and through a save. It is never the one that came
/// last, and a drill teaches the ship nothing.
///
/// RED 2026-12-23 with nothing kept of a kind that had been met before.
#[test]
fn a_kind_that_comes_again_is_known() {
    let mut s = yard(1.0);
    let mut came: Vec<Sheet> = Vec::new();
    for i in 0..3 {
        s.start();
        came.push(s.now(|a| a.now.as_ref().unwrap().kind.clone()).unwrap());
        if i == 2 {
            break;
        }
        assert_eq!(known(&s), Vec::<String>::new(), "attack {i} is of a new kind");
        s.until(Some(Stage::Approach), 30.0);
        s.tick();
        if i == 0 {
            let e = body(&s, 0);
            hurt_it(&mut s, e, 1.0);
            s.tick();
        }
        stop(&mut s);
    }
    assert!(came[2].is_same(&came[0]) && !came[1].is_same(&came[0]), "the first came again: {:?}", came.iter().map(|k| k.code).collect::<Vec<_>>());
    assert_eq!(known(&s), ["arm", "body", "skin"], "with what was learnt of it");
    let (met, saved) = s.now(|a| (a.met.clone(), serde_json::from_str::<Attacks>(&serde_json::to_string(a).unwrap()).unwrap()));
    assert_eq!(met.iter().map(|m| (m.kind.code, m.times)).collect::<Vec<_>>(), [(came[1].code, 1), (came[0].code, 2)], "the newest last");
    assert_eq!(saved.met, met);
    // A world saved in the middle of an attack keeps what was learnt in it.
    s.now(|a| a.now.as_mut().unwrap().known.insert("mind".into()));
    let after = after_a_stop(s.now(|a| a.clone()), s.data.get::<Ways>(WAYS_KEY));
    assert!(after.met.last().unwrap().known.contains("mind"));
    stop(&mut s);
    let before = s.now(|a| a.met.clone());
    s.now(|a| a.ask = Some(Ask::Drill(Some(Practice::Attack))));
    s.tick();
    assert_eq!(known(&s), ["arm", "body", "mind", "skin"], "whoever plays them knows whom they play");
    stop(&mut s);
    assert_eq!(s.now(|a| a.met.clone()), before);
}

/// WITH THEIR LEADER GONE THE REST GO HOME, and with any other gone they do not. It is the first of them, larger, and stands more; one
/// that comes alone leads nobody.
/// RED 2026-12-23: whoever was at work at the door was taken for home in the step that sent them there, and it was over at once.
/// And with the leader not looked for: they went on at the door.
#[test]
fn the_rest_go_when_their_leader_is_down() {
    let led = |count: u32| {
        let mut s = yard(0.0);
        s.data.insert(WAYS_KEY, ways(5000.0));
        let one = one_that(&s, |k| k.part("skin") == Some("bare") && k.part("mind") == Some("keen"));
        let leader = Leader { mass_kg: one.mass_kg * 2.0, health: one.health * 1.5, cover_m: one.cover_m, swing_s: one.swing_s, rate: 0.7 };
        s.start();
        s.now(|a| {
            let now = a.now.as_mut().unwrap();
            (now.kind, now.count) = (Some(Sheet { leader: Some(leader), ..one.clone() }), count);
        });
        s.until(Some(Stage::Breach), 60.0);
        let size = |s: &Scene, i: usize| {
            let e = body(s, i);
            let side = s.world.get::<&humanity_core::ecs::components::Creature>(e).unwrap().body_side;
            let max = s.world.get::<&Health>(e).unwrap().max;
            (max, side)
        };
        let (first, last) = (size(&s, 0), size(&s, count as usize - 1));
        (s, one, first, last)
    };
    let (mut s, one, first, last) = led(3);
    assert_eq!((first.0, last.0), (one.health * 1.5, one.health));
    assert!((first.1 / last.1 - 1.26).abs() < 0.01, "a quarter larger: {} and {}", first.1, last.1);
    let other = body(&s, 1);
    hurt_it(&mut s, other, 1000.0);
    (0..40).for_each(|_| s.tick());
    assert_eq!((s.stage(), s.now(|a| a.now.as_ref().unwrap().here())), (Some(Stage::Breach), 2), "the others go on");
    let leader = body(&s, 0);
    hurt_it(&mut s, leader, 1000.0);
    s.until(Some(Stage::Retreat), 1.0);
    assert_eq!(s.now(|a| a.now.as_ref().unwrap().here()), 1, "the last one has the whole way back to go");
    let (_, one, alone, _) = led(1);
    assert_eq!(alone.0, one.health);
}
