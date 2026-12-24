//! Something in the market's controls, aboard the shipped ship (engine/attack_controls.rs).

use super::*;
use crate::engine::sim_verbs::Session;
use humanity_systems::attack_controls::Going;
use humanity_systems::attacks::{DoorHold, Outcome};

fn aboard() -> Session {
    let mut s = Session::boot(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the homestead entered with no GPU");
    say(&mut s, r#"{"spawn_creature":"0"}"#);
    s.step_for(0.5);
    say(&mut s, r#"{"attack":"start:market_controls"}"#);
    s.step_for(0.5);
    s
}

fn say(s: &mut Session, verbs: &str) {
    assert_eq!(s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}")).0["ok"], true, "{verbs}");
}

/// The shipped cabinet, its way in, and where that's place stands.
fn shipped(s: &Session) -> (Cabinet, Way, Vec3) {
    let d = &s.state.data_store;
    let c = d.get::<Cabinets>(controls::KEY).expect("they are read").cabinets[0].clone();
    let way = d.get::<Ways>(attacks::WAYS_KEY).unwrap().get(&c.way).unwrap().clone();
    let origin = d.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").places[&way.zone];
    (c, way, origin)
}

/// Stand at the cabinet and look at the point `p` of its place.
fn look_at(s: &mut Session, c: &Cabinet, origin: Vec3, p: (f32, f32, f32)) {
    let up = s.state.controller.eye_height();
    let from = origin + Vec3::new(c.stand.0, up, c.stand.1);
    let d = origin + Vec3::new(p.0, p.1, p.2) - from;
    let eye = s.state.home_frame().to_render(from);
    say(s, &format!("{{\"cam\":\"{},{},{},{},{}\"}}", eye.x, eye.y + 0.02, eye.z, d.x.atan2(-d.z), d.y.atan2(Vec2::new(d.x, d.z).length())));
    s.step_for(0.5);
}

/// What is offered there, and with a key to press or not.
fn offered(s: &Session) -> (String, bool) {
    s.state.gui_state.world.attack_job.as_ref().map(|j| (j.what.clone(), !j.key.is_empty())).unwrap_or_default()
}

fn card(s: &Session) -> ControlsAre {
    s.state.gui_state.world.attack.as_ref().expect("it has a card").controls.as_ref().expect("of its own").is
}

/// THE MARKET IS GOT CLEAN BY HAND, aboard, with nothing but the Use key: the card and a ring say where, and each step is offered when
/// it is its turn, whichever part of the cabinet they look at. The market's lamps are low while it is unplugged, and no others; its
/// tills are closed from the alarm on, and open again once it is over.
///
/// RED 2026-12-23 with each of: the lamps of the whole mall; no card; open for trade all the while.
#[test]
fn the_market_is_got_clean_by_hand() {
    let mut s = aboard();
    let (c, way, origin) = shipped(&s);
    let (place, till) = (t_dyn(&way.section.as_ref().unwrap().place).to_string(), origin + Vec3::new(50.5, 0.9, 36.3));
    let view = s.state.gui_state.world.attack.clone().expect("it has a card");
    assert_eq!((view.place, card(&s), view.stage), (place, ControlsAre::In, Stage::Warning));
    assert!(s.state.gui_state.world.target_markers.iter().any(|(says, ..)| *says == t("attack.controls.mark")), "{:?}", s.state.gui_state.world.target_markers);
    assert_eq!(closed_at(&s.state, till), None, "one door is no reason to close");
    attacks::with(&s.state.data_store, |a| a.ask = Some(attacks::Ask::Next));
    s.step_for(0.5);
    assert!(closed_at(&s.state, till).is_some() && closed_at(&s.state, origin + Vec3::new(34.0, 0.9, 36.3)).is_none());
    assert_eq!(s.state.gui_state.world.out_of_use.len(), 1);

    for p in [c.copy, c.cable] {
        look_at(&mut s, &c, origin, p);
        assert_eq!(offered(&s), ("Pull the cable out of the cabinet".to_string(), true));
    }
    let press = |s: &mut Session, seconds: f64| {
        assert!(crate::engine::attack_jobs::activate(&mut s.state), "{:?}", offered(s));
        s.step_for(seconds);
    };
    press(&mut s, 3.5);
    s.step_for(2.0);
    assert_eq!(card(&s), ControlsAre::Out);
    let level = |s: &Session, x: f32| lamps(&s.state).map_or(1.0, |l| l.level(origin + Vec3::new(x, 2.7, 36.0)));
    assert!((level(&s, 50.0) - c.low).abs() < 0.01 && level(&s, 34.0) == 1.0, "{} and {}", level(&s, 50.0), level(&s, 34.0));
    assert_eq!(offered(&s), ("Start it again from the clean copy".to_string(), true));
    press(&mut s, 10.5);
    assert!(matches!(card(&s), ControlsAre::Starting(left) if left > 30.0));
    assert_eq!(offered(&s), (t("attack.controls.starting").to_string(), false));
    assert!(!crate::engine::attack_jobs::activate(&mut s.state), "there is nothing to press");
    s.step_for(f64::from(c.start_s));
    assert_eq!((card(&s), offered(&s)), (ControlsAre::Clean, ("Put the cable back in".to_string(), true)));
    press(&mut s, 4.0);
    assert_eq!(attacks::with(&s.state.data_store, |a| (a.now.is_none(), a.last)), Some((true, Some(Outcome::Cleared))));
    assert!(lamps(&s.state).is_none() && closed_at(&s.state, till).is_none() && s.state.gui_state.world.out_of_use.is_empty());
}

/// ITS DOORS ARE DOORS OF THE SHIP, and do as it has them: one that it opens stands open with nobody near, and one that it holds shut
/// is shut.
///
/// RED 2026-12-23 with its doors are not held.
#[test]
fn the_ships_own_doors_do_as_it_has_them() {
    let mut s = aboard();
    let (_, way, origin) = shipped(&s);
    let all: Vec<usize> = controls::doors(&way).map(|d| crate::engine::attacks::door_at(&s.state, on_floor(origin, d)).unwrap_or_else(|| panic!("there is no door at {d:?}"))).collect();
    assert_eq!(all.len(), 3);
    attacks::with(&s.state.data_store, |a| {
        let it = a.now.as_mut().unwrap().controls.as_mut().unwrap();
        let going = |door: (usize, bool)| Going { door: Some(door), for_s: 60.0, left_s: 60.0, pushed_s: 0.0 };
        it.tricks = [("opens".to_string(), going((1, true))), ("shuts".to_string(), going((2, false)))].into();
    });
    s.step_for(3.0);
    let holds = crate::engine::attacks::door_holds(&s.state);
    assert_eq!((holds.get(&all[1]), holds.get(&all[2])), (Some(&DoorHold::Open), Some(&DoorHold::Shut)), "{holds:?}");
    let open = |i: usize| s.state.door_panels[all[i]].1;
    assert!(open(1) > 0.9 && open(2) < 0.05, "{} and {}", open(1), open(2));
}

fn on_floor(origin: Vec3, p: (f32, f32)) -> Vec3 {
    origin + Vec3::new(p.0, 0.0, p.1)
}

/// THE CABINET SHOWS HOW IT STANDS, to whoever reads no card: its lamps are green while all is well, amber while something is in there,
/// dark while it is unplugged and green one after another as it starts; its cable is in its socket or on the floor; its clean copy is
/// on its hook, or in the slot while it starts from it.
///
/// RED 2026-12-23 with each of: the cable is always in; nothing to see as it starts.
#[test]
fn the_cabinet_shows_how_it_stands() {
    let text = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(controls::FILE)).unwrap();
    let c = Cabinets::from_ron(&text).unwrap().cabinets.remove(0);
    let seen = |it: Option<Controls>| {
        let all = pieces(&c, it.as_ref());
        assert!(all.iter().all(|(at, size, _)| at.y - size.y * 0.5 > -1e-4 && (at.x - c.cable.0).abs() < 0.1), "one hangs in the floor or off the case: {all:?}");
        let lit = |made: Made| all.iter().take(LAMPS).filter(|(.., m)| *m == made).count();
        let plug = all.iter().find(|(_, size, m)| *m == Made::Cable && *size == PLUG_M).expect("a plug").0;
        let copy = all.iter().find(|(.., m)| *m == Made::Copy).expect("a copy").0;
        ((lit(Made::Green), lit(Made::Amber), lit(Made::Dark)), plug.y > 0.5, copy.y > c.copy.1 - 0.01)
    };
    let with = |within: bool, out: bool, up_s: f32| Some(Controls { cabinet: c.id.clone(), within, out, up_s, ..Controls::default() });
    assert_eq!(seen(None), ((8, 0, 0), true, true));
    assert_eq!(seen(with(true, false, 0.0)), ((0, 8, 0), true, true));
    assert_eq!(seen(with(true, true, 0.0)), ((0, 0, 8), false, true));
    assert_eq!(seen(with(false, true, c.start_s * 0.5)), ((4, 0, 4), false, false));
    assert_eq!(seen(with(false, true, 0.0)), ((8, 0, 0), false, true));
}
