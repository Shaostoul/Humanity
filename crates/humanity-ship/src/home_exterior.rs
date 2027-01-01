//! A HOME'S OUTSIDE, as each plot finishes it (2026-12-22; docs/design/home-grid.md section 13.1 and
//! its 13.6 rung 4): the roof covering a house wears, in the shape its plot was dealt, and the
//! frames round its outside doors and windows.
//!
//! WHY. The operator, 2026-12-22, looking at the ring from outside: "how difficult would it be to
//! clone to all the other plots with a bit of variation so it's not all exactly the same? They just
//! kind of look like cement slabs for houses." The homestead's design closes its house with a flat
//! concrete slab, so from above, and from across the ring, every house was the same grey rectangle.
//!
//! THE SHAPES are data (data/homes/finishes.ron's `roof_shapes`, `home_variety::RoofShape`), the
//! covering's look is the plot's (`home_variety::plot_finish`), and where a roof stands is the
//! design's: a floor slab that says how far its eaves run out (`FloorSlab::roof_eaves`). The slab
//! under it stays: it is the house's ceiling, and it is what keeps the air in and the sun off the
//! rooms, so a roof is only drawn. Nothing walks on it.
//!
//! HOW A PITCHED ROOF IS MADE. One outline across the slab, from the low eave to the high one,
//! carried along its longer side: the covering on top (`ShellPart::Roof`), a layer `COVER_M` thick
//! whose underside, eaves and ends are the painted timber (`Trim`), and the walls carried up to it at
//! each end, set back under the overhang (`Walls`). Texture coordinates are metres along the ridge
//! and up the slope, so shingles lie in courses and a steel roof's seams run down it.

use glam::Vec3;
use humanity_core::vertex::Vertex;

use crate::home_structure::{merge, planar_uv, quantize_corner, FloorSlab, HomeStructure, ShellGroup, ShellPart};
use crate::home_variety::{RoofForm, RoofShape};

/// How thick a roof's covering is with the boards and battens it lies on, metres: a 50 mm rafter's
/// edge showing under battens and tiles.
pub const COVER_M: f32 = 0.12;

/// How deep the growing layer of a flat green roof lies, metres: an extensive roof of sedum has 60
/// to 150 mm.
const FLAT_FILL_M: f32 = 0.1;

/// How thick a flat roof's raised edge is, metres.
const EDGE_M: f32 = 0.12;

/// How many flats a barrel roof's curve is drawn in.
const BARREL_FLATS: usize = 12;

/// How wide a frame round an outside door or window is, and how far it stands proud of the wall on
/// each side, metres.
pub(crate) const FRAME_M: (f32, f32) = (0.09, 0.02);

/// How far a frame laps into its opening, metres, so that it covers the wall's cut edge.
pub(crate) const FRAME_LAP_M: f32 = 0.01;

type Mesh = (Vec<Vertex>, Vec<u32>);

/// One flat, four-cornered face looking along `out`, its corners in order round it, each with its
/// texture coordinates.
pub(crate) fn face(mesh: &mut Mesh, corners: [Vec3; 4], uv: [[f32; 2]; 4], out: Vec3) {
    // From its two diagonals, so that a face with two corners in one place (a gable's tip) has one.
    let normal = (corners[2] - corners[0]).cross(corners[3] - corners[1]).normalize_or_zero();
    let normal = if normal.dot(out) < 0.0 { -normal } else { normal };
    smooth_face(mesh, corners, uv, [normal; 4]);
}

/// `face` with a normal of its own at each corner (a curved roof's), wound to face them.
pub(crate) fn smooth_face(mesh: &mut Mesh, corners: [Vec3; 4], uv: [[f32; 2]; 4], normals: [Vec3; 4]) {
    let base = mesh.0.len() as u32;
    for ((p, uv), n) in corners.iter().zip(uv).zip(normals) {
        mesh.0.push(Vertex { position: p.to_array(), normal: n.to_array(), uv });
    }
    // The pipeline draws a triangle (a, b, c) from the side (b - a) x (c - a) looks to.
    for [a, b, c] in [[0usize, 1, 2], [0, 2, 3]] {
        let toward = (corners[b] - corners[a]).cross(corners[c] - corners[a]).dot(normals[a]);
        if toward.abs() > 1e-7 {
            let order = if toward > 0.0 { [a, b, c] } else { [a, c, b] };
            mesh.1.extend(order.map(|i| base + i as u32));
        }
    }
}

