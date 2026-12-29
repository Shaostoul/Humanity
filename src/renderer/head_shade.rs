//! A FACE CLOSE BY (2026-12-26, docs/design/sun-cascades.md section 5).
//!
//! The near sun view has 1.6 cm a texel, and a nose shades about 2 cm of a cheek: close by, that shade had steps like a
//! staircase. So each head near you has a small view of its own from the Sun, over a millimetre a texel, that
//! holds the head, its hair and what is on it. What stands over that small view is still the near view's to say: a place inside it
//! asks the near view from its top (`near_sun_visibility` in 00-bindings-vertex.wgsl), so nothing shades a face twice.
//!
//! These views come first in the table, before the near view, which so says how many there are. How many heads, how near, how wide and
//! how fine is data (`head_*` in data/gui/shadow_levels.json). Only people's own surfaces ask (HAS_FINISHES), hair aside: its
//! strands lie nearer each other than a texel.

use glam::{Vec3, Vec4};

use super::{frustum_planes, sphere_in, sun_steps::Step, view_from_above, ShadowLevel};
use crate::renderer::open_sky::View;

/// The heads this frame that a view may be spent on: how far the eye that sees each is from it, metres (a head in a mirror: by way of the
/// glass), and where it is.
#[derive(Default)]
pub struct Heads {
    pub near: Vec<(f32, Vec3)>,
    /// Showcase pin `face_shade` "0": none has a view of its own, as before 2026-12-26 (the red twin).
    pub off: bool,
}

/// This frame's views, the nearest head's first: of the heads within reach that somebody sees.
pub fn views(level: &ShadowLevel, heads: &Heads, toward_sun: Vec3, seen_by: &[[Vec4; 6]]) -> Vec<Step> {
    let (tile, half) = (level.head_tile, level.head_extent_m);
    let Some(toward) = toward_sun.try_normalize().filter(|_| !heads.off && tile > 0 && half > 0.0) else { return Vec::new() };
    let mut near: Vec<(f32, Vec3)> = heads.near.iter().copied().filter(|&(m, at)| m < level.head_within_m && seen_by.iter().any(|v| sphere_in(v, at, half))).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(level.heads as usize);
    near.into_iter()
        .map(|(_, at)| {
            // As far over the head and under it as it is wide, and a little: hair that stands high, a hat, the collar.
            let deep = half * 1.25;
            let view_proj = view_from_above(at, toward, half, tile, deep, deep);
            // (Its first tenth of a metre holds nothing: `view_from_above`.)
            Step { view: View { view_proj, toward, tile, texel_m: half * 2.0 / tile as f32, deep_m: deep * 2.0 - 0.1 }, planes: frustum_planes(&view_proj) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The nearest three of the heads in reach and in sight, over a millimetre a texel, each with its nose, chin and hair in it.
    #[test]
    fn the_nearest_heads_in_sight_have_a_view_each() {
        let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/shadow_levels.json")).expect("the shipped levels");
        let level = super::super::parse_levels(Some(&text)).into_iter().find(|l| l.id == super::super::DEFAULT_LEVEL).expect("the design's level");
        let eye = Vec3::new(0.0, 1.7, 0.0);
        let sees = frustum_planes(&(glam::camera::rh::proj::directx::perspective(1.0, 1.7, 0.05, 100.0) * glam::camera::rh::view::look_at_mat4(eye, eye - Vec3::Z, Vec3::Y)));
        let head = |x: f32, z: f32| (Vec3::new(x, 0.0, z).length(), Vec3::new(x, 1.62, z));
        let mut heads = Heads { near: vec![head(0.0, -40.0), head(0.6, -2.5), head(0.0, 1.0), head(-0.3, -1.0), head(0.9, -3.0), head(-0.8, -3.5)], off: false };
        let got = views(&level, &heads, Vec3::new(0.3, 0.8, 0.2), &[sees]);
        assert_eq!(got.len(), level.heads as usize);
        for (view, z) in got.iter().zip([-1.0f32, -2.5, -3.0]) {
            let at = heads.near.iter().find(|h| h.1.z == z).expect("asked").1;
            assert!(view.view.texel_m < 0.002, "{} m a texel", view.view.texel_m);
            for off in [Vec3::ZERO, Vec3::Z * 0.12, Vec3::Y * 0.3, Vec3::Y * -0.12] {
                assert!(sphere_in(&view.planes, at + off, 0.0), "the head {z} m off holds {off}");
            }
        }
        heads.off = true;
        assert!(views(&level, &heads, Vec3::Y, &[sees]).is_empty());
        heads.off = false;
        assert!(views(&level, &heads, Vec3::ZERO, &[sees]).is_empty(), "no Sun, no shade");
        assert!(views(&ShadowLevel { head_tile: 0, ..level }, &heads, Vec3::Y, &[sees]).is_empty());
    }
}
