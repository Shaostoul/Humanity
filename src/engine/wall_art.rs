//! THE PAINTINGS ON THE HALLS AND HOMES (2026-12-26, docs/design/home-grid.md section 13.7, "Murals"): koi, a sunrise over the hills, whales
//! among the stars, what grows under the ground. What is painted is data/art/murals.ron; which walls are bare and which painting hangs on
//! which is humanity_ship::wall_paintings.
//!
//! HOW: each painting is drawn once beside the game by crates/humanity-art, as the drawings on the streets are, and becomes a thin sheet cut
//! along its own edge, right before the wall, with a surface of its own (renderer/model_materials.rs): its color, the wall's plaster under the
//! paint and where one paint lies over another. So it is lit, shaded and seen from far as everything else is, and the shader knows nothing of it.
//!
//! WHERE: the shared places of the town you are in and the homes drawn whole beside yours are looked through once, when they change; the homes
//! farther off stand as copies (plot_copies.rs) and take theirs from their design. Both deal from the same numbers, so a home's painting stays
//! as you walk up to it. Your own home has the one you chose (`WallArt::pick`), and none until then: `ids` is what there is to choose from
//! (home-grid.md, "A home's own wall is its person's").
//!
//! BUDGET, stated before it was built: eight paintings of about 800 by 500 dots, 25 MB of video memory in all with their surfaces and smaller
//! copies; at most 60 of them in view in 8 draws, 240 triangles each, under 0.05 ms of processor time and 0.1 ms of graphics time. Drawing
//! them takes another core a few seconds, once.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::thread::JoinHandle;

use glam::{Mat3, Quat, Vec3};
use humanity_art::drawing::{Drawings, Letters};
use humanity_art::Picture;
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_core::vertex::Vertex;
use humanity_ship::home_frame::HomeFrame;
use humanity_ship::neighbours::{neighbour_view, NeighbourView};
use humanity_ship::plot_copies::fading_at;
use humanity_ship::ring_plots::{cell_of, centre_of, shared_cell_plot};
use humanity_ship::ship_structure::{ShipStructure, HOME_ZONE_ID};
use humanity_ship::wall_paintings::{hang, hang_at_home, hang_picked, seed, BareWall, Hung};
use humanity_terrain::planet_albedo::linear_to_srgb_byte;

use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::mesh::Mesh;
use crate::renderer::model_materials::{self, model_look, ModelLook, ModelPictures, SurfacePictures};
use crate::renderer::Renderer;

/// The file, in the data folder.
const FILE: &str = "art/murals.ron";
/// How far off they are drawn, metres.
pub(crate) const FAR_M: f64 = 180.0;
/// How long one hangs before others are painted, days.
const HANGS_DAYS: f64 = 28.0;
/// How far before its wall it lies, metres: over the boards of a boarded one.
const BEFORE_M: f32 = 0.022;
/// How much of a dot is painted at the edge the sheet is cut along, and into how many sides it is cut.
const PAINTED: f32 = 0.85;
const SIDES: usize = 240;

/// One painting, ready for the graphics card.
struct One {
    /// What the file calls it.
    id: String,
    size_m: (f32, f32),
    vertices: Vec<Vertex>,
    corners: Vec<u32>,
    look: ModelLook,
}

/// The data folder's paintings and the letters to write in them. None when a file does not read (said in the log).
fn read(dir: &Path) -> Option<(Drawings, Letters)> {
    let text = |b: &[u8]| std::str::from_utf8(b).map(str::to_string).map_err(|e| e.to_string());
    let letters = load_data_or_embedded(dir, "art/letters.ron", |b| humanity_art::drawing::letters(&text(b)?)).ok()?;
    let all = load_data_or_embedded(dir, FILE, |b| Drawings::parse(&text(b)?, &letters)).ok()?;
    Some((all, letters))
}

/// What the paintings are called, in the file's order: what a person has to choose from for their home (`WallArt::pick`).
#[allow(dead_code)] // until the Home page has its row
pub(crate) fn ids(dir: &Path) -> Vec<String> {
    read(dir).map(|(all, _)| all.drawings.into_iter().map(|d| d.id).collect()).unwrap_or_default()
}

