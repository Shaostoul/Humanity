//! DIRECTIONS ABOARD (Maps increment 4, rungs 1 and 2, 2026-12-20; docs/design/maps-zoom-to-anything.md,
//! "Increment 4: finding your way aboard"). The operator, 2026-12-19: "Then we could work on the map
//! for looking for people/places/things on the mother ship. Like a GPS or whatever we'd call it."
//!
//! THE WAYS. A walk aboard goes from place to place through doors, the way the ship's own report of
//! its places and doors has it (`door_points`: every shared zone and every plot is a place; every
//! corridor, every plot's door corridor and every open join between two zones is a door, with a step
//! a metre inside each end). So the ways are a graph: a node at each door's two steps, and at every
//! point a walk has to reach (a place to find, where you stand); an edge through each door, and
//! between every two nodes of the same place. Across an OPEN place (a street, Main Street: no wall
//! and no furniture in it) that edge is a straight line. Inside a WALLED place (a home, the Commons)
//! it is the crowd's own walk: the shortest path over the place's navigation mesh, built from the
//! walls and furniture the walk collides with (`crowd_nav`: Recast-style cells and Polyanya),
//! so a route never goes through a wall or a table.
//!
//! FROM ONE LEVEL TO ANOTHER (rung 2, 2026-12-22). A place has its FLOORS (its body's storeys), and
//! a walk across it stays on one of them, over that floor's own navigation mesh. What joins two
//! floors, of one place or of two, is what a person climbs or rides there:
//! - a LIFT (`lifts`): a node in the car at every stop, and a ride between every two of them, timed
//!   at the car's own speed (`Lift::speed_m_s`, the speed the game runs it at). A ride is no metres
//!   on foot. The wait for the car is not counted: nobody knows where it stands until they call it,
//!   and your own home's is where you left it.
//! - STAIRS and ramps (pieces of kind Stairs): a node a step before the foot and one a step past the
//!   head, the metres up the slope, at the walking pace.
//! - a LADDER (kind Ladder), the same, its climb at `LADDER_MPS`.
//! And from one end of the ring to the other goes the TRAM (`tram`, 2026-12-23): a node before a door of
//! every platform, and a ride between every two of a line's, timed with the wait a person counts on
//! (`Track::trip_s`: half the time between two cars), since a tram, unlike a lift, comes when it comes.
//! A neighbour's home and their pod are theirs: no route goes in at their door or rides their lift.
//! The hangars have no way down from the street yet (the design's rung 5).
//!
//! THE LOWEST FLOOR (2027-01-01, ship-network.md step 1f) is one place of its own, `lowest`: all its halls and yards, a walk between two points
//! of which is arithmetic (`ways::walk`). Its doors are your pod's and those of every tram stop's foot.
//!
//! THE BEST WAY IS THE QUICKEST (Dijkstra, 1959, over each edge's seconds): on one floor that is the
//! shortest walk, and a ride counts for the time it takes.
//!
//! KEPT WHILE THE SHIP STANDS. Building a walled place's navigation mesh is nearly all of a request's
//! cost (your home's, 34 x 55 m with its walls and furniture, is 242 of 248 ms in a test build), and
//! it depends only on the ship. So a caller keeps one `Ways` for the ship as it stands, its meshes
//! built as walks first need them, and each request adds its points after a `mark` and takes them
//! away again with `rewind`. The Map page keeps it while the ship's hash holds and builds it again for
//! every request when the Dev page's "turn off all reuse" is on (the reuse rule). Plain geometry with
//! no GPU in it, in the crate the relay compiles too.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

use glam::{Vec2, Vec3};
use humanity_core::round_the_ring::counted_near;

use crate::crowd_nav::mesh::{FloorRect, Footprint, NavInput, NavMesh};
use crate::crowd_nav::path::find_path;
use crate::door_points::door_points;
use crate::lifts::{lifts, Lift, LANDING_DOOR_REACH_M};
use crate::home_cells::PlotKey;
use crate::ring_plots::pod_plot;
use crate::ship_structure::{ShipStructure, HOME_ZONE_ID};
use crate::structure::{structure_type, StructureKind};
use crate::wall_collision::{everyones_walls, WallSegment, STEP_UP_M};
use crate::ways::lowest::{Lowest, Side};
use crate::zone_finder::{Near, ZoneIndex, Zones};

/// The walking pace a route's time is counted at, metres a second: the design's 1.4 m/s
/// (docs/design/maps-zoom-to-anything.md, increment 4), an adult's comfortable walk.
pub const WALK_MPS: f32 = 1.4;

/// How fast a ladder is climbed, metres a second: 0.6 of the walking pace, the share the game climbs
/// at (`renderer::camera`'s ladder climb).
pub const LADDER_MPS: f32 = WALK_MPS * 0.6;

/// How far from a point the walkable floor is looked for inside a walled place, metres: from a
/// machine's middle to the floor beside it, or from a room's middle past the bed standing there.
pub const SNAP_M: f32 = 3.0;

/// How far before a stair's foot and past its head a walk joins it, metres: a body's radius and one
/// cell of the navigation mesh, so the point is on floor a body stands on beside the slab's edge.
const STAIR_STEP_M: f32 = crate::crowd_nav::BODY_RADIUS_M + crate::crowd_nav::CELL_M;

/// One floor of a place: its height, ship metres, and whether it is open (nothing on it to walk
/// round, so a walk across it is a straight line).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WayFloor {
    pub y: f32,
    pub open: bool,
}

/// One place a walk crosses: a `door_points` place (a shared zone or a plot), its box in ship metres
/// (y: its lowest floor and its top), and its floors, bottom up (never none).
#[derive(Debug, Clone, PartialEq)]
pub struct WayPlace {
    /// "zone:<zone id>" or "plot:<plot id>", as `door_points` names it.
    pub id: String,
    pub min: Vec3,
    pub max: Vec3,
    pub floors: Vec<WayFloor>,
    /// Parts of its box that lie outside it, [x, z, x, z]: the yard before your own pod's roller door.
    pub outside: Vec<[f32; 4]>,
}

