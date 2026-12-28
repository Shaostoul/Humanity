//! A SMOKE WITH A SHAPE (2026-12-28; the operator: "Your own shape in smoke. The same dark smoke in the outline of your character, with
//! tiny stars tracing the edges, and no glowing skin."). Either a body, or for who has none yet a ball round one bright star.
//!
//! HOW. The thousand points of a ghost's skin, hair and clothes (engine/ghost_skin.rs) say which way is out of the body. Every cell of a small
//! cube round them learns from the points near it how far outside it lies (Hoppe and others 1992, weighted as in Kolluri 2008), and
//! assets/shaders/smoke.wgsl lets billows bulge out of that. So there is no skin to see: the body is only where the smoke is thickest.
//!
//! ITS STARS run in streams from point to point over it, the way up while it stands and back along it while it flies. The first eight streams
//! each carry one gathering of them, which is a soft light ([`Form::lamps`]): the smoke is lit by it from within, and so are walls and floor.

use glam::Vec3;
use serde::Deserialize;

use super::smoke::{Flight, Skin, SmokeLook};

/// The cells of the cube along each side, and how far from the skin they still tell.
pub const CELLS: usize = 64;
const DEEP_M: f32 = 0.16;
/// From how far a point tells a cell.
const REACH_M: f32 = 0.10;
/// LOCKSTEP: smoke.wgsl STREAMS and NODES.
pub const STREAMS: usize = 24;
pub const NODES: usize = 16;
/// The most points the card is told, and the most lights.
pub const POINTS: usize = 1000;
pub const LAMPS: usize = 8;
/// The ball round a star: how far under the eyes its middle is, and how wide it is from there.
const BALL_LOW_M: f32 = 0.34;
const BALL_M: f32 = 0.33;
/// The hollow: how far its walls are from the eye; and how far off, how high and how big its door is (half as wide, half as high).
const CAVE_M: f32 = 1.8;
const DOOR_M: f32 = 2.7;
const DOOR_LOW_M: f32 = 0.25;
const DOOR_HALF: (f32, f32) = (0.55, 1.05);
/// The most steady stars. LOCKSTEP: smoke.wgsl STEADY.
pub const STEADY: usize = 12;

/// What a smoke has the shape of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Shape {
    /// None: it only trails.
    #[default]
    Trail,
    /// The body it comes off, with its hair and clothes.
    Body,
    /// A ball round one bright star.
    Star,
    /// A hollow in it, with the eye in the middle, and a doorway of white light that holds the smoke off.
    Inside,
}

/// A star that keeps its place in the smoke, and will stand for something: a page of the app, say.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Steady {
    /// What it stands for.
    pub id: String,
    /// How high it is, 0 at the feet to 1 at the head, and how far round, in whole turns from the way it faces (0.25 is its left).
    pub height: f32,
    pub round: f32,
    pub size: f32,
    pub color: [f32; 3],
}

/// The steady stars as their file writes them.
pub fn steady_words(all: &[Steady]) -> String {
    let n = |v: f32| format!("{:?}", (v * 1000.0).round() / 1000.0);
    let one = |s: &Steady| {
        let [r, g, b] = s.color.map(n);
        format!("\n                (id: {:?}, height: {}, round: {}, size: {}, color: ({r}, {g}, {b})),", s.id, n(s.height), n(s.round), n(s.size))
    };
    if all.is_empty() { "[]".into() } else { format!("[{}\n            ]", all.iter().map(one).collect::<String>()) }
}

#[derive(Debug, Clone, Default)]
pub struct Form {
    /// The points it stands on, metres from the point that leaves the smoke: where, which way is out, and how much of it is there.
    points: Vec<(Vec3, Vec3, f32)>,
    /// Which of them each stream runs over.
    paths: Vec<[u16; NODES]>,
    /// How far the streams have run, how far its billows have drifted, how much of it is there, and how fast it goes, 0 to 1.
    pub ran: f32,
    pub drifted: Vec3,
    pub there: f32,
    pub pace: f32,
    t: f32,
    shape: Shape,
    cloud: f32,
    pub up: Vec3,
    feet: Vec3,
    /// The way it faces, as its steady stars are told: it turns after the body, slowly. A hollow keeps the way it was made.
    faces: Vec3,
    /// Where each steady star is.
    steady: Vec<Vec3>,
}

