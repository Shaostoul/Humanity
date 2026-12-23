//! A HOME STANDING ON EVERY PLOT (the ship generator's rung 3c, 2026-12-22;
//! docs/design/ship-generator.md section 9): the geometry of the homes past the dozen drawn as
//! themselves, and which of them are near enough to stand up. Past that reach a plot is its picture
//! from above (`plot_bake`, `plot_floor`), which also lies under every home that stands.
//!
//! WHY. The operator, 2026-12-22: "Right now a lot of the lots are empty, how difficult would it be to
//! clone to all the other plots with a bit of variation so it's not all exactly the same? They just
//! kind of look like cement slabs for houses." A picture lying on the floor has no walls: from the
//! street it is a stripe, and nearer than the pictures begin there was bare grass.
//!
//! ONE MESH, MANY HOMES. Each design's own shell (`HomeStructure::bake_shell`, what the near
//! neighbours are drawn from) is made once into a few pieces, one a colour or glass (`pieces`), and
//! each piece is drawn at every cell that shows it, from a list of 48-byte placements
//! (src/renderer/copies.rs). Three details (`Detail`): WHOLE, as the near homes are drawn; SHUT, its
//! glass drawn solid and its glass roofs without their bars; and PLAIN, its walls without openings
//! too, for homes a few hundred metres off, where a window is a pixel or two.
//!
//! WHY GLASS IS SHUT so near. A street of greenhouses is looked at through one another: from Main Street
//! some fifty panes lay over each pixel, each worked out and blended, 5.7 ms of an RTX 4070's frame
//! (measured 2026-12-22). A solid pane hides what is behind it, and that costs nothing. Its colour
//! is what the glass and the lit rooms behind it made together (`shut`), the bars' share in it
//! (`with_bars`), and the picture under the home shows the same roof.
//!
//! ON A CURVED FLOOR. A home is drawn flat and the ring's floor is not: across a plot's 55 m it
//! rises 17 cm at the edges (r - sqrt(r^2 - 27.5^2) at 2,286 m). So each piece is bent to the ring
//! once, as it is made (`stand`), long triangles split first so that a fence follows the floor, and
//! every home then meets the ground all the way round.
//!
//! THE ODD ROWS face the street on their other side, so their design is turned over along the axis
//! (`plot_floor`, `Spot::along`). A mirrored mesh's triangles wind the other way, so the turned design
//! is a second mesh with its winding put right, not a scale of -1 in the shader, which would show
//! every wall from the inside.
//!
//! Everything here is plain numbers, made on the worker that bakes the pictures and checked by tests
//! on a machine with no graphics card. The walked homes and what a body meets are untouched: a copy
//! is only seen.

use glam::{DVec3, Vec3};
use humanity_core::det_math;
use humanity_core::vertex::Vertex;

use crate::home_structure::{glass_roof_glazing, glass_slab_face_alpha, HomeStructure, GLASS_ROOF_RGBA};
use crate::plot_bake::{Lamp, Walls};
use crate::plot_floor::PlotFloor;
use crate::ship_gen::sizing::RingGrid;
use crate::ship_gen::GenRules;

/// The longest a triangle may run round the floor before it is split, metres: a straight 12 m lies
/// 8 mm over the floor's curve in its middle.
const LONGEST_M: f32 = 12.0;

/// The share of a reach over which one drawing dissolves into the next.
const DISSOLVE: f64 = 0.1;

/// How a piece is drawn. The engine gives each the material the near homes' same part has.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Skin {
    /// A wall, a floor or an opaque roof: one linear colour.
    Solid([f32; 3]),
    /// A glass wall: its colour and how much of the view it stops.
    GlassWall([f32; 4]),
    /// A glass roof, or a glass slab over a room: its colour and how much of the view a face stops.
    GlassRoof([f32; 4]),
    /// The bars a glass roof lies on.
    RoofBars,
}

impl Skin {
    /// Whether what is behind it shows through.
    pub fn see_through(&self) -> bool {
        matches!(self, Skin::GlassWall(c) | Skin::GlassRoof(c) if c[3] < SOLID)
    }
}

/// A colour this near whole stops all of the view.
const SOLID: f32 = 0.999;

/// One mesh of a design.
#[derive(Debug, Clone)]
pub struct Piece {
    pub skin: Skin,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

/// How much of a design is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Detail {
    /// As the near homes are drawn.
    Whole,
    /// Its glass solid, its roofs' bars in the glass's colour.
    Shut,
    /// And its walls without doors or windows.
    Plain,
}

impl Detail {
    pub const ALL: [Detail; 3] = [Detail::Whole, Detail::Shut, Detail::Plain];
}

/// How much of the light on a floor under glass comes back out through a wall of it by day: the rooms'
/// own walls, which face sideways, are far darker than their floors.
const ROOM_SHARE: f32 = 0.35;
/// How far a shut glass wall leans to the light overhead, as what shows through it is lit from there.
const ROOM_LEAN: f32 = 0.3;

