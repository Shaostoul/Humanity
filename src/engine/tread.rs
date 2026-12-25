//! GRASS THAT PARTS ROUND FEET (2026-12-23, docs/design/surface-marks.md): where each foot stands on a planet,
//! the grass round it leans away and the way the foot goes. Most of it springs back when the foot lifts; what
//! was broken down rises over minutes, so a walk through a meadow leaves a path.
//!
//! For the picture only, like the prints: each game works it out from the feet it sees, nothing is sent or saved.
//! The numbers are `grass` in data/marks/feet.ron.

use std::collections::VecDeque;

use glam::{DVec3, Vec3};
use serde::Deserialize;

use crate::engine::animation::FigureKey;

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
        self.presses.retain(|p| p.lifted_s.is_none_or(|t| g.left(now_s - t) > 0.01));
        self.presses.push_back(Press { who, left, at, ahead, lifted_s: None });
        while self.presses.len() > g.keep {
            self.presses.pop_front();
        }
    }

    /// What the grass near `eye` leans away from now, in the frame it is drawn in: `place` puts a point of
    /// `body`'s frame there and `turn` a direction. None when nothing does.
    pub(crate) fn underfoot(&self, g: &GrassUnderfoot, body: &str, now_s: f64, (eye, up): (Vec3, Vec3), place: impl Fn(DVec3) -> Vec3, turn: impl Fn(DVec3) -> Vec3) -> Option<Underfoot> {
        if self.body != body {
            return None;
        }
        let reach = CELLS as f32 * CELL_M * 0.5 - g.radius_m;
        let near: Vec<Near> = self
            .presses
            .iter()
            .map(|p| Near { at: place(p.at), ahead: turn(p.ahead) * g.along, share: p.lifted_s.map_or(1.0, |t| g.left(now_s - t)) })
            .filter(|n| n.share > 0.01 && n.at.distance_squared(eye) < reach * reach)
            .collect();
        if near.is_empty() {
            return None;
        }
        let across = up.any_orthonormal_vector();
        let mut u = Underfoot { eye, axes: [across, up.cross(across)], radius: g.radius_m, over: g.over_deg.to_radians(), cells: vec![(0, 0); CELLS * CELLS], items: Vec::new(), near };
        // Each cell's steps one after the other: counted, then laid out, then filled.
        let mut lists: Vec<(u32, u16)> = Vec::with_capacity(u.near.len() * 4);
        for (i, n) in u.near.iter().enumerate() {
            let (x0, y0) = u.cell(n.at, -g.radius_m);
            let (x1, y1) = u.cell(n.at, g.radius_m);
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
}

/// The steps near the eye this frame, sorted by where they are.
pub(crate) struct Underfoot {
    eye: Vec3,
    axes: [Vec3; 2],
    radius: f32,
    over: f32,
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

    /// How far over a tuft at `p` leans, radians, along the ground: the way it goes is the vector's own.
    pub(crate) fn lean(&self, p: Vec3, up: Vec3) -> Vec3 {
        let (x, y) = self.cell(p, 0.0);
        if x < 0 || y < 0 || x >= CELLS as i32 || y >= CELLS as i32 {
            return Vec3::ZERO;
        }
        let (start, n) = self.cells[y as usize * CELLS + x as usize];
        let (mut way, mut stands) = (Vec3::ZERO, 1.0);
        for &i in &self.items[start as usize..start as usize + usize::from(n)] {
            let s = &self.near[usize::from(i)];
            let off = p - s.at;
            let flat = off - up * off.dot(up);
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
        t.underfoot(&G, "earth", now_s, EYE, |p| p.as_vec3(), |d| d.as_vec3()).map_or(Vec3::ZERO, |u| u.lean(p, Vec3::Y))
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
        assert!(t.underfoot(&G, "moon", 0.5, EYE, |p| p.as_vec3(), |d| d.as_vec3()).is_none(), "another planet has none of it");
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

    #[test]
    fn numbers_that_cannot_be_drawn_are_refused() {
        assert_eq!(G.check(), Ok(()));
        assert!(GrassUnderfoot { over_deg: 120.0, ..G }.check().unwrap_err().contains("over_deg"));
        assert!(GrassUnderfoot { springs_s: 0.0, ..G }.check().unwrap_err().contains("springs_s"));
        assert!(GrassUnderfoot { radius_m: f32::NAN, ..G }.check().unwrap_err().contains("radius_m"));
    }
}
