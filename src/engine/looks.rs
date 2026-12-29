//! What is done to the finished picture this frame (2026-12-22, docs/design/visual-effects.md, blocks 6
//! and 7): the look a person chose or an effect puts on it for a moment, what is warm for the heat view,
//! and the line round what the use key would work on. `renderer/effect_looks.rs` draws it.
//!
//! The line is round the very thing the words at the crosshair speak of, so it reads the same targets the
//! prompts do (engine/frame_look_env.rs). While the reveal key is held it is round everything usable near.

use glam::Vec3;
use humanity_core::ecs::components::{Creature, Dead, MachineType, PowerConsumer, Transform, Vehicle};

use crate::engine::state::EngineState;
use crate::net::sync::{RemoteNpc, RemotePlayer};
use crate::renderer::effect_looks::{all, standing, Finish, Outlined, Warm, HEAT, MOST_WARM};
use crate::renderer::particles::Frames;

/// How near something is when holding the reveal key shows it, metres.
const REVEAL_M: f32 = 14.0;
/// This frame's.
pub(crate) fn finish(state: &EngineState, frames: &Frames) -> Finish {
    let still = state.gui_state.prefs.settings.reduce_motion;
    let moment = state.effects.player.look(state.gui_state.prefs.settings.soft_light(), |play| state.effects.is_anothers(play), |space| crate::engine::effects::eye_in(state, space));
    let look = all().now(&state.gui_state.prefs.settings.look, moment, still);
    let warm = if look.is_some_and(|l| l[HEAT] > 0.0) { warm(state, frames) } else { Vec::new() };
    let accent = state.theme.accent();
    Finish {
        look,
        // Sixteen steps a second, as film grain has, and none with Reduce motion.
        clock: if still { 0.0 } else { (state.start_time.elapsed().as_secs_f64() * 16.0).floor().rem_euclid(1024.0) as f32 },
        warm,
        outlined: if state.gui_state.prefs.settings.outlines { outlined(state) } else { Vec::new() },
        outline: [accent.r(), accent.g(), accent.b()].map(|c| f32::from(c) / 255.0),
    }
}

/// What to draw the line round.
fn outlined(state: &EngineState) -> Vec<Outlined> {
    let g = &state.gui_state;
    if g.shell.active_page != crate::gui::GuiPage::None || g.build.showroom_active || g.build.construction_active || g.build.build_placing.is_some() || state.driving_vehicle.is_some() {
        return Vec::new();
    }
    let home = state.home_frame();
    let eye = state.eye_home();
    let all = g.chat.reveal_held;
    let near = |at: Vec3| all && at.distance(eye) < REVEAL_M;
    let world = &state.game_world.world;
    let slid = crate::engine::home_meshes::slid_chairs(state);
    let mut out: Vec<Outlined> = (0..state.machine_objects.len())
        .filter(|i| g.homes.targeted_machine == Some(*i) || near(state.machine_objects[*i].2))
        .flat_map(|i| crate::engine::home_meshes::machine_whole(state, i, &slid))
        .map(|mut o| {
            (o.position, o.rotation) = (home.to_render(o.position), home.turn_at(o.position.z) * o.rotation);
            Outlined::Thing(o)
        })
        .collect();
    let mut around = |at: Vec3, reach_m: f32| out.push(Outlined::Near { at: home.to_render(at), reach_m });
    for (npc, tf) in world.query::<(&RemoteNpc, &Transform)>().iter() {
        let speaks = !(npc.dialog.is_empty() && npc.greetings.is_empty());
        if g.world_people.targeted_npc == Some(npc.entity_id) || (speaks && near(tf.position)) {
            around(tf.position, 1.1);
        }
    }
    for (e, (c, tf)) in world.query::<(hecs::Entity, (&Creature, &Transform))>().iter() {
        if state.targeted_livestock == Some(e) || near(tf.position) {
            around(tf.position + Vec3::Y * c.body_side * 0.8, c.body_side * 1.5);
        }
    }
    for (e, (_, tf)) in world.query::<(hecs::Entity, (&Vehicle, &Transform))>().iter() {
        if state.targeted_vehicle == Some(e) || near(tf.position) {
            around(tf.position + Vec3::Y * 0.8, 3.2);
        }
    }
    out
}

/// What is warm near the player, the nearest first.
fn warm(state: &EngineState, frames: &Frames) -> Vec<Warm> {
    let world = &state.game_world.world;
    let eye = state.camera.seen_from();
    let home = state.home_frame();
    let mut all: Vec<Warm> = crate::engine::effects::fires(state, frames).into_iter().map(|(foot, up)| standing(foot, up, 1.0, 0.55, 1.0)).collect();
    let mut add = |foot: Vec3, tall: f32, reach_m: f32, warmth: f32| all.push(standing(home.to_render(foot), home.turn_at(foot.z) * Vec3::Y, tall, reach_m, warmth));
    // Where a crew member is, is over their feet; where a player is, is their eye.
    for (tf, _) in world.query::<(&Transform, &RemoteNpc)>().iter() {
        add(tf.position - Vec3::Y * crate::engine::animation::CREW_POSITION_OVER_FEET_M, 1.8, 0.38, 0.78);
    }
    for (tf, _) in world.query::<(&Transform, &RemotePlayer)>().iter() {
        add(tf.position - Vec3::Y * humanity_core::ecs::components::EYE_HEIGHT_M as f32, 1.8, 0.38, 0.78);
    }
    for (c, tf, dead) in world.query::<(&Creature, &Transform, Option<&Dead>)>().iter() {
        add(tf.position, c.body_side * 1.5, c.body_side, if dead.is_some() { 0.3 } else { 0.74 });
    }
    for (_, power, tf) in world.query::<(&MachineType, &PowerConsumer, &Transform)>().iter() {
        if power.enabled && power.draw_watts > 5.0 {
            // Warmer the more it draws: a lamp is barely, an oven is hot.
            add(tf.position, 1.0, 0.5, 0.3 + 0.6 * (power.draw_watts / 2_000.0).min(1.0));
        }
    }
    let away = |w: &Warm| Vec3::from(w.foot).distance_squared(eye);
    all.sort_by(|a, b| away(a).total_cmp(&away(b)));
    all.truncate(MOST_WARM);
    all
}

/// The showcase verb, for the rigs and for pictures: `{"look":"cartoon"}`, `{"look":""}`.
pub(crate) fn dev_verb(state: &mut EngineState, look: &str) -> String {
    let known = all();
    state.gui_state.prefs.settings.look = look.to_string();
    if look.is_empty() || known.looks.contains_key(look) { format!("look {look:?}") } else { format!("no such look; there are {:?}", known.looks.keys()) }
}
