//! THE CAMERA FLIGHTS PLAYED AND FILMED (2026-12-26, master plan 1.33 rung 1): the flights of `data/cinema/`
//! (`humanity_ship::flights`, which says what one can be) flown in the live world, for the eye ("Play" on the Dev page) or into a
//! film (`engine/movie.rs`, "Film it", or `{"flight": "golden_turn"}` in a record request).
//!
//! THE BODY STAYS WHERE IT STANDS. Only the camera flies: where you are for the server, for the air you breathe and for whoever
//! stands beside you is `Flying::body` (`EngineState::eye_home`), and when the flight ends, or you move, or open a page, you look out
//! of your own eyes again. Nothing of a flight is sent or saved.
//!
//! THE FRAME. A flight is worked out in the ship plan's metres and put into render space through the plate the eye's numbers are on
//! (`eye_plate.rs`), and turned back by as much as the part of the ship the eye is in has turned (`ring_turns.rs`), all of it in f64 up to the camera itself: from 150 km off, f32 metres are a centimetre and a half.

use glam::{DQuat, DVec3, Vec3};
use humanity_core::cosmos;
use humanity_core::i18n::{t, tf};
use humanity_ship::flights::{Around, Flight, Shot};
use humanity_ship::flights_ground::{Earth, Morning};
use humanity_ship::floor::Floor;
use humanity_ship::ring_turns::turned;
use humanity_ship::ship_structure::Plot;

use crate::engine::frame_prelude::*;
use crate::engine::movie::{self, RecordSpec};
use crate::gui::flights::{FlightAsk, FlightRow};
use crate::renderer::camera::CameraMode;

/// A film from the Dev page: pictures a second, and how long the world runs before the first, so that what streams in is there.
const FPS: u32 = 60;
const WARMUP_S: f32 = 3.0;
/// So far from the ship a flight down to the Earth goes over to the Earth's own frame. The ship is four pixels wide there, and a
/// step of the camera's f32 numbers an eighth of a metre, 34,000 km over the ground.
const EARTHS_FROM_M: f64 = 2_000_000.0;

/// A flight under way.
pub(crate) struct Flying {
    flight: Flight,
    floor: Floor,
    bow_x: f64,
    plot: Option<Plot>,
    /// Seconds flown, when no recording counts them.
    t: f64,
    /// The last picture was this flight's too: the view came here from there and was not cut.
    carried: bool,
    /// What the clock of the ship's rings says meanwhile, seconds (`eye_plate::turn`).
    pub(crate) ring_s: f64,
    /// The second of the flight the picture shows.
    shown_s: f64,
    /// Where the body stands meanwhile, ship metres at eye height.
    pub(crate) body: Vec3,
    /// What it had before: the look, the lens, the view, the hold of what it sits on, and the HUD.
    look: (f32, f32),
    fov: f32,
    mode: CameraMode,
    held: Option<Vec3>,
    hud: bool,
    /// The clock's hour before a flight that has its own.
    hour: Option<f32>,
    /// Down in the Earth's own frame, and whether you flew, and hovered, before.
    down: Option<(bool, bool)>,
}

