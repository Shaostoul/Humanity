//! THE CHARACTERS SCREEN'S STAGE (2026-12-28, the operator: "It's kinda hard to see my character", "I can't really
//! zoom in further than this making looking at the face difficult"): lamps of its own round the figure, and a camera that
//! comes up to the face. The numbers are data/showroom/stage.ron's (`humanity_core::showroom::Stage`), read each time
//! the screen opens.
//!
//! The figure stands in the hidden home. What is the home's is left out while the screen is open: its lamps and the
//! rooms' light (`RoomGi::on_stage`), the ship's sunline (frame_sky_light.rs), the dust in the air (air.rs), the lawns
//! (plot_copies.rs), the grass beside the streets (marks.rs) and the line round what you look at (looks.rs).

use glam::{Quat, Vec3};
use humanity_core::showroom::Stage;

use crate::engine::state::EngineState;
use crate::renderer::light::RoomLight;

/// The Characters screen opens: its numbers are read, and the camera stands where it starts.
pub(crate) fn open(state: &mut EngineState) {
    let stage = Stage::read(&state.data_dir);
    state.camera.orbit_distance = stage.opens_m;
    (state.camera.orbit_distance_min, state.camera.orbit_distance_max) = (stage.nearest_m, stage.farthest_m);
    state.camera.showroom_raise = 0.0;
    state.showroom_stage = Some(stage);
    look(state);
}

/// Every frame the screen is open: the camera looks at the figure, higher up the nearer it comes, and as much higher or
/// lower as the right mouse button was dragged.
pub(crate) fn look(state: &mut EngineState) {
    let Some(stage) = state.showroom_stage.as_ref().filter(|_| state.gui_state.build.showroom_active) else { return };
    let tall = state.gui_state.player.characters.my_height_m.unwrap_or(1.7 * state.gui_state.player.appearance.height_scale);
    let (at, raise) = looks_at(stage, tall, state.camera.orbit_distance, state.camera.showroom_raise);
    state.camera.showroom_raise = raise;
    state.camera.orbit_target = stand(state) + Vec3::Y * at;
}

/// Which way the figure stands, radians to its left of facing you: it turns round once when asked to, so that one sees hair and loose
/// clothes swing (the operator, 2026-12-28: "Is there a preview", and a way to try out how they move).
pub(crate) fn facing(state: &EngineState) -> f32 {
    let turned = state.gui_state.build.showroom_turned.map(|t| t.elapsed().as_secs_f32());
    state.showroom_stage.as_ref().zip(turned).map_or(0.0, |(stage, s)| stage.turned(s))
}

/// How high the camera looks, metres over the stand, never off the figure; and what of the drag that leaves.
fn looks_at(stage: &Stage, tall: f32, away: f32, raise: f32) -> (f32, f32) {
    let own = stage.looks_at(tall, away);
    let at = (own + raise).clamp(0.0, tall);
    (at, at - own)
}

/// The stand's top, where the figure's feet are.
fn stand(state: &EngineState) -> Vec3 {
    state.avatar_base + Vec3::Y * crate::engine::animation::SHOWROOM_PODIUM_M
}

/// The stage's lamps this frame, which are all there are while the screen is open.
pub(crate) fn lamps(state: &EngineState) -> Vec<RoomLight> {
    state.showroom_stage.as_ref().map(|s| round_the_figure(s, stand(state), state.camera.effective_position())).unwrap_or_default()
}

