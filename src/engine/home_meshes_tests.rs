//! Tests of home_meshes.rs's pure parts: what an OPEN plot lights (ship homes increment 5b,
//! docs/design/ship-homes-increment-5b-plan.md section 3.7). Each was seen to fail before it
//! passed; the failure is in its comment.
//!
//! The tests of the storeys, the elevator and the acre's households (data/machines/home.ron and
//! home_solo.ron) read the frozen two-storey homestead (crates/humanity-ship/src/test_homes.rs):
//! until the seed ship and its homes were deleted on 2026-12-18 that was the shipped homestead,
//! and their "Seen red" lines were seen on it as shipped. Since then the shipped homestead is the
//! one-storey home on the ring, and a test of what ships reads `ship`.

use super::*;
use humanity_ship::ship_structure::OpenPlots;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The shipped ship with the home on `plot`.
fn ship(plot: &str) -> ShipStructure {
    ShipStructure::load_and_assemble_shipped(&data_dir(), Some(plot)).expect("the shipped ship assembles")
}

/// The two-storey homestead's world, the home on r0-32-0 at its origin (test_homes.rs).
fn two_storey() -> ShipStructure {
    humanity_ship::test_homes::two_storey_ship()
}

/// `plots` open, `lit` the one lit.
fn opened(mut s: ShipStructure, plots: &[&str], lit: Option<&str>) -> ShipStructure {
    s.open = OpenPlots { plots: plots.iter().map(|p| p.to_string()).collect(), lit: lit.map(str::to_string) };
    s
}

/// THE OPEN PLOT YOU STAND IN IS LIT, AND ON NOBODY'S METER (plan section 5, lane 1B; section 3.7's
/// table, "Light inside"). On a ship whose home is on r0-30-0, r0-32-0 open and lit: the room lights grow by
/// exactly the lights of r0-32-0's shipped design (every switched-on one, a strip as its segments), all
/// of them standing on r0-32-0, and the home's own lights are unchanged and first. The lighting meter
/// (`ShipStructure::lighting_watts`, what the house lighting consumer draws) reads the same: those
/// lights are no zone's. Open but not lit, lit but not open, and the home's own plot "lit" all
/// add nothing: a visited plot is lit only while its permit holder stands in it.
/// Seen red 2026-10-12 with the lights not added (`home_lights` dropping `open_plot_lights`):
/// "the lit open plot p1 adds 0 lights; its shipped design lights it with 49" failed.
#[test]
fn the_open_plot_you_stand_in_is_lit_and_on_nobodys_meter() {
    let watts_of = |id: &str| crate::renderer::light::light_type(id).map(|t| t.watts).unwrap_or(0.0);
    let closed = ship("r0-30-0");
    let before = home_lights(Some(&closed), Vec::new, true);
    assert!(!before.is_empty(), "the home on r0-30-0 has lights of its own");

    let lit = opened(closed.clone(), &["r0-32-0"], Some("r0-32-0"));
    let after = home_lights(Some(&lit), Vec::new, true);
    // The model home drawn there.
    let view = humanity_ship::neighbours::neighbour_view(&lit);
    let design = &view.neighbours.iter().find(|n| n.plot.id == "r0-32-0").expect("r0-32-0 stands beside r0-30-0").design;
    let p1 = lit.plots.iter().find(|p| p.id == "r0-32-0").expect("r0-32-0");
    let want = placed_room_lights(&design.body.lights, Vec3::new(p1.origin.0, p1.origin.1, p1.origin.2));
    let switched_on = design.body.lights.iter().filter(|l| l.on).count();
    assert!(switched_on > 10 && want.len() >= switched_on, "the shipped homestead's lights: {switched_on} on, {} drawn", want.len());
    let added = after.len() - before.len();
    assert_eq!(added, want.len(), "the lit open plot r0-32-0 adds {added} lights; its shipped design lights it with {}", want.len());
    // The home's own lights come first, unchanged; the added ones all stand on r0-32-0.
    for (a, b) in before.iter().zip(&after) {
        assert!((a.pos - b.pos).length() < 1e-5 && a.intensity == b.intensity, "the home's own light moved: {:?} vs {:?}", a.pos, b.pos);
    }
    let (lo, hi) = p1.aabb();
    for l in &after[before.len()..] {
        assert!(
            l.pos.x >= lo.x - 0.01 && l.pos.x <= hi.x + 0.01 && l.pos.z >= lo.z - 0.01 && l.pos.z <= hi.z + 0.01,
            "a light of the open plot stands off r0-32-0 ({lo:?} to {hi:?}): {:?}",
            l.pos
        );
    }
    // Nobody's meter: the zones' lights, which the meter reads, are the same.
    assert_eq!(lit.lighting_watts(watts_of), closed.lighting_watts(watts_of), "the open plot's lights are charged to a meter");

    // Only where you stand, only what is open, only a neighbour's plot.
    for (plots, lit_plot, why) in [
        (&["r0-32-0"][..], None, "r0-32-0 open, nothing lit"),
        (&["r0-38-0"][..], Some("r0-32-0"), "r0-32-0 lit but not open"),
        (&["r0-30-0"][..], Some("r0-30-0"), "the home's own plot"),
    ] {
        let s = opened(closed.clone(), plots, lit_plot);
        assert_eq!(home_lights(Some(&s), Vec::new, true).len(), before.len(), "{why}: lights were added");
    }
    // The open plot's lights never decide the auto fill: with the auto fill in use (a ship whose
    // zones have no placed lights), it stays, and the plot's lights come after it.
    let mut dark = lit.clone();
    for z in dark.zones.iter_mut() {
        z.body.lights.clear();
    }
    let auto = auto_room_lights(Some(&dark), std::iter::once((Vec3::new(80.0, 2.0, 40.0), Vec3::new(10.0, 4.0, 10.0))));
    let filled = home_lights(Some(&dark), || auto, true);
    assert_eq!(filled.len(), 1 + want.len(), "the auto fill went out when a neighbour's plot was lit");
}

/// A DOOR'S STOREY TOLERANCE IS THE STEP UP (ship homes increment 7): a body counts for a door when
/// its feet are within `door_panels::DOOR_STOREY_TOLERANCE_M` of the door's band, which says it is
/// footing's `STEP_UP_M`, the height a body steps up onto a raised floor. door_anim.rs compiles in
/// the relay, where footing.rs does not, so the number is written twice and held equal here.
/// Seen red 2026-10-20 with the tolerance at 0.5: "left: 0.5, right: 0.6".
#[test]
fn a_doors_storey_tolerance_is_the_step_up() {
    assert_eq!(humanity_ship::door_panels::DOOR_STOREY_TOLERANCE_M, crate::engine::footing::STEP_UP_M);
}

