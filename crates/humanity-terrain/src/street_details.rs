//! WHAT A STREET OF THE MAP HAS NEAR YOU (2026-12-27, docs/design/whole-earth-maps.md, "Rung 8 in detail"): curbs, painted lines,
//! crossings, footpaths as slabs that stand a little out of the ground, and lamps.
//!
//! The streets themselves are the district's flat ribbons (`osm_region::build_region_meshes`). What is made here lies on and
//! beside them, from the same lines and widths, by the numbers of the region's file (`houses::Streets`), and is drawn as far as
//! a house's near layer is. The map says of a street its line, its class and sometimes its width, and nothing of this: it is a
//! guess that fits its class.
//!
//! Each piece is short and says that it lies on the ground (`Face::laid`), so a street may climb.

use glam::{Vec2, Vec3};

use crate::house_mesh::Round;
use crate::houses::{Build, Dice, Face, House, Part, Street, Style, Wears};
use crate::osm_region::{miter_left, region_meters_to_latlon, resample_polyline, road_half_width_m, OsmRegion};

/// How long a piece is, metres, of a curb or a path and of a crossing.
const PIECE_M: f32 = 3.0;
const BARS_M: f32 = 0.85;
/// Lines lie so high over the ground: over the ribbon (`osm_region::road_decal_m`).
const PAINT_M: f32 = 0.055;
/// A curb where a drive or a path comes in.
const LOW_CURB_M: f32 = 0.05;
/// How far what stands here goes down into the ground, metres.
const INTO_M: f32 = 0.25;
/// Lamps stand where a building is so near, and no nearer to each other than this, metres.
const LIT_FOR_M: f32 = 40.0;
const LAMPS_APART_M: f32 = 16.0;

/// All there is on a stretch of streets.
#[derive(Default)]
pub(crate) struct Made {
    /// Each a piece by itself, its corners from its own `corner`.
    pub pieces: Vec<House>,
    /// Where a lamp's light comes from: the region's metres, and how high over the ground.
    pub lamps: Vec<(Vec2, f32)>,
}