/// Take off on the flight with this id, read afresh from its file. Tells how long it is, or why it cannot be flown, in words.
pub(crate) fn start(state: &mut EngineState, id: &str) -> Result<f64, String> {
    if state.flying.is_some() {
        land(state);
    }
    let away = state.construction_cam_active || state.camera.photo.is_some() || state.driving_vehicle.is_some() || state.follow_vehicle.is_some();
    let floor = state.ring_floor().filter(|_| state.world_loaded && state.station_ride && !away).ok_or_else(|| t("dev.flights_not_aboard").to_string())?;
    let (flights, wrong) = Flight::load_all(&state.data_dir);
    let flight = flights.into_iter().find(|f| f.id == id).ok_or_else(|| {
        let own = format!("{}/{id}.ron", humanity_ship::flights::DIR);
        wrong.into_iter().find(|w| w.starts_with(&own)).unwrap_or_else(|| tf("dev.flights_no_such", &[("id", &id)]))
    })?;
    let bow_x = humanity_ship::ring_plots::world_plan(&state.data_dir)?.0.rings.first().map_or(floor.origin_x + floor.ends_x[0], |r| r.x0);
    let plot = state.gui_state.build.ship_structure.as_ref().and_then(|s| s.home_plot()).cloned();
    let body = state.eye_home();
    let seconds = flight.seconds;
    let ring_s = flight.ring_s(0.0, state.ring_turns.round_s().unwrap_or(0.0));
    let c = &state.camera;
    let flying = Flying {
        flight, floor, bow_x, plot, carried: false, t: 0.0, ring_s, shown_s: 0.0, body,
        look: (c.yaw, c.pitch), fov: c.fov_degrees, mode: c.mode,
        held: state.controller.held, hud: state.gui_state.world.show_hud,
        hour: None, down: None,
    };
    log::info!("[Flights] {id}: {seconds} s");
    state.gui_state.world.show_hud = false;
    // The numbers keep the plate you stand on, going on flat: the ring does not turn under the camera.
    state.eye_plate.aloft = true;
    state.flying = Some(flying);
    set_clock(state, 0.0);
    Ok(seconds)
}

impl Flying {
    /// How far the big leaves have opened in this picture, and to which position; None when the flight says nothing of them.
    pub(crate) fn leaves_at(&self) -> Option<(f64, &str)> {
        Some((self.flight.leaves_at(self.shown_s)?, &self.flight.leaves.as_ref()?.to))
    }
}

/// Back into your own eyes.
pub(crate) fn land(state: &mut EngineState) {
    let Some(f) = state.flying.take() else { return };
    state.gui_state.world.show_hud = f.hud;
    state.controller.held = f.held;
    if let Some(hour) = f.hour {
        ask_hour(state, hour);
    }
    if let Some((flew, hovered)) = f.down {
        // Home from the Earth's frame, as Dev travel's Return home does it (frame_bridges.rs).
        state.camera.clear_surface();
        state.ship_world_pos = state.station_world_pos;
        state.station_ride = true;
        state.frame_lock_body = None;
        state.frame_lock_anchor = DVec3::ZERO;
        state.controller.fly_mode = flew;
        state.gui_state.world_dev.cheat_fly_mode = flew;
        state.gui_state.world_dev.cheat_hover = hovered;
        state.gui_state.world_dev.cheat_travel_away = false;
        state.probe_hold = None;
    }
    let c = &mut state.camera;
    (c.yaw, c.pitch, c.fov_degrees, c.roll) = (f.look.0, f.look.1, f.fov, 0.0);
    c.set_tilt(glam::Quat::IDENTITY);
    c.mode = f.mode;
    crate::engine::home_plot::put_player_at(state, f.body);
}

/// Whether the person wants their own eyes back: they walk, or they opened a page.
fn enough(state: &EngineState) -> bool {
    let keys = state.data_store.get::<InputState>("input_state").cloned().unwrap_or_default();
    keys.forward || keys.backward || keys.left || keys.right || state.gui_state.shell.active_page != GuiPage::None
}