/// A face whose texture coordinates are its metres on the plane it lies nearest.
pub(crate) fn plain_face(mesh: &mut Mesh, corners: [Vec3; 4], out: Vec3) {
    face(mesh, corners, corners.map(|p| planar_uv(p.to_array(), out.to_array())), out);
}

/// The outline of a pitched roof's top over a slab `across` metres wide whose eaves run out `low` and
/// `high` past its two sides: (distance across from the slab's low side, height over the slab),
/// from one eave to the other. Everywhere over the slab the covering's underside is at or over it.
fn outline(shape: &RoofShape, across: f32, low: f32, high: f32) -> Vec<(f32, f32)> {
    let rise = shape.rise_m;
    match shape.form {
        RoofForm::Flat => Vec::new(),
        RoofForm::Gable => {
            let half = across * 0.5;
            let slope = (rise - COVER_M) / half;
            vec![(-low, COVER_M - slope * low), (half, rise), (across + high, COVER_M - slope * high)]
        }
        RoofForm::Shed => {
            let slope = (rise - COVER_M) / across;
            vec![(-low, COVER_M - slope * low), (across + high, rise + slope * high)]
        }
        RoofForm::Barrel => {
            // The arc through both eaves and the crown: the radius from half its chord and its rise.
            let (half, up) = ((across + low + high) * 0.5, rise - COVER_M);
            let r = (half * half + up * up) / (2.0 * up);
            let reach = crate::det_math::asin((half / r).clamp(-1.0, 1.0));
            (0..=BARREL_FLATS)
                .map(|k| {
                    let a = reach * (2.0 * k as f32 / BARREL_FLATS as f32 - 1.0);
                    (half - low + r * crate::det_math::sin(a), COVER_M + up - r * (1.0 - crate::det_math::cos(a)))
                })
                .collect()
        }
    }
}

