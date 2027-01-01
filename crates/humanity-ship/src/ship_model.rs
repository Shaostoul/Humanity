//! THE WHOLE SHIP AS ONE SMALL MODEL (docs/design/spec-sheets.md, rung 1): a generated ship's plan made into
//! a `.glb` file in memory, for the picture on its spec sheet. The desktop app opens the bytes in its 3D view
//! (src/gui/model_view/) and the website the same file in its own (web/shared/model-view.js), so the two show
//! one ship. Nothing of the shape is written here: the surfaces are the ones the world draws the ship from
//! (`ship_gen::shell`), each in the colour its material has there (data/ship/drums.ron and looks.ron).
//!
//! COARSE ON PURPOSE. The world splits a surface finer the nearer you are; this has one level, some 65,000
//! triangles for the steel ship, because the whole ship fills a few hundred pixels. What the hull hides is left
//! out (data/ship/drums.ron's `small_model.leave_out`), and of the bars only the wide ones are there: the spokes
//! and the roof's gutters, not its thousands of ribs, which the glass carries as their share of its colour.
//!
//! THE FLOOR IS A MAP. No home is drawn as itself. The deck carries one picture, straight from above, of what
//! the ring's grid deals each cell: a home's lawn with a house on it, a park, a street, the herds' grass. It is
//! the plan's own list of cells (`RingGrid::cell_kinds`), so a ring dealt another way shows another floor.
//!
//! WHAT STANDS ROUND THE HULL (GitHub issue 220): the 39 leaves of film in the cup they stand in every day, with their solar cells and
//! their keels, the lotus of armor open, the still rings and the posts that carry them (`leaves_and_armor`). The world draws those with
//! shaders of their own; here each is a few flat-coloured sheets. Their numbers, ribs, rams and lights are not on it.
//!
//! THE FRAME. Metres, y up, the ship's middle at the zero, turned half round so that the open bow faces the
//! side the 3D view looks from.
//!
//! Every sine goes through `det_math`, so the file is the same bytes on every computer: the website's copy is
//! checked against it (crates/humanity-systems/src/ship_sheet_tests.rs).

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::det_math;
use crate::drums::Drums;
use crate::leaves_and_armor::{Color, Kind, LeavesAndArmor, ShipEdges};
use crate::pipe_materials::srgb_to_linear;
use crate::ship_gen::shell::{Cutaway, Face, Shell, ShellSurface, SurfaceShape};
use crate::ship_gen::sizing::{CellKind, RingGrid};
use crate::ship_gen::{GenData, GenRules, Shape, ShipPlan};
use crate::ship_looks::{Look, Pattern, ShipLooks};

/// How the small model is made (data/ship/drums.ron's `small_model`, whose comment says what each is).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmallModel {
    pub round: u32,
    pub across_a_vault: u32,
    pub bars_from_m: f64,
    pub leave_out: Vec<String>,
    pub floor_px: u32,
    pub floor: FloorLooks,
}

/// What the floor's map is coloured with: a material of data/ship/looks.ron each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloorLooks {
    pub street: String,
    /// A home's ground, and the house on it.
    pub home: String,
    pub house: String,
    /// A shared cell that is open land (a park, a commons), and one that is not (a stair, a shaft).
    pub park: String,
    pub built: String,
    /// The herds' grass.
    pub pasture: String,
}

impl SmallModel {
    /// Whether the numbers can be drawn with.
    pub fn check(&self) -> Result<(), String> {
        if !(8..=1024).contains(&self.round) || !(1..=64).contains(&self.across_a_vault) || self.bars_from_m <= 0.0 || !(256..=4096).contains(&self.floor_px) {
            return Err("small_model needs a round of 8 to 1024, an across_a_vault of 1 to 64, a bars_from_m above 0 and a floor_px of 256 to 4096".to_string());
        }
        Ok(())
    }
}

/// The share of a home's cell its house stands on, each way, and where it starts: near the street, the garden
/// behind it. A dot to read as a house, not a home's own walls.
const HOUSE_ALONG: std::ops::Range<f64> = 0.10..0.50;
const HOUSE_AROUND: std::ops::Range<f64> = 0.28..0.72;

