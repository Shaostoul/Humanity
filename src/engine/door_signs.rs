//! THE NAMES OVER THE DOORS of the shared places, drawn (2027-01-01): a small board over each door near you that says which room
//! is behind it, a picture beside the word. Which door has one and what it says: crates/humanity-ship/src/door_signs.rs. What
//! they look like: data/ship/door_signs.ron, read live. The same boards, larger and on two posts, stand on the square of each town
//! that is not built yet and say which town it will be (2027-01-02).
//!
//! COST (stated before it was built): one picture of 1024 by 1536 (6 MB), painted when the names near you are others; one mesh of
//! 12 triangles a name and one draw a sign, 32 at most; a look through the places' doors twice a second. Nothing sent or saved.

use std::time::Duration;

use humanity_core::vertex::Vertex;
use humanity_ship::door_signs::{names, signs, Hang};
use humanity_ship::floor::Floor;
use humanity_ship::home_cells::RingMap;
use humanity_ship::home_structure::Zone;
use humanity_ship::room_types::room_words;
use humanity_ship::ship_structure::{ShipStructure, ShipZone};
use serde::Deserialize;

use crate::engine::frame_prelude::*;
use crate::engine::home_sign::{color, fitted};
use crate::gui::screen_surface::ScreenSurface;

pub(crate) const FILE: &str = "ship/door_signs.ron";
const LOOK_EVERY: Duration = Duration::from_millis(500);
/// A sign's part of the picture, pixels, and how many there are across it and down.
const CELL: (u32, u32) = (512, 96);
const CELLS: (u32, u32) = (2, 16);
const MOST: usize = (CELLS.0 * CELLS.1) as usize;
/// What the places people share are for (`ShipZone::purpose`).
const SHARED: &str = "commons";
/// Material type 19: a picture lit by whatever lights the place (assets/shaders/pbr/90-fragment-main.wgsl).
const LIT_PICTURE: f32 = 19.0;

/// data/ship/door_signs.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Look {
    show_within_m: f32,
    at_most: usize,
    wide_m: f32,
    tall_m: f32,
    thick_m: f32,
    over_door_m: f32,
    off_wall_m: f32,
    board: (u8, u8, u8),
    words: (u8, u8, u8),
    ways_through: Vec<String>,
    trams: Trams,
    unbuilt: Unbuilt,
    pictures: Vec<Picture>,
}

/// The board on the square of a town that is not built yet: whoever comes there learns where they are and what it waits for.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Unbuilt {
    at: (f32, f32),
    up_m: f32,
    larger: f32,
    post_m: f32,
    icon: String,
    colour: (u8, u8, u8),
}

/// The board over the way down to the trams: no room is behind those doors, only the lifts and the stair.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Trams {
    at: (f32, f32, f32),
    faces: (f32, f32),
    icon: String,
    colour: (u8, u8, u8),
}

/// The picture of some rooms, by their ids or their kinds.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Picture {
    rooms: Vec<String>,
    icon: String,
    colour: (u8, u8, u8),
}

impl Look {
    fn parse(text: &str) -> Result<Self, String> {
        let look: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let within = |what: &str, v: f32, lo: f32, hi: f32| if (lo..=hi).contains(&v) { Ok(()) } else { Err(format!("{what} is {v}: it goes from {lo} to {hi}")) };
        within("show_within_m", look.show_within_m, 0.0, 300.0)?;
        within("at_most", look.at_most as f32, 0.0, MOST as f32)?;
        within("wide_m", look.wide_m, 0.3, 4.0)?;
        within("tall_m", look.tall_m, 0.08, 1.0)?;
        within("thick_m", look.thick_m, 0.005, 0.2)?;
        within("over_door_m", look.over_door_m, 0.0, 1.0)?;
        within("off_wall_m", look.off_wall_m, 0.0, 0.5)?;
        Ok(look)
    }

    /// The picture of `room`: the row that names it, else the one that names its kind.
    fn picture(&self, room: &Zone) -> Option<&Picture> {
        names(room).find_map(|name| self.pictures.iter().find(|p| p.rooms.iter().any(|r| r == name)))
    }

    fn hang(&self) -> Hang<'_> {
        Hang { wide: self.wide_m, tall: self.tall_m, over_door: self.over_door_m, ways_through: &self.ways_through }
    }
}

/// What a sign says: its words, its picture's icon and its colour.
#[derive(Debug, Clone, PartialEq)]
struct Says {
    words: String,
    picture: Option<(String, (u8, u8, u8))>,
}

/// A sign near you: which of the names it has, or `POST`, where it hangs, ship metres, how it is turned and how large it is.
type Hung = (usize, Vec3, Quat, f32);
/// Among the boards, the post that holds one up.
const POST: usize = MOST;

