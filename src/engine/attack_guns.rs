//! THE SHIP'S GUARD GUNS, ABOARD (alien invasions rung 4a, 2026-12-23; docs/design/alien-invasions.md, section
//! 10). `humanity_systems::attack_guns` turns them and fires them; this is where they are seen: the mount and
//! the gun as they point now, on the bracket data/machines/ship.ron puts on the wall (`push`), a lamp on
//! each and on its cabinet that is green while it guards, the cabinet as a place to work at (`at_cabinet`,
//! asked by engine/attack_jobs.rs), and what the HUD says of it (`view`, `push_marks`).
//!
//! AIMED BY A PERSON (rung 4b): the Use key at the cabinet once it is on (`take`). Their body stays there
//! and can be hurt there; turning their head turns the gun instead (`hands`, before the systems), the strike key
//! asks for a burst, and the picture is drawn from its camera (`look_through` and `look_back`, round the passes).
//!
//! Its cost with no attack on: two boxes, two small meshes and a look into the data store a frame.

use glam::{Quat, Vec3};
use humanity_core::vertex::Vertex;
use humanity_systems::attack_guns::{self as guns, Gun, GunIs, GunNow, Guns, Hand};
use humanity_systems::attack_jobs::Target;
use humanity_systems::attacks::{self, AttackGround, Attack, Ways, Who};

use crate::engine::state::EngineState;
use crate::gui::areas::world::{GunView, JobView};
use crate::renderer::mesh::Mesh;
use crate::renderer::RenderObject;

/// How near its `stand` point a person has to be to work a cabinet, and how high up it they look, metres.
const REACH_M: f32 = 1.6;
const LOOK_AT_M: f32 = 1.4;
/// The lamps: their size, where one sits on a gun (about what it turns about) and how high over a cabinet's floor.
const LAMP_M: f32 = 0.05;
const GUN_LAMP: Vec3 = Vec3::new(0.0, 0.20, -0.08);
const CABINET_LAMP_UP_M: f32 = 1.62;
/// How far a gun kicks back as it fires, metres.
const KICK_M: f32 = 0.025;
/// How far its muzzle is ahead of what it turns about, metres; and how many times the time between two rounds of a
/// burst it still counts as firing after the last.
const MUZZLE_M: f32 = 0.78;
const FIRES_ON: f32 = 1.5;
/// How near a gun and its cabinet are drawn, and how near the cabinet has its ring on the HUD, metres.
const DRAWN_M: f32 = 120.0;
const RING_M: f32 = 40.0;

/// Where its camera's lens is, in the gun's own metres.
const LENS: Vec3 = Vec3::new(0.0, 0.112, 0.17);
/// How far from its cabinet's `stand` point somebody at its controls can go before they have let go of it, metres.
const LET_GO_M: f32 = REACH_M + 0.3;

/// Somebody at a gun's controls: which one, the way they want it to point as `GunNow` has it, and the way their
/// own body looks meanwhile (yaw, pitch).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AtGun {
    pub(crate) id: String,
    wants: (f32, f32),
    body: (f32, f32),
    /// What they asked of it in this frame, for a server it is on; and its hits so far there, which train them.
    pub(crate) hand: Option<Hand>,
    hits: u32,
}

/// The meshes and materials of a guard gun, made once: the mount, the gun, the lamp, and the paint, the lamp
/// dark and the lamp lit.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GunLook {
    mount: usize,
    gun: usize,
    lamp: usize,
    paint: usize,
    dark: usize,
    green: usize,
}

/// Every gun with where its place stands, and how it is now if it is on. Nothing in a world without attacks.
fn each<R>(state: &EngineState, mut f: impl FnMut(&Gun, &dyn Fn((f32, f32, f32)) -> Vec3, Option<&GunNow>) -> Option<R>) -> Vec<R> {
    let d = &state.data_store;
    let (Some(all), Some(ways), Some(ground)) = (d.get::<Guns>(guns::KEY), d.get::<Ways>(attacks::WAYS_KEY), d.get::<AttackGround>(AttackGround::KEY)) else { return Vec::new() };
    attacks::with(d, |a| {
        let each = all.guns.iter().filter_map(|g| {
            let origin = *ground.places.get(&ways.get(&g.way)?.zone)?;
            f(g, &|p| origin + Vec3::new(p.0, p.1, p.2), a.now.as_ref().and_then(|n| n.guns.get(&g.id)))
        });
        each.collect()
    })
    .unwrap_or_default()
}

