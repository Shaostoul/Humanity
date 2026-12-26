//! WHAT ONE SHIP OUT THERE SENDS TO THE EYE, worked out here as assets/shaders/far_ships.wgsl does (`shape_of`, `light_of`: the
//! shader's words say what each part is), and what all of them together send to our own ship: the sky and the light on our
//! hull come from the same records by the same sums. The rest of the shader is in far_ships_twin.rs, for the tests.

use glam::{Mat3, Mat4, Vec3, Vec4};

use super::{FarFrame, Look, CUP_AT, HOURS, PAINTS_AT, TIERS, TIERS_AT};
use crate::renderer::far_cup::{A_WAY, CROWNS, WAYS};

/// The bits of a ship's parts, and the state of our own (`humanity_ship::fleet`).
pub const SPINE: u32 = 1;
pub const MAST: u32 = 2;
pub const SAIL: u32 = 4;
pub const OURS: u32 = 3;

const PI: f32 = std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ship {
    pub pairs: u32,
    pub length: u32,
    pub disc: u32,
    pub parts: u32,
    pub facing: u32,
    pub clock: u32,
    pub paint: u32,
    pub sail: u32,
    pub state: u32,
}

impl Ship {
    pub fn of([rings, has, more, _]: Look) -> Self {
        Ship {
            pairs: rings & ((1 << TIERS) - 1),
            length: (rings >> 8 & 0xff).clamp(1, 3),
            disc: (rings >> 16 & 0xff).min(TIERS as u32),
            parts: has & 0xff,
            facing: has >> 8 & 0xff,
            clock: has >> 16 & 0xff,
            paint: has >> 24,
            sail: more & 0xff,
            state: more >> 8 & 0xff,
        }
    }

    pub fn look(&self) -> Look {
        [self.pairs | self.length << 8 | self.disc << 16, self.parts | self.facing << 8 | self.clock << 16 | self.paint << 24, self.sail | self.state << 8, 5]
    }
}

pub fn xyz(v: [f32; 4]) -> Vec3 {
    Vec3::new(v[0], v[1], v[2])
}

/// Which way a ship's bow points.
pub fn axis_of(f: &FarFrame, s: &Ship) -> Vec3 {
    let a = match s.facing & 3 {
        0 => -xyz(f.sun),
        2 => Vec3::Z,
        _ => Vec3::Y,
    };
    let k = (s.facing >> 2) as f32 + 0.5;
    let lean = f.rules[3] * (k / 64.0).sqrt();
    let round = k * 2.399_963_2;
    let up = if a.z.abs() > 0.7 { Vec3::X } else { Vec3::Z };
    let u = up.cross(a).normalize();
    let w = a.cross(u);
    (a * lean.cos() + (u * round.cos() + w * round.sin()) * lean.sin()).normalize()
}

/// The ship's own axes: x the bow, y and z square to it.
pub fn axes_of(f: &FarFrame, s: &Ship) -> Mat3 {
    let x = axis_of(f, s);
    let up = if x.z.abs() > 0.7 { Vec3::X } else { Vec3::Z };
    let y = up.cross(x).normalize();
    Mat3::from_cols(x, y, x.cross(y))
}

/// How much of the star a ship at `at` sees past the planet.
pub fn sunlit(f: &FarFrame, at: Vec3) -> f32 {
    let (from_planet, sun) = (at - xyz(f.planet), xyz(f.sun));
    let ahead = from_planet.dot(sun);
    if ahead >= 0.0 {
        return 1.0;
    }
    let off = (from_planet - sun * ahead).length();
    let edge = -ahead * 0.00465;
    smoothstep(f.planet[3] - edge, f.planet[3] + edge, off)
}

pub fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The light aboard at a ship's hour, and how far its lamps are up.
fn aboard(f: &FarFrame, tables: &[[f32; 4]], s: &Ship) -> [f32; 4] {
    let t = (f.more[0] + s.clock as f32 / 256.0).fract() * HOURS as f32;
    let i = t as usize;
    let (a, b, k) = (tables[i % HOURS], tables[(i + 1) % HOURS], t - i as f32);
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * k)
}

/// One pair of rings of tier `k`: how wide its hull is, the hole down it (its floor), how far from the waist it reaches, one ring's length.
#[derive(Debug, Clone, Copy)]
pub struct Pair {
    pub outer: f32,
    pub hole: f32,
    pub half: f32,
    pub long: f32,
}