/// Once a frame, before the picture: what the Dev page asked for, then the camera on its way.
pub(crate) fn run(state: &mut EngineState) {
    asks(state);
    let filmed_s = state.movie.as_ref().and_then(|m| m.flight_s());
    let stop = filmed_s.is_none() && enough(state);
    let dt = f64::from(state.clock.dt);
    let turns = state.ring_turns;
    let earth = state.flying.as_ref().map(|f| earth(state, &f.floor));
    let Some(f) = state.flying.as_mut() else { return };
    let s = filmed_s.unwrap_or(f.t);
    f.t += dt;
    // A film ends when its last picture is written (movie.rs), a flight for the eye with its last second.
    if stop || (filmed_s.is_none() && s >= f.flight.seconds) {
        return land(state);
    }
    let home = |p: Vec3| f.plot.as_ref().map_or(p, |plot| plot.home_to_ship(p));
    // As far round as this frame is drawn with; the clock goes on for the next one.
    let shot = f.flight.shot(s, &Around { floor: f.floor, bow_x: f.bow_x, home: &home, ring_turn: turns.turn(Some(0)), earth });
    f.ring_s = f.flight.ring_s(s + dt, turns.round_s().unwrap_or(0.0));
    f.shown_s = s;
    if f.down.is_some() {
        // `over_ground` has the camera.
        return set_clock(state, s + dt);
    }
    let (body, carried) = (f.body, std::mem::replace(&mut f.carried, true));
    let eye = (state.eye_plate.plate, turns.turn(turns.eye));
    let (at, turn) = in_render(&f.floor, eye, (state.home_rot.as_dquat(), state.station_off.as_dvec3()), shot.at, shot.turn);
    let c = &mut state.camera;
    c.position = at.as_vec3();
    // The whole turn is the camera's lean, so it may look straight up or down and nothing flips.
    (c.yaw, c.pitch, c.roll) = (0.0, 0.0, 0.0);
    c.set_tilt(turn.as_quat());
    c.mode = CameraMode::FirstPerson;
    c.fov_degrees = shot.lens_deg as f32;
    if let Some(gpu) = state.gpu.as_mut().filter(|_| carried) {
        gpu.renderer.view_carried();
    }
    state.controller.held = Some(c.position);
    if let Some((held, _)) = state.probe_hold.as_mut() {
        *held = c.position;
    }
    // The ghost is drawn from wherever the camera is; its smoke has a place of its own, given before the camera went on.
    crate::engine::ghost_smoke::goes_with_the_camera(state);
    let stands = state.home_frame().to_render(body);
    for (tr, _) in state.game_world.world.query_mut::<(&mut humanity_core::ecs::components::Transform, &humanity_core::ecs::components::Controllable)>() {
        tr.position = stands;
    }
    set_clock(state, s + dt);
}

/// The Earth in the ship plan's metres, as this frame has the two.
fn earth(state: &EngineState, floor: &Floor) -> Earth {
    let flat = floor.pose(state.eye_plate.plate).back().after(&turned(-state.ring_turns.turn(state.ring_turns.eye)));
    let (ship, spin) = (state.station_world_rot.inverse(), cosmos::body_world_rot("earth", state.current_spin, state.clock.sim_epoch_s));
    let radius_m = state.planet_defs.get("earth").map_or(6_371_000.0, |d| d.radius);
    Earth { turn: flat.turn.inverse() * ship * spin, middle: flat.back().point(ship * -state.station_world_pos), radius_m }
}

/// Where the Sun is while a flight runs, `sun` being its place from the Earth's middle: a flight with a morning of its own says how far
/// south or north it stands that day, whatever the world's date is.
pub(crate) fn sun(state: &EngineState, sun: DVec3) -> DVec3 {
    state.flying.as_ref().and_then(|f| f.flight.morning.as_ref()).map_or(sun, |m| sun_of(m, sun, state.clock.sim_epoch_s))
}

/// South and north are counted from the Earth's equator, which leans.
fn sun_of(morning: &Morning, sun: DVec3, sky_s: f64) -> DVec3 {
    let equator = cosmos::earth_equator(sky_s);
    equator * morning.sun(equator.inverse() * sun)
}

