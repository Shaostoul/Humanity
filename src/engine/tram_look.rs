//! WHAT A TRAM LOOKS LIKE (ship-network.md section 2.6): its car, its doors' leaves and the beam it hangs from, under the deck
//! across the halls and open to them, as boxes and one rounded roof made from the line's own numbers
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
    /// The painted steel of the beam it hangs from, as pale as the ceiling.
    Beam,
    /// The coils of the motor in it.
    Copper,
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
            Stuff::Beam => ([0.42, 0.47, 0.49, 1.0], 0.0, 0.45, 0.0, 0.0),
            Stuff::Copper => ([0.48, 0.16, 0.05, 1.0], 0.9, 0.35, 0.0, 0.0),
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
const SILL_M: f32 = 0.4;
const HEAD_M: f32 = 2.12;
const DOOR_M: f32 = 2.2;
/// How wide the posts between its windows are, and how far apart.
const POST_M: f32 = 0.08;
const BAY_M: f32 = 3.0;
/// How round its roof's shoulders are.
const SHOULDER_M: f32 = 0.32;
/// THE BEAM, metres from a car's floor and its middle across the line. A hollow box with a slot in its underside, so far over a car's
/// roof and up to so high; half of how wide it is; how thick its plates are; and half the slot.
const OVER_ROOF_M: f32 = 0.28;
const BEAM_TOP_M: f32 = 3.85;
const BEAM_HALF_M: f32 = 0.65;
const PLATE_M: f32 = 0.05;
const SLOT_M: f32 = 0.13;
/// The motor's coils under its top, and half of how wide they are.
const COILS_M: (f32, f32) = (3.35, 3.5);
const COILS_HALF_M: f32 = 0.42;
/// A car hangs from two sleds in the beam, so far from its middle as a share of its half, each so long by half.
const SLEDS: f32 = 0.62;
const SLED_HALF_M: f32 = 1.8;
/// How far to each side of its middle a car's floor is solid: glass beyond that, up to its sides.
const SOLID_FLOOR_M: f32 = 0.62;
/// How high the ceiling is that the beam hangs from, between the beams of the halls' ceiling and under them (data/ways/halls.ron).
const CEILING_M: f32 = 5.2;
const CEILING_BEAM_M: f32 = 4.72;
/// A hanger on each of the halls' beams, which lie so far apart from the hall's fore edge on.
const BEAMS_M: f32 = 5.5;

fn roof_m(c: &Car) -> f32 {
    c.height_m + 0.12
}

/// The beam's underside over a car's floor.
pub(crate) fn beam_m(c: &Car) -> f32 {
    roof_m(c) + OVER_ROOF_M
}