/// One slab's roof in `shape`, or nothing for a slab that is no roof. A slab that carries half of a wider
/// roof (`FloorSlab::climbs`) wears that half, one slope up to the line, in place of `shape`.
fn roof_on(slab: &FloorSlab, shape: &RoofShape, colour: [f32; 3]) -> Vec<ShellGroup> {
    let Some((ex0, ez0, ex1, ez1)) = slab.roof_eaves else { return Vec::new() };
    let half = slab.climbs.map(|up| RoofShape { id: shape.id.clone(), form: RoofForm::Shed, rise_m: up.abs() });
    let shape = half.as_ref().unwrap_or(shape);
    // Its high side is the low x one: counted across from there.
    let from_high = slab.climbs.is_some_and(|up| up < 0.0);
    let (x0, z0, x1, z1) = slab.rect();
    let base = slab.top;
    let (mut cover, mut trim, mut walls): (Mesh, Mesh, Mesh) = Default::default();

    if shape.form == RoofForm::Flat {
        // The covering lies inside a raised edge that runs round the slab's eaves.
        let (x0, z0, x1, z1) = (x0 - ex0, z0 - ez0, x1 + ex1, z1 + ez1);
        let y = base + FLAT_FILL_M;
        let top = [Vec3::new(x0, y, z0), Vec3::new(x1, y, z0), Vec3::new(x1, y, z1), Vec3::new(x0, y, z1)];
        plain_face(&mut cover, top, Vec3::Y);
        let h = EDGE_M * 0.5;
        for (a, b) in [
            ((x0, z0 + h), (x1, z0 + h)),
            ((x1 - h, z0 + EDGE_M), (x1 - h, z1 - EDGE_M)),
            ((x1, z1 - h), (x0, z1 - h)),
            ((x0 + h, z1 - EDGE_M), (x0 + h, z0 + EDGE_M)),
        ] {
            merge(&mut trim, metre_box(Vec3::new(a.0, 0.0, a.1), Vec3::new(b.0, 0.0, b.1), base, shape.rise_m, EDGE_M));
        }
        // The eaves' underside, seen from the garden.
        let under = [Vec3::new(x0, base, z0), Vec3::new(x1, base, z0), Vec3::new(x1, base, z1), Vec3::new(x0, base, z1)];
        plain_face(&mut trim, under, Vec3::NEG_Y);
    } else {
        // Along the slab's longer side (the ridge; a half's is its line, which runs along z) and across it, in
        // the body's metres.
        let along_z = half.is_some() || z1 - z0 >= x1 - x0;
        let at = |s: f32, c: f32, y: f32| match (along_z, from_high) {
            (true, true) => Vec3::new(x1 - c, base + y, z0 + s),
            (true, false) => Vec3::new(x0 + c, base + y, z0 + s),
            (false, _) => Vec3::new(x0 + s, base + y, z0 + c),
        };
        let (length, across) = if along_z { (z1 - z0, x1 - x0) } else { (x1 - x0, z1 - z0) };
        let (low, high, near, far) = match (along_z, from_high) {
            (true, true) => (ex1, ex0, ez0, ez1),
            (true, false) => (ex0, ex1, ez0, ez1),
            (false, _) => (ez0, ez1, ex0, ex1),
        };
        let dir = |s: f32, c: f32, y: f32| at(s, c, y) - at(0.0, 0.0, 0.0);
        let top = outline(shape, across, low, high);
        let (s0, s1) = (-near, length + far);

        // Each flat's own upward normal, and at a curve's corners the two beside it shared.
        let flat = |k: usize| {
            let ((c0, y0), (c1, y1)) = (top[k], top[k + 1]);
            dir(0.0, -(y1 - y0), c1 - c0).normalize_or_zero()
        };
        let last = top.len() - 2;
        let corner = |k: usize| (flat(k.saturating_sub(1)) + flat(k.min(last))).normalize_or_zero();
        let mut run = 0.0;
        for k in 0..=last {
            let ((c0, y0), (c1, y1)) = (top[k], top[k + 1]);
            let len = glam::Vec2::new(c1 - c0, y1 - y0).length();
            let corners = [at(s0, c0, y0), at(s1, c0, y0), at(s1, c1, y1), at(s0, c1, y1)];
            let uv = [[s0, run], [s1, run], [s1, run + len], [s0, run + len]];
            let normals = if shape.form == RoofForm::Barrel { [corner(k), corner(k), corner(k + 1), corner(k + 1)] } else { [flat(k); 4] };
            smooth_face(&mut cover, corners, uv, normals);
            let d = COVER_M;
            plain_face(&mut trim, [at(s0, c0, y0 - d), at(s1, c0, y0 - d), at(s1, c1, y1 - d), at(s0, c1, y1 - d)], -flat(k));
            // The covering's edge at each end.
            for (s, out) in [(s0, dir(-1.0, 0.0, 0.0)), (s1, dir(1.0, 0.0, 0.0))] {
                plain_face(&mut trim, [at(s, c0, y0 - d), at(s, c0, y0), at(s, c1, y1), at(s, c1, y1 - d)], out);
            }
            // The wall under this flat at each end of the slab, from the slab up to the covering.
            let (w0, w1) = (c0.max(0.0), c1.min(across));
            if w1 > w0 + 1e-4 {
                let y_at = |c: f32| (y0 + (y1 - y0) * (c - c0) / (c1 - c0) - d).max(0.0);
                for (s, out) in [(0.0, dir(-1.0, 0.0, 0.0)), (length, dir(1.0, 0.0, 0.0))] {
                    plain_face(&mut walls, [at(s, w0, 0.0), at(s, w0, y_at(w0)), at(s, w1, y_at(w1)), at(s, w1, 0.0)], out);
                }
            }
            run += len;
        }
        // The two eaves' edges, and the wall under a high side (a shed roof's).
        for ((c, y), side, out) in [(top[0], 0.0, dir(0.0, -1.0, 0.0)), (top[last + 1], across, dir(0.0, 1.0, 0.0))] {
            // A half's high side is no edge: the other half goes on from there.
            if half.is_some() && side > 0.0 {
                continue;
            }
            plain_face(&mut trim, [at(s0, c, y - COVER_M), at(s0, c, y), at(s1, c, y), at(s1, c, y - COVER_M)], out);
            let up = if shape.form == RoofForm::Shed && side > 0.0 { shape.rise_m - COVER_M } else { 0.0 };
            if up > 1e-3 {
                plain_face(&mut walls, [at(0.0, side, 0.0), at(0.0, side, up), at(length, side, up), at(length, side, 0.0)], out);
            }
        }
    }
    [(ShellPart::Roof, cover), (ShellPart::Trim, trim), (ShellPart::Walls, walls)]
        .into_iter()
        .filter(|(_, m)| !m.1.is_empty())
        .map(|(part, (vertices, indices))| ShellGroup { part, vertices, indices, colour, floor: None })
        .collect()
}

