//! Where a point is in the ship (increment 4 of docs/design/ship-homes-and-logistics.md,
//! "getting around at ship scale"): aboard or not, and whose air it breathes.
//!
//! ABOARD. Until this increment "aboard" was a 400 m sphere around the ship frame's origin (the
//! corner of plot r0-32-0, lib.rs, the station block): the first test ship fits inside it, but the
//! first drum (250 m radius by 2 km, docs/design/habitat-generation.md) runs out of it a fifth of
//! the way along, and a player walking there would have been let go of the ship's frame, left
//! behind in orbit. Now it is the ship's own box: every zone, plot, corridor and district, grown
//! by `ABOARD_MARGIN_M`.
//!
//! AIR. Until this increment the game had ONE sealed air space, 14,000 m3 whatever the home, and
//! a player was in it anywhere inside the box around every room of the ship, the Commons and
//! First Street included (home_spawn.rs, survival_env.rs `whereabouts`); a guest, whose home is
//! put away a kilometre off the ship, stretched that box over a kilometre of space. Now each home
//! has its own air, sized from its own design (`home_air_volume_m3`), a player is in it only
//! inside their own home, and the ship's shared spaces (its zones, corridors and the other plots)
//! breathe the ship's air: the ring's own balance since 2026-12-22 (humanity_systems::ship_air).
//! A home that stands open under its ship's roof (`HomeStructure::open_roof`) has its own air only
//! under a lid of its own, a slab in `floors`: the homestead's house and greenhouses. Its garden is
//! the ring's air (docs/design/ship-life-support.md 12.9).

use crate::home_structure::HomeStructure;
use crate::ship_structure::{CorridorAxis, CorridorGeom, HomeDesign, ShipStructure, HOME_ZONE_ID};
use glam::Vec3;

/// How far outside the ship's box a person still counts as aboard, metres: the hull stands a few
/// metres off every zone (data/blueprints/hull_profile.ron `margin`), and someone out on the
/// plating, or flying a short way off it in Dev fly mode, still rides with the ship. 50 m is a
/// game rule, not a sourced figure.
pub const ABOARD_MARGIN_M: f32 = 50.0;

/// A box, (min, max) in ship metres.
pub type Aabb = (Vec3, Vec3);

/// How far over a walkable surface a person's eye can be, metres: the standing eye height
/// (surface_walk::EYE_HEIGHT_M, 1.7) and the rise of a jump at the homestead's 1 g
/// (renderer::camera::JUMP_SPEED_MPS, 5 m/s: 1.27 m), rounded up. A space's air reaches this far
/// over the highest thing in it (`air_top`); engine/survival_env.rs holds it to the camera's own
/// numbers and the gravity in data/game.csv.
pub const HEADROOM_M: f32 = 3.0;

/// A corridor's tube as a box: floor to lid, wall to wall, mouth to mouth.
pub fn tube_box(g: &CorridorGeom) -> Aabb {
    let (lo, hi) = g.sides();
    match g.axis {
        CorridorAxis::X => (Vec3::new(g.start, g.floor_y, lo), Vec3::new(g.end, g.floor_y + g.height, hi)),
        CorridorAxis::Z => (Vec3::new(lo, g.floor_y, g.start), Vec3::new(hi, g.floor_y + g.height, g.end)),
    }
}

/// True when `p` is inside the box (its faces count as inside).
pub fn in_box(b: &Aabb, p: Vec3) -> bool {
    p.cmpge(b.0).all() && p.cmple(b.1).all()
}

/// How far from the ship frame's origin a person counted as aboard before increment 4, metres:
/// still the rule while no ship has assembled (the legacy layout, a world still loading).
pub const LEGACY_ABOARD_RADIUS_M: f64 = 400.0;

/// True when a point `rel` metres from the ship frame's origin (in the frame's own axes, f64 as
/// the station block in lib.rs measures it) is aboard: inside the ship's box once the ship has
/// assembled (`aboard_bounds`), else within the old 400 m. A point thousands of kilometres off
/// is far outside any box, so narrowing it to f32 for the test loses nothing that matters.
pub fn aboard_at(bounds: Option<Aabb>, rel: glam::DVec3) -> bool {
    match bounds {
        Some(b) => in_box(&b, rel.as_vec3()),
        None => rel.length() < LEGACY_ABOARD_RADIUS_M,
    }
}

