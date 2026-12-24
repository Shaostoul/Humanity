//! WHAT DRIVES ATTACKERS OFF, ABOARD (alien invasions rung 6c, 2026-12-23; docs/design/alien-invasions.md, section 10).
//! `humanity_systems::attack_scares` says whom the horn, the floodlight and the water spray keep off and for how long;
//! this is where they are seen and heard: each one's switch as a place to work at (`at_switch`, asked by
//! engine/attack_jobs.rs), the lamp on it that is green while it runs and the lit face of the floodlight (`push`), its light
//! (`lamp`), the water (`spray`), its sound (`sounds`) and what the HUD says of it (`view`, `push_marks`).
//!
//! Which there are, what each sounds like, its light and its water are rows of data/attacks/scares.ron.
//!
//! The light comes on and stays on: nothing here flashes.
//!
//! Its cost with no attack on: a look into the data store a frame. While one runs: one light, or up to about
//! 700 drops of water, or a sound every few seconds.

use glam::{Quat, Vec3};
use humanity_systems::attack_scares::{self as scares, Scare, Scares, ScaresNow};
use humanity_systems::attacks::{self, Attack, AttackGround, Stage, Ways};

use crate::engine::state::EngineState;
use crate::gui::areas::world::{ScareIs, ScareView};
use crate::renderer::light::RoomLight;
use crate::renderer::mesh::Mesh;
use crate::renderer::particles::{EmitterId, Space};
use crate::renderer::RenderObject;

/// How near its `stand` point a person has to be to work a switch, and how high up the wall they look for it, metres.
const REACH_M: f32 = 1.6;
const LOOK_AT_M: f32 = 1.35;
/// The lamp over a switch: its size, how high, and how far out from the switch's middle.
const LAMP_M: f32 = 0.04;
const LAMP_UP_M: f32 = 1.54;
const LAMP_OUT_M: f32 = 0.06;
/// The lit face of a floodlight: its size, and how far in front of its middle.
const FACE_M: Vec3 = Vec3::new(0.34, 0.22, 0.01);
const FACE_OUT_M: f32 = 0.09;
/// How near they are drawn, how near the switches have their ring on the HUD, and how far off one is heard, metres.
const DRAWN_M: f32 = 120.0;
const RING_M: f32 = 40.0;
const HEARD_M: f32 = 60.0;

/// What this game keeps of them from frame to frame.
#[derive(Debug, Default)]
pub(crate) struct Seen {
    /// Seconds until the one that runs is heard again.
    heard_in_s: f32,
    /// The water that is coming out.
    water: Option<EmitterId>,
    look: Option<Look>,
}

/// The mesh and the materials of the small things on the ship's walls that have to do with an attack, made once: a box of one metre; a
/// lamp's dark, green, amber and white; and a network cabinet's cable and its clean copy (engine/attack_controls.rs).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Look {
    cube: usize,
    pub(crate) dark: usize,
    pub(crate) green: usize,
    pub(crate) amber: usize,
    pub(crate) cable: usize,
    pub(crate) copy: usize,
    pub(crate) red: usize,
    pub(crate) grey: usize,
    white: usize,
}

impl Look {
    /// A block with its middle at `middle`. A box's mesh stands on its underside.
    pub(crate) fn block(&self, middle: Vec3, rotation: Quat, scale: Vec3, material: usize) -> RenderObject {
        RenderObject { position: middle - Vec3::Y * scale.y * 0.5, rotation, scale, mesh: self.cube, material, fade: 0.0 }
    }
}

/// `Look`, as soon as there is something to draw with.
pub(crate) fn look(state: &mut EngineState) -> Option<Look> {
    let gpu = state.gpu.as_mut()?;
    Some(*state.scares_seen.look.get_or_insert_with(|| {
        let r = &mut gpu.renderer;
        let cube = Mesh::box_xyz(&r.device, 1.0, 1.0, 1.0);
        Look {
            cube: r.add_mesh(cube),
            // A lamp that is dark; one that is lit, steady; and a floodlight's face.
            dark: r.add_material_full([0.05, 0.07, 0.05, 1.0], 0.0, 0.3, 0.0, 0.0),
            green: r.add_material_full([0.15, 1.0, 0.30, 1.0], 0.0, 0.4, 1.0, 3.0),
            amber: r.add_material_full([1.0, 0.55, 0.08, 1.0], 0.0, 0.4, 1.0, 3.0),
            // Yellow plastic, and a white card.
            cable: r.add_material_full([0.80, 0.58, 0.04, 1.0], 0.0, 0.45, 0.0, 0.0),
            copy: r.add_material_full([0.86, 0.87, 0.85, 1.0], 0.0, 0.5, 0.0, 0.0),
            // The cloth of a drill's flags.
            red: r.add_material_full([0.72, 0.03, 0.03, 1.0], 0.0, 0.85, 0.0, 0.0),
            grey: r.add_material_full([0.30, 0.31, 0.33, 1.0], 0.0, 0.85, 0.0, 0.0),
            white: r.add_material_full([1.0, 0.98, 0.94, 1.0], 0.0, 0.4, 1.0, 6.0),
        }
    }))
}

