//! REAL GREENHOUSES (2026-12-22; docs/design/home-grid.md section 13.1): a glass roof pitched on
//! bars over a slab that says it is a greenhouse's (`FloorSlab::greenhouse`), and glass walls that
//! stand on a low solid wall between posts (a wall material whose `form` names a build,
//! `InteriorWall::greenhouse`).
//!
//! WHY. The operator, 2026-12-22: "It actually looks like most of the house is glass. Are those
//! supposed to be the green houses? Should we have real green houses instead of cubes?" Each of the
//! homestead's four was a box of bare panes 5 m tall under a flat pane, with no frame anywhere.
//!
//! HOW ONE IS BUILT is data, data/homes/greenhouses.ron (`Build`); where one stands is the design's.
//! The roof is a Venlo house's: one or more spans side by side, each a ridge between two gutters,
//! panes from the gutter to the ridge on sloping bars, and a lattice girder across the whole house
//! under every few bars that carries the gutters between the walls, so no post stands among the beds.
//! The water that condenses on the panes runs down them into the gutters: a pitch of 6 in 12 "will
//! allow moisture to run off" (John W. Bartok, Jr., UMass Extension, "Reducing Humidity in the
//! Greenhouse"), and a downpipe takes it to the home's tank.
//!
//! WHAT IS DRAWN goes into the groups the walls and slabs already have: the metal and the low wall
//! are walls of their own materials (the frame a trim and the low wall a house wall, so each plot
//! paints and faces them as it does its house), the panes of the roof are the glass slabs' faces.

use glam::Vec3;
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

type Mesh = (Vec<Vertex>, Vec<u32>);

/// How greenhouses are built, under data/: read from disk each time a home is drawn.
pub const GREENHOUSES_FILE: &str = "homes/greenhouses.ron";

/// The file (`GREENHOUSES_FILE`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Builds {
    pub builds: Vec<Build>,
}

impl Builds {
    /// Parse the file's text and check a house can be built from every row.
    pub fn parse(text: &str) -> Result<Self, String> {
        let f: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for b in &f.builds {
            let over = [b.pane_m.0, b.pane_m.1, b.bar_m.0, b.bar_m.1, b.post_m.0, b.post_m.1, b.bay_m, b.span_m, b.gutter_m.0, b.gutter_m.1];
            if !over.iter().all(|v| v.is_finite() && *v >= 0.01) || b.pane_m.0 < 0.2 || b.pane_m.1 < 0.2 || b.span_m < 1.0 || b.bay_m < 1.0 {
                return Err(format!("the greenhouse {} has a size of nothing, a pane under 0.2 m or a span or bay under 1 m", b.id));
            }
            if !(0.0..=3.0).contains(&b.pitch) || !(0.0..=3.0).contains(&b.girder_m) || !(0.0..=3.0).contains(&b.low_wall.1) || !(0.0..=1.0).contains(&b.vents) {
                return Err(format!("the greenhouse {}'s pitch, girder or low wall is not between 0 and 3, or its vents not between 0 and 1", b.id));
            }
        }
        Ok(f)
    }

    /// The file from `data_dir`; one this version cannot read is the copy built into the exe
    /// (BUG-673). None at all, said in the log, and a greenhouse is drawn as plain panes.
    pub fn load(data_dir: &std::path::Path) -> Self {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, GREENHOUSES_FILE, Self::parse).unwrap_or_default()
    }

    /// The build named `id`.
    pub fn of(&self, id: &str) -> Option<&Build> {
        self.builds.iter().find(|b| b.id == id)
    }
}

/// One way of building a greenhouse (data/homes/greenhouses.ron). Every size is metres.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Build {
    pub id: String,
    /// The metal: a wall material's id (data/blueprints/wall_materials.ron).
    pub frame: u32,
    /// The solid wall the panes stand on: a wall material's id and its height. It is as thick as the
    /// glass wall it is part of.
    pub low_wall: (u32, f32),
    /// The roof's glass: a wall material's id, whose colour and see-through share the panes have. The
    /// walls' panes are their own wall's material.
    pub glass: u32,
    /// A pane: how wide, from bar to bar, and the longest it is up the wall or the slope.
    pub pane_m: (f32, f32),
    /// A bar's face and its depth.
    pub bar_m: (f32, f32),
    /// A post's face and its depth, and how far apart the posts and the girders over them stand.
    pub post_m: (f32, f32),
    pub bay_m: f32,
    /// How deep the girders under the roof are.
    pub girder_m: f32,
    /// How far the roof climbs for each metre across (0.5 is 6 in 12).
    pub pitch: f32,
    /// The widest one span may be: a wider house has more of them.
    pub span_m: f32,
    /// A gutter's width and its height.
    pub gutter_m: (f32, f32),
    /// The ridge vents' share of the floor.
    pub vents: f32,
}

