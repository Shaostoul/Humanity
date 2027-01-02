//! GRASS BESIDE THE SHIP'S STREETS (2026-12-24, docs/design/surface-marks.md, "Glowing grass"): real blades on the
//! strips along every street of every ring, whose tips glow after dark and brighten where a foot comes down.
//!
//! The blades are the planet's own (one shared tuft drawn many times, renderer/grass_draw.rs), and so are the feet that
//! push them over (engine/tread.rs). Here is only where they stand: a net of squares on each strip, a tuft in each, its
//! place, height and color from the square's own number. So everybody aboard sees the same ones and nothing is sent.
//! The strips and the numbers are `grass` in data/marks/paths.ron; past the last tufts the ground itself glows as much
//! (87-road-paint.wgsl).

use std::cell::Cell;
use std::sync::Arc;

use glam::{DVec3, Vec3};
use humanity_ship::floor::{Floor, Pose};
use humanity_ship::home_frame::HomeFrame;
use humanity_ship::ship_gen::{RingGrid, LEVEL_M};
use humanity_terrain::planet_chunks::{grass_far_m, grass_live_emerge};

use crate::engine::plot_gardens::Rect;
use crate::engine::tread::Underfoot;
use crate::renderer::mesh::GrassInstance;
use crate::engine::path_stones::{Grass, Shines, Street};

/// How far the eye goes before the tufts round it are looked up again, metres. They grow from nothing at the edge, so
/// they are looked up this much further out.
const AGAIN_M: f64 = 2.0;
/// The most tufts looked up, whatever the file and the settings say.
const MOST: usize = 200_000;

/// How far from a front walk's edge a tuft stands at least, metres: its blades lean out.
const CLEAR_M: f32 = 0.06;

/// THE FRONT WALKS of the homes, which no tuft stands on: their floors in the ship's own metres with how high each lies
/// (`plot_gardens::front_walks`), and what takes a place in render space there.
pub(crate) struct Walks<'a> {
    pub laid: &'a Arc<Vec<(Rect, f32)>>,
    pub home: HomeFrame,
}

impl Walks<'_> {
    /// Whether a place in the ship's metres is on one of them, or right at its edge.
    #[cfg(test)]
    pub(crate) fn over(&self, p: Vec3) -> bool {
        self.laid.iter().any(|w| on(w, p, CLEAR_M))
    }

    /// Takes the tufts on them away. Only those within `far_m` of the eye are asked.
    fn clear(&self, tufts: &mut Vec<Tuft>, to_render: &Pose, eye: DVec3, far_m: f32) {
        let at = |plan: DVec3| self.home.to_home(to_render.point(plan).as_vec3());
        let eye = at(eye);
        let near: Vec<&(Rect, f32)> = self.laid.iter().filter(|w| on(w, eye, far_m)).collect();
        if !near.is_empty() {
            tufts.retain(|t| { let p = at(t.foot); !near.iter().any(|w| on(w, p, CLEAR_M)) });
        }
    }
}

/// Whether a place in the ship's metres is over this floor, or within so many metres of its edges.
fn on(((x0, z0, x1, z1), y): &(Rect, f32), p: Vec3, by: f32) -> bool {
    (p.y - y).abs() < 1.0 + by && p.x > x0 - by && p.x < x1 + by && p.z > z0 - by && p.z < z1 + by
}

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
    /// The color it glows in, and how bright that is beside the brightest.
    glow: [f32; 3],
    bright: f32,
}

/// The tufts round the eye.
#[derive(Debug, Default)]
pub(crate) struct StreetGrass {
    tufts: Vec<Tuft>,
    /// reuse: site: where the eye was, and how thick the person asked for them, when they were looked up.
    from: Option<(DVec3, f32)>,
    /// The front walks they were cleared from: another list, and they are looked up again.
    walks: Option<Arc<Vec<(Rect, f32)>>>,
}

/// A stretch of street near the eye, as something is laid along it.
pub(crate) struct NearStreet<'a> {
    floor: &'a Floor,
    radius_m: f64,
    /// Whether it runs along the ring, or round it.
    pub runs_along: bool,
    /// Which it is along the ring, and which cross path round it.
    pub row: i64,
    pub block: i64,
    /// How long it is, and how far along it the eye is from its start, and across it from its near edge.
    pub long_m: f64,
    pub eye_m: f64,
    pub eye_across_m: f64,
    /// Where it starts: along itself, and across.
    from: (f64, f64),
}