/// What `f` says of each one over the way under attack, with where its place stands. Nothing while nobody comes.
fn each<R>(state: &EngineState, mut f: impl FnMut(&Scare, &dyn Fn((f32, f32, f32)) -> Vec3, &ScaresNow) -> Option<R>) -> Vec<R> {
    let d = &state.data_store;
    let (Some(all), Some(ways), Some(ground)) = (d.get::<Scares>(scares::KEY), d.get::<Ways>(attacks::WAYS_KEY), d.get::<AttackGround>(AttackGround::KEY)) else { return Vec::new() };
    attacks::with(d, |a| {
        let now = a.now.as_ref()?;
        let origin = *ground.places.get(&ways.get(&now.way)?.zone)?;
        Some(all.over(now).filter_map(|s| f(s, &|p| origin + Vec3::new(p.0, p.1, p.2), &now.scares)).collect())
    })
    .flatten()
    .unwrap_or_default()
}

/// What `f` says of the one that runs.
fn running<R>(state: &EngineState, mut f: impl FnMut(&Scare, &dyn Fn((f32, f32, f32)) -> Vec3) -> Option<R>) -> Option<R> {
    each(state, |s, at, now| if now.runs() == Some(s.id.as_str()) { f(s, at) } else { None }).pop()
}

/// The switch that a person with their feet at `feet`, looking from `eye` along `look`, stands at and faces most squarely,
/// and how squarely (a cosine), while its way is under attack.
pub(crate) fn at_switch(state: &EngineState, now: &Attack, ways: &Ways, ground: &AttackGround, (feet, eye, look): (Vec3, Vec3, Vec3)) -> Option<(f32, String)> {
    let all = state.data_store.get::<Scares>(scares::KEY)?;
    let way = ways.get(&now.way)?;
    let faced = |s: &Scare| {
        let (switch, stand) = (ground.at(way, s.switch)?, ground.at(way, s.stand)?);
        let near = (feet.y - stand.y).abs() < 1.0 && glam::Vec2::new(feet.x - stand.x, feet.z - stand.z).length() < REACH_M;
        let squarely = (switch + Vec3::Y * LOOK_AT_M - eye).normalize_or_zero().dot(look.normalize_or_zero());
        (near && squarely >= 0.5).then(|| (squarely, s.id.clone()))
    };
    all.over(now).filter_map(faced).max_by(|a, b| a.0.total_cmp(&b.0))
}

/// The light of the one that runs, for the frame's lights (engine/frame_world_passes.rs).
pub(crate) fn lamp(state: &EngineState) -> Option<RoomLight> {
    running(state, |s, at| {
        let t = crate::renderer::light::light_type(s.light.as_deref()?)?;
        let from = at(s.at);
        Some(RoomLight::spot(from, t.color.into(), t.intensity, t.range, at(s.toward) - from, t.cone_inner_deg, t.cone_outer_deg))
    })
}

/// The water of the one that runs: started, kept or ended, in the home's own metres. It stops at the floor.
pub(crate) fn spray(state: &mut EngineState) {
    let wants = running(state, |s, at| Some((s.water.clone()?, at(s.at), at(s.toward), at((s.at.0, 0.0, s.at.2)).y)));
    let there = state.scares_seen.water.filter(|id| state.particle_system.get_mut(*id).is_some());
    state.scares_seen.water = match (wants, there) {
        (Some(_), Some(id)) => Some(id),
        (Some((effect, from, toward, floor)), None) => {
            let id = state.particle_system.start(&effect, from, Space::Home);
            if let Some(e) = state.particle_system.get_mut(id) {
                (e.dir_override, e.floor) = (Some((toward - from).normalize_or(Vec3::NEG_Y)), Some(floor));
            }
            Some(id)
        }
        (None, Some(id)) => {
            state.particle_system.end(id);
            None
        }
        (None, None) => None,
    };
}

