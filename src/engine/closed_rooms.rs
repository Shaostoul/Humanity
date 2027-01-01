//! IN A CLOSED ROOM ONLY WHAT REACHES INTO IT IS DRAWN (2026-12-23, home-grid.md section 12.6). The tram's
//! stations and its tunnel are shut in by concrete 18 m under the floor, with no window, yet the whole
//! ring over them was drawn behind their ceilings: 12.2 of the 19.7 ms a frame took in the first
//! station's hall on an RTX 4070 (2026-12-22).
//!
//! THE RULE. A tram line's halls, platforms and tunnel are one closed space: they open into each other
//! and into nothing else but the wells of their lifts and stairs, whose heads stand on the grass in
//! glass. With the eye in that space and in none of its wells, an object whose bounding sphere touches
//! none of its boxes is behind a wall from everywhere the eye can be, and is left out of the scene's
//! colour passes. Shadows are drawn before that and keep every caster: the deck still keeps the sun out.
//!
//! NOT KEPT between frames, so there is nothing to go stale. `{"closed_rooms":"0"}` (engine/ipc.rs) draws
//! everything, the twin a picture is held against.

use glam::Vec3;
use humanity_ship::lifts::ways_up;
use humanity_ship::zone_finder::Zones;
use humanity_ship::tram::{platform_id, station_id};

use crate::engine::state::EngineState;
use crate::renderer::{RenderObject, Renderer};

/// How far round the tunnel's cars its walls, roof and bed reach, metres.
const TUNNEL_ROUND_M: Vec3 = Vec3::new(1.0, 2.5, 3.5);

/// The closed space the eye is in, as boxes, ship metres.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClosedRooms(Vec<(Vec3, Vec3)>);

impl ClosedRooms {
    /// The closed space the point `eye` is in; None in the open, and in a well that comes up in the open.
    pub fn around<'a>(ship: impl Into<Zones<'a>>, eye: Vec3) -> Option<Self> {
        let zones: Zones = ship.into();
        let ship = zones.ship;
        let within = |(lo, hi): &(Vec3, Vec3)| eye.cmpge(*lo).all() && eye.cmple(*hi).all();
        ship.tram_tracks().iter().find_map(|t| {
            let ids: Vec<String> = t.line.calls_at.iter().flat_map(|s| [platform_id(s), station_id(s)]).collect();
            let rooms = ids.iter().filter_map(|id| zones.index_of(id)).map(|zi| {
                let z = &ship.zones[zi];
                let lo = z.origin_vec();
                (lo, lo + Vec3::new(z.body.width, z.body.height, z.body.depth))
            });
            let (lo, hi) = t.bounds();
            let boxes: Vec<(Vec3, Vec3)> = std::iter::once((lo - TUNNEL_ROUND_M, hi + TUNNEL_ROUND_M * Vec3::new(1.0, 1.0, 0.0))).chain(rooms).collect();
            let in_a_well = || ways_up(zones).any(|w| ship.zones.get(w.zone).is_some_and(|z| ids.contains(&z.id)) && w.over(eye.x, eye.z));
            (boxes.iter().any(within) && !in_a_well()).then_some(Self(boxes))
        })
    }

    /// Whether a sphere touches the space.
    pub fn reached(&self, centre: Vec3, radius: f32) -> bool {
        self.0.iter().any(|(lo, hi)| centre.distance_squared(centre.clamp(*lo, *hi)) <= radius * radius)
    }
}

/// The closed space the camera is in, aboard. The Characters screen's stage is in no room.
pub(crate) fn around_the_eye(state: &EngineState) -> Option<ClosedRooms> {
    let ship = state.gui_state.build.ship_zones().filter(|_| state.aboard_station && !state.closed_rooms_off && !state.gui_state.build.showroom_active)?;
    ClosedRooms::around(ship, state.camera.effective_position())
}

/// Take what a closed room hides out of `list`, whose objects stand in render space: returned, to be put
/// back once the scene is drawn (the screenshots and the camera screens read the whole list).
pub(crate) fn take_hidden(state: &EngineState, r: &Renderer, rooms: Option<&ClosedRooms>, list: &mut Vec<RenderObject>) -> Vec<RenderObject> {
    let Some(rooms) = rooms else { return Vec::new() };
    let home = state.home_frame();
    let shows = |o: &RenderObject| {
        let Some(mesh) = r.meshes.get(o.mesh) else { return true };
        let [x, y, z, radius] = mesh.bounds;
        // A negative radius is an unknown one (renderer/mesh.rs).
        radius < 0.0 || rooms.reached(home.to_home(o.position + o.rotation * (o.scale * Vec3::new(x, y, z))), radius * o.scale.abs().max_element())
    };
    let (kept, hidden) = std::mem::take(list).into_iter().partition(shows);
    *list = kept;
    hidden
}

#[cfg(test)]
mod tests {
    use super::*;

    /// IN THE STATION, ON THE PLATFORM AND IN A CAR THE RING OVERHEAD IS HIDDEN, and nothing of the
    /// station, the platform or the tunnel is; on the square, in a lift's shaft, on the stair and in a
    /// home's pod everything is drawn.
    #[test]
    fn a_closed_room_hides_what_is_outside_it() {
        let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), None).expect("the ship with your home on it");
        let zone = |id: &str| ship.zones.iter().find(|z| z.id == id).unwrap_or_else(|| panic!("no zone {id}"));
        let eye = Vec3::Y * 1.7;
        let hall = zone("town-station").origin_vec();
        let platform = zone("town-platform").origin_vec();
        let track = ship.tram_tracks()[0].car_pos(0, 60.0).0;
        for (what, at) in [("the hall", hall + Vec3::new(2.7, 0.0, 9.0)), ("the platform", platform + Vec3::new(9.0, 0.0, 1.5)), ("a car", track)] {
            let rooms = ClosedRooms::around(&ship, at + eye).unwrap_or_else(|| panic!("{what} is a closed room"));
            for z in ship.zones.iter() {
                // A person standing in the middle of the zone, a metre round.
                let there = z.origin_vec() + Vec3::new(z.body.width * 0.5, 1.0, z.body.depth * 0.5);
                let below = z.id.ends_with("-station") || z.id.ends_with("-platform");
                assert_eq!(rooms.reached(there, 1.0), below, "from {what}, a person in {}", z.id);
            }
            assert!(rooms.reached(ship.tram_tracks()[0].car_pos(0, 200.0).0, 1.0), "from {what}, the car along the tunnel");
        }
        let well = ways_up(&ship).find(|w| ship.zones.get(w.zone).is_some_and(|z| z.id == "town-station")).expect("the station has a way up").base;
        for (what, at) in [("the square", zone("town-centre").origin_vec() + Vec3::new(50.0, 0.0, 25.0)), ("a lift's shaft", well), ("a home's pod", zone("pod-r0-32-0").origin_vec() + Vec3::new(5.0, 0.0, 5.0))] {
            assert_eq!(ClosedRooms::around(&ship, at + eye), None, "{what}");
        }
    }
}
