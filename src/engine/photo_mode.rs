//! PHOTO MODE (2026-12-23, docs/design/camera-blur.md section 4): take a picture of where you are, through a lens you
//! choose. The body stays where it stands and looks where it looked: `Camera::photo` is a second view beside it, read
//! by the drawing alone, so walking, saving and the other players never notice. The panel is gui/pages/photo.rs; the
//! blur behind a thing in focus is renderer/camera_blur.rs.
//!
//! While it is open the movement keys fly the camera on a short leash, the right mouse button held turns it, the
//! wheel changes the lens and a click says what is in focus. In a world of your own the world may hold still: the
//! simulation's step and the animation clock stop, as a recording replaces them (engine/movie.rs). The picture itself
//! is named and saved by engine/pictures.rs.

use std::time::Duration;

use humanity_core::embedded_data::load_data_or_embedded;
use humanity_core::input::bindings::GameAction as GA;
use serde::Deserialize;

use crate::engine::frame_prelude::*;
use crate::renderer::camera::{Camera, PhotoKeys, PhotoView};
use crate::renderer::camera_blur::PhotoLens;

/// Its file under the data folder.
pub(crate) const FILE: &str = "gui/photo_mode.ron";
/// The step of a world held still, seconds: nothing moves, and nothing is divided by zero.
const HELD_STEP_S: f32 = 1.0e-5;
/// Nearer to your own eyes than this the camera is inside your head, so you are not drawn.
const IN_HEAD_M: f32 = 0.45;
/// The least height over your feet the camera flies at, metres.
const LEAST_HEIGHT_M: f32 = 0.1;

/// data/gui/photo_mode.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tuning {
    leash_m: f32,
    speed_mps: f32,
    fast: f32,
    widest_mm: f32,
    longest_mm: f32,
    f_number: f32,
    most_tilt_deg: f32,
    most_people: usize,
}

impl Tuning {
    fn parse(text: &str) -> Result<Self, String> {
        let v: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(0.5..=50.0).contains(&v.leash_m) {
            return Err("leash_m: from 0.5 to 50".into());
        }
        if !(0.1..=20.0).contains(&v.speed_mps) || !(1.0..=20.0).contains(&v.fast) {
            return Err("speed_mps: from 0.1 to 20, fast: from 1 to 20".into());
        }
        if !(8.0 <= v.widest_mm && v.widest_mm < v.longest_mm && v.longest_mm <= 800.0) {
            return Err("widest_mm and longest_mm: from 8 to 800, the widest first".into());
        }
        if !crate::renderer::camera_blur::F_NUMBERS.contains(&v.f_number) || !(0.0..=90.0).contains(&v.most_tilt_deg) {
            return Err("f_number: from 1.2 to 22, most_tilt_deg: from 0 to 90".into());
        }
        if v.most_people > 15 {
            return Err("most_people: from 0 to 15, the most that are drawn whole beside you".into());
        }
        Ok(v)
    }

    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in gui/photo_mode.ron reads (a test reads it)")
    }
}

/// What photo mode keeps while it is open (`EngineState::photo`).
pub(crate) struct Photo {
    tuning: Tuning,
    /// What to put back when it closes.
    fov: f32,
    hud: bool,
}

/// Whether a picture can be taken: in the world, on your own feet, with nothing else over it.
pub(crate) fn possible(state: &EngineState) -> bool {
    let g = &state.gui_state;
    state.world_loaded
        && g.shell.active_page == GuiPage::None
        && state.camera.mode.walks_body()
        && !g.build.showroom_active
        && !g.build.construction_active
        && !g.in_world_modal_open()
        && g.world.player_death_cause.is_none()
        && state.movie.is_none()
}

