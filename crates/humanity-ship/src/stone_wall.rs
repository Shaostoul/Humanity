//! A DRY-STONE WALL, LAID STONE BY STONE (2026-12-24; docs/design/home-grid.md section 13.1).
//!
//! HOW A WALL IS LAID, as a waller does it: two faces of stone leaning in on each other, in rough courses
//! that are tall at the foot and thin at the top; some places two thinner stones high, now and then a big
//! one up through two courses, small ones wedged beside others, no upright joint running on from one course
//! into the next; a few long stones right through the wall, standing out of it a little on both sides; and
//! along the top a row on edge. No two stones that touch are the same kind.
//!
//! WHAT COMES OUT is a list of places (`LaidStone`): which kind of stone (stones.rs), where, how it is
//! turned and stretched, and its tint. One home's walls are some ten thousand stones, so they are not
//! in its meshes: the engine lays the walls near the eye and draws the kinds at those places
//! (src/engine/stones.rs). What a home's meshes hold is the wall's core (home_fence.rs), a plain body a
//! little inside its faces, which is all that is drawn from farther off. Between the stones is the
//! dark of the joints, tiles laid just outside the core (`inside`).

use glam::{Mat3, Quat, Vec3};
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use crate::home_fence::{stone_half, Chance, End, Mesh, Run, JOINT_M, TOP_M};
use crate::stones::StoneSort;

/// How a wall is laid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaidStones {
    /// The sort of stone, by its name in data/homes/stones.ron.
    pub of: String,
    /// How tall its courses are at the foot and at the top, centimetres.
    pub course_cm: (f32, f32),
    /// How wide the joints are, millimetres.
    pub joint_mm: f32,
    /// How far apart the long stones through the wall are, metres.
    pub through_m: f32,
    /// How tall the stones on edge along its top are, centimetres.
    pub on_edge_cm: f32,
    /// The look (data/ship/looks.ron) of the dark between the stones.
    pub inside: String,
}

impl LaidStones {
    /// What is wrong with these numbers, if anything.
    pub fn wrong(&self) -> Option<String> {
        let (foot, top) = self.course_cm;
        if !(5.0..=60.0).contains(&foot) || !(5.0..=60.0).contains(&top) {
            return Some(format!("course_cm must be 5 to 60 each, not {:?}", self.course_cm));
        }
        if !(0.0..=30.0).contains(&self.joint_mm) {
            return Some(format!("joint_mm must be 0 to 30, not {}", self.joint_mm));
        }
        if !(0.5..=100.0).contains(&self.through_m) {
            return Some(format!("through_m must be 0.5 to 100, not {}", self.through_m));
        }
        if !(5.0..=60.0).contains(&self.on_edge_cm) {
            return Some(format!("on_edge_cm must be 5 to 60, not {}", self.on_edge_cm));
        }
        None
    }
}

/// One stone where it is laid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaidStone {
    pub at: Vec3,
    pub turn: Quat,
    pub stretch: Vec3,
    /// Which of its sort's kinds it is (`StoneSort::kinds`).
    pub kind: usize,
    pub tint: [f32; 3],
    /// The way its face looks; zero for one seen from all round.
    pub out: Vec3,
}

/// A place in a wall's face for one stone: from where to where along the wall, and up it, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    along: (f32, f32),
    up: (f32, f32),
    role: Role,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    /// One of the face's own.
    Face,
    /// A small one wedged in.
    Wedge,
    /// The end of one that goes right through.
    Through,
}

/// The widest a stone of the face is laid, and the narrowest, metres.
const WIDE_M: (f32, f32) = (0.09, 0.46);
/// How far a stone's end keeps from the upright joints of the course below, metres.
const OFF_JOINT_M: f32 = 0.045;
/// How far a through stone stands out of the wall, metres.
const THROUGH_OUT_M: f32 = 0.035;
/// How far outside the core the dark of the joints lies, metres.
const INSIDE_OUT_M: f32 = 0.01;
/// How long one tile of it is at most, metres.
const TILE_M: f32 = 2.0;

/// Where the through stones are along a wall `len` long: the same on both its faces.
fn through(len: f32, every: f32, c: &mut Chance) -> Vec<(f32, f32)> {
    let mut at = Vec::new();
    let mut t = every * c.within(0.4, 0.7);
    while t + 0.35 < len {
        at.push((t, t + c.within(0.2, 0.32)));
        t += every * c.within(0.8, 1.2);
    }
    at
}

