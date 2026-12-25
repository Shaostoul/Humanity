//! PHOTO MODE (2026-12-23, docs/design/camera-blur.md section 4): take a picture of where you are, through a lens you
//! choose. The body stays where it stands and looks where it looked: `Camera::photo` is a second view beside it, read
//! by the drawing alone, so walking, saving and the other players never notice. The panel is gui/pages/photo.rs; the
//! blur behind a thing in focus is renderer/camera_blur.rs.
//!
//! While it is open the movement keys fly the camera on a short leash, the right mouse button held turns it, the
//! wheel changes the lens and a click says what is in focus. In a world of your own the world may hold still: the
//! simulation's step and the animation clock stop, as a recording replaces them (engine/movie.rs).

use std::path::PathBuf;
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
    folder: String,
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
        // One folder's name, never a way out of the Pictures folder.
        if v.folder.trim().is_empty() || v.folder.contains(['/', '\\', ':']) || v.folder.starts_with('.') {
            return Err("folder: the name of one folder".into());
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
fn possible(state: &EngineState) -> bool {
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
    if state.photo.is_some() || !possible(state) {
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

/// The world's step while it holds still, with the animation clock held too; None while it runs.
pub(crate) fn held_step(state: &mut EngineState, raw_dt: f32) -> Option<f32> {
    let p = &state.gui_state.world.photo;
    if state.photo.is_none() || !p.hold_still || state.gui_state.world_people.copresence_active {
        return None;
    }
    state.start_time += Duration::from_secs_f32(raw_dt.max(0.0));
    Some(HELD_STEP_S)
}

/// Seconds since the last frame for the eye and the lens, which go on while the world holds still.
pub(crate) fn eye_dt(state: &EngineState) -> f32 {
    if state.photo.is_some() { state.clock.raw_dt.min(0.1) } else { state.clock.dt }
}

/// Move the view: `keys` over `dt` seconds, `turn` radians, on the leash. `eye_height` is the eye's over the feet.
fn fly(camera: &mut Camera, keys: &PhotoKeys, dt: f32, t: &Tuning, eye_height: f32) {
    let Some(mut view) = camera.photo else { return };
    // The nearer the lens, the slower a hand turns it: as far on the screen for every lens.
    let near = (camera.fov_degrees / 75.0).min(1.0);
    view.yaw += keys.turn.0 * near;
    view.pitch = (view.pitch + keys.turn.1 * near).clamp(-1.55, 1.55);
    camera.photo = Some(view);
    let ahead = camera.view_dir();
    let up = camera.up.normalize_or(Vec3::Y);
    let right = ahead.cross(up).normalize_or_zero();
    let way = ahead * keys.along(keys.forward, keys.back) + right * keys.along(keys.right, keys.left) + up * keys.along(keys.up, keys.down);
    let mut at = view.offset + way.normalize_or_zero() * t.speed_mps * if keys.fast { t.fast } else { 1.0 } * dt;
    at = at.clamp_length_max(t.leash_m);
    let low = at.dot(up) + eye_height - LEAST_HEIGHT_M;
    if low < 0.0 {
        at -= up * low;
    }
    camera.photo = Some(PhotoView { offset: at, ..view });
}

/// Once a frame, after the world has moved and before anything is drawn.
pub(crate) fn run(state: &mut EngineState) {
    if std::mem::take(&mut state.gui_state.world.photo.asked) {
        if state.photo.is_some() { leave(state) } else { enter(state) }
    }
    if state.photo.is_some() && !(possible(state) || state.gui_state.shell.active_page != GuiPage::None && state.world_loaded) {
        leave(state);
    }
    let dt = eye_dt(state);
    let height = state.controller.eye_height();
    let (Some(photo), Some(keys)) = (&state.photo, state.controller.take_photo_keys()) else { return };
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

/// The player's own body in the picture: whether it is drawn whole, in photo mode; None outside it.
pub(crate) fn my_body(state: &EngineState) -> Option<bool> {
    let view = state.camera.photo.as_ref()?;
    let from_eye = view.offset + if state.camera.surface_mode { state.camera.surface_up } else { Vec3::Y } * state.camera.view_drop;
    Some(!state.gui_state.world.photo.hide_me && from_eye.length() > IN_HEAD_M)
}

/// The person's Pictures folder, or the game's own data folder where there is none.
fn pictures() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from);
    let theirs = home.map(|h| h.join("Pictures")).filter(|p| p.is_dir());
    theirs.or_else(humanity_core::storage::writable_data_dir).unwrap_or_else(|| PathBuf::from("."))
}

/// This moment on this computer's clock, as a file name can hold it: 2026-12-23 14-05-33.
fn stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let day = (secs + crate::gui::pages::chat::local_offset_secs(secs)).rem_euclid(86_400);
    let (y, m, d) = crate::gui::pages::calendar::today();
    format!("{y:04}-{m:02}-{d:02} {:02}-{:02}-{:02}", day / 3600, day / 60 % 60, day % 60)
}

/// `folder`/HumanityOS <day> <time>.png, with a number after it when that second has one already.
fn free_name(folder: &std::path::Path, now: &str) -> PathBuf {
    (1..).map(|n| folder.join(if n == 1 { format!("HumanityOS {now}.png") } else { format!("HumanityOS {now} ({n}).png") })).find(|p| !p.exists()).unwrap_or_default()
}

/// Save the frame just drawn, before the interface is painted over it, if the button was pressed.
pub(crate) fn save_if_asked(state: &mut EngineState, frame: &wgpu::SurfaceTexture) {
    let Some(folder) = state.photo.as_ref().map(|p| pictures().join(&p.tuning.folder)) else { return };
    if !std::mem::take(&mut state.gui_state.world.photo.take) {
        return;
    }
    let path = free_name(&folder, &stamp());
    let picture = gpu!(state).renderer.picture_of(frame);
    let done = std::fs::create_dir_all(&folder).map_err(|e| e.to_string()).and_then(|()| gpu!(state).renderer.capture_current_frame(&picture, &path));
    if let Err(why) = &done {
        log::warn!("The picture was not saved: {why}");
    }
    state.gui_state.world.photo.said = Some(done.map(|()| path));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED: &str = humanity_core::embedded_data::GUI_PHOTO_MODE_RON;

    fn tuning() -> Tuning {
        Tuning::parse(SHIPPED).expect("the shipped file reads")
    }

    #[test]
    fn the_shipped_file_reads_and_no_folder_leads_out_of_pictures() {
        tuning();
        for bad in ["../Desktop", "C:/Windows", "a\\\\b", "", ".hidden"] {
            let text = SHIPPED.replacen("folder: \"HumanityOS\"", &format!("folder: \"{bad}\""), 1);
            assert!(Tuning::parse(&text).unwrap_err().contains("folder"), "{bad}");
        }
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

    #[test]
    fn a_second_picture_in_one_second_does_not_replace_the_first() {
        let dir = humanity_core::test_temp::dir("photo_mode");
        let first = free_name(&dir, "2026-12-23 14-05-33");
        std::fs::write(&first, b"x").expect("written");
        let second = free_name(&dir, "2026-12-23 14-05-33");
        assert_ne!(first, second);
        assert_eq!(second.file_name().and_then(|n| n.to_str()), Some("HumanityOS 2026-12-23 14-05-33 (2).png"));
    }
}