impl WayPlace {
    /// Whether `p` stands in this place: inside its box across the floor, and from a little under its
    /// floor up to its top.
    pub fn holds(&self, p: Vec3) -> bool {
        p.x >= self.min.x - 1e-3 && p.x <= self.max.x + 1e-3 && p.z >= self.min.z - 1e-3 && p.z <= self.max.z + 1e-3 && p.y >= self.min.y - 0.5 && p.y <= self.max.y
            && !self.outside.iter().any(|o| p.x >= o[0] && p.z >= o[1] && p.x <= o[2] && p.z <= o[3])
    }

    /// The floor a body whose feet are at `y` stands on: the highest no more than a step over them.
    pub fn floor_at(&self, y: f32) -> usize {
        self.floors.iter().rposition(|f| f.y <= y + STEP_UP_M).unwrap_or(0)
    }

    /// Its floor's area, square metres: the smaller of two places holding a point is the one meant.
    fn area(&self) -> f32 {
        (self.max.x - self.min.x) * (self.max.z - self.min.z)
    }
}

/// A point a walk can reach: where it is (ship metres, on its floor), its place (an index into
/// `Ways::places`) and the floor of that place it stands on (an index into `WayPlace::floors`).
#[derive(Debug, Clone, PartialEq)]
pub struct WayNode {
    pub at: Vec3,
    pub place: usize,
    pub floor: usize,
}

/// How a person goes from one node to the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// On foot across one floor of a place.
    Across,
    /// On foot through a door, from one place into the next.
    Door,
    /// Riding a lift.
    Lift,
    /// Up or down a flight of stairs or a ramp.
    Stairs,
    /// Up or down a ladder.
    Ladder,
    /// Riding a tram.
    Tram,
}

/// The way between two nodes: how it is gone, its line (ship metres, on the floors), the metres of it
/// on foot (none in a lift or a tram) and the seconds it takes.
#[derive(Debug, Clone, PartialEq)]
pub struct WayEdge {
    pub a: usize,
    pub b: usize,
    pub by: By,
    pub line: Vec<Vec3>,
    pub length_m: f32,
    pub time_s: f32,
}

/// The ship's ways (see the module doc): kept while the ship stands, each request's points added
/// after a `mark` and taken away with `rewind`.
pub struct Ways {
    pub places: Vec<WayPlace>,
    pub nodes: Vec<WayNode>,
    /// The ways between nodes, but for the straight lines across the open floors, which nothing has to work out or hold: on
    /// an open floor every node is joined to every other (`route`). A street with every column open has 500 doors on it.
    pub edges: Vec<WayEdge>,
    /// The nodes of each place, in order.
    of_place: Vec<Vec<usize>>,
    /// Each place's index, by its id.
    by_id: HashMap<String, usize>,
    /// Each walled floor's navigation mesh, by place and floor, built when it first had two nodes to
    /// join (None for an open floor, and for a walled one no walk crosses).
    meshes: Vec<Vec<Option<NavMesh>>>,
    walls: Vec<WallSegment>,
    /// Which walls are where.
    wall_near: Near,
    /// Which places are where: a whole ring has 27,000, and every home's lift asks for its own (`place_at`).
    place_near: Near,
    /// Which of the furniture is where.
    print_near: Near,
    /// How far it is right round the ring's floor (`ShipStructure::round_m`), whose numbers start again half way round.
    pub round_m: Option<f32>,
    footprints: Vec<Footprint>,
    /// What each floor's walk stands on, by place and floor.
    ground: Vec<Vec<Vec<FloorRect>>>,
    /// The ship's lowest floor and its place among `places`.
    lowest: Option<(usize, std::sync::Arc<Lowest>)>,
}

/// How many nodes and edges the ways had before a request (`Ways::mark`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaysMark {
    nodes: usize,
    edges: usize,
}

/// Where a route ends: at one node, or anywhere in a place (a street: arriving on it is arriving).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Goal {
    Node(usize),
    Place(usize),
}

/// One leg of a route: a walk across one floor of a place (its doors' metres count to the place they
/// lead into, so a walk's `by` is always `Across`), a ride, or a climb.
#[derive(Debug, Clone, PartialEq)]
pub struct Leg {
    pub by: By,
    /// The place and its floor walked across, or where the ride or the climb ends.
    pub place: usize,
    pub floor: usize,
    /// Whether a ride or a climb goes up (false for a walk).
    pub up: bool,
    /// The metres on foot, and the seconds.
    pub length_m: f32,
    pub time_s: f32,
}

/// A route: its line from its start to its end (ship metres, on the floors), the metres on foot, the
/// seconds it takes, and its legs in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub line: Vec<Vec3>,
    pub length_m: f32,
    pub time_s: f32,
    pub legs: Vec<Leg>,
}

impl Route {
    /// What it rides.
    pub fn rides(&self) -> Rides {
        let any = |by: By| self.legs.iter().any(|l| l.by == by);
        Rides { lift: any(By::Lift), tram: any(By::Tram) }
    }
}

/// What a way rides: a lift, a tram, both, or neither (a walk). Until 2026-12-24 it was the one or the
/// other, a tram hiding the lifts, so a way by tram alone was said to be "by lift and tram" (BUG-740).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rides {
    pub lift: bool,
    pub tram: bool,
}

impl Rides {
    /// Neither: all of it is on foot.
    pub fn none(self) -> bool {
        !self.lift && !self.tram
    }
}

/// How far inside a place's edge a wall must reach before the place is walled, metres.
const OPEN_EDGE_M: f32 = 0.05;

