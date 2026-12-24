//! AN ATTACK, ABOARD (alien invasions rung 2, 2026-12-22; docs/design/alien-invasions.md, section 10).
//! `humanity_systems::attacks` decides what happens; this is where it meets the ship: which places
//! there are and what the person's Attacks setting is (`refresh`, before the systems), the doors the
//! alarm shuts and the one that is broken (`door_holds`, read by doors.rs), what is heard and what the
//! HUD says (`settle`, after the systems), the lamp over the door (`lamps`, `push_lamp`) and the
//! music's danger (`danger`). What happens once a part of the ship is theirs is shown by engine/attack_held.rs.
//!
//! In a server's world the server runs the attacks, for everybody there (rung 5a, engine/attack_events.rs),
//! and what is shown here is what it said last. Between the two, on the way in or out of one, there is
//! no `AttackGround`, and nothing here has anything to show.
//!
//! Its cost with no attack on: a look at the ship's places and one lock a step.

use std::collections::HashMap;

use glam::Vec3;
use humanity_systems::attack_jobs::{self, Heard, Jobs};
use humanity_systems::attack_notes;
use humanity_systems::attack_watch;
use humanity_systems::attacks::{self, AttackGround, DoorHold, Level, Runs, Schedule, Sound, Stage, Way, Ways, ME};
use humanity_systems::species::{self, Parts};

use crate::engine::state::EngineState;
use crate::gui::areas::world::{AttackView, ControlsAre, NotesView};

/// Below this share of their health a person is left alone by the drills.
const UNWELL: f32 = 0.5;

/// How far off the fighting is heard, metres.
const HEARD_M: f32 = 45.0;
/// The lamp over the door: how far above it and out from its wall, its size, and how far it lights.
const LAMP_UP_M: f32 = 0.35;
const LAMP_OUT_M: f32 = 0.22;
const LAMP_SIZE: Vec3 = Vec3::new(0.42, 0.14, 0.14);
const LAMP_REACH_M: f32 = 10.0;
/// How near a broken door has its ring on the HUD, metres.
const BROKEN_SHOWN_M: f32 = 40.0;
/// How long the ship's klaxon sounds when the warning starts, seconds.
const KLAXON_S: f32 = 12.0;

/// Whose attacks this world has: the person's own, or those of the server they are in the world of. None between
/// the two.
fn runs(state: &EngineState) -> Option<Runs> {
    use humanity_systems::persistence::{live_save::active_home, SaveSlot};
    if state.game_joined && !state.gui_state.world_people.copresence_solo {
        return state.game_welcomed.then_some(Runs::Told);
    }
    (active_home().slot == SaveSlot::Offline).then_some(Runs::Alone)
}

/// Where the attacks can happen, into the data store for this step.
pub(crate) fn refresh(state: &mut EngineState) {
    if let Some(ask) = state.gui_state.acting.pending_attack_ask.take() {
        attacks::with(&state.data_store, |a| a.ask = Some(ask));
    }
    let ship = state.gui_state.build.ship_structure.as_ref();
    let (Some(runs), Some(ship), Some(ways)) = (runs(state), ship, state.data_store.get::<Ways>(attacks::WAYS_KEY)) else {
        state.data_store.remove(AttackGround::KEY);
        return;
    };
    let feet = crate::engine::crowd_walk::can_walk_here(state).then(|| (ME, crate::engine::creature_ground::player_feet(state)));
    let ground = AttackGround {
        runs,
        level: Level::from_level(state.gui_state.prefs.settings.level("attacks")).unwrap_or_default(),
        drills: attacks::Drills::from_level(state.gui_state.prefs.settings.level("drills")).unwrap_or(attacks::Drills::NowAndThen),
        unwell: state.gui_state.world.player_death_cause.is_some() || state.gui_state.world.player_health < state.gui_state.world.player_health_max * UNWELL,
        fighting: crate::engine::attack_jobs::fighting(state),
        people: feet.into_iter().collect(),
        places: humanity_systems::attack_told::places(ways, |id| ship.zones.iter().find(|z| z.id == id).map(|z| z.origin_vec())),
    };
    state.data_store.insert(AttackGround::KEY, ground);
    crate::engine::attackers::let_the_watch_go(&mut state.game_world.world, &state.data_store);
}

