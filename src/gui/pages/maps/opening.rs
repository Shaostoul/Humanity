//! HOW THE MAP OPENS ON YOU: how far off, and which way the camera looks.

use std::f64::consts::{FRAC_PI_2, PI};

use glam::{DQuat, DVec3};

use super::camera::{yaw_pitch_rot, PITCH_LIMIT_RAD};
use crate::gui::state_types::MapSelf;

/// This many ship lengths from the ship's centre, or this many times as far as its leaves stand out from there, whichever is more.
const SHIP_LENGTHS: f64 = 1.5;
const LEAF_LENGTHS: f64 = 2.1;
/// Past the hull at Earth, wherever it stands from the ship: this far to one side of it and this far over it, which keeps its
/// disc inside the 60 degree view and the ship before it.
const ASIDE_RAD: f64 = 20.0 * PI / 180.0;
const OVER_RAD: f64 = 22.0 * PI / 180.0;
/// And never from further round than this from where the star's light comes: past it the hull shows its dark side.
const LIT_RAD: f64 = 70.0 * PI / 180.0;

/// How far from its centre the page opens on the ship, metres: with all of it in the picture.
pub fn opens_at_m(me: &MapSelf) -> f64 {
    (me.ship_length_m() * SHIP_LENGTHS).max(me.hull.map_or(0.0, |h| h.out_m) * LEAF_LENGTHS)
}

/// How far off, metres, and the yaw and pitch: aboard in the hull's axes, elsewhere down at the place you stand on.
pub fn view(me: &MapSelf) -> (f64, f64, f64) {
    if !me.aboard {
        return (50.0, ASIDE_RAD, OVER_RAD - FRAC_PI_2);
    }
    let (yaw, pitch) = look(me);
    (opens_at_m(me), yaw, pitch)
}

/// Past the ship at Earth, from the side the Sun lights. While Earth stands toward the Sun from the ship, both are black from
/// that side (2027-01-01: the page opened on a black hull before a black Earth), so the camera comes round until the lit side
/// shows, and Earth is behind you.
fn look(me: &MapSelf) -> (f64, f64) {
    let own = me.hull_rot().inverse();
    let earth = own * (-me.ship_centre_m()).normalize_or_zero();
    // The way the light goes, and round which way a direction lies; straight over or under the ship, no way.
    let light = own * (me.ship_centre_m() - me.sun_pos_m).normalize_or_zero();
    let round = |d: DVec3| (d.x.hypot(d.z) > 0.1).then(|| d.x.atan2(-d.z));
    let lit = round(light).unwrap_or(0.0);
    let aside = round(earth).map_or(lit, |r| r + (lit - r).sin().signum() * ASIDE_RAD);
    let pitch = (earth.y.clamp(-1.0, 1.0).asin() + OVER_RAD).clamp(-PITCH_LIMIT_RAD, PITCH_LIMIT_RAD);
    let mut look = yaw_pitch_rot(aside, pitch) * DVec3::NEG_Z;
    let past = look.dot(light).clamp(-1.0, 1.0).acos() - LIT_RAD;
    if light != DVec3::ZERO && past > 0.0 {
        look = DQuat::from_axis_angle(look.cross(light).normalize_or(DVec3::Y), past) * look;
    }
    (look.x.atan2(-look.z), look.y.clamp(-1.0, 1.0).asin().clamp(-PITCH_LIMIT_RAD, PITCH_LIMIT_RAD))
}