/// A home's own air, m3: what its rooms hold, storey by storey (ship homes increment 7,
/// docs/design/ship-homes-increment-7-plan.md section 3: "the home's air volume is the sum of its
/// rooms per storey").
///
/// - The ground storey is all air, its whole footprint from the floor to the floor above, less
///   the slab over each place (a slab's 0.25 m is concrete, not air).
/// - A storey above holds air where a room of it is, a slab under the place and a zone of that
///   storey over it (the rooms `detect_rooms` floods there), and where the air below rises into it
///   through no floor at all (the greenhouse's upper half, a stairwell, an elevator shaft). The
///   space over a lid nobody uses is no one's air (home-and-ship-structure.md section 2.5; about
///   11,000 m3 of it over the acre homestead's lids).
///
/// - A body with no roof of its own (`open_roof`) holds its own air only under a lid (`under_a_lid`):
///   the rest is open to the ring's.
/// - A greenhouse holds air from its floor to its pitched roof (`greenhouse::House::over`).
///
/// With no slab it is the body's box, floor to roof, exactly as before storeys: the homestead's
/// 55 by 89 by 3 m, 14,685 m3, where one 14,000 m3 space used to stand for every home. Measured on
/// the same 0.5 m grid the rooms are flooded on.
pub fn home_air_volume_m3(body: &HomeStructure) -> f32 {
    if body.floors.is_empty() {
        return if body.open_roof { 0.0 } else { (body.width * body.depth * body.height).max(0.0) };
    }
    const CELL: f32 = 0.5;
    let (w, d) = (body.width.max(0.0), body.depth.max(0.0));
    let (nx, nz) = ((w / CELL).ceil() as usize, (d / CELL).ceil() as usize);
    let storeys = body.storeys();
    let builds = body.greenhouse_builds();
    let greenhouses = body.greenhouses(&builds);
    // The thickest slab that is storey k's floor over (x, z), None where none is.
    let slab_at = |k: usize, x: f32, z: f32| -> Option<f32> {
        body.floors.iter().filter(|s| s.is_floor_of(&storeys[k]) && s.contains(x, z)).map(|s| s.thickness.max(0.0)).reduce(f32::max)
    };
    let zones: Vec<(usize, &crate::home_structure::Zone)> =
        body.zones.iter().map(|z| (crate::home_structure::storey_index(&storeys, z.origin.1), z)).collect();
    let mut volume = 0.0f64;
    // Which cells are air on the storey under the one being summed (under the ground: all).
    let mut below = vec![true; nx * nz];
    for (k, storey) in storeys.iter().enumerate() {
        let mut here = vec![false; nx * nz];
        for cz in 0..nz {
            for cx in 0..nx {
                let (x, z) = ((cx as f32 + 0.5) * CELL, (cz as f32 + 0.5) * CELL);
                let ci = cz * nx + cx;
                // The cell's own area (the last row and column may be cut short by the box).
                let cw = ((cx as f32 + 1.0) * CELL).min(w) - cx as f32 * CELL;
                let cd = ((cz as f32 + 1.0) * CELL).min(d) - cz as f32 * CELL;
                if let Some(roof) = greenhouses.iter().find_map(|g| g.over(x, z)) {
                    volume += if k == 0 { f64::from(cw * cd * roof) } else { 0.0 };
                    continue;
                }
                let air = if k == 0 {
                    !body.open_roof || under_a_lid(body, x, z)
                } else if slab_at(k, x, z).is_some() {
                    zones.iter().any(|(zk, zone)| *zk == k && zone.contains_xz(x, z))
                } else {
                    below[ci]
                };
                if !air {
                    continue;
                }
                here[ci] = true;
                let lid = if k + 1 < storeys.len() { slab_at(k + 1, x, z).unwrap_or(0.0) } else { 0.0 };
                volume += f64::from(cw * cd * (storey.height() - lid).max(0.0));
            }
        }
        below = here;
    }
    volume as f32
}

/// True when a slab of the body stands over (x, z): a lid over that ground, whatever its height.
fn under_a_lid(body: &HomeStructure, x: f32, z: f32) -> bool {
    body.floors.iter().any(|s| s.contains(x, z))
}

/// How high above its floor a space's AIR reaches (the box whose air a person breathes): its roof,
/// or a person standing on the top of the tallest thing built in it and jumping
/// (`HEADROOM_M`), whichever is higher. The tops are each piece's placed height plus its height
/// (crates/humanity-ship/src/structure.rs: the top step of the stairs, the ramp's top, a deck's slab, a ladder's
/// top rung, the elevator's car at the top of its ride, which is one storey, its height).
///
/// The review of increment 4, P2: the box stopped at the roof (3 m for the homestead), so its own
/// elevator, ladder and stairs, which climb a storey, carried a person's eye to 4.7 m, out of
/// every air space: vacuum, hypoxia after 20 s. Before increment 4 the box around every room
/// reached the Commons' 8 m. The air's VOLUME is the space's rooms (`home_air_volume_m3`): this
/// is only where a person counts as in it.
///
/// Ship homes increment 7: a floor slab is a floor like the ground (a person stands on its top and
/// jumps: its top plus `HEADROOM_M`), and the rooms zoned on a storey above the ground reach their
/// own tops. A body with no slab has no storey above the ground, so this is what it always was.
pub fn air_top(body: &HomeStructure) -> f32 {
    let storeys = body.storeys();
    let pieces = body.structures.iter().filter_map(|s| crate::structure::structure_type(&s.type_id).map(|t| s.pos.1 + t.size.1 + HEADROOM_M));
    let slabs = body.floors.iter().map(|s| s.top + HEADROOM_M);
    let upper_rooms = body
        .zones
        .iter()
        .filter(|z| crate::home_structure::storey_index(&storeys, z.origin.1) > 0)
        .map(|z| z.origin.1 + z.size.1);
    pieces.chain(slabs).chain(upper_rooms).fold(body.height, f32::max)
}

