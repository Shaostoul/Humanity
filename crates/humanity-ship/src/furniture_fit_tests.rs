//! FURNITURE AGAINST ITS WALL (2026-11-14, BUG-309, found by BUG-306's furniture reader): every piece placed in every
//! shipped home design stands flush against the wall it was put against, and none stands in a wall.
//!
//! Seen by the storeys rig's furniture reader (scripts/lib/home-furniture.js) that day: the
//! homestead's dressing-room mirror (mirror_2, data/machines/home.ron) hung at x 44.75 with the face
//! of the upper wall U7 at 44.95, 0.185 m out in the air, and stopped a body before the wall did;
//! the bedroom's shelf (shelf_6) stood 0.08 m into the bedroom's east wall. Nothing caught either:
//! `every_placed_machine_stands_inside_the_room_it_names` holds a piece's centre in its room, not
//! its sides against the walls, and since 2026-11-13 the player's walk stops at every piece
//! (`Footprint::of_placed`), so a piece off its wall is a ledge in the air a body walks into.
//!
//! The rule, over what the game draws and collides with (`MachineHome::placements` in the home's
//! zone, the 0.3 m clamp included, turned into `Footprint::of_placed`'s box, against the walls of
//! `wall_collision::wall_segments`, each between its heights):
//! - **No piece stands in a wall** by more than `TOL_M`: its box (a cylinder's or a sphere's
//!   circle) overlaps no wall's thickness at the heights both stand at.
//! - **A piece put against a wall is flush with it**: a piece on the floor with a side parallel to
//!   a wall face and within `CATCH_M` of it stands within `TOL_M` of where it meets that wall (a gap
//!   of a few centimetres behind a wardrobe or a shelf is a placement error, not a choice).
//!   **Where it meets the wall is the skirting's face** (room finishes rung 1 met furniture,
//!   2026-11-15): the skirting swept along that face where the piece stands (`room_trim::runs`,
//!   the face's finish resolved as the bake resolves it: wall side, room, purpose default) stands
//!   the piece off the wall by the profile's depth, as real furniture stands; a piece whose model
//!   leaves room for it (`MachineDef::clears_skirting`: legs, a recessed plinth) and a face with no
//!   skirting (a wet room, a garden) stand at the wall face itself. Into the skirting is as wrong as
//!   off it.
//! - **A piece off the floor hangs on a wall** (a mirror, a wall-hung basin, a wall screen): it has
//!   a wall face parallel to one of its sides, alongside it, within `TOL_M`. Nothing holds a mirror
//!   up 0.185 m out from the wall.
//!
//! Every shipped design is checked with every household's machine file its starts give it
//! (data/homes/starts.ron), so a new home or a new household is checked by being added.

use crate::crowd_nav::Footprint;
use crate::machines::{MachineHome, PlacedMachine, ZoneRect};
use crate::room_finishes::ProfileKind;
use crate::room_casings::Frame;
use crate::room_trim::{layout, runs, Run};
use crate::ship_structure::HomeDesign;
use crate::starts::Starts;
use crate::wall_collision::{wall_segments, SegmentKind, WallSegment};
use std::collections::{BTreeSet, HashMap};

/// How far a piece may stand off the wall it is against, or into a wall, and still be right: a few
/// millimetres, the rounding of a hand-typed offset (44.935 for 44.95 less half of 0.03).
const TOL_M: f32 = 0.005;
/// A piece on the floor whose side is parallel to a wall face and this close to it was put against
/// that wall. Further off is a choice (a chair pulled out, a bed with a walkway beside it).
const CATCH_M: f32 = 0.10;
/// A piece whose foot is this far over its storey's floor is off the floor: it stands on another
/// piece (a monitor on a desk, a router on a shelf) or it hangs.
const HANG_M: f32 = 0.05;
/// A hanging piece with a side parallel to a wall face and this close to it hangs on that wall (the
/// mirror was 0.185 m off). Further from every wall it hangs from something else (a ceiling unit, a
/// clip-on fan), which is not this check's.
const HANG_CATCH_M: f32 = 0.30;
/// How much of a piece's side must run alongside a wall for the wall to be the one it is against.
const ALONGSIDE_M: f32 = 0.05;
/// Two directions are parallel within this sine (about 1 degree).
const PARALLEL_SIN: f32 = 0.0175;
/// A skirting run lies on a wall's face when both its ends are this close to the face's plane: the
/// trim's outline and the walls' collision are drawn from the same feet, so they meet to float error.
const FACE_M: f32 = 0.002;

fn repo() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT"))
}

/// The shipped design of a kind, as the checkout holds it; None when the file is absent (a start
/// not offered yet, the apartment).
fn shipped_design(kind: &str) -> Option<HomeDesign> {
    let p = repo().join("data").join("homes").join("shipped").join(format!("{kind}.ron"));
    let text = std::fs::read_to_string(&p).ok()?;
    Some(ron::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display())))
}

/// Every (design, machine file) the starts ship: each start's design with each of its households' machine
/// files, once each; and every other house of its kind, which the household can move into (`moved_in`).
fn shipped_homes() -> Vec<(String, HomeDesign, String)> {
    let starts = Starts::load(&repo().join("data"));
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for s in &starts.starts {
        let Some(design) = shipped_design(&s.design) else {
            assert!(!s.offered, "start {} is offered but data/homes/shipped/{}.ron is missing", s.id, s.design);
            continue;
        };
        for h in &s.households {
            let file = repo().join("data").join("machines").join(&h.machines);
            if !file.exists() {
                assert!(!s.offered, "start {} is offered but its household {} names data/machines/{}, which is missing", s.id, h.id, h.machines);
                continue;
            }
            if seen.insert((s.design.clone(), h.machines.clone())) {
                out.push((s.design.clone(), design.clone(), h.machines.clone()));
                for id in HomeDesign::built_in_of(&design.kind).filter(|id| *id != s.design) {
                    out.push((id.to_string(), shipped_design(id).expect("a house in the exe has its file"), h.machines.clone()));
                }
            }
        }
    }
    // And the two-storey homestead with the acre's two households (`crate::test_homes`, 2026-12-18).
    for file in crate::test_homes::TWO_STOREY_HOUSEHOLDS {
        out.push((crate::test_homes::TWO_STOREY_KIND.to_string(), crate::test_homes::two_storey_homestead(), file.to_string()));
    }
    out
}

