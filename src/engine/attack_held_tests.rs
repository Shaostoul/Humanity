//! A part of the ship that is theirs, aboard the shipped ship (engine/attack_held.rs).

use super::*;
use crate::engine::attacks::door_at;
use crate::engine::sim_verbs::Session;
use humanity_core::ecs::components::{Controllable, Health, Transform};
use humanity_systems::attack_jobs::Work;
use humanity_systems::attacks::{Ask, Attack, Outcome, Stage};
use humanity_systems::species::{self, Parts};

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn now<R>(s: &Session, f: impl FnOnce(&mut Attack) -> R) -> R {
    attacks::with(&s.state.data_store, |a| f(a.now.as_mut().expect("one is under way"))).unwrap()
}

fn ask(s: &mut Session, ask: Ask) {
    attacks::with(&s.state.data_store, |a| (a.ask, a.only) = (Some(ask), Some("yard_crate".into())));
    s.step_for(0.1);
}

/// Stand with the feet at `at` (home metres), facing `to`.
fn stand(s: &mut Session, at: Vec3, to: Vec3) {
    let eye = s.state.home_frame().to_render(at + Vec3::Y * s.state.controller.eye_height());
    let d = to - at;
    let (r, _) = s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{{\"cam\":\"{},{},{},{},0\"}}}}", eye.x, eye.y + 0.02, eye.z, d.x.atan2(-d.z)));
    assert_eq!(r["ok"], true, "{r}");
    s.step_for(0.5);
}

/// What is offered where they stand.
fn offered(s: &Session) -> Option<String> {
    s.state.gui_state.world.attack_job.as_ref().map(|j| j.what.clone())
}

/// THE SHIPPED PART THEY CAN TAKE IS A ROOM OF THE SHIP: from wall to wall, every door in those walls is one of its doors or
/// one that the way in names, and where they keep to and build is open floor. Each that hangs in there for them is in that room,
/// its switch outside it by a wall.
#[test]
fn the_shipped_part_is_a_room_with_its_own_doors() {
    let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data(), Some("p1")).expect("the shipped ship assembles at p1");
    let rooms = humanity_ship::room_types::RoomTypeRegistry::load(&data()).room_bounds(&ship.generate_meshes().room_info);
    let panels = humanity_ship::door_panels::ship_panel_placements(&ship);
    let ways = Ways::from_ron(&std::fs::read(data().join(attacks::WAYS_FILE)).unwrap()).unwrap();
    let all = humanity_systems::attack_scares::Scares::from_ron(&std::fs::read(data().join(humanity_systems::attack_scares::FILE)).unwrap()).unwrap();
    let homes = humanity_ship::machines::MachineHome::load_file(&data().join("machines/ship.ron")).unwrap();
    let mut some = 0;
    for w in &ways.ways {
        let Some(s) = &w.section else { continue };
        some += 1;
        let zone = ship.zones.iter().find(|z| z.id == w.zone).expect("its zone");
        let origin = zone.origin_vec();
        let (from, to) = s.corners(origin);
        let of_it: Vec<_> = rooms.iter().filter(|r| r.min.y < origin.y + 1.0 && r.max.y > origin.y + 1.0 && r.max.x > from.x + 0.5 && r.min.x < to.x - 0.5 && r.max.z > from.y + 0.5 && r.min.z < to.y - 0.5).collect();
        let names: Vec<&str> = of_it.iter().map(|r| r.id.as_str()).collect();
        assert!(!of_it.is_empty() && of_it.iter().all(|r| r.min.x > from.x - 0.3 && r.max.x < to.x + 0.3 && r.min.z > from.y - 0.3 && r.max.z < to.y + 0.3), "more than it is in it: {names:?}");
        // The doors in its walls.
        let edge = |p: Vec3| {
            let (dx, dz) = ((p.x - from.x).abs().min((p.x - to.x).abs()), (p.z - from.y).abs().min((p.z - to.y).abs()));
            let (along_z, along_x) = (p.z > from.y - 0.3 && p.z < to.y + 0.3, p.x > from.x - 0.3 && p.x < to.x + 0.3);
            (p.y - origin.y).abs() < 1.0 && (dx < 0.4 && along_z || dz < 0.4 && along_x)
        };
        let known: Vec<Vec3> = s.doors.iter().chain([&w.door]).chain(&w.also_shut).map(|d| on_floor(origin, *d)).collect();
        for d in &known {
            assert!(panels.iter().any(|p| p.center.distance(*d) < 0.6), "{}: no door at {d}", w.id);
        }
        for p in panels.iter().filter(|p| !p.is_window && edge(p.center)) {
            assert!(known.iter().any(|d| p.center.distance(*d) < 0.6), "{}: a door at {} that nobody shuts", w.id, p.center - origin);
        }
        // Open floor: nothing that stands in the room reaches in.
        let posts: Vec<(f32, f32)> = w.watch.iter().flat_map(|w| w.posts.clone()).collect();
        for (at, r) in s.nests.iter().map(|n| (*n, NEST_R)).chain([(s.middle, 0.5)]).chain(posts.iter().map(|p| (*p, 0.3))) {
            for m in homes.all_instances().iter().filter(|m| m.zone == w.zone && m.offset.1 < 1.0) {
                let size = homes.catalog.get(&m.machine).map_or((0.0, 0.0, 0.0), |d| d.size);
                let (dx, dz) = ((m.offset.0 - at.0).abs(), (m.offset.2 - at.1).abs());
                let half = size.0.max(size.2) * 0.5;
                assert!(dx > half + r || dz > half + r, "{} stands at {at:?}", m.id);
            }
        }
        let near = s.nests.iter().flat_map(|a| s.nests.iter().map(move |b| (a.0 - b.0).hypot(a.1 - b.1))).filter(|d| *d > 0.0).fold(f32::MAX, f32::min);
        assert!(near > 2.0 * NEST_R, "one nest in another");
        // Whoever stands watch stands in there, and not on the way in, nor where they go.
        for p in &posts {
            let from = |q: (f32, f32)| (p.0 - q.0).hypot(p.1 - q.1);
            assert!(s.holds(Vec3::ZERO, Vec3::new(p.0, 0.0, p.1)) && from(w.goal) > 1.0 && from(w.inside) > 1.5 && (p.1 - w.door.1).abs() > 1.0, "{p:?}");
        }
        for scare in all.scares.iter().filter(|x| x.inside && x.way == w.id) {
            let (hangs, switch, stands) = (Vec3::new(scare.at.0, 0.0, scare.at.2), Vec3::new(scare.switch.0, 0.0, scare.switch.1), Vec3::new(scare.stand.0, 0.0, scare.stand.1));
            assert!(s.holds(Vec3::ZERO, hangs) && !s.holds(Vec3::ZERO, switch) && !s.holds(Vec3::ZERO, stands), "{}", scare.id);
            assert!(s.nests.iter().all(|n| Vec3::new(n.0, 0.0, n.1).distance(hangs) < scare.reach_m), "{} does not reach their nests", scare.id);
        }
    }
    assert!(some > 0, "no part of the ship can be taken");
}

