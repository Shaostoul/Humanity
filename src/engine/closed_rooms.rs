//! UNDER THE DECK ONLY WHAT IS UNDER IT IS DRAWN (2026-12-23 for the tram's stations and tunnel, 2026-12-31 for the whole lowest
//! floor; docs/design/home-grid.md section 12.6, docs/design/ship-network.md section 4). The halls, the strips of pods, the tram's stops
//! and its way lie between the floor 18 m down and the deck, and their ceilings go from wall to wall; yet the whole ring over
//! them was drawn behind those: 12.2 of the 19.7 ms a frame took in the first station's hall on an RTX 4070 (2026-12-22).
//!
//! THE RULE. The one way out is up a lift or a stair, whose wells come up in the open. With the eye down there and in no
//! well, what stands over the deck is behind a ceiling from everywhere the eye can be, and is left out of the scene's colour
//! passes; so is what is down there but past where the floor has curved out of sight. The lamps' shadows keep every caster.
//!
//! NOR IS IT MADE READY (`nobody_sees_over`, 2027-01-01): the people on the deck are not posed, its lawns and dry-stone walls not laid
//! out, the clouds not drawn and the Sun's shadows neither, for no daylight falls down there (00-bindings-vertex.wgsl
//! `sun_shadow_offset`). That was 3.5 to 7 ms of the graphics card's and 5 to 9 of the processor's, by the place. While a camera's screen or the
//! Maps page shows the ship, all of it is made ready as before; a screen that stands over the deck itself is not drawn from down there
//! (screens.rs `before_you`), or the square's would keep all of that going for somebody 18 m under it.
//!
//! NOT KEPT between frames, so there is nothing to go stale. `{"closed_rooms":"0"}` (engine/ipc.rs) draws
//! everything, the twin a picture is held against.

use glam::Vec3;
use humanity_ship::lifts::ways_up;
use humanity_ship::zone_finder::Zones;

use crate::engine::state::EngineState;
use crate::renderer::{RenderObject, Renderer};

/// What has its middle higher than this, ship metres, stands on the deck or over it.
const DECK_Y: f32 = -1.0;
/// How far round the ring anything down there can be seen: from the floor's height under the ceiling's curve, 476 m.
const SEEN_M: f32 = 520.0;

/// The lowest floor round the eye, which is down there.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClosedRooms {
    eye: Vec3,
}

impl ClosedRooms {
    /// The space the point `eye` is in when it is under the deck; None in the open, and in a well that comes up in the open.
    pub fn around<'a>(ship: impl Into<Zones<'a>>, eye: Vec3) -> Option<Self> {
        let zones: Zones = ship.into();
        let in_a_well = || ways_up(zones).any(|w| w.over(eye.x, eye.z));
        (zones.ship.lowest.as_ref()?.holds(eye) && !in_a_well()).then_some(Self { eye })
    }

    /// Whether a sphere, ship metres, is in it and near enough to be seen.
    pub fn reached(&self, centre: Vec3, radius: f32) -> bool {
        centre.y < DECK_Y && (centre.z - self.eye.z).abs() < SEEN_M + radius
    }
}

/// The closed space the camera is in, aboard. The Characters screen's stage is in no room.
pub(crate) fn around_the_eye(state: &EngineState) -> Option<ClosedRooms> {
    let ship = state.gui_state.build.ship_zones().filter(|_| state.aboard_station && !state.closed_rooms_off && !state.gui_state.build.showroom_active)?;
    ClosedRooms::around(ship, state.camera.effective_position())
}

/// The same space while nobody sees what is over it in any other way either: on a camera's screen, or on the Maps page.
pub(crate) fn nobody_sees_over(state: &EngineState) -> Option<ClosedRooms> {
    around_the_eye(state).filter(|_| !crate::engine::home_meshes::seen_from_elsewhere(state))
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

    /// IN THE STATION, ON THE PLATFORM, IN A CAR AND IN A HOME'S POD THE RING OVERHEAD IS HIDDEN, and nothing of what is down there
    /// too is, as far as it can be seen; on the square and in a lift's shaft everything is drawn.
    #[test]
    fn under_the_deck_only_what_is_under_it_is_drawn() {
        let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), None).expect("the ship with your home on it");
        let zone = |id: &str| ship.zones.iter().find(|z| z.id == id).unwrap_or_else(|| panic!("no zone {id}"));
        let eye = Vec3::Y * 1.7;
        let hall = zone("town-station").origin_vec();
        let platform = zone("town-platform").origin_vec();
        let track = ship.tram_tracks()[0].car_pos(0, 60.0).0;
        for (what, at) in [("the hall", hall + Vec3::new(2.7, 0.0, 9.0)), ("the platform", platform + Vec3::new(9.0, 0.0, 1.5)), ("a car", track), ("a home's pod", zone("pod-r0-32-0").origin_vec() + Vec3::new(5.0, 0.0, 2.0))] {
            let rooms = ClosedRooms::around(&ship, at + eye).unwrap_or_else(|| panic!("{what} is a closed room"));
            for z in ship.zones.iter() {
                // A person standing in the middle of the zone, a metre round.
                let there = z.origin_vec() + Vec3::new(z.body.width * 0.5, 1.0, z.body.depth * 0.5);
                let below = z.origin.1 < -2.0 && (there.z - at.z).abs() < SEEN_M;
                assert_eq!(rooms.reached(there, 1.0), below, "from {what}, a person in {}", z.id);
            }
            assert!(rooms.reached(ship.tram_tracks()[0].car_pos(0, 200.0).0, 1.0), "from {what}, the car along the tunnel");
        }
        let well = ways_up(&ship).find(|w| ship.zones.get(w.zone).is_some_and(|z| z.id == "town-foot")).expect("the station has a way up").base;
        for (what, at) in [("the square", zone("town-centre").origin_vec() + Vec3::new(50.0, 0.0, 25.0)), ("a lift's shaft", well)] {
            assert_eq!(ClosedRooms::around(&ship, at + eye), None, "{what}");
        }
    }
}