/// The places of one face `len` long and `tall` high, which they fill without a gap, with the through stones at
/// `long` in its middle course.
fn face(len: f32, tall: f32, wall: &LaidStones, long: &[(f32, f32)], c: &mut Chance) -> Vec<Place> {
    let (foot, top) = (wall.course_cm.0 * 0.01, wall.course_cm.1 * 0.01);
    let mut courses = vec![0.0f32];
    loop {
        let y = courses[courses.len() - 1];
        let next = y + (foot + (top - foot) * y / tall) * c.within(0.86, 1.14);
        if tall - next < top * 0.8 {
            courses.push(tall);
            break;
        }
        courses.push(next);
    }
    let n = courses.len() - 1;
    let middle = n / 2;
    let mut out = Vec::new();
    // Where the course before stands up into this one, and where its upright joints end.
    let (mut taken, mut joints): (Vec<(f32, f32)>, Vec<f32>) = (Vec::new(), Vec::new());
    for k in 0..n {
        let up = (courses[k], courses[k + 1]);
        let mut held: Vec<(f32, f32, bool)> = taken.drain(..).map(|(a, b)| (a, b, false)).collect();
        if k == middle {
            let free = |(a, b): &&(f32, f32)| !held.iter().any(|h| h.0 < b + 0.08 && h.1 > a - 0.08);
            let fits: Vec<_> = long.iter().filter(free).map(|&(a, b)| (a, b, true)).collect();
            held.extend(fits);
        }
        held.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut course = Course { up, over: courses.get(k + 2).copied().filter(|_| k + 1 != middle), under: std::mem::take(&mut joints), joints: Vec::new(), tall: Vec::new(), out: &mut out };
        let mut t = 0.0;
        for (a, b, right_through) in held {
            course.lay(t, a, c);
            if right_through {
                course.out.push(Place { along: (a, b), up, role: Role::Through });
            }
            course.joints.extend([a, b]);
            t = b;
        }
        course.lay(t, len, c);
        (taken, joints) = (course.tall, course.joints);
    }
    out
}

/// One course while it is laid.
struct Course<'a> {
    /// Its foot and its top.
    up: (f32, f32),
    /// The next one's top, where a big stone may stand up into it.
    over: Option<f32>,
    /// Where the upright joints below it end.
    under: Vec<f32>,
    /// Where its own reach its top.
    joints: Vec<f32>,
    /// Where its big stones stand up into the next.
    tall: Vec<(f32, f32)>,
    out: &'a mut Vec<Place>,
}

impl Course<'_> {
    /// Fill it from `from` to `to`.
    fn lay(&mut self, from: f32, to: f32, c: &mut Chance) {
        let (y0, y1) = self.up;
        let high = y1 - y0;
        let mut t = from;
        while t < to - 1e-4 {
            let long = if c.next() < 0.22 { c.within(0.75, 1.3) } else { c.within(1.4, 3.2) };
            let mut wide = (high * long).clamp(WIDE_M.0, WIDE_M.1);
            // Moved off the joints below, to the wider side while it is not one of the widest.
            let step = if wide > 0.35 { -0.03 } else { 0.03 };
            for _ in 0..5 {
                if !self.under.iter().any(|u| (u - t - wide).abs() < OFF_JOINT_M) {
                    break;
                }
                wide += step;
            }
            // What would be left over goes to this one, or the two share it.
            let end = match to - t {
                left if left - wide >= WIDE_M.0 => t + wide,
                left if left > WIDE_M.1 => t + left * 0.5,
                _ => to,
            };
            self.stones(t, end, c);
            t = end;
        }
    }

    /// The stones between `a` and `b`: mostly one.
    fn stones(&mut self, a: f32, b: f32, c: &mut Chance) {
        let (y0, y1) = self.up;
        let (wide, what) = (b - a, c.next());
        let part = y0 + (y1 - y0) * c.within(0.4, 0.6);
        let mut put = |along: (f32, f32), up: (f32, f32), role: Role| self.out.push(Place { along, up, role });
        if wide > 0.2 && what < 0.16 {
            // Two small ones wedged in beside it.
            let m = b - c.within(0.03, 0.055);
            put((a, m), (y0, y1), Role::Face);
            put((m, b), (y0, part), Role::Wedge);
            put((m, b), (part, y1), Role::Wedge);
            self.joints.push(m);
        } else if what < 0.42 && y1 - y0 > 0.1 {
            // Two thinner ones, or one under two, or two under one.
            let m = a + wide * c.within(0.35, 0.65);
            let under_two = c.next() < 0.5;
            let (one, two) = if under_two { ((y0, part), (part, y1)) } else { ((part, y1), (y0, part)) };
            put((a, b), one, Role::Face);
            if wide > 0.2 {
                put((a, m), two, Role::Face);
                put((m, b), two, Role::Face);
                self.joints.extend(under_two.then_some(m));
            } else {
                put((a, b), two, Role::Face);
            }
        } else if let Some(over) = self.over.filter(|_| what > 0.88 && wide > 0.14 && wide < 0.36) {
            // A big one, up through the next course too.
            put((a, b), (y0, over), Role::Face);
            self.tall.push((a, b));
        } else {
            put((a, b), (y0, y1), Role::Face);
        }
        self.joints.push(b);
    }
}