pub fn pair_of(f: &FarFrame, tables: &[[f32; 4]], length: u32, k: u32) -> Pair {
    let t = tables[TIERS_AT + k as usize];
    let long = t[length as usize];
    Pair { outer: t[0] + f.train[0], hole: t[0], half: long + 0.5 * f.train[1], long }
}

/// What a ship looks like from one side: the shader's `Shape`, with its pairs of rings, the smallest first.
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    pub rings: [Option<Pair>; TIERS],
    pub outer: f32,
    pub hole: f32,
    pub half: f32,
    /// Which of the three lengths its rings have; 0 for a disc alone.
    pub length: usize,
    pub stern: f32,
    pub disc: f32,
    pub sail: f32,
    pub spine: f32,
    pub mast: f32,
    pub sun: Vec4,
    pub hull: Vec3,
    pub ground: Vec3,
    pub inner: Vec3,
    pub film: f32,
    /// The three crowns' colours.
    pub colors: [Vec3; CROWNS],
    /// How much of the leaves' picture there is to see.
    pub pictured: f32,
    pub glow: Vec4,
    pub lamps: Vec3,
}

impl Shape {
    /// The light of film that is lit so much of each crown.
    pub fn film_light(&self, crowns: [f32; 4]) -> Vec3 {
        (0..CROWNS).map(|c| self.colors[c] * crowns[c]).sum::<Vec3>() * self.film
    }

    /// Where along the ship the ring is that the leaves stand on, and where their middle is.
    pub fn leaves_ring(&self, f: &FarFrame) -> f32 {
        self.stern + f.train[3] + 0.5 * f.train[2]
    }

    pub fn leaves_middle(&self, f: &FarFrame) -> f32 {
        self.leaves_ring(f) + f.more[3] * self.sail / f.more[2]
    }
}

/// `sun` in the ship's own axes.
pub fn shape_of(f: &FarFrame, tables: &[[f32; 4]], s: &Ship, sun: Vec3, lit: f32) -> Shape {
    let has = |part: u32, m: f32| if s.parts & part != 0 { m } else { 0.0 };
    let rings: [Option<Pair>; TIERS] = std::array::from_fn(|k| (s.pairs >> k & 1 == 1).then(|| pair_of(f, tables, s.length, k as u32)));
    let widest = rings.iter().flatten().last();
    let (outer, hole, half) = widest.map_or((0.0, 0.0, 0.0), |r| (r.outer, r.hole, r.half));
    let of_disc = tables[TIERS_AT + s.disc.max(1) as usize - 1][0];
    let radius = widest.map_or(of_disc, |r| r.outer - f.train[0]);
    let disc = if s.disc > 0 { of_disc + f.core[2] } else { 0.0 };
    let stern = match (s.disc > 0, widest.is_none()) {
        (true, true) => -0.5 * f.train[3],
        (true, false) => -half - f.train[2] - f.train[3],
        _ => -half,
    };
    let sail = has(SAIL, radius * f.more[2]);
    let star = f.sun[3] * lit / PI;
    let hull = xyz(tables[PAINTS_AT + s.paint as usize]);
    let day = aboard(f, tables, s);
    let lamps = xyz(f.lamps) * (day[3] / PI);
    let falls_in = sun.x.max(0.0) + if disc == 0.0 { (-sun.x).max(0.0) } else { 0.0 };
    let spread = falls_in * hole / (4.0 * half + hole).max(1.0);
    let ground = xyz(f.inside) * (xyz(day) / PI + Vec3::splat(star * spread)) + lamps;
    let mut shape = Shape {
        rings,
        outer,
        hole,
        half,
        length: if widest.is_some() { s.length as usize } else { 0 },
        stern,
        disc,
        sail,
        spine: has(SPINE, f.core[0]),
        mast: has(MAST, f.core[1]),
        sun: sun.extend(star),
        hull,
        ground,
        inner: hull * 0.8 * ground,
        film: f.lamps[3] * star * sun.x.abs(),
        colors: std::array::from_fn(|c| xyz(tables[HOURS + s.sail as usize * CROWNS + c])),
        pictured: 1.0,
        glow: Vec4::W,
        lamps,
    };
    if sail > 0.0 {
        shape.glow = shape.film_light(tables[CUP_AT + A_WAY * WAYS]).extend(0.0);
    }
    shape
}

