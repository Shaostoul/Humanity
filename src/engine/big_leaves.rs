//! THE BIG LEAVES, the engine's half (master plan 1.31 and 1.33 rung 4): where the 39 leaves of the world ship stand this frame.
//! Their shape is data/ship/flower.ron (humanity_ship's leaves_and_armor/), their colors data/ship/outside_look.ron, how they
//! are drawn renderer/big_leaves.rs.
//!
//! WHICH POSITION: the everyday one of the file, cupped round the rings; a camera flight has its own along the way
//! (data/cinema/, `leaves`); a rig's {"big_leaves":"1.5"} stands over both, and "off" draws none.
//!
//! Only for the eye: nothing collides with a leaf, nothing is saved, and nothing of them is sent.

use glam::DVec3;
use humanity_ship::leaves_and_armor::LeavesAndArmor;

use crate::engine::state::EngineState;
use crate::renderer::big_leaves::Stand;

#[derive(Default)]
pub(crate) struct State {
    /// The files as read; None until they are asked for, and again when one was saved.
    parts: Option<LeavesAndArmor>,
    /// A rig's position, or none of them at all.
    pub pin: Pin,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum Pin {
    #[default]
    Free,
    At(f64),
    Off,
}

impl Pin {
    /// "off", a position of data/ship/flower.ron (0 back, 1 straight out, 2 cupped, and between), or anything else for free.
    pub(crate) fn of(word: &str) -> Self {
        match word.trim() {
            "off" => Pin::Off,
            w => w.parse::<f64>().ok().filter(|p| p.is_finite()).map_or(Pin::Free, Pin::At),
        }
    }
}

impl State {
    /// One of their files was saved: read them again.
    pub(crate) fn reread(&mut self) {
        self.parts = None;
    }
}

/// How far aft of the last ring's end the middle of the leaves' still ring is.
fn ring_x(state: &EngineState, parts: &LeavesAndArmor) -> Option<f64> {
    Some(state.zone_view.stern_x()? + parts.ring.gap_m / 2.0)
}

/// The leaves for this frame's picture. Called once a frame before the scene is drawn; `shut_in`: in a closed room nothing of the
/// outside is.
pub(crate) fn before_scene(state: &mut EngineState, shut_in: bool) {
    if state.big_leaves.parts.is_none() {
        let (parts, wrong) = LeavesAndArmor::load(&state.data_dir);
        wrong.iter().for_each(|w| log::error!("the ship's leaves and armor: {w}"));
        state.big_leaves.parts = Some(parts);
    }
    let Some(parts) = state.big_leaves.parts.take() else { return };
    let stands = ring_x(state, &parts).zip(crate::engine::zone_view::plan_to_render(state, None));
    let position = match state.big_leaves.pin {
        Pin::Off => None,
        Pin::At(p) => Some(p),
        Pin::Free => state.flying.as_ref().and_then(|f| f.leaves_at()).or_else(|| parts.flower.position(&parts.flower.every_day)),
    };
    let lit = crate::engine::frame_lock::sun_occlusion_factor(state);
    let clock_s = if state.gui_state.prefs.settings.reduce_motion { 0.0 } else { crate::engine::eye_plate::ring_seconds(state) };
    // How many metres half a pixel is for each metre of distance.
    let half_pixel = 0.5 / crate::engine::zone_view::px_per_rad(state).max(1.0);
    if let Some(gpu) = state.gpu.as_mut() {
        match (stands, position) {
            (Some((ring_x, to_render)), Some(position)) if !shut_in => {
                gpu.renderer.big_leaves.set(&state.camera, half_pixel, &Stand { parts: &parts, ring_x, to_render, position, lit, clock_s })
            }
            _ => gpu.renderer.big_leaves.none(),
        }
    }
    state.big_leaves.parts = Some(parts);
}

/// How far from the eye the farthest end of a leaf can be, metres: the far plane goes past it (zone_view.rs). None while none stand.
pub(crate) fn reach_m(state: &EngineState) -> Option<f64> {
    let parts = state.big_leaves.parts.as_ref().filter(|_| state.big_leaves.pin != Pin::Off)?;
    let foot = crate::engine::zone_view::plan_to_render(state, None)?.point(DVec3::X * ring_x(state, parts)?);
    let long = parts.flower.crowns.iter().map(|c| c.long_m).fold(0.0, f64::max);
    Some(foot.distance(state.camera.position.as_dvec3()) + parts.flower.hinge.out_m + long)
}

/// What a rig reads of them (the dev IPC's `zone_view`).
pub(crate) fn json(state: &EngineState) -> serde_json::Value {
    let (leaves, triangles) = state.gpu.as_ref().map_or((0, 0), |g| g.renderer.big_leaves.drawn());
    serde_json::json!({ "leaves": leaves, "triangles": triangles })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rigs_word_for_the_leaves() {
        assert_eq!([Pin::of("off"), Pin::of("1.5"), Pin::of("auto"), Pin::of("nan")], [Pin::Off, Pin::At(1.5), Pin::Free, Pin::Free]);
    }
}
