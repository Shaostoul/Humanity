//! How a hit feels (docs/design/alien-invasions.md, section 14): its size, what it does to the picture,
//! the bodies, the ear and the edge of the screen, and that every hit in the game says it happened.

use super::*;
use crate::combat::damage::{DamageEvent, DamageType};
use crate::combat::CombatSystem;
use humanity_core::ecs::components::{Controllable, Health};
use humanity_core::ecs::systems::System;

const DT: f32 = 1.0 / 60.0;

fn shipped() -> HitFeel {
    let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE);
    HitFeel::from_ron(&std::fs::read(file).unwrap()).expect("the shipped file reads")
}

/// A blow the player gives to `struck`, 2 m ahead (-z).
fn given(struck: Entity, share: f32) -> Hit {
    Hit { from: Some(Vec3::ZERO), share, struck: Some(struck), ..Hit::new(What::Given, Vec3::new(0.0, 0.0, -2.0)) }
}

fn somebody(world: &mut hecs::World) -> Entity {
    world.spawn((Transform::default(),))
}

/// THE BIGGER THE HIT, THE MORE OF IT THERE IS, and none of it is far. From the instant it lands until it
/// is over the picture is never more than `most_shift_m` off, however many land together; it is where it
/// was before and after; and with Camera shake at 0 it never moves.
/// RED 2026-12-23 with `clamp_length_max` left out: "64 at once: 0.25".
#[test]
fn the_picture_moves_a_little_and_comes_back() {
    let data = shipped();
    let furthest = |share: f32, many: usize, strength: f32| {
        let mut f = Feel::default();
        f.take(vec![Hit { from: Some(Vec3::new(1.0, 0.0, 0.0)), share, ..Hit::new(What::Taken, Vec3::ZERO) }; many], &data, Vec3::ZERO);
        assert_eq!(f.shift(&data, 1.0), Vec3::ZERO, "nothing before it lands");
        let mut most = 0.0_f32;
        for _ in 0..180 {
            f.step(DT, &data, false, |_| None, || true);
            most = most.max(f.shift(&data, strength).length());
        }
        assert!(f.is_still() && f.shift(&data, 1.0) == Vec3::ZERO, "over in three seconds");
        most
    };
    let (small, medium, large) = (furthest(0.01, 1, 1.0), furthest(0.1, 1, 1.0), furthest(0.5, 1, 1.0));
    assert!(small > 0.0005 && small <= 0.002 && medium > 2.0 * small && medium <= 0.010 && large > 2.0 * medium && large <= 0.040, "{small} {medium} {large}");
    let many = furthest(0.5, 64, 1.0);
    assert!(many > large && many <= data.most_shift_m + 1e-6, "64 at once: {many}");
    assert!((furthest(0.5, 1, 0.5) - large * 0.5).abs() < 1e-4, "half the shake is half as far");
    assert_eq!(furthest(0.5, 64, 0.0), 0.0);
}

