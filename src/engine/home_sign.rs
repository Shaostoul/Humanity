//! THE SIGN AT THE GATE OF AN OPEN HOUSE (docs/design/who-may-come-in.md, section 7): a folding board on the strip before a
//! home that everybody may come into, with an open door and "Open house" on both its faces, so that whoever walks by
//! knows. IT NEVER SAYS WHOSE HOME IT IS: the server tells which plots are open (`game_open_homes`) and nothing more,
//! and there is one picture for all of them.
//!
//! What it looks like and where it stands: data/ship/open_house_sign.ron, read live. The board is lit like anything
//! else that stands there, by the day and by the street's lamps.
//!
//! COST: one picture of 384 by 512, painted when its words or its look change; two meshes of some 90 triangles, drawn once each
//! for the boards near you (`at_most` of them); a look through the ship's plots twice a second, and none of it while
//! no home is open.

use std::collections::BTreeSet;
use std::time::Duration;

use humanity_core::i18n::t;
use humanity_core::run_materials::srgb_to_linear;
use humanity_core::vertex::Vertex;
use humanity_ship::ship_structure::ShipStructure;
use serde::Deserialize;

use crate::engine::frame_prelude::*;
use crate::gui::screen_surface::ScreenSurface;

pub(crate) const FILE: &str = "ship/open_house_sign.ron";
/// The boards near you are looked for this often: there may be 16,600 plots to look through.
const LOOK_EVERY: Duration = Duration::from_millis(500);
/// The painted face's picture, pixels.
const PICTURE: (u32, u32) = (384, 512);
/// The wooden frame round a painted face: how wide and how thick a bar is, and how far its feet reach under the lowest one, metres.
const BAR_M: f32 = 0.04;
const THICK_M: f32 = 0.02;
const FEET_M: f32 = 0.09;
/// Material type 19: a picture lit by whatever lights the place (assets/shaders/pbr/90-fragment-main.wgsl).
const LIT_PICTURE: f32 = 19.0;

/// data/ship/open_house_sign.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SignLook {
    show_within_m: f32,
    at_most: usize,
    beside_gate_m: f32,
    out_m: f32,
    wide_m: f32,
    tall_m: f32,
    lean_deg: f32,
    wood: (u8, u8, u8),
    board: (u8, u8, u8),
    words: (u8, u8, u8),
    door: (u8, u8, u8),
    doorway: (u8, u8, u8),
}

impl SignLook {
    fn parse(text: &str) -> Result<Self, String> {
        let look: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let within = |what: &str, v: f32, lo: f32, hi: f32| if (lo..=hi).contains(&v) { Ok(()) } else { Err(format!("{what} is {v}: it goes from {lo} to {hi}")) };
        within("show_within_m", look.show_within_m, 0.0, 500.0)?;
        within("at_most", look.at_most as f32, 0.0, 200.0)?;
        within("beside_gate_m", look.beside_gate_m, 0.0, 10.0)?;
        within("out_m", look.out_m, 0.0, 5.0)?;
        within("wide_m", look.wide_m, 0.2, 2.0)?;
        within("tall_m", look.tall_m, 0.3, 2.5)?;
        within("lean_deg", look.lean_deg, 3.0, 40.0)?;
        Ok(look)
    }
}

/// The boards, as the engine keeps them.
#[derive(Default)]
pub(crate) struct HomeSigns {
    look: Option<SignLook>,
    /// Where they stand now, ship metres, and which way each is turned.
    at: Vec<(Vec3, Quat)>,
    looked: Option<Instant>,
    drawn: Option<Drawn>,
}

/// What of them is on the graphics card.
struct Drawn {
    picture: ScreenSurface,
    /// The frame and the painted faces: mesh and material.
    wood: (usize, usize),
    faces: (usize, usize),
    /// What they were made from.
    look: SignLook,
    words: [String; 2],
}

