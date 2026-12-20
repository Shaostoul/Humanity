//! DIRECTIONS ABOARD (Maps increment 4, rung 1, 2026-12-20; docs/design/maps-zoom-to-anything.md,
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
//! walls and furniture the walk collides with (`crowd_nav`: Recast-style cells, A* and the funnel),
//! so a route never goes through a wall or a table. The route is the shortest walk over the graph
//! (Dijkstra, 1959), and its time is its length at a walking pace.
//!
//! ONE DECK. Rung 1 walks the deck a person stands on: the places `door_points` gives are the deck's
//! (the home pods 18 m down join by the home's lift, and the hangars by nothing yet). The lifts and
//! stairs as legs of a route are rung 2 (the design's section 6, increment 4's rungs).
//!
//! KEPT WHILE THE SHIP STANDS. Building a walled place's navigation mesh is nearly all of a request's
//! cost (your home's, 34 x 55 m with its walls and furniture, is 242 of 248 ms in a test build), and
//! it depends only on the ship. So a caller keeps one `Ways` for the ship as it stands, its meshes
//! built as walks first need them, and each request adds its points after a `mark` and takes them
//! away again with `rewind`. The Map page keeps it while the ship's hash holds and builds it again for
//! every request when the Dev page's "turn off all reuse" is on (the reuse rule). Plain geometry with
//! no GPU in it, in the crate the relay compiles too.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use glam::{Vec2, Vec3};

use crate::crowd_nav::mesh::{FloorRect, Footprint, NavInput, NavMesh};
use crate::crowd_nav::path::find_path;
use crate::door_points::door_points;
use crate::ship_structure::ShipStructure;
use crate::wall_collision::{everyones_walls, WallSegment};

/// The walking pace a route's time is counted at, metres a second: the design's 1.4 m/s
/// (docs/design/maps-zoom-to-anything.md, increment 4), an adult's comfortable walk.
pub const WALK_MPS: f32 = 1.4;

/// How far from a point the walkable floor is looked for inside a walled place, metres: from a
/// machine's middle to the floor beside it, or from a room's middle past the bed standing there.
pub const SNAP_M: f32 = 3.0;

/// One place a walk crosses: a `door_points` place (a shared zone or a plot), its box in ship metres
/// (y: its floor and its top), and whether it is open (nothing in it to walk round).
#[derive(Debug, Clone, PartialEq)]
pub struct WayPlace {
    /// "zone:<zone id>" or "plot:<plot id>", as `door_points` names it.
    pub id: String,
    pub min: Vec3,
    pub max: Vec3,
    pub open: bool,
}

impl WayPlace {
    /// Whether `p` stands in this place: inside its box across the floor, and from a little under its
    /// floor up to its top.
    pub fn holds(&self, p: Vec3) -> bool {
        p.x >= self.min.x - 1e-3 && p.x <= self.max.x + 1e-3 && p.z >= self.min.z - 1e-3 && p.z <= self.max.z + 1e-3 && p.y >= self.min.y - 0.5 && p.y <= self.max.y
    }

    /// Its floor's area, square metres: the smaller of two places holding a point is the one meant.
    fn area(&self) -> f32 {
        (self.max.x - self.min.x) * (self.max.z - self.min.z)
    }
}

/// A point a walk can reach: where it is (ship metres, on its place's floor) and its place (an index
/// into `Ways::places`).
#[derive(Debug, Clone, PartialEq)]
pub struct WayNode {
    pub at: Vec3,
    pub place: usize,
}

/// A walk between two nodes: the line walked (ship metres, on the floor), its length, and the place
/// it crosses (None for a door, from one place into the next).
#[derive(Debug, Clone, PartialEq)]
pub struct WayEdge {
    pub a: usize,
    pub b: usize,
    pub line: Vec<Vec3>,
    pub length_m: f32,
    pub place: Option<usize>,
}

/// The ship's ways (see the module doc): kept while the ship stands, each request's points added
/// after a `mark` and taken away with `rewind`.
pub struct Ways {
    pub places: Vec<WayPlace>,
    pub nodes: Vec<WayNode>,
    pub edges: Vec<WayEdge>,
    /// Each walled place's navigation mesh, built when it first had two nodes to join (None for an
    /// open place, and for a walled one no walk crosses).
    meshes: Vec<Option<NavMesh>>,
    walls: Vec<WallSegment>,
    footprints: Vec<Footprint>,
    floors: Vec<Vec<FloorRect>>,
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

/// A route: the line walked from its start to its end (ship metres, on the floors), its length, and
/// its legs (each place it crosses, in order, with the metres walked in it).
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub line: Vec<Vec3>,
    pub length_m: f32,
    pub legs: Vec<(usize, f32)>,
}

