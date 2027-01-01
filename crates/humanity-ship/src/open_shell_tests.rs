//! OPEN SPANS IN A SHELL, CHECKED (2026-11-13, the row houses' open green,
//! docs/design/home-grid.md section 17.6; `home_structure::OpenSpan`).
//!
//! An open span is open to the EYE and not to the WALK: the mesh draws only what marks the line
//! (a mowing strip, a kerb, a low wall), the sight blockers stand only to that height, and the
//! walking line stays whole, except where two zones touch and are open over the same stretch
//! (`ShipStructure::open_span_cuts`). A neighbour's plot is never a zone; since 2026-12-31 its garden joins what is beside it in the
//! same way (`neighbours::NeighbourView::garden_lines`).
//! Each test is seen RED once, recorded in its comment. (The check that nothing stood open beside
//! a Row Street gate, 2026-11-14, went with Row Street and the draft homes on 2026-12-11: no shipped
//! zone or design has an open span since, so these hold the mechanism on bodies of their own.)

use crate::home_structure::{perimeter_pieces, HomeStructure, OpenSpan};
use crate::ship_structure::ShipStructure;

/// A plain 10 x 10 x 3 m box with the given open spans.
fn boxed(open: Vec<OpenSpan>) -> HomeStructure {
    let mut h: HomeStructure = ron::from_str("(width: 10.0, depth: 10.0, height: 3.0)").expect("a bare body parses");
    h.open_shell = open;
    h
}

fn span(a: (f32, f32), b: (f32, f32), height: f32) -> OpenSpan {
    OpenSpan { a, b, height, material: 2, thickness: None, part: Default::default() }
}

/// Each edge reads in the winding a corridor's cut uses, either way round, and a span that is not
/// on one edge is none; the pieces of an edge cover it with no gap. Seen red (2026-11-13) with
/// `perimeter_pieces` reading no span: the edge came back as one closed piece.
#[test]
fn an_open_span_reads_on_its_edge_and_cuts_the_edge_into_pieces() {
    assert_eq!(span((2.0, 0.0), (8.0, 0.0), 0.0).on_edge(10.0, 10.0), Some((0, 2.0, 8.0)));
    assert_eq!(span((10.0, 7.0), (10.0, 1.0), 0.0).on_edge(10.0, 10.0), Some((1, 1.0, 7.0)));
    // Edge 2 runs from (w, d) to (0, d): x 6..9 is 1..4 along it.
    assert_eq!(span((6.0, 10.0), (9.0, 10.0), 0.0).on_edge(10.0, 10.0), Some((2, 1.0, 4.0)));
    // Edge 3 runs from (0, d) to (0, 0): z 0..2 is 8..10 along it.
    assert_eq!(span((0.0, 0.0), (0.0, 2.0), 0.0).on_edge(10.0, 10.0), Some((3, 8.0, 10.0)));
    assert_eq!(span((0.0, 0.0), (5.0, 5.0), 0.0).on_edge(10.0, 10.0), None, "a span across the box is on no edge");
    let open = vec![span((2.0, 0.0), (4.0, 0.0), 0.0), span((6.0, 0.0), (10.0, 0.0), 0.0)];
    let pieces: Vec<(f32, f32, bool)> = perimeter_pieces(&open, 10.0, 10.0, 0, 10.0).into_iter().map(|(s, e, o)| (s, e, o.is_some())).collect();
    assert_eq!(pieces, [(0.0, 2.0, false), (2.0, 4.0, true), (4.0, 6.0, false), (6.0, 10.0, true)]);
    assert_eq!(perimeter_pieces(&open, 10.0, 10.0, 1, 10.0).len(), 1, "an edge with no span is one piece");
}

