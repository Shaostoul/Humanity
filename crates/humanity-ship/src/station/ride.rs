//! The ride: which frame the player is in near the ship, and how they leave it and come back
//! (docs/design/world-frames-and-coordinates.md, section 2.2a, 2026-12-18).
//!
//! The operator, 2026-12-18: "When I use dev flight and move barely far enough away from the ship
//! to see the whole old small ship, it suddenly flies away from me, then I can never get close
//! enough to lock back into flow with the station." Leaving the ship's box used to let go of the
//! station on the spot, so the camera stopped dead in the Earth-centred frame while the ship flew
//! on at its orbital speed.
//!
//! THE FRAMES. The ship's own frame reaches past its hull: the local physics grid a ship carries,
//! which for a ship on LVLH attitude is the Hill frame real proximity operations are flown in.
//! Inside the hull you are aboard (walls, floors, gravity); out to the frame's [`Reach`] you still
//! ride, holding station on the ship, so it hangs where you left it; past the reach, or down into
//! a body's surface band, the frame lets go to the outer one. Every change keeps the camera's world
//! position and its look exactly, re-expressed in the new frame's axes.
//!
//! WHAT IS MEASURED WHERE. Leaving is decided in the ship's own frame, by the camera's position in
//! hull axes against the reach, so the hour slider and a hitchy frame, which move the station and
//! never the camera's place on it, cannot make anyone leave. A teleport, travel, a probe rig or a
//! bookmark is told from the ride by the render origin no longer being exactly where the ride left
//! it: the ride writes it onto the station every frame and nothing else of its own moves it.
//!
//! Pure glam, so it is tested here without an engine; `src/engine/frame_station.rs` runs it once a
//! frame.

use glam::{DQuat, DVec3};

use crate::ship_space::{aboard_at, Aabb, LEGACY_ABOARD_RADIUS_M};

/// How far the ship's own frame reaches past its hull (data/stations/home.ron `local_frame`).
///
/// Relative to the ship's size, so any ship, large or small, keeps the same look at the edge of
/// its frame: at 50 of its bounding radii a ship is about 2.3 degrees across, a distant object.
/// A game rule chosen for that look, not a sourced figure.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct LocalFrameDef {
    /// The frame's reach, in the ship's bounding radius (half its aboard box's diagonal).
    pub reach_radii: f64,
    /// Never less than this, metres, so a small ship's frame still reaches far enough to fly round.
    pub min_reach_m: f64,
    /// Riding, the frame lets go only past the reach times this: the hysteresis the planet lock
    /// has (0.9 of its ceiling in, 1.2 out), so hovering at the edge does not flicker.
    pub release_factor: f64,
}

impl Default for LocalFrameDef {
    fn default() -> Self {
        Self { reach_radii: 50.0, min_reach_m: 2_000.0, release_factor: 1.25 }
    }
}

/// The ship's frame this frame: a sphere in the ship's own metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    /// The middle of the aboard box, ship metres.
    pub centre: DVec3,
    /// Coming in from outside, inside this you join the ship's frame, metres.
    pub join_m: f64,
    /// Riding, past this the ship's frame lets go, metres.
    pub release_m: f64,
}

impl Reach {
    /// The camera's distance from the frame's middle, `camera` in ship metres.
    pub fn distance(&self, camera: DVec3) -> f64 {
        (camera - self.centre).length()
    }
}

impl LocalFrameDef {
    /// The frame round a ship with this aboard box (`None`: no ship assembled yet, the legacy
    /// 400 m sphere round the frame's origin).
    pub fn reach(&self, bounds: Option<Aabb>) -> Reach {
        let (centre, radius) = match bounds {
            Some((lo, hi)) => {
                let (lo, hi) = (lo.as_dvec3(), hi.as_dvec3());
                ((lo + hi) * 0.5, (hi - lo).length() * 0.5)
            }
            None => (DVec3::ZERO, LEGACY_ABOARD_RADIUS_M),
        };
        // Never inside the hull itself, whatever the data says.
        let join_m = (radius * self.reach_radii.max(1.0)).max(self.min_reach_m).max(radius);
        Reach { centre, join_m, release_m: join_m * self.release_factor.max(1.0) }
    }
}

/// One frame's inputs to the ride.
#[derive(Debug, Clone, Copy)]
pub struct RideIn {
    /// Riding the ship's frame as the frame starts (`station_ride`).
    pub riding: bool,
    /// Inside the hull as the frame starts (`aboard_station`).
    pub aboard: bool,
    /// World load's one-shot: the spawn room is aboard by definition (`station_spawn_snap`).
    pub spawn_snap: bool,
    /// The render origin as it stands (`ship_world_pos`), Earth-centred metres.
    pub origin: DVec3,
    /// The station's pose when the ride last ran: where it left the origin while riding.
    pub station_then: DVec3,
    pub rot_then: DQuat,
    /// The station's pose this frame (body-to-world rotation).
    pub station: DVec3,
    pub rot: DQuat,
    /// The camera in render space (hull axes while riding, world axes otherwise) and its look.
    pub camera: DVec3,
    pub look: DVec3,
    /// Where a hand-over to the outer frame puts the camera, in that frame's small numbers: the
    /// place every teleport parks it, just above the home's hull, off the home's rooms, so nothing
    /// that reads the camera's raw numbers against the rooms (the HUD's room card) takes deep space
    /// for a room. (At zero it stood in the garden's numbers: a booted game, 2026-12-18.)
    pub rest: DVec3,
    /// The ship's aboard box, ship metres.
    pub bounds: Option<Aabb>,
    pub reach: Reach,
}

