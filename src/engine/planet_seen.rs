//! Whether anything of a planet can be seen (2027-01-01; docs/design/clouds.md, section on the renderer; BUG-NEW-11). Its clouds and its air are worked out over
//! the whole picture, marched, kept and laid over it again, wherever the planet is; so they are asked for only while it can show.
//! What counts is the ball with all of its air, a twentieth wider than the ground.
//!
//! It cannot show past the edges of the picture, nor behind the deck of the ring the eye is in (`zone_view::ring_hides`), nor anywhere
//! while the eye is in the halls under that deck (`closed_rooms::around_the_eye`). Where none of these
//! is certain the answer is "it shows": the picture stays the same to the dot either way.
//!
//! Camera screens and the Maps page draw the same lists from elsewhere, so while one of them shows the world everything is made ready, and
//! only your own picture goes without (`in_your_picture`).
//!
//! NOT KEPT between frames, so there is nothing to go stale. `{"behind_deck":"1"}` (engine/ipc.rs) works everything out as before, the
//! twin a picture is held against.

use std::borrow::Cow;

use glam::{DMat4, DVec3};
use humanity_terrain::celestial_projection::celestial_projection_f64;
use humanity_terrain::planet_chunks::FrustumPlanes;

use crate::engine::state::EngineState;
use crate::renderer::RenderObject;

/// How much wider than itself a ball is taken, for the part of a dot by which a picture is shifted as its edges are smoothed.
const WIDER: f64 = 1.01;

/// Whether the ball of `radius_m` at `middle` is all of it past an edge of the picture, or behind the eye. `view_proj` is the one the
/// planets are drawn with. A ball the eye is in never is.
pub(crate) fn out_of_the_picture(view_proj: &DMat4, middle: DVec3, radius_m: f64) -> bool {
    !FrustumPlanes::from_view_proj(view_proj).sphere_visible(middle, radius_m * WIDER)
}

/// Whether nothing of a ball of `radius_m` at `middle` (render space) can show in your own picture of this frame.
pub(crate) fn nothing_shows(state: &EngineState, middle: DVec3, radius_m: f64) -> bool {
    if state.zone_view.behind_deck {
        return false;
    }
    let proj = celestial_projection_f64(f64::from(state.camera.fov_degrees.max(1.0)), f64::from(state.camera.aspect.max(0.01)));
    out_of_the_picture(&(proj * state.camera.view_matrix().as_dmat4()), middle, radius_m)
        || crate::engine::zone_view::ring_hides(state, middle, radius_m)
        || crate::engine::closed_rooms::around_the_eye(state).is_some()
}

/// What of `shells` belongs in your own picture: all but those of the materials in `unseen`, a hidden planet's clouds and air, which
/// were made ready for a camera's screen or the map alone.
pub(crate) fn in_your_picture<'a>(shells: &'a [RenderObject], unseen: &[usize]) -> Cow<'a, [RenderObject]> {
    if unseen.is_empty() {
        return Cow::Borrowed(shells);
    }
    Cow::Owned(shells.iter().filter(|o| !unseen.contains(&o.material)).cloned().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Quat, Vec3};

    /// A HIDDEN PLANET'S CLOUDS AND AIR ARE READY FOR THE MAP, and your own picture goes without them, whatever they are sorted between.
    /// Seen red 2027-01-01 with a hidden planet's shells left in.
    #[test]
    fn planet_seen_from_the_map_alone_is_not_in_your_picture() {
        let shell = |material| RenderObject { position: Vec3::ZERO, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh: 0, material, fade: 0.0 };
        let shells: Vec<RenderObject> = [4, 9, 4, 7].into_iter().map(shell).collect();
        let left = |unseen: &[usize]| in_your_picture(&shells, unseen).iter().map(|o| o.material).collect::<Vec<_>>();
        assert_eq!(left(&[]), [4, 9, 4, 7]);
        assert_eq!(left(&[4]), [9, 7]);
        assert_eq!(left(&[4, 9, 7]), [0; 0]);
    }

    /// A PLANET IS LEFT OUT ONLY WHILE NO DOT OF THE PICTURE SHOWS IT: the eye turned right round, past Earth as it stands from the
    /// ship, past one filling half the sky, and standing on one. Held against the ways through a grid of the picture's own dots.
    /// Seen red 2027-01-01 with half the width: "turned 51 degrees".
    #[test]
    fn planet_seen_is_left_out_only_while_no_dot_shows_it() {
        let (fov, aspect) = (60.0f64, 16.0 / 9.0);
        let proj = celestial_projection_f64(fov, aspect);
        let (tall, wide) = ((fov * 0.5).to_radians().tan(), (fov * 0.5).to_radians().tan() * aspect);
        for (off, radius, seldom) in [(42_164_000.0, 6_689_550.0, 100), (8_000_000.0, 6_689_550.0, 20), (6_371_001.7, 6_689_550.0, 0)] {
            let middle = DVec3::new(0.0, 0.1, -1.0).normalize() * off;
            let mut left_out = 0;
            for step in 0..360 {
                let (s, c) = (step as f64).to_radians().sin_cos();
                let ahead = DVec3::new(s, 0.0, -c);
                let view = glam::dcamera::rh::view::look_at_mat4(DVec3::ZERO, ahead, DVec3::Y);
                if !out_of_the_picture(&(proj * view), middle, radius) {
                    continue;
                }
                left_out += 1;
                let (right, up) = (ahead.cross(DVec3::Y), DVec3::Y);
                for n in 0..=40 {
                    for m in 0..=40 {
                        let way = (ahead + right * (wide * (n as f64 / 20.0 - 1.0)) + up * (tall * (m as f64 / 20.0 - 1.0))).normalize();
                        let along = middle.dot(way);
                        assert!(along <= 0.0 || (middle - way * along).length() > radius, "turned {step} degrees, {off} m off: it shows at {n}, {m}");
                    }
                }
            }
            assert!(left_out >= seldom && (off > radius || left_out == 0), "{off} m off: left out in {left_out} of 360");
        }
    }
}
