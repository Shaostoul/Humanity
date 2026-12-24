//! What is put out for attackers, aboard the shipped ship (engine/attack_gifts.rs).

use super::*;
use crate::engine::sim_verbs::Session;

/// A PERSON PUTS FOOD OUT ABOARD: on the painted mark for it they are offered one of their own things by its name, and not on the
/// mark for water beside it, where they are told that they have nothing for it. Pressed, it lies there, on the mark, and the
/// card says so.
///
/// RED 2026-12-23 with the mark is elsewhere.
#[test]
fn a_person_puts_food_out_aboard() {
    let mut s = Session::boot(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the homestead entered with no GPU");
    let say = |s: &mut Session, verbs: &str| assert_eq!(s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}")).0["ok"], true);
    s.step_for(0.5);
    say(&mut s, r#"{"attack":"start:yard_crate"}"#);
    s.step_for(0.5);
    // Nothing in the pack but one loaf.
    for (pack, _) in s.state.game_world.world.query_mut::<(&mut humanity_systems::inventory::Inventory, &humanity_core::ecs::components::Controllable)>() {
        pack.slots.iter_mut().for_each(|slot| *slot = None);
        pack.add_item("bread_0", 1, 10);
    }
    let all = s.state.data_store.get::<Gifts>(gifts::KEY).expect("they are read").clone();
    let ground = s.state.data_store.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").clone();
    let way = s.state.data_store.get::<Ways>(attacks::WAYS_KEY).unwrap().get(&all.gifts[0].way).unwrap().clone();
    let stand = |s: &mut Session, g: &Gift| {
        let at = ground.at(&way, g.at).unwrap();
        let eye = s.state.home_frame().to_render(at + Vec3::new(0.0, s.state.controller.eye_height(), AHEAD_M));
        say(s, &format!("{{\"cam\":\"{},{},{},0,-60\"}}", eye.x, eye.y + 0.02, eye.z));
        s.step_for(0.5);
        s.state.gui_state.world.attack_job.clone().map(|j| (j.what, j.key.is_empty()))
    };
    let (food, water) = (all.get("food").unwrap(), all.get("water").unwrap());
    let name = |s: &Session| from_pack(&s.state, "food").expect("a loaf is food");
    assert_eq!(stand(&mut s, water), Some(("You carry nothing for this mark".to_string(), true)));
    assert!(!crate::engine::attack_jobs::activate(&mut s.state) && s.state.gui_state.world.attack_job.as_ref().is_some_and(|j| j.done.is_none()));
    let loaf = name(&s);
    assert_eq!(stand(&mut s, food), Some((format!("Put down for them: {loaf}"), false)));
    assert!(crate::engine::attack_jobs::activate(&mut s.state));
    s.step_for(3.0);
    let out = each(&s.state).into_iter().find(|(g, ..)| g.id == "food").unwrap();
    assert_eq!(out.2, Some(1));
    assert!(s.state.gui_state.world.attack.as_ref().unwrap().gift.as_ref().is_some_and(|g| g.out == 1 && g.draws.is_none()), "{:?}", s.state.gui_state.world.attack);
    assert_eq!(from_pack(&s.state, "food"), None, "it came out of the pack");
    // The mark is where the rules say, painted on the floor, and what lies on it lies within it.
    let homes = humanity_ship::machines::MachineHome::load_file(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/machines/ship.ron")).unwrap();
    for g in &all.gifts {
        let mark = homes.instances.iter().find(|m| m.id == format!("yard_{}_mark", g.id)).expect("its mark");
        let (half, _) = homes.catalog.get(&mark.machine).map(|m| ((m.size.0 * 0.5, m.size.2 * 0.5), m.size.1)).expect("the mark's machine");
        assert!((mark.offset.0 - g.at.0).abs() < 0.01 && (mark.offset.2 - g.at.1).abs() < 0.01, "{}", g.id);
        let size = Vec3::new(g.size.0, g.size.1, g.size.2);
        for p in places(size, 12) {
            assert!(p.x.abs() + size.x * 0.5 <= half.0 && p.z.abs() + size.z * 0.5 <= half.1 && p.y >= 0.0, "{}: {p} of {half:?}", g.id);
        }
    }
}