/// A solid piece of timber along `a` to `b`, its texture coordinates in metres: its six faces, each
/// looking out (`wall_box` draws each from both sides, for a room behind it).
pub(crate) fn metre_box(a: Vec3, b: Vec3, base: f32, height: f32, thickness: f32) -> Mesh {
    let mut m = Mesh::default();
    let u = (b - a).normalize_or_zero();
    let side = Vec3::new(-u.z, 0.0, u.x) * (thickness * 0.5);
    let (foot, top) = (Vec3::Y * base, Vec3::Y * (base + height));
    let ring = [a - side, a + side, b + side, b - side];
    plain_face(&mut m, ring.map(|p| p + top), Vec3::Y);
    plain_face(&mut m, ring.map(|p| p + foot), Vec3::NEG_Y);
    for (k, out) in [(0, -u), (1, side), (2, u), (3, -side)] {
        let (p, q) = (ring[k], ring[(k + 1) % 4]);
        plain_face(&mut m, [p + foot, q + foot, q + top, p + top], out.normalize_or_zero());
    }
    m
}

/// Every vertex's texture coordinates set to its metres on the plane it faces, for a look drawn from
/// them (data/ship/looks.ron): a wall's own run from 0 to 1 over each face.
pub fn in_metres(vertices: &mut [Vertex]) {
    for v in vertices {
        v.uv = planar_uv(v.position, v.normal);
    }
}

/// One flat triangle of a drawing of the house (`HomeStructure::house_facets`): its corners in the
/// body's own metres, the way it faces, and its colour in linear light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Facet {
    pub corners: [Vec3; 3],
    pub normal: Vec3,
    pub rgb: [f32; 3],
}

/// How far round the house a drawing of it reaches, metres: its eaves and its frames, not the
/// greenhouses beside it.
const ROUND_HOUSE_M: f32 = 0.7;

/// The rooms seen through a window of that drawing, in linear light: dark, as a room is by day.
const ROOM_RGB: [f32; 3] = [0.03, 0.03, 0.035];

impl HomeStructure {
    /// Whether this home is built as `other` is, whatever its finishes, its spawn point and the fence round its garden: false once its
    /// person has changed a wall, a door or a lamp in the build editor. Corners are compared on the grid
    /// a rebuild puts them on.
    pub fn same_plan(&self, other: &HomeStructure) -> bool {
        let plan = |h: &HomeStructure| {
            let mut h = HomeStructure { finishes: Default::default(), spawn: None, ..h.clone() };
            h.put_fence(false);
            for w in h.walls.iter_mut() {
                (w.a, w.b) = (quantize_corner(w.a), quantize_corner(w.b));
            }
            ron::to_string(&h).unwrap_or_default()
        };
        plan(self) == plan(other)
    }

    /// Whether this body has a house whose outside can be finished: a roof, or walls marked as the
    /// house's. A cabin aboard has neither.
    pub fn has_a_house(&self) -> bool {
        self.floors.iter().any(|s| s.roof_eaves.is_some()) || self.walls.iter().any(|w| w.part == ShellPart::Walls)
    }

