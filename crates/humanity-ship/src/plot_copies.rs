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
//! neighbours are drawn from) is made once into a few pieces, one a part and colour (`pieces`), each
//! shape of roof over it into a few more (`roof_pieces`), and each piece is drawn at every cell that
//! shows it, from a list of 48-byte placements (src/renderer/copies.rs). What a home is finished in is
//! only the colour a piece is drawn in (`Piece::worn`), so eight homes in eight finishes share their
//! meshes. Three details (`Detail`): WHOLE, as the near homes are drawn; BARLESS, a greenhouse's bars
//! and frames in the colour of its glass; and PLAIN, its walls whole and each door and window a flat
//! pane on them (`Skin::Window`), for homes a few hundred metres off, where a window is a pixel or
//! two: dark by day, and by night as bright as the room behind it.
//!
//! THE GLASS IS GLASS at every distance. It is what a greenhouse is: drawn solid it was a pale slab
//! beside the clear ones nearer you, and left out it was the concrete it stands on (both tried,
//! 2026-12-22). A clear pane costs little, since it takes no light (`is_clear_pane`,
//! assets/shaders/pbr/80-fragment-shared.wgsl).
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

use glam::{DVec3, Mat3, Quat, Vec3};
use humanity_core::det_math;
use humanity_core::vertex::Vertex;

use crate::home_fence::FenceShape;
use crate::home_structure::{glass_roof_glazing, glass_slab_face_alpha, HomeStructure, InteriorWall, ShellGroup, ShellPart, GLASS_ROOF_RGBA};
use crate::home_variety::RoofShape;
use crate::plot_bake::{Lamp, Walls};
use crate::plot_floor::PlotFloor;
use crate::ship_gen::sizing::RingGrid;
use crate::ship_gen::GenRules;

/// The longest a triangle may run round the floor before it is split, metres: a straight 12 m lies
/// 8 mm over the floor's curve in its middle.
const LONGEST_M: f32 = 12.0;

/// How tall a plot is, metres (`ring_plots::PLOT_HEIGHT_M`).
const PLOT_HEIGHT_M: f64 = crate::ring_plots::PLOT_HEIGHT_M as f64;
/// The share of a reach over which one drawing dissolves into the next.
const DISSOLVE: f64 = 0.1;

/// How a piece is drawn. The engine gives each the material the near homes' same part has.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Skin {
    /// A wall, a floor or an opaque roof: one linear colour.
    Solid([f32; 3]),
    /// A glass wall or a greenhouse's pane: its colour, how much of the view it stops, and the share of
    /// it that bars not drawn would cover.
    GlassWall([f32; 4], f32),
    /// A glass roof, or a glass slab over a room (a face of it): the same.
    GlassRoof([f32; 4], f32),
    /// The bars a glass roof lies on.
    RoofBars,
    /// A door or a window of a home too far off for the room behind it (`Detail::Plain`).
    Window,
}

/// What a window too far off to look through sends back of the day, linear: a dark room behind glass.
pub const WINDOW_RGB: [f32; 3] = [0.07, 0.08, 0.09];
/// How much of what its lamps send a room comes out of its window, the white of a painted wall and floor.
const ROOM_SENDS: f32 = 0.5;

impl Skin {
    /// Whether what is behind it shows through.
    pub fn see_through(&self) -> bool {
        matches!(self, Skin::GlassWall(..) | Skin::GlassRoof(..))
    }
}

