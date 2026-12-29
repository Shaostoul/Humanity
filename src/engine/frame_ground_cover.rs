//! WET GROUND AND LYING SNOW where the player stands (2026-12-22, docs/design/open-sky.md): the sums are
//! humanity_systems::ground_cover's, over game time and in the air at the player; the camera carries the
//! answer to the shader (assets/shaders/pbr/84-ground-cover.wgsl). For the picture only: not saved, never
//! sent. Someone who arrives finds ground that has been under the weather there for a while.

use crate::engine::frame_prelude::*;
use humanity_systems::weather::Weather;
use humanity_systems::ground_cover::{CoverTuning, Drying, GroundCover};

/// The numbers' file.
pub(crate) const FILE: &str = "weather/ground_cover.ron";
/// Farther than this from where it was worked out, the ground is another place's.
const SAME_PLACE_M: f64 = 20_000.0;

/// What lies on the ground, where that is, and when it was last worked out.
#[derive(Default)]
pub(crate) struct GroundNow {
    tuning: Option<CoverTuning>,
    cover: GroundCover,
    at: Option<(String, glam::DVec3)>,
    game_s: f64,
    /// Showcase pin `ground`: wet, hollows, snow in metres, rain now.
    pub(crate) pin: Option<[f32; 4]>,
    /// The snow that lies for weeks, and how deep of it where the player stands, metres.
    pub(crate) caps: crate::engine::lasting_snow::Caps,
    pub(crate) lasting_m: f32,
}

impl GroundNow {
    /// Read the file again at the next frame (a save to it, engine/hot_reload_gates.rs).
    pub(crate) fn reread(&mut self) {
        self.tuning = None;
    }
}

/// The Sun's heat on level ground, W a square metre: a clear sky's, less what the clouds hold back.
fn sun_heat(up_to_sun: f32, cloud_share: f32) -> f32 {
    1000.0 * up_to_sun.max(0.0) * (1.0 - 0.75 * cloud_share)
}

/// Works out this frame's ground and hands it to the camera. `up_to_sun`: how high the Sun stands (its
/// direction along straight up).
pub(crate) fn run(state: &mut EngineState, up_to_sun: f32) {
    crate::engine::lasting_snow::run(state);
    let place = state.frame_lock_body.clone().filter(|_| state.gui_state.world.surface_altitude_m.is_some());
    let seen = state.data_store.get::<std::sync::Mutex<Weather>>("weather").and_then(|m| m.lock().ok()).map(|w| {
        let air = Drying {
            temp_c: w.temperature_at_player,
            humidity: w.humidity,
            pressure_kpa: w.pressure_kpa_at_player,
            wind_mps: w.wind_speed_at_player(),
            sun_w_m2: sun_heat(up_to_sun, w.cloud_share()),
        };
        (w.falling_at_player(), air)
    });
    let (Some(body), Some((falling, air))) = (place, seen) else {
        (state.ground_now.at, state.ground_now.lasting_m) = (None, 0.0);
        state.camera.cover = [[0.0; 4]; 3];
        return;
    };
    let game_s = humanity_systems::time::elapsed_now(&state.data_store);
    let anchor = state.frame_lock_anchor;
    let radius_m = state.planet_defs.get(&body).map_or(0.0, |d| d.radius);
    // The turn from the render frame into the planet's own.
    let turn = crate::engine::planet_build::frame_body_rot(state).inverse();
    let now = &mut state.ground_now;
    let t = now.tuning.get_or_insert_with(|| {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| {
            CoverTuning::from_ron(std::str::from_utf8(b).map_err(|e| e.to_string())?)
        })
        .expect("the built-in ground_cover.ron reads (a test reads it)")
    });
    let same = now.at.as_ref().is_some_and(|(b, at)| *b == body && at.distance(anchor) < SAME_PLACE_M);
    now.cover = if same {
        now.cover.after(t, falling, air, ((game_s - now.game_s) / 3600.0) as f32)
    } else {
        GroundCover::found(t, falling)
    };
    if !same {
        now.at = Some((body, anchor));
    }
    let body = now.at.as_ref().map_or("", |(b, _)| b);
    now.game_s = game_s;
    let [wet, hollows, snow_m] = now.cover.drawn(t);
    let row = now.pin.unwrap_or([wet, hollows, snow_m, falling.rain]);
    // The eye in the planet's own frame, every 64 m the same.
    let m = |v: f64| v.rem_euclid(64.0) as f32;
    now.lasting_m = now.caps.depth_m(body, anchor.normalize_or_zero(), anchor.length() - radius_m);
    let on = if row[..3].iter().any(|v| *v > 0.0) || now.caps.has(body) { 1.0 } else { 0.0 };
    state.camera.cover = [row, [m(anchor.x), m(anchor.y), m(anchor.z), on], [turn.x as f32, turn.y as f32, turn.z as f32, turn.w as f32]];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_dries_by_day_and_clouds_hold_it_back() {
        assert_eq!(sun_heat(-0.3, 0.0), 0.0);
        assert_eq!(sun_heat(1.0, 0.0), 1000.0);
        assert_eq!(sun_heat(1.0, 1.0), 250.0);
    }
}