/// Where the boards of the `open` homes within reach of `eye` (ship metres) stand, the nearest first: beside the gate, across the
/// strip before the home, so that both faces look along the street.
fn places(ship: &ShipStructure, open: &BTreeSet<String>, eye: Vec3, look: &SignLook) -> Vec<(Vec3, Quat)> {
    if open.is_empty() {
        return Vec::new();
    }
    // How far first: it costs less than whether one is open, and hardly any is near.
    let far = |p: &humanity_ship::ship_structure::Plot| ship.off_plot(p, (eye.x, eye.z)).sqrt();
    let mut near: Vec<_> = ship.plots.iter().map(|p| (far(p), p)).filter(|(d, p)| *d < look.show_within_m && open.contains(&p.id)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let stands = |p: &humanity_ship::ship_structure::Plot| {
        let walk = ship.plot_door_tube(p, None).ok()?;
        let out = (walk.end_to - walk.end_from).with_y(0.0).normalize_or_zero();
        let along = Vec3::new(-out.z, 0.0, out.x);
        let foot = walk.end_from.with_y(walk.floor_y) + out * look.out_m + along * (walk.width * 0.5 + look.beside_gate_m);
        (out != Vec3::ZERO).then(|| (foot, Quat::from_rotation_arc(Vec3::X, out)))
    };
    near.into_iter().filter_map(|(_, p)| stands(p)).take(look.at_most).collect()
}

type Shape = (Vec<Vertex>, Vec<u32>);

/// Four corners, counter-clockwise as seen from the side they face.
fn quad(out: &mut Shape, corners: [Vec3; 4]) {
    let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or_zero().to_array();
    let first = out.0.len() as u32;
    let uv = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    out.0.extend(corners.iter().zip(uv).map(|(c, uv)| Vertex { position: c.to_array(), normal, uv }));
    out.1.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
}

/// A bar round `middle`, by its three half lengths, right-handed.
fn bar(out: &mut Shape, middle: Vec3, [x, y, z]: [Vec3; 3]) {
    for (face, u, v) in [(x, y, z), (y, z, x), (z, x, y)] {
        for (side, u, v) in [(face, u, v), (-face, v, u)] {
            let at = middle + side;
            quad(out, [at - u - v, at + u - v, at + u + v, at - u + v]);
        }
    }
}

/// One board standing on the ground at the origin, its faces looking up and down z: the wooden frame with the faces' backs, and
/// the two painted faces.
fn meshes(look: &SignLook) -> [Shape; 2] {
    let (mut wood, mut faces) = (Shape::default(), Shape::default());
    let (wide, tall) = (look.wide_m, look.tall_m);
    let (sin, cos) = look.lean_deg.to_radians().sin_cos();
    let half = BAR_M * 0.5;
    for way in [1.0f32, -1.0] {
        let up = Vec3::new(0.0, cos, -way * sin);
        let front = Vec3::new(0.0, sin, way * cos);
        let right = up.cross(front);
        // A point of this half: so far to the right of its middle, so far up along it.
        let on = |x: f32, y: f32| Vec3::Z * (way * tall * sin) + right * x + up * y;
        let depth = front * (THICK_M * 0.5);
        for side in [-1.0f32, 1.0] {
            bar(&mut wood, on(side * (wide * 0.5 - half), tall * 0.5), [right * half, up * (tall * 0.5), depth]);
        }
        let (low, high, across) = (FEET_M + half, tall - half, wide * 0.5 - BAR_M);
        for y in [low, high] {
            bar(&mut wood, on(0.0, y), [right * across, up * half, depth]);
        }
        let (y0, y1) = (low + half, high - half);
        quad(&mut faces, [on(-across, y0), on(across, y0), on(across, y1), on(-across, y1)]);
        quad(&mut wood, [on(across, y0), on(-across, y0), on(-across, y1), on(across, y1)]);
    }
    // What holds the halves together, half way up either side.
    let up = tall * 0.5;
    for side in [-1.0f32, 1.0] {
        let middle = Vec3::new(side * (wide * 0.5 - half), up * cos, 0.0);
        bar(&mut wood, middle, [Vec3::X * 0.004, Vec3::Y * 0.012, Vec3::Z * ((tall - up) * sin)]);
    }
    [wood, faces]
}

fn words() -> [String; 2] {
    [t("home_door.sign_title").to_string(), t("home_door.sign_line").to_string()]
}

pub(crate) fn color((r, g, b): (u8, u8, u8)) -> egui::Color32 {
    egui::Color32::from_rgb(r, g, b)
}

/// The painted face: an open door with light in it, and the words under it.
fn paint(painter: &egui::Painter, look: &SignLook, words: &[String; 2]) {
    let all = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(PICTURE.0 as f32, PICTURE.1 as f32));
    painter.rect_filled(all, 0.0, color(look.board));
    painter.rect_stroke(all.shrink(14.0), 10.0, egui::Stroke::new(4.0, color(look.words)), egui::StrokeKind::Inside);
    // The doorway, its frame, and the door standing open to the left of it.
    let way = egui::Rect::from_min_size(egui::pos2(all.center().x - 34.0, 58.0), egui::vec2(108.0, 200.0));
    painter.rect_filled(way, 0.0, color(look.doorway));
    painter.rect_stroke(way, 0.0, egui::Stroke::new(8.0, color(look.words)), egui::StrokeKind::Outside);
    let leaf = [way.left_top() - egui::vec2(8.0, 0.0), way.left_top() + egui::vec2(-82.0, 24.0), way.left_bottom() + egui::vec2(-82.0, 24.0), way.left_bottom() - egui::vec2(8.0, 0.0)];
    painter.add(egui::Shape::convex_polygon(leaf.to_vec(), color(look.door), egui::Stroke::NONE));
    painter.circle_filled(way.left_center() + egui::vec2(-68.0, 20.0), 6.0, color(look.words));
    painter.line_segment([way.left_bottom() + egui::vec2(-90.0, 28.0), way.right_bottom() + egui::vec2(30.0, 28.0)], egui::Stroke::new(3.0, color(look.words)));
    let title = egui::Rect::from_min_max(egui::pos2(30.0, 304.0), egui::pos2(all.right() - 30.0, 390.0));
    let line = egui::Rect::from_min_max(egui::pos2(34.0, 396.0), egui::pos2(all.right() - 34.0, all.bottom() - 28.0));
    for (text, size, room) in [(&words[0], 58.0, title), (&words[1], 32.0, line)] {
        let galley = fitted(painter, text, size, color(look.words), room.size());
        painter.galley(egui::pos2(room.center().x, room.center().y - galley.size().y * 0.5), galley, color(look.words));
    }
}