/// PIPES RUN UNDER EACH STOREY'S OWN CEILING (ship homes increment 7, plan section 3: conduits per
/// storey). In a 6 m home with a 0.25 m floor slab at 3.0, the ground storey's pipes hang from the
/// slab's underside (2.75) and run 0.3 m under it, at 2.45; the upper storey's from the roof, at
/// 5.7. A run between the storeys takes the LOWER one's level (the increment 7 review, 2026-10-21:
/// it took the upper one's, so it crossed the upper storey; `route_run` rises to the machine
/// upstairs under it). A home with no slab keeps the one level it always had, 0.3 m under its
/// roof, and a body standing higher in the ship carries its levels with it. Each end is the floor
/// it stands on.
///
/// Seen red 2026-10-20 with main's one level put back: "left: [(0.0, 6.0)], right: [(0.0, 2.75),
/// (3.0, 6.0)]". Its run between the storeys seen red first (2026-10-21) on the higher level, as
/// it was: "a run between the storeys runs at 5.7 under 6, want 2.45 under 2.75".
#[test]
fn pipes_run_under_each_storeys_own_ceiling() {
    let mut body: humanity_ship::home_structure::HomeStructure = ron::from_str("(width: 10.0, depth: 10.0, height: 6.0)").unwrap();
    let flat = service_levels(&body, Vec3::ZERO);
    assert_eq!(flat, vec![(0.0, 6.0)], "a body with no slab has one level, floor to roof");
    let (sy, ceiling) = run_level(&flat, 0.0, 0.0);
    assert!((sy - 5.7).abs() < 1e-5 && ceiling == 6.0, "one storey's pipes run 0.3 m under the roof: {sy}, {ceiling}");
    body.floors.push(ron::from_str("(a: (0.0, 0.0), b: (10.0, 10.0), top: 3.0)").unwrap());
    let levels = service_levels(&body, Vec3::ZERO);
    assert_eq!(levels, vec![(0.0, 2.75), (3.0, 6.0)]);
    let (sy, ceiling) = run_level(&levels, 0.0, 0.0);
    assert!((sy - 2.45).abs() < 1e-5 && (ceiling - 2.75).abs() < 1e-6, "the ground storey's pipes run at {sy} under {ceiling}, want 2.45 under 2.75");
    let (sy, ceiling) = run_level(&levels, 3.0, 3.0);
    assert!((sy - 5.7).abs() < 1e-5 && ceiling == 6.0, "the upper storey's pipes run at {sy} under {ceiling}, want 5.7 under 6");
    let (sy, ceiling) = run_level(&levels, 0.0, 3.0);
    assert!((sy - 2.45).abs() < 1e-5 && (ceiling - 2.75).abs() < 1e-6, "a run between the storeys runs at {sy} under {ceiling}, want 2.45 under 2.75");
    assert_eq!(service_levels(&body, Vec3::new(0.0, 10.0, 0.0))[1], (13.0, 16.0));
}

/// A MACHINE'S PIPES AND A ROOM'S LIGHT KEEP TO THEIR STOREY (plan section 3: the pipe anchor from
/// the machine's storey floor; auto room lights at the room's own ceiling). On the two-storey ship
/// with the home given an upper floor (a slab at 3.0 over its whole box, the body 6 m tall), a
/// machine standing on that floor anchors its pipes on it, 3.0 over the zone's floor (the
/// placement's own floor is the zone's), one on the ground on the ground, and a point in no zone
/// keeps the placement's floor. A room under the slab is lit 0.1 m under the slab's underside, not
/// inside the slab at its top; a room upstairs 0.1 m under the roof.
///
/// Seen red 2026-10-20 with main's anchor and light put back: "a machine upstairs anchors its pipes at
/// 0, not on its floor at 3".
#[test]
fn a_machines_pipes_and_a_rooms_light_keep_to_their_storey() {
    let mut ship = two_storey();
    let hz = ship.home_zone_index();
    let o = ship.zones[hz].origin_vec();
    let (w, d) = (ship.zones[hz].body.width, ship.zones[hz].body.depth);
    ship.zones[hz].body.height = 6.0;
    ship.zones[hz].body.floors.push(ron::from_str(&format!("(a: (0.0, 0.0), b: ({w}, {d}), top: 3.0)")).unwrap());
    let at = |y: f32| o + Vec3::new(w * 0.5, y, d * 0.5);
    let up = storey_floor_at(Some(&ship), at(3.0), o.y);
    assert!((up - (o.y + 3.0)).abs() < 1e-5, "a machine upstairs anchors its pipes at {up}, not on its floor at {}", o.y + 3.0);
    assert!((storey_floor_at(Some(&ship), at(0.0), o.y) - o.y).abs() < 1e-5, "a machine on the ground anchors on the ground");
    assert_eq!(storey_floor_at(Some(&ship), Vec3::new(-5000.0, 0.0, -5000.0), 7.0), 7.0, "a point in no zone keeps its own floor");
    let room = Vec3::new(10.0, 3.0, 10.0);
    let below = auto_room_lights(Some(&ship), std::iter::once((at(1.5), room)));
    assert!((below[0].pos.y - (o.y + 2.65)).abs() < 1e-4, "the room under the floor is lit at {}, want {} under the slab", below[0].pos.y, o.y + 2.65);
    let above = auto_room_lights(Some(&ship), std::iter::once((at(4.5), room)));
    assert!((above[0].pos.y - (o.y + 5.9)).abs() < 1e-4, "the room upstairs is lit at {}", above[0].pos.y);
}

/// The two-storey homestead's elevator (elevator-1, at (31, 0, 26) of the home zone): its key in
/// `ElevatorCars`.
fn homestead_lift(ship: &ShipStructure) -> humanity_ship::lifts::LiftKey {
    let hz = ship.home_zone_index();
    let at = ship.zones[hz].origin_vec() + Vec3::new(31.0, 0.0, 26.0);
    humanity_ship::lifts::lifts(ship)
        .into_iter()
        .find(|l| l.key.0 == ship.zones[hz].id && (l.base - at).length() < 0.01)
        .expect("the homestead's elevator-1 at (31, 0, 26)")
        .key
}

/// How many meshes each set of the shell needs (`YOURS`, `NEAR`), as `put_shell` asks for them.
fn shell_needs(ship: &ShipStructure) -> [usize; 2] {
    let m = ship.meshes_in_two(None);
    [shell_parts(&m.own, ship.any_glass_roof()).len(), shell_parts(m.near.meshes(), true).len()]
}

/// THE SHELL IN ITS PIECES (2026-12-23, ship generator rung F3): on the shipped ship the ship with your home on it and the homes
/// round you are two sets, neither empty, and each piece goes where it did when they were one: a mesh with a see-through
/// colour is drawn with the glass and every other with the solid things; only a roof is ever hidden, a glass one and its
/// bars in build mode, an opaque one unless roofs are shown.
#[test]
fn the_shell_is_drawn_in_its_pieces() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = ShipStructure::ship_for_relay(&data).expect("the shipped ship");
    let m = ship.meshes_in_two(None);
    for (set, parts) in [("yours", shell_parts(&m.own, ship.any_glass_roof())), ("near", shell_parts(m.near.meshes(), true))] {
        assert!(parts.len() > 5, "{set}: {} pieces", parts.len());
        for p in &parts {
            assert!(!p.verts.is_empty() && p.indices.iter().all(|&i| (i as usize) < p.verts.len()), "{set}: an empty piece, or one whose corners are another's");
            assert_eq!(p.clear, p.look.0[3] < 0.999, "{set}: {:?} clear {}", p.look, p.clear);
        }
        assert!(parts.iter().any(|p| p.clear) && parts.iter().any(|p| !p.clear), "{set}: glass and solid");
        let shown = |show_roof, building| parts.iter().filter(|p| ShellPiece { slot: (0, 0), clear: p.clear, lid: p.lid }.shown(show_roof, building)).count();
        let (solid, glass) = (parts.iter().filter(|p| p.lid == Lid::Solid).count(), parts.iter().filter(|p| p.lid == Lid::Glass).count());
        assert_eq!((shown(true, false), shown(false, false), shown(true, true)), (parts.len(), parts.len() - solid, parts.len() - glass), "{set}");
    }
}

