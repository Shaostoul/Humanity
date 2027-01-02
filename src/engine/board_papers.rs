//! THE PAPERS ON THE NOTICE BOARDS (2027-01-01, docs/design/surface-marks.md, "Papers on the notice boards"): a lost cat, a concert, seeds
//! to swap, and a map of the streets round the board with a dot for where you stand. What is on them is data/art/papers.ron, which hang
//! where data/art/boards.ron, and crates/humanity-art draws them; the boards themselves are those of engine/set_out.rs.
//!
//! WHICH ONES. Where a board stands deals its sets, another on each side, and never the same on two boards in a row. So everybody aboard
//! sees the same papers, and nothing is kept, saved or sent.
//!
//! THE MAP is drawn for the board nearest to you as you would hold it: what lies before you is up. Any other board near you, which is too
//! far off to read, shows the same one.
//!
//! BUDGET, stated before it was hung: one picture of all papers, 16 MB of video memory with its smaller copies, and the map's 1 MB; on a
//! board in view 1,400 triangles in 2 draws; no measurable processor time but for 0.15 s on another core when the game begins, and 15 ms
//! there when another board is the nearest.

use std::path::Path;
use std::thread::JoinHandle;

use glam::{Quat, Vec3};
use humanity_art::boards::{together, Boards, Mesh as Sheets, Plot};
use humanity_art::drawing::{Drawings, Letters};
use humanity_art::Picture;
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_core::vertex::Vertex;
use humanity_ship::floor::Floor;
use humanity_ship::home_cells::RingMap;
use humanity_ship::plot_copies::fading_at;
use humanity_ship::wall_paintings::seed;
use humanity_terrain::planet_albedo::linear_to_srgb_byte;

use crate::engine::state::EngineState;
use crate::renderer::mesh::Mesh;
use crate::renderer::model_materials::{self, model_look, ModelLook, ModelPictures};
use crate::renderer::{RenderObject, Renderer};

/// What was read and drawn on the other core, ready for the graphics card.
struct Read {
    boards: Boards,
    papers: Drawings,
    letters: Letters,
    sets: Vec<(Sheets, Option<Sheets>)>,
    look: ModelLook,
}

/// Which board's map is drawn: where that stands, to the decimetre, and on which of its sides you are; and which reading of the ship it is of.
type Here = ([i32; 3], bool, u64);

#[derive(Default)]
pub(crate) struct BoardPapers {
    reading: Option<JoinHandle<Option<Read>>>,
    /// A file did not read: nothing hangs until one is saved again.
    unread: bool,
    /// What was read, once the renderer has it.
    ready: Option<Read>,
    /// The meshes' slots: two to a set, its papers' and its map's.
    meshes: Vec<usize>,
    /// The materials' slots: the papers', then the map's.
    materials: Vec<usize>,
    drawing: Option<(Here, JoinHandle<Option<ModelLook>>)>,
    // reuse: site: the map of the board nearest to you, tagged with where that stands, its side and the ship's reading; with the switch
    // off it is drawn again as soon as the last one is done.
    drawn: Option<Here>,
    /// Those to draw this frame: where its middle is, how it is turned, and which set.
    hang: Vec<(Vec3, Quat, usize, f32)>,
}

/// The data folder's papers, drawn. None when a file does not read (said in the log).
fn read(dir: &Path) -> Option<Read> {
    let text = |b: &[u8]| std::str::from_utf8(b).map(str::to_string).map_err(|e| e.to_string());
    let letters = load_data_or_embedded(dir, "art/letters.ron", |b| humanity_art::drawing::letters(&text(b)?)).ok()?;
    let papers = load_data_or_embedded(dir, "art/papers.ron", |b| Drawings::parse(&text(b)?, &letters)).ok()?;
    let boards = load_data_or_embedded(dir, "art/boards.ron", |b| Boards::parse(&text(b)?, &papers)).ok()?;
    let all = together(&papers.draw(&letters), &papers);
    let sets = boards.sets.iter().map(|s| boards.mesh(s, &papers, &all)).collect();
    Some(Read { sets, look: look(&all.picture)?, boards, papers, letters })
}

/// A sheet's picture as the graphics card takes it: its first row at the top.
fn look(p: &Picture) -> Option<ModelLook> {
    let rgba = p.dots.chunks_exact(p.wide).rev().flatten().flat_map(|d| {
        let c = [d[0], d[1], d[2]].map(linear_to_srgb_byte);
        [c[0], c[1], c[2], 255]
    });
    model_look(ModelPictures { base: Some(model_materials::Picture { rgba: rgba.collect(), w: p.wide as u32, h: p.high as u32 }), surface: None }, 1)
}