/// Household `file` as it stands in `design`, the house `id`: its file, laid out for its start's house,
/// moved into any other of the kind (`house_move`).
fn moved_in(id: &str, design: &HomeDesign, file: &str) -> MachineHome {
    let load = || MachineHome::load(&repo().join("data").join("machines").join(file)).unwrap_or_else(|| panic!("data/machines/{file} parses"));
    let mut home = load();
    if id != design.kind && HomeDesign::built_in_of(&design.kind).any(|d| d == id) {
        let first = shipped_design(&design.kind).expect("a kind has its first house");
        crate::house_move::furnish(&mut home, &load(), &first, &first, &first, design);
    }
    home
}

/// The household's pieces in the home's own zone as the game draws them (`placements`, with the
/// home's zone at the design's origin, so the 0.3 m clamp applies as in the game).
fn placed(design: &HomeDesign, home: &MachineHome) -> Vec<PlacedMachine> {
    placed_in(design, home, "home")
}

/// `placed` for the pieces in zone `zone`, standing in `design`'s body (the home pod's, `pod_design`).
fn placed_in(design: &HomeDesign, home: &MachineHome, zone: &str) -> Vec<PlacedMachine> {
    let b = &design.body;
    let zones = vec![ZoneRect { id: zone.into(), origin: (0.0, 0.0, 0.0), size: (b.width, b.depth, b.height), frame: design.machine_frame(), half_turn: false }];
    let in_home: BTreeSet<String> = home.all_instances().into_iter().filter(|i| i.zone == zone).map(|i| i.id).collect();
    home.placements(&HashMap::new(), Some(&zones)).into_iter().filter(|p| in_home.contains(&p.id)).collect()
}

/// THE HOME POD as a design of its own (2026-12-18, ring_plots `HomePod`): its body, its pieces
/// measured from its corner (no trunk), so the household's pod rows (zone `home-pod`) are checked
/// against its walls as the home's are against the home's.
fn pod_design(like: &HomeDesign) -> HomeDesign {
    let pod = crate::ring_plots::HomePod::load(&repo().join("data")).expect("data/ship/home_pod.ron loads");
    body_design(like, pod.body)
}

/// A body as a design of its own, its pieces measured from its corner (no trunk).
fn body_design(like: &HomeDesign, body: crate::home_structure::HomeStructure) -> HomeDesign {
    let mut d = like.clone();
    d.body = body;
    d.trunk = (0.0, 0.0);
    d
}

/// A footprint's corners, world (home-local) x and z, as `Footprint::walls` turns them.
fn corners(f: &Footprint) -> [(f32, f32); 4] {
    let (s, c) = f.yaw.sin_cos();
    let world = |lx: f32, lz: f32| (f.centre.0 + c * lx + s * lz, f.centre.1 - s * lx + c * lz);
    let (hx, hz) = f.half;
    [world(-hx, -hz), world(hx, -hz), world(hx, hz), world(-hx, hz)]
}

/// True when the point (x, z) is on the footprint, plan view.
fn covers(f: &Footprint, at: (f32, f32)) -> bool {
    let (s, c) = f.yaw.sin_cos();
    let (dx, dz) = (at.0 - f.centre.0, at.1 - f.centre.1);
    // Turned back by the yaw: the inverse of `corners`' turn.
    let (lx, lz) = (c * dx - s * dz, s * dx + c * dz);
    lx.abs() <= f.half.0 + TOL_M && lz.abs() <= f.half.1 + TOL_M
}

/// One piece beside one wall: how far its nearest side stands off the wall's face (negative: into
/// the wall), how much of it runs alongside the wall, and whether a side of it is parallel to the
/// wall. None when the two stand at different heights or the piece is not alongside the wall.
struct Beside {
    gap: f32,
    along: f32,
    parallel: bool,
    /// The wall's normal toward the piece (x, z): the way to move the piece to change `gap`.
    toward: (f32, f32),
    /// The wall's direction (x, z), from its `a` to its `b`.
    u: (f32, f32),
    /// Where the piece runs along the wall: from and to, metres from the wall's `a` along `u`.
    span: (f32, f32),
}

