//! THE POOL AND THE SPOUT IN THE BUILD EDITOR (2026-12-24, docs/design/water-effects.md, section 5): what a click puts down,
//! what a drag moves, and the lines that show both. What water they make is engine/home_water.rs; the panel is
//! gui/pages/construction/water.rs, where every number here is a field too.
//!
//! A POOL is put on a floor or in a bowl: the water spreads from there until something stops it. Its handle stands on the
//! water; dragged up and down it says how high the water stands, and holds at the rim for a moment.
//!
//! A SPOUT is a line. Its one end sticks to a surface, the other hangs in the air and says which way and how strongly; the
//! ring there is how wide it is. The curve the water will take is drawn all the way to where it comes down.

use glam::{Quat, Vec3};
use humanity_ship::home_water::{HomeWater, PlacedPool, PlacedSpout, WIDE_M};
use humanity_ship::ship_structure::{zone_body, zone_body_mut};

use crate::engine::editor::{active_zone_origin, cursor_storey_hit, in_storey_band, storey_pick_band};
use crate::engine::frame_vars::FrameVars;
use crate::engine::state::{EngineState, ObjectGrab};
use crate::gui::pages::construction::water::{self as panel, Picked, Tool};
use crate::renderer::ground_look::{Asked, Ground, Look};
use crate::renderer::line::{push_circle_3d, push_polyline};
use crate::renderer::RenderObject;

/// How far round the cursor surfaces are known, metres.
const REACH_M: f32 = 5.0;
/// A new spout: how long its line is and how wide it is, metres.
const NEW_M: (f32, f32) = (1.0, 0.012);
/// Water stands this far under the rim when a pool is new, part of its depth.
const NEW_PART: f32 = 0.85;
/// A spout that is put in a pool stands this far out of its water, metres.
const OUT_M: f32 = 0.03;
/// The handle holds at the rim within this, metres.
const HOLDS_M: f32 = 0.025;
/// A line this near to straight up is straight up (the sine of the angle).
const UPRIGHT: f32 = 0.06;

/// What a press took hold of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Held {
    /// The water of a pool.
    Level(usize),
    /// A spout's end on the surface, and its end in the air: that moves on a plane through where it was, square to the look.
    Foot(usize),
    Tip { nth: usize, at: Vec3, square: Vec3 },
}

/// The engine's own.
#[derive(Default)]
pub(crate) struct WaterTools {
    seen: Option<Ground>,
    asked: Option<Asked>,
    /// The home as it was looked at (`HomeDraw::edits`).
    edits: u64,
}

/// The cursor's line of sight in the home's metres.
fn sight(state: &EngineState) -> (Vec3, Vec3) {
    let sz = gpu_ref!(state).window.inner_size();
    let (eye, way) = state.camera.pick_ray(state.cursor_pos, (sz.width as f32, sz.height as f32));
    let home = state.home_frame();
    let eye = home.to_home(eye);
    (eye, home.turn_at(eye.z).inverse() * way)
}

fn water(state: &EngineState) -> Option<&HomeWater> {
    zone_body(&state.gui_state.build.ship_structure, state.gui_state.build.construction_zone).map(|h| &h.water)
}

/// Change the water of the zone being edited. The home counts as edited, but nothing of it is built anew.
fn change<R>(state: &mut EngineState, f: impl FnOnce(&mut HomeWater) -> R) -> Option<R> {
    let body = zone_body_mut(&mut state.gui_state.build.ship_structure, state.gui_state.build.construction_zone)?;
    let out = f(&mut body.water);
    state.gui_state.build.water.edited = true;
    Some(out)
}

/// Where the cursor meets something, and whether it is that thing's side. The floor of the storey where nothing nearer is
/// known.
fn surface(state: &EngineState) -> Option<(Vec3, bool)> {
    let (eye, way) = sight(state);
    let met = state.water_tools.seen.as_ref().and_then(|s| s.met(eye, way));
    met.or_else(|| cursor_storey_hit(state).map(|h| (Vec3::new(h.x, h.y, h.z), false)))
}

