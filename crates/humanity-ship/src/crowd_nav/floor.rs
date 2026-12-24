//! Where the floor is, from the ship's layout as data (crowd navigation rung 1;
//! docs/design/crowd-navigation.md, section 3.1): every zone's ground floor, every corridor's deck
//! every slab and every deck placed on it (a stair's landing), on the storey whose floor is at a given height.

use super::mesh::FloorRect;
use crate::lifts::{openings_of, ways_up_near, WayUp};
use crate::ship_structure::{ShipStructure, ShipZone};
use crate::structure::{rotated_half_extents, solid_box_height, structure_type, StructureKind};

/// How near a floor's height must be to the feet to be the floor they stand on, metres: half the
/// highest step (`wall_collision::STEP_UP_M`), so a step's top is not taken for the floor.
const SAME_FLOOR_M: f32 = 0.3;

/// The floors of `ship` at the height `feet_y` (world metres): each zone whose deck is there (its
/// whole box, the ground storey), each corridor whose deck is there (its tube, or the open ground
/// beside a walk), and each slab or placed deck whose
/// walking surface is there (a storey upstairs, a stair's landing). A hole in a slab (a stairwell) is no rectangle, and where a
/// lift or a stair comes up through a deck that deck is open (`lifts::openings_of`), so neither is floor.
pub fn floor_rects(ship: &ShipStructure, feet_y: f32) -> Vec<FloorRect> {
    floor_rects_near(ship, feet_y, |_, _| true)
}

/// Those of the zones and corridors that are `near`, by the corners of the box each stands in (world x, z).
pub fn floor_rects_near(ship: &ShipStructure, feet_y: f32, near: impl Fn((f32, f32), (f32, f32)) -> bool) -> Vec<FloorRect> {
    let zone_near = |z: &ShipZone| near((z.origin.0, z.origin.2), (z.origin.0 + z.body.width, z.origin.2 + z.body.depth));
    let mut ways: Option<Vec<WayUp>> = None;
    let mut out = Vec::new();
    for (zi, z) in ship.zones.iter().enumerate().filter(|(_, z)| zone_near(*z)) {
        let (ox, oy, oz) = z.origin;
        if (oy - feet_y).abs() <= SAME_FLOOR_M {
            let ways = ways.get_or_insert_with(|| ways_up_near(ship, zone_near).collect());
            let mut deck = vec![FloorRect { min: (ox, oz), max: (ox + z.body.width, oz + z.body.depth) }];
            for (x0, z0, x1, z1) in openings_of(ship, zi, ways.iter().copied()) {
                let hole = FloorRect { min: (ox + x0, oz + z0), max: (ox + x1, oz + z1) };
                deck = deck.iter().flat_map(|r| r.without(&hole)).collect();
            }
            out.extend(deck);
        }
        for s in &z.body.floors {
            if (oy + s.top - feet_y).abs() <= SAME_FLOOR_M {
                let (x0, z0, x1, z1) = s.rect();
                out.push(FloorRect { min: (ox + x0, oz + z0), max: (ox + x1, oz + z1) });
            }
        }
        for ps in &z.body.structures {
            let Some(ty) = structure_type(&ps.type_id).filter(|ty| ty.kind == StructureKind::Deck) else { continue };
            let Some(top) = solid_box_height(ty).filter(|top| (oy + ps.pos.1 + top - feet_y).abs() <= SAME_FLOOR_M) else { continue };
            // One standing on this very floor is a rise in it, and no floor of its own.
            if top <= SAME_FLOOR_M && (oy + ps.pos.1 - feet_y).abs() <= 0.05 {
                continue;
            }
            let (hw, _, hd) = rotated_half_extents(ty, ps.rot_deg.to_radians());
            let (x, z) = (ox + ps.pos.0, oz + ps.pos.2);
            out.push(FloorRect { min: (x - hw, z - hd), max: (x + hw, z + hd) });
        }
    }
    for c in &ship.corridors {
        let Ok(g) = ship.corridor_geometry(c) else { continue };
        if (g.floor_y - feet_y).abs() > SAME_FLOOR_M {
            continue;
        }
        let (lo, hi) = crate::ship_space::tube_box(&g);
        if !near((lo.x, lo.z), (hi.x, hi.z)) {
            continue;
        }
        out.push(FloorRect { min: (lo.x, lo.z), max: (hi.x, hi.z) });
    }
    out
}