/// The paintings of the data folder, painted.
fn painted(dir: &Path) -> Option<Vec<One>> {
    let (all, letters) = read(dir)?;
    Some(all.draw(&letters).iter().zip(&all.drawings).filter_map(|(p, d)| one(&d.id, p)).collect())
}

/// `p` cut out and given its surface. None for one whose middle is not painted.
fn one(id: &str, p: &Picture) -> Option<One> {
    let edge = outline(p)?;
    let (w, h) = p.size_m();
    let corner = |x: f32, y: f32| Vertex { position: [x - 0.5 * w, y - 0.5 * h, 0.0], normal: [0.0, 0.0, 1.0], uv: [x / w, 1.0 - y / h] };
    let mut vertices = vec![corner(0.5 * w, 0.5 * h)];
    vertices.extend(edge.iter().map(|(x, y)| corner(*x, *y)));
    let n = edge.len() as u32;
    let corners = (0..n).flat_map(|k| [0, 1 + k, 1 + (k + 1) % n]).collect();
    Some(One { id: id.to_string(), size_m: (w, h), vertices, corners, look: model_look(pictures(p), 1)? })
}

/// The edge of what is painted, as seen from its middle: once round to the left, metres from its lower left corner.
fn outline(p: &Picture) -> Option<Vec<(f32, f32)>> {
    let (mx, my) = (0.5 * p.wide as f32, 0.5 * p.high as f32);
    let there = |x: f32, y: f32| p.dots[(y as usize).min(p.high - 1) * p.wide + (x as usize).min(p.wide - 1)][3] >= PAINTED;
    if !there(mx, my) {
        return None;
    }
    let round = (0..SIDES).map(|k| {
        let (up, right) = (k as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        // From the sheet's own edge inward to the first dot that is painted, and a little more.
        let mut r = (mx / right.abs().max(1.0e-6)).min(my / up.abs().max(1.0e-6)) - 0.5;
        while r > 2.0 && !there(mx + r * right, my + r * up) {
            r -= 0.5;
        }
        let r = r - 1.5;
        ((mx + r * right) * p.dot_m, (my + r * up) * p.dot_m)
    });
    Some(round.collect())
}

/// Its color, and what the hand feels: the plaster under the paint, and the edges where one paint lies over another.
fn pictures(p: &Picture) -> ModelPictures {
    let (w, h) = (p.wide, p.high);
    let (mx, my) = (0.5 * w as f32, 0.5 * h as f32);
    // Past its edge the nearest paint toward the middle, so that nothing dark comes into the smaller copies.
    let color = |x: usize, y: usize| {
        let (mut u, mut v) = (x as f32 + 0.5, y as f32 + 0.5);
        let long = (mx - u).hypot(my - v).max(1.0);
        let step = ((mx - u) / long, (my - v) / long);
        for _ in 0..long as usize {
            let d = p.dots[(v as usize).min(h - 1) * w + (u as usize).min(w - 1)];
            if d[3] >= PAINTED {
                return Vec3::new(d[0], d[1], d[2]);
            }
            (u, v) = (u + step.0, v + step.1);
        }
        Vec3::splat(0.5)
    };
    let colors: Vec<Vec3> = (0..w * h).map(|i| color(i % w, i / w)).collect();
    // How high each dot lies, metres: rolled plaster, its slow waves, and a layer of paint more where it is lighter.
    let high: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as f32 * p.dot_m, (i / w) as f32 * p.dot_m);
            2.2e-4 * bumps(x / 0.011, y / 0.011, 1) + 5.0e-4 * bumps(x / 0.05, y / 0.05, 2) + 1.6e-3 * bumps(x / 0.3, y / 0.3, 3) + 2.5e-4 * colors[i].dot(Vec3::new(0.2126, 0.7152, 0.0722)).max(0.0).sqrt()
        })
        .collect();
    let slope = |v: f32| (128.0 + 127.0 * v.clamp(-1.0, 1.0)).round() as u8;
    let (mut base, mut orm, mut normal) = (Vec::with_capacity(4 * w * h), Vec::with_capacity(4 * w * h), Vec::with_capacity(4 * w * h));
    // A picture's first row is its top.
    for y in (0..h).rev() {
        for x in 0..w {
            let at = |x: usize, y: usize| high[y.min(h - 1) * w + x.min(w - 1)];
            let lean = Vec3::new(at(x.saturating_sub(1), y) - at(x + 1, y), at(x, y.saturating_sub(1)) - at(x, y + 1), 2.0 * p.dot_m).normalize();
            let c = colors[y * w + x].to_array().map(linear_to_srgb_byte);
            base.extend([c[0], c[1], c[2], 255]);
            let rough = 0.74 + 0.14 * bumps(x as f32 * p.dot_m / 0.09, y as f32 * p.dot_m / 0.09, 4);
            orm.extend([255, (rough * 255.0) as u8, 0, 255]);
            normal.extend([slope(lean.x), slope(lean.y), slope(lean.z), 255]);
        }
    }
    let of = |rgba: Vec<u8>| model_materials::Picture { rgba, w: w as u32, h: h as u32 };
    ModelPictures { base: Some(of(base)), surface: Some(SurfacePictures { orm: of(orm), normal: Some(of(normal)), glow: None, solid: 1.0 }) }
}