/// How far in from a glass wall the floor is looked at for the light its room shows at night, metres.
const ROOM_IN_M: f32 = 1.5;

/// Glass drawn solid: its colour over the rooms behind it (`behind`, linear), as the pictures blend it.
fn shut(glass: [f32; 4], behind: [f32; 3]) -> [f32; 4] {
    let a = glass[3];
    let c = [0, 1, 2].map(|k| glass[k] * a + behind[k] * (1.0 - a));
    [c[0], c[1], c[2], 1.0]
}

/// A face lying this near the ground is the plot's own floor plate, metres: the picture under the home
/// shows what is there (grass, paths, crops), so it is left out.
const GROUND_M: f32 = 0.06;

/// `piece` without the faces that pass `drop` (their corners).
pub fn without(mut piece: Piece, drop: impl Fn([&Vertex; 3]) -> bool) -> Piece {
    let v = &piece.vertices;
    piece.indices = piece.indices.chunks_exact(3).filter(|t| !drop([&v[t[0] as usize], &v[t[1] as usize], &v[t[2] as usize]])).flatten().copied().collect();
    piece
}

/// The pieces of `body`, in its own metres (its min corner at the origin), one a skin.
pub fn pieces(body: &HomeStructure, detail: Detail) -> Vec<Piece> {
    let plain;
    let body = match detail {
        Detail::Whole | Detail::Shut => body,
        Detail::Plain => {
            let mut b = body.clone();
            for w in &mut b.walls {
                w.openings.clear();
                w.layers.clear();
            }
            plain = b;
            &plain
        }
    };
    let shell = body.bake_shell(&[], true);
    let mut out: Vec<Piece> = Vec::new();
    let mut add = |skin: Skin, (v, i): (Vec<Vertex>, Vec<u32>)| {
        if i.is_empty() {
            return;
        }
        match out.iter_mut().find(|p| p.skin == skin) {
            Some(p) => {
                let base = p.vertices.len() as u32;
                p.vertices.extend(v);
                p.indices.extend(i.iter().map(|k| k + base));
            }
            None => out.push(Piece { skin, vertices: v, indices: i }),
        }
    };
    let solid = detail != Detail::Whole;
    let floor = floor_colour(&shell.opaque);
    // The glass drawn solid, and in its texture coordinates how much of a lamp's light in the rooms
    // behind it comes out, over its own colour (`lit`).
    let solid_glass = |glass: [f32; 4], share: f32, (mut v, i): (Vec<Vertex>, Vec<u32>)| {
        let colour = shut(glass, floor.map(|c| c * share));
        let through = [0, 2].map(|k| floor[k] * (1.0 - glass[3]) / colour[k].max(1e-3));
        for v in &mut v {
            v.uv = through;
            if v.normal[1].abs() < 0.5 {
                v.normal = (Vec3::from(v.normal) + Vec3::Y * ROOM_LEAN).normalize_or(Vec3::Y).to_array();
            }
        }
        (colour, (v, i))
    };
    for (v, i, rgb) in shell.opaque {
        add(Skin::Solid(rgb), (v, i));
    }
    for (v, i, rgba) in shell.glass_walls {
        if solid {
            let (colour, mesh) = solid_glass(rgba, ROOM_SHARE, (v, i));
            add(Skin::GlassWall(colour), mesh);
        } else {
            add(Skin::GlassWall(rgba), (v, i));
        }
    }
    let [r, g, b, _] = GLASS_ROOF_RGBA;
    if solid {
        // A slab is looked through both its faces, which together stop what one roof pane does.
        let (colour, mesh) = solid_glass(GLASS_ROOF_RGBA, 1.0, shell.glass_slabs);
        add(Skin::GlassRoof(colour), mesh);
        let barred = with_bars(GLASS_ROOF_RGBA, seen_from_above(&shell.glass_roof_frame) / seen_from_above(&shell.glass_roof).max(1e-3));
        let (colour, mesh) = solid_glass(barred, 1.0, shell.glass_roof);
        add(Skin::GlassRoof(colour), mesh);
    } else {
        add(Skin::GlassRoof([r, g, b, glass_slab_face_alpha()]), shell.glass_slabs);
        add(Skin::GlassRoof(GLASS_ROOF_RGBA), shell.glass_roof);
        add(Skin::RoofBars, shell.glass_roof_frame);
    }
    let on_ground = |t: [&Vertex; 3]| t.iter().all(|v| v.position[1].abs() < GROUND_M);
    out.into_iter().map(|p| without(p, on_ground)).filter(|p| !p.indices.is_empty()).collect()
}