fn enter(state: &mut EngineState) {
    if state.photo.is_some() || state.astral.is_some() || !possible(state) {
        return;
    }
    let tuning = Tuning::read();
    // From where you see now, looking the same way.
    let eye = state.camera.effective_position();
    state.camera.photo = Some(PhotoView { offset: eye - state.camera.position, yaw: state.camera.yaw, pitch: state.camera.pitch, roll: 0.0 });
    // Nothing held goes on being held: the body stands still.
    state.controller.stop_movement();
    state.controller.photo = Some(PhotoKeys::default());
    state.data_store.insert("input_state", InputState::default());
    let lens = gpu!(state).renderer.camera_blur.look().focal_mm(state.camera.fov_degrees.to_radians());
    let alone = !state.gui_state.world_people.copresence_active;
    let p = &mut state.gui_state.world.photo;
    p.open = true;
    p.lens_range = (tuning.widest_mm, tuning.longest_mm);
    p.lens_mm = lens.clamp(tuning.widest_mm, tuning.longest_mm);
    p.f_number = tuning.f_number;
    p.most_tilt_deg = tuning.most_tilt_deg;
    p.most_people = tuning.most_people;
    (p.tilt_deg, p.brightness, p.focus_at, p.said, p.take, p.alone) = (0.0, 0.0, [0.5; 2], None, false, alone);
    state.photo = Some(Photo { tuning, fov: state.camera.fov_degrees, hud: std::mem::replace(&mut state.gui_state.world.show_hud, false) });
}

fn leave(state: &mut EngineState) {
    let Some(photo) = state.photo.take() else { return };
    state.camera.photo = None;
    state.camera.fov_degrees = photo.fov;
    state.controller.photo = None;
    state.gui_state.world.show_hud = photo.hud;
    state.gui_state.world.photo.close();
    state.photo_things.let_go();
    if let Some(r) = gpu!(state).renderer.world_mut() {
        r.camera_blur.photo = None;
    }
}

/// As its key opens and closes it, for a rig (engine/ipc.rs, "photo").
pub(crate) fn turn(state: &mut EngineState) {
    if state.photo.is_some() {
        leave(state);
    } else {
        enter(state);
    }
}

/// A key while photo mode may want it. True when it took the key, and nothing else may act on it.
pub(crate) fn key(state: &mut EngineState, acts: &[GA], pressed: bool, repeat: bool) -> bool {
    let does = |a: GA| acts.contains(&a);
    if state.photo.is_none() {
        if pressed && !repeat && does(GA::PhotoMode) && possible(state) {
            enter(state);
            return true;
        }
        return false;
    }
    // A page over the world has the keys while it is open.
    if state.gui_state.shell.active_page != GuiPage::None {
        return false;
    }
    if pressed && !repeat && (does(GA::PhotoMode) || does(GA::MenuBack)) {
        leave(state);
    } else if pressed && !repeat && does(GA::Interact) {
        state.gui_state.world.photo.take = true;
    } else {
        for a in acts {
            state.controller.apply_action(*a, pressed);
        }
    }
    // The developer's overlays still answer; every other key of the game waits.
    !acts.iter().any(|a| matches!(a, GA::PerfOverlay | GA::NetworkOverlay | GA::SystemOverlay | GA::DebugConsole | GA::KeymapOverlay | GA::FreeCursor | GA::PlayMark))
}

/// A mouse button while photo mode is open. True when it took it.
pub(crate) fn button(state: &mut EngineState, button: winit::event::MouseButton, pressed: bool, over_panel: bool) -> bool {
    use winit::event::{ElementState, MouseButton};
    if state.photo.is_none() || state.gui_state.shell.active_page != GuiPage::None {
        return false;
    }
    if button == MouseButton::Right && !(pressed && over_panel) {
        state.controller.process_mouse_button(button, if pressed { ElementState::Pressed } else { ElementState::Released });
    }
    if button == MouseButton::Left && pressed && !over_panel {
        let (w, h) = gpu!(state).renderer.viewport_size();
        let p = &mut state.gui_state.world.photo;
        p.focus_at = [state.cursor_pos.0 / w.max(1) as f32, state.cursor_pos.1 / h.max(1) as f32].map(|v| v.clamp(0.0, 1.0));
        p.focus_by_hand = false;
    }
    true
}

