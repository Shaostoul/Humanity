//! A TOP AND THE SKIRT UNDER IT SHARE THE ROOM. A skirt stands off the hips further than trousers do, and its pleats open toward the
//! hem: under a lab coat it stood up to 5 cm outside it (measured 2026-12-31). A real coat opens a little there and holds the pleats
//! together, so here the top goes out by at most `OUT_M` and the skirt gives way for the rest; below the top's hem it opens again.
//!
//! Trousers under a coat or a jumper (`over`) give no way: the top goes out round them as far as they stand, loose khakis by 26 mm.
//!
//! Both are measured round the skirt's middle, by turn and height, against the ROUND outside of the skirt and not its nearest fold: the
//! side of a pleat faces along the cloth, and a coat pushed off it went sideways.

use glam::Vec3;

/// How finely the room is measured: steps round, and metres of height.
const TURNS: usize = 120;
const RISE_M: f32 = 0.0125;
/// How far the round outside takes its neighbours along, in steps round (a pleat is about three wide).
const PLEAT: i32 = 2;
/// A top, metres: what lay between the first two of these off the skirt (below 0: under it) comes to lie between the last two, in the
/// same order, so that a pocket stays outside the coat it is sewn on.
const LAYERS_M: ([f32; 2], [f32; 2]) = ([-0.020, 0.012], [0.004, 0.012]);
/// The furthest a top goes out, and over how much height that fades past the skirt's ends, metres. With less than 3 cm the legs of the
/// bodies as made came through the skirt pressed in under a lab coat (by 4 to 12 mm at 2 cm).
const OUT_M: f32 = 0.030;
const FADES_M: f32 = 0.04;
/// The furthest it goes out round trousers, metres.
const OUT_ROUND_TROUSERS_M: f32 = 0.05;
/// Over how much height a skirt opens again below the top's hem, metres.
const OPENS_M: f32 = 0.05;

/// A number for each turn and height round the skirt.
struct Round {
    middle: Vec3,
    low: f32,
    rows: usize,
    of: Vec<f32>,
}

impl Round {
    fn new(like: (Vec3, f32, usize), value: f32) -> Self {
        Round { middle: like.0, low: like.1, rows: like.2, of: vec![value; like.2 * TURNS] }
    }

    fn at(&self, turn: i32, row: i32) -> f32 {
        self.of[row.clamp(0, self.rows as i32 - 1) as usize * TURNS + turn.rem_euclid(TURNS as i32) as usize]
    }

    /// Where `p` is: how far round (in steps), which row (not held to the rows there are), and how far out.
    fn place(&self, p: Vec3) -> (f32, f32, f32) {
        let d = p - self.middle;
        (d.x.atan2(d.z).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * TURNS as f32, (p.y - self.low) / RISE_M, d.x.hypot(d.z))
    }

    /// The cell `p` lies in, if it is beside the rows.
    fn cell(&self, p: Vec3) -> Option<(usize, f32)> {
        let (turn, row, far) = self.place(p);
        let row = row.round();
        (row >= 0.0 && row < self.rows as f32).then(|| (row as usize * TURNS + turn.round() as usize % TURNS, far))
    }

    /// The value at a turn and a row, between the four round it.
    fn read(&self, turn: f32, row: f32) -> f32 {
        let row = row.clamp(0.0, self.rows as f32 - 1.0);
        let (i, j) = (turn.floor() as i32, row.floor() as i32);
        let (u, v) = (turn - turn.floor(), row - row.floor());
        let along = |j| self.at(i, j) * (1.0 - u) + self.at(i + 1, j) * u;
        along(j) * (1.0 - v) + along(j + 1) * v
    }

    /// Each value made anew from those round it.
    fn each(&mut self, made: impl Fn(&Self, i32, i32) -> f32) {
        self.of = (0..self.of.len()).map(|k| made(self, (k % TURNS) as i32, (k / TURNS) as i32)).collect();
    }

    fn even(&self, i: i32, j: i32) -> f32 {
        (2.0 * self.at(i, j) + self.at(i - 1, j) + self.at(i + 1, j) + self.at(i, j - 1) + self.at(i, j + 1)) / 6.0
    }

    /// `p` as many times as far from the middle.
    fn out(&self, p: Vec3, times: f32) -> Vec3 {
        Vec3::new(self.middle.x + (p.x - self.middle.x) * times, p.y, self.middle.z + (p.z - self.middle.z) * times)
    }
}

/// The values round a cell, `turns` and `rows` to each side.
fn round_it(turns: i32, rows: i32) -> impl Iterator<Item = (i32, i32)> {
    (-turns..=turns).flat_map(move |a| (-rows..=rows).map(move |b| (a, b)))
}