/// One of the flat plates the ring's floor is made of, its turn worked out once for everything that lies on it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Flat {
    plate: i64,
    /// Where its middle is round the ring, radians from straight down, and how far its ground is from the axis there, metres.
    turn: f64,
    off_m: f64,
    /// Up from it, and the way round the ring on it, in the plan.
    pub up: DVec3,
    pub round: DVec3,
}

impl Flat {
    fn of(floor: &Floor, plate: i64) -> Self {
        let p = floor.plate(plate);
        let (sin, cos) = p.turn.sin_cos();
        Self { plate, turn: p.turn, off_m: p.level_m + LEVEL_M, up: DVec3::new(0.0, cos, -sin), round: DVec3::new(0.0, sin, cos) }
    }
}

impl NearStreet<'_> {
    /// So far along it and across it from its start, metres: how far that is along the plan, and round the ring, radians.
    fn place(&self, along: f64, across: f64) -> (f64, f64) {
        let (l, c) = (self.from.0 + along, self.from.1 + across);
        let (at, turn) = if self.runs_along { (l, c / self.radius_m) } else { (c, l / self.radius_m) };
        (self.floor.origin_x + self.floor.ends_x[0] + at, turn)
    }

    /// The ground there: where that is in the plan, and how far the plate there is turned from straight down.
    pub(crate) fn ground(&self, along: f64, across: f64) -> (DVec3, f64) {
        let (x, turn) = self.place(along, across);
        self.floor.standing(x, turn)
    }

    /// The same ground for whoever asks by the thousand, most of them on the plate of the one before (`last`): that plate's turn is
    /// kept. `Floor::standing` works it out for each, and the living lines spent 2 ms of every picture on it (2027-01-01).
    pub(crate) fn on_plate(&self, along: f64, across: f64, last: &Cell<Option<Flat>>) -> (DVec3, Flat) {
        let (x, turn) = self.place(along, across);
        let n = self.floor.plate_at_turn(turn);
        let flat = last.get().filter(|f| f.plate == n).unwrap_or_else(|| Flat::of(self.floor, n));
        last.set(Some(flat));
        (DVec3::X * x - flat.up * flat.off_m + flat.round * (flat.off_m * (turn - flat.turn).tan()), flat)
    }

    /// So far along it, by its near edge: metres along the ring from its fore end, and round it.
    pub(crate) fn on_ring(&self, along: f64) -> (f64, f64) {
        if self.runs_along { (self.from.0 + along, self.from.1) } else { (self.from.1, self.from.0 + along) }
    }

    /// Up from a plate turned so far, and the way along the street on it, in the plan.
    pub(crate) fn ways(&self, turned: f64) -> (DVec3, DVec3) {
        let (s, c) = (turned.sin(), turned.cos());
        (DVec3::new(0.0, c, -s), if self.runs_along { DVec3::X } else { DVec3::new(0.0, s, c) })
    }
}

/// The stretches of a kind of street with a spot within `far_m` of `eye` (the plan's metres).
pub(crate) fn streets_near<'a>(grid: &'a RingGrid, floor: &'a Floor, street: Street, eye: DVec3, far_m: f64) -> Vec<NearStreet<'a>> {
    let radius_m = grid.radius_m;
    let mut out = Vec::new();
    if grid.blocks == 0 || (eye.y.hypot(eye.z) - radius_m).abs() > far_m {
        return out;
    }
    let (a, s) = (eye.x - floor.origin_x - floor.ends_x[0], eye.z.atan2(-eye.y) * radius_m);
    let (long_m, wide, runs_along) = (street.long(grid), street.wide(grid), street.runs_along());
    let ways = grid.ways_round();
    // Every row and cross path that may have one that near, and one more to each side.
    let near = |eye: f64, apart: f64| ((eye - far_m) / apart).floor() as i64 - 1..=((eye + far_m) / apart).floor() as i64 + 1;
    for row in near(a - grid.round_path_x(0), grid.pair_pitch_m) {
        for path in near(ways.evened(s), ways.block()) {
            // Some are of another kind, and the ring ends; round it the streets come again.
            let Some((along, round)) = street.starts(grid, row, path) else { continue };
            let (long, across) = if runs_along { ((a, along), (s, round)) } else { ((s, round), (a, along)) };
            let off = |(eye, from): (f64, f64), size: f64| (from - eye).max(eye - from - size);
            if off(long, long_m).max(off(across, wide)) <= far_m {
                out.push(NearStreet { floor, radius_m, runs_along, row, block: path.rem_euclid(grid.blocks as i64), long_m, eye_m: long.0 - long.1, eye_across_m: across.0 - across.1, from: (long.1, across.1) });
            }
        }
    }
    out
}

