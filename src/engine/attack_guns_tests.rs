//! A guard gun as it is drawn (engine/attack_guns.rs): it points where the attack has it pointing.

use super::*;

/// THE BARREL POINTS WHERE IT AIMS: the drawn gun's own way ahead is the way to what it looks at, whichever
/// way that is, its mount turns with it and stays upright, and as it fires it moves back along itself and nowhere else.
/// RED 2026-12-23 with the tilt the other way, at the first place it looks at.
#[test]
fn the_drawn_gun_points_at_what_it_aims_at() {
    let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(guns::FILE);
    let all = Guns::from_ron(&std::fs::read(file).unwrap()).unwrap();
    let gun = &all.guns[0];
    let at = Vec3::new(gun.at.0, gun.at.1, gun.at.2);
    for to in [Vec3::new(62.7, 0.2, 45.2), Vec3::new(66.0, 0.2, 5.0), Vec3::new(50.0, 6.0, 70.0)] {
        let (yaw, pitch) = guns::toward(at, to);
        let (mount, drawn, kick) = pose(gun, Some(&GunNow { yaw, pitch, ..Default::default() }));
        let ahead = drawn * Vec3::Z;
        assert!(ahead.distance((to - at).normalize()) < 1e-3, "at {to}: {ahead}");
        assert!((mount * Vec3::Y).distance(Vec3::Y) < 1e-5 && kick == 0.0);
    }
    let (.., kick) = pose(gun, Some(&GunNow { fired: 1, ..Default::default() }));
    assert!((kick - KICK_M).abs() < 1e-5, "{kick}");
    // It fits between its arms, and its barrel is ahead of what it turns about.
    let far = |(v, _): (Vec<Vertex>, Vec<u32>), of: fn(&Vertex) -> f32| v.iter().map(of).fold(f32::MIN, f32::max);
    assert!(far(gun_data(), |p| p.position[2]) > 0.7 && far(mount_data(), |p| p.position[2]) < 0.1);
}