/// Whether segment a-b reaches into the box min-max (Liang and Barsky's clip, 1984).
fn segment_hits_box(a: Vec2, b: Vec2, min: Vec2, max: Vec2) -> bool {
    let d = b - a;
    let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
    for (p, q) in [(-d.x, a.x - min.x), (d.x, max.x - a.x), (-d.y, a.y - min.y), (d.y, max.y - a.y)] {
        if p.abs() < 1e-9 {
            if q < 0.0 {
                return false;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 {
            t0 = t0.max(r);
        } else {
            t1 = t1.min(r);
        }
        if t0 > t1 {
            return false;
        }
    }
    true
}

/// Whether zone `zone`'s lifts, stairs and ladders are ones you may use: a shared place's, or your own
/// home's and its pod's, never a neighbour's pod's.
pub fn shared_or_yours(ship: &ShipStructure, zone: &str) -> bool {
    pod_plot(zone).is_none_or(|p| ship.home_plot().is_some_and(|own| own.id == p))
}

/// The lifts a route may ride (`shared_or_yours`).
fn open_lifts(ship: &ShipStructure) -> Vec<Lift> {
    lifts(ship).into_iter().filter(|l| shared_or_yours(ship, &l.key.0)).collect()
}

/// A way up or down on foot: its line from a step before its foot to a step past its head (ship
/// metres), the metres of it and the seconds.
struct Climb {
    by: By,
    line: Vec<Vec3>,
    length_m: f32,
    time_s: f32,
}

/// Every flight of stairs, ramp and ladder a route may climb (`shared_or_yours`; not a home put
/// away). A piece rises from its low end (local -z) to its high end (+z), as `structure::local_mesh`
/// builds a flight; a ladder is climbed from its -z side and stepped off on its +z side.
fn climbs(ship: &ShipStructure) -> Vec<Climb> {
    let mut out = Vec::new();
    for (zi, zone) in ship.zones.iter().enumerate() {
        if ship.is_away_home(zi) || !shared_or_yours(ship, &zone.id) {
            continue;
        }
        let o = zone.origin_vec();
        for ps in &zone.body.structures {
            let Some(ty) = structure_type(&ps.type_id) else { continue };
            let by = match ty.kind {
                StructureKind::Stairs => By::Stairs,
                StructureKind::Ladder => By::Ladder,
                _ => continue,
            };
            let (s, c) = crate::det_math::sin_cos(ps.rot_deg.to_radians());
            let foot = o + Vec3::new(ps.pos.0, ps.pos.1, ps.pos.2);
            // The point `z` along the run and `up` over the foot (`structure::structure_mesh`'s turn).
            let at = |z: f32, up: f32| foot + Vec3::new(z * s, up, z * c);
            let (hd, h) = (ty.size.2 * 0.5, ty.size.1);
            let line = vec![at(-hd - STAIR_STEP_M, 0.0), at(-hd, 0.0), at(hd, h), at(hd + STAIR_STEP_M, h)];
            let length_m = line_length(&line);
            let time_s = if by == By::Ladder { 2.0 * STAIR_STEP_M / WALK_MPS + line[1].distance(line[2]) / LADDER_MPS } else { length_m / WALK_MPS };
            out.push(Climb { by, line, length_m, time_s });
        }
    }
    out
}

/// The heights of the floors of the place `door_points` names `id`, bottom up from `base`: its body's
/// storeys, for a shared zone and for your own home on its plot. A neighbour's home has the one a
/// walk reaches its gate on: what is upstairs in it is theirs.
fn floor_heights(zones: Zones, own: Option<&str>, id: &str, base: f32) -> Vec<f32> {
    let zone = match id.split_once(':') {
        Some(("zone", z)) => zones.index_of(z),
        Some(("plot", p)) if own == Some(p) => zones.index_of(HOME_ZONE_ID).filter(|i| !zones.ship.is_away_home(*i)),
        _ => None,
    };
    zone.map(|i| &zones.ship.zones[i]).map(|z| z.body.storeys().iter().map(|s| z.origin.1 + s.floor).collect()).unwrap_or_else(|| vec![base])
}

/// Which of `walls` are where (`round_place`).
fn walls_near(walls: &[WallSegment]) -> Near {
    Near::of(walls.iter().map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]))
}

/// Which of `footprints` are where (`round_place`).
fn footprints_near(footprints: &[Footprint]) -> Near {
    Near::of(footprints.iter().map(|f| f.bounds().into()))
}

/// Those of `all` that may stand in a place or within a stride of it, in their order (`NavInput::walls_here` and
/// `footprints_here` look at each). A whole ring has 27,000 places and 6,600 machines.
fn round_place<T: Clone>(all: &[T], near: &Near, min: Vec3, max: Vec3) -> Vec<T> {
    const STRIDE_M: f32 = 3.0;
    near.around([min.x - STRIDE_M, min.z - STRIDE_M, max.x + STRIDE_M, max.z + STRIDE_M]).into_iter().map(|i| all[i].clone()).collect()
}

/// The length of a line, metres.
pub fn line_length(line: &[Vec3]) -> f32 {
    line.windows(2).map(|w| w[0].distance(w[1])).sum()
}

