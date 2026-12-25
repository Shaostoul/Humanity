//! GRASS BESIDE THE SHIP'S STREETS (2026-12-24, docs/design/surface-marks.md, "Glowing grass"): real blades on the
//! strips along every street of every ring, whose tips glow after dark and brighten where a foot comes down.
//!
//! The blades are the planet's own (one shared tuft drawn many times, renderer/grass_draw.rs), and so are the feet that
//! push them over (engine/tread.rs). Here is only where they stand: a net of squares on each strip, a tuft in each, its
//! place, height and color from the square's own number. So everybody aboard sees the same ones and nothing is sent.
//! The strips and the numbers are `grass` in data/marks/paths.ron; past the last tufts the ground itself glows as much
//! (87-road-paint.wgsl).

use glam::{DVec3, Vec3};
use humanity_ship::floor::{Floor, Pose};
use humanity_ship::ship_gen::RingGrid;
use humanity_terrain::planet_chunks::{grass_far_m, grass_live_emerge};

use crate::engine::tread::Underfoot;
use crate::renderer::mesh::GrassInstance;
use crate::renderer::path_stones::Grass;

/// How far the eye goes before the tufts round it are looked up again, metres. They grow from nothing at the edge, so
/// they are looked up this much further out.
const AGAIN_M: f64 = 2.0;
/// The most tufts looked up, whatever the file and the settings say.
const MOST: usize = 200_000;

/// One tuft, in the plan's metres.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tuft {
    foot: DVec3,
    up: DVec3,
    /// How far from the eye it is still there (`grass_live_emerge`), 0 to 1.
    thr: f32,
    height_m: f32,
    yaw: f32,
    phase: f32,
    color: f32,
    /// How bright its tips are beside the brightest.
    bright: f32,
}

/// The tufts round the eye.
#[derive(Debug, Default)]
pub(crate) struct StreetGrass {
    tufts: Vec<Tuft>,
    /// reuse: site: where the eye was, and how thick the person asked for them, when they were looked up.
    from: Option<(DVec3, f32)>,
}

/// A number from 0 to 1 for a square, the same on every computer; `k` tells one of its numbers from the next.
fn dice(square: [i64; 4], k: u32) -> f32 {
    let mut h = k.wrapping_mul(0x9E37_79B9) ^ 0x51ED_270B;
    for v in square {
        h = (h ^ v as u32).wrapping_mul(0x7FEB_352D);
        h = (h ^ (h >> 15)).wrapping_mul(0x846C_A68B);
        h ^= h >> 16;
    }
    (h >> 8) as f32 / 16_777_216.0
}