/// One of its lights: metres from the point that leaves the smoke, how bright beside the others, how far along its stream.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lamp {
    pub at: Vec3,
    pub bright: f32,
    pub along: f32,
}

/// How much further out than its skin a body of smoke is, for how much cloud there is.
pub fn grown_m(look: &SmokeLook) -> f32 {
    if look.shape == Shape::Body { ((look.cloud - 1.0) * 0.10).clamp(-0.07, 0.15) } else { 0.0 }
}

/// How wide a ball and a hollow are: the more cloud, the bigger the one and the smaller the other.
fn wide_m(shape: Shape, cloud: f32) -> f32 {
    if shape == Shape::Inside { CAVE_M / cloud.max(0.1).sqrt() } else { BALL_M * cloud }
}

fn eased(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The skin of the ball for who has no body: evenly spread (Fibonacci's sphere), longer behind the faster it goes.
pub fn ball_skin(flight: &Flight, cloud: f32) -> Vec<Skin> {
    let (many, middle, wide) = (500, flight.up * -BALL_LOW_M, wide_m(Shape::Star, cloud));
    (0..many)
        .map(|k| {
            let y = 1.0 - 2.0 * (k as f32 + 0.5) / many as f32;
            let (s, c) = (k as f32 * 2.399_963).sin_cos();
            let flat = (1.0 - y * y).sqrt();
            let out = Vec3::new(c * flat, y, s * flat);
            let behind = (-out.dot(flight.way)).max(0.0) * longer(flight.pace) - (-out.dot(flight.way)).max(0.0);
            Skin { at: middle + (out - flight.way * behind) * wide, out, moves: Vec3::ZERO, gives: [1.0; 2] }
        })
        .collect()
}

/// How many times longer the ball is behind at a pace.
fn longer(pace: f32) -> f32 {
    1.0 + 1.6 * pace.clamp(0.0, 1.0)
}

/// The wall of a hollow round the eye: out of the smoke is inward.
pub fn cave_skin(cloud: f32) -> Vec<Skin> {
    let ball = Flight { way: Vec3::X, pace: 0.0, up: Vec3::Y, feet: Vec3::ZERO };
    ball_skin(&ball, 1.0).into_iter().map(|s| Skin { at: s.out * wide_m(Shape::Inside, cloud), out: -s.out, ..s }).collect()
}

impl Form {
    pub fn step(&mut self, dt: f32, look: &SmokeLook, flight: &Flight, skin: &[Skin], leaves: bool) {
        self.t += dt;
        self.pace = flight.pace.clamp(0.0, 1.0);
        self.there = (self.there + if leaves { dt / 1.2 } else { -dt / 0.8 }).clamp(0.0, 1.0);
        // Its billows rise slowly while it stands, and are drawn back over it while it flies.
        let drift = flight.up * (-0.045 * look.curls) + flight.way * (self.pace * 0.9);
        self.drifted = (self.drifted + drift * dt).map(|v| v.rem_euclid(6.0));
        self.ran = (self.ran + dt * look.flows * (0.045 - 0.30 * self.pace)).rem_euclid(1000.0);
        let new = self.faces == Vec3::ZERO;
        (self.shape, self.cloud) = (look.shape, look.cloud);
        if new || look.shape != Shape::Inside {
            (self.up, self.feet) = (flight.up, flight.feet);
        }
        self.points = skin.iter().take(POINTS).map(|s| (s.at, s.out, s.gives[0])).collect();
        let torn = self.paths.iter().any(|p| p.windows(2).any(|w| match (self.points.get(w[0] as usize), self.points.get(w[1] as usize)) {
            (Some(a), Some(b)) => a.0.distance(b.0) > 0.4 * self.coarse(),
            _ => true,
        }));
        if self.paths.is_empty() || torn {
            self.paths = lay(&self.points, flight.up, self.coarse());
        }
        // Its steady stars: just outside it, so far up and so far round.
        let axis = self.axis();
        let ahead = if axis.dot(flight.way).abs() > 0.75 { flight.up } else { flight.way };
        let ahead = (ahead - axis * ahead.dot(axis)).normalize_or(axis.any_orthonormal_vector());
        if new {
            self.faces = ahead;
        } else if look.shape != Shape::Inside {
            self.faces = self.faces.lerp(ahead, (dt / 0.6).min(1.0));
        }
        let ahead = (self.faces - axis * self.faces.dot(axis)).normalize_or(axis.any_orthonormal_vector());
        let left = axis.cross(ahead);
        let (low, high) = self.points.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0.dot(axis)), b.max(p.0.dot(axis))));
        let middle = self.points.iter().map(|p| p.0).sum::<Vec3>() / self.points.len().max(1) as f32;
        for (k, star) in look.steady.iter().take(STEADY).enumerate() {
            let (s, c) = (star.round * std::f32::consts::TAU).sin_cos();
            let way = ahead * c + left * s;
            let at = if look.shape == Shape::Inside {
                let (s, c) = ((star.height - 0.5) * std::f32::consts::PI).sin_cos();
                (way * c + axis * s) * (wide_m(look.shape, look.cloud) * 0.8)
            } else {
                let h = low + (high - low) * star.height;
                let near = self.points.iter().filter(|p| (p.0.dot(axis) - h).abs() < 0.09);
                let far = near.map(|p| (p.0 - middle).dot(way)).fold(0.0, f32::max);
                middle + axis * (h - middle.dot(axis)) + way * (far + look.bulges_m * 0.9 + grown_m(look) + 0.01)
            };
            match self.steady.get_mut(k) {
                Some(was) => *was = was.lerp(at, (dt / 0.12).min(1.0)),
                None => self.steady.push(at),
            }
        }
    }

    /// From its feet to its head.
    fn axis(&self) -> Vec3 {
        if self.shape == Shape::Body { (-self.feet).normalize_or(self.up) } else { self.up }
    }

    /// How many times farther apart its points are than a body's.
    fn coarse(&self) -> f32 {
        match self.shape {
            Shape::Inside => 3.4,
            Shape::Star => self.cloud.max(1.0),
            _ => 1.0,
        }
    }

    /// Its doorway: the middle, the way out of it toward the eye, and half how wide and high it is.
    pub fn door(&self) -> Option<(Vec3, Vec3, (f32, f32))> {
        (self.shape == Shape::Inside).then(|| (self.faces * DOOR_M - self.up * DOOR_LOW_M, -self.faces, DOOR_HALF))
    }

    /// The place of its one strongest light: the star in a ball, or before the door.
    fn heart(&self) -> Option<Vec3> {
        match self.shape {
            Shape::Star => Some(self.up * -BALL_LOW_M),
            Shape::Inside => self.door().map(|(at, out, _)| at + out * 0.25),
            _ => None,
        }
    }

    /// Where a stream is so far along, and the way out there.
    fn on(&self, stream: usize, along: f32) -> Option<(Vec3, Vec3, f32)> {
        let path = self.paths.get(stream)?;
        let x = along.clamp(0.0, 1.0) * (NODES - 1) as f32;
        let i = (x as usize).min(NODES - 2);
        let (a, b, f) = (self.points.get(path[i] as usize)?, self.points.get(path[i + 1] as usize)?, x - i as f32);
        Some((a.0.lerp(b.0, f), a.1.lerp(b.1, f).normalize_or(a.1), a.2.min(b.2)))
    }

    /// Its lights now: each goes slowly along its stream, comes up at the one end and goes down at the other. The ball's star is the first.
    pub fn lamps(&self, look: &SmokeLook) -> [Lamp; LAMPS] {
        std::array::from_fn(|k| {
            if let (0, Some(at)) = (k, self.heart()) {
                return Lamp { at, bright: look.heart * self.there, along: 0.0 };
            }
            let along = (k as f32 * 0.618_034 + self.ran * 0.6).rem_euclid(1.0);
            let Some((at, out, is)) = self.on(k, along) else { return Lamp::default() };
            // (Slow: once in seven to twelve seconds, and never under seven tenths.)
            let swells = 0.85 + 0.15 * (self.t * (0.5 + 0.05 * k as f32) + k as f32 * 2.0).sin();
            let bright = eased(0.0, 0.22, along) * (1.0 - eased(0.78, 1.0, along)) * swells * is * self.there;
            Lamp { at: at + out * (look.bulges_m * 1.1 + grown_m(look)), bright, along }
        })
    }

    /// How far a place may lie from the points and still be in it, and all of them: for the box round it.
    pub fn reaches(&self, look: &SmokeLook) -> Option<(f32, impl Iterator<Item = Vec3> + '_)> {
        (self.there > 0.01 && !self.points.is_empty()).then(|| (if self.shape == Shape::Inside { 1.2 } else { look.bulges_m * 1.7 + 0.06 + grown_m(look).max(0.0) }, self.points.iter().filter(|p| p.2 > 0.0).map(|p| p.0)))
    }

    /// The middle of the ball or of the hollow, how wide it is from there, and how many times longer behind.
    pub fn ball(&self) -> Option<(Vec3, f32, f32)> {
        match self.shape {
            Shape::Star => Some((self.up * -BALL_LOW_M, wide_m(self.shape, self.cloud), longer(self.pace))),
            Shape::Inside => Some((Vec3::ZERO, wide_m(self.shape, self.cloud), 1.0)),
            _ => None,
        }
    }

    /// What the card is told of its streams, its steady stars and its points (`spots` in smoke.wgsl).
    pub fn spots(&self, look: &SmokeLook) -> Vec<[f32; 4]> {
        let mut out = Vec::with_capacity((STREAMS * NODES + STEADY + self.points.len()) * 2);
        for s in 0..STREAMS {
            for n in 0..NODES {
                let p = self.paths.get(s).and_then(|p| self.points.get(p[n] as usize)).copied().unwrap_or_default();
                // Some run on top of the billows, some between them.
                let lift = grown_m(look) + look.bulges_m * (0.45 + 0.55 * ((s * 7 + n * 3) % 10) as f32 / 10.0);
                out.push((p.0 + p.1 * lift).extend(p.2).to_array());
                out.push(p.1.extend(0.0).to_array());
            }
        }
        for k in 0..STEADY {
            // (One without a size is none.)
            let star = look.steady.get(k).zip(self.steady.get(k));
            out.push(star.map_or([0.0; 4], |(s, at)| at.extend(s.size).to_array()));
            out.push(star.map_or([0.0; 4], |(s, _)| [s.color[0], s.color[1], s.color[2], 0.0]));
        }
        for p in &self.points {
            out.push((p.0 + p.1 * grown_m(look)).extend(p.2).to_array());
            out.push(p.1.extend(0.0).to_array());
        }
        out
    }

    pub fn many(&self) -> usize {
        self.points.len()
    }

    /// The cube round the body: its lowest corner, how long its sides are, and for each cell how far outside the skin it is (0.5 on it).
    pub fn cells(&self) -> (Vec3, f32, Vec<u8>) {
        let on = || self.points.iter().filter(|p| p.2 > 0.0);
        let (lo, hi) = on().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
        let n = CELLS;
        let mut out = vec![255u8; n * n * n];
        if lo.x > hi.x {
            return (Vec3::ZERO, 1.0, out);
        }
        let side = (hi - lo).max_element() + 2.0 * (DEEP_M + 0.02);
        let corner = (lo + hi) * 0.5 - Vec3::splat(side * 0.5);
        let cell = side / n as f32;
        let reach = REACH_M.max(2.0 * cell);
        let mut told = vec![[0.0f32; 2]; n * n * n];
        for &(at, way, _) in on() {
            let c = (at - corner) / cell - 0.5;
            let r = reach / cell;
            let from = |v: f32| (v - r).ceil().max(0.0) as usize;
            let to = |v: f32| ((v + r).floor() as usize).min(n - 1);
            for z in from(c.z)..=to(c.z) {
                for y in from(c.y)..=to(c.y) {
                    let row = (z * n + y) * n;
                    let (dy, dz) = ((y as f32 - c.y) * cell, (z as f32 - c.z) * cell);
                    let (d2, along) = (dy * dy + dz * dz, dy * way.y + dz * way.z);
                    for (x, told) in told[row..row + n].iter_mut().enumerate().take(to(c.x) + 1).skip(from(c.x)) {
                        let dx = (x as f32 - c.x) * cell;
                        let w = 1.0 - (d2 + dx * dx) / (reach * reach);
                        if w > 0.0 {
                            let w = w * w * w;
                            told[0] += w * (along + dx * way.x);
                            told[1] += w;
                        }
                    }
                }
            }
        }
        for (row, out) in told.chunks_exact(n).zip(out.chunks_exact_mut(n)) {
            // What no point tells of is inside only between two cells that are.
            let far = |t: &[f32; 2]| (t[1] > 1.0e-4).then(|| t[0] / t[1]);
            let mut last: Option<usize> = None;
            for x in 0..n {
                let Some(d) = far(&row[x]) else { continue };
                out[x] = ((0.5 + 0.5 * d / DEEP_M).clamp(0.0, 1.0) * 255.0).round() as u8;
                if let Some(from) = last.filter(|_| d < 0.0) {
                    out[from + 1..x].fill(0);
                }
                last = (d < 0.0).then_some(x);
            }
        }
        (corner, side, out)
    }
}