/// The world's step while it holds still, with the animation clock held too; None while it runs. It also holds still
/// while a setting is tried out behind a page (engine/setting_preview.rs).
pub(crate) fn held_step(state: &mut EngineState, raw_dt: f32) -> Option<f32> {
    let p = &state.gui_state.world.photo;
    let holds = state.photo.is_some() && p.hold_still || crate::engine::setting_preview::shoots(state);
    if !holds || state.gui_state.world_people.copresence_active {
        return None;
    }
    state.start_time += Duration::from_secs_f32(raw_dt.max(0.0));
    Some(HELD_STEP_S)
}

/// Seconds since the last frame for the eye and the lens, which go on while the world holds still.
pub(crate) fn eye_dt(state: &EngineState) -> f32 {
    if state.photo.is_some() || crate::engine::setting_preview::shoots(state) { state.clock.raw_dt.min(0.1) } else { state.clock.dt }
}

/// Turn the view as the mouse asked.
pub(crate) fn turned(camera: &mut Camera, keys: &PhotoKeys) {
    // The nearer the lens, the slower a hand turns it: as far on the screen for every lens.
    let near = (camera.fov_degrees / 75.0).min(1.0);
    if let Some(view) = &mut camera.photo {
        view.yaw += keys.turn.0 * near;
        view.pitch = (view.pitch + keys.turn.1 * near).clamp(-1.55, 1.55);
    }
}

/// The way the keys held ask the view to go, one metre long, or nothing.
pub(crate) fn wish(camera: &Camera, keys: &PhotoKeys) -> Vec3 {
    let ahead = camera.view_dir();
    let up = camera.up.normalize_or(Vec3::Y);
    let right = ahead.cross(up).normalize_or_zero();
    let way = ahead * keys.along(keys.forward, keys.back) + right * keys.along(keys.right, keys.left) + up * keys.along(keys.up, keys.down);
    way.normalize_or_zero()
}

/// Move the view: `keys` over `dt` seconds, `turn` radians, on the leash. `eye_height` is the eye's over the feet.
fn fly(camera: &mut Camera, keys: &PhotoKeys, dt: f32, t: &Tuning, eye_height: f32) {
    turned(camera, keys);
    let Some(view) = camera.photo else { return };
    let up = camera.up.normalize_or(Vec3::Y);
    let mut at = view.offset + wish(camera, keys) * t.speed_mps * if keys.fast { t.fast } else { 1.0 } * dt;
    at = at.clamp_length_max(t.leash_m);
    let low = at.dot(up) + eye_height - LEAST_HEIGHT_M;
    if low < 0.0 {
        at -= up * low;
    }
    camera.photo = Some(PhotoView { offset: at, ..view });
}

/// Once a frame, after the world has moved and before anything is drawn: where the picture is seen from, if not from the body.
pub(crate) fn run(state: &mut EngineState) {
    crate::engine::astral::run(state);
    // On the way down to the Earth, by the flight.
    crate::engine::flights::over_ground(state);
    crate::engine::flights::tell_ghost(state);
    if std::mem::take(&mut state.gui_state.world.photo.asked) {
        if state.photo.is_some() { leave(state) } else { enter(state) }
    }
    if state.photo.is_some() && !(possible(state) || state.gui_state.shell.active_page != GuiPage::None && state.world_loaded) {
        leave(state);
    }
    let dt = eye_dt(state);
    let height = state.controller.eye_height();
    let Some(photo) = &state.photo else { return };
    let Some(keys) = state.controller.take_photo_keys() else { return };
    let p = &mut state.gui_state.world.photo;
    p.alone = !state.gui_state.world_people.copresence_active;
    // A notch of the wheel is a tenth longer.
    p.lens_mm = (p.lens_mm * 1.1f32.powf(keys.wheel)).clamp(photo.tuning.widest_mm, photo.tuning.longest_mm);
    fly(&mut state.camera, &keys, dt, &photo.tuning, height);
    if let Some(v) = &mut state.camera.photo {
        v.roll = p.tilt_deg.to_radians();
    }
    crate::engine::photo_people::tell_the_panel(state);
    let p = &mut state.gui_state.world.photo;
    let Some(r) = gpu!(state).renderer.world_mut() else { return };
    state.camera.fov_degrees = r.camera_blur.look().fov(p.lens_mm).to_degrees();
    p.in_focus_m = r.camera_blur.in_focus_m();
    r.camera_blur.photo = Some(PhotoLens { f_number: p.f_number, focus_m: if p.focus_by_hand { p.focus_m } else { 0.0 }, at: p.focus_at });
}

