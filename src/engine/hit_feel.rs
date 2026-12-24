//! HOW A HIT FEELS, ON THIS COMPUTER (2026-12-23; docs/design/alien-invasions.md, section 14).
//! `humanity_systems::hit_feel` works out what each hit does; this is where it reaches the person, once
//! a frame after the systems: the shift of the picture (`Camera::hit_shift`, which nothing but the
//! drawing reads), the sounds (engine/sfx.rs), the marks at the edge of the screen
//! (gui/pages/hud_hit.rs), the dust and sparks where it lands (engine/effects.rs `hits`), and an arm that
//! swings (`AnimationRuntime::gesture`). A creature's lean, its
//! lighter colour and its fall are read as it is drawn ([`body`], engine/frame_lists_world.rs).
//!
//! With nothing hit it costs one lock and a look at the creatures.

use std::sync::Mutex;

use glam::{Quat, Vec3};
use humanity_core::ecs::components::Name;
use humanity_systems::hit_feel::{Hit, HitFeel, Mark, What, KEY, KEY_HITS};
use humanity_systems::{ai::Raider, species::MadeOf};

use crate::engine::animation::{crew_key, FigureKey};
use crate::engine::state::EngineState;
use crate::gui::areas::world::HitMark;

/// How long a creature takes to fall over, seconds. It lands as its fall is heard (`died`'s `after_s` in
/// data/combat/hit_feel.ron).
const FALL_S: f32 = 0.45;
/// How far a creature leans back as it draws back to strike, radians.
const DRAWN_BACK: f32 = 0.14;
/// How many shades of lighter a body can be: each is a material, made once.
const SHADES: f32 = 4.0;

/// The strength of the movement, 0 to 1: the person's Camera shake, and none with Reduce motion.
fn strength(state: &EngineState) -> f32 {
    let s = &state.gui_state.prefs.settings;
    if s.reduce_motion { 0.0 } else { s.camera_shake.clamp(0.0, 1.0) }
}

/// Take the hits since the last frame, and move everything that can be felt on by this one.
/// `now_s` is the clock the HUD's status line is timed by.
pub(crate) fn frame(state: &mut EngineState, now_s: f64) {
    let mut hits = state.data_store.get::<Mutex<Vec<Hit>>>(KEY_HITS).and_then(|m| m.lock().ok().map(|mut h| std::mem::take(&mut *h))).unwrap_or_default();
    let feet = crate::engine::creature_ground::player_feet(state);
    let strength = strength(state);
    // A door of the ship is not near anybody standing on a planet.
    hits.retain(|h| state.aboard_station || !matches!(h.what, What::DoorHit | What::DoorEaten | What::DoorGave));
    let Some(data) = state.data_store.get::<HitFeel>(KEY) else { return };
    hits.extend(state.hit_feel.steps(&state.game_world.world, data, feet));
    let swung = std::mem::take(&mut state.swung);
    if swung {
        let id = if state.swings_a_thing { "swing" } else { "strike" };
        state.animation.gesture(FigureKey::Me, id, data.event(What::Given).after_s);
    }
    for h in &hits {
        let after = data.event(h.what).after_s;
        if let Some(figure) = h.by.and_then(|e| figure(&state.game_world.world, e)) {
            state.animation.gesture(figure, "strike", after);
        }
        if let Some(figure) = h.struck.and_then(|e| figure(&state.game_world.world, e)) {
            state.animation.gesture(figure, "struck", 0.0);
        }
        if h.what == What::Taken {
            state.animation.gesture(FigureKey::Me, "struck", 0.0);
        }
        if let (What::Died, Some(name)) = (h.what, h.struck.and_then(|e| state.game_world.world.get::<&Name>(e).ok().map(|n| n.0.clone()))) {
            state.gui_state.acting.ability_status = humanity_core::i18n::tf("combat.died", &[("target", &name)]);
            state.gui_state.acting.ability_status_at = now_s;
        }
    }
    state.hit_feel.take(hits, data, feet);
    let still = state.gui_state.prefs.settings.reduce_motion;
    let of = |e| family(&state.game_world.world, e);
    let flash = || crate::renderer::flash_guard::may_flash(still);
    state.pending_hit_sfx.extend(state.hit_feel.step(state.clock.dt, data, state.swings_a_thing, of, flash));
    let shift = state.hit_feel.shift(data, strength);
    let marks = state.hit_feel.marks(feet);
    let turn = state.home_frame().rot;
    state.camera.hit_shift = turn * shift;
    let (ahead, right) = {
        let r = state.camera.right();
        (state.camera.up.cross(r), r)
    };
    state.gui_state.world.hit_marks = marks.iter().map(|m| mark(m, turn, ahead, right)).collect();
    crate::engine::effects::hits(state);
}