/// The round outside of what is under a top, the furthest of its points carried over its pleats and then evened, and its top; `None` for
/// what is no garment's size.
fn outside_of(cloth: &[Vec3]) -> Option<(Round, f32)> {
    let (low, top) = cloth.iter().fold((f32::MAX, f32::MIN), |(l, t), p| (l.min(p.y), t.max(p.y)));
    if cloth.is_empty() || !(0.01..3.0).contains(&(top - low)) {
        return None;
    }
    let like = (cloth.iter().sum::<Vec3>() / cloth.len() as f32, low, ((top - low) / RISE_M).ceil() as usize + 1);
    let mut outside = Round::new(like, 0.0);
    for &p in cloth {
        if let Some((k, far)) = outside.cell(p) {
            outside.of[k] = outside.of[k].max(far);
        }
    }
    outside.each(|r, i, j| round_it(PLEAT, 1).map(|(a, b)| r.at(i + a, j + b)).fold(0.0, f32::max));
    (0..2).for_each(|_| outside.each(Round::even));
    Some((outside, top))
}

/// Moves a top's points out over `outside`, which ends at `top`, by at most `out_m`; the lowest it moved.
fn lay_over(points: &mut [[f32; 3]], outside: &Round, top: f32, out_m: f32) -> f32 {
    let ([from, to], [least, most]) = LAYERS_M;
    let mut hem = f32::MAX;
    for p in points.iter_mut() {
        let was = Vec3::from(*p);
        let beside = 1.0 - ((was.y - top).max(outside.low - was.y) / FADES_M).clamp(0.0, 1.0);
        let (turn, row, far) = outside.place(was);
        let high = far - outside.read(turn, row);
        if beside > 0.0 && high < to && far > 1.0e-4 {
            let lies = least + (most - least) * ((high - from) / (to - from)).clamp(0.0, 1.0);
            *p = outside.out(was, (far + (lies - high).min(out_m) * beside) / far).to_array();
            hem = hem.min(was.y);
        }
    }
    hem
}

/// Lays `top` over trousers (their points), which stay as they are. `trunk`: how much of each of its points is not a sleeve's.
pub(crate) fn over(trousers: &[Vec3], top: &mut [[f32; 3]], trunk: &[f32]) {
    let Some((outside, band)) = outside_of(trousers) else { return };
    let was = top.to_vec();
    lay_over(top, &outside, band, OUT_ROUND_TROUSERS_M);
    for ((p, was), &k) in top.iter_mut().zip(was).zip(trunk) {
        *p = Vec3::from(was).lerp(Vec3::from(*p), k).to_array();
    }
}