/// The triangles drawn with one material.
#[derive(Default)]
struct Mesh {
    at: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

/// What a mesh is drawn with: a material, from both sides or one, and the floor's map of ring `Some(n)`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Skin {
    /// See-through ones last: they are drawn over the rest.
    glass: bool,
    material: String,
    both: bool,
    floor: Option<usize>,
}

/// The ship's frame turned and moved into the model's.
struct Frame {
    middle_x: f64,
}

impl Frame {
    fn at(&self, p: DVec3) -> [f32; 3] {
        [(self.middle_x - p.x) as f32, p.y as f32, -p.z as f32]
    }
    fn way(&self, n: DVec3) -> [f32; 3] {
        [-n.x as f32, n.y as f32, -n.z as f32]
    }
}

impl Mesh {
    /// A sheet of `nu` by `nv` rectangles: `point` gives each corner's place, normal and place on the map.
    fn sheet(&mut self, frame: &Frame, nu: u32, nv: u32, point: &dyn Fn(f64, f64) -> (DVec3, DVec3, [f32; 2])) {
        let first = self.at.len() as u32;
        let mut spots = Vec::with_capacity(((nu + 1) * (nv + 1)) as usize);
        for j in 0..=nv {
            for i in 0..=nu {
                let (p, n, uv) = point(i as f64 / nu as f64, j as f64 / nv as f64);
                spots.push((p, n));
                self.at.push(frame.at(p));
                self.normals.push(frame.way(n));
                self.uvs.push(uv);
            }
        }
        let on = |i: u32, j: u32| j * (nu + 1) + i;
        for j in 0..nv {
            for i in 0..nu {
                for t in [[on(i, j), on(i + 1, j), on(i + 1, j + 1)], [on(i, j), on(i + 1, j + 1), on(i, j + 1)]] {
                    let [a, b, c] = t.map(|k| spots[k as usize]);
                    let face = (b.0 - a.0).cross(c.0 - a.0);
                    // A disc's middle, where a rectangle closes to a triangle.
                    if face.length_squared() < 1e-12 {
                        continue;
                    }
                    // Turning half round keeps left and right, so the winding is the plan's own.
                    let t = if face.dot(a.1 + b.1 + c.1) >= 0.0 { t } else { [t[0], t[2], t[1]] };
                    self.indices.extend(t.map(|k| first + k));
                }
            }
        }
    }

    /// The rows `rows` of a leaf or a petal, `put` where it stands on the ship.
    fn skin(&mut self, frame: &Frame, s: &crate::leaves_and_armor::Skin, rows: std::ops::Range<usize>, put: &dyn Fn(DVec3) -> DVec3) {
        let (row, first, from) = (s.across + 1, self.at.len() as u32, rows.start);
        for i in rows.clone().chain([rows.end]) {
            for k in i * row..(i + 1) * row {
                self.at.push(frame.at(put(s.at[k])));
                self.normals.push(frame.way(s.out[k]));
                self.uvs.push([0.0; 2]);
            }
        }
        let on = |i: usize, j: usize| first + ((i - from) * row + j) as u32;
        for (i, j) in rows.flat_map(|i| (0..s.across).map(move |j| (i, j))) {
            self.indices.extend([on(i, j), on(i + 1, j), on(i + 1, j + 1), on(i, j), on(i + 1, j + 1), on(i, j + 1)]);
        }
    }

    /// A ring of four faces all round the ship, from `a` to `b` along it and from `r_in` to `r_out` off its middle line.
    fn hoop(&mut self, frame: &Frame, round: u32, (a, b): (f64, f64), (r_in, r_out): (f64, f64)) {
        for (from, to, nx, nr) in [((a, r_in), (b, r_in), 0.0, -1.0), ((a, r_out), (b, r_out), 0.0, 1.0), ((a, r_in), (a, r_out), -1.0, 0.0), ((b, r_in), (b, r_out), 1.0, 0.0)] {
            self.sheet(frame, round, 1, &|u, v| {
                let p = round_the_axis(from.0 + (to.0 - from.0) * v, from.1 + (to.1 - from.1) * v, TAU * u);
                (p, round_the_axis(nx, nr, TAU * u), [0.0; 2])
            });
        }
    }