/// THE MARKET LOST AND TAKEN BACK ABOARD, by somebody who comes when they like. Those that came for a nest find it empty and keep
/// it: its lamps are out and red ones are lit at its doors, those are shut to whoever walks up, nothing is sold there and the map
/// says so. Nobody away from it has a card on their screen. At its door a person can open it for a moment and nobody comes out
/// after them, and at the switch beside it they are offered the horn in there. With them gone there is a nest to clean away, and
/// then all is as it was.
///
/// RED 2026-12-23 with the lamps stay on.
#[test]
fn the_market_is_lost_and_taken_back_aboard() {
    let mut s = Session::boot(&data()).expect("the homestead entered with no GPU");
    s.step_for(0.5);
    // Or the watch would have to be beaten first.
    attacks::unwatched(&mut s.state.data_store);
    ask(&mut s, Ask::Start);
    let ways = s.state.data_store.get::<Ways>(attacks::WAYS_KEY).unwrap().clone();
    let ground = s.state.data_store.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").clone();
    let way = ways.get(&now(&s, |n| n.way.clone())).unwrap().clone();
    let section = way.section.clone().expect("the shipped way in has one");
    let at = |p: (f32, f32)| ground.at(&way, p).unwrap();
    let kind = {
        let parts = s.state.data_store.get::<Parts>(species::KEY).expect("they are read");
        (0..500).filter_map(|c| parts.make("animal_like", c)).find(|k| k.stays && k.dreads.as_deref() != Some("horn") && k.leader.is_none()).expect("some come for a nest")
    };
    now(&s, |n| (n.kind, n.count) = (Some(kind), 2));
    for (_, (h, _)) in s.state.game_world.world.query_mut::<(hecs::Entity, (&mut Health, &Controllable))>() {
        (h.current, h.max) = (1e6, 1e6);
    }

    // They come in, and nobody is there.
    for stage in [Stage::Approach, Stage::Breach, Stage::Inside] {
        ask(&mut s, Ask::Next);
        assert_eq!(now(&s, |n| n.stage), stage);
    }
    let bodies = |s: &Session| now(s, |n| n.bodies.iter().map(|b| Vec3::from_array(b.at)).collect::<Vec<_>>());
    let origin = ground.places[&way.zone];
    let mut t = 0.0;
    while !bodies(&s).iter().any(|b| section.holds(origin, *b)) {
        s.step_for(0.25);
        t += 0.25;
        assert!(t < 60.0, "they never get in: {:?}", bodies(&s));
    }
    assert!(dark(&s.state).is_empty() && lamp_doors(&s.state).is_empty() && at_theirs(&s.state, at(section.middle)).is_none());
    ask(&mut s, Ask::Next);
    assert_eq!(now(&s, |n| (n.stage, n.lost)), (Stage::Held, true));
    // What it looks like, from home.
    s.step_for(1.0);
    assert_eq!(s.state.gui_state.world.attack, None, "whoever is at home has no card of it");
    let out = s.state.gui_state.world.out_of_use.clone();
    assert!(out.len() == 1 && out[0].theirs && out[0].says == "Lost for now", "{out:?}");
    let lamps: Vec<Vec3> = section.nests.iter().map(|n| at(*n) + Vec3::Y * 2.7).collect();
    let dark_now = dark(&s.state);
    assert!(lamps.iter().all(|l| is_out(&dark_now, *l)) && !is_out(&dark_now, at(way.seats[0]) + Vec3::Y * 2.7) && !is_out(&dark_now, lamps[0] + Vec3::Y * 4.0));
    let red = crate::engine::attacks::lamps(&s.state);
    assert_eq!(red.len(), 2 * section.doors.len(), "a lamp on both sides of each door");
    let till = at((41.0, 46.5));
    let closed = closed_at(&s.state, till).expect("nothing is sold there");
    assert!(closed.contains("the provisions market") && !closed.contains("{{"), "{closed}");
    assert_eq!(closed_at(&s.state, at(way.seats[0])), None, "the food hall is open");

    // At its door from the arcade: shut, and it can be opened for a moment.
    let door = at(section.doors[1]);
    let panel = door_at(&s.state, door).expect("a door is there");
    stand(&mut s, at((36.6, section.doors[1].1)), door);
    s.step_for(1.0);
    assert!(s.state.door_panels[panel].1 < 0.02, "it opens to whoever walks up: {}", s.state.door_panels[panel].1);
    let card = s.state.gui_state.world.attack.clone().expect("at its door they are told");
    assert!(card.stage == Stage::Held && card.place == "the provisions market", "{card:?}");
    assert!(s.state.gui_state.world.target_markers.iter().any(|m| m.0 == "Lost for now: the provisions market"), "{:?}", s.state.gui_state.world.target_markers);
    assert_eq!(offered(&s).as_deref(), Some("Open the door"));
    assert!(crate::engine::attack_jobs::activate(&mut s.state));
    s.step_for(3.0);
    assert!(s.state.door_panels[panel].1 > 0.9, "it is open: {}", s.state.door_panels[panel].1);
    let mut far = f32::MAX;
    for _ in 0..40 {
        s.step_for(0.25);
        far = bodies(&s).iter().map(|b| b.x).fold(far, f32::min);
    }
    assert!(far > at(section.from).x - 1.1, "one came out to {far}");
    assert!(s.state.door_panels[panel].1 < 0.02 && now(&s, |n| n.stage) == Stage::Held, "and shut again");

    // At the horn's switch beside it, which works the one in there.
    let horn = {
        let all = s.state.data_store.get::<humanity_systems::attack_scares::Scares>(humanity_systems::attack_scares::KEY).unwrap();
        now(&s, |n| all.here(n, "horn").cloned()).expect("one hangs in there")
    };
    assert!(horn.inside);
    stand(&mut s, at(horn.stand), at(horn.switch));
    assert_eq!(offered(&s).as_deref(), Some("Sound the horn"));

    // One nest, and then they are gone.
    let mut t = 0.0;
    while now(&s, |n| n.nest_s) <= 0.0 {
        s.step_for(0.25);
        t += 0.25;
        assert!(t < 60.0, "they never get to where they would nest: {:?}", bodies(&s));
    }
    now(&s, |n| n.nest_s = section.nest_s);
    s.step_for(0.1);
    let nests = |s: &Session| attacks::with(&s.state.data_store, |a| a.nests.len()).unwrap();
    assert_eq!(nests(&s), 1);
    let mut drawn = Vec::new();
    push(&mut s.state, &mut drawn);
    assert!(drawn.is_empty(), "nothing to draw on without a graphics card");
    for e in now(&s, |n| n.bodies.iter().filter_map(|b| b.entity).collect::<Vec<_>>()) {
        s.state.game_world.world.get::<&mut Health>(e).unwrap().current = 0.0;
    }
    s.step_for(1.0);
    assert_eq!(attacks::with(&s.state.data_store, |a| (a.now.is_none(), a.last)).unwrap(), (true, Some(Outcome::TakenBack)));
    let out = s.state.gui_state.world.out_of_use.clone();
    assert!(out.len() == 1 && !out[0].theirs && out[0].says == "Nests to clean away: 1", "{out:?}");
    assert!(closed_at(&s.state, till).is_some_and(|w| w.contains("nest")) && lamp_doors(&s.state).is_empty() && !dark(&s.state).is_empty());

    // Cleaned away, by one press in the mode a new player gets.
    let nest = at(section.nests[0]);
    stand(&mut s, nest - Vec3::X * 1.4, nest);
    assert!(s.state.gui_state.world.target_markers.iter().any(|m| m.0 == "Nest"), "{:?}", s.state.gui_state.world.target_markers);
    assert_eq!(offered(&s).as_deref(), Some("Clean the nest away"));
    assert!(crate::engine::attack_jobs::activate(&mut s.state));
    s.step_for(1.0);
    assert!(attacks::with(&s.state.data_store, |a| matches!(&a.part(humanity_systems::attacks::ME).work, Some(Work { at: Target::Nest(..), .. }))).unwrap());
    s.step_for(12.0);
    assert_eq!((nests(&s), dark(&s.state).len(), closed_at(&s.state, till), offered(&s)), (0, 0, None, None));
    assert!(s.state.gui_state.world.out_of_use.is_empty());
    s.finish();
}

