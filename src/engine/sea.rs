//! THE SEA'S WAVES in the running game (2026-12-23; docs/design/sea-waves.md): which wind the sea near the eye stands
//! under, the frame's order to the graphics card, and the same water's height for what floats. The numbers are
//! `humanity_terrain::sea_waves`'s, the drawing is src/renderer/sea_waves.rs's.

use crate::engine::frame_prelude::*;
use humanity_terrain::sea_waves::{Look, SeaWaves};

/// How far above the sea its waves are still worked out, metres: from higher up each is finer than a pixel.
const SEEN_FROM_M: f64 = 40_000.0;

/// The eye in the frame of a planet with a sea it is near, that planet's gravity and its random number.
fn near(state: &EngineState) -> Option<(glam::DVec3, f32, u64)> {
    let chosen = gpu_ref!(state).renderer.sea_water.pin.unwrap_or(state.gui_state.prefs.settings.real_waves);
    if !chosen || state.frame_lock_body.as_deref() != Some("earth") {
        return None;
    }
    state.ocean_mask.as_ref()?;
    let def = state.planet_defs.get("earth")?;
    let eye = state.frame_lock_anchor;
    ((eye.length() - def.radius).abs() < SEEN_FROM_M).then_some((eye, def.gravity, def.terrain_seed))
}

/// The sea takes this long to follow a wind that turns, seconds; a wind set by hand (the weather panel, a rig's pin)
/// is followed at once, near enough.
fn follows_in(state: &EngineState) -> f32 {
    if state.sea_state_override.is_some() || state.gui_state.world.weather_manual { 2.0 } else { 30.0 }
}

/// Stand the sea under this frame's wind and have it worked out.
pub(crate) fn run(state: &mut EngineState) {
    let Some((eye, gravity, seed)) = near(state) else {
        state.sea_waves = None;
        state.sea_turn = gpu!(state).renderer.work_out_sea(None);
        // The simple waves are a fixed sum, so their crest is too.
        gpu!(state).renderer.sea_crest_m = humanity_terrain::ocean_waves::MAX_WAVE_HEIGHT_M;
        return;
    };
    let step_s = state.clock.dt as f32;
    let wind = humanity_systems::weather::sea_wind(state.sea_state_override, state.gui_state.world.weather.as_ref().map(|w| w.wind_at_player));
    let after = state.sea_waves.is_some().then(|| (step_s, follows_in(state)));
    let clock = state.anim_clock_pin.map_or_else(|| state.start_time.elapsed().as_secs_f64(), f64::from);
    let sea = state.sea_waves.get_or_insert_with(|| SeaWaves::new(Look::read(), seed, eye, gravity));
    sea.blow(eye, wind, after, !humanity_core::reuse::enabled());
    sea.set_clock(clock);
    let crest = sea.crest_m();
    state.sea_turn = gpu!(state).renderer.work_out_sea(Some((&*sea, step_s)));
    // The shoal fade and the calm layer under the waves follow the sea that is drawn.
    gpu!(state).renderer.sea_crest_m = if state.sea_turn.is_some() { crest } else { humanity_terrain::ocean_waves::MAX_WAVE_HEIGHT_M };
}

/// The camera's rows for the waves that are drawn; zeros while the simple ones are.
pub(crate) fn rows(state: &EngineState) -> [[f32; 4]; 8] {
    match (&state.sea_waves, state.sea_turn) {
        (Some(sea), Some(turn)) => sea.rows(state.frame_lock_anchor, turn),
        _ => [[0.0; 4]; 8],
    }
}

/// How high the drawn sea stands above its calm level at `p` (the planet's frame, metres), where it is `depth_m` deep;
/// None while the simple waves are drawn.
pub(crate) fn height_at(state: &EngineState, p: glam::DVec3, depth_m: f32) -> Option<f32> {
    state.sea_turn?;
    Some(state.sea_waves.as_ref()?.height_at(p, depth_m))
}
