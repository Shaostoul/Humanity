//! GRASS THAT PARTS ROUND FEET (2026-12-23, docs/design/surface-marks.md): where each foot stands on a planet,
//! the grass round it leans away and the way the foot goes. Most of it springs back when the foot lifts; what
//! was broken down rises over minutes, so a walk through a meadow leaves a path.
//!
//! For the picture only, like the prints: each game works it out from the feet it sees, nothing is sent or saved.
//! The numbers are `grass` in data/marks/feet.ron.

use std::collections::VecDeque;

use glam::{DVec3, Vec3};
use humanity_terrain::plant_mesh::PlantGlow;
use serde::Deserialize;

use crate::engine::animation::FigureKey;

/// A step is remembered this long after the foot lifted, whatever the grass does: by then its light is gone too.
const LIT_S: f64 = 60.0;
/// Grass further over or under a sole than this is on another floor, metres.
const SAME_FLOOR_M: f32 = 0.7;

/// `grass` in data/marks/feet.ron.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GrassUnderfoot {
    /// How far from the middle of a sole the grass moves, metres.
    radius_m: f32,
    /// How far over it goes right under it, degrees.
    over_deg: f32,
    /// How much it lies the way the foot goes, against straight away from it (0 away only).
    along: f32,
    /// Half of what springs back has done so after this long, seconds.
    springs_s: f32,
    /// The share that is broken down instead, and how long that takes to stand again, seconds.
    stays: f32,
    rises_s: f32,
    /// At most this many steps are remembered; the oldest stands up first.
    keep: usize,
}

impl GrassUnderfoot {
    pub(crate) fn check(&self) -> Result<(), String> {
        let within = |name: &str, v: f32, lo: f32, hi: f32| {
            if (lo..=hi).contains(&v) { Ok(()) } else { Err(format!("grass: {name} is {v}: between {lo} and {hi}")) }
        };
        within("radius_m", self.radius_m, 0.05, 2.0)?;
        within("over_deg", self.over_deg, 0.0, 85.0)?;
        within("along", self.along, 0.0, 10.0)?;
        within("springs_s", self.springs_s, 0.01, 600.0)?;
        within("stays", self.stays, 0.0, 1.0)?;
        within("rises_s", self.rises_s, 0.01, 86_400.0)?;
        within("keep", self.keep as f32, 0.0, 2000.0)
    }

    /// How much of the way over the grass still is, `s` seconds after the foot lifted.
    fn left(&self, s: f64) -> f32 {
        let s = s.max(0.0) as f32;
        (1.0 - self.stays) * (-s / self.springs_s).exp2() + self.stays * (1.0 - s / self.rises_s).max(0.0)
    }
}

/// Where a foot came down, in the planet's own frame.
#[derive(Debug, Clone, PartialEq)]
struct Press {
    who: FigureKey,
    left: bool,
    at: DVec3,
    ahead: DVec3,
    /// When it came down, on the game's clock.
    down_s: f64,
    /// When it lifted, on the game's clock; none while it stands there.
    lifted_s: Option<f64>,
}

/// The steps the grass still shows.
#[derive(Default)]
pub(crate) struct Tread {
    body: String,
    presses: VecDeque<Press>,
}

impl Tread {
    pub(crate) fn clear(&mut self) {
        self.presses.clear();
    }

    /// A foot came down at `at`, pointing `ahead` (both in `body`'s frame): that foot's last place is free.
    pub(crate) fn step(&mut self, g: &GrassUnderfoot, body: &str, (who, left): (FigureKey, bool), at: DVec3, ahead: DVec3, now_s: f64) {
        if self.body != body {
            self.body = body.to_owned();
            self.presses.clear();
        }
        for p in self.presses.iter_mut().filter(|p| p.who == who && p.left == left && p.lifted_s.is_none()) {
            p.lifted_s = Some(now_s);
        }
        self.presses.retain(|p| p.lifted_s.is_none_or(|t| now_s - t < LIT_S || g.left(now_s - t) > 0.01));
        self.presses.push_back(Press { who, left, at, ahead, down_s: now_s, lifted_s: None });
        while self.presses.len() > g.keep {
            self.presses.pop_front();
        }
    }

