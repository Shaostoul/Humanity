//! Alien invasions rung 2, aboard the shipped ship (docs/design/alien-invasions.md, section 10): the
//! engine with no window, the mall as the game builds it, and an attack run from start to end.

use super::*;
use crate::engine::sim_verbs::Session;
use humanity_core::ecs::components::{Creature, Faction, Transform};
use humanity_systems::attack_watch::Away;
use humanity_systems::attacks::held_open;

fn say(s: &mut Session, verbs: &str) {
    let (r, _) = s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}"));
    assert_eq!(r["ok"], true, "{r}");
}

/// Where every attacker's feet are.
fn attackers(s: &Session) -> Vec<Vec3> {
    let world = &s.state.game_world.world;
    let mut q = world.query::<(&Creature, &Faction, &Transform, &humanity_systems::ai::Errand)>();
    q.iter().map(|(_, _, t, _)| t.position).collect()
}

fn stage(s: &Session) -> Option<Stage> {
    attacks::with(&s.state.data_store, |a| a.now.as_ref().map(|n| n.stage)).unwrap()
}

/// ONE ATTACK AT THE MALL'S GOODS DOOR, from the warning to the end, with the person at home the whole
/// time. Every way in the data names has its doors on the ship. The alarm shuts them; they come up to
/// the door, all of them, and none is past it while it holds; once it gives it is stuck open and they
/// go in by it; and they are gone again, by themselves. The card says so while it lasts.
///
/// And in a server's world there is no attack to run, whatever the setting says.
///
/// RED 2026-12-22, twice: the first time it ran, because the approach was over in the step it began;
/// and with the doors not held (`door_holds` empty), because the broken one shut again.
#[test]
fn an_attack_on_the_shipped_mall_from_its_warning_to_its_end() {
    let data = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut s = Session::boot(&data).expect("the homestead entered with no GPU");
    say(&mut s, r#"{"spawn_creature":"0"}"#);
    s.step_for(0.5);

    let (joined, alone) = (s.state.game_joined, s.state.gui_state.world_people.copresence_solo);
    (s.state.game_joined, s.state.gui_state.world_people.copresence_solo) = (true, false);
    refresh(&mut s.state);
    assert!(!s.state.data_store.contains(AttackGround::KEY), "a server's world has no attacks yet");
    (s.state.game_joined, s.state.gui_state.world_people.copresence_solo) = (joined, alone);
    refresh(&mut s.state);

    let ways = s.state.data_store.get::<Ways>(attacks::WAYS_KEY).expect("the ways in are read").clone();
    let ground = s.state.data_store.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").clone();
    assert!(!ways.ways.is_empty());
    for w in &ways.ways {
        for door in std::iter::once(&w.door).chain(&w.also_shut) {
            let at = ground.at(w, *door).unwrap_or_else(|| panic!("{}: the ship has no {}", w.id, w.zone));
            assert!(door_at(&s.state, at).is_some(), "{}: no door at {door:?} of {}, home metres {at:?}", w.id, w.zone);
        }
    }

    // Nobody on watch, and a kind that came for something and not to stay: those have tests of their own (attack_held_tests.rs).
    attacks::with(&s.state.data_store, |a| a.watch.iter_mut().for_each(|g| g.away = Away::For(1e9))).unwrap();
    say(&mut s, r#"{"attack":"start:yard_crate"}"#);
    s.step_for(0.1);
    let kind = {
        let parts = s.state.data_store.get::<Parts>(species::KEY).expect("they are read");
        (0..500).filter_map(|c| parts.make("animal_like", c)).find(|k| !k.stays).expect("some come for food")
    };
    attacks::with(&s.state.data_store, |a| a.now.as_mut().unwrap().kind = Some(kind)).unwrap();
    assert_eq!(stage(&s), Some(Stage::Warning));
    let card = s.state.gui_state.world.attack.clone().expect("the HUD says so");
    assert!(card.left_s > 590.0 && card.about >= 1, "{card:?}");
    assert!(s.state.gui_state.world.target_markers.iter().any(|m| m.0 == card.place), "and shows where");

    let way = ways.get(&attacks::with(&s.state.data_store, |a| a.now.as_ref().unwrap().way.clone()).unwrap()).unwrap().clone();
    let door = ground.at(&way, way.door).unwrap();
    let panel = door_at(&s.state, door).unwrap();
    // Which side of the door they start on: they are outside while they are on it.
    let outside = ground.at(&way, way.outside).unwrap();
    let past = |p: Vec3| (p - door).dot((outside - door).normalize()) < 0.0;

    say(&mut s, r#"{"attack":"next"}"#);
    s.step_for(1.0);
    assert_eq!(stage(&s), Some(Stage::Approach));
    let mut t = 0.0;
    while stage(&s) == Some(Stage::Approach) {
        assert!(t < 125.0, "they never reached the door: {:?} for {outside:?}", attackers(&s));
        s.step_for(0.25);
        t += 0.25;
    }
    assert_eq!(stage(&s), Some(Stage::Breach));
    assert!(attackers(&s).iter().any(|p| p.distance(outside) < 1.5), "one is at the door: {:?} for {outside:?}", attackers(&s));
    for _ in 0..40 {
        s.step_for(0.25);
        assert_eq!(stage(&s), Some(Stage::Breach), "it stands ten seconds of it");
        assert!(s.state.door_panels[panel].1 < 0.02, "the door is held shut: {}", s.state.door_panels[panel].1);
        assert!(!attackers(&s).iter().any(|p| past(*p)), "one is past the door while it holds: {:?}", attackers(&s));
    }
    assert!(s.state.gui_state.world.attack.as_ref().unwrap().door < 1.0, "and it is wearing out");

    say(&mut s, r#"{"attack":"next"}"#);
    s.step_for(3.0);
    assert!(s.state.door_panels[panel].1 > 0.95, "it gave, and is stuck open");
    let mut went_in = false;
    let mut t = 0.0;
    while stage(&s).is_some() {
        went_in |= attackers(&s).iter().any(|p| past(*p));
        assert!(t < 420.0, "it does not end: {:?}", attackers(&s));
        s.step_for(0.25);
        t += 0.25;
    }
    assert!(went_in, "they went in by the broken door");
    assert_eq!(attackers(&s).len(), 0, "and all of them are gone");
    assert_eq!(s.state.gui_state.world.attack, None);
    assert_eq!(attacks::with(&s.state.data_store, |a| a.last).unwrap(), Some(attacks::Outcome::Took));
    assert!(s.state.door_panels[panel].1 > 0.95, "the door stays broken until the crew mend it");
    s.finish();
}

/// A door being struck gives a little and springs back, and never so far that it counts as opening
/// (doors.rs plays its opening sound at 0.02); a forced one runs open.
///
/// RED 2026-12-22 with three times the give: 0.039.
#[test]
fn a_struck_door_gives_a_little_and_a_forced_one_runs_open() {
    let (mut most, mut open) = (0.0_f32, 0.0);
    for i in 0..600 {
        open = held_open(DoorHold::Struck, open, i as f32 / 60.0, 1.0 / 60.0);
        most = most.max(open);
    }
    assert!(most > 0.005 && most < 0.02, "it gives {most}");
    let mut open = 0.9;
    for _ in 0..120 {
        open = held_open(DoorHold::Shut, open, 0.0, 1.0 / 60.0);
    }
    assert!(open < 0.02, "the alarm shuts it: {open}");
    for _ in 0..120 {
        open = held_open(DoorHold::Forced, open, 0.0, 1.0 / 60.0);
    }
    assert!(open > 0.95, "{open}");
}