/// Soft bumps, 0 to 1, one to a step of `x` and `y`; `k` tells one kind of them from the next.
fn bumps(x: f32, y: f32, k: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let dot = |a: f32, b: f32| (seed(&[(i + a) as i64 as u64, (j + b) as i64 as u64, u64::from(k)]) >> 8) as f32 / 16_777_216.0;
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    mix(mix(dot(0.0, 0.0), dot(1.0, 0.0), u), mix(dot(0.0, 1.0), dot(1.0, 1.0), u), v)
}

/// A home that stands as a copy of its design (plot_copies.rs).
pub(crate) struct Copied<'a> {
    /// Its ring, row and column.
    pub cell: (u64, u64, u64),
    pub walls: &'a [BareWall],
    /// The middle of its plot's edge along its street and how it is turned, in render space, and how far it is, metres.
    pub at: Vec3,
    pub turn: Quat,
    pub from_eye_m: f64,
}

/// What this frame looks at.
pub(crate) struct Seen<'a> {
    pub home: &'a HomeFrame,
    /// The eye, in render space.
    pub eye: Vec3,
    pub in_view: &'a dyn Fn(Vec3, f32) -> bool,
    /// The ship's day, counted on from its first.
    pub days: f64,
    /// Which edit of the ship this is (`BuildArea::ship_rev`): your own home may have other walls.
    pub ship_rev: u64,
}

/// What hangs in the town you are in and at the homes drawn whole, in ship metres.
struct Near {
    view: Arc<NeighbourView>,
    ship_rev: u64,
    weeks: u64,
    hung: Vec<Hung>,
}

/// The paintings.
#[derive(Default)]
pub(crate) struct WallArt {
    painting: Option<JoinHandle<Option<Vec<One>>>>,
    /// Whether they are painted and with the renderer, and how large each is.
    ready: bool,
    ids: Vec<String>,
    sizes: Vec<(f32, f32)>,
    meshes: Vec<usize>,
    materials: Vec<usize>,
    /// What people chose for their homes, by plot: a painting's id, or that there is none.
    picks: BTreeMap<String, Option<String>>,
    // reuse: site: what hangs near you, tagged with the neighbours' view, the ship's own edits, and the four weeks;
    // with the switch off it is dealt every frame.
    near: Option<Near>,
    groups: Vec<Vec<CopyInstance>>,
}

/// What somebody chose: which of the paintings, or none.
type Pick = Option<usize>;

/// Which four weeks a day is in, for a place whose own day of painting is `of`'s.
fn weeks(days: f64, of: u32) -> u64 {
    (days / HANGS_DAYS + f64::from(of % 28) / 28.0).max(0.0) as u64
}

