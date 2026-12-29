//! CLEAR TANKS AND PIPES, the engine's half (docs/design/clear-pipes-and-tanks.md): how high the liquid stands in each
//! clear tank of the home this frame and how it sways. What a tank is like is data/homes/clear_vessels.ron
//! (humanity_ship's clear_vessels.rs), how the water sways slosh.rs beside this, how it is drawn
//! renderer/clear_vessels.rs.
//!
//! THE LEVEL IS THE TANK'S OWN: its `WaterTank`'s liters over what it holds, so it falls as the household draws and
//! rises as the makers fill it. Empty is empty.
//!
//! WHAT MOVES THE WATER, so far: walking into the tank. Settings > "Reduce motion" keeps it flat.
//!
//! Only for the eye: nothing reads the sway back, it is not saved, and nothing of it is sent to anybody.

use std::collections::HashMap;

use glam::{Quat, Vec3};
use humanity_core::ecs::components::{MachineInstanceId, WaterTank};
use humanity_ship::clear_vessels::{ClearVessels, Tank};
use humanity_ship::machines::PlacedMachine;

use crate::engine::slosh::{steepest, swing, Slosh};
use crate::engine::state::EngineState;
use crate::renderer::clear_vessels::Tube;

/// Farther than this from the eye a tank's liquid is not drawn, metres: its clear wall is a few pixels wide.
const REACH_M: f32 = 60.0;
/// Between a tank's wall and the middle of somebody who leans on it, metres.
const LEANS_M: f32 = 0.35;
/// How much of a walker's speed a bump gives the tank. Judged by eye.
const BUMP: f32 = 0.06;
/// The most a bump moves it, metres a second, however fast the walker.
const BUMP_MOST: f32 = 0.35;

#[derive(Default)]
pub(crate) struct State {
    /// The file as read; None until it is asked for, and again when it was saved.
    data: Option<ClearVessels>,
    /// Whether the home's bodies as they stand were built with clear tanks, and which are (`clear_models`).
    built: Option<bool>,
    clear: Vec<(String, Tank)>,
    /// How the water in each tank moves, by its machine's id. Still water is left out.
    sway: HashMap<String, Slosh>,
    /// The tank somebody leaned on last frame, and where the eye was, home metres.
    leaning: Option<String>,
    eye: Option<Vec3>,
    /// The clear pipes (clear_pipes.rs).
    pub pipes: crate::engine::clear_pipes::Pipes,
    /// The dev switch {"clear_vessels":"0"}.
    pub pin: Option<bool>,
}

impl State {
    /// data/homes/clear_vessels.ron was saved: read it again, and build the tanks again.
    pub(crate) fn reread(&mut self) {
        self.data = None;
        self.built = None;
    }
}

fn on(state: &EngineState) -> bool {
    state.clear_vessels.pin.unwrap_or(state.gui_state.prefs.settings.clear_vessels)
}

fn data(state: &mut EngineState) -> &ClearVessels {
    let dir = state.asset_manager.data_dir().to_path_buf();
    state.clear_vessels.data.get_or_insert_with(|| {
        ClearVessels::load(&dir).unwrap_or_else(|e| {
            log::error!("clear tanks and pipes: {e}");
            ClearVessels { liquids: Vec::new(), tanks: Vec::new(), pipes: Vec::new() }
        })
    })
}

/// Give each tank you can look into the model with the clear wall, where there is one. Called as the home's bodies are
/// built (home_meshes.rs `build_machine_bodies`); `models` is false where they are drawn as plain boxes.
pub(crate) fn clear_models(state: &mut EngineState, types: &HashMap<String, String>, placements: &mut [PlacedMachine], models: bool) {
    let on = on(state);
    state.clear_vessels.built = Some(on);
    state.clear_vessels.clear.clear();
    if !on || !models {
        return;
    }
    let tanks = data(state).tanks.clone();
    for p in placements {
        let Some(t) = types.get(&p.id).and_then(|ty| tanks.iter().find(|t| &t.machine == ty)) else { continue };
        if state.asset_manager.resolve_model_path(&t.model).is_file() {
            p.model = Some(t.model.clone());
            state.clear_vessels.clear.push((p.id.clone(), t.clone()));
        }
    }
}

/// Once a frame, before the scene's lists are made: the home's bodies are built again when the switch was turned.
pub(crate) fn before_scene(state: &mut EngineState) {
    if !state.machine_objects.is_empty() && state.clear_vessels.built != Some(on(state)) {
        // An empty list takes the rebuild down its full path, as Furniture detail's does (furniture_detail.rs).
        state.machine_objects.clear();
        crate::engine::home_meshes::rebuild_machine_objects(state);
        crate::engine::home_meshes::rebuild_connection_objects(state);
    }
}

/// The pipes that are clear now, for the home's pipes as they are laid (home_meshes.rs `rebuild_connection_objects`).
pub(crate) fn clear_kinds(state: &mut EngineState) -> Vec<humanity_ship::clear_vessels::ClearPipe> {
    if on(state) { data(state).pipes.clone() } else { Vec::new() }
}

/// One tank with its liquid: where its foot stands in home metres, and how high the liquid is.
struct Filled {
    id: String,
    tank: Tank,
    foot: Vec3,
    level: f32,
}