/// YOU HEAR THE BLOW AS YOU SEE IT LAND, once, with the sound of what is in your hand, and quieter the
/// further off it is; past `gone_m` it is not there at all.
/// RED 2026-12-23 with every sound at its full strength: a blow on a door 24 m off was 1.0.
/// And with what has landed not cleared: the same blow landed in nine frames.
/// Red again 2026-12-23 with each of: steel sounds like flesh; a punch on stone; a miss rings.
#[test]
fn a_blow_is_heard_as_it_lands() {
    let data = shipped();
    let mut world = hecs::World::new();
    let it = somebody(&mut world);
    let heard = |hit: Hit, with: bool| {
        let mut f = Feel::default();
        f.take(vec![hit], &data, Vec3::ZERO);
        let mut all = Vec::new();
        for i in 0..120 {
            all.extend(f.step(DT, &data, with, |_| None, || true).into_iter().map(|h| ((i + 1) as f32 * DT, h)));
        }
        all
    };
    for (with, id) in [(false, "sfx.punch"), (true, "sfx.sword_hit")] {
        let all = heard(given(it, 0.1), with);
        let row = data.event(What::Given);
        assert!(all.len() == 1 && all[0].1 == Heard::new(id, 1.0) && (all[0].0 - row.after_s).abs() < 1.5 * DT, "{all:?}");
    }
    // On a machine it is steel that is heard, whatever strikes it; but a miss beside it is a miss.
    for (what, with, id) in [(What::Given, false, "sfx.steel_hit"), (What::Shot, true, "sfx.steel_hit"), (What::Missed, false, "sfx.sword_swing")] {
        let mut f = Feel::default();
        f.take(vec![Hit { what, ..given(it, 0.1) }], &data, Vec3::ZERO);
        let all: Vec<Heard> = (0..120).flat_map(|_| f.step(DT, &data, with, |e| (e == it).then(|| "machine_like".to_string()), || true)).collect();
        assert_eq!(all, [Heard::new(id, 1.0)], "{what:?}");
    }
    // And stone on a crystal.
    let mut f = Feel::default();
    f.take(vec![given(it, 0.1)], &data, Vec3::ZERO);
    let all: Vec<Heard> = (0..120).flat_map(|_| f.step(DT, &data, true, |_| Some("crystal_like".to_string()), || true)).collect();
    assert_eq!(all, [Heard::new("sfx.stone_hit", 1.0)]);
    let door = |m: f32| heard(Hit::new(What::DoorHit, Vec3::new(m, 0.0, 0.0)), true).first().map(|(_, h)| h.near);
    // And what is seen of it begins in the same step, once.
    let (mut f, blow) = (Feel::default(), given(it, 0.1));
    f.take(vec![blow], &data, Vec3::ZERO);
    let seen: Vec<bool> = (0..120).map(|_| !f.step(DT, &data, false, |_| None, || true).is_empty() == (f.landed() == [blow])).collect();
    assert!(seen.iter().all(|s| *s), "{seen:?}");
    assert!(door(2.0) == Some(1.0) && door(24.0).unwrap() < 0.6 && door(40.0).unwrap() < door(24.0).unwrap(), "{:?}", door(24.0));
    assert_eq!(door(45.0), None);
}

/// WHO STRIKES LEANS INTO IT AND WHO IS STRUCK LEANS AWAY, both the way the blow goes, and both stand
/// straight again after.
/// RED 2026-12-23 with the way turned round: "the way the blow goes: [-0, -0, 1]".
#[test]
fn a_body_leans_the_way_the_blow_goes() {
    let data = shipped();
    let mut world = hecs::World::new();
    let (striker, struck, other) = (somebody(&mut world), somebody(&mut world), somebody(&mut world));
    let mut f = Feel::default();
    f.take(vec![Hit { by: Some(striker), ..given(struck, 0.1) }], &data, Vec3::ZERO);
    let (mut into, mut away, mut away_early) = (0.0_f32, 0.0_f32, 0.0_f32);
    let mut t = 0.0;
    while !f.is_still() {
        f.step(DT, &data, false, |_| None, || true);
        t += DT;
        for (who, most) in [(striker, &mut into), (struck, &mut away)] {
            if let Some((way, by)) = f.lean(who) {
                assert!(way.distance(Vec3::NEG_Z) < 1e-5, "the way the blow goes: {way}");
                *most = most.max(by.to_degrees());
                if who == struck && t < data.event(What::Given).after_s {
                    away_early = by;
                }
            }
        }
        assert_eq!(f.lean(other), None);
    }
    assert!((into - 14.0).abs() < 0.5 && (away - 14.0).abs() < 0.5 && away_early == 0.0, "{into} {away} {away_early}");
    assert!(f.lean(struck).is_none() && f.lean(striker).is_none());
    // And away from a gun, whose round lands as it is fired.
    f.take(vec![Hit { from: Some(Vec3::new(5.0, 3.0, 0.0)), struck: Some(struck), share: 0.1, ..Hit::new(What::Shot, Vec3::ZERO) }], &data, Vec3::new(0.0, 0.0, 4.0));
    f.step(DT, &data, false, |_| None, || true);
    let (way, by) = f.lean(struck).expect("it flinches");
    assert!(way.distance(Vec3::NEG_X) < 1e-5 && by > 0.0, "{way} {by}");
}