/// Streams over a skin: each from somewhere on it to the next point that lies up and round, and so on.
fn lay(points: &[(Vec3, Vec3, f32)], up: Vec3, coarse: f32) -> Vec<[u16; NODES]> {
    if points.len() < 2 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(STREAMS);
    for s in 0..STREAMS {
        let mut best: Vec<u16> = Vec::new();
        // A few tries from different places: the longest is taken.
        for k in 0..6 {
            let mut here = (((s * 6 + k) as f32 * 0.618_034).fract() * points.len() as f32) as usize % points.len();
            let round = if s % 2 == 0 { 0.75 } else { -0.75 };
            let mut path = vec![here as u16];
            while path.len() < NODES {
                let (at, way, _) = points[here];
                let wants = (up + way.cross(up) * round).normalize_or(up);
                let next = points
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| {
                        let d = p.0 - at;
                        let l = d.length() / coarse;
                        let fits = (0.05..0.17).contains(&l) && p.1.dot(way) > -0.3 && !path.contains(&(i as u16));
                        fits.then(|| (i, d.dot(wants) / (l * coarse) - (l - 0.10).abs() * 2.0))
                    })
                    .max_by(|a, b| a.1.total_cmp(&b.1));
                let Some((i, much)) = next else { break };
                if much < 0.1 {
                    break;
                }
                path.push(i as u16);
                here = i;
            }
            if path.len() > best.len() {
                best = path;
            }
            if best.len() == NODES {
                break;
            }
        }
        // One that ends sooner has its points closer together.
        let last = best.len() - 1;
        out.push(std::array::from_fn(|n| best[(n * last + (NODES - 1) / 2) / (NODES - 1)]));
    }
    out
}