/// What share of a round opening of radius 1 a round thing of radius `r` covers whose middle is `off` to one side.
pub fn covered(r: f32, off: f32) -> f32 {
    if off <= (1.0 - r).abs() {
        return (r * r).min(1.0);
    }
    if off >= 1.0 + r {
        return 0.0;
    }
    let x = (off * off + 1.0 - r * r) / (2.0 * off);
    let y = off - x;
    let near = x.clamp(-1.0, 1.0).acos() - x * (1.0 - x * x).max(0.0).sqrt();
    (near + r * r * (y / r).clamp(-1.0, 1.0).acos() - y * (r * r - y * y).max(0.0).sqrt()) / PI
}

/// How much of a ring's floor all round its spokes take, seen at a slope.
pub fn bars(f: &FarFrame, slope: f32) -> f32 {
    f.aside[2] * (1.0 + 0.55 * slope)
}

/// How bright the open end of a ship's rings is on the whole.
fn open_end(f: &FarFrame, o: &Shape, slope: f32, by_stern: bool, end: Vec3, far: Vec3) -> Vec3 {
    let wall = if o.disc > 0.0 { 0.0 } else { f.core[3] };
    let mut seen = Vec3::ZERO;
    let mut inner: Option<Pair> = None;
    let mut floors: f32 = o.rings.iter().flatten().map(|r| r.hole).sum();
    for ring in o.rings.iter().flatten() {
        let share = (bars(f, slope) * floors / ring.hole).clamp(1e-4, 0.3);
        floors -= ring.hole;
        let way_in = ring.hole - if by_stern { wall } else { 0.0 };
        let slant = slope / way_in;
        let past = covered(ring.hole / way_in, 2.0 * ring.half * slant);
        seen = match inner {
            None => {
                let waist = covered(ring.hole / way_in, ring.half * slant);
                let shut = if by_stern { 0.0 } else { past - covered(1.0 - wall / way_in, 2.0 * ring.half * slant) };
                let veil = share * (4.0 + 2.0 * share * share.ln());
                o.ground * (1.0 - waist) + (o.ground * (waist - past) + far * (past - shut) + o.inner * shut).lerp(o.inner * waist, veil)
            }
            Some(inner) => {
                let r = inner.outer / way_in;
                let back = (ring.half - inner.half) * slant;
                let its_end = covered(r, back);
                let room = r.min(1.0).asin() + r * (1.0 - r * r).max(0.0).sqrt() - 2.0 * r * back - 0.5 * PI * r * r;
                let its_side = ((4.0 * r * inner.half * slant).min(room).max(0.0) / PI).min(1.0 - its_end);
                let hole = inner.hole / inner.outer;
                let left = 1.0 - its_end - its_side;
                let clear = (1.0 - 2.0 * share / (1.0 + r)).max(0.0);
                let behind = o.inner.lerp(far, clear * clear);
                end.lerp(seen, hole * hole) * its_end + (o.inner + o.lamps) * its_side + o.ground * left.min(1.0 - past) + behind * (left - 1.0 + past).max(0.0)
            }
        };
        inner = Some(Pair { hole: way_in, ..*ring });
    }
    seen
}