/// Which way a greenhouse's ridges run, in its design's own axes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ridge {
    X,
    Z,
}

/// What makes a glass slab a greenhouse's roof (`FloorSlab::greenhouse`): the slab's rectangle is the
/// house's floor and its `top` the eaves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GreenhouseRoof {
    /// A `Build`'s id.
    pub build: String,
    pub ridge: Ridge,
}

/// One greenhouse of a body: its floor, its eaves over the body's floor, and which way it runs.
#[derive(Debug, Clone, Copy)]
pub struct House<'a> {
    pub build: &'a Build,
    /// (low x, low z, high x, high z).
    pub rect: (f32, f32, f32, f32),
    pub eaves: f32,
    pub ridge: Ridge,
}

/// A wall as a greenhouse's roof meets it: its two ends and its top.
pub type WallLine = ((f32, f32), (f32, f32), f32);

/// How near a wall's line runs to a greenhouse's edge to be the wall under it.
const ON_EDGE_M: f32 = 0.3;

impl House<'_> {
    /// Its length along the ridges and its width across them.
    fn size(&self) -> (f32, f32) {
        let (x, z) = (self.rect.2 - self.rect.0, self.rect.3 - self.rect.1);
        if self.ridge == Ridge::Z { (z, x) } else { (x, z) }
    }

    /// The spot `s` along the ridges and `c` across them, at height `y`.
    fn at(&self, s: f32, c: f32, y: f32) -> Vec3 {
        if self.ridge == Ridge::Z { Vec3::new(self.rect.0 + c, y, self.rect.1 + s) } else { Vec3::new(self.rect.0 + s, y, self.rect.1 + c) }
    }

    /// A direction in those axes.
    fn dir(&self, s: f32, c: f32, y: f32) -> Vec3 {
        if self.ridge == Ridge::Z { Vec3::new(c, y, s) } else { Vec3::new(s, y, c) }
    }

    /// (along, across) of a point of the design.
    fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.rect.0, z - self.rect.1);
        if self.ridge == Ridge::Z { (dz, dx) } else { (dx, dz) }
    }

    /// How many spans it has and how wide each is.
    pub fn spans(&self) -> (usize, f32) {
        let across = self.size().1;
        let n = (across / self.build.span_m.max(1.0) - 1e-3).ceil().max(1.0) as usize;
        (n, across / n as f32)
    }

    /// The roof's height `c` metres across the house.
    pub fn height(&self, c: f32) -> f32 {
        let (_, w) = self.spans();
        let m = c.rem_euclid(w);
        self.eaves + self.build.pitch * m.min(w - m)
    }

    /// Its ridges' height, the highest it stands.
    pub fn top(&self) -> f32 {
        self.eaves + self.build.pitch * self.spans().1 * 0.5
    }

    /// The air it holds over each square metre of floor: its mean height.
    pub fn mean_height(&self) -> f32 {
        self.eaves + self.build.pitch * self.spans().1 * 0.25
    }

    /// The roof's height over the point (x, z) of the design, when that is on this house or its edge.
    pub(crate) fn over(&self, x: f32, z: f32) -> Option<f32> {
        let ((s, c), (len, across)) = (self.local(x, z), self.size());
        let on = |v: f32, hi: f32| (-1e-3..=hi + 1e-3).contains(&v);
        (on(s, len) && on(c, across)).then(|| if c <= 1e-3 || c >= across - 1e-3 { self.eaves } else { self.height(c) })
    }
}