/// The highest the walls' mesh reaches over (x, z): the top of every triangle whose footprint
/// covers a point within `r` of it.
fn wall_top_near(h: &HomeStructure, x: f32, z: f32, r: f32) -> Option<f32> {
    let m = h.generate_meshes();
    let mut top: Option<f32> = None;
    for (v, idx, _) in &m.material_walls {
        for t in idx.chunks(3) {
            let p: Vec<[f32; 3]> = t.iter().map(|&i| v[i as usize].position).collect();
            let (x0, x1) = (p.iter().map(|q| q[0]).fold(f32::MAX, f32::min), p.iter().map(|q| q[0]).fold(f32::MIN, f32::max));
            let (z0, z1) = (p.iter().map(|q| q[2]).fold(f32::MAX, f32::min), p.iter().map(|q| q[2]).fold(f32::MIN, f32::max));
            if x1 >= x - r && x0 <= x + r && z1 >= z - r && z0 <= z + r {
                let y = p.iter().map(|q| q[1]).fold(f32::MIN, f32::max);
                top = Some(top.map_or(y, |a| a.max(y)));
            }
        }
    }
    top
}

/// Seen red (2026-11-13) with the mesh's perimeter drawn whole, before it read the open spans:
/// "the shell stands 3 m over the open span" (the wall top near (5, 0) was 3.0).
#[test]
fn an_open_span_draws_what_marks_its_line_and_not_the_shell() {
    let closed = boxed(Vec::new());
    assert_eq!(wall_top_near(&closed, 5.0, 0.0, 0.3), Some(3.0), "the shell stands where nothing is open");
    let strip = boxed(vec![span((2.0, 0.0), (8.0, 0.0), 0.03)]);
    let top = wall_top_near(&strip, 5.0, 0.0, 0.3);
    assert!(top.is_some_and(|t| t <= 0.03 + 1e-4), "the shell stands {top:?} m over the open span: only the mowing strip should");
    assert_eq!(wall_top_near(&strip, 1.0, 0.0, 0.3), Some(3.0), "the shell still stands on the rest of the edge");
    let wall = boxed(vec![span((0.0, 2.0), (0.0, 8.0), 0.9)]);
    assert!(wall_top_near(&wall, 0.0, 5.0, 0.3).is_some_and(|t| (t - 0.9).abs() < 1e-4), "a front garden wall stands 0.9 m");
    let nothing = boxed(vec![span((10.0, 2.0), (10.0, 8.0), 0.0)]);
    assert_eq!(wall_top_near(&nothing, 10.0, 5.0, 0.3), None, "nothing at all where the span marks nothing");
}

/// Seen red (2026-11-13) with the sight segments drawn whole: "a sight blocker stands 3 m over the
/// open span".
#[test]
fn sight_sees_over_an_open_span_and_the_walk_does_not_cross_it() {
    let h = boxed(vec![span((2.0, 0.0), (8.0, 0.0), 0.03)]);
    let at = |segs: &[crate::wall_collision::WallSegment]| -> f32 {
        segs.iter()
            .filter(|s| s.a.1.abs() < 1e-3 && s.b.1.abs() < 1e-3 && s.a.0.min(s.b.0) < 5.0 && s.a.0.max(s.b.0) > 5.0)
            .map(|s| s.y1)
            .fold(0.0, f32::max)
    };
    let sight = crate::wall_collision::sight_segments_with_shell_cuts(&h, &[]);
    assert!(at(&sight) <= 0.03 + 1e-4, "a sight blocker stands {} m over the open span", at(&sight));
    let walk = crate::wall_collision::wall_segments_with_shell_cuts(&h, &[]);
    assert_eq!(at(&walk), 3.0, "the walk keeps the line over the open span");
}

/// A small ship: two zones touching at x 10, each open over part of that face, a third touching
/// the second at z 10 with nothing open, and a fourth on a deck 3 m up touching the first.
fn ship() -> ShipStructure {
    let text = r#"(
        zones: [
            (id: "a", origin: (0.0, 0.0, 0.0), body: (width: 10.0, depth: 10.0, height: 4.0,
                open_shell: [(a: (10.0, 2.0), b: (10.0, 8.0))])),
            (id: "b", origin: (10.0, 0.0, 0.0), body: (width: 10.0, depth: 10.0, height: 6.0,
                open_shell: [(a: (0.0, 4.0), b: (0.0, 10.0)), (a: (0.0, 10.0), b: (10.0, 10.0))])),
            (id: "c", origin: (10.0, 0.0, 10.0), body: (width: 10.0, depth: 10.0, height: 3.0)),
            (id: "d", origin: (-10.0, 3.0, 0.0), body: (width: 10.0, depth: 10.0, height: 3.0,
                open_shell: [(a: (10.0, 0.0), b: (10.0, 10.0))])),
        ],
    )"#;
    ron::from_str(text).expect("the small ship parses")
}