/// EVERY STREET IS DRAWN AS A STREET'S GROUND: only the pieces that say they are `paved` go through the pipeline with the streets' stones and
/// drawings, so whatever is wide and level at the height one walks on says so, and nothing upright does.
///
/// Seen red (2026-12-26) with no floor `paved`: "yours: 617224.6 m2 to walk on in the look ([0.55, 0.57, 0.62, 1.0], 0.0, 0.8, 1.0, 0.0)
/// are no ground"; and with every floor `paved`, whatever its height: "yours: of 5719.8335 m2 in the look ([0.6, 0.62, 0.68, 1.0], 0.0,
/// 0.8, 2.0, 0.0) only 0 are level ground", which are roofs.
#[test]
fn whatever_streets_lie_on_says_so() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = ShipStructure::ship_for_relay(&data).expect("the shipped ship");
    let m = ship.meshes_in_two(None);
    // What looks up at the height of the floor (the underside of a wall looks down): the wide faces, which a doorway's in a wall are not, all of
    // them, and all of a piece, m2.
    const WIDE_M: f32 = 0.5;
    let areas = |p: &ShellPart| {
        p.indices.chunks_exact(3).fold((0.0_f32, 0.0_f32, 0.0_f32), |(wide, level, all), t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(p.verts[i as usize].position));
            let n = (b - a).cross(c - a) * 0.5;
            let on_foot = t.iter().all(|&i| p.verts[i as usize].direction().y > 0.95) && a.y.abs() < STREET_WITHIN_M;
            let longest = (b - a).length().max((c - b).length()).max((a - c).length());
            let is_wide = on_foot && 2.0 * n.length() > WIDE_M * longest;
            (wide + if is_wide { n.length() } else { 0.0 }, level + if on_foot { n.length() } else { 0.0 }, all + n.length())
        })
    };
    for (set, parts) in [("yours", shell_parts(&m.own, ship.any_glass_roof())), ("near", shell_parts(m.near.meshes(), true))] {
        let (mut paved, mut faults) = (0.0, Vec::new());
        for p in &parts {
            let (wide, level, all) = areas(p);
            if !p.paved && wide >= 1.0 {
                faults.push(format!("{set}: {wide} m2 to walk on in the look {:?} are no ground", p.look));
            }
            if p.paved && level <= 0.25 * all {
                faults.push(format!("{set}: of {all} m2 in the look {:?} only {level} are level ground", p.look));
            }
            paved += if p.paved { level } else { 0.0 };
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
        assert!(paved > 200.0, "{set}: only {paved} m2 can carry a street");
    }
}

/// THE CUT-AWAY SHOWN AND HIDDEN AGAIN AND AGAIN KEEPS THE SHELL'S SLOTS (ship homes increment 7
/// review, 2026-10-21). The renderer only appends meshes and materials, so the home's rebuild
/// must reuse its slots. On the two-storey homestead, the ground storey's cut-away needs fewer floor
/// and wall meshes than the whole ship; six rebuilds alternating the two (each set's needs from
/// `shell_parts`, its slots from `assign_slots`, as `put_shell` takes them)
/// leave the renderer holding as many slots after the sixth as after the second, every slot it
/// made either in use or spare, and none in use twice.
///
/// Seen red first (2026-10-21) with the slots reused by index only, as they were: "after six
/// rebuilds the renderer holds 130 shell slots; after two it held 122 ([122, 122, 126, 126, 130,
/// 130] by rebuild)".
#[test]
fn the_cut_away_toggled_again_and_again_keeps_the_shells_slots() {
    let ship = two_storey();
    let hz = ship.home_zone_index();
    let cut = crate::engine::editor::cut_away_ship(&ship, hz, 0).expect("the homestead's ground storey has the upper floor over it");
    let whole = shell_needs(&ship);
    let cut_needs = shell_needs(&cut);
    assert_ne!(whole, cut_needs, "the cut-away needs the same meshes as the whole ship, so this proves nothing");
    let mut made = 0usize;
    let mut spare: Vec<Slot> = Vec::new();
    let mut held: Vec<Vec<Slot>> = vec![Vec::new(); 2];
    let (mut made_by_round, mut problems) = (Vec::new(), Vec::new());
    for round in 0..6 {
        let needs = if round % 2 == 0 { whole } else { cut_needs };
        let (got, idle) = assign_slots(&mut spare, held.into_iter().zip(needs).collect(), || {
            made += 1;
            (made, made)
        });
        for (set, (slots, need)) in got.iter().zip(needs).enumerate() {
            if slots.len() != need {
                problems.push(format!("rebuild {round}: set {set} got {} slots for {need} meshes", slots.len()));
            }
        }
        let mut all: Vec<Slot> = got.iter().flatten().copied().chain(spare.iter().copied()).collect();
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        if all.len() != n {
            problems.push(format!("rebuild {round}: a slot is held twice"));
        }
        if n != made {
            problems.push(format!("rebuild {round}: {made} slots made, {n} in use or spare"));
        }
        if !idle.iter().all(|s| spare.contains(s)) {
            problems.push(format!("rebuild {round}: a slot let go is not among the spares"));
        }
        held = got;
        made_by_round.push(made);
    }
    assert_eq!(
        made_by_round[5], made_by_round[1],
        "after six rebuilds the renderer holds {} shell slots; after two it held {} ({made_by_round:?} by rebuild)",
        made_by_round[5], made_by_round[1]
    );
    assert!(problems.is_empty(), "{problems:#?}");
}

/// THE DOORS INSIDE A HOME SHOWN COME AND GO, AND NO OTHER DOOR NOTICES (engine/shown_home.rs): one that stands open stays so when a
/// visitor comes to an open home and when they leave it, and so does one inside it while they walk about in it. Nor do the other homes'
/// doors, which come and go beside them as you walk (2026-12-31): each keeps how far it stands open wherever it is in the list now.
/// Seen red 2026-12-25 with the last home's doors kept: "left: (232, 1.0), right: (213, 1.0)".
#[test]
fn the_doors_inside_a_shown_home_come_and_go() {
    use humanity_ship::door_panels::{panels_of_homes_round, ship_panel_placements};
    let mut s = opened(ship("r0-30-0"), &["r0-32-0"], None);
    let mut doors: Vec<_> = ship_panel_placements(&s).into_iter().map(|p| (p, 0.0)).collect();
    let round = |s: &ShipStructure| panels_of_homes_round(s).len();
    let (aboard, theirs) = (doors.len() - round(&s), round(&s));
    let (lo, hi) = s.plots.iter().find(|p| p.id == "r0-32-0").expect("the plot").aabb();
    let on_it = |c: glam::Vec3| c.x > lo.x && c.x < hi.x && c.z > lo.z && c.z < hi.z;
    // One of the ship's own, and one of another neighbour's.
    let other = (aboard..doors.len()).find(|i| !on_it(doors[*i].0.center)).expect("another home's door");
    let at = doors[other].0.center;
    doors[0].1 = 1.0;
    doors[other].1 = 0.7;
    let stands = |doors: &Vec<(humanity_ship::door_panels::PanelPlacement, f32)>| doors.iter().find(|d| d.0.center == at).map(|d| d.1);
    let design = humanity_ship::ship_structure::HomeDesign::built_in("homestead").expect("the homestead");
    let mine = humanity_systems::grow_machines::load_home(&data_dir().join("machines/home.ron")).expect("the household's machines");
    let shown = humanity_ship::shown_home::ShownHome::on(&s, "r0-32-0", &design, Default::default(), &mine).expect("it fits");
    s.shown = Some(std::sync::Arc::new(shown));
    let inside = humanity_ship::door_panels::panel_placements(&design.body).len();
    assert!(inside > 0, "a homestead has doors");
    let was = swap_door_placements(&mut doors, ship_panel_placements(&s), round(&s)).expect("the ship's own doors stay");
    assert!(was[..aboard].iter().enumerate().all(|(i, w)| *w == Some(i)) && was[aboard..].contains(&Some(other)), "{was:?}");
    let last = doors.len() - 1;
    assert!(on_it(doors[last].0.center) && doors.len() > aboard + inside);
    assert_eq!((doors[0].1, stands(&doors), doors[last].1), (1.0, Some(0.7), 0.0));
    doors[last].1 = 0.5;
    let was = swap_door_placements(&mut doors, ship_panel_placements(&s), round(&s)).expect("they step onto the plot");
    assert!(was.iter().enumerate().all(|(i, w)| *w == Some(i)));
    assert_eq!(doors[last].1, 0.5);
    s.shown = None;
    swap_door_placements(&mut doors, ship_panel_placements(&s), round(&s)).expect("they are gone");
    assert_eq!((doors.len(), doors[0].1, stands(&doors)), (aboard + theirs, 1.0, Some(0.7)));
    doors.remove(1);
    assert_eq!(swap_door_placements(&mut doors, ship_panel_placements(&s), round(&s)), None, "another ship");
    assert_eq!(doors.len(), aboard + theirs - 1);
}