/// A flight that says how high the Sun stands has the clock: its hour for the next picture.
fn set_clock(state: &mut EngineState, s: f64) {
    let north = cosmos::on_earths_sky(state.sun_world_pos, state.clock.sim_epoch_s).1.to_degrees();
    let Some(hour) = state.flying.as_ref().and_then(|f| f.flight.morning.as_ref()).map(|m| m.hour(s, north)) else { return };
    let now = state.data_store.get::<std::sync::Mutex<humanity_systems::time::GameTime>>("game_time").and_then(|m| m.lock().ok().map(|g| (g.day_fraction() * 24.0) as f32));
    if let Some(f) = state.flying.as_mut().filter(|f| f.hour.is_none()) {
        f.hour = now;
    }
    ask_hour(state, hour as f32);
}

fn ask_hour(state: &EngineState, hour: f32) {
    if let Some(mut ask) = state.data_store.get::<std::sync::Mutex<Option<f32>>>("time_set_hour_request").and_then(|m| m.lock().ok()) {
        *ask = Some(hour);
    }
}

/// After the step and before anything is listed for the picture: a flight down to the Earth, once it is far from the ship, has the
/// camera in the turning Earth's own frame, held there as a rig's camera park is (ipc.rs). There the numbers near the eye are
/// small down to the ground, and the ground stands still while the clock runs.
pub(crate) fn over_ground(state: &mut EngineState) {
    let Some(f) = state.flying.as_ref().filter(|f| f.flight.to_ground()) else { return };
    let s = state.movie.as_ref().and_then(|m| m.flight_s()).unwrap_or(f.t);
    let earth = earth(state, &f.floor);
    let Shot { at, turn, lens_deg } = f.flight.shot(s, &Around { floor: f.floor, bow_x: f.bow_x, home: &|p| p, ring_turn: 0.0, earth: Some(earth) });
    if at.length() < EARTHS_FROM_M {
        return;
    }
    if f.down.is_none() {
        let was = (state.controller.fly_mode, state.gui_state.world_dev.cheat_hover);
        state.station_ride = false;
        state.aboard_station = false;
        state.controller.fly_mode = true;
        state.gui_state.world_dev.cheat_fly_mode = true;
        state.gui_state.world_dev.cheat_hover = true;
        state.gui_state.world_dev.cheat_travel_away = true;
        state.surface_vr = 0.0;
        state.weather_anchor = None;
        // Over the ship's hull in numbers, where every camera park off the ship stands.
        state.put_eye(Vec3::new(0.0, state.homestead_bounds.map_or(20.0, |(_, most)| most.y) + 30.0, 0.0));
        if let Some(f) = state.flying.as_mut() {
            f.down = Some(was);
            // The numbers are others now: this one picture stands for itself.
            f.carried = false;
        }
    }
    let spin = cosmos::body_world_rot("earth", state.current_spin, state.clock.sim_epoch_s);
    let own = earth.own(at);
    let world = spin * own;
    let turn = (spin * earth.turn.inverse() * turn).normalize();
    state.ship_world_pos = world - state.camera.position.as_dvec3();
    state.frame_lock_anchor = own;
    state.frame_lock_last_rot = spin;
    state.frame_lock_body = Some("earth".to_string());
    state.controller.held = Some(state.camera.position);
    state.probe_hold = Some((state.camera.position, state.clock.elapsed_s));
    let c = &mut state.camera;
    c.mode = CameraMode::FirstPerson;
    c.roll = 0.0;
    c.fov_degrees = lens_deg as f32;
    if c.surface_mode {
        // The walk has the ground's own level here: the same look in its angles. The flight never leans.
        let up = world.normalize_or(DVec3::Y).as_vec3();
        c.set_tilt(glam::Quat::IDENTITY);
        c.set_surface_up(up);
        (c.yaw, c.pitch) = humanity_core::camera_angles::surface_look_angles(up, (turn * DVec3::NEG_Z).as_vec3());
    } else {
        (c.yaw, c.pitch) = (0.0, 0.0);
        c.set_tilt(turn.as_quat());
    }
    let carried = state.flying.as_mut().is_some_and(|f| std::mem::replace(&mut f.carried, true));
    if let Some(gpu) = state.gpu.as_mut().filter(|_| carried) {
        gpu.renderer.view_carried();
    }
}

