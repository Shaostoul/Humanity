//! The relay's own list of who is let into whose home (home_doors.rs), on the shipped ship.
use super::*;
use crate::relay::handlers::move_check::{JoinKind, Verdict, NOT_LET_IN, VISIT_OVER};
use humanity_core::build_permission::PermitMay;

const ANNS: &str = "r0-32-0";
const BOS: &str = "r0-30-0";

fn permit(plot: &str, serial: &str) -> Permit {
    Permit { issuer: "a11ce0".into(), aud: "relay.example".into(), plot: plot.into(), grantee: "did:hum:bo".into(), may: PermitMay::ComeIn, serial: serial.into(), expiry: u64::MAX, sig: String::new() }
}

/// In the house of home `id`, at eye height.
fn room(world: &GameWorld, id: &str) -> Vec3 {
    world.spots(id).room
}

/// Bo, who lives at `BOS`, in the shared world at `at`.
fn bo_at(world: &mut GameWorld, at: Vec3) -> u64 {
    let bo = world.spawn_player("b0b0", at.to_array());
    let home = world.ship_plots.plot(BOS).cloned();
    world.set_home_plot(bo, home.as_ref());
    world.moves_on_join(bo, JoinKind::Fresh);
    bo
}

fn step(world: &mut GameWorld, who: u64, to: Vec3, applied: u64) -> (Verdict, Option<serde_json::Value>) {
    let judged = world.judge_move(who, to.to_array(), &serde_json::json!({ "correction": applied }));
    if judged.0 == Verdict::Accept {
        world.update_position(who, to.to_array(), [0.0, 0.0, 0.0, 1.0]);
    }
    judged
}

fn stands(world: &GameWorld, who: u64) -> Vec3 {
    Vec3::from(world.entities[&who].position)
}

/// Every home of the ship has a stretch of street to be stood on, outside it, and that is in nobody's home.
#[test]
fn everybody_stood_outside_a_home_is_outside_every_home() {
    let world = GameWorld::new();
    let homes: Vec<&PlotArrival> = world.ship_plots.plots.iter().filter(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none()).collect();
    assert!(homes.len() > 20, "the ship has homes: {}", homes.len());
    for h in homes.iter().step_by((homes.len() / 300).max(1)) {
        let inside = room(&world, &h.id);
        let out = Vec3::from(world.ground().outside_of(&h.id, inside));
        assert!(world.ground().home_at(inside, false).is_some_and(|(p, in_it)| p.id == h.id && in_it), "{} is found by its house", h.id);
        assert!(world.ground().home_at(out, true).is_none(), "outside {} is {out}, in {:?}", h.id, world.ground().home_at(out, true).map(|(p, _)| &p.id));
        let far = (inside.x - out.x).abs() + (inside.z - out.z).abs();
        assert!(far < 64.0, "outside {} is {far} m from its house", h.id);
    }
}

