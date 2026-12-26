//! THE FLOOD HALL (2026-12-24, docs/design/water-effects.md, section 6): a glass room at the end of the effects row whose water is
//! worked out as it happens, from no weight to the ring's own. The operator: "having an entire flood with water and having it
//! change how it acts if it goes from zero G to the ring spinning at 1g."
//!
//! Its numbers are `data/water/flood.ron`, its place `flood` in `data/dev/effects_row.ron`; the water itself is
//! renderer/moving_water/room.rs. Here are the ring's turning in it, which the panel's dial sets (gui/flood_hall.rs), the glass, and
//! its walls. The effects row (effects_row.rs) calls it, so it is there when the row is: in Developer mode, near by, for you alone.

use std::sync::Arc;

use glam::{Mat4, Quat, Vec3};
use humanity_core::i18n;
use humanity_core::vertex::Vertex;
use humanity_ship::wall_collision::{SegmentKind, WallSegment};

use crate::engine::state::EngineState;
use crate::renderer::mesh::Mesh;
use crate::renderer::moving_water::room::{self, Def, Now};
use crate::renderer::moving_water::Hall;
use crate::renderer::RenderObject;

/// What things weigh on Earth, m/s2.
const G: f32 = 9.80665;
/// How thick its floor is, how thick its posts are, metres.
const FLOOR_M: f32 = 0.12;
const POST_M: f32 = 0.07;
/// How far off a person can use it, and leaves its panel behind, metres.
const REACH_M: f32 = 2.2;
const LEFT_M: f32 = 12.0;

/// The hall, as the engine keeps it.
#[derive(Default)]
pub(crate) struct FloodHall {
    def: Option<Arc<Def>>,
    /// Its room's lowest corner, home metres, while it stands there.
    at: Option<Vec3>,
    /// How fast it turns, radians a second, and how that grows each second.
    turns: f32,
    grows: f32,
    /// How long it has gone by itself.
    goes_s: f64,
    drawn: Option<Drawn>,
}

/// Its meshes, about the middle of its room, and what they were made for.
struct Drawn {
    def: Arc<Def>,
    /// The posts and pipes, the floor, the panes; and what each is made of.
    parts: [(usize, usize); 3],
}

fn read(state: &EngineState) -> Arc<Def> {
    let def = humanity_core::embedded_data::load_text_or_embedded(&state.data_dir, room::FILE, Def::parse).expect("the built-in water/flood.ron reads (a test reads it)");
    Arc::new(def)
}

/// data/water/flood.ron was saved while the game runs: the hall is built again. A file that does not read is refused, and it
/// stays as it was.
pub(crate) fn reload(state: &mut EngineState) {
    match std::fs::read_to_string(state.data_dir.join(room::FILE)).map_err(|e| e.to_string()).and_then(|t| Def::parse(&t)) {
        Ok(def) => {
            humanity_core::embedded_data::note_reads_again(room::FILE);
            state.effects_row.hall.def = Some(Arc::new(def));
            log::info!("data/{} was saved: the flood hall is built again", room::FILE);
        }
        Err(e) => {
            log::error!("data/{} was saved but cannot be read ({e}): the flood hall stays as it was", room::FILE);
            humanity_core::embedded_data::note_refused(room::FILE, &e);
        }
    }
}

/// How the ring turns there: the line it turns about, in the home's own directions, and how far that is over the floor.
fn ring(state: &EngineState, at: Vec3, def: &Def) -> (Vec3, f32) {
    let home = state.home_frame();
    let turn = crate::engine::zone_view::turning(state, home.to_render(at), G).map(|t| home.rot.inverse() * t);
    match turn.filter(|t| t.length() > 1.0e-6) {
        Some(t) => (t.normalize(), G / t.length_squared()),
        None => (Vec3::NEG_X, def.floor_radius_m),
    }
}

/// How fast it turns a moment later: toward `aim`, by no more than `most`. And how much that grew.
fn toward(turns: f32, aim: f32, most: f32) -> (f32, f32) {
    let step = (aim - turns).clamp(-most, most);
    (turns + step, step)
}