/// What a home at `cell` has on its wall: what its person chose, if they did, or what it is dealt.
fn at_home(walls: &[BareWall], sizes: &[(f32, f32)], (ring, row, column): (u64, u64, u64), days: f64, pick: Option<Pick>) -> Option<Hung> {
    if let Some(chosen) = pick.filter(|c| c.is_some()) {
        return chosen.and_then(|which| hang_picked(walls, which, sizes[which]));
    }
    let place = seed(&[ring, row, column]);
    hang_at_home(walls, sizes, seed(&[u64::from(place), weeks(days, place)]))
}

/// What hangs in `ship`'s own town, at the person's own home and at the homes `view` draws whole, `around` columns to a ring; ship metres.
fn near(ship: &ShipStructure, view: &NeighbourView, sizes: &[(f32, f32)], around: u64, days: f64, picked: &dyn Fn(&str) -> Option<Pick>) -> Vec<Hung> {
    let on = |origin: (f32, f32, f32), walls: Vec<BareWall>| walls.into_iter().map(move |w| BareWall { at: w.at + Vec3::from(origin), ..w });
    // A town's shared places choose together, so that the same painting hangs in two of them last.
    let mut towns: BTreeMap<&str, Vec<BareWall>> = BTreeMap::new();
    for z in ship.zones.iter().filter(|z| z.purpose == "commons") {
        towns.entry(centre_of(&z.id).1).or_default().extend(on(z.origin, z.body.bare_walls()));
    }
    let mut out = Vec::new();
    for (town, walls) in &towns {
        let place = seed(&town.bytes().map(u64::from).collect::<Vec<_>>());
        out.extend(hang(walls, sizes, seed(&[u64::from(place), weeks(days, 0)])));
    }
    let own = ship.zones.iter().find(|z| z.id == HOME_ZONE_ID).zip(ship.home_plot());
    if let Some((z, Some(Some(which)))) = own.map(|(z, plot)| (z, picked(&plot.id))) {
        out.extend(hang_picked(&z.body.bare_walls(), which, sizes[which]).map(|h| Hung { at: h.at + Vec3::from(z.origin), ..h }));
    }
    for n in &view.neighbours {
        let Some((key, column)) = cell_of(&n.plot.id).and_then(|k| Some((k, k.column(around)?))) else { continue };
        let (walls, cell) = (n.design.body.bare_walls(), (key.ring, key.row, column));
        let origin = Vec3::from(n.plot.origin);
        let hung = if shared_cell_plot(&n.plot.id).is_some() { hang(&walls, sizes, seed(&[cell.0, cell.1, cell.2])) } else { at_home(&walls, sizes, cell, days, picked(&n.plot.id)).into_iter().collect() };
        out.extend(hung.into_iter().map(|h| Hung { at: h.at + origin, ..h }));
    }
    out
}

impl WallArt {
    /// Their file was saved: paint them again on the next frame.
    pub(crate) fn reread(&mut self) {
        (self.painting, self.ready, self.near) = (None, false, None);
    }

    /// THE ONE PLACE THAT IS TOLD what a home's person chose for their wall: `plot` the home's plot, `painting` one of `ids`, or None for no
    /// painting. Told again every time a home's file is read, so nothing is kept here. (One the file no longer has hangs nowhere.)
    #[allow(dead_code)] // until the Home page has its row
    pub(crate) fn pick(&mut self, plot: &str, painting: Option<&str>) {
        let chosen = painting.map(str::to_string);
        if self.picks.get(plot) != Some(&chosen) {
            self.picks.insert(plot.to_string(), chosen);
            self.near = None;
        }
    }

    /// What was chosen for a plot's home; None where nobody chose.
    fn picked(&self, plot: &str) -> Option<Pick> {
        self.picks.get(plot).map(|p| p.as_ref().and_then(|id| self.ids.iter().position(|i| i == id)))
    }