/// A bar from `a` to `b`, `face` wide and `depth` deep along `up` (square to its run), its outer face
/// `under` below the line. Four long faces and both ends.
fn bar(mesh: &mut Mesh, a: Vec3, b: Vec3, up: Vec3, face: f32, depth: f32, under: f32) {
    let along = (b - a).normalize_or_zero();
    if along == Vec3::ZERO {
        return;
    }
    let up = (up - along * up.dot(along)).normalize_or_zero();
    let side = along.cross(up) * (face * 0.5);
    let (hi, lo) = (up * -under, up * -(under + depth));
    let ring = |p: Vec3| [p + hi - side, p + hi + side, p + lo + side, p + lo - side];
    let (p, q) = (ring(a), ring(b));
    for (k, n) in [(0, up), (1, side), (2, -up), (3, -side)] {
        let j = (k + 1) % 4;
        quad(mesh, [p[k], q[k], q[j], p[j]], n.normalize_or_zero());
    }
    quad(mesh, p, -along);
    quad(mesh, q, along);
}

/// One flat face looking along `n`, its texture coordinates its metres.
fn quad(mesh: &mut Mesh, c: [Vec3; 4], n: Vec3) {
    let base = mesh.0.len() as u32;
    let normal = n.to_array();
    mesh.0.extend(c.map(|p| Vertex { position: p.to_array(), normal, uv: crate::home_structure::planar_uv(p.to_array(), normal) }));
    let order = if across(&c).dot(n) > 0.0 { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
    mesh.1.extend(order.map(|i: u32| base + i));
}

/// Which way four corners in order round a face look: from its two diagonals, so that a face with two
/// corners in one place (the pane in a gable's tip) looks somewhere too (BUG-NEW-15).
fn across(c: &[Vec3; 4]) -> Vec3 {
    (c[2] - c[0]).cross(c[3] - c[1])
}

/// A pane, seen from both sides.
fn pane(mesh: &mut Mesh, c: [Vec3; 4]) {
    let n = across(&c).normalize_or_zero();
    quad(mesh, c, n);
    quad(mesh, c, -n);
}

/// `len` in whole steps of about `step`.
fn steps(len: f32, step: f32) -> usize {
    (len / step.max(0.1)).round().max(1.0) as usize
}

/// `len` in the fewest whole pieces no longer than `most`.
fn rows(len: f32, most: f32) -> usize {
    (len / most.max(0.1) - 1e-3).ceil().max(1.0) as usize
}

/// What is left of `from`..`to` once `taken` is cut out of it.
fn left_of(from: f32, to: f32, taken: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut left = vec![(from, to)];
    for &(a, b) in taken {
        left = left.into_iter().flat_map(|(s, e)| [(s, e.min(a)), (s.max(b), e)]).filter(|(s, e)| e - s > 1e-3).collect();
    }
    left
}

/// The roofs of a body's greenhouses `houses` over its `walls`: (the metal, the panes), a mesh a house
/// with its wall material's id, and a rod up to the frame from each of its `lamps` that hangs in one.
/// Each roof also glazes what is open between its edge and the wall that stands under it: the gable
/// ends, and the glass over a lower wall. Where two greenhouses meet, one gutter and one gable.
#[allow(clippy::type_complexity)]
pub fn roofs(houses: &[House], walls: &[WallLine], lamps: &[Vec3]) -> (Vec<(u32, Mesh)>, Vec<(u32, Mesh)>) {
    let (mut metal, mut panes): (Vec<(u32, Mesh)>, Vec<(u32, Mesh)>) = Default::default();
    // The gutters laid so far: (the point across the design, eaves), along which axis, from, to.
    let mut gutters: Vec<(Ridge, f32, f32, f32, f32)> = Vec::new();
    for (i, h) in houses.iter().enumerate() {
        let b = h.build;
        let (mut frame, mut glass): (Mesh, Mesh) = Default::default();
        let (len, across) = h.size();
        let (n, w) = h.spans();
        let bars = steps(len, b.pane_m.0);
        let bays = steps(len, b.bay_m);
        let rise = b.pitch * w * 0.5;
        let slope = crate::det_math::hypot(w * 0.5, rise);
        // Another greenhouse already drawn that goes on from this end under the same roof.
        let goes_on = |s: f32| houses[..i].iter().any(|o| o.ridge == h.ridge && (o.eaves - h.eaves).abs() < 1e-3 && {
            let (p, q) = (h.at(s, 0.0, 0.0), h.at(s, across, 0.0));
            let (lo, hi) = (o.local(p.x, p.z), o.local(q.x, q.z));
            lo.1.abs() < 1e-3 && (hi.1 - o.size().1).abs() < 1e-3 && (lo.0.abs() < 1e-3 || (lo.0 - o.size().0).abs() < 1e-3)
        });
        for k in 0..n {
            let (low, mid) = (k as f32 * w, (k as f32 + 0.5) * w);
            for side in [-1.0f32, 1.0] {
                let foot = if side < 0.0 { low } else { low + w };
                let out = h.dir(0.0, side * b.pitch, 1.0).normalize();
                pane(&mut glass, [h.at(0.0, foot, h.eaves), h.at(len, foot, h.eaves), h.at(len, mid, h.eaves + rise), h.at(0.0, mid, h.eaves + rise)]);
                for j in 0..=bars {
                    let s = len * j as f32 / bars as f32;
                    if (j == 0 || j == bars) && goes_on(s) {
                        continue;
                    }
                    bar(&mut frame, h.at(s, foot, h.eaves), h.at(s, mid, h.eaves + rise), out, b.bar_m.0, b.bar_m.1, 0.004);
                }
                let up = |t: f32| (foot + (mid - foot) * t, h.eaves + rise * t);
                let courses = rows(slope, b.pane_m.1);
                for r in 1..courses {
                    let (c, y) = up(r as f32 / courses as f32);
                    bar(&mut frame, h.at(0.0, c, y), h.at(len, c, y), out, b.bar_m.0, b.bar_m.1 * 0.75, 0.006);
                }
                // The ridge vents: a sash each side of the ridge in every bay, its frame on the glass.
                let sash = b.vents.min(0.9);
                if sash > 0.0 {
                    let ((c, y), (rc, ry)) = (up(1.0 - sash), up(1.0));
                    for j in 0..bays {
                        let (s0, s1) = (len * j as f32 / bays as f32 + 0.05, len * (j + 1) as f32 / bays as f32 - 0.05);
                        let deep = b.bar_m.1 * 0.7;
                        for (p, q) in [(h.at(s0, c, y), h.at(s1, c, y)), (h.at(s0, c, y), h.at(s0, rc, ry)), (h.at(s1, c, y), h.at(s1, rc, ry))] {
                            bar(&mut frame, p, q, out, b.bar_m.0, deep, -deep - 0.004);
                        }
                    }
                }
            }
            bar(&mut frame, h.at(0.0, mid, h.eaves + rise), h.at(len, mid, h.eaves + rise), Vec3::Y, b.bar_m.0 * 2.0, b.bar_m.1 * 1.5, -0.02);
        }
        // The girders across the whole house: two chords and a lattice between them.
        if b.girder_m > 0.0 {
            let (face, deep) = (b.post_m.0 * 0.6, b.post_m.0 * 0.6);
            let (y1, y0) = (h.eaves - b.gutter_m.1, h.eaves - b.gutter_m.1 - b.girder_m);
            let along = h.dir(1.0, 0.0, 0.0);
            for j in 1..bays {
                let s = len * j as f32 / bays as f32;
                bar(&mut frame, h.at(s, 0.0, y1), h.at(s, across, y1), Vec3::Y, face, deep, 0.0);
                bar(&mut frame, h.at(s, 0.0, y0), h.at(s, across, y0), Vec3::Y, face, deep, 0.0);
                let zigs = steps(across, b.girder_m * 2.0) * 2;
                for z in 0..zigs {
                    let (c0, c1) = (across * z as f32 / zigs as f32, across * (z + 1) as f32 / zigs as f32);
                    let (p, q) = if z % 2 == 0 { (y1, y0) } else { (y0, y1) };
                    bar(&mut frame, h.at(s, c0, p), h.at(s, c1, q), along, face * 0.5, face * 0.5, -face * 0.25);
                }
            }
        }
        for &l in lamps {
            let (s, c) = h.local(l.x, l.z);
            if (0.0..=len).contains(&s) && (0.0..=across).contains(&c) && l.y < h.eaves {
                let hook = if b.girder_m > 0.0 { h.eaves - b.gutter_m.1 - b.girder_m } else { h.height(c) };
                bar(&mut frame, l, Vec3::new(l.x, hook.max(l.y), l.z), h.dir(1.0, 0.0, 0.0), 0.012, 0.012, -0.006);
            }
        }
        // The gutters, on every line the panes run down to, a downpipe from each.
        for k in 0..=n {
            let c = k as f32 * w;
            // Its outer face on the house's own edge; a gutter between two spans on their line.
            let shift = if k == 0 { b.gutter_m.0 * 0.5 } else if k == n { -b.gutter_m.0 * 0.5 } else { 0.0 };
            let (p, q) = (h.at(0.0, c, 0.0), h.at(len, c, 0.0));
            let (line, from, to) = if h.ridge == Ridge::Z { (p.x, p.z, q.z) } else { (p.z, p.x, q.x) };
            let taken: Vec<(f32, f32)> = gutters.iter().filter(|g| g.0 == h.ridge && (g.1 - line).abs() < 1e-3 && (g.2 - h.eaves).abs() < 1e-3).map(|g| (g.3, g.4)).collect();
            for (s0, s1) in left_of(from, to, &taken) {
                gutters.push((h.ridge, line, h.eaves, s0, s1));
                let (s0, s1) = (s0 - from, s1 - from);
                // Shared with the greenhouse beside it, it lies on their common line.
                let shared = houses.iter().enumerate().any(|(o, g)| o != i && g.ridge == h.ridge && (g.eaves - h.eaves).abs() < 1e-3 && {
                    let m = h.at((s0 + s1) * 0.5, c, 0.0);
                    let (s, x) = g.local(m.x, m.z);
                    (0.0..=g.size().0).contains(&s) && (x.abs() < 1e-3 || (x - g.size().1).abs() < 1e-3)
                });
                let c = if shared { c } else { c + shift };
                bar(&mut frame, h.at(s0, c, h.eaves), h.at(s1, c, h.eaves), Vec3::Y, b.gutter_m.0, b.gutter_m.1, 0.0);
                let pipe = b.bar_m.0 * 1.5;
                let (ps, pc) = (s0 + b.post_m.0 + pipe, if k == n { c - b.gutter_m.0 * 0.5 - pipe } else { c + b.gutter_m.0 * 0.5 + pipe });
                if k == 0 || k == n {
                    bar(&mut frame, h.at(ps, pc, 0.0), h.at(ps, pc, h.eaves - b.gutter_m.1 * 0.5), h.dir(1.0, 0.0, 0.0), pipe, pipe, -pipe * 0.5);
                }
            }
        }
        // What stands open over the wall under each edge.
        for (from, to, gable) in [
            (h.at(0.0, 0.0, 0.0), h.at(0.0, across, 0.0), true),
            (h.at(len, 0.0, 0.0), h.at(len, across, 0.0), true),
            (h.at(0.0, 0.0, 0.0), h.at(len, 0.0, 0.0), false),
            (h.at(0.0, across, 0.0), h.at(len, across, 0.0), false),
        ] {
            close_edge(h, from, to, gable, walls, &houses[..i], &mut frame, &mut glass);
        }
        metal.push((b.frame, frame));
        panes.push((b.glass, glass));
    }
    (metal, panes)
}

/// Glaze one edge of a greenhouse from what stands under it (the tallest wall on the line, or the roof
/// of a greenhouse already drawn that meets it there) up to its own roof. An edge with no wall under
/// it is left open.
fn close_edge(h: &House, from: Vec3, to: Vec3, gable: bool, walls: &[WallLine], before: &[House], frame: &mut Mesh, glass: &mut Mesh) {
    let b = h.build;
    let total = (to - from).length();
    let u = (to - from) / total.max(1e-6);
    let along = |p: (f32, f32)| (p.0 - from.x) * u.x + (p.1 - from.z) * u.z;
    let out = Vec3::new(u.z, 0.0, -u.x);
    let off = |p: (f32, f32)| (p.0 - from.x) * out.x + (p.1 - from.z) * out.z;
    let on: Vec<&WallLine> = walls.iter().filter(|(a, c, _)| off(*a).abs() < ON_EDGE_M && off(*c).abs() < ON_EDGE_M).collect();
    let under: Vec<(f32, f32, f32)> =
        on.iter().map(|(a, c, top)| (along(*a).min(along(*c)) - ON_EDGE_M * 0.5, along(*a).max(along(*c)) + ON_EDGE_M * 0.5, *top)).collect();
    // The glass stands on the line of the longest wall under it (a wall on a plot's edge stands half
    // its thickness inside it).
    let line = on.iter().max_by(|p, q| (along(p.0) - along(p.1)).abs().total_cmp(&(along(q.0) - along(q.1)).abs())).map_or(0.0, |w| off(w.0));
    let own = |s: f32| if gable { if s <= 1e-3 || s >= total - 1e-3 { h.eaves } else { h.height(s) } } else { h.eaves };
    let foot = |s: f32| -> Option<f32> {
        let p = from + u * s;
        let wall = under.iter().filter(|(lo, hi, _)| s >= *lo && s <= *hi).map(|w| w.2).fold(f32::NEG_INFINITY, f32::max);
        let roof = before.iter().filter_map(|o| o.over(p.x, p.z)).fold(f32::NEG_INFINITY, f32::max);
        (wall > f32::NEG_INFINITY).then_some(wall.max(roof))
    };
    // Every bar's place, and where either line bends or steps between them.
    let bars = steps(total, b.pane_m.0);
    let mut cuts: Vec<(f32, bool)> = (0..=bars).map(|k| (total * k as f32 / bars as f32, true)).collect();
    if gable {
        let (n, w) = h.spans();
        cuts.extend((0..=n * 2).map(|k| (w * 0.5 * k as f32, false)));
    }
    for o in before {
        let (n, w) = o.spans();
        for k in 0..=n * 2 {
            for s in [0.0, o.size().0] {
                let p = o.at(s, w * 0.5 * k as f32, 0.0);
                if off((p.x, p.z)).abs() < 1e-3 {
                    cuts.push((along((p.x, p.z)), false));
                }
            }
        }
    }
    cuts.extend(under.iter().flat_map(|(lo, hi, _)| [(lo + ON_EDGE_M * 0.5, false), (hi - ON_EDGE_M * 0.5, false)]));
    cuts.retain(|(s, _)| (-1e-3..=total + 1e-3).contains(s));
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let up = |s: f32, y: f32| from + u * s + out * line + Vec3::Y * y;
    for pair in cuts.windows(2) {
        let (s0, s1) = (pair[0].0.max(0.0), pair[1].0.min(total));
        if s1 - s0 < 1e-3 {
            continue;
        }
        // Read just inside the piece, so a step belongs to the side it is on.
        let e = (s1 - s0) * 1e-2;
        let (Some(f0), Some(f1)) = (foot(s0 + e), foot(s1 - e)) else { continue };
        let (t0, t1) = (own(s0), own(s1));
        if (t0 - f0).max(t1 - f1) > 0.02 {
            pane(glass, [up(s0, f0.min(t0)), up(s1, f1.min(t1)), up(s1, t1), up(s0, t0)]);
        }
    }
    for &(s, is_bar) in &cuts {
        if !is_bar {
            continue;
        }
        let near = s.clamp(1e-2, total - 1e-2);
        if let Some(f) = foot(near) {
            if own(s) - f > 0.05 {
                bar(frame, up(s, f), up(s, own(s)), out, b.bar_m.0, b.bar_m.1, -b.bar_m.1 * 0.5);
            }
        }
    }
}

/// How far a sliding door hangs off the middle of its glass wall, metres: clear of the posts, on the
/// rail `wall` draws over it. On the wall's left as you walk from its `a` to its `b`.
pub const DOOR_OFF_M: f32 = 0.09;
/// How much wider and taller than its opening a sliding door's leaf is, metres: it hangs in front of
/// the opening, not in it, so it has to lap over the edges.
pub const DOOR_LAP_M: f32 = 0.06;

/// An opening of a glass wall: where it starts along the wall, its width, its sill and head over the
/// wall's foot. Only one that starts at the floor (a door) cuts the low wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    pub at: f32,
    pub width: f32,
    pub sill: f32,
    pub head: f32,
    /// Shut by a leaf that slides along the wall towards its `b` end, hung from a rail.
    pub slides: bool,
}