/// A number from 0 to 1 for a square, the same on every computer; `k` tells one of its numbers from the next.
pub(crate) fn dice(square: [i64; 4], k: u32) -> f32 {
    let mut h = k.wrapping_mul(0x9E37_79B9) ^ 0x51ED_270B;
    for v in square {
        h = (h ^ v as u32).wrapping_mul(0x7FEB_352D);
        h = (h ^ (h >> 15)).wrapping_mul(0x846C_A68B);
        h ^= h >> 16;
    }
    (h >> 8) as f32 / 16_777_216.0
}

/// The tufts within `far_m` of `eye`, of so many as the person asked for (`cover`, 1 is all). `shines`: how brightly which streets
/// glow. `open`: where along the avenues
/// the strips are paved (`Paths::open_m`).
fn gather((grass, shines, open): (&Grass, &Shines, &[(f32, f32)]), rings: &[(&RingGrid, &Floor)], eye: DVec3, far_m: f64, cover: f32) -> Vec<Tuft> {
    let mut out = Vec::new();
    let side = 1.0 / f64::from(grass.per_m2).sqrt();
    let cells = |len: f64| (len / side).floor().max(1.0) as i64;
    for (grid, floor) in rings {
        for (n, strip) in grass.strips.iter().enumerate() {
            for street in streets_near(grid, floor, strip.street, eye, far_m) {
                let first = ((street.eye_m - far_m) / side).floor().max(0.0) as i64;
                let last = (((street.eye_m + far_m) / side).ceil() as i64).min(cells(street.long_m));
                let paved = |y: i64| {
                    let at = ((y as f64 + 0.5) * side + grid.round_path_m) as f32;
                    strip.street.runs_along() && open.iter().any(|o| (o.0..o.1).contains(&at))
                };
                let lively = |y: i64| shines.lively(grid, strip.street, (street.row, street.block), street.on_ring((y as f64 + 0.5) * side));
                for y in (first..last).filter(|y| !paved(*y)) {
                    for x in 0..cells(f64::from(strip.across.1 - strip.across.0)) {
                        let d = |k: u32| dice([street.row * 8 + n as i64, street.block, x, y], k);
                        if d(0) >= cover {
                            continue;
                        }
                        let across = f64::from(strip.across.0) + (x as f64 + f64::from(d(2))) * side;
                        let (foot, turned) = street.ground((y as f64 + f64::from(d(1))) * side, across);
                        if foot.distance_squared(eye) > far_m * far_m {
                            continue;
                        }
                        let (h, tone) = (d(3), 0.75 + 0.5 * d(4));
                        let dry = 0.25 * d(5);
                        let on = (across, (y as f64 + f64::from(d(1))) * side);
                        let plant = grass.plant(on, (street.row, street.block));
                        let g = plant.leaf;
                        out.push(Tuft {
                            foot,
                            up: street.ways(turned).0,
                            thr: 0.02 + 0.98 * d(6),
                            height_m: plant.tall * (grass.height_m.0 + (grass.height_m.1 - grass.height_m.0) * h * h),
                            glow: plant.sends,
                            yaw: d(7) * 6.283,
                            phase: d(8) * std::f32::consts::TAU,
                            color: GrassInstance::pack_color([(g[0] + dry * g[1]) * tone, g[1] * tone, g[2] * tone]),
                            bright: (Grass::DIMMEST + (1.0 - Grass::DIMMEST) * d(9)) * lively(y) * Grass::patches(on, (street.row, street.block)),
                        });
                        if out.len() >= MOST {
                            return out;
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
    pub(crate) fn place(&mut self, on: (&Grass, &Shines, &[(f32, f32)]), rings: &[(&RingGrid, &Floor)], eye: DVec3, (to_render, walks): (&Pose, &Walks), looks: (Vec3, Vec3), (cover, times): (f32, f32), feet: Option<&Underfoot>) -> Vec<GrassInstance> {
        let far = f64::from(grass_far_m());
        let keeps = humanity_core::reuse::enabled() && self.from.is_some_and(|(at, c)| c == cover && at.distance_squared(eye) < AGAIN_M * AGAIN_M) && self.walks.as_ref().is_some_and(|w| Arc::ptr_eq(w, walks.laid));
        if !keeps {
            self.tufts = gather(on, rings, eye, far + AGAIN_M, cover);
            walks.clear(&mut self.tufts, to_render, eye, (far + AGAIN_M) as f32);
            (self.from, self.walks) = (Some((eye, cover)), Some(walks.laid.clone()));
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
            out.push(blade.leaning(lean).glowing(Grass::glows(times, t.bright, step), t.glow));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::path_stones::tests::{on_street, the_openings};
    use crate::engine::path_stones::Paths;
    use humanity_ship::ring_plots::world_plan;

    /// An eye that looks nowhere sees what is behind it too.
    const ALL_ROUND: (Vec3, Vec3) = (Vec3::ZERO, Vec3::ZERO);

    fn shipped() -> (Grass, Shines) {
        let p = Paths::parse(humanity_core::embedded_data::MARKS_PATHS_RON).expect("the shipped paths read");
        (p.grass.expect("grass stands beside the streets"), p.shines)
    }

    /// THE TUFTS STAND IN THEIR STRIPS, on the ring's own ground, as thick as the file says and none where an avenue's strip is
    /// paved, and two people who stand apart see the same ones where both look: by a town's own street and by another avenue.
    /// Seen red (2026-12-25), when the paved places were cut out of the wrong kind of street: "a tuft at 217.6550979468284
    /// along, -3.6095792515892864 round stands in no strip".
    #[test]
    fn everybody_sees_the_same_tufts_beside_the_streets() {
        let (plan, _, floor) = world_plan(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship generates");
        let grid = &plan.rings[0].grid;
        let (grass, shines) = shipped();
        let x0 = floor.origin_x + floor.ends_x[0];
        let open = the_openings();
        let see = |eye: DVec3| gather((&grass, &shines, open), &[(grid, &floor)], eye, 12.0, 1.0);
        let (mut in_strip, mut all) = (vec![0usize; grass.strips.len()], Vec::new());
        // By a crossing, where both kinds of street have some: a town's own street with the one round the ring, and another avenue.
        for (kind, path) in [(Street::MainCrossing, 0), (Street::Crossing, 2)] {
            let (along, edge) = kind.starts(grid, 3, path).expect("two streets cross there");
            let stand = |on: f64, round: f64| floor.standing(x0 + along + 3.0 + on, (edge + kind.wide(grid) / 2.0 + round) / grid.radius_m).0;
            let (one, two) = (stand(4.0, 0.0), stand(11.0, 3.0));
            let (a, b) = (see(one), see(two));
            assert!(a.len() > 1000, "{} tufts", a.len());
            let mut shared = 0;
            for t in a.iter().filter(|t| t.foot.distance(two) < 11.9) {
                shared += 1;
                assert!(b.contains(t), "the other sees none at {}", t.foot);
            }
            assert!(shared > 300, "{shared}");
            // Half as many for a person who asked for half, and each of them one of the others.
            let half = gather((&grass, &shines, open), &[(grid, &floor)], one, 12.0, 0.5);
            assert!((0.45..0.55).contains(&(half.len() as f32 / a.len() as f32)), "{} of {}", half.len(), a.len());
            assert!(half.iter().all(|t| a.contains(t)));
            all.extend(a);
        }
        for t in &all {
            let round = t.foot.z.atan2(-t.foot.y) * grid.radius_m;
            let on = t.foot.x - x0;
            let strip = grass.strips.iter().position(|s| {
                on_street(s.street, grid, on, round).is_some_and(|(long, c)| {
                    let paved = s.street.runs_along() && open.iter().any(|o| (f64::from(o.0) + 0.1..f64::from(o.1) - 0.1).contains(&(long + grid.round_path_m)));
                    !paved && c > f64::from(s.across.0) - 0.01 && c < f64::from(s.across.1) + 0.01
                })
            });
            in_strip[strip.unwrap_or_else(|| panic!("a tuft at {on} along, {round} round stands in no strip"))] += 1;
            let ground = floor.standing(t.foot.x, round / grid.radius_m).0;
            assert!(ground.distance(t.foot) < 1.0e-6, "it stands on the ground");
            assert!((t.up.length() - 1.0).abs() < 1.0e-9 && t.up.dot(t.foot * DVec3::new(0.0, 1.0, 1.0)) < 0.0, "and grows toward the axis");
            let plant = grass.plants.iter().find(|p| p.sends == t.glow).expect("it is one of the file's plants");
            assert!((plant.tall * grass.height_m.0..=plant.tall * grass.height_m.1).contains(&t.height_m));
        }
        assert!(in_strip.iter().all(|n| *n > 0), "{in_strip:?}");
    }

    /// IT GLOWS IN ITS OWN COLOR, AND MORE WHERE A FOOT CAME DOWN: how bright each tuft is comes back out of the number the shader is
    /// given, with the way it faces, and its color with how it sways.
    /// Seen red (2026-12-26), with red and blue the wrong way round: "[1.0, 0.2, 0.008] comes back as [0.004444445, 0.21777777, 1.0]".
    /// Seen red (2026-12-25), when the glow was packed out of 250: "1 comes back as 0.98039216".
    #[test]
    fn a_tufts_glow_rides_with_its_yaw() {
        let blade = |yaw: f32| GrassInstance { pos_fade: [0.0; 4], up_scale: [0.0, 1.0, 0.0, 0.2], grass: [yaw, 0.0, 0.0, 0.0] };
        for (yaw, glow) in [(0.0, 0.0), (3.1, 1.0), (6.28, 0.5), (6.2832, 0.2)] {
            let told = blade(yaw).glowing(glow, [1.0, 0.2, 0.0]).grass[0];
            let k = (told / 8.0).floor();
            assert!((k / 255.0 - glow).abs() < 0.003, "{glow} comes back as {}", k / 255.0);
            assert!(((told - 8.0 * k) - yaw.rem_euclid(std::f32::consts::TAU)).abs() < 2.0e-4, "{yaw} comes back as {}", told - 8.0 * k);
        }
        for (phase, color) in [(0.0, [1.0, 0.2, 0.008]), (6.28, [0.0, 0.78, 0.55]), (3.0, [1.0; 3]), (1.0, [0.0; 3])] {
            let told = GrassInstance { pos_fade: [0.0; 4], up_scale: [0.0, 1.0, 0.0, 0.2], grass: [0.0, phase, 0.0, 0.0] }.glowing(1.0, color).grass[1];
            let code = (told / 8.0).floor();
            let c = code as u32;
            let back = [c >> 8, (c >> 4) & 15, c & 15].map(|v| (v as f32 / 15.0).powi(2));
            assert!((0..3).all(|k| (back[k] - color[k]).abs() < 0.07), "{color:?} comes back as {back:?}");
            assert!((told - 8.0 * code - phase).abs() < 0.004, "{phase} comes back as {}", told - 8.0 * code);
        }
        assert_eq!((Grass::glows(5.0, 1.0, 0.0), Grass::glows(5.0, 1.0, 1.0)), (0.2, 1.0));
    }

    /// Nothing is looked up again until the eye has gone a way, and what is drawn then is the same.
    /// Seen red (2026-12-25), when no more were gathered than the eye sees at first: "3115 kept, 3118 fresh".
    #[test]
    fn the_tufts_are_kept_while_the_eye_stays_near() {
        let (plan, _, floor) = world_plan(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship generates");
        let grid = &plan.rings[0].grid;
        let (grass, shines) = shipped();
        let grass = (&grass, &shines, the_openings());
        let x0 = floor.origin_x + floor.ends_x[0];
        let eye = |on: f64| floor.standing(x0 + 400.0 + on, 0.0).0;
        let no_walks = Arc::default();
        let none = Walks { laid: &no_walks, home: HomeFrame::at(Vec3::ZERO) };
        let mut kept = StreetGrass::default();
        kept.place(grass, &[(grid, &floor)], eye(0.0), (&Pose::NONE, &none), ALL_ROUND, (1.0, 5.0), None);
        let first = kept.from;
        let later = kept.place(grass, &[(grid, &floor)], eye(1.5), (&Pose::NONE, &none), ALL_ROUND, (1.0, 5.0), None);
        assert_eq!(kept.from.is_some_and(|f| Some(f) == first), humanity_core::reuse::enabled());
        let mut fresh = StreetGrass::default().place(grass, &[(grid, &floor)], eye(1.5), (&Pose::NONE, &none), ALL_ROUND, (1.0, 5.0), None);
        let mut later = later;
        let key = |g: &GrassInstance| (g.pos_fade[0].to_bits(), g.pos_fade[2].to_bits());
        later.sort_by_key(key);
        fresh.sort_by_key(key);
        assert!(!fresh.is_empty() && later == fresh, "{} kept, {} fresh", later.len(), fresh.len());
    }
}
