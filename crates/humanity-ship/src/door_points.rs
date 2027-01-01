//! DOOR POINTS (increment 2 of docs/design/ship-homes-and-logistics.md, "Meet in the Commons"):
//! the ship's places and every corridor's door points, computed by the Rust corridor geometry, so a
//! rig that walks a scripted player (scripts/second-player.js) or the game itself from a home's door
//! into the Commons never re-implements corridor maths in JavaScript. The game reports it on request
//! (engine/ipc.rs, `debug/door_points_request.json`); scripts/lib/copresence-judge.js `doorRoute`
//! walks it.
//!
//! PLACES are the boxes a person stands in: every shared zone, and every plot (the home on it is
//! the player's own on their plot, a neighbour's default design on every other, crates/humanity-ship/src/
//! neighbours.rs). A home put away (a guest's, `ShipStructure::put_home_away`) is no place of the
//! ship. DOORS join two places: every ship corridor, and every plot's door corridor, each with its two
//! mouths and a step a metre inside each end at eye height, which is where a walk goes through.
//!
//! WALLS (increment 2 review, finding 14): every wall a person walks against, as segments across
//! the floor, the neighbours' included as their holders walk them (`wall_collision::
//! everyones_walls`). A route the rig plans through the doors goes straight across each place, so
//! scripts/lib/copresence-judge.js `routeWalls` checks no leg of it crosses one: a Dev edit that
//! moves an interior wall across a scripted walk fails the rig instead of walking through it.
//!
//! BY STOREY (ship homes increment 7, 2026-10-21). A home can have an upper floor, and a wall up
//! there stands over the heads of the people below it: the homestead's upper hall's south wall runs
//! along z 40.5, straight across the ground hall a player walks in from the door. Flattened into one
//! plan, as this report did until then, the rig's map put that wall across the ground hall, so a
//! ground route that crossed it was "through a wall" that is not there at the height of the walk.
//! The walls are now reported by storey (`StoreyWalls`): for each floor a person can stand on, the
//! walls that stop a body standing there, by the game's own rule (`WallSegment::stops_body`, the
//! knee-to-eye band the sweep uses), so the rig never re-implements it. A ground route reads the
//! ground storey's (scripts/lib/copresence-judge.js `groundWalls`).

use crate::home_structure::STOREY_EPS;
use crate::ship_structure::{CorridorAxis, CorridorGeom, HomeDesign, ShipStructure, HOME_ZONE_ID, SPAWN_EYE_HEIGHT_M};
use crate::wall_collision::{WallSegment, EYE_HEIGHT_M, PLAYER_RADIUS};
use crate::zone_finder::{Near, ZoneIndex};
use glam::Vec3;
use serde::Serialize;

/// How far inside a place, from a door's mouth, its step stands, metres: past the mouth's door
/// panels and clear of the wall either side.
pub const STEP_IN_M: f32 = 1.0;

/// A place a person stands in: a shared zone or a plot.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RoutePlace {
    /// "zone:<zone id>" or "plot:<plot id>": a zone and a plot may share an id in the files.
    pub id: String,
    /// "zone" or "plot".
    pub kind: &'static str,
    /// A zone's purpose (commons, street, ...); "home" for a plot.
    pub purpose: String,
    /// The box, ship metres (y is the deck and the top).
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// A plot's door: where its holder arrives, at eye height in ship metres, with the home drawn
    /// there (this player's own on their own plot, the kind's default on a neighbour's), and the
    /// same point in the metres of the home's own file (x, z), which is what a game names in its `game_join`.
    pub door: Option<[f32; 3]>,
    pub door_local: Option<[f32; 2]>,
    /// True for the plot this game's home stands on.
    pub own: bool,
}

/// A door between two places: a corridor, as the game draws it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RouteDoor {
    /// The places it joins (`RoutePlace::id`).
    pub from: String,
    pub to: String,
    /// The axis the tube runs along ("x" or "z") and its centreline across the run.
    pub axis: &'static str,
    pub lat: f32,
    /// The two mouth centres on the floor: on `from`'s wall, then on `to`'s.
    pub mouths: [[f32; 3]; 2],
    /// A step `STEP_IN_M` inside each place from its mouth, at eye height: in `from`, then in `to`.
    pub steps: [[f32; 3]; 2],
    /// The tube's box (min, max): floor to lid, wall to wall, mouth to mouth.
    pub tube: [[f32; 3]; 2],
}

