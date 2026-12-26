//! The orbital home station's frame stage (the file-size split, step 1, 2026-11-14), moved out of
//! `window_event` in src/lib.rs as it was: the station card's attitude edits, the station's orbit
//! propagated on the game clock with its nadir-pointing attitude, and the ride that carries the
//! player and the home with it.

use crate::engine::frame_prelude::*;

/// Moves the home station along its orbit for this frame.
pub(crate) fn run(state: &mut EngineState) {
    // -- Orbital home station (v0.881; put on the GAME clock and
    // given an attitude v0.1225) --
    //
    // Operator, 2026-08-26: "it's turning the planet but, I can't
    // get it to affect the homestead locked in orbit with the Earth.
    // It seems like I may need to add a control to the mothership to
    // actually change its orientation to also change that of the
    // lighting." Exactly right, and there were two faults under it.
    //
    // 1. The orbit was phased off SystemTime::now() - the real-world
    //    wall clock - while everything else in the sim runs on the
    //    game clock. So the time-of-day slider could not move the
    //    station even in principle.
    // 2. The station had no ORIENTATION at all, just a position
    //    vector. That is the one that actually froze the light:
    //    orbital position cannot change lighting, because the sun is
    //    1 AU away and a full geosynchronous circle moves the sun
    //    direction by 0.03 degrees. A hull only gets a day if it
    //    TURNS.
    //
    // Now: elements from data/stations/home.ron, propagated against
    // GameTime::elapsed_seconds, with a nadir-pointing (LVLH)
    // attitude that rotates once per orbit - which is how real
    // crewed stations fly and what sweeps the sun across the deck.
    // The plate of the ring's floor the camera's numbers are on, from here to the frame's end.
    crate::engine::eye_plate::step(state);
    {
        use humanity_ship::station::{orbit, ride};
        // The F11 station card writes attitude here. Applied before
        // propagation so a change takes effect on the same frame it is
        // made - dragging a trim slider should move the light now, not
        // next frame.
        if state.gui_state.world.station_attitude_dirty {
            let (y, pi, r) = (
                state.gui_state.world.station_yaw_deg as f64,
                state.gui_state.world.station_pitch_deg as f64,
                state.gui_state.world.station_roll_deg as f64,
            );
            state.station_def.attitude = if state.gui_state.world.station_nadir {
                orbit::AttitudeMode::Lvlh {
                    yaw_deg: y,
                    pitch_deg: pi,
                    roll_deg: r,
                }
            } else {
                orbit::AttitudeMode::Inertial {
                    yaw_deg: y,
                    pitch_deg: pi,
                    roll_deg: r,
                }
            };
            state.gui_state.world.station_attitude_dirty = false;
        }
        let (game_elapsed, game_day_s) = state
            .data_store
            .get::<std::sync::Mutex<humanity_systems::time::GameTime>>(
                "game_time",
            )
            .and_then(|m| m.lock().ok().map(|g| (g.elapsed_seconds, g.seconds_per_day())))
            .unwrap_or((0.0, humanity_systems::time::EARTH_DAY_S));
        // The parent rotation period is the SOLAR day, not the
        // sidereal one, because this engine defines a planet's spin
        // relative to the sun (planet_spin_from_time is
        // sun_azimuth + (hour - 12) * TAU / 24). Synchronous here
        // therefore means synchronous with the day/night cycle the
        // player actually sees. Using 86164 would drift the home a
        // quarter degree of longitude per game day.
        // Re-phased by the sun's azimuth so a synchronous home
        // hangs over its own longitude on every date (BUG-090).
        let (new_pos, vel) = orbit::propagate(
            &orbit::over_its_longitude(
                &state.station_def.orbit,
                crate::engine::frame_lock::sun_azimuth(state),
            ),
            orbit::MU_EARTH,
            orbit::REAL_SECONDS_PER_DAY,
            orbit::sim_seconds(game_elapsed, game_day_s),
            game_day_s,
        );
        let prev_rot = state.station_world_rot;
        let prev_pos = state.station_world_pos;
        let new_rot =
            orbit::attitude(&state.station_def.attitude, new_pos, vel);
        // From here on the eye's own plate, laid flat (engine/eye_plate.rs).
        let (new_pos, new_rot) = crate::engine::eye_plate::of_station(state, new_pos, new_rot);
        state.station_world_pos = new_pos;
        state.station_world_rot = new_rot;

        // -- The ride (2026-12-18; humanity_ship::station::ride, docs/design/world-frames-and-
        // coordinates.md section 2.2a) --
        //
        // Operator, 2026-12-18: "When I use dev flight and move barely far enough away from the
        // ship to see the whole old small ship, it suddenly flies away from me, then I can never
        // get close enough to lock back into flow with the station." Leaving the ship's box used
        // to let go of the station on the spot: the camera stopped dead in the Earth frame while
        // the ship flew on at its orbital speed, and boarding again needed the camera inside a box
        // that moved tens of metres a frame. Now the ship's own frame reaches past its hull
        // (`station_def.local_frame`): out there you still RIDE (the render frame is the hull
        // frame, `ship_world_pos` the station) and only `aboard_station` (the hull's walls,
        // floors, gravity) ends, so the ship hangs where you left it and flying back in boards it.
        //
        // What the old comments here guarded still holds, inside the step:
        //  * RIDE BY ABSOLUTE POSE, never by adding deltas: one drag of the hour slider is up to a
        //    full orbit in a frame, and integrating that flings the player frame.
        //  * Leaving is measured in the ship's own frame (the camera's hull position against the
        //    reach), so the slider and a hitchy frame, which move the station and never the
        //    camera's place on it, cannot make anyone leave (the v0.881 bug).
        //  * A REAL departure is still noticed: dev travel, the probe rig and bookmarks move
        //    ship_world_pos directly, and the step lets go when the origin is not where the ride
        //    left it, keeping the pose they wrote. Re-asserting the station there dragged the
        //    camera straight back for one build (blue-marble-12000km came back as empty starfield
        //    with the hull in the corner).
        //  * Every change of frame keeps the view: the camera's world position and its look are
        //    re-expressed in the new frame's axes. Riding, the render frame is the hull's body
        //    frame; off the ship it is world-aligned. No compensation is applied WHILE riding, on
        //    purpose: someone on a turning station turns with it and watches the stars sweep past.
        let bounds = crate::engine::zone_view::aboard_bounds(state);
        let reach = state.station_def.local_frame.reach(bounds);
        // The look in render space: the yaw and pitch's own direction, or the planet's tangent
        // basis while surface mode holds the camera.
        let look = if state.camera.surface_mode {
            state.camera.forward().as_dvec3()
        } else {
            humanity_core::dev_travel::look_dir(state.camera.yaw, state.camera.pitch)
        };
        let sim_t = state.clock.sim_epoch_s; // the frame's clock (frame_sim::FrameClock)
        // A hand-over parks the camera where every teleport does: just above the home's hull in
        // the outer frame's numbers (frame_bridges.rs, the bookmark restore), off its rooms.
        let hull_top = state.homestead_bounds.map(|(_, mx)| mx.y).unwrap_or(20.0);
        let rest = glam::DVec3::new(0.0, f64::from(hull_top) + 30.0, 0.0);
        let rode = ride::step(
            &ride::RideIn {
                riding: state.station_ride,
                aboard: state.aboard_station,
                spawn_snap: state.station_spawn_snap,
                origin: state.ship_world_pos,
                station_then: prev_pos,
                rot_then: prev_rot,
                station: new_pos,
                rot: new_rot,
                camera: state.camera.position.as_dvec3(),
                look,
                rest,
                bounds,
                reach,
            },
            &|world| crate::engine::frame_lock::in_surface_band(world, sim_t),
        );
        state.station_spawn_snap = false;
        state.ship_world_pos = rode.origin;
        state.camera.position = rode.camera.as_vec3();
        state.station_ride = rode.riding;
        state.aboard_station = rode.aboard;
        if let Some(l) = rode.look {
            // The basis changed under the camera: hold the look. A planet's tangent basis is
            // dropped first (joining the ship's frame from a planet's upper band), so the yaw and
            // pitch are written in plain render axes.
            state.camera.clear_surface();
            state.camera.set_tilt(glam::Quat::IDENTITY);
            let (yaw, pitch) = humanity_core::dev_travel::look_angles(l);
            state.camera.yaw = yaw;
            state.camera.pitch = pitch;
            // A rig's camera park holds its numbers after the walk (frame_probe_hold.rs): they
            // were re-expressed in the new frame, so the hold moves with them, or it would write
            // the old frame's numbers back and jump the camera (the 2026-12-18 review).
            if let Some((pos, _)) = state.probe_hold.as_mut() {
                *pos = state.camera.position;
            }
        }
        match rode.change {
            ride::Change::Joined => {
                // Drop any planet frame-lock on the way in (v0.1225). In the ship's frame we are
                // not standing on a surface, and the lock's auto-switch is gated off while riding,
                // so a lock that survives joining stays engaged forever and fights the ride for
                // ownership of ship_world_pos.
                state.frame_lock_body = None;
                state.frame_lock_anchor = glam::DVec3::ZERO;
                if rode.aboard {
                    home_again(state);
                } else {
                    state.gui_state.world_dev.cheat_travel_away = true;
                }
            }
            // Out of the hull, or out of the ship's frame altogether: Dev travel's Return home is
            // offered (it lands you aboard, engine/frame_bridges.rs), and the camera is no longer
            // in the hull for anything that joins the shared world (home_plot::aboard).
            ride::Change::LeftHull | ride::Change::Released | ride::Change::ToSurface => {
                state.gui_state.world_dev.cheat_travel_away = true;
            }
            // Back in the hull under your own power: home.
            ride::Change::EnteredHull => home_again(state),
            ride::Change::None | ride::Change::Snapped | ride::Change::Relocated => {}
        }
        if rode.change != ride::Change::None {
            // Where the camera is in the ship's metres, measured as the reach measures it, so the
            // log says how far out a change happened and where the frame ends.
            let on_ship = if rode.riding {
                rode.camera
            } else {
                new_rot.inverse() * (rode.origin + rode.camera - new_pos)
            };
            log::info!(
                "[Ride] {:?}: riding {}, aboard {}; {:.0} m from the ship's middle (its frame reaches {:.0} m, lets go at {:.0} m)",
                rode.change,
                rode.riding,
                rode.aboard,
                reach.distance(on_ship),
                reach.join_m,
                reach.release_m
            );
        }

        // One-line orbit summary for the F11 card. Recomputed each
        // frame but only formatted when the panel is open, since it
        // allocates a String.
        if state.gui_state.world.show_weather_panel {
            let alt_km = (new_pos.length() - 6.371e6) / 1000.0;
            let period_s = orbit::period_from_axis(
                new_pos.length().max(1.0),
                orbit::MU_EARTH,
            );
            // Expressed in GAME hours, which is what the slider above
            // speaks. The physical period means little to the player;
            // "one sunrise per game day" is the useful fact.
            let period_game_h = period_s
                / (orbit::REAL_SECONDS_PER_DAY / game_day_s)
                / humanity_systems::time::SECONDS_PER_HOUR;
            state.gui_state.world.station_readout = humanity_core::i18n::tf(
                "weather_panel.station_line",
                &[("station", &state.station_def.name), ("height", &format!("{alt_km:.0}")), ("hours", &format!("{period_game_h:.1}"))],
            );
        }

        let off = new_pos - state.ship_world_pos;
        state.station_off =
            Vec3::new(off.x as f32, off.y as f32, off.z as f32);
        // ...and its turn: the identity riding, the ship's attitude off its frame, so the ship seen
        // from past its reach stands as it flies (world frames 2.2a, rung 6; state::HomeFrame).
        state.home_rot = humanity_ship::station::home_render_rot(state.station_ride, state.station_world_rot).as_quat();
        // Target marker (v0.885): the station's render-space
        // position IS station_off (render origin = the ship
        // frame). Shown when tracked and out of the hull, at its
        // distance from the CAMERA: out in the ship's frame the
        // ship's origin is the render origin and the camera is
        // what moved away from it (2026-12-18).
        state.gui_state.world.target_markers.clear();
        let station_dist = (off - state.camera.position.as_dvec3()).length();
        if state.gui_state.prefs.settings.track_station && !state.aboard_station && station_dist > 1_000.0 {
            state.gui_state.world.target_markers.push((
                state.station_def.name.clone(),
                state.station_off,
                station_dist,
            ));
        }
        crate::engine::map_feed::publish(state, vel); // Maps: where you are, this frame's pose (engine/map_feed.rs)
    }

    // The sky goes round whoever rides a turning ring, so anti-aliasing is told how far (renderer/taa.rs).
    let (riding, rot) = (state.station_ride, state.station_world_rot);
    if let Some(gpu) = state.gpu.as_mut().filter(|_| riding) {
        gpu.renderer.taa_note_body(glam::DVec3::ZERO, humanity_ship::station::hull_frame_rot(true, rot));
    }

    // A station camera park reports only now, after the block above
    // has ridden the camera through the clock change it asked for
    // (BUG-132): its camera_done is a reading, not an echo.
    crate::engine::ipc::advance_station_park(state);

}

