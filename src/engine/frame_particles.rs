//! Ambient particles (the file-size split, step 1, 2026-11-14), moved out of `window_event` in
//! src/lib.rs: leaves among trees, dust, dive bubbles, rain and snow. What falls on a planet is in the
//! ground's own frame (engine/effects.rs), motes in space in render space. Drawing, so it runs after the
//! simulation's step (the headless sim runner, increment 4: the probe hold that shared this file
//! is frame_probe_hold.rs, a step stage).

use crate::engine::frame_prelude::*;
use crate::renderer::particles::{ParticleSystem, Space};

/// An ambient effect as it is this frame: where, which way is up there, the way it goes (its row's own
/// when None) and how many times its row's rate.
struct Here {
    at: Vec3,
    space: Space,
    up: Vec3,
    way: Option<Vec3>,
    rate: f32,
}

/// Keep the one emitter of an ambient effect (found by its name) where it is wanted, or let it run out.
fn ambient(particles: &mut ParticleSystem, name: &str, here: Option<Here>) {
    let Some(h) = here else {
        if let Some(e) = particles.emitter_by_type_mut(name) {
            e.active = false;
        }
        return;
    };
    let e = match particles.emitters.iter().position(|e| e.id() == 0 && e.emitter_type == name) {
        Some(i) => &mut particles.emitters[i],
        None => particles.spawn(name, h.at),
    };
    e.active = true;
    (e.position, e.space, e.up, e.dir_override, e.rate_scale) = (h.at, h.space, h.up, h.way, h.rate);
    e.turn = Quat::from_rotation_arc(Vec3::Y, h.up);
}

/// What a sandstorm is made of (data/particles.ron), how far upwind of the eyes each comes from and how high over them, metres: the grains
/// that race past, the low clouds of dust that roll along the ground, and the great dark banks of it that go by overhead.
const SAND: [(&str, f32, f32); 3] = [("blowing_sand", 13.0, 0.0), ("rolling_dust", 20.0, -0.9), ("dust_bank", 42.0, 7.0)];
/// Higher over the ground than this there is only the dust in the air, metres.
const SAND_UP_TO_M: f32 = 300.0;

/// The way a sandstorm blows over ground whose up is `up`, level, and how hard, times its rows' own; None in any other weather.
fn sand_blows(w: &Weather, up: Vec3) -> Option<(Vec3, f32)> {
    let way = Vec3::new(w.wind_direction.x, w.wind_direction.y, w.wind_direction.z);
    let level = (way - up * way.dot(up)).normalize_or(up.any_orthonormal_vector());
    (w.condition == humanity_systems::weather::WeatherCondition::Sandstorm).then_some((level, 0.3 + 0.7 * w.intensity))
}