/// WHAT YOU HIT GETS LIGHTER FOR A MOMENT, IF THE SCREEN MAY FLASH: that is asked once for all who are hit
/// together, and after a no everything else about the blow is still there. A small hit and being hit yourself
/// lighten nobody and do not ask. (engine/hit_feel_tests.rs holds it to three a second with the screen's
/// own count.)
/// RED 2026-12-23 with the answer not heeded: told no, it got 0.35 lighter all the same.
#[test]
fn a_body_gets_lighter_only_when_the_screen_may_flash() {
    let data = shipped();
    let mut world = hecs::World::new();
    let (one, other) = (somebody(&mut world), somebody(&mut world));
    let me = Hit { struck: Some(one), share: 0.5, ..Hit::new(What::Taken, Vec3::ZERO) };
    // How often it asked, how light the two got at most, and how many sounds there were.
    let felt = |hits: Vec<Hit>, may: bool| {
        let (mut f, mut asked, mut lightest, mut heard) = (Feel::default(), 0, 0.0_f32, 0);
        f.take(hits, &data, Vec3::ZERO);
        for _ in 0..60 {
            heard += f.step(DT, &data, false, |_| None, || { asked += 1; may }).len();
            lightest = lightest.max(f.lighter(one)).max(f.lighter(other));
        }
        assert_eq!(f.lighter(one), 0.0, "and it is over");
        (asked, lightest, heard)
    };
    let (asked, lightest, heard) = felt(vec![given(one, 0.1), given(other, 0.1)], true);
    assert!(asked == 1 && (0.2..=0.35).contains(&lightest) && heard == 2, "{asked} {lightest} {heard}");
    assert_eq!(felt(vec![given(one, 0.1), given(other, 0.1)], false), (1, 0.0, 2), "told no");
    assert_eq!(felt(vec![me, given(one, 0.01)], true), (0, 0.0, 2), "nothing to ask for");
}

/// A RAIN OF BLOWS IS SEEN FOR AS LONG AS IT LASTS: hits that have faded to their mark at the edge of the
/// screen make room for new ones.
/// RED 2026-12-23 with the faded ones kept: "7 of 55 blows".
#[test]
fn a_rain_of_blows_goes_on_being_seen() {
    let data = shipped();
    let mut world = hecs::World::new();
    let struck = somebody(&mut world);
    let mut f = Feel::default();
    let mut lightened = 0;
    for i in 0..600 {
        if i % 11 == 0 {
            f.take(vec![given(struck, 0.1), Hit { share: 0.5, ..Hit::new(What::Taken, Vec3::ZERO) }], &data, Vec3::ZERO);
        }
        f.step(DT, &data, false, |_| None, || { lightened += 1; true });
    }
    assert!(lightened >= 50, "{lightened} of 55 blows");
}

/// A MARK SHOWS WHERE IT CAME FROM: towards who hit you, or the door that broke, from where you now
/// stand; and it fades.
/// RED 2026-12-23 with the mark towards where a blow landed: being hit had none.
#[test]
fn a_mark_points_to_where_it_came_from() {
    let data = shipped();
    let mut f = Feel::default();
    f.take(vec![Hit { from: Some(Vec3::new(3.0, 1.0, 0.0)), share: 0.1, ..Hit::new(What::Taken, Vec3::ZERO) }, Hit::new(What::DoorGave, Vec3::new(0.0, 0.0, 9.0)), given(hecs::Entity::DANGLING, 0.1)], &data, Vec3::ZERO);
    for _ in 0..12 {
        f.step(DT, &data, false, |_| None, || true);
    }
    let marks = f.marks(Vec3::ZERO);
    let find = |w: What| *marks.iter().find(|m| m.what == w).unwrap_or_else(|| panic!("{w:?} has no mark: {marks:?}"));
    assert!(marks.len() == 2 && find(What::Taken).toward == Vec3::X && find(What::DoorGave).toward == Vec3::Z);
    let first = find(What::Taken).strength;
    for _ in 0..30 {
        f.step(DT, &data, false, |_| None, || true);
    }
    let later = f.marks(Vec3::ZERO).iter().find(|m| m.what == What::Taken).unwrap().strength;
    assert!(first <= 1.0 && later < first, "{first} then {later}");
}

