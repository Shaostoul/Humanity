//! THE SUN'S SHADOWS PAST THE NEAR VIEW (2026-12-23, docs/design/sun-cascades.md section 5).
//!
//! The near sun view holds what is within 16 m of you, at 1.6 cm a texel. The far map of a planet's ground has
//! 73 cm a texel and holds no people or furniture. So a person 20 m away stood in the sun without a shadow. These
//! are the steps between: each view covers about four times the width of the one before it, at the same number of
//! texels or fewer, and a place takes from the next one what the last has faded by there (`near_sun_visibility`
//! in 00-bindings-vertex.wgsl, `AtlasView::beyond`). How wide and how fine each is, is data
//! (`mid_*` and `far_*` in data/gui/shadow_levels.json).
//!
//! On a ring of the world ship only the middle one is drawn: the wide view (renderer/ring_shade.rs) takes over
//! from it. Glass and film cast nothing here, as in the wide view.

use glam::{Vec3, Vec4};

use super::{frustum_planes, view_from_above, ShadowLevel, SUN_REACH_M, WIDE_BELOW_M};
use crate::renderer::open_sky::View;
use crate::renderer::ring_shade::RingShade;

/// A thing is drawn in a step from this many of its texels across: what is smaller makes no shadow anybody sees.
pub const LEAST_TEXELS: f32 = 4.0;

/// One step.
pub struct Step {
    pub view: View,
    pub planes: [Vec4; 6],
}

impl Step {
    /// How far across a thing is that is drawn in it, metres.
    pub fn least_m(&self) -> f32 {
        self.view.texel_m * LEAST_TEXELS
    }
}

/// This frame's steps, the nearest first. `deck` is the ring the eye is on.
pub fn steps(level: &ShadowLevel, eye: Vec3, toward_sun: Vec3, deck: Option<&RingShade>) -> Vec<Step> {
    let Some(toward) = toward_sun.try_normalize() else { return Vec::new() };
    let far = (level.far_tile, level.far_extent_m);
    let asked = [Some((level.mid_tile, level.mid_extent_m)), (deck.is_none()).then_some(far)];
    let mut out = Vec::new();
    for (tile, half) in asked.into_iter().flatten().filter(|&(tile, half)| tile > 0 && half > level.sun_extent_m) {
        // On a deck, from under the roof as the wide view does; on a planet, over the ground's rise and fall.
        let (at, above, below) = match deck {
            Some(d) => (d.deck_under(eye, toward), d.view_top_m(), WIDE_BELOW_M),
            None => (eye, SUN_REACH_M + half, half * 1.5),
        };
        let view_proj = view_from_above(at, toward, half, tile, above, below);
        let view = View { view_proj, toward, tile, texel_m: half * 2.0 / tile as f32, deep_m: above + below };
        out.push(Step { view, planes: frustum_planes(&view_proj) });
    }
    out
}

#[cfg(all(test, feature = "native"))]
#[path = "sun_steps_tests.rs"]
mod tests;
