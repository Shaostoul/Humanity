//! WHAT YOU BRUSH PAST GIVES WAY (2026-12-25; the operator: "The little things are what turn a gameplay environment meant to be ran
//! through to lived in"). A flower of a lawn or a plant of a border near your legs leans away from them, swings back once past where it
//! stood, and stands still again; a tall one gives less. The numbers are `brush` in data/ship/lawns.ron.
//!
//! For the picture only, like the planet's grass round your feet (engine/tread.rs), and only for you: nothing is sent or saved. Where you
//! went in the last second or so is all that is kept, no plant remembers anything, so it costs a few sums for each plant within a step
//! or two of you. The blades of a lawn stay as they are: a patch of them is one copy, and only the shader could part it.

use std::collections::VecDeque;

use glam::{Quat, Vec3};
use humanity_ship::lawns::Brush;

/// Where you walked just now.
#[derive(Default)]
pub(super) struct Brushed {
    /// The places of your feet, ship metres, the newest last, and when you were last there, on the clock the wind goes by.
    went: VecDeque<(Vec3, f64)>,
    /// Where your feet are now, and when that is.
    here: Option<(Vec3, f64)>,
}

/// How far apart two of the places are that are kept, metres.
const APART_M: f32 = 0.15;
/// Farther than this in one frame is no step: a lift, a door on the map.
const NO_STEP_M: f32 = 3.0;
/// As near as this to the middle of your legs a plant is between them, metres.
const LEG_M: f32 = 0.12;
/// A plant is brushed by legs on its own ground, not by somebody on the floor above.
const SAME_GROUND_M: f32 = 0.6;
/// As high as this a plant gives as much as the file says, metres, and a taller one as much less.
const KNEE_M: f32 = 0.6;
/// It is still again after so many times `Brush::back_s`.
const STILL: f32 = 6.0;

impl Brushed {
    /// Your feet are at `feet` when the clock says `now`.
    pub fn step(&mut self, brush: &Brush, feet: Vec3, now: f64) {
        if self.here.is_some_and(|(at, t)| at.distance(feet) > NO_STEP_M || now < t) {
            self.went.clear();
        }
        self.here = Some((feet, now));
        self.went.retain(|(_, t)| now - t < f64::from(STILL * brush.back_s));
        match self.went.back_mut() {
            // As long as you are there it is held.
            Some((at, t)) if at.distance(feet) <= APART_M => *t = now,
            _ => self.went.push_back((feet, now)),
        }
    }

    /// How a plant leans that stands at `foot`, `tall` metres high; None for one that stands as it always does.
    pub fn leans(&self, brush: &Brush, foot: Vec3, tall: f32) -> Option<Quat> {
        let (here, now) = self.here?;
        // Nobody walks farther in the time that is kept.
        if foot.distance_squared(here) > 16.0 {
            return None;
        }
        let (mut way, mut most, mut all) = (Vec3::ZERO, 0.0f32, 0.0f32);
        // Each place counts for as much of your way as lies between it and the next, so that none comes in all at once.
        let next = self.went.iter().skip(1).map(|w| w.0).chain([here]);
        let part = self.went.iter().zip(next).map(|(&(at, t), next)| (at, t, (at.distance(next) / APART_M).min(1.0)));
        for (at, t, part) in part.chain([(here, now, 1.0)]) {
            let off = foot - at;
            let flat = Vec3::new(off.x, 0.0, off.z);
            let near = 1.0 - flat.length() / brush.reach_m;
            if near <= 0.0 || off.y.abs() > SAME_GROUND_M {
                continue;
            }
            // Let go it swings: back through where it stood, a little past it, and home.
            let since = (now - t) as f32 / brush.back_s;
            let left = (-since).exp2() * (since * 1.3).cos();
            let push = near * near * (3.0 - 2.0 * near) * left * part;
            // Between your legs it stands up, so that it goes over from the one side to the other as you walk through it.
            way += flat / flat.length().max(LEG_M) * push;
            all += push.abs();
            most = most.max(push.abs());
        }
        if most < 0.01 {
            return None;
        }
        let over = way / all * most * brush.over_deg.to_radians() * (KNEE_M / tall.max(KNEE_M));
        Some(Quat::from_scaled_axis(Vec3::Y.cross(over)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BRUSH: Brush = Brush { reach_m: 0.55, over_deg: 34.0, back_s: 0.2 };

    /// How far over the tip of a plant at `foot` leans, degrees, towards `way`.
    fn over(b: &Brushed, foot: Vec3, tall: f32, way: Vec3) -> f32 {
        b.leans(&BRUSH, foot, tall).map_or(0.0, |q| (q * Vec3::Y).dot(way).clamp(-1.0, 1.0).asin().to_degrees())
    }

    /// STANDING IN A BORDER: what is at your legs leans away from them, all round, a tall one less; what is a step away, or on the ground
    /// under the floor, does not; and as long as you stand there it stays so.
    #[test]
    fn what_is_at_your_legs_leans_away() {
        let mut b = Brushed::default();
        assert_eq!(b.leans(&BRUSH, Vec3::ZERO, 0.4), None, "before the first step");
        for frame in 0..120 {
            b.step(&BRUSH, Vec3::new(5.0, 1.0, 5.0), f64::from(frame) / 60.0);
        }
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let foot = Vec3::new(5.0, 1.02, 5.0) + way * 0.2;
            let low = over(&b, foot, 0.4, way);
            assert!((15.0..34.0).contains(&low), "a low plant leans {low} degrees");
            let tall = over(&b, foot, 1.5, way);
            assert!(tall > 3.0 && (tall / low - 0.4).abs() < 0.05, "a tall one leans {tall}, a low one {low}");
            assert_eq!(b.leans(&BRUSH, Vec3::new(5.0, 1.0, 5.0) + way * 0.6, 0.4), None, "a step away");
            assert_eq!(b.leans(&BRUSH, foot - Vec3::Y * 2.5, 0.4), None, "under the floor");
        }
    }

    /// WALKING PAST ONE: as you come by it leans to its side, never in a jerk; when you are past it swings back through where it stood, less
    /// far to the other side, and a second or so later it stands still. A step through a door on the map brushes nothing on the way.
    #[test]
    fn it_swings_back_when_you_are_past() {
        let (mut b, foot) = (Brushed::default(), Vec3::new(0.0, 0.0, 0.3));
        let leans: Vec<f32> = (0..240)
            .map(|frame| {
                let t = frame as f32 / 60.0;
                b.step(&BRUSH, Vec3::new(t * 1.4 - 2.0, 0.0, 0.0), f64::from(t));
                over(&b, foot, 0.4, Vec3::Z)
            })
            .collect();
        let (most, least) = leans.iter().fold((0.0f32, 0.0f32), |(m, l), a| (m.max(*a), l.min(*a)));
        assert!(most > 8.0 && least < -0.3 && -least < most * 0.4, "it leans {most} degrees and swings back to {least}");
        let jerk = leans.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jerk < 3.0, "{jerk} degrees from one frame to the next");
        assert!(leans[leans.len() - 20..].iter().all(|a| *a == 0.0), "it does not come to rest");
        b.step(&BRUSH, Vec3::new(30.0, 0.0, 0.3), 5.0);
        b.step(&BRUSH, Vec3::new(0.2, 0.0, 30.0), 5.02);
        assert_eq!(b.went.len(), 1, "the way there is kept");
    }
}
