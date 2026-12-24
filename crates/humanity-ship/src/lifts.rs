//! The ship's ELEVATORS as plain data (v0.590, ship homes increment 7): each one aboard with its key,
//! its base, its turn, its type and the STOPS its shaft spans, read from the ship's zones. The
//! footing runs the cars and rides them (engine/footing.rs `elevator_tick`, `ElevatorCars`), the
//! HUD names one by its stops (gui/pages/hud.rs `lift_card`), the probe and the drawing list them.
//! Here, in the ship, since the crate split's rung 0, part B (2026-10-31): it is ship geometry and
//! nothing else, and the HUD (the GUI crate's, under the engine) reads it too; it was
//! engine/footing.rs's.

use glam::Vec3;

use crate::home_structure::{HomeStructure, STOREY_EPS};
use crate::ship_structure::{ShipStructure, ShipZone};
use crate::structure::{self, StructureKind, StructureType};

/// An elevator's key in `ElevatorCars`: its zone's id (`ShipZone::id`) and its own id
/// (`PlacedStructure::id`, unique in its body and never empty: `settle_structures` gives every
/// piece read one, and the editor every piece it places). Neither changes when the build editor
/// adds or takes out a piece (the increment 7 follow-ups, 2026-10-21): the cars were keyed by
/// (zone index, structure index), and since a car's state survives the editor
/// (`pause_elevators`), taking out a piece listed before an elevator handed its car to the next
/// one down the list.
pub type LiftKey = (String, String);

/// One elevator aboard (`lifts`): its key in `ElevatorCars`, its base (world metres, the floor it
/// stands on), its yaw (radians), its type, and its STOPS.
pub struct Lift {
    pub key: LiftKey,
    pub base: Vec3,
    pub yaw: f32,
    pub ty: &'static StructureType,
    /// Metres over the base, bottom up, the first 0: the storey floors its shaft spans, the
    /// base and every storey floor of its body over it up to the shaft's top (the type's height,
    /// `StructureType::size.1`), and of every other zone the shaft rises into (`stops_through`). The shaft's own top is not a stop unless a storey floor is there
    /// (the acre's upper floor, docs/design/ship-homes-increment-7-plan.md). In a body of one storey an elevator has
    /// the one stop and stays where it is: there is nowhere for it to go.
    pub stops: Vec<f32>,
}

/// How far from a car's footprint a door is its landing's door, metres (2026-12-18): a door in
/// the shaft's wall, beyond the gap the car runs in (the home lift's 0.27 m, data/ship/home_pod.ron)
/// and the wall's half thickness. Such a door is shut while the car is on another floor (engine
/// footing.rs `lift_landing_open`); it was 0.3 m, which left the home lift's doors, 0.345 m from
/// its car, sliding open onto an empty shaft.
pub const LANDING_DOOR_REACH_M: f32 = 0.45;

/// How fast an elevator car travels, metres a second, when its type names no speed of its own
/// (`StructureType::speed_m_s`): v0.590's half of its 3 m travel a second.
pub const ELEVATOR_SPEED_M_S: f32 = 1.5;

impl Lift {
    /// How fast its car travels, metres a second: its type's speed, else `ELEVATOR_SPEED_M_S`. The
    /// game runs the car at it (engine/footing.rs `elevator_tick`) and a route times a ride by it.
    pub fn speed_m_s(&self) -> f32 {
        self.ty.speed_m_s.unwrap_or(ELEVATOR_SPEED_M_S)
    }

    /// True when the floor point (x, z) is within `margin` metres of the shaft's footprint (0:
    /// in it), in the shaft's own frame, so a turned shaft reaches as far each way.
    pub fn reaches(&self, x: f32, z: f32, margin: f32) -> bool {
        let (lx, lz) = structure::world_to_local_xz((self.base.x, self.base.y, self.base.z), self.yaw, x, z);
        lx.abs() <= self.ty.size.0 * 0.5 + margin && lz.abs() <= self.ty.size.2 * 0.5 + margin
    }
}

/// The stops of an elevator standing at body-local height `base_y` in `body`, with a shaft
/// `shaft` metres tall (`Lift::stops`).
fn lift_stops(body: &HomeStructure, base_y: f32, shaft: f32) -> Vec<f32> {
    let mut stops = vec![0.0];
    for storey in body.storeys() {
        let up = storey.floor - base_y;
        if up > STOREY_EPS && up <= shaft + STOREY_EPS {
            stops.push(up);
        }
    }
    stops
}