/// Keep the surfaces round the cursor known while a tool is held or a spout's foot is dragged. Once a frame.
pub(crate) fn frame(state: &mut EngineState) {
    let b = &state.gui_state.build;
    let wanted = b.construction_active && (b.water.tool.is_some() || matches!(state.construction_object_grab, Some(ObjectGrab::Water(Held::Foot(_)))));
    if !wanted {
        state.water_tools = WaterTools::default();
        return;
    }
    match state.water_tools.asked.as_mut().map(|a| a.take()) {
        Some(Ok(None)) => return,
        Some(Ok(Some(seen))) => (state.water_tools.seen, state.water_tools.asked) = (Some(seen), None),
        Some(Err(())) => state.water_tools.asked = None,
        None => {}
    }
    let Some(hit) = cursor_storey_hit(state) else { return };
    let eye = state.home_frame().to_home(state.camera.position);
    // As high as one can click: under the eye, and under the ceiling of the storey one works on.
    let top = storey_pick_band(state).map_or(hit.y + 2.6, |b| b.1.min(hit.y + 2.6));
    let look = Look { at: (hit.x, hit.z), reach_m: REACH_M, plane: eye.y.min(top - 0.1), top };
    let known = state.water_tools.seen.as_ref().is_some_and(|s| {
        let was = s.look;
        (was.at.0 - hit.x).hypot(was.at.1 - hit.z) < 0.4 * REACH_M && (was.plane - look.plane).abs() < 0.3
    });
    if known && state.water_tools.edits == state.home_draw.edits {
        return;
    }
    let things = crate::engine::home_water::things(state);
    state.water_tools.edits = state.home_draw.edits;
    state.water_tools.asked = Some(gpu_ref!(state).renderer.look_from_above(look, &things));
}

/// Nothing else is selected with a pool or a spout.
fn alone(state: &mut EngineState) {
    let b = &mut state.gui_state.build;
    b.construction_wall_selected = None;
    b.construction_machine_selected = None;
    b.construction_light_selected = None;
    b.construction_structure_selected = None;
    b.construction_road_node_selected = None;
    b.construction_conduit_node_selected = None;
    b.construction_storeys.slab_selected = None;
}

/// Drop what the held tool puts down at the cursor.
pub(crate) fn try_place(state: &mut EngineState) {
    let Some(tool) = state.gui_state.build.water.tool else { return };
    let Some((p, side)) = surface(state) else { return };
    let (_, way) = sight(state);
    let zo = active_zone_origin(state);
    let at = p - zo;
    match tool {
        Tool::Pool => {
            let nth = change(state, |w| {
                w.pools.push(PlacedPool { at: at.into(), level: at.y, round_m: None });
                w.pools.len() - 1
            });
            state.gui_state.build.water.picked = nth.map(Picked::Pool);
            state.gui_state.build.water.fresh = nth;
            state.gui_state.build.water.open_at = None;
        }
        Tool::Spout => {
            // Up from a floor; out of a wall towards the room.
            let out = Vec3::new(-way.x, 0.0, -way.z).normalize_or(Vec3::X);
            // In a pool its end stands a little out of the water.
            let p = state.home_waters.over(p).map_or(p, |level| Vec3::new(p.x, level + OUT_M, p.z));
            let at = p - zo;
            let line = if side { (out + Vec3::Y * 0.5).normalize() * 0.3 } else { Vec3::Y * NEW_M.0 };
            let nth = change(state, |w| {
                w.spouts.push(PlacedSpout { at: at.into(), tip: (at + line).into(), wide_m: NEW_M.1, on: true, set: 0 });
                w.spouts.len() - 1
            });
            state.gui_state.build.water.picked = nth.map(Picked::Spout);
            // The same press pulls its other end.
            if let Some(nth) = nth {
                state.construction_object_grab = Some(ObjectGrab::Water(Held::Tip { nth, at: p + line, square: -way }));
                state.construction_grab_press = Some(state.cursor_pos);
            }
        }
    }
    alone(state);
}

/// Where the handle of a pool stands: on its water, over the point it was put down at.
fn handle(zo: Vec3, p: &PlacedPool, stands: Option<f32>) -> Vec3 {
    zo + Vec3::new(p.at.0, stands.unwrap_or(p.level).max(p.at.1), p.at.2)
}

