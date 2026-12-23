//! THE JOBS OF AN ATTACK, ABOARD (alien invasions rungs 3a and 3b, 2026-12-22; docs/design/alien-invasions.md,
//! sections 3.5 and 10). `humanity_systems::attack_jobs` knows what there is to do and does it; this
//! is where a person meets it: standing at the inside of the door, or at one of the hurt, and facing it
//! (`frame`, once a frame), the Use key (`activate`), the braces across the door (`push_braces`), the
//! sparks (`sparks`) and the hurt crew sitting where they were taken (`the_hurt`, `seated`).
//!
//! Its cost with no attack on, no door broken and nobody hurt: a few looks into the data store a frame.

use glam::Vec3;
use humanity_core::input::bindings::{pretty_key_name, GameAction};
use humanity_systems::attack_jobs::{self as jobs, Fighting, Hurt, Jobs, Target};
use humanity_systems::attacks::{self, AttackGround, Attacks, Way, Ways};

use crate::engine::state::EngineState;
use crate::gui::areas::world::JobView;

/// How near the inside of the door a person has to stand, metres, and how squarely they face it (a
/// cosine: 60 degrees either way).
const REACH_M: f32 = 2.2;
const FACING_COS: f64 = 0.5;
/// How high up the door they look, metres.
const LOOK_AT_M: f32 = 1.2;
/// How near one of the hurt a person has to be to see to them, how high up they look, and how near a
/// chair has to be to its `seats` point to be that chair, metres.
const PATIENT_M: f32 = 1.9;
const PATIENT_UP_M: f32 = 0.9;
const SEAT_M: f32 = 1.0;
/// How near the hurt have their rings on the HUD, metres: the whole of the mall.
const HURT_SHOWN_M: f32 = 90.0;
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

/// Where one of the hurt sits: the way's seat, on its floor, in the home's metres.
fn seat_of(ground: &AttackGround, ways: &Ways, h: &Hurt) -> Option<Vec3> {
    let way = ways.get(&h.way)?;
    ground.at(way, *way.seats.get(h.seat)?)
}

/// Is that person near the one sitting at `seat`, and facing them?
fn at_them(seat: Vec3, feet: Vec3, eye: Vec3, look: Vec3) -> bool {
    (seat.y - feet.y).abs() < 1.0
        && crate::engine::death_pack::faces(eye.as_dvec3(), look.as_dvec3(), (seat + Vec3::Y * PATIENT_UP_M).as_dvec3(), f64::from(PATIENT_M) + 0.7, FACING_COS).is_some()
        && glam::Vec2::new(seat.x - feet.x, seat.z - feet.z).length() < PATIENT_M
}

/// Once a frame, with the other walk-up prompts: what there is to do where the person stands. Work
/// they have walked away from stops.
pub(crate) fn frame(state: &mut EngineState) {
    let here = place(state);
    let view = here.and_then(|(feet, eye, look)| {
        at_the_ways(state, |a, ways, ground, all| {
            if a.now.is_none() && a.broken.is_empty() && a.hurt.is_empty() {
                return None;
            }
            let them = a.hurt.iter().filter(|h| h.well_s.is_none()).find(|h| seat_of(ground, ways, h).is_some_and(|s| at_them(s, feet, eye, look)));
            let target = match them {
                Some(h) => Target::Hurt(h.name.clone()),
                None => Target::Door(ways.ways.iter().find(|w| at_it(ground, w, feet, eye, look))?.id.clone()),
            };
            let job = jobs::offer(a, all, ways, &target, ground.fighting)?;
            let work = a.work.as_ref().filter(|w| w.at == target && w.job == job.id);
            Some((target, work.is_some(), job.what.clone(), job.why.clone(), job.sparks, work.map_or(0.0, |w| w.done_s), job.work_s))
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
    state.gui_state.world.attack_job = view.map(|(at, working, what, why, sparks, done_s, work_s)| JobView {
        what: match &at {
            Target::Hurt(who) => humanity_core::words::labelled(who, humanity_core::i18n::t_dyn(&what)),
            Target::Door(_) => humanity_core::i18n::t_dyn(&what).to_string(),
        },
        at,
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

/// The Use key at the door, or at one of the hurt: start what there is to do, or stop doing it. False when there is nothing,
/// so the key goes on to what comes after.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    let Some(view) = state.gui_state.world.attack_job.clone() else { return false };
    at_the_ways(state, |a, ways, ground, all| {
        if view.done.is_some() {
            jobs::stop(a);
            return true;
        }
        jobs::start(a, all, ways, &view.at, ground.fighting)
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
        let Target::Door(way) = &job.at else { return None };
        let way = ways.get(way)?;
        // Near enough to the edge of the opening on the person's side.
        Some(ground.at(way, way.door)?.lerp(ground.at(way, way.inside)?, 0.2) + Vec3::Y * LOOK_AT_M)
    })??;
    Some(state.home_frame().to_render(at))
}

/// The crew who are hurt, or have just been seen to: who they are, what to say of them (nothing once
/// they are well) and where they sit, in the home's metres.
pub(crate) fn the_hurt(state: &EngineState) -> Vec<(String, Option<String>, Vec3)> {
    at_the_ways(state, |a, ways, ground, all| {
        let one = |h: &Hurt| {
            let says = h.well_s.is_none().then(|| humanity_core::i18n::t_dyn(jobs::says(all, &h.hurt)).to_string());
            Some((h.name.clone(), says, seat_of(ground, ways, h)?))
        };
        a.hurt.iter().filter_map(one).collect()
    })
    .unwrap_or_default()
}

/// The hurt on their chairs, for the frame's people (engine/animation.rs `gather`): each by a number
/// that is theirs from frame to frame, and the seat they are on.
pub(crate) fn seated(state: &EngineState, lib: &humanity_animation::CharacterLibrary) -> Vec<(u64, crate::engine::interact::Placed)> {
    let hurt = the_hurt(state);
    if hurt.is_empty() {
        return Vec::new();
    }
    let Some(seat) = lib.anchors.index("chair_seat") else { return Vec::new() };
    // Far from the numbers the server gives its crew (and from u64's end: figure_seed adds to it).
    let key = |name: &str| name.bytes().fold(0_u64, |k, b| (k ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)) >> 2 | 1 << 62;
    hurt.iter().filter_map(|(name, _, at)| Some((key(name), crate::engine::interact::machine_anchor_near(state, lib, seat, *at, SEAT_M)?))).collect()
}

/// The rings on the HUD: each of the hurt who waits, with what is wrong with them.
pub(crate) fn push_marks(state: &mut EngineState, feet: Vec3) {
    for (name, says, at) in the_hurt(state) {
        let Some(says) = says.filter(|_| at.distance(feet) < HURT_SHOWN_M) else { continue };
        let mark = (humanity_core::words::labelled(name, says), state.home_frame().to_render(at + Vec3::Y * 1.3), f64::from(at.distance(feet)));
        state.gui_state.world.target_markers.push(mark);
    }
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
