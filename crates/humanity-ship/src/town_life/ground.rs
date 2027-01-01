//! WHERE THEY CAN WALK AND STAND: a town centre's ground as it is built, in metres from its own corner
//! (docs/design/crowd-simulation.md, "One town's day"). The walking map is the crowd's
//! (`crowd_nav::NavMesh`), made from the walls and the furniture that stand there now, and the places
//! people stop at are found on it (`Find`), so a planter moved or a fountain built needs no change here.
//!
//! ROOM FOR SHOULDERS. The crowd's map keeps a body's middle `BODY_RADIUS_M` from everything, the half of
//! its trunk, so an arm and a shoulder went through a wall walked along. Beside what is as high as a
//! shoulder people keep `SHOULDER_M` here, but for the last 0.21 m before a wall ends, where a
//! doorway may be that is too narrow for it. And A DOOR ON HINGES STANDS OPEN IN THE ROOM: it swings away
//! from whoever opens it (`door_anim::swing_away_from`), so its leaf is a wall on both sides of it, and
//! nobody stops or waits where it comes past (`Ground::in_a_door`).
//!
//! THE SAME WHEREVER THE SHIP STANDS. A ship set down at another place has every wall at other numbers,
//! and taking the place off again leaves the last bits different. Everything is measured from the town
//! centre's corner and rounded to the millimetre before the map is made, so the people do not hang on
//! where a game puts its ship.

use super::{mix, Find, TownDay};
use crate::crowd_nav::path::{find_path, Ways};
use crate::crowd_nav::{FloorRect, Footprint, NavInput, NavMesh, BODY_RADIUS_M};
use crate::door_panels::{feet_reach_door, panel_placements};
use crate::home_structure::Zone;
use crate::ship_structure::{ShipStructure, ShipZone};
use crate::wall_collision::{SegmentKind, WallSegment};
use glam::{Vec2, Vec3};
use std::collections::BTreeMap;

/// How far a way's end may be moved to stand on open floor, metres.
const SNAP_M: f32 = 0.8;
/// How far apart people stand side by side along a wall, metres.
const ALONG_M: f32 = 0.8;
/// How far off a wall they step before they walk on, metres.
const STEP_OFF_M: f32 = 0.9;
/// How far a body's middle keeps from a wall and from a door that stands open, metres: the width of a
/// person's shoulders (Fruin, 1971), half of it theirs and half for the arm they swing.
pub(super) const SHOULDER_M: f32 = 0.46;
/// What is as high as this over the floor is beside a shoulder, metres; a planter's rim is not.
pub(super) const SHOULDER_HIGH_M: f32 = 1.3;
/// So much more than on the crowd's map.
pub(super) const MORE_M: f32 = SHOULDER_M - BODY_RADIUS_M;
/// The narrowest door people get through past its own leaf, metres. The leaf of a wider one has room
/// beside it, as far as the doorway allows.
const NARROW_DOOR_M: f32 = 0.8;
/// How far from a way in nobody stops, metres.
const WAY_CLEAR_M: f32 = 2.5;
/// How high over the square's floor a body still counts as on it, metres, and how far under it: the head
/// of the station's stair is seen through its glass.
const ON_THE_SQUARE_M: f32 = 1.0;

/// A town centre as it stands in a ship: its zone, the ship's place of its low corner, and its square's
/// floor as measured from there, and the doors that stand on that floor: those of the station's glass head, not the ones round it.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub id: String,
    pub corner: Vec3,
    pub square: FloorRect,
    pub doors: Vec<Vec3>,
}

impl Site {
    /// How far `p`, in the ship's own metres, is from the square; 0 over it.
    pub fn off(&self, p: Vec3) -> f32 {
        let p = p - self.corner;
        let away = |v: f32, lo: f32, hi: f32| (lo - v).max(v - hi).max(0.0);
        Vec3::new(away(p.x, self.square.min.0, self.square.max.0), p.y, away(p.z, self.square.min.1, self.square.max.1)).length()
    }
}