/// Lays `tops` (points and triangles) over `skirt`, moving both.
pub(crate) fn share(skirt: &mut [[f32; 3]], tops: &mut [(&mut Vec<[f32; 3]>, &[[u32; 3]])]) {
    let mut cloth: Vec<Vec3> = skirt.iter().map(|&p| Vec3::from(p)).collect();
    let Some((outside, top)) = outside_of(&cloth) else { return };
    let (low, like) = (outside.low, (outside.middle, outside.low, outside.rows));
    let least = LAYERS_M.1[0];
    for (points, faces) in tops.iter_mut() {
        let hem = lay_over(points, &outside, top, OUT_M);
        // What the top leaves the skirt: the nearest of its cloth, each face tried every centimetre or so.
        let mut room = Round::new(like, f32::MAX);
        for face in faces.iter() {
            let [a, b, c] = face.map(|i| Vec3::from(points[i as usize]));
            if a.y.max(b.y).max(c.y) < low || a.y.min(b.y).min(c.y) > top {
                continue;
            }
            let steps = (a.distance(b).max(b.distance(c)).max(c.distance(a)) / (RISE_M * 0.8)).ceil().clamp(1.0, 8.0) as u32;
            for (u, v) in (0..=steps).flat_map(|u| (0..=steps - u).map(move |v| (u, v))) {
                let (u, v) = (u as f32 / steps as f32, v as f32 / steps as f32);
                if let Some((k, far)) = room.cell(a + (b - a) * u + (c - a) * v) {
                    room.of[k] = room.of[k].min(far);
                }
            }
        }
        // As a part of how far out the skirt is there: 1 where the top leaves it all its room, or is not.
        let mut held = Round::new(like, 1.0);
        held.each(|_, i, j| ((room.at(i, j) - least) / outside.at(i, j).max(1.0e-3)).clamp(0.0, 1.0));
        held.each(|r, i, j| round_it(1, 1).map(|(a, b)| r.at(i + a, j + b)).fold(1.0, f32::min));
        (0..2).for_each(|_| held.each(|r, i, j| r.at(i, j).min(r.even(i, j))));
        for p in &mut cloth {
            let (turn, row, _) = held.place(*p);
            let opens = ((hem - p.y) / OPENS_M).clamp(0.0, 1.0);
            let k = held.read(turn, if opens > 0.0 { (hem - low) / RISE_M } else { row });
            *p = held.out(*p, k + (1.0 - k) * opens * opens * (3.0 - 2.0 * opens));
        }
    }
    skirt.iter_mut().zip(cloth).for_each(|(p, c)| *p = c.to_array());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tube round (0, 0) from `low` to `high`, as far out as `far` says for a turn and a height.
    fn tube(low: f32, high: f32, far: impl Fn(f32, f32) -> f32) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let (round, rows) = (240u32, ((high - low) / 0.01).round() as u32 + 1);
        let points = (0..rows * round).map(|k| {
            let (a, y) = ((k % round) as f32 / round as f32 * std::f32::consts::TAU, low + (k / round) as f32 * 0.01);
            [a.sin() * far(a, y), y, a.cos() * far(a, y)]
        });
        let faces = (0..(rows - 1) * round).flat_map(|k| {
            let next = k / round * round + (k + 1) % round;
            [[k, next, k + round], [next, next + round, k + round]]
        });
        (points.collect(), faces.collect())
    }

    #[test]
    fn a_coat_opens_a_little_and_holds_the_pleats_together() {
        // A skirt from 0.50 to 1.00 that opens from 12 to 20 cm, with 24 pleats 1 cm deep; a coat straight down to 0.58, 13 cm out.
        let (mut skirt, _) = tube(0.50, 1.00, |a, y| 0.12 + (1.0 - y) * 0.16 + 0.005 * (a * 24.0).sin());
        let (made, (mut coat, faces)) = (skirt.clone(), tube(0.58, 1.40, |_, _| 0.13));
        share(&mut skirt, &mut [(&mut coat, faces.as_slice())]);
        let far = |p: &[f32; 3]| p[0].hypot(p[2]);
        let most = |points: &[[f32; 3]], from: f32, to: f32| points.iter().filter(|p| p[1] > from && p[1] < to).map(far).fold(0.0, f32::max);
        let least = |points: &[[f32; 3]], from: f32, to: f32| points.iter().filter(|p| p[1] > from && p[1] < to).map(far).fold(9.0, f32::min);
        for y in (59..99).map(|k| k as f32 / 100.0) {
            let (under, over) = (most(&skirt, y - 0.004, y + 0.004), least(&coat, y - 0.004, y + 0.004));
            assert!(under < over, "at {y}: the skirt reaches {under}, the coat begins at {over}");
        }
        assert!(most(&coat, 0.57, 1.0) < 0.13 + OUT_M + 1.0e-4, "the coat goes out by no more than it may: {}", most(&coat, 0.57, 1.0));
        assert!(coat.iter().zip(tube(0.58, 1.40, |_, _| 0.13).0).filter(|(p, _)| p[1] > 1.05).all(|(p, was)| (far(p) - far(&was)).abs() < 1.0e-5), "above the skirt the coat is as made");
        let hem = skirt.iter().zip(&made).filter(|(p, _)| p[1] < 0.505).map(|(p, was)| far(was) - far(p)).fold(0.0, f32::max);
        assert!(hem < 1.0e-4, "the hem below the coat is as wide as made: {hem} m off");
        // The pleats are still there, in their order: closer, not flat.
        let row: Vec<f32> = skirt.iter().filter(|p| (p[1] - 0.70).abs() < 0.004).map(far).collect();
        let deep = row.iter().copied().fold(0.0, f32::max) - row.iter().copied().fold(9.0, f32::min);
        assert!(deep > 0.005, "its pleats are {deep} m deep under the coat");
    }

    #[test]
    fn a_wide_coat_moves_nothing() {
        let (mut skirt, _) = tube(0.50, 1.00, |_, _| 0.12);
        let (made, (mut coat, faces)) = (skirt.clone(), tube(0.58, 1.40, |_, _| 0.16));
        let coat_made = coat.clone();
        share(&mut skirt, &mut [(&mut coat, faces.as_slice())]);
        assert_eq!(coat, coat_made);
        let off = skirt.iter().zip(&made).map(|(p, q)| Vec3::from(*p).distance(Vec3::from(*q))).fold(0.0, f32::max);
        assert!(off < 1.0e-5, "the skirt moved by {off} m");
    }
}