fn off(p: Vec2, s: &Street) -> f32 {
    let (a, along) = (Vec2::from(s.a), Vec2::from(s.b) - Vec2::from(s.a));
    let t = ((p - a).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (p - a - along * t).length()
}

/// Whether `p` lies on a piece of a drive, or a hand's breadth beside it.
fn on_drive(p: Vec2, d: &[Vec2; 4]) -> bool {
    let along = |to: Vec2| {
        let e = to - d[0];
        let (t, over) = ((p - d[0]).dot(e) / e.length_squared().max(1e-6), 0.4 / e.length().max(0.1));
        t > -over && t < 1.0 + over
    };
    along(d[1]) && along(d[3])
}

/// A body on the ground: `ring` its outline from above, `uv` metres along and across, `z` its foot and head. `sides`: which of
/// the edges from one corner of the ring to the next have a face.
fn slab(b: &Build, wears: Wears, ring: [Vec2; 4], uv: [Vec2; 4], z: (f32, f32), sides: [bool; 4]) -> Vec<Face> {
    let turn = (ring[1] - ring[0]).perp_dot(ring[3] - ring[0]) < 0.0;
    let order = if turn { [3, 2, 1, 0] } else { [0, 1, 2, 3] };
    // Turned round, the first edge is the third one backwards.
    let which = if turn { [2, 1, 0, 3] } else { [0, 1, 2, 3] };
    let (r, t) = (order.map(|i| ring[i]), order.map(|i| uv[i]));
    let mut out = vec![b.face(wears, r.map(|p| p.extend(z.1)), t)];
    for i in 0..4 {
        if sides[which[i]] {
            let (p, q, u, v) = (r[i], r[(i + 1) % 4], t[i].x + t[i].y, t[(i + 1) % 4].x + t[(i + 1) % 4].y);
            let c = [p.extend(z.0), q.extend(z.0), q.extend(z.1), p.extend(z.1)];
            out.push(b.face(wears, c, [Vec2::new(u, z.0), Vec2::new(v, z.0), Vec2::new(v, z.1), Vec2::new(u, z.1)]));
        }
    }
    out.iter_mut().for_each(|f| f.laid = true);
    out
}

/// What the streets of `region` have, of all pieces whose middle is `here`. `drives`: the pieces of the houses' drives, each its
/// four corners.
pub(crate) fn made(region: &OsmRegion, round: &Round, style: &Style, drives: &[[Vec2; 4]], here: &dyn Fn(Vec2) -> bool) -> Made {
    let (mut out, set) = (Made::default(), &style.streets);
    let b = Build::new();
    let (curb, path) = (Wears::Part(Part::Curb, 0), Wears::Part(Part::Path, 0));
    let (white, yellow) = (Wears::Part(Part::White, 0), Wears::Part(Part::Yellow, 0));
    for way in region.roads.iter().filter(|w| !w.tunnel && !w.bridge && w.class <= 5 && w.class != 4) {
        let half = road_half_width_m(way.width_m, way.class);
        let foot = way.class == 5;
        let pts = resample_polyline(&way.points, if foot { BARS_M } else { PIECE_M });
        if pts.len() < 2 || !pts.iter().any(|p| here(Vec2::from(*p))) {
            continue;
        }
        let (streets, rings) = round.near(&way.points);
        let at = |k: usize, left: f32| Vec2::from(pts[k]) + Vec2::from(miter_left(&pts, k)) * left;
        let on_street = |p: Vec2, most: u8, more: f32| streets.iter().find(|s| s.class <= most && off(p, s) < s.half_m + more);
        if foot {
            // A path is a slab where it lies on the ground, bars where it crosses a street, and nothing on a lane.
            let mut from = 0;
            let mut s = 0.0;
            while from + 1 < pts.len() {
                let crossed = on_street((at(from, 0.0) + at(from + 1, 0.0)) * 0.5, 4, 0.0);
                let mut to = from + 1;
                let same = |k: usize| on_street((at(k, 0.0) + at(k + 1, 0.0)) * 0.5, 4, 0.0).is_some() == crossed.is_some();
                let straight = |k: usize| (at(k + 1, 0.0) - at(k, 0.0)).normalize_or_zero().dot((at(from + 1, 0.0) - at(from, 0.0)).normalize_or_zero()) > 0.999;
                while crossed.is_none() && to + 1 < pts.len() && to - from < 4 && same(to) && straight(to) {
                    to += 1;
                }
                let (p, q) = (at(from, 0.0), at(to, 0.0));
                let long = (q - p).length();
                if here((p + q) * 0.5) && long > 0.05 {
                    if let Some(street) = crossed {
                        let along = (Vec2::from(street.b) - Vec2::from(street.a)).normalize_or_zero();
                        let dir = (q - p) / long;
                        if street.class <= 3 && along.dot(dir).abs() < 0.7 {
                            // A bar lies along the street, so that wheels pass between two.
                            let (mid, reach) = ((p + q) * 0.5, half.max(1.2));
                            let (u, v) = (dir * 0.2, dir.perp() * reach);
                            out.pieces.push(painted(&b, white, [mid - u - v, mid + u - v, mid + u + v, mid - u + v]));
                        }
                    } else {
                        let ring = [at(from, -half), at(to, -half), at(to, half), at(from, half)].map(|c| c - p);
                        let uv = [Vec2::new(s, -half), Vec2::new(s + long, -half), Vec2::new(s + long, half), Vec2::new(s, half)];
                        let near = slab(&b, path, ring, uv, (-INTO_M, set.path_up_m), [true; 4]);
                        out.pieces.push(House { corner: p, near, ..House::default() });
                    }
                }
                s += long;
                from = to;
            }
            continue;
        }

        // CURBS along both edges, open where another street or a lane comes in, low where a drive or a path does.
        for side in [-1.0f32, 1.0] {
            let (d0, d1) = (side * half, side * (half + set.curb_m.0));
            let ring = |k: usize| [at(k, d0), at(k + 1, d0), at(k + 1, d1), at(k, d1)];
            // How high each piece of it stands. None: there is none.
            let high: Vec<Option<f32>> = (0..pts.len() - 1)
                .map(|k| {
                    let r = ring(k);
                    let mid = (r[0] + r[2]) * 0.5;
                    if !here(mid) || on_street(mid, 4, -0.05).is_some() {
                        return None;
                    }
                    let paths = streets.iter().any(|s| s.class == 5 && off(mid, s) < s.half_m + 0.6);
                    Some(if paths || drives.iter().any(|d| on_drive(mid, d)) { LOW_CURB_M } else { set.curb_m.1 })
                })
                .collect();
            let mut s = 0.0;
            for k in 0..high.len() {
                let long = (at(k + 1, 0.0) - at(k, 0.0)).length();
                let (from, to) = (s, s + long);
                s = to;
                let Some(up) = high[k] else { continue };
                let (r, wide) = (ring(k), set.curb_m.0);
                let uv = [Vec2::new(from, 0.0), Vec2::new(to, 0.0), Vec2::new(to, wide), Vec2::new(from, wide)];
                // Its ends show only where the next piece stands lower.
                let lower = |j: Option<usize>| j.and_then(|j| high.get(j).copied().flatten()).is_none_or(|h| h < up);
                let sides = [true, lower(Some(k + 1)), true, lower(k.checked_sub(1))];
                let near = slab(&b, curb, r.map(|c| c - r[0]), uv, (-INTO_M, up), sides);
                out.pieces.push(House { corner: r[0], near, ..House::default() });
            }
        }

        // LINES: a double yellow one down the middle of the larger streets and white ones at their edges; a highway's side is
        // one way, so its left edge is yellow and its lanes are parted by dashes. None on the smallest.
        let edge = half - set.line_m - if way.class <= 1 { 0.9 } else { 0.35 };
        let lines: &[(Wears, f32, bool)] = match way.class {
            0 => &[(yellow, edge, false), (white, -edge, false), (white, 0.0, true)],
            1 | 2 => &[(yellow, 0.13, false), (yellow, -0.13, false), (white, edge, false), (white, -edge, false)],
            _ => &[],
        };
        for k in 0..pts.len() - 1 {
            for &(wears, left, dashed) in lines {
                if dashed && k % 4 != 0 || half < 3.0 && left == 0.0 {
                    continue;
                }
                let w = set.line_m * 0.5;
                let ring = [at(k, left - w), at(k + 1, left - w), at(k + 1, left + w), at(k, left + w)];
                let (mid, dir) = ((ring[0] + ring[2]) * 0.5, (at(k + 1, 0.0) - at(k, 0.0)).normalize_or_zero());
                // Its own street, and the next piece of it, lie along the line; one that crosses it breaks it.
                let crosses = |s: &&Street| s.class <= 3 && (Vec2::from(s.b) - Vec2::from(s.a)).normalize_or_zero().perp_dot(dir).abs() > 0.35 && off(mid, s) < s.half_m;
                if here(mid) && !streets.iter().any(|s| crosses(&s)) {
                    out.pieces.push(painted(&b, wears, ring));
                }
            }
        }
        let from = region_meters_to_latlon(region.origin_lat, region.origin_lon, pts[0].0 as f64, pts[0].1 as f64);
        out.lamps_along(&b, style, (from, &pts), half, way.class, &|p| on_street(p, 5, 0.3).is_none(), &rings, here);
    }
    out
}

/// A flat shape painted on the street.
fn painted(b: &Build, wears: Wears, ring: [Vec2; 4]) -> House {
    let mid = (ring[0] + ring[2]) * 0.5;
    let near = slab(b, wears, ring.map(|c| c - mid), ring.map(|c| c - mid), (0.0, PAINT_M), [false; 4]);
    House { corner: mid, near, ..House::default() }
}

impl Made {
    /// The lamps along a street through `pts`, which begins at the latitude and longitude `from`: one every so far, on one side and then the other, where somebody lives or works.
    #[allow(clippy::too_many_arguments)]
    fn lamps_along(&mut self, b: &Build, style: &Style, (from, pts): ((f64, f64), &[(f32, f32)]), half: f32, class: u8, free: &dyn Fn(Vec2) -> bool, rings: &[&[(f32, f32)]], here: &dyn Fn(Vec2) -> bool) {
        let set = &style.streets;
        // Where the first one stands is dealt by where the street is, so that the lamps of two streets do not stand in step.
        let mut dice = Dice::of_spot(from);
        let (mut next, mut side) = (set.lamp_every_m * dice.between((0.2, 0.8)), if dice.roll() < 0.5 { 1.0f32 } else { -1.0 });
        let mut s = 0.0;
        for k in 0..pts.len() - 1 {
            let (p, q) = (Vec2::from(pts[k]), Vec2::from(pts[k + 1]));
            let long = (q - p).length();
            if s + long < next || long < 1e-3 {
                s += long;
                continue;
            }
            let dir = (q - p) / long;
            // The way from the lamp to the street.
            let over = -dir.perp() * side;
            let foot = p + dir * (next - s) - over * (half + set.curb_m.0 + 0.6);
            (next, side, s) = (next + set.lamp_every_m, -side, s + long);
            let near = |r: &&[(f32, f32)]| r.iter().any(|c| (Vec2::from(*c) - foot).length() < LIT_FOR_M);
            let clear = |r: &&[(f32, f32)]| !crate::house_yards::holds_point(r, foot);
            let apart = self.lamps.iter().all(|l| (l.0 - foot).length() > LAMPS_APART_M);
            if !here(foot) || !free(foot) || !apart || !rings.iter().any(near) || !rings.iter().all(clear) {
                continue;
            }
            let high = if class <= 2 { set.lamp_high_m.1 } else { set.lamp_high_m.0 };
            let pole = Wears::Part(Part::Pole, 0);
            let turned = |x: f32, y: f32| over * x + over.perp() * y;
            // A post that narrows, an arm, and a flat head that shines down.
            let bar = |x: (f32, f32), wide: f32, z: (f32, f32), wears: Wears| {
                let ring = [turned(x.0, -wide), turned(x.1, -wide), turned(x.1, wide), turned(x.0, wide)];
                let mut f = slab(b, wears, ring, ring, z, [true; 4]);
                // Its underside, which is what one sees of a lamp.
                let mut under = f[0].clone();
                under.corners = [3, 2, 1, 0].map(|i| Vec3::new(f[0].corners[i].x, f[0].corners[i].y, z.0));
                f.push(under);
                f
            };
            let arm = set.lamp_arm_m;
            let mut near = bar((-0.09, 0.09), 0.09, (-INTO_M, high * 0.45), pole);
            near.extend(bar((-0.06, 0.06), 0.06, (high * 0.45, high), pole));
            near.extend(bar((0.0, arm), 0.035, (high - 0.12, high - 0.04), pole));
            near.extend(bar((arm - 0.1, arm + 0.55), 0.14, (high - 0.1, high), pole));
            near.extend(bar((arm - 0.04, arm + 0.49), 0.11, (high - 0.125, high - 0.1), Wears::StreetLamp));
            // It stands on the ground under its foot, all of it.
            near.iter_mut().for_each(|f| f.laid = false);
            self.pieces.push(House { corner: foot, near, ..House::default() });
            self.lamps.push((foot + over * (arm + 0.2), high - 0.2));
        }
    }
}

#[cfg(test)]
#[path = "street_details_tests.rs"]
mod tests;