/// The gun a person with their feet at `feet`, looking from `eye` along `look`, can work: the one whose
/// cabinet they stand at and face, and how squarely (a cosine), while what it guards is under attack.
pub(crate) fn at_cabinet(state: &EngineState, now: &Attack, ways: &Ways, ground: &AttackGround, (feet, eye, look): (Vec3, Vec3, Vec3)) -> Option<(f32, String)> {
    let all = state.data_store.get::<Guns>(guns::KEY)?;
    let faced = |g: &Gun| {
        let way = ways.get(&g.way)?;
        let (cabinet, stand) = (ground.at(way, g.cabinet)?, ground.at(way, g.stand)?);
        let near = (feet.y - stand.y).abs() < 1.0 && glam::Vec2::new(feet.x - stand.x, feet.z - stand.z).length() < REACH_M;
        let squarely = (cabinet + Vec3::Y * LOOK_AT_M - eye).normalize_or_zero().dot(look.normalize_or_zero());
        (near && squarely >= 0.5).then(|| (squarely, g.id.clone()))
    };
    all.over(&now.way).filter_map(faced).max_by(|a, b| a.0.total_cmp(&b.0))
}

/// Can whoever stands at `target` aim it themselves: is it a gun's cabinet, and is that gun on, if only resting? Then
/// the words for it: on a server somebody else, not `me`, can be aiming it.
pub(crate) fn can_aim(a: &attacks::Attacks, target: &Target, me: Who) -> Option<Aim> {
    let Target::Gun(id) = target else { return None };
    let gun = a.now.as_ref()?.guns.get(id)?;
    matches!(GunIs::of(Some(gun)), GunIs::On | GunIs::Hot).then(|| if gun.manned.is_none_or(|w| w == me) { Aim::Free } else { Aim::Theirs })
}

/// A gun that is on, for somebody at its cabinet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Aim {
    Free,
    /// Somebody else is aiming it.
    Theirs,
}

/// The number whoever runs the attack knows this person by.
pub(crate) fn me(state: &EngineState) -> Who {
    let told = attacks::with(&state.data_store, |a| a.told).unwrap_or(false);
    state.net_sync.local_player().filter(|_| told).map_or(attacks::ME, Who::from)
}

/// The Use key at `target` with nothing to do to it: take a gun's controls. False when that is no gun to aim.
pub(crate) fn take(state: &mut EngineState, target: &Target) -> bool {
    let Target::Gun(id) = target else { return false };
    let me = me(state);
    let now = attacks::with(&state.data_store, |a| if can_aim(a, target, me) == Some(Aim::Free) { a.now.as_ref()?.guns.get(id).cloned() } else { None }).flatten();
    state.at_gun = now.map(|g| AtGun { id: id.clone(), wants: (g.yaw, g.pitch), body: (state.camera.yaw, state.camera.pitch), hand: None, hits: g.hits });
    state.at_gun.is_some()
}

