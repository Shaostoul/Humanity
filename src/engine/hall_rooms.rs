//! A TOWN HALL'S ROOMS FOR THE ROOM LIGHT (2026-12-27, docs/design/towns-on-earth.md section 5; docs/design/room-gi.md): the
//! same boxes and openings the ship's homes are lit by (`room_gi`), found in the hall's own metres. A home stands square on the
//! ship; a hall stands turned on a planet, so where it is drawn goes along with them (`town_halls::rooms_near`) and nothing of
//! that is worked into the boxes.

use glam::{DQuat, DVec3, Vec3};
use humanity_ship::door_panels::ship_panel_placements;
use humanity_ship::fibonacci::RoomInfo;
use humanity_ship::home_structure::HomeStructure;
use humanity_ship::ship_structure::{ShipStructure, ShipZone};

use crate::engine::room_gi::{occluder_slabs, room_boxes, room_openings};
use crate::renderer::room_openings::RoomOpening;
use crate::renderer::room_probes::{OccluderSlab, RoomBox};

/// How near a hall you are for its rooms to take the ship's place in the room light, metres from its walls.
pub(crate) const NEAR_M: f32 = 60.0;

/// The roofed rooms of a hall, y = 0 at its floor.
// Read by `room_gi::give_rooms` once the shader can turn a room (Light's part of the same step); until then by the tests.
#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
pub(crate) struct HallRooms {
    pub rooms: Vec<RoomBox>,
    /// Their windows and doorways, by their places in `rooms`. A window passes what its glass does; a doorway stands open, for a
    /// hall's doors have no leaves yet.
    pub openings: Vec<RoomOpening>,
    /// What keeps the sun out from above: the roof.
    pub slabs: Vec<OccluderSlab>,
}

impl HallRooms {
    /// Of `house`, whose rooms are `info` (`HomesteadMeshes::room_info`).
    pub(crate) fn of(house: &HomeStructure, info: &[RoomInfo]) -> Self {
        let zone = ShipZone { id: "hall".into(), label: String::new(), purpose: "commons".into(), origin: (0.0, 0.0, 0.0), body: house.clone() };
        let ship = ShipStructure { zones: vec![zone], ..Default::default() };
        // The deck, and the air over the roof, are no rooms: they lie under the planet's sky.
        let rooms: Vec<RoomBox> = room_boxes(Some(&ship), info).into_iter().filter(|b| !b.open).collect();
        let panels = ship_panel_placements(&ship);
        let own = |o: RoomOpening| {
            let window = o.panel.and_then(|i| panels.get(i)).is_some_and(|p| p.is_window);
            // `panel` is a place in the ship's own list of doors, which say each frame how far they stand open.
            RoomOpening { passes: if window { o.passes } else { 1.0 }, panel: None, ..o }
        };
        let openings = room_openings(Some(&ship), &rooms).into_iter().map(own).collect();
        HallRooms { rooms, openings, slabs: occluder_slabs(Some(&ship)) }
    }
}

/// The rooms of the hall near you, and where it is drawn this frame: its own corner in render space, and what turns its axes
/// into that space's.
#[allow(dead_code)]
pub(crate) struct Near<'a> {
    pub rooms: &'a HallRooms,
    pub at: DVec3,
    pub turn: DQuat,
}

/// How far `p` lies from a house `size` metres wide, high and deep, in its own metres.
pub(crate) fn away(p: Vec3, size: Vec3) -> f32 {
    (p - p.clamp(Vec3::ZERO, size)).length()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::room_openings::Beyond;
    use crate::renderer::room_probes::FACE_LID;

    fn shore_hall() -> HomeStructure {
        let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/towns/halls/shore_hall.ron");
        HomeStructure::load(&file).expect("it reads")
    }

    /// The hall in the middle, the council room, the town desk and the meeting room: closed, under the roof, none of them the deck.
    #[test]
    fn the_shore_halls_rooms_are_found() {
        let house = shore_hall();
        let h = HallRooms::of(&house, &house.detect_rooms());
        for b in &h.rooms {
            println!("[towns] a room from {} to {}, lid {:?}", b.min, b.max, b.refl[FACE_LID]);
        }
        assert_eq!(h.rooms.len(), 4);
        for b in &h.rooms {
            assert!(b.min.y.abs() < 0.01 && (b.max.y - 3.75).abs() < 0.01, "from the floor to the ceiling: {} to {}", b.min.y, b.max.y);
            assert!(b.max.z <= 11.5 && b.lid_transmittance == 0.0 && b.refl[FACE_LID][0] > 0.05, "{b:?}");
        }
        let middle = h.rooms.iter().find(|b| b.contains(Vec3::new(15.0, 1.6, 5.8), 0.0)).expect("the hall itself");
        assert!((middle.min.x - 9.575).abs() < 0.02 && (middle.max.x - 20.425).abs() < 0.02, "{} to {}", middle.min.x, middle.max.x);
        assert_eq!(h.slabs.len(), 1);
    }

    /// Each of the twenty windows and doors to the outside is one opening to the open air, each of the five between two rooms one
    /// for either; and only glass holds light back.
    #[test]
    fn light_comes_in_by_every_window_and_door() {
        let house = shore_hall();
        let h = HallRooms::of(&house, &house.detect_rooms());
        let (air, between): (Vec<&RoomOpening>, Vec<&RoomOpening>) = h.openings.iter().partition(|o| o.beyond == Beyond::OpenAir);
        assert_eq!((air.len(), between.len()), (20, 10), "{:?}", h.openings);
        assert!(h.openings.iter().all(|o| o.panel.is_none() && o.room < h.rooms.len()));
        let open = |o: &&&RoomOpening| o.passes == 1.0;
        // The front door and the back one; three doorways, from both sides.
        assert_eq!((air.iter().filter(open).count(), between.iter().filter(open).count()), (2, 6));
        assert!(h.openings.iter().all(|o| o.passes > 0.4), "glass is clear");
    }

    #[test]
    fn near_is_measured_from_the_walls() {
        let size = Vec3::new(30.0, 5.6, 14.0);
        assert_eq!(away(Vec3::new(15.0, 1.7, 6.0), size), 0.0);
        assert!((away(Vec3::new(-3.0, 1.7, 18.0), size) - 5.0).abs() < 1e-5);
    }
}