    /// Paints them beside the game, the first time and when their file was saved, and hands them to the renderer once they are dry.
    fn ready(&mut self, renderer: &mut Renderer) -> bool {
        if self.ready {
            return true;
        }
        let job = self.painting.get_or_insert_with(|| std::thread::spawn(|| painted(&humanity_core::storage::data_dir())));
        if !job.is_finished() {
            return false;
        }
        let all = self.painting.take().and_then(|j| j.join().ok()).flatten().unwrap_or_default();
        for (n, o) in all.iter().enumerate() {
            let mesh = Mesh::from_vertices(&renderer.device, &o.vertices, &o.corners);
            match self.meshes.get(n) {
                Some(&slot) => renderer.replace_mesh(slot, mesh),
                None => self.meshes.push(renderer.add_mesh(mesh)),
            }
            let material = renderer.set_model_material(self.materials.get(n).copied(), &o.look);
            if n == self.materials.len() {
                self.materials.push(material);
            }
        }
        self.sizes = all.iter().map(|o| o.size_m).collect();
        self.ids = all.iter().map(|o| o.id.clone()).collect();
        self.groups = vec![Vec::new(); all.len()];
        self.near = None;
        self.ready = true;
        true
    }

    /// This frame's: those of the town and the homes drawn whole, and those of the copies.
    pub(crate) fn place(&mut self, renderer: &mut Renderer, ship: Option<(&ShipStructure, u64)>, copies: &[Copied], seen: &Seen, placed: &mut Vec<CopyInstance>, draws: &mut Vec<CopyDraw>) {
        if !self.ready(renderer) || self.sizes.is_empty() {
            return;
        }
        self.groups.iter_mut().for_each(Vec::clear);
        if let Some((ship, around)) = ship {
            let view = neighbour_view(ship);
            let this = weeks(seen.days, 0);
            let same = |n: &Near| Arc::ptr_eq(&n.view, &view) && n.ship_rev == seen.ship_rev && n.weeks == this && humanity_core::reuse::enabled();
            if !self.near.as_ref().is_some_and(same) {
                let hung = near(ship, &view, &self.sizes, around, seen.days, &|plot| self.picked(plot));
                self.near = Some(Near { view, ship_rev: seen.ship_rev, weeks: this, hung });
            }
            for h in self.near.iter().flat_map(|n| &n.hung) {
                let (turn, step) = seen.home.standing_at(h.at.z);
                put(&mut self.groups, &self.sizes, h, (turn * h.at + step, turn), seen);
            }
        }
        // Whose person chose, by where it stands: a copy knows its cell and not its plot.
        let around = ship.map(|(_, around)| around);
        let chosen: Vec<((u64, u64, u64), Pick)> = self.picks.keys().filter_map(|p| cell_of(p).and_then(|k| Some(((k.ring, k.row, k.column(around?)?), self.picked(p)?)))).collect();
        for c in copies.iter().filter(|c| c.from_eye_m < FAR_M) {
            let pick = chosen.iter().find(|(cell, _)| *cell == c.cell).map(|(_, p)| *p);
            if let Some(h) = at_home(c.walls, &self.sizes, c.cell, seen.days, pick) {
                put(&mut self.groups, &self.sizes, &h, (c.at + c.turn * h.at, c.turn), seen);
            }
        }
        for (n, group) in self.groups.iter().enumerate().filter(|(_, g)| !g.is_empty()) {
            let first = placed.len() as u32;
            placed.extend_from_slice(group);
            draws.push(CopyDraw { mesh: self.meshes[n], material: self.materials[n], at: first..placed.len() as u32, see_through: false });
        }
    }
}

/// `h` in its painting's group, if it can be seen: its middle in render space, and the turn its wall stands in.
fn put(groups: &mut [Vec<CopyInstance>], sizes: &[(f32, f32)], h: &Hung, (at, turn): (Vec3, Quat), seen: &Seen) {
    let (w, high) = sizes[h.which];
    let Some(fade) = fading_at(f64::from(at.distance(seen.eye)), FAR_M) else { return };
    // Nor from behind its wall.
    let out = turn * h.out;
    if (seen.eye - at).dot(out) <= 0.0 || !(seen.in_view)(at, 0.5 * h.size * w.hypot(high)) {
        return;
    }
    let turned = turn * Quat::from_mat3(&Mat3::from_cols(h.right, h.out.cross(h.right), h.out));
    groups[h.which].push(CopyInstance::new(at + out * BEFORE_M, turned, [1.0; 3], fade).stretched(Vec3::splat(h.size)));
}

#[cfg(test)]
#[path = "wall_art_tests.rs"]
mod tests;
