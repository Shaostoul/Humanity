//! The sun's light and shadows (the file-size split, step 1, 2026-11-14), moved out of
//! `window_event` in src/lib.rs (the solar system block, now `frame_sky`) as it was: the sun's
//! direction into the hull, the key light (or build mode's fixed light), the light released above the
//! air, the sky's bodies and disc for the dome, and the leading light (the Sun, or by night the Moon).

use crate::engine::frame_prelude::*;
use crate::renderer::atmo_luts::AirParams;

/// Straight up for what the scene pass draws beside an eye that stands on a planet or flies in its air
/// (`Camera::sky_up`); zero aboard, in space, and where no sky is drawn. Without it your own body took no
/// light from the sky, and at dusk it stood black on ground an adapted eye sees well.
pub(crate) fn sky_up_beside_the_eye(state: &EngineState) -> glam::Vec3 {
    let renderer = &gpu_ref!(state).renderer;
    let under = !state.aboard_station && renderer.sky_view_uniform.is_some() && crate::engine::frame_lock::above_air(state) <= 0.0;
    if under { glam::Vec3::from_array(renderer.aerial_up) } else { glam::Vec3::ZERO }
}

/// The air of the planet the camera stands on or flies over: its numbers, and how far the camera is from
/// the planet's centre (1 at the drawn shell's radius; 1.03 is the ground's inverse for Earth). None in
/// space, or over a world with no air.
fn camera_air(state: &EngineState) -> Option<(AirParams, f32)> {
    let def = state.planet_defs.get(state.frame_lock_body.as_deref()?)?;
    let (air, shell_m) = AirParams::of(def)?;
    Some((air, (state.frame_lock_anchor.length() / shell_m.max(1.0)) as f32))
}