/// Once a frame, after the systems: the sound of the one that runs, again and again, quieter the further off.
pub(crate) fn sounds(state: &mut EngineState, feet: Vec3) {
    let Some((sound, every_s, off)) = running(state, |s, at| Some((s.sound.clone(), s.every_s, at(s.at).distance(feet)))) else {
        state.scares_seen.heard_in_s = 0.0;
        return;
    };
    let seen = &mut state.scares_seen;
    seen.heard_in_s -= state.clock.dt;
    if seen.heard_in_s <= 0.0 {
        seen.heard_in_s = every_s;
        if state.aboard_station && off < HEARD_M {
            state.pending_hit_sfx.push(humanity_systems::hit_feel::Heard::new(sound, 1.0 - off / HEARD_M));
        }
    }
}

/// What the HUD's card says of them: the one that is on, whether it has power and what those outside make of it; or, while
/// none is, that there are some to switch on.
pub(crate) fn view(state: &EngineState, now: &Attack) -> Option<ScareView> {
    let all = state.data_store.get::<Scares>(scares::KEY)?;
    let words = |s: &Scare| humanity_core::i18n::t_dyn(&s.name).to_string();
    let Some((id, left_s)) = &now.scares.on else {
        let free: Vec<String> = all.over(now).filter(|s| now.scares.free(&s.id)).map(words).collect();
        let is = if now.stage == Stage::Retreat { None } else { Some(ScareIs::Free) };
        return is.filter(|_| !free.is_empty()).map(|is| ScareView { name: free.join(", "), is, left_s: 0.0 });
    };
    let is = match now.kind.as_ref() {
        _ if !now.scares.powered => ScareIs::NoPower,
        _ if now.scares.drove => ScareIs::Drives,
        Some(k) if k.follows.as_ref() == Some(id) && matches!(now.stage, Stage::Approach | Stage::Breach) => ScareIs::Draws,
        Some(k) if k.dreads.as_ref() != Some(id) && now.stage != Stage::Warning => ScareIs::Nothing,
        _ => ScareIs::Runs,
    };
    Some(ScareView { name: words(all.here(now, id)?), is, left_s: *left_s })
}

/// One ring for the switches, on the middle one, for whoever is near while one of them can be pressed.
pub(crate) fn push_marks(state: &mut EngineState, feet: Vec3) {
    let free = each(state, |s, at, now| now.free(&s.id).then(|| (humanity_core::i18n::t_dyn(&s.name).to_string(), at((s.switch.0, LOOK_AT_M, s.switch.1)))));
    let Some(&(_, at)) = free.get(free.len() / 2) else { return };
    if at.distance(feet) < RING_M {
        let names: Vec<String> = free.into_iter().map(|(name, _)| name).collect();
        let words = humanity_core::i18n::tf("attack.scare_switches", &[("names", &names.join(", "))]);
        state.gui_state.world.target_markers.push((words, state.home_frame().to_render(at), f64::from(at.distance(feet))));
    }
}

/// The lamps over the switches and the lit face of a floodlight that is on, into the frame's list.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    if !state.aboard_station {
        return;
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    let all = each(state, |s, at, now| {
        let (switch, stand) = (at((s.switch.0, LAMP_UP_M, s.switch.1)), at((s.stand.0, LAMP_UP_M, s.stand.1)));
        let on = now.runs() == Some(s.id.as_str());
        let from = at(s.at);
        let face = (on && s.light.is_some()).then(|| {
            // It hangs square on its wall and shines a little to one side: the face is the front of its case.
            let out = Vec3::X * (s.at.0 - s.switch.0).signum();
            (from + out * FACE_OUT_M, Quat::from_rotation_arc(Vec3::Z, out))
        });
        (switch.distance(feet) < DRAWN_M).then(|| (switch + (stand - switch).normalize_or_zero() * LAMP_OUT_M, on, face))
    });
    if all.is_empty() {
        return;
    }
    let Some(look) = look(state) else { return };
    for (lamp, on, face) in all {
        out.push(look.block(lamp, Quat::IDENTITY, Vec3::splat(LAMP_M), if on { look.green } else { look.dark }));
        out.extend(face.map(|(at, turned)| look.block(at, turned, FACE_M, look.white)));
    }
}

#[cfg(test)]
#[path = "attack_scares_tests.rs"]
mod tests;