/// All the light a ship sends toward the eye (`eye`: which way that is, in the ship's own axes).
pub fn light_of(f: &FarFrame, tables: &[[f32; 4]], o: &Shape, eye: Vec3) -> Vec3 {
    let (sa, va) = (o.sun.x, eye.x);
    let (ls, vs) = ((1.0 - sa * sa).max(0.0).sqrt(), (1.0 - va * va).max(0.0).sqrt());
    let c = ((o.sun.truncate().dot(eye) - sa * va) / (ls * vs).max(1e-4)).clamp(-1.0, 1.0);
    let side = o.sun.w * ls * vs * 0.5 * ((PI - c.acos()) * c + (1.0 - c * c).max(0.0).sqrt()).max(0.0);
    let (by_stern, has_disc, has_rings) = (va < 0.0, o.disc > 0.0, o.outer > 0.0);
    let hidden = if by_stern && has_disc { (o.disc - o.outer) * va.abs() / vs.max(1e-4) } else { 0.0 };
    let long = if has_rings { (2.0 * o.half - f.train[1] - hidden).max(0.0) } else { 0.0 };
    let glow = o.glow.truncate();
    let mut sides = o.hull * (side * o.glow.w * o.outer * long) + (o.lamps + o.hull * glow) * (2.0 * o.outer * long * vs);
    let mut ends = Vec3::ZERO;
    let face = (sa * va.signum()).max(0.0) * o.sun.w;
    if has_disc {
        let hides = if by_stern { 0.0 } else { o.outer * o.outer };
        sides += o.hull * (side * o.disc * f.train[3]);
        ends += o.hull * (PI * (o.disc * o.disc - hides).max(0.0) * va.abs() * face);
    }
    if has_rings && !(by_stern && has_disc) {
        let end = o.hull * (Vec3::splat(face * o.glow.w) + glow) + o.lamps;
        let far = if has_disc { o.inner } else { Vec3::ZERO };
        let hole = (o.hole - if by_stern { f.core[3] } else { 0.0 }).powi(2);
        ends += (end * (o.outer * o.outer - hole) + open_end(f, o, vs / va.abs().max(1e-4), by_stern, end, far) * hole) * (PI * va.abs());
    }
    if o.sail > 0.0 {
        let at = va.clamp(-1.0, 1.0).acos() / PI * (WAYS - 1) as f32;
        let way = (at as usize).min(WAYS - 2);
        let first = CUP_AT + A_WAY * way;
        let row = |k: usize| Vec4::from(tables[first + k]).lerp(Vec4::from(tables[first + A_WAY + k]), at - way as f32);
        let behind = row(2 + o.length);
        let leaves = o.film_light((row(0) + row(1) - behind).max(Vec4::ZERO).to_array()) * (o.sail * o.sail);
        return sides * behind.w + ends * row(A_WAY - 1)[o.length] + leaves;
    }
    sides + ends
}

/// What a ship at `at` (metres from us) sends here, on a surface that faces it: irradiance, light units.
pub fn sends(f: &FarFrame, tables: &[[f32; 4]], look: Look, at: Vec3) -> Vec3 {
    let (ship, far) = (Ship::of(look), at.length_squared().max(1.0));
    let axes = axes_of(f, &ship).transpose();
    let shape = shape_of(f, tables, &ship, axes * xyz(f.sun), sunlit(f, at));
    light_of(f, tables, &shape, axes * (-at / far.sqrt())) / far
}

/// THE LIGHT OF ALL SHIPS TOGETHER, as it falls on what is near ours: for each colour the matrix M with which a surface that
/// faces n is lit by (n, 1) M (n, 1). A lamp's light on a surface goes by the cosine, nothing from behind; the best such
/// form is 3/32 + c/2 + 15/32 c2 of that cosine c, and the forms of any number of lamps add up. For a whole sky it is
/// within about 3% (Ramamoorthi and Hanrahan, "An Efficient Representation for Irradiance Environment Maps", 2001).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightRound(pub [Mat4; 3]);

impl Default for LightRound {
    fn default() -> Self {
        LightRound([Mat4::ZERO; 3])
    }
}

impl LightRound {
    /// `light` from the way `way`, both as [`sends`] has them.
    pub fn add(&mut self, way: Vec3, light: Vec3) {
        let square = |by: f32| (way * (by * 15.0 / 32.0)).extend(by * 0.25);
        let one = Mat4::from_cols(square(way.x), square(way.y), square(way.z), (way * 0.25).extend(3.0 / 32.0));
        for (sum, light) in self.0.iter_mut().zip(light.to_array()) {
            *sum += one * light;
        }
    }

    pub fn and(mut self, more: &LightRound) -> LightRound {
        self.0.iter_mut().zip(more.0).for_each(|(a, b)| *a += b);
        self
    }

    /// On a surface that faces `n`.
    pub fn on(&self, n: Vec3) -> Vec3 {
        let n = n.extend(1.0);
        Vec3::from(self.0.map(|m| n.dot(m * n).max(0.0)))
    }

    /// `CameraUniforms::fleet_light`: the same over pi, for a surface's direction in the frame `to_render` turns these into.
    pub fn rows(&self, to_render: Mat3) -> [[[f32; 4]; 4]; 3] {
        let turn = Mat4::from_mat3(to_render);
        self.0.map(|m| (turn * m * turn.transpose() * (1.0 / PI)).to_cols_array_2d())
    }
}