/// `piece` lit by the home's own `lamps` (rung 3d): each corner of a solid face takes what they send it past
/// `walls`, red and blue, in its texture coordinates, which a plain colour has no use for. The shader
/// makes the green of the two, as every lamp here is some white (`LAMP_GREEN`,
/// assets/shaders/pbr/90-fragment-main.wgsl). By night a far home's rooms then show lit through its
/// windows and its glass.
///
/// SOLID GLASS shows the light on the floor behind it, straight under a roof and `ROOM_IN_M` in from a
/// wall, times how much of it comes out (`pieces` left that in the same place).
pub fn lit(mut piece: Piece, lamps: &[Lamp], walls: &Walls) -> Piece {
    if piece.skin.see_through() {
        return piece;
    }
    let glass = matches!(piece.skin, Skin::GlassWall(_) | Skin::GlassRoof(_));
    let mut sum = vec![([0.0f32; 2], 0.0f32); piece.vertices.len()];
    for t in piece.indices.chunks_exact(3) {
        let p = [0, 1, 2].map(|k| Vec3::from(piece.vertices[t[k] as usize].position));
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        for (&k, p) in t.iter().zip(p) {
            let n = Vec3::from(piece.vertices[k as usize].normal);
            // Just off the face, and in from its corner, which another wall stands on.
            for q in [p.lerp(mid, 0.25), mid] {
                let l = if glass {
                    // In along the ground: `pieces` leaned a wall's normal up, and a roof's has no way in.
                    let into = Vec3::new(n.x, 0.0, n.z) * if n.y.abs() > 0.5 { 0.0 } else { -ROOM_IN_M };
                    walls.light(lamps, Vec3::new(q.x, 0.05, q.z) + into, Vec3::Y)
                } else {
                    walls.light(lamps, q + n * 0.1, n)
                };
                let s = &mut sum[k as usize];
                *s = ([s.0[0] + l[0], s.0[1] + l[2]], s.1 + 1.0);
            }
        }
    }
    for (v, (l, n)) in piece.vertices.iter_mut().zip(sum) {
        let l = l.map(|c| c / n.max(1.0));
        v.uv = if glass { [l[0] * v.uv[0], l[1] * v.uv[1]] } else { l };
    }
    piece
}

/// The colour of the floors at ground level, which is what a glass roof shows from above: the mean of the
/// faces there that look up, by their area, linear.
fn floor_colour(opaque: &[(Vec<Vertex>, Vec<u32>, [f32; 3])]) -> [f32; 3] {
    let (mut sum, mut whole) = ([0.0f32; 3], 0.0);
    for (v, i, rgb) in opaque {
        let low = Piece { skin: Skin::Solid(*rgb), vertices: v.clone(), indices: i.clone() };
        let low = without(low, |t| t.iter().any(|v| v.position[1].abs() >= GROUND_M));
        let area = seen_from_above(&(low.vertices, low.indices));
        (0..3).for_each(|k| sum[k] += rgb[k] * area);
        whole += area;
    }
    if whole > 0.0 { sum.map(|c| c / whole) } else { [0.4; 3] }
}

/// How much ground the faces of a mesh that look up cover, square metres.
fn seen_from_above((vertices, indices): &(Vec<Vertex>, Vec<u32>)) -> f32 {
    let at = |k: u32| Vec3::from(vertices[k as usize].position);
    indices
        .chunks_exact(3)
        .filter(|t| vertices[t[0] as usize].normal[1] > 0.1)
        .map(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).y.abs() / 2.0)
        .sum()
}

/// Glass of colour `pane` whose bars, drawn no more, cover `share` of it: the colour and the share of
/// the view stopped that the two made together.
fn with_bars(pane: [f32; 4], share: f32) -> [f32; 4] {
    let share = share.clamp(0.0, 1.0);
    let bar = HomeStructure::material_color(glass_roof_glazing().map_or(5, |g| g.bar_material));
    let glass = pane[3] * (1.0 - share);
    let stops = glass + share;
    let rgb = [0, 1, 2].map(|k| if stops > 0.0 { (pane[k] * glass + bar[k] * share) / stops } else { pane[k] });
    [rgb[0], rgb[1], rgb[2], stops]
}

/// The ground a design stands on: its plot, and the floor's radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Site {
    pub along_m: f32,
    pub around_m: f32,
    pub radius_m: f64,
}