/// THE WATCH OF THE MARKET, ABOARD: four people are drawn at their posts for whoever comes in there, and none for somebody at home. They
/// strike down what gets in, with the card saying how many of them stand. One who is hurt walks out by the market's own door to
/// the food hall, which opens for them, and is one of the hurt there in the end.
///
/// RED 2026-12-23 with each of: the card forgets them; no door opens for them.
#[test]
fn the_watch_of_the_market_stands_fights_and_is_seen_to() {
    let mut s = Session::boot(&data()).expect("the homestead entered with no GPU");
    s.step_for(0.5);
    let seen = |s: &Session| humanity_systems::attack_watch::seen(&s.state.game_world.world);
    assert!(seen(&s).is_empty(), "nobody is near");
    let ways = s.state.data_store.get::<Ways>(attacks::WAYS_KEY).unwrap().clone();
    let ground = s.state.data_store.get::<AttackGround>(AttackGround::KEY).expect("a solo world has attacks").clone();
    let way = ways.get("mall_goods_door").unwrap().clone();
    let at = |p: (f32, f32)| ground.at(&way, p).unwrap();
    let theirs = way.watch.clone().expect("the market has a watch");
    // Somebody in the arcade, who sees them through the glass.
    stand(&mut s, at((33.0, 36.0)), at((50.0, 40.0)));
    assert_eq!(seen(&s).len(), theirs.posts.len());
    let figures = |s: &Session| crate::engine::animation::drawn(&s.state);
    let names: Vec<String> = seen(&s).into_keys().collect();
    let drawn = figures(&s);
    for n in &names {
        assert_eq!(drawn.iter().filter(|k| **k == crate::engine::animation::named_key(n)).count(), 1, "{n}");
    }

    ask(&mut s, Ask::Start);
    let mut kind = {
        let parts = s.state.data_store.get::<Parts>(species::KEY).expect("they are read");
        (0..500).filter_map(|c| parts.make("animal_like", c)).find(|k| !k.stays && k.leader.is_none()).expect("some come for food")
    };
    (kind.health, kind.strikes.blow) = (3000.0, 0.1);
    now(&s, |n| (n.kind, n.count) = (Some(kind), 1));
    ask(&mut s, Ask::Next);
    assert_eq!(now(&s, |n| (n.stage, n.braced > 0.0)), (Stage::Approach, true), "they have braced it");
    for _ in 0..2 {
        ask(&mut s, Ask::Next);
    }
    assert_eq!(now(&s, |n| n.stage), Stage::Inside);
    let card = s.state.gui_state.world.attack.clone().expect("whoever is aboard has it");
    assert_eq!(card.watch, Some((4, 4)));
    let left = |s: &Session| now(s, |n| n.bodies[0].health / n.bodies[0].whole);
    // It has walked as far as the door: how long that takes is its kind's.
    let it = now(&s, |n| n.bodies[0].entity).expect("in the world");
    s.state.game_world.world.get::<&mut Transform>(it).unwrap().position = at(way.outside);
    let mut t = 0.0;
    while left(&s) > 0.98 {
        s.step_for(0.25);
        t += 0.25;
        assert!(t < 20.0, "nobody strikes it: {:?} {:?}", now(&s, |n| (n.stage, n.bodies.clone())), seen(&s));
    }

    // One of them can take no more.
    let of = |s: &Session, i: usize| attacks::with(&s.state.data_store, |a| a.watch[i].clone()).unwrap();
    let hurt = of(&s, 0);
    s.state.game_world.world.get::<&mut Health>(hurt.entity.expect("in the world")).unwrap().current = 0.0;
    s.step_for(0.3);
    assert_eq!(s.state.gui_state.world.attack.as_ref().and_then(|c| c.watch), Some((3, 4)));
    let mut t = 0.3;
    while of(&s, 0).away != humanity_systems::attack_watch::Away::Hurt {
        s.step_for(0.25);
        t += 0.25;
        assert!(t < 45.0, "{:?}", of(&s, 0));
    }
    println!("the walk to the seats took {t:.1} s");
    assert!(t < 39.0, "they had to be carried: something is in their way");
    s.step_for(0.2);
    assert!(!seen(&s).contains_key(&hurt.name));
    assert!(crate::engine::attack_jobs::the_hurt(&s.state).iter().any(|(name, says, _)| *name == hurt.name && says.is_some()));
    // The seats themselves are not drawn without a graphics card, so nor is anybody on one.
    assert!(figures(&s).iter().filter(|k| **k == crate::engine::animation::named_key(&hurt.name)).count() <= 1, "one person, in one place");
    s.finish();
}