/// AN ELEVATOR'S LANDING DOOR OPENS ONLY WITH THE CAR THERE (ship homes increment 7 review,
/// 2026-10-21; docs/design/ship-homes-increment-7-plan.md section 8). On the two-storey homestead, the
/// upper lift lobby's slide door onto the shaft (U11, x 30.1 to 31.9 at z 26.9, on the floor at
/// 3.0) is elevator-1's landing door. With the car at the bottom, a body at the door does not open
/// it (it slid open onto the empty shaft, and the gate behind it stopped the body); with the car at
/// the top it opens as before. A door at no landing opens as it always has.
///
/// Seen red first (2026-10-21) with `door_target` not asking the landing, the door as it was:
/// "with the car at the bottom a body at U11 drives it to 1 (0 is shut): it opens onto the empty
/// shaft".
#[test]
fn an_elevators_landing_door_opens_only_with_the_car_there() {
    use crate::engine::footing::{lift_landing_open, ElevatorCars};
    let ship = two_storey();
    let o = ship.zones[ship.home_zone_index()].origin_vec();
    let doors = humanity_ship::door_panels::ship_panel_placements(&ship);
    let u11 = doors
        .iter()
        .find(|p| !p.is_window && (p.center - (o + Vec3::new(31.0, 3.0, 26.9))).length() < 0.2)
        .expect("U11, the lift lobby's door onto the shaft, its bottom middle at (31, 3, 26.9)");
    let key = homestead_lift(&ship);
    let mut cars = ElevatorCars::new();
    cars.insert(key.clone(), (0.0, 0.0, false));
    let at_door = 0.3; // a body 0.3 m from the door, well inside any door's opening distance
    let landing = lift_landing_open(&ship, &cars, u11.center);
    assert_eq!(landing, Some(false), "U11 is elevator-1's upper landing door, the car at the bottom");
    for manual in [false, true] {
        let t = door_target(u11, 0.0, false, manual, landing, at_door);
        assert_eq!(t, 0.0, "with the car at the bottom a body at U11 drives it to {t} (0 is shut): it opens onto the empty shaft");
    }
    cars.insert(key, (3.0, 3.0, false));
    let landing = lift_landing_open(&ship, &cars, u11.center);
    assert_eq!(landing, Some(true), "the car at the top");
    let t = door_target(u11, 0.0, false, true, landing, at_door);
    assert_eq!(t, 1.0, "with the car at the top U11 opens for the body at it ({t})");
    // A door at no landing, and every door's other rules, as before.
    let ordinary = doors
        .iter()
        .find(|p| !p.is_window && p.auto_open && humanity_systems::door_anim::is_operable(&p.style) && lift_landing_open(&ship, &cars, p.center).is_none())
        .expect("an ordinary auto door");
    assert_eq!(door_target(ordinary, 0.0, false, false, None, at_door), 1.0, "an ordinary door opens for a body at it");
    assert_eq!(door_target(ordinary, 0.0, true, false, None, at_door), 0.0, "a locked door stays shut");
    assert_eq!(door_target(ordinary, 1.0, false, false, None, 50.0), 0.0, "an open door closes when nobody is near");
}

/// THE ELEVATOR CAR IS DRAWN TO ITS FOOTPRINT (ship homes increment 7 review, 2026-10-21). What a
/// rider stands on and what the landing gates close round is the elevator's whole footprint
/// (`footing::lifts`, `footing::elevator_gates`), so the car is drawn to it, less a 2 cm running
/// clearance a side (`CAR_CLEARANCE_M`), centred on the shaft, its top the car's floor. And the
/// editor's cut-away of the ground storey leaves out the homestead's car while it is at the top
/// (it stands on the floor above) and draws it at the bottom.
///
/// Seen red first (2026-10-21) with the car drawn at 0.85 of its footprint, as it was: "elevator
/// (0, 4): the car is drawn 1.53 x 1.53 on a 1.8 x 1.8 footprint; want 1.76 x 1.76".
#[test]
fn the_elevator_car_is_drawn_to_its_footprint() {
    use crate::engine::footing::ElevatorCars;
    let ship = two_storey();
    let lifts = humanity_ship::lifts::lifts(&ship);
    let mut cars = ElevatorCars::new();
    let poses = elevator_car_poses(&ship, &cars, None);
    assert_eq!(poses.len(), lifts.len(), "one car per elevator");
    assert!(CAR_CLEARANCE_M > 0.0 && CAR_CLEARANCE_M <= 0.03, "a running clearance of {CAR_CLEARANCE_M} m");
    for (lift, (pos, _turn, scale)) in lifts.iter().zip(&poses) {
        let (w, _, d) = lift.ty.size;
        let (want_w, want_d) = (w - 2.0 * CAR_CLEARANCE_M, d - 2.0 * CAR_CLEARANCE_M);
        assert!(
            (scale.x - want_w).abs() < 1e-5 && (scale.z - want_d).abs() < 1e-5,
            "elevator {:?}: the car is drawn {:.2} x {:.2} on a {w} x {d} footprint; want {want_w:.2} x {want_d:.2}",
            lift.key, scale.x, scale.z
        );
        assert!((pos.y + scale.y - lift.base.y).abs() < 1e-5, "elevator {:?}: the car's top is not its floor", lift.key);
        assert!((pos.x - lift.base.x).abs() < 1e-5 && (pos.z - lift.base.z).abs() < 1e-5, "elevator {:?}: the car is off its shaft", lift.key);
    }
    let hz = ship.home_zone_index();
    let cut = humanity_ship::storey_edits::cut_away_of(&ship, hz, 0);
    assert!(cut.is_some(), "the homestead's ground storey has the upper floor over it");
    let key = homestead_lift(&ship);
    cars.insert(key.clone(), (3.0, 3.0, false));
    assert_eq!(elevator_car_poses(&ship, &cars, cut).len(), lifts.len() - 1, "the cut-away leaves out the car at the top");
    cars.insert(key, (0.0, 0.0, false));
    assert_eq!(elevator_car_poses(&ship, &cars, cut).len(), lifts.len(), "the cut-away draws the car at the bottom");
}

/// The two-storey homestead's runs, as the home's rebuild routes them: the ship (home on r0-32-0), its
/// household's machine layout placed, and every run of it (`conduit_runs`).
fn shipped_runs() -> (ShipStructure, Vec<ConduitRun>) {
    let ship = two_storey();
    let home = humanity_systems::grow_machines::load_home(&data_dir().join("machines/home.ron")).expect("the household's machines load");
    let placements = home.placements(&std::collections::HashMap::new(), Some(&ship.zone_rects()));
    let picks = port_picks(&home, &placements, Some(&ship));
    let runs = conduit_runs(Some(&ship), &home, &placements, &picks);
    (ship, runs)
}

