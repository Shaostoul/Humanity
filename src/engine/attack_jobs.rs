//! THE JOBS OF AN ATTACK, ABOARD (alien invasions rung 3a, 2026-12-22; docs/design/alien-invasions.md,
//! sections 3.5 and 10). `humanity_systems::attack_jobs` knows what there is to do and does it; this
//! is where a person meets it: standing at the inside of the door and facing it (`frame`, once a
//! frame), the Use key (`activate`), the braces across the door (`push_braces`) and the sparks
//! (`sparks`).
//!
//! Its cost with no attack on and no door broken: two looks into the data store a frame.

use glam::Vec3;
use humanity_core::input::bindings::{pretty_key_name, GameAction};
use humanity_systems::attack_jobs::{self as jobs, Fighting, Jobs};
use humanity_systems::attacks::{self, AttackGround, Attacks, Way, Ways};

use crate::engine::state::EngineState;
use crate::gui::areas::world::JobView;

/// How near the inside of the door a person has to stand, metres, and how squarely they face it (a
/// cosine: 60 degrees either way).
const REACH_M: f32 = 2.2;
const FACING_COS: f64 = 0.5;
/// How high up the door they look, metres.
const LOOK_AT_M: f32 = 1.2;
/// A brace: how thick, how far in from the door, how far past its sides, and how far apart they go up.
const BRACE_M: f32 = 0.09;
const BRACE_IN_M: f32 = 0.16;
const BRACE_PAST_M: f32 = 0.25;
const BRACE_UP_M: f32 = 0.28;

/// Every way in with its ground, and how things stand; None in a world that has no attacks.
fn at_the_ways<R>(state: &EngineState, f: impl FnOnce(&mut Attacks, &Ways, &AttackGround, &Jobs) -> R) -> Option<R> {
    let d = &state.data_store;
    let (ways, ground, all) = (d.get::<Ways>(attacks::WAYS_KEY)?, d.get::<AttackGround>(AttackGround::KEY)?, d.get::<Jobs>(jobs::KEY)?);
    attacks::with(d, |a| f(a, ways, ground, all))
}

/// Is a person with their feet at `feet`, looking from `eye` along `look`, at the inside of `way`?
/// All of it in the home's metres.
fn at_it(ground: &AttackGround, way: &Way, feet: Vec3, eye: Vec3, look: Vec3) -> bool {
    let (Some(inside), Some(outside), Some(door)) = (ground.at(way, way.inside), ground.at(way, way.outside), ground.at(way, way.door)) else { return false };
    let flat = |v: Vec3| glam::Vec2::new(v.x, v.z);
    // On the inside: the door stands between them and where the attackers do.
    flat(feet - door).dot(flat(outside - door)) < 0.0
        && (feet.y - door.y).abs() < 1.5
        && flat(feet).distance(flat(inside)) < REACH_M
        && crate::engine::death_pack::faces(eye.as_dvec3(), look.as_dvec3(), (door + Vec3::Y * LOOK_AT_M).as_dvec3(), 6.0, FACING_COS).is_some()
}

/// Once a frame, with the other walk-up prompts: what there is to do where the person stands. Work
/// they have walked away from stops.
pub(crate) fn frame(state: &mut EngineState) {
    let here = place(state);
    let view = here.and_then(|(feet, eye, look)| {
        at_the_ways(state, |a, ways, ground, all| {
            if a.now.is_none() && a.broken.is_empty() {
                return None;
            }
            let way = ways.ways.iter().find(|w| at_it(ground, w, feet, eye, look))?;
            let job = jobs::offer(a, all, way, ground.fighting)?;
            let work = a.work.as_ref().filter(|w| w.way == way.id && w.job == job.id);
            Some((way.id.clone(), work.is_some(), job.what.clone(), job.why.clone(), job.sparks, work.map_or(0.0, |w| w.done_s), job.work_s))
        })?
    });
    let at_work = view.as_ref().is_some_and(|v| v.1);
    if !at_work {
        attacks::with(&state.data_store, |a| {
            if a.work.is_some() {
                jobs::stop(a);
            }
        });
    }
    let key = pretty_key_name(state.gui_state.prefs.keybinds.pair(GameAction::Interact).0);
    state.gui_state.world.attack_job = view.map(|(way, working, what, why, sparks, done_s, work_s)| JobView {
        way,
        what: humanity_core::i18n::t_dyn(&what).to_string(),
        why: humanity_core::i18n::t_dyn(&why).to_string(),
        key: key.to_string(),
        left_s: (work_s - done_s).max(0.0),
        done: working.then_some((done_s / work_s).clamp(0.0, 1.0)),
        sparks,
    });
}