    /// A flat four-sided face.
    fn quad(&mut self, frame: &Frame, q: [DVec3; 4], normal: DVec3) {
        self.sheet(frame, 1, 1, &|u, v| (q[0].lerp(q[1], u).lerp(q[3].lerp(q[2], u), v), normal, [0.0; 2]));
    }

    /// A box `half` metres each way along three directions square to each other.
    fn block(&mut self, frame: &Frame, middle: DVec3, half: [DVec3; 3]) {
        for k in 0..3 {
            let (n, a, b) = (half[k], half[(k + 1) % 3], half[(k + 2) % 3]);
            for side in [1.0, -1.0] {
                let c = middle + n * side;
                self.quad(frame, [c - a - b, c + a - b, c + a + b, c - a + b], n.normalize() * side);
            }
        }
    }
}

/// The place `r` out from the axis and `turn` radians round it from straight down, `x` along it.
fn round_the_axis(x: f64, r: f64, turn: f64) -> DVec3 {
    let (s, c) = det_math::sin_cos(turn);
    DVec3::new(x, -r * c, r * s)
}

/// How many pieces a surface is drawn with, round and along.
fn pieces(shape: &SurfaceShape, set: &SmallModel) -> (u32, u32) {
    let part = |turn: f64| ((set.round as f64 * turn / TAU).ceil() as u32).max(1);
    match *shape {
        SurfaceShape::Revolved { theta0, theta1, .. } | SurfaceShape::Leaning { theta0, theta1, .. } => (part(theta1 - theta0), 1),
        SurfaceShape::RoundVault { theta0, theta1, .. } | SurfaceShape::FrontGlass { theta0, theta1, .. } => (part(theta1 - theta0), set.across_a_vault),
        SurfaceShape::Vaults { first, last, .. } => ((last - first) as u32 * set.across_a_vault, 1),
        SurfaceShape::Ball { .. } => (24, 16),
        SurfaceShape::Flat { .. } | SurfaceShape::Walls { .. } | SurfaceShape::Members { .. } => (1, 1),
    }
}

/// [`glb`] with the looks and the rules of `data_dir`.
pub fn load_glb(data_dir: &std::path::Path, plan: &ShipPlan, hull: &str) -> Result<Vec<u8>, String> {
    glb(plan, hull, &GenData::load(data_dir)?.rules, &Drums::load(data_dir)?, &ShipLooks::load(data_dir)?, Some(&LeavesAndArmor::load(data_dir).0))
}