impl Route {
    /// How long the walk takes at `WALK_MPS`, seconds.
    pub fn walk_s(&self) -> f32 {
        self.length_m / WALK_MPS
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
        let mut places = Vec::new();
        let mut floors = Vec::new();
        for p in &report.places {
            let (min, max) = (Vec3::from_array(p.min), Vec3::from_array(p.max));
            // The floor the place's walk stands on: every zone and corridor deck there, and the place's
            // own box (a neighbour's plot is no zone, yet its garden is floor).
            let mut floor = crate::crowd_nav::floor::floor_rects(ship, min.y);
            floor.push(FloorRect { min: (min.x, min.z), max: (max.x, max.z) });
            let input = NavInput { min: (min.x, min.z), max: (max.x, max.z), feet_y: min.y, walls: &walls, footprints, floor: &floor, radius: crate::crowd_nav::BODY_RADIUS_M };
            // Open when nothing that stops a body stands INSIDE the box: a wall along its edge (a
            // garden's wall beside a street) leaves every straight line inside the box clear.
            let inner = (Vec2::new(min.x, min.z) + Vec2::splat(OPEN_EDGE_M), Vec2::new(max.x, max.z) - Vec2::splat(OPEN_EDGE_M));
            let open = !input.walls_here().any(|w| segment_hits_box(Vec2::new(w.a.0, w.a.1), Vec2::new(w.b.0, w.b.1), inner.0, inner.1))
                && !input.footprints_here().any(|f| {
                    let (x0, z0, x1, z1) = f.bounds();
                    x1 > inner.0.x && x0 < inner.1.x && z1 > inner.0.y && z0 < inner.1.y
                });
            places.push(WayPlace { id: p.id.clone(), min, max, open });
            floors.push(floor);
        }
        let mut ways = Ways { meshes: (0..places.len()).map(|_| None).collect(), places, nodes: Vec::new(), edges: Vec::new(), walls, footprints: footprints.to_vec(), floors };
        // Through every door: a step a metre inside each end, on the floor, and the line between them
        // through the door's two mouths.
        for d in &report.doors {
            let (Some(pa), Some(pb)) = (ways.place_index(&d.from), ways.place_index(&d.to)) else { continue };
            let floor_of = |i: usize, p: [f32; 3]| Vec3::new(p[0], ways.places[i].min.y, p[2]);
            let (sa, sb) = (floor_of(pa, d.steps[0]), floor_of(pb, d.steps[1]));
            let (ma, mb) = (Vec3::new(d.mouths[0][0], sa.y, d.mouths[0][2]), Vec3::new(d.mouths[1][0], sb.y, d.mouths[1][2]));
            let a = ways.push_node(sa, pa);
            let b = ways.push_node(sb, pb);
            let line = vec![sa, ma, mb, sb];
            ways.edges.push(WayEdge { a, b, length_m: line_length(&line), line, place: None });
        }
        // The points to reach.
        let wanted: Vec<Option<usize>> = points
            .iter()
            .map(|(place, at)| {
                let i = ways.place_index(place)?;
                Some(ways.push_node(Vec3::new(at.x, ways.places[i].min.y, at.z), i))
            })
            .collect();
        // Every two nodes of a place joined across it.
        for i in 0..ways.places.len() {
            let here: Vec<usize> = (0..ways.nodes.len()).filter(|&n| ways.nodes[n].place == i).collect();
            for (k, &a) in here.iter().enumerate() {
                for &b in &here[k + 1..] {
                    ways.join(a, b);
                }
            }
        }
        (ways, wanted)
    }

    /// The index of the place `door_points` names `id`.
    pub fn place_index(&self, id: &str) -> Option<usize> {
        self.places.iter().position(|p| p.id == id)
    }