impl Ways {
    /// The ways of `ship`, the furniture `footprints` standing in it (ship metres), with a node at
    /// each of `points` (a place id as `door_points` names it, and a point in that place). Returns
    /// the ways and each point's node, None for a point whose place is not one of the ship's.
    pub fn build(ship: &ShipStructure, footprints: &[Footprint], points: &[(String, Vec3)]) -> (Ways, Vec<Option<usize>>) {
        let report = door_points(ship);
        let walls = everyones_walls(ship);
        let (wall_near, print_near) = (walls_near(&walls), footprints_near(footprints));
        let index = ZoneIndex::of(ship);
        let own = ship.home_plot().map(|p| p.id.as_str());
        let mut places: Vec<WayPlace> = Vec::new();
        let mut ground: Vec<Vec<Vec<FloorRect>>> = Vec::new();
        // The decks at a height are the whole ship's, worked out once; a place keeps those that reach it. (Until 2026-12-23 every
        // place held a copy of them all, so twice the homes took four times the memory.)
        let mut decks: BTreeMap<u32, (Vec<FloorRect>, Near)> = BTreeMap::new();
        let mut decks_of = |min: Vec3, max: Vec3, y: f32| -> Vec<FloorRect> {
            let (all, near) = decks.entry(y.to_bits()).or_insert_with(|| {
                let all = crate::crowd_nav::floor::floor_rects(ship, y);
                let near = Near::of(all.iter().map(|r| [r.min.0, r.min.1, r.max.0, r.max.1]));
                (all, near)
            });
            near.around([min.x, min.z, max.x, max.z]).into_iter().map(|i| &all[i]).filter(|r| r.max.0 >= min.x && r.min.0 <= max.x && r.max.1 >= min.z && r.min.1 <= max.z).copied().collect()
        };
        for p in &report.places {
            let (min, max) = (Vec3::from_array(p.min), Vec3::from_array(p.max));
            // The floor the place's walk stands on: every zone and corridor deck there, and the place's
            // own box (a neighbour's plot is no zone, yet its garden is floor).
            let mut floor = decks_of(min, max, min.y);
            floor.push(FloorRect { min: (min.x, min.z), max: (max.x, max.z) });
            let (here, prints) = (round_place(&walls, &wall_near, min, max), round_place(footprints, &print_near, min, max));
            let input = NavInput { min: (min.x, min.z), max: (max.x, max.z), feet_y: min.y, walls: &here, footprints: &prints, floor: &floor, radius: crate::crowd_nav::BODY_RADIUS_M };
            // Open when nothing that stops a body stands INSIDE the box: a wall along its edge (a
            // garden's wall beside a street) leaves every straight line inside the box clear.
            let inner = (Vec2::new(min.x, min.z) + Vec2::splat(OPEN_EDGE_M), Vec2::new(max.x, max.z) - Vec2::splat(OPEN_EDGE_M));
            let open = !input.walls_here().any(|w| segment_hits_box(Vec2::new(w.a.0, w.a.1), Vec2::new(w.b.0, w.b.1), inner.0, inner.1))
                && !input.footprints_here().any(|f| {
                    let (x0, z0, x1, z1) = f.bounds();
                    x1 > inner.0.x && x0 < inner.1.x && z1 > inner.0.y && z0 < inner.1.y
                });
            // The floors over it: each stands on its slabs, and is always walked over its mesh.
            let mut floors = vec![WayFloor { y: min.y, open }];
            let mut grounds = vec![floor];
            for y in floor_heights(index.on(ship), own, &p.id, min.y).into_iter().filter(|y| *y > min.y + STEP_UP_M) {
                floors.push(WayFloor { y, open: false });
                grounds.push(decks_of(min, max, y));
            }
            places.push(WayPlace { id: p.id.clone(), min, max, floors, outside: Vec::new() });
            ground.push(grounds);
        }
        let meshes = places.iter().map(|p| p.floors.iter().map(|_| None).collect()).collect();
        let mut by_id = HashMap::with_capacity(places.len());
        for (i, p) in places.iter().enumerate() {
            by_id.entry(p.id.clone()).or_insert(i);
        }
        let of_place = vec![Vec::new(); places.len()];
        let place_near = Near::of(places.iter().map(|p| [p.min.x, p.min.z, p.max.x, p.max.z]));
        let mut ways = Ways { meshes, places, nodes: Vec::new(), edges: Vec::new(), of_place, by_id, walls, wall_near, place_near, print_near, round_m: ship.round_m(), footprints: footprints.to_vec(), ground, lowest: None };
        // Through every door: a step a metre inside each end, on the floor, and the line between them
        // through the door's two mouths. The line is counted on from the first end, where the far one may be past
        // half way round and stand among its own place's numbers.
        for d in &report.doors {
            let (Some(pa), Some(pb)) = (ways.place_index(&d.from), ways.place_index(&d.to)) else { continue };
            let floor_of = |i: usize, p: [f32; 3]| Vec3::new(p[0], ways.places[i].min.y, p[2]);
            let (sa, sb) = (floor_of(pa, d.steps[0]), floor_of(pb, d.steps[1]));
            let (ma, mb) = (Vec3::new(d.mouths[0][0], sa.y, d.mouths[0][2]), Vec3::new(d.mouths[1][0], sb.y, d.mouths[1][2]));
            let a = ways.push_node(sa, pa);
            let b = ways.push_node(counted_near(sb, ways.places[pb].min, ways.round_m), pb);
            let line = vec![sa, ma, mb, sb];
            let length_m = line_length(&line);
            ways.edges.push(WayEdge { a, b, by: By::Door, length_m, time_s: length_m / WALK_MPS, line });
        }
        // In every lift's car at every stop, and a ride between every two stops. The car's floor, and
        // the gap between it and its landing's door, is floor to walk there (a slab upstairs stops at
        // the shaft).
        for l in open_lifts(ship) {
            let (hw, hd) = (l.ty.size.0 * 0.5 + LANDING_DOOR_REACH_M, l.ty.size.2 * 0.5 + LANDING_DOOR_REACH_M);
            let car = Footprint { centre: (l.base.x, l.base.z), half: (hw, hd), yaw: l.yaw, y0: 0.0, y1: 0.0 }.bounds();
            let mut stops: Vec<usize> = Vec::new();
            for s in &l.stops {
                let at = l.base + Vec3::Y * *s;
                let Some(i) = ways.place_at(at) else { continue };
                let n = ways.push_node(at, i);
                let f = ways.nodes[n].floor;
                ways.ground[i][f].push(FloorRect { min: (car.0, car.1), max: (car.2, car.3) });
                for &m in &stops {
                    let (p, q) = (ways.nodes[m].at, ways.nodes[n].at);
                    ways.edges.push(WayEdge { a: m, b: n, by: By::Lift, line: vec![p, q], length_m: 0.0, time_s: (q.y - p.y).abs() / l.speed_m_s() });
                }
                stops.push(n);
            }
        }
        // Up every flight and ladder that joins two floors (a ramp onto a low platform joins none).
        for c in climbs(ship) {
            let (Some(pa), Some(pb)) = (ways.place_at(c.line[0]), ways.place_at(c.line[3])) else { continue };
            if pa == pb && ways.places[pa].floor_at(c.line[0].y) == ways.places[pb].floor_at(c.line[3].y) {
                continue;
            }
            let a = ways.push_node(c.line[0], pa);
            let b = ways.push_node(c.line[3], pb);
            ways.edges.push(WayEdge { a, b, by: c.by, line: c.line, length_m: c.length_m, time_s: c.time_s });
        }
        // Between every two platforms of a tram line, in at a door and out by the same one.
        for t in ship.tram_tracks() {
            for door in 0..t.line.car.doors_at_m.len() {
                let mut stops: Vec<(usize, usize, Vec3)> = Vec::new();
                for k in 0..t.stops_m.len() {
                    let (on, aboard) = t.boards_at(k)[door];
                    let Some(i) = ways.place_at(on) else { continue };
                    let n = ways.push_node(on, i);
                    for &(j, m, there) in &stops {
                        let line = vec![ways.nodes[m].at, there, aboard, on];
                        ways.edges.push(WayEdge { a: m, b: n, by: By::Tram, line, length_m: 0.0, time_s: t.trip_s(j, k) as f32 });
                    }
                    stops.push((k, n, aboard));
                }
            }
        }
        if let Some(low) = &ship.lowest {
            ways.add_lowest(ship, low);
        }
        // The points to reach.
        let wanted: Vec<Option<usize>> = points
            .iter()
            .map(|(place, at)| {
                let i = ways.place_index(place)?;
                Some(ways.push_node(*at, i))
            })
            .collect();
        // Every two nodes on one walled floor of a place joined across it.
        for i in 0..ways.places.len() {
            if ways.places[i].floors.iter().all(|f| f.open) {
                continue;
            }
            let here = ways.of_place[i].clone();
            for (k, &a) in here.iter().enumerate() {
                for &b in &here[k + 1..] {
                    ways.join(a, b);
                }
            }
        }
        (ways, wanted)
    }