/// A garden is everybody's to walk through (the operator, 2026-12-31: "I can't hop fences. At this point they mostly just seem like a
/// waste on a ship where everyone is united in peaceful harmony."). A step into somebody's house is taken from a guest whose permit the
/// relay has checked, and from nobody else; at home, and in a park, nobody is asked.
#[test]
fn a_stranger_walks_through_the_garden_and_only_a_guest_goes_into_the_house() {
    let mut world = GameWorld::new();
    let Spots { garden, before, behind: into, .. } = world.spots(ANNS);
    let gate = Vec3::from(world.ground().outside_of(ANNS, garden));
    let bo = bo_at(&mut world, gate);
    let lawn = gate + (garden - gate).normalize() * 12.0;
    assert!(world.ground().home_at(lawn, false).is_some_and(|(h, in_it)| h.id == ANNS && !in_it), "12 m from the street is in the garden");
    assert_eq!(step(&mut world, bo, lawn, 0).0, Verdict::Accept);
    assert_eq!(stands(&world, bo), lawn);

    let mut world = GameWorld::new();
    let bo = bo_at(&mut world, before);
    let (v, told) = step(&mut world, bo, into, 0);
    assert_eq!(v, Verdict::Correct { reason: NOT_LET_IN });
    let told = told.expect("they are told");
    assert_eq!((told["position"].clone(), told["seq"].clone()), (serde_json::json!(before.to_array()), serde_json::json!(1)), "where they stood, before the house");
    assert_eq!(stands(&world, bo), before);

    let now = relay_now_s();
    world.home_doors.change().lets_in(bo, &permit("r0-34-0", "5e"), now);
    assert!(world.shut_home(bo, into, false, now).is_some(), "a permit for another home opens nothing here");
    world.home_doors.change().lets_in(bo, &permit(ANNS, "5e"), now);
    assert_eq!(step(&mut world, bo, into, 1).0, Verdict::Accept, "let in");
    assert_eq!(stands(&world, bo), into);

    let own = room(&world, BOS);
    assert_eq!(world.shut_home(bo, own, false, now), None, "at home");
    let park = world.ship_plots.plots.iter().find(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_some()).expect("a park").id.clone();
    let park = world.ship_plots.plot(&park).expect("the park");
    let middle = Vec3::from(park.origin) + Vec3::new(park.size.0 * 0.5, 1.7, park.size.2 * 0.5);
    assert_eq!(world.shut_home(bo, middle, false, now), None, "in a park");
    world.despawn_player("b0b0");
    assert!(world.home_doors.now().let_in.is_empty(), "nobody is remembered once they have left the world");
}

/// The rooms at the foot of a home's lift are its house too, 18 m under the deck, where the lowest floor's yard is everybody's (2027-01-01):
/// whoever walks in at the roller door without leave stays in the yard, and the household and its guests go in. Under a home turned half
/// round as well.
#[test]
fn a_stranger_stays_in_the_yard_before_a_homes_pod() {
    let pod = humanity_ship::ring_plots::HomePod::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("home_pod.ron");
    for turned in [false, true] {
        let mut world = GameWorld::new();
        let homes = world.ship_plots.plots.iter().filter(|p| p.turned == turned && p.id != BOS && humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none());
        let home = homes.min_by_key(|p| p.id != ANNS).expect("such a home").clone();
        // Its door is between 5.25 and 7.75 m along the wall at 7.9 m (data/ship/home_pod.ron).
        let at = |x: f32, z: f32| {
            let p = Vec3::new(pod.at.0 + x, 0.0, pod.at.2 + z);
            let p = if turned { Vec3::new(home.size.0 - p.x, 0.0, home.size.2 - p.z) } else { p };
            Vec3::from(home.origin) + Vec3::new(p.x, pod.at.1 + 1.7, p.z)
        };
        let (yard, into, lane) = (at(6.5, 9.2), at(6.5, 6.9), at(6.5, 14.0));
        assert!(world.ground().home_at(yard, false).is_none() && world.ground().home_at(lane, false).is_none(), "{}: the yard is everybody's", home.id);
        assert!(world.ground().home_at(into, false).is_some_and(|(h, in_it)| h.id == home.id && in_it), "{}: its pod is its house", home.id);
        let bo = bo_at(&mut world, yard);
        assert_eq!(step(&mut world, bo, into, 0).0, Verdict::Correct { reason: NOT_LET_IN }, "{}", home.id);
        assert_eq!(stands(&world, bo), yard, "where they stood, in the yard, not on the street above");
        world.home_doors.change().lets_in(bo, &permit(&home.id, "5e"), relay_now_s());
        assert_eq!(step(&mut world, bo, into, 1).0, Verdict::Accept, "{}: let in", home.id);
        // Over its walls the hall is 14 m high: nobody stands on its ceiling and looks in. And a visit that ends there ends in the yard.
        let over = into + Vec3::Y * 3.5;
        assert!(world.ground().home_at(over, false).is_some_and(|(h, in_it)| h.id == home.id && in_it), "{}: over its pod is its house too", home.id);
        assert!(world.ground().home_at(yard + Vec3::Y * 3.5, false).is_none(), "{}: over the yard is the yard", home.id);
        for from in [into, over] {
            let out = Vec3::from(world.ground().outside_of(&home.id, from));
            assert!(world.ground().home_at(out, false).is_none() && (out.y - yard.y).abs() < 0.1 && out.distance(into) < 5.0, "{}: out of the pod is {out}", home.id);
        }
    }
}

