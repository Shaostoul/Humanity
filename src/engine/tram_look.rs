//! WHAT A TRAM LOOKS LIKE (home-grid.md section 12.6): its car, its doors' leaves and the tunnel it runs
//! in, as boxes and one rounded roof made from the line's own numbers (`humanity_ship::tram::Car`), so a
//! car made longer or given another door in data/ship/shared_places.ron stays whole.
//!
//! Metres from the middle of the car's floor: x along the line, y up, z across it, the platform's side
//! the + side. Pure geometry; engine/trams.rs puts it on the GPU and in its place.

use std::f32::consts::FRAC_PI_2;

use glam::Vec3;
use humanity_core::vertex::Vertex;
use humanity_ship::tram::Car;

/// What a part is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Stuff {
    /// The car's painted sides, roof and ceiling.
    Paint,
    /// Its frame, its doors' edges and its running gear.
    Dark,
    Floor,
    Seat,
    /// Poles, rails and the track's.
    Metal,
    Lamp,
    Glass,
    Concrete,
}

impl Stuff {
    /// Its colour (linear, with how solid it is), and how metallic, rough and patterned it is
    /// (`Renderer::add_material_full`'s kinds: 0 with little roughness is plain, 1 metal, 2 concrete).
    pub fn look(self) -> ([f32; 4], f32, f32, f32, f32) {
        // theme-exempt: things in the world, not the screen's.
        match self {
            Stuff::Paint => ([0.78, 0.8, 0.8, 1.0], 0.0, 0.28, 0.0, 0.0),
            Stuff::Dark => ([0.035, 0.04, 0.05, 1.0], 0.1, 0.45, 0.0, 0.0),
            Stuff::Floor => ([0.1, 0.11, 0.12, 1.0], 0.1, 0.8, 0.0, 0.0),
            Stuff::Seat => ([0.03, 0.2, 0.24, 1.0], 0.1, 0.75, 0.0, 0.0),
            Stuff::Metal => ([0.6, 0.62, 0.64, 1.0], 0.9, 0.3, 0.0, 0.0),
            // As bright as a lit ceiling panel (renderer::light::GLOW_UNITS), which is what 2,200 lumens from
            // the tunnel lamp's 3 m by 10 cm come to.
            Stuff::Lamp => ([1.0, 0.96, 0.9, 1.0], 0.0, 0.4, 0.0, 1.0),
            Stuff::Glass => ([0.55, 0.7, 0.75, 0.16], 0.0, 0.05, 1.0, 0.0),
            Stuff::Concrete => ([0.3, 0.31, 0.33, 1.0], 0.0, 0.85, 2.0, 0.0),
        }
    }
}

pub(crate) type Shape = (Vec<Vertex>, Vec<u32>);

/// Parts gathered by what they are made of, a mesh each.
#[derive(Default)]
pub(crate) struct Parts(pub std::collections::BTreeMap<Stuff, Shape>);

impl Parts {
    fn block(&mut self, of: Stuff, x: (f32, f32), y: (f32, f32), z: (f32, f32)) {
        let (v, ix) = self.0.entry(of).or_default();
        crate::engine::plant_layout::push_box(v, ix, [x.0, y.0, z.0], [x.1, y.1, z.1]);
    }

    /// A flat face with its front the way `n` points, whichever way round its corners are given.
    fn face(&mut self, of: Stuff, corners: [Vec3; 4], normals: [Vec3; 4]) {
        let (v, ix) = self.0.entry(of).or_default();
        let base = v.len() as u32;
        for (p, n) in corners.iter().zip(normals) {
            v.push(Vertex { position: p.to_array(), normal: n.to_array(), uv: [p.x, p.y + p.z] });
        }
        let front = (corners[1] - corners[0]).cross(corners[2] - corners[0]).dot(normals[0]) >= 0.0;
        ix.extend(if front { [0, 1, 2, 2, 3, 0] } else { [0, 2, 1, 2, 0, 3] }.map(|k| base + k));
    }
}

/// Where a car's windows begin and end, metres over its floor, and its doors' height.
const SILL_M: f32 = 0.86;
const HEAD_M: f32 = 1.95;
const DOOR_M: f32 = 2.05;
/// How wide the posts between its windows are.
const POST_M: f32 = 0.14;
/// How round its roof's shoulders are.
const SHOULDER_M: f32 = 0.35;
/// Its floor over the rails: a low floor, level with the platform.
const OVER_RAIL_M: f32 = 0.35;