/// The lamps of `stage` round a figure on `stand`, seen from `eye`.
fn round_the_figure(stage: &Stage, stand: Vec3, eye: Vec3) -> Vec<RoomLight> {
    let to_eye = Vec3::new(eye.x - stand.x, 0.0, eye.z - stand.z).try_normalize().unwrap_or(Vec3::Z);
    let lamp = |l: &humanity_core::showroom::StageLamp| {
        let at = stand + Quat::from_rotation_y(-l.round.to_radians()) * to_eye * l.away + Vec3::Y * l.up;
        RoomLight::lamp(at, [l.colour.0, l.colour.1, l.colour.2], l.lumens, stage.reach_m)
    };
    stage.lamps.iter().map(lamp).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Stage {
        Stage::read(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))
    }

    /// "TURN ROUND" IS ONE WHOLE TURN, gently: slow at its two ends, quick enough in the middle for the turning steps and for hair to
    /// swing (over 2.5 radians a second), always the same way, and at its end the figure looks at you as before.
    #[test]
    fn it_turns_round_once() {
        let stage = shipped();
        let at: Vec<f32> = (0..=(stage.turns_s * 60.0) as i32 + 30).map(|i| stage.turned(i as f32 / 60.0)).collect();
        let round = &at[..(stage.turns_s * 60.0) as usize];
        let fast = round.windows(2).map(|w| (w[1] - w[0]) * 60.0).collect::<Vec<_>>();
        assert!(fast.iter().all(|v| *v >= 0.0) && fast[0] < 0.2 && fast[fast.len() - 1] < 0.2, "{fast:?}");
        assert!(fast.iter().copied().fold(0.0, f32::max) > 2.5 && round[round.len() - 1] > 6.27, "{round:?}");
        assert!(at[0] == 0.0 && at[at.len() - 1] == 0.0);
    }

    /// THE SIDE YOU LOOK AT IS THE LIT ONE: from whichever side, the figure's face toward the camera has at least 150 lux,
    /// a well lit room's, and more than its back has.
    ///
    /// Seen red 2026-12-28 with the lamps standing still, as if always seen from the front: "from 90 degrees: 72 lux in front, 106 behind".
    #[test]
    fn the_side_you_look_at_is_well_lit() {
        let (stage, stand) = (shipped(), Vec3::new(12.0, 3.0, -7.0));
        for degrees in [0.0_f32, 90.0, 180.0, 270.0] {
            let out = Quat::from_rotation_y(degrees.to_radians()) * Vec3::Z;
            let lamps = round_the_figure(&stage, stand, stand + out * 3.0 + Vec3::Y);
            let lux = |way: Vec3| {
                let skin = stand + Vec3::Y * 1.5 + way * 0.1;
                let one = |l: &RoomLight| {
                    let to = l.pos - skin;
                    let candela = l.intensity * crate::renderer::light::LUX_PER_UNIT * crate::renderer::light::luminance(l.color);
                    candela * way.dot(to.normalize()).max(0.0) / to.length_squared()
                };
                lamps.iter().map(one).sum::<f32>()
            };
            let (front, back) = (lux(out), lux(-out));
            assert!(front >= 150.0 && front > back, "from {degrees} degrees: {front:.0} lux in front, {back:.0} behind");
        }
    }

    /// THE WHEEL GOES UP TO THE FACE: from where the screen opens the whole figure is in the picture, at the nearest the
    /// camera looks at the face from less than half a metre, and a drag cannot take it off the figure.
    ///
    /// Seen red 2026-12-28 with the numbers before it (nearest 1.5 m, looking at the belly): "as near as 1.5 m".
    #[test]
    fn the_camera_comes_up_to_the_face() {
        let stage = shipped();
        let tall = 1.6;
        assert!(stage.nearest_m <= 0.5, "as near as {} m", stage.nearest_m);
        let (far, _) = looks_at(&stage, tall, stage.opens_m, 0.0);
        assert!((0.7..0.95).contains(&far), "{far} m up from where it opens");
        let (near, _) = looks_at(&stage, tall, stage.nearest_m, 0.0);
        assert!((tall - 0.2..tall).contains(&near), "{near} m up at the nearest");
        assert_eq!(looks_at(&stage, tall, stage.nearest_m, -9.0), (0.0, -near), "dragged down: the shoes, and no farther");
        assert_eq!(looks_at(&stage, tall, stage.nearest_m, 9.0).0, tall, "dragged up: the top of the head");
    }
}