/// A FENCE ON THE LINE STOPS THE WALK (2026-12-22, BUG-687): two yards open to each other over a
/// stretch are joined there only where what marks the line can be stepped over
/// (`wall_collision::STEP_UP_M`). A 0.9 m fence keeps the line on both sides of it, and is no way
/// through for whatever lists them; a mowing strip and nothing at all are crossed as before.
///
/// Seen red 2026-12-22 with every open stretch joined whatever stood on it: "a line marked 0.9 m
/// high, from its own side", one join and not none.
#[test]
fn a_fence_on_an_open_line_is_not_walked_through() {
    let with = |height: f32| {
        let mut s = ship();
        s.zones[0].body.open_shell[0].height = height;
        s
    };
    for (height, open) in [(0.0, true), (0.03, true), (0.15, true), (0.9, false), (2.0, false)] {
        let s = with(height);
        assert_eq!(s.open_span_joins(0).len(), usize::from(open), "a line marked {height} m high, from its own side");
        assert_eq!(s.open_span_joins(1).len(), usize::from(open), "a line marked {height} m high, from the other side");
    }
}

/// THE GARDEN IS OPEN TO ITS STREETS (2026-12-22, home-grid.md question 14): on the shipped ship, on
/// every plot beside Main Street and, with twelve columns open, one of each kind further round, a body walks straight from the street over the metre of verge onto its own garden
/// anywhere along it, along the street from Main Street, and, where the garden's end is on Main Street (the
/// homes past it; those before it have their back fence there) or on another avenue, from there onto the garden and round
/// the verge's corner between the two, and from a shared place whose far side the garden's end lies along (with more columns
/// of homes open), wherever no building of the place's stands on that line; the ground and the ship's air are under and round it all the way.
/// The grass is as open as the garden, and so is the line to the home behind (2026-12-31, no fences between homes), where no house
/// stands on it. The front walk is a path on that ground, with no gate and no walls standing alone on the green.
#[test]
fn the_garden_is_walked_onto_from_its_streets() {
    use crate::ship_space::AirAt;
    use glam::Vec3;
    let [near, wide] = [2, 12].map(crate::test_homes::ship_with_columns);
    let design = crate::ship_structure::HomeDesign::built_in("homestead").expect("the homestead is built in");
    let beside_main_street = near.plots.iter().filter(|p| p.kind == "homestead").map(|p| (&near, p.id.clone()));
    let homes: Vec<(&ShipStructure, String)> = beside_main_street.chain(crate::test_homes::one_of_each_kind(&wide).into_iter().map(|id| (&wide, id))).collect();
    assert!(homes.len() >= 106 + 10, "{} homes", homes.len());
    for (ship, plot) in &homes {
        let s = ShipStructure::clone(ship).assemble(design.clone(), plot).unwrap_or_else(|e| panic!("{plot}: {e}"));
        let on = s.home_plot().expect("the home's plot").clone();
        let o = Vec3::from(on.origin);
        // The home's own metres, whichever way round it stands (half_turn.rs): its garden's end is on a cross path on
        // the even rows just past one and on the odd rows just before one, and its hens' fence, or the next column, on the others.
        let at = |p: (f32, f32)| on.home_to_ship(Vec3::new(p.0, 0.0, p.1));
        let floor = s.floor.expect("the ship has its floor");
        let plate = floor.plate_at(f64::from(on.origin.2 + on.size.2 / 2.0));
        let past = floor.cross_path(if on.half_turn() { plate + 1 } else { plate - 1 }).is_some();
        // In the next column round, a garden's end lies along a shared place's low far wall (the square's, 0.45 m), a step over.
        let home = s.zone_index(crate::ship_structure::HOME_ZONE_ID).expect("the home is a zone");
        // (A place can touch its back too, where a greenhouse's own wall stands on the line.)
        let end = if on.half_turn() { 2 } else { 0 };
        let beside = s.open_span_joins(home).into_iter().filter(|(_, c)| c.edge == end).map(|(z, _)| &s.zones[z]).find(|z| z.purpose != crate::ring_plots::STREET_PURPOSE);
        let walls = crate::wall_collision::ship_wall_segments(&s);
        let air = s.air_spaces();
        let floors = crate::crowd_nav::floor::floor_rects(&s, o.y);
        // Past the last open home of a street its paving is the ring's own.
        let street = crate::room_types::whole_room(&on.door.zone);
        let parts = || s.zones.iter().filter(|z| crate::room_types::whole_room(&z.id) == street);
        let (from, to) = (parts().map(|z| z.origin.2).fold(f32::MAX, f32::min), parts().map(|z| z.origin.2 + z.body.depth).fold(f32::MIN, f32::max));
        // The first wall between two points of the home's own metres, for a body on its deck.
        let stopped = |a: (f32, f32), b: (f32, f32)| {
            let blockers: Vec<[f32; 4]> = walls.iter().filter(|w| w.y0 <= o.y + 1.0 && w.y1 >= o.y + 0.7).map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]).collect();
            let (a, b) = (at(a), at(b));
            crate::wall_collision::sight_blocked((a.x, a.z), (b.x, b.z), &blockers)
        };
        let open = |a: (f32, f32), b: (f32, f32)| {
            assert!(!stopped(a, b), "{plot}: something unseen stands between {a:?} and {b:?}, beside {:?}", beside.map(|z| (&z.id, z.origin, z.body.width, z.body.depth)));
            for k in 0..=20 {
                let t = k as f32 / 20.0;
                let Vec3 { x, z, .. } = at(a).lerp(at(b), t);
                assert!(air.at(Vec3::new(x, o.y + 1.6, z)) != AirAt::Outside, "{plot}: no air at ({:.2}, {:.2})", x - o.x, z - o.z);
                assert!(z < from || z > to || floors.iter().any(|f| x >= f.min.0 - 1e-3 && x <= f.max.0 + 1e-3 && z >= f.min.1 - 1e-3 && z <= f.max.1 + 1e-3), "{plot}: no floor at ({:.2}, {:.2})", x - o.x, z - o.z);
            }
        };
        for z in [0.4, 5.0, 20.0, 29.7, 31.0, 32.3, 33.6] {
            open((-3.5, z), (3.0, z));
        }
        if past {
            for x in [0.4, 10.0, 33.0] {
                open((x, -3.0), (x, 3.0));
            }
            open((-0.5, -2.0), (-0.5, 5.0));
            open((-2.0, -2.0), (2.0, 2.0));
            open((-3.5, -4.0), (-3.5, 5.0));
        } else if let Some(place) = beside {
            // What stands there itself, such as the back of the town hall.
            let built: Vec<[f32; 4]> = place.body.walls.iter().map(|w| [place.origin.0 + w.a.0, place.origin.2 + w.a.1, place.origin.0 + w.b.0, place.origin.2 + w.b.1]).collect();
            // (Not 10 m along it, where the stair to the town hall's planted roof stands.)
            let (shut, clear): (Vec<f32>, Vec<f32>) = [0.4, 14.0, 21.0, 33.0].into_iter().partition(|&x| {
                let (a, b) = (at((x, -3.0)), at((x, 3.0)));
                crate::wall_collision::sight_blocked((a.x, a.z), (b.x, b.z), &built)
            });
            assert!(!clear.is_empty(), "{plot}: {} has a building all along its garden's end: {shut:?}", place.id);
            for x in clear {
                open((x, -3.0), (x, 3.0));
            }
        } else {
            // The next column's home: over the line where neither has a fence on it (2026-12-31), and nothing of theirs stands before it.
            let (line, a, b) = (at((10.0, 0.0)), at((10.0, -3.0)), at((10.0, 3.0)));
            let theirs: Vec<[f32; 4]> = crate::neighbours::walked_onto(&(&s).into()).neighbours.iter().flat_map(|n| {
                let (o, walls) = (n.plot.origin, n.design.body.walls.iter().filter(|w| w.base < 1.0 && (w.height <= 0.0 || w.base + w.height >= 0.7)));
                walls.map(|w| [o.0 + w.a.0, o.2 + w.a.1, o.0 + w.b.0, o.2 + w.b.1]).collect::<Vec<_>>()
            }).collect();
            let free = a_step_at(&s, (line.x, line.z)) && !crate::wall_collision::sight_blocked((a.x, a.z), (b.x, b.z), &theirs);
            assert_eq!(stopped((10.0, -3.0), (10.0, 3.0)), !free, "{plot}: in from the next column of the ring");
            open((-3.5, 50.0), (-3.5, 59.0));
        }
        open((-0.5, 28.0), (-0.5, 33.5));
        open((-3.5, 36.3), (3.0, 36.3));
        open((-3.5, 53.0), (3.0, 53.0));
        open((-0.5, 33.0), (-0.5, 36.0));
        open((6.0, 32.5), (6.0, 36.0));
        let back = at((40.0, 10.0));
        let in_it = |p: &&crate::ship_structure::Plot| back.x > p.origin.0 && back.x < p.origin.0 + p.size.0 && back.z > p.origin.2 && back.z < p.origin.2 + p.size.2;
        if s.plots.iter().find(in_it).is_none_or(|p| p.kind == "homestead") {
            assert!(stopped((32.0, 10.0), (36.0, 10.0)), "{plot}: a body walks into the house behind");
        }
        let door = s.corridors.iter().find(|c| s.is_plot_door(c)).expect("the front walk");
        let g = s.corridor_geometry(door).expect("the front walk resolves");
        assert!(g.ground.is_some() && s.tube_mouths(&g).is_empty(), "{plot}: the front walk is a path with no gate: {g:?}");
    }
}