/// A RUN KEEPS TO THE STOREYS IT JOINS (ship homes increment 7 review, 2026-10-21). The upstairs
/// bedroom showed pipes along its walls' tops and hangers up to the glass roof (the verify-storeys
/// bedroom shot). 28 of the (then shipped) homestead's 101 runs hung at 5.7 m, under the 6 m roof: the 14
/// from a machine downstairs to one upstairs (the study's server, router and uplink, the bathroom,
/// the washer, the toilet's waste) because a run took the higher end's level, so it rose at the
/// downstairs end and crossed the acre over the glass lids and through the bedroom; and 14 between
/// two machines downstairs (battery 6 and the cistern to the seven air handlers) because the
/// handlers hang 2.5 m up, so their port gizmos, 0.3 m over them, read as upstairs.
///
/// Every run now crosses under the ceiling of the lower storey it joins: on the two-storey homestead
/// every level leg of a run is under that storey's ceiling, a run between two machines downstairs
/// never goes over the ceiling over it downstairs (a slab's underside; the greenhouse's roof, where
/// since 2026-10-22 a riser goes up to the port of an air handler hung 2.7 m up), and no run passes
/// through the upstairs bedroom, where no machine of any run stands.
///
/// Seen red first (2026-10-21) with the routing as it was (the higher end's level, by the ends'
/// heights, and no risers): "64 problems in 101 runs", among them "power battery_8 -> server_1:
/// through the upstairs bedroom from Vec3(3.9, 5.7, 34.2) to Vec3(55.149998, 5.7, 34.2)" and
/// "power battery_7 -> exhaust_fan_1: two machines downstairs, the run goes up to 2.86".
#[test]
fn a_run_keeps_to_the_storeys_it_joins() {
    let (ship, runs) = shipped_runs();
    assert!(runs.len() > 90, "the two-storey homestead has its runs ({})", runs.len());
    let site = run_site(Some(&ship));
    let hz = ship.home_zone_index();
    let levels = service_levels(&ship.zones[hz].body, ship.zones[hz].origin_vec());
    assert_eq!(levels.len(), 2, "the homestead has two storeys");
    let on = |y: f32| levels.iter().rposition(|(floor, _)| *floor <= y + 0.01).unwrap_or(0);
    // The upstairs bedroom's box, from the rooms the rebuild finds.
    let rooms = ship.generate_meshes().room_info;
    let bedroom = rooms
        .iter()
        .find(|r| r.id == "room-bedroom" && r.center.y > levels[1].0)
        .expect("the upstairs bedroom, room-bedroom");
    let (bmin, bmax) = (bedroom.center - bedroom.dimensions * 0.5 + Vec3::splat(0.01), bedroom.center + bedroom.dimensions * 0.5 - Vec3::splat(0.01));
    let in_bedroom = |p: Vec3| p.x > bmin.x && p.x < bmax.x && p.z > bmin.z && p.z < bmax.z && p.y > bmin.y;
    let mut problems = Vec::new();
    for run in &runs {
        let name = format!("{} {} -> {}", run.kind, run.from, run.to);
        let (route, _, _) = route_run(&site, run);
        let lower = on(run.foot_a).min(on(run.foot_b));
        let ceiling = levels[lower].1;
        let both_down = on(run.foot_a) == 0 && on(run.foot_b) == 0;
        let ends_in_bedroom = in_bedroom(run.a) || in_bedroom(run.b);
        for w in route.points.windows(2) {
            let (p, q) = (w[0], w[1]);
            if (p.y - q.y).abs() < 1e-4 && p.y > ceiling + 1e-3 {
                problems.push(format!("{name}: a level leg at {:.2} over its storey's ceiling at {ceiling:.2}", p.y));
            }
            // Under the ceiling really over it (2026-10-22): the slab's underside, or in the
            // double-height greenhouse its roof, where a riser goes up to a unit hung 2.7 m up.
            let over = |v: Vec3| site.hanger_top(Vec3::new(v.x, levels[0].0, v.z), levels[0].1);
            if both_down && (p.y > over(p) + 1e-3 || q.y > over(q) + 1e-3) {
                problems.push(format!("{name}: two machines downstairs, the run goes up to {:.2}", p.y.max(q.y)));
            }
            // The leg's box against the bedroom's.
            let (lo, hi) = (p.min(q), p.max(q));
            let through = lo.x < bmax.x && hi.x > bmin.x && lo.z < bmax.z && hi.z > bmin.z && hi.y > bmin.y && lo.y < bmax.y;
            if through && !ends_in_bedroom {
                problems.push(format!("{name}: through the upstairs bedroom from {p:?} to {q:?}"));
            }
        }
    }
    problems.dedup();
    assert!(problems.is_empty(), "{} problems in {} runs: {problems:#?}", problems.len(), runs.len());
}

/// THE CUT-AWAY LEAVES OUT THE RUNS OVER IT (ship homes increment 7 review, 2026-10-21): the
/// pipes are drawn from the whole ship like the machines, so with the ground storey's cut-away the
/// parts of the two-storey homestead's runs over the cut, in the home's box (the risers up to the
/// bathroom and the study, the runs among the study's machines), are left out
/// (`parts_under_cut`), and what is left is everything under it: nothing under the cut is lost
/// but the centimetre the cut-away keeps clear under it (`STOREY_EPS`) on each riser.
///
/// Seen red first (2026-10-21) with `CutAway::hides` answering false, every run drawn whole (and
/// the routing as it was): "the cut-away draws 1119.93 m of runs over its cut (of 1119.9 m)".
#[test]
fn the_cut_away_leaves_out_the_runs_over_it() {
    let (ship, runs) = shipped_runs();
    let site = run_site(Some(&ship));
    let hz = ship.home_zone_index();
    let cut = humanity_ship::storey_edits::cut_away_of(&ship, hz, 0).expect("the ground storey has the upper floor over it");
    let (o, body) = (ship.zones[hz].origin_vec(), &ship.zones[hz].body);
    // Over the cut in the home's box, and the edge round it the cut takes with it (a door in the
    // shell stands on its edge; a wall unit's port gizmos stood past it, the study's uplink and
    // router risers at x 55.05, until `gizmo_room` kept them in), by the numbers, not by `hides`.
    let m = humanity_ship::storey_edits::CUT_EDGE_M;
    let over = |p: Vec3| {
        p.y > cut.cut_y + 1e-3 && p.x >= o.x - m && p.x <= o.x + body.width + m && p.z >= o.z - m && p.z <= o.z + body.depth + m
    };
    // A path's length over and under the cut, a centimetre at a time.
    let measure = |path: &[Vec3]| -> (f32, f32) {
        let (mut up, mut down) = (0.0, 0.0);
        for w in path.windows(2) {
            let len = w[0].distance(w[1]);
            let n = (len / 0.01).ceil().max(1.0) as usize;
            for k in 0..n {
                let p = w[0].lerp(w[1], (k as f32 + 0.5) / n as f32);
                if over(p) {
                    up += len / n as f32;
                } else {
                    down += len / n as f32;
                }
            }
        }
        (up, down)
    };
    let (mut whole_over, mut drawn_over, mut whole_under, mut drawn_under, mut risers) = (0.0, 0.0, 0.0, 0.0, 0);
    for run in &runs {
        let (route, _, _) = route_run(&site, run);
        let parts = parts_under_cut(&route.points, Some(cut));
        let (up, down) = measure(&route.points);
        whole_over += up;
        whole_under += down;
        for part in &parts {
            let (up, down) = measure(part);
            drawn_over += up;
            drawn_under += down;
        }
        risers += route.points.windows(2).filter(|w| (w[0].y - cut.cut_y) * (w[1].y - cut.cut_y) < 0.0).count();
        assert_eq!(parts_under_cut(&route.points, None), vec![route.points.clone()], "with no cut a run is drawn whole");
    }
    assert!(whole_over > 10.0, "the runs have {whole_over:.1} m over the cut, too little to prove anything");
    assert!(drawn_over < 0.01, "the cut-away draws {drawn_over:.2} m of runs over its cut (of {whole_over:.1} m)");
    // Per riser: the centimetre kept clear, and a centimetre's sample either side of the cut.
    let slack = risers as f32 * 0.012;
    let kept_clear = risers as f32 * humanity_ship::home_structure::STOREY_EPS + slack;
    assert!(
        drawn_under <= whole_under + slack + 0.01 && drawn_under >= whole_under - kept_clear,
        "the cut-away draws {drawn_under:.2} m of runs under its cut, of {whole_under:.2} m ({risers} risers through it)"
    );
}

/// The household's machines of `file` (under data/machines/) placed on `ship`.
fn shipped_placements(ship: &ShipStructure, file: &str) -> (humanity_ship::machines::MachineHome, Vec<humanity_ship::machines::PlacedMachine>) {
    let home = humanity_systems::grow_machines::load_home(&data_dir().join("machines").join(file)).expect("the household's machines load");
    let placements = home.placements(&std::collections::HashMap::new(), Some(&ship.zone_rects()));
    (home, placements)
}

