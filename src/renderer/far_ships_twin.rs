//! The sums of assets/shaders/far_ships.wgsl once more in Rust, for the tests: GitHub's machine has no graphics card, and
//! the one here is held to these (`the_card_draws_a_ship_as_its_twin_does`). The shader's words say what each part is; a
//! ship's light is in far_ships_sums.rs, which the game uses too.

use glam::{Vec2, Vec3, Vec3Swizzles, Vec4};

pub use super::sums::*;
use super::{FarFrame, TURNS_S};
use crate::renderer::far_cup::{Cup, SIDE, WAYS};

/// From how many pixels wide to how many an eye gets used to a ship, and how bright its brightest part is then.
pub const SEEN: [f32; 3] = [8.0, 40.0, 1.6];

const PI: f32 = std::f32::consts::PI;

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

/// The leaves in a ship's picture, as the graphics card reads them: the near side's and the far side's.
fn leaves_at(cup: &Cup, o: &Shape, off: Vec3, d: Vec3) -> [Vec4; 2] {
    let bow = Vec3::X - d * d.x;
    let across = if bow.length() > 1e-3 { bow.normalize() } else { Vec3::Y };
    let at = Vec2::new(off.dot(across), off.dot(across.cross(d))) / o.sail;
    if at.abs().max_element() >= 1.0 {
        return [Vec4::ZERO; 2];
    }
    // Between the eight points round it: two ways, two lines, two in a line.
    let part = |x: f32, n: usize| {
        let x = x.clamp(0.0, (n - 1) as f32);
        let low = (x as usize).min(n - 2);
        [(low, low as f32 + 1.0 - x), (low + 1, x - low as f32)]
    };
    let ways = part((-d.x).clamp(-1.0, 1.0).acos() / PI * (WAYS - 1) as f32, WAYS);
    let [across, up] = [at.x, at.y].map(|v| part((v * 0.5 + 0.5) * SIDE as f32 - 0.5, SIDE));
    [0, SIDE].map(|side| {
        let mut sum = Vec4::ZERO;
        for (way, a) in ways {
            for (y, b) in up {
                for (x, c) in across {
                    sum += Vec4::from(cup.pictures[(way * SIDE + y) * 2 * SIDE + side + x].map(|v| f32::from(v) / 255.0)) * (a * b * c);
                }
            }
        }
        o.film_light(sum.to_array()).extend(sum.w) * o.pictured
    })
}

/// What is seen of a ship along the line `p` + t `d`, in its own axes.
pub fn trace(f: &FarFrame, cup: &Cup, o: &Shape, p: Vec3, d: Vec3, sharp: f32) -> Vec4 {
    let dx = if d.x.abs() < 1e-6 { 1e-6 } else { d.x };
    let star = o.sun.w;
    let sun = o.sun.truncate().yz();
    let end = -dx.signum();
    let across = |t: f32| (p + d * t).yz();
    let glow = o.glow.truncate();
    let by_side = |t: f32, r: f32| o.hull * (star * (across(t) / r).dot(sun).max(0.0));
    let ring_side = |t: f32, r: f32| by_side(t, r) * o.glow.w + o.hull * glow;
    let (mut first, mut seen) = (1e30, Vec4::ZERO);

    let waist = -p.x / dx;
    let out = across(waist).length().max(1.0);
    let spokes = bars(f, d.yz().length() / dx.abs());
    let mut clear = 1.0;
    let mut widest = true;
    for ring in o.rings.iter().rev().flatten() {
        let (hull, hole) = (round_hits(p, d, ring.outer), round_hits(p, d, ring.hole));
        let (x, gx, te) = (p.x + dx * hull[0], p.x + dx * hole[1], (end * ring.half - p.x) / dx);
        if hull[0] < hull[1] && x.abs() <= ring.half {
            if hull[0] < first {
                first = hull[0];
                let (at, q) = (ring_at(ring, x), across(hull[0]));
                let lit = if widest { ring_side(hull[0], ring.outer) } else { o.inner };
                seen = if at[1] < 0.0 { lit * 0.15 } else { lit * (1.0 + (blocks(f, ring, at, q, 24.0, sharp) - 1.0) * 0.15) + o.lamps * blocks(f, ring, at, q, 96.0, sharp) }.extend(1.0);
            }
        } else if te > hull[0] && te < hull[1] && across(te).length() > ring.hole - if end < 0.0 { f.core[3] } else { 0.0 } {
            if te < first {
                first = te;
                seen = (o.hull * (Vec3::splat(star * o.glow.w * (o.sun.x * end).max(0.0)) + glow) + o.lamps).extend(1.0);
            }
        } else if hole[0] < hole[1] && gx.abs() <= ring.half && hole[1] < first {
            first = hole[1];
            let at = ring_at(ring, gx);
            seen = (o.ground * if at[1] < 0.0 { 0.1 } else { 1.0 + (blocks(f, ring, at, across(hole[1]), 48.0, sharp) - 1.0) * 0.5 }).extend(1.0);
        } else if dx < 0.0 && hole[0] < hole[1] {
            let t = (-ring.half - p.x) / dx;
            let r = across(t).length();
            if t < first && r < ring.hole && r > ring.hole - f.core[3] {
                first = t;
                seen = o.inner.extend(1.0);
            }
        }
        if out < ring.hole {
            clear *= (1.0 - spokes * ring.hole / out).max(0.0).powi(2);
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
            first = mast[0];
            seen = by_side(mast[0], 20.0).extend(1.0);
        }
    }
    if clear < 1.0 && waist < first {
        seen = o.inner.extend(1.0).lerp(seen, clear);
    }
    if o.sail > 0.0 {
        let [near, past] = leaves_at(cup, o, p - Vec3::X * o.leaves_middle(f), d);
        seen = near + (seen + past * (1.0 - seen.w)) * (1.0 - near.w);
    }
    seen
}

/// How much of its light a ship `wide` pixels wide is drawn with.
pub fn rests_on(f: &FarFrame, o: &Shape, wide: f32) -> f32 {
    let film = o.colors[0].max(o.colors[1]).max(o.colors[2]) * o.film;
    let shows = if o.glow.w == 0.0 { film } else { (o.hull * o.sun.w).max(o.ground) }.max_element() * f.eye[3];
    (SEEN[2] / shows.max(SEEN[2])).powf(smoothstep(SEEN[0], SEEN[1], wide))
}

/// The round thing that holds all of a ship: where along its axis its middle is, and its radius.
pub fn bounds(f: &FarFrame, o: &Shape) -> [f32; 2] {
    let bow = if o.outer > 0.0 { o.half + o.mast } else { o.stern + f.train[3] };
    let tall = o.outer.max(o.disc);
    if o.sail > 0.0 {
        let middle = o.leaves_middle(f);
        return [middle, o.sail.max((bow - middle).max(middle - o.stern).hypot(tall))];
    }
    [0.5 * (bow + o.stern), (0.5 * (bow - o.stern)).hypot(tall)]
}