/// A NEST IS A HEAP WITH A HOLLOW AND EGGS IN IT: it lies on the floor, no wider than the room that is left for it and no higher
/// than a knee, every face of it has a size and a direction, and no two spots have the same one.
#[test]
fn a_nest_is_a_heap_with_a_hollow() {
    let points = |b: &PlantMeshBuilder| b.vertices.iter().map(|v| Vec3::from_array(v.position)).collect::<Vec<_>>();
    for seed in 0..3 {
        let b = nest_mesh(seed);
        let all = points(&b);
        assert!(b.indices.len() % 3 == 0 && (2000..16000).contains(&(b.indices.len() / 3)), "{} faces", b.indices.len() / 3);
        assert!(all.iter().all(|p| p.is_finite() && (-0.001..0.6).contains(&p.y) && p.x.hypot(p.z) < NEST_R + 0.06), "seed {seed}");
        assert!(b.vertices.iter().all(|v| (Vec3::from_array(v.normal).length() - 1.0).abs() < 0.01), "seed {seed}: a face with no direction");
        // Eggs stand up out of the hollow, and nothing else is in the middle of it.
        let within = |r: f32| all.iter().filter(|p| p.x.hypot(p.z) < r).map(|p| p.y).fold(0.0, f32::max);
        assert!(within(0.30) > heap(0.0) + 0.15 && heap(0.0) < heap(RIM_R) - 0.15, "seed {seed}: {}", within(0.30));
    }
    assert_ne!(points(&nest_mesh(0)), points(&nest_mesh(1)));
}

/// ON REALISTIC A NEST IS GONE FROM SIGHT ONCE IT IS IN THE BAG, and not before: the floor and the hands are still to do.
///
/// RED 2026-12-23 with bagged and still there.
#[test]
fn a_nest_is_gone_from_sight_once_it_is_bagged() {
    use humanity_systems::attack_jobs::Fighting;
    let jobs = Jobs::from_ron(&std::fs::read(data().join(attack_jobs::FILE)).unwrap()).unwrap();
    let steps: Vec<&str> = jobs.cleaning(Fighting::Realistic).map(|j| j.id.as_str()).collect();
    let bag = steps.iter().position(|j| *j == "nest_bag").expect("a step that bags it") as u32;
    assert!(bag > 0 && (bag as usize) < steps.len() - 1, "{steps:?}");
    for done in 0..steps.len() as u32 {
        assert_eq!(still_there(&jobs, Fighting::Realistic, done), done <= bag, "{done} of {steps:?} done");
    }
}