fn beside(p: &PlacedMachine, f: &Footprint, w: &WallSegment) -> Option<Beside> {
    let overlap_y = f.y1.min(w.y1) - f.y0.max(w.y0);
    if overlap_y <= 0.01 {
        return None;
    }
    let (dx, dz) = (w.b.0 - w.a.0, w.b.1 - w.a.1);
    let len = (dx * dx + dz * dz).sqrt();
    if len < 1e-4 {
        return None;
    }
    let u = (dx / len, dz / len);
    let n = (-u.1, u.0);
    let s_of = |q: (f32, f32)| (q.0 - w.a.0) * u.0 + (q.1 - w.a.1) * u.1;
    let t_of = |q: (f32, f32)| (q.0 - w.a.0) * n.0 + (q.1 - w.a.1) * n.1;
    let ht = w.half_thickness;
    let round = p.shape == "cylinder" || p.shape == "sphere";
    let (smin, smax, tmin, tmax, parallel) = if round {
        let r = f.half.0;
        let (sc, tc) = (s_of(f.centre), t_of(f.centre));
        (sc - r, sc + r, tc - r, tc + r, false)
    } else {
        let cs = corners(f);
        let ss = cs.map(s_of);
        let ts = cs.map(t_of);
        let (s, c) = f.yaw.sin_cos();
        // The footprint's own x axis in the world is (c, -s); a box is parallel to the wall when
        // that axis is along the wall or across it.
        let cross = (u.0 * -s - u.1 * c).abs();
        let dot = (u.0 * c + u.1 * -s).abs();
        let parallel = cross < PARALLEL_SIN || dot < PARALLEL_SIN;
        (ss.iter().copied().fold(f32::MAX, f32::min), ss.iter().copied().fold(f32::MIN, f32::max), ts.iter().copied().fold(f32::MAX, f32::min), ts.iter().copied().fold(f32::MIN, f32::max), parallel)
    };
    let along = smax.min(len) - smin.max(0.0);
    if along <= TOL_M {
        return None;
    }
    let into = tmax.min(ht) - tmin.max(-ht);
    let (gap, toward) = if into > 0.0 {
        // In the wall: by how much, toward the side the piece's middle is on.
        let side = if t_of(f.centre) >= 0.0 { 1.0 } else { -1.0 };
        (-into, (n.0 * side, n.1 * side))
    } else if tmin >= ht {
        (tmin - ht, n)
    } else {
        (-ht - tmax, (-n.0, -n.1))
    };
    Some(Beside { gap, along, parallel, toward, u, span: (smin.max(0.0), smax.min(len)) })
}

