//! A flight of the Maps camera from one view to another: the zoom-out, travel, zoom-in path of van Wijk and Nuij ("Smooth
//! and efficient zooming and panning", 2003), the one Mapbox's flyTo cites, cut short the moment the person grabs the camera
//! (Reach and North, 2018, made such paths interruptible). Out of `camera.rs` 2027-01-01.
//!
//! BOTH ENDS MOVE. A flight to your ship lands on the ship wherever it has gone meanwhile, and one that leaves it takes off from
//! the ship too: `from` is a place the camera is let go at (`MapCamera::kept_to`), read again for every draw like any anchor.
//! (Until 2027-01-01 it was a point of the world, and your ship, at three kilometers a second, was gone from a view 90 m wide
//! before the camera had moved.)

use glam::{DQuat, DVec3};

use super::camera::{axes, inside_of, yaw_pitch_rot, MapAnchor, MapPose, FOV_Y_RAD, MAX_DISTANCE_M, MIN_DISTANCE_M};
use super::scene::MapScene;

/// van Wijk and Nuij's rho: the trade between zooming and panning. 1.42 is
/// the value their user study preferred (and Mapbox's default curve).
const FLY_RHO: f64 = 1.42;
/// Fly-to speed, in the path's own units per second, and its time limits.
const FLY_SPEED: f64 = 3.0;
const FLY_MIN_S: f64 = 0.6;
const FLY_MAX_S: f64 = 3.0;

/// A flight in progress (see the module doc).
#[derive(Debug, Clone, PartialEq)]
pub struct FlyTo {
    pub to: MapAnchor,
    pub to_distance: f64,
    pub to_yaw: f64,
    pub to_pitch: f64,
    /// What the camera looked at when the flight began, from how far, and how it was turned in the axes of that place.
    pub from: MapAnchor,
    pub from_distance: f64,
    pub from_turn: DQuat,
    pub elapsed: f64,
    pub duration: f64,
}

impl FlyTo {
    /// How long a flight takes from a view at `from_distance` to one at `to_distance`, `apart` metres from each other.
    pub(super) fn lasts(from_distance: f64, to_distance: f64, apart: f64) -> f64 {
        let s = fly_path(view_width(from_distance), view_width(to_distance), apart).length;
        (s / FLY_SPEED).clamp(FLY_MIN_S, FLY_MAX_S)
    }

    /// The pose part way, both ends where they are and turned as they are now.
    pub(super) fn pose(&self, level_shown: bool, scene: &MapScene) -> MapPose {
        let from = scene.anchor_m(&self.from).or_else(|| scene.anchor_m(&self.to)).unwrap_or(DVec3::ZERO);
        let to = scene.anchor_m(&self.to).unwrap_or(from);
        let path = fly_path(view_width(self.from_distance), view_width(self.to_distance), (to - from).length());
        let t = (self.elapsed / self.duration.max(1e-6)).clamp(0.0, 1.0);
        let (u, w) = path.at(t * path.length);
        let distance = (w / (2.0 * (FOV_Y_RAD * 0.5).tan())).clamp(MIN_DISTANCE_M, MAX_DISTANCE_M);
        let of = |anchor: &MapAnchor, distance: f64| axes(anchor, distance, inside_of(anchor, distance, level_shown), scene);
        let was = of(&self.from, self.from_distance) * self.from_turn;
        let will = of(&self.to, self.to_distance) * yaw_pitch_rot(self.to_yaw, self.to_pitch);
        let ease = t * t * (3.0 - 2.0 * t);
        MapPose::from_rot(from + (to - from) * u, was.slerp(will, ease).normalize(), distance)
    }
}

/// The width of the view at `distance`, metres: the path's own unit.
fn view_width(distance: f64) -> f64 {
    2.0 * distance * (FOV_Y_RAD * 0.5).tan()
}

/// One van Wijk and Nuij path: from a view `w0` wide to one `w1` wide, `u1`
/// apart. `at(s)` gives (fraction of the way across, view width) at path
/// length `s` from 0 to `length`.
#[derive(Debug, Clone, Copy)]
pub struct FlyPath {
    w0: f64,
    w1: f64,
    u1: f64,
    r0: f64,
    pub length: f64,
    /// The two ends are (nearly) the same place: a pure zoom.
    zoom_only: bool,
}

/// Build the path (van Wijk and Nuij 2003, section 3). `r` uses
/// `-asinh(b)`, which equals the paper's `ln(-b + sqrt(b^2 + 1))` without its
/// cancellation when `b` is large (a 1e12 m flight from a 1 km view).
pub fn fly_path(w0: f64, w1: f64, u1: f64) -> FlyPath {
    let rho = FLY_RHO;
    let (w0, w1) = (w0.max(1e-9), w1.max(1e-9));
    if u1 < 1e-9 * w0.max(w1) {
        return FlyPath { w0, w1, u1, r0: 0.0, length: (w1 / w0).ln().abs() / rho, zoom_only: true };
    }
    let rho2 = rho * rho;
    let b0 = (w1 * w1 - w0 * w0 + rho2 * rho2 * u1 * u1) / (2.0 * w0 * rho2 * u1);
    let b1 = (w1 * w1 - w0 * w0 - rho2 * rho2 * u1 * u1) / (2.0 * w1 * rho2 * u1);
    let r0 = -b0.asinh();
    let r1 = -b1.asinh();
    FlyPath { w0, w1, u1, r0, length: (r1 - r0) / rho, zoom_only: false }
}

impl FlyPath {
    /// (fraction of the way across in 0..=1, view width) at path length `s`.
    pub fn at(&self, s: f64) -> (f64, f64) {
        let rho = FLY_RHO;
        let s = s.clamp(0.0, self.length);
        if self.zoom_only {
            // No way to go across, only in or out: the fraction just tracks progress.
            let k = if self.w1 >= self.w0 { 1.0 } else { -1.0 };
            let along = if self.length > 0.0 { s / self.length } else { 1.0 };
            return (along, self.w0 * (k * rho * s).exp());
        }
        let c0 = self.r0.cosh();
        let u = self.w0 / (rho * rho) * c0 * ((rho * s + self.r0).tanh() - self.r0.tanh());
        let w = self.w0 * c0 / (rho * s + self.r0).cosh();
        ((u / self.u1).clamp(0.0, 1.0), w)
    }
}
