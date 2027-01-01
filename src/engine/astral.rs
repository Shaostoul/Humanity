//! ASTRAL PROJECTION (2026-12-26, docs/design/astral-projection.md; the operator: "Body remains where you were. Ghost you flies
//! away."): F9 in the world leaves your body where it stands, sits or rides, and you fly out of it as a ghost. F9 again asks how
//! you want to end it: go back now, be pulled back, or, with the cheats on, bring your body to where you are.
//!
//! THE BODY IS THE GAME, THE GHOST IS THE VIEW. `Camera::position` stays the body's eye all the while, so whatever reads it (air,
//! food, doors, steps, saving, the other people) goes on with the body; what is drawn is seen from `Camera::photo`, the second
//! view photo mode made (engine/photo_mode.rs), and what is drawn finely near you or coarsely far off goes by
//! `Camera::seen_from`. The ghost itself, its skin, its sparks and its smoke, is engine/ghost.rs.

use humanity_core::embedded_data::load_data_or_embedded;
use humanity_core::i18n::t;
use humanity_core::input::bindings::GameAction as GA;
use serde::Deserialize;

use crate::engine::astral_thread::{Thread, CHEST_M};
use crate::engine::frame_prelude::*;
use crate::engine::ghost::Told;
use crate::engine::photo_mode::{possible, turned, wish};
use crate::gui::pages::astral::{Answer, Why};
use crate::renderer::camera::{Camera, PhotoKeys, PhotoView};

/// Its file under the data folder.
pub(crate) const FILE: &str = "gui/astral_projection.ron";
/// How long the ghost takes to be all there as it leaves, and to go as it sinks into its body, seconds.
const SHOWS_S: f32 = 1.2;

/// How you rise out of your body by yourself.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rises {
    back_m: f32,
    up_m: f32,
    over_s: f32,
}

/// data/gui/astral_projection.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tuning {
    leash_m: f32,
    speed_mps: f32,
    fast: f32,
    notch: f32,
    slowest_mps: f32,
    fastest_mps: f32,
    gathers_s: f32,
    rises: Rises,
    back_s: f32,
    dims_s: f32,
    thread: Thread,
    hurt: f32,
    air_left: f32,
    moved_m: f32,
}

impl Tuning {
    fn parse(text: &str) -> Result<Self, String> {
        let v: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        // Farther off than this a place is known to a centimetre only, and the picture would tremble.
        if !(1.0..=100_000.0).contains(&v.leash_m) {
            return Err("leash_m: from 1 to 100000".into());
        }
        if !(0.05 <= v.slowest_mps && v.slowest_mps <= v.speed_mps && v.speed_mps <= v.fastest_mps && v.fastest_mps <= 10_000.0) {
            return Err("slowest_mps, speed_mps and fastest_mps: from 0.05 to 10000, each no less than the one before".into());
        }
        if !(1.0..=20.0).contains(&v.fast) || !(1.01..=10.0).contains(&v.notch) || !(0.0..=5.0).contains(&v.gathers_s) {
            return Err("fast: from 1 to 20, notch: from 1.01 to 10, gathers_s: from 0 to 5".into());
        }
        let r = v.rises;
        if !(0.0..=10.0).contains(&r.back_m) || !(0.0..=10.0).contains(&r.up_m) || !(0.0..=20.0).contains(&r.over_s) {
            return Err("rises: back_m and up_m from 0 to 10, over_s from 0 to 20".into());
        }
        // Quicker than half a second is a jolt, and a dimming a flicker.
        if !(0.5..=20.0).contains(&v.back_s) || !(0.5..=5.0).contains(&v.dims_s) {
            return Err("back_s: from 0.5 to 20, dims_s: from 0.5 to 5".into());
        }
        if !(v.hurt > 0.0 && v.hurt <= 100.0) || !(0.0..=1.0).contains(&v.air_left) || !(0.5..=1000.0).contains(&v.moved_m) {
            return Err("hurt: over 0 to 100, air_left: from 0 to 1, moved_m: from 0.5 to 1000".into());
        }
        v.thread.check()?;
        Ok(v)
    }

    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in gui/astral_projection.ron reads (a test reads it)")
    }

    /// What pulls a ghost back at once, if anything does: `lost` health since it left, `air` left of all its body can hold (0 to 1),
    /// and how far the body went since the last frame.
    fn pulls(&self, lost: f32, air: f32, moved_m: f32) -> Option<Why> {
        if moved_m >= self.moved_m {
            Some(Why::Moved)
        } else if lost >= self.hurt {
            Some(Why::Hurt)
        } else if air < self.air_left {
            Some(Why::Air)
        } else {
            None
        }
    }
}