/// Once a frame (effects_row.rs `frame`): it stands with its middle at `middle` on the street, home metres, or not at all.
pub(crate) fn frame(state: &mut EngineState, dt: f32, middle: Option<Vec3>) {
    let Some(middle) = middle else {
        if state.effects_row.hall.at.take().is_some() {
            let panel = &mut state.gui_state.world_dev.effects_row.hall;
            (panel.stands, panel.open) = (false, false);
        }
        return;
    };
    let def = match &state.effects_row.hall.def {
        Some(d) => d.clone(),
        None => read(state),
    };
    let (_, radius) = ring(state, middle, &def);
    let still = state.gui_state.prefs.settings.reduce_motion;
    let (hall, panel) = (&mut state.effects_row.hall, &mut state.gui_state.world_dev.effects_row.hall);
    let size = def.size();
    hall.at = Some(middle + Vec3::new(-0.5 * size.x, FLOOR_M, -0.5 * size.z));
    let full = Now::turning_for(G, radius);
    if hall.def.is_none() {
        panel.begin(still);
        hall.turns = if still { full } else { 0.0 };
    }
    hall.def = Some(def.clone());
    panel.stands = true;
    if panel.by_itself && !still {
        hall.goes_s += f64::from(dt);
        panel.weight = def.weighs_by_itself(hall.goes_s);
    } else {
        hall.goes_s = 0.0;
    }
    let step;
    (hall.turns, step) = toward(hall.turns, Now::turning_for(panel.weight * G, radius), full / def.spin_up_s * dt);
    hall.grows = if dt > 0.0 { step / dt } else { 0.0 };
    panel.now = hall.turns * hall.turns * radius / G;
    if panel.open {
        let costs = humanity_core::frame_costs::snapshot();
        panel.gpu_ms = costs.gpu_measurable("gpu.water_room").then(|| costs.value("gpu.water_room") as f32);
        let across_cm = (room::ball_m(def.cell_m, def.bits) * 200.0).round() as i32;
        panel.simplified = i18n::tf("flood_hall.simplified", &[("n", &def.most), ("cm", &across_cm), ("skin", &(def.skin.round() as i32)), ("s", &(def.spin_up_s.round() as i32))]);
    }
    if state.gpu.is_some() && state.effects_row.hall.drawn.as_ref().is_none_or(|d| !Arc::ptr_eq(&d.def, &def)) {
        build(state, def);
    }
}

/// Its water, for the renderer (engine/effects.rs `hand_over_water`).
pub(crate) fn halls(state: &EngineState) -> Vec<Hall> {
    let hall = &state.effects_row.hall;
    let (Some(def), Some(at)) = (&hall.def, hall.at) else { return Vec::new() };
    let panel = &state.gui_state.world_dev.effects_row.hall;
    let (axis, radius_m) = ring(state, at, def);
    let now = Now { axis, radius_m, turns: hall.turns, grows: hall.grows, pipe: panel.pipe, drain: panel.drain, again: panel.again, lies: state.gui_state.prefs.settings.reduce_motion };
    vec![Hall { id: 1, def: def.clone(), now, into: state.home_frame().matrix() * Mat4::from_translation(at) }]
}

/// Where a line of sight goes into a box, how far along it.
fn meets(from: Vec3, way: Vec3, lo: Vec3, hi: Vec3) -> Option<f32> {
    let (a, b) = ((lo - from) / way, (hi - from) / way);
    let (near, far) = (a.min(b).max_element().max(0.0), a.max(b).min_element());
    (near <= far).then_some(near)
}

/// How far the player is from it; and whether they stand before it and look at it.
fn looked_at(state: &EngineState) -> Option<(f32, bool)> {
    let (at, size) = (state.effects_row.hall.at?, state.effects_row.hall.def.as_ref()?.size());
    let home = state.home_frame();
    let (eye, look) = (home.to_home(state.camera.position), home.rot.inverse() * state.camera.forward());
    let away = eye.distance(eye.clamp(at, at + size));
    Some((away, away < REACH_M && meets(eye, look, at, at + size).is_some_and(|m| m < 2.0 * REACH_M)))
}

/// The crosshair's line at it, when it is looked at, and a panel left behind closes.
pub(crate) fn prompt(state: &mut EngineState) -> Option<String> {
    let (away, looked_at) = looked_at(state)?;
    let panel = &mut state.gui_state.world_dev.effects_row.hall;
    panel.open &= away < LEFT_M;
    if panel.open || !looked_at {
        return None;
    }
    let key = humanity_core::input::bindings::pretty_key_name(state.gui_state.prefs.keybinds.pair(humanity_core::input::bindings::GameAction::Interact).0);
    Some(i18n::tf("flood_hall.prompt", &[("key", &key)]))
}

/// The use key before it. False when the player looks at something else.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    if !looked_at(state).is_some_and(|l| l.1) {
        return false;
    }
    state.gui_state.world_dev.effects_row.hall.open = true;
    state.controller.stop_movement();
    true
}