impl Site {
    /// `piece` as it stands on this ground, `turned` over for an odd row: x along the ship's axis
    /// from the cell's fore edge, y up and z round the ring from the middle of the cell's floor, bent
    /// to the floor's curve.
    pub fn stand(&self, piece: &Piece, turned: bool) -> Piece {
        let mut out = Piece { skin: piece.skin, vertices: Vec::with_capacity(piece.vertices.len()), indices: Vec::with_capacity(piece.indices.len()) };
        out.vertices.extend(piece.vertices.iter().map(|v| self.place(v, turned)));
        for t in piece.indices.chunks_exact(3) {
            let corners = [t[0], t[1], t[2]];
            let mut todo = vec![(corners.map(|k| piece.vertices[k as usize]), Some(corners))];
            while let Some((tri, kept)) = todo.pop() {
                let round = |a: usize| (tri[a].position[2] - tri[(a + 1) % 3].position[2]).abs();
                let a = (0..3).max_by(|&i, &j| round(i).total_cmp(&round(j))).unwrap_or(0);
                if round(a) > LONGEST_M {
                    let (b, c) = ((a + 1) % 3, (a + 2) % 3);
                    let m = middle(&tri[a], &tri[b]);
                    todo.push(([tri[a], m, tri[c]], None));
                    todo.push(([m, tri[b], tri[c]], None));
                    continue;
                }
                let mut k = kept.unwrap_or_else(|| {
                    let first = out.vertices.len() as u32;
                    out.vertices.extend(tri.iter().map(|v| self.place(v, turned)));
                    [first, first + 1, first + 2]
                });
                if turned {
                    k.swap(1, 2);
                }
                out.indices.extend(k);
            }
        }
        out
    }

    /// One vertex of the design where it stands: turned over along the axis for an odd row, then moved
    /// round the floor.
    fn place(&self, v: &Vertex, turned: bool) -> Vertex {
        let [x, y, z] = v.position;
        let [nx, ny, nz] = v.normal;
        let (x, nx) = if turned { (self.along_m - x, -nx) } else { (x, nx) };
        let (at, up, round) = self.on_floor(f64::from(z), f64::from(y));
        let n = (up * f64::from(ny) + round * f64::from(nz)).as_vec3() + Vec3::X * nx;
        Vertex { position: [x, at.y as f32, at.z as f32], normal: n.to_array(), uv: v.uv }
    }

    /// Where the spot `z` metres round the design and `y` over its floor stands from the middle of the
    /// cell's floor (x 0), with its up and its way round the ring.
    pub fn on_floor(&self, z: f64, y: f64) -> (DVec3, DVec3, DVec3) {
        let (s, c) = det_math::sin_cos((z - f64::from(self.around_m) / 2.0) / self.radius_m);
        let r = self.radius_m - y;
        (DVec3::new(0.0, self.radius_m - r * c, r * s), DVec3::new(0.0, c, -s), DVec3::new(0.0, s, c))
    }
}

/// The vertex halfway between two.
fn middle(a: &Vertex, b: &Vertex) -> Vertex {
    let mid = |p: f32, q: f32| (p + q) / 2.0;
    let n = (Vec3::from(a.normal) + Vec3::from(b.normal)).normalize_or(Vec3::from(a.normal));
    Vertex {
        position: [0, 1, 2].map(|k| mid(a.position[k], b.position[k])),
        normal: n.to_array(),
        uv: [0, 1].map(|k| mid(a.uv[k], b.uv[k])),
    }
}

/// How far from the eye homes stand, metres (data/ship/drums.ron's `far_plots`): with glass to see
/// through to the first, with their doors and windows to the second, plain to the third.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    pub glass_m: f64,
    pub whole_m: f64,
    pub plain_m: f64,
    /// How far its garden's trees stand, each its picture turned to the eye.
    pub trees_m: f64,
}

impl Reach {
    /// What stands at a cell `d` metres from the eye, each with its dissolve (`RenderObject::fade`: 0
    /// drawn whole; over 0 the share of its pixels drawn; under 0 the share left out, the same pixels
    /// the one rising over it takes).
    pub fn shown(&self, d: f64) -> [Option<(Detail, f32)>; 2] {
        let reaches = [self.glass_m, self.whole_m, self.plain_m];
        let Some(n) = reaches.iter().position(|&r| through(d, r) < 1.0) else { return [None, None] };
        let t = through(d, reaches[n]);
        match Detail::ALL.get(n + 1) {
            _ if t <= 0.0 => [Some((Detail::ALL[n], 0.0)), None],
            Some(&next) => [Some((Detail::ALL[n], -t)), Some((next, t))],
            None => [Some((Detail::ALL[n], 1.0 - t)), None],
        }
    }

    /// The trees' dissolve at a cell `d` metres from the eye, as `shown`'s; None past their reach.
    pub fn trees(&self, d: f64) -> Option<f32> {
        fading(through(d, self.trees_m))
    }
}

/// How far through the last tenth of a reach something `d` metres off is: 0 or less before it, 1 and
/// more past the reach.
fn through(d: f64, reach: f64) -> f32 {
    ((d / reach.max(1e-6) - (1.0 - DISSOLVE)) / DISSOLVE) as f32
}

/// The dissolve of what goes at the end of its reach, `t` through its last tenth.
fn fading(t: f32) -> Option<f32> {
    (t < 1.0).then(|| if t > 0.0 { 1.0 - t } else { 0.0 })
}