/// The whole ship of `plan` as a `.glb` file. `hull` is its order's hull material; `outside`, what stands round its hull (None: the hull alone).
pub fn glb(plan: &ShipPlan, hull: &str, rules: &GenRules, drums: &Drums, looks: &ShipLooks, outside: Option<&LeavesAndArmor>) -> Result<Vec<u8>, String> {
    let set = &drums.small_model;
    let look_of = |role: &str, face: Face| looks.of(&drums.face_material(role, 1.0, hull, face).0);
    let hidden = |role: &str| set.leave_out.iter().any(|r| r == role) || looks.of(&drums.material_of(role, 1.0, hull).0).pattern == Pattern::Void;
    let shell = Shell::of_without(plan, Cutaway::Whole, 2, &hidden);
    let (x0, x1, _) = plan.extent();
    let frame = Frame { middle_x: (x0 + x1) / 2.0 };
    // The floors that differ: a ship's rings are all dealt alike, so they share one map.
    let mut floors: Vec<&RingGrid> = Vec::new();
    let mut floor_of = Vec::new();
    for ring in &plan.rings {
        let n = floors.iter().position(|g| **g == ring.grid).unwrap_or_else(|| {
            floors.push(&ring.grid);
            floors.len() - 1
        });
        floor_of.push(n);
    }
    let mut meshes: BTreeMap<Skin, Mesh> = BTreeMap::new();
    let skin = |look: &Look, both: bool, floor: Option<usize>| Skin { glass: look.alpha < 1.0, material: look.material.clone(), both, floor };

    for s in &shell.surfaces {
        // Bars, which the world builds one by one as you come near: the wide ones are drawn below.
        if matches!(s.shape, SurfaceShape::Members { .. }) {
            continue;
        }
        let role = plan.parts[s.part].role;
        let look = look_of(role, s.face);
        let ring = plan.ring_of(&plan.parts[s.part].id).filter(|_| look.pattern == Pattern::Homes);
        let mesh = meshes.entry(skin(look, s.two_sided, ring.map(|r| floor_of[r]))).or_default();
        if let SurfaceShape::Walls { first, last } = s.shape {
            for q in &shell.walls[first..last] {
                let mix = |c: &[DVec3; 4], u: f64, v: f64| c[0].lerp(c[1], u).lerp(c[3].lerp(c[2], u), v);
                mesh.sheet(&frame, 1, 1, &|u, v| (mix(&q.at, u, v), mix(&q.normals, u, v).normalize_or_zero(), [0.0; 2]));
            }
            continue;
        }
        let (nu, nv) = pieces(&s.shape, set);
        mesh.sheet(&frame, nu, nv, &|u, v| corner(s, u, v, ring.map(|r| (plan.rings[r].x0, plan.rings[r].x1))));
    }
    for part in &plan.parts {
        if hidden(part.role) {
            continue;
        }
        let look = look_of(part.role, Face::Outer);
        match part.shape {
            // The spokes and their lifts: one box each.
            Shape::BarsAround { x0, x1, r_in, r_out, count, width_m } if width_m >= set.bars_from_m => {
                let mesh = meshes.entry(skin(look, false, None)).or_default();
                for k in 0..count {
                    let turn = TAU * k as f64 / count as f64;
                    let out = round_the_axis(0.0, 1.0, turn);
                    let half = [DVec3::X * ((x1 - x0) / 2.0), out * ((r_out - r_in) / 2.0), DVec3::X.cross(out) * (width_m / 2.0)];
                    mesh.block(&frame, DVec3::X * ((x0 + x1) / 2.0) + out * ((r_in + r_out) / 2.0), half);
                }
            }
            // The gutters of a roof whose vaults run round the ring: a hoop each, of its four sides.
            Shape::RingsAlong { x0, pitch_m, count, width_m, r_in, r_out } if width_m >= set.bars_from_m => {
                let mesh = meshes.entry(skin(look, false, None)).or_default();
                for k in 0..count {
                    let a = x0 + k as f64 * pitch_m;
                    mesh.hoop(&frame, set.round, (a, a + width_m), (r_in, r_out));
                }
            }
            _ => {}
        }
    }
    let mut coats = BTreeMap::new();
    if let (Some(outside), Some(edges)) = (outside, edges_of(plan)) {
        round_the_hull(outside, &edges, &frame, set.round, &mut meshes, &mut coats);
    }
    let maps = floors.iter().map(|g| png(&floor_map(g, rules, set, looks))).collect::<Result<Vec<_>, _>>()?;
    Ok(write_glb(&meshes, looks, &coats, &maps))
}

/// The colour of something that no material of looks.ron is: linear, with how much it hides; how metallic and how rough it is.
struct Coat {
    colour: [f32; 4],
    metallic: f32,
    roughness: f32,
}

/// The sizes of the ship of `plan` that its leaves, armor and still rings stand on, as the world has them (engine/zone_view.rs). None: it has
/// no ring.
fn edges_of(plan: &ShipPlan) -> Option<ShipEdges> {
    let r = plan.rings.first()?;
    let drums = plan.rings.iter().map(|r| (r.x0, r.x1)).collect();
    Some(ShipEdges { blocks: r.grid.blocks as u32, floor_r: r.radius_m, hull_r: r.hull_radius_m, drums, spine: None, disc: None })
}

/// How many pieces a leaf and a petal of armor are drawn with, along and across (an even number: the keel runs down the middle).
const LEAF_PIECES: (usize, usize) = (20, 6);
const PETAL_PIECES: (usize, usize) = (12, 4);
/// Of the posts and axles only the long ones, metres: the rest is less than a pixel.
const BAR_FROM_M: f64 = 100.0;