/// The stops a shaft standing at `base` (world metres) in zone `zi`, `shaft` metres tall, has in
/// the OTHER zones it rises through, added to `stops` in order: every storey floor of a zone whose
/// box holds the shaft's base point across the floor, within the shaft's height (the home's lift,
/// 2026-12-18: it stands in the home pod on the underside's floor, docs/design/home-grid.md section
/// 3, a zone of its own, and rises 18 m into the house on the plot over it, another). A home put
/// away holds no stop.
fn stops_through(ship: &ShipStructure, zi: usize, base: Vec3, shaft: f32, stops: &mut Vec<f32>) {
    for (zj, other) in ship.zones.iter().enumerate() {
        if zj == zi || ship.is_away_home(zj) {
            continue;
        }
        let (ox, oy, oz) = other.origin;
        if base.x < ox || base.x > ox + other.body.width || base.z < oz || base.z > oz + other.body.depth {
            continue;
        }
        for storey in other.body.storeys() {
            let up = oy + storey.floor - base.y;
            if up > STOREY_EPS && up <= shaft + STOREY_EPS && !stops.iter().any(|s| (s - up).abs() <= STOREY_EPS) {
                stops.push(up);
            }
        }
    }
    stops.sort_by(f32::total_cmp);
}

/// A WAY UP THROUGH A FLOOR (2026-12-22, docs/design/home-grid.md section 12.3): a lift's shaft or a
/// stair that stands in one zone and comes up through the floor of the zone over it (the home's lift
/// from its pod, a public stair from the station under the square). That floor is open over the way's
/// footprint, both where it is walked (engine/footing.rs) and where it is drawn
/// (`ShipStructure::generate_meshes_at`), so the two can never differ, and no file says it twice: the
/// opening is where the piece is.
#[derive(Clone, Copy)]
pub struct WayUp {
    /// The zone it stands in, an index into `ShipStructure::zones`.
    pub zone: usize,
    /// Its base, world metres.
    pub base: Vec3,
    /// Its turn, radians.
    pub yaw: f32,
    pub ty: &'static StructureType,
}

impl WayUp {
    /// True when a floor at the world height `y` is open over this way: for a lift any floor its
    /// shaft reaches over its own base, for a stair the one floor its last tread is level with (the
    /// flights under it land on slabs of the stair's own zone).
    pub fn opens(&self, y: f32) -> bool {
        let up = y - self.base.y;
        let top = self.ty.size.1;
        match self.ty.kind {
            StructureKind::Elevator => up > STOREY_EPS && up <= top + STOREY_EPS,
            _ => (up - top).abs() <= STOREY_EPS,
        }
    }

    /// True when the floor point (x, z) is over the way's footprint.
    pub fn over(&self, x: f32, z: f32) -> bool {
        structure::in_footprint(self.ty, (self.base.x, self.base.y, self.base.z), self.yaw, x, z)
    }

    /// The way a flight, a ramp or a ladder is walked, world metres: from `before` metres in front of its foot, over its foot and
    /// its head, to as far past that. It rises from its low end (local -z) to its high end (+z), as `structure::local_mesh`
    /// builds a flight; a ladder is climbed from its -z side and stepped off on its +z side.
    pub fn line(&self, before: f32) -> [Vec3; 4] {
        let (s, c) = crate::det_math::sin_cos(self.yaw);
        let at = |z: f32, up: f32| self.base + Vec3::new(z * s, up, z * c);
        let (hd, h) = (self.ty.size.2 * 0.5, self.ty.size.1);
        [at(-hd - before, 0.0), at(-hd, 0.0), at(hd, h), at(hd + before, h)]
    }

    /// The footprint's bounds, world (min x, min z, max x, max z): the footprint itself for a piece
    /// turned by quarter turns, as every way up is.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let (hw, _, hd) = structure::rotated_half_extents(self.ty, self.yaw);
        (self.base.x - hw, self.base.z - hd, self.base.x + hw, self.base.z + hd)
    }
}

/// Every piece whose type `is_one` in the zones that are `near` (not those of a home put away), as a way up.
fn pieces<'a>(ship: &'a ShipStructure, near: impl Fn(&ShipZone) -> bool + 'a, is_one: fn(&StructureType) -> bool) -> impl Iterator<Item = WayUp> + 'a {
    ship.zones.iter().enumerate().filter(move |(zi, z)| !ship.is_away_home(*zi) && near(*z)).flat_map(move |(zi, zone)| {
        let o = zone.origin_vec();
        zone.body.structures.iter().filter_map(move |ps| {
            let ty = structure::structure_type(&ps.type_id).filter(|ty| is_one(ty))?;
            Some(WayUp { zone: zi, base: Vec3::new(ps.pos.0, ps.pos.1, ps.pos.2) + o, yaw: ps.rot_deg.to_radians(), ty })
        })
    })
}