/// Every town centre of `ship`: the places that hold a room called `day.square`.
pub fn sites(ship: &ShipStructure, day: &TownDay) -> Vec<Site> {
    let site = |z: &ShipZone| {
        let square = floor_of(square_in(z, day)?);
        let on_it = |p: Vec3| square.contains(p.x, p.z) && feet_reach_door(0.0, p.y, p.y + 1.0);
        let doors = panel_placements(&z.body).iter().filter(|p| !p.is_window && on_it(p.hinge)).map(|p| p.center).collect();
        Some(Site { id: z.id.clone(), corner: z.origin_vec(), square, doors })
    };
    ship.zones.iter().filter_map(site).collect()
}

fn floor_of(room: &Zone) -> FloorRect {
    FloorRect { min: (room.origin.0, room.origin.2), max: (room.origin.0 + room.size.0, room.origin.2 + room.size.2) }
}

fn square_in<'a>(zone: &'a ShipZone, day: &TownDay) -> Option<&'a Zone> {
    zone.body.zones.iter().find(|z| z.id == day.square)
}

/// A way in and out on this ground (`WayIn`): `come`'s last point and `go`'s first are on open floor.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub come: Vec<Vec3>,
    pub go: Vec<Vec3>,
}

/// A place to stop: where, and which way what it is beside lies (nothing on open ground).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Vec2,
    pub toward: Option<Vec2>,
}

/// What a town centre's ground is made from, taken out of the ship in a moment, so that the making
/// can be done on another thread.
#[derive(Clone, Debug)]
pub struct Parts {
    /// The town centre, and which of its rooms is the square.
    zone: ShipZone,
    room: usize,
    /// Where each of `TownDay::ways_in` is measured from; None when the ship has no such place.
    from: Vec<Option<Vec3>>,
    walls: Vec<WallSegment>,
    pieces: Vec<(String, Footprint)>,
    doors: Vec<Hinged>,
}

/// A door on hinges: where its hinge is, and its other edge when it is shut.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hinged {
    hinge: Vec2,
    edge: Vec2,
    y0: f32,
    y1: f32,
}

impl Hinged {
    fn wide(&self) -> f32 {
        self.hinge.distance(self.edge)
    }

    /// Its leaf standing open, on both sides of it, each with the room for shoulders beside it.
    fn open(&self) -> [WallSegment; 4] {
        let across = (self.edge - self.hinge).perp();
        let more = (self.wide() - NARROW_DOOR_M).clamp(0.0, MORE_M);
        let leaf = |to: Vec2, more: f32| {
            let from = self.hinge + (to - self.hinge) * (more / self.wide());
            WallSegment { a: (mm(from.x), mm(from.y)), b: (mm(to.x), mm(to.y)), half_thickness: crate::door_panels::PANEL_THICKNESS * 0.5 + more, y0: self.y0, y1: self.y1, kind: SegmentKind::Wall }
        };
        let (one, other) = (self.hinge + across, self.hinge - across);
        [leaf(one, 0.0), leaf(one, more), leaf(other, 0.0), leaf(other, more)]
    }
}

/// The room for shoulders beside `w`: the wall again, so much thicker, without its ends. None for a low
/// one, and for a post.
fn beside_shoulders(w: &WallSegment) -> Option<WallSegment> {
    let (a, b) = (Vec2::new(w.a.0, w.a.1), Vec2::new(w.b.0, w.b.1));
    let long = a.distance(b);
    if w.y1 < SHOULDER_HIGH_M || long <= 2.0 * MORE_M {
        return None;
    }
    let end = (b - a) * (MORE_M / long);
    let (a, b) = (a + end, b - end);
    Some(WallSegment { a: (mm(a.x), mm(a.y)), b: (mm(b.x), mm(b.y)), half_thickness: w.half_thickness + MORE_M, ..*w })
}