/// Sets this frame's leading light and sky-body lights from where the sun, the moon and the drawn
/// bodies are.
pub(crate) fn run(state: &mut EngineState, sun_rel_earth_m: glam::DVec3, moon_rel_earth_m: glam::DVec3, body_draws: &[crate::renderer::key_lights::BodyDraw], disc_cands: &[crate::renderer::key_lights::DiscCandidate]) {
    humanity_core::frame_costs::span("cpu.span.sky_light");
    // HULL FRAME (v0.1225), site 2 of 3, and the one that actually
    // lights the deck. Note this cannot be replaced by "move the
    // station and let the direction follow": the sun is 1 AU away, so
    // a whole geosynchronous circle moves this vector by 0.03 degrees.
    // The change comes entirely from the hull TURNING under it.
    let sun_dir = humanity_ship::station::to_hull(
        state.station_ride,
        state.station_world_rot,
        (sun_rel_earth_m - state.ship_world_pos).normalize_or_zero(),
    )
    .normalize_or_zero();
    // GI master switch (v0.571): when OFF, zero the sun and the moon so only LOCAL placed
    // lights illuminate -- the operator's "turn off global illumination and still
    // see" test.
    let gi = state.gui_state.world_dev.gi_enabled;
    // ── THE SKY ABOVE THE CAMERA ── the inputs of the frame's sky (renderer/sky_view.rs): the
    // planet's air, how high the camera is in it, and where the Sun stands there.
    let air = camera_air(state);
    // Straight up where the camera is, in the world; zero off any planet.
    let up_world = crate::engine::planet_build::frame_body_rot(state) * state.frame_lock_anchor.normalize_or_zero();
    let mu_sun = up_world.dot(sun_dir) as f32;
    if let Some((a, cam_ratio)) = air {
        let cam_r = cam_ratio.clamp(a.rp, 1.0);
        gpu!(state).renderer.sky_view_uniform =
            Some(crate::renderer::sky_view::SkyViewUniform::new(&a, cam_r, mu_sun));
        // W1 (environment program): the water's
        // sky-mirror gate, the SAME retirement law the
        // atmosphere applies to this LUT toward orbit -
        // (1 - max(w_alt, w_far)). The far band takes the
        // camera's ratio before the clamp (FAR_R = 2.5
        // sits beyond it).
        let ss = |e0: f32, e1: f32, x: f32| {
            let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let w_far = ss(
            crate::renderer::atmosphere::NEAR_R,
            crate::renderer::atmosphere::FAR_R,
            cam_ratio,
        );
        let w_alt = ss(a.rp, 1.0, cam_r);
        gpu!(state).renderer.water_lut_gate =
            (1.0 - w_far.max(w_alt)).clamp(0.0, 1.0);
    } else {
        gpu!(state).renderer.sky_view_uniform = None;
        gpu!(state).renderer.water_lut_gate = 0.0;
    }

    // Sun transmittance tint (v0.915, research roadmap
    // item 1): direct sunlight dims AND reddens through
    // the atmosphere - blue extinguishes first, so a low
    // sun paints terrain, water, foam, and clouds in
    // sunset tones, and daylight stops being a fixed
    // white. Only when standing at a planet with an
    // atmosphere (key_lights::Standing::light_from).
    //
    // ── THE CAMERA'S SUN LETS GO ABOVE THE AIR (2026-10-21) ──
    // The tint here and the day factor below are the sun AT THE
    // CAMERA, shut after sunset there. From low orbit over the night
    // side that shut the whole frame body, the day side past the
    // terminator and its lit limb included, though nothing near the
    // camera is left that needs the gate: the ground, sea, clouds and
    // air each have their own terminator. Above the frame lock's
    // co-rotation ceiling (the air's top, 100 km for Earth) both ease
    // to the plain Sun (key_lights::camera_sun_release, release_tests), until nothing in sight is sunlit.
    //
    // How much of the Sun's disc is above the horizon where the camera stands (0 at night, 1 by day and off
    // every planet) dims every light the camera's Sun gives; until 2026-12-22 a ramp from 1 degree down to
    // 14 up did, on top of the air's own dimming, and a low Sun lit nothing.
    let stand = state.frame_lock_body.as_deref().and_then(|b| state.planet_defs.get(b)).map(|d| crate::renderer::key_lights::Standing {
        up: up_world,
        r: (state.frame_lock_anchor.length() / d.radius.max(1.0)) as f32,
        air: air.map(|(a, cam)| (a, cam.clamp(a.rp, 1.0))),
        release: crate::engine::frame_lock::above_air(state),
    });
    let (sun_tint, sun_day) = stand.map_or(([1.0; 3], 1.0), |s| s.light_from(mu_sun));
    // The Sun's disc glare (renderer/sun_disc.rs) takes the air on the WHOLE line of sight from where the
    // camera really is: from orbit that is the limb's air, which the lighting's radius, held to the shell
    // top, cannot see.
    gpu!(state).renderer.sun_air_los = air.map_or([1.0; 3], |(a, cam)| a.from_space(cam.max(a.rp), mu_sun));
    let sun_colour: [f32; 3] = std::array::from_fn(|c| crate::renderer::key_lights::SUN_RGB[c] * sun_tint[c]);
    // ── BY NIGHT THE MOON LEADS (2026-12-22, key_lights::leading_moon) ── once nothing in sight is sunlit
    // it takes the Sun's place in everything below, shadows and clouds and windows included.
    // Not under the construction editor's own sun (operator: a bad real sun angle can leave a build hard to
    // see with no way to fix it): that lights the scene alone, below, and the Sun's disc stays where it is.
    let construction_sun = state.gui_state.build.construction_active && state.gui_state.build.construction_sun_override;
    // The Characters screen is lit by its own lamps alone, whatever the ship's hour (engine/showroom_stage.rs).
    let on_stage = state.gui_state.build.showroom_active;
    // Between two stars neither the Sun nor the Moon lights the hull, the hubs or the discs; the build editor's own sun still does.
    let at_a_stop = crate::engine::zone_view::at_a_stop(state);
    let moon = stand.filter(|_| gi && !construction_sun && !on_stage && !at_a_stop).and_then(|s| {
        let to_moon = humanity_ship::station::to_hull(state.station_ride, state.station_world_rot, moon_rel_earth_m - state.ship_world_pos);
        crate::renderer::key_lights::leading_moon(&s, to_moon, sun_dir)
    });
    gpu!(state).renderer.set_true_sun(sun_dir.as_vec3(), moon);
    // The light of the planets' own pass: seen from inside a ring too, whose sunline is the ring's alone.
    let sky_light = match moon {
        Some(m) => (m.dir, m.rgb, m.intensity),
        None if at_a_stop => (sun_dir.as_vec3(), sun_colour, 0.0),
        None => (sun_dir.as_vec3(), sun_colour, crate::renderer::key_lights::CELESTIAL_SUN_I * sun_day),
    };
    gpu!(state).renderer.celestial_light = sky_light;
    // BUG-883: what flies beside the camera, a ship's hull and what stands on it, is dark in a planet's shadow. The planets' own pass keeps the
    // whole Sun: the thin lit edge of the planet that hides it is in sight from there.
    let beside = if stand.is_some() { 1.0 } else { crate::engine::frame_lock::sun_occlusion_factor(state) };
    let hull_light = (sky_light.0, sky_light.1, sky_light.2 * beside);
    // ── A BODY IN THE SKY TAKES ITS OWN SUN (2026-10-21) ──
    // The sun just built, and the day factor below, are the camera's:
    // shut after sunset, which is right for the ground and the near
    // scene and drew the Moon black at night. Every other body's
    // surface carries the Sun before any air, coloured by the air on
    // the camera's line of sight to it (renderer::key_lights).
    {
        let air = air.map(|(air, cam)| crate::renderer::key_lights::CameraAir {
            // The same camera radius as the sun's tint above.
            cam_r: cam.clamp(air.rp, 1.0),
            air,
            up: humanity_ship::station::to_hull(state.station_ride, state.station_world_rot, up_world),
        });
        for (m, p2) in crate::renderer::key_lights::sky_body_params(&body_draws, air.as_ref()) {
            gpu!(state).renderer.update_material_params2(m, p2);
        }
        // The body the camera's air lets show through by day (the Moon):
        // the dome takes its disc from here (30-atmosphere.wgsl).
        gpu!(state).renderer.sky_disc = crate::renderer::key_lights::sky_disc(&disc_cands);
    }
    // ── THE SUNLINE (ship generator rung 3, 2026-12-19) ──
    // Inside a ring of the world ship the floor faces the axis all the way round, so lit by the
    // Sun's one direction the far side overhead faced away and drew black. So there the key light is the ship's own: data/ship/sunline.ron at the
    // ship's own hour (`time::ship_hour`: the one a person reads aboard, wherever the camera is), from the ring's
    // axis, whichever side of the glass the camera is on (ring_shade::RingLights): each place takes the light of
    // where it stands. Its direction at the camera (the ring's up there) is the one the shadows and every
    // single-direction user take inside; the shader points it at each fragment's own up from the axis
    // rows (zone_view::ring_light). The construction editor's own sun still wins while it is on.
    let ring = if construction_sun || on_stage { None } else { crate::engine::zone_view::ring_light(state) };
    let lit = |strength: f32| if gi { strength } else { 0.0 };
    let own = ring.map(|r| (r.up_at_camera.to_array(), r.down.0, lit(r.down.1)));
    gpu!(state).renderer.ring_light = ring.zip(own).map_or_else(Default::default, |(r, own)| {
        crate::renderer::ring_shade::RingLights::new(&r.place, own, (hull_light.0.to_array(), hull_light.1, lit(hull_light.2)))
    });
    // What Earth sends back to the outside of the ship, which rides in the shade of its disc.
    let to_earth = humanity_ship::station::to_hull(state.station_ride, state.station_world_rot, -state.ship_world_pos);
    let earth = humanity_core::cosmos::find_body("earth").filter(|_| !at_a_stop);
    gpu!(state).renderer.planet_light = earth.filter(|_| gi && ring.is_some()).and_then(|e| crate::renderer::planet_light::PlanetLight::of(e, to_earth, sun_dir));
    // Its bars too far off to be drawn, from inside a ring or out (rung 3h).
    let lines = crate::engine::zone_view::ship_lines(state);
    gpu!(state).renderer.ship_lines = lines;
    // The shade on its deck, lit by the ground and the far side (rung 3f, renderer/ring_shade.rs),
    // with the lighting switched off as the sunline is.
    let eye = state.camera.effective_position();
    // Nothing of the ground is measured round an eye that stands on no deck.
    let inside = ring.filter(|r| r.inside);
    let ground = inside.filter(|_| gi).and_then(|r| crate::engine::far_plots::ground_squares(&mut state.zone_view.far, r.at, eye));
    gpu!(state).renderer.ring_shade = ring.filter(|_| gi).map(|r| r.shade);
    gpu!(state).renderer.ring_ground = ground;
    gpu!(state).renderer.street_lamps = ring.filter(|_| gi).map_or([[0.0; 4]; 8], |r| r.lamps);
    state.zone_view.lamps_lit = ring.map_or(0.0, |r| r.lamps_lit);
    // On a world's ground: which way is up there and how high the camera is, for how much of the sky each
    // place sees (renderer/open_sky.rs).
    let height = state.gui_state.world.surface_altitude_m.filter(|_| gi && inside.is_none() && state.frame_lock_body.is_some());
    gpu!(state).renderer.open_ground = height.map(|eye_m| crate::renderer::open_sky::OpenGround {
        up: humanity_ship::station::to_hull(state.station_ride, state.station_world_rot, up_world).normalize_or_zero().as_vec3(),
        eye_m,
    });
    crate::engine::frame_ground_cover::run(state, mu_sun);
    state.zone_view.sunline_now = inside.map(|r| r.light);
    state.zone_view.ring_now = ring.map(|r| (r.inside, r.hour, r.light));
    let (light_dir, light_color, strength) = match inside {
        Some(r) => (r.up_at_camera, r.down.0, r.down.1),
        None if construction_sun => {
            let hour = state.gui_state.build.construction_sun_override_hour;
            let day = humanity_systems::time::TimeSystem::sun_direction(hour);
            (day, humanity_systems::time::TimeSystem::sun_color(hour), crate::renderer::key_lights::CELESTIAL_SUN_I)
        }
        None if on_stage => (hull_light.0, hull_light.1, 0.0),
        None => hull_light,
    };
    if light_dir != Vec3::ZERO {
        gpu!(state).renderer.set_sun_light(
            light_dir,
            light_color,
            if gi { strength } else { 0.0 },
        );
    }
    // Aerial perspective params (v0.916, research item
    // 2): exponential height haze fading distant land
    // and sea toward the sky's in-scatter color. Sigma
    // folds the Settings strength and the camera's
    // altitude density. What it fades TO is the sky's own
    // light in that direction (haze_light, 08-sky-light.wgsl),
    // so evening haze glows toward the Sun and night haze is dark.
    {
        humanity_terrain::planet_chunks::GRASS_DENSITY_BITS.store(
            state.gui_state.prefs.settings.grass_density.to_bits(),
            std::sync::atomic::Ordering::Relaxed,
        );
        humanity_terrain::grass::GRASS_FAR_BITS.store(
            state.gui_state.prefs.settings.grass_far_m.to_bits(),
            std::sync::atomic::Ordering::Relaxed,
        );
        humanity_terrain::planet_chunks::GRASS_DETAIL_BITS.store(
            state.gui_state.prefs.settings.grass_detail.to_bits(),
            std::sync::atomic::Ordering::Relaxed,
        );
        let s = state.gui_state.prefs.settings.aerial_strength.clamp(0.0, 2.0);
        let mut sigma = 0.0f32;
        let mut cap = 25_000.0f32;
        // The weather's fog: its own colour, and how far it has taken over from clear air.
        let mut fog_colour = [0.0f32; 3];
        let mut fog_mix = 0.0f32;
        // The weather's share of the layer's optical depth (0 in clear
        // air): what hides the stars and the Moon behind the fog
        // (2026-10-21, key_lights::fog_share).
        let mut fog_share = 0.0f32;
        // Local radial up, published for EVERY frame-locked
        // draw as of v0.1104 (was set only inside the aerial
        // branch below, so a zero haze slider left it at a
        // world-fixed [0,1,0]). The megashader's sky_ambient
        // reads this same pad as the local up of every
        // non-planet surface.
        let up_w = up_world;
        let mut up = [0.0f32, 1.0, 0.0];
        if state.station_ride {
            // HULL FRAME (v0.1225), site 3 of 3. Aboard, the render
            // frame IS the hull body frame and LVLH puts the hull
            // zenith on body +Y, so local up is exactly +Y. That is
            // also what the fallback below produces, but by
            // accident - the anchor happens to be zero. Stating it
            // means a future anchor change cannot silently tilt the
            // homestead's ambient.
            up = [0.0, 1.0, 0.0];
        } else if up_w.length_squared() > 0.5 {
            up = [up_w.x as f32, up_w.y as f32, up_w.z as f32];
        }
        if s > 0.001 {
            if let Some((d, _ac)) = state
                .frame_lock_body
                .as_deref()
                .and_then(|b| state.planet_defs.get(b))
                .and_then(|d| d.atmosphere_color.map(|ac| (d, ac)))
            {
                let h_m = d.scale_height_or_default().max(500.0);
                let alt =
                    (state.frame_lock_anchor.length() - d.radius) as f32;
                let dens = (-(alt.max(0.0)) / h_m).exp();
                // Base visibility ~45 km at sea level at
                // strength 1.
                sigma = s * 2.2e-5 * dens;
                cap = h_m * 3.0;
            }
        }
        // ── WEATHER-DRIVEN FOG (v0.1059) ──
        // Operator, twice: "I didn't notice anything with
        // change with fog or sandstorm... the air/sky didn't
        // change at all."
        //
        // Correct, and the reason is simple: weather.visibility
        // was computed every tick and consumed by NOTHING. No
        // shader uniform ever read it. Meanwhile the engine
        // already has exactly the right term - the aerial
        // perspective haze, an exponential extinction toward a
        // sky colour, with the sigma poked from right here. So
        // fog does not need a new pass, a new uniform or a new
        // shader: it needs the weather to be allowed to raise
        // this sigma and tint its colour.
        //
        // Sigma for a target visibility V is ln(50)/V (the
        // Koschmieder 2% contrast threshold), so 100 m of fog
        // is 0.039 /m against the clear-air 2.2e-5 - about
        // 1800x - and the exponential does the rest.
        if let Some(w) = state.gui_state.world.weather.as_ref() {
            let cond = w.condition.as_str();
            // Visibility floor per condition, in metres, at
            // full intensity. Rain and snow cut visibility
            // hard but nothing like fog; sandstorm is the
            // worst and also the most coloured.
            let (vis_min_m, tint) = match cond {
                "Fog" => (60.0_f32, [0.70_f32, 0.74, 0.78]),
                "Sandstorm" => (90.0, [0.62, 0.46, 0.28]),
                "Snow" => (400.0, [0.80, 0.83, 0.88]),
                "Storm" => (900.0, [0.48, 0.52, 0.58]),
                "Rain" => (1500.0, [0.52, 0.56, 0.62]),
                _ => (0.0, [0.0, 0.0, 0.0]),
            };
            if vis_min_m > 0.0 && sigma > 0.0 {
                // Intensity interpolates between clear air and
                // that floor, in SIGMA space so the ramp is
                // perceptually even rather than crowding at
                // the dense end.
                // ── FOG IS A GROUND LAYER (v0.1063) ──
                // Operator: "bad weather causes the whole
                // Earth to go foggy" - and from 469 km the
                // entire planet really did render as a
                // uniform white ball.
                //
                // The bug: the clear-air sigma above is
                // multiplied by exp(-alt / scale_height),
                // so aerial haze correctly thins out with
                // altitude - but the weather fog REPLACED
                // that sigma with a fixed density carrying
                // no falloff at all. It stayed at full
                // ground strength into orbit, and the sky
                // shell (v0.1060) reads the same uniform,
                // so the planet's whole dome went with it.
                //
                // Real fog and dust live in the boundary
                // layer: radiation fog is 100-300 m deep,
                // and even a big dust storm tops out
                // around 1-2 km. So the weather term gets
                // its OWN scale height, far shorter than
                // the atmosphere's ~8 km, and above it the
                // air simply returns to clear.
                const FOG_LAYER_H_M: f32 = 700.0;
                // LIVE altitude (v0.1064). v0.1063 read
                // frame_lock_anchor, which tracks the camera
                // only in surface-WALK mode - in fly mode it
                // is the anchor captured at the last
                // teleport and never moves. So the fog layer
                // was evaluated at a stale height and the
                // operator saw it inverted: thin at the
                // waterline, thick on the way up, gone
                // higher still, all of it tracking where
                // they had teleported FROM. surface_altitude_m
                // is what the HUD reads and is recomputed
                // every frame in both modes.
                let fog_alt_m =
                    state.gui_state.world.surface_altitude_m.unwrap_or(0.0);
                let fog_alt_fade =
                    (-(fog_alt_m.max(0.0)) / FOG_LAYER_H_M).exp();
                let t = (w.intensity
                    * state.gui_state.prefs.settings.fog_density
                    * fog_alt_fade)
                    .clamp(0.0, 1.0);
                let sigma_fog = (50.0_f32).ln() / vis_min_m;
                let sigma_w = sigma * (1.0 - t) + sigma_fog * t;
                // The slant cap exists to keep a look-UP ray
                // from accumulating a whole atmosphere of
                // haze. Fog is a GROUND layer a few tens of
                // metres deep, so as it thickens the cap has
                // to come down with it or the zenith turns to
                // soup. 80 m of fog layer at full intensity.
                let cap_w = cap * (1.0 - t) + 80.0 * t;
                // The fog's colour is its own (dust is brown); how bright it is
                // comes from the light there is, in the shader (BUG-057 #4: a
                // floor here once made midnight fog as bright as day).
                fog_colour = tint;
                fog_mix = t;
                fog_share = crate::renderer::key_lights::fog_share(sigma, cap, sigma_w, cap_w);
                sigma = sigma_w;
                cap = cap_w;
            }
        }
        gpu!(state).renderer.aerial_sigma = sigma;
        gpu!(state).renderer.aerial_fog_share = fog_share;
        gpu!(state).renderer.aerial_slant_cap = cap;
        gpu!(state).renderer.fog_colour = fog_colour;
        gpu!(state).renderer.fog_mix = fog_mix;
        gpu!(state).renderer.aerial_up = up;
    }
}