/// THE SERVER'S SHIP DECIDES WHO MAY GO IN, whatever a game shows (2027-01-02, `humanity_ship::same_ship`). Ships may differ in their walls
/// and doors and people still meet, so a game can show a doorway where the server's ship has a wall, or no wall at all. Whoever walks
/// through it into somebody's closed home stays outside: into its house and into the rooms under it alike.
///
/// Seen red 2027-01-02 with the server asking no home's list: the step was accepted.
#[test]
fn a_doorway_only_their_own_ship_shows_leads_into_no_closed_home() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut theirs = humanity_ship::ship_structure::ShipStructure::load_ship_file(&data).expect("the ship loads");
    let pod = theirs.pod.as_mut().expect("the rooms under a home");
    let at = pod.at;
    pod.body.walls.clear();
    let mut world = GameWorld::new();
    assert_eq!(theirs.ship_hash(), world.ship_plots.ship_hash, "they come in");
    assert!(humanity_ship::same_ship::built_otherwise(&theirs, &world.ship_plots.named()), "and are told of the walls");
    let home = world.ship_plots.plot(ANNS).expect("Ann's home").clone();
    let under = |x: f32, z: f32| Vec3::from(home.origin) + Vec3::new(at.0 + x, at.1 + 1.7, at.2 + z);
    let spots = world.spots(ANNS);
    // Far from either door: through the back of the house, and through the side wall of the rooms under it.
    for (from, into) in [(spots.before, spots.behind), (under(9.2, 4.0), under(6.9, 4.0))] {
        let bo = bo_at(&mut world, from);
        assert_eq!(step(&mut world, bo, into, 0).0, Verdict::Correct { reason: NOT_LET_IN }, "from {from} to {into}");
        assert!(world.ground().home_at(stands(&world, bo), false).is_none_or(|(_, in_it)| !in_it), "stands in it");
        world.despawn_player("b0b0");
    }
}

/// When a permit stops, whoever it let in walks about and out for a minute, cannot come in again, and is then
/// stood on the street, whatever their game sends. A newer permit for the same home is not touched by it.
#[test]
fn a_visit_ends_a_minute_after_its_permit() {
    let mut world = GameWorld::new();
    let mid = room(&world, ANNS);
    let bo = bo_at(&mut world, mid);
    // A tenth of a second past the minute: in floating point `now` plus 60 less `now` falls short of 60 for one `now` in
    // sixteen. Seen red 2026-12-25 on GitHub (run 51814201210) with the bare minute: "a minute later it is over".
    let over = LEAVE_S + 0.1;
    let (now, p) = (relay_now_s(), permit(ANNS, "01"));
    world.home_doors.change().lets_in(bo, &p, now);
    world.home_doors.change().stopped(bo, &permit(ANNS, "02"), now);
    assert_eq!(world.shut_home(bo, mid, false, now), None, "another permit's end changes nothing");

    world.home_doors.change().stopped(bo, &p, now);
    assert_eq!(world.shut_home(bo, mid, true, now + LEAVE_S - 1.0), None, "time to go");
    assert!(world.shut_home(bo, mid, false, now + 1.0).is_some(), "but not to come back in");
    assert!(world.shut_home(bo, mid, true, now + over).is_some(), "a minute later it is over");
    assert_eq!(step(&mut world, bo, mid + Vec3::X, 0).0, Verdict::Accept, "within the minute they walk about");

    let mut world = GameWorld::new();
    let bo = bo_at(&mut world, mid);
    world.home_doors.change().lets_in(bo, &p, now);
    world.home_doors.change().stopped(bo, &p, now - over);
    let (v, told) = step(&mut world, bo, mid + Vec3::X, 0);
    let gate = world.ground().outside_of(ANNS, mid);
    assert_eq!(v, Verdict::Correct { reason: VISIT_OVER });
    assert_eq!(told.expect("they are told")["position"], serde_json::json!(gate));
    assert_eq!(stands(&world, bo), Vec3::from(gate), "and stand there for everybody");
}