/// The door panel at `at` (home metres), by its place in `door_panels`.
pub(crate) fn door_at(state: &EngineState, at: Vec3) -> Option<usize> {
    attacks::door_at(state.door_panels.iter().map(|(p, _)| p), at)
}

/// Every door an attack holds one way or the other now, by its place in `door_panels`.
pub(crate) fn door_holds(state: &EngineState) -> HashMap<usize, DoorHold> {
    let (Some(ways), Some(ground)) = (state.data_store.get::<Ways>(attacks::WAYS_KEY), state.data_store.get::<AttackGround>(AttackGround::KEY)) else {
        return HashMap::new();
    };
    let held = attacks::with(&state.data_store, |a| a.doors(ways)).unwrap_or_default();
    held.into_iter().filter_map(|(way, door, hold)| Some((door_at(state, ground.at(way, door)?)?, hold))).collect()
}

/// The attack under way with its row, its way in and its door's place, if there is one.
fn under_way<R>(state: &EngineState, f: impl FnOnce(&attacks::Attack, &attacks::Row, &Way, Vec3) -> R) -> Option<R> {
    let d = &state.data_store;
    let (schedule, ways, ground) = (d.get::<Schedule>(attacks::SCHEDULE_KEY)?, d.get::<Ways>(attacks::WAYS_KEY)?, d.get::<AttackGround>(AttackGround::KEY)?);
    attacks::with(d, |a| {
        let now = a.now.as_ref()?;
        let way = ways.get(&now.way)?;
        let row = schedule.attacks.iter().find(|r| r.id == now.row)?;
        Some(f(now, row, way, ground.at(way, way.door)?))
    })?
}