/// THE PARKS ARE EVERYONE'S (2026-12-22): each park and commons on the ring stands as a plot
/// (`ring_plots::shared_cell_plot`), and is drawn as a neighbour's home is; until then it was shut as
/// one too, and Main Street's edge stopped a body in front of an open lawn. With no permit held, a
/// body walks onto it from the way it is open on, Main Street or its own street on either side of it, anywhere along
/// that side, over floor and through the ship's
/// air, and is stopped at its low wall on the other sides but for a home's garden beside it. With twelve columns open there are more of them
/// than stand as themselves round one spot, and it is so of every one (found by a review, 2026-12-24: only those that stood
/// were open and had walls).
#[test]
fn a_park_is_walked_into_from_the_way_it_is_open_on() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let shared = crate::home_cells::Homes::load(&data).expect("homes.ron").stand.shared;
    let sides_with = |columns: u32| {
        let home = crate::ship_structure::HomeDesign::built_in("homestead").expect("the homestead is built in");
        parks_are_open(&crate::test_homes::ship_with_columns(columns).assemble(home, "r0-32-0").expect("the ship with these columns open"))
    };
    assert_eq!(sides_with(2), std::collections::BTreeMap::from([("far", 6)]), "all six on Main Street");
    let sides = sides_with(12);
    assert!(sides.len() == 3 && sides.values().sum::<usize>() > shared, "{sides:?}");
}