/// One storey's walls (ship homes increment 7): a floor a person stands on, and every wall that
/// stops a body standing on it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StoreyWalls {
    /// The floor, ship metres: the deck (0 on the shipped ship) for the ground storey, else the top
    /// of an upper floor's slabs (a zone's or a plot's origin height plus its body's storey floor).
    pub floor: f32,
    /// Every wall that stops a body standing on that floor (`WallSegment::stops_body` at the floor
    /// plus the eye height): [ax, az, bx, bz], ship metres across the floor. A wall from the ground
    /// to the roof is in every storey's list; a wall upstairs only in its own.
    pub walls: Vec<[f32; 4]>,
}

/// The whole report.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DoorPoints {
    pub ship_hash: String,
    pub places: Vec<RoutePlace>,
    pub doors: Vec<RouteDoor>,
    /// Every wall a person walks against, by storey, lowest floor first (see the top of the file).
    pub storeys: Vec<StoreyWalls>,
}

fn door_of(from: String, to: String, g: &CorridorGeom) -> RouteDoor {
    let dir = (g.end_to - g.end_from).normalize_or_zero();
    let eye = Vec3::Y * SPAWN_EYE_HEIGHT_M;
    let (lo, hi) = crate::ship_space::tube_box(g);
    RouteDoor {
        from,
        to,
        axis: if g.axis == CorridorAxis::X { "x" } else { "z" },
        lat: g.lat,
        mouths: [g.end_from.to_array(), g.end_to.to_array()],
        steps: [(g.end_from - dir * STEP_IN_M + eye).to_array(), (g.end_to + dir * STEP_IN_M + eye).to_array()],
        tube: [lo.to_array(), hi.to_array()],
    }
}

/// Where people go through a stretch two places lie open to each other on: as near its middle `m` as there is room for a body among
/// `walls`, from a step before it to a step past it. The stretch runs `half` metres to both sides of `m` along `across`; `out` leads over it.
///
/// 2027-01-01: the town's side of Main Street is open all its 68 m, and its middle is where the town hall's wall ends. Who went home from the square
/// was led along that wall's face, and stood there.
fn room_to_walk(m: Vec3, across: Vec3, out: Vec3, half: f32, walls: &[WallSegment]) -> Vec3 {
    const ROOM_M: f32 = PLAYER_RADIUS + 0.2;
    // The parts of the stretch where a wall is in the way.
    let shut: Vec<(f32, f32)> = walls.iter().filter(|w| w.stops_body(m.y + EYE_HEIGHT_M)).filter_map(|w| {
        let [a, b] = [w.a, w.b].map(|p| Vec3::new(p.0 - m.x, 0.0, p.1 - m.z)).map(|p| (p.dot(across), p.dot(out)));
        let (reach, over) = (STEP_IN_M + PLAYER_RADIUS + w.half_thickness, b.1 - a.1);
        let (t0, t1) = if over.abs() < 1e-4 {
            if a.1.abs() > reach { return None }
            (0.0, 1.0)
        } else {
            let (p, q) = ((-reach - a.1) / over, (reach - a.1) / over);
            (p.min(q).max(0.0), p.max(q).min(1.0))
        };
        let [p, q] = [t0, t1].map(|t| a.0 + (b.0 - a.0) * t);
        (t0 <= t1).then(|| (p.min(q) - w.half_thickness - ROOM_M, p.max(q) + w.half_thickness + ROOM_M))
    }).collect();
    let free = |at: &f32| at.abs() <= (half - ROOM_M).max(0.0) && !shut.iter().any(|(lo, hi)| lo + 1e-3 < *at && *at < hi - 1e-3);
    let ends = shut.iter().flat_map(|(lo, hi)| [*lo, *hi]);
    m + across * std::iter::once(0.0).chain(ends).filter(free).min_by(|p, q| p.abs().total_cmp(&q.abs())).unwrap_or(0.0)
}