/// The clear tanks of the home near the eye that have any liquid in them.
fn filled(state: &EngineState) -> Vec<Filled> {
    let build = &state.gui_state.build;
    if build.showroom_active || build.construction_hidden_types.contains("Machine") {
        return Vec::new();
    }
    let eye = state.seen_from_home();
    let cut = &state.home_draw.cut;
    let near = |foot: Vec3| foot.distance(eye) < REACH_M && !cut.hides(foot);
    let mut out: Vec<Filled> = Vec::new();
    for (id, tank) in &state.clear_vessels.clear {
        let Some(at) = state.machine_pick.iter().position(|(i, ..)| i == id).and_then(|i| state.machine_objects.get(i)).map(|m| m.2) else { continue };
        if near(at) {
            out.push(Filled { id: id.clone(), tank: tank.clone(), foot: at + Vec3::Y * tank.from_m, level: 0.0 });
        }
    }
    if !out.is_empty() {
        for (id, w) in state.game_world.world.query::<(&MachineInstanceId, &WaterTank)>().iter() {
            for f in out.iter_mut().filter(|f| f.id == id.0) {
                f.level = f.tank.level(w.liters, w.capacity_l);
            }
        }
    }
    out.retain(|f| f.level > 0.0);
    out
}

/// The way somebody who walked from `before` to `eye` in `dt` seconds pushes a tank of radius `r` whose foot is at `foot`,
/// metres a second: None when they do not touch it.
fn bump(foot: Vec3, r: f32, tall: f32, before: Vec3, eye: Vec3, dt: f32) -> Option<[f32; 2]> {
    let to = Vec3::new(foot.x - eye.x, 0.0, foot.z - eye.z);
    let beside = eye.y > foot.y && eye.y < foot.y + tall + 1.5 && to.length() < r + LEANS_M;
    if !beside || dt <= 0.0 {
        return None;
    }
    let went = Vec3::new(eye.x - before.x, 0.0, eye.z - before.z) / dt;
    let into = to.normalize_or_zero();
    let speed = (went.dot(into).max(0.0) * BUMP).min(BUMP_MOST);
    Some([into.x * speed, into.z * speed])
}

/// Step the water by `dt` seconds and hand this frame's tanks to the renderer. Call once a frame, after the camera is
/// placed and before the scene is drawn.
pub(crate) fn frame(state: &mut EngineState, dt: f32) {
    let filled = filled(state);
    let eye = state.seen_from_home();
    let g = state.controller.interior_gravity();
    let flat = state.gui_state.prefs.settings.reduce_motion;
    let before = state.clear_vessels.eye.replace(eye).unwrap_or(eye);
    let mut leaning = None;
    let home = state.home_frame();
    let mut tubes = Vec::with_capacity(filled.len());
    let mut sway = std::mem::take(&mut state.clear_vessels.sway);
    for f in &filled {
        let (r, tall) = (f.tank.radius_m, f.tank.tall());
        let w = swing(r, f.level, g);
        let mut s = sway.remove(&f.id).unwrap_or_default();
        if let Some(push) = bump(f.foot, r, tall, before, eye, dt) {
            // The one step that brings them against it is the knock; leaning on it is none.
            if state.clear_vessels.leaning.as_deref() != Some(f.id.as_str()) && !flat {
                s.knock(push, w, g);
            }
            leaning = Some(f.id.clone());
        }
        s.step(dt.min(0.1), w, f.tank.fades, steepest(r, f.level, tall));
        if flat {
            s = Slosh::default();
        }
        let (turn, off): (Quat, Vec3) = home.standing_at(f.foot.z);
        let liquid = data(state).liquid(&f.tank.liquid).map_or((0.0, 0.0, 0.0), |l| l.takes);
        tubes.push(Tube {
            foot: turn * f.foot + off,
            turn,
            radius: r,
            long: tall,
            level: f.level,
            lean: s.lean,
            takes: [liquid.0, liquid.1, liquid.2],
            bubble_every: 0.0,
            gone: 0.0,
            seed: 0.0,
        });
        if !s.still() {
            state.clear_vessels.sway.insert(f.id.clone(), s);
        }
    }
    state.clear_vessels.leaning = leaning;
    data(state);
    if let Some(of) = state.clear_vessels.data.take() {
        tubes.extend(crate::engine::clear_pipes::frame(state, &of, dt));
        state.clear_vessels.data = Some(of);
    }
    let camera = &state.camera;
    if let Some(gpu) = state.gpu.as_mut() {
        gpu.renderer.clear_vessels.set(camera, &tubes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WALKING INTO A TANK KNOCKS IT the way the walker goes, by how fast they go into it and no more than a shove; past
    /// it, over it or out of reach nothing happens.
    #[test]
    fn walking_into_a_tank_knocks_it() {
        let foot = Vec3::new(10.0, -18.0, 5.0);
        let at = |x: f32, z: f32| Vec3::new(x, -16.4, z);
        let hit = |before: Vec3, eye: Vec3| bump(foot, 0.85, 1.762, before, eye, 0.1);
        let [x, z] = hit(at(8.7, 5.0), at(8.85, 5.0)).expect("against it");
        assert!((x - 1.5 * BUMP).abs() < 1e-3 && z.abs() < 1e-3, "{x} {z}");
        let along = hit(at(8.85, 4.9), at(8.85, 5.0)).expect("against it");
        assert!(along[0].abs() < 0.01, "sliding along it is no knock: {along:?}");
        assert_eq!(hit(at(8.0, 5.0), at(8.5, 5.0)), None, "half a metre off");
        assert_eq!(hit(at(8.7, 5.0) + Vec3::Y * 18.0, at(8.85, 5.0) + Vec3::Y * 18.0), None, "on the deck over it");
        let [fast, _] = hit(at(5.0, 5.0), at(8.85, 5.0)).expect("against it");
        assert!((fast - BUMP_MOST).abs() < 1e-3, "{fast}");
    }
}