/// After the systems: what was heard, and what the HUD's card and its ring say.
pub(crate) fn settle(state: &mut EngineState) {
    let feet = crate::engine::creature_ground::player_feet(state);
    let aboard = state.aboard_station;
    for (sound, at) in attacks::with(&state.data_store, |a| std::mem::take(&mut a.sounds)).unwrap_or_default() {
        let near = aboard && feet.distance(at) < HEARD_M;
        let play = match sound {
            Sound::Alarm => {
                state.klaxon_s = KLAXON_S;
                aboard.then_some(("sfx.error", "audio/ui/error.ogg"))
            }
            Sound::AllClear => aboard.then_some(("sfx.success", "audio/ui/success.ogg")),
            Sound::Rattle => near.then_some(("sfx.remove_block", "audio/sfx/remove_block.ogg")),
            Sound::Out => near.then_some(("sfx.crash", "audio/sfx/crash.ogg")),
            Sound::Work(Heard::Hammer) => near.then_some(("sfx.hammer", "audio/sfx/hammer.ogg")),
            Sound::Work(Heard::Plate) => near.then_some(("sfx.place_block", "audio/sfx/place_block.ogg")),
            Sound::Work(Heard::None) => None,
            // Quieter the further off, as a blow is (engine/hit_feel.rs).
            Sound::Shot if near => {
                state.pending_hit_sfx.push(humanity_systems::hit_feel::Heard::new("sfx.guard_gun", 1.0 - feet.distance(at) / HEARD_M));
                None
            }
            Sound::Shot => None,
        };
        state.pending_sfx.extend(play);
    }
    state.klaxon_s = (state.klaxon_s - state.clock.dt).max(0.0);
    crate::engine::attack_scares::sounds(state, feet);

    let jobs = state.data_store.get::<Jobs>(attack_jobs::KEY);
    let key = humanity_core::input::bindings::pretty_key_name(state.gui_state.prefs.keybinds.pair(humanity_core::input::bindings::GameAction::Interact).0);
    let peaceful = state.gui_state.prefs.settings.harm() == humanity_systems::harm::Harm::Peaceful;
    let (wait, (out_s, taken, mine), about, watch) = attacks::with(&state.data_store, |a| {
        let watch = a.now.as_ref().filter(|n| !n.drill).map(|n| attack_watch::standing(&a.watch, &n.way)).filter(|(_, of)| *of > 0);
        (a.hurt.iter().any(|h| h.well_s.is_none()), (a.part(ME).out_s, a.part(ME).taken, a.part(ME).fire), a.about(), watch)
    })
    .unwrap_or_default();
    // Once a part of the ship is theirs, the card is for whoever is at it.
    let at_theirs = crate::engine::attack_held::at_theirs(state, feet);
    let view = under_way(state, |now, row, way, door| {
        let growth = crate::engine::attack_growth::view(state, now);
        let fire = crate::engine::drill_fire::view(state, now, mine);
        let (controls, opened) = match crate::engine::attack_controls::view(state, now) {
            it if now.nobody() => (it, None),
            it => (None, it),
        };
        let theirs = way.section.as_ref().filter(|_| now.lost || controls.is_some());
        let at = controls.as_ref().and_then(|_| crate::engine::attack_controls::place(state, now, way)).or_else(|| crate::engine::attack_growth::place(state, now, way)).or_else(|| crate::engine::drill_fire::place(state, now, way)).unwrap_or(door + Vec3::Y * 1.2);
        // What opens the door for them is dealt with somewhere else.
        let other = opened.as_ref().filter(|it| it.is == ControlsAre::In).and_then(|_| crate::engine::attack_controls::place(state, now, way));
        let view = AttackView {
            stage: now.stage,
            left_s: now.left_s,
            place: growth.as_ref().map(|g| &g.place).or(fire.as_ref().map(|f| &f.place)).cloned().unwrap_or_else(|| humanity_core::i18n::t_dyn(theirs.map_or(&way.place, |s| &s.place)).to_string()),
            sign: humanity_core::i18n::t_dyn(&row.sign).to_string(),
            wants: wants(state, now, row),
            who: if now.drill { humanity_core::i18n::t("attack.raider").to_string() } else { attacks::who(&state.data_store, now).unwrap_or_default() },
            drill: now.drill,
            peaceful,
            taken: if now.drill || !peaceful { 0.0 } else { taken },
            out_s,
            about: if now.stage == Stage::Warning { now.count as usize } else { about },
            door: (now.door / way.strength).clamp(0.0, 1.0),
            braces: jobs.map_or(0, |j| attack_jobs::braces(now, j)),
            hurt_place: wait.then(|| humanity_core::i18n::t_dyn(&way.hurt_place).to_string()),
            watch,
            gun: crate::engine::attack_guns::view(state, now),
            scare: crate::engine::attack_scares::view(state, now),
            gift: crate::engine::attack_gifts::view(state, now),
            eats: now.eats(),
            cells: now.kind.as_ref().filter(|k| k.runs_s.is_some() && !matches!(now.stage, Stage::Warning)).map(|_| crate::engine::creature_bodies::cells_lit(now.charge())),
            notes: notes(state, now),
            controls,
            opened,
            growth,
            fire,
            key: key.to_string(),
        };
        (view, at, other)
    });
    let nobody = view.as_ref().is_some_and(|(v, ..)| v.nobody());
    let grows = view.as_ref().is_some_and(|(v, ..)| v.growth.is_some());
    // The ring and the distance on the HUD, so anybody who wants to go knows where.
    state.gui_state.world.attack = view.filter(|_| aboard && at_theirs != Some(false)).map(|(view, at, other)| {
        if at_theirs.is_none() {
            let cabinet = || humanity_core::i18n::t("attack.controls.mark").to_string();
            let called = match (&view.controls, &view.fire) {
                (Some(_), _) => cabinet(),
                (_, Some(_)) => humanity_core::i18n::t("drill.fire.mark").to_string(),
                _ => view.place.clone(),
            };
            let first = (called, at);
            for (what, at) in std::iter::once(first).chain(other.map(|at| (cabinet(), at))) {
                let mark = (what, state.home_frame().to_render(at), f64::from(at.distance(feet)));
                state.gui_state.world.target_markers.push(mark);
            }
        }
        view
    });
    crate::engine::attack_held::tell_the_map(state);
    state.gui_state.world.drills_can = attacks::drills_that_can(&state.data_store);
    // On the hurt, who can be seen to.
    if aboard {
        crate::engine::attack_jobs::push_marks(state, feet);
        // Nothing of those does anything where nobody is at the door.
        if !nobody {
            crate::engine::attack_guns::push_marks(state, feet);
            crate::engine::attack_scares::push_marks(state, feet);
            crate::engine::attack_gifts::push_marks(state, feet);
        }
        // But what runs there makes the air drier, or damper.
        if grows {
            crate::engine::attack_scares::push_marks(state, feet);
        }
        crate::engine::attack_held::push_marks(state, feet);
        crate::engine::attack_growth::push_marks(state, feet);
        crate::engine::drill_fire::push_marks(state, feet);
    }
    // And on a broken door, near it: it can be mended.
    let broken: Vec<(String, Vec3)> = match (state.data_store.get::<Ways>(attacks::WAYS_KEY), state.data_store.get::<AttackGround>(AttackGround::KEY)) {
        (Some(ways), Some(ground)) if aboard => attacks::with(&state.data_store, |a| {
            let at = a.broken.iter().filter_map(|b| ways.get(&b.way)).filter_map(|w| Some((w, ground.at(w, w.door)? + Vec3::Y * 1.2)));
            at.filter(|(_, at)| at.distance(feet) < BROKEN_SHOWN_M).map(|(w, at)| (humanity_core::i18n::t_dyn(&w.place).to_string(), at)).collect()
        })
        .unwrap_or_default(),
        _ => Vec::new(),
    };
    for (place, at) in broken {
        let mark = (place, state.home_frame().to_render(at), f64::from(at.distance(feet)));
        state.gui_state.world.target_markers.push(mark);
    }
}