/// Back in the hull, by your own flight or a join straight into it: the Dev trip and the pose it
/// saved for Return home are over, and the camera is in the hull again for the shared world
/// (`home_plot::aboard`).
///
/// A trip that stepped out of the shared world keeps Return home offered: it is the in-world way
/// back in (engine/frame_bridges.rs), and from inside the hull it only ends the trip, leaving you
/// where you are. Hiding it here left the session solo until a relaunch (the 2026-12-18 review).
fn home_again(state: &mut EngineState) {
    if state.cheat_travel_stepped_out {
        return;
    }
    state.gui_state.world_dev.cheat_travel_away = false;
    state.cheat_travel_home = None;
}

/// Save where you are for Dev travel's Return home, once a trip, and only from inside the hull:
/// riding and aboard, the camera's numbers are ship metres, which is what Return home puts back
/// (`ride::home_landing`). A pose taken anywhere else is in another frame's axes, or out beside the
/// ship, and read as ship metres it could land you at the wrong place in the hull, so none is saved
/// and Return home lands at the home's arrival point (2026-12-18). Every departure calls this: a
/// teleport, a body or station park, a bookmark jump, the fast flight.
pub(crate) fn save_home_pose(state: &mut EngineState) {
    if state.cheat_travel_home.is_none() && state.station_ride && state.aboard_station {
        state.cheat_travel_home =
            Some((state.ship_world_pos, state.camera.position, state.camera.yaw, state.camera.pitch));
    }
}

/// The camera's world position, Earth-centred metres: the render origin plus the camera's render
/// position turned out of the hull frame while riding (render space IS the hull frame then, so the
/// camera's numbers are hull axes, never world axes). After the station block it is exact for this
/// frame; the fast flight's approach governor reads it (frame_house_power.rs).
pub(crate) fn camera_world(state: &EngineState) -> glam::DVec3 {
    state.ship_world_pos
        + humanity_ship::station::render_to_world_rot(state.station_ride, state.station_world_rot)
            * state.camera.position.as_dvec3()
}
