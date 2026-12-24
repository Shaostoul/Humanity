//! What drives attackers off, aboard the shipped ship (engine/attack_scares.rs).

use super::*;
use humanity_systems::attack_jobs::{Does, Jobs};
use humanity_systems::species::Parts;

/// WHAT IS SHIPPED HANGS TOGETHER: whatever a kind can dread is over a door, and each of those has a machine and a switch
/// aboard, a job at it, words, a sound, and a light and water that there are.
#[test]
fn what_a_kind_can_dread_is_there() {
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
    let all = Scares::from_ron(read(scares::FILE).as_bytes()).unwrap();
    let parts = Parts::load(&dir).unwrap();
    let dreaded: Vec<&str> = parts.list("dreads").iter().filter_map(|p| p.dreads.as_deref()).collect();
    assert!(dreaded.len() >= 3 && dreaded.iter().all(|d| all.scares.iter().any(|s| s.id == *d && !s.inside)), "{dreaded:?}");
    assert!(all.scares.iter().all(|s| dreaded.contains(&s.id.as_str())), "one of them drives nobody off");
    let ways = Ways::from_ron(read(attacks::WAYS_FILE).as_bytes()).unwrap();
    let jobs = Jobs::from_ron(read(humanity_systems::attack_jobs::FILE).as_bytes()).unwrap();
    let (machines, sounds, effects) = (read("machines/ship.ron"), read("sounds.toml"), read("particles.ron"));
    for s in &all.scares {
        assert!(ways.get(&s.way).is_some(), "{}: no way {}", s.id, s.way);
        assert!(machines.contains(&format!("id: \"{}\"", s.machine)) && machines.contains(&format!("id: \"{}_switch\"", s.machine)), "{}: no machine", s.id);
        assert!(jobs.jobs.iter().any(|j| matches!(&j.does, Does::Scare(id) if *id == s.id)), "{}: no job switches it on", s.id);
        assert_ne!(humanity_core::i18n::t_dyn(&s.name), s.name, "{}: it has no name", s.id);
        assert!(sounds.contains(&format!("[{}]", s.sound)), "{}: no sound {}", s.id, s.sound);
        assert!(s.light.as_ref().is_none_or(|l| crate::renderer::light::light_type(l).is_some_and(|t| t.cone_outer_deg > 0.0)), "{}: no such light", s.id);
        assert!(s.water.as_ref().is_none_or(|w| effects.contains(&format!("\"{w}\": ("))), "{}: no such water", s.id);
    }
    assert!(parts.families.iter().all(|f| f.slots.iter().any(|s| s == "dreads")), "a family dreads nothing");
}

/// A PERSON WORKS EACH OF THEM ABOARD: standing at a switch and looking at it they are offered that one and not its
/// neighbour nor the gun's cabinet beside it; pressed, it has the ship's power, and it is seen and heard: the floodlight gives
/// its light over the yard, the water comes out of the spray and stops with it, and each has its sound.
///
/// RED 2026-12-23 with offered at every attack.
#[test]
fn a_person_works_each_of_them_aboard() {
    use crate::engine::sim_verbs::Session;
    let mut s = Session::boot(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the homestead entered with no GPU");
    let say = |s: &mut Session, verbs: &str| assert_eq!(s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}")).0["ok"], true);
    say(&mut s, r#"{"spawn_creature":"0"}"#);
    s.step_for(0.5);
    let all = s.state.data_store.get::<Scares>(scares::KEY).expect("they are read").clone();
    let ground = s.state.data_store.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").clone();
    say(&mut s, r#"{"attack":"start:yard_crate"}"#);
    s.step_for(0.5);
    assert!(s.state.gui_state.world.attack.as_ref().is_some_and(|a| a.scare.as_ref().is_some_and(|v| v.is == ScareIs::Free)));
    let for_these = attacks::with(&s.state.data_store, |a| all.over(a.now.as_ref().unwrap()).all(|o| o.damp >= 0.0));
    assert_eq!(for_these, Some(true), "the drier is for what grows, and is not offered against these");
    let words = [("horn", "Sound the horn"), ("floodlight", "Switch on the floodlight"), ("water", "Turn on the water spray")];
    // Those over the yard: those in the market are for when attackers have it (attack_held_tests.rs), and the drier is for what grows
    // (attack_growth_tests.rs).
    for one in all.scares.iter().filter(|s| !s.inside && s.damp >= 0.0) {
        let way = s.state.data_store.get::<Ways>(attacks::WAYS_KEY).unwrap().get(&one.way).unwrap().clone();
        let (stand, switch) = (ground.at(&way, one.stand).unwrap(), ground.at(&way, one.switch).unwrap());
        let eye = s.state.home_frame().to_render(stand + Vec3::Y * s.state.controller.eye_height());
        let d = switch - stand;
        say(&mut s, &format!("{{\"cam\":\"{},{},{},{},0\"}}", eye.x, eye.y + 0.02, eye.z, d.x.atan2(-d.z)));
        s.step_for(0.5);
        let job = s.state.gui_state.world.attack_job.clone().map(|j| j.what).unwrap_or_default();
        let wanted = words.iter().find(|(id, _)| *id == one.id).map(|(_, w)| *w).expect("the test knows its words");
        assert_eq!(job, wanted, "at {stand}");
        assert!(crate::engine::attack_jobs::activate(&mut s.state));
        s.state.pending_hit_sfx.clear();
        s.step_for(3.0);
        let view = s.state.gui_state.world.attack.as_ref().unwrap().scare.clone().unwrap();
        assert_eq!(view.is, ScareIs::Runs, "{}: {view:?}", one.id);
        s.state.scares_seen.heard_in_s = 0.0;
        s.state.pending_hit_sfx.clear();
        sounds(&mut s.state, stand);
        assert!(s.state.pending_hit_sfx.iter().any(|h| h.id == one.sound && h.near > 0.5), "{}: {:?}", one.id, s.state.pending_hit_sfx);

        // Its light falls into the yard, and nowhere else is there one.
        let at = |p: (f32, f32, f32)| ground.at(&way, (p.0, p.2)).unwrap() + Vec3::Y * p.1;
        let light = lamp(&s.state);
        assert_eq!(light.is_some(), one.light.is_some());
        if let Some(l) = light {
            assert!(l.pos.distance(at(one.at)) < 0.01 && l.dir.dot((at(one.toward) - l.pos).normalize()) > 0.999 && l.cos_outer > 0.0);
        }
        spray(&mut s.state);
        assert_eq!(s.state.scares_seen.water.is_some(), one.water.is_some());
        if let Some(id) = s.state.scares_seen.water {
            let out = s.state.particle_system.get_mut(id).unwrap();
            assert!(out.active && out.position.distance(at(one.at)) < 0.01 && out.floor.is_some_and(|f| (f - stand.y).abs() < 0.05));
            assert!(out.dir_override.unwrap().dot((at(one.toward) - at(one.at)).normalize()) > 0.999);
        }
        // Off again, and the next may be pressed at once.
        let water = s.state.scares_seen.water;
        attacks::with(&s.state.data_store, |a| a.now.as_mut().unwrap().scares = ScaresNow::default());
        spray(&mut s.state);
        assert!(lamp(&s.state).is_none() && s.state.scares_seen.water.is_none());
        assert!(water.and_then(|id| s.state.particle_system.get_mut(id)).is_none_or(|e| !e.active), "the water stops with it");
    }
}