/// The tufts within `far_m` of `eye`, of so many as the person asked for (`cover`, 1 is all).
fn gather(grass: &Grass, rings: &[(&RingGrid, &Floor)], eye: DVec3, far_m: f64, cover: f32) -> Vec<Tuft> {
    let mut out = Vec::new();
    let side = 1.0 / f64::from(grass.per_m2).sqrt();
    for (grid, floor) in rings {
        let radius = grid.radius_m;
        if grid.blocks == 0 || (eye.y.hypot(eye.z) - radius).abs() > far_m {
            continue;
        }
        let x0 = floor.origin_x + floor.ends_x[0];
        let (a, s) = (eye.x - x0, eye.z.atan2(-eye.y) * radius);
        for (n, strip) in grass.strips.iter().enumerate() {
            let (along, round, half) = strip.street.first(grid);
            let wide = strip.street.wide(grid);
            let main = strip.street.runs_along();
            // Along the street and across it: the eye, the first street's middle, how far apart they lie.
            let (long, across) = if main { ((a, along, grid.pair_pitch_m), (s, round, grid.block_pitch_m)) } else { ((s, round, grid.block_pitch_m), (a, along, grid.pair_pitch_m)) };
            let near = |(eye, first, apart): (f64, f64, f64), reach: f64| ((eye - reach - first) / apart).ceil() as i64..=((eye + reach - first) / apart).floor() as i64;
            for i in near(long, far_m + half) {
                for j in near(across, far_m + wide / 2.0) {
                    // The ring ends; round it the streets come again.
                    let (row, block) = if main { (i, j) } else { (j, i) };
                    if row < 0 || row >= grid.pairs as i64 + i64::from(!main) {
                        continue;
                    }
                    let block = block.rem_euclid(grid.blocks as i64);
                    let from = long.1 + i as f64 * long.2 - half;
                    let edge = across.1 + j as f64 * across.2 - wide / 2.0 + f64::from(strip.across.0);
                    let cells = |len: f64| (len / side).floor().max(1.0) as i64;
                    let first = ((long.0 - far_m - from) / side).floor().max(0.0) as i64;
                    let last = ((long.0 + far_m - from) / side).ceil().min(cells(2.0 * half) as f64) as i64;
                    for y in first..last {
                        for x in 0..cells(f64::from(strip.across.1 - strip.across.0)) {
                            let d = |k: u32| dice([row * 8 + n as i64, block, x, y], k);
                            if d(0) >= cover {
                                continue;
                            }
                            let l = from + (y as f64 + f64::from(d(1))) * side;
                            let c = edge + (x as f64 + f64::from(d(2))) * side;
                            let (at, turn) = if main { (l, c / radius) } else { (c, l / radius) };
                            let (foot, angle) = floor.standing(x0 + at, turn);
                            if foot.distance_squared(eye) > far_m * far_m {
                                continue;
                            }
                            let (h, tone) = (d(3), 0.75 + 0.5 * d(4));
                            let dry = 0.25 * d(5);
                            let g = grass.color;
                            out.push(Tuft {
                                foot,
                                up: DVec3::new(0.0, angle.cos(), -angle.sin()),
                                thr: 0.02 + 0.98 * d(6),
                                height_m: grass.height_m.0 + (grass.height_m.1 - grass.height_m.0) * h * h,
                                yaw: d(7) * 6.283,
                                phase: d(8) * std::f32::consts::TAU,
                                color: GrassInstance::pack_color([(g[0] + dry * g[1]) * tone, g[1] * tone, g[2] * tone]),
                                bright: Grass::DIMMEST + (1.0 - Grass::DIMMEST) * d(9),
                            });
                            if out.len() >= MOST {
                                return out;
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

impl StreetGrass {
    /// This frame's tufts in render space, for an eye at `eye` (the plan's metres) that looks from and along `looks` (render
    /// space): how far each leans and how bright its tips are, by the feet near it. `cover` is how much grass the person
    /// asked for, and `times` how much brighter a step makes it.
    pub(crate) fn place(&mut self, grass: &Grass, rings: &[(&RingGrid, &Floor)], eye: DVec3, to_render: &Pose, looks: (Vec3, Vec3), (cover, times): (f32, f32), feet: Option<&Underfoot>) -> Vec<GrassInstance> {
        let far = f64::from(grass_far_m());
        let keeps = humanity_core::reuse::enabled() && self.from.is_some_and(|(at, c)| c == cover && at.distance_squared(eye) < AGAIN_M * AGAIN_M);
        if !keeps {
            self.tufts = gather(grass, rings, eye, far + AGAIN_M, cover);
            self.from = Some((eye, cover));
        }
        let mut out = Vec::with_capacity(self.tufts.len());
        for t in &self.tufts {
            let stands = grass_live_emerge(t.thr, t.foot.distance(eye) as f32);
            if stands <= 0.0 {
                continue;
            }
            let at = to_render.point(t.foot).as_vec3();
            // Behind the eye it is not seen.
            if (at - looks.0).dot(looks.1) < -0.5 {
                continue;
            }
            let up = (to_render.turn * t.up).as_vec3();
            let (lean, step) = feet.map_or((Vec3::ZERO, 0.0), |f| (f.lean(at, up), f.lit(at, up)));
            let blade = GrassInstance {
                pos_fade: at.extend(0.0).to_array(),
                up_scale: up.extend(t.height_m * stands).to_array(),
                grass: [t.yaw, t.phase, t.color, 0.0],
            };
            out.push(blade.leaning(lean).glowing(Grass::glows(times, t.bright, step)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::path_stones::Paths;
    use humanity_ship::ring_plots::world_plan;

    /// An eye that looks nowhere sees what is behind it too.
    const ALL_ROUND: (Vec3, Vec3) = (Vec3::ZERO, Vec3::ZERO);

    fn shipped() -> Grass {
        Paths::parse(humanity_core::embedded_data::MARKS_PATHS_RON).expect("the shipped paths read").grass.expect("grass stands beside the streets")
    }

    /// THE TUFTS STAND IN THEIR STRIPS, on the ring's own ground, as thick as the file says, and two people who stand
    /// apart see the same ones where both look.
    #[test]
    fn everybody_sees_the_same_tufts_beside_the_streets() {
        let (plan, _, floor) = world_plan(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship generates");
        let grid = &plan.rings[0].grid;
        let grass = shipped();
        let x0 = floor.origin_x + floor.ends_x[0];
        // By a crossing, where both kinds of street have some.
        let (along, _, _) = crate::renderer::path_stones::Street::Crossing.first(grid);
        let stand = |on: f64, round: f64| floor.standing(x0 + along + 3.0 * grid.pair_pitch_m + on, (2.0 * grid.block_pitch_m + round) / grid.radius_m).0;
        let (one, two) = (stand(4.0, 0.0), stand(11.0, 3.0));
        let see = |eye: DVec3| gather(&grass, &[(grid, &floor)], eye, 12.0, 1.0);
        let (a, b) = (see(one), see(two));
        assert!(a.len() > 1000, "{} tufts", a.len());
        let mut shared = 0;
        for t in a.iter().filter(|t| t.foot.distance(two) < 11.9) {
            shared += 1;
            assert!(b.contains(t), "the other sees none at {}", t.foot);
        }
        assert!(shared > 300, "{shared}");
        let mut in_strip = vec![0usize; grass.strips.len()];
        for t in &a {
            let round = t.foot.z.atan2(-t.foot.y) * grid.radius_m;
            let on = t.foot.x - x0;
            let strip = grass.strips.iter().position(|s| {
                let (al, ro, half) = s.street.first(grid);
                let near = |v: f64, first: f64, apart: f64| v - first - ((v - first) / apart).round() * apart;
                let (l, c) = (near(on, al, grid.pair_pitch_m), near(round, ro, grid.block_pitch_m));
                let (l, c) = if s.street.runs_along() { (l, c) } else { (c, l) };
                let c = c + s.street.wide(grid) / 2.0;
                l.abs() <= half + 0.01 && c > f64::from(s.across.0) - 0.01 && c < f64::from(s.across.1) + 0.01
            });
            in_strip[strip.unwrap_or_else(|| panic!("a tuft at {on} along, {round} round stands in no strip"))] += 1;
            let ground = floor.standing(t.foot.x, round / grid.radius_m).0;
            assert!(ground.distance(t.foot) < 1.0e-6, "it stands on the ground");
            assert!((t.up.length() - 1.0).abs() < 1.0e-9 && t.up.dot(t.foot * DVec3::new(0.0, 1.0, 1.0)) < 0.0, "and grows toward the axis");
            assert!((grass.height_m.0..=grass.height_m.1).contains(&t.height_m));
        }
        assert!(in_strip.iter().all(|n| *n > 0), "{in_strip:?}");
        // Half as many for a person who asked for half, and each of them one of the others.
        let half = gather(&grass, &[(grid, &floor)], one, 12.0, 0.5);
        assert!((0.45..0.55).contains(&(half.len() as f32 / a.len() as f32)), "{} of {}", half.len(), a.len());
        assert!(half.iter().all(|t| a.contains(t)));
    }

    /// ITS TIPS GLOW, AND MORE WHERE A FOOT CAME DOWN: how bright each tuft is comes back out of the number the shader is
    /// given, with the way it faces.
    #[test]
    fn a_tufts_glow_rides_with_its_yaw() {
        let blade = |yaw: f32| GrassInstance { pos_fade: [0.0; 4], up_scale: [0.0, 1.0, 0.0, 0.2], grass: [yaw, 0.0, 0.0, 0.0] };
        for (yaw, glow) in [(0.0, 0.0), (3.1, 1.0), (6.28, 0.5), (6.2832, 0.2)] {
            let told = blade(yaw).glowing(glow).grass[0];
            let k = (told / 8.0).floor();
            assert!((k / 255.0 - glow).abs() < 0.003, "{glow} comes back as {}", k / 255.0);
            assert!(((told - 8.0 * k) - yaw.rem_euclid(std::f32::consts::TAU)).abs() < 2.0e-4, "{yaw} comes back as {}", told - 8.0 * k);
        }
        assert_eq!((Grass::glows(5.0, 1.0, 0.0), Grass::glows(5.0, 1.0, 1.0)), (0.2, 1.0));
    }

    /// Nothing is looked up again until the eye has gone a way, and what is drawn then is the same.
    #[test]
    fn the_tufts_are_kept_while_the_eye_stays_near() {
        let (plan, _, floor) = world_plan(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship generates");
        let grid = &plan.rings[0].grid;
        let grass = shipped();
        let x0 = floor.origin_x + floor.ends_x[0];
        let eye = |on: f64| floor.standing(x0 + 400.0 + on, 0.0).0;
        let mut kept = StreetGrass::default();
        kept.place(&grass, &[(grid, &floor)], eye(0.0), &Pose::NONE, ALL_ROUND, (1.0, 5.0), None);
        let first = kept.from;
        let later = kept.place(&grass, &[(grid, &floor)], eye(1.5), &Pose::NONE, ALL_ROUND, (1.0, 5.0), None);
        assert_eq!(kept.from.is_some_and(|f| Some(f) == first), humanity_core::reuse::enabled());
        let mut fresh = StreetGrass::default().place(&grass, &[(grid, &floor)], eye(1.5), &Pose::NONE, ALL_ROUND, (1.0, 5.0), None);
        let mut later = later;
        let key = |g: &GrassInstance| (g.pos_fade[0].to_bits(), g.pos_fade[2].to_bits());
        later.sort_by_key(key);
        fresh.sort_by_key(key);
        assert!(!fresh.is_empty() && later == fresh, "{} kept, {} fresh", later.len(), fresh.len());
    }
}