impl Parts {
    /// The parts of `site`: the walls every player's game has (`wall_collision::shared_walls`) and `pieces` (each machine's
    /// id and footprint) in the ship's own metres. Err says what is missing.
    pub fn of<'a>(ship: &ShipStructure, day: &TownDay, site: &Site, pieces: impl Iterator<Item = (&'a str, Footprint)>) -> Result<Parts, String> {
        let zone = ship.zones.iter().find(|z| z.id == site.id).ok_or_else(|| format!("the ship has no {:?}", site.id))?;
        let room = zone.body.zones.iter().position(|z| z.id == day.square).ok_or_else(|| format!("{:?} has no {:?}", site.id, day.square))?;
        let (min, max) = day.ground;
        // Only what stands near the ground is measured again; the mesh takes the rest out itself.
        let near = |x0: f32, z0: f32, x1: f32, z1: f32| x1 > min.0 - 2.0 && x0 < max.0 + 2.0 && z1 > min.1 - 2.0 && z0 < max.1 + 2.0;
        Ok(Parts {
            zone: zone.clone(),
            room,
            from: day.ways_in.iter().map(|w| from_of(ship, site, w)).collect(),
            walls: crate::wall_collision::shared_walls(ship).iter().map(|w| wall_from(w, site.corner)).filter(|w| near(w.a.0.min(w.b.0), w.a.1.min(w.b.1), w.a.0.max(w.b.0), w.a.1.max(w.b.1))).collect(),
            doors: doors_of(ship, site, near),
            pieces: pieces.map(|(id, f)| (id, piece_from(&f, site.corner))).filter(|(_, f)| near(f.bounds().0, f.bounds().1, f.bounds().2, f.bounds().3)).map(|(id, f)| (id.to_string(), f)).collect(),
        })
    }
}

/// The doors on hinges on the square's storey that stand `near` the ground, from the town centre's corner.
fn doors_of(ship: &ShipStructure, site: &Site, near: impl Fn(f32, f32, f32, f32) -> bool + Copy) -> Vec<Hinged> {
    let off = |z: &ShipZone| z.origin_vec() - site.corner;
    let mut out = Vec::new();
    for z in ship.zones.iter().filter(|z| near(off(z).x, off(z).z, off(z).x + z.body.width, off(z).z + z.body.depth)) {
        for p in panel_placements(&z.body).iter().filter(|p| !p.is_window && matches!(p.style.as_str(), "swing" | "room" | "gate")) {
            let (hinge, middle) = (p.hinge + off(z), p.center + off(z));
            let at = |v: Vec3| Vec2::new(mm(v.x), mm(v.z));
            let door = Hinged { hinge: at(hinge), edge: at(hinge + (middle - hinge) * 2.0), y0: mm(hinge.y), y1: mm(hinge.y + p.size.y) };
            let w = door.wide();
            if w > 0.1 && feet_reach_door(0.0, door.y0, door.y1) && near(door.hinge.x - w, door.hinge.y - w, door.hinge.x + w, door.hinge.y + w) {
                out.push(door);
            }
        }
    }
    out
}

/// Where `way` is measured from, from the town centre's corner: the nearest place of the name it gives,
/// for a ring has one by each of its town centres.
fn from_of(ship: &ShipStructure, site: &Site, way: &super::WayIn) -> Option<Vec3> {
    let Some(of) = &way.of else { return Some(Vec3::ZERO) };
    let named = |z: &&ShipZone| z.id == *of || z.id.strip_prefix(of.as_str()).is_some_and(|rest| rest.starts_with('-'));
    let off = |z: &ShipZone| z.origin_vec() - site.corner;
    let near = ship.zones.iter().filter(named).min_by(|a, b| off(a).length_squared().total_cmp(&off(b).length_squared()))?;
    let o = off(near);
    Some(Vec3::new(mm(o.x), mm(o.y), mm(o.z)))
}

/// Where a town's people can walk and stand.
#[derive(Clone, Debug, PartialEq)]
pub struct Ground {
    pub mesh: NavMesh,
    pub square: FloorRect,
    /// `TownDay::ways_in`, each None when it does not lead onto the square here.
    pub ways: Vec<Option<Way>>,
    /// The places of each of `TownDay::places`.
    pub spots: Vec<Vec<Spot>>,
    /// The piece of floor the square is part of (`NavMesh::component`).
    main: u32,
    doors: Vec<Hinged>,
}

