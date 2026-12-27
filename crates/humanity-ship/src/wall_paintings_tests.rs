//! Tests of wall_paintings.rs, on the shipped halls and homes.

use super::*;
use crate::gardens::{GardenPlan, GroundArea, Side};
use crate::ring_plots::{SharedPlaces, PLOT_KIND};
use crate::ship_structure::HomeDesign;

/// As large as the shipped paintings are.
const SIZES_M: [(f32, f32); 8] = [(4.8, 3.0), (5.6, 3.0), (5.6, 3.0), (3.6, 3.0), (4.6, 2.6), (5.6, 2.8), (2.8, 3.0), (2.8, 2.8)];

/// Main Street's shared places: their ids, their bodies, and their walls where the town has them.
fn halls() -> Vec<(String, HomeStructure)> {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let places = SharedPlaces::load(&data).expect("the shipped places read").places;
    places.into_iter().map(|p| (p.zone.id.clone(), p.zone.body)).collect()
}

/// The shipped homes a plot is dealt one of.
fn homes() -> Vec<(&'static str, &'static HomeStructure)> {
    HomeDesign::built_in_of(PLOT_KIND).filter_map(|id| Some((id, &HomeDesign::built_in_ref(id)?.body))).collect()
}

/// A BARE WALL IS BARE: no door or window in it, no wall across it, open ground before it, its face looking at who stands there; and the
/// town's halls have a good many, some long enough for a row.
/// Seen red (2026-12-26) with the openings forgotten: "commons: a door or a window at [27.5, 1.925, -0.020000003]"
#[test]
fn a_bare_wall_is_bare() {
    let mut town = Vec::new();
    for (id, body) in halls().iter().map(|(id, b)| (id.as_str(), b)).chain(homes()) {
        let start = std::time::Instant::now();
        let walls = body.bare_walls();
        println!("{id}, {} walls, {:.2} ms: {}", body.walls.len(), start.elapsed().as_secs_f64() * 1000.0, walls.iter().map(|w| format!("{:.1} by {:.1} m at ({:.1}, {:.1})", w.wide, w.high, w.at.x, w.at.z)).collect::<Vec<_>>().join("; "));
        for w in &walls {
            assert!(w.wide >= LEAST_M.0 && w.high >= LEAST_M.1 && (w.right.cross(Vec3::Y) - w.out).length() < 1.0e-5, "{id}: {w:?}");
            for k in 0..=20 {
                let p = w.at + w.right * (w.wide * (k as f32 / 20.0 - 0.5));
                assert!(!body.roofed(p + w.out * 0.5) && body.roofed(p - w.out * 0.6), "{id}: {p} is not an outside wall's face");
                for wall in &body.walls {
                    let (a, along, len, half) = line(wall);
                    let off = Vec3::new(p.x - a.x, 0.0, p.z - a.z);
                    let s = off.dot(along);
                    let beside = (off - along * s).length();
                    let open = wall.openings.iter().any(|o| s > o.at && s < o.at + o.width) && wall.base < 0.1;
                    assert!(!(open && beside < half + 0.05), "{id}: a door or a window at {p}");
                    assert!(!(beside < half - 0.03 && s > 0.0 && s < len && wall.top() > FOOT_M + 0.1 && wall.base < 2.0), "{id}: {p} is in a wall");
                }
            }
        }
        if homes().iter().any(|h| h.0 == id) {
            assert!(!walls.is_empty(), "{id} has no wall for a painting");
        } else {
            town.extend(walls);
        }
    }
    assert!(town.len() >= 12, "the town has {} bare walls", town.len());
    assert!(town.iter().any(|w| w.wide > 12.0), "none long enough for a row");
}

/// Whether `area`, in a garden whose room begins at `corner`, is a flower border with its tall back against `wall`.
fn border_before(wall: &BareWall, corner: Vec3, area: &GroundArea) -> bool {
    let (lo, hi) = (corner + Vec3::new(area.from.0, 0.0, area.from.1), corner + Vec3::new(area.to.0, 0.0, area.to.1));
    let (back, middle) = match area.back {
        Side::HighZ => (Vec3::Z, Vec3::new(0.5 * (lo.x + hi.x), 0.0, hi.z)),
        Side::LowZ => (Vec3::NEG_Z, Vec3::new(0.5 * (lo.x + hi.x), 0.0, lo.z)),
        Side::HighX => (Vec3::X, Vec3::new(hi.x, 0.0, 0.5 * (lo.z + hi.z))),
        Side::LowX => (Vec3::NEG_X, Vec3::new(lo.x, 0.0, 0.5 * (lo.z + hi.z))),
    };
    let (off, long) = (middle - wall.at, (hi - lo).dot(wall.right).abs());
    area.look == "garden_border" && wall.out.dot(back) < -0.9 && off.dot(wall.out).abs() < 0.7 && off.dot(wall.right).abs() < 0.5 * (wall.wide + long)
}

