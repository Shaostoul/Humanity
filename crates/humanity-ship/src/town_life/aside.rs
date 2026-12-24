//! MAKING WAY for a player (docs/design/crowd-simulation.md, "One town's day"). The day is planned round
//! the town's own people and cannot know where a player will be, so whoever would come too near to one is
//! shown a step beside the place the plan has for them, and back on it when the player has gone by.
//!
//! Nothing is sent for it: every computer knows where the players near it are, and does the same. While a
//! player is near, two computers may have somebody a few centimetres apart, as they have the player; a
//! moment later everybody is back on the line all of them share. The plan itself never changes.

use super::ground::flat;
use super::plan::STOREY_M;
use glam::{Vec2, Vec3};
use std::collections::BTreeMap;

/// How fast somebody steps aside and back again, metres a second.
const ASIDE_MPS: f32 = 1.2;
/// How long before they would meet they begin to, seconds: time for the whole step.
const AHEAD_S: f32 = 0.9;
/// Slower than this somebody is standing, metres a second.
const STANDS_MPS: f32 = 0.3;
/// Nobody steps aside to nearer than this from another of the town's people, metres.
const OTHERS_M: f32 = 0.5;
/// Farther from their place than this they are on their way round, and stay on that side, metres.
const ON_THEIR_WAY_M: f32 = 0.1;

/// One of the town's people as the plan has them, from the town centre's corner: where, and how fast they
/// cross the floor and which way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planned {
    pub id: u32,
    pub at: Vec3,
    pub going: Vec2,
}

/// Who is beside the place the plan has for them, and how far.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Aside {
    off: BTreeMap<u32, Vec2>,
}

impl Aside {
    /// `dt` seconds on: how far each of `people` is from their place, that `others` (the feet of whoever
    /// the plan does not know) have `keep` metres to themselves. `open` says where a body may stand.
    pub fn step(&mut self, people: &[Planned], others: &[Vec3], keep: f32, open: impl Fn(Vec2) -> bool, dt: f32) -> Vec<Vec2> {
        let before = std::mem::take(&mut self.off);
        let most = ASIDE_MPS * dt.clamp(0.0, 0.1);
        let mut out = Vec::with_capacity(people.len());
        for p in people {
            let was = before.get(&p.id).copied().unwrap_or(Vec2::ZERO);
            let reach = 2.0 * keep + AHEAD_S * p.going.length();
            let near: Vec<Vec2> = others.iter().filter(|q| (q.y - p.at.y).abs() < STOREY_M).map(|q| flat(*q - p.at)).filter(|q| q.length() < reach).collect();
            if near.is_empty() && was == Vec2::ZERO {
                out.push(was);
                continue;
            }
            let at = flat(p.at);
            let nobody = |to: Vec2| people.iter().all(|x| x.id == p.id || (x.at.y - p.at.y).abs() > STOREY_M || (flat(x.at) + before.get(&x.id).copied().unwrap_or(Vec2::ZERO)).distance(to) > OTHERS_M);
            // There is no room beside a stair.
            let level = p.at.y.abs() < 0.02;
            let want = if level { beside(p, was, near, keep, |o| open(at + o) && open(at + o * 0.5) && nobody(at + o), &open) } else { Vec2::ZERO };
            let mut now = was + (want - was).clamp_length_max(most);
            // Their line went on past a corner: in, till they are clear of it.
            while now != Vec2::ZERO && !open(at + now) {
                now = if now.length() > 0.02 { now * 0.8 } else { Vec2::ZERO };
            }
            if now != Vec2::ZERO {
                self.off.insert(p.id, now);
            }
            out.push(now);
        }
        out
    }
}

/// How far `p` wants to be from their place, `near` being where the others are from it: past them on one
/// side while walking, out of their way while standing; nothing when nobody is in the way or there is no
/// room (`fits`), and then they do pass through each other.
fn beside(p: &Planned, was: Vec2, mut near: Vec<Vec2>, keep: f32, fits: impl Fn(Vec2) -> bool, open: impl Fn(Vec2) -> bool) -> Vec2 {
    near.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
    let pace = p.going.length();
    let round = was.length() > ON_THEIR_WAY_M;
    for i in 0..near.len() {
        let them = near[i];
        let mut tries: Vec<Vec2> = Vec::new();
        if pace > STANDS_MPS {
            let ahead = p.going / pace;
            let right = ahead.perp();
            let (along, across) = (them.dot(ahead), them.dot(right));
            if along < -keep || along > keep + AHEAD_S * pace || across.abs() >= keep {
                continue;
            }
            let (left_of, right_of) = (right * (across - keep), right * (across + keep));
            if round {
                tries.push(if left_of.dot(was) > right_of.dot(was) { left_of } else { right_of });
            } else if across > 0.0 {
                tries.extend([left_of, right_of]);
            } else {
                tries.extend([right_of, left_of]);
            }
        } else {
            if them.length() >= keep {
                continue;
            }
            let away = (-them).try_normalize().or(was.try_normalize()).unwrap_or(Vec2::X);
            for turns in [0.0f32, 0.125, -0.125, 0.25, -0.25, 0.375, -0.375] {
                let (s, c) = crate::det_math::sin_cos(turns * std::f32::consts::TAU);
                tries.push(them + Vec2::new(c, s).rotate(away) * keep);
            }
            // Somebody already stepping aside goes on to the nearest such place.
            if round {
                tries.sort_by(|a, b| a.distance_squared(was).total_cmp(&b.distance_squared(was)));
            }
        }
        // Clear of the rest of them too, and of what their line passes in the time a step back takes.
        let clear = |o: &Vec2| fits(*o) && near.iter().all(|q| q.distance(*o) > keep * 0.9);
        let goes_on = |o: &Vec2| open(flat(p.at) + *o + p.going * (keep / ASIDE_MPS));
        return tries.iter().find(|o| clear(*o) && goes_on(*o)).or(tries.iter().find(|o| clear(*o))).copied().unwrap_or(Vec2::ZERO);
    }
    Vec2::ZERO
}