    /// What the grass near `eye` leans away from now, in the frame it is drawn in: `place` puts a point of
    /// `body`'s frame there and `turn` a direction; and how much each step lights it, when it is grass that glows
    /// (`glow`). None when nothing does.
    pub(crate) fn underfoot(&self, g: &GrassUnderfoot, glow: Option<&PlantGlow>, body: &str, now_s: f64, (eye, up): (Vec3, Vec3), place: impl Fn(DVec3) -> Vec3, turn: impl Fn(DVec3) -> Vec3) -> Option<Underfoot> {
        if self.body != body {
            return None;
        }
        let wide = glow.map_or(g.radius_m, |l| l.step_m.max(g.radius_m));
        let reach = CELLS as f32 * CELL_M * 0.5 - wide;
        let near: Vec<Near> = self
            .presses
            .iter()
            .map(|p| {
                let up_s = p.lifted_s.map(|t| now_s - t);
                Near { at: place(p.at), ahead: turn(p.ahead) * g.along, share: up_s.map_or(1.0, |s| g.left(s)), lit: glow.map_or(0.0, |l| l.stepped(now_s - p.down_s, up_s)) }
            })
            .filter(|n| (n.share > 0.01 || n.lit > 0.004) && n.at.distance_squared(eye) < reach * reach)
            .collect();
        if near.is_empty() {
            return None;
        }
        let across = up.any_orthonormal_vector();
        let mut u = Underfoot { eye, axes: [across, up.cross(across)], radius: g.radius_m, over: g.over_deg.to_radians(), lit_m: glow.map_or(0.0, |l| l.step_m), cells: vec![(0, 0); CELLS * CELLS], items: Vec::new(), near };
        // Each cell's steps one after the other: counted, then laid out, then filled.
        let mut lists: Vec<(u32, u16)> = Vec::with_capacity(u.near.len() * 4);
        for (i, n) in u.near.iter().enumerate() {
            let (x0, y0) = u.cell(n.at, -wide);
            let (x1, y1) = u.cell(n.at, wide);
            for y in y0.max(0)..=y1.min(CELLS as i32 - 1) {
                for x in x0.max(0)..=x1.min(CELLS as i32 - 1) {
                    lists.push(((y * CELLS as i32 + x) as u32, i as u16));
                }
            }
        }
        lists.sort_unstable();
        for (k, (cell, i)) in lists.iter().enumerate() {
            let c = &mut u.cells[*cell as usize];
            if c.1 == 0 {
                c.0 = k as u32;
            }
            c.1 += 1;
            u.items.push(*i);
        }
        Some(u)
    }
}

/// The grid over the grass that is drawn (22 m round the eye): cells of a metre, so a blade asks the few steps near it.
const CELLS: usize = 48;
const CELL_M: f32 = 1.0;

struct Near {
    at: Vec3,
    ahead: Vec3,
    share: f32,
    lit: f32,
}

/// The steps near the eye this frame, sorted by where they are.
pub(crate) struct Underfoot {
    eye: Vec3,
    axes: [Vec3; 2],
    radius: f32,
    over: f32,
    /// How far from a sole its light reaches, metres.
    lit_m: f32,
    near: Vec<Near>,
    /// For each cell, where its steps start in `items` and how many there are.
    cells: Vec<(u32, u16)>,
    items: Vec<u16>,
}

impl Underfoot {
    fn cell(&self, p: Vec3, more: f32) -> (i32, i32) {
        let d = p - self.eye;
        let of = |a: Vec3| ((d.dot(a) + more) / CELL_M + CELLS as f32 * 0.5).floor() as i32;
        (of(self.axes[0]), of(self.axes[1]))
    }