/// The ghost that flies it, told once a frame after the camera has its place (engine/photo_mode.rs) and before the people are drawn.
pub(crate) fn tell_ghost(state: &mut EngineState) {
    let Some((f, ghost)) = state.flying.as_ref().and_then(|f| Some((f, f.flight.ghost.as_ref()?))) else { return };
    let earth = f.flight.to_ground().then(|| earth(state, &f.floor));
    let home = |p: Vec3| f.plot.as_ref().map_or(p, |plot| plot.home_to_ship(p));
    let around = Around { floor: f.floor, bow_x: f.bow_x, home: &home, ring_turn: state.ring_turns.turn(Some(0)), earth };
    let s = f.shown_s;
    // The way it flies, from one place of the path to the next: to the right, up and back in the picture, then in the world.
    let (now, next) = (f.flight.shot(s, &around), f.flight.shot((s + 0.05).min(f.flight.seconds), &around));
    let step = (now.turn.inverse() * (next.at - now.at)).normalize_or_zero().as_vec3();
    let (ahead, up) = (state.camera.view_dir(), state.camera.view_matrix().row(1).truncate());
    let right = ahead.cross(up);
    let (from, pace) = ghost.at(s);
    let from = from.as_vec3();
    state.ghost.told = Some(crate::engine::ghost::Told {
        from_camera: right * from.x + up * from.y + ahead * from.z,
        ahead,
        up,
        stands: up,
        way: (right * step.x + up * step.y - ahead * step.z).normalize_or(ahead),
        pace: pace as f32,
        marks: ghost.marks.iter().map(|(s, name)| (name.clone(), *s as f32)).collect(),
        t: s as f32,
        glass_m: None,
        sleeper: None,
        color: None,
        there: 1.0,
        thread: Vec::new(),
    });
}

/// A place and a turn of the plan's metres of what stands still, in render space: over the eye's plate and how far round the part
/// it is in has turned, then to where the ship is drawn.
fn in_render(floor: &Floor, (plate, eye_turn): (i64, f64), ship: (DQuat, DVec3), at: DVec3, turn: DQuat) -> (DVec3, DQuat) {
    let flat = floor.pose(plate).back().after(&turned(-eye_turn));
    (ship.0 * flat.point(at) + ship.1, (ship.0 * flat.turn * turn).normalize())
}

/// The Dev page's card: its list whenever the page is opened, and its buttons.
fn asks(state: &mut EngineState) {
    let open = state.gui_state.shell.active_page == GuiPage::Dev;
    let card = &mut state.gui_state.world_dev.flights;
    if open && !card.read {
        let (flights, wrong) = Flight::load_all(&state.data_dir);
        card.rows = flights.into_iter().map(|f| FlightRow { id: f.id, name: f.name, about: f.about, seconds: f.seconds }).collect();
        card.wrong = wrong;
    }
    card.read = open;
    let Some(ask) = card.ask.take() else { return };
    card.said = None;
    let said = match ask {
        FlightAsk::Play(id) => start(state, &id).map(|_| ()),
        FlightAsk::Film(id) => film(state, &id),
    };
    if said.is_ok() {
        state.gui_state.enter_world();
    }
    state.gui_state.world_dev.flights.said = said.err();
}

/// Film a flight into the folder the pictures go to.
fn film(state: &mut EngineState, id: &str) -> Result<(), String> {
    if state.movie.is_some() {
        return Err(t("dev.flights_filming").to_string());
    }
    let out = crate::engine::pictures::new_film(state, id)?;
    let done = movie::begin(state, RecordSpec { flight: id.to_string(), fps: FPS, warmup_s: WARMUP_S, out: out.to_string_lossy().into_owned(), ..RecordSpec::default() });
    if done.is_err() {
        // Nothing was filmed: take the empty file with the film's name away again.
        let _ = std::fs::remove_file(out);
    }
    done
}