    /// The lowest floor, one open place, and the doors into it: every tram stop's foot has one, and your own pod.
    fn add_lowest(&mut self, ship: &ShipStructure, low: &std::sync::Arc<Lowest>) {
        let (Some(first), Some(last), y) = (low.halls.first(), low.halls.last(), low.y as f32) else { return };
        let half = low.floor.round_m() as f32 * 0.5;
        let i = self.places.len();
        // (As high as a person: what hangs under the deck over it is a place of its own.)
        self.places.push(WayPlace { id: crate::ways::walk::PLACE.to_string(), min: Vec3::new(first[0] as f32, y, -half), max: Vec3::new(last[1] as f32, y + 3.0, half), floors: vec![WayFloor { y, open: true }], outside: Vec::new() });
        self.by_id.insert(crate::ways::walk::PLACE.to_string(), i);
        self.of_place.push(Vec::new());
        self.meshes.push(vec![None]);
        self.ground.push(vec![Vec::new()]);
        self.lowest = Some((i, low.clone()));
        // Each door as a step inside, and a step outside.
        let mut doors: Vec<(Vec3, Vec3)> = Vec::new();
        for t in &low.through {
            let (x, z, out) = (low.wall_x(t.strip, t.side) as f32, ((t.opening.z[0] + t.opening.z[1]) * 0.5) as f32, if t.side == Side::Fore { -1.0 } else { 1.0 });
            doors.push((Vec3::new(x - out * 1.7, y, z), Vec3::new(x + out * 1.1, y, z)));
        }
        let own = ship.home_plot().and_then(|p| PlotKey::of(&p.id)).and_then(|k| Some((k.row as usize, low.floor.plate_of(k.column(low.cols())?))));
        if let Some((row, plate)) = own {
            let (door, (along, round)) = (low.pod.door, low.cell_m());
            let corner = Vec3::new(low.row_x(row) as f32, y, low.floor.plate(plate).z[0] as f32);
            let turned = |b: (Vec3, Vec3)| if row % 2 == 1 { low.pod.turned((along as f32, round as f32), b) } else { b };
            let at = |z: f32| {
                let p = Vec3::new((door.0 + door.1) * 0.5, 0.0, z);
                corner + turned((p, p)).0
            };
            doors.push((at(low.pod.door_z - 1.2), at(low.pod.door_z + 1.2)));
            // The pod's box goes on past its roller door, as far as the refuge: who stands beside that is out in the yard already, from as near the
            // wall as a body comes.
            if let Some(room) = self.place_at(at(low.pod.door_z - 1.2) + Vec3::Y * 0.1).filter(|r| *r != i) {
                let (r, past) = (low.pod.refuge, low.pod.door_z + crate::wall_collision::PLAYER_RADIUS);
                self.places[room].outside = [(low.pod.room.0.x, r.0.x), (r.1.x, low.pod.room.1.x)]
                    .map(|(x0, x1)| turned((Vec3::new(x0, 0.0, past), Vec3::new(x1, 0.0, r.1.z + 0.01))))
                    .map(|(lo, hi)| [corner.x + lo.x, corner.z + lo.z, corner.x + hi.x, corner.z + hi.z])
                    .to_vec();
            }
        }
        for (inside, outside) in doors {
            let Some(room) = self.place_at(inside + Vec3::Y * 0.1).filter(|r| *r != i) else { continue };
            let (a, b) = (self.push_node(inside, room), self.push_node(outside, i));
            let line = vec![self.nodes[a].at, self.nodes[b].at];
            let length_m = line_length(&line);
            self.edges.push(WayEdge { a, b, by: By::Door, length_m, time_s: length_m / WALK_MPS, line });
        }
    }