    /// The steps near `p` on its own floor, each with the way from it along the ground.
    fn steps(&self, p: Vec3, up: Vec3) -> impl Iterator<Item = (&Near, Vec3)> + '_ {
        let (x, y) = self.cell(p, 0.0);
        let inside = (0..CELLS as i32).contains(&x) && (0..CELLS as i32).contains(&y);
        let (start, n) = if inside { self.cells[y as usize * CELLS + x as usize] } else { (0, 0) };
        self.items[start as usize..start as usize + usize::from(n)].iter().filter_map(move |&i| {
            let s = &self.near[usize::from(i)];
            let off = p - s.at;
            let over = off.dot(up);
            (over.abs() < SAME_FLOOR_M).then(|| (s, off - up * over))
        })
    }

    /// How much the steps light a tuft at `p`, 0 to 1: whole under a sole and less and less to `lit_m` from it. Steps
    /// together never light it more than one can.
    pub(crate) fn lit(&self, p: Vec3, up: Vec3) -> f32 {
        1.0 - self.steps(p, up).fold(1.0, |dark, (s, flat)| {
            let t = (1.0 - flat.length() / self.lit_m.max(1.0e-3)).clamp(0.0, 1.0);
            dark * (1.0 - s.lit * t * t * (3.0 - 2.0 * t))
        })
    }

    /// How far over a tuft at `p` leans, radians, along the ground: the way it goes is the vector's own.
    pub(crate) fn lean(&self, p: Vec3, up: Vec3) -> Vec3 {
        let (mut way, mut stands) = (Vec3::ZERO, 1.0);
        for (s, flat) in self.steps(p, up) {
            let r = flat.length() / self.radius;
            if r < 1.0 {
                // All the way over under the sole, none at the rim, and smooth between.
                let t = ((r - 0.3) / 0.7).max(0.0);
                let share = s.share * (1.0 - t * t * (3.0 - 2.0 * t));
                way += (flat / self.radius + s.ahead).normalize_or_zero() * share;
                stands *= 1.0 - share;
            }
        }
        way.normalize_or_zero() * (1.0 - stands) * self.over
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: GrassUnderfoot = GrassUnderfoot { radius_m: 0.3, over_deg: 70.0, along: 0.5, springs_s: 2.0, stays: 0.4, rises_s: 100.0, keep: 4 };
    const EYE: (Vec3, Vec3) = (Vec3::new(0.0, 1.7, 0.0), Vec3::Y);

    fn who(n: u32) -> FigureKey {
        FigureKey::Crowd(n)
    }

    fn lean(t: &Tread, now_s: f64, p: Vec3) -> Vec3 {
        t.underfoot(&G, None, "earth", now_s, EYE, |p| p.as_vec3(), |d| d.as_vec3()).map_or(Vec3::ZERO, |u| u.lean(p, Vec3::Y))
    }

    /// Under a sole the grass lies over; it leans away on every side, more ahead than behind, and not at all
    /// past the rim. Seen red (2026-12-23) with `flat` turned round ("[-0.6926261, 0, 0.6926257]" for the tuft on
    /// the right), and with a step put in one cell only ("-7.2 5.12").
    #[test]
    fn grass_leans_away_from_a_foot_and_the_way_it_goes() {
        let mut t = Tread::default();
        t.step(&G, "earth", (who(1), true), DVec3::new(3.0, 0.0, -2.0), DVec3::Z, 0.0);
        let at = |x: f32, z: f32| lean(&t, 0.0, Vec3::new(3.0 + x, 0.0, -2.0 + z));
        assert!((at(0.05, 0.0).length() - 70.0_f32.to_radians()).abs() < 1.0e-4, "all the way over under the sole");
        assert!(at(0.15, 0.0).x > 0.1 && at(-0.15, 0.0).x < -0.1, "{} {}", at(0.15, 0.0), at(-0.15, 0.0));
        assert!(at(0.15, 0.0).z > 0.0, "and the way the foot goes: {}", at(0.15, 0.0));
        assert!(at(0.25, 0.0).length() < at(0.15, 0.0).length());
        assert_eq!(at(0.31, 0.0), Vec3::ZERO);
        // One more step, where four cells meet: every tuft round it finds it.
        t.step(&G, "earth", (who(1), false), DVec3::new(-7.0, 0.0, 5.02), DVec3::Z, 0.5);
        for x in [-7.2, -7.05, -6.95, -6.8] {
            for z in [4.9, 5.12] {
                assert!(lean(&t, 0.5, Vec3::new(x, 0.0, z)).length() > 0.1, "{x} {z}");
            }
        }
        assert!(t.underfoot(&G, None, "moon", 0.5, EYE, |p| p.as_vec3(), |d| d.as_vec3()).is_none(), "another planet has none of it");
    }

    /// It stays down while the foot stands there, springs back when it lifts, and the broken part rises slowly.
    /// Seen red (2026-12-23) with a foot that never lifts: "half the spring after 2 s: 1".
    #[test]
    fn it_springs_back_when_the_foot_lifts_and_the_rest_rises_slowly() {
        let mut t = Tread::default();
        let here = Vec3::new(1.0, 0.0, 1.0);
        t.step(&G, "earth", (who(1), true), here.as_dvec3(), DVec3::Z, 0.0);
        let down = lean(&t, 500.0, here).length();
        assert!((down - 70.0_f32.to_radians()).abs() < 1.0e-4, "someone who stands still holds it down");
        t.step(&G, "earth", (who(2), true), DVec3::new(9.0, 0.0, 9.0), DVec3::Z, 500.0);
        assert_eq!(lean(&t, 500.0, here).length(), down, "another's step does not lift it");
        t.step(&G, "earth", (who(1), true), DVec3::new(5.0, 0.0, 5.0), DVec3::Z, 500.0);
        let after = |s: f64| lean(&t, 500.0 + s, here).length() / down;
        assert!((after(2.0) - (0.3 + 0.4 * 0.98)).abs() < 0.01, "half the spring after 2 s: {}", after(2.0));
        assert!((after(50.0) - 0.2).abs() < 0.01, "half of the rest after 50 s: {}", after(50.0));
        assert_eq!(after(101.0), 0.0);
        for i in 0..10 {
            t.step(&G, "earth", (who(3), i % 2 == 0), DVec3::new(f64::from(i), 0.0, 0.0), DVec3::Z, 501.0);
        }
        assert_eq!(t.presses.len(), G.keep, "no more than it is told to keep");
    }

    fn shipped_glow() -> PlantGlow {
        let plants = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron")).expect("the plants' file is there");
        humanity_terrain::plant_mesh::PlantVisualRegistry::from_ron(&plants).expect("it reads").glow("street_grass").expect("it can be drawn").expect("the streets' grass glows")
    }

    fn lit(t: &Tread, now_s: f64, p: Vec3) -> f32 {
        t.underfoot(&G, Some(&shipped_glow()), "earth", now_s, EYE, |p| p.as_vec3(), |d| d.as_vec3()).map_or(0.0, |u| u.lit(p, Vec3::Y))
    }

    /// The most often in any one second that `told`, 60 a second, goes up by a tenth and down by a tenth again.
    fn flashes(told: &[f32]) -> usize {
        let (mut low, mut high, mut up, mut ends) = (told[0], told[0], false, Vec::new());
        for (frame, v) in told.iter().enumerate() {
            if up {
                high = high.max(*v);
                if *v < high - 0.1 {
                    (up, low) = (false, *v);
                    ends.push(frame);
                }
            } else {
                low = low.min(*v);
                if *v > low + 0.1 {
                    (up, high) = (true, *v);
                }
            }
        }
        ends.iter().map(|from| ends.iter().filter(|e| (*from..from + 60).contains(e)).count()).max().unwrap_or(0)
    }

    /// GRASS ANSWERS A FOOT: it swells up under it, shines while the foot stands, and is gone some seconds after it
    /// lifts; further from the sole less, on the floor below not at all.
    /// Seen red (2026-12-25), when the light went twenty times too fast: "0.0000009536743".
    #[test]
    fn a_step_lights_the_grass_and_the_light_goes() {
        let g = shipped_glow();
        let mut t = Tread::default();
        let here = Vec3::new(2.0, 0.0, 1.0);
        t.step(&G, "earth", (who(1), true), here.as_dvec3(), DVec3::Z, 10.0);
        assert_eq!(lit(&t, 10.0, here), 0.0, "it takes a moment");
        let half = lit(&t, 10.0 + f64::from(g.rises_s) * 0.5, here);
        assert!((half - 0.5).abs() < 0.01, "{half}");
        assert!(lit(&t, 30.0, here) > 0.999, "it shines while somebody stands there");
        let away = |m: f32| lit(&t, 30.0, here + Vec3::X * m);
        assert!(away(0.0) > away(0.3) && away(0.3) > away(0.6) && away(g.step_m + 0.01) == 0.0, "{} {} {}", away(0.0), away(0.3), away(0.6));
        assert_eq!(lit(&t, 30.0, here - Vec3::Y * 3.0), 0.0, "the floor below is dark");
        // The foot goes on to a place far off.
        t.step(&G, "earth", (who(1), true), DVec3::new(9.0, 0.0, 9.0), DVec3::Z, 30.0);
        let after = |s: f64| lit(&t, 30.0 + s, here);
        assert!((after(f64::from(g.halves_s)) - 0.5).abs() < 0.01, "{}", after(f64::from(g.halves_s)));
        assert!(after(12.0) < 0.01, "{}", after(12.0));
    }

    /// IT NEVER FLASHES (docs/reference/findings/2026-12-23-flash-and-pattern-limits.md: at most three in a second).
    /// Somebody walks, runs, marches on the spot, and hops on one foot, where the last step's light goes as the next one's
    /// comes: no tuft goes up and down by a tenth of its brightest more than twice in any second, by the shipped numbers and
    /// by the quickest the file may hold.
    /// Seen red (2026-12-25), with the light twenty times too fast: "skipping, a rise of 0.6 s and half gone in 1.6 s: tuft 1
    /// flashes 4 times in a second".
    #[test]
    fn steps_never_flash() {
        let ship = shipped_glow();
        // Those of these that the file's own check lets through.
        let quick = [0.03, 0.1, 0.3, 1.0].into_iter().flat_map(|rises_s| [0.08, 0.2, 0.8].map(|halves_s| PlantGlow { rises_s, halves_s, ..ship }));
        let all: Vec<PlantGlow> = std::iter::once(ship).chain(quick.filter(|g| g.check().is_ok())).collect();
        assert!(all.len() >= 3, "the quickest it may hold are among them");
        for (what, a_second, stride, feet) in [("a walk", 2.0, 0.75, 2), ("a run", 4.0, 1.4, 2), ("marching on the spot", 8.0, 0.0, 2), ("a hop", 1.0, 0.0, 1), ("quick hops", 1.5, 0.0, 1), ("skipping", 4.0, 0.0, 1)] {
            for g in &all {
                let mut t = Tread::default();
                let mut told: Vec<Vec<f32>> = vec![Vec::new(); 6];
                let mut steps = 0_i32;
                for frame in 0..420_i32 {
                    let now = f64::from(frame) / 60.0;
                    while f64::from(steps) <= now * a_second && now < 5.0 {
                        let left = steps % feet == 0;
                        t.step(&GrassUnderfoot { keep: 400, ..G }, "earth", (who(1), left), DVec3::new(if left { 0.1 } else { -0.1 }, 0.0, f64::from(steps) * stride - 4.0), DVec3::Z, now);
                        steps += 1;
                    }
                    let near = t.underfoot(&G, Some(g), "earth", now, EYE, |p| p.as_vec3(), |d| d.as_vec3());
                    for (i, one) in told.iter_mut().enumerate() {
                        one.push(near.as_ref().map_or(0.0, |u| u.lit(Vec3::new(0.15, 0.0, i as f32 * 0.5 - 4.2), Vec3::Y)));
                    }
                }
                for (i, one) in told.iter().enumerate() {
                    let most = flashes(one);
                    assert!(most <= 2, "{what}, a rise of {} s and half gone in {} s: tuft {i} flashes {most} times in a second", g.rises_s, g.halves_s);
                }
                assert!(told.iter().flatten().fold(0.0_f32, |a, b| a.max(*b)) > 0.4, "{what} lights it");
            }
        }
    }

    /// Seen red (2026-12-25), while grass might lean by 185 degrees: "called `Result::unwrap_err()` on an `Ok` value".
    #[test]
    fn numbers_that_cannot_be_drawn_are_refused() {
        assert_eq!(G.check(), Ok(()));
        assert!(GrassUnderfoot { over_deg: 120.0, ..G }.check().unwrap_err().contains("over_deg"));
        assert!(GrassUnderfoot { springs_s: 0.0, ..G }.check().unwrap_err().contains("springs_s"));
        assert!(GrassUnderfoot { radius_m: f32::NAN, ..G }.check().unwrap_err().contains("radius_m"));
    }
}