/// Stand the player before it.
pub(crate) fn go_there(state: &mut EngineState) {
    let Some((at, def)) = state.effects_row.hall.at.zip(state.effects_row.hall.def.clone()) else { return };
    // From the garden's side, looking across the street into it.
    let size = def.size();
    let eye = at + Vec3::new(size.x + 1.0, 1.7 - FLOOR_M, 0.8 * size.z);
    let to = at + Vec3::new(0.3 * size.x, 0.35 * size.y, 0.4 * size.z);
    let (eye, to) = (state.home_frame().to_render(eye), state.home_frame().to_render(to));
    crate::engine::home_plot::put_player_at(state, eye);
    let way = (to - eye).normalize_or(Vec3::Z);
    (state.camera.yaw, state.camera.pitch) = (way.x.atan2(-way.z), way.y.asin());
}

/// `{"effects_row":"flood:weight:0.5"}`, `"flood:pipe"`, `"flood:drain"`, `"flood:again"`, `"flood:open"`, `"flood:alone"` (it goes by
/// itself or not), and `"flood:go"`, which stands you before it: for the rigs and for pictures (effects_row.rs `dev_verb`).
pub(crate) fn dev_verb(state: &mut EngineState, what: &str, value: Option<&str>) -> String {
    let still = state.gui_state.prefs.settings.reduce_motion;
    if state.effects_row.hall.at.is_none() {
        return "the hall is not up".into();
    }
    let panel = &mut state.gui_state.world_dev.effects_row.hall;
    match what {
        "weight" => match value.and_then(|v| v.parse::<f32>().ok()) {
            Some(v) => (panel.weight, panel.by_itself) = (v.clamp(0.0, 1.0), false),
            None => return "flood:weight:<0 to 1>".into(),
        },
        "pipe" => panel.pipe = !panel.pipe,
        "drain" => panel.drain = !panel.drain,
        "again" => panel.begin(still),
        "open" => panel.open = !panel.open,
        "alone" => panel.by_itself = !panel.by_itself,
        "go" => go_there(state),
        _ => return format!("not a verb of the flood hall: {what:?}"),
    }
    format!("flood hall: {:?}", state.gui_state.world_dev.effects_row.hall)
}

/// Its glass stops who walks into it. In the home's metres, with the trams' (engine/frame_collide_drive.rs).
pub(crate) fn walls(state: &EngineState) -> Vec<WallSegment> {
    let hall = &state.effects_row.hall;
    let (Some(def), Some(at)) = (&hall.def, hall.at) else { return Vec::new() };
    let (lo, hi) = (at, at + def.size());
    let corners = [(lo.x, lo.z), (hi.x, lo.z), (hi.x, hi.z), (lo.x, hi.z)];
    (0..4).map(|i| WallSegment { a: corners[i], b: corners[(i + 1) % 4], half_thickness: POST_M, y0: lo.y - FLOOR_M, y1: hi.y, kind: SegmentKind::Wall }).collect()
}

type Shape = (Vec<Vertex>, Vec<u32>);

fn add(to: &mut Shape, (v, i): Shape, place: impl Fn(Vec3) -> Vec3, turn: Quat) {
    let first = to.0.len() as u32;
    to.0.extend(v.into_iter().map(|v| Vertex { position: place(v.position.into()).to_array(), normal: (turn * Vec3::from(v.normal)).to_array(), ..v }));
    to.1.extend(i.into_iter().map(|i| i + first));
}

/// A block from corner to corner.
fn block(to: &mut Shape, lo: Vec3, hi: Vec3) {
    let s = hi - lo;
    // (The box stands on its foot.)
    let foot = (0.5 * (lo + hi)).with_y(lo.y);
    add(to, Mesh::box_xyz_data(s.x, s.y, s.z), |p| p + foot, Quat::IDENTITY);
}

/// A round bar from end to end.
fn bar(to: &mut Shape, a: Vec3, b: Vec3, thick_m: f32) {
    let turn = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y));
    add(to, Mesh::cylinder_capped_data(0.5 * thick_m, a.distance(b), 20), |p| turn * p + a, turn);
}