/// How deep the skirting is along wall `w`'s face where the piece stands (`b`, its footprint `f`):
/// the deepest skirting run (`room_trim::runs`, what the bake sweeps) lying on that face (within
/// `FACE_M` of its plane and facing the piece), running alongside the piece, between heights the
/// piece stands across. 0 where none runs: a face whose finish has none, a doorway, a hanging piece
/// over the skirting's top.
fn skirting_depth(trim: &[Run<'static>], w: &WallSegment, b: &Beside, f: &Footprint) -> f32 {
    let face = (w.a.0 + b.toward.0 * w.half_thickness, w.a.1 + b.toward.1 * w.half_thickness);
    let off = |q: glam::Vec2| (q.x - face.0) * b.toward.0 + (q.y - face.1) * b.toward.1;
    let along = |q: glam::Vec2| (q.x - w.a.0) * b.u.0 + (q.y - w.a.1) * b.u.1;
    trim.iter()
        .filter(|r| r.kind == ProfileKind::Skirting)
        .filter(|r| r.n.x * b.toward.0 + r.n.y * b.toward.1 > 0.99 && off(r.a).abs() < FACE_M && off(r.b).abs() < FACE_M)
        .filter(|r| {
            let (s0, s1) = (along(r.a).min(along(r.b)), along(r.a).max(along(r.b)));
            s1.min(b.span.1) - s0.max(b.span.0) > TOL_M
        })
        .filter(|r| f.y0 < r.y + r.profile.height() && f.y1 > r.y)
        .map(|r| r.profile.depth())
        .fold(0.0, f32::max)
}

/// The wall a segment is, for a message: its ends, rounded to the centimetre.
fn wall_name(w: &WallSegment) -> String {
    format!("the wall from ({:.2}, {:.2}) to ({:.2}, {:.2}) ({:.2} to {:.2} m up)", w.a.0, w.a.1, w.b.0, w.b.1, w.y0, w.y1)
}

/// Where the piece's centre stands flush: moved along the wall's normal until it stands `at` off
/// the wall's face (the skirting's depth, or 0).
fn flush_at(p: &PlacedMachine, b: &Beside, at: f32) -> String {
    let d = b.gap - at;
    format!("({:.3}, {:.3})", p.pos.0 - b.toward.0 * d, p.pos.2 - b.toward.1 * d)
}

/// The problems of one household's pieces in one design (each names the piece, the wall, how far
/// off or in, and where its centre would stand flush). `skirting` false checks against the wall
/// faces alone, the rule before room finishes (the red twin of the skirting test).
fn fit_problems_with(kind: &str, design: &HomeDesign, file: &str, home: &MachineHome, skirting: bool) -> Vec<String> {
    fit_problems_in(kind, design, file, home, skirting, "home")
}

/// `fit_problems_with` for the pieces of zone `zone` (`placed_in`).
fn fit_problems_in(kind: &str, design: &HomeDesign, file: &str, home: &MachineHome, skirting: bool, zone: &str) -> Vec<String> {
    let walls: Vec<WallSegment> = wall_segments(&design.body)
        .into_iter()
        .filter(|w| matches!(w.kind, SegmentKind::Wall | SegmentKind::Lintel) && w.half_thickness > 0.004)
        .collect();
    // The trim the bake sweeps along this design's rooms (a design alone has no shell cuts: those
    // come from the plots beside it on the ship, and a piece never stands in a doorway).
    let trim: Vec<Run<'static>> = if skirting { runs(&design.body, &[]) } else { Vec::new() };
    let types = home.instance_types();
    let floors: Vec<f32> = design.body.storeys().iter().map(|s| s.floor).collect();
    let pieces = placed_in(design, home, zone);
    let prints: Vec<Footprint> = pieces.iter().map(Footprint::of_placed).collect();
    let mut out = Vec::new();
    for (i, p) in pieces.iter().enumerate() {
        let f = prints[i];
        let floor = floors.iter().copied().filter(|fl| *fl <= f.y0 + 0.02).fold(0.0, f32::max);
        let off_floor = f.y0 > floor + HANG_M;
        // Off the floor and standing on another piece (its foot on that piece's top, its middle
        // over it): it is that piece's, not a wall's, so only the in-a-wall half of the rule holds.
        let rests = off_floor && prints.iter().enumerate().any(|(j, g)| j != i && (g.y1 - f.y0).abs() <= 0.02 && covers(g, f.centre));
        let hangs = off_floor && !rests;
        let round = p.shape == "cylinder" || p.shape == "sphere";
        let clears = types.get(&p.id).and_then(|t| home.catalog.get(t)).is_some_and(|d| d.clears_skirting);
        // The nearest wall a hanging piece could hang on: its gap and what to say of it.
        let mut mount: Option<(f32, String)> = None;
        for w in &walls {
            let Some(b) = beside(p, &f, w) else { continue };
            if b.gap < -TOL_M {
                out.push(format!("{kind} / {file}: {} ({}) stands {:.3} m into {}; flush, its centre is at {}", p.id, p.shape, -b.gap, wall_name(w), flush_at(p, &b, 0.0)));
                continue;
            }
            if rests || round || !b.parallel || b.along < ALONGSIDE_M {
                continue;
            }
            // Where this piece meets this wall: the skirting's face, unless its model clears it.
            let meet = if clears { 0.0 } else { skirting_depth(&trim, w, &b, &f) };
            if hangs {
                if mount.as_ref().map_or(true, |m| b.gap < m.0) {
                    mount = Some((b.gap, format!("{}; flush, its centre is at {}", wall_name(w), flush_at(p, &b, meet))));
                }
            } else if b.gap < meet - TOL_M {
                out.push(format!("{kind} / {file}: {} stands {:.3} m into the {:.3} m skirting of {}; flush, its centre is at {}", p.id, meet - b.gap, meet, wall_name(w), flush_at(p, &b, meet)));
            } else if b.gap > meet + TOL_M && b.gap <= meet + CATCH_M {
                let against = if meet > 0.0 { format!("the {meet:.3} m skirting of ") } else { String::new() };
                out.push(format!("{kind} / {file}: {} stands {:.3} m off {against}{}; flush, its centre is at {}", p.id, b.gap - meet, wall_name(w), flush_at(p, &b, meet)));
            }
        }
        if let Some((g, on)) = mount.filter(|m| m.0 > TOL_M && m.0 <= HANG_CATCH_M) {
            out.push(format!("{kind} / {file}: {} hangs {:.2} m over its floor, {:.3} m off {on}", p.id, f.y0 - floor, g));
        }
    }
    out
}

/// The problems of one household's pieces in one design, against the skirting (the rule).
fn fit_problems(kind: &str, design: &HomeDesign, file: &str, home: &MachineHome) -> Vec<String> {
    fit_problems_with(kind, design, file, home, true)
}

/// Every problem in every shipped home with every household's machines.
fn all_problems() -> Vec<String> {
    let mut out = Vec::new();
    for (kind, design, file) in shipped_homes() {
        let home = moved_in(&kind, &design, &file);
        out.extend(fit_problems(&kind, &design, &file, &home));
    }
    out
}

/// Every piece in every shipped home flush with the wall it is against and in none.
///
/// RED on 2026-11-14's data (the 0.3 m clamp already replaced, `zone_world_pos`): 96 pieces in 9
/// machine files, 57 of them in home.ron, among them
/// "homestead / home.ron: mirror_2 hangs 1.10 m over its floor, 0.185 m off the wall from (45.00,
/// 30.00) to (45.00, 38.00) (3.00 to 6.00 m up); flush, its centre is at (44.935, 36.500)" and
/// "homestead / home.ron: shelf_6 (box) stands 0.080 m into the wall from (42.00, 35.90) to (42.00,
/// 38.00) (3.00 to 6.00 m up); flush, its centre is at (41.670, 36.600)". With the old clamp it was
/// 98, the cabin's nightstand and desk among them (pushed 0.3 m in, off the walls they were
/// written against). Each was moved to the flush centre the check names. The mirror's footprint then
/// took its model's own depth (0.266 m, bathroommirror.gltf at 0.8 m tall, not 0.03): flush as a
/// 0.03 m box, its frame stood 0.12 m inside the wall in the game. The second half moves the two
/// back on a copy (the mirror to 44.75, 0.067 m off with its real depth), so the check stays able
/// to fail.
///
/// RED again on 2026-11-15, the furniture fixes (every catalog box made its fitted model's, the
/// skirting rule): 81 findings, the bookshelves 0.10 m into their walls under their real 0.57 m
/// depth and every wall-backed piece 15 to 20 mm into the new skirting among them; each piece moved to
/// the flush centre the check names, in rounds, and the row houses' and homesteads' beds turned to
/// stand head to a wall (`a_piece_against_a_wall_stands_against_its_skirting` holds the skirting half).
#[test]
fn every_placed_piece_is_flush_with_its_wall_and_in_none() {
    let homes = shipped_homes();
    // The cell homestead with its household and the two-storey fixture with each of the acre's two
    // (the homestead's two and the cabin until 2026-12-18; eight files until the room program's six
    // drafts were deleted on 2026-12-11).
    assert!(homes.len() >= 3, "every shipped design with its households is checked, got {}", homes.len());
    let p = all_problems();
    assert!(p.is_empty(), "{} piece(s) off or into a wall:\n{}", p.len(), p.join("\n"));

    let (kind, design, file) = homes.iter().find(|(k, _, f)| k == crate::test_homes::TWO_STOREY_KIND && f == "home.ron").expect("the two-storey homestead's family home is checked");
    let mut home = MachineHome::load(&repo().join("data").join("machines").join(file)).expect("home.ron parses");
    // The x the pieces are moved to are the home's own, from its corner; a row is written from the
    // design's trunk (minimum-home rung 1).
    let frame = design.machine_frame();
    for inst in home.instances.iter_mut() {
        match inst.id.as_str() {
            "mirror_2" => inst.offset.0 = 44.75 - frame.0,
            "shelf_6" => inst.offset.0 = 41.75 - frame.0,
            _ => {}
        }
    }
    let broken = fit_problems(kind, design, file, &home);
    assert!(broken.iter().any(|p| p.contains("mirror_2 hangs") && p.contains("0.067 m off")), "a mirror off its wall is caught: {broken:?}");
    assert!(broken.iter().any(|p| p.contains("shelf_6 (box) stands 0.080 m into")), "a shelf in its wall is caught: {broken:?}");
}

/// A PIECE AGAINST A WALL STANDS AGAINST THE WALL'S SKIRTING (room finishes rung 1 met furniture,
/// 2026-11-15). The homestead study's tall bookshelf (bookshelf_5, data/machines/home.ron), backed
/// onto the east shell upstairs where the study's skirting runs (ogee_170, the deepest profile in
/// data/blueprints/room_finishes.ron, 0.020 m from the wall), stands with its back 0.020 m off the
/// wall's face, on the skirting's face. Moved back to the wall's face on a copy, the rule says it
/// stands 0.020 m into the skirting; and the old wall-face rule (`fit_problems_with(.., false)`)
/// fails on the shipped placements.
///
/// Seen red 2026-11-15 with the old wall-face rule on the re-placed data: 83 findings (a piece in a
/// corner counts once per wall), among them "homestead / home.ron: bookshelf_5 stands 0.020 m off the
/// wall from (55.00, 0.00) to (55.00, 89.00) (0.00 to 6.00 m up); flush, its centre is at (54.685,
/// 32.000)".
#[test]
fn a_piece_against_a_wall_stands_against_its_skirting() {
    let homes = shipped_homes();
    let (kind, design, file) = homes.iter().find(|(k, _, f)| k == crate::test_homes::TWO_STOREY_KIND && f == "home.ron").expect("the two-storey homestead's family home is checked");
    let mut home = MachineHome::load(&repo().join("data").join("machines").join(file)).expect("home.ron parses");
    let walls: Vec<WallSegment> = wall_segments(&design.body).into_iter().filter(|w| matches!(w.kind, SegmentKind::Wall | SegmentKind::Lintel) && w.half_thickness > 0.004).collect();
    let trim = runs(&design.body, &[]);
    let p = placed(design, &home).into_iter().find(|p| p.id == "bookshelf_5").expect("bookshelf_5 is placed");
    let f = Footprint::of_placed(&p);
    let (w, b) = walls
        .iter()
        .filter_map(|w| beside(&p, &f, w).map(|b| (w, b)))
        .filter(|(_, b)| b.parallel && b.along >= ALONGSIDE_M && b.gap.abs() <= CATCH_M)
        .min_by(|x, y| x.1.gap.total_cmp(&y.1.gap))
        .expect("bookshelf_5 stands against a wall");
    let depth = skirting_depth(&trim, w, &b, &f);
    assert!((depth - 0.020).abs() < 1e-4, "the study's ogee_170 skirting stands 0.020 m off {} where bookshelf_5 is, not {depth:.4} m", wall_name(w));
    assert!((b.gap - depth).abs() <= TOL_M, "bookshelf_5 stands {:.3} m off {}, on a {depth:.3} m skirting's face", b.gap, wall_name(w));

    let old = fit_problems_with(kind, design, file, &home, false);
    assert!(old.iter().any(|m| m.contains("bookshelf_5 stands 0.020 m off the wall")), "the wall-face rule would have it against the wall: {old:?}");

    // Back against the wall's face, as the wall-face rule placed it: into the skirting.
    let shift = (b.toward.0 * b.gap, b.toward.1 * b.gap);
    for inst in home.instances.iter_mut().filter(|i| i.id == "bookshelf_5") {
        inst.offset.0 -= shift.0;
        inst.offset.2 -= shift.1;
    }
    let moved = fit_problems(kind, design, file, &home);
    assert!(moved.iter().any(|m| m.contains("bookshelf_5 stands 0.020 m into the 0.020 m skirting")), "a piece against the wall's face stands in its skirting: {moved:?}");
}

/// The boxes a casing's parts fill: (along its face's line, from s to s), how far off the face,
/// (between heights): the two legs and the head, a window's stool and apron or its bottom piece.
fn casing_boxes(f: &Frame) -> Vec<((f32, f32), f32, (f32, f32))> {
    let (w, d) = (f.width, f.casing.depth());
    let mut out = vec![((f.s0 - w, f.s0), d, (f.foot(), f.top + w)), ((f.s1, f.s1 + w), d, (f.foot(), f.top + w)), ((f.s0 - w, f.s1 + w), d, (f.top, f.top + w))];
    if !f.door {
        match (f.sill, f.stool_under()) {
            (Some(sill), Some(under)) => {
                out.push(((f.s0 - w - f.horn, f.s1 + w + f.horn), sill.depth(), (under, f.bottom)));
                if f.apron {
                    out.push(((f.s0 - w, f.s1 + w), d, (under - w, under)));
                }
            }
            _ => out.push(((f.s0 - w, f.s1 + w), d, (f.bottom - w, f.bottom))),
        }
    }
    out
}

/// Every piece standing in a door's or a window's casing (room finishes rung 2): a piece whose box
/// takes in a point of a casing part's box (sampled along it and through its depth) at heights both
/// stand across, by more than `TOL_M`.
fn casing_problems(kind: &str, design: &HomeDesign, file: &str, home: &MachineHome) -> Vec<String> {
    casing_problems_in(kind, design, file, home, "home")
}

/// `casing_problems` for the pieces of zone `zone` (`placed_in`).
fn casing_problems_in(kind: &str, design: &HomeDesign, file: &str, home: &MachineHome, zone: &str) -> Vec<String> {
    let frames = layout(&design.body, &[]).frames;
    let mut out = Vec::new();
    for p in placed_in(design, home, zone) {
        let f = Footprint::of_placed(&p);
        let hit = frames.iter().find(|fr| {
            casing_boxes(fr).into_iter().any(|((a0, a1), depth, (y0, y1))| {
                f.y0 < y1 - 0.01
                    && f.y1 > y0 + 0.01
                    && (0..=4).any(|i| {
                        (0..=2).any(|j| {
                            let q = fr.origin + fr.dir * (a0 + (a1 - a0) * i as f32 / 4.0) + fr.n * (depth * (0.1 + 0.4 * j as f32));
                            f.distance(q.x, q.y) < -TOL_M
                        })
                    })
            })
        });
        if let Some(fr) = hit {
            let c = fr.origin + fr.dir * ((fr.s0 + fr.s1) * 0.5);
            out.push(format!("{kind} / {file}: {} stands in the casing of the {} at ({:.2}, {:.2}), {:.2} m wide", p.id, if fr.door { "door" } else { "window" }, c.x, c.y, fr.s1 - fr.s0));
        }
    }
    out
}

/// NO PIECE STANDS IN A DOOR'S OR A WINDOW'S CASING (room finishes rung 2 met furniture,
/// 2026-11-15): casings changed no piece's place, so every piece of every shipped home with every
/// household stands clear of every casing, stool and apron. Moved on a copy to stand across a
/// door's casing, a piece is caught.
///
/// RED on 2026-11-15's data, the first run: "homestead / home.ron: shower_2 stands in the casing of
/// the window at (51.70, 30.05), 1.40 m wide" (and home_solo.ron's), the shower room's high window
/// (sill 1.7 m) over the shower in its corner, whose stool's horn stood 43 mm into the shower's box.
/// Casings move no furniture, so the window moved instead: 0.1 m east (data/homes/homestead.ron
/// and its shipped copy), clear by 57 mm. The moved-piece half seen red with `casing_problems`
/// sampling no points: "a piece standing across a door's casing is caught: []".
#[test]
fn no_piece_stands_in_a_casing() {
    let mut out = Vec::new();
    for (kind, design, file) in shipped_homes() {
        let home = moved_in(&kind, &design, &file);
        out.extend(casing_problems(&kind, &design, &file, &home));
    }
    assert!(out.is_empty(), "{} piece(s) in a casing:\n{}", out.len(), out.join("\n"));

    // A floor-standing piece moved to stand across a ground-floor door's casing, on a copy.
    let homes = shipped_homes();
    let (kind, design, file) = homes.iter().find(|(k, _, f)| k == crate::test_homes::TWO_STOREY_KIND && f == "home.ron").expect("the two-storey homestead's family home is checked");
    let mut home = MachineHome::load(&repo().join("data").join("machines").join(file)).expect("home.ron parses");
    let fr = layout(&design.body, &[]).frames.into_iter().find(|f| f.door && f.floor < 0.01).expect("a cased door downstairs");
    let p = placed(design, &home).into_iter().find(|p| p.pos.1 < 1.0 && p.shape == "box" && p.size.0 < 1.0 && p.size.2 < 1.0).expect("a small box piece on the ground floor");
    let at = fr.origin + fr.dir * (fr.s0 - fr.width * 0.5) + fr.n * (p.size.2 * 0.5);
    for inst in home.instances.iter_mut().filter(|i| i.id == p.id) {
        inst.offset.0 += at.x - p.pos.0;
        inst.offset.2 += at.y - p.pos.2;
    }
    let moved = casing_problems(kind, design, file, &home);
    assert!(moved.iter().any(|m| m.contains(&p.id)), "a piece standing across a door's casing is caught: {moved:?}");
}

/// THE HOME POD'S PIECES ARE FLUSH WITH THEIR WALLS, IN NONE, AND IN NO CASING (2026-12-18): every
/// household with rows in the home pod (zone `home-pod`, data/machines/home_cell.ron's workbench,
/// smelter, electronics bench, mushroom cabinet, battery, air scrubber, tank, recycler and
/// composter) checked in the pod's body (`pod_design`) by the rules the home's pieces are, and at
/// least the nine are there to check.
///
/// Seen red 2026-12-18 on the first rows, six findings: "pod_electronics stands 0.005 m off the
/// 0.015 m skirting of the wall from (0.00, 0.10) to (8.00, 0.10)", the composter 0.035 m off its, and
/// "pod_tank (cylinder) stands 0.200 m into the wall from (7.90, 2.75) to (7.90, 8.00)" and into
/// three more: the household's cistern is 1.8 m across, and the 1.18 m between the lift's shaft and
/// the aft wall held it nowhere. The bench and the composter moved to the flush centres named, and
/// the tank to a corner of its own (zone `pod-water`, data/ship/home_pod.ron).
#[test]
fn the_home_pods_pieces_are_flush_with_their_walls_and_in_none() {
    let zone = crate::ship_structure::HOME_POD_ZONE_ID;
    let mut out = Vec::new();
    let mut checked = 0;
    for (kind, design, file) in shipped_homes() {
        let home = moved_in(&kind, &design, &file);
        if !home.all_instances().iter().any(|i| i.zone == zone) {
            continue;
        }
        let pod = pod_design(&design);
        checked += placed_in(&pod, &home, zone).len();
        out.extend(fit_problems_in("home pod", &pod, &file, &home, true, zone));
        out.extend(casing_problems_in("home pod", &pod, &file, &home, zone));
    }
    assert!(checked >= 9, "the home pod's pieces are checked: {checked}");
    assert!(out.is_empty(), "{} piece(s) off or into a wall of the home pod:\n{}", out.len(), out.join("\n"));
}

/// THE SHARED PLACES' PIECES ARE FLUSH WITH THEIR WALLS, IN NONE, AND IN NO CASING (2026-12-22,
/// home-grid.md rung 6): every row of data/machines/ship.ron in the town centre's two blocks (zones `town-centre` and
/// `mall`) and, since 2026-12-23, in the two Commons, checked in the place's own body (data/ship/shared_places.ron) by the rules a home's pieces are.
///
/// Seen red 2026-12-22 on the first rows, 40 findings: "medbay_screen_0 (box) stands 0.012 m into the
/// wall", "bunk_gs_5 stands in the casing of the window at (0.20, 26.00)", and couches and shelves off
/// their walls. Each moved to the centre named; the barracks' windows moved between its bunks.
#[test]
fn the_shared_places_pieces_are_flush_with_their_walls_and_in_none() {
    let shared = crate::ring_plots::SharedPlaces::load(&repo().join("data")).expect("data/ship/shared_places.ron");
    let file = "ship.ron";
    let rows = MachineHome::load_file(&repo().join("data").join("machines").join(file)).expect("data/machines/ship.ron parses");
    let homestead = shipped_design("homestead").expect("the shipped homestead");
    let mut out = Vec::new();
    for (zone, least) in [("town-centre", 80), ("mall", 300), ("commons", 49), ("commons-2", 17)] {
        let body = shared.places.iter().find(|p| p.zone.id == zone).unwrap_or_else(|| panic!("no shared place {zone}")).zone.body.clone();
        let place = body_design(&homestead, body);
        let checked = placed_in(&place, &rows, zone).len();
        assert!(checked >= least, "{zone}'s pieces are checked: {checked}");
        out.extend(fit_problems_in(zone, &place, file, &rows, true, zone));
        out.extend(casing_problems_in(zone, &place, file, &rows, zone));
    }
    assert!(out.is_empty(), "{} piece(s) off or into a wall of their place:\n{}", out.len(), out.join("\n"));
}

/// NO PLACEHOLDER STANDS ON REAL FURNITURE (2027-01-01): the boxes a kind of room is filled with until it is furnished
/// (data/blueprints/zone_filler.ron) are clear of every piece that stands in the ship's shared places.
///
/// Seen red 2027-01-01: nine pink stalls stood in the medbay, three of them over its beds, drawn and not in
/// anybody's way, and hid the other player in the check where two people meet there.
#[test]
fn no_placeholder_stands_on_a_shared_place_s_furniture() {
    let shared = crate::ring_plots::SharedPlaces::load(&repo().join("data")).expect("data/ship/shared_places.ron");
    let rows = MachineHome::load_file(&repo().join("data").join("machines").join("ship.ron")).expect("data/machines/ship.ron parses");
    let homestead = shipped_design("homestead").expect("the shipped homestead");
    let (mut out, mut looked) = (Vec::new(), 0);
    for p in &shared.places {
        let (zone, body) = (p.zone.id.as_str(), &p.zone.body);
        let pieces = placed_in(&body_design(&homestead, body.clone()), &rows, zone);
        for z in &body.zones {
            let Some(filler) = crate::structure::zone_filler(&z.type_id) else { continue };
            let (w, d) = filler.footprint_in(z.size.0, z.size.2);
            for (x, zz) in filler.cells_within(z.origin.0, z.origin.2, z.size.0, z.size.2, Some((0.0, 0.0, body.width, body.depth))) {
                looked += 1;
                for m in &pieces {
                    let f = Footprint::of_placed(m);
                    let c = corners(&f);
                    let least = |k: fn(&(f32, f32)) -> f32| c.iter().map(k).fold(f32::INFINITY, f32::min);
                    let most = |k: fn(&(f32, f32)) -> f32| c.iter().map(k).fold(f32::NEG_INFINITY, f32::max);
                    let same_floor = f.y0 >= z.origin.1 - 0.1 && f.y0 < z.origin.1 + z.size.1;
                    if same_floor && least(|c| c.0) < x + w && most(|c| c.0) > x && least(|c| c.1) < zz + d && most(|c| c.1) > zz {
                        out.push(format!("{zone}: {} stands in the {} of {} at ({x:.1}, {zz:.1})", m.id, filler.mesh_kind, z.id));
                    }
                }
            }
        }
    }
    assert!(looked > 0, "no shared place has a placeholder: this test and the list's use there can go");
    assert!(out.is_empty(), "{} piece(s) inside a placeholder:\n{}", out.len(), out.join("\n"));
}

/// THE POD'S TRUNK SHAFT IS SHUT ON EVERY SIDE (2026-12-22): a wall runs the whole of each side of
/// the pod's trunk zone (its access door is in the workshop's side), straight below the house's shaft
/// (zone `room-trunk`), so the lines come down inside it.
///
/// Seen red 2026-12-22 (BUG-662), with three of its four walls 1 m along from the zone since the
/// homestead turned on its plot: "the pod's trunk shaft is open along its side from (4.3, 1.0) to
/// (5.0, 1.0)".
#[test]
fn the_pod_s_trunk_shaft_is_shut_and_below_the_house_s() {
    let pod = crate::ring_plots::HomePod::load(&repo().join("data")).expect("data/ship/home_pod.ron loads");
    let house = shipped_design("homestead").expect("the shipped homestead");
    let zone = |zones: &[crate::home_structure::Zone], id: &str| zones.iter().find(|z| z.id == id).map(|z| (z.origin.0, z.origin.2, z.size.0, z.size.2)).unwrap_or_else(|| panic!("zone {id}"));
    let (x, z, w, d) = zone(&pod.body.zones, "pod-trunk");
    let above = zone(&house.body.zones, "room-trunk");
    let under = (pod.at.0 + x, pod.at.2 + z, w, d);
    assert!([under.0 - above.0, under.1 - above.1, under.2 - above.2, under.3 - above.3].iter().all(|o| o.abs() < 0.01), "the pod's shaft at {under:?} stands under the house's at {above:?}");
    let sides = [((x, z), (x + w, z)), ((x, z + d), (x + w, z + d)), ((x, z), (x, z + d)), ((x + w, z), (x + w, z + d))];
    for (a, b) in sides {
        let shut = pod.body.walls.iter().any(|wall| {
            let on = |p: (f32, f32)| {
                let (lo, hi) = ((wall.a.0.min(wall.b.0), wall.a.1.min(wall.b.1)), (wall.a.0.max(wall.b.0), wall.a.1.max(wall.b.1)));
                p.0 >= lo.0 - 0.01 && p.0 <= hi.0 + 0.01 && p.1 >= lo.1 - 0.01 && p.1 <= hi.1 + 0.01
            };
            on(a) && on(b)
        });
        assert!(shut, "the pod's trunk shaft is open along its side from {a:?} to {b:?}");
    }
}

/// THE SHELVES OF A HOME'S STORES leave its doors free and its floor to walk on (2026-12-23), in every house of
/// the kind and in the pod below. A room of type "storage" is filled with shelving (data/blueprints/zone_filler.ron),
/// which is nobody's piece, so no other test here sees it: the barn, 8 m square, was one block of 35 units from wall
/// to wall, with its four doors behind it, and only a picture of its inside showed it.
#[test]
fn a_store_s_shelves_leave_its_doors_and_its_floor_free() {
    use crate::home_structure::{storey_index, wall_in_storey, HomeStructure, OpeningKind};
    /// How far in front of a door, either side of its wall, nothing stands.
    const CLEAR_M: f32 = 0.9;
    let pod = crate::ring_plots::HomePod::load(&repo().join("data")).expect("data/ship/home_pod.ron loads").body;
    let mut homes: Vec<(&str, HomeStructure)> = HomeDesign::built_in_of("homestead").map(|id| (id, shipped_design(id).expect("a house in the exe has its file").body)).collect();
    homes.push(("the home pod", pod));
    let mut problems = Vec::new();
    let mut units = 0;
    for (name, body) in &homes {
        let storeys = body.storeys();
        // Each room's shelves and floor, m2, a room's parts together.
        let mut rooms: HashMap<&str, (f32, f32)> = HashMap::new();
        for z in &body.zones {
            let room = rooms.entry(z.id.find("-part-").map_or(z.id.as_str(), |i| &z.id[..i])).or_default();
            room.1 += z.size.0 * z.size.2;
            let Some(filler) = crate::structure::zone_filler(&z.type_id) else { continue };
            let (w, d) = filler.footprint_in(z.size.0, z.size.2);
            for (x0, z0) in filler.cells_within(z.origin.0, z.origin.2, z.size.0, z.size.2, Some((0.0, 0.0, body.width, body.depth))) {
                units += 1;
                room.0 += w * d;
                for wall in body.walls.iter().filter(|wall| wall_in_storey(&storeys, wall, storey_index(&storeys, z.origin.1))) {
                    let (dx, dz) = (wall.b.0 - wall.a.0, wall.b.1 - wall.a.1);
                    let len = (dx * dx + dz * dz).sqrt();
                    let (ux, uz) = (dx / len, dz / len);
                    for door in wall.openings.iter().filter(|o| o.kind == OpeningKind::Door) {
                        let at = |t: f32| (wall.a.0 + ux * t, wall.a.1 + uz * t);
                        let (p, q) = (at(door.at), at(door.at + door.width));
                        let (gx, gz) = (uz.abs() * CLEAR_M, ux.abs() * CLEAR_M);
                        let front = (p.0.min(q.0) - gx, p.1.min(q.1) - gz, p.0.max(q.0) + gx, p.1.max(q.1) + gz);
                        if x0 < front.2 && x0 + w > front.0 && z0 < front.3 && z0 + d > front.1 {
                            problems.push(format!("{name}: a shelf at ({x0:.2}, {z0:.2}) of {} stands in front of the door at ({:.2}, {:.2})", z.id, (p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5));
                        }
                    }
                }
            }
        }
        for (room, (shelves, floor)) in rooms {
            if shelves > floor * 0.5 {
                problems.push(format!("{name}: shelves stand on {shelves:.1} m2 of the {floor:.1} m2 of {room}"));
            }
        }
    }
    assert!(units >= 4, "the stores have {units} shelf units");
    problems.sort();
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}

/// THE ROOM TWO HOMES SHARE (data/homes/joined.ron, joined.rs): over both homes as one, every piece of its furniture stands flush with the
/// wall it is against, on the skirting there, off every door's and window's casing, and in no other piece (the rug lies under
/// them all).
#[test]
fn what_two_homes_share_stands_flush_too() {
    let (design, home) = crate::joined::tests::pair();
    let mut p = fit_problems("a joined pair", &design, "joined.ron", &home);
    p.extend(casing_problems("a joined pair", &design, "joined.ron", &home));
    let pieces: Vec<PlacedMachine> = placed(&design, &home).into_iter().filter(|p| p.size.1 > 0.05).collect();
    assert!(pieces.len() >= 15, "the room is furnished: {}", pieces.len());
    let boxes: Vec<_> = pieces.iter().map(|p| corners(&Footprint::of_placed(p)).iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, c| (b.0.min(c.0), b.1.min(c.1), b.2.max(c.0), b.3.max(c.1)))).collect();
    for i in 0..boxes.len() {
        for j in i + 1..boxes.len() {
            let (a, b) = (boxes[i], boxes[j]);
            if a.2.min(b.2) - a.0.max(b.0) > TOL_M && a.3.min(b.3) - a.1.max(b.1) > TOL_M {
                p.push(format!("{} stands in {}", pieces[i].id, pieces[j].id));
            }
        }
    }
    assert!(p.is_empty(), "{} problem(s):\n{}", p.len(), p.join("\n"));
}