/// `v` to the millimetre.
fn mm(v: f32) -> f32 {
    (v * 1000.0).round() / 1000.0
}

/// A wall as measured from `corner`.
fn wall_from(w: &WallSegment, corner: Vec3) -> WallSegment {
    let m = w.moved(-corner);
    WallSegment { a: (mm(m.a.0), mm(m.a.1)), b: (mm(m.b.0), mm(m.b.1)), y0: mm(m.y0), y1: mm(m.y1), ..m }
}

/// A piece of furniture as measured from `corner`.
fn piece_from(f: &Footprint, corner: Vec3) -> Footprint {
    Footprint { centre: (mm(f.centre.0 - corner.x), mm(f.centre.1 - corner.z)), y0: mm(f.y0 - corner.y), y1: mm(f.y1 - corner.y), ..*f }
}

impl Ground {
    pub fn build(day: &TownDay, parts: &Parts) -> Result<Ground, String> {
        let square = floor_of(&parts.zone.body.zones[parts.room]);
        let (min, max) = day.ground;
        let footprints: Vec<Footprint> = parts.pieces.iter().map(|p| p.1).collect();
        let mut walls = parts.walls.clone();
        walls.extend(parts.walls.iter().filter_map(beside_shoulders));
        walls.extend(parts.doors.iter().flat_map(Hinged::open));
        let mesh = NavMesh::build(&NavInput { min, max, feet_y: 0.0, walls: &walls, footprints: &footprints, floor: &[], radius: BODY_RADIUS_M });

        // The square's own floor is the piece most of it is in: the ground inside a planter is another.
        let mut pieces_of_floor: BTreeMap<u32, u32> = BTreeMap::new();
        let mut z = square.min.1 + 0.5;
        while z < square.max.1 {
            let mut x = square.min.0 + 0.5;
            while x < square.max.0 {
                if let Some(k) = mesh.poly_at(Vec2::new(x, z)) {
                    *pieces_of_floor.entry(mesh.component(k)).or_default() += 1;
                }
                x += 1.0;
            }
            z += 1.0;
        }
        let main = pieces_of_floor.into_iter().max_by_key(|&(k, n)| (n, std::cmp::Reverse(k))).ok_or("nothing on the square can be walked on")?.0;
        let mut ground = Ground { mesh, square, ways: Vec::new(), spots: Vec::new(), main, doors: parts.doors.clone() };

        ground.ways = day.ways_in.iter().zip(&parts.from).map(|(w, from)| ground.way(w, (*from)?)).collect();
        ground.spots = day.places.iter().map(|p| ground.find(&p.find, parts)).collect();
        Ok(ground)
    }

    fn way(&self, way: &super::WayIn, from: Vec3) -> Option<Way> {
        let points = |list: &[(f32, f32, f32)]| -> Vec<Vec3> { list.iter().map(|p| from + Vec3::new(p.0, p.1, p.2)).collect() };
        let (mut come, mut go) = (points(&way.come), points(&way.go));
        for end in [come.last_mut()?, go.first_mut()?] {
            let on = self.mesh.nearest_walkable_in(flat(*end), SNAP_M, self.main)?;
            *end = Vec3::new(on.x, end.y, on.y);
        }
        Some(Way { come, go })
    }

    /// True where a body may stand and walk to from the square. A point on the very edge of the floor is.
    pub fn open(&self, p: Vec2) -> bool {
        const E: f32 = 0.004;
        [(0.0, 0.0), (E, E), (-E, E), (E, -E), (-E, -E)].iter().any(|&(x, z)| self.mesh.poly_at(p + Vec2::new(x, z)).is_some_and(|k| self.mesh.component(k) == self.main))
    }

    /// True where a door's leaf comes past as it opens, to either side: a place to walk through and not to
    /// stand in.
    pub fn in_a_door(&self, p: Vec2) -> bool {
        self.doors.iter().any(|d| {
            let (along, wide) = ((d.edge - d.hinge) / d.wide(), d.wide());
            let from = p - d.hinge;
            from.length() < wide + BODY_RADIUS_M && from.dot(along) > -BODY_RADIUS_M
        })
    }