/// Before the systems, after the walk-up prompts: what the person at a gun's controls asks of it, and the words
/// under the crosshair. Whoever walked away or died, or whose gun has no power, is no longer at it.
pub(crate) fn hands(state: &mut EngineState) {
    let Some(mut at) = state.at_gun.take() else { return };
    let (feet, look) = (crate::engine::creature_ground::player_feet(state), (state.camera.yaw, state.camera.pitch));
    let here = state.aboard_station && state.gui_state.world.player_death_cause.is_none();
    let d = &state.data_store;
    let (Some(all), Some(ways), Some(ground)) = (d.get::<Guns>(guns::KEY), d.get::<Ways>(attacks::WAYS_KEY), d.get::<AttackGround>(AttackGround::KEY)) else { return };
    let Some(gun) = all.get(&at.id) else { return };
    let near = ways.get(&gun.way).and_then(|w| ground.at(w, gun.stand)).is_some_and(|s| s.distance(feet) < LET_GO_M);
    if !here || !near {
        return;
    }
    // What the head turned since the last frame turns the gun: as much less as its lens sees less.
    let finer = gun.lens_deg / state.camera.fov_degrees.max(1.0);
    at.wants = gun.within((at.wants.0 - (look.0 - at.body.0) * finer, at.wants.1 + (look.1 - at.body.1) * finer));
    let fire = std::mem::take(&mut state.gui_state.acting.pending_swing);
    let hand = Hand { who: attacks::ME, yaw: at.wants.0, pitch: at.wants.1, fire };
    let me = me(state);
    let said = attacks::with(d, |a| {
        let g = a.now.as_mut()?.guns.get_mut(&at.id)?;
        // Somebody else was at it a moment sooner.
        if g.manned.is_some_and(|w| w != me) {
            return None;
        }
        g.hand = Some(hand);
        g.powered.then(|| (g.held_s > 0.0, GunIs::of(Some(&*g)), a.told.then_some(g.hits)))
    })
    .flatten();
    let Some((held, is, hits_there)) = said else { return };
    at.hand = Some(hand);
    // In your own world the step that fires it does this.
    if let Some(hits) = hits_there {
        for _ in at.hits..hits {
            humanity_systems::skills::practice(d, guns::HIT_PRACTICE, None);
        }
        at.hits = hits;
    }
    (state.camera.yaw, state.camera.pitch) = at.body;
    let key = |a| humanity_core::input::bindings::pretty_key_name(state.gui_state.prefs.keybinds.pair(a).0);
    use humanity_core::input::bindings::GameAction;
    let why = match is.says() {
        Some(says) if is != GunIs::On => humanity_core::i18n::tf(says, &[("gun", &humanity_core::i18n::t_dyn(&gun.name))]),
        _ if held => humanity_core::i18n::t("attack.gun_held").to_string(),
        _ => humanity_core::i18n::tf("attack.gun_hand_why", &[("key", &key(GameAction::AttackSwing))]),
    };
    state.gui_state.world.attack_job = Some(JobView {
        at: Target::Gun(at.id.clone()),
        what: humanity_core::i18n::t("attack.gun_leave").to_string(),
        why,
        key: key(GameAction::Interact).to_string(),
        left_s: 0.0,
        done: None,
        sparks: false,
        aiming: true,
    });
    state.at_gun = Some(at);
}

/// A rig's `{"gun":"x,y,z"}`: whoever is at a gun's controls wants it to point at that point of the home, metres;
/// `{"gun":"fire"}` asks for a burst.
pub(crate) fn rig(state: &mut EngineState, say: &str) -> &'static str {
    if say == "fire" {
        state.gui_state.acting.pending_swing = true;
        return "a burst";
    }
    let p: Vec<f32> = say.split(',').filter_map(|n| n.trim().parse().ok()).collect();
    let Some(id) = state.at_gun.as_ref().map(|a| a.id.clone()) else { return "nobody is at its controls" };
    let ([x, y, z], Some(middle)) = (p[..].try_into().unwrap_or([f32::NAN; 3]), each(state, |g, at, _| (g.id == id).then(|| at(g.at))).pop()) else { return "no such gun" };
    let wants = guns::toward(middle, Vec3::new(x, y, z));
    if !(wants.0.is_finite() && wants.1.is_finite()) {
        return "not a point: x,y,z or fire";
    }
    if let Some(at) = state.at_gun.as_mut() {
        at.wants = wants;
    }
    "it turns there"
}

/// Just before the picture is drawn: from here on the eye is the gun's camera, while somebody is at its controls.
pub(crate) fn look_through(state: &mut EngineState) {
    let Some(id) = state.at_gun.as_ref().map(|a| a.id.clone()) else { return };
    let Some((middle, (_, gun, kick), lens)) = each(state, |g, at, now| (g.id == id).then(|| (at(g.at), pose(g, now), g.lens_deg))).pop() else { return };
    let home = state.home_frame();
    state.own_eye = Some(Box::new(state.camera.clone()));
    let look = (home.rot * (gun * Vec3::Z)).normalize_or(Vec3::Z);
    let c = &mut state.camera;
    c.position = home.to_render(middle + gun * (LENS - Vec3::Z * kick));
    (c.yaw, c.pitch) = (look.x.atan2(-look.z), look.y.clamp(-1.0, 1.0).asin());
    (c.fov_degrees, c.mode) = (lens, crate::renderer::camera::CameraMode::FirstPerson);
    (c.view_drop, c.view_offset, c.hit_shift, c.roll) = (0.0, Vec3::ZERO, Vec3::ZERO, 0.0);
}