/// The signs, as the engine keeps them.
#[derive(Default)]
pub(crate) struct DoorSigns {
    look: Option<Look>,
    hung: Vec<Hung>,
    looked: Option<Instant>,
    drawn: Option<Drawn>,
}

/// What of them is on the graphics card: the picture of every name, its material, and each name's board.
struct Drawn {
    picture: ScreenSurface,
    material: usize,
    /// Each name's, and after them the `POST`.
    boards: Vec<usize>,
    look: Look,
    says: Vec<Says>,
}

/// The names over the doors within reach of `eye` (ship metres) and where each hangs, the nearest first.
fn near(ship: &ShipStructure, rings: &[(Floor, &RingMap)], eye: Vec3, look: &Look) -> (Vec<Says>, Vec<Hung>) {
    let mut found: Vec<(f32, Says, Vec3, Quat, f32)> = Vec::new();
    let mut posts: Vec<Hung> = Vec::new();
    for (town, foot) in rings.iter().flat_map(|(floor, map)| unbuilt(ship, floor, map, look.unbuilt.at)) {
        let far = foot.distance(eye);
        if far < look.show_within_m * look.unbuilt.larger {
            stand_up(look, town, foot, far, &mut found, &mut posts);
        }
    }
    // Up on the ring's floor alone: the stations under it have their own boards (data/ways/signs.ron).
    for z in ship.zones.iter().filter(|z| z.purpose == SHARED && z.origin.1 > -1.0) {
        let corner = z.origin_vec();
        // How far off the whole place is, before its doors are looked through.
        let off = |v: f32, lo: f32, long: f32| (lo - v).max(v - lo - long).max(0.0);
        if off(eye.x, corner.x, z.body.width).hypot(off(eye.z, corner.z, z.body.depth)) > look.show_within_m {
            continue;
        }
        let mut hang = |at: (f32, f32, f32), faces: (f32, f32), says: &dyn Fn() -> Says| {
            let at = corner + Vec3::from(at) + Vec3::new(faces.0, 0.0, faces.1) * look.off_wall_m;
            let far = at.distance(eye);
            if far < look.show_within_m {
                found.push((far, says(), at, Quat::from_rotation_y(faces.0.atan2(faces.1)), 1.0));
            }
        };
        for s in signs(&z.body, look.hang()) {
            let room = &z.body.zones[s.room];
            let picture = || look.picture(room).map(|p| (p.icon.clone(), p.colour));
            hang(s.at, s.faces, &|| Says { words: room_words(&z.id, &room.id, &room.label), picture: picture() });
        }
        if ship.trams.iter().any(|line| ship.tram_places(line).iter().any(|over| over.id == z.id)) {
            let t = &look.trams;
            hang(t.at, t.faces, &|| Says { words: humanity_core::i18n::t("door_signs.trams").to_string(), picture: Some((t.icon.clone(), t.colour)) });
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(look.at_most.min(MOST));
    let (mut all, mut hung) = (Vec::new(), Vec::new());
    for (_, says, at, turn, large) in found {
        let which = all.iter().position(|s| *s == says).unwrap_or_else(|| {
            all.push(says);
            all.len() - 1
        });
        hung.push((which, at, turn, large));
    }
    hung.extend(posts);
    (all, hung)
}

/// The towns of the ring `map`, which lies on `floor`, whose square is laid and no more: the number of each, and the spot `at` metres from
/// the corner of its square's cell.
fn unbuilt<'a>(ship: &'a ShipStructure, floor: &'a Floor, map: &'a RingMap, at: (f32, f32)) -> impl Iterator<Item = (usize, Vec3)> + 'a {
    map.squares.iter().enumerate().filter_map(move |(n, &(row, col))| {
        let corner = Vec3::new((floor.ends_x[0] + map.row_x(row)) as f32, 0.0, floor.cell_corner(0.0, col).z as f32);
        let (x, z) = (corner.x + 0.5 * map.along_m as f32, corner.z + 0.5 * map.around_m as f32);
        let on = |z0: &ShipZone| (0.0..z0.body.width).contains(&(x - z0.origin.0)) && (0.0..z0.body.depth).contains(&(z - z0.origin.2));
        let built = ship.zones.iter().any(|z| z.purpose == SHARED && z.origin.1.abs() < 1.0 && on(z));
        (!built).then_some((n + 1, corner + Vec3::new(at.0, 0.0, at.1)))
    })
}