    /// True when a body may walk straight from `a` to `b`.
    pub fn clear(&self, a: Vec2, b: Vec2) -> bool {
        let steps = ((b - a).length() / (self.mesh.cell * 0.5)).ceil().max(1.0) as u32;
        (0..=steps).all(|i| self.open(a + (b - a) * (i as f32 / steps as f32)))
    }

    /// The shortest walk from `a` to `b`, its corners and both ends.
    pub fn walk(&self, a: Vec2, b: Vec2) -> Option<Vec<Vec2>> {
        let on = |p: Vec2| self.mesh.nearest_walkable_in(p, 0.3, self.main);
        let mut path = find_path(&self.mesh, on(a)?, on(b)?)?;
        *path.first_mut()? = a;
        *path.last_mut()? = b;
        Some(path)
    }

    /// The walks from `a` to everywhere; None where a walk from it starts a little way off (`walk`).
    pub fn ways_from(&self, a: Vec2) -> Option<Ways> {
        (self.mesh.nearest_walkable_in(a, 0.3, self.main)? == a).then(|| Ways::from(&self.mesh, a))?
    }

    /// `walk` from where `ways` are from to `b`, which costs next to nothing.
    pub fn walk_by(&self, ways: &Ways, b: Vec2) -> Option<Vec<Vec2>> {
        let mut path = ways.to(&self.mesh, self.mesh.nearest_walkable_in(b, 0.3, self.main)?)?;
        *path.last_mut()? = b;
        Some(path)
    }

    /// A step away from what `spot` stands beside, where there is room for one.
    pub fn step_off(&self, at: Vec2, toward: Option<Vec2>) -> Option<Vec2> {
        let off = at - toward? * STEP_OFF_M;
        self.clear(at, off).then_some(off)
    }

    /// True when feet at `p` are on the square, or on the stair where the square's glass shows them.
    pub fn on_the_square(&self, p: Vec3) -> bool {
        p.y > -ON_THE_SQUARE_M && self.square.contains(p.x, p.z)
    }

    /// How much of the walk through `points` is on the square, metres.
    pub fn metres_on_the_square(&self, points: &[Vec3]) -> f32 {
        const STEP: f32 = 0.25;
        let mut on = 0.0;
        for ab in points.windows(2) {
            let long = ab[0].distance(ab[1]);
            let n = (long / STEP).ceil().max(1.0);
            let hits = (0..n as u32).filter(|i| self.on_the_square(ab[0].lerp(ab[1], (*i as f32 + 0.5) / n))).count();
            on += long * hits as f32 / n;
        }
        on
    }