    /// The line from one node to another across the open floor they stand on: straight, and on the lowest floor by its doors.
    fn across(&self, a: usize, b: usize) -> Option<Vec<Vec3>> {
        let (p, q) = (self.nodes[a].at, self.nodes[b].at);
        match &self.lowest {
            Some((i, low)) if *i == self.nodes[a].place => low.walk(p, counted_near(q, p, self.round_m)),
            _ => Some(vec![p, q]),
        }
    }

    /// Every walk there is between two doors or points of the lowest floor, for the website's copy, which has no arithmetic of it.
    pub fn lowest_edges(&self) -> (Option<usize>, Vec<WayEdge>) {
        let Some((i, _)) = &self.lowest else { return (None, Vec::new()) };
        let nodes = &self.of_place[*i];
        let pairs = nodes.iter().enumerate().flat_map(|(k, a)| nodes[k + 1..].iter().map(move |b| (*a, *b)));
        let edges = pairs.filter_map(|(a, b)| {
            let line = self.across(a, b)?;
            let length_m = line_length(&line);
            Some(WayEdge { a, b, by: By::Across, length_m, time_s: length_m / WALK_MPS, line })
        });
        (Some(*i), edges.collect())
    }

    /// The index of the place `door_points` names `id`.
    pub fn place_index(&self, id: &str) -> Option<usize> {
        self.by_id.get(id).copied()
    }

    /// The place `p` stands in (the smallest holding it), if any.
    pub fn place_at(&self, p: Vec3) -> Option<usize> {
        self.place_near.around([p.x, p.z, p.x, p.z]).into_iter().filter(|&i| self.places[i].holds(p)).min_by(|&a, &b| self.places[a].area().total_cmp(&self.places[b].area())).or_else(|| self.lowest.as_ref().map(|l| l.0).filter(|&i| self.places[i].holds(p)))
    }

    /// Whether feet at `p` stand on a floor of the place they are in, not on a stair, in a lift's moving
    /// car or in the air: where a way can be asked for afresh.
    pub fn stands_on_a_floor(&self, p: Vec3) -> bool {
        self.place_at(p).is_some_and(|i| {
            let place = &self.places[i];
            (place.floors[place.floor_at(p.y)].y - p.y).abs() <= STANDS_M
        })
    }

    /// The place `p` stands in, or else the nearest within `reach` metres across the floor of its
    /// level: a person in a doorway between two places (a plot's 1 m door corridor) is at one of them.
    pub fn place_near(&self, p: Vec3, reach: f32) -> Option<usize> {
        self.place_at(p).or_else(|| {
            (0..self.places.len())
                .filter(|&i| p.y >= self.places[i].min.y - 0.5 && p.y <= self.places[i].max.y)
                .map(|i| {
                    // The squared distance across the floor to the place's box: only compared, so no
                    // square root (and none of the platform's maths, the det_math lint's rule).
                    let pl = &self.places[i];
                    let (dx, dz) = ((pl.min.x - p.x).max(p.x - pl.max.x).max(0.0), (pl.min.z - p.z).max(p.z - pl.max.z).max(0.0));
                    (i, dx * dx + dz * dz)
                })
                .filter(|(_, d2)| *d2 <= reach * reach)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        })
    }

    /// A node at `at` in place `place`, put on the floor of it `at` stands on.
    fn push_node(&mut self, at: Vec3, place: usize) -> usize {
        let floor = self.places[place].floor_at(at.y);
        self.nodes.push(WayNode { at: Vec3::new(at.x, self.places[place].floors[floor].y, at.z), place, floor });
        self.of_place[place].push(self.nodes.len() - 1);
        self.nodes.len() - 1
    }

    /// Where the ways stand before a request adds its points (`rewind` takes them away again).
    pub fn mark(&self) -> WaysMark {
        WaysMark { nodes: self.nodes.len(), edges: self.edges.len() }
    }

    /// Take away every node and edge added since `mark`. The navigation meshes the request built
    /// stay: they are the ship's, not the request's.
    pub fn rewind(&mut self, mark: WaysMark) {
        self.edges.truncate(mark.edges);
        for n in self.nodes.drain(mark.nodes.min(self.nodes.len())..).rev() {
            self.of_place[n.place].pop();
        }
    }

    /// Add a node at `at` in place `place` (where you stand), joined to every node on its floor, and in a
    /// door's way to both its ends: straight on through it, not back to the step inside it first.
    pub fn add_point(&mut self, place: usize, at: Vec3) -> usize {
        let n = self.push_node(at, place);
        let here = self.of_place[place].clone();
        for k in here.into_iter().filter(|k| *k != n) {
            self.join(n, k);
        }
        let p = self.nodes[n].at;
        for e in 0..self.edges.len() {
            let door = &self.edges[e];
            if door.by != By::Door {
                continue;
            }
            let p = counted_near(p, door.line[0], self.round_m);
            let Some((d2, i, _)) = nearest_on(&door.line, f32::INFINITY, p) else { continue };
            if d2 > IN_A_DOOR_M * IN_A_DOOR_M || door.a == n || door.b == n {
                continue;
            }
            let (back, on) = (door.line[..=i].iter().rev(), door.line[i + 1..].iter());
            let ends = [(door.a, back.copied().collect::<Vec<Vec3>>()), (door.b, on.copied().collect())];
            for (end, rest) in ends {
                let line: Vec<Vec3> = std::iter::once(p).chain(rest).collect();
                let length_m = line_length(&line);
                self.edges.push(WayEdge { a: n, b: end, by: By::Door, length_m, time_s: length_m / WALK_MPS, line });
            }
        }
        n
    }

