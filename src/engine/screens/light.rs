//! Which screens light the room this frame, and the lamps they are (renderer/screen_light.rs).

use std::hash::{Hash, Hasher};

use crate::engine::state::EngineState;
use crate::renderer::light::RoomLight;
use crate::renderer::screen_light;

/// A screen's number: the same from frame to frame, whatever is placed or taken away beside it.
fn number(id: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    id.hash(&mut h);
    h.finish()
}

/// The nearest screens' lamps, where they hang in the home, lit as their pictures were two or three frames ago; and
/// this frame's pictures sent to be averaged.
pub(crate) fn lamps(state: &mut EngineState) -> Vec<RoomLight> {
    let home = state.home_frame();
    let eye = home.rot.conjugate() * (state.camera.effective_position() - home.off);
    let EngineState { screens, gpu, gui_state, .. } = state;
    let Some(renderer) = gpu.as_mut().map(|g| &mut g.renderer) else { return Vec::new() };
    renderer.screen_light.on = gui_state.prefs.settings.screens_light;
    let tuning = renderer.screen_light.tuning();
    if tuning.screens == 0 || screens.quads.is_empty() {
        return Vec::new();
    }
    renderer.screen_light.take();
    let mut near: Vec<(f32, usize)> = screens
        .quads
        .iter()
        .enumerate()
        .map(|(i, q)| ((q.geom.origin + (q.geom.u_axis + q.geom.v_axis) * 0.5).distance(eye), i))
        .filter(|(d, _)| *d < tuning.within_m)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(tuning.screens);
    let white = screen_light::white(renderer.window_exposure());
    let mut out = Vec::with_capacity(near.len());
    let mut pictures = Vec::with_capacity(near.len());
    for (_, i) in near {
        let q = &screens.quads[i];
        let id = number(&q.id);
        if let Some(s) = screens.surfaces.get(q.surface) {
            pictures.push((id, s.view()));
        }
        let Some(mean) = renderer.screen_light.mean(id) else { continue };
        let g = &q.geom;
        out.extend(screen_light::lamp(g.origin + (g.u_axis + g.v_axis) * 0.5, g.normal, (g.u_axis.length() * 0.5, g.v_axis.length() * 0.5), mean, white * q.brightness, tuning.reach_m));
    }
    renderer.ask_screen_light(&pictures);
    out
}
