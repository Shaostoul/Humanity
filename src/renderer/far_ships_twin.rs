//! The sums of assets/shaders/far_ships.wgsl once more in Rust, for the tests: GitHub's machine has no graphics card, and
//! the one here is held to these (`the_card_draws_a_ship_as_its_twin_does`). The shader's words say what each part is.

use glam::{Mat3, Vec2, Vec3, Vec3Swizzles, Vec4};

use super::{FarFrame, Look, HOURS, PAINTS_AT, TIERS, TIERS_AT, TURNS_S};

/// The bits of a ship's parts, and the state of our own (`humanity_ship::fleet`).
pub const SPINE: u32 = 1;
pub const MAST: u32 = 2;
pub const SAIL: u32 = 4;
pub const OURS: u32 = 3;
/// A sail's leaves, as the shader's `LEAF` and `LEAF_SHARE`.
pub const LEAF: [f32; 4] = [1.0, 0.0964, -0.143, -0.023];
pub const LEAF_SHARE: f32 = 0.96;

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

/// One pair of rings of tier `k`: how wide its hull is, the hole down it, how far from the waist it reaches, one ring's length.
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
    Pair { outer: t[0] + f.train[0], hole: t[0] - f.core[3], half: long + 0.5 * f.train[1], long }
}

/// What a ship looks like from one side: the shader's `Shape`, with its pairs of rings, the smallest first.
#[derive(Debug, Clone)]
pub struct Shape {
    pub rings: Vec<Pair>,
    pub outer: f32,
    pub hole: f32,
    pub half: f32,
    pub stern: f32,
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
    let rings: Vec<Pair> = (0..TIERS as u32).filter(|k| s.pairs >> k & 1 == 1).map(|k| pair_of(f, tables, s.length, k)).collect();
    let (outer, hole, half) = rings.last().map_or((0.0, 0.0, 0.0), |r| (r.outer, r.hole, r.half));
    let of_disc = tables[TIERS_AT + s.disc.max(1) as usize - 1][0];
    let radius = rings.last().map_or(of_disc, |r| r.outer - f.train[0]);
    let disc = if s.disc > 0 { of_disc + f.core[2] } else { 0.0 };
    let stern = match (s.disc > 0, rings.is_empty()) {
        (true, true) => -0.5 * f.train[3],
        (true, false) => -half - f.train[2] - f.train[3],
        _ => -half,
    };
    let sail = has(SAIL, radius * (f.more[2] + (f.more[3] - f.more[2]) * (s.sail >> 4) as f32 / 15.0));
    let star = f.sun[3] * lit / PI;
    let film = xyz(tables[HOURS + (s.sail & 15) as usize]) * f.lamps[3];
    let on_hull = if sail > 0.0 { film } else { Vec3::ONE };
    let hull = xyz(tables[PAINTS_AT + s.paint as usize]);
    let day = aboard(f, tables, s);
    let lamps = xyz(f.lamps) * (day[3] / PI);
    let falls_in = sun.x.max(0.0) + if disc == 0.0 { (-sun.x).max(0.0) } else { 0.0 };
    let spread = falls_in * hole / (4.0 * half + hole).max(1.0);
    let ground = xyz(f.inside) * (xyz(day) / PI + on_hull * (star * spread)) + lamps;
    Shape {
        rings,
        outer,
        hole,
        half,
        stern,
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

/// What share of a round opening of radius 1 a round thing of radius `r` covers whose middle is `off` to one side.
pub fn covered(r: f32, off: f32) -> f32 {
    if off <= 1.0 - r {
        return r * r;
    }
    if off >= 1.0 + r {
        return 0.0;
    }
    let x = (off * off + 1.0 - r * r) / (2.0 * off);
    let y = off - x;
    let near = x.clamp(-1.0, 1.0).acos() - x * (1.0 - x * x).max(0.0).sqrt();
    (near + r * r * (y / r).clamp(-1.0, 1.0).acos() - y * (r * r - y * y).max(0.0).sqrt()) / PI
}

/// How bright the open end of a ship's rings is on the whole.
fn open_end(o: &Shape, slope: f32, end: Vec3, far: Vec3) -> Vec3 {
    let mut seen = Vec3::ZERO;
    let mut inner: Option<Pair> = None;
    for ring in &o.rings {
        let slant = slope / ring.hole;
        let past = covered(1.0, 2.0 * ring.half * slant);
        seen = match inner {
            None => o.ground.lerp(far, past),
            Some(inner) => {
                let r = inner.outer / ring.hole;
                let back = (ring.half - inner.half) * slant;
                let its_end = covered(r, back);
                let room = r.min(1.0).asin() + r * (1.0 - r * r).max(0.0).sqrt() - 2.0 * r * back - 0.5 * PI * r * r;
                let its_side = ((4.0 * r * inner.half * slant).min(room).max(0.0) / PI).min(1.0 - its_end);
                let hole = inner.hole / inner.outer;
                let left = 1.0 - its_end - its_side;
                end.lerp(seen, hole * hole) * its_end + (o.inner + o.lamps) * its_side + o.ground * left.min(1.0 - past) + far * (left - 1.0 + past).max(0.0)
            }
        };
        inner = Some(*ring);
    }
    seen
}

/// All the light a ship sends toward the eye (`eye`: which way that is, in the ship's own axes).
pub fn light_of(f: &FarFrame, o: &Shape, eye: Vec3) -> Vec3 {
    let (sa, va) = (o.sun.x, eye.x);
    let (ls, vs) = ((1.0 - sa * sa).max(0.0).sqrt(), (1.0 - va * va).max(0.0).sqrt());
    let c = ((o.sun.truncate().dot(eye) - sa * va) / (ls * vs).max(1e-4)).clamp(-1.0, 1.0);
    let side = o.sun.w * ls * vs * 0.5 * ((PI - c.acos()) * c + (1.0 - c * c).max(0.0).sqrt());
    let (by_stern, has_disc, has_rings) = (va < 0.0, o.disc > 0.0, o.outer > 0.0);
    let hidden = if by_stern && has_disc { (o.disc - o.outer) * va.abs() / vs.max(1e-4) } else { 0.0 };
    let long = if has_rings { (2.0 * o.half - f.train[1] - hidden).max(0.0) } else { 0.0 };
    let mut all = o.hull * (side * o.outer * long) + o.lamps * (2.0 * o.outer * long * vs);
    let face = (sa * va.signum()).max(0.0) * o.sun.w;
    if has_disc {
        let hides = if by_stern { 0.0 } else { o.outer * o.outer };
        all += o.hull * (side * o.disc * f.train[3]) + o.hull * (PI * (o.disc * o.disc - hides).max(0.0) * va.abs() * face);
    }
    if has_rings && !(by_stern && has_disc) {
        let end = o.hull * face + o.lamps;
        let far = if has_disc { o.inner } else { Vec3::ZERO };
        let hole = o.hole * o.hole;
        all += (end * (o.outer * o.outer - hole) + open_end(o, vs / va.abs().max(1e-4), end, far) * hole) * (PI * va.abs());
    }
    if o.sail > 0.0 {
        let wide = if has_rings { o.outer } else { o.disc };
        let across = (2.0 * o.half * vs).min(o.sail * va.abs());
        let before = if by_stern { 0.0 } else { wide * (PI * wide * va + 2.0 * across) };
        if by_stern {
            all *= if has_rings { 1.0 - 0.6 * across / (2.0 * o.half * vs).max(1.0) } else { 0.4 };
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

fn turned(f: &FarFrame, radius: f32, k: f32) -> f32 {
    let turns = ((9.80665 / radius).sqrt() * TURNS_S as f32 / (2.0 * PI)).round();
    fract(turns * f.more[1]) * (1.0 - 2.0 * k)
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

fn ring_at(ring: &Pair, x: f32) -> [f32; 2] {
    [if x > 0.0 { 1.0 } else { 0.0 }, (x.abs() - ring.half + ring.long) / ring.long]
}

fn blocks(f: &FarFrame, ring: &Pair, at: [f32; 2], yz: Vec2, round_blocks: f32, sharp: f32) -> f32 {
    let around = fract(yz.y.atan2(yz.x) / (2.0 * PI) + turned(f, ring.outer - f.train[0], at[0]) + 1.0);
    let along = 2.0 * (ring.long * round_blocks / (4.0 * PI * ring.outer)).round().max(1.0);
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
    let end = -dx.signum();
    let across = |t: f32| (p + d * t).yz();
    let by_side = |t: f32, r: f32| o.hull * (star * (across(t) / r).dot(sun).max(0.0));
    let (mut first, mut seen) = (1e30, Vec4::ZERO);

    let mut widest = true;
    for ring in o.rings.iter().rev() {
        let (hull, hole) = (round_hits(p, d, ring.outer), round_hits(p, d, ring.hole));
        let (x, gx, te) = (p.x + dx * hull[0], p.x + dx * hole[1], (end * ring.half - p.x) / dx);
        if hull[0] < hull[1] && x.abs() <= ring.half {
            if hull[0] < first {
                first = hull[0];
                let (at, q) = (ring_at(ring, x), across(hull[0]));
                let lit = if widest { by_side(hull[0], ring.outer) } else { o.inner };
                seen = if at[1] < 0.0 { lit * 0.15 } else { lit * (1.0 + (blocks(f, ring, at, q, 24.0, sharp) - 1.0) * 0.15) + o.lamps * blocks(f, ring, at, q, 96.0, sharp) }.extend(1.0);
            }
        } else if te > hull[0] && te < hull[1] && !(te > hole[0] && te < hole[1]) {
            if te < first {
                first = te;
                seen = (o.hull * (star * (o.sun.x * end).max(0.0)) + o.lamps).extend(1.0);
            }
        } else if hole[0] < hole[1] && gx.abs() <= ring.half && hole[1] < first {
            first = hole[1];
            let at = ring_at(ring, gx);
            seen = (o.ground * if at[1] < 0.0 { 0.1 } else { 1.0 + (blocks(f, ring, at, across(hole[1]), 48.0, sharp) - 1.0) * 0.5 }).extend(1.0);
        }
        widest = false;
    }
    if o.spine > 0.0 {
        let spine = round_hits(p, d, o.spine);
        if spine[0] < spine[1] && spine[0] < first && (p.x + dx * spine[0]).abs() < o.half {
            first = spine[0];
            seen = o.inner.extend(1.0);
        }
    }
    if o.disc > 0.0 {
        let rim = round_hits(p, d, o.disc);
        let face = (if dx > 0.0 { o.stern } else { o.stern + f.train[3] } - p.x) / dx;
        let at = p.x + dx * rim[0];
        if face > rim[0] && face < rim[1] {
            if face < first {
                first = face;
                let closes = dx < 0.0 && across(face).length_squared() < o.hole * o.hole;
                seen = if closes { o.inner } else { o.hull * (star * (o.sun.x * end).max(0.0)) }.extend(1.0);
            }
        } else if rim[0] < rim[1] && rim[0] < first && at >= o.stern && at <= o.stern + f.train[3] {
            first = rim[0];
            seen = by_side(rim[0], o.disc).extend(1.0);
        }
    }
    if o.mast > 0.0 {
        let mast = round_hits(p, d, 20.0);
        let at = p.x + dx * mast[0];
        if mast[0] < mast[1] && mast[0] < first && at >= o.half && at <= o.half + o.mast {
            seen = by_side(mast[0], 20.0).extend(1.0);
        }
    }
    if o.sail > 0.0 {
        let film = sail_at(o, across((o.stern - p.x) / dx), sharp);
        seen = if dx > 0.0 { film + seen * (1.0 - film.w) } else { seen + film * (1.0 - seen.w) };
    }
    seen
}

/// The round thing that holds all of a ship: where along its axis its middle is, and its radius.
pub fn bounds(f: &FarFrame, o: &Shape) -> [f32; 2] {
    let bow = if o.outer > 0.0 { o.half + o.mast } else { o.stern + f.train[3] };
    let tall = o.outer.max(o.disc);
    if o.sail > 0.0 {
        return [o.stern, o.sail.max((bow - o.stern).hypot(tall))];
    }
    [0.5 * (bow + o.stern), (0.5 * (bow - o.stern)).hypot(tall)]
}
