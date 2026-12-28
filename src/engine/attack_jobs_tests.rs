//! Alien invasions rungs 3a and 3b, aboard the shipped ship (docs/design/alien-invasions.md, section 10): the
//! engine with no window, the mall as the game builds it, and a person at the inside of its goods door.

use super::*;
use crate::engine::sim_verbs::Session;
use humanity_systems::attacks::{Ask, Broken, DoorHold};

fn say(s: &mut Session, verbs: &str) {
    let (r, _) = s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}"));
    assert_eq!(r["ok"], true, "{r}");
}

/// Stand with the feet at `at` (home metres), facing `to`.
fn stand(s: &mut Session, at: Vec3, to: Vec3) {
    let eye = s.state.home_frame().to_render(at + Vec3::Y * s.state.controller.eye_height());
    let d = (to - at).normalize();
    // forward = (sin yaw, -cos yaw)
    let yaw = d.x.atan2(-d.z);
    say(s, &format!("{{\"cam\":\"{},{},{},{yaw},0\"}}", eye.x, eye.y + 0.02, eye.z));
}

fn steps(s: &mut Session, seconds: f32) {
    for _ in 0..(seconds / 0.25) as usize {
        s.step_for(0.25);
        frame(&mut s.state);
    }
}

/// A PERSON AT THE SHIPPED MALL'S GOODS DOOR braces it with one press and mends it once it is broken.
/// At the inside and facing it there is something to do; outside it, with the back to it or across the
/// room there is not. A door being braced is shut, though somebody stands right at it. Stepping away
/// stops the work.
///
/// RED 2026-12-22 with either side of the door taken for its inside: a brace was offered from outside.
/// RED 2026-12-23 with the plate where the door was: in the middle of the empty opening.
/// Seen red 2026-12-23 with the torch held a metre above its sparks: "no light at Vec3(209.788, 0.8833333,
/// 44.020004)".
#[test]
fn a_person_braces_and_mends_the_shipped_goods_door() {
    let data = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut s = Session::boot(&data).expect("the homestead entered with no GPU");
    // Attacks are off unless somebody turns them on.
    s.state.gui_state.prefs.settings.set_level("attacks", "few");
    say(&mut s, r#"{"spawn_creature":"0"}"#);
    s.step_for(0.5);
    let ways = s.state.data_store.get::<Ways>(attacks::WAYS_KEY).expect("the ways in are read").clone();
    let ground = s.state.data_store.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").clone();
    let way = ways.get("mall_goods_door").expect("the shipped way in").clone();
    let at = |p| ground.at(&way, p).unwrap();
    let (inside, outside, door) = (at(way.inside), at(way.outside), at(way.door));
    let panel = crate::engine::attacks::door_at(&s.state, door).unwrap();

    stand(&mut s, inside, door);
    steps(&mut s, 0.5);
    assert_eq!(s.state.gui_state.world.attack_job, None, "a whole door with nobody after it needs nothing");
    assert!(!activate(&mut s.state), "and the key is left to other things");

    say(&mut s, r#"{"attack":"start"}"#);
    steps(&mut s, 0.5);
    let job = s.state.gui_state.world.attack_job.clone().unwrap_or_else(|| panic!("at {:?} nothing to do at {door:?}", crate::engine::creature_ground::player_feet(&s.state)));
    assert!(job.what.starts_with("Brace") && job.done.is_none() && !job.why.contains("attack."), "{job:?}");
    for (from, to, why) in [(outside, door, "from outside"), (inside, inside + (inside - door), "with the back to it"), (inside + (inside - door).normalize() * 6.0, door, "from across the room")] {
        stand(&mut s, from, to);
        steps(&mut s, 0.25);
        assert_eq!(s.state.gui_state.world.attack_job, None, "{why}");
    }

    stand(&mut s, inside, door);
    steps(&mut s, 0.5);
    assert!(activate(&mut s.state));
    steps(&mut s, 11.0);
    let card = s.state.gui_state.world.attack.clone().expect("the card is up");
    assert_eq!(card.braces, 1, "one brace is on: {card:?}");
    let job = s.state.gui_state.world.attack_job.clone().expect("on with the next");
    assert!(job.done.is_some_and(|d| d < 0.3), "{job:?}");
    assert!(s.state.door_panels[panel].1 < 0.02, "a braced door is shut: {}", s.state.door_panels[panel].1);
    let wide = s.state.door_panels[panel].0.size.x;
    let on_the_inside = |at: Vec3| (at - door).dot(inside - door) > 0.0;
    let bars = steel(&s.state);
    assert!(bars.len() == 1 && bars[0].2.x > wide && on_the_inside(bars[0].0), "one bar right across it, on the inside: {bars:?}");
    let mut drawn = Vec::new();
    push_steel(&mut s.state, &mut drawn);
    assert!(drawn.is_empty(), "nothing to draw on without a graphics card");

    stand(&mut s, inside + (inside - door).normalize() * 6.0, door);
    steps(&mut s, 0.5);
    assert_eq!(attacks::with(&s.state.data_store, |a| a.part(ME).work.clone()).unwrap(), None, "stepping away stops it");

    // Broken, and mended by one patch in the mode a new player gets.
    attacks::with(&s.state.data_store, |a| {
        a.ask = Some(Ask::Stop);
        a.broken.push(Broken { way: way.id.clone(), mended_in_s: 3600.0, steps: 0 });
    });
    stand(&mut s, inside, door);
    steps(&mut s, 2.0);
    let forced = |s: &Session| attacks::with(&s.state.data_store, |a| a.doors(&ways).iter().any(|d| d.2 == DoorHold::Forced)).unwrap();
    assert!(forced(&s) && s.state.door_panels[panel].1 > 0.95);
    assert!(s.state.gui_state.world.target_markers.iter().any(|m| m.0.contains("goods door")), "its ring shows where, near it");
    let job = s.state.gui_state.world.attack_job.clone().expect("it can be mended");
    assert!(job.what.starts_with("Patch") && job.sparks && sparks(&s.state).is_none(), "{job:?}");
    assert!(steel(&s.state).is_empty(), "nothing is on the torn frame yet");
    assert!(activate(&mut s.state));
    steps(&mut s, 1.0);
    // At the frame, where there is something to weld, and not in the empty opening.
    let plate = steel(&s.state);
    let flat = |v: Vec3| glam::Vec2::new(v.x, v.z);
    assert!(plate.len() == 1 && on_the_inside(plate[0].0) && flat(plate[0].0 - door).length() > wide * 0.5, "{plate:?} at {door:?}, {wide} m wide");
    let at = s.state.home_frame().to_home(sparks(&s.state).expect("sparks fly while it is welded"));
    assert!(flat(at - plate[0].0).length() < 0.2 && (0.8..1.4).contains(&(at.y - door.y)), "{at:?} for {plate:?}");
    // The torch's light is at the sparks while it is welded, and goes out with the work (data/effects_when.ron).
    let torch = |s: &mut Session, at: Vec3| {
        (0..20).for_each(|_| crate::engine::effects::frame(&mut s.state, 0.1, None));
        let frames = crate::engine::effects::frames(&s.state);
        let lights = s.state.effects.player.lights(false, &frames);
        lights.iter().any(|l| s.state.home_frame().to_home(l.pos).distance(at) < 0.3)
    };
    assert!(torch(&mut s, at), "no light at {at:?}");
    steps(&mut s, 15.0);
    assert!(!forced(&s), "mended");
    assert!(!torch(&mut s, at), "the torch is out");
    assert_eq!((s.state.gui_state.world.attack_job.clone(), sparks(&s.state), steel(&s.state)), (None, None, vec![]));

    // Step by step, the plate is there once it has been fitted, and stays.
    at_the_ways(&s.state, |a, _, _, all| {
        let steps: Vec<&str> = all.mending(Fighting::Realistic).map(|j| j.id.as_str()).collect();
        let fit = steps.iter().position(|j| *j == "fit").expect("a step that fits it") as u32;
        for done in 0..steps.len() as u32 {
            a.broken = vec![Broken { way: way.id.clone(), mended_in_s: 3600.0, steps: done }];
            assert_eq!(jobs::plated(a, all, &way.id, Fighting::Realistic), done > fit, "{done} of {steps:?} done");
        }
    });
    s.finish();
}

/// THE HURT SIT IN THE SHIPPED FOOD HALL, each on a chair of their own, with a ring that says what is
/// wrong. A person beside one and facing them treats them with one press; across the hall there is
/// nothing to do. Whoever has been seen to keeps their seat and loses their ring.
///
/// RED 2026-12-22 with no limit on how far away: first aid was offered from across the hall.
#[test]
fn a_person_treats_the_hurt_in_the_shipped_food_hall() {
    let data = std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut s = Session::boot(&data).expect("the homestead entered with no GPU");
    // Attacks are off unless somebody turns them on.
    s.state.gui_state.prefs.settings.set_level("attacks", "few");
    say(&mut s, r#"{"spawn_creature":"0"}"#);
    s.step_for(0.5);
    let ways = s.state.data_store.get::<Ways>(attacks::WAYS_KEY).expect("the ways in are read").clone();
    let ground = s.state.data_store.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").clone();
    let way = ways.get("mall_goods_door").expect("the shipped way in").clone();
    let hurts = ["bleeding", "bite", "arm"];
    attacks::with(&s.state.data_store, |a| {
        for (seat, hurt) in hurts.iter().enumerate() {
            a.hurt.push(Hurt { name: format!("Crew {seat}"), hurt: hurt.to_string(), way: way.id.clone(), seat, steps: 0, medic_in_s: 3000.0, well_s: None, acting: false });
        }
    });
    let seat = ground.at(&way, way.seats[0]).unwrap();

    // The furniture's bodies are built on the graphics card, which this has none of: its two lists are
    // laid out here from the same placements, so the seats in ways_in.ron are held to the real chairs.
    let placed = crate::engine::home_meshes::placements_now(&s.state).expect("the ship's furniture");
    for p in &placed {
        s.state.machine_objects.push((0, 0, Vec3::from(p.pos), p.rotation));
        s.state.gui_state.build.machine_labels.push(crate::gui::MachineLabel { pos: Vec3::from(p.pos), foot_y: p.pos.1, name: String::new(), stats: Vec::new(), room: String::new(), machine_id: p.id.clone(), on_use: None });
    }
    let lib = crate::engine::animation::read_library(&data).unwrap();
    let sat = seated(&s.state, &lib);
    let chairs: std::collections::BTreeSet<String> = sat
        .iter()
        .map(|(_, p)| match p.object {
            crate::engine::interact::ObjectRef::Machine(i) => s.state.gui_state.build.machine_labels[i].machine_id.clone(),
            other => panic!("not on a chair: {other:?}"),
        })
        .collect();
    assert!(chairs.len() == 3 && chairs.iter().all(|c| c.starts_with("food_chair")), "{chairs:?}");
    assert_eq!(sat.iter().map(|p| p.0).collect::<std::collections::BTreeSet<_>>().len(), 3, "three different people");
    s.state.machine_objects.clear();
    s.state.gui_state.build.machine_labels.clear();

    // Behind the first one's chair, a step off.
    let beside = seat + Vec3::new(0.0, 0.0, -1.0);
    stand(&mut s, beside + Vec3::new(0.0, 0.0, -6.0), seat);
    steps(&mut s, 0.5);
    assert_eq!(s.state.gui_state.world.attack_job, None, "from across the hall");
    push_marks(&mut s.state, beside);
    let rings: Vec<String> = s.state.gui_state.world.target_markers.iter().map(|m| m.0.clone()).collect();
    assert!(rings.iter().any(|r| r.starts_with("Crew 0") && r.contains("bleeding")) && rings.iter().any(|r| r.starts_with("Crew 2") && r.contains("arm")), "{rings:?}");

    stand(&mut s, beside, seat);
    steps(&mut s, 0.5);
    let job = s.state.gui_state.world.attack_job.clone().unwrap_or_else(|| panic!("at {:?} nobody to treat at {seat:?}", crate::engine::creature_ground::player_feet(&s.state)));
    assert!(job.what.starts_with("Crew 0") && job.what.contains("first aid") && !job.sparks, "{job:?}");
    assert!(activate(&mut s.state));
    steps(&mut s, 13.0);
    let next = s.state.gui_state.world.attack_job.clone().expect("the next one is within reach");
    assert!(next.what.starts_with("Crew 1") && next.done.is_none(), "the first is seen to: {next:?}");
    let now = the_hurt(&s.state);
    assert_eq!(now.iter().map(|h| h.1.is_some()).collect::<Vec<_>>(), [false, true, true], "{now:?}");
    s.finish();
}