/// One home that stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stood {
    /// Its picture's number (`plot_floor::Picture`), which says its design and its garden.
    pub picture: usize,
    pub turned: bool,
    /// The number its picture's tone is made from (`PlotFloor::at`).
    pub tone: u8,
    /// The middle of its floor round the ring at its fore edge, in the ring's frame: x along the ship as
    /// the plan has it, y and z from the axis.
    pub foot: DVec3,
    /// The middle of its floor both ways, in the same frame.
    pub middle: DVec3,
    /// How far round the ring it stands from the floor's lowest point, radians: its turn about the axis.
    pub angle: f64,
    /// How far its middle is from the eye, metres.
    pub from_eye_m: f64,
}

/// Where a ring's cells are and what each shows, for choosing the ones that stand (`near`).
#[derive(Debug, Clone, Default)]
pub struct Cells {
    /// Each row's fore edge along the ship, in the plan's metres.
    rows: Vec<f64>,
    /// Each column's middle: how far round, and that angle's sine and cosine.
    cols: Vec<(f64, f64, f64)>,
    /// A cell's (picture, tone), row by row; None for bare ground and for a home drawn as itself.
    what: Vec<Option<(usize, u8)>>,
    radius_m: f64,
    along_m: f64,
}

impl Cells {
    /// The cells of the ring standing from `ring_x0`, showing what `floor` deals them.
    pub fn new(grid: &RingGrid, rules: &GenRules, ring_x0: f64, floor: &PlotFloor) -> Self {
        let g = &rules.grid;
        let col = |c: u64| {
            let a = (grid.cell_s(c) + g.cell_around_m / 2.0) / grid.radius_m;
            let (s, k) = det_math::sin_cos(a);
            (a, s, k)
        };
        Cells {
            rows: (0..grid.rows).map(|r| ring_x0 + grid.row_x(rules, r)).collect(),
            cols: (0..grid.cells_around).map(col).collect(),
            what: (0..grid.rows).flat_map(|r| (0..grid.cells_around).map(move |c| (r, c))).map(|(r, c)| floor.at(r, c)).collect(),
            radius_m: grid.radius_m,
            along_m: g.cell_along_m,
        }
    }

    /// Every home within `reach_m` of `eye` (the ring's frame, as `Stood::foot`), in the table's order.
    pub fn near(&self, eye: DVec3, reach_m: f64, mut take: impl FnMut(Stood)) {
        for (c, &(angle, s, k)) in self.cols.iter().enumerate() {
            let (y, z) = (-self.radius_m * k, self.radius_m * s);
            let across = (y - eye.y) * (y - eye.y) + (z - eye.z) * (z - eye.z);
            if across > reach_m * reach_m {
                continue;
            }
            for (r, &x) in self.rows.iter().enumerate() {
                let along = x + self.along_m / 2.0 - eye.x;
                let d2 = across + along * along;
                if d2 > reach_m * reach_m {
                    continue;
                }
                let Some((picture, tone)) = self.what[r * self.cols.len() + c] else { continue };
                take(Stood { picture, turned: r % 2 == 1, tone, foot: DVec3::new(x, y, z), middle: DVec3::new(x + self.along_m / 2.0, y, z), angle, from_eye_m: d2.sqrt() });
            }
        }
    }
}