/// The turn whose +x lies along `right` and whose +z looks `out`, both level.
fn facing(out: Vec3) -> Quat {
    Quat::from_mat3(&Mat3::from_cols(Vec3::Y.cross(out), Vec3::Y, out))
}

/// The turn about `axis` by the angle whose tangent is `slope`.
fn sloped(axis: Vec3, slope: f32) -> Quat {
    // The tangent of half of it, so that every computer turns it the same (no sine is taken).
    let half = slope / (1.0 + (1.0 + slope * slope).sqrt());
    let v = axis * half;
    Quat::from_xyzw(v.x, v.y, v.z, 1.0).normalize()
}

/// Every stone of the wall along `run`, `thick` at its foot, laid as `wall` of the stones `sort`. The same run is
/// laid the same on every computer.
pub fn lay(run: &Run, thick: f32, wall: &LaidStones, sort: &StoneSort) -> Vec<LaidStone> {
    let on_edge = (wall.on_edge_cm * 0.01).min(run.height * 0.4);
    let body = run.height - on_edge;
    let half = |y: f32| stone_half(thick, y / run.height);
    let joint = wall.joint_mm * 0.001;
    // Two walls side by side differ, by where they start.
    let mut c = Chance((run.from.x * 8.0).round() as i32 as u32 ^ ((run.from.z * 8.0).round() as i32 as u32).wrapping_mul(0x85eb_ca6b));
    let long = through(run.len, wall.through_m, &mut c);
    let mut out: Vec<LaidStone> = Vec::new();
    // A face's stones, each turned to look `way` and leaning back by `slope`; `middle` says where a stone
    // `deep` stands whose middle is `t` along the face and `y` up it.
    let mut lay_face = |c: &mut Chance, mut places: Vec<Place>, way: Vec3, slope: f32, middle: &dyn Fn(f32, f32, f32) -> Vec3| {
        places.sort_by(|a, b| a.along.0.total_cmp(&b.along.0));
        let mut kinds: Vec<usize> = Vec::new();
        for (n, p) in places.iter().enumerate() {
            let (wide, tall) = (p.along.1 - p.along.0 - joint, p.up.1 - p.up.0 - joint);
            let shape = sort.shape_for(wide, tall, false);
            // No kind twice where two touch; those before it reach back no farther than the widest is.
            let touches = |q: &Place| q.along.1 > p.along.0 - 0.01 && q.up.0 < p.up.1 + 0.01 && q.up.1 > p.up.0 - 0.01;
            let near: Vec<usize> = (0..n).rev().take_while(|&m| places[m].along.0 > p.along.0 - 2.0 * WIDE_M.1).filter(|&m| touches(&places[m])).map(|m| kinds[m]).collect();
            let kind = pick(sort.kinds_of(shape), &near, c);
            kinds.push(kind);
            let size = sort.shapes[shape].size();
            let stands_out = match p.role {
                Role::Face => c.within(-0.01, 0.012),
                Role::Wedge => -0.012,
                Role::Through => THROUGH_OUT_M,
            };
            let turn = facing(way) * sloped(Vec3::NEG_X, slope + c.within(-0.03, 0.03)) * sloped(Vec3::Z, c.within(-0.035, 0.035));
            out.push(LaidStone {
                at: middle((p.along.0 + p.along.1) * 0.5, (p.up.0 + p.up.1) * 0.5, stands_out - size.z * 0.5),
                turn: if c.next() < 0.5 { turn } else { turn * HALF_ROUND_Z },
                stretch: Vec3::new(wide / size.x, tall / size.y, 1.0),
                kind,
                tint: tint(sort, c),
                out: way,
            });
        }
    };
    let slope = (half(0.0) - half(run.height)) / run.height;
    for side in [-1.0f32, 1.0] {
        let places = face(run.len, body, wall, &long, &mut c);
        lay_face(&mut c, places, run.across() * side, slope, &|t, y, off| run.at(t, side * (half(y) + off), y));
    }
    // An end nothing closes: a face across the wall, from side to side.
    for (end, t, way) in [(run.ends.0, 0.0, -1.0f32), (run.ends.1, run.len, 1.0)] {
        if end == End::Open {
            let places = face(thick, body, wall, &[], &mut c);
            lay_face(&mut c, places, run.along * way, 0.0, &|s, y, off| run.at(t + way * (off + 0.01), (s / thick - 0.5) * 2.0 * (half(y) - 0.015), y));
        }
    }
    // The stones on edge along the top. Where two walls meet, those of the one that ends there cover the corner.
    let mut t = if run.ends.0 == End::Corner { thick } else { 0.0 };
    let mut last = None;
    while t < run.len - 1e-3 {
        let thin = c.within(0.06, 0.135);
        let end = if run.len - t - thin < 0.05 { run.len } else { t + thin };
        let tall = on_edge * c.within(0.72, 1.12);
        let shape = sort.shape_for(end - t, tall, true);
        let kind = pick(sort.kinds_of(shape), &Vec::from_iter(last), &mut c);
        let size = sort.shapes[shape].size();
        let turn = facing(run.across()) * sloped(Vec3::NEG_X, c.within(-0.03, 0.03)) * sloped(Vec3::Z, c.within(-0.02, 0.1));
        out.push(LaidStone {
            at: run.at((t + end) * 0.5, 0.0, body - 0.01 + tall * 0.5),
            turn: if c.next() < 0.5 { turn } else { turn * HALF_ROUND_Y },
            stretch: Vec3::new((end - t - joint * 0.5) / size.x, tall / size.y, (2.0 * half(body) + 0.03) / size.z),
            kind,
            tint: tint(sort, &mut c),
            out: Vec3::ZERO,
        });
        last = Some(kind);
        t = end;
    }
    out
}