/// Which sets hang on a board whose foot is at `at`: on its front and on its back. They follow on each other along a street, a board or two
/// to a hundred metres, so those in a row differ.
fn sets_at(at: Vec3, of: usize) -> [usize; 2] {
    let along = (f64::from(at.x) / 100.0).round() as i64;
    let other = u64::from(seed(&[(f64::from(at.z) / 20.0).round() as i64 as u64]));
    let n = of.max(1) as i64;
    let front = (along + (other % n as u64) as i64).rem_euclid(n);
    // Half the sets on, so that the next board's front is not this one's back.
    [front as usize, ((front + n / 2).rem_euclid(n)) as usize]
}

/// The plots round a board at `at` as one sees them who looks at it: how far to the right and how far ahead they are.
fn plots_round(floor: &Floor, map: &RingMap, at: Vec3, out: Vec3, reach: f32) -> Vec<Plot> {
    let (right, ahead) = (Vec3::Y.cross(out), -out);
    let (x, z, reach) = (f64::from(at.x), f64::from(at.z), f64::from(reach));
    let mut all = Vec::new();
    for n in floor.plate_at(z - reach)..=floor.plate_at(z + reach) {
        let Some(col) = floor.cell_col(n) else { continue };
        let round = floor.plate(n).z;
        for row in 0..map.rows {
            let along = map.row_x(row) - floor.origin_x + 0.5 * map.along_m;
            if (along - x).abs() > reach {
                continue;
            }
            let Some(letter) = map.kinds.as_bytes().get((row * map.cols + col) as usize) else { continue };
            let off = Vec3::new((along - x) as f32, 0.0, (0.5 * (round[0] + round[1]) - z) as f32);
            let size = Vec3::new(map.along_m as f32, 0.0, (round[1] - round[0]).min(map.around_m) as f32);
            all.push(((off.dot(right), off.dot(ahead)), (size.dot(right.abs()), size.dot(ahead.abs())), char::from(*letter)));
        }
    }
    all
}

fn gpu_mesh(renderer: &Renderer, m: &Sheets) -> Mesh {
    let corners: Vec<Vertex> = m.corners.iter().map(|c| Vertex { position: c.at, normal: c.out, uv: c.uv }).collect();
    Mesh::from_vertices(&renderer.device, &corners, &m.triangles)
}

impl BoardPapers {
    /// A file under data/art/ was saved: draw them again.
    pub(crate) fn reread(&mut self) {
        (self.reading, self.ready, self.drawing, self.drawn, self.unread) = (None, None, None, None, false);
    }

    fn ready(&mut self, renderer: &mut Renderer) -> bool {
        if self.ready.is_some() || self.unread {
            return self.ready.is_some();
        }
        let job = self.reading.get_or_insert_with(|| std::thread::spawn(|| read(&humanity_core::storage::data_dir())));
        if !job.is_finished() {
            return false;
        }
        let Some(r) = self.reading.take().and_then(|j| j.join().ok()).flatten() else {
            self.unread = true;
            return false;
        };
        for (n, (papers, map)) in r.sets.iter().enumerate() {
            for (k, m) in [Some(papers), map.as_ref()].into_iter().enumerate() {
                let mesh = gpu_mesh(renderer, m.unwrap_or(papers));
                match self.meshes.get(2 * n + k) {
                    Some(&slot) => renderer.replace_mesh(slot, mesh),
                    None => self.meshes.push(renderer.add_mesh(mesh)),
                }
            }
        }
        let papers = renderer.set_model_material(self.materials.first().copied(), &r.look);
        if self.materials.is_empty() {
            self.materials.push(papers);
        }
        self.ready = Some(r);
        true
    }

    /// The map of the board nearest to you, drawn on another core when that is another one.
    fn map(&mut self, renderer: &mut Renderer, here: Here, round: impl FnOnce(f32) -> Vec<Plot>) {
        if let Some((of, job)) = self.drawing.take() {
            if !job.is_finished() {
                self.drawing = Some((of, job));
                return;
            }
            if let Some(look) = job.join().ok().flatten() {
                let slot = renderer.set_model_material(self.materials.get(1).copied(), &look);
                if self.materials.len() == 1 {
                    self.materials.push(slot);
                }
            }
            self.drawn = Some(of);
        }
        if self.drawn == Some(here) && humanity_core::reuse::enabled() {
            return;
        }
        let Some(r) = &self.ready else { return };
        let m = &r.boards.map;
        let drawing = r.boards.streets(&round(0.5 * m.one_to * m.size_m.0.hypot(m.size_m.1) + 60.0));
        let (colors, letters) = (Drawings { drawings: Vec::new(), ..r.papers.clone() }, r.letters.clone());
        self.drawing = Some((here, std::thread::spawn(move || look(&colors.one(&drawing, &letters)))));
    }
}

