//! Something that grows in the mall's yard, aboard the shipped ship (engine/attack_growth.rs).

use super::*;
use crate::engine::sim_verbs::Session;
use humanity_systems::attacks::{Ask, Outcome};
use humanity_systems::species::Parts;

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn say(s: &mut Session, verbs: &str) {
    assert_eq!(s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}")).0["ok"], true, "{verbs}");
}

fn aboard() -> (Session, Bed, Way, Vec3) {
    let mut s = Session::boot(&data()).expect("the homestead entered with no GPU");
    say(&mut s, r#"{"spawn_creature":"0"}"#);
    s.step_for(0.5);
    say(&mut s, r#"{"attack":"start:yard_mould"}"#);
    s.step_for(0.5);
    let d = &s.state.data_store;
    let bed = d.get::<Growths>(growth::KEY).expect("they are read").growths[0].clone();
    let way = d.get::<Ways>(attacks::WAYS_KEY).unwrap().get(&bed.way).unwrap().clone();
    let origin = d.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").places[&way.zone];
    (s, bed, way, origin)
}

/// Stand at `from` and look at the point `p`, both in the place's own metres.
fn stand(s: &mut Session, origin: Vec3, from: (f32, f32), p: Vec3) {
    let from = origin + Vec3::new(from.0, s.state.controller.eye_height(), from.1);
    let d = origin + p - from;
    let eye = s.state.home_frame().to_render(from);
    say(s, &format!("{{\"cam\":\"{},{},{},{},{}\"}}", eye.x, eye.y + 0.02, eye.z, d.x.atan2(-d.z), d.y.atan2(Vec2::new(d.x, d.z).length())));
    s.step_for(0.5);
}

fn offered(s: &Session) -> String {
    s.state.gui_state.world.attack_job.as_ref().map(|j| j.what.clone()).unwrap_or_default()
}

fn press(s: &mut Session, seconds: f64) {
    assert!(crate::engine::attack_jobs::activate(&mut s.state), "{:?}", offered(s));
    s.step_for(seconds);
}

fn card(s: &Session) -> GrowthView {
    s.state.gui_state.world.attack.as_ref().expect("it has a card").growth.clone().expect("of its own")
}

fn change(s: &Session, f: impl FnOnce(&mut Growth)) {
    attacks::with(&s.state.data_store, |a| f(a.now.as_mut().unwrap().growth.as_mut().unwrap()));
}

/// THE YARD IS RID OF IT BY HAND, aboard, with nothing but the Use key: the card says how damp it is and how many patches there are, a ring
/// stands at the crate that leaks, the drier is switched on inside, and once it is dry a patch is wiped away. Before that the person is told
/// that it would come back.
///
/// RED 2026-12-23 with no word that it comes back.
#[test]
fn the_yard_is_rid_of_it_by_hand() {
    let (mut s, bed, way, origin) = aboard();
    let view = s.state.gui_state.world.attack.clone().expect("it has a card");
    assert_eq!((view.place.as_str(), card(&s).patches, card(&s).damp, card(&s).grows), ("the mall's service yard", 1, 85, true));
    assert!(s.state.gui_state.world.target_markers.iter().any(|(says, ..)| *says == view.place), "{:?}", s.state.gui_state.world.target_markers);
    change(&s, |g| g.patches[0].size = 1.0);
    let first = Vec3::new(bed.first.0, 0.2, bed.first.1);
    let beside = (bed.first.0 - 1.1, bed.first.1);
    stand(&mut s, origin, beside, first);
    let job = s.state.gui_state.world.attack_job.clone().expect("there is something to do at it");
    assert_eq!((job.what.as_str(), job.why.as_str()), ("Wipe it away", t("attack.growth.too_damp")));

    let drier = s.state.data_store.get::<Scares>(attack_scares::KEY).unwrap().scares.iter().find(|s| s.damp < 0.0).unwrap().clone();
    stand(&mut s, origin, drier.stand, Vec3::new(drier.switch.0, 1.35, drier.switch.1));
    assert_eq!(offered(&s), "Switch on the drier");
    press(&mut s, 3.0);
    assert!(card(&s).drier.is_some_and(|(left_s, powered)| powered && left_s > 100.0), "{:?}", card(&s));
    assert!(s.state.gui_state.world.attack.as_ref().unwrap().scare.is_some());

    change(&s, |g| {
        (g.damp, g.wet) = (0.45, false);
        g.patches[0].size = 1.0;
    });
    stand(&mut s, origin, beside, first);
    assert!(!card(&s).grows);
    let job = s.state.gui_state.world.attack_job.clone().unwrap();
    assert_eq!((job.what.as_str(), job.why.as_str()), ("Wipe it away", t("attack.job.mould_clear_why")));
    press(&mut s, 5.5);
    assert_eq!(attacks::with(&s.state.data_store, |a| (a.now.is_none(), a.last)), Some((true, Some(Outcome::Cleared))));
    assert!(s.state.gui_state.world.attack.is_none() && s.state.gui_state.world.out_of_use.is_empty());
    let _ = way;
}

/// WITH FIGHTING ON REALISTIC THE TAP IS THERE TO BE SHUT, on the crate that leaks, and what is worn is put on first.
#[test]
fn the_tap_is_shut_by_hand() {
    let (mut s, bed, ..) = aboard();
    let origin = aboard_at(&s);
    say(&mut s, r#"{"gameplay":"fighting=realistic"}"#);
    s.step_for(0.2);
    let tap = Vec3::new(bed.wet.0, bed.wet.1, bed.wet.2);
    change(&s, |g| g.patches[0].size = 0.5);
    stand(&mut s, origin, bed.stand, tap);
    assert_eq!((offered(&s).as_str(), card(&s).water), ("Shut off the water", Some(65)));
    press(&mut s, 6.5);
    assert_eq!(card(&s).water, None);
    stand(&mut s, origin, (bed.first.0 - 1.1, bed.first.1), Vec3::new(bed.first.0, 0.2, bed.first.1));
    assert_eq!(offered(&s), "Put on gloves, goggles and a mask");
}

fn aboard_at(s: &Session) -> Vec3 {
    under(&s.state, |_, _, _, _, _, origin| Some(origin)).expect("it is there")
}

/// THE GOODS DOOR KEEPS IT OUT OF THE MARKET, in the ship's own yard with its own walls: two minutes of the kind that is after what is in
/// there, close to the door, and no patch in a wall, in a crate or past the door. Once some of it is inside, the tills there are shut and the
/// map says so; nowhere else are they.
///
/// RED 2026-12-23 with each of: the tills stay open; into the market by the wall; not on the map.
#[test]
fn the_goods_door_keeps_it_out() {
    let (mut s, bed, way, origin) = aboard();
    let section = way.section.clone().expect("there is a market behind it");
    attacks::with(&s.state.data_store, |a| {
        let kind = a.now.as_mut().unwrap().kind.as_mut().unwrap();
        kind.grows = kind.grows.map(|g| humanity_systems::species::Grow { every_s: 3.0, reach_m: 1.3, seeks: 0.7, damp: 0.55, ..g });
        a.ask = Some(Ask::Next);
    });
    change(&s, |g| {
        g.patches[0].size = 1.0;
        g.patches[0].at = Vec2::from(way.outside);
    });
    for _ in 0..24 {
        s.step_for(5.0);
        let g = attacks::with(&s.state.data_store, |a| a.now.as_ref().unwrap().growth.clone().unwrap()).unwrap();
        assert!(!g.is_in(&section) && g.patches.iter().all(|p| p.at.x >= bed.from.0 && p.at.x <= bed.to.0), "{g:?}");
        // The crates of salvage: 1 m wide, 6.4 m apart.
        let in_a_crate = |p: Vec2| (p.x - 66.0).abs() < 0.45 && ((p.y - 4.0) / 6.4 - ((p.y - 4.0) / 6.4).round()).abs() * 6.4 < 0.45;
        assert!(!g.patches.iter().any(|p| in_a_crate(p.at)), "{g:?}");
    }
    let till = origin + Vec3::new(50.5, 0.9, 36.3);
    assert!(card(&s).patches > 5 && card(&s).got_in.is_none() && closed_at(&s.state, till).is_none(), "{:?}", card(&s));
    assert_eq!(s.state.gui_state.world.out_of_use.len(), 1, "the yard is on the map");
    change(&s, |g| g.patches[0].at = Vec2::from(section.middle));
    s.step_for(0.2);
    assert_eq!(card(&s).got_in.as_deref(), Some("the provisions market"));
    assert!(closed_at(&s.state, till).is_some() && closed_at(&s.state, origin + Vec3::new(34.0, 0.9, 36.3)).is_none());
    assert_eq!(s.state.gui_state.world.out_of_use.len(), 2);
}

/// WHERE IT STARTS IS IN THE SHIP: the tap on a crate of the yard, a person's place before it on the floor and clear of the goods door, whose
/// own reach would open it, and the drier over the yard.
///
/// RED 2026-12-23 with the tap is on another crate.
#[test]
fn where_it_starts_is_in_the_ship() {
    let read = |f: &str| std::fs::read(data().join(f)).unwrap_or_else(|e| panic!("data/{f}: {e}"));
    let ways = Ways::from_ron(&read(attacks::WAYS_FILE)).unwrap();
    for b in Growths::from_ron(&read(growth::FILE)).unwrap().growths {
        let way = ways.get(&b.way).unwrap();
        let (tap, stand, door) = (Vec2::new(b.wet.0, b.wet.2), Vec2::from(b.stand), Vec2::from(way.door));
        assert!(((b.wet.2 - 4.0) / 6.4).fract() < 0.01 && (b.wet.0 - 65.5).abs() < 0.05, "{}: the tap is on no crate", b.id);
        assert!(tap.distance(stand) < REACH_M * 0.6 && stand.distance(door) > 2.6 + 0.6, "{}: {} m from the door", b.id, stand.distance(door));
        assert!(Vec2::from(b.first).distance(stand) < 1.5 && b.from.0 >= way.door.0, "{}", b.id);
    }
}

/// A PATCH LOOKS LIKE WHAT IT IS: no wider than one lies from the next, low, never round, every face of it upward, in its own colour with its
/// rim where it ends; with hairs as long as its kind has, or none. Each of the shapes is another one, and none is dear to draw.
///
/// RED 2026-12-23 with each of: the handle never turns; faces that look down.
#[test]
fn a_patch_looks_like_what_it_is() {
    let parts = Parts::load(&data()).expect("the parts read");
    let mut looks = std::collections::BTreeMap::new();
    for code in 0..200 {
        let k = parts.make("fungus_like", code).unwrap();
        looks.insert(k.part("looks").unwrap().to_string(), (k.tint, k.grows.unwrap().mat));
    }
    assert!(looks.len() >= 5, "{looks:?}");
    let mut bare = 0;
    for (name, (colour, mat)) in &looks {
        let mut widths = Vec::new();
        for shape in 0..SHAPES as u64 {
            let b = patch_mesh(shape, *colour, mat);
            let at: Vec<Vec3> = b.vertices.iter().map(|v| Vec3::from_array(v.position)).collect();
            let wide = at.iter().map(|p| Vec2::new(p.x, p.z).length()).fold(0.0, f32::max);
            let high = at.iter().map(|p| p.y).fold(0.0, f32::max);
            assert!((0.45..1.0).contains(&wide), "{name}: {wide} m wide");
            assert!(high <= mat.lump_m + mat.hair_m * 1.2 + 0.004 && high > 0.003, "{name}: {high} m high");
            assert!(b.indices.len() / 3 < 2600, "{name}: {} triangles", b.indices.len() / 3);
            // The mat itself: what comes before the hairs.
            let faces = 40 + 10 * 80;
            for f in b.indices.chunks(3).take(faces) {
                let [a, b, c] = [f[0], f[1], f[2]].map(|i| at[i as usize]);
                assert!((b - a).cross(c - a).y > 0.0, "{name}: a face of it looks down");
            }
            assert_eq!(b.indices.len() / 3 > faces, mat.hair_m > 0.0, "{name}: its hairs");
            widths.push(wide);
        }
        bare += usize::from(mat.hair_m == 0.0);
        assert!(widths.windows(2).all(|w| (w[0] - w[1]).abs() > 1e-4), "{name}: {widths:?}");
    }
    assert!(bare > 0 && bare < looks.len());
    // The handle of the tap says whether it is open.
    let handle = |open: bool| tap_pieces(Vec3::ZERO, -1.0, open).find(|(.., handle)| *handle).unwrap().1;
    assert!(handle(true).x > handle(true).z && handle(false).x < handle(false).z);
}