    /// THE HOUSE AS IT IS FINISHED, for a drawing of it on a page: its outside walls, frames and roof as
    /// `generate_meshes_open` makes them, in the average colours of what its person picked
    /// (`HomeStructure::finishes`), the greenhouses and the garden left out. The same geometry as the
    /// world's, so the drawing cannot show a house the world does not.
    pub fn house_facets(&self, finishing: &crate::home_variety::Finishing) -> Vec<Facet> {
        let roofs: Vec<&FloorSlab> = self.floors.iter().filter(|s| s.roof_eaves.is_some()).collect();
        let finish = finishing.of_design(self);
        type Rect = (f32, f32, f32, f32);
        let house: Vec<Rect> = roofs.iter().map(|r| r.rect()).collect();
        let within = |rects: &[Rect], (x, z): (f32, f32), by: f32| rects.iter().any(|&(x0, z0, x1, z1)| x > x0 - by && x < x1 + by && z > z0 - by && z < z1 + by);
        // The floors upstairs that stand out from under the roof: balconies.
        let middle = |s: &FloorSlab| ((s.a.0 + s.b.0) * 0.5, (s.a.1 + s.b.1) * 0.5);
        let balconies: Vec<Rect> = self
            .floors
            .iter()
            .filter(|s| s.greenhouse.is_none() && s.top > 1.0 && !within(&house, middle(s), 0.0) && within(&house, middle(s), ROUND_HOUSE_M))
            .map(|s| s.rect())
            .collect();
        let mut out: Vec<Facet> = Vec::new();
        let mut add = |m: &Mesh, rgb: [f32; 3], round: (&[Rect], f32)| {
            for t in m.1.chunks_exact(3) {
                let v = [m.0[t[0] as usize], m.0[t[1] as usize], m.0[t[2] as usize]];
                let corners = v.map(|p| Vec3::from(p.position));
                let mid = (corners[0] + corners[1] + corners[2]) / 3.0;
                if within(round.0, (mid.x, mid.z), round.1) {
                    out.push(Facet { corners, normal: Vec3::from(v[0].normal), rgb });
                }
            }
        };
        let rgb = |part: ShellPart, own: [f32; 3]| finish.as_ref().map_or(own, |f| finishing.colour_of(f, part, own));
        let (all, balcony) = ((house.as_slice(), ROUND_HOUSE_M), (balconies.as_slice(), 0.1));
        for g in self.bake_shell(&[], false).opaque {
            let (part, own) = (g.part, g.colour);
            let mesh = (g.vertices, g.indices);
            match part {
                ShellPart::Walls => {
                    let (outside, inside) = outside_faces(&mesh, &roofs);
                    add(&outside, rgb(part, own), all);
                    add(&inside, ROOM_RGB, all);
                }
                // A balcony's floor and posts, and its rail.
                ShellPart::Fixed | ShellPart::Screen => add(&mesh, rgb(part, own), balcony),
                ShellPart::Fence | ShellPart::Trim | ShellPart::Roof | ShellPart::Flowers => {}
            }
        }
        // The house's own frames: the shell's painted pieces hold the greenhouses' posts beside it as well.
        let flowers = finish.as_ref().and_then(|f| finishing.flowers(f)).map_or_else(Vec::new, |row| self.bake_flowers(row, true));
        for g in self.outside_frames().into_iter().chain(flowers) {
            add(&(g.vertices, g.indices), rgb(g.part, g.colour), all);
        }
        // Its floor, so that no window shows the grass it stands on.
        for &(x0, z0, x1, z1) in &house {
            let mid = (z0 + z1) * 0.5;
            add(&metre_box(Vec3::new(x0, 0.0, mid), Vec3::new(x1, 0.0, mid), 0.0, 0.01, z1 - z0), ROOM_RGB, all);
        }
        let shape = finish.as_ref().and_then(|f| finishing.roof(f));
        for g in shape.into_iter().flat_map(|s| self.bake_roof(s)) {
            add(&(g.vertices, g.indices), rgb(g.part, g.colour), all);
        }
        // No roof picked, or one people walk on: the flat slab it is.
        let c = crate::home_structure::OPAQUE_CEILING_RGBA;
        for r in roofs.iter().filter(|r| shape.is_none() || self.walked_on(r)) {
            let (x0, z0, x1, z1) = r.rect();
            let thick = r.top - r.underside();
            let mid = (z0 + z1) * 0.5;
            add(&metre_box(Vec3::new(x0, 0.0, mid), Vec3::new(x1, 0.0, mid), r.underside(), thick, z1 - z0), [c[0], c[1], c[2]], all);
        }
        out
    }

    /// The roof coverings of this body in `shape`, one on each slab that is a roof
    /// (`FloorSlab::roof_eaves`), in the body's own metres: the covering, its painted edges and the
    /// walls carried up under it. Drawn beside `bake_shell`, whose slab it stands on. A roof people walk on
    /// (`walked_on`) has none: what lies in the room up there is its garden's.
    pub fn bake_roof(&self, shape: &RoofShape) -> Vec<ShellGroup> {
        // The walls carried up under it are the house's, or the body's own where it has none of its own.
        let house = self.walls.iter().find(|w| w.part == ShellPart::Walls).map_or(self.shell_material, |w| w.exposed_material());
        let c = Self::material_color(house);
        self.floors.iter().filter(|s| !self.walked_on(s)).flat_map(|s| roof_on(s, shape, [c[0], c[1], c[2]])).collect()
    }

    /// Whether `slab` is the floor of rooms from edge to edge (2026-12-25: the town hall's roof is a garden, home-grid.md 11.11).
    pub fn walked_on(&self, slab: &FloorSlab) -> bool {
        let (x0, z0, x1, z1) = slab.rect();
        let over = |a: f32, b: f32, from: f32, long: f32| (b.min(from + long) - a.max(from)).max(0.0);
        let on_it = self.zones.iter().filter(|z| (z.origin.1 - slab.top).abs() < 0.01);
        let laid: f32 = on_it.map(|z| over(x0, x1, z.origin.0, z.size.0) * over(z0, z1, z.origin.2, z.size.2)).sum();
        laid > 0.99 * (x1 - x0) * (z1 - z0)
    }