/// Every way up of the ship: its lifts and its flights of stairs.
pub fn ways_up(ship: &ShipStructure) -> impl Iterator<Item = WayUp> + '_ {
    ways_up_near(ship, |_| true)
}

/// Those that stand in the zones that are `near`.
pub fn ways_up_near<'a>(ship: &'a ShipStructure, near: impl Fn(&ShipZone) -> bool + 'a) -> impl Iterator<Item = WayUp> + 'a {
    pieces(ship, near, |ty| ty.kind == StructureKind::Elevator || (ty.kind == StructureKind::Stairs && ty.shape == structure::MeshShape::Steps))
}

/// Every flight of stairs, ramp and ladder in the zones that are `near`: what is climbed on foot.
pub fn climbs<'a>(ship: &'a ShipStructure, near: impl Fn(&ShipZone) -> bool + 'a) -> impl Iterator<Item = WayUp> + 'a {
    pieces(ship, near, |ty| matches!(ty.kind, StructureKind::Stairs | StructureKind::Ladder))
}

/// The openings in zone `zi`'s own floor, body-local (min x, min z, max x, max z): where the ways up
/// of the OTHER zones come through it. Empty for nearly every zone.
pub fn floor_openings(ship: &ShipStructure, zi: usize) -> Vec<(f32, f32, f32, f32)> {
    openings_of(ship, zi, ways_up(ship))
}

/// The same, of these ways up.
pub fn openings_of(ship: &ShipStructure, zi: usize, ways: impl Iterator<Item = WayUp>) -> Vec<(f32, f32, f32, f32)> {
    let Some(z) = ship.zones.get(zi) else { return Vec::new() };
    let (ox, oy, oz) = z.origin;
    ways.filter(|w| w.zone != zi && w.opens(oy))
        .map(|w| w.rect())
        .map(|(x0, z0, x1, z1)| ((x0 - ox).max(0.0), (z0 - oz).max(0.0), (x1 - ox).min(z.body.width), (z1 - oz).min(z.body.depth)))
        .filter(|(x0, z0, x1, z1)| x1 - x0 > STOREY_EPS && z1 - z0 > STOREY_EPS)
        .collect()
}