/// The car but for its doors.
pub(crate) fn car(c: &Car) -> Parts {
    let mut p = Parts::default();
    let (l, w, s, h) = (c.length_m * 0.5, c.width_m * 0.5, c.side_m, c.height_m);
    let roof = h + 0.12;
    p.block(Stuff::Floor, (-l + s, l - s), (-0.02, 0.0), (-w + s, w - s));
    p.block(Stuff::Dark, (-l, l), (-0.2, -0.02), (-w, w));
    for x in [-0.62 * l, 0.62 * l] {
        // A bogie: its frame and four wheels' worth of dark between the rails.
        p.block(Stuff::Dark, (x - 1.2, x + 1.2), (-OVER_RAIL_M + 0.02, -0.2), (-0.8, 0.8));
    }
    // The sides, bay by bay: solid up to the sill, a window, solid over it.
    let mut doors = c.doors_at_m.clone();
    doors.sort_by(f32::total_cmp);
    let door = c.door_width_m * 0.5;
    let whole = [(-l, l)];
    let between: Vec<(f32, f32)> = std::iter::once(-l).chain(doors.iter().map(|d| d + door)).zip(doors.iter().map(|d| d - door).chain([l])).collect();
    for (side, spans) in [(-1.0f32, &whole[..]), (1.0, &between[..])] {
        let z = if side < 0.0 { (-w, -w + s) } else { (w - s, w) };
        let pane = side * (w - s * 0.5);
        for &(a, b) in spans {
            p.block(Stuff::Paint, (a, b), (-0.2, SILL_M), z);
            p.block(Stuff::Paint, (a, b), (HEAD_M, roof - SHOULDER_M), z);
            let bays = ((b - a) / 2.6).round().max(1.0) as u32;
            for k in 0..=bays {
                let x = a + (b - a - POST_M) * k as f32 / bays as f32;
                p.block(Stuff::Dark, (x, x + POST_M), (SILL_M, HEAD_M), z);
            }
            p.block(Stuff::Glass, (a, b), (SILL_M, HEAD_M), (pane - 0.006, pane + 0.006));
        }
    }
    for d in &doors {
        p.block(Stuff::Paint, (d - door, d + door), (DOOR_M, roof - SHOULDER_M), (w - s, w));
        // A strip at the door's foot, to be seen from inside and out.
        p.block(Stuff::Metal, (d - door, d + door), (-0.02, 0.004), (w - s - 0.12, w));
    }
    // The ends: a wide window over a solid lower half, so a rider at the end sees the track ahead.
    for side in [-1.0f32, 1.0] {
        let x = if side < 0.0 { (-l, -l + s) } else { (l - s, l) };
        let pane = side * (l - s * 0.5);
        p.block(Stuff::Paint, x, (-0.2, SILL_M), (-w + s, w - s));
        p.block(Stuff::Dark, x, (HEAD_M, roof), (-w + s, w - s));
        p.block(Stuff::Glass, (pane - 0.006, pane + 0.006), (SILL_M, HEAD_M), (-w + s, w - s));
        // A pair of lamps low on each end.
        let out = side * (l + 0.012);
        for z in [-0.85f32, 0.85] {
            p.block(Stuff::Lamp, (out - 0.012, out + 0.012), (0.42, 0.52), (z - 0.18, z + 0.18));
        }
    }
    roof_of(&mut p, l, w, roof);
    p.block(Stuff::Paint, (-l + s, l - s), (h, h + 0.02), (-w + s, w - s));
    inside(&mut p, c, l - s, w - s, h);
    p
}

/// The roof: rounded shoulders and a flat top, open below, where the ceiling hides it.
fn roof_of(p: &mut Parts, l: f32, w: f32, top: f32) {
    const STEPS: u32 = 6;
    let r = SHOULDER_M;
    // Round one shoulder, across the top and round the other, as (point, normal) in the car's section.
    let shoulder = |side: f32, k: u32| {
        let a = FRAC_PI_2 * k as f32 / STEPS as f32;
        let n = Vec3::new(0.0, a.sin(), side * a.cos());
        (Vec3::new(0.0, top - r, side * (w - r)) + n * r, n)
    };
    let line: Vec<(Vec3, Vec3)> = (0..=STEPS).map(|k| shoulder(1.0, k)).chain((0..=STEPS).rev().map(|k| shoulder(-1.0, k))).collect();
    for s in line.windows(2) {
        let ((a, na), (b, nb)) = (s[0], s[1]);
        let x = Vec3::X * l;
        p.face(Stuff::Paint, [a - x, a + x, b + x, b - x], [na, na, nb, nb]);
        // The ends, closed under the curve.
        for side in [-1.0f32, 1.0] {
            let low = |v: Vec3| Vec3::new(side * l, HEAD_M, v.z);
            let n = [Vec3::X * side; 4];
            p.face(Stuff::Dark, [a + x * side, b + x * side, low(b), low(a)], n);
        }
    }
}