/// Where a mark goes round the edge of the screen: 0 is ahead, turning right.
fn mark(m: &Mark, turn: Quat, ahead: Vec3, right: Vec3) -> HitMark {
    let to = turn * m.toward;
    HitMark { bearing: to.dot(right).atan2(to.dot(ahead)), strength: m.strength, hit: m.what == What::Taken }
}

/// The figure `e` is drawn as, if it is somebody's: one of the crew, or another player.
fn figure(world: &hecs::World, e: hecs::Entity) -> Option<FigureKey> {
    crew_key(world, e).or_else(|| world.get::<&crate::net::sync::RemotePlayer>(e).ok().map(|r| FigureKey::Player(r.player_id)))
}

/// How a creature's body is drawn this frame, about its feet: how it is turned besides the way it faces,
/// how far it is raised (a body on its side lies on the ground), and its colour.
pub(crate) struct BodyNow {
    pub lean: Quat,
    pub roll: Quat,
    pub up_m: f32,
    pub tint: [f32; 3],
}

/// The family of the species `e` is one of, if it is of one that is made from parts. Whoever plays one in a drill is one of the crew.
pub(crate) fn family(world: &hecs::World, e: hecs::Entity) -> Option<String> {
    let made = world.get::<&MadeOf>(e).ok()?;
    world.get::<&Raider>(e).is_err().then(|| made.0.family.clone())
}

/// The body of creature `e`, `side` metres across, `dead_s` seconds after it died.
pub(crate) fn body(state: &EngineState, e: hecs::Entity, side: f32, tint: [f32; 3], dead_s: Option<f32>) -> BodyNow {
    let still = state.gui_state.prefs.settings.reduce_motion;
    let mut now = body_now(side, tint, dead_s, state.hit_feel.lean(e), state.hit_feel.lighter(e), still);
    let back = state.creature_voices.drawn_back(e) * DRAWN_BACK;
    if back > 0.0 && !still && dead_s.is_none() {
        let ahead = state.game_world.world.get::<&humanity_core::ecs::components::Transform>(e).map_or(Vec3::Z, |tf| tf.rotation * Vec3::Z);
        now.lean *= Quat::from_axis_angle(Vec3::Y.cross(ahead).normalize_or(Vec3::X), -back);
    }
    now
}

fn body_now(side: f32, tint: [f32; 3], dead_s: Option<f32>, lean: Option<(Vec3, f32)>, lighter: f32, still: bool) -> BodyNow {
    // It tips over slowly at first, as a thing that falls does.
    let fallen = dead_s.map_or(0.0, |s| if still { 1.0 } else { (s / FALL_S).clamp(0.0, 1.0).powi(2) });
    let roll = fallen * std::f32::consts::FRAC_PI_2;
    let lean = lean.filter(|_| !still && dead_s.is_none());
    let lighter = (lighter * SHADES).round() / SHADES;
    BodyNow {
        lean: lean.map_or(Quat::IDENTITY, |(way, by)| Quat::from_axis_angle(Vec3::Y.cross(way).normalize_or(Vec3::X), by)),
        roll: Quat::from_rotation_z(roll),
        up_m: side * 0.45 * roll.sin(),
        tint: tint.map(|c| c + (1.0 - c) * lighter),
    }
}

/// Feel one hit that nobody gave, for the rigs: "what,share of full health", from 2 m ahead.
pub(crate) fn try_one(state: &mut EngineState, words: &str) -> &'static str {
    let (what, share) = words.split_once(',').unwrap_or((words, "0.1"));
    let (Ok(what), Ok(share)) = (ron::from_str::<What>(what), share.trim().parse::<f32>()) else { return "not understood" };
    let feet = crate::engine::creature_ground::player_feet(state);
    let ahead = state.home_frame().rot.inverse() * state.camera.forward();
    let there = feet + Vec3::new(ahead.x, 0.0, ahead.z).normalize_or_zero() * 2.0;
    let (at, from) = if what == What::Taken { (feet, there) } else { (there, feet) };
    humanity_systems::hit_feel::push(&state.data_store, Hit { from: Some(from), share, ..Hit::new(what, at) });
    if matches!(what, What::Given | What::Missed) {
        state.swung = true;
    }
    "felt"
}

/// For the rigs (engine/ipc.rs `recorder_frame`).
pub(crate) fn json(state: &EngineState) -> serde_json::Value {
    let s = state.camera.hit_shift;
    serde_json::json!({ "shift_mm": s.length() * 1000.0, "marks": state.gui_state.world.hit_marks.iter().map(|m| m.bearing.to_degrees()).collect::<Vec<_>>() })
}

#[cfg(test)]
#[path = "hit_feel_tests.rs"]
mod tests;