/// The board of town `n` at `foot`, `far` from you: its two lines on both sides, and the posts at its ends.
fn stand_up(look: &Look, n: usize, foot: Vec3, far: f32, found: &mut Vec<(f32, Says, Vec3, Quat, f32)>, posts: &mut Vec<Hung>) {
    let u = &look.unbuilt;
    let name = Says { words: humanity_core::i18n::tf("floor_map.town", &[("n", &n)]), picture: Some((u.icon.clone(), u.colour)) };
    let waits = Says { words: humanity_core::i18n::t("door_signs.town_soon").to_string(), picture: None };
    // Its front toward the street one comes from, its back to the square.
    for turn in [std::f32::consts::PI, 0.0] {
        for (line, says) in [&waits, &name].into_iter().enumerate() {
            let up = u.up_m + line as f32 * look.tall_m * u.larger;
            found.push((far, says.clone(), foot + Vec3::Y * up, Quat::from_rotation_y(turn), u.larger));
        }
    }
    let out = 0.5 * (look.wide_m * u.larger + u.post_m);
    posts.extend([-out, out].map(|x| (POST, foot + Vec3::X * x, Quat::IDENTITY, 1.0)));
}

/// Name `i`'s part of the picture, pixels.
fn cell(i: usize) -> egui::Rect {
    let (x, y) = (i as u32 % CELLS.0, i as u32 / CELLS.0);
    egui::Rect::from_min_size(egui::pos2((x * CELL.0) as f32, (y * CELL.1) as f32), egui::vec2(CELL.0 as f32, CELL.1 as f32))
}

/// The board of name `i`, the middle of its foot at the origin and its back to the wall, which is at z = 0; its front toward +z has
/// the name's part of the picture, and its edges that part's own margin.
fn board(look: &Look, i: usize) -> (Vec<Vertex>, Vec<u32>) {
    let part = cell(i).shrink(0.5);
    let front = [part.left_bottom(), part.right_bottom(), part.right_top(), part.left_top()];
    block((look.wide_m * 0.5, look.tall_m, 0.0, look.thick_m), part, Some(front))
}

/// The post at each end of a board that stands by itself: from the ground to a hand over its top, in the board's own colour.
fn post(look: &Look) -> (Vec<Vertex>, Vec<u32>) {
    let (u, half) = (&look.unbuilt, look.unbuilt.post_m * 0.5);
    block((half, u.up_m + 2.0 * look.tall_m * u.larger + 0.08, -half, half), cell(0).shrink(0.5), None)
}

/// A block standing on the origin: half as wide as `w` says, `h` high, from `back` to `d`. All of it has the margin of `part` of the picture, but
/// for its front where that has corners of its own.
fn block((w, h, back, d): (f32, f32, f32, f32), part: egui::Rect, front: Option<[egui::Pos2; 4]>) -> (Vec<Vertex>, Vec<u32>) {
    let all = egui::vec2((CELLS.0 * CELL.0) as f32, (CELLS.1 * CELL.1) as f32);
    let uv = |p: egui::Pos2| [p.x / all.x, p.y / all.y];
    let (mut vs, mut is) = (Vec::new(), Vec::new());
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    // Each face's corners counter-clockwise as seen from before it, from its low left one.
    let faces = [
        [p(-w, 0.0, d), p(w, 0.0, d), p(w, h, d), p(-w, h, d)],
        [p(w, 0.0, back), p(-w, 0.0, back), p(-w, h, back), p(w, h, back)],
        [p(w, 0.0, d), p(w, 0.0, back), p(w, h, back), p(w, h, d)],
        [p(-w, 0.0, back), p(-w, 0.0, d), p(-w, h, d), p(-w, h, back)],
        [p(-w, h, d), p(w, h, d), p(w, h, back), p(-w, h, back)],
        [p(-w, 0.0, back), p(w, 0.0, back), p(w, 0.0, d), p(-w, 0.0, d)],
    ];
    for (n, corners) in faces.iter().enumerate() {
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or_zero().to_array();
        let margin = uv(part.right_top() + egui::vec2(-2.0, 2.0));
        let at = front.filter(|_| n == 0).map_or([margin; 4], |corners| corners.map(uv));
        let first = vs.len() as u32;
        vs.extend(corners.iter().zip(at).map(|(c, uv)| Vertex { position: c.to_array(), normal, uv }));
        is.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
    }
    (vs, is)
}

/// One name into its part: its picture on its colour at the left, its words beside it.
fn paint(painter: &egui::Painter, look: &Look, says: &Says, part: egui::Rect) {
    painter.rect_filled(part, 0.0, color(look.board));
    let mut room = part.shrink2(egui::vec2(16.0, 8.0));
    if let Some((icon, colour)) = &says.picture {
        let square = egui::Rect::from_min_size(part.min, egui::vec2(part.height(), part.height()));
        painter.rect_filled(square, 0.0, color(*colour));
        if let Some(icon) = crate::gui::widgets::icons::named(icon) {
            icon.paint(painter, square.shrink(18.0), color(look.words));
        }
        room.min.x = square.right() + 16.0;
    }
    let galley = fitted(painter, &says.words, 52.0, color(look.words), room.size());
    painter.galley(egui::pos2(room.center().x, room.center().y - galley.size().y * 0.5), galley, color(look.words));
}

