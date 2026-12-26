//! The sums of assets/shaders/far_ships.wgsl once more in Rust, for the tests: GitHub's machine has no graphics card, and
//! the one here is held to these (`the_card_draws_a_ship_as_its_twin_does`). The shader's words say what each part is.

use glam::{Mat3, Vec2, Vec3, Vec3Swizzles, Vec4};

use super::{FarFrame, Look, HOURS, SAILS, TURNS_S};

/// The bits of a ship's parts (`humanity_ship::fleet::parts`).
pub const DISC: u32 = 1;
pub const SPINE: u32 = 2;
pub const MAST: u32 = 4;
pub const SAIL: u32 = 8;
pub const BAND: u32 = 16;
/// A sail's leaves, as the shader's `LEAF` and `LEAF_SHARE`.
pub const LEAF: [f32; 4] = [1.0, 0.0964, -0.143, -0.023];
pub const LEAF_SHARE: f32 = 0.96;

const PI: f32 = std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ship {
    pub radius: f32,
    pub ring: f32,
    pub rings: f32,
    pub parts: u32,
    pub facing: u32,
    pub clock: u32,
    pub hull: u32,
    pub sail: u32,
    pub state: u32,
    pub lived: f32,
}

impl Ship {
    pub fn of([size, has, paint, _]: Look) -> Self {
        Ship {
            radius: (size & 0xffff) as f32 * 0.25,
            ring: (size >> 16) as f32 * 0.25,
            rings: (has & 0xff) as f32,
            parts: (has >> 8) & 0xff,
            facing: (has >> 16) & 0xff,
            clock: has >> 24,
            hull: paint & 0xff,
            sail: (paint >> 8) & 0xff,
            state: (paint >> 16) & 0xff,
            lived: (paint >> 24) as f32 / 255.0,
        }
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

/// What a ship looks like from one side: the shader's `Shape`.
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    pub outer: f32,
    pub hole: f32,
    pub half: f32,
    pub ring: f32,
    pub rings: f32,
    pub disc: f32,
    pub sail: f32,
    pub spine: f32,
    pub mast: f32,
    pub sun: Vec4,
    pub hull: Vec3,
    pub ground: Vec3,
    pub inner: Vec3,
    pub film: Vec3,
    pub lamps: Vec3,
}

/// `sun` in the ship's own axes.
pub fn shape_of(f: &FarFrame, tables: &[[f32; 4]], s: &Ship, sun: Vec3, lit: f32) -> Shape {
    let has = |part: u32, m: f32| if s.parts & part != 0 { m } else { 0.0 };
    let half = 0.5 * (s.rings * s.ring + (s.rings - 1.0) * f.train[1]);
    let hole = has(BAND, s.radius - f.core[3]);
    let (disc, sail) = (has(DISC, s.radius + f.core[2]), has(SAIL, s.radius * (f.more[2] + (f.more[3] - f.more[2]) * (s.sail >> 4) as f32 / 15.0)));
    let star = f.sun[3] * lit / PI;
    let film = xyz(tables[HOURS + (s.sail & 15) as usize]) * f.lamps[3];
    let on_hull = if sail > 0.0 { film } else { Vec3::ONE };
    let hull = xyz(tables[HOURS + SAILS + s.hull as usize]);
    let day = aboard(f, tables, s);
    let lamps = xyz(f.lamps) * (day[3] * s.lived / PI);
    let falls_in = sun.x.max(0.0) + if disc == 0.0 { (-sun.x).max(0.0) } else { 0.0 };
    let spread = falls_in * hole / (4.0 * half + hole);
    let ground = xyz(f.inside) * (xyz(day) / PI + on_hull * (star * spread)) + lamps;
    Shape {
        outer: s.radius + f.train[0],
        hole,
        half,
        ring: s.ring,
        rings: s.rings,
        disc,
        sail,
        spine: has(SPINE, f.core[0]),
        mast: has(MAST, f.core[1]),
        sun: sun.extend(star),
        hull: hull * on_hull,
        ground,
        inner: hull * 0.8 * ground,
        film: film * (star * sun.x.abs()),
        lamps,
    }
}

/// All the light a ship sends toward the eye (`eye`: which way that is, in the ship's own axes).
pub fn light_of(o: &Shape, eye: Vec3) -> Vec3 {
    let (sa, va) = (o.sun.x, eye.x);
    let (ls, vs) = ((1.0 - sa * sa).max(0.0).sqrt(), (1.0 - va * va).max(0.0).sqrt());
    let c = ((o.sun.truncate().dot(eye) - sa * va) / (ls * vs).max(1e-4)).clamp(-1.0, 1.0);
    let side = ls * vs * 0.5 * ((PI - c.acos()) * c + (1.0 - c * c).max(0.0).sqrt());
    let rim = PI * (o.outer * o.outer - o.hole * o.hole);
    let (by_stern, has_disc) = (va < 0.0, o.disc > 0.0);
    let hidden = if by_stern && has_disc { (o.disc - o.outer) * va.abs() / vs.max(1e-4) } else { 0.0 };
    let long = (o.rings * o.ring - hidden).max(0.0);
    let mut all = o.hull * (o.sun.w * side * o.outer * long) + o.lamps * (2.0 * o.outer * long * vs);
    let face = (sa * va.signum()).max(0.0) * va.abs() * o.sun.w;
    if by_stern && has_disc {
        all += o.hull * (PI * o.disc * o.disc * face);
    } else {
        all += o.hull * (rim * face) + o.lamps * (rim * va.abs());
        let off = 2.0 * o.half * vs / (va.abs() * o.hole.max(1.0)).max(1e-3);
        let u = (0.5 * off).min(1.0);
        let through = 2.0 * (u.acos() - u * (1.0 - u * u).sqrt()) / PI;
        let far_end = if has_disc { o.inner } else { Vec3::ZERO };
        all += o.ground.lerp(far_end, through) * (PI * o.hole * o.hole * va.abs());
    }
    if o.sail > 0.0 {
        let across = (2.0 * o.half * vs).min(o.sail * va.abs());
        let before = if by_stern { 0.0 } else { o.outer * (PI * o.outer * va + 2.0 * across) };
        if by_stern {
            all *= 1.0 - 0.6 * across / (2.0 * o.half * vs).max(1.0);
        }
        all += o.film * (PI * o.sail * o.sail * va.abs() - before);
    }
    all
}

fn round_hits(p: Vec3, d: Vec3, r: f32) -> [f32; 2] {
    let a = d.yz().length_squared().max(1e-9);
    let b = p.yz().dot(d.yz());
    let h = b * b - a * (p.yz().length_squared() - r * r);
    if h < 0.0 {
        return [1e30, -1e30];
    }
    let root = h.sqrt();
    [(-b - root) / a, (-b + root) / a]
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn turned(f: &FarFrame, o: &Shape, k: f32) -> f32 {
    let turns = ((9.80665 / (o.outer - f.train[0])).sqrt() * TURNS_S as f32 / (2.0 * PI)).round();
    fract(turns * f.more[1]) * (1.0 - 2.0 * (k - 2.0 * (k * 0.5).floor()))
}

fn mixed(a: f32, b: f32, c: f32) -> f32 {
    fract(Vec3::new(a, b, c).dot(Vec3::new(12.9898, 78.233, 37.719)).sin() * 43758.547)
}

/// A way from 0 to 1 that speeds up to the middle and slows down after it.
fn pushed(s: f32) -> f32 {
    if s < 0.5 { 2.0 * s * s } else { 1.0 - 2.0 * (1.0 - s) * (1.0 - s) }
}

/// Where craft `k` of ship `i` is, and how much of it shows. `other`: where the ship is that `other_of` names.
pub fn craft_at(f: &FarFrame, i: u32, k: u32, at: Vec3, other: Option<Vec3>, bow: Vec3, large: f32) -> Vec4 {
    let (a, b) = (i as f32, k as f32);
    let start = mixed(a, b, 3.0);
    if let Some(other) = other.filter(|_| k % 2 == 0) {
        let way = other - at;
        let far = way.length();
        let trips = (TURNS_S as f32 / (2.0 * (far / f.craft[3]).sqrt())).round().max(1.0);
        let s = fract(trips * f.more[1] + start);
        let rim = (0.5 * large / far).min(0.4);
        return (at + way * (rim + (1.0 - 2.0 * rim) * pushed(s))).extend(smoothstep(0.0, 0.02, s.min(1.0 - s)));
    }
    let round = 2.0 * PI * mixed(a, b, 4.0);
    let up = if bow.z.abs() > 0.7 { Vec3::X } else { Vec3::Z };
    let u = up.cross(bow).normalize();
    let out = (u * round.cos() + bow.cross(u) * round.sin() + bow * (2.0 * mixed(a, b, 5.0) - 0.6)).normalize();
    let s = fract((1.0 + 3.0 * mixed(a, b, 6.0)).floor() * f.more[1] + start);
    let gone = if s < 0.35 { pushed(s / 0.35) } else if s > 0.65 { pushed((1.0 - s) / 0.35) } else { 1.0 };
    (at + out * (large * (0.4 + (1.5 + 4.0 * mixed(a, b, 7.0)) * gone))).extend(smoothstep(0.0, 0.02, gone))
}

fn ring_at(f: &FarFrame, o: &Shape, x: f32) -> [f32; 2] {
    let u = (x + o.half).clamp(0.0, 2.0 * o.half);
    let k = (u / (o.ring + f.train[1])).floor().min(o.rings - 1.0);
    [k, (u - k * (o.ring + f.train[1])) / o.ring]
}

fn blocks(f: &FarFrame, o: &Shape, at: [f32; 2], yz: Vec2, round_blocks: f32, sharp: f32) -> f32 {
    let around = fract(yz.y.atan2(yz.x) / (2.0 * PI) + turned(f, o, at[0]) + 1.0);
    let along = 2.0 * (o.ring * round_blocks / (4.0 * PI * o.outer)).round().max(1.0);
    1.0 + (2.0 * mixed((around * round_blocks).floor(), (at[1] * along).floor(), at[0]) - 1.0) * sharp
}

fn sail_at(o: &Shape, yz: Vec2, sharp: f32) -> Vec4 {
    let r = yz.length() / o.sail;
    if r > 1.0 {
        return Vec4::ZERO;
    }
    let around = yz.y.atan2(yz.x) * (13.0 / (2.0 * PI));
    let (mut layers, mut clear) = (0.0, 1.0);
    for c in 0..3 {
        let leaf = [LEAF[0] + LEAF[2] * c as f32, LEAF[1] + LEAF[3] * c as f32];
        let t = (r - 0.1) / (leaf[0] - 0.1);
        let off = fract(around + c as f32 / 3.0 + 0.5) - 0.5;
        if t > 0.0 && t < 1.0 && r * (off * (2.0 * PI / 13.0)).sin().abs() < leaf[1] * 4.0 * t * (1.0 - t) {
            layers += 1.0 / LEAF_SHARE;
            clear *= 0.3;
        }
    }
    (o.film * (1.0 + (layers - 1.0) * sharp)).extend(0.6 + (1.0 - clear - 0.6) * sharp)
}

/// What is seen of a ship along the line `p` + t `d`, in its own axes.
pub fn trace(f: &FarFrame, o: &Shape, p: Vec3, d: Vec3, sharp: f32) -> Vec4 {
    let dx = if d.x.abs() < 1e-6 { 1e-6 } else { d.x };
    let star = o.sun.w;
    let sun = o.sun.truncate().yz();
    let solid = |c: Vec3| c.extend(1.0);
    let (mut first, mut seen) = (1e30, Vec4::ZERO);

    let hull = round_hits(p, d, o.outer);
    let x = p.x + dx * hull[0];
    let end = -dx.signum() * o.half;
    let te = (end - p.x) / dx;
    if hull[0] < hull[1] && x.abs() <= o.half {
        first = hull[0];
        let at = ring_at(f, o, x);
        let q = (p + d * hull[0]).yz();
        let lit = o.hull * (star * (q / o.outer).dot(sun).max(0.0));
        seen = solid(if at[1] > 1.0 { lit * 0.15 } else { lit * (1.0 + (blocks(f, o, at, q, 24.0, sharp) - 1.0) * 0.15) + o.lamps * blocks(f, o, at, q, 96.0, sharp) });
    } else if te > hull[0] && te < hull[1] {
        first = te;
        if (p + d * te).yz().length_squared() >= o.hole * o.hole {
            seen = solid(o.hull * (star * (o.sun.x * end.signum()).max(0.0)) + o.lamps);
        } else {
            let ground = round_hits(p, d, o.hole)[1];
            let spine = round_hits(p, d, o.spine);
            let gx = p.x + dx * ground;
            if o.spine > 0.0 && spine[0] < spine[1] && spine[0] > te && (p.x + dx * spine[0]).abs() < o.half {
                seen = solid(o.inner);
            } else if gx.abs() <= o.half {
                let at = ring_at(f, o, gx);
                seen = solid(o.ground * if at[1] > 1.0 { 0.1 } else { 1.0 + (blocks(f, o, at, (p + d * ground).yz(), 48.0, sharp) - 1.0) * 0.5 });
            } else if o.disc > 0.0 {
                seen = solid(o.inner);
            }
        }
    }

    let stern = -o.half - f.train[2] - f.train[3];
    let by_side = |t: f32, r: f32| o.hull * (star * ((p + d * t).yz() / r).dot(sun).max(0.0));
    if o.disc > 0.0 {
        let rim = round_hits(p, d, o.disc);
        let back = (stern - p.x) / dx;
        let at = p.x + dx * rim[0];
        if dx > 0.0 && back > rim[0] && back < rim[1] && back < first {
            first = back;
            seen = solid(o.hull * (star * (-o.sun.x).max(0.0)));
        } else if rim[0] < rim[1] && rim[0] < first && at >= stern && at <= stern + f.train[3] {
            first = rim[0];
            seen = solid(by_side(rim[0], o.disc));
        }
    }
    if o.mast > 0.0 {
        let mast = round_hits(p, d, 20.0);
        let at = p.x + dx * mast[0];
        if mast[0] < mast[1] && mast[0] < first && at >= o.half && at <= o.half + o.mast {
            seen = solid(by_side(mast[0], 20.0));
        }
    }
    if o.sail > 0.0 {
        let film = sail_at(o, (p + d * ((stern - p.x) / dx)).yz(), sharp);
        seen = if dx > 0.0 { film + seen * (1.0 - film.w) } else { seen + film * (1.0 - seen.w) };
    }
    seen
}

/// The round thing that holds all of a ship: where along its axis its middle is, and its radius.
pub fn bounds(f: &FarFrame, o: &Shape) -> [f32; 2] {
    let bow = o.half + o.mast;
    let stern = if o.disc > 0.0 { -o.half - f.train[2] - f.train[3] } else { -o.half };
    let tall = o.outer.max(o.disc);
    if o.sail > 0.0 {
        return [stern, o.sail.max((bow - stern).hypot(tall))];
    }
    [0.5 * (bow + stern), (0.5 * (bow - stern)).hypot(tall)]
}