/// Whoever comes down into a home from over its roof is stood outside it: held up in the air they would only
/// fall in again, over and over.
#[test]
fn down_through_the_roof_ends_on_the_street() {
    let mut world = GameWorld::new();
    let over = room(&world, ANNS) + Vec3::Y * 6.0;
    let bo = bo_at(&mut world, over);
    assert_eq!(step(&mut world, bo, over + Vec3::X, 0).0, Verdict::Accept, "over the roofs is nobody's home");
    assert_eq!(step(&mut world, bo, over - Vec3::Y * 4.0, 0).0, Verdict::Correct { reason: NOT_LET_IN });
    assert_eq!(stands(&world, bo), Vec3::from(world.ground().outside_of(ANNS, over + Vec3::X)));
}

/// The relay reads again by itself whether a permit still works, so a game that never asks cannot stay: one
/// taken back, one that has run out, and one whose giver has moved away all stop.
#[test]
fn a_permit_taken_back_stops_though_nobody_asks() {
    let db = Storage::open_temp("home_doors");
    let mut world = GameWorld::new();
    let ship = world.ship_plots.ship_id.clone();
    let mid = room(&world, ANNS);
    let bo = bo_at(&mut world, mid);
    let held = |p: &Permit| db.claim_plot(&ship, &plot_owner_id(&p.issuer), &[ANNS, BOS], &[ANNS]).expect("the database answers");
    let (good, old) = (permit(ANNS, "00112233445566778899aabbccddeeff"), relay_now_s() - REREAD_S);
    assert_eq!(held(&good).as_deref(), Some(ANNS), "the giver holds it");
    let open = |world: &mut GameWorld, p: &Permit, read_s: f64| {
        world.home_doors.change().lets_in(bo, p, read_s);
        world.ground().reread_let_in(bo, mid.to_array(), &db);
        world.shut_home(bo, mid, false, relay_now_s()).is_none()
    };
    assert!(open(&mut world, &good, old), "it works");
    assert!(!open(&mut world, &Permit { expiry: 1, ..good.clone() }, old), "run out");
    assert!(!open(&mut world, &Permit { issuer: "e1e1e1".into(), ..good.clone() }, old), "its giver does not live there");
    db.withdraw_friend_cert(&good.issuer, &good.serial, 20_000).expect("the database answers");
    assert!(open(&mut world, &good, relay_now_s()), "read a moment ago: not yet read again");
    assert!(!open(&mut world, &good, old), "taken back");
}