/// Seats, poles, the rails to hold and the lamps. `l` and `w`: half the room inside.
fn inside(p: &mut Parts, c: &Car, l: f32, w: f32, h: f32) {
    for b in c.benches() {
        // Its back is at the side it stands against.
        let far = b.lo.y < 0.0;
        let seats = ((b.hi.x - b.lo.x) / 0.52).floor().max(1.0);
        let wide = (b.hi.x - b.lo.x) / seats;
        let (back, front) = if far { (b.lo.y, b.hi.y) } else { (b.hi.y, b.lo.y) };
        let deep = |a: f32, z: f32| {
            let at = |t: f32| back + (front - back) * t;
            (at(a).min(at(z)), at(a).max(at(z)))
        };
        // On a dark box over the heaters, the cushion proud of it.
        p.block(Stuff::Dark, (b.lo.x, b.hi.x), (0.0, 0.36), deep(0.0, 0.8));
        for k in 0..seats as u32 {
            let x = (b.lo.x + wide * k as f32 + 0.015, b.lo.x + wide * (k + 1) as f32 - 0.015);
            p.block(Stuff::Seat, x, (0.36, 0.44), deep(0.08, 1.0));
            p.block(Stuff::Seat, x, (0.44, 0.84), deep(0.03, 0.18));
        }
    }
    let half = c.door_width_m * 0.5 + 0.12;
    let pole = |p: &mut Parts, x: f32, z: f32| p.block(Stuff::Metal, (x - 0.016, x + 0.016), (0.0, h), (z - 0.016, z + 0.016));
    for d in &c.doors_at_m {
        for x in [d - half, d + half] {
            pole(p, x, w - 0.42);
        }
        pole(p, *d, -0.15);
    }
    for z in [-0.62f32, 0.62] {
        p.block(Stuff::Metal, (-l + 0.3, l - 0.3), (h - 0.32, h - 0.29), (z - 0.015, z + 0.015));
        let n = (l / 1.5).ceil() as i32;
        for k in -n..=n {
            let x = k as f32 / n as f32 * (l - 0.32);
            p.block(Stuff::Metal, (x - 0.01, x + 0.01), (h - 0.3, h), (z - 0.01, z + 0.01));
        }
    }
    for z in CAR_LAMPS_Z {
        p.block(Stuff::Lamp, (-l + 0.2, l - 0.2), (h - 0.015, h + 0.005), (z - 0.06, z + 0.06));
    }
}

/// Where the lamp strips run along a car's ceiling, metres from its middle.
pub(crate) const CAR_LAMPS_Z: [f32; 2] = [-0.34, 0.34];
/// What each sends: some 100 lux on the car's floor from the two, before the walls send any back.
pub(crate) const CAR_LAMP_LUMENS: f32 = 3000.0;

/// One leaf of a car's door, its shut edge's foot at the origin and the leaf toward +x: a dark frame round
/// a tall pane.
pub(crate) fn leaf(c: &Car) -> Parts {
    let mut p = Parts::default();
    let (w, z) = (c.door_width_m * 0.5, (-0.018, 0.018));
    const EDGE: f32 = 0.06;
    for x in [(0.0, EDGE), (w - EDGE, w)] {
        p.block(Stuff::Dark, x, (0.01, DOOR_M), z);
    }
    for y in [(0.01, 0.4), (DOOR_M - 0.12, DOOR_M)] {
        p.block(Stuff::Paint, (EDGE, w - EDGE), y, z);
    }
    p.block(Stuff::Glass, (EDGE, w - EDGE), (0.4, DOOR_M - 0.12), (-0.005, 0.005));
    p
}

/// The tunnel's section, metres from the platforms' edge (z) and floor (y): two tracks' width.
const FAR_M: f32 = -6.3;
const NEAR_M: f32 = 0.3;
const BED_M: f32 = -0.5;
const TOP_M: f32 = 3.0;
const THICK_M: f32 = 0.3;
/// How long one repeat of the tunnel's fittings is.
pub(crate) const MODULE_M: f32 = 14.8;
/// Its lamps: how high on the far wall, how long, and how far apart.
pub(crate) const LAMP_Y_M: f32 = 2.35;
pub(crate) const LAMP_LONG_M: f32 = 3.0;
pub(crate) const LAMP_LUMENS: f32 = 2200.0;
pub(crate) const LAMP_EVERY_M: f32 = MODULE_M * 0.5;
pub(crate) const LAMP_Z_M: f32 = FAR_M + 0.14;