/// The refuge in a pod standing at `o`: the room, the slab over it and the one door in its walls.
fn refuge_of(pod: &HomeStructure, o: Vec3) -> Option<Refuge> {
    let r = pod.zones.iter().find(|z| z.room_type.as_deref() == Some("refuge"))?;
    let (lo, size) = (Vec3::from(r.origin), Vec3::from(r.size));
    let mid = lo + size * 0.5;
    let high = pod.floors.iter().find(|f| f.contains(mid.x, mid.z)).map_or(size.y, |f| f.underside() - lo.y);
    let door = crate::door_panels::panel_placements(pod)
        .into_iter()
        .find(|p| !p.is_window && (p.center.x - mid.x).abs() <= size.x * 0.5 + 0.3 && (p.center.z - mid.z).abs() <= size.z * 0.5 + 0.3)?;
    Some(Refuge {
        room: (o + lo, o + lo + Vec3::new(size.x, high, size.z)),
        m3: f64::from(size.x) * f64::from(size.z) * f64::from(high),
        door: o + door.center,
        door_m2: f64::from(door.size.x) * f64::from(door.size.y),
    })
}

/// A list of boxes and where each is, to ask whether a point stands in one: with every home of the ring open the ship's shared
/// air is 26,000 of them, asked about many times a frame. Copied by sharing it.
#[derive(Clone, Default)]
pub struct Boxes(std::sync::Arc<(Vec<Aabb>, crate::zone_finder::Near)>);

impl Boxes {
    pub fn of(boxes: Vec<Aabb>) -> Self {
        let near = crate::zone_finder::Near::of(boxes.iter().map(|(lo, hi)| [lo.x, lo.z, hi.x, hi.z]));
        Self(std::sync::Arc::new((boxes, near)))
    }

    pub fn holds(&self, p: Vec3) -> bool {
        self.0 .1.around([p.x, p.z, p.x, p.z]).into_iter().any(|i| in_box(&self.0 .0[i], p))
    }
}

impl PartialEq for Boxes {
    fn eq(&self, other: &Self) -> bool {
        self.0 .0 == other.0 .0
    }
}

impl std::fmt::Debug for Boxes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0 .0.fmt(f)
    }
}

/// The ship's air spaces as this game sees them (`ShipStructure::air_spaces`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AirSpaces {
    /// This player's own home: its box, or, when it stands open under the ship's roof, what is
    /// under each lid of its own. None for a guest (the home is put away) or a ship with no
    /// home assembled.
    pub home: Vec<Aabb>,
    /// True when the home stands open under the ship's roof (`HomeStructure::open_roof`): what is
    /// not under a lid is the ship's air, and what is airs into it.
    pub home_open: bool,
    /// The ship's shared spaces: every zone but the home, every corridor tube, and every plot but
    /// the home's own (a neighbour's home, which this game does not simulate: its air is part of
    /// the ship's as far as anyone here can tell).
    pub shared: Boxes,
    /// The two ends, x, of the ring everybody lives on (`ShipStructure::floor`): over its floor there is the ship's air the whole way
    /// round, past the last open home of a street too, where its paving goes on.
    pub ring: Option<[f32; 2]>,
    /// The refuge at the foot of the home's lift; none with the home put away.
    pub refuge: Option<Refuge>,
}

/// The refuge of a home's pod (data/ship/home_pod.ron, the room of type "refuge"), in ship metres: a steel room
/// with air of its own (`humanity_systems::sealing::refuge`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refuge {
    pub room: Aabb,
    /// The air it holds, under its ceiling, cubic metres.
    pub m3: f64,
    /// Its door, where the shut leaf's foot stands in the middle, and how big the doorway is.
    pub door: Vec3,
    pub door_m2: f64,
}

/// Whose air a point breathes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AirAt {
    /// This player's own home: its own sealed air.
    OwnHome,
    /// The ship's shared air.
    Ship,
    /// Neither: outside every pressurized space (on the hull, in space).
    Outside,
}

impl AirSpaces {
    /// Whose air `p` breathes: the home's own inside it (a home's box can overlap its own door
    /// corridor's mouth, and the home wins there), else the ship's inside any shared space.
    pub fn at(&self, p: Vec3) -> AirAt {
        if self.home.iter().any(|b| in_box(b, p)) {
            AirAt::OwnHome
        } else if self.over_the_ring(p) || self.shared.holds(p) {
            AirAt::Ship
        } else {
            AirAt::Outside
        }
    }