/// Whether the line at `p`, a spot on the floor (x, z), can be stepped over: two places meet on it, both are open there, and nothing
/// either has on it is higher than a step. Read from the plots and the designs themselves, and never from what the walk makes of them.
fn a_step_at(s: &ShipStructure, p: (f32, f32)) -> bool {
    let near = crate::neighbours::walked_onto(&s.into());
    let zones = s.zones.iter().map(|z| (z.origin, &z.body));
    let meets: Vec<f32> = zones.chain(near.neighbours.iter().map(|n| (n.plot.origin, &n.design.body)))
        .filter_map(|(o, body)| {
            let round = s.round_m().unwrap_or_default();
            [0.0, round, -round].into_iter().find_map(|by| {
                let (x, z) = (p.0 - o.0, p.1 - o.2 - by);
                let on = |span: &&OpenSpan| {
                    let inside = |v: f32, a: f32, b: f32| a.min(b) - 1e-2 <= v && v <= a.max(b) + 1e-2;
                    inside(x, span.a.0, span.b.0) && inside(z, span.a.1, span.b.1)
                };
                body.open_shell.iter().filter(on).map(|span| span.height).reduce(f32::max)
            })
        })
        .collect();
    meets.len() > 1 && meets.iter().all(|high| *high <= crate::wall_collision::STEP_UP_M)
}