/// The person's feet, eye and look in the home's metres; None off the ship, dead, or with a page open.
fn place(state: &EngineState) -> Option<(Vec3, Vec3, Vec3)> {
    if !state.aboard_station || state.gui_state.world.player_death_cause.is_some() {
        return None;
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    Some((feet, feet + Vec3::Y * 1.6, state.camera.forward()))
}

/// The Use key at the door: start what there is to do, or stop doing it. False when there is nothing,
/// so the key goes on to what comes after.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    let Some(view) = state.gui_state.world.attack_job.clone() else { return false };
    at_the_ways(state, |a, ways, ground, all| {
        if view.done.is_some() {
            jobs::stop(a);
            return true;
        }
        ways.get(&view.way).is_some_and(|way| jobs::start(a, all, way, ground.fighting))
    })
    .unwrap_or(false)
}

/// The setting, for `attacks::refresh`.
pub(crate) fn fighting(state: &EngineState) -> Fighting {
    Fighting::from_level(state.gui_state.prefs.settings.level("fighting")).unwrap_or_default()
}

/// Where the sparks fly while somebody grinds or welds, in the picture's own metres.
pub(crate) fn sparks(state: &EngineState) -> Option<Vec3> {
    let job = state.gui_state.world.attack_job.as_ref().filter(|j| j.sparks && j.done.is_some())?;
    let at = at_the_ways(state, |_, ways, ground, _| {
        let way = ways.get(&job.way)?;
        // Near enough to the edge of the opening on the person's side.
        Some(ground.at(way, way.door)?.lerp(ground.at(way, way.inside)?, 0.2) + Vec3::Y * LOOK_AT_M)
    })??;
    Some(state.home_frame().to_render(at))
}

/// The braces across a door, on its inside: one bar for each, from the floor up.
pub(crate) fn push_braces(state: &mut EngineState, out: &mut Vec<crate::renderer::RenderObject>) {
    let Some((n, door, inside)) = at_the_ways(state, |a, ways, ground, all| {
        let now = a.now.as_ref()?;
        let way = ways.get(&now.way)?;
        Some((jobs::braces(now, all, way), ground.at(way, way.door)?, ground.at(way, way.inside)?))
    })
    .flatten()
    .filter(|b| b.0 > 0) else {
        return;
    };
    let Some((p, _)) = crate::engine::attacks::door_at(state, door).and_then(|i| state.door_panels.get(i)) else { return };
    let normal = p.rotation * Vec3::Z;
    let side = if normal.dot(inside - door) < 0.0 { -1.0 } else { 1.0 };
    let (center, rotation) = (p.center + normal * side * BRACE_IN_M, p.rotation);
    let scale = Vec3::new(p.size.x + BRACE_PAST_M * 2.0, BRACE_M, BRACE_M);
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (mesh, material) = *state.attack_brace.get_or_insert_with(|| {
        (
            gpu.renderer.add_mesh(crate::renderer::mesh::Mesh::box_xyz(&gpu.renderer.device, 1.0, 1.0, 1.0)),
            // Bare steel.
            gpu.renderer.add_material_full([0.56, 0.57, 0.58, 1.0], 0.9, 0.45, 0.0, 0.0),
        )
    });
    out.extend((0..n).map(|i| crate::renderer::RenderObject {
        position: center + Vec3::Y * (BRACE_UP_M * (i as f32 + 0.8)),
        rotation,
        scale,
        mesh,
        material,
        fade: 0.0,
    }));
}

#[cfg(test)]
#[path = "attack_jobs_tests.rs"]
mod tests;