/// Every gun that fires at this moment, by its id: where its muzzle is, in the home's metres, and how it is turned.
/// The rounds of a burst are one firing, not one each.
pub(crate) fn firing(state: &EngineState) -> Vec<(String, Vec3, Quat)> {
    each(state, |g, at, now| {
        let fires = now.is_some_and(|n| n.fired > 0 && n.since_s < g.apart_s * FIRES_ON);
        let (_, gun, kick) = pose(g, now);
        fires.then(|| (g.id.clone(), at(g.at) + gun * Vec3::Z * (MUZZLE_M - kick), gun))
    })
}

/// The person's own eye is back, as it was before `look_through`.
pub(crate) fn look_back(state: &mut EngineState) {
    let Some(own) = state.own_eye.take() else { return };
    let c = &mut state.camera;
    (c.position, c.yaw, c.pitch, c.fov_degrees, c.mode) = (own.position, own.yaw, own.pitch, own.fov_degrees, own.mode);
    (c.view_drop, c.view_offset, c.hit_shift, c.roll) = (own.view_drop, own.view_offset, own.hit_shift, own.roll);
}

/// What the HUD's card says of the gun over the way under attack: its name, how it is, and the rounds left in it
/// while somebody has to see to them.
pub(crate) fn view(state: &EngineState, now: &Attack) -> Option<GunView> {
    let g = state.data_store.get::<Guns>(guns::KEY)?.over(&now.way).next().filter(|_| !now.lost)?;
    let counted = crate::engine::attack_jobs::fighting(state) == humanity_systems::attack_jobs::Fighting::Realistic;
    let on = now.guns.get(&g.id);
    Some(GunView { name: humanity_core::i18n::t_dyn(&g.name).to_string(), is: GunIs::of(on), rounds: on.filter(|_| counted).map(|n| n.left) })
}

/// A ring on the cabinet of a gun that waits for somebody, for whoever is near: it is off, empty or jammed.
pub(crate) fn push_marks(state: &mut EngineState, feet: Vec3) {
    let Some(way) = attacks::with(&state.data_store, |a| a.now.as_ref().filter(|n| !n.lost).map(|n| n.way.clone())).flatten() else { return };
    let waits = |now: Option<&GunNow>| matches!(GunIs::of(now), GunIs::Off | GunIs::Empty | GunIs::Jammed);
    let off = each(state, |g, at, now| (g.way == way && waits(now)).then(|| (g.name.clone(), at((g.cabinet.0, LOOK_AT_M, g.cabinet.1)))));
    for (name, at) in off.into_iter().filter(|(_, at)| at.distance(feet) < RING_M) {
        let words = humanity_core::i18n::tf("attack.gun_cabinet", &[("gun", &humanity_core::i18n::t_dyn(&name))]);
        state.gui_state.world.target_markers.push((words, state.home_frame().to_render(at), f64::from(at.distance(feet))));
    }
}

/// One shape out of several, each a list of vertices and indices with where it goes.
fn joined(parts: Vec<((Vec<Vertex>, Vec<u32>), Vec3)>) -> (Vec<Vertex>, Vec<u32>) {
    let (mut v, mut i): (Vec<Vertex>, Vec<u32>) = Default::default();
    for ((pv, pi), at) in parts {
        let from = v.len() as u32;
        v.extend(pv.into_iter().map(|p| Vertex { position: (Vec3::from_array(p.position) + at).to_array(), ..p }));
        i.extend(pi.into_iter().map(|n| n + from));
    }
    (v, i)
}

/// The mount: a post up from the bracket, a plate on it and two arms, about what the gun turns about.
fn mount_data() -> (Vec<Vertex>, Vec<u32>) {
    let arm = |x: f32| (Mesh::box_xyz_data(0.025, 0.24, 0.11), Vec3::new(x, -0.11, 0.0));
    joined(vec![
        (Mesh::cylinder_capped_data(0.075, 0.05, 20), Vec3::new(0.0, -0.18, 0.0)),
        (Mesh::box_xyz_data(0.26, 0.025, 0.15), Vec3::new(0.0, -0.135, 0.0)),
        arm(-0.115),
        arm(0.115),
    ])
}