fn stands(state: &EngineState, nth: usize) -> Option<f32> {
    state.gui_state.build.water.told.iter().find(|t| t.nth == nth)?.stands
}

/// A press on a handle takes it. `blocked`: the pools, and the spouts, are locked or hidden.
pub(crate) fn try_pick(state: &mut EngineState, blocked: [bool; 2]) -> bool {
    let (eye, way) = sight(state);
    let zo = active_zone_origin(state);
    let band = storey_pick_band(state);
    let Some(w) = water(state) else { return false };
    let mut handles: Vec<(Vec3, Picked, Held)> = Vec::new();
    for (nth, s) in w.spouts.iter().enumerate().filter(|_| !blocked[1]) {
        let (at, tip) = (zo + Vec3::from(s.at), zo + Vec3::from(s.tip));
        handles.push((tip, Picked::Spout(nth), Held::Tip { nth, at: tip, square: -way }));
        handles.push((at, Picked::Spout(nth), Held::Foot(nth)));
    }
    handles.extend(w.pools.iter().enumerate().filter(|_| !blocked[0]).map(|(nth, p)| (handle(zo, p, stands(state, nth)), Picked::Pool(nth), Held::Level(nth))));
    let near = |p: Vec3| {
        let far = (p - eye).dot(way);
        let off = p.distance(eye + way * far);
        (far > 0.0 && off < 0.03 + 0.012 * far && in_storey_band(band, p.y)).then_some(off / far.max(0.1))
    };
    let Some((_, picked, held)) = handles.into_iter().filter_map(|(p, a, b)| Some((near(p)?, a, b))).min_by(|a, b| a.0.total_cmp(&b.0)) else { return false };
    state.gui_state.build.water.picked = Some(picked);
    state.gui_state.build.water.open_at = None;
    alone(state);
    state.construction_object_grab = Some(ObjectGrab::Water(held));
    state.construction_grab_press = Some(state.cursor_pos);
    true
}

/// How high on the upright line through `p` one looks.
fn height_on(p: Vec3, eye: Vec3, way: Vec3) -> Option<f32> {
    let square = Vec3::new(way.x, 0.0, way.z);
    (square.length() > 0.05).then(|| eye.y + way.y * ((p - eye).dot(square) / way.dot(square)))
}

/// The end of a line from `at` that was pulled to `to`: straight up when it is nearly that.
fn pulled(at: Vec3, to: Vec3) -> Vec3 {
    let line = to - at;
    if line.y > 0.0 && line.x.hypot(line.z) < UPRIGHT * line.length() { at + Vec3::Y * line.length() } else { to }
}

/// One frame of a drag.
pub(crate) fn apply_drag(state: &mut EngineState, held: Held) {
    let (eye, way) = sight(state);
    let zo = active_zone_origin(state);
    let snap = state.gui_state.build.construction_grid_snap;
    match held {
        Held::Level(nth) => {
            let Some(p) = water(state).and_then(|w| w.pools.get(nth)).cloned() else { return };
            let Some(y) = height_on(zo + Vec3::from(p.at), eye, way) else { return };
            let brim = state.gui_state.build.water.told.iter().find(|t| t.nth == nth).and_then(|t| t.brim).map(|b| b.0);
            let level = (y - zo.y).max(p.at.1 + 0.005);
            let level = brim.filter(|b| (level - b).abs() < HOLDS_M).unwrap_or(level);
            change(state, |w| w.pools[nth].level = level);
        }
        Held::Foot(nth) => {
            let Some((p, _)) = surface(state) else { return };
            let p = p - zo;
            change(state, |w| {
                if let Some(s) = w.spouts.get_mut(nth) {
                    let line = Vec3::from(s.line());
                    (s.at, s.tip) = (p.into(), (p + line).into());
                }
            });
        }
        Held::Tip { nth, at, square } => {
            let along = way.dot(square);
            if along.abs() < 1.0e-3 {
                return;
            }
            let mut to = eye + way * ((at - eye).dot(square) / along) - zo;
            if snap {
                to = (to * 20.0).round() / 20.0;
            }
            change(state, |w| {
                let Some(s) = w.spouts.get_mut(nth) else { return };
                s.tip = pulled(s.at.into(), to).into();
                w.set_together(nth);
            });
        }
    }
}