/// What stands round the hull: the leaves as they stand every day, the lotus of armor open, the still rings, and the posts of both.
fn round_the_hull(o: &LeavesAndArmor, edges: &ShipEdges, frame: &Frame, round: u32, meshes: &mut BTreeMap<Skin, Mesh>, coats: &mut BTreeMap<String, Coat>) {
    let (flower, armor, film, metal) = (&o.flower, &o.armor, &o.look.natural.film, &o.look.natural.metal);
    let rings = edges.still_rings(o.ring.gap_m);
    let (Some(&bow), Some(&stern)) = (rings.first(), rings.last()) else { return };
    // FILM AS THIS SIMPLE PICTURE CAN SHOW IT: what it throws back, and the share of what goes through it that is thrown to all sides, so that
    // a leaf is amber from both its faces; what is left goes straight through, and hides so much less of what is behind.
    let see_through = |back: Color, through: Color| {
        let colour = [(back.0, through.0), (back.1, through.1), (back.2, through.2)].map(|(b, t)| (b + film.haze * t).min(1.0));
        let light = 0.2126 * through.0 + 0.7152 * through.1 + 0.0722 * through.2;
        Coat { colour: [colour[0], colour[1], colour[2], 1.0 - light * (1.0 - film.haze)], metallic: 0.0, roughness: 0.4 }
    };
    let solid = |c: Color, metallic: f32, roughness: f32| Coat { colour: [c.0, c.1, c.2, 1.0], metallic, roughness };
    coats.insert("leaf_film".into(), see_through(film.film_back, film.film));
    coats.insert("leaf_solar_cells".into(), see_through(film.cells_back, film.cells));
    coats.insert("leaf_keel_carbon".into(), solid(film.carbon, 0.0, 0.5));
    coats.insert("armor_steel".into(), solid(metal.steel, 0.6, metal.rough.1));
    let skin = |material: &str, glass: bool, both: bool| Skin { glass, material: material.into(), both, floor: None };

    let scale = flower.scale(edges.blocks);
    let put = |p: DVec3| p * scale + DVec3::X * stern;
    let turn = flower.turn_deg(flower.position(&flower.every_day).unwrap_or(0.0));
    for crown in 0..flower.crowns.len() {
        let rows: Vec<_> = flower.rows(crown, flower.whole(crown, turn), LEAF_PIECES.0).collect();
        let cells = rows.iter().take_while(|r| flower.drawn_out(crown, r.along) < flower.film.cells_to_m).count().min(LEAF_PIECES.0);
        for leaf in 0..flower.leaves as usize {
            let s = flower.skin(crown, leaf, turn, LEAF_PIECES.0, LEAF_PIECES.1);
            meshes.entry(skin("leaf_solar_cells", true, true)).or_default().skin(frame, &s, 0..cells, &put);
            meshes.entry(skin("leaf_film", true, true)).or_default().skin(frame, &s, cells..LEAF_PIECES.0, &put);
            // The keel on the star's side, which is the stern's: an edge as deep as it is there, its two sides meeting the film.
            let keel = meshes.entry(skin("leaf_keel_carbon", false, true)).or_default();
            let ribs: Vec<[DVec3; 3]> = (0..=LEAF_PIECES.0)
                .map(|i| {
                    let mid = i * (LEAF_PIECES.1 + 1) + LEAF_PIECES.1 / 2;
                    let (at, out) = (s.at[mid], if s.out[mid].x < 0.0 { -s.out[mid] } else { s.out[mid] });
                    let side = (s.at[mid + 1] - s.at[mid - 1]).normalize_or_zero() * flower.keel_half_m(crown, rows[i].along);
                    [at - side, at + out * flower.keel_deep_m(crown, rows[i].along), at + side].map(put)
                })
                .collect();
            for (a, b) in ribs.iter().zip(&ribs[1..]) {
                for k in 0..2 {
                    let q = [a[k], a[k + 1], b[k + 1], b[k]];
                    keel.quad(frame, q, (q[1] - q[0]).cross(q[3] - q[0]).normalize_or_zero());
                }
            }
        }
    }

    let scale = armor.scale(edges.blocks);
    let mesh = meshes.entry(skin("armor_steel", false, true)).or_default();
    for (row, petal) in (0..armor.rows.len()).flat_map(|row| (0..armor.petals as usize).map(move |petal| (row, petal))) {
        mesh.skin(frame, &armor.skin(row, petal, 0.0, 0.0, PETAL_PIECES.0, PETAL_PIECES.1), 0..PETAL_PIECES.0, &|p| p * scale + DVec3::X * bow);
    }

    // The still rings, each where its inner face is (two drums close to each other have none between them), and the posts on them.
    let mesh = meshes.entry(skin("armor_steel", false, false)).or_default();
    for h in o.hoops(edges).iter().filter(|h| h.drum.is_none() && h.kind == Kind::RingIn) {
        mesh.hoop(frame, round, (h.from.0.min(h.to.0), h.from.0.max(h.to.0)), o.ring.edges_m(edges.floor_r));
    }
    for b in o.bars(edges, 0.0).iter().filter(|b| matches!(b.kind, Kind::Leg | Kind::Axle) && (b.b - b.a).length() > BAR_FROM_M) {
        let (along, side) = ((b.b - b.a) / 2.0, b.side.normalize_or_zero());
        // Square to the bar, for a leg leans.
        let way = along.normalize_or_zero();
        let side = (side - way * side.dot(way)).normalize_or_zero();
        mesh.block(frame, (b.a + b.b) / 2.0, [along, side * b.half.0, way.cross(side) * b.half.1]);
    }
}