/// Half round about each axis, whole numbers.
const HALF_ROUND_Y: Quat = Quat::from_xyzw(0.0, 1.0, 0.0, 0.0);
const HALF_ROUND_Z: Quat = Quat::from_xyzw(0.0, 0.0, 1.0, 0.0);

/// One of `kinds` that is none of `not`, while there is one.
fn pick(kinds: std::ops::Range<usize>, not: &[usize], c: &mut Chance) -> usize {
    let free: Vec<usize> = kinds.clone().filter(|k| !not.contains(k)).collect();
    let from = if free.is_empty() { kinds.collect() } else { free };
    from[((c.next() * from.len() as f32) as usize).min(from.len() - 1)]
}

/// The tint a stone is dealt, a little lighter or darker.
fn tint(sort: &StoneSort, c: &mut Chance) -> [f32; 3] {
    let (r, g, b) = sort.tints[((c.next() * sort.tints.len() as f32) as usize).min(sort.tints.len() - 1)];
    [r, g, b].map({
        let light = c.within(0.85, 1.12);
        move |v| v * light
    })
}

/// The dark of the joints along `run`, a wall `thick` at its foot: `tile`s just outside its core, over its faces,
/// its top and its open ends.
pub fn inside(run: &Run, thick: f32) -> Vec<LaidStone> {
    let tall = run.height - TOP_M;
    let half = |y: f32| stone_half(thick, y / run.height) - JOINT_M + INSIDE_OUT_M;
    let (foot, top) = (half(0.0), half(tall));
    let slope = (foot - top) / tall;
    let n = (run.len / TILE_M).ceil().max(1.0);
    let long = run.len / n;
    let tile = |at: Vec3, turn: Quat, stretch: (f32, f32), out: Vec3| LaidStone { at, turn, stretch: Vec3::new(stretch.0, stretch.1, 1.0), kind: 0, tint: [1.0; 3], out };
    let mut all = Vec::new();
    for i in 0..n as u32 {
        let t = long * i as f32;
        for side in [-1.0f32, 1.0] {
            let out = run.across() * side;
            // A tile goes to the right as you look at it, so the far face's start at their other ends.
            let start = if side > 0.0 { t } else { t + long };
            all.push(tile(run.at(start, side * foot, 0.0), facing(out) * sloped(Vec3::NEG_X, slope), (long, tall * (1.0 + slope * slope).sqrt()), out));
        }
        all.push(tile(run.at(t, top, tall), facing(run.across()) * LYING, (long, 2.0 * top), Vec3::Y));
    }
    for (end, t, way) in [(run.ends.0, JOINT_M - INSIDE_OUT_M, -1.0f32), (run.ends.1, run.len - JOINT_M + INSIDE_OUT_M, 1.0)] {
        if end == End::Open {
            let out = run.along * way;
            let right = Vec3::Y.cross(out);
            all.push(tile(run.at(t, 0.0, 0.0) - right * top, facing(out), (2.0 * top, tall), out));
        }
    }
    all
}

/// A quarter turn back about x: what looked +z looks up.
const LYING: Quat = Quat::from_xyzw(-std::f32::consts::FRAC_1_SQRT_2, 0.0, 0.0, std::f32::consts::FRAC_1_SQRT_2);

/// One tile of `inside`: a metre each way from the origin along x and y, looking +z.
pub fn tile() -> Mesh {
    let corner = |x: f32, y: f32| Vertex { position: [x, y, 0.0], normal: [0.0, 0.0, 1.0], uv: [x, y] };
    (vec![corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)], vec![0, 1, 2, 0, 2, 3])
}

#[cfg(test)]
#[path = "stone_wall_tests.rs"]
mod tests;