/// A PIPE GOES IN WHERE ITS MACHINE SAYS (2026-12-23). The bead pipe ran down the middle of each
/// printer to 0.35 m over the floor: through the print head, the vase and the bed, in plain sight once
/// the printers were real models with glass doors. Each machine on it now names the spot on its body
/// (`Port::anchor`), and both ends of every bead run in the shipped home are at their machine's spot,
/// turned with it: on the body (inside its row's box, to 1 cm), its upper half or the top of its base.
///
/// Seen red first with `conduit_runs` as it was: every end at 0.35 m, the machine's middle.
#[test]
fn the_bead_pipe_goes_into_each_machine_where_its_row_says() {
    let ship = ship("r0-30-0");
    let (home, placements) = shipped_placements(&ship, "home_cell.ron");
    // As at world entry, before the editor has made the port gizmos, and as after an edit.
    let picks = port_picks(&home, &placements, Some(&ship));
    for picks in [Vec::new(), picks] {
        let runs: Vec<ConduitRun> = conduit_runs(Some(&ship), &home, &placements, &picks).into_iter().filter(|r| r.kind == "beads").collect();
        assert!(runs.len() >= 5, "only {} bead runs in the shipped home", runs.len());
        for (id, end) in runs.iter().flat_map(|r| [(&r.from, r.a), (&r.to, r.b)]) {
            let p = placements.iter().find(|p| &p.id == id).expect("a run's machine is placed");
            let at = Quat::from_rotation_y(-p.rotation.to_radians()) * (end - Vec3::from(p.pos));
            let (w, h, d) = p.size;
            assert!(
                at.x.abs() < w * 0.5 + 0.01 && at.z.abs() < d * 0.5 + 0.01 && at.y > h * 0.3 && at.y < h + 0.01,
                "the bead pipe ends at {at:?} of {id}, a machine {w} x {h} x {d} m"
            );
            assert!(at.x.hypot(at.z) > 0.12, "the bead pipe goes down the middle of {id}: {at:?}");
        }
    }
}

/// THE POD'S PIPES STAY IN THE POD (2026-12-23). A pipe crosses under the ceiling of the level it is
/// on, and the plot's workshop 18 m under the home counted as the home's ground floor: the bead pipe rose
/// out of each printer, up through the living room and the wet room, and black pipes stood beside the
/// washing machine. In the shipped home every pipe between two machines of the pod is under the pod's
/// own ceiling the whole way, and one that joins the pod to the home goes up in one place only,
/// straight under its machine upstairs.
///
/// Seen red first with the home's levels alone.
#[test]
fn a_pipe_in_the_pod_stays_under_the_pods_ceiling() {
    let ship = ship("r0-30-0");
    let (home, placements) = shipped_placements(&ship, "home_cell.ron");
    let site = run_site(Some(&ship));
    let pod = &ship.zones[ship.home_pod_index().expect("the home has its pod")];
    let ceiling = pod.origin_vec().y + pod.body.height;
    let up = ship.zones[ship.home_zone_index()].origin_vec().y;
    assert!(ceiling < up - 1.0, "the pod's ceiling at {ceiling} is under the home's floor at {up}");
    let (mut within, mut between) = (0, 0);
    for run in conduit_runs(Some(&ship), &home, &placements, &[]) {
        let (route, _, _) = route_run(&site, &run);
        let name = format!("{} {} -> {}", run.kind, run.from, run.to);
        let over: Vec<Vec3> = route.points.iter().copied().filter(|p| p.y > ceiling).collect();
        match (run.foot_a < ceiling, run.foot_b < ceiling) {
            (true, true) => {
                within += 1;
                assert!(over.is_empty(), "{name}: rises out of the pod to {over:?}");
            }
            (false, false) => assert!(route.points.iter().all(|p| p.y > ceiling), "{name}: goes down into the pod"),
            (a_down, _) => {
                between += 1;
                let top = if a_down { run.b } else { run.a };
                assert!(!over.is_empty() && over.iter().all(|p| (p.x - top.x).hypot(p.z - top.z) < 0.02), "{name}: over the pod at {over:?}, its machine at {top}");
            }
        }
    }
    assert!(within >= 5 && between >= 1, "{within} pipes in the pod and {between} to it");
    // A sill a little under the home's floor is still the home's.
    assert_eq!(run_level(&site.levels, up - 0.2, up - 0.2), run_level(&site.levels, up, up));
}

/// WORLD ENTRIES AGAIN AND AGAIN KEEP THE MACHINES' SLOTS (ship homes increment 7 follow-ups,
/// 2026-10-21). The renderer only appends meshes and materials, so the machine bodies must reuse
/// theirs, as the shell does. On the two-storey homestead, six world entries, each drawing the shell
/// (its sets' slots from `assign_slots`, as `put_shell` takes them) and then the
/// household's machine bodies (`machine_body_slots`, as world_load takes them), with an editor
/// rebuild after each that removes a machine and one that puts it back (`rebuild_machine_objects`,
/// the same call), leave the renderer holding as many slots after the sixth entry as after the
/// first, every slot it made either in use or spare, and none in use twice.
///
/// Seen red first (2026-10-21) with a fresh slot per machine at every entry and rebuild, as
/// world_load took them: "after six world entries the renderer holds 6326 slots; after one it held
/// 1156 ([1156, 2190, 3224, 4258, 5292, 6326] by entry)".
#[test]
fn world_entries_again_and_again_keep_the_machines_slots() {
    let ship = two_storey();
    let (_, placements) = shipped_placements(&ship, "home.ron");
    let machines = placements.len();
    assert!(machines > 100, "the shipped household places {machines} machines");
    let shell = shell_needs(&ship);
    let mut draw = HomeDraw::default();
    let mut made = 0usize;
    let mut shell_slots: Vec<Vec<Slot>> = vec![Vec::new(); 2];
    let (mut made_by_entry, mut problems) = (Vec::new(), Vec::new());
    for entry in 0..6 {
        let (got, _) = assign_slots(&mut draw.spare, shell_slots.into_iter().zip(shell).collect(), || {
            made += 1;
            (made, made)
        });
        shell_slots = got;
        for need in [machines, machines - 1, machines] {
            let (slots, _) = machine_body_slots(&mut draw, need, || {
                made += 1;
                (made, made)
            });
            if slots.len() != need {
                problems.push(format!("entry {entry}: {} slots for {need} machines", slots.len()));
            }
        }
        let mut all: Vec<Slot> = shell_slots.iter().flatten().chain(&draw.machine_slots).chain(&draw.spare).copied().collect();
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        if all.len() != n {
            problems.push(format!("entry {entry}: a slot is held twice"));
        }
        if n != made {
            problems.push(format!("entry {entry}: {made} slots made, {n} in use or spare"));
        }
        made_by_entry.push(made);
    }
    assert_eq!(
        made_by_entry[5], made_by_entry[0],
        "after six world entries the renderer holds {} slots; after one it held {} ({made_by_entry:?} by entry)",
        made_by_entry[5], made_by_entry[0]
    );
    assert!(problems.is_empty(), "{problems:#?}");
}

/// THE EDITOR'S CUT-AWAY IS DRAWN AGAIN AFTER A WORLD LOAD (ship homes increment 7 follow-ups,
/// 2026-10-21). With the build editor open on the two-storey homestead's ground storey, its
/// cut-away (the upper floor taken out) is drawn by a rebuild that records the cut it drew
/// (`HomeDraw::drew_cut`). A world load uploads the whole ship (`apply_homestead_meshes`,
/// `HomeDraw::drew_whole_ship`), so the cut-away is stale after it and the next frame draws it
/// again (`HomeDraw::view_stale`, `editor::follow_storey_view`); with the editor closed the whole
/// ship is what is wanted and nothing is redrawn.
///
/// Seen red first (2026-10-21) with the view's record kept apart from the drawing, which a world
/// load never touched, as `StoreyEditor::drawn` was: "after a world load the editor on the ground
/// storey shows the whole ship, and its cut-away is not drawn again".
#[test]
fn the_cut_away_is_drawn_again_after_a_world_load() {
    let ship = two_storey();
    let want = humanity_ship::storey_edits::cut_away_of(&ship, ship.home_zone_index(), 0);
    assert!(want.is_some(), "the homestead's ground storey has the upper floor over it");
    let mut draw = HomeDraw::default();
    assert!(draw.view_stale(want), "the editor opened on the ground storey: its cut-away is to be drawn");
    // The rebuild that draws it: the upload, then the cut it drew.
    draw.drew_whole_ship();
    draw.drew_cut(want);
    assert!(!draw.view_stale(want), "the cut-away drawn, it is not drawn again every frame");
    // A world load: the whole ship uploaded.
    draw.drew_whole_ship();
    assert!(draw.view_stale(want), "after a world load the editor on the ground storey shows the whole ship, and its cut-away is not drawn again");
    assert!(!draw.view_stale(None), "with the editor closed after the load, the whole ship is what it shows");
}