/// What they are after: what their species wants, or what their row says.
fn wants(state: &EngineState, now: &attacks::Attack, row: &attacks::Row) -> String {
    let Some(had) = now.kind.as_ref().and_then(|s| s.parts.iter().find(|h| h.slot == "wants")) else { return humanity_core::i18n::t_dyn(&row.wants).to_string() };
    if !attack_notes::shown(now, &had.slot, crate::engine::attack_jobs::fighting(state)) {
        return humanity_core::i18n::t("attack.wants.unknown").to_string();
    }
    let what = state.data_store.get::<Parts>(species::KEY).map_or(had.name.as_str(), |p| p.words(had));
    humanity_core::i18n::tf("attack.wants.what", &[("what", &what)]).to_string()
}

/// What can be done about them, as far as anybody knows: for a kind made from parts, once somebody has seen them, or
/// was here when they came before.
fn notes(state: &EngineState, now: &attacks::Attack) -> Option<NotesView> {
    let mode = crate::engine::attack_jobs::fighting(state);
    let before = !now.drill && !now.known.is_empty();
    if now.kind.is_none() || (now.stage == Stage::Warning && !before && !now.drill && mode != attack_jobs::Fighting::Forgiving) {
        return None;
    }
    let (known, unknown) = attack_notes::answers(now, state.data_store.get(species::KEY), mode);
    let kind = now.kind.as_ref()?;
    let called = kind.voice.as_ref().filter(|_| attack_notes::shown(now, "voice", mode)).map(|v| v.name.clone());
    Some(NotesView { called, known: known.into_iter().map(|a| a.says.clone()).collect(), unknown, again: before && now.stage == Stage::Warning })
}

/// The danger the music plays to, 0 to 1, and whether the ship's klaxon sounds.
pub(crate) fn danger(state: &EngineState) -> (f32, bool) {
    let at = match state.gui_state.world.attack.as_ref().map(|a| a.stage) {
        None => 0.0,
        Some(_) if state.klaxon_s > 0.0 => 0.75,
        // Nobody is after anybody.
        Some(_) if state.gui_state.world.attack.as_ref().is_some_and(|a| a.nobody()) => 0.4,
        Some(Stage::Warning) => 0.4,
        Some(Stage::Approach | Stage::Breach | Stage::Inside) => 0.8,
        // They are in there and stay in there.
        Some(Stage::Held) => 0.6,
        Some(Stage::Retreat) => 0.45,
    };
    (at, state.klaxon_s > 0.0)
}

