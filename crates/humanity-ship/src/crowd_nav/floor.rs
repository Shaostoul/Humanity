//! Where the floor is, from the ship's layout as data (crowd navigation rung 1;
//! docs/design/crowd-navigation.md, section 3.1): every zone's ground floor, every corridor's deck
//! and every slab, on the storey whose floor is at a given height.

use super::mesh::FloorRect;
use crate::ship_structure::ShipStructure;
use crate::zone_finder::{ZoneIndex, Zones};

/// How near a floor's height must be to the feet to be the floor they stand on, metres: half the
/// highest step (`wall_collision::STEP_UP_M`), so a step's top is not taken for the floor.
const SAME_FLOOR_M: f32 = 0.3;

/// The floors of `ship` at the height `feet_y` (world metres): each zone whose deck is there (its
/// whole box, the ground storey), each corridor whose deck is there (its tube, or the open ground
/// beside a walk), and each slab whose
/// walking surface is there (a storey upstairs). A hole in a slab (a stairwell) is no rectangle,
/// so it is not floor.
pub fn floor_rects(ship: &ShipStructure, feet_y: f32) -> Vec<FloorRect> {
    floor_rects_in(ZoneIndex::of(ship).on(ship), feet_y, None)
}

/// `floor_rects` of the zones that may touch the box `within` (low and high x and z, metres; None: the whole ship), and of
/// every corridor, which are few: what those who walk there ask every frame.
pub fn floor_rects_in(zones: Zones, feet_y: f32, within: Option<[f32; 4]>) -> Vec<FloorRect> {
    let ship = zones.ship;
    let mut out = Vec::new();
    let here = within.map_or_else(|| (0..ship.zones.len()).collect(), |b| zones.near(b));
    for z in here.into_iter().map(|zi| &ship.zones[zi]) {
        let (ox, oy, oz) = z.origin;
        if (oy - feet_y).abs() <= SAME_FLOOR_M {
            out.push(FloorRect { min: (ox, oz), max: (ox + z.body.width, oz + z.body.depth) });
        }
        for s in &z.body.floors {
            if (oy + s.top - feet_y).abs() <= SAME_FLOOR_M {
                let (x0, z0, x1, z1) = s.rect();
                out.push(FloorRect { min: (ox + x0, oz + z0), max: (ox + x1, oz + z1) });
            }
        }
    }
    for g in ship.corridors.iter().filter_map(|c| ship.corridor_geometry_by(&zones, c).ok()) {
        if (g.floor_y - feet_y).abs() > SAME_FLOOR_M {
            continue;
        }
        let (lo, hi) = crate::ship_space::tube_box(&g);
        out.push(FloorRect { min: (lo.x, lo.z), max: (hi.x, hi.z) });
    }
    out
}