    /// Join nodes `a` and `b` of one place when they stand on one walled floor of it, by the walk over its
    /// navigation mesh (no edge when no walk joins them there). An open floor joins its nodes by itself (`edges`).
    fn join(&mut self, a: usize, b: usize) {
        let (place, floor) = (self.nodes[a].place, self.nodes[a].floor);
        if self.nodes[b].floor != floor || self.places[place].floors[floor].open {
            return;
        }
        let (pa, pb) = (self.nodes[a].at, self.nodes[b].at);
        if let Some(line) = self.walk_inside(place, floor, pa, pb) {
            let length_m = line_length(&line);
            self.edges.push(WayEdge { a, b, by: By::Across, length_m, time_s: length_m / WALK_MPS, line });
        }
    }

    /// The walk from `a` to `b` on the walled floor `floor` of place `place`, over its navigation mesh
    /// (built on first use): each end put on the walkable floor nearest it (a machine's middle to the
    /// floor beside it), the corners of the path between, at that floor's height.
    fn walk_inside(&mut self, place: usize, floor: usize, a: Vec3, b: Vec3) -> Option<Vec<Vec3>> {
        let y = self.places[place].floors[floor].y;
        if self.meshes[place][floor].is_none() {
            let p = &self.places[place];
            let walls = round_place(&self.walls, &self.wall_near, p.min, p.max);
            let footprints = round_place(&self.footprints, &self.print_near, p.min, p.max);
            let input = NavInput { min: (p.min.x, p.min.z), max: (p.max.x, p.max.z), feet_y: y, walls: &walls, footprints: &footprints, floor: &self.ground[place][floor], radius: crate::crowd_nav::BODY_RADIUS_M };
            self.meshes[place][floor] = Some(NavMesh::build(&input));
        }
        let mesh = self.meshes[place][floor].as_ref()?;
        let (fa, fb) = (Vec2::new(a.x, a.z), Vec2::new(b.x, b.z));
        // Each end on the walkable floor nearest it; when the two are on floors no walk joins (a
        // chair tucked under a table, its nearest floor a pocket among the chairs), the far end on
        // the nearest floor the near end's walk reaches, then the other way about.
        let (sa, sb) = (mesh.nearest_walkable(fa, SNAP_M)?, mesh.nearest_walkable(fb, SNAP_M)?);
        let reach = |from: Vec2, to: Vec2| -> Option<Vec2> { mesh.nearest_walkable_in(to, SNAP_M, mesh.component(mesh.poly_at(from)?)) };
        let corners = find_path(mesh, sa, sb)
            .or_else(|| find_path(mesh, sa, reach(sa, fb)?))
            .or_else(|| find_path(mesh, reach(sb, fa)?, sb))?;
        let mut line = vec![a];
        line.extend(corners.into_iter().map(|c| Vec3::new(c.x, y, c.y)));
        line.push(b);
        line.dedup_by(|q, p| q.distance(*p) < 1e-4);
        Some(line)
    }

    /// The quickest way from node `from` to `goal` (Dijkstra over the edges' seconds), None when none
    /// reaches it.
    pub fn route(&self, from: usize, goal: Goal) -> Option<Route> {
        let n = self.nodes.len();
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (e, edge) in self.edges.iter().enumerate() {
            adj[edge.a].push(e);
            adj[edge.b].push(e);
        }
        let done = |k: usize| match goal {
            Goal::Node(g) => k == g,
            Goal::Place(p) => self.nodes[k].place == p,
        };
        let mut time = vec![f32::INFINITY; n];
        // The node each was reached from, and the edge it was reached by: None straight across an open floor.
        let mut came: Vec<Option<(usize, Option<usize>)>> = vec![None; n];
        let mut heap = BinaryHeap::new();
        time[from] = 0.0;
        heap.push(Open { s: 0.0, node: from });
        let mut end = None;
        while let Some(Open { s, node }) = heap.pop() {
            if s > time[node] {
                continue;
            }
            if done(node) {
                end = Some(node);
                break;
            }
            for &e in &adj[node] {
                let edge = &self.edges[e];
                let next = if edge.a == node { edge.b } else { edge.a };
                let there = s + edge.time_s;
                if there < time[next] {
                    time[next] = there;
                    came[next] = Some((node, Some(e)));
                    heap.push(Open { s: there, node: next });
                }
            }
            // Straight across an open floor, to every node on it; from one that was itself reached so, none is any nearer.
            let WayNode { at, place, floor } = self.nodes[node];
            if self.places[place].floors[floor].open && !matches!(came[node], Some((_, None))) {
                for &next in self.of_place[place].iter().filter(|&&m| m != node && self.nodes[m].floor == floor) {
                    // (No way is shorter than straight there, so most need not be worked out.)
                    if s + counted_near(self.nodes[next].at, at, self.round_m).distance(at) / WALK_MPS >= time[next] {
                        continue;
                    }
                    let Some(line) = self.across(node, next) else { continue };
                    let there = s + line_length(&line) / WALK_MPS;
                    if there < time[next] {
                        time[next] = there;
                        came[next] = Some((node, None));
                        heap.push(Open { s: there, node: next });
                    }
                }
            }
        }
        let end = end?;
        // Walk back from the end, then lay the edges' lines end to end from the start.
        let mut path = Vec::new();
        let mut at = end;
        while let Some((from, e)) = came[at] {
            path.push((from, e, at));
            at = from;
        }
        path.reverse();
        let mut line = vec![self.nodes[from].at];
        let mut legs: Vec<Leg> = Vec::new();
        let mut length_m = 0.0;
        for (from, e, to) in path {
            let across;
            let edge = match e {
                Some(e) => &self.edges[e],
                None => {
                    let ends = self.across(from, to).unwrap_or_default();
                    let length_m = line_length(&ends);
                    across = WayEdge { a: from, b: to, by: By::Across, length_m, time_s: length_m / WALK_MPS, line: ends };
                    &across
                }
            };
            let mut pts = edge.line.clone();
            if edge.a != from {
                pts.reverse();
            }
            // The line goes on counting the way it came, past half way round too.
            let last = line[line.len() - 1];
            let on = counted_near(pts[0], last, self.round_m) - pts[0];
            line.extend(pts.into_iter().skip(1).map(|p| p + on));
            let was = self.nodes[from].at.y;
            length_m += edge.length_m;
            // Where it ends: a door's metres count to the place it leads into, so a walk goes on in
            // one leg until it changes place or floor.
            let WayNode { at, place, floor } = self.nodes[to];
            let by = if edge.by == By::Door { By::Across } else { edge.by };
            match legs.last_mut() {
                Some(l) if by == By::Across && l.by == by && (l.place, l.floor) == (place, floor) => {
                    l.length_m += edge.length_m;
                    l.time_s += edge.time_s;
                }
                _ => legs.push(Leg { by, place, floor, up: by != By::Across && at.y > was, length_m: edge.length_m, time_s: edge.time_s }),
            }
        }
        line.dedup_by(|q, p| q.distance(*p) < 1e-4);
        Some(Route { length_m, time_s: time[end], line, legs })
    }
}