    /// Whether `p` is over the ring's floor, as high as a plot's air reaches.
    fn over_the_ring(&self, p: Vec3) -> bool {
        self.ring.is_some_and(|[fore, aft]| (fore..=aft).contains(&p.x) && (0.0..=crate::ring_plots::PLOT_HEIGHT_M).contains(&p.y))
    }
}

impl ShipStructure {
    /// The ship's box: every zone (not a home put away), plot, corridor tube and district, grown by
    /// `ABOARD_MARGIN_M` on every side. None for a ship with nothing in it.
    pub fn aboard_bounds(&self) -> Option<Aabb> {
        let mut boxes: Vec<Aabb> = Vec::new();
        for (zi, z) in self.zones.iter().enumerate() {
            if !self.is_away_home(zi) {
                let o = z.origin_vec();
                boxes.push((o, o + Vec3::new(z.body.width, z.body.height, z.body.depth)));
            }
        }
        boxes.extend(self.plots.iter().map(|p| p.aabb()));
        boxes.extend(self.districts.iter().map(|d| {
            let o = Vec3::new(d.origin.0, d.origin.1, d.origin.2);
            (o, o + Vec3::new(d.size.0, d.size.1, d.size.2))
        }));
        boxes.extend(self.corridors.iter().filter_map(|c| self.corridor_geometry(c).ok()).map(|g| tube_box(&g)));
        let first = *boxes.first()?;
        let (lo, hi) = boxes.iter().fold(first, |(lo, hi), (a, b)| (lo.min(*a), hi.max(*b)));
        Some((lo - Vec3::splat(ABOARD_MARGIN_M), hi + Vec3::splat(ABOARD_MARGIN_M)))
    }

    /// The air spaces (`AirSpaces`) of a home that breathes its own air: the home's own box, and the
    /// ship's shared ones.
    pub fn air_spaces(&self) -> AirSpaces {
        self.air_spaces_for(true)
    }

    /// `air_spaces` for a home that breathes its own air (`own_air`, data/homes/starts.ron: a
    /// homestead) or one on the ship's ventilation (`own_air` false: a cabin, ship homes increment
    /// 6). A home on the ship's air is no sealed space of its own: its box is one of the ship's
    /// shared spaces, so its player breathes the ship's air in it, as a berth does.
    pub fn air_spaces_for(&self, own_air: bool) -> AirSpaces {
        let own_plot = self.home_plot().map(|p| p.id.clone());
        let mut spaces = AirSpaces::default();
        let mut shared: Vec<Aabb> = Vec::new();
        for (zi, z) in self.zones.iter().enumerate() {
            if self.is_away_home(zi) {
                continue;
            }
            let o = z.origin_vec();
            // Up to where a person standing on its tallest piece can be (`air_top`), every zone,
            // so a teleporter, stairs or a deck built in a shared zone one day reaches its air too.
            let b = (o, o + Vec3::new(z.body.width, air_top(&z.body), z.body.depth));
            if z.id == HOME_ZONE_ID && own_air && z.body.open_roof {
                spaces.home_open = true;
                spaces.home = z
                    .body
                    .floors
                    .iter()
                    .map(|s| {
                        let (x0, z0, x1, z1) = s.rect();
                        (o + Vec3::new(x0, 0.0, z0), o + Vec3::new(x1, s.top, z1))
                    })
                    .collect();
                shared.push(b);
            } else if z.id == HOME_ZONE_ID && own_air {
                spaces.home = vec![b];
            } else {
                shared.push(b);
            }
        }
        spaces.refuge = self.home_pod_index().and_then(|zi| refuge_of(&self.zones[zi].body, self.zones[zi].origin_vec()));
        let index = crate::zone_finder::ZoneIndex::of(self);
        let finder = index.on(self);
        shared.extend(self.corridors.iter().filter_map(|c| self.corridor_geometry_by(&finder, c).ok()).map(|g| tube_box(&g)));
        for p in self.plots.iter().filter(|p| own_plot.as_deref() != Some(p.id.as_str())) {
            shared.push(p.aabb());
            // A neighbour's door corridor is not in `corridors` (only the home's own is): its tube
            // runs from the default design's door to the shared zone (crates/humanity-ship/src/neighbours.rs).
            if let Ok(g) = self.plot_door_tube_by(&finder, p, HomeDesign::built_in_ref(&p.kind)) {
                shared.push(tube_box(&g));
            }
        }
        spaces.shared = Boxes::of(shared);
        spaces.ring = self.floor.map(|f| f.ends_x.map(|x| x as f32));
        spaces
    }