/// NO PAINTING HANGS BEHIND FLOWERS: hollyhocks and climbing roses stand against some walls of a garden, its own house's or, over the plot's
/// edge, the next one's (the borders of data/homes/gardens, `back`). The walls found today are all elsewhere; a new garden or a
/// new home that changes it is told here.
/// Seen red (2026-12-26) with a border moved there: "homestead: the border of lawn_and_beds at (0.0, 35.0) stands before the wall for a painting"
#[test]
fn no_painting_hangs_behind_a_flower_border() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let plans = GardenPlan::load_all(&data);
    // The wall to the right of home 1's gate, which has one before it: what is looked for is found.
    let by_the_gate = BareWall { at: Vec3::new(5.0, 1.9, 34.0), right: Vec3::NEG_X, out: Vec3::NEG_Z, wide: 4.0, high: 2.0 };
    let mut borders = 0;
    let mut before_the_gate_wall = 0;
    for (id, body) in homes() {
        let walls = body.bare_walls();
        for (garden, plan) in &plans {
            let Some(room) = body.zones.iter().find(|z| z.id == plan.zone) else { continue };
            for area in plan.ground.iter().filter(|a| a.look == "garden_border") {
                borders += 1;
                let own = Vec3::from(room.origin);
                before_the_gate_wall += usize::from(border_before(&by_the_gate, own, area));
                for next in [-body.width, 0.0, body.width] {
                    if let Some(w) = walls.iter().find(|w| border_before(w, own + Vec3::X * next, area)) {
                        panic!("{id}: the border of {garden} at {:?} stands before the wall for a painting at {}", area.from, w.at);
                    }
                }
            }
        }
    }
    assert!(borders > 0 && before_the_gate_wall > 0, "{borders} borders looked at, {before_the_gate_wall} before the wall by the gate");
}

/// THEY FIT, AND THE SAME ONE NEVER HANGS BESIDE ITSELF: each lies on its wall with room on both sides, none over another, large enough for
/// its place; every painting there is hangs somewhere in the town before the walls are full of one; and everybody is dealt the same.
/// Seen red (2026-12-26) with each dealt without a look at the others: "painting 7 hangs twice, 3.0100002 m apart"
#[test]
fn paintings_fit_their_walls_and_none_hangs_beside_its_like() {
    let walls: Vec<BareWall> = halls()
        .iter()
        .enumerate()
        .flat_map(|(n, (_, b))| b.bare_walls().into_iter().map(move |w| BareWall { at: w.at + Vec3::X * (100.0 * n as f32), ..w }))
        .collect();
    for seed in 0..12 {
        let hung = hang(&walls, &SIZES_M, seed);
        assert_eq!(hung, hang(&walls, &SIZES_M, seed), "dealt otherwise a second time");
        assert!(hung.len() >= walls.len(), "{} paintings on {} walls", hung.len(), walls.len());
        for which in 0..SIZES_M.len() {
            assert!(hung.iter().any(|h| h.which == which), "painting {which} hangs nowhere");
        }
        for (n, h) in hung.iter().enumerate() {
            let (wide, high) = (h.size * SIZES_M[h.which].0, h.size * SIZES_M[h.which].1);
            let on = |w: &&BareWall| w.out == h.out && (h.at - w.at).dot(w.out).abs() < 1.0e-3 && (h.at - w.at).dot(w.right).abs() + 0.5 * wide < 0.5 * w.wide + 1.0e-3;
            let wall = walls.iter().find(on).unwrap_or_else(|| panic!("{h:?} hangs on no wall"));
            assert!(high <= wall.high + 1.0e-3 && high >= FILLS * wall.high - 1.0e-3 && (SIZES.0..=SIZES.1).contains(&h.size), "{h:?} on {wall:?}");
            for other in &hung[n + 1..] {
                let apart = other.at.distance(h.at);
                assert!(other.out != h.out || (other.at - h.at).dot(h.out).abs() > 0.01 || apart > 0.5 * (wide + other.size * SIZES_M[other.which].0) + 0.2, "{h:?} and {other:?} lie over each other");
                assert!(other.which != h.which || apart > 8.0, "painting {} hangs twice, {apart} m apart", h.which);
            }
        }
    }
}

/// THE ONE A PERSON CHOSE HANGS ON THEIR HOME, whichever it is: on a wall of its own, within it, and on no other where it would be larger. A
/// home without a bare wall has none, and neither has one whose walls are too small.
/// Seen red (run 52050443850) with the smallest wall taken: "homestead: painting 3 would be larger elsewhere"
#[test]
fn a_chosen_painting_hangs_where_it_is_the_largest() {
    let mut hangs = 0;
    for (name, home) in homes() {
        let walls = home.bare_walls();
        for (which, size_m) in SIZES_M.iter().enumerate() {
            let Some(h) = hang_picked(&walls, which, *size_m) else { continue };
            let wall = walls.iter().find(|w| w.at == h.at).unwrap_or_else(|| panic!("{name}: {h:?} hangs on no wall of it"));
            assert!(h.which == which && h.size * size_m.0 <= wall.wide + 1.0e-3 && h.size * size_m.1 <= wall.high + 1.0e-3, "{name}: {h:?} on {wall:?}");
            assert!(walls.iter().all(|w| (w.wide / size_m.0).min(w.high / size_m.1).min(SIZES.1) <= h.size), "{name}: painting {which} would be larger elsewhere");
            hangs += 1;
        }
    }
    assert!(hangs > 0, "no home takes any");
    let small = BareWall { at: Vec3::ZERO, right: Vec3::X, out: Vec3::Z, wide: 1.8, high: 1.6 };
    assert_eq!((hang_picked(&[], 0, SIZES_M[0]), hang_picked(&[small], 0, (4.8, 3.0))), (None, None));
}

/// SOME HOMES HAVE ONE, and most have none: quiet places too. A home that has one has it on a wall of its own.
/// Seen red (2026-12-26) with twice the chance: "543 of 600 homes have a painting"; and with back walls left out: "0 of 600 homes have a painting"
#[test]
fn some_homes_have_a_painting() {
    let homes = homes();
    let mut have = 0;
    for n in 0..600u64 {
        let walls = homes[n as usize % homes.len()].1.bare_walls();
        if let Some(h) = hang_at_home(&walls, &SIZES_M, seed(&[0, n / 7, n])) {
            assert!(walls.iter().any(|w| w.at == h.at), "{h:?} hangs on no wall of its home");
            have += 1;
        }
    }
    assert!((120..=330).contains(&have), "{have} of 600 homes have a painting");
}