/// The car but for its doors: glass from the knee up and along both edges of its floor, so that whoever rides sees what is below.
pub(crate) fn car(c: &Car) -> Parts {
    let mut p = Parts::default();
    let (l, w, s, h) = (c.length_m * 0.5, c.width_m * 0.5, c.side_m, c.height_m);
    let (roof, under) = (roof_m(c), beam_m(c));
    p.block(Stuff::Floor, (-l + s, l - s), (-0.02, 0.0), (-SOLID_FLOOR_M, SOLID_FLOOR_M));
    p.block(Stuff::Dark, (-l, l), (-0.16, -0.02), (-SOLID_FLOOR_M, SOLID_FLOOR_M));
    for side in [-1.0f32, 1.0] {
        let z = |a: f32, b: f32| ((side * a).min(side * b), (side * a).max(side * b));
        p.block(Stuff::Glass, (-l + s, l - s), (-0.03, 0.0), z(SOLID_FLOOR_M + 0.04, w - s - 0.04));
        // What holds the glass: a rail along its inner edge and the side's own sill.
        p.block(Stuff::Metal, (-l + s, l - s), (-0.03, 0.003), z(SOLID_FLOOR_M, SOLID_FLOOR_M + 0.04));
        p.block(Stuff::Dark, (-l, l), (-0.16, 0.0), z(w - s - 0.04, w - 0.001));
    }
    let ribs = (2.0 * l / 1.5).round().max(1.0);
    for k in 0..=ribs as u32 {
        let x = -l + 0.05 + (2.0 * l - 0.1) * k as f32 / ribs;
        p.block(Stuff::Dark, (x - 0.045, x + 0.045), (-0.14, -0.032), (-w + 0.02, w - 0.02));
    }
    for x in [-SLEDS * l, SLEDS * l] {
        // On the roof what spreads its weight, the neck through the slot, and the sled that the magnets carry.
        p.block(Stuff::Dark, (x - 0.95, x + 0.95), (roof - 0.02, roof + 0.12), (-0.5, 0.5));
        p.block(Stuff::Dark, (x - 0.55, x + 0.55), (roof + 0.1, under + 0.16), (-0.06, 0.06));
        p.block(Stuff::Dark, (x - SLED_HALF_M, x + SLED_HALF_M), (under + 0.13, under + 0.42), (-0.52, 0.52));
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
            p.block(Stuff::Paint, (a, b), (-0.16, SILL_M), z);
            p.block(Stuff::Paint, (a, b), (HEAD_M, roof - SHOULDER_M), z);
            let bays = ((b - a) / BAY_M).round().max(1.0) as u32;
            for k in 0..=bays {
                let x = a + (b - a - POST_M) * k as f32 / bays as f32;
                p.block(Stuff::Dark, (x, x + POST_M), (SILL_M, HEAD_M), z);
            }
            p.block(Stuff::Glass, (a, b), (SILL_M, HEAD_M), (pane - 0.006, pane + 0.006));
        }
    }
    for d in &doors {
        // (The roof's shoulder comes down to the door's head.)
        p.block(Stuff::Paint, (d - door, d + door), ((roof - SHOULDER_M - 0.02).min(DOOR_M), roof - SHOULDER_M), (w - s, w));
        // A strip at the door's foot, to be seen from inside and out.
        p.block(Stuff::Metal, (d - door, d + door), (-0.02, 0.004), (w - s - 0.12, w));
    }
    // The ends: a window as wide as the car, so a rider there sees where it goes.
    for side in [-1.0f32, 1.0] {
        let x = if side < 0.0 { (-l, -l + s) } else { (l - s, l) };
        let pane = side * (l - s * 0.5);
        p.block(Stuff::Paint, x, (-0.16, SILL_M), (-w + s, w - s));
        p.block(Stuff::Dark, x, (HEAD_M, roof), (-w + s, w - s));
        p.block(Stuff::Glass, (pane - 0.006, pane + 0.006), (SILL_M, HEAD_M), (-w + s, w - s));
        // A pair of lamps low on each end.
        let out = side * (l + 0.012);
        for z in [-0.85f32, 0.85] {
            p.block(Stuff::Lamp, (out - 0.012, out + 0.012), (0.16, 0.26), (z - 0.18, z + 0.18));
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
        // Each on an arm from the side, so the floor's glass goes on under it.
        for k in 0..seats as u32 {
            let x = (b.lo.x + wide * k as f32 + 0.015, b.lo.x + wide * (k + 1) as f32 - 0.015);
            p.block(Stuff::Dark, (x.0 + 0.18, x.1 - 0.18), (0.28, 0.36), deep(0.0, 0.75));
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
    for y in [(0.01, 0.12), (DOOR_M - 0.1, DOOR_M)] {
        p.block(Stuff::Paint, (EDGE, w - EDGE), y, z);
    }
    p.block(Stuff::Glass, (EDGE, w - EDGE), (0.12, DOOR_M - 0.1), (-0.005, 0.005));
    p
}

/// Its lamps, along both edges of the beam's underside. What they send comes from one place, its slot.
pub(crate) const LAMP_LONG_M: f32 = 3.0;
pub(crate) const LAMP_LUMENS: f32 = 3600.0;
const LAMP_HALF_M: f32 = 0.04;
const LAMP_OUT_M: f32 = BEAM_HALF_M + 0.1;

/// Where the middle of the beam is, metres from the platforms' edge.
pub(crate) fn mid_m(c: &Car, gap_m: f32) -> f32 {
    -gap_m - c.width_m * 0.5
}

/// What of it goes on from end to end, as blocks, each its lowest and highest corner from the first stop's platform edge: the beam's
/// plates, the coils in it, and a plate that shuts it at both ends. Nothing of it is under a car.
pub(crate) fn way(x: (f32, f32), c: &Car, gap_m: f32) -> Vec<(Stuff, Vec3, Vec3)> {
    let mut out = Vec::new();
    let (mid, under) = (mid_m(c, gap_m), beam_m(c));
    let mut block = |of: Stuff, x: (f32, f32), y: (f32, f32), z: (f32, f32)| out.push((of, Vec3::new(x.0, y.0, mid + z.0), Vec3::new(x.1, y.1, mid + z.1)));
    block(Stuff::Beam, x, (BEAM_TOP_M - PLATE_M, BEAM_TOP_M), (-BEAM_HALF_M, BEAM_HALF_M));
    block(Stuff::Copper, x, COILS_M, (-COILS_HALF_M, COILS_HALF_M));
    for side in [-1.0f32, 1.0] {
        let z = |a: f32, b: f32| ((side * a).min(side * b), (side * a).max(side * b));
        block(Stuff::Beam, x, (under + PLATE_M, BEAM_TOP_M - PLATE_M), z(BEAM_HALF_M - PLATE_M, BEAM_HALF_M));
        block(Stuff::Beam, x, (under, under + PLATE_M), z(SLOT_M, BEAM_HALF_M));
    }
    for end in [(x.0, x.0 + PLATE_M), (x.1 - PLATE_M, x.1)] {
        block(Stuff::Beam, end, (under + PLATE_M, BEAM_TOP_M - PLATE_M), (-BEAM_HALF_M + PLATE_M, BEAM_HALF_M - PLATE_M));
    }
    out
}

/// What repeats along it between two places `long` metres apart: the ribs on its sides and its lamps.
fn along(p: &mut Parts, long: f32, c: &Car, gap_m: f32) {
    let (mid, under) = (mid_m(c, gap_m), beam_m(c));
    let ribs = (2.0 * long / BEAMS_M).round().max(1.0);
    for side in [-1.0f32, 1.0] {
        let z = |a: f32, b: f32| (mid + (side * a).min(side * b), mid + (side * a).max(side * b));
        for k in 0..ribs as u32 {
            let x = (k as f32 + 0.5) * long / ribs;
            p.block(Stuff::Beam, (x - 0.03, x + 0.03), (under + PLATE_M, BEAM_TOP_M), z(BEAM_HALF_M, BEAM_HALF_M + 0.05));
        }
        for x in lamps_at(long) {
            let half = LAMP_LONG_M * 0.5;
            p.block(Stuff::Dark, (x - half - 0.05, x + half + 0.05), (under + 0.02, under + 0.14), z(BEAM_HALF_M, LAMP_OUT_M + LAMP_HALF_M + 0.02));
            p.block(Stuff::Lamp, (x - half, x + half), (under, under + 0.02), z(LAMP_OUT_M - LAMP_HALF_M, LAMP_OUT_M + LAMP_HALF_M));
        }
    }
}

/// A hanger at `x`, up to `top`: a plate on the beam and two flat bars.
fn hanger(p: &mut Parts, x: f32, top: f32, mid: f32) {
    p.block(Stuff::Beam, (x - 0.14, x + 0.14), (BEAM_TOP_M, BEAM_TOP_M + 0.05), (mid - 0.6, mid + 0.6));
    for z in [mid - 0.5, mid + 0.5] {
        p.block(Stuff::Beam, (x - 0.1, x + 0.1), (BEAM_TOP_M + 0.05, top), (z - 0.03, z + 0.03));
    }
}

/// Across a hall `long` metres wide, from its fore edge: hung on every beam of its ceiling.
pub(crate) fn over_hall(long: f32, c: &Car, gap_m: f32) -> Parts {
    let mut p = Parts::default();
    along(&mut p, long, c, gap_m);
    let mut x = BEAMS_M;
    while x < long - 1.0 {
        hanger(&mut p, x, CEILING_BEAM_M, mid_m(c, gap_m));
        x += BEAMS_M;
    }
    p
}

/// Through a strip of pods: it goes through the two fire walls, and hangs from the ceiling between them.
pub(crate) fn over_strip(long: f32, c: &Car, gap_m: f32) -> Parts {
    let mut p = Parts::default();
    along(&mut p, long, c, gap_m);
    for x in [long * 0.25, long * 0.75] {
        hanger(&mut p, x, CEILING_M, mid_m(c, gap_m));
    }
    p
}

/// Where the lamps along `long` metres of it have their middles, metres from the start: one every 11 m or so.
pub(crate) fn lamps_at(long: f32) -> impl Iterator<Item = f32> {
    let n = (long / (2.0 * BEAMS_M)).round().max(1.0);
    (0..n as i32).map(move |k| (k as f32 + 0.5) * long / n)
}