/// Where the lamps over the door hang, both sides of its wall, and their colour: amber while it is a
/// warning or nobody comes at all (engine/attack_controls.rs), red from then on; over the doors of a part of the ship that is theirs, red. Steady: nothing here flashes.
/// None in a fire drill: that is not at the door.
fn lamp_places(state: &EngineState) -> Vec<(Vec3, glam::Quat, [f32; 3])> {
    let (mut doors, mut color) = (crate::engine::attack_held::lamp_doors(state), [1.0, 0.10, 0.06]);
    if doors.is_empty() {
        let Some((stage, nobody)) = state.gui_state.world.attack.as_ref().filter(|a| a.fire.is_none()).map(|a| (a.stage, a.nobody())) else { return Vec::new() };
        if stage == Stage::Warning || nobody {
            color = [1.0, 0.55, 0.08];
        }
        doors.extend(under_way(state, |_, _, _, door| door));
    }
    let panels = doors.into_iter().filter_map(|at| state.door_panels.get(door_at(state, at)?));
    let both = |(p, _): &(_, _)| {
        let p: &humanity_ship::door_panels::PanelPlacement = p;
        let out = p.rotation * Vec3::Z * LAMP_OUT_M;
        let over = p.center + Vec3::Y * (p.size.y + LAMP_UP_M);
        [out, -out].map(|o| (over + o, p.rotation, color))
    };
    panels.flat_map(both).collect()
}

/// The light the lamps give, for the frame's point lights (engine/frame_world_passes.rs).
pub(crate) fn lamps(state: &EngineState) -> Vec<crate::renderer::light::RoomLight> {
    lamp_places(state).into_iter().map(|(at, _, color)| crate::renderer::light::RoomLight::point(at, color, 6.0, LAMP_REACH_M)).collect()
}

/// The lamps themselves, lit from within, for the frame's draw list (engine/frame_lists_home.rs).
pub(crate) fn push_lamps(state: &mut EngineState, out: &mut Vec<crate::renderer::RenderObject>) {
    let places = lamp_places(state);
    let Some(&(_, _, [r, g, b])) = places.first() else { return };
    let color = [r, g, b, 1.0];
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (mesh, material) = *state.attack_lamp.get_or_insert_with(|| {
        (
            gpu.renderer.add_mesh(crate::renderer::mesh::Mesh::box_xyz(&gpu.renderer.device, LAMP_SIZE.x, LAMP_SIZE.y, LAMP_SIZE.z)),
            gpu.renderer.add_material_full(color, 0.0, 0.4, 1.0, 3.0),
        )
    });
    gpu.renderer.update_material_full(material, color, 0.0, 0.4, 1.0, 3.0);
    out.extend(places.into_iter().map(|(position, rotation, _)| crate::renderer::RenderObject { position, rotation, scale: Vec3::ONE, mesh, material, fade: 0.0 }));
}

/// The attack for the rigs (engine/ipc.rs `recorder_frame`), null when there is none.
pub(crate) fn json(state: &EngineState) -> serde_json::Value {
    let now = attacks::with(&state.data_store, |a| a.now.clone().map(|n| (n, a.part(ME).did.clone()))).flatten();
    now.map_or(serde_json::Value::Null, |(n, did)| serde_json::json!({ "row": n.row, "way": n.way, "drill": n.drill, "stage": n.stage, "left_s": n.left_s, "door": n.door, "braced": n.braced, "here": n.here(), "bodies": n.bodies, "did": did, "guns": n.guns, "lost": n.lost, "controls": n.controls, "growth": n.growth, "fire": n.fire, "scares": n.scares, "nest_s": n.nest_s }))
}

/// Their nests, for the rigs.
pub(crate) fn nests_json(state: &EngineState) -> serde_json::Value {
    attacks::with(&state.data_store, |a| serde_json::json!(a.nests)).unwrap_or_default()
}

/// The crew who are hurt, for the rigs.
pub(crate) fn hurt_json(state: &EngineState) -> serde_json::Value {
    attacks::with(&state.data_store, |a| serde_json::json!(a.hurt)).unwrap_or_default()
}

#[cfg(test)]
#[path = "attacks_tests.rs"]
mod tests;
