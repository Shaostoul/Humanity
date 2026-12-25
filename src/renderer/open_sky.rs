//! HOW MUCH OF THE SKY A PLACE SEES, on a planet (2026-12-22, docs/design/open-sky.md; the shader half:
//! assets/shaders/pbr/83-open-sky.wgsl).
//!
//! WHAT WAS WRONG. The light in the shade under a sky is the sky's (08-sky-light.wgsl), and every place had
//! all of it: the inside of a closed hut was as bright as its roof, and sunlit ground threw no light on
//! the wall over it.
//!
//! WHAT DRAWS IT. Views in the shadow atlas (renderer/local_shadows.rs) of what stands round the camera: one
//! looking straight down, and `ShadowLevel::sky_views` more, each looking down along one direction of the
//! sky, all of them an equal share of it. A surface asks each direction it faces whether something stands
//! that way. One view from above cannot tell a porch from a closed hut; a dozen from all round can.
//! They are drawn afresh every frame with the atlas, so nothing is kept and nothing can go stale.
//!
//! Against 40,000 rays a place (`open_sky_tests`): the middle of a closed hut 0.00 (truth 0), a porch's
//! floor 0.32 (0.30), under a tree 0.79 (0.79). It misses an eave narrower than a texel, and light creeps
//! in along the foot of a wall (0.03 to 0.07), where a view from above cannot see the wall under its roof.
//!
//! The ground, hills and cliffs are not in the views: only what is built, placed or grown.

use super::local_shadows::ShadowLevel;
use glam::{Mat4, Vec3};

/// How much of its share of the sky each direction is looked at round about. Under 1 because what is in
/// the way is taken to be all at one distance, and a full look round steps past the end of a near roof.
const LOOK_ROUND: f32 = 0.65;
/// The views reach this many times their half width along themselves, both ways.
const DEEP: f32 = 1.5;
/// How far over and under the ground the view straight down reaches, metres.
const OVER_M: f32 = 80.0;

/// Where the camera stands on a world, while it is on or near the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpenGround {
    /// Straight up, in render space.
    pub up: Vec3,
    /// How far the camera is over the ground, metres.
    pub eye_m: f32,
}

/// Over this height none is drawn: what stands on the ground is then a few pixels of the picture.
pub const HIGHEST_EYE_M: f32 = 200.0;

/// One view from above.
#[derive(Debug, Clone, Copy)]
pub struct View {
    pub view_proj: Mat4,
    /// Toward the sky along it.
    pub toward: Vec3,
    pub tile: u32,
    pub texel_m: f32,
    /// What the depth's 0 to 1 is in metres.
    pub deep_m: f32,
}

/// `n` directions of the sky, each an equal share of it, the lowest first (a Fibonacci spiral over the
/// half sphere). They turn with `up` and never with the camera.
pub fn directions(n: u32, up: Vec3) -> Vec<Vec3> {
    let side = across(up);
    let round = up.cross(side);
    (0..n)
        .map(|k| {
            let y = (k as f32 + 0.5) / n as f32;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let a = k as f32 * 2.399_963_2;
            (side * (r * a.cos()) + up * y + round * (r * a.sin())).normalize()
        })
        .collect()
}

/// A level direction, the same for every `up` near this one.
fn across(up: Vec3) -> Vec3 {
    up.cross(if up.x.abs() > 0.9 { Vec3::Z } else { Vec3::X }).normalize()
}

/// How far to the side, for each metre of distance, one of `n` directions is looked at round about.
pub fn look_round(n: u32) -> f32 {
    let c = 1.0 - 1.0 / n.max(2) as f32;
    LOOK_ROUND * (1.0 - c * c).sqrt() / c
}

/// A view along `toward`, upright, `half_m` either side of `centre`. Held to whole texels against the
/// render origin, so a walking camera never makes its edges swim.
fn view(centre: Vec3, toward: Vec3, up: Vec3, half_m: f32, tile: u32, over: f32, under: f32) -> View {
    let upright = if toward.dot(up).abs() > 0.999 { across(up) } else { up };
    let look = glam::camera::rh::view::look_at_mat4(centre + toward * over, centre, upright);
    let flat = glam::camera::rh::proj::directx::orthographic(-half_m, half_m, -half_m, half_m, 0.0, over + under);
    let vp = flat * look;
    let texel = 2.0 / tile.max(1) as f32;
    let o = vp * glam::Vec4::new(0.0, 0.0, 0.0, 1.0);
    let snap = |v: f32| (v / texel).round() * texel - v;
    View {
        view_proj: Mat4::from_translation(Vec3::new(snap(o.x), snap(o.y), 0.0)) * vp,
        toward,
        tile,
        texel_m: 2.0 * half_m / tile.max(1) as f32,
        deep_m: over + under,
    }
}

/// This frame's views at `level` for a camera at `eye`: the one straight down first, then the sky's.
/// Empty where the level has none, or from high up.
pub fn views(level: &ShadowLevel, ground: &OpenGround, eye: Vec3) -> Vec<View> {
    let up = ground.up.normalize_or_zero();
    if level.sky_views == 0 || level.sky_tile == 0 || up == Vec3::ZERO || !(ground.eye_m < HIGHEST_EYE_M) {
        return Vec::new();
    }
    let at = eye - up * ground.eye_m.max(0.0);
    let (tile, half) = if level.wide_tile > 0 { (level.wide_tile, level.wide_extent_m) } else { (level.sky_tile, level.sky_extent_m) };
    let mut out = vec![view(at, up, up, half, tile, OVER_M, OVER_M)];
    let deep = level.sky_extent_m * DEEP;
    out.extend(directions(level.sky_views, up).into_iter().map(|d| view(at, d, up, level.sky_extent_m, level.sky_tile, deep, deep)));
    out
}

#[cfg(test)]
#[path = "open_sky_tests.rs"]
mod tests;