/// A corner of a surface: its place, its normal, and where it is on its ring's map (`ring`: where that ring starts
/// and ends along the axis).
fn corner(s: &ShellSurface, u: f64, v: f64, ring: Option<(f64, f64)>) -> (DVec3, DVec3, [f32; 2]) {
    let p = s.point(u, v);
    let uv = match (ring, s.shape) {
        (Some((a, b)), SurfaceShape::Revolved { theta0, theta1, .. }) => [((theta0 + (theta1 - theta0) * u) / TAU) as f32, ((p.x - a) / (b - a)) as f32],
        _ => [0.0; 2],
    };
    (p, s.shape_normal(u, v) * s.facing, uv)
}

/// A look's colour and how much it hides, as seen from too far off to tell its lines from its plates: each takes its
/// share. Linear, 0 to 1.
fn far_colour(look: &Look) -> [f32; 4] {
    let linear = |c: (u8, u8, u8)| [c.0, c.1, c.2].map(srgb_to_linear);
    let (first, second) = (linear(look.colour), linear(look.second.unwrap_or(look.colour)));
    let share = match look.pattern {
        Pattern::Plates | Pattern::Grid => {
            let way = |line: u32, size: f64| 1.0 - (line as f64 / 1000.0 / size).clamp(0.0, 1.0);
            (1.0 - way(look.line_mm.0, look.size_m.0) * way(look.line_mm.1, look.size_m.1)) as f32
        }
        Pattern::Mottle | Pattern::Homes | Pattern::Lawn | Pattern::Stripes => 0.5,
        Pattern::Smooth | Pattern::Void => 0.0,
    };
    // The lines hide all that is behind them; the panes, their own alpha.
    let (lines, panes) = (share, (1.0 - share) * look.alpha);
    let all = (lines + panes).max(1e-6);
    let mixed = |i: usize| (second[i] * lines + first[i] * panes) / all;
    [mixed(0), mixed(1), mixed(2), all.min(1.0)]
}

/// A ring's floor from straight above: `floor_px` across for the whole way round, and as many down as keep its
/// proportions. Row 0 is the ring's fore end; column 0 starts straight down.
struct Map {
    width: u32,
    height: u32,
    rgb: Vec<u8>,
}

/// Samples each way in one pixel of the map, so a street narrower than a pixel is its share of it.
const SAMPLES: u32 = 4;