/// Once a frame, after what the ship sets out was listed (engine/hot_reload_gates.rs).
pub(crate) fn step(state: &mut EngineState) {
    let _cost = humanity_core::frame_costs::stage("cpu.board_papers");
    let mut own = std::mem::take(&mut state.marks.board_papers);
    own.hang.clear();
    if state.marks.pin.as_deref().unwrap_or(&state.gui_state.prefs.settings.surface_marks) != "off" {
        own.step(state);
    }
    state.marks.board_papers = own;
}

impl BoardPapers {
    fn step(&mut self, state: &mut EngineState) {
        let eye = state.eye_home();
        // Nothing is read before there is a board to hang it on.
        let seen_m = self.ready.as_ref().map_or(60.0, |r| r.boards.seen_m);
        let machine = self.ready.as_ref().map_or("notice_board", |r| r.boards.machine.as_str());
        let mut near: Vec<(f32, Vec3, f32)> = super::set_out::near(state).iter().filter(|t| t.kind == machine).map(|t| {
            let foot = Vec3::new(t.placed.pos.0, t.placed.floor_y, t.placed.pos.2);
            (foot.distance(eye), foot, t.placed.rotation)
        }).filter(|(d, ..)| *d < seen_m).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        if near.is_empty() || !self.ready(&mut gpu!(state).renderer) {
            return;
        }
        let Some(r) = &self.ready else { return };
        let (up, off) = r.boards.cork_m;
        let mut nearest = None;
        for (_, foot, faces) in &near {
            let Some(fade) = fading_at(f64::from(foot.distance(eye)), f64::from(r.boards.seen_m)) else { continue };
            let front = Quat::from_rotation_y(faces.to_radians());
            let sets = sets_at(*foot, r.boards.sets.len());
            // The side you are on; the other one cannot be seen.
            let behind = (eye - *foot).dot(front * Vec3::Z) < 0.0;
            let turn = if behind { front * Quat::from_rotation_y(std::f32::consts::PI) } else { front };
            self.hang.push((*foot + turn * Vec3::new(0.0, up, off), turn, sets[usize::from(behind)], fade));
            nearest.get_or_insert((*foot, turn * Vec3::Z, behind));
        }
        let Some((foot, out, behind)) = nearest else { return };
        let here = ((foot * 10.0).round().as_ivec3().to_array(), behind, state.zone_view.read_as());
        let floors: Vec<(Floor, RingMap)> = if self.drawn == Some(here) && humanity_core::reuse::enabled() && self.drawing.is_none() {
            Vec::new()
        } else {
            let ship = state.gui_state.build.ship_structure.as_ref();
            let all = state.zone_view.street_things().zip(ship).into_iter().flat_map(|((_, floors), ship)| floors.zip(&ship.rings).filter_map(|(f, map)| Some((f?, map.clone()))));
            all.filter(|(f, _)| (f.ends_x[0]..=f.ends_x[1]).contains(&f64::from(foot.x))).take(1).collect()
        };
        self.map(&mut gpu!(state).renderer, here, |reach| floors.first().map_or_else(Vec::new, |(floor, map)| plots_round(floor, map, foot, out, reach)));
    }
}

/// They into this frame's draw list, in ship metres, as what the ship sets out is.
pub(crate) fn push_render_objects(state: &EngineState, out: &mut Vec<RenderObject>) {
    let own = &state.marks.board_papers;
    let Some(r) = &own.ready else { return };
    for &(position, rotation, set, fade) in &own.hang {
        let mut put = |mesh: usize, material: Option<&usize>| {
            if let (Some(&mesh), Some(&material)) = (own.meshes.get(mesh), material) {
                out.push(RenderObject { position, rotation, scale: Vec3::ONE, mesh, material, fade });
            }
        };
        put(2 * set, own.materials.first());
        if r.sets[set].1.is_some() {
            put(2 * set + 1, own.materials.get(1));
        }
    }
}

#[cfg(test)]
#[path = "board_papers_tests.rs"]
mod tests;
