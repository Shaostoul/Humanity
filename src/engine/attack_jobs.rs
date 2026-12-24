//! THE JOBS OF AN ATTACK, ABOARD (alien invasions rungs 3a and 3b, 2026-12-22; docs/design/alien-invasions.md,
//! sections 3.5 and 10). `humanity_systems::attack_jobs` knows what there is to do and does it; this
//! is where a person meets it: standing at the inside of the door, at one of the hurt, at a guard gun's cabinet or at a switch by it and
//! facing it, at a mark in the yard for what is put out for them, at a nest or a door of a part of the ship that is theirs, at a
//! cabinet that something is in, at a patch of what grows, or in a fire drill at the extinguisher and before the pretended fire
//! (`frame`, once a frame), the Use key (`activate`), the braces across the door and the plate on its
//! torn frame (`push_steel`), the sparks (`sparks`) and the hurt crew sitting where they were taken (`the_hurt`, `seated`).
//!
//! IN A SERVER'S WORLD the work starts here at once, as in your own, and the server is asked for it in the same
//! moment (`ask`): it checks where the person stands, and its next word says whether they are at it.
//!
//! Its cost with no attack on, no door broken and nobody hurt: a few looks into the data store a frame.

use glam::Vec3;
use humanity_core::input::bindings::{pretty_key_name, GameAction};
use humanity_systems::attack_jobs::{self as jobs, Fighting, Hurt, Jobs, Target};
use humanity_systems::attacks::{self, AttackGround, Attacks, Way, Ways, ME};

use crate::engine::attack_controls::STARTING;
use crate::engine::attack_guns::{can_aim, Aim};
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
/// The plate over a torn frame: its width, height and thickness, how high its middle is, how far in from
/// the door it lies (on the frame's own boards), and how far it reaches into the opening.
const PLATE_M: Vec3 = Vec3::new(0.30, 0.50, 0.03);
const PLATE_UP_M: f32 = 1.1;
const PLATE_IN_M: f32 = 0.112;
const PLATE_PAST_M: f32 = 0.02;
/// How high over a chair's floor the ring of whoever is hurt there floats: clear of their head and of the
/// chair's own label.
const RING_UP_M: f32 = 1.65;

/// What a cabinet says while somebody else is at the gun.
const GUN_THEIRS: &str = "attack.gun_theirs";
/// Why a patch of what grows is better left where it is for now: it would come back.
const TOO_DAMP: &str = "attack.growth.too_damp";
/// What a mark says to somebody who has nothing to put on it.
const NO_GIFT: &str = "attack.gift_none";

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

/// Is that person near the one sitting at `seat`, and facing them?
fn at_them(seat: Vec3, feet: Vec3, eye: Vec3, look: Vec3) -> bool {
    (seat.y - feet.y).abs() < 1.0
        && crate::engine::death_pack::faces(eye.as_dvec3(), look.as_dvec3(), (seat + Vec3::Y * PATIENT_UP_M).as_dvec3(), f64::from(PATIENT_M) + 0.7, FACING_COS).is_some()
        && glam::Vec2::new(seat.x - feet.x, seat.z - feet.z).length() < PATIENT_M
}