/// The player's own body in the picture: whether it is drawn whole, in photo mode or left by its ghost; None outside both.
pub(crate) fn my_body(state: &EngineState) -> Option<bool> {
    let view = state.camera.photo.as_ref()?;
    let from_eye = view.offset + if state.camera.surface_mode { state.camera.surface_up } else { Vec3::Y } * state.camera.view_drop;
    let shown = state.astral.is_some() || !state.gui_state.world.photo.hide_me;
    Some(shown && from_eye.length() > IN_HEAD_M)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED: &str = humanity_core::embedded_data::GUI_PHOTO_MODE_RON;

    fn tuning() -> Tuning {
        Tuning::parse(SHIPPED).expect("the shipped file reads")
    }

    #[test]
    fn the_shipped_file_reads_and_a_leash_too_long_is_refused() {
        tuning();
        assert!(Tuning::parse(&SHIPPED.replacen("leash_m: 8.0", "leash_m: 900.0", 1)).unwrap_err().contains("leash_m"));
    }

    #[test]
    fn the_view_flies_and_the_body_stays() {
        let t = tuning();
        let mut cam = Camera::new();
        (cam.position, cam.yaw, cam.pitch) = (Vec3::new(3.0, 1.7, -2.0), 0.4, 0.1);
        let (body, looks) = (cam.position, cam.forward());
        cam.photo = Some(PhotoView { offset: Vec3::ZERO, yaw: 0.4, pitch: 0.1, roll: 0.0 });
        assert_eq!(cam.view_dir(), looks, "it starts looking as you did");
        // Back for a second, turning right.
        let keys = PhotoKeys { back: true, turn: (0.5, -0.2), ..Default::default() };
        fly(&mut cam, &keys, 1.0, &t, 1.7);
        assert_eq!((cam.position, cam.forward()), (body, looks), "the body neither moved nor turned");
        let v = cam.photo.expect("still open");
        assert!((v.offset.length() - t.speed_mps).abs() < 1e-3 && v.offset.dot(cam.view_dir()) < 0.0, "{v:?}");
        assert_eq!(cam.effective_position(), body + v.offset, "and the picture is taken from there");
        assert!(cam.view_dir().dot(looks) < 0.99);
        // A minute of flying up is held by the leash, and down by the ground under your feet.
        for _ in 0..60 {
            fly(&mut cam, &PhotoKeys { up: true, fast: true, ..Default::default() }, 1.0, &t, 1.7);
        }
        assert!((cam.photo.expect("open").offset.length() - t.leash_m).abs() < 1e-3);
        for _ in 0..60 {
            fly(&mut cam, &PhotoKeys { down: true, fast: true, ..Default::default() }, 1.0, &t, 1.7);
        }
        assert!((cam.photo.expect("open").offset.y + 1.7 - LEAST_HEIGHT_M).abs() < 1e-3);
        cam.photo = None;
        assert_eq!((cam.effective_position(), cam.view_dir()), (body, looks), "closed, you see what you saw");
    }
}