/// data/ship/door_signs.ron was saved while the game runs.
pub(crate) fn reload(state: &mut EngineState) {
    match std::fs::read_to_string(state.data_dir.join(FILE)).map_err(|e| e.to_string()).and_then(|t| Look::parse(&t)) {
        Ok(look) => {
            humanity_core::embedded_data::note_reads_again(FILE);
            state.door_signs.look = Some(look);
            state.door_signs.looked = None;
        }
        Err(e) => {
            log::error!("data/{FILE} was saved but cannot be read ({e}): the signs stay as they were");
            humanity_core::embedded_data::note_refused(FILE, &e);
        }
    }
}

/// Look which doors are near you, and paint their names when they are others. With the other pictures that stand in the world
/// (engine/frame_load_screens.rs).
pub(crate) fn frame(state: &mut EngineState) {
    if !crate::engine::home_plot::aboard(state) {
        state.door_signs.hung.clear();
        state.door_signs.looked = None;
        return;
    }
    let now = Instant::now();
    if state.door_signs.looked.is_some_and(|at| now.duration_since(at) < LOOK_EVERY) {
        return;
    }
    if state.door_signs.look.is_none() {
        match humanity_core::embedded_data::load_text_or_embedded(&state.data_dir, FILE, Look::parse) {
            Ok(look) => state.door_signs.look = Some(look),
            Err(_) => return,
        }
    }
    let eye = state.eye_home();
    let (Some(ship), Some(look)) = (state.gui_state.build.ship_structure.as_ref(), state.door_signs.look.clone()) else { return };
    let floors = state.zone_view.street_things().into_iter().flat_map(|(_, floors)| floors);
    let rings: Vec<(Floor, &RingMap)> = floors.zip(&ship.rings).filter_map(|(floor, map)| Some((floor?, map))).collect();
    let (says, hung) = near(ship, &rings, eye, &look);
    (state.door_signs.hung, state.door_signs.looked) = (hung, Some(now));
    if !says.is_empty() && state.gpu.is_some() {
        draw(state, look, says);
    }
}

/// Make the boards and paint the names, or again for another look or other names.
fn draw(state: &mut EngineState, look: Look, says: Vec<Says>) {
    // reuse: site: with the switch off the names are painted anew at every look round, twice a second.
    if state.door_signs.drawn.as_ref().is_some_and(|d| d.look == look && d.says == says) && humanity_core::reuse::enabled() {
        return;
    }
    let r = &mut gpu!(state).renderer;
    match state.door_signs.drawn.as_mut() {
        Some(d) => {
            if d.look != look {
                for (i, &mesh) in d.boards.iter().enumerate() {
                    let (v, n) = if i == POST { post(&look) } else { board(&look, i) };
                    let made = Mesh::from_vertices(&r.device, &v, &n);
                    r.replace_mesh(mesh, made);
                }
            }
            (d.look, d.says) = (look, says);
        }
        None => {
            let picture = ScreenSurface::new(&r.device, "door_signs", "door_signs", CELLS.0 * CELL.0, CELLS.1 * CELL.1, &state.theme);
            let material = r.add_material_with_albedo_view([1.0; 4], 0.0, 0.85, LIT_PICTURE, 0.0, picture.view());
            let boards = (0..=POST)
                .map(|i| {
                    let (v, n) = if i == POST { post(&look) } else { board(&look, i) };
                    let made = Mesh::from_vertices(&r.device, &v, &n);
                    r.add_mesh(made)
                })
                .collect();
            state.door_signs.drawn = Some(Drawn { picture, material, boards, look, says });
        }
    }
    let gpu = gpu!(state);
    let Some(d) = state.door_signs.drawn.as_mut() else { return };
    let (look, says) = (&d.look, &d.says);
    d.picture.run_and_render(&gpu.renderer.device, &gpu.renderer.queue, &mut state.theme, &mut state.gui_state, |core, _, gui| {
        core.run_with(gui, |ctx, _| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            for (i, s) in says.iter().enumerate() {
                paint(&painter, look, s, cell(i));
            }
        })
    });
}

/// The signs near you, into this frame's draw list, in ship metres (engine/frame_floor.rs lays them on the ring's floor).
pub(crate) fn push_render_objects(state: &EngineState, out: &mut Vec<RenderObject>) {
    let Some(d) = &state.door_signs.drawn else { return };
    out.extend(state.door_signs.hung.iter().filter(|(which, ..)| *which < d.boards.len()).map(|&(which, position, rotation, large)| RenderObject {
        position,
        rotation,
        scale: Vec3::splat(large),
        mesh: d.boards[which],
        material: d.material,
        fade: 0.0,
    }));
}

#[cfg(test)]
#[path = "door_signs_tests.rs"]
mod tests;