/// `text` in lines round a middle, at `size` or as much smaller as it takes to fit `room` in any language.
pub(crate) fn fitted(painter: &egui::Painter, text: &str, size: f32, color: egui::Color32, room: egui::Vec2) -> std::sync::Arc<egui::Galley> {
    let mut size = size;
    loop {
        let mut job = egui::text::LayoutJob::simple(text.to_string(), egui::FontId::proportional(size), color, room.x);
        job.halign = egui::Align::Center;
        let galley = painter.layout_job(job);
        // Under 8 pixels nobody reads it: words that long are cut off by the board's edge.
        if (galley.size().y <= room.y && galley.size().x <= room.x) || size < 8.0 {
            return galley;
        }
        size *= 0.92;
    }
}

/// data/ship/open_house_sign.ron was saved while the game runs.
pub(crate) fn reload(state: &mut EngineState) {
    match std::fs::read_to_string(state.data_dir.join(FILE)).map_err(|e| e.to_string()).and_then(|t| SignLook::parse(&t)) {
        Ok(look) => {
            humanity_core::embedded_data::note_reads_again(FILE);
            state.home_signs.look = Some(look);
            state.home_signs.looked = None;
        }
        Err(e) => {
            log::error!("data/{FILE} was saved but cannot be read ({e}): the boards stay as they were");
            humanity_core::embedded_data::note_refused(FILE, &e);
        }
    }
}