/// Walks onto each park and commons of `s` from every side; how many are open on which.
fn parks_are_open(s: &ShipStructure) -> std::collections::BTreeMap<&'static str, usize> {
    use crate::ship_space::AirAt;
    use glam::Vec3;
    let walls = crate::wall_collision::ship_wall_segments(s);
    let air = s.air_spaces();
    let stopped = |o: Vec3, a: (f32, f32), b: (f32, f32)| {
        let blockers: Vec<[f32; 4]> = walls.iter().filter(|w| w.stops_body(o.y + 1.7)).map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]).collect();
        crate::wall_collision::sight_blocked((o.x + a.0, o.z + a.1), (o.x + b.0, o.z + b.1), &blockers)
    };
    let parks: Vec<_> = s.plots.iter().filter(|p| crate::ring_plots::shared_cell_plot(&p.id).is_some()).collect();
    let mut sides = std::collections::BTreeMap::new();
    for p in parks {
        let (o, (wide, _, deep)) = (Vec3::from(p.origin), p.size);
        // Its sides, each by how long it is and the spot `out` metres off it, `along` it.
        type Side<'a> = (&'a str, f32, &'a dyn Fn(f32, f32) -> (f32, f32));
        let all: [Side; 4] = [
            ("fore", deep, &|along, out| (-out, along)),
            ("aft", deep, &|along, out| (wide + out, along)),
            ("near", wide, &|along, out| (along, -out)),
            ("far", wide, &|along, out| (along, deep + out)),
        ];
        let open = if p.door.zone == crate::ring_plots::SPINE_ID || crate::ring_plots::avenue_number(&p.door.zone).is_some() { "far" } else if p.half_turn() { "aft" } else { "fore" };
        *sides.entry(open).or_insert(0) += 1;
        for (side, long, at) in all {
            // A home's garden beside it runs on into it (open_gardens.rs), where that home stands.
            let (x, z) = at(long / 2.0, 2.0);
            let (x, z) = (o.x + x, o.z + z);
            let garden = s.standing_plots().iter().any(|h| h.kind == "homestead" && x > h.origin.0 && x < h.origin.0 + h.size.0 && z > h.origin.2 && z < h.origin.2 + h.size.2);
            if side != open && garden {
                continue;
            }
            if side != open {
                // (Beside a garden or another park with no fence on the line, its low wall is stepped over.)
                let line = at(long / 2.0, 0.0);
                let low = a_step_at(s, (o.x + line.0, o.z + line.1));
                assert!(low || stopped(o, at(long / 2.0, -2.0), at(long / 2.0, 2.0)), "{}: its low wall on the {side} side is walked through", p.id);
                continue;
            }
            for along in [0.4, 8.0, long / 2.0, long - 0.4] {
                assert!(!stopped(o, at(along, 3.0), at(along, -5.0)), "{}: something unseen stands in front of it {along} m along", p.id);
                for k in 0..=16 {
                    let (x, z) = at(along, 3.0 - 0.5 * k as f32);
                    let at = o + Vec3::new(x, 1.6, z);
                    assert!(air.at(at) != AirAt::Outside, "{}: no air at {at:?}", p.id);
                }
            }
        }
    }
    // A home's garden is walked onto by everybody, where the home stands as itself (2026-12-31).
    let p3 = s.plots.iter().find(|p| p.id == "r0-38-0").expect("r0-38-0");
    let stands = s.standing_neighbours().iter().any(|p| p.id == "r0-38-0");
    assert_eq!(stopped(Vec3::from(p3.origin), (-3.5, 20.0), (3.0, 20.0)), !stands, "r0-38-0's garden, standing: {stands}");
    sides
}