/// How a ghost gets home.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Home {
    /// It glides, from this far off and looking this way.
    Glides { from: Vec3, look: Vec3 },
    /// The picture dims, and it is there ("Reduce motion").
    Dims,
}

/// Somebody out of their body (`EngineState::astral`).
pub(crate) struct Out {
    tuning: Tuning,
    /// To put back when it is over.
    hud: bool,
    /// Where the body's eye was at the last frame, and the plate its numbers are of (engine/eye_plate.rs).
    body: (Vec3, i64),
    /// The health it was left with.
    health: f32,
    /// Seconds since it was left.
    t: f32,
    /// How fast it flies with a key held, metres a second, and how it moves now.
    speed: f32,
    v: Vec3,
    /// How much of the rising out of the body is done, metres back and up.
    risen: Vec3,
    /// On its way home, for how many seconds.
    home: Option<(Home, f32)>,
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// From one way of looking to another, `t` of the way, straight over.
fn between(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    let turn = Quat::from_rotation_arc(a.normalize_or(Vec3::NEG_Z), b.normalize_or(Vec3::NEG_Z));
    Quat::IDENTITY.slerp(turn, t.clamp(0.0, 1.0)) * a
}

/// The way home at `s` of its `whole` seconds: how far off the ghost still is, and the way it looks: to its body first, and in the end
/// the way its body does.
fn on_the_way(from: Vec3, look: Vec3, body_looks: Vec3, s: f32, whole: f32) -> (Vec3, Vec3) {
    let t = (s / whole).clamp(0.0, 1.0);
    let to_body = between(look, -from, smooth(t / 0.35));
    (from * (1.0 - smooth(t)), between(to_body, body_looks, smooth((t - 0.6) / 0.4)))
}

/// Fly for `dt` seconds with `keys` held: the view moves on its leash, through whatever is there.
fn fly(camera: &mut Camera, out: &mut Out, keys: &PhotoKeys, dt: f32) {
    turned(camera, keys);
    let Some(view) = camera.photo else { return };
    let t = &out.tuning;
    out.speed = (out.speed * t.notch.powf(keys.wheel)).clamp(t.slowest_mps, t.fastest_mps);
    let wanted = wish(camera, keys) * out.speed * if keys.fast { t.fast } else { 1.0 };
    // It gathers speed and comes to rest as something light does.
    let gone = if t.gathers_s > 0.0 { 1.0 - (-3.0 * dt / t.gathers_s).exp() } else { 1.0 };
    out.v += (wanted - out.v) * gone;
    if wanted == Vec3::ZERO && out.v.length() < 0.01 {
        out.v = Vec3::ZERO;
    }
    let at = (view.offset + out.v * dt).clamp_length_max(t.leash_m);
    camera.photo = Some(PhotoView { offset: at, ..view });
}

/// Rise out of the body, by itself: the part of it due by `out.t`.
fn rise(camera: &mut Camera, out: &mut Out, still: bool) {
    let r = out.tuning.rises;
    let up = camera.up.normalize_or(Vec3::Y);
    let ahead = camera.forward();
    let level = (ahead - up * ahead.dot(up)).normalize_or(up.any_orthonormal_vector());
    let done = if still || r.over_s <= 0.0 { 1.0 } else { smooth(out.t / r.over_s) };
    let due = (up * r.up_m - level * r.back_m) * done;
    if let Some(view) = &mut camera.photo {
        view.offset += due - out.risen;
        out.risen = due;
    }
}

/// The body's health now.
fn health(state: &EngineState) -> f32 {
    let of_100 = state.game_world.world.query::<(&Health, &Controllable)>().iter().next().map_or(100.0, |(h, _)| 100.0 * h.current / h.max.max(1.0));
    of_100
}

/// Say it in the corner of the screen.
fn say(state: &mut EngineState, words: &'static str) {
    let now = state.egui_ctx.input(|i| i.time);
    state.gui_state.notice(t(words), now);
}

/// Leave the body. True when somebody did.
fn leave(state: &mut EngineState) -> bool {
    if state.astral.is_some() || state.photo.is_some() || !possible(state) {
        return false;
    }
    if state.gui_state.world_people.copresence_active && !state.gui_state.world_people.copresence_solo {
        // Nobody could see you there, so nobody would know that they are watched.
        say(state, "astral.not_shared_yet");
        return false;
    }
    if state.driving_vehicle.is_some() {
        say(state, "astral.not_driving");
        return false;
    }
    let tuning = Tuning::read();
    let eye = state.camera.effective_position();
    state.camera.photo = Some(PhotoView { offset: eye - state.camera.position, yaw: state.camera.yaw, pitch: state.camera.pitch, roll: 0.0 });
    // Nothing held goes on being held: the body stands still.
    state.controller.stop_movement();
    state.controller.photo = Some(PhotoKeys { free: true, ..Default::default() });
    state.data_store.insert("input_state", InputState::default());
    let hud = std::mem::replace(&mut state.gui_state.world.show_hud, false);
    let a = &mut state.gui_state.world.astral;
    *a = Default::default();
    a.out = true;
    state.astral = Some(Out {
        body: (state.camera.position, state.eye_plate.plate),
        health: health(state),
        speed: tuning.speed_mps,
        tuning,
        hud,
        t: 0.0,
        v: Vec3::ZERO,
        risen: Vec3::ZERO,
        home: None,
    });
    true
}

/// Back in the body, at once.
fn back(state: &mut EngineState) {
    let Some(out) = state.astral.take() else { return };
    state.camera.photo = None;
    state.controller.photo = None;
    state.gui_state.world.show_hud = out.hud;
    state.gui_state.world.astral = Default::default();
}

/// The body to where the ghost is, looking as it does.
fn bring_body(state: &mut EngineState) {
    let Some(view) = state.camera.photo else { return };
    let look = state.camera.view_dir();
    back(state);
    if crate::engine::home_plot::aboard(state) {
        let home = state.home_frame();
        let at = home.to_home(state.camera.position + view.offset);
        let look = home.turn_at(at.z).inverse() * look;
        (state.camera.yaw, state.camera.pitch) = humanity_core::dev_travel::look_angles(look.as_dvec3());
        state.put_eye(at);
    } else {
        // Out of the ship the world is moved round the eye, and held at a planet's ground by the place on it.
        let by = view.offset.as_dvec3();
        state.ship_world_pos += by;
        if state.frame_lock_body.is_some() {
            state.frame_lock_anchor += state.frame_lock_last_rot.inverse() * by;
        }
        (state.camera.yaw, state.camera.pitch) = (view.yaw, view.pitch);
    }
    // It falls from there with no speed of its own, and is not hurt: it was put there (camera.rs `body_y`).
    state.surface_vr = 0.0;
}

/// Begin the way home.
fn go_home(state: &mut EngineState) {
    let still = state.gui_state.prefs.settings.reduce_motion;
    let look = state.camera.view_dir();
    let (Some(out), Some(view)) = (&mut state.astral, state.camera.photo) else { return };
    if out.home.is_none() {
        out.home = Some((if still { Home::Dims } else { Home::Glides { from: view.offset, look } }, 0.0));
    }
    state.gui_state.world.astral.asks = false;
}

/// As its key does, for a rig (engine/ipc.rs, "astral"): `leave`, `back`, `pulled`, `bring`.
pub(crate) fn told(state: &mut EngineState, words: &str) -> bool {
    match words.trim() {
        "leave" => leave(state),
        "back" => {
            back(state);
            true
        }
        "pulled" => {
            go_home(state);
            true
        }
        "bring" => {
            bring_body(state);
            true
        }
        _ => false,
    }
}

/// A key while a ghost may want it. True when it took the key, and nothing else may act on it.
pub(crate) fn key(state: &mut EngineState, acts: &[GA], pressed: bool, repeat: bool) -> bool {
    let does = |a: GA| acts.contains(&a);
    if state.astral.is_none() {
        // The key ends the developer's flight too (engine/frame_keys.rs).
        return pressed && !repeat && does(GA::LeaveBody) && !state.gui_state.world_dev.cheat_fly_mode && leave(state);
    }
    // A page over the world has the keys while it is open.
    if state.gui_state.shell.active_page != GuiPage::None {
        return false;
    }
    let asks = &mut state.gui_state.world.astral.asks;
    if does(GA::LeaveBody) {
        if pressed && !repeat {
            *asks = !*asks;
        }
        return true;
    }
    if pressed && !repeat && does(GA::MenuBack) && *asks {
        *asks = false;
        return true;
    }
    for a in acts {
        state.controller.apply_action(*a, pressed);
    }
    // A ghost's hands take hold of nothing, and its body does nothing without it: only the menu and the developer's overlays answer.
    !acts.iter().any(|a| {
        matches!(
            a,
            GA::MenuBack | GA::PerfOverlay | GA::NetworkOverlay | GA::SystemOverlay | GA::DebugConsole | GA::KeymapOverlay | GA::FreeCursor | GA::PlayMark | GA::PhotoMode | GA::CloudSliders
        )
    })
}

/// A mouse button while somebody is out of their body: a ghost's hands take hold of nothing. True when it took it.
pub(crate) fn button(state: &EngineState) -> bool {
    state.astral.is_some() && state.gui_state.shell.active_page == GuiPage::None
}

/// The body went by `moved` since the last frame, in a tram or as a plate of the ring turned under it: the ghost stays where it was.
fn left_behind(camera: &mut Camera, moved: Vec3) {
    if let Some(view) = &mut camera.photo {
        view.offset -= moved;
    }
}

/// Once a frame, after the world has moved and before anything is drawn (engine/photo_mode.rs `run`).
pub(crate) fn run(state: &mut EngineState) {
    let Some(mut out) = state.astral.take() else { return };
    let dt = state.clock.raw_dt.clamp(0.0, 0.1);
    out.t += dt;
    let lost = out.health - health(state);
    let vitals = &state.gui_state.world.vitals;
    // Before the body's numbers have come it has all its air.
    let air = if vitals.oxygen_max > 0.0 { vitals.oxygen / vitals.oxygen_max } else { 1.0 };
    let (at, plate) = (state.camera.position, state.eye_plate.plate);
    // Over a joint of the ring the numbers are the next plate's: that is no move (engine/eye_plate.rs turned the view with them).
    let moved = if plate == out.body.1 { at - out.body.0 } else { Vec3::ZERO };
    out.body = (at, plate);
    left_behind(&mut state.camera, moved);
    let gone = !(possible(state) || state.gui_state.shell.active_page != GuiPage::None && state.world_loaded);
    let pulled = if out.home.is_none() { out.tuning.pulls(lost, air, moved.length()) } else { None };
    let still = state.gui_state.prefs.settings.reduce_motion;
    let answer = state.gui_state.world.astral.answer.take();
    let may_bring = state.gui_state.cheats_active(&state.theme);
    state.gui_state.world.astral.may_bring = may_bring;
    let keys = state.controller.take_photo_keys().unwrap_or_default();
    match (gone, answer) {
        (true, _) | (_, Some(Answer::Now)) => {
            state.astral = Some(out);
            return back(state);
        }
        (_, Some(Answer::BringBody)) if may_bring => {
            state.astral = Some(out);
            return bring_body(state);
        }
        (_, Some(Answer::Pulled)) => {
            state.astral = Some(out);
            go_home(state);
            let Some(o) = state.astral.take() else { return };
            out = o;
        }
        _ => {}
    }
    if let Some(why) = pulled {
        state.astral = Some(out);
        go_home(state);
        say(state, why.words());
        let Some(o) = state.astral.take() else { return };
        out = o;
    }
    let mut there = smooth(out.t / SHOWS_S);
    match &mut out.home {
        None => {
            if !state.gui_state.world.astral.asks {
                rise(&mut state.camera, &mut out, still);
                fly(&mut state.camera, &mut out, &keys, dt);
            }
        }
        Some((how, s)) => {
            *s += dt;
            let (whole, s) = (if *how == Home::Dims { out.tuning.dims_s } else { out.tuning.back_s }, *s);
            if s >= whole {
                state.astral = Some(out);
                return back(state);
            }
            match *how {
                Home::Glides { from, look } => {
                    let body_looks = state.camera.forward();
                    let (offset, look) = on_the_way(from, look, body_looks, s, whole);
                    out.v = (offset - state.camera.photo.map_or(offset, |v| v.offset)) / dt.max(1.0e-3);
                    if let Some(view) = &mut state.camera.photo {
                        view.offset = offset;
                    }
                    state.camera.photo_looks(Some(look));
                    there *= smooth((whole - s) / SHOWS_S.min(0.5 * whole));
                }
                // Darker for the first half, home in the dark, and light again.
                Home::Dims => {
                    if s > 0.5 * whole {
                        if let Some(view) = &mut state.camera.photo {
                            (view.offset, view.yaw, view.pitch) = (Vec3::ZERO, state.camera.yaw, state.camera.pitch);
                        }
                        there = 0.0;
                    }
                    state.gui_state.world.astral.dim = smooth(1.0 - (2.0 * s / whole - 1.0).abs());
                }
            }
        }
    }
    let view = state.camera.photo.unwrap_or(PhotoView { offset: Vec3::ZERO, yaw: 0.0, pitch: 0.0, roll: 0.0 });
    let a = &mut state.gui_state.world.astral;
    (a.off_m, a.speed_mps) = (view.offset.length(), out.speed);
    let ahead = state.camera.view_dir();
    let mut marks = vec![("enter".to_string(), 0.0)];
    if let Some((Home::Glides { .. }, s)) = out.home {
        marks.push(("sink".to_string(), out.t - s));
    }
    // From chest to chest; with "Reduce motion" it hangs still.
    let seen_up = state.camera.view_matrix().row(1).truncate();
    let thread = out.tuning.thread.lights(-view.offset - state.camera.up * CHEST_M, seen_up, if still { 0.0 } else { out.t });
    state.ghost.told = Some(Told {
        from_camera: ahead * state.ghost.back_m,
        ahead,
        up: seen_up,
        stands: Vec3::Y,
        way: out.v.normalize_or(ahead),
        pace: (out.v.length() / (out.tuning.speed_mps * out.tuning.fast)).min(1.0),
        marks,
        t: out.t,
        glass_m: None,
        sleeper: out.home.is_some().then_some(-view.offset),
        color: None,
        there,
        thread,
    });
    state.astral = Some(out);
}

#[cfg(test)]
#[path = "astral_tests.rs"]
mod tests;