/// The gun, pointing along +z: its body, the barrel in its sleeve, the box its rounds come from, and the
/// camera it aims by.
fn gun_data() -> (Vec<Vertex>, Vec<u32>) {
    let along = |from: f32, to: f32, y: f32, r: f32| (Mesh::tube_data(Vec3::new(0.0, y, from), Vec3::new(0.0, y, to), r, 14), Vec3::ZERO);
    joined(vec![
        (Mesh::box_xyz_data(0.085, 0.11, 0.42), Vec3::new(0.0, -0.055, 0.0)),
        along(0.20, 0.56, 0.0, 0.030),
        along(0.55, 0.72, 0.0, 0.014),
        along(0.70, MUZZLE_M, 0.0, 0.021),
        // The pin it tips about, through both arms.
        (Mesh::box_xyz_data(0.27, 0.03, 0.03), Vec3::new(0.0, -0.015, 0.0)),
        (Mesh::box_xyz_data(0.13, 0.17, 0.24), Vec3::new(0.21, -0.10, 0.0)),
        (Mesh::box_xyz_data(0.095, 0.085, 0.17), Vec3::new(0.0, 0.07, 0.04)),
        along(0.12, 0.15, 0.112, 0.030),
    ])
}

/// How a gun stands: how its mount is turned, how the gun on it is, and how far that has kicked back.
fn pose(gun: &Gun, now: Option<&GunNow>) -> (Quat, Quat, f32) {
    let still = guns::switched_on(gun);
    let g = now.unwrap_or(&still);
    let mount = Quat::from_rotation_y(g.yaw);
    (mount, mount * Quat::from_rotation_x(-g.pitch), g.kick() * KICK_M)
}

/// The guns as they point now, and the lamps on them and their cabinets, into the frame's list.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    if !state.aboard_station {
        return;
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    let all = each(state, |gun, at, now| {
        let middle = at(gun.at);
        let (cabinet, stand) = (at((gun.cabinet.0, CABINET_LAMP_UP_M, gun.cabinet.1)), at((gun.stand.0, CABINET_LAMP_UP_M, gun.stand.1)));
        // On the cabinet's front, where whoever stands at it sees it.
        let lamp = cabinet + (stand - cabinet).normalize_or_zero() * 0.10;
        (middle.distance(feet) < DRAWN_M).then(|| (middle, pose(gun, now), lamp, GunIs::of(now) == GunIs::On))
    });
    if all.is_empty() {
        return;
    }
    let Some(gpu) = state.gpu.as_mut() else { return };
    let look = *state.gun_look.get_or_insert_with(|| {
        let r = &mut gpu.renderer;
        let mut mesh = |(v, i): (Vec<Vertex>, Vec<u32>)| {
            let m = Mesh::from_vertices(&r.device, &v, &i);
            r.add_mesh(m)
        };
        let (mount, gun, lamp) = (mesh(mount_data()), mesh(gun_data()), mesh(Mesh::box_xyz_data(LAMP_M, LAMP_M, LAMP_M)));
        GunLook {
            mount,
            gun,
            lamp,
            // Painted steel; a lamp that is dark; one that is lit, steady.
            paint: r.add_material_full([0.16, 0.18, 0.20, 1.0], 0.5, 0.5, 0.0, 0.0),
            dark: r.add_material_full([0.05, 0.07, 0.05, 1.0], 0.0, 0.3, 0.0, 0.0),
            green: r.add_material_full([0.15, 1.0, 0.30, 1.0], 0.0, 0.4, 1.0, 3.0),
        }
    });
    for (middle, (mount, gun, kick), cabinet_lamp, on) in all {
        let lamp = if on { look.green } else { look.dark };
        let one = |position: Vec3, rotation: Quat, mesh: usize, material: usize| RenderObject { position, rotation, scale: Vec3::ONE, mesh, material, fade: 0.0 };
        out.push(one(middle, mount, look.mount, look.paint));
        out.push(one(middle - gun * Vec3::Z * kick, gun, look.gun, look.paint));
        out.push(one(middle + gun * GUN_LAMP, gun, look.lamp, lamp));
        out.push(one(cabinet_lamp, Quat::IDENTITY, look.lamp, lamp));
    }
}

#[cfg(test)]
#[path = "attack_guns_tests.rs"]
mod tests;