/// ONLY SO MANY AT ONCE, AND THE WEAKEST GO FIRST.
/// RED 2026-12-23 with the oldest left out instead: the furthest eight blows were kept.
#[test]
fn the_weakest_are_left_out_first() {
    let data = shipped();
    let mut f = Feel::default();
    let mut hits = vec![Hit { from: Some(Vec3::X), share: 0.5, ..Hit::new(What::Taken, Vec3::ZERO) }];
    hits.extend((0..20).map(|i| Hit::new(What::DoorHit, Vec3::new(0.0, 0.0, 4.0 + i as f32))));
    f.take(hits, &data, Vec3::ZERO);
    assert_eq!(f.cues.len(), data.most_cues);
    assert!(f.cues.iter().any(|c| c.hit.what == What::Taken) && f.cues.iter().all(|c| c.hit.at.z <= 11.0), "{:?}", f.cues.iter().map(|c| c.hit.at.z).collect::<Vec<_>>());
}

/// SOMETHING HEAVY THAT IS AFTER YOU IS HEARD COMING, a step each time it has gone a stride; a grazing
/// cow, a hen in a temper and something far off are not.
/// RED 2026-12-23 with what it is doing left out: the grazing cow took 3 steps.
#[test]
fn only_what_is_heavy_and_coming_is_heard_walking() {
    let data = shipped();
    let steps = |kg: f32, doing: &str, from: f32| {
        let mut world = hecs::World::new();
        let side = side_of(kg);
        let beast = Creature { def_id: "beast".into(), anchor: Vec3::ZERO, range: 9.0, phase: 0.0, speed: 2.0, tint: [1.0; 3], body_side: side };
        let ai = AIBehavior { behavior_type: "predator".into(), state: doing.into(), target: None };
        let e = world.spawn((Transform { position: Vec3::new(from, 0.0, 0.0), ..Default::default() }, beast, ai));
        let mut f = Feel::default();
        let mut n = 0;
        for _ in 0..=120 {
            n += f.steps(&world, &data, Vec3::ZERO).len();
            world.get::<&mut Transform>(e).unwrap().position.x -= 2.0 * DT;
        }
        (n, side)
    };
    let (n, side) = steps(500.0, "hunting", 9.0);
    assert_eq!(n, (4.0 / (STRIDE * side)) as usize, "4 m in strides of {:.2} m", STRIDE * side);
    assert_eq!((steps(500.0, "grazing", 9.0).0, steps(3.0, "hunting", 9.0).0, steps(500.0, "hunting", 60.0).0), (0, 0, 0));
}

/// WHOEVER CANNOT HEAR MISSES NOTHING: a file with an event that is only a sound is refused, in words
/// that say which. So is one with an event missing.
/// RED 2026-12-23 with a mark of no length counted as a mark: the file was taken.
#[test]
fn an_event_that_is_only_a_sound_is_refused() {
    let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE);
    let text = std::fs::read_to_string(file).unwrap();
    let bad = text.replacen("mark_s: 0.6, says: None", "mark_s: 0.0, says: None", 1);
    assert_ne!(bad, text);
    let said = HitFeel::from_ron(bad.as_bytes()).unwrap_err();
    assert!(said.contains("Step") && said.contains("mark or words"), "{said}");
    let gone: String = text.lines().filter(|l| !l.contains("(what: died")).map(|l| format!("{l}\n")).collect();
    assert!(HitFeel::from_ron(gone.as_bytes()).unwrap_err().contains("Died"));
}