    /// The place `p` stands in (the smallest holding it), if any.
    pub fn place_at(&self, p: Vec3) -> Option<usize> {
        (0..self.places.len()).filter(|&i| self.places[i].holds(p)).min_by(|&a, &b| self.places[a].area().total_cmp(&self.places[b].area()))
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

    fn push_node(&mut self, at: Vec3, place: usize) -> usize {
        self.nodes.push(WayNode { at, place });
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
        self.nodes.truncate(mark.nodes);
    }

    /// Add a node at `at` in place `place` (where you stand), joined to every node of that place.
    pub fn add_point(&mut self, place: usize, at: Vec3) -> usize {
        let n = self.push_node(Vec3::new(at.x, self.places[place].min.y, at.z), place);
        let here: Vec<usize> = (0..n).filter(|&k| self.nodes[k].place == place).collect();
        for k in here {
            self.join(n, k);
        }
        n
    }

    /// Join nodes `a` and `b` of one place: a straight line across an open place, the walk over its
    /// navigation mesh across a walled one (no edge when no walk joins them there).
    fn join(&mut self, a: usize, b: usize) {
        let place = self.nodes[a].place;
        let (pa, pb) = (self.nodes[a].at, self.nodes[b].at);
        let line = if self.places[place].open { Some(vec![pa, pb]) } else { self.walk_inside(place, pa, pb) };
        if let Some(line) = line {
            self.edges.push(WayEdge { a, b, length_m: line_length(&line), line, place: Some(place) });
        }
    }

    /// The walk from `a` to `b` inside the walled place `place`, over its navigation mesh (built on
    /// first use): each end put on the walkable floor nearest it (a machine's middle to the floor
    /// beside it), the corners of the path between, at the place's floor.
    fn walk_inside(&mut self, place: usize, a: Vec3, b: Vec3) -> Option<Vec<Vec3>> {
        if self.meshes[place].is_none() {
            let p = &self.places[place];
            let input = NavInput { min: (p.min.x, p.min.z), max: (p.max.x, p.max.z), feet_y: p.min.y, walls: &self.walls, footprints: &self.footprints, floor: &self.floors[place], radius: crate::crowd_nav::BODY_RADIUS_M };
            self.meshes[place] = Some(NavMesh::build(&input));
        }
        let mesh = self.meshes[place].as_ref()?;
        let y = self.places[place].min.y;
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

    /// The shortest walk from node `from` to `goal` (Dijkstra over the edges), None when no walk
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
        let mut dist = vec![f32::INFINITY; n];
        let mut came: Vec<Option<usize>> = vec![None; n];
        let mut heap = BinaryHeap::new();
        dist[from] = 0.0;
        heap.push(Open { d: 0.0, node: from });
        let mut end = None;
        while let Some(Open { d, node }) = heap.pop() {
            if d > dist[node] {
                continue;
            }
            if done(node) {
                end = Some(node);
                break;
            }
            for &e in &adj[node] {
                let edge = &self.edges[e];
                let next = if edge.a == node { edge.b } else { edge.a };
                let nd = d + edge.length_m;
                if nd < dist[next] {
                    dist[next] = nd;
                    came[next] = Some(e);
                    heap.push(Open { d: nd, node: next });
                }
            }
        }
        let end = end?;
        // Walk back from the end, then lay the edges' lines end to end from the start.
        let mut path = Vec::new();
        let mut at = end;
        while let Some(e) = came[at] {
            path.push(e);
            let edge = &self.edges[e];
            at = if edge.a == at { edge.b } else { edge.a };
        }
        path.reverse();
        let mut line = vec![self.nodes[from].at];
        let mut legs: Vec<(usize, f32)> = Vec::new();
        let mut cursor = from;
        for e in path {
            let edge = &self.edges[e];
            let forward = edge.a == cursor;
            let mut pts = edge.line.clone();
            if !forward {
                pts.reverse();
            }
            line.extend(pts.into_iter().skip(1));
            cursor = if forward { edge.b } else { edge.a };
            // A door's metres count to the place it leads into.
            let place = edge.place.unwrap_or(self.nodes[cursor].place);
            match legs.last_mut() {
                Some((p, m)) if *p == place => *m += edge.length_m,
                _ => legs.push((place, edge.length_m)),
            }
        }
        line.dedup_by(|q, p| q.distance(*p) < 1e-4);
        Some(Route { length_m: dist[end], line, legs })
    }
}

/// A node in Dijkstra's open set, the nearest first.
#[derive(Clone, Copy, PartialEq)]
struct Open {
    d: f32,
    node: usize,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, o: &Self) -> Ordering {
        o.d.total_cmp(&self.d).then_with(|| o.node.cmp(&self.node))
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