/// THE CUT-AWAY LEAVES OUT THE PLANTS AND GROW TENTS OVER IT (ship homes increment 7 follow-ups,
/// 2026-10-21). The plants and the tents are drawn from the whole ship like the machines, so with
/// the two-storey homestead's ground-storey cut-away a plant mesh or a tent whose machine stands on
/// the upper floor (the bedroom's, 3.0 m up) is left out, by its machine's foot as the machine is
/// (`plant_draws`, `tents_shown`), and one in the greenhouse below is drawn; with no cut both are.
/// Nothing grows upstairs in the homestead today, but a bed can be put anywhere.
///
/// Seen red first (2026-10-21) with both drawn whatever the cut, as they were: "the cut-away draws
/// the plants of meshes [1, 2]; want [1], the greenhouse's".
#[test]
fn the_cut_away_leaves_out_the_plants_and_tents_over_it() {
    let ship = two_storey();
    let hz = ship.home_zone_index();
    let o = ship.zones[hz].origin_vec();
    let cut = humanity_ship::storey_edits::cut_away_of(&ship, hz, 0).expect("the ground storey has the upper floor over it");
    let greenhouse = o + Vec3::new(30.0, 0.0, 60.0);
    let bedroom = o + Vec3::new(38.0, 3.0, 34.0);
    let plants = vec![(1, 7, greenhouse), (2, 7, bedroom)];
    let drawn: Vec<usize> = plant_draws(&plants, Some(cut)).iter().map(|r| r.mesh).collect();
    assert_eq!(drawn, vec![1], "the cut-away draws the plants of meshes {drawn:?}; want [1], the greenhouse's");
    assert_eq!(plant_draws(&plants, None).len(), 2, "with no cut every plant is drawn");
    let tent = |pos: Vec3, yaw: f32| TentDraw {
        id: String::new(),
        pos,
        yaw,
        size: (1.2, 2.0, 0.6),
        frame: crate::engine::fruiting_tent::RackFrame { size: (1.1, 1.9, 0.5), shelves: Vec::new() },
        cover: Default::default(),
    };
    let tents = vec![tent(greenhouse, 0.0), tent(bedroom, 90.0)];
    let shown: Vec<Vec3> = tents_shown(&tents, Some(cut)).iter().map(|&i| tents[i].pos).collect();
    assert_eq!(shown, vec![greenhouse], "the cut-away draws the tents at {shown:?}; want the greenhouse's only");
    assert_eq!(tents_shown(&tents, None).len(), 2, "with no cut every tent is drawn");
}

/// EVERY PORT GIZMO STANDS INSIDE ITS HOME AND UNDER THE CEILING OVER ITS MACHINE (ship homes
/// increment 7 follow-ups, 2026-10-21). A machine's port gizmos (the editor's drag handles, and
/// where its runs end) ringed it 0.3 m over its top: the study's uplink and router, against the
/// house's east wall, had theirs past the shell (x 55.02 to 55.05 on a 55 m house), so their
/// risers ran outside it; and the air handlers hung under the slab (c1, h1 to h4, their tops 1 cm
/// under it) had theirs over the slab's top, on the upper floor. In both shipped households, every
/// gizmo now stands inside the shell of the zone its machine stands in (less half the shell's
/// thickness), over the floor of the machine's storey and under the ceiling over it (`gizmo_room`).
///
/// Seen red first (2026-10-21) with the gizmos ringing every machine as they did: "27 of 195 port
/// gizmos stand outside their home or their storey", among them "home.ron uplink_1 port 0 at
/// x 55.05, z 36.40: outside the shell (x 0.03 to 54.97, z 0.03 to 88.97)" (the study's server and
/// router, and the shower room's WC and basin against the same wall, too) and "home.ron
/// air_handler_c1 port 0 at y 3.04: over the ceiling at 2.75" (c1, h1 to h4, and the mushroom
/// room's fan at 2.91).
#[test]
fn every_port_gizmo_stands_inside_its_home_and_under_its_ceiling() {
    let ship = two_storey();
    let (mut problems, mut checked) = (Vec::new(), 0usize);
    for file in ["home.ron", "home_solo.ron"] {
        let (home, placements) = shipped_placements(&ship, file);
        for (id, i, _port, wp) in port_picks(&home, &placements, Some(&ship)) {
            let p = placements.iter().find(|p| p.id == id).expect("a gizmo's machine is placed");
            let foot = machine_foot(p);
            let Some((o, body)) = zone_holding(&ship, foot) else { continue };
            checked += 1;
            let half = body.shell_resolved_thickness() * 0.5;
            let (x0, x1, z0, z1) = (o.x + half, o.x + body.width - half, o.z + half, o.z + body.depth - half);
            let name = format!("{file} {id} port {i}");
            if wp.x < x0 || wp.x > x1 || wp.z < z0 || wp.z > z1 {
                problems.push(format!(
                    "{name} at x {:.2}, z {:.2}: outside the shell (x {:.2} to {:.2}, z {:.2} to {:.2})",
                    wp.x - o.x, wp.z - o.z, x0 - o.x, x1 - o.x, z0 - o.z, z1 - o.z
                ));
            }
            let ceiling = lowest_ceiling_above(&body.floors, body.height, o, foot);
            let floor = storey_floor_at(Some(&ship), foot, foot.y);
            if wp.y >= ceiling {
                problems.push(format!("{name} at y {:.2}: over the ceiling at {:.2}", wp.y - o.y, ceiling - o.y));
            }
            if wp.y <= floor {
                problems.push(format!("{name} at y {:.2}: under its floor at {:.2}", wp.y - o.y, floor - o.y));
            }
        }
    }
    assert!(checked > 150, "only {checked} port gizmos stand in a zone");
    assert!(problems.is_empty(), "{} of {checked} port gizmos stand outside their home or their storey: {problems:#?}", problems.len());
}