/// Once a frame, with the other walk-up prompts: what there is to do where the person stands. Work
/// they have walked away from stops.
pub(crate) fn frame(state: &mut EngineState) {
    let (here, me) = (place(state), crate::engine::attack_guns::me(state));
    let view = here.and_then(|(feet, eye, look)| {
        at_the_ways(state, |a, ways, ground, all| {
            if a.now.is_none() && a.broken.is_empty() && a.hurt.is_empty() && a.nests.is_empty() {
                return None;
            }
            let them = a.hurt.iter().filter(|h| h.well_s.is_none()).find(|h| jobs::seat_of(ground, ways, h).is_some_and(|s| at_them(s, feet, eye, look)));
            // On the wall by the door, on a floor, or a door of theirs, whichever they face most squarely.
            let on_the_wall = || {
                let (now, person) = (a.now.as_ref(), (feet, eye, look));
                let gun = now.and_then(|now| crate::engine::attack_guns::at_cabinet(state, now, ways, ground, person)).map(|(cos, id)| (cos, Target::Gun(id)));
                let scare = now.and_then(|now| crate::engine::attack_scares::at_switch(state, now, ways, ground, person)).map(|(cos, id)| (cos, Target::Scare(id)));
                let gift = now.and_then(|now| crate::engine::attack_gifts::at_mark(state, now, ways, ground, person)).map(|(cos, id)| (cos, Target::Gift(id)));
                let held = crate::engine::attack_held::at_hand(a, ways, ground, person);
                let cabinet = crate::engine::attack_controls::at_hand(state, a, (all, ground.fighting), ways, ground, person);
                let grown = crate::engine::attack_growth::at_hand(state, a, (all, ground.fighting), ways, ground, person);
                let fire = crate::engine::drill_fire::at_hand(state, a, (all, ground.fighting), ways, ground, person);
                gun.into_iter().chain(scare).chain(gift).chain(held).chain(cabinet).chain(grown).chain(fire).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, at)| at)
            };
            let target = match (them, on_the_wall()) {
                (Some(h), _) => Target::Hurt(h.name.clone()),
                (None, Some(at)) => at,
                (None, None) => Target::Door(ways.ways.iter().find(|w| at_it(ground, w, feet, eye, look))?.id.clone()),
            };
            let Some(job) = jobs::offer(a, ME, all, ways, &target, ground.fighting) else {
                if let Some(up_s) = crate::engine::attack_controls::starting(a).filter(|_| matches!(target, Target::Cable(_) | Target::Copy(_))) {
                    return Some((target, false, STARTING.to_string(), "attack.controls.starting_why".to_string(), false, 0.0, up_s));
                }
                let (what, why) = match can_aim(a, &target, me)? {
                    Aim::Free => ("attack.gun_aim", "attack.gun_aim_why"),
                    Aim::Theirs => (GUN_THEIRS, "attack.gun_theirs_why"),
                };
                return Some((target, false, what.to_string(), why.to_string(), false, 0.0, 0.0));
            };
            // Only out of what they carry.
            if matches!(&target, Target::Gift(id) if crate::engine::attack_gifts::from_pack(state, id).is_none()) {
                return Some((target, false, NO_GIFT.to_string(), "attack.gift_none_why".to_string(), false, 0.0, 0.0));
            }
            let work = a.part(ME).work.as_ref().filter(|w| w.at == target && w.job == job.id);
            let back = matches!(job.does, jobs::Does::Wipe(_)) && a.now.as_ref().is_some_and(humanity_systems::attack_growth::thrives);
            let why = if back { TOO_DAMP.to_string() } else { job.why.clone() };
            Some((target, work.is_some(), job.what.clone(), why, job.sparks, work.map_or(0.0, |w| w.done_s), job.work_s))
        })?
    });
    let at_work = view.as_ref().is_some_and(|v| v.1);
    if !at_work && attacks::with(&state.data_store, |a| a.part(ME).work.is_some()).unwrap_or(false) {
        attacks::with(&state.data_store, |a| jobs::stop(a, ME));
        ask(state, None);
    }
    let key = pretty_key_name(state.gui_state.prefs.keybinds.pair(GameAction::Interact).0);
    state.gui_state.world.attack_job = view.map(|(at, working, what, why, sparks, done_s, work_s)| JobView {
        what: match &at {
            Target::Hurt(who) => humanity_core::words::labelled(who, humanity_core::i18n::t_dyn(&what)),
            Target::Gift(id) => humanity_core::i18n::t_dyn(&what).replace("{{item}}", &crate::engine::attack_gifts::from_pack(state, id).unwrap_or_default()),
            _ => humanity_core::i18n::t_dyn(&what).to_string(),
        },
        at,
        why: humanity_core::i18n::t_dyn(&why).replace("{{time}}", &crate::gui::pages::hud::attack::time_left(work_s - done_s)),
        key: if [GUN_THEIRS, NO_GIFT, STARTING].contains(&what.as_str()) { String::new() } else { key.to_string() },
        left_s: (work_s - done_s).max(0.0),
        done: working.then(|| (done_s / work_s).clamp(0.0, 1.0)),
        sparks,
        aiming: false,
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
    if state.at_gun.take().is_some() {
        return true;
    }
    // It only says how things are.
    if view.key.is_empty() {
        return false;
    }
    let at = view.done.is_none().then_some(&view.at);
    let working = at_the_ways(state, |a, ways, ground, all| match at {
        Some(at) => jobs::start(a, ME, all, ways, at, ground.fighting),
        None => {
            jobs::stop(a, ME);
            true
        }
    })
    .unwrap_or(false);
    if working {
        ask(state, at);
    }
    // With nothing to do to it, a gun can be aimed.
    working || crate::engine::attack_guns::take(state, &view.at)
}

/// In a server's world: ask it for work at `at`, or say that it has stopped.
fn ask(state: &EngineState, at: Option<&Target>) {
    if !attacks::with(&state.data_store, |a| a.told).unwrap_or(false) {
        return;
    }
    if let Some(ws) = state.gui_state.chat.ws_client.as_ref() {
        ws.send(&crate::engine::attack_events::work_message(at).to_string());
    }
}

/// The setting, for `attacks::refresh`.
pub(crate) fn fighting(state: &EngineState) -> Fighting {
    Fighting::from_level(state.gui_state.prefs.settings.level("fighting")).unwrap_or_default()
}

/// Where a door's frame was torn, on the side `inside` is on: the middle of the plate that goes over it,
/// how it is turned, and the way into the opening from there. It is the edge the door shuts against: a
/// door slides along its own x (`door_anim::panel_motion`), and the frame it left behind is what gave.
fn torn_frame(state: &EngineState, door: Vec3, inside: Vec3) -> Option<(Vec3, glam::Quat, Vec3)> {
    let (p, _) = state.door_panels.get(crate::engine::attacks::door_at(state, door)?)?;
    let (along, normal) = (p.rotation * Vec3::X, p.rotation * Vec3::Z);
    let side = if normal.dot(inside - door) < 0.0 { -1.0 } else { 1.0 };
    let out = p.size.x * 0.5 + PLATE_M.x * 0.5 - PLATE_PAST_M;
    Some((p.center - along * out + normal * side * PLATE_IN_M + Vec3::Y * PLATE_UP_M, p.rotation, along))
}

/// Where the sparks fly while somebody grinds or welds, in the picture's own metres: up the torn edge of
/// the frame as the work goes on.
pub(crate) fn sparks(state: &EngineState) -> Option<Vec3> {
    let job = state.gui_state.world.attack_job.as_ref().filter(|j| j.sparks)?;
    let done = job.done?;
    let Target::Door(way) = &job.at else { return None };
    let (door, inside) = at_the_ways(state, |_, ways, ground, _| {
        let way = ways.get(way)?;
        Some((ground.at(way, way.door)?, ground.at(way, way.inside)?))
    })??;
    let (middle, _, along) = torn_frame(state, door, inside)?;
    Some(state.home_frame().to_render(middle + along * (PLATE_M.x * 0.5) + Vec3::Y * (PLATE_M.y * (done - 0.5))))
}

/// The crew who are hurt, or have just been seen to: who they are, what to say of them (nothing once
/// they are well) and where they sit, in the home's metres.
pub(crate) fn the_hurt(state: &EngineState) -> Vec<(String, Option<String>, Vec3)> {
    at_the_ways(state, |a, ways, ground, all| {
        let one = |h: &Hurt| {
            let says = h.well_s.is_none().then(|| humanity_core::i18n::t_dyn(jobs::says(all, &h.hurt)).to_string());
            Some((h.name.clone(), says, jobs::seat_of(ground, ways, h)?))
        };
        a.hurt.iter().filter_map(one).collect()
    })
    .unwrap_or_default()
}

/// The hurt on their chairs, for the frame's people (engine/animation.rs `gather`): each by a number
/// that is theirs from frame to frame, and the seat they are on.
pub(crate) fn seated(state: &EngineState, lib: &humanity_animation::CharacterLibrary) -> Vec<(crate::engine::animation::FigureKey, crate::engine::interact::Placed)> {
    let hurt = the_hurt(state);
    if hurt.is_empty() {
        return Vec::new();
    }
    let Some(seat) = lib.anchors.index("chair_seat") else { return Vec::new() };
    hurt.iter().filter_map(|(name, _, at)| Some((crate::engine::animation::named_key(name), crate::engine::interact::machine_anchor_near(state, lib, seat, *at, SEAT_M)?))).collect()
}

/// The rings on the HUD: each of the hurt who waits, with what is wrong with them.
pub(crate) fn push_marks(state: &mut EngineState, feet: Vec3) {
    for (name, says, at) in the_hurt(state) {
        let Some(says) = says.filter(|_| at.distance(feet) < HURT_SHOWN_M) else { continue };
        let mark = (humanity_core::words::labelled(name, says), state.home_frame().to_render(at + Vec3::Y * RING_UP_M), f64::from(at.distance(feet)));
        state.gui_state.world.target_markers.push(mark);
    }
}

/// Where the steel on a door goes, in the home's metres: the middle of each piece's underside, how it
/// is turned and its size. The braces are bars across the door on its inside, one for each, from the floor
/// up; the plate is on the torn frame of a broken one, once a person has put it there.
fn steel(state: &EngineState) -> Vec<(Vec3, glam::Quat, Vec3)> {
    let (braced, plated) = at_the_ways(state, |a, ways, ground, all| {
        let ends = |way: &Way| Some((ground.at(way, way.door)?, ground.at(way, way.inside)?));
        let braced = a.now.as_ref().and_then(|now| Some((jobs::braces(now, all), ends(ways.get(&now.way)?)?)));
        let plated: Vec<_> = ways.ways.iter().filter(|w| jobs::plated(a, all, &w.id, ground.fighting)).filter_map(ends).collect();
        (braced.filter(|b| b.0 > 0), plated)
    })
    .unwrap_or_default();
    let mut out: Vec<_> = plated.into_iter().filter_map(|(door, inside)| torn_frame(state, door, inside)).map(|(at, turned, _)| (at - Vec3::Y * (PLATE_M.y * 0.5), turned, PLATE_M)).collect();
    if let Some((n, (door, inside))) = braced {
        if let Some((p, _)) = crate::engine::attacks::door_at(state, door).and_then(|i| state.door_panels.get(i)) {
            let normal = p.rotation * Vec3::Z;
            let side = if normal.dot(inside - door) < 0.0 { -1.0 } else { 1.0 };
            let scale = Vec3::new(p.size.x + BRACE_PAST_M * 2.0, BRACE_M, BRACE_M);
            out.extend((0..n).map(|i| (p.center + normal * side * BRACE_IN_M + Vec3::Y * (BRACE_UP_M * (i as f32 + 0.8)), p.rotation, scale)));
        }
    }
    out
}

/// The braces and the plate (`steel`), into the frame's list.
pub(crate) fn push_steel(state: &mut EngineState, out: &mut Vec<crate::renderer::RenderObject>) {
    let pieces = steel(state);
    if pieces.is_empty() {
        return;
    }
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (mesh, material) = *state.attack_steel.get_or_insert_with(|| {
        (
            gpu.renderer.add_mesh(crate::renderer::mesh::Mesh::box_xyz(&gpu.renderer.device, 1.0, 1.0, 1.0)),
            // Bare steel.
            gpu.renderer.add_material_full([0.56, 0.57, 0.58, 1.0], 0.9, 0.45, 0.0, 0.0),
        )
    });
    out.extend(pieces.into_iter().map(|(position, rotation, scale)| crate::renderer::RenderObject { position, rotation, scale, mesh, material, fade: 0.0 }));
}

#[cfg(test)]
#[path = "attack_jobs_tests.rs"]
mod tests;