/// Runs this frame's ambient particles.
pub(crate) fn run(state: &mut EngineState) {
    // Nothing to do before the world's renderer is built (a pages-only start, engine/renderer_slot.rs): the particles are drawn only in the world.
    if !crate::engine::world_prep::drawn(state) { // or before the world is entered (world_prep.rs)
        return;
    }
    let dt = state.clock.dt;
    humanity_core::frame_costs::span("cpu.span.particles");
    // ── Ambient particles (v0.966): leaves among trees, dust
    // in the void ── tick + emitter management. Particles
    // live in RENDER space, so each frame they ride the
    // floating-origin rebase (shift by -delta ship pos); an
    // FTL-scale jump just clears them.
    {
        let delta = state.prev_ship_world_pos - state.ship_world_pos;
        let d32 = Vec3::new(delta.x as f32, delta.y as f32, delta.z as f32);
        if d32.length() > 2000.0 {
            state.particle_system.clear(Space::Render);
            state.effects.player.leave(Space::Render);
        } else if d32.length_squared() > 0.0 {
            state.particle_system.shift(Space::Render, d32);
            state.effects.player.shift(Space::Render, d32);
        }
        state.prev_ship_world_pos = state.ship_world_pos;
        // The ground under the player, for what falls on it.
        let ground = crate::engine::effects::ground(state);
        // Leaves drift while standing among real trees.
        let leaves = ground.filter(|_| !state.near_trees.is_empty());
        ambient(&mut state.particle_system, "leaf_drift", leaves.map(|g| Here { at: g.eye + g.up * 6.0, space: Space::Ground, up: g.up, way: None, rate: 1.0 }));
        // Dive bubbles (v0.984): a rising trickle around the
        // submerged camera - the same manage-an-ambient-
        // emitter pattern as the leaves.
        let bubbles = ground.filter(|_| state.gui_state.world.underwater);
        let ahead = state.camera.forward() * 1.5;
        ambient(&mut state.particle_system, "dive_bubbles", bubbles.map(|g| Here { at: g.eye + g.turn * ahead, space: Space::Ground, up: g.up, way: None, rate: 1.0 }));
        // Space dust: a sparse world-anchored mote field ahead
        // of the camera so motion reads against black space.
        let want_dust =
            !state.camera.surface_mode && state.controller.fly_mode;
        // ── ONLY WHILE YOU FLY (operator, 2026-09-24) ──
        //
        // "The weird glittering effect I'm seeing even when I'm not
        // looking at the planet. Kind of like stars blinking but,
        // they end up phasing out entirely and some times are very
        // wide compared to the other stars ... they also seem to
        // drift around a bit before they fade out."
        //
        // That was this field. It ran whenever he was in fly mode
        // in space, moving or not, and each mote lives 1.5-3.5 s and
        // fades out. Parked, that is motes popping in and fading at
        // random: twinkling, by definition. Close ones look wide,
        // parallax makes them drift. The field exists as a MOTION
        // reference, so it now answers to motion: nothing new spawns
        // while no movement key is held (the motes already alive
        // finish their fade), and nothing above about a kilometre a
        // second, where the camera crosses the 30 m field in a frame
        // or two and a mote can only be a one-frame flash. At his FTL
        // gear that is every frame.
        //
        // The COMMANDED speed, not a measured one, and deliberately:
        // below the co-rotate ceiling the camera is frame-locked to
        // the spinning planet, so a parked camera moves at hundreds
        // of m/s in absolute space (about 500 at 787 km). Measured
        // speed would have kept the dust on while he sat still. What
        // he perceives is his own thrust, which is this: the held
        // keys times the same speed both flight paths apply.
        let fly_intent = state.controller.fly_wish_dir(&state.camera);
        let cam_speed = if fly_intent.length_squared() > 0.0 {
            state.controller.speed * state.controller.fly_speed_mult.max(1.0)
        } else {
            0.0
        };
        const DUST_FAST_LO: f32 = 200.0; // m/s: above, a mote is a flash
        const DUST_FAST_HI: f32 = 1000.0;
        let fast = ((cam_speed - DUST_FAST_LO) / (DUST_FAST_HI - DUST_FAST_LO))
            .clamp(0.0, 1.0);
        let dust_rate = if cam_speed > 0.0 {
            1.0 - fast * fast * (3.0 - 2.0 * fast)
        } else {
            0.0
        };
        let dust_pos = state.camera.seen_from() + state.camera.forward() * 12.0;
        ambient(&mut state.particle_system, "space_dust", want_dust.then_some(Here { at: dust_pos, space: Space::Render, up: Vec3::Y, way: None, rate: dust_rate }));
        // Precipitation (v0.1033): the HUD has said "Rain"
        // for months while the sky stayed dry - now the
        // weather sim drives a camera-following AREA
        // emitter. Condition picks rain vs snow, intensity
        // scales the per-instance spawn rate, and live wind
        // TILTS the fall direction (dir_override). Surface
        // mode only: ship interiors are not surface_mode,
        // so it cannot rain indoors today; a real
        // roof/interior signal joins when planet buildings
        // become enterable.
        let (want_rain, want_snow, precip_rate, precip_dir, event_id) = {
            let w = state
                .data_store
                .get::<std::sync::Mutex<Weather>>("weather")
                .and_then(|m| m.lock().ok())
                .map(|w| {
                    (
                        (w.condition, w.falling_at_player()),
                        w.intensity,
                        w.wind_speed,
                        w.wind_direction,
                        w.event_id.clone(),
                    )
                });
            match w {
                // ALTITUDE GATE (v0.1064, operator: "The rain
                // actually persists up into outer space, we need
                // to fix that"). surface_mode stays true while
                // flying away from a planet, so the emitters
                // followed the camera all the way out. Rain and
                // snow live under the cloud deck; above a few km
                // there is nothing to fall past you.
                Some(((cond, fall), inten, wind, wdir, ev))
                    if state.camera.surface_mode
                        // map_or(false, ..), NOT unwrap_or(0.0):
                        // the altitude readout is None whenever no
                        // surface is frame-locked (reset each frame
                        // at the FTL/fly branch), and defaulting
                        // None to 0 m meant "no data = standing on
                        // the ground", so the gate PASSED in orbit
                        // and snow followed the camera into space.
                        // v0.1064 closed this for low flight; the
                        // None hole reopened it from FTL (operator,
                        // 2026-07-31: "The snow is in space
                        // again."). No reading = no precipitation.
                        && state
                            .gui_state
                            .world.surface_altitude_m
                            .map_or(false, |a| a < 4000.0) =>
                {
                    use humanity_systems::weather::WeatherCondition as WC;
                    // Rain or snow: the air at the player decides (systems::precipitation).
                    let (r, s) = fall.emitters();
                    let storm_boost =
                        if matches!(cond, WC::Storm) { 1.6 } else { 1.0 };
                    let up = state.camera.up;
                    let wd = Vec3::new(wdir.x, wdir.y, wdir.z);
                    // Wind tilt: horizontal component only,
                    // capped so a storm slants hard but
                    // never goes sideways.
                    let horiz = (wd - up * wd.dot(up)).normalize_or_zero();
                    let tilt = (wind * 0.045).min(0.7);
                    let dir = (-up + horiz * tilt).normalize_or_zero();
                    // PRECIPITATION DENSITY (v0.1060, operator:
                    // "the heavy rain isn't really heavy, kind
                    // of like a fairly light rain"). The old
                    // curve was (0.4 + 0.8 * intensity), so
                    // intensity 0.9 produced 1.12 against 0.72
                    // at 0.4 - a 1.6x span across the ENTIRE
                    // range, which is not a difference anyone
                    // could see. And it only moved the spawn
                    // rate, while the population ceiling stayed
                    // pinned at the RON cap, so past a point a
                    // higher rate bought literally nothing.
                    // Now: a 20x span, times the operator's own
                    // density slider, and an effect asks the pool
                    // for room for as many as its rate keeps in
                    // the air (Emitter::room), so there is no
                    // ceiling of its own to hit.
                    let dens = state
                        .gui_state
                        .prefs.settings
                        .precip_density
                        .clamp(0.1, 100.0);
                    (
                        r,
                        s,
                        (0.25 + 5.0 * inten) * storm_boost * dens,
                        dir,
                        ev,
                    )
                }
                _ => (false, false, 0.0, -state.camera.up, String::new()),
            }
        };
        // Union in the active extreme event's emitters
        // (v0.1035): a thunderstorm keeps its rain, a
        // tornado adds dust, a meteor shower adds sparks -
        // and every OTHER event emitter is enumerated so
        // an ended event's particles deactivate cleanly.
        let mut manage: Vec<(String, bool)> =
            vec![("rain".into(), want_rain), ("snow".into(), want_snow)];
        if let Some(reg) = state
            .data_store
            .get::<humanity_systems::weather_events::WeatherEventRegistry>(
                "weather_event_registry",
            )
        {
            for ev in &reg.events {
                let on = !event_id.is_empty() && ev.id == event_id;
                for em in &ev.emitters {
                    match manage.iter_mut().find(|(t, _)| t == em) {
                        Some(slot) => slot.1 = slot.1 || on,
                        None => manage.push((em.clone(), on)),
                    }
                }
            }
        }
        for (ty, want) in &manage {
            let falls = ground.filter(|_| *want).map(|g| Here { at: g.eye + g.up * 13.0, space: Space::Ground, up: g.up, way: Some(g.turn * precip_dir), rate: precip_rate });
            ambient(&mut state.particle_system, ty, falls);
        }
        // Who stands on the town square's map, and what they hold down (engine/floor_map.rs).
        crate::engine::floor_map::tick(state, dt);
        crate::engine::home_pillar::tick(state, dt);
        // A sandstorm blows past instead of falling (2026-12-26: until then it was a brown fog and nothing moved in it).
        let low = state.camera.surface_mode && state.gui_state.world.surface_altitude_m.is_some_and(|a| a < SAND_UP_TO_M);
        let sand = state.data_store.get::<std::sync::Mutex<Weather>>("weather").and_then(|m| m.lock().ok()).filter(|_| low).and_then(|w| sand_blows(&w, state.camera.up));
        for (name, upwind_m, over_m) in SAND {
            let blown = ground.as_ref().zip(sand).map(|(g, (way, how_hard))| {
                let way = g.turn * way;
                Here { at: g.eye - way * upwind_m + g.up * over_m, space: Space::Ground, up: g.up, way: Some(way), rate: how_hard }
            });
            ambient(&mut state.particle_system, name, blown);
        }
        // The effects row along the first street, in Developer mode (engine/effects_row.rs).
        crate::engine::effects_row::frame(state, dt);
        crate::engine::cloud_panel::frame(state, dt);
        // Every effect file being played, and what in the game starts one (engine/effects.rs).
        crate::engine::effects::frame(state, dt, ground);
        // A storm's lightning, which asks the same flash guard (engine/lightning.rs).
        crate::engine::lightning::frame(state, dt);
        let level = crate::renderer::effect_levels::level(&state.gui_state.prefs.settings.effects);
        state.particle_system.amount = crate::renderer::particles::Amount(level.amount);
        state.particle_system.tick(dt);
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_systems::weather::WeatherCondition;

    /// A SANDSTORM HAS SAND IN IT: it blows along the ground with the wind, harder in a hard storm, and no other weather brings any; and
    /// what it is made of are rows of data/particles.ron that go faster than a person runs.
    ///
    /// Seen red (2026-12-26) with the sand given to a thunderstorm instead: "a sandstorm"
    /// Seen red (run 52051958193) with the sand as light as before: "blowing_sand has the color of the air: 0.72 0.55 0.34"
    #[test]
    fn a_sandstorm_blows_its_sand_along_the_ground() {
        let up = Vec3::new(0.0, 0.6, 0.8);
        let mut w = Weather { condition: WeatherCondition::Sandstorm, intensity: 1.0, wind_direction: Vec3::new(1.0, 0.5, 0.0), ..Default::default() };
        let (way, hard) = sand_blows(&w, up).expect("a sandstorm");
        assert!(way.dot(up).abs() < 1e-5 && way.x > 0.8 && (way.length() - 1.0).abs() < 1e-5, "{way}");
        w.intensity = 0.0;
        assert!(sand_blows(&w, up).expect("a light one").1 < 0.5 * hard);
        for c in [WeatherCondition::Clear, WeatherCondition::Storm, WeatherCondition::Fog] {
            w.condition = c;
            assert_eq!(sand_blows(&w, up), None);
        }
        let mut rows = ParticleSystem::new();
        rows.defs.load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        for (name, ..) in SAND {
            let row = rows.def(name).unwrap_or_else(|| panic!("no row {name}"));
            assert!(row.speed_min > 6.0 && row.spread_angle_deg < 20.0, "{name} goes at {} m/s", row.speed_min);
            // And it can be seen: a good deal darker than the storm's air (`frame_sky_light.rs`). In its own color it was a flat wall.
            let [r, g, b, _] = row.color[1];
            assert!(r + g + b < 0.7 * (0.62 + 0.46 + 0.28), "{name} has the color of the air: {r} {g} {b}");
        }
    }
}