/// THE SHIPPED FILE NAMES WHAT THERE IS: every word it says is one of the app's, and every sound it plays
/// is in the catalogue with its file.
/// RED 2026-12-23 with a sound misspelt: "DoorGave: sfx.crush plays \"\", which is not there".
#[test]
fn the_shipped_hits_name_what_there_is() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let data = shipped();
    let words: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join("data/i18n/en.json")).unwrap()).unwrap();
    // Read as text: the catalogue itself is no part of a server, which runs this test too.
    let sounds = std::fs::read_to_string(root.join("data/sounds.toml")).unwrap().replace("\r\n", "\n");
    let path_of = |id: &str| sounds.split_once(&format!("\n[{id}]\npath = \"")).and_then(|(_, rest)| rest.split('"').next()).unwrap_or_default();
    for e in &data.events {
        if let Some(key) = &e.says {
            assert!(words.pointer(&format!("/{}", key.replace('.', "/"))).is_some_and(|w| w.is_string()), "{:?}: no words {key}", e.what);
        }
        for id in e.heard.iter().chain(&e.heard_with).chain(data.heard_on.values()) {
            let path = path_of(id);
            assert!(!path.is_empty() && root.join("assets").join(path).exists(), "{:?}: {id} plays {path:?}, which is not there", e.what);
        }
    }
}

/// EVERY BLOW IN THE GAME IS FELT: the one you give, with where you stood; the one that kills; the one
/// you take, with who dealt it; and the swing at something that has moved off. Being cold is not a blow.
/// RED 2026-12-23 with the damage pipeline not saying so: "left: [], right: [Given]".
#[test]
fn the_damage_there_is_says_it_was_felt() {
    let mut world = hecs::World::new();
    let mut data = DataStore::new();
    data.insert(KEY_HITS, Mutex::new(Vec::<Hit>::new()));
    data.insert("damage_events", Mutex::new(Vec::<(u64, DamageEvent)>::new()));
    data.insert(crate::ai::PLAYER_FEET_KEY, Vec3::new(1.0, 0.0, 0.0));
    data.insert(crate::harm::KEY, crate::harm::Harm::Combat);
    let beast = Creature { def_id: "beast".into(), anchor: Vec3::ZERO, range: 9.0, phase: 0.0, speed: 2.0, tint: [1.0; 3], body_side: 0.8 };
    let creature = world.spawn((Transform::default(), beast, Health { current: 100.0, max: 100.0 }));
    // Where the player's entity is does not matter: their feet are where they are (BUG-664).
    let me = world.spawn((Transform { position: Vec3::new(50.0, 0.0, 0.0), ..Default::default() }, Controllable, Health { current: 100.0, max: 100.0 }));
    let mut combat = CombatSystem::new();
    let mut deal = |world: &mut hecs::World, who: Entity, amount: f32, damage_type: DamageType, by: Option<Entity>| {
        let event = DamageEvent { source_name: None, damage_type, amount, source_is_player: by.is_none(), by: by.map(|e| e.to_bits().get()), with: None };
        data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").unwrap().lock().unwrap().push((who.to_bits().get(), event));
        combat.tick(world, DT, &data);
        std::mem::take(&mut *data.get::<Mutex<Vec<Hit>>>(KEY_HITS).unwrap().lock().unwrap())
    };
    let first = deal(&mut world, creature, 10.0, DamageType::Kinetic, None);
    assert_eq!(first.iter().map(|h| h.what).collect::<Vec<_>>(), [What::Given]);
    assert!((first[0].share - 0.1).abs() < 1e-5 && first[0].from == Some(Vec3::new(1.0, 0.0, 0.0)) && first[0].struck == Some(creature), "{first:?}");
    let last = deal(&mut world, creature, 500.0, DamageType::Kinetic, None);
    assert_eq!(last.iter().map(|h| h.what).collect::<Vec<_>>(), [What::Given, What::Died]);
    let taken = deal(&mut world, me, 20.0, DamageType::Kinetic, Some(creature));
    assert_eq!(taken.iter().map(|h| h.what).collect::<Vec<_>>(), [What::Taken]);
    assert!(taken[0].at == Vec3::new(1.0, 0.0, 0.0) && taken[0].from == Some(Vec3::ZERO) && taken[0].by == Some(creature), "{taken:?}");
    assert!(deal(&mut world, me, 5.0, DamageType::Thermal, Some(creature)).is_empty());
}