/// Seen red (2026-11-13) with `shell_cuts_for_zone` cutting only corridors' mouths: "zone a has
/// no cut where it is open beside zone b" (an empty list).
#[test]
fn touching_zones_open_over_the_same_stretch_are_joined_for_the_walk() {
    let s = ship();
    // a's east face (edge 1, running +z) is open z 2..8, b's west face z 4..10: joined z 4..8,
    // 4 m tall (the lower roof).
    let a = s.shell_cuts_for_zone(0);
    assert_eq!(a.len(), 1, "zone a has one cut where it is open beside zone b: {a:?}");
    assert_eq!((a[0].edge, a[0].at, a[0].width, a[0].base, a[0].height), (1, 4.0, 4.0, 0.0, 4.0));
    // b's west face is edge 3, running -z from z 10: z 4..8 is 2..6 along it.
    let b = s.shell_cuts_for_zone(1);
    assert_eq!(b.len(), 1, "zone b is joined to a and not to c, which is open nowhere: {b:?}");
    assert_eq!((b[0].edge, b[0].at, b[0].width), (3, 2.0, 4.0));
    assert!(s.shell_cuts_for_zone(2).is_empty(), "a zone open nowhere is joined to nothing");
    assert!(s.shell_cuts_for_zone(3).is_empty(), "a zone on another deck is joined to nothing, though it touches and is open");
    // Through the cut the walk crosses; elsewhere on the open span it does not.
    let walk = crate::wall_collision::wall_segments_with_shell_cuts(&s.zones[0].body, &a);
    let blocks = |z: f32| walk.iter().any(|w| (w.a.0 - 10.0).abs() < 1e-3 && (w.b.0 - 10.0).abs() < 1e-3 && w.a.1.min(w.b.1) < z && w.a.1.max(w.b.1) > z);
    assert!(!blocks(6.0), "the walk crosses where a and b are joined");
    assert!(blocks(3.0), "the walk does not cross where only a is open");
}

/// A STREET GOES ON PAST THE LAST OPEN HOMES (BUG-797): with eight columns open, and with the shipped file's, the last homes on
/// each side end at a cross path. Down the middle of every street round the ring nothing stands across the way. (With two columns the
/// squares' street ends at Main Street: past it nobody's door is on that street, only the stream and a park beside it.)
///
/// Seen red 2026-12-25 with only a way's two ends open: "507 plots: street-13 is shut at", the last cross path's far side.
#[test]
fn a_street_goes_on_past_the_last_cross_path() {
    let shipped = ShipStructure::load_ship_file(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship");
    for s in [crate::test_homes::ship_with_columns(8), shipped] {
        let n = s.plots.len();
        let walls = crate::wall_collision::ship_wall_segments(&s);
        let streets: Vec<_> = s.zones.iter().filter(|z| crate::ring_plots::street_number(&z.id).is_some()).collect();
        assert!(streets.len() > 30, "{} streets", streets.len());
        for z in streets {
            let x = z.origin.0 + z.body.width / 2.0;
            let across = walls.iter().find(|w| w.y0 < 1.0 && w.y1 > 0.5 && w.a.0.min(w.b.0) < x - 0.1 && w.a.0.max(w.b.0) > x + 0.1);
            assert!(across.is_none(), "{n} plots: {} is shut at {across:?}", z.id);
        }
    }
}