/// How a cell's own number changes its colours, so neighbours differ: lighter or darker, warmer or
/// cooler. LOCKSTEP with `ship_homes` in assets/shaders/pbr/90-fragment-main.wgsl, which tones the
/// picture under the home by the same number.
pub fn tint(tone: u8) -> [f32; 3] {
    let tone = f32::from(tone);
    let warm = (tone * 0.618_034).fract() - 0.5;
    let light = 1.0 + 0.24 * (tone / 255.0 - 0.5);
    [light * (1.0 + 0.10 * warm), light, light * (1.0 - 0.10 * warm)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drums::Drums;
    use crate::gardens::GardenPlan;
    use crate::home_variety::Recipe;
    use crate::plot_floor::{Deal, Picture};
    use crate::ring_plots::{cell_designs, PLOT_KIND};
    use crate::ship_gen::{generate, GenData, ShipPlan};
    use crate::ship_structure::HomeDesign;
    use std::collections::BTreeSet;

    fn data_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The steel ship's first ring, with every cell dealt a home (none drawn as itself).
    /// A ROOM'S LAMP LIGHTS ITS OWN WALLS (2026-12-22): under a solid ceiling, which the light from above
    /// never passes, the faces that look at the lamp carry its red and blue; the same wall's other
    /// face, and a wall past it, stay dark; and glass keeps its own coordinates.
    #[test]
    fn plot_copies_a_rooms_lamp_lights_its_own_walls() {
        let face = |a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3], n: [f32; 3]| ([a, b, c, d].map(|position| Vertex { position, normal: n, uv: [9.0, 9.0] }), n);
        let mut piece = Piece { skin: Skin::Solid([0.5; 3]), vertices: Vec::new(), indices: Vec::new() };
        let mut add = |(v, _): ([Vertex; 4], [f32; 3])| {
            let first = piece.vertices.len() as u32;
            piece.vertices.extend(v);
            piece.indices.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
        };
        // A wall 0.2 m thick at x 12: its near face, its far face and its top; a ceiling over the room;
        // and a wall 2 m past it that faces the lamp too.
        let wall = |x: f32, n: f32| face([x, 0.0, 10.0], [x, 3.0, 10.0], [x, 3.0, 16.0], [x, 0.0, 16.0], [n, 0.0, 0.0]);
        add(wall(12.0, -1.0));
        add(wall(12.2, 1.0));
        add(face([12.0, 3.0, 10.0], [12.2, 3.0, 10.0], [12.2, 3.0, 16.0], [12.0, 3.0, 16.0], [0.0, 1.0, 0.0]));
        add(face([6.0, 3.0, 10.0], [12.0, 3.0, 10.0], [12.0, 3.0, 16.0], [6.0, 3.0, 16.0], [0.0, 1.0, 0.0]));
        add(wall(14.0, -1.0));
        let ground = crate::plot_bake::Ground { along_m: 34.0, around_m: 55.0 };
        let sheet = crate::plot_bake::Sheet { vertices: &piece.vertices, indices: &piece.indices, paint: crate::plot_bake::Paint::Flat { rgb: [0.5; 3], rough: 0.9 }, at: Vec3::ZERO };
        let walls = Walls::of(&[sheet], ground, 512);
        let at = Vec3::new(10.0, 2.4, 13.0);
        let lamp = Lamp { from: at, to: at, colour: [1.0, 0.85, 0.6], strength: 9.0, reach_m: 7.0, cone: None };
        let done = lit(piece.clone(), &[lamp], &walls);
        let of = |n: usize| done.vertices[n * 4].uv;
        assert!(of(0)[0] > 0.05 && (of(0)[1] / of(0)[0] - 0.6).abs() < 1e-3, "the room's own wall: {:?}", of(0));
        assert_eq!((of(1), of(4)), ([0.0; 2], [0.0; 2]), "its far face, and the wall past it");
        let glass = lit(Piece { skin: Skin::GlassWall([0.5; 4]), ..piece }, &[lamp], &walls);
        assert_eq!(glass.vertices[0].uv, [9.0, 9.0]);
        // Drawn solid, a pane that looks out (toward -x) of the lamp's room at x 7 shows the light on its
        // floor times what comes out of it; one past the room's wall shows none.
        let pane = |x: f32| {
            let (v, _) = face([x, 0.0, 11.0], [x, 3.0, 11.0], [x, 3.0, 15.0], [x, 0.0, 15.0], [-0.9578, 0.2873, 0.0]);
            let v = v.map(|v| Vertex { uv: [0.5, 0.25], ..v });
            lit(Piece { skin: Skin::GlassWall([0.5, 0.5, 0.5, 1.0]), vertices: v.to_vec(), indices: vec![0, 1, 2, 0, 2, 3] }, &[lamp], &walls).vertices[0].uv
        };
        let (near, past) = (pane(7.0), pane(12.4));
        assert!(near[0] > 0.02 && (near[1] / near[0] - 0.3).abs() < 1e-3, "the lamp's room through its glass: {near:?}");
        assert_eq!(past, [0.0; 2], "a dark room's");
    }

    fn ring() -> (GenData, ShipPlan, PlotFloor, Vec<Picture>) {
        let dir = data_dir();
        let d = GenData::load(&dir).expect("the generator's data loads");
        let drums = Drums::load(&dir).expect("drums.ron loads");
        let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = generate(&drums.world_ship, order, &d.rules, &d.bow);
        let mut pictures = Vec::new();
        let paving = crate::ship_looks::ShipLooks::load(&dir).expect("looks.ron").of("paving").clone();
        let floor = {
            let ring = &plan.rings[0];
            let deal = Deal {
                rules: &d.rules,
                ship: &plan.order_id,
                ring: &ring.id,
                designs: &cell_designs(&d.rules),
                drawn: &BTreeSet::new(),
                recipe: &|k| Recipe::load(&dir, k),
                plan: &|k| GardenPlan::for_design(&dir, k).map(|(id, _)| id),
                far: drums.far_plots,
                paving: &paving,
            };
            PlotFloor::new(&ring.grid, ring.x0, &deal, &mut pictures)
        };
        (d, plan, floor, pictures)
    }

    fn site(d: &GenData, plan: &ShipPlan) -> Site {
        Site { along_m: d.rules.grid.cell_along_m as f32, around_m: d.rules.grid.cell_around_m as f32, radius_m: plan.rings[0].grid.radius_m }
    }

    /// A HOME MEETS THE GROUND ALL THE WAY ROUND, AND IS NOT INSIDE OUT (2026-12-22): every piece of
    /// every design the ring shows, both details, plain and turned over: a spot's height over the
    /// curved floor is the height it was drawn at; no straight edge leaves the curve by more than a
    /// centimetre; and each triangle still faces the way its corners' normals do.
    #[test]
    fn plot_copies_stand_on_the_curved_floor_right_side_out() {
        let (d, plan, _, pictures) = ring();
        let site = site(&d, &plan);
        let kinds: BTreeSet<&str> = pictures.iter().map(|(k, _)| k.as_str()).collect();
        assert!(kinds.contains(PLOT_KIND));
        for kind in kinds {
            let design = HomeDesign::built_in_ref(kind).unwrap_or_else(|| panic!("no design {kind}"));
            for detail in Detail::ALL {
                let made = pieces(&design.body, detail);
                assert_eq!(made.iter().any(|p| p.skin.see_through()), detail == Detail::Whole && made.iter().any(|p| matches!(p.skin, Skin::GlassWall(_) | Skin::GlassRoof(_))), "{kind} {detail:?}: only a whole home's glass shows what is behind it");
                let triangles: usize = made.iter().map(|p| p.indices.len() / 3).sum();
                eprintln!("{kind} {detail:?}: {triangles} triangles in {} pieces", made.len());
                assert!(!made.is_empty(), "{kind} {detail:?} has nothing to draw");
                // Nothing lies on the ground over the picture there (seen in the shell's floor plate).
                let plates: f32 = made.iter().map(|p| seen_from_above(&(p.vertices.clone(), p.indices.clone()))).sum();
                let low = made.iter().flat_map(|p| p.indices.iter().map(|&k| &p.vertices[k as usize])).filter(|v| v.position[1] < GROUND_M && v.normal[1] > 0.9).count();
                eprintln!("{kind} {detail:?}: {plates:.0} m2 of faces looking up");
                assert_eq!(low, 0, "{kind} {detail:?}: a floor lies over the picture");
                for (p, turned) in made.iter().flat_map(|p| [(p, false), (p, true)]) {
                    let s = site.stand(p, turned);
                    let height = |v: &Vertex| site.radius_m - (site.radius_m - f64::from(v.position[1])).hypot(f64::from(v.position[2]));
                    for (v, was) in s.vertices.iter().zip(&p.vertices) {
                        assert!((height(v) - f64::from(was.position[1])).abs() < 2e-3, "{kind} {:?}: {} m up, drawn at {}", p.skin, height(v), was.position[1]);
                    }
                    let mut inside_out = 0;
                    for t in s.indices.chunks_exact(3) {
                        let v = [t[0], t[1], t[2]].map(|k| &s.vertices[k as usize]);
                        let at = v.map(|v| Vec3::from(v.position));
                        assert!((at[0].z - at[1].z).abs().max((at[1].z - at[2].z).abs()).max((at[2].z - at[0].z).abs()) < LONGEST_M + 0.1);
                        let face = (at[1] - at[0]).cross(at[2] - at[0]);
                        let normal: Vec3 = v.iter().map(|v| Vec3::from(v.normal)).sum();
                        inside_out += usize::from(face.dot(normal) < 0.0);
                    }
                    let was = p.indices.chunks_exact(3).filter(|t| {
                        let v = [t[0], t[1], t[2]].map(|k| &p.vertices[k as usize]);
                        let at = v.map(|v| Vec3::from(v.position));
                        (at[1] - at[0]).cross(at[2] - at[0]).dot(v.iter().map(|v| Vec3::from(v.normal)).sum()) < 0.0
                    });
                    // A triangle the design itself winds against its normals keeps doing so: none is added.
                    assert_eq!(inside_out > 0, was.count() > 0, "{kind} {:?} turned {turned}: {inside_out} triangles inside out", p.skin);
                }
            }
        }
    }

    /// A GLASS ROOF IS AS LIGHT WITHOUT ITS BARS (2026-12-22): the light a pane and its bars send back
    /// and the share of what is under them they let through are the same drawn apart or as one pane.
    #[test]
    fn plot_copies_glass_keeps_its_bars_lightness() {
        // Drawn solid it is what the pane and the floor behind it made together.
        for (glass, behind, want) in [([0.5, 0.7, 0.9, 0.25], [0.8, 0.4, 0.0], [0.725, 0.475, 0.225, 1.0]), ([0.1, 0.2, 0.3, 1.0], [0.9; 3], [0.1, 0.2, 0.3, 1.0])] {
            assert!(shut(glass, behind).iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-5), "{:?}", shut(glass, behind));
        }
        let bar = HomeStructure::material_color(glass_roof_glazing().map_or(5, |g| g.bar_material));
        for share in [0.0f32, 0.05, 0.3, 1.0] {
            let one = with_bars(GLASS_ROOF_RGBA, share);
            for (k, &under) in [0.0f32, 0.2, 1.0].iter().enumerate() {
                let pane = GLASS_ROOF_RGBA[k] * GLASS_ROOF_RGBA[3] + under * (1.0 - GLASS_ROOF_RGBA[3]);
                let apart = bar[k] * share + pane * (1.0 - share);
                let together = one[k] * one[3] + under * (1.0 - one[3]);
                assert!((apart - together).abs() < 1e-5, "{share} of it bars: {apart} apart, {together} as one");
            }
        }
        let flat = |half: f32| {
            let v = |x: f32, z: f32| Vertex { position: [x, 5.0, z], normal: [0.0, 1.0, 0.0], uv: [0.0; 2] };
            (vec![v(-half, -half), v(half, -half), v(half, half), v(-half, half)], vec![0, 2, 1, 0, 3, 2])
        };
        assert!((seen_from_above(&flat(3.0)) - 36.0).abs() < 1e-3);
    }

    /// A HOME STANDS ON ITS OWN PICTURE (2026-12-22): for homes all over the ring, the middle and the
    /// street's side of the standing home are over the cell whose picture it is, at the same place in
    /// that picture, in the even rows and the turned odd ones.
    #[test]
    fn plot_copies_stand_on_their_own_pictures() {
        let (d, plan, floor, _) = ring();
        let site = site(&d, &plan);
        let cells = Cells::new(&plan.rings[0].grid, &d.rules, plan.rings[0].x0, &floor);
        let r = site.radius_m;
        let mut seen = 0;
        cells.near(DVec3::new(plan.rings[0].x0 + 1000.0, -r, 0.0), 1e5, |s| {
            seen += 1;
            if seen % 97 != 0 {
                return;
            }
            for (x, z) in [(17.0f32, 27.5f32), (1.0, 27.5), (17.0, 2.0), (33.0, 50.0)] {
                let v = site.place(&Vertex { position: [x, 0.0, z], normal: [0.0, 1.0, 0.0], uv: [0.0; 2] }, s.turned);
                // The home's own turn about the axis, then its foot.
                let (sin, cos) = det_math::sin_cos(s.angle);
                let (y, w) = (f64::from(v.position[1]), f64::from(v.position[2]));
                let at = s.foot + DVec3::new(f64::from(v.position[0]), y * cos + w * sin, w * cos - y * sin);
                let round = det_math::atan2(at.z, -at.y).rem_euclid(std::f64::consts::TAU) * r;
                let spot = floor.spot(round, at.x).unwrap_or_else(|| panic!("({x}, {z}) of a home stands on a path"));
                assert_eq!(floor.at(spot.row, spot.col), Some((s.picture, s.tone)));
                assert!((spot.along - f64::from(x / site.along_m)).abs() < 1e-3 && (spot.around - f64::from(z / site.around_m)).abs() < 1e-3, "({x}, {z}) stands at {spot:?}");
            }
        });
        assert!(seen > 17_000, "{seen} homes on the ring");
    }

    /// ONE DRAWING TAKES OVER FROM THE NEXT WITH NO GAP (2026-12-22): walking away from a home, its
    /// share drawn never jumps, the two that overlap always cover the whole between them, and past the
    /// reach nothing stands.
    #[test]
    fn plot_copies_dissolve_without_a_gap() {
        let reach = Reach { glass_m: 120.0, whole_m: 300.0, plain_m: 1500.0, trees_m: 500.0 };
        let share = |f: f32| if f == 0.0 { 1.0 } else if f > 0.0 { f } else { 1.0 + f };
        let cover = |d: f64| reach.shown(d).iter().flatten().map(|(_, f)| share(*f)).sum::<f32>();
        assert_eq!(reach.shown(10.0), [Some((Detail::Whole, 0.0)), None]);
        assert_eq!((reach.shown(150.0), reach.shown(400.0)), ([Some((Detail::Shut, 0.0)), None], [Some((Detail::Plain, 0.0)), None]));
        assert_eq!(reach.shown(1501.0), [None, None]);
        assert_eq!((reach.trees(449.0), reach.trees(501.0)), (Some(0.0), None));
        let mut last = 1.0;
        for d in (0..16_000).map(|i| f64::from(i) / 10.0) {
            let c = cover(d);
            if d < 1350.0 {
                assert!((c - 1.0).abs() < 1e-4, "{c} of a home {d} m away");
            }
            assert!((c - last).abs() < 0.01, "a jump from {last} to {c} at {d} m");
            last = c;
        }
    }
}