/// A HANGER REACHES THE CEILING OVER IT (ship homes increment 7 follow-ups, 2026-10-21). A run's
/// service levels are per storey of the whole home (`service_levels`), and its hangers reached the
/// level's ceiling, 2.75 m on the ground storey: right under the slabs, but in the double-height
/// greenhouse, which has none, every hanger on a ground run stopped at 2.75 m in mid-air under its
/// 6 m roof. A hanger reaches the ceiling really over it now (`RunSite::hanger_top`): the greenhouse's
/// roof, a slab's underside elsewhere downstairs, the roof upstairs; outside the home, its level's.
/// On the two-storey homestead every hanger of every run reaches a ceiling, and those in the
/// greenhouse reach its roof.
///
/// Seen red first (2026-10-21) with each hanger reaching its level's ceiling, as it did: "in the
/// greenhouse a hanger reaches 2.75; its roof is at 6".
#[test]
fn a_hanger_reaches_the_ceiling_over_it() {
    let (ship, runs) = shipped_runs();
    let site = run_site(Some(&ship));
    let hz = ship.home_zone_index();
    let (o, body) = (ship.zones[hz].origin_vec(), &ship.zones[hz].body);
    let at = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z);
    let top = site.hanger_top(at(30.0, 2.45, 60.0), o.y + 2.75) - o.y;
    assert!((top - 6.0).abs() < 1e-4, "in the greenhouse a hanger reaches {top:.2}; its roof is at 6");
    let top = site.hanger_top(at(38.0, 2.45, 34.0), o.y + 2.75) - o.y;
    assert!((top - 2.75).abs() < 1e-4, "in the dining room a hanger reaches {top:.2}; the slab's underside is at 2.75");
    let top = site.hanger_top(at(38.0, 5.7, 34.0), o.y + 6.0) - o.y;
    assert!((top - 6.0).abs() < 1e-4, "in the bedroom upstairs a hanger reaches {top:.2}; the roof is at 6");
    assert_eq!(site.hanger_top(o + Vec3::new(-50.0, 2.45, 10.0), 9.0), 9.0, "outside the home a hanger reaches its level's ceiling");
    // Every hanger of the shipped runs reaches a ceiling over it: a slab's underside or the roof.
    let ceilings: Vec<f32> = body.floors.iter().map(|s| o.y + s.underside()).chain(std::iter::once(o.y + body.height)).collect();
    let (mut problems, mut in_greenhouse) = (Vec::new(), 0usize);
    for run in &runs {
        let (route, service_y, ceiling) = route_run(&site, run);
        for f in route.fittings.iter().filter(|f| matches!(f.kind, humanity_ship::conduits::FittingKind::Bracket) && (f.at.y - service_y).abs() <= 0.1) {
            let top = site.hanger_top(f.at, ceiling);
            if !ceilings.iter().any(|c| (c - top).abs() < 1e-4) {
                problems.push(format!("{} {} -> {}: a hanger at {:?} reaches {:.2}, no ceiling", run.kind, run.from, run.to, f.at - o, top - o.y));
            }
            let (x, z) = (f.at.x - o.x, f.at.z - o.z);
            if (10.0..=55.0).contains(&x) && (51.0..=73.0).contains(&z) {
                in_greenhouse += 1;
                if (top - (o.y + 6.0)).abs() > 1e-4 {
                    problems.push(format!("{} {} -> {}: a hanger in the greenhouse reaches {:.2}", run.kind, run.from, run.to, top - o.y));
                }
            }
        }
    }
    assert!(in_greenhouse > 0, "no hanger of the shipped runs is in the greenhouse, so this proves nothing there");
    problems.dedup();
    assert!(problems.is_empty(), "{problems:#?}");
}

/// A RUN TO A UNIT HUNG IN A DOUBLE-HEIGHT ROOM ENDS AT ITS PORT (the increment 7 follow-ups,
/// 2026-10-22). Each end of a run is kept under the ceiling of its storey (`route_run`), and that
/// ceiling was its storey's service level, the 2.75 m of the slab elsewhere on the ground storey:
/// so in the greenhouse, open to its 6 m roof, the runs to the air handlers g1 and g2 (hung with
/// their feet 2.7 m up, their port gizmos over their tops) ended at 2.70 m, at the bottom of the
/// unit, short of the port. The end is kept under the ceiling really over it from its floor now
/// (`lowest_ceiling_above`, as a hanger reaches, `RunSite::hanger_top`): there the roof, so each
/// of the four runs to g1 and g2 ends at its port; and under a slab, as before, 0.05 m under its
/// underside.
///
/// Seen red first (2026-10-22) with each end held under its storey's service level: "power
/// battery_6 -> air_handler_g1 ends at 2.70 m, its port is at 3.24 m".
#[test]
fn a_run_to_a_unit_hung_in_a_double_height_room_ends_at_its_port() {
    let (ship, runs) = shipped_runs();
    let site = run_site(Some(&ship));
    let o = ship.zones[ship.home_zone_index()].origin_vec();
    let mut checked = 0;
    for run in runs.iter().filter(|r| ["air_handler_g1", "air_handler_g2"].iter().any(|u| r.from == *u || r.to == *u)) {
        let (route, _, _) = route_run(&site, run);
        let (end, port) = if run.to.starts_with("air_handler_g") {
            (*route.points.last().expect("a route has points"), run.b)
        } else {
            (route.points[0], run.a)
        };
        assert!(port.y - o.y > 2.75, "{} {} -> {}: the port at {:.2} m is under the slabs' 2.75, this proves nothing", run.kind, run.from, run.to, port.y - o.y);
        assert!(
            (end - port).length() < 1e-3,
            "{} {} -> {} ends at {:.2} m, its port is at {:.2} m",
            run.kind,
            run.from,
            run.to,
            end.y - o.y,
            port.y - o.y
        );
        checked += 1;
    }
    assert_eq!(checked, 4, "the two-storey homestead runs power and water to g1 and g2");
}

/// THE GROW AREAS IN SIGHT (2026-10-31, docs/design/farm-clock.md, the readers): the plant meshes
/// keep only these within a second of now. A camera on the home's floor looking north sees the
/// tower ahead (and, as the first column of its design, the design's id) and not the bed behind
/// it; turned south it sees the bed and not the tower. Seen red 2026-10-31 with `areas_in_sight`
/// answering every machine (the plant meshes' ask as it was, the whole home): "the bed behind the
/// camera is not in sight".
#[test]
fn the_areas_in_sight_are_the_machines_in_the_view() {
    use humanity_terrain::planet_chunks::FrustumPlanes;
    let spot = |ty: &str, id: &str, z: f32| GrowSpot { ty: ty.into(), id: id.into(), pos: Vec3::new(0.0, 0.0, z), yaw: 0.0, top_y: 2.0, size: (1.0, 2.0, 1.0), helix: None };
    let spots = vec![spot("aeroponic_tower_nutrition", "ntower_0", -20.0), spot("raised_bed", "raised_bed_1", 20.0)];
    let eye = Vec3::new(0.0, 1.7, 0.0);
    // The camera's own projection: reverse-Z perspective (renderer/camera.rs).
    let proj = glam::camera::rh::proj::directx::perspective(70f32.to_radians(), 16.0 / 9.0, 10_000.0, 0.05);
    let look = |at: Vec3| FrustumPlanes::from_view_proj(&(proj * glam::camera::rh::view::look_at_mat4(eye, at, Vec3::Y)).as_dmat4());
    let north = areas_in_sight(&spots, &look(Vec3::new(0.0, 1.7, -10.0)));
    assert!(north.contains(&"ntower_0".to_string()) && north.contains(&"nutrition".to_string()), "the tower ahead, and its design: {north:?}");
    assert!(!north.contains(&"raised_bed_1".to_string()), "the bed behind the camera is not in sight: {north:?}");
    let south = areas_in_sight(&spots, &look(Vec3::new(0.0, 1.7, 10.0)));
    assert_eq!(south, vec!["raised_bed_1".to_string()], "turned round, only the bed");
}

/// THE FARM IS SEEN WHOLE THROUGH A CAMERA SCREEN OR ON THE MAPS PAGE (2026-10-31, the critic's
/// F2). The plant meshes keep only the areas in the player's own view within a second of now, but
/// plants are also seen on a camera post's screen (the post looks wherever it stands) and on the
/// Maps page (its world layer and a level's plan tiles draw them): with "Garden updates: every
/// hour", a bed seen only on a security camera changed stage up to an hour late. While a camera
/// screen's picture is live (rendered within the last second; it renders at most 10 times a second
/// while framed) or the Maps page draws the world, the whole farm is looked at. Seen red 2026-10-31
/// with the rule answering the player's own view only: "a camera picture rendered a fifth of a
/// second ago is being watched".
#[test]
fn a_live_camera_screen_or_the_maps_page_sees_the_whole_farm() {
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let ago = |ms: u64| now.checked_sub(Duration::from_millis(ms));
    assert!(!seen_whole(Vec::<Option<Instant>>::new(), now, false), "with no camera screen and no map, the player's own view only");
    assert!(!seen_whole([None], now, false), "a camera screen never rendered shows nothing");
    assert!(seen_whole([None, ago(200)], now, false), "a camera picture rendered a fifth of a second ago is being watched");
    assert!(!seen_whole([ago(5_000)], now, false), "one last rendered five seconds ago is not (its screen is out of the frame)");
    assert!(seen_whole([ago(5_000)], now, true), "the Maps page drawing the world");
}
