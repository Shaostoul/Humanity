//! WHAT A TRAM LOOKS LIKE (home-grid.md section 12.6, ship-network.md section 2.1): its car, its doors' leaves and the way it runs
//! on, hung under the deck across the halls and open to them, as boxes and one rounded roof made from the line's own numbers
//! (`humanity_ship::tram::Car`), so a car made longer or given another door in data/ways/kinds.ron stays whole.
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
    /// The painted steel its way is made of.
    Steel,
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
            Stuff::Steel => ([0.2, 0.25, 0.28, 1.0], 0.0, 0.5, 0.0, 0.0),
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

/// THE WAY'S SECTION, metres from the platforms' edge (z) and floor (y): a trough between two girders, the track in it, and on the
/// far side of it a footway with a rail, for who has to walk out of a tram that stands still. Eight metres stay clear under it
/// (data/ways/kinds.ron), and its hangers go up to the beams of the halls' ceiling (data/ways/halls.ron).
const GIRDER_M: f32 = -1.0;
const BED_M: f32 = -0.5;
const PLATE_M: f32 = 0.12;
const FAR_M: f32 = -3.95;
const FOOTWAY_M: (f32, f32) = (-3.73, -2.86);
const RAIL_Z_M: f32 = -3.84;
const CEILING_M: f32 = 5.2;
/// The frames over it, which hold the lamps.
const FRAME_M: (f32, f32) = (2.72, 2.9);
/// A hanger on each of the halls' beams, which lie so far apart from the hall's fore edge on.
const BEAMS_M: f32 = 5.5;
const POST_EVERY_M: f32 = 1.85;
/// Its lamps, over the footway.
pub(crate) const LAMP_Y_M: f32 = 2.74;
pub(crate) const LAMP_LONG_M: f32 = 3.0;
pub(crate) const LAMP_LUMENS: f32 = 2200.0;
pub(crate) const LAMP_Z_M: f32 = -3.28;

/// What of it goes on from end to end, as blocks, each its lowest and highest corner from the first stop's platform edge: the girders, the
/// trough's floor, the rails, the footway and its railing, and at both ends a frame with a buffer.
pub(crate) fn way(x: (f32, f32), c: &Car, gap_m: f32) -> Vec<(Stuff, Vec3, Vec3)> {
    let mut out = Vec::new();
    let mut block = |of: Stuff, x: (f32, f32), y: (f32, f32), z: (f32, f32)| out.push((of, Vec3::new(x.0, y.0, z.0), Vec3::new(x.1, y.1, z.1)));
    // The near girder is the platforms' edge too, where they stand.
    block(Stuff::Steel, x, (GIRDER_M, -0.04), (0.0, 0.2));
    block(Stuff::Steel, x, (GIRDER_M, -0.04), (FAR_M, FOOTWAY_M.0));
    block(Stuff::Dark, x, (BED_M - PLATE_M, BED_M), (FOOTWAY_M.0, 0.0));
    let track = -gap_m - c.width_m * 0.5;
    for rail in [-0.7175f32, 0.7175] {
        block(Stuff::Metal, x, (BED_M, -OVER_RAIL_M), (track + rail - 0.035, track + rail + 0.035));
    }
    // What it runs on, beside the track under the footway.
    block(Stuff::Metal, x, (-0.32, -0.24), (FOOTWAY_M.1 - 0.1, FOOTWAY_M.1));
    block(Stuff::Dark, x, (-0.05, 0.0), FOOTWAY_M);
    for (lo, hi) in [(0.0, 0.1), (0.53, 0.57), (1.06, 1.11)] {
        block(Stuff::Metal, x, (lo, hi), (RAIL_Z_M - 0.02, RAIL_Z_M + 0.02));
    }
    for (end, out_to) in [(x.0, 1.0f32), (x.1, -1.0)] {
        let from = |a: f32, b: f32| (end + (a * out_to).min(b * out_to), end + (a * out_to).max(b * out_to));
        for z in [(FAR_M - 0.16, FAR_M), (0.0, 0.16)] {
            block(Stuff::Steel, from(0.0, 0.16), (BED_M, CEILING_M), z);
        }
        block(Stuff::Steel, from(0.0, 0.16), FRAME_M, (FAR_M, 0.0));
        block(Stuff::Steel, from(0.0, 0.3), (GIRDER_M, 0.25), (FOOTWAY_M.0, 0.0));
        block(Stuff::Metal, from(0.1, 0.15), (1.06, 1.11), (RAIL_Z_M, 0.0));
        for rail in [-0.7175f32, 0.7175] {
            block(Stuff::Paint, from(0.3, 0.7), (-0.15, 0.25), (track + rail - 0.16, track + rail + 0.16));
        }
    }
    out
}

