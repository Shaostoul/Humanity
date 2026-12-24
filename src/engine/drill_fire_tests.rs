//! The fire drill, aboard the shipped ship (engine/drill_fire.rs).

use super::*;
use crate::engine::sim_verbs::Session;
use humanity_core::ecs::components::{Controllable, Health};
use humanity_ship::wall_collision::{sight_blocked, EYE_HEIGHT_M};
use humanity_systems::attacks::Practice;
use humanity_systems::notices;

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn say(s: &mut Session, verbs: &str) {
    assert_eq!(s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}")).0["ok"], true, "{verbs}");
}

/// The ship, the shipped fire, its way in and where that one's place stands, with nothing under way.
fn aboard() -> (Session, Site, Way, Vec3) {
    let mut s = Session::boot(&data()).expect("the homestead entered with no GPU");
    say(&mut s, r#"{"spawn_creature":"0"}"#);
    s.step_for(0.5);
    let d = &s.state.data_store;
    let site = d.get::<Fires>(fire::KEY).expect("they are read").fires[0].clone();
    let way = d.get::<Ways>(attacks::WAYS_KEY).unwrap().get(&site.way).unwrap().clone();
    let origin = d.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").places[&way.zone];
    (s, site, way, origin)
}

/// Stand at `from` and look at the point `p`, both in the place's own metres.
fn stand(s: &mut Session, origin: Vec3, from: (f32, f32), p: Vec3) {
    let from = origin + Vec3::new(from.0, s.state.controller.eye_height(), from.1);
    let d = origin + p - from;
    let eye = s.state.home_frame().to_render(from);
    say(s, &format!("{{\"walk\":\"1\",\"cam\":\"{},{},{},{},{}\"}}", eye.x, eye.y + 0.02, eye.z, d.x.atan2(-d.z), d.y.atan2(Vec2::new(d.x, d.z).length())));
    s.step_for(0.5);
}

fn offered(s: &Session) -> String {
    s.state.gui_state.world.attack_job.as_ref().map(|j| j.what.clone()).unwrap_or_default()
}

fn press(s: &mut Session, seconds: f64) {
    assert!(crate::engine::attack_jobs::activate(&mut s.state), "{:?}", offered(s));
    s.step_for(seconds);
}

fn card(s: &Session) -> FireView {
    s.state.gui_state.world.attack.as_ref().expect("it has a card").fire.clone().expect("of its own")
}

/// The words of the rings on the HUD.
fn rings(s: &Session) -> Vec<String> {
    s.state.gui_state.world.target_markers.iter().map(|(says, ..)| says.clone()).collect()
}

fn health(s: &Session) -> f32 {
    s.state.game_world.world.query::<(&Controllable, &Health)>().iter().next().expect("the player").1.current
}

/// A FIRE DRILL BY HAND, aboard, with nothing but the Use key, in the realistic mode: the alarm goes with somebody in the market; the card and the
/// rings say what to do, each thing when it is its turn; the extinguisher is taken and the fire put out, step by step; they go out by a door that
/// is no smoke and are counted at the meeting place. The ship is as it was all the while: no door is held, no lamp of the alarm burns, no till is
/// closed and nobody has lost any health.
#[test]
fn a_fire_drill_is_done_by_hand() {
    let (mut s, site, _, origin) = aboard();
    say(&mut s, r#"{"gameplay":"fighting=realistic"}"#);
    let red = Vec3::new(site.burns.0, 1.0, site.burns.1);
    stand(&mut s, origin, (50.0, 48.2), red);
    let well = health(&s);
    say(&mut s, r#"{"attack":"drill:fire"}"#);
    s.step_for(0.3);
    let view = s.state.gui_state.world.attack.clone().expect("it has a card");
    assert!(view.drill && view.stage == Stage::Inside && view.place == t("attack.place.provisions_market"), "{view:?}");
    assert_eq!((card(&s).inside, card(&s).counted, card(&s).mine.leaving, card(&s).small), (1, 0, Leaving::Inside, true));
    let says = |s: &Session, key: &'static str| rings(s).iter().any(|r| r == t(key));
    assert!(says(&s, "drill.fire.mark") && says(&s, "drill.fire.mark_out") && says(&s, "drill.fire.mark_bottle") && !says(&s, "drill.fire.mark_meet"), "{:?}", rings(&s));
    assert!(crate::engine::attacks::door_holds(&s.state).is_empty() && crate::engine::attacks::lamps(&s.state).is_empty());
    assert!(crate::engine::attack_controls::closed_at(&s.state, origin + Vec3::new(50.5, 0.9, 36.3)).is_none() && s.state.gui_state.world.out_of_use.is_empty());

    stand(&mut s, origin, site.stand, red);
    assert_eq!(offered(&s), "", "with nothing in their hands");
    stand(&mut s, origin, (site.bottle.0 + 0.8, site.bottle.1), Vec3::new(site.bottle.0, BOTTLE_UP_M, site.bottle.1));
    assert_eq!(offered(&s), "Take the fire extinguisher");
    press(&mut s, 2.0);
    assert!(card(&s).mine.bottle && !says(&s, "drill.fire.mark_bottle"), "{:?}", card(&s));
    stand(&mut s, origin, site.stand, red);
    for (step, takes) in [("Pull the pin out", 2.5), ("Aim low", 2.5), ("Squeeze the lever and sweep from side to side", 8.5)] {
        assert_eq!(offered(&s), step);
        press(&mut s, takes);
    }
    assert!(card(&s).out && offered(&s).is_empty(), "{:?}", card(&s));

    stand(&mut s, origin, (site.outs[0].0 - 1.5, site.outs[0].1), Vec3::new(site.meet.0, 1.2, site.meet.1));
    assert!(card(&s).mine.leaving == Leaving::Out && says(&s, "drill.fire.mark_meet") && !says(&s, "drill.fire.mark_out"), "{:?} {:?}", card(&s), rings(&s));
    stand(&mut s, origin, site.meet, red);
    s.step_for(0.3);
    assert!(s.state.gui_state.world.attack.is_none(), "everybody is counted and it is out, so it is over");
    let said = notices::said(&s.state.data_store);
    assert!(!said.iter().any(|n| n.contains("where the smoke is")), "{said:?}");
    assert_eq!(health(&s), well);
    assert_eq!(attacks::with(&s.state.data_store, |a| (a.held(Practice::Fire), a.broken.len(), a.people.values().all(|p| p.fire.is_none()))), Some((1, 0, true)));
}

/// WHAT IS SEEN OF IT: a red flag where it burns until it is out, and a grey one on the inside of each door the smoke has shut, on the floor. In
/// the warning there is none yet, and with no drill nothing is drawn at all.
#[test]
fn its_flags_say_what_is_pretended() {
    let (mut s, site, _, origin) = aboard();
    let far = Vec3::new(site.burns.0, 1.0, site.burns.1);
    let mut out = Vec::new();
    push(&mut s.state, &mut out);
    assert!(flags(&s.state).is_empty() && out.is_empty());
    stand(&mut s, origin, (site.meet.0, site.meet.1), far);
    say(&mut s, r#"{"attack":"drill:fire"}"#);
    s.step_for(0.3);
    let view = s.state.gui_state.world.attack.clone().expect("it has a card");
    assert!(view.stage == Stage::Warning && flags(&s.state).is_empty(), "nothing is pretended yet: {view:?}");
    attacks::with(&s.state.data_store, |a| a.ask = Some(attacks::Ask::Next));
    s.step_for(0.3);
    let now = flags(&s.state);
    assert_eq!(now.iter().filter(|(_, red)| *red).count(), 1);
    assert_eq!(now.iter().filter(|(_, red)| !*red).count(), site.smoke.len());
    for (at, red) in &now {
        let own = *at - origin;
        assert!(own.y.abs() < 1e-3 && own.x > site.from.0 + 0.5 && own.x < site.to.0 - 0.5 && own.z > site.from.1 && own.z < site.to.1, "{own:?}, red: {red}");
    }
    push(&mut s.state, &mut out);
    assert!(out.is_empty() || out.len() == now.len() * 3, "{} boxes", out.len());
    attacks::with(&s.state.data_store, |a| a.now.as_mut().unwrap().fire.as_mut().unwrap().out = Some(fire::By::Somebody));
    // Whoever is in there when the alarm goes is waited for, and nobody was: it is over with the next step, so it is looked at before that.
    assert!(flags(&s.state).iter().all(|(_, red)| !red), "the red one is taken in");
}

/// THE SHIPPED FIRE IS IN THE SHIP: each door is one, and leads out of the floor that has to be left; the extinguisher is the machine the ship has
/// there; whoever puts the fire out sees it from 2 to 4 m off, with the way out nearer to them than to the fire; the flag stands in no door; what
/// a person walks to is clear of whatever stands in the room; and no wall is between the arcade and the meeting place.
#[test]
fn the_shipped_fire_is_in_the_ship() {
    let (s, site, _, origin) = aboard();
    let homes = humanity_ship::machines::MachineHome::load_file(&data().join("machines/ship.ron")).unwrap();
    let stand = homes.instances.iter().find(|m| m.id == "market_extinguisher").expect("it is a machine of the ship");
    assert!(Vec2::new(stand.offset.0, stand.offset.2).distance(site.bottle.into()) < 0.05, "{:?}", stand.offset);
    let at = |p: (f32, f32)| on_floor(origin, p);
    for door in site.smoke.iter().chain(&site.outs) {
        assert!(crate::engine::attacks::door_at(&s.state, at(*door)).is_some(), "there is no door at {door:?}");
        let on_its_edge = [door.0 - site.from.0, site.to.0 - door.0, door.1 - site.from.1, site.to.1 - door.1].iter().any(|d| d.abs() < 0.6);
        assert!(on_its_edge, "{door:?} leads nowhere");
        assert!(Vec2::from(*door).distance(site.burns.into()) > 2.5, "the flag stands in the way at {door:?}");
    }
    for p in [site.stand, (site.bottle.0 + 0.8, site.bottle.1), site.meet] {
        for m in homes.all_instances().iter().filter(|m| m.zone == "mall" && m.offset.1 < 1.0) {
            let size = homes.catalog.get(&m.machine).expect("its machine").size;
            let half = size.0.max(size.2) * 0.5;
            let off = Vec2::new((m.offset.0 - p.0).abs() - half, (m.offset.2 - p.1).abs() - half).max(Vec2::ZERO).length();
            assert!(off > 0.2 || size.1 < 0.1, "{} stands at {p:?}", m.id);
        }
    }
    let walls: Vec<[f32; 4]> = s.state.wall_colliders.iter().filter(|w| w.stops_body(origin.y + EYE_HEIGHT_M)).map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]).collect();
    let open = |a: (f32, f32), b: (f32, f32)| !sight_blocked((at(a).x, at(a).z), (at(b).x, at(b).z), &walls);
    let off = Vec2::from(site.stand).distance(site.burns.into());
    assert!(open(site.stand, site.burns) && (2.0..4.0).contains(&off), "{off} m");
    // The way out is behind whoever puts it out: nearer to them than the fire is to it.
    let out = |p: (f32, f32)| site.outs.iter().map(|o| Vec2::from(*o).distance(p.into())).fold(f32::INFINITY, f32::min);
    assert!(out(site.stand) < out(site.burns), "the fire is between them and the way out");
    // Out into the arcade, along it past the trees' planters, across it, and in by the food hall's middle door.
    let way = [(site.outs[0].0 - 1.6, site.outs[0].1), (site.outs[0].0 - 1.6, 35.0), (31.0, 35.0), site.meet];
    assert!(way.windows(2).all(|leg| open(leg[0], leg[1])), "a wall between the arcade and the meeting place");
}