    /// The frames round the doors and windows of the house's outside walls (`ShellPart::Walls`): a
    /// jamb each side, a head, and a sill under a window, in the wall's own colour until the plot
    /// paints them.
    pub(crate) fn outside_frames(&self) -> Vec<ShellGroup> {
        let (wide, proud) = FRAME_M;
        let mut by_material: std::collections::BTreeMap<u32, Mesh> = std::collections::BTreeMap::new();
        for wall in self.walls.iter().filter(|w| w.part == ShellPart::Walls) {
            let (a, b) = (Vec3::new(wall.a.0, 0.0, wall.a.1), Vec3::new(wall.b.0, 0.0, wall.b.1));
            let u = (b - a).normalize_or_zero();
            let thick = wall.resolved_thickness() + 2.0 * proud;
            let mesh = by_material.entry(wall.exposed_material()).or_default();
            for o in &wall.openings {
                let lap = FRAME_LAP_M;
                let (from, to) = (o.at + lap, o.at + o.width - lap);
                let sill = if o.sill > 1e-3 { o.sill + lap } else { 0.0 };
                let (foot, head) = (wall.base + sill, wall.base + (o.sill + o.height).min(wall.height) - lap);
                let mut piece = |s0: f32, s1: f32, y0: f32, y1: f32| merge(mesh, metre_box(a + u * s0, a + u * s1, y0, y1 - y0, thick));
                let top = (head + wide).min(wall.top());
                piece(from - wide, from, foot, top);
                piece(to, to + wide, foot, top);
                if top > head + 1e-3 {
                    piece(from, to, head, top);
                }
                if o.sill > 1e-3 {
                    piece(from - wide, to + wide, foot - wide, foot);
                }
            }
        }
        by_material
            .into_iter()
            .filter(|(_, m)| !m.1.is_empty())
            .map(|(material, (vertices, indices))| {
                let c = Self::material_color(material);
                ShellGroup { part: ShellPart::Trim, vertices, indices, colour: [c[0], c[1], c[2]], floor: None }
            })
            .collect()
    }
}

/// The faces of the house's walls `g` that look outside, and those that look into the house: a face
/// looks into it when a third of a metre in front of it lies under one of `roofs`, the house's roof
/// slabs. What a person's own walls are parted by: the picked finish is on the outside alone, and the
/// rooms keep theirs.
pub(crate) fn outside_faces(g: &Mesh, roofs: &[&FloorSlab]) -> (Mesh, Mesh) {
    const AHEAD_M: f32 = 0.3;
    let (mut out, mut inside) = (Mesh::default(), Mesh::default());
    for t in g.1.chunks_exact(3) {
        let v = [g.0[t[0] as usize], g.0[t[1] as usize], g.0[t[2] as usize]];
        let mid = v.iter().fold(Vec3::ZERO, |s, p| s + Vec3::from(p.position)) / 3.0;
        let ahead = mid + Vec3::from(v[0].normal) * AHEAD_M;
        let to = if roofs.iter().any(|r| r.contains(ahead.x, ahead.z)) { &mut inside } else { &mut out };
        let base = to.0.len() as u32;
        to.0.extend(v);
        to.1.extend([base, base + 1, base + 2]);
    }
    (out, inside)
}

/// The pieces of `body`'s shell with its walls parted as `outside_faces` parts them: a face that looks into the house
/// is drawn in the design's own colour, whatever its plot finishes the walls in.
pub(crate) fn finished_outside(groups: Vec<ShellGroup>, body: &HomeStructure) -> Vec<ShellGroup> {
    let roofs: Vec<&FloorSlab> = body.floors.iter().filter(|s| s.roof_eaves.is_some()).collect();
    let mut out = Vec::new();
    for g in groups {
        if g.part != ShellPart::Walls {
            out.push(g);
            continue;
        }
        let (outside, inside) = outside_faces(&(g.vertices, g.indices), &roofs);
        for (part, (vertices, indices)) in [(ShellPart::Walls, outside), (ShellPart::Fixed, inside)] {
            if !indices.is_empty() {
                out.push(ShellGroup { part, vertices, indices, colour: g.colour, floor: None });
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "home_exterior_tests.rs"]
mod tests;