/// One mesh of a design.
#[derive(Debug, Clone)]
pub struct Piece {
    /// The part of the home it is, which says what its plot finishes it in.
    pub part: ShellPart,
    /// How its design draws it.
    pub skin: Skin,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Piece {
    /// How this piece is drawn on a plot that finishes a part in `colour` (None for what it leaves to
    /// the design): a wall in the plot's own colour, and glass with its bars in their paint.
    pub fn worn(&self, colour: impl Fn(ShellPart) -> Option<[f32; 3]>) -> Skin {
        match self.skin {
            Skin::Solid(rgb) => Skin::Solid(colour(self.part).unwrap_or(rgb)),
            Skin::GlassWall(pane, bars) if bars > 0.0 => Skin::GlassWall(barred(pane, colour(ShellPart::Trim).unwrap_or_else(bar_colour)), bars),
            Skin::GlassRoof(pane, bars) if bars > 0.0 => Skin::GlassRoof(barred(pane, bar_colour()), bars),
            as_it_is => as_it_is,
        }
    }
}

/// The colour of the bars a glass roof lies on, linear.
fn bar_colour() -> [f32; 3] {
    let c = HomeStructure::material_color(glass_roof_glazing().map_or(5, |g| g.bar_material));
    [c[0], c[1], c[2]]
}

/// A pane that carries the bars not drawn over it: their colour, and how much of the view the glass
/// between them stops (the shader's `pane_bars`, 80-fragment-shared.wgsl).
fn barred([_, _, _, stops]: [f32; 4], [r, g, b]: [f32; 3]) -> [f32; 4] {
    [r, g, b, stops]
}

/// A mesh's corners and triangles, borrowed.
type Faces<'a> = (&'a [Vertex], &'a [u32]);

/// How much of `glass` the `bars` hide from someone straight above, 0 to 1: each spot of a fine grid
/// counts once, however many rails, girders and backs of bars lie one under another there (adding up
/// their faces told three to five times too many, 2026-12-23). The grid's step is no round share of a
/// pane, so it does not fall on every bar or on none.
fn hidden_share(bars: &[Faces], glass: &[Faces]) -> f32 {
    const STEP_M: f32 = 0.0371;
    let up = |&(v, i): &Faces| i.chunks_exact(3).filter(|t| v[t[0] as usize].normal[1] > 0.1).map(|t| [0, 1, 2].map(|k| Vec3::from(v[t[k] as usize].position))).collect::<Vec<_>>();
    let panes: Vec<[Vec3; 3]> = glass.iter().flat_map(up).collect();
    let (lo, hi) = panes.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    if panes.is_empty() {
        return 0.0;
    }
    let [wide, deep] = [hi.x - lo.x, hi.z - lo.z].map(|m| (m / STEP_M).ceil() as usize + 1);
    // The spots of the grid, their middles on it, that the triangles lie over.
    let over = |faces: &[[Vec3; 3]]| {
        let mut grid = vec![false; wide * deep];
        for f in faces {
            let p = f.map(|p| [(p.x - lo.x) / STEP_M, (p.z - lo.z) / STEP_M]);
            let ends = |k: usize| (p[0][k].min(p[1][k]).min(p[2][k]), p[0][k].max(p[1][k]).max(p[2][k]));
            let (top, bottom) = ends(1);
            for row in top.ceil().max(0.0) as usize..deep.min((bottom.floor() + 1.0).max(0.0) as usize) {
                // Where the row's line crosses the triangle.
                let z = row as f32;
                let (mut from, mut to) = (f32::INFINITY, f32::NEG_INFINITY);
                for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                    if (a[1] - b[1]).abs() < 1e-6 || (z - a[1]) * (z - b[1]) > 0.0 {
                        continue;
                    }
                    let x = a[0] + (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]);
                    (from, to) = (from.min(x), to.max(x));
                }
                for col in from.ceil().max(0.0) as usize..wide.min((to.floor() + 1.0).max(0.0) as usize) {
                    grid[row * wide + col] = true;
                }
            }
        }
        grid
    };
    let (glass, bars) = (over(&panes), over(&bars.iter().flat_map(up).collect::<Vec<_>>()));
    let both = glass.iter().zip(&bars).filter(|(g, b)| **g && **b).count();
    both as f32 / glass.iter().filter(|g| **g).count().max(1) as f32
}

/// How much of a design is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Detail {
    /// As the near homes are drawn.
    Whole,
    /// Its greenhouses' bars and its frames drawn as a little more of the glass's own colour.
    Barless,
    /// And its doors and windows panes on whole walls.
    Plain,
}