/// What repeats along it between two places `long` metres apart: cross beams under the trough, sleepers, the posts of the railing.
fn along(p: &mut Parts, long: f32, c: &Car, gap_m: f32) {
    let track = -gap_m - c.width_m * 0.5;
    let evenly = |every: f32| {
        let n = (long / every).round().max(1.0);
        (0..n as i32).map(move |k| (k as f32 + 0.5) * long / n)
    };
    for x in evenly(POST_EVERY_M) {
        p.block(Stuff::Steel, (x - 0.06, x + 0.06), (-0.9, BED_M - PLATE_M), (FOOTWAY_M.0, 0.0));
        p.block(Stuff::Metal, (x - 0.02, x + 0.02), (-0.04, 1.06), (RAIL_Z_M - 0.02, RAIL_Z_M + 0.02));
        p.block(Stuff::Steel, (x - 0.03, x + 0.03), (BED_M, -0.05), FOOTWAY_M);
    }
    for x in evenly(0.74) {
        p.block(Stuff::Steel, (x - 0.13, x + 0.13), (BED_M, BED_M + 0.05), (track - 1.1, track + 1.1));
    }
    // What the lamps hang from, along the frames.
    p.block(Stuff::Dark, (0.0, long), (FRAME_M.1 - 0.06, FRAME_M.1), (LAMP_Z_M - 0.03, LAMP_Z_M + 0.03));
    for x in lamps_at(long) {
        p.block(Stuff::Dark, (x - LAMP_LONG_M * 0.5 - 0.05, x + LAMP_LONG_M * 0.5 + 0.05), (LAMP_Y_M + 0.02, FRAME_M.1 - 0.06), (LAMP_Z_M - 0.08, LAMP_Z_M + 0.08));
        p.block(Stuff::Lamp, (x - LAMP_LONG_M * 0.5, x + LAMP_LONG_M * 0.5), (LAMP_Y_M, LAMP_Y_M + 0.02), (LAMP_Z_M - 0.05, LAMP_Z_M + 0.05));
    }
}

/// Across a hall `long` metres wide, from its fore edge: hung on every beam of its ceiling, by a hanger each side.
pub(crate) fn over_hall(long: f32, c: &Car, gap_m: f32) -> Parts {
    let mut p = Parts::default();
    along(&mut p, long, c, gap_m);
    let mut x = BEAMS_M;
    while x < long - 1.0 {
        for z in [(FAR_M - 0.16, FAR_M), (0.0, 0.16)] {
            p.block(Stuff::Steel, (x - 0.08, x + 0.08), (GIRDER_M + 0.1, CEILING_M), z);
        }
        p.block(Stuff::Steel, (x - 0.06, x + 0.06), FRAME_M, (FAR_M, 0.0));
        x += BEAMS_M;
    }
    p
}

/// Through a strip of pods: its girders rest in the two fire walls, and its frames hang over the track, clear of a platform.
pub(crate) fn over_strip(long: f32, c: &Car, gap_m: f32) -> Parts {
    let mut p = Parts::default();
    along(&mut p, long, c, gap_m);
    for x in [long * 0.25, long * 0.75] {
        p.block(Stuff::Steel, (x - 0.08, x + 0.08), (GIRDER_M + 0.1, CEILING_M), (FAR_M - 0.16, FAR_M));
        p.block(Stuff::Steel, (x - 0.06, x + 0.06), FRAME_M, (FAR_M, -0.3));
        p.block(Stuff::Steel, (x - 0.05, x + 0.05), (FRAME_M.1, CEILING_M), (-0.4, -0.3));
    }
    p
}

/// Where the lamps along `long` metres of it have their middles, metres from the start: one every 11 m or so.
pub(crate) fn lamps_at(long: f32) -> impl Iterator<Item = f32> {
    let n = (long / (2.0 * BEAMS_M)).round().max(1.0);
    (0..n as i32).map(move |k| (k as f32 + 0.5) * long / n)
}