fn floor_map(grid: &RingGrid, rules: &GenRules, set: &SmallModel, looks: &ShipLooks) -> Map {
    let round_m = TAU * grid.radius_m;
    let width = set.floor_px;
    let height = ((width as f64 * grid.length_m / round_m).round() as u32).max(1);
    let colour = |id: &str| {
        let c = far_colour(looks.of(id));
        [c[0], c[1], c[2]]
    };
    let f = &set.floor;
    let (street, home, house, park, built, pasture) = (colour(&f.street), colour(&f.home), colour(&f.house), colour(&f.park), colour(&f.built), colour(&f.pasture));
    let kinds: Vec<CellKind> = grid.cell_kinds(rules).into_iter().map(|(_, k)| k).collect();
    // Where a spot stands along the ring, or round it: which cell it is on and how far across it, or None for a street.
    // The same steps as `plot_floor::PlotFloor::spot`, from the grid itself.
    let per = rules.grid.block_cells.max(1) as u64;
    let along: Vec<Option<(u64, f64)>> = (0..height * SAMPLES)
        .map(|j| {
            let x = (j as f64 + 0.5) / (height * SAMPLES) as f64 * grid.length_m - grid.row_x(rules, 0);
            let pair = (x / grid.pair_pitch_m).floor();
            let row = (x - pair * grid.pair_pitch_m) / rules.grid.cell_along_m;
            (pair >= 0.0 && row < 2.0 && (pair as u64) < grid.pairs).then(|| (pair as u64 * 2 + row as u64, if row < 1.0 { row } else { 2.0 - row }))
        })
        .collect();
    let ways = grid.ways_round();
    let around: Vec<Option<(u64, f64)>> = (0..width * SAMPLES)
        .map(|i| {
            let s = ways.evened((i as f64 + 0.5) / (width * SAMPLES) as f64 * round_m) - grid.path_around_m / 2.0;
            let block = (s / grid.block_pitch_m).floor();
            let cell = (s - block * grid.block_pitch_m) / rules.grid.cell_around_m;
            (block >= 0.0 && cell < per as f64 && (block as u64) < grid.blocks).then(|| (block as u64 * per + cell as u64, cell.fract()))
        })
        .collect();
    let spot = |i: usize, j: usize| -> [f32; 3] {
        let (Some((row, a)), Some((col, b))) = (along[j], around[i]) else { return street };
        match kinds.get((row * grid.cells_around + col) as usize) {
            Some(CellKind::Home) if HOUSE_ALONG.contains(&a) && HOUSE_AROUND.contains(&b) => house,
            Some(CellKind::Home) => home,
            Some(CellKind::Shared(k)) if rules.shared_cells[*k].zone == "open_land" => park,
            Some(CellKind::Shared(_) | CellKind::Centre(_)) => built,
            Some(CellKind::Grass(_) | CellKind::Kept(_)) => pasture,
            None => street,
        }
    };
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0.0f32; 3];
            for n in 0..SAMPLES * SAMPLES {
                let c = spot((x * SAMPLES + n % SAMPLES) as usize, (y * SAMPLES + n / SAMPLES) as usize);
                (0..3).for_each(|i| sum[i] += c[i]);
            }
            rgb.extend(sum.map(|c| linear_to_srgb(c / (SAMPLES * SAMPLES) as f32)));
        }
    }
    Map { width, height, rgb }
}