/// What became of a film, for the card (movie.rs `finish`).
pub(crate) fn filmed(state: &mut EngineState, out: &str, result: Result<(), &str>) {
    state.gui_state.world_dev.flights.said = Some(match result {
        Ok(()) => tf("dev.flights_saved", &[("file", &out)]),
        Err(e) => tf("dev.flights_failed", &[("why", &e)]),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::floor::HOME;

    /// THE SUN OF A MORNING STANDS AS HIGH AS THE FLIGHT SAYS, on the leaning Earth and whatever the world's date: the way the film to
    /// Silverdale has it at Christmas, in spring and at midsummer. Counted from the world's up instead of the equator it was up to 23 degrees off.
    #[test]
    fn a_mornings_sun_stands_as_high_as_it_says() {
        let morning = Morning { at: (47.6, -122.3), sun_north_deg: -23.33, sun_deg: vec![(0.0, -17.0), (30.0, -2.0), (60.0, 2.6)] };
        let place = humanity_terrain::planet_heightmap::latlon_to_dir(47.6, -122.3).as_dvec3();
        for day in [0.0, 84.0, 176.0, 270.0] {
            let sky_s = 851_000_000.0 + day * 86_400.0;
            let real = -cosmos::body_world_position_3d_au(cosmos::find_body("earth").expect("Earth"), sky_s);
            let sun = sun_of(&morning, real, sky_s).normalize();
            let north = cosmos::on_earths_sky(sun, sky_s).1.to_degrees();
            assert!((north + 23.33).abs() < 1e-6, "day {day}: over {north} north");
            for (t, high) in [(0.0, -17.0), (30.0, -2.0), (60.0, 2.6)] {
                let up = cosmos::earth_turn(morning.hour(t, north), sky_s) * place;
                let stands = up.normalize().dot(sun).asin().to_degrees();
                assert!((stands - high).abs() < 0.01, "day {day}, second {t}: {stands:.2} degrees up and not {high}");
            }
        }
    }

    /// A flight's place and look are the same in the world whichever plate the eye's numbers are on and however far round it has
    /// turned with a ring, and what stands on the ship is where the frame draws it.
    #[test]
    fn a_shot_is_at_one_place_from_every_plate() {
        let dir = std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"));
        let (_, _, floor) = humanity_ship::ring_plots::world_plan(dir).expect("the world ship");
        let (at, turn) = (DVec3::new(-120_000.0, 9_000.0, 70_000.0), DQuat::from_rotation_y(0.7) * DQuat::from_rotation_x(-0.3));
        for (plate, eye_turn) in [(HOME, 0.0), (40, 0.0), (-90, 0.0), (HOME, 1.3), (17, -4.0)] {
            // The station's own frame of that plate (eye_plate.rs `of_station`), the ship standing somewhere in render space.
            let first = (DQuat::from_rotation_z(0.4), DVec3::new(10.0, -20.0, 30.0));
            let on = floor.seen_turned(HOME, plate, eye_turn);
            let ship = (first.0 * on.turn, first.1 + first.0 * on.off);
            let (p, q) = in_render(&floor, (plate, eye_turn), ship, at, turn);
            let (p0, q0) = in_render(&floor, (HOME, 0.0), first, at, turn);
            assert!(p.distance(p0) < 1e-6 && q.angle_between(q0) < 1e-6, "plate {plate}: {p} for {p0}");
        }
        // A place on home 1's own plate, aboard: its ship metres.
        let here = DVec3::new(12.0, 1.7, 20.0);
        let (p, _) = in_render(&floor, (HOME, 0.0), (DQuat::IDENTITY, DVec3::ZERO), floor.pose(HOME).point(here), DQuat::IDENTITY);
        assert!(p.distance(here) < 1e-6, "{p}");
    }
}