/// Look for the boards near you, and paint them when their words or their look changed. With the other pictures that stand in the
/// world (engine/frame_load_screens.rs), outside the main interface's own drawing and before the scene.
pub(crate) fn frame(state: &mut EngineState) {
    let open = &state.gui_state.homes.household.open_homes;
    if open.is_empty() || !crate::engine::home_plot::aboard(state) {
        state.home_signs.at.clear();
        state.home_signs.looked = None;
        return;
    }
    let now = Instant::now();
    if state.home_signs.looked.is_some_and(|at| now.duration_since(at) < LOOK_EVERY) {
        return;
    }
    if state.home_signs.look.is_none() {
        match humanity_core::embedded_data::load_text_or_embedded(&state.data_dir, FILE, SignLook::parse) {
            Ok(look) => state.home_signs.look = Some(look),
            Err(_) => return,
        }
    }
    let eye = state.eye_home();
    let (Some(ship), Some(look)) = (state.gui_state.build.ship_structure.as_ref(), state.home_signs.look.clone()) else { return };
    let at = places(ship, open, eye, &look);
    (state.home_signs.at, state.home_signs.looked) = (at, Some(now));
    if !state.home_signs.at.is_empty() && state.gpu.is_some() {
        draw(state, look, words());
    }
}

/// Make the board, or make it again for another look or other words.
fn draw(state: &mut EngineState, look: SignLook, words: [String; 2]) {
    // reuse: site: with the switch off the board is made and painted anew at every look round, twice a second.
    if state.home_signs.drawn.as_ref().is_some_and(|d| d.look == look && d.words == words) && humanity_core::reuse::enabled() {
        return;
    }
    let r = &mut gpu!(state).renderer;
    let made = meshes(&look).map(|(v, i)| Mesh::from_vertices(&r.device, &v, &i));
    let (red, green, blue) = look.wood;
    let base = [srgb_to_linear(red), srgb_to_linear(green), srgb_to_linear(blue), 1.0];
    match state.home_signs.drawn.as_mut() {
        Some(d) => {
            let [frame, faces] = made;
            r.replace_mesh(d.wood.0, frame);
            r.replace_mesh(d.faces.0, faces);
            r.update_material_typed(d.wood.1, base, 0.0, 0.8, 0.0);
            (d.look, d.words) = (look, words);
        }
        None => {
            let picture = ScreenSurface::new(&r.device, "open_house", "open_house", PICTURE.0, PICTURE.1, &state.theme);
            let materials = [r.add_material_typed(base, 0.0, 0.8, 0.0), r.add_material_with_albedo_view([1.0; 4], 0.0, 0.85, LIT_PICTURE, 0.0, picture.view())];
            let [frame, faces] = made.map(|m| r.add_mesh(m));
            state.home_signs.drawn = Some(Drawn { picture, wood: (frame, materials[0]), faces: (faces, materials[1]), look, words });
        }
    }
    let gpu = gpu!(state);
    let Some(d) = state.home_signs.drawn.as_mut() else { return };
    let (look, words) = (&d.look, &d.words);
    d.picture.run_and_render(&gpu.renderer.device, &gpu.renderer.queue, &mut state.theme, &mut state.gui_state, |core, _, gui| {
        core.run_with(gui, |ctx, _| paint(&ctx.layer_painter(egui::LayerId::background()), look, words))
    });
}

/// The boards near you, into this frame's draw list, in ship metres (engine/frame_floor.rs lays them on the ring's floor).
pub(crate) fn push_render_objects(state: &EngineState, out: &mut Vec<RenderObject>) {
    let Some(d) = &state.home_signs.drawn else { return };
    for &(position, rotation) in &state.home_signs.at {
        out.extend([d.wood, d.faces].map(|(mesh, material)| RenderObject { position, rotation, scale: Vec3::ONE, mesh, material, fade: 0.0 }));
    }
}

/// How many stand near you (the household's state for the rigs, engine/household_world.rs).
pub(crate) fn near_you(state: &EngineState) -> usize {
    state.home_signs.at.len()
}

#[cfg(test)]
#[path = "home_sign_tests.rs"]
mod tests;