/// THE SHIPPED GUN, ABOARD THE SHIPPED SHIP: a person at its cabinet in an attack switches it on, it has the ship's
/// power, and they can take its controls. Then their head turns the gun and not their body, the strike key fires it,
/// and the picture is its camera's and nothing else: afterwards their own eye is exactly where it was.
/// Walking away lets go of it.
/// RED 2026-12-23 with the drawn gun tilting the other way: its camera did not look where it points.
/// And with a flame that burnt 15 s after a burst.
#[test]
fn a_person_works_the_shipped_yard_gun() {
    use crate::engine::sim_verbs::Session;
    let mut s = Session::boot(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the homestead entered with no GPU");
    let say = |s: &mut Session, verbs: &str| assert_eq!(s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}")).0["ok"], true);
    say(&mut s, r#"{"spawn_creature":"0"}"#);
    s.step_for(0.5);
    let gun = s.state.data_store.get::<Guns>(guns::KEY).expect("the guns are read").get("yard").expect("the shipped gun").clone();
    let way = s.state.data_store.get::<Ways>(attacks::WAYS_KEY).unwrap().get(&gun.way).unwrap().clone();
    let ground = s.state.data_store.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").clone();
    let (stand, cabinet) = (ground.at(&way, gun.stand).unwrap(), ground.at(&way, gun.cabinet).unwrap());
    let go = |s: &mut Session, at: Vec3| {
        let eye = s.state.home_frame().to_render(at + Vec3::Y * s.state.controller.eye_height());
        let d = cabinet - stand;
        say(s, &format!("{{\"cam\":\"{},{},{},{},0\"}}", eye.x, eye.y + 0.02, eye.z, d.x.atan2(-d.z)));
        s.step_for(0.5);
    };
    let machine = |s: &Session| {
        let mut q = s.state.game_world.world.query::<(&humanity_core::ecs::components::MachineInstanceId, &humanity_core::ecs::components::PowerConsumer)>();
        let found = q.iter().find(|(id, _)| id.0 == gun.machine).map(|(_, c)| (c.draw_watts, c.enabled));
        found.expect("the gun is one of the ship's machines")
    };
    let job = |s: &Session| s.state.gui_state.world.attack_job.clone().map(|j| j.what).unwrap_or_default();
    let now = |s: &Session| attacks::with(&s.state.data_store, |a| a.now.as_ref().and_then(|n| n.guns.get("yard").cloned())).unwrap();

    go(&mut s, stand);
    assert_eq!((job(&s), machine(&s).0), (String::new(), gun.rests_w), "nothing to do at it in peace");
    say(&mut s, r#"{"attack":"start:yard_crate"}"#);
    s.step_for(0.5);
    assert!(job(&s).starts_with("Switch on"), "{:?} at {stand}", job(&s));
    assert!(crate::engine::attack_jobs::activate(&mut s.state));
    s.step_for(5.0);
    assert_eq!((GunIs::of(now(&s).as_ref()), machine(&s)), (GunIs::On, (gun.works_w, true)));
    assert!(s.state.gui_state.world.attack.as_ref().is_some_and(|a| a.gun.as_ref().is_some_and(|g| g.is == GunIs::On && g.rounds.is_none())));

    assert!(job(&s).starts_with("Aim"), "{}", job(&s));
    assert!(crate::engine::attack_jobs::activate(&mut s.state) && s.state.at_gun.is_some());
    s.state.probe_hold = None;
    let own = (s.state.camera.yaw, s.state.camera.pitch);
    let before = now(&s).unwrap();
    s.state.camera.yaw += 0.4;
    s.state.gui_state.acting.pending_swing = true;
    s.step_for(1.0);
    let after = now(&s).unwrap();
    let turned = 0.4 * gun.lens_deg / s.state.camera.fov_degrees;
    assert!((before.yaw - after.yaw - turned).abs() < 0.02, "{} to {}, not by {turned}", before.yaw, after.yaw);
    assert_eq!((s.state.camera.yaw, s.state.camera.pitch), own, "their body looks where it did");
    assert_eq!(after.fired, gun.rounds, "one burst");
    assert!(job(&s).starts_with("Let the gun"), "{}", job(&s));

    let eye = |s: &Session| (s.state.camera.position, s.state.camera.yaw, s.state.camera.pitch, s.state.camera.fov_degrees);
    let mine = eye(&s);
    look_through(&mut s.state);
    let middle = s.state.home_frame().to_render(ground.at(&way, (gun.at.0, gun.at.2)).unwrap() + Vec3::Y * gun.at.1);
    let from = s.state.home_frame().rot * guns::way_of((after.yaw, after.pitch));
    assert!(s.state.camera.position.distance(middle) < 0.3 && s.state.camera.forward().distance(from) < 1e-3, "{:?} from {middle} the way of {from}", eye(&s));
    look_back(&mut s.state);
    assert_eq!(eye(&s), mine, "their own eye is back");

    go(&mut s, stand + (stand - cabinet).normalize() * 4.0);
    assert!(s.state.at_gun.is_none() && now(&s).is_some(), "walked away from, it guards by itself");

    // While it fires there is flame at its muzzle, ahead of it the way it points; it stays through a burst, and stops
    // with it.
    let fired = |s: &mut Session, ago: f32| {
        attacks::with(&s.state.data_store, |a| {
            let g = a.now.as_mut().unwrap().guns.get_mut("yard").unwrap();
            (g.fired, g.since_s) = (3, ago);
        });
        (0..3).for_each(|_| crate::engine::effects::frame(&mut s.state, 0.02, None));
        let all = &s.state.particle_system.emitters;
        all.iter().find(|e| e.emitter_type == "muzzle_flame" && e.streams).map(|e| (e.position, e.turn * Vec3::Z))
    };
    assert_eq!(fired(&mut s, 5.0), None);
    let flame = fired(&mut s, 0.0).expect("flame as it fires");
    let g = now(&s).unwrap();
    let way_ahead = guns::way_of((g.yaw, g.pitch));
    let muzzle = ground.at(&way, (gun.at.0, gun.at.2)).unwrap() + Vec3::Y * gun.at.1 + way_ahead * (MUZZLE_M - KICK_M);
    assert!(flame.0.distance(muzzle) < 1e-3 && flame.1.distance(way_ahead) < 1e-3, "{flame:?}, and the muzzle is at {muzzle}");
    assert!(fired(&mut s, gun.apart_s).is_some(), "between two rounds of a burst");
    assert_eq!(fired(&mut s, gun.apart_s * 2.0), None, "after the burst");

    // On Realistic with few rounds left, the key at the cabinet loads it and does not take its controls.
    say(&mut s, r#"{"gameplay":"fighting=realistic"}"#);
    attacks::with(&s.state.data_store, |a| a.now.as_mut().unwrap().guns.get_mut("yard").unwrap().left = 5);
    go(&mut s, stand);
    assert!(job(&s).starts_with("Load"), "{}", job(&s));
    assert!(crate::engine::attack_jobs::activate(&mut s.state) && s.state.at_gun.is_none());
    assert!(attacks::with(&s.state.data_store, |a| a.part(attacks::ME).work.is_some()).unwrap());
    assert!(s.state.gui_state.world.attack.as_ref().is_some_and(|a| a.gun.as_ref().is_some_and(|g| g.rounds == Some(5))));
}