/// A new pool's water stands a little under its rim, once that is known; on an open floor there is none, and the panel says
/// so.
pub(crate) fn settle_fresh(state: &mut EngineState) {
    let Some(nth) = state.gui_state.build.water.fresh else { return };
    let Some(told) = state.gui_state.build.water.told.iter().find(|t| t.nth == nth).cloned() else { return };
    let Some((at, round)) = water(state).and_then(|w| w.pools.get(nth)).map(|p| (p.at, p.round_m.is_some())) else {
        state.gui_state.build.water.fresh = None;
        return;
    };
    // Its own rim is not built yet: it is looked at again when it is.
    if round && told.brim.is_none() && !told.walled_in {
        return;
    }
    state.gui_state.build.water.fresh = None;
    let high = match told.brim {
        Some((brim, _)) => at.1 + NEW_PART * (brim - at.1),
        None if told.walled_in => at.1 + 0.2,
        None => {
            change(state, |w| w.pools.remove(nth));
            state.gui_state.build.water.picked = None;
            state.gui_state.build.water.open_at = Some(at);
            return;
        }
    };
    change(state, |w| w.pools[nth].level = high);
}

/// A colour of the theme for a line.
fn line_colour(c: egui::Color32, part: f32) -> [f32; 4] {
    let [r, g, b, _] = c.to_array().map(|v| f32::from(v) / 255.0);
    [r, g, b, part]
}

/// The lines and handles of every pool and spout of the zone being edited.
pub(crate) fn draw(state: &mut EngineState, f: &mut FrameVars) {
    if !state.gui_state.build.construction_active {
        return;
    }
    let (Some(ball), Some(plain), Some(hot)) = (state.construction_light_mesh, state.construction_light_mat, state.construction_node_mat_hot) else { return };
    let zo = active_zone_origin(state);
    let zone = state.gui_state.build.construction_zone;
    let picked = state.gui_state.build.water.picked;
    let (strong, soft, brim_colour) = (line_colour(state.theme.info(), 1.0), line_colour(state.theme.text_muted(), 0.55), line_colour(state.theme.warning(), 1.0));
    let mut orb = |p: Vec3, size: f32, chosen: bool| {
        let material = if chosen { hot } else { plain };
        f.overlay_objects.push(RenderObject { fade: 0.0, position: p, rotation: Quat::IDENTITY, scale: Vec3::splat(size), mesh: ball, material });
    };
    // Where a click would put something.
    if state.gui_state.build.water.tool.is_some() {
        if let Some((p, _)) = surface(state) {
            push_circle_3d(&mut f.ring_lines, (p + Vec3::Y * 0.01).into(), 0.12, [0.0, 1.0, 0.0], strong, 32);
            orb(p, 0.03, true);
        }
    }
    let Some(w) = water(state) else { return };
    let band = storey_pick_band(state);
    let shown = |tag: &str, y: f32| !state.gui_state.build.construction_hidden_types.contains(tag) && in_storey_band(band, zo.y + y);
    for (nth, p) in w.pools.iter().enumerate().filter(|(_, p)| shown("Pool", p.at.1)) {
        let chosen = picked == Some(Picked::Pool(nth));
        let colour = if chosen { strong } else { soft };
        for line in state.home_waters.shore(zone, nth) {
            push_polyline(&mut f.ring_lines, &line.map(|p| p.to_array()), colour);
        }
        let on = handle(zo, p, stands(state, nth));
        push_polyline(&mut f.ring_lines, &[(zo + Vec3::from(p.at)).into(), (on + Vec3::Y * 0.12).into()], colour);
        push_circle_3d(&mut f.ring_lines, on.into(), 0.1, [0.0, 1.0, 0.0], colour, 32);
        orb(on, 0.05, chosen);
        // Where it would run over.
        if let Some((_, brim)) = state.gui_state.build.water.told.iter().find(|t| t.nth == nth).filter(|_| chosen).and_then(|t| t.brim) {
            push_circle_3d(&mut f.ring_lines, (zo + brim).into(), 0.06, [0.0, 1.0, 0.0], brim_colour, 24);
        }
    }
    for (nth, s) in w.spouts.iter().enumerate().filter(|(_, s)| shown("Spout", s.at.1)) {
        let chosen = picked == Some(Picked::Spout(nth));
        let colour = if chosen { strong } else { soft };
        let (at, tip) = (zo + Vec3::from(s.at), zo + Vec3::from(s.tip));
        push_polyline(&mut f.ring_lines, &[at.into(), tip.into()], colour);
        orb(at, 0.035, chosen);
        orb(tip, 0.045, chosen);
        let way = (tip - at).normalize_or(Vec3::Y);
        // Too narrow to be seen as it is: drawn three times as wide.
        push_circle_3d(&mut f.ring_lines, tip.into(), 0.05 + 1.5 * s.wide_m.clamp(WIDE_M.0, WIDE_M.1), way.into(), colour, 32);
        let flight = state.home_waters.flight(zone, nth);
        for two in flight.windows(2) {
            push_polyline(&mut f.ring_lines, &[two[0].into(), two[1].into()], if s.on { colour } else { soft });
        }
        if let Some(foot) = flight.last() {
            push_circle_3d(&mut f.ring_lines, (*foot + Vec3::Y * 0.01).into(), 0.08, [0.0, 1.0, 0.0], colour, 24);
        }
    }
}