/// What changed this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Nothing: the same frame, in or out of the hull as before.
    None,
    /// World load put the frame on the station.
    Snapped,
    /// Came within the ship's reach (or straight into its hull) from outside.
    Joined,
    /// Riding, stepped out of the hull into the ship's frame.
    LeftHull,
    /// Riding, came back into the hull.
    EnteredHull,
    /// Riding, flew past the reach: the outer frame takes over.
    Released,
    /// Riding, went down into a body's surface band: that body's frame takes over.
    ToSurface,
    /// Riding, something else moved the origin (a teleport, travel, a rig, a bookmark).
    Relocated,
}

/// The ride's answer for this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RideOut {
    pub riding: bool,
    pub aboard: bool,
    /// The new render origin (`ship_world_pos`).
    pub origin: DVec3,
    /// The camera in the new render space.
    pub camera: DVec3,
    /// When the render basis changed under the camera: its look in the new basis.
    pub look: Option<DVec3>,
    pub change: Change,
}

/// One frame of the ride. `in_surface_band` answers whether a world position is inside a body's
/// surface band, where that body's turning frame is the one to stand in.
pub fn step(i: &RideIn, in_surface_band: &dyn Fn(DVec3) -> bool) -> RideOut {
    if i.spawn_snap {
        // World load: the spawn room is aboard. The camera is already in ship metres.
        return RideOut { riding: true, aboard: true, origin: i.station, camera: i.camera, look: None, change: Change::Snapped };
    }
    if i.riding {
        // Riding, the ride left the origin exactly on the station last frame and nothing else of
        // its own moves it. If it is anywhere else, a teleport, travel, a rig or a bookmark put it
        // there and set the camera with it, in world axes: let go and keep that pose as written.
        // (The old ride re-expressed it, turning a teleport's aim by the hull's attitude.)
        if i.origin != i.station_then {
            return RideOut { riding: false, aboard: false, origin: i.origin, camera: i.camera, look: None, change: Change::Relocated };
        }
        // The camera's place in the ship's own frame is its render position: measured there, the
        // hour slider and a hitch (which move the station, not the camera's place on it) cannot
        // make anyone leave.
        let on_ship = i.camera;
        if aboard_at(i.bounds, on_ship) {
            let change = if i.aboard { Change::None } else { Change::EnteredHull };
            return RideOut { riding: true, aboard: true, origin: i.station, camera: on_ship, look: None, change };
        }
        // Out of the hull: still the ship's frame, out to its reach, unless a body's surface band
        // has you (its turning frame is the one to land in).
        let world = i.station + i.rot * on_ship;
        let past = i.reach.distance(on_ship) > i.reach.release_m;
        if past || in_surface_band(world) {
            // Hand over with nothing seen to move: the world position and look this frame's ride
            // would draw, in world axes, the origin rebased so the camera stands at `rest` and the
            // trip goes on in small numbers.
            let change = if past { Change::Released } else { Change::ToSurface };
            return RideOut { riding: false, aboard: false, origin: world - i.rest, camera: i.rest, look: Some(i.rot * i.look), change };
        }
        let change = if i.aboard { Change::LeftHull } else { Change::None };
        return RideOut { riding: true, aboard: false, origin: i.station, camera: on_ship, look: None, change };
    }
    // Outside the ship's frame: join it within its reach of where the ship is NOW (or straight into
    // its hull), never out of a body's surface band unless into the hull itself.
    let world = i.origin + i.camera;
    let on_ship = i.rot.inverse() * (world - i.station);
    let aboard = aboard_at(i.bounds, on_ship);
    if aboard || (i.reach.distance(on_ship) <= i.reach.join_m && !in_surface_band(world)) {
        return RideOut { riding: true, aboard, origin: i.station, camera: on_ship, look: Some(i.rot.inverse() * i.look), change: Change::Joined };
    }
    RideOut { riding: false, aboard: false, origin: i.origin, camera: i.camera, look: None, change: Change::None }
}

/// Where Dev travel's Return home puts the camera, ship metres: the pose saved when you left, if
/// it is aboard, else the home's arrival point. A pose saved outside the hull (taken out in the
/// ship's frame, or in another frame's axes altogether) would leave you floating, not home.
pub fn home_landing(saved: Option<DVec3>, bounds: Option<Aabb>, arrival: DVec3) -> DVec3 {
    match saved {
        Some(p) if aboard_at(bounds, p) => p,
        _ => arrival,
    }
}

#[cfg(test)]
#[path = "ride_tests.rs"]
mod tests;