/// The point of `line` nearest `p` within its first `ahead` metres: how far off it is, squared, the piece
/// of the line it is on and where. The first of equals; none for a line of no pieces.
fn nearest_on(line: &[Vec3], ahead: f32, p: Vec3) -> Option<(f32, usize, Vec3)> {
    let mut gone = 0.0;
    let mut nearest: Option<(f32, usize, Vec3)> = None;
    for (i, w) in line.windows(2).enumerate() {
        if gone > ahead {
            break;
        }
        let along = w[1] - w[0];
        let on = w[0] + along * ((p - w[0]).dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let d2 = on.distance_squared(p);
        if nearest.is_none_or(|n| d2 < n.0) {
            nearest = Some((d2, i, on));
        }
        gone += along.length();
    }
    nearest
}

/// How far to the side of a door's middle line a person is still in its way, metres (`Ways::add_point`):
/// anywhere a body fits between a door's posts.
const IN_A_DOOR_M: f32 = 0.3;
/// How far a person may be from a way and still be on it, metres (`go_on`): anywhere in a lift's car.
const OFF_WAY_M: f32 = 1.0;
/// How far ahead along a way `go_on` looks for where a person now is, metres, so a way that comes back
/// past itself is not cut short.
const LOOK_AHEAD_M: f32 = 2.0;

/// Take the part of `line` a person whose feet are at `feet` has passed off its start: between two steps,
/// and between two floors (on a stair, in a lift's moving car), where no way can be asked for afresh.
/// False, with the line as it was, when they are not on it.
pub fn go_on(line: &mut Vec<Vec3>, feet: Vec3) -> bool {
    match nearest_on(line, LOOK_AHEAD_M, feet) {
        Some((d2, i, p)) if d2 <= OFF_WAY_M * OFF_WAY_M => {
            line.splice(..=i, [p]);
            true
        }
        _ => false,
    }
}

/// How far a corner may lie off a straight stretch and still be no turn, metres (`next_turn`).
const STRAIGHT_M: f32 = 0.05;

/// Where a person at the start of `line` heads now (Guide me, rung 3): the end of the straight stretch
/// they are on, where the way turns. Nearer than `reach` metres to it, the point `reach` metres along the
/// line, so it leads them round the corner and never at what stands inside it; and where the line goes
/// to another floor (a lift, a flight), that ride's far end. The line's end when it is nearer than all
/// of these; none for no line.
pub fn next_turn(line: &[Vec3], reach: f32) -> Option<Vec3> {
    let from = *line.first()?;
    let straight = |to: usize| line[1..to].iter().all(|p| nearest_on(&[from, line[to]], 0.0, *p).is_some_and(|(d2, ..)| d2 <= STRAIGHT_M * STRAIGHT_M));
    let turn = (1..line.len()).take_while(|&i| straight(i)).last().unwrap_or(0);
    let mut left = reach - from.distance(line[turn]);
    if left <= 0.0 {
        return Some(line[turn]);
    }
    for w in line[turn..].windows(2) {
        let long = w[0].distance(w[1]);
        if (w[1].y - w[0].y).abs() > STANDS_M {
            return Some(w[1]);
        }
        if long >= left {
            return Some(w[0] + (w[1] - w[0]) * (left / long));
        }
        left -= long;
    }
    line.last().copied()
}

/// The leg a person going along `legs` is told of next: the ride or climb they are at, else the one
/// after the walk they are on. None on the last walk.
pub fn next_leg(legs: &[Leg]) -> Option<usize> {
    let i = usize::from(legs.first()?.by == By::Across);
    (i < legs.len()).then_some(i)
}

/// How far over or under a floor feet still stand on it, metres (`Ways::stands_on_a_floor`): less than a
/// stair's lowest tread.
const STANDS_M: f32 = 0.1;

/// A node in Dijkstra's open set, the soonest reached first.
#[derive(Clone, Copy, PartialEq)]
struct Open {
    s: f32,
    node: usize,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, o: &Self) -> Ordering {
        o.s.total_cmp(&self.s).then_with(|| o.node.cmp(&self.node))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

#[cfg(test)]
#[path = "route_tests.rs"]
mod tests;