/// The door points of the ship this game runs (see the top of this file). Pure.
pub fn door_points(ship: &ShipStructure) -> DoorPoints {
    let mut places = Vec::new();
    let mut doors = Vec::new();
    for z in ship.zones.iter().filter(|z| z.id != HOME_ZONE_ID) {
        let o = z.origin_vec();
        places.push(RoutePlace {
            id: format!("zone:{}", z.id),
            kind: "zone",
            purpose: z.purpose.clone(),
            min: o.to_array(),
            max: (o + Vec3::new(z.body.width, z.body.height, z.body.depth)).to_array(),
            door: None,
            door_local: None,
            own: false,
        });
    }
    let index = ZoneIndex::of(ship);
    let finder = index.on(ship);
    // Ship corridors between shared zones (the home's own corridor is its plot's door, below).
    for c in ship.corridors.iter().filter(|c| !ship.is_plot_door(c)) {
        if let Ok(g) = ship.corridor_geometry_by(&finder, c) {
            doors.push(door_of(format!("zone:{}", c.from_zone), format!("zone:{}", c.to_zone), &g));
        }
    }
    // OPEN JOINS (2026-11-13, Row Street): two shared zones open to each other where they touch
    // (`ShipStructure::open_span_joins`) are a way through with no corridor, listed once as a door
    // whose two mouths are the middle of the joined stretch, or the nearest place to it with room between the walls, and whose
    // steps are a metre into each.
    // The home's join to the green is its own yard's back line, not a shared place's door.
    let walls = crate::wall_collision::everyones_walls(ship);
    let wall_near = Near::of(walls.iter().map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]));
    for (zi, z) in ship.zones.iter().enumerate().filter(|(_, z)| z.id != HOME_ZONE_ID) {
        for (zj, cut) in ship.open_span_joins_by(&finder, zi) {
            if zj <= zi || ship.zones[zj].id == HOME_ZONE_ID {
                continue;
            }
            let (o, w, d) = (z.origin_vec(), z.body.width, z.body.depth);
            let mid = cut.at + cut.width * 0.5;
            // The joined stretch's middle on the shared face, and the way out of zone `zi` through it.
            let (m, out, axis) = match cut.edge {
                0 => (Vec3::new(o.x + mid, o.y, o.z), Vec3::NEG_Z, CorridorAxis::Z),
                1 => (Vec3::new(o.x + w, o.y, o.z + mid), Vec3::X, CorridorAxis::X),
                2 => (Vec3::new(o.x + w - mid, o.y, o.z + d), Vec3::Z, CorridorAxis::Z),
                _ => (Vec3::new(o.x, o.y, o.z + d - mid), Vec3::NEG_X, CorridorAxis::X),
            };
            let eye = Vec3::Y * SPAWN_EYE_HEIGHT_M;
            let across = if axis == CorridorAxis::X { Vec3::Z } else { Vec3::X };
            let (lo, hi) = (m - across * cut.width * 0.5, m + across * cut.width * 0.5 + Vec3::Y * cut.height);
            // The walls as they are walked against, the open stretches cut out of them; and on the line half way round the ring those
            // whose numbers start again there too.
            let (least, most) = (lo.min(hi) - Vec3::splat(STEP_IN_M + 1.0), lo.max(hi) + Vec3::splat(STEP_IN_M + 1.0));
            let round = ship.round_m().unwrap_or(0.0);
            let turns: &[f32] = if round > 0.0 { &[0.0, 1.0, -1.0] } else { &[0.0] };
            let here: Vec<WallSegment> = turns
                .iter()
                .map(|t| t * round)
                .flat_map(|by| wall_near.around([least.x, least.z - by, most.x, most.z - by]).into_iter().map(move |i| (i, by)))
                .map(|(i, by)| walls[i].moved(Vec3::Z * by))
                .collect();
            let m = room_to_walk(m, across, out, cut.width * 0.5, &here);
            doors.push(RouteDoor {
                from: format!("zone:{}", z.id),
                to: format!("zone:{}", ship.zones[zj].id),
                axis: if axis == CorridorAxis::X { "x" } else { "z" },
                lat: if axis == CorridorAxis::X { m.z } else { m.x },
                mouths: [m.to_array(), m.to_array()],
                steps: [(m - out * STEP_IN_M + eye).to_array(), (m + out * STEP_IN_M + eye).to_array()],
                tube: [lo.min(hi).to_array(), lo.max(hi).to_array()],
            });
        }
    }
    // The floors a person stands on: every storey of every zone's body and of every plot's home.
    let mut floors: Vec<f32> = Vec::new();
    for (zi, z) in ship.zones.iter().enumerate() {
        if !ship.is_away_home(zi) {
            floors.extend(z.body.storeys().iter().map(|s| z.origin.1 + s.floor));
        }
    }
    let own_plot = ship.home_plot().map(|p| p.id.clone());
    let own_design = ship.home_design();
    // The storeys of each kind's own design, asked once a kind.
    let mut storeys_of: std::collections::HashMap<&str, Vec<f32>> = std::collections::HashMap::new();
    for p in &ship.plots {
        let own = own_plot.as_deref() == Some(p.id.as_str());
        // The home drawn on it: this player's own design on their plot, else the kind's default.
        let design: Option<&HomeDesign> = if own { own_design.as_ref() } else { HomeDesign::built_in_ref(&p.kind) };
        let (lo, hi) = p.aabb();
        let door = design.map(|d| ShipStructure::plot_spawn(p, d));
        if let Some(d) = design {
            let storeys = || d.body.storeys().iter().map(|s| s.floor).collect::<Vec<f32>>();
            if own {
                floors.extend(storeys().iter().map(|f| p.origin.1 + f));
            } else {
                let here = storeys_of.entry(p.kind.as_str()).or_insert_with(storeys).iter().map(|f| p.origin.1 + f);
                // Most plots stand on the floor the last one did.
                let same = here.clone().all(|f| floors.iter().rev().take(8).any(|k| *k == f));
                if !same {
                    floors.extend(here);
                }
            }
        }
        places.push(RoutePlace {
            id: format!("plot:{}", p.id),
            kind: "plot",
            purpose: "home".to_string(),
            min: lo.to_array(),
            max: hi.to_array(),
            door: door.map(|d| d.to_array()),
            door_local: door.map(|d| p.ship_to_home(d)).map(|d| [d.x, d.z]),
            own,
        });
        if let Ok(g) = ship.plot_door_tube_by(&finder, p, design) {
            doors.push(door_of(format!("plot:{}", p.id), format!("zone:{}", p.door.zone), &g));
        }
    }
    floors.sort_by(f32::total_cmp);
    floors.dedup_by(|later, kept| (*later - *kept).abs() < STOREY_EPS);
    let storeys = floors
        .into_iter()
        .map(|floor| StoreyWalls {
            floor,
            // The walls that stop a body standing on this floor: the game's own rule.
            walls: walls.iter().filter(|w| w.stops_body(floor + EYE_HEIGHT_M)).map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]).collect(),
        })
        .collect();
    DoorPoints { ship_hash: ship.ship_hash(), places, doors, storeys }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(plot: &str) -> ShipStructure {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        ShipStructure::load_and_assemble_shipped(&data, Some(plot)).expect("the shipped ship assembles")
    }

    /// The same with the homes nearest Main Street alone, those of the website's map (`web_ship`), however many
    /// homes.ron opens: the rig's fixture is of these, so it stays small and does not change with their number.
    fn on_nearest(plot: &str) -> ShipStructure {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let (ship, _) = crate::ring_plots::web_ship(&data).expect("the website's ship assembles");
        let home = ship.home_design().expect("a home stands on it");
        ship.ship_file().assemble(home, plot).expect("and on this plot too")
    }

    fn place<'a>(d: &'a DoorPoints, id: &str) -> &'a RoutePlace {
        d.places.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("no place {id}"))
    }

    fn door<'a>(d: &'a DoorPoints, from: &str) -> &'a RouteDoor {
        d.doors.iter().find(|x| x.from == from).unwrap_or_else(|| panic!("no door from {from}"))
    }

    fn inside(p: [f32; 3], pl: &RoutePlace) -> bool {
        (0..3).all(|k| p[k] >= pl.min[k] - 1e-3 && p[k] <= pl.max[k] + 1e-3)
    }

    /// The places a ship's door points list: its shared zones, in the ship's order (on the ring
    /// since 2026-12-18: the shared places of data/ship/shared_places.ron, each pair's street and
    /// the spine, ring_plots.rs), then every plot in the file's order.
    fn shipped_place_ids(ship: &ShipStructure) -> Vec<String> {
        ship.zones
            .iter()
            .filter(|z| z.id != HOME_ZONE_ID)
            .map(|z| format!("zone:{}", z.id))
            .chain(ship.plots.iter().map(|p| format!("plot:{}", p.id)))
            .collect()
    }

    /// The doors of the shipped ship: every corridor between shared places (on the ring, each shared
    /// place's from its street), one per plot, and one per pair of ways open to each other (the
    /// streets and the spine join edge to edge, no corridor between).
    fn shipped_door_count(ship: &ShipStructure) -> usize {
        let joins: usize = (0..ship.zones.len())
            .filter(|&i| ship.zones[i].id != HOME_ZONE_ID)
            .map(|i| ship.open_span_joins(i).into_iter().filter(|(j, _)| *j > i && ship.zones[*j].id != HOME_ZONE_ID).count())
            .sum();
        ship.corridors.iter().filter(|c| !ship.is_plot_door(c)).count() + joins + ship.plots.len()
    }

    /// WHERE TWO PLACES LIE OPEN TO EACH OTHER THERE IS ROOM TO WALK THROUGH where the way goes: no wall nearer than a body from a step before to
    /// a step past it, all over the ship. The town's side of Main Street is crossed beside the town hall, not along its wall.
    ///
    /// Seen red 2027-01-01, "4 places without room" (two of the town's open sides, one of the South Commons'), and by the walk in
    /// route_tests.rs that only ever heads for the next turn: "your door from the town's stop: still at
    /// Vec3(108.3001, 0.0, 0.85771203) after 20 m, heading for Some(Vec3(108.0, 0.0, 0.85771513))".
    #[test]
    fn door_points_between_open_places_have_room_to_walk() {
        let ship = on("r0-32-0");
        let walls = crate::wall_collision::everyones_walls(&ship);
        let d = door_points(&ship);
        let joins: Vec<&RouteDoor> = d.doors.iter().filter(|x| x.mouths[0] == x.mouths[1]).collect();
        assert!(joins.len() > 20, "{} open joins", joins.len());
        let mut tight = Vec::new();
        for j in &joins {
            let [a, b] = j.steps.map(Vec3::from);
            for w in walls.iter().filter(|w| w.stops_body(a.y)) {
                let (wa, wb) = (glam::Vec2::new(w.a.0, w.a.1), glam::Vec2::new(w.b.0, w.b.1));
                for k in 0..=8 {
                    let p = a.lerp(b, k as f32 / 8.0);
                    let p = glam::Vec2::new(p.x, p.z);
                    let on = wa + (wb - wa) * ((p - wa).dot(wb - wa) / (wb - wa).length_squared().max(1e-6)).clamp(0.0, 1.0);
                    if p.distance(on) < w.half_thickness + PLAYER_RADIUS {
                        tight.push(format!("{} to {} at {p:?}: a wall from {wa:?} to {wb:?}", j.from, j.to));
                        break;
                    }
                }
            }
        }
        assert!(tight.is_empty(), "{} places without room:\n{}", tight.len(), tight[..tight.len().min(12)].join("\n"));
        let town = joins.iter().find(|j| j.axis == "z" && j.mouths[0][2].abs() < 0.1 && (j.from == "zone:town-centre" || j.to == "zone:town-centre")).expect("the town lies open to Main Street");
        assert!((108.3..109.5).contains(&town.lat), "crossed at {}", town.lat);
    }

    /// The shipped ship, from either plot: the shared zones and every plot are places; the doors
    /// join them (each plot to its street, the ways open to each other); each door's steps stand
    /// inside the two places it joins, and its mouths are the corridor the game draws (the home's
    /// own corridor for its plot, the neighbours' for the others). On the generated ring since
    /// 2026-12-18. Seen red 2026-10-04 with the steps taken a metre OUTWARD from each mouth instead
    /// of in: "zone:commons -> zone:street-1: step [70.0, 1.7, 76.0] is not inside zone:commons".
    #[test]
    fn every_door_of_the_shipped_ship_joins_two_places_where_the_game_draws_it() {
        for own in ["r0-32-0", "r0-30-0"] {
            let ship = on(own);
            let d = door_points(&ship);
            assert_eq!(d.ship_hash, ship.ship_hash());
            let ids: Vec<&str> = d.places.iter().map(|p| p.id.as_str()).collect();
            assert_eq!(ids, shipped_place_ids(&ship), "on {own}");
            assert!(ids.contains(&"zone:town-centre"), "the town centre is a place of the ship: {ids:?}");
            assert_eq!(d.doors.len(), shipped_door_count(&ship), "on {own}: {:?}", d.doors);
            for x in &d.doors {
                for (step, end) in x.steps.iter().zip([&x.from, &x.to]) {
                    assert!(inside(*step, place(&d, end)), "{} -> {}: step {step:?} is not inside {end}", x.from, x.to);
                }
            }
            // Each plot's door: its street, across the axis at its door's lat; and where its
            // holder arrives with the shipped homestead: the design's spawn, inside the plot, never
            // the plot's middle. Just inside the house's front door, which since the homestead
            // turned onto the 34 x 55 m plot (2026-12-19) faces the garden from the plot's back; until
            // then the front door was on the street and this held the arrival within 2 m of it.
            let spawn = HomeDesign::built_in("homestead").and_then(|h| h.body.spawn).expect("the shipped homestead names its spawn");
            for plot in ship.plots.iter().filter(|p| p.id == "r0-32-0" || p.id == "r0-30-0") {
                let x = door(&d, &format!("plot:{}", plot.id));
                assert_eq!((x.to.as_str(), x.axis, x.lat), (format!("zone:{}", plot.door.zone).as_str(), "x", plot.door.lat), "{}", plot.id);
                let arrive = place(&d, &format!("plot:{}", plot.id)).door.expect("a plot has a door to arrive at");
                assert!(inside(arrive, place(&d, &format!("plot:{}", plot.id))), "{}: arrives at {arrive:?}, outside its plot", plot.id);
                assert!((arrive[0] - plot.origin.0 - spawn.0).abs() < 1e-3 && (arrive[2] - plot.origin.2 - spawn.1).abs() < 1e-3, "{}: arrives at {arrive:?}, not at the design's spawn {spawn:?}", plot.id);
            }
            assert!(place(&d, &format!("plot:{own}")).own);
            // The home's own corridor is reported as its plot's door, with the geometry the game draws.
            let home_corridor = ship.corridors.iter().find(|c| ship.is_plot_door(c)).unwrap();
            let g = ship.corridor_geometry(home_corridor).unwrap();
            assert_eq!(door(&d, &format!("plot:{own}")).mouths, [g.end_from.to_array(), g.end_to.to_array()]);
        }
    }

    /// The co-presence rig plans where everyone stands on a copy of this report for the shipped ship
    /// from home number 1, r0-33-0 (scripts/tests/fixtures/door-points-r0-33-0.json) before it boots anything, and its tests
    /// plan every stage on it (scripts/tests/copresence-stage.test.js); it must be what the
    /// game really reports of the homes nearest Main Street, or they prove stages on a ship that does not exist. Everything but
    /// the hash, which the routes never read. When the ship changes this fails: rewrite the fixture
    /// with `write_the_rigs_fixture` (below), then run that test file, which says whether the changed
    /// ship still has a stage. Seen red 2026-10-04 with the steps taken a metre outward
    /// (the red check above): "the report differs from the rig's fixture".
    /// (Parked from 2026-12-18 to 2026-12-23, while the fixture was the deleted seed ship's; that
    /// report is kept as door-points-seed-ship.json, for the judge's own routing tests.)
    #[test]
    fn the_rigs_fixture_is_what_the_game_reports() {
        let ours = serde_json::to_value(door_points(&on_nearest("r0-33-0"))).unwrap();
        // Through text, so f32 values compare as the decimals they print as.
        let mut ours: serde_json::Value = serde_json::from_str(&ours.to_string()).unwrap();
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/door-points-r0-33-0.json");
        let mut fixture: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        ours.as_object_mut().unwrap().remove("ship_hash");
        fixture.as_object_mut().unwrap().remove("ship_hash");
        let ours_f32 = |v: &serde_json::Value| -> String { serde_json::to_string(&round_floats(v)).unwrap() };
        // (Never the report itself: its 32,000 lines hid every other test's words in the log, 2026-12-31.)
        assert!(ours_f32(&ours) == ours_f32(&fixture), "the report differs from the rig's fixture: write it again with `node scripts/lib-tests.js write_the_rigs_fixture --ignored`");
    }

    /// Rewrite the rig's fixture from what the game reports (dev tooling: run with `--ignored`
    /// after a ship file change, when `the_rigs_fixture_is_what_the_game_reports` fails). One
    /// place, door or wall per line, numbers to 4 decimals, the hash a placeholder. Run it with
    /// `node scripts/lib-tests.js write_the_rigs_fixture --ignored`.
    #[test]
    #[ignore]
    fn write_the_rigs_fixture() {
        let v = round_floats(&serde_json::from_str(&serde_json::to_value(door_points(&on_nearest("r0-33-0"))).unwrap().to_string()).unwrap());
        let line = |x: &serde_json::Value, indent: &str| format!("{indent}{}", serde_json::to_string(x).unwrap());
        let rows = |key: &str| v[key].as_array().unwrap().iter().map(|x| line(x, "    ")).collect::<Vec<_>>().join(",\n");
        // Each storey: its floor, then its walls one a line.
        let storeys = v["storeys"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                let walls = s["walls"].as_array().unwrap().iter().map(|w| line(w, "        ")).collect::<Vec<_>>().join(",\n");
                format!("    {{\n      \"floor\": {},\n      \"walls\": [\n{walls}\n      ]\n    }}", s["floor"])
            })
            .collect::<Vec<_>>()
            .join(",\n");
        let text = format!(
            "{{\n  \"ship_hash\": \"PLACEHOLDER\",\n  \"places\": [\n{}\n  ],\n  \"doors\": [\n{}\n  ],\n  \"storeys\": [\n{storeys}\n  ]\n}}\n",
            rows("places"),
            rows("doors"),
        );
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/door-points-r0-33-0.json");
        std::fs::write(&path, text).unwrap();
        println!("wrote {}", path.display());
    }

    /// Every number rounded to 4 decimals (an f32 printed through serde_json carries its binary
    /// tail, 1.7 as 1.7000000476837158).
    fn round_floats(v: &serde_json::Value) -> serde_json::Value {
        match v {
            serde_json::Value::Number(n) => serde_json::json!((n.as_f64().unwrap_or(0.0) * 1e4).round() / 1e4),
            serde_json::Value::Array(a) => serde_json::Value::Array(a.iter().map(round_floats).collect()),
            serde_json::Value::Object(o) => serde_json::Value::Object(o.iter().map(|(k, x)| (k.clone(), round_floats(x))).collect()),
            other => other.clone(),
        }
    }

    /// Three walls of the two-storey homestead on r0-32-0 (`crate::test_homes::two_storey_ship`), whose
    /// home stands at the ship's origin (so its home metres are ship metres), as [ax, az, bx, bz]:
    /// the acre's upper floor of 2026-10-20 (docs/design/ship-homes-increment-7-plan.md).
    /// U3, the upper hall's south wall (base 3.0): along z 40.5, over the ground hall's middle.
    const UPPER_HALL_SOUTH: [f32; 4] = [32.0, 40.5, 55.0, 40.5];
    /// Wall A, the stair's enclosure on the ground (base 0).
    const STAIR_ENCLOSURE: [f32; 4] = [36.5, 39.3, 41.0, 39.3];
    /// G1, the stairwell's 1.0 m guard on the gallery upstairs (base 3.0).
    const STAIRWELL_GUARD: [f32; 4] = [36.5, 39.3, 40.5, 39.3];

    fn has(s: &StoreyWalls, w: [f32; 4]) -> bool {
        s.walls.iter().any(|x| x.iter().zip(w).all(|(a, b)| (a - b).abs() < 1e-3))
    }

    /// THE WALLS COME BY STOREY (ship homes increment 7, 2026-10-21). The two-storey test ship
    /// (the seed ship's Commons and its homestead on r0-32-0, frozen 2026-12-18) has
    /// two floors a person stands on: the deck, and the homestead's upper floor at 3.0. The upper
    /// hall's south wall, which runs across the ground hall over the heads of the people in it, is
    /// a wall of the upper storey and not of the ground's; the stair's enclosure is the ground's
    /// alone and the stairwell's guard the upper storey's alone. And the ground storey's walls are
    /// exactly those that stop a body standing on the deck (the game's own rule), every wall
    /// standing on the deck taller than a step among them, so a ground route is judged as it was
    /// before the upper floor, less the walls overhead. (A piece no taller than a step, train-1's
    /// 0.4 m platform since placed boxes collide, 2026-10-21, is stepped onto, not walked into.)
    ///
    /// Seen red 2026-10-21 with every storey given every wall (the report flattened, as before):
    /// "the upper hall's south wall is a wall of the ground storey".
    #[test]
    fn the_walls_come_by_storey() {
        let ship = crate::test_homes::two_storey_ship();
        let d = door_points(&ship);
        let floors: Vec<f32> = d.storeys.iter().map(|s| s.floor).collect();
        assert_eq!(floors, vec![0.0, 3.0], "the floors a person stands on");
        let (ground, upper) = (&d.storeys[0], &d.storeys[1]);
        assert!(!has(ground, UPPER_HALL_SOUTH), "the upper hall's south wall is a wall of the ground storey");
        assert!(has(upper, UPPER_HALL_SOUTH), "the upper hall's south wall is no wall of the upper storey");
        assert!(has(ground, STAIR_ENCLOSURE), "the stair's enclosure is no wall of the ground storey");
        assert!(!has(upper, STAIR_ENCLOSURE), "the stair's enclosure is a wall of the upper storey");
        assert!(has(upper, STAIRWELL_GUARD), "the stairwell's guard is no wall of the upper storey");
        assert!(!has(ground, STAIRWELL_GUARD), "the stairwell's guard is a wall of the ground storey");
        let everyone = crate::wall_collision::everyones_walls(&ship);
        let at_ground = everyone.iter().filter(|w| w.stops_body(EYE_HEIGHT_M)).count();
        assert_eq!(ground.walls.len(), at_ground, "the ground storey's walls are those that stop a body on the deck");
        for w in everyone.iter().filter(|w| w.y0 <= 1e-3 && w.y1 > crate::wall_collision::STEP_UP_M) {
            let w = [w.a.0, w.a.1, w.b.0, w.b.1];
            assert!(has(ground, w), "the wall {w:?}, standing on the deck, is missing from the ground storey");
        }
    }

    /// A guest's home put away is no place of the ship, and every plot is still one: the guest walks
    /// past every home as a neighbour's.
    #[test]
    fn a_home_put_away_is_no_place_of_the_ship() {
        let away = on("r0-32-0").put_home_away().expect("put away");
        let d = door_points(&away);
        let ids: Vec<&str> = d.places.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, shipped_place_ids(&away));
        assert!(d.places.iter().all(|p| !p.own), "a guest owns no plot");
        assert_eq!(d.doors.len(), shipped_door_count(&away));
    }
}
