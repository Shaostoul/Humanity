//! Publishing the environment (the file-size split, step 1, 2026-11-14), moved out of
//! `window_event` in src/lib.rs as it was: the sea's waves (engine/sea.rs) and the ocean disaster pin.

use crate::engine::frame_prelude::*;

/// Publishes the ocean's state for this frame.
pub(crate) fn run(state: &mut EngineState) {
    // Nothing to do before the world's renderer is built (a pages-only start, engine/renderer_slot.rs): the ocean's upkeep and its pin are the world's.
    if !crate::engine::world_prep::drawn(state) { // or before the world is entered (world_prep.rs)
        return;
    }
    humanity_core::frame_costs::span("cpu.span.env_publish");
    crate::engine::sea::run(state);

    // Ocean disaster event pin (ABYSSAL adoption rung 2,
    // v0.1239): consume the showcase {"ocean_event":...}
    // request, build the pinned event in planet-model
    // coordinates (spin-fixed, the water vertex frame), and
    // feed the camera uniform rows + the live crest channel.
    // The rung-3 lifecycle will drive the same slot from
    // data/weather/events.ron.
    if let Some((req, bearing, dist_m)) = state.ocean_event_pin_request.take() {
        if req == "off" || req == "auto" {
            state.ocean_event_pin = None;
            log::info!("[OceanEvent] pin cleared");
        } else if state.frame_lock_body.is_some() {
            let anchor = state.frame_lock_anchor;
            // At the requested bearing + distance (defaults
            // west of the player, 900 m, matching the west-looking
            // ocean vantages): deterministic for the probe rig,
            // the operator.
            let core = humanity_systems::weather_events::place_event_core(
                anchor, bearing, dist_m,
            );
            let frame =
                humanity_terrain::ocean_events::OceanEventFrame::at(core);
            // The soliton's travel direction points from the
            // event toward the player, so its wall faces the
            // camera.
            let toward = frame.project(anchor);
            match humanity_terrain::ocean_events::dev_pin_events(&req, toward) {
                Some(events) => {
                    state.ocean_event_pin = Some(
                        humanity_terrain::ocean_events::PinnedOceanEvents {
                            events,
                            frame,
                        },
                    );
                    log::info!(
                        "[OceanEvent] pinned '{req}' {dist_m:.0} m from player"
                    );
                }
                None => log::warn!("[OceanEvent] unknown kind '{req}'"),
            }
        } else {
            log::warn!("[OceanEvent] pin '{req}' ignored: not on a body");
        }
    }
    match state.ocean_event_pin.as_ref() {
        Some(pin) => {
            gpu!(state).renderer.ocean_event_rows = pin.to_camera_rows();
            // Fold the event into the live crest channel so
            // the shoal fade and the backstop drop widen with
            // it (drawn == sampled: the buoyancy twin shoals
            // with the same value).
            gpu!(state).renderer.sea_crest_m = gpu!(state)
                .renderer
                .sea_crest_m
                .max(pin.max_abs_height_m() as f32);
        }
        None => gpu!(state).renderer.ocean_event_rows = [[0.0; 4]; 14],
    }

}