/// The tunnel as blocks, each its lowest and highest corner from the first stop's platform edge: the bed,
/// the far wall, the roof, the ends, the rails of both tracks, and the near wall between the platforms
/// (`platforms`: where each begins and ends along the line).
pub(crate) fn tunnel(x: (f32, f32), platforms: &[(f32, f32)], c: &Car, gap_m: f32) -> Vec<(Stuff, Vec3, Vec3)> {
    let mut out = Vec::new();
    let mut block = |of: Stuff, x: (f32, f32), y: (f32, f32), z: (f32, f32)| out.push((of, Vec3::new(x.0, y.0, z.0), Vec3::new(x.1, y.1, z.1)));
    let deep = (BED_M - THICK_M, TOP_M + 1.2);
    block(Stuff::Concrete, x, (BED_M - THICK_M, BED_M), (FAR_M, NEAR_M));
    block(Stuff::Concrete, x, deep, (FAR_M - THICK_M, FAR_M));
    // Its roof reaches the platform's own ceiling over the glass, and no farther.
    block(Stuff::Concrete, x, (TOP_M, deep.1), (FAR_M, 0.0));
    // Under the platforms' floor, the whole way.
    block(Stuff::Concrete, x, (BED_M, -0.03), (0.0, 0.06));
    for end in [(x.0 - THICK_M, x.0), (x.1, x.1 + THICK_M)] {
        block(Stuff::Concrete, end, deep, (FAR_M - THICK_M, NEAR_M + THICK_M));
    }
    let mut from = x.0;
    for &(a, b) in platforms.iter().chain([&(x.1, x.1)]) {
        if a - from > 0.05 {
            block(Stuff::Concrete, (from, a), deep, (0.06, NEAR_M));
        }
        from = b;
    }
    let near = -gap_m - c.width_m * 0.5;
    let far = -5.9 + gap_m + c.width_m * 0.5;
    for track in [near, far] {
        for rail in [-0.7175f32, 0.7175] {
            block(Stuff::Metal, x, (BED_M, -OVER_RAIL_M), (track + rail - 0.035, track + rail + 0.035));
        }
    }
    out
}

/// One repeat of the tunnel's fittings, from its own start along +x: a rib, sleepers, the cables on the
/// far wall and two lamps.
pub(crate) fn module(c: &Car, gap_m: f32) -> Parts {
    let mut p = Parts::default();
    p.block(Stuff::Concrete, (0.0, 0.5), (BED_M, TOP_M), (FAR_M, FAR_M + 0.18));
    p.block(Stuff::Concrete, (0.0, 0.5), (TOP_M - 0.18, TOP_M), (FAR_M, 0.0));
    let near = -gap_m - c.width_m * 0.5;
    let far = -5.9 + gap_m + c.width_m * 0.5;
    for k in 0..20 {
        let x = 0.37 + 0.74 * k as f32;
        for track in [near, far] {
            p.block(Stuff::Dark, (x - 0.13, x + 0.13), (BED_M, BED_M + 0.05), (track - 1.1, track + 1.1));
        }
    }
    for y in [0.55f32, 0.75, 0.95] {
        p.block(Stuff::Dark, (0.5, MODULE_M), (y, y + 0.07), (FAR_M, FAR_M + 0.1));
    }
    for k in 0..2 {
        let x = lamp_at(k);
        p.block(Stuff::Dark, (x - LAMP_LONG_M * 0.5 - 0.05, x + LAMP_LONG_M * 0.5 + 0.05), (LAMP_Y_M - 0.09, LAMP_Y_M + 0.09), (FAR_M, FAR_M + 0.08));
        p.block(Stuff::Lamp, (x - LAMP_LONG_M * 0.5, x + LAMP_LONG_M * 0.5), (LAMP_Y_M - 0.05, LAMP_Y_M + 0.05), (FAR_M + 0.08, FAR_M + 0.11));
    }
    p
}

/// Where along the tunnel lamp `k` has its middle, metres from the tunnel's start.
pub(crate) fn lamp_at(k: i32) -> f32 {
    LAMP_EVERY_M * (k as f32 + 0.5) + 0.25
}