/// What it is built of, about the middle of its room: the posts, the rails, the pipe and the drain; the floor; the panes.
fn shapes(def: &Def) -> [Shape; 3] {
    let (mut dark, mut floor, mut glass) = (Shape::default(), Shape::default(), Shape::default());
    let v = Vec3::new;
    let (m, s) = (def.size() * 0.5, def.size());
    // From the room's lowest corner.
    let from = |p: Vec3| p - m;
    const T: f32 = POST_M;
    block(&mut floor, from(v(-T, -FLOOR_M, -T)), from(v(s.x + T, 0.0, s.z + T)));
    // Lines on it, half a metre apart, that show how the water bends what is under it.
    let line = |a: f32, along: usize| {
        let (mut lo, mut hi) = (v(0.0, 0.0, 0.0), v(s.x, 0.002, s.z));
        (lo[along], hi[along]) = (a - 0.004, a + 0.004);
        (from(lo), from(hi))
    };
    for along in [0, 2] {
        for k in 1..(s[along] / 0.5).ceil() as u32 {
            let (lo, hi) = line(k as f32 * 0.5, along);
            block(&mut dark, lo, hi);
        }
    }
    let thirds = [-T, 0.5 * (s.z - T), s.z];
    for x in [-T, s.x] {
        for z in thirds {
            block(&mut dark, from(v(x, 0.0, z)), from(v(x + T, s.y, z + T)));
        }
        block(&mut dark, from(v(x, s.y, -T)), from(v(x + T, s.y + T, s.z + T)));
    }
    for z in [-T, s.z] {
        block(&mut dark, from(v(0.0, s.y, z)), from(v(s.x, s.y + T, z + T)));
    }
    // The panes, a little outside the water, or its face and theirs would be one.
    let (near, thin) = (0.012, 0.012);
    for x in [-near - thin, s.x + near] {
        for z in [0, 1] {
            block(&mut glass, from(v(x, 0.0, thirds[z] + T)), from(v(x + thin, s.y, thirds[z + 1])));
        }
    }
    for z in [-near - thin, s.z + near] {
        block(&mut glass, from(v(0.0, 0.0, z)), from(v(s.x, s.y, z + thin)));
    }
    block(&mut glass, from(v(0.0, s.y + near, 0.0)), from(v(s.x, s.y + near + thin, s.z)));
    // The pipe comes up outside the wall nearest to its end, and through it.
    let end = Vec3::from(def.pipe.at);
    let (inside, outside) = if end.x < m.x { (0.0, -T - 0.08) } else { (s.x, s.x + T + 0.08) };
    let bend = v(outside, end.y, end.z);
    bar(&mut dark, from(v(outside, -FLOOR_M, end.z)), from(bend + Vec3::Y * 0.5 * def.pipe.wide_m), def.pipe.wide_m);
    bar(&mut dark, from(bend), from(end), def.pipe.wide_m);
    let ring = (inside - outside).signum() * 0.02;
    bar(&mut dark, from(v(inside - ring, end.y, end.z)), from(v(inside + ring, end.y, end.z)), 1.6 * def.pipe.wide_m);
    // The drain.
    let drain = v(def.drain.at.0, 0.0, def.drain.at.1);
    bar(&mut dark, from(drain - Vec3::Y * 0.01), from(drain + Vec3::Y * 0.004), def.drain.wide_m);
    [dark, floor, glass]
}

/// Make its meshes, or make them again for a file that was saved.
fn build(state: &mut EngineState, def: Arc<Def>) {
    let r = &mut gpu!(state).renderer;
    let meshes = shapes(&def).map(|(v, i)| Mesh::from_vertices(&r.device, &v, &i));
    let hall = &mut state.effects_row.hall;
    if let Some(d) = &mut hall.drawn {
        for (mesh, (slot, _)) in meshes.into_iter().zip(d.parts) {
            r.replace_mesh(slot, mesh);
        }
        d.def = def;
        return;
    }
    // theme-exempt: dark metal, pale stone and the homes' own glass, things in the world and not the interface.
    let made_of = [r.add_material_typed([0.05, 0.055, 0.065, 1.0], 0.3, 0.5, 0.0), r.add_material_typed([0.40, 0.43, 0.43, 1.0], 0.0, 0.55, 0.0), r.add_material_full(humanity_ship::home_structure::GLASS_ROOF_RGBA, 0.0, 0.08, 1.0, 0.0)]; // theme-exempt: see above
    let mut made_of = made_of.into_iter();
    let parts = meshes.map(|m| (r.add_mesh(m), made_of.next().unwrap_or_default()));
    hall.drawn = Some(Drawn { def, parts });
}

/// It, into this frame's draw lists, in the home's metres.
pub(crate) fn push_render_objects(state: &EngineState, solid: &mut Vec<RenderObject>, see_through: &mut Vec<RenderObject>) {
    let hall = &state.effects_row.hall;
    let (Some(d), Some(at)) = (&hall.drawn, hall.at) else { return };
    let position = at + d.def.size() * 0.5;
    for (i, (mesh, material)) in d.parts.into_iter().enumerate() {
        let list = if i == 2 { &mut *see_through } else { &mut *solid };
        list.push(RenderObject { position, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material, fade: 0.0 });
    }
}

#[cfg(test)]
#[path = "flood_hall_tests.rs"]
mod tests;