    /// True when `p` (ship metres) is inside the ship's box (`aboard_bounds`). A ship with
    /// nothing in it holds no one.
    pub fn is_aboard(&self, p: Vec3) -> bool {
        self.aboard_bounds().is_some_and(|b| in_box(&b, p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn shipped(plot: &str) -> ShipStructure {
        ShipStructure::load_and_assemble_shipped(&data(), Some(plot)).expect("the shipped ship assembles")
    }

    /// The middle of zone `id`'s floor at a standing eye's height, ship metres.
    fn middle_of(ship: &ShipStructure, id: &str) -> Vec3 {
        let z = ship.zones.iter().find(|z| z.id == id).unwrap_or_else(|| panic!("the ring has {id}"));
        z.origin_vec() + Vec3::new(z.body.width * 0.5, 1.7, z.body.depth * 0.5)
    }

    /// The middle of plot `id` at a standing eye's height, ship metres.
    fn plot_middle(ship: &ShipStructure, id: &str) -> Vec3 {
        let (lo, hi) = ship.plots.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("plot {id}")).aabb();
        Vec3::new((lo.x + hi.x) * 0.5, lo.y + 1.7, (lo.z + hi.z) * 0.5)
    }

    /// ABOARD IS INSIDE THE SHIP'S BOUNDS, NOT A 400 M SPHERE: on the shipped ship every place a
    /// person can stand is aboard (on the generated ring since 2026-12-18: the Commons, the last
    /// plot, the home; the far end of First Street and the Factory District 190 m west before), and
    /// so is a point on a 2 km drum 1 km along its length, which the sphere let go of; a point past
    /// the box is not. Seen red 2026-10-04 with `is_aboard` measuring the old sphere (`p.length() <
    /// 400.0`): "past the box is not aboard" (310 m from the origin, 10 m past the ship's box, was
    /// still inside the sphere).
    #[test]
    fn aboard_is_inside_the_ships_bounds() {
        let ship = shipped("r0-32-0");
        let last = ship.plots.last().expect("the ring has plots").id.clone();
        for p in [middle_of(&ship, "commons"), plot_middle(&ship, &last), plot_middle(&ship, "r0-32-0")] {
            assert!(ship.is_aboard(p), "{p} is aboard");
        }
        let (lo, hi) = ship.aboard_bounds().expect("the ship has a box");
        assert!(!ship.is_aboard(Vec3::new(hi.x + 10.0, 1.7, 10.0)), "past the box is not aboard");
        assert!(!ship.is_aboard(Vec3::new(10.0, lo.y - 10.0, 10.0)), "below the deck and the margin is not aboard");
        // A drum: one 2 km zone. 1 km along it is aboard; the old sphere had let go at 400 m.
        let mut drum = ship.clone();
        drum.zones[0].origin = (0.0, 0.0, -2000.0);
        drum.zones[0].body.depth = 2000.0;
        assert!(drum.is_aboard(Vec3::new(10.0, 1.7, -1000.0)), "1 km along the drum is aboard");
    }

    /// EACH HOME HAS ITS OWN AIR, sized from its own design, and only that home breathes it: on r0-32-0
    /// the home's box is r0-32-0's own home, the Commons and the streets breathe the ship's air, the
    /// corridor between the home and its street is the ship's, and far over the roof, past the
    /// ship's spaces, is no one's. A guest (home put away) has no home air anywhere aboard. Seen
    /// red 2026-10-04 with `at` answering OwnHome for every room box, as the old `whereabouts` did
    /// with the box around every room: "the Commons breathes the ship's air, not the home's:
    /// OwnHome". On the generated ring since 2026-12-18.
    #[test]
    fn each_home_breathes_its_own_air() {
        let ship = shipped("r0-32-0");
        let air = ship.air_spaces();
        let p1 = ship.plots.iter().find(|p| p.id == "r0-32-0").expect("r0-32-0").clone();
        // Its house and greenhouses, each under a lid of its own, and not its garden or its grass,
        // which stand open under the ring's roof (2026-12-22).
        assert!(air.home_open && air.home.len() == 5, "the house and four greenhouses: {:?}", air.home);
        let on_p1 = |x: f32, y: f32, z: f32| Vec3::new(p1.origin.0 + x, p1.origin.1 + y, p1.origin.2 + z);
        for (what, p) in [("the living room", on_p1(31.5, 1.7, 36.5)), ("the cool greenhouse", on_p1(25.0, 1.7, 38.0)), ("the lift's hall", on_p1(29.5, 1.7, 43.0))] {
            assert_eq!(air.at(p), AirAt::OwnHome, "{what}");
        }
        for (what, p) in [("the garden", on_p1(15.0, 1.7, 15.0)), ("the grass", on_p1(6.0, 1.7, 45.0)), ("the house's roof", on_p1(31.5, 4.7, 36.5))] {
            assert_eq!(air.at(p), AirAt::Ship, "{what} is open to the ring");
        }
        // Where a street goes on past its last open home, a quarter of the way round and at the far side, and up a wall there; past the
        // ring's end is outside.
        let round = ship.round_m().expect("the ring goes round");
        for z in [round / 4.0, round / 2.0, -round / 4.0] {
            assert_eq!(air.at(Vec3::new(p1.origin.0 - 3.5, 1.7, z)), AirAt::Ship, "a street {z} m round");
            assert_eq!(air.at(Vec3::new(p1.origin.0 - 3.5, 4.7, z)), AirAt::Ship);
            assert_eq!(air.at(Vec3::new(ship.floor.unwrap().ends_x[1] as f32 + 5.0, 1.7, z)), AirAt::Outside);
        }
        let commons = middle_of(&ship, "commons");
        assert_eq!(air.at(commons), AirAt::Ship, "the Commons breathes the ship's air, not the home's: {:?}", air.at(commons));
        assert_eq!(air.at(middle_of(&ship, &p1.door.zone)), AirAt::Ship, "r0-32-0's street");
        assert_eq!(air.at(Vec3::new(p1.origin.0 - 0.5, p1.origin.1 + 1.7, p1.door.lat)), AirAt::Ship, "the corridor from the home to its street");
        assert_eq!(air.at(plot_middle(&ship, "r0-30-0")), AirAt::Ship, "the neighbour's plot, r0-30-0");
        let over = plot_middle(&ship, "r0-32-0") + Vec3::new(0.0, 30.0, 0.0);
        assert_eq!(air.at(over), AirAt::Outside, "far over the roof");
        // The home's air is its own design's rooms, storey by storey (`home_air_volume_m3`): what is
        // under the house's ceiling, 40 m2 by 2.75 m, and under the greenhouses' pitched
        // glass, 361 m2 by 4 to 5 m, on its 0.5 m grid (2026-12-22). It was 1,915 m3 while their
        // glass lay flat at 5 m, 9,260 m3 while the open garden counted as the
        // home's (2026-12-19), the 21 x 34 m cell's 3,480 m3 and the two-storey acre's 17,454 m3.
        let body = &ship.zones[ship.home_zone_index()].body;
        let v = home_air_volume_m3(body);
        assert!((v - HOME_AIR_M3).abs() < 1.0, "the home's air is {v} m3");
        // On r0-30-0 the home's air moves with the home, and r0-32-0 is a neighbour's.
        let on_p2 = shipped("r0-30-0");
        let air2 = on_p2.air_spaces();
        let p2 = on_p2.plots.iter().find(|p| p.id == "r0-30-0").expect("r0-30-0");
        let living = Vec3::new(p2.origin.0 + 31.5, p2.origin.1 + 1.7, p2.origin.2 + 36.5);
        assert_eq!(air2.at(living), AirAt::OwnHome, "the living room on r0-30-0");
        assert_eq!(air2.at(plot_middle(&on_p2, "r0-32-0")), AirAt::Ship);
        // A guest: the home is put away, so nowhere aboard is home air, and the place it is kept
        // is not a space anyone breathes in.
        let guest = ship.put_home_away().expect("the home stood on a plot").air_spaces();
        assert!(guest.home.is_empty());
        assert_eq!(guest.at(plot_middle(&ship, "r0-32-0")), AirAt::Ship, "r0-32-0 is a neighbour's now");
        let kept = Vec3::from(crate::ship_structure::HOME_AWAY_ORIGIN) + Vec3::new(5.0, 1.7, 5.0);
        assert_eq!(guest.at(kept), AirAt::Outside);
    }

    /// The shipped homestead's air, m3 (`each_home_breathes_its_own_air`).
    const HOME_AIR_M3: f32 = 1_820.0;

    /// EVERY PLOT IS ABOARD AND BREATHES ITS OWN AIR (the twelve plots of the generated ring since
    /// 2026-12-18; along First Street from 2026-10-04). With the home on any plot: that plot's whole box and its door are aboard (the
    /// ship's box grows with its plots and its street, where the 400 m sphere of before increment
    /// 4 would have let go of r0-40-0 to r0-18-0), the home's air is that plot's and nowhere else's, and
    /// every other plot and First Street outside its door are the ship's air.
    ///
    /// Seen red 2026-10-04 on the two-plot ship file: "the twelve plots along First Street: 2";
    /// and on the twelve-plot file with `is_aboard` put back to the sphere (`p.length() <
    /// 400.0`): "p5's corner [55, 3, 485] is aboard".
    ///
    /// Each plot is assembled with the shipped design of its OWN kind (from ship homes increment 6,
    /// lane 1A, when the ship file held sixteen cabin plots too, until 2026-12-18), and "outside
    /// its door" is a metre into the zone its door corridor runs to: its street. Seen red
    /// 2026-10-12 with every plot given the shipped homestead (the design of r0-32-0's kind, which
    /// this test's assembly put everywhere while every plot was a homestead): "c1 takes the
    /// shipped cabin: plot 'c1' takes a cabin home, not a homestead".
    /// (This is the own-air answer, `air_spaces`, for every plot: whether a home breathes its own
    /// air is its start's `own_air` in data/homes/starts.ron,
    /// `a_home_on_the_ships_ventilation_breathes_the_ships_air` below.) Its garden, open under the ring's
    /// roof, is the ship's air since 2026-12-22: seen red that day with the home counted as sealed, "p1:
    /// its garden, [15, 1.7, 15], left: OwnHome, right: Ship".
    #[test]
    fn every_plot_is_aboard_and_breathes_its_own_air() {
        let file = ShipStructure::load_ship_file(&data()).expect("the ship file loads");
        // The homes: the plots a start offers (the parks are nobody's home).
        let starts = crate::starts::Starts::load(&data());
        let of_each = crate::test_homes::one_of_each_kind(&file);
        let homes: Vec<&crate::ship_structure::Plot> = file.plots.iter().filter(|p| starts.for_plot_kind(&p.kind).is_some() && of_each.contains(&p.id)).collect();
        assert!(homes.len() >= 12, "a home of each kind: {}", homes.len());
        for p in homes {
            let design = HomeDesign::built_in(&p.kind).unwrap_or_else(|| panic!("the shipped {} design is built in", p.kind));
            let ship = file.clone().assemble(design, &p.id).unwrap_or_else(|e| panic!("{} takes the shipped {}: {e}", p.id, p.kind));
            let (lo, hi) = p.aabb();
            for c in [lo, hi, Vec3::new(lo.x, hi.y, hi.z), Vec3::new(hi.x, lo.y, lo.z)] {
                assert!(ship.is_aboard(c), "{}'s corner {c} is aboard", p.id);
            }
            let door = ship.home_spawn_world().unwrap_or_else(|| panic!("the shipped {} names its door", p.kind));
            assert!(ship.is_aboard(door), "{}'s door {door} is aboard", p.id);
            let air = ship.air_spaces();
            assert_eq!(air.at(door), AirAt::OwnHome, "{}'s arrival point, in its house, breathes its own home's air", p.id);
            // Each lid of its own is a box on its plot, and its air is the home's; its open garden is
            // the ring's (2026-12-22).
            assert!(!air.home.is_empty(), "{}: no air of its own", p.id);
            for b in &air.home {
                assert!(b.0.cmpge(lo).all() && b.1.x <= hi.x && b.1.z <= hi.z, "{}: {b:?} stands off its plot {lo} to {hi}", p.id);
                let middle = Vec3::new((b.0.x + b.1.x) * 0.5, b.0.y + 1.7, (b.0.z + b.1.z) * 0.5);
                assert_eq!(air.at(middle), AirAt::OwnHome, "{}: {middle}, under its own lid", p.id);
            }
            let garden = p.home_to_ship(Vec3::new(15.0, 1.7, 15.0));
            assert_eq!(air.at(garden), AirAt::Ship, "{}: its garden, {garden}", p.id);
            // Out of the door, a metre into the zone its corridor runs to: the ship's air.
            let door_corridor = ship.corridors.iter().find(|c| c.from_zone == HOME_ZONE_ID || c.to_zone == HOME_ZONE_ID).expect("the home has its door corridor");
            let g = ship.corridor_geometry(door_corridor).expect("the home's door corridor resolves");
            let outside = g.end_to + (g.end_to - g.end_from).normalize() * 1.0 + Vec3::new(0.0, 1.7, 0.0);
            assert_eq!(air.at(outside), AirAt::Ship, "{}: outside its door, {outside}, is the ship's air", p.id);
            for q in file.plots.iter().filter(|q| q.id != p.id) {
                let (qlo, qhi) = q.aabb();
                let mid = Vec3::new((qlo.x + qhi.x) * 0.5, 1.7, (qlo.z + qhi.z) * 0.5);
                assert_eq!(air.at(mid), AirAt::Ship, "with the home on {}, the neighbour's plot {} is the ship's air", p.id, q.id);
            }
        }
    }

    /// A body to test with: `width` x `depth` x `height`, nothing in it.
    fn bare(width: f32, depth: f32, height: f32) -> HomeStructure {
        ron::from_str(&format!("(width: {width}, depth: {depth}, height: {height})")).expect("a bare body parses")
    }

    /// A solid 0.25 m floor slab over a-b, its top at `top`.
    fn slab(a: (f32, f32), b: (f32, f32), top: f32) -> crate::home_structure::FloorSlab {
        ron::from_str(&format!("(a: ({}, {}), b: ({}, {}), top: {top})", a.0, a.1, b.0, b.1)).expect("a slab parses")
    }

    /// A zone of a room on a storey: its min corner and size, a room type of none.
    fn zone(id: &str, origin: (f32, f32, f32), size: (f32, f32, f32)) -> crate::home_structure::Zone {
        crate::home_structure::Zone { finish: Default::default(), id: id.into(), type_id: "room_hall".into(), origin, size, label: String::new(), room_type: None }
    }

    /// AIR REACHES OVER A SLAB AND THE ROOMS ON IT (ship homes increment 7, plan section 3:
    /// `air_top` counts slab tops and upper zones' tops). In a 3 m body with a mezzanine slab at
    /// 2.5 m, a person standing on the slab and jumping reaches 2.5 + `HEADROOM_M`, so the air does;
    /// a room zoned on that storey 4 m tall reaches 6.5 m. A body with no slab and no piece keeps its
    /// roof, and a zone on its ground storey (every zone written before storeys) changes nothing.
    ///
    /// Seen red 2026-10-20 with main's air_top put back (slabs and zones not counted): "the air over a 2.5 m slab stops
    /// at 3".
    #[test]
    fn air_reaches_over_a_slab_and_its_upper_rooms() {
        let mut body = bare(10.0, 10.0, 3.0);
        body.zones.push(zone("ground", (0.0, 0.0, 0.0), (10.0, 5.0, 10.0)));
        assert_eq!(air_top(&body), 3.0, "a one-storey body's air stops at its roof");
        body.floors.push(slab((0.0, 0.0), (4.0, 10.0), 2.5));
        assert!((air_top(&body) - (2.5 + HEADROOM_M)).abs() < 1e-5, "the air over a 2.5 m slab stops at {}", air_top(&body));
        body.zones.push(zone("mezzanine", (0.0, 2.5, 0.0), (4.0, 4.0, 10.0)));
        assert!((air_top(&body) - 6.5).abs() < 1e-5, "the air over the mezzanine's room stops at {}", air_top(&body));
    }

    /// A HOME'S AIR IS ITS ROOMS, STOREY BY STOREY (plan section 3: "the home's air volume is the
    /// sum of its rooms per storey"; docs/design/home-and-ship-structure.md section 2.5: the
    /// space over a lid nobody uses is no one's air). A 10 x 10 x 6 m body with a 0.25 m slab at 3.0
    /// over its north half and an upstairs room on half of that slab holds: the ground storey's
    /// 300 m3 less the slab's 12.5, the upstairs room's 25 m2 by 3 m, and the south half's upper
    /// 3 m, open to the room below as a stairwell or the greenhouse is: 512.5 m3. The lid's other
    /// half, with no room on it, holds none. A body with no slab is its box, as it always was, and
    /// so is a body whose only zones are on the ground.
    ///
    /// Seen red 2026-10-20 with main's volume put back (the box, whatever its storeys): "the two-storey body holds
    /// 600 m3, want 512.5".
    #[test]
    fn a_homes_air_is_its_rooms_storey_by_storey() {
        let mut body = bare(10.0, 10.0, 6.0);
        assert_eq!(home_air_volume_m3(&body), 600.0, "a body with no slab is its box");
        body.floors.push(slab((0.0, 0.0), (10.0, 5.0), 3.0));
        body.zones.push(zone("upstairs", (0.0, 3.0, 0.0), (10.0, 3.0, 2.5)));
        let v = home_air_volume_m3(&body);
        assert!((v - 512.5).abs() < 1e-3, "the two-storey body holds {v} m3, want 512.5");
        // Without the upstairs room, the lid's whole top is no one's air.
        body.zones.clear();
        let v = home_air_volume_m3(&body);
        assert!((v - 437.5).abs() < 1e-3, "with nobody upstairs the body holds {v} m3, want 437.5");
    }

    /// A HOME ON THE SHIP'S VENTILATION BREATHES THE SHIP'S AIR (ship homes increment 6, plan
    /// 3.7): a start that says `own_air: false` (data/homes/starts.ron; the cabin's, a berth on the
    /// ship's ventilation, until the cabins went on 2026-12-18) is no sealed space of its own:
    /// standing in it is the ship's air, as in the street outside, and the game simulates no box
    /// its people would use up. The homestead, whose start says `own_air: true`, keeps its own in
    /// its house; its garden, open under the ring's roof, is the ship's air since 2026-12-22.
    ///
    /// Seen red 2026-10-12 with `air_spaces_for` ignoring `own_air` (the home zone always the
    /// home's own): "a cabin has 20.474998 m3 of its own air: Some((Vec3(80.5, 0.0, 88.0),
    /// Vec3(83.65, 2.6, 90.5)))".
    #[test]
    fn a_home_on_the_ships_ventilation_breathes_the_ships_air() {
        let starts = crate::starts::Starts::load(&data());
        let ship = shipped("r0-32-0");
        let air = ship.air_spaces_for(false);
        let body = &ship.zones[ship.home_zone_index()].body;
        assert!(air.home.is_empty(), "a home on the ship's ventilation has {} m3 of its own air: {:?}", home_air_volume_m3(body), air.home);
        let middle = plot_middle(&ship, "r0-32-0");
        assert_eq!(air.at(middle), AirAt::Ship, "standing in it is the ship's air");
        let door = ship.home_spawn_world().expect("the homestead names its door");
        assert_eq!(air.at(door), AirAt::Ship, "and so is its door");
        // The homestead keeps its own air.
        let own = starts.get("homestead").expect("the homestead start").own_air;
        assert!(own, "the homestead's start breathes its own air");
        assert_eq!(ship.air_spaces_for(own).at(door), AirAt::OwnHome, "a homestead breathes its own air in its house");
        assert_eq!(ship.air_spaces_for(own).at(middle), AirAt::Ship, "and the ring's in its open garden");
    }
}