impl Detail {
    pub const ALL: [Detail; 3] = [Detail::Whole, Detail::Barless, Detail::Plain];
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

/// A wall box: its 24 corners, and the same 24 again with their normals turned about.
const BOX: usize = 24;

/// `piece` without the faces its wall boxes turn inward (2026-12-23). `wall_box` and `wall_piece` lay
/// every face of a box twice, one looking out and one in. The box is closed, so no one sees the
/// inward ones, but the graphics card draws and lights them until the near side covers them: half of
/// what thousands of far homes' walls cost.
fn without_insides(mut piece: Piece) -> Piece {
    let v = &piece.vertices;
    let at = |k: u32| Vec3::from(v[k as usize].position);
    // The middle of the box each corner is of.
    let mut middle: Vec<Option<Vec3>> = vec![None; v.len()];
    let mut k = 0;
    while k + 2 * BOX <= v.len() {
        let (out, back) = v[k..k + 2 * BOX].split_at(BOX);
        if out.iter().zip(back).all(|(a, b)| a.position == b.position && (0..3).all(|c| a.normal[c] == -b.normal[c])) {
            let mid = out.iter().map(|v| Vec3::from(v.position)).sum::<Vec3>() / BOX as f32;
            middle[k..k + 2 * BOX].fill(Some(mid));
            k += 2 * BOX;
        } else {
            k += 1;
        }
    }
    // By how a face is wound, which is what the graphics card goes by.
    let looks_out = |t: &[u32]| {
        let p = [at(t[0]), at(t[1]), at(t[2])];
        middle[t[0] as usize].is_none_or(|mid| (p[1] - p[0]).cross(p[2] - p[0]).dot((p[0] + p[1] + p[2]) / 3.0 - mid) > 0.0)
    };
    piece.indices = piece.indices.chunks_exact(3).filter(|t| looks_out(t)).flatten().copied().collect();
    piece
}

/// Add a mesh to the piece of its part and skin in `out`, or start one.
fn add(out: &mut Vec<Piece>, part: ShellPart, skin: Skin, (v, i): (Vec<Vertex>, Vec<u32>)) {
    if i.is_empty() {
        return;
    }
    match out.iter_mut().find(|p| p.part == part && p.skin == skin) {
        Some(p) => {
            let base = p.vertices.len() as u32;
            p.vertices.extend(v);
            p.indices.extend(i.iter().map(|k| k + base));
        }
        None => out.push(Piece { part, skin, vertices: v, indices: i }),
    }
}

/// A pane on each side of `wall` over each of its openings, a finger's width off it.
fn window_panes(wall: &InteriorWall, (vertices, indices): &mut (Vec<Vertex>, Vec<u32>)) {
    let (a, b) = (Vec3::new(wall.a.0, wall.base, wall.a.1), Vec3::new(wall.b.0, wall.base, wall.b.1));
    let along = (b - a).normalize_or_zero();
    let out = along.cross(Vec3::Y) * (wall.resolved_thickness() / 2.0 + 0.02);
    for o in &wall.openings {
        let (from, up) = (a + along * o.at + Vec3::Y * o.sill, Vec3::Y * o.height);
        for side in [out, -out] {
            // Round the pane as whoever looks at this side of the wall sees it.
            let right = side.cross(Vec3::Y).normalize_or_zero() * -o.width;
            let corner = from + side + along * (o.width / 2.0) - right / 2.0;
            let k = vertices.len() as u32;
            let normal = side.normalize_or_zero().to_array();
            vertices.extend([corner, corner + right, corner + right + up, corner + up].map(|p| Vertex { position: p.to_array(), normal, uv: [0.0; 2] }));
            indices.extend([0, 1, 2, 0, 2, 3].map(|i| k + i));
        }
    }
}

/// The pieces of `body`, in its own metres (its min corner at the origin), one a part and skin.
pub fn pieces(body: &HomeStructure, detail: Detail) -> Vec<Piece> {
    let plain;
    let mut panes = (Vec::new(), Vec::new());
    let body = match detail {
        Detail::Whole | Detail::Barless => body,
        Detail::Plain => {
            let mut b = body.clone();
            for w in &mut b.walls {
                window_panes(w, &mut panes);
                w.openings.clear();
                w.layers.clear();
            }
            plain = b;
            &plain
        }
    };
    let shell = body.bake_shell(&[], true);
    // What the bars and frames cover of the glass they carry, as seen from above.
    let share = |bars: &[Faces], glass: &[Faces]| if detail == Detail::Whole { 0.0 } else { hidden_share(bars, glass).min(0.5) };
    let trim: Vec<Faces> = shell.opaque.iter().filter(|g| g.part == ShellPart::Trim).map(|g| (&g.vertices[..], &g.indices[..])).collect();
    let greenhouse = share(&trim, &shell.glass_walls.iter().map(|(v, i, _)| (&v[..], &i[..])).collect::<Vec<_>>());
    let flat = share(&[(&shell.glass_roof_frame.0, &shell.glass_roof_frame.1)], &[(&shell.glass_roof.0, &shell.glass_roof.1)]);
    let mut out: Vec<Piece> = Vec::new();
    for ShellGroup { part, vertices, indices, colour } in shell.opaque {
        if part != ShellPart::Trim || detail == Detail::Whole {
            add(&mut out, part, Skin::Solid(colour), (vertices, indices));
        }
    }
    for (v, i, rgba) in shell.glass_walls {
        add(&mut out, ShellPart::Fixed, Skin::GlassWall(rgba, greenhouse), (v, i));
    }
    let [r, g, b, _] = GLASS_ROOF_RGBA;
    add(&mut out, ShellPart::Fixed, Skin::GlassRoof([r, g, b, glass_slab_face_alpha()], 0.0), shell.glass_slabs);
    add(&mut out, ShellPart::Fixed, Skin::GlassRoof(GLASS_ROOF_RGBA, flat), shell.glass_roof);
    if detail == Detail::Whole {
        add(&mut out, ShellPart::Trim, Skin::RoofBars, shell.glass_roof_frame);
    }
    add(&mut out, ShellPart::Fixed, Skin::Window, panes);
    let on_ground = |t: [&Vertex; 3]| t.iter().all(|v| v.position[1].abs() < GROUND_M);
    let seen = |p: Piece| if p.skin.see_through() { p } else { without_insides(p) };
    out.into_iter().map(|p| seen(without(p, on_ground))).filter(|p| !p.indices.is_empty()).collect()
}

/// The pieces of the roof `shape` puts over `body`, the same at every detail: a few faces, and what a
/// home shows most of from above.
pub fn roof_pieces(body: &HomeStructure, shape: &RoofShape) -> Vec<Piece> {
    let mut out = Vec::new();
    for ShellGroup { part, vertices, indices, colour } in body.bake_roof(shape) {
        add(&mut out, part, Skin::Solid(colour), (vertices, indices));
    }
    out.into_iter().map(without_insides).collect()
}

/// The pieces of the hedge or wall `shape` puts on the edges of `body`'s plot, its outline alone, the same at
/// every detail.
pub fn fence_pieces(body: &HomeStructure, shape: &FenceShape) -> Vec<Piece> {
    let mut out = Vec::new();
    for ShellGroup { part, vertices, indices, colour } in body.bake_fence(shape, &[], false) {
        add(&mut out, part, Skin::Solid(colour), (vertices, indices));
    }
    out
}

/// `piece` lit by the home's own `lamps` (rung 3d): each corner of a solid face takes what they send it past
/// `walls`, red and blue, in its texture coordinates, which a plain colour has no use for. The shader
/// makes the green of the two, as every lamp here is some white (`LAMP_GREEN`,
/// assets/shaders/pbr/90-fragment-main.wgsl). By night a far home's rooms then show lit through its
/// windows and its glass.
pub fn lit(mut piece: Piece, lamps: &[Lamp], walls: &Walls) -> Piece {
    if piece.skin.see_through() {
        return piece;
    }
    if piece.skin == Skin::Window {
        // What the room behind a pane is lit with, a step and three in from it, on its floor and on
        // what faces the pane; and as much more as the pane's own colour takes away.
        for pane in piece.vertices.chunks_exact_mut(4) {
            let mid = pane.iter().map(|v| Vec3::from(v.position)).sum::<Vec3>() / 4.0;
            let n = Vec3::from(pane[0].normal);
            let looks = [(1.0, Vec3::Y), (3.0, Vec3::Y), (1.0, n), (3.0, n)].map(|(deep, way)| walls.light(lamps, mid - n * deep, way));
            let sent = |c: usize| looks.iter().map(|l| l[c]).sum::<f32>() / looks.len() as f32 * ROOM_SENDS / WINDOW_RGB[c];
            pane.iter_mut().for_each(|v| v.uv = [sent(0), sent(2)]);
        }
        return piece;
    }
    let mut sum = vec![([0.0f32; 2], 0.0f32); piece.vertices.len()];
    for t in piece.indices.chunks_exact(3) {
        let p = [0, 1, 2].map(|k| Vec3::from(piece.vertices[t[k] as usize].position));
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        for (&k, p) in t.iter().zip(p) {
            let n = Vec3::from(piece.vertices[k as usize].normal);
            // Just off the face, and in from its corner, which another wall stands on.
            for q in [p.lerp(mid, 0.25), mid] {
                let l = walls.light(lamps, q + n * 0.1, n);
                let s = &mut sum[k as usize];
                *s = ([s.0[0] + l[0], s.0[1] + l[2]], s.1 + 1.0);
            }
        }
    }
    for (v, (l, n)) in piece.vertices.iter_mut().zip(sum) {
        v.uv = l.map(|c| c / n.max(1.0));
    }
    piece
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
        let mut out = Piece { part: piece.part, skin: piece.skin, vertices: Vec::with_capacity(piece.vertices.len()), indices: Vec::with_capacity(piece.indices.len()) };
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

    /// How a mesh built flat (a garden's plants) is laid on this ground, `turned` over for an odd row:
    /// its place from the middle of the cell's fore edge, its turn and its scale. The mesh is measured
    /// from `corner`, in the design's metres, and lies level with the floor `mid_z` on from there, its
    /// own middle. Turned over it is mirrored, so it needs its triangles the other way round.
    pub fn lay(&self, corner: Vec3, mid_z: f32, turned: bool) -> (Vec3, Quat, Vec3) {
        let (on, up, round) = self.on_floor(f64::from(corner.z + mid_z), 0.0);
        let (up, round) = (up.as_vec3(), round.as_vec3());
        let (x, way) = if turned { (self.along_m - corner.x, -1.0) } else { (corner.x, 1.0) };
        (on.as_vec3() + up * corner.y - round * mid_z + Vec3::X * x, Quat::from_mat3(&Mat3::from_cols(Vec3::X, up, round)), Vec3::new(way, 1.0, 1.0))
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

/// How far from the eye homes stand, metres (data/ship/drums.ron's `far_plots`): with their
/// greenhouses' bars to the first, with their doors and windows to the second, plain to the third.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    pub bars_m: f64,
    pub whole_m: f64,
    pub plain_m: f64,
    /// How far its garden's trees stand, each its picture turned to the eye.
    pub trees_m: f64,
}

impl Reach {
    /// Everything drawn `by` times as far off (Settings > Graphics' ship detail).
    pub fn times(self, by: f64) -> Reach {
        Reach { bars_m: self.bars_m * by, whole_m: self.whole_m * by, plain_m: self.plain_m * by, trees_m: self.trees_m * by }
    }

    /// What stands at a cell `d` metres from the eye, each with its dissolve (`RenderObject::fade`: 0
    /// drawn whole; over 0 the share of its pixels drawn; under 0 the share left out, the same pixels
    /// the one rising over it takes).
    pub fn shown(&self, d: f64) -> [Option<(Detail, f32)>; 2] {
        let reaches = [self.bars_m, self.whole_m, self.plain_m];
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
        fading_at(d, self.trees_m)
    }
}

/// The dissolve (`Reach::shown`) of something drawn to `reach` metres, `d` off; None past it.
pub fn fading_at(d: f64, reach: f64) -> Option<f32> {
    fading(through(d, reach))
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
    /// Its cell: row, column.
    pub cell: (u64, u64),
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
    /// How far the eye is outside its plot, metres, 0 on it: what the near homes' gardens pick their
    /// levels by too (engine/plot_gardens.rs `draws`).
    pub outside_m: f64,
}

/// Where a ring's cells are and what each shows, for choosing the ones that stand (`near`).
#[derive(Debug, Clone, Default)]
pub struct Cells {
    /// Each row's fore edge along the ship, in the plan's metres.
    rows: Vec<f64>,
    /// Each column's middle: how far round, and that angle's sine and cosine.
    cols: Vec<(f64, f64, f64)>,
    /// A cell's (picture, tone), row by row; None for bare ground, a shared place and a park.
    what: Vec<Option<(usize, u8)>>,
    radius_m: f64,
    along_m: f64,
    around_m: f64,
}

impl Cells {
    /// How many columns the ring has round it; 0 for a ring with no homes to draw.
    pub fn around(&self) -> u64 {
        self.cols.len() as u64
    }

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
            around_m: g.cell_around_m,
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
                // The eye as the home has it: along from its middle, over its floor, round from its middle.
                let (over, round) = ((eye.y - y) * k - (eye.z - z) * s, (eye.y - y) * s + (eye.z - z) * k);
                let past = |at: f64, half: f64| (at.abs() - half).max(0.0);
                let outside_m = DVec3::new(past(along, self.along_m / 2.0), past(over - PLOT_HEIGHT_M / 2.0, PLOT_HEIGHT_M / 2.0), past(round, self.around_m / 2.0)).length();
                take(Stood { cell: (r as u64, c as u64), picture, turned: r % 2 == 1, tone, foot: DVec3::new(x, y, z), middle: DVec3::new(x + self.along_m / 2.0, y, z), angle, from_eye_m: d2.sqrt(), outside_m });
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

    /// A ROOM'S LAMP LIGHTS ITS OWN WALLS (2026-12-22): under a solid ceiling, which the light from above
    /// never passes, the faces that look at the lamp carry its red and blue; the same wall's other
    /// face, and a wall past it, stay dark; and glass keeps its own coordinates.
    #[test]
    fn plot_copies_a_rooms_lamp_lights_its_own_walls() {
        let face = |a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3], n: [f32; 3]| ([a, b, c, d].map(|position| Vertex { position, normal: n, uv: [9.0, 9.0] }), n);
        let mut piece = Piece { part: ShellPart::Fixed, skin: Skin::Solid([0.5; 3]), vertices: Vec::new(), indices: Vec::new() };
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
        let glass = lit(Piece { skin: Skin::GlassWall([0.5; 4], 0.0), ..piece }, &[lamp], &walls);
        assert_eq!(glass.vertices[0].uv, [9.0, 9.0]);
    }

    /// A FAR HOME'S WINDOW SHOWS WHETHER THE ROOM IS LIT (2026-12-23): over a window in a wall with a lamp's
    /// room on one side, a pane on each side of the wall, its size; the one you see from outside carries
    /// the lamp's red and blue, the one inside, whose back is to the lamp, none; nearer homes have none.
    #[test]
    fn plot_copies_a_far_window_shows_the_lit_room() {
        let body: HomeStructure = ron::from_str(
            "(width: 10.0, depth: 10.0, height: 3.0, open_roof: true, open_shell: [
                (a: (0.0, 0.0), b: (10.0, 0.0), height: 0.0), (a: (10.0, 0.0), b: (10.0, 10.0), height: 0.0),
                (a: (10.0, 10.0), b: (0.0, 10.0), height: 0.0), (a: (0.0, 10.0), b: (0.0, 0.0), height: 0.0),
            ], walls: [(a: (2.0, 5.0), b: (8.0, 5.0), height: 2.5, part: Walls, openings: [(kind: Window, at: 2.0, width: 1.5, sill: 0.9, height: 1.2)])])",
        )
        .expect("the body reads");
        let of = |detail| pieces(&body, detail).into_iter().find(|p| p.skin == Skin::Window);
        assert!(of(Detail::Whole).is_none() && of(Detail::Barless).is_none(), "a near home's window is a hole");
        let panes = of(Detail::Plain).expect("a far home's is a pane");
        let shell = body.bake_shell(&[], true);
        let paint = || crate::plot_bake::Paint::Flat { rgb: [0.5; 3], rough: 0.9 };
        let sheets: Vec<_> = shell.opaque.iter().map(|g| crate::plot_bake::Sheet { vertices: &g.vertices, indices: &g.indices, paint: paint(), at: Vec3::ZERO }).collect();
        let walls = Walls::of(&sheets, crate::plot_bake::Ground { along_m: 10.0, around_m: 10.0 }, 512);
        let at = Vec3::new(4.8, 2.3, 7.0);
        let done = lit(panes, &[Lamp { from: at, to: at, colour: [1.0, 0.85, 0.6], strength: 9.0, reach_m: 7.0, cone: None }], &walls);
        assert_eq!((done.vertices.len(), done.indices.len()), (8, 12));
        for pane in done.vertices.chunks(4) {
            let p: Vec<Vec3> = pane.iter().map(|v| Vec3::from(v.position)).collect();
            let (lo, hi) = (p.iter().copied().reduce(Vec3::min).unwrap(), p.iter().copied().reduce(Vec3::max).unwrap());
            assert!((lo - Vec3::new(4.0, 0.9, lo.z)).length() < 1e-4 && (hi - Vec3::new(5.5, 2.1, lo.z)).length() < 1e-4, "{lo} to {hi}");
            let outside = pane[0].normal[2] < 0.0;
            assert_eq!(outside, lo.z < 5.0, "it looks away from the wall");
            assert!((p[1] - p[0]).cross(p[2] - p[0]).dot(Vec3::from(pane[0].normal)) > 0.0, "and is wound so");
            if outside {
                let [r, b] = pane[0].uv;
                assert!(r * WINDOW_RGB[0] > 0.02 && (b * WINDOW_RGB[2] / (r * WINDOW_RGB[0]) - 0.6).abs() < 1e-3, "lit: {r} {b}");
            } else {
                assert_eq!(pane[0].uv, [0.0; 2], "the lamp is behind the one inside");
            }
        }
    }

    /// The steel ship's first ring, with every cell dealt a home (none drawn as itself).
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
        let finishes = crate::home_variety::Finishes::load(&data_dir()).expect("finishes.ron");
        let houses: Vec<&str> = kinds.iter().flat_map(|k| HomeDesign::built_in_of(k)).collect();
        assert!(houses.len() >= kinds.len() + 4, "every house of a homestead's kind: {houses:?}");
        for kind in houses {
            let design = HomeDesign::built_in_ref(kind).unwrap_or_else(|| panic!("no design {kind}"));
            for detail in Detail::ALL {
                let mut made = pieces(&design.body, detail);
                for p in &made {
                    let (Skin::GlassWall(_, bars) | Skin::GlassRoof(_, bars)) = p.skin else { continue };
                    assert!(if detail == Detail::Whole { bars == 0.0 } else { (0.0..0.15).contains(&bars) }, "{kind} {detail:?}: {bars} of its glass is bars");
                    eprintln!("{kind} {detail:?}: {bars:.3} of its glass is bars");
                }
                if design.kind == PLOT_KIND {
                    let greenhouse = made.iter().any(|p| matches!(p.skin, Skin::GlassWall(_, bars) if (bars > 0.02) != (detail == Detail::Whole)));
                    assert!(greenhouse, "{kind} {detail:?} has no greenhouse, or its bars twice or not at all");
                    made.extend(finishes.roof_shapes.iter().flat_map(|s| roof_pieces(&design.body, s)));
                }
                let triangles: usize = made.iter().map(|p| p.indices.len() / 3).sum();
                eprintln!("{kind} {detail:?}: {triangles} triangles in {} pieces", made.len());
                assert!(!made.is_empty(), "{kind} {detail:?} has nothing to draw");
                // Nothing lies on the ground over the picture there (seen in the shell's floor plate).
                let low = made.iter().flat_map(|p| p.indices.iter().map(|&k| &p.vertices[k as usize])).filter(|v| v.position[1] < GROUND_M && v.normal[1] > 0.9).count();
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

    /// NO WALL IS DRAWN TWICE (2026-12-23): of a wall with a window in it, each face once, looking out of
    /// the wall, and none missing: the faces cover what the same wall's two copies did, halved.
    #[test]
    fn plot_copies_draw_each_side_of_a_wall_once() {
        let body: HomeStructure = ron::from_str(
            "(width: 10.0, depth: 10.0, height: 3.0, open_roof: true, open_shell: [
                (a: (0.0, 0.0), b: (10.0, 0.0), height: 0.0), (a: (10.0, 0.0), b: (10.0, 10.0), height: 0.0),
                (a: (10.0, 10.0), b: (0.0, 10.0), height: 0.0), (a: (0.0, 10.0), b: (0.0, 0.0), height: 0.0),
            ], walls: [(a: (2.0, 5.0), b: (8.0, 5.0), height: 2.5, part: Walls, openings: [(kind: Window, at: 2.0, width: 1.5, sill: 0.9, height: 1.2)])])",
        )
        .expect("the body reads");
        let area = |v: &[Vertex], i: &[u32]| -> f32 {
            let at = |k: u32| Vec3::from(v[k as usize].position);
            i.chunks_exact(3).map(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() / 2.0).sum()
        };
        let shell = body.bake_shell(&[], true);
        let walls: Vec<&ShellGroup> = shell.opaque.iter().filter(|g| g.part == ShellPart::Walls).collect();
        let twice: f32 = walls.iter().map(|g| area(&g.vertices, &g.indices)).sum();
        let made = pieces(&body, Detail::Whole);
        let once: Vec<&Piece> = made.iter().filter(|p| p.part == ShellPart::Walls).collect();
        let drawn: f32 = once.iter().map(|p| area(&p.vertices, &p.indices)).sum();
        // The feet on the ground are left out of the copies, a tenth of a square metre or two.
        assert!(twice > 40.0 && drawn > twice * 0.48 && drawn <= twice * 0.5 + 1e-3, "{drawn} m2 drawn of {twice}");
        for p in once {
            for t in p.indices.chunks_exact(3) {
                let at = [0, 1, 2].map(|k| Vec3::from(p.vertices[t[k] as usize].position));
                let n = (at[1] - at[0]).cross(at[2] - at[0]);
                let mid = (at[0] + at[1] + at[2]) / 3.0;
                assert!(n.z.abs() < 1e-3 || n.z * (mid.z - 5.0) > 0.0, "a side of the wall looks into it at {mid}");
            }
        }
    }

    /// A BAR COUNTS ONCE (2026-12-23): bars of 4 cm a metre apart hide a 25th of the glass, whatever
    /// else lies under them, their own backs drawn or not, and none of it where there is no glass.
    /// Every face that looks up, added, would tell the same bars as a sixth.
    #[test]
    fn plot_copies_a_bar_over_glass_counts_once() {
        let flat = |x0: f32, x1: f32, y: f32| {
            let v = [[x0, y, 0.0], [x0, y, 8.0], [x1, y, 8.0], [x1, y, 0.0]].map(|position| Vertex { position, normal: [0.0, 1.0, 0.0], uv: [0.0; 2] });
            (v.to_vec(), vec![0u32, 1, 2, 0, 2, 3])
        };
        let glass = flat(0.0, 10.0, 3.0);
        let bars: Vec<_> = (0..10).flat_map(|k| [3.1, 3.0, 2.5, 0.5].map(|y| flat(k as f32 + 0.3, k as f32 + 0.34, y))).chain([flat(11.0, 14.0, 3.0)]).collect();
        let bars: Vec<Faces> = bars.iter().map(|(v, i)| (&v[..], &i[..])).collect();
        let share = hidden_share(&bars, &[(&glass.0, &glass.1)]);
        assert!((share - 0.04).abs() < 0.006, "{share} of the glass is hidden");
        assert_eq!(hidden_share(&bars, &[]), 0.0);
    }

    /// A HOME WEARS ITS PLOT'S FINISH (2026-12-22): a wall takes the plot's colour, a floor keeps its
    /// design's, and glass whose bars are not drawn takes their paint and keeps what it stops; a clear
    /// pane is as it is.
    #[test]
    fn plot_copies_wear_their_plots_finish() {
        let piece = |part, skin| Piece { part, skin, vertices: Vec::new(), indices: Vec::new() };
        let dealt = |p: ShellPart| match p {
            ShellPart::Walls => Some([0.4, 0.1, 0.1]),
            ShellPart::Trim => Some([0.8, 0.8, 0.7]),
            _ => None,
        };
        assert_eq!(piece(ShellPart::Walls, Skin::Solid([0.5; 3])).worn(dealt), Skin::Solid([0.4, 0.1, 0.1]));
        assert_eq!(piece(ShellPart::Fixed, Skin::Solid([0.5; 3])).worn(dealt), Skin::Solid([0.5; 3]));
        assert_eq!(piece(ShellPart::Fixed, Skin::GlassWall([0.5, 0.7, 0.9, 0.1], 0.06)).worn(dealt), Skin::GlassWall([0.8, 0.8, 0.7, 0.1], 0.06));
        assert_eq!(piece(ShellPart::Fixed, Skin::GlassWall([0.5, 0.7, 0.9, 0.1], 0.0)).worn(dealt), Skin::GlassWall([0.5, 0.7, 0.9, 0.1], 0.0));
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

    /// A COPIED HOME'S PLANTS STAND WHERE ITS BEDS DO (2026-12-23): a garden's flat mesh, laid (`lay`),
    /// puts a plant within 10 cm of the spot the home's own pieces are bent to, for a garden and a
    /// greenhouse, plain and turned over; and the eye's way to a plot is 0 on it and right beside it.
    ///
    /// Seen red 2026-12-23 with a turned home laid as a plain one: "[0.5, 0, 0.5] from [0, 0, 0] (turned
    /// true) is laid at [0.50000006, 0.10169203, -26.99978], its bed at [33.5, 0.15944697, -26.999372]".
    #[test]
    fn a_copied_home_s_plants_stand_where_its_beds_do() {
        let (d, plan, floor, _) = ring();
        let site = site(&d, &plan);
        for (corner, size) in [(Vec3::ZERO, (34.0f32, 33.5f32)), (Vec3::new(21.5, 0.0, 34.5), (7.0, 7.0)), (Vec3::new(13.5, 0.3, 47.5), (7.0, 7.0))] {
            for turned in [false, true] {
                let (at, turn, scale) = site.lay(corner, size.1 / 2.0, turned);
                for (x, y, z) in [(0.5, 0.0, 0.5), (size.0 / 2.0, 0.4, size.1 / 2.0), (size.0 - 0.5, 1.8, size.1 - 0.5)] {
                    let p = Vec3::new(x, y, z);
                    let laid = at + turn * (scale * p);
                    let bent = Vec3::from(site.place(&Vertex { position: (corner + p).to_array(), normal: [0.0, 1.0, 0.0], uv: [0.0; 2] }, turned).position);
                    assert!((laid - bent).length() < 0.1, "{p} from {corner} (turned {turned}) is laid at {laid}, its bed at {bent}");
                }
            }
        }
        let cells = Cells::new(&plan.rings[0].grid, &d.rules, plan.rings[0].x0, &floor);
        let mut first = None;
        cells.near(DVec3::new(plan.rings[0].x0 + 1000.0, -site.radius_m, 0.0), 60.0, |s| first = first.or(Some(s)));
        let home = first.expect("a home within 60 m");
        let mut ways = Vec::new();
        for (x, y, z) in [(1.0, 1.7, 0.0), (-3.0, 1.7, 5.0), (10.0, 1.7, -30.5), (10.0, 10.0, 20.0)] {
            let (s, c) = det_math::sin_cos(home.angle);
            let eye = home.foot + DVec3::new(x, y * c + z * s, z * c - y * s);
            cells.near(eye, 80.0, |s| if s.foot == home.foot { ways.push(s.outside_m) });
        }
        for (got, want) in ways.iter().zip([0.0, 3.0, 3.0, 4.0]) {
            assert!((got - want).abs() < 1e-6, "ways out of the plot: {ways:?}");
        }
        assert_eq!(ways.len(), 4);
    }

    /// ONE DRAWING TAKES OVER FROM THE NEXT WITH NO GAP (2026-12-22): walking away from a home, its
    /// share drawn never jumps, the two that overlap always cover the whole between them, and past the
    /// reach nothing stands.
    #[test]
    fn plot_copies_dissolve_without_a_gap() {
        let reach = Reach { bars_m: 120.0, whole_m: 300.0, plain_m: 1500.0, trees_m: 500.0 };
        let share = |f: f32| if f == 0.0 { 1.0 } else if f > 0.0 { f } else { 1.0 + f };
        let cover = |d: f64| reach.shown(d).iter().flatten().map(|(_, f)| share(*f)).sum::<f32>();
        assert_eq!(reach.shown(10.0), [Some((Detail::Whole, 0.0)), None]);
        assert_eq!((reach.shown(150.0), reach.shown(400.0)), ([Some((Detail::Barless, 0.0)), None], [Some((Detail::Plain, 0.0)), None]));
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

    /// THE PLAYER SAYS HOW FAR (2026-12-23, Settings > Graphics' ship detail): twice as far, everything a
    /// distance shows is shown at twice it; at 0 no home and no tree stands, right beside you or far off.
    #[test]
    fn plot_copies_stand_as_far_as_the_setting_says() {
        let reach = Reach { bars_m: 120.0, whole_m: 300.0, plain_m: 1500.0, trees_m: 500.0 };
        let (far, none) = (reach.times(2.0), reach.times(0.0));
        for d in (1..200).map(|i| f64::from(i) * 10.0) {
            assert_eq!((far.shown(2.0 * d), far.trees(2.0 * d)), (reach.shown(d), reach.trees(d)), "{d} m");
            assert_eq!((none.shown(d), none.trees(d)), ([None, None], None), "{d} m");
        }
    }
}