    fn find(&self, find: &Find, parts: &Parts) -> Vec<Spot> {
        let (zone, room) = (&parts.zone, &parts.zone.body.zones[parts.room]);
        let inside = |p: (f32, f32)| p.0 >= self.square.min.0 - 0.3 && p.0 <= self.square.max.0 + 0.3 && p.1 >= self.square.min.1 - 0.3 && p.1 <= self.square.max.1 + 0.3;
        match find {
            Find::Walls { high, long, gap_m } => {
                let mut out = Vec::new();
                for w in &zone.body.walls {
                    let (a, b) = (Vec2::new(w.a.0, w.a.1), Vec2::new(w.b.0, w.b.1));
                    let length = a.distance(b);
                    let fits = |v: f32, (lo, hi): (f32, f32)| v >= lo - 1e-3 && v <= hi + 1e-3;
                    if w.base.abs() > 0.01 || !inside(w.a) || !inside(w.b) || !fits(w.height, *high) || !fits(length, *long) || length < 1e-3 {
                        continue;
                    }
                    let out_of = (b - a).perp() / length;
                    let off = w.resolved_thickness() * 0.5 + gap_m;
                    self.beside(a, b, out_of, off, &mut out);
                    self.beside(a, b, -out_of, off, &mut out);
                }
                out
            }
            Find::Round { what, gap_m } => {
                let called = |id: &str| id == what || id.strip_prefix(what.as_str()).is_some_and(|rest| rest.starts_with(['-', '_']));
                let mut corners: Vec<[Vec2; 4]> = Vec::new();
                for z in zone.body.zones.iter().filter(|z| z.id != room.id && (called(&z.id) || z.type_id == *what) && inside((z.origin.0, z.origin.2))) {
                    let (x0, z0, x1, z1) = (z.origin.0, z.origin.2, z.origin.0 + z.size.0, z.origin.2 + z.size.2);
                    corners.push([Vec2::new(x0, z0), Vec2::new(x1, z0), Vec2::new(x1, z1), Vec2::new(x0, z1)]);
                }
                for (_, f) in parts.pieces.iter().filter(|(id, f)| called(id) && inside(f.centre)) {
                    let w = f.walls();
                    corners.push([w[0].a, w[1].a, w[2].a, w[3].a].map(|p| Vec2::new(p.0, p.1)));
                }
                let mut out = Vec::new();
                for c in corners {
                    let middle = (c[0] + c[1] + c[2] + c[3]) * 0.25;
                    for i in 0..4 {
                        let (a, b) = (c[i], c[(i + 1) % 4]);
                        if a.distance(b) < 1e-3 {
                            continue;
                        }
                        let n = (b - a).perp() / a.distance(b);
                        let away = if n.dot(a - middle) < 0.0 { -n } else { n };
                        self.beside(a, b, away, *gap_m, &mut out);
                    }
                }
                out
            }
            Find::Open { clear_m, apart_m } => {
                const GRID_M: f32 = 0.5;
                let (w, d) = (self.square.max.0 - self.square.min.0, self.square.max.1 - self.square.min.1);
                let (nx, nz) = ((w / GRID_M) as u64, (d / GRID_M) as u64);
                let mouths: Vec<Vec2> = self.ways.iter().flatten().flat_map(|w| [w.come.last(), w.go.first()]).flatten().map(|p| flat(*p)).collect();
                // In an order of no pattern, each kept when it is far enough from those kept before it, so
                // people stand about and not in rows.
                let mut order: Vec<(u64, u64, u64)> = (2..nx.saturating_sub(1)).flat_map(|i| (2..nz.saturating_sub(1)).map(move |j| (mix(0x0be2, &[i, j]), i, j))).collect();
                order.sort_unstable();
                let mut kept: Vec<Vec2> = Vec::new();
                for (_, i, j) in order {
                    let p = Vec2::new(self.square.min.0 + i as f32 * GRID_M, self.square.min.1 + j as f32 * GRID_M);
                    let room_round = self.mesh.nearest_edge(p).is_none_or(|(_, far)| far + BODY_RADIUS_M >= *clear_m);
                    if self.open(p) && room_round && !self.in_a_door(p) && mouths.iter().all(|m| m.distance(p) >= WAY_CLEAR_M) && kept.iter().all(|k| k.distance(p) >= *apart_m) {
                        kept.push(p);
                    }
                }
                kept.into_iter().map(|at| Spot { at, toward: None }).collect()
            }
        }
    }

    /// The places along the side of `a` to `b` that looks `away`, bodies `off` its line and their radius
    /// more; a little farther where something stands in between, as a kerb does.
    fn beside(&self, a: Vec2, b: Vec2, away: Vec2, off: f32, out: &mut Vec<Spot>) {
        let length = a.distance(b);
        let n = (length / ALONG_M).floor().max(1.0);
        for i in 0..n as u32 {
            let along = a.lerp(b, (i as f32 + 0.5) / n);
            let at = (0..6).map(|k| along + away * (off + BODY_RADIUS_M + 0.02 + k as f32 * 0.1)).find(|p| self.open(*p) && self.square.contains(p.x, p.y) && !self.in_a_door(*p));
            out.extend(at.map(|at| Spot { at, toward: Some(-away) }));
        }
    }
}

/// A point's place on the ground.
pub(crate) fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}
