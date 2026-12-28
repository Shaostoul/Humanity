//! The relay's own list of who is let into whose home (home_doors.rs), on the shipped ship.
use super::*;
use crate::relay::handlers::move_check::{JoinKind, Verdict, NOT_LET_IN, VISIT_OVER};
use humanity_core::build_permission::PermitMay;

const ANNS: &str = "r0-32-0";
const BOS: &str = "r0-30-0";

fn permit(plot: &str, serial: &str) -> Permit {
    Permit { issuer: "a11ce0".into(), aud: "relay.example".into(), plot: plot.into(), grantee: "did:hum:bo".into(), may: PermitMay::ComeIn, serial: serial.into(), expiry: u64::MAX, sig: String::new() }
}

/// The middle of home `id`'s plot, at eye height.
fn garden(world: &GameWorld, id: &str) -> Vec3 {
    let p = world.ship_plots.plot(id).unwrap_or_else(|| panic!("the ship has {id}"));
    Vec3::from(p.origin) + Vec3::new(p.size.0 * 0.5, 1.7, p.size.2 * 0.5)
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
        let inside = garden(&world, &h.id);
        let out = Vec3::from(world.ground().outside_of(&h.id, inside));
        assert!(world.ground().home_at(inside, false).is_some_and(|p| p.id == h.id), "{} is found by its middle", h.id);
        assert!(world.ground().home_at(out, true).is_none(), "outside {} is {out}, in {:?}", h.id, world.ground().home_at(out, true).map(|p| &p.id));
        let far = (inside.x - out.x).abs() + (inside.z - out.z).abs();
        assert!(far < 64.0, "outside {} is {far} m from its middle", h.id);
    }
}

/// A step into somebody's home is taken from a guest whose permit the relay has checked, and from nobody else;
/// at home, and in a park, nobody is asked.
#[test]
fn a_stranger_stays_at_the_gate_and_a_guest_walks_in() {
    let mut world = GameWorld::new();
    let mid = garden(&world, ANNS);
    let gate = Vec3::from(world.ground().outside_of(ANNS, mid));
    let into = gate + (mid - gate).normalize() * 12.0;
    let bo = bo_at(&mut world, gate);
    assert!(world.ground().home_at(into, false).is_some_and(|h| h.id == ANNS), "12 m from the street is in the garden");

    let (v, told) = step(&mut world, bo, into, 0);
    assert_eq!(v, Verdict::Correct { reason: NOT_LET_IN });
    let told = told.expect("they are told");
    assert_eq!((told["position"].clone(), told["seq"].clone()), (serde_json::json!(gate.to_array()), serde_json::json!(1)), "where they stood, outside");
    assert_eq!(stands(&world, bo), gate);

    let now = relay_now_s();
    world.home_doors.change().lets_in(bo, &permit("r0-34-0", "5e"), now);
    assert!(world.shut_home(bo, into, false, now).is_some(), "a permit for another home opens nothing here");
    world.home_doors.change().lets_in(bo, &permit(ANNS, "5e"), now);
    assert_eq!(step(&mut world, bo, into, 1).0, Verdict::Accept, "let in");
    assert_eq!(stands(&world, bo), into);

    let own = garden(&world, BOS);
    assert_eq!(world.shut_home(bo, own, false, now), None, "at home");
    let park = world.ship_plots.plots.iter().find(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_some()).expect("a park").id.clone();
    assert_eq!(world.shut_home(bo, garden(&world, &park), false, now), None, "in a park");
    world.despawn_player("b0b0");
    assert!(world.home_doors.now().let_in.is_empty(), "nobody is remembered once they have left the world");
}

/// When a permit stops, whoever it let in walks about and out for a minute, cannot come in again, and is then
/// stood on the street, whatever their game sends. A newer permit for the same home is not touched by it.
#[test]
fn a_visit_ends_a_minute_after_its_permit() {
    let mut world = GameWorld::new();
    let mid = garden(&world, ANNS);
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
    let over = garden(&world, ANNS) + Vec3::Y * 6.0;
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
    let mid = garden(&world, ANNS);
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
    let mid = garden(&world, ANNS);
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