/// Linear light to the 0 to 255 a picture file holds: the nearest step, found among the 256, so the file is the
/// same on every computer (a power function's last bit is not).
fn linear_to_srgb(c: f32) -> u8 {
    let (mut lo, mut hi) = (0u8, 255u8);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        // The line between a step and the next is halfway between their light.
        if (srgb_to_linear(mid) + srgb_to_linear(mid + 1)) / 2.0 < c {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

fn png(map: &Map) -> Result<Vec<u8>, String> {
    use image::ImageEncoder as _;
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new_with_quality(&mut out, image::codecs::png::CompressionType::Best, image::codecs::png::FilterType::Adaptive)
        .write_image(&map.rgb, map.width, map.height, image::ExtendedColorType::Rgb8)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// The meshes, their materials (a row of `coats`, or looks.ron's) and the floors' maps as one binary glTF 2.0 file.
fn write_glb(meshes: &BTreeMap<Skin, Mesh>, looks: &ShipLooks, coats: &BTreeMap<String, Coat>, maps: &[Vec<u8>]) -> Vec<u8> {
    use serde_json::{json, Value};
    let mut bin: Vec<u8> = Vec::new();
    let mut views: Vec<Value> = Vec::new();
    let mut view = |bytes: &[u8], target: Option<u32>| -> usize {
        while bin.len() % 4 != 0 {
            bin.push(0);
        }
        let mut v = json!({ "buffer": 0, "byteOffset": bin.len(), "byteLength": bytes.len() });
        if let Some(t) = target {
            v["target"] = json!(t);
        }
        bin.extend_from_slice(bytes);
        views.push(v);
        views.len() - 1
    };
    let (mut accessors, mut primitives, mut materials) = (Vec::<Value>::new(), Vec::<Value>::new(), Vec::<Value>::new());
    for (skin, m) in meshes.iter().filter(|(_, m)| !m.indices.is_empty()) {
        let floats = |rows: &mut dyn Iterator<Item = f32>| -> Vec<u8> { rows.flat_map(f32::to_le_bytes).collect() };
        let mut attribute = |bytes: Vec<u8>, kind: &str, ends: Option<([f32; 3], [f32; 3])>| -> usize {
            let mut a = json!({ "bufferView": view(&bytes, Some(34962)), "componentType": 5126, "count": m.at.len(), "type": kind });
            if let Some((min, max)) = ends {
                a["min"] = json!(min);
                a["max"] = json!(max);
            }
            accessors.push(a);
            accessors.len() - 1
        };
        let min = m.at.iter().fold([f32::MAX; 3], |a, p| [0, 1, 2].map(|i| a[i].min(p[i])));
        let max = m.at.iter().fold([f32::MIN; 3], |a, p| [0, 1, 2].map(|i| a[i].max(p[i])));
        let mut attributes = json!({
            "POSITION": attribute(floats(&mut m.at.iter().flatten().copied()), "VEC3", Some((min, max))),
            "NORMAL": attribute(floats(&mut m.normals.iter().flatten().copied()), "VEC3", None),
        });
        if skin.floor.is_some() {
            attributes["TEXCOORD_0"] = json!(attribute(floats(&mut m.uvs.iter().flatten().copied()), "VEC2", None));
        }
        let small = m.at.len() <= u16::MAX as usize;
        let bytes: Vec<u8> = if small { m.indices.iter().flat_map(|i| (*i as u16).to_le_bytes()).collect() } else { m.indices.iter().flat_map(|i| i.to_le_bytes()).collect() };
        accessors.push(json!({ "bufferView": view(&bytes, Some(34963)), "componentType": if small { 5123 } else { 5125 }, "count": m.indices.len(), "type": "SCALAR" }));
        primitives.push(json!({ "attributes": attributes, "indices": accessors.len() - 1, "material": materials.len() }));
        let of_look = |look: &Look| Coat { colour: far_colour(look), metallic: look.metallic, roughness: look.roughness };
        let coat = coats.get(&skin.material).map_or_else(|| of_look(looks.of(&skin.material)), |c| Coat { ..*c });
        let mut surface = json!({ "metallicFactor": coat.metallic, "roughnessFactor": coat.roughness });
        match skin.floor {
            Some(n) => surface["baseColorTexture"] = json!({ "index": n }),
            None => surface["baseColorFactor"] = json!(coat.colour),
        }
        let mut material = json!({ "name": skin.material, "pbrMetallicRoughness": surface, "doubleSided": skin.both });
        if skin.glass {
            material["alphaMode"] = json!("BLEND");
        }
        materials.push(material);
    }
    let images: Vec<Value> = maps.iter().map(|p| json!({ "bufferView": view(p, None), "mimeType": "image/png" })).collect();
    while bin.len() % 4 != 0 {
        bin.push(0);
    }
    let mut doc = json!({
        "asset": { "version": "2.0", "generator": "HumanityOS" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0 }],
        "meshes": [{ "primitives": primitives }],
        "materials": materials,
        "accessors": accessors,
        "bufferViews": views,
        "buffers": [{ "byteLength": bin.len() }],
    });
    if !images.is_empty() {
        doc["images"] = json!(images);
        // Round the ring the map starts again where it ends; along it, it stops.
        doc["samplers"] = json!([{ "wrapS": 10497, "wrapT": 33071 }]);
        doc["textures"] = (0..images.len()).map(|n| json!({ "source": n, "sampler": 0 })).collect();
    }
    let mut text = serde_json::to_vec(&doc).expect("a glTF document is plain JSON");
    while text.len() % 4 != 0 {
        text.push(b' ');
    }
    let mut out = b"glTF".to_vec();
    out.extend(2u32.to_le_bytes());
    out.extend(((12 + 8 + text.len() + 8 + bin.len()) as u32).to_le_bytes());
    for (kind, bytes) in [(b"JSON", &text), (b"BIN\0", &bin)] {
        out.extend((bytes.len() as u32).to_le_bytes());
        out.extend(kind);
        out.extend(bytes);
    }
    out
}

#[cfg(test)]
#[path = "ship_model_tests.rs"]
mod tests;