/// Every elevator of the ship, with its stops (not a home put away: nobody is there). A shaft's
/// stops are its own body's storeys (`lift_stops`) and those of the zones it rises through
/// (`stops_through`).
pub fn lifts(ship: &ShipStructure) -> Vec<Lift> {
    let mut out = Vec::new();
    for (zi, zone) in ship.zones.iter().enumerate() {
        if ship.is_away_home(zi) {
            continue;
        }
        let o = zone.origin_vec();
        for ps in &zone.body.structures {
            let Some(ty) = structure::structure_type(&ps.type_id) else { continue };
            if ty.kind != StructureKind::Elevator {
                continue;
            }
            let base = Vec3::new(ps.pos.0, ps.pos.1, ps.pos.2) + o;
            let mut stops = lift_stops(&zone.body, ps.pos.1, ty.size.1);
            stops_through(ship, zi, base, ty.size.1, &mut stops);
            out.push(Lift { key: (zone.id.clone(), ps.id.clone()), base, yaw: ps.rot_deg.to_radians(), ty, stops });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ship_structure::ShipZone;

    /// A zone of the ship, `ron` its body.
    fn zone(id: &str, origin: (f32, f32, f32), body: &str) -> ShipZone {
        ShipZone { id: id.into(), label: String::new(), purpose: "residence".into(), origin, body: ron::from_str(body).expect("a body literal parses") }
    }

    /// A pod 18 m under a house: the pod (8 x 8 x 3 m, at y -18) holds a home lift (its 20.4 m
    /// frame) at (5, 4) in it; the house, 10 x 10 x 5 m with a slab at 3 m (storeys 0 and 3),
    /// stands at the origin with `house_x` its corner along x.
    fn pod_under_house(house_x: f32) -> ShipStructure {
        let pod = zone("pod", (0.0, -18.0, 0.0), r#"(width: 8.0, depth: 8.0, height: 3.0, structures: [(id: "lift", type_id: "home_lift", pos: (5.0, 0.0, 4.0))])"#);
        let house = zone("house", (house_x, 0.0, 0.0), r#"(width: 10.0, depth: 10.0, height: 5.0, floors: [(a: (0.0, 0.0), b: (2.0, 2.0), top: 3.0)])"#);
        ShipStructure { zones: vec![pod, house], ..Default::default() }
    }

    /// A FLOOR IS OPEN WHERE A WAY UP COMES THROUGH IT, AND NOWHERE ELSE (2026-12-22). The house's
    /// floor over the pod is open over its lift's 1.4 x 2.4 m car, and drawn in pieces that cover the
    /// rest of it exactly; the pod's own floor, which the lift stands on, is whole. A stair of six
    /// flights opens the floor over its top flight alone: the flights under it end on landings.
    #[test]
    fn a_floor_is_open_only_where_a_way_up_comes_through_it() {
        let ship = pod_under_house(0.0);
        assert_eq!(floor_openings(&ship, 0), vec![], "the pod's floor is under its lift, not over it");
        let open = floor_openings(&ship, 1);
        assert_eq!(open.len(), 1, "{open:?}");
        let (x0, z0, x1, z1) = open[0];
        for (got, want) in [(x0, 4.3), (z0, 2.8), (x1, 5.7), (z1, 5.2)] {
            assert!((got - want).abs() < 1e-3, "the opening is the car's footprint: {open:?}");
        }
        let up = |m: &crate::fibonacci::HomesteadMeshes, floor_y: f32| -> f32 {
            m.floors.iter().flat_map(|(v, i, ..)| i.chunks(3).map(move |t| [v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]]))
                .filter(|t| t.iter().all(|p| (p.position[1] - floor_y).abs() < 1e-3 && p.normal[1] > 0.9))
                .map(|t| {
                    let [a, b, c] = t.map(|p| Vec3::from(p.position));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum()
        };
        let drawn = up(&ship.generate_meshes(), 0.0);
        assert!((drawn - (100.0 - 1.4 * 2.4)).abs() < 1e-2, "the house's floor is drawn over all but the lift: {drawn} m2");

        // The stair: flights at 0, 3 ... 15 m of a shaft standing 18 m under a floor.
        let flights: Vec<String> = (0..6)
            .map(|i| format!("(id: \"f{i}\", type_id: \"stairs_public\", pos: ({}, {}.0, 4.0), rot_deg: {}.0)", if i % 2 == 0 { "0.8" } else { "2.4" }, i * 3, (i % 2) * 180))
            .collect();
        let shaft = zone("stair", (3.0, -18.0, 1.0), &format!("(width: 3.3, depth: 8.0, height: 18.0, structures: [{}])", flights.join(", ")));
        let square = zone("square", (0.0, 0.0, 0.0), "(width: 20.0, depth: 20.0, height: 5.0)");
        let ship = ShipStructure { zones: vec![shaft, square], ..Default::default() };
        let open = floor_openings(&ship, 1);
        assert_eq!(open.len(), 1, "one flight comes through the square's floor: {open:?}");
        let mid = ((open[0].0 + open[0].2) * 0.5, (open[0].1 + open[0].3) * 0.5);
        assert!((mid.0 - 5.4).abs() < 1e-3 && (mid.1 - 5.0).abs() < 1e-3, "the opening is over the top flight: {open:?}");
    }

    /// A SHAFT RISING INTO ANOTHER ZONE STOPS AT ITS FLOORS THE SHAFT REACHES, and a zone beside the
    /// shaft adds none (2026-12-18, the home pod's lift, ring_plots `HomePod`). The house over the
    /// pod gives the stop 18 m up (its ground); its 3 m slab, 21 m over the lift's base, is over
    /// the 20.4 m frame and is none. Moved 20 m along x, the house no longer stands over the
    /// shaft's base and the lift has its pod's one stop.
    ///
    /// Seen red 2026-12-18 before `stops_through`: "the lift stops at the pod and the house"
    /// (left: [0.0], right: [0.0, 18.0]).
    #[test]
    fn a_shaft_rising_into_another_zone_stops_at_its_floors_and_a_zone_beside_it_adds_none() {
        let ship = pod_under_house(0.0);
        let l = lifts(&ship);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].key, ("pod".to_string(), "lift".to_string()));
        assert_eq!(l[0].stops, vec![0.0, 18.0], "the lift stops at the pod and the house");
        assert_eq!(lifts(&pod_under_house(20.0))[0].stops, vec![0.0], "a zone beside the shaft adds no stop");
    }
}