/// What the selected one holds or gives, and where that is written, in render space.
pub(crate) fn label(state: &EngineState) -> Option<(Vec3, String)> {
    if !state.gui_state.build.construction_active {
        return None;
    }
    let zo = active_zone_origin(state);
    let (w, picked) = water(state).zip(state.gui_state.build.water.picked)?;
    let (at, words) = match picked {
        Picked::Pool(nth) => {
            let told = state.gui_state.build.water.told.iter().find(|t| t.nth == nth && t.stands.is_some());
            let (p, told) = w.pools.get(nth).zip(told)?;
            (handle(zo, p, told.stands), panel::holds(told))
        }
        Picked::Spout(nth) => {
            let s = w.spouts.get(nth)?;
            (zo + Vec3::from(s.tip), panel::gives(s, state.gui_state.build.water.pull))
        }
    };
    Some((state.home_frame().to_render(at), words))
}

/// Write it beside the handle.
pub(crate) fn draw_label(ctx: &egui::Context, theme: &crate::gui::theme::Theme, camera: &crate::renderer::camera::Camera, (at, words): (Vec3, String)) {
    let Some(p) = crate::engine::screens::edit::project(at, camera.view_projection_matrix(), ctx.content_rect()) else { return };
    let painter = crate::gui::layers::painter(ctx, egui::Id::unique("water_labels"), crate::gui::layers::Layer::Page);
    let words = painter.layout_no_wrap(words, egui::FontId::proportional(theme.font_size_small), theme.text_primary());
    let from = p + egui::vec2(18.0, -0.5 * words.size().y);
    painter.rect_filled(egui::Rect::from_min_size(from, words.size()).expand(4.0), 3.0, theme.bg_secondary());
    painter.galley(from, words, theme.text_primary());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_says_how_high_on_an_upright_line() {
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let p = Vec3::new(3.0, 0.0, 4.0);
        for y in [0.2, 0.9, 1.6, 2.4] {
            let got = height_on(p, eye, (Vec3::new(3.0, y, 4.0) - eye).normalize()).expect("one looks along the floor");
            assert!((got - y).abs() < 1.0e-5, "{got} and not {y}");
        }
        assert!(height_on(p, eye, Vec3::NEG_Y).is_none(), "straight down no height can be told");
    }

    #[test]
    fn a_line_that_is_nearly_upright_is_upright_and_as_long() {
        let at = Vec3::new(1.0, 0.4, 2.0);
        let up = pulled(at, at + Vec3::new(0.04, 1.0, -0.02));
        assert!((up.x, up.z) == (at.x, at.z) && (up.y - 1.401).abs() < 1.0e-3, "{up}");
        let slant = at + Vec3::new(0.3, 1.0, 0.0);
        assert_eq!(pulled(at, slant), slant);
        let down = at - Vec3::Y;
        assert_eq!(pulled(at, down), down, "a tap that points down is left as it is");
    }
}