/// EVERYTHING THAT LETS SOMEBODY IN IS READ AGAIN AT ONCE: Bo has a pass of Ann's and a permit for her home and she takes both back, so his
/// next step in finds the gate shut, not the one after it.
/// Seen red 2026-12-25 with one of the two a step: "assertion failed: !step(&mut world)".
#[test]
fn a_pass_and_a_permit_taken_back_stop_at_one_step() {
    let db = Storage::open_temp("home_doors_two");
    let mut world = GameWorld::new();
    let ship = world.ship_plots.ship_id.clone();
    let mid = room(&world, ANNS);
    let bo = bo_at(&mut world, mid);
    let (permit, pass) = (permit(ANNS, &"01".repeat(16)), "02".repeat(16));
    let ann = plot_owner_id(&permit.issuer);
    db.claim_plot(&ship, &ann, &[ANNS, BOS], &[ANNS]).expect("the database answers");
    db.set_home_guests(&ship, &ann, humanity_core::build_permission::HomeGuests::Friends).expect("the database answers");
    let step = |world: &mut GameWorld| {
        let long_ago = relay_now_s() - REREAD_S;
        world.home_doors.change().lets_in(bo, &permit, long_ago);
        world.home_doors.change().lets_friend_in(bo, ANNS, &permit.issuer, &pass, long_ago);
        world.ground().reread_let_in(bo, mid.to_array(), &db);
        world.shut_home(bo, mid, false, relay_now_s()).is_none()
    };
    assert!(step(&mut world), "both work");
    db.withdraw_friend_cert(&permit.issuer, &permit.serial, 20_000).expect("the database answers");
    assert!(step(&mut world), "the pass does");
    db.withdraw_friend_cert(&permit.issuer, &pass, 20_000).expect("the database answers");
    assert!(!step(&mut world));
}

/// FROM ONE STREET THROUGH TWO GARDENS TO THE NEXT: a stranger walks straight over Ann's ground and that of the home behind hers, and
/// nothing the server holds is in the way; the two houses are shut to them all along. Of the whole ring, every home has its garden.
#[test]
fn a_stranger_walks_from_street_to_street_through_two_gardens() {
    let mut world = GameWorld::new();
    let (ann, behind) = (world.ship_plots.plot(ANNS).cloned().expect("hers"), world.ship_plots.plot("r0-33-0").cloned().expect("the next column's"));
    let street = Vec3::from(world.ground().outside_of(ANNS, Vec3::from(ann.origin)));
    let bo = bo_at(&mut world, street);
    let now = relay_now_s();
    // Across both plots from street to street, a metre of it at a time: along the front of Ann's garden, and along her rooms.
    let (x0, x1) = (ann.origin.0.min(behind.origin.0) - 2.0, (ann.origin.0 + ann.size.0).max(behind.origin.0 + behind.size.0) + 2.0);
    assert!(((ann.origin.0 - behind.origin.0).abs() - ann.size.0).abs() < 0.01, "they stand back to back");
    let shut_at = |z: f32| (0..=((x1 - x0) * 2.0) as i32).filter(|i| world.shut_home(bo, Vec3::new(x0 + *i as f32 * 0.5, ann.origin.1 + 1.7, z), false, now).is_some()).count();
    // The two houses stand at opposite ends, for every other row is turned half round: the gardens lie side by side between them.
    let free: Vec<f32> = (4..(ann.size.2 * 2.0) as i32 - 3).map(|i| ann.origin.2 + i as f32 * 0.5).filter(|z| shut_at(*z) == 0).collect();
    assert!(free.len() >= 16, "nothing is in their way through the two gardens along {free:?}");
    assert!(shut_at(world.spots(ANNS).room.z) > 4, "the house is");
    for p in world.ship_plots.plots.iter().filter(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none()).step_by(97) {
        let at = world.spots(&p.id);
        assert!(p.id == BOS || world.shut_home(bo, at.room, false, now).is_some(), "{}: its house", p.id);
        assert_eq!(world.shut_home(bo, at.garden, false, now), None, "{}: its garden", p.id);
    }
}

/// WHOEVER WAS SHOWN OUT keeps off the garden too: they are put back at its edge, as they were at every home's before its garden was open.
#[test]
fn whoever_was_shown_out_keeps_off_the_garden_too() {
    let mut world = GameWorld::new();
    let garden = world.spots(ANNS).garden;
    let gate = Vec3::from(world.ground().outside_of(ANNS, garden));
    let bo = bo_at(&mut world, gate);
    world.home_doors.change().show_out("b0b0", &plot_owner_id("a11ce0"), ANNS, relay_now_s());
    assert_eq!(step(&mut world, bo, gate + (garden - gate).normalize() * 8.0, 0).0, Verdict::Correct { reason: NOT_LET_IN });
    assert_eq!(stands(&world, bo), gate);
}