impl Gap {
    fn span(&self) -> (f32, f32) {
        (self.at, self.at + self.width)
    }
}

/// One glass wall of a greenhouse from `a` to `b`, its foot at `foot` and its top at `top`: (the metal,
/// the low wall, the panes). The low wall is `thick`; `gaps` are its openings.
pub fn wall(b: &Build, a: (f32, f32), c: (f32, f32), foot: f32, top: f32, thick: f32, gaps: &[Gap]) -> (Mesh, Mesh, Mesh) {
    let (mut frame, mut low, mut glass): (Mesh, Mesh, Mesh) = Default::default();
    let (a, c) = (Vec3::new(a.0, 0.0, a.1), Vec3::new(c.0, 0.0, c.1));
    let len = (c - a).length();
    if len < 1e-3 {
        return (frame, low, glass);
    }
    let u = (c - a) / len;
    let out = Vec3::new(u.z, 0.0, -u.x);
    let at = |s: f32, y: f32| a + u * s + Vec3::Y * (foot + y);
    let high = top - foot;
    let sill = b.low_wall.1.min(high);
    let doors: Vec<(f32, f32)> = gaps.iter().filter(|g| g.sill < sill).map(Gap::span).collect();
    for (s0, s1) in left_of(0.0, len, &doors) {
        bar(&mut low, at(s0, sill), at(s1, sill), Vec3::Y, thick, sill, 0.0);
        bar(&mut frame, at(s0, sill), at(s1, sill), Vec3::Y, b.post_m.1, b.bar_m.0, -b.bar_m.0);
    }
    // Over the low wall: the panes between the openings, and over each opening.
    let holes: Vec<(f32, f32)> = gaps.iter().map(Gap::span).collect();
    let sheet = |glass: &mut Mesh, s0: f32, s1: f32, y0: f32, y1: f32| {
        if s1 - s0 > 1e-3 && y1 - y0 > 1e-3 {
            pane(glass, [at(s0, y0), at(s1, y0), at(s1, y1), at(s0, y1)]);
        }
    };
    for (s0, s1) in left_of(0.0, len, &holes) {
        sheet(&mut glass, s0, s1, sill, high);
    }
    for g in gaps {
        let (s0, s1) = g.span();
        sheet(&mut glass, s0, s1, g.head, high);
        if g.sill > sill {
            sheet(&mut glass, s0, s1, sill, g.sill);
        }
    }
    // The bars and posts, broken at the openings; a post each side of an opening and a rail over it.
    let bars = steps(len, b.pane_m.0);
    let every = (bars / steps(len, b.bay_m)).max(1);
    let mut upright = |s: f32, y0: f32, post: bool| {
        let (face, deep) = if post { b.post_m } else { b.bar_m };
        bar(&mut frame, at(s, y0), at(s, high), out, face, deep, -deep * 0.5);
    };
    for k in 0..=bars {
        let s = len * k as f32 / bars as f32;
        let gap = gaps.iter().find(|g| s > g.at - 0.02 && s < g.at + g.width + 0.02);
        upright(s, gap.map_or(sill, |g| g.head), k % every == 0 || k == bars);
    }
    for g in gaps {
        let from = if g.sill < sill { 0.0 } else { sill };
        upright(g.at, from, true);
        upright(g.at + g.width, from, true);
    }
    for g in gaps {
        let (s0, s1) = g.span();
        bar(&mut frame, at(s0, g.head), at(s1, g.head), Vec3::Y, b.post_m.1, b.bar_m.0, -b.bar_m.0);
        if g.slides {
            // The rail its leaf hangs from, as far as the leaf goes.
            let y = g.head + DOOR_LAP_M + 0.05;
            let off = out * -DOOR_OFF_M;
            bar(&mut frame, at(s0, y) + off, at((s1 + g.width).min(len), y) + off, Vec3::Y, 0.06, 0.05, 0.0);
        }
    }
    let courses = rows(high - sill, b.pane_m.1);
    for r in 1..courses {
        let y = sill + (high - sill) * r as f32 / courses as f32;
        let cut: Vec<(f32, f32)> = gaps.iter().filter(|g| y < g.head && y > g.sill).map(Gap::span).collect();
        for (s0, s1) in left_of(0.0, len, &cut) {
            bar(&mut frame, at(s0, y), at(s1, y), Vec3::Y, b.bar_m.1 * 0.75, b.bar_m.0, -b.bar_m.0 * 0.5);
        }
    }
    bar(&mut frame, at(0.0, high), at(len, high), Vec3::Y, b.post_m.1, b.bar_m.0 * 1.5, 0.0);
    (frame, low, glass)
}

#[cfg(test)]
#[path = "greenhouse_tests.rs"]
mod tests;
