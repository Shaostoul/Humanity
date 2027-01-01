//! A SHOT IS A LINE (2027-01-01; docs/design/combat-on-two-rings.md, piece P2): from the muzzle, a
//! direction and a seed, the first thing it meets among bodies, walls, shut doors and targets, with
//! its spread. Walls and doors come from `CreatureGround`, as the yard gun reads them. The server
//! decides what a hit takes; this only says what the line met. The same seed gives the same answer,
//! so a server and a person's own game agree.
//!
//! Spread is the yard gun's (attack_guns.rs): anywhere in the round spot the rounds spread over,
//! drawn from the seed. Body hits use the same stacked balls as a round of that gun.
//!
//! `CreatureGround::between` is asked first, as the yard gun asks it: feet to feet, so a wall or a
//! shut door that stops a body stands in the way in plan. A shot is a line in the air, so the
//! line's own height is then tested against each wall (`sight::wall_blocks`): a shot goes over a
//! low fence a body cannot walk through, as a hand already reaches over one (creatures-and-combat.md
//! 2.2).

use glam::Vec3;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

use crate::ai::CreatureGround;
use crate::det_math;
use humanity_ship::sight::wall_blocks;

/// How tall and how wide a person is to a round, metres: the yard gun's own (`attack_guns.rs`).
pub const PERSON_M: (f32, f32) = (1.8, 0.5);

/// A body the line can meet: a person or a creature, feet on the floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub id: u64,
    pub feet: Vec3,
    pub tall: f32,
    pub wide: f32,
}

/// A target the line can meet: a plate or a mark, as a ball about `at`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub id: u64,
    pub at: Vec3,
    pub half: f32,
}

/// What the line met first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Met {
    Body(u64),
    Target(u64),
    /// A wall or a shut door. `CreatureGround` holds both as walls.
    Wall,
    /// The wall between the sides of ring 1 (combat-on-two-rings.md P3).
    Side,
    /// The shot would leave its own ring. The two rings turn against each other, so it ends there.
    Ring,
    Nothing,
}

/// Where the line ended, and what it met there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub met: Met,
    pub at: Vec3,
    pub far: f32,
    /// The way it flew after spread.
    pub flies: Vec3,
}

/// One shot: from `muzzle`, looking `dir`, spread by `spread_deg` from `seed`, as far as `reach_m`.
pub struct Shot<'a> {
    pub muzzle: Vec3,
    pub dir: Vec3,
    pub seed: u64,
    pub spread_deg: f32,
    pub reach_m: f32,
    pub bodies: &'a [Body],
    pub targets: &'a [Target],
    pub ground: Option<&'a CreatureGround>,
    /// The wall between the sides, when the shot is on the ship.
    pub wall: Option<&'a crate::combat::wall::SideWall>,
}

/// The first thing the shot meets.
pub fn first_hit(shot: &Shot<'_>) -> Hit {
    let flies = spread_of(shot.dir, shot.spread_deg, shot.seed);
    let reach = shot.reach_m.max(0.0);
    let mut best_far = reach;
    let mut best_met = Met::Nothing;

    if flies != Vec3::ZERO {
        if let Some(ground) = shot.ground {
            if let Some(far) = wall_along(ground, shot.muzzle, flies, reach) {
                best_far = far;
                best_met = Met::Wall;
            }
        }
        for b in shot.bodies {
            if let Some(far) = body_along(shot.muzzle, flies, b.feet, b.tall, b.wide) {
                if far > 0.0 && far < best_far {
                    best_far = far;
                    best_met = Met::Body(b.id);
                }
            }
        }
        for t in shot.targets {
            if let Some(far) = ball_along(shot.muzzle, flies, t.at, t.half) {
                if far > 0.0 && far < best_far {
                    best_far = far;
                    best_met = Met::Target(t.id);
                }
            }
        }
        if let Some(wall) = shot.wall {
            if let Some(far) = wall.along(shot.muzzle, flies, reach) {
                if far >= 0.0 && far < best_far {
                    best_far = far;
                    best_met = if wall.leaves_ring(shot.muzzle, flies, reach) { Met::Ring } else { Met::Side };
                }
            }
        }
    }

    Hit { met: best_met, at: shot.muzzle + flies * best_far, far: best_far, flies }
}

/// How far along the line from `from` the way `dir` points it meets a ball of `half` metres about `to`.
/// The yard gun calls this too, so the ball is worked out in one place.
pub fn ball_along(from: Vec3, dir: Vec3, to: Vec3, half: f32) -> Option<f32> {
    let along = (to - from).dot(dir);
    (along > 0.0 && (to - from - dir * along).length() <= half).then_some(along)
}

/// The same for a body that stands with its feet at `feet`, `tall` and `wide` metres.
pub fn body_along(from: Vec3, dir: Vec3, feet: Vec3, tall: f32, wide: f32) -> Option<f32> {
    let half = wide * 0.5;
    let balls = ((tall - wide) / half).ceil().max(0.0) as usize;
    let up = |i: usize| half + (tall - wide).max(0.0) * i as f32 / balls.max(1) as f32;
    (0..=balls).filter_map(|i| ball_along(from, dir, feet + Vec3::Y * up(i), half)).min_by(f32::total_cmp)
}

/// The way the shot flies after spread, from two draws in 0 to 1: how far off, then which way round.
/// The yard gun draws those two from its own roll; a seed draws them in [`spread_of`].
pub fn spread_from_draws(dir: Vec3, spread_deg: f32, draw_off: f32, draw_turn: f32) -> Vec3 {
    let dir = dir.normalize_or_zero();
    if spread_deg <= 0.0 || dir == Vec3::ZERO {
        return dir;
    }
    let off = det_math::tan(spread_deg.to_radians()) * draw_off.max(0.0).sqrt();
    let turn = std::f32::consts::TAU * draw_turn;
    let side = dir.cross(Vec3::Y).normalize_or_zero();
    let side = if side == Vec3::ZERO { dir.cross(Vec3::X).normalize_or_zero() } else { side };
    (dir + side * off * det_math::cos(turn) + side.cross(dir) * off * det_math::sin(turn)).normalize_or_zero()
}

/// The way the shot flies after spread, drawn from `seed`.
fn spread_of(dir: Vec3, spread_deg: f32, seed: u64) -> Vec3 {
    let dir = dir.normalize_or_zero();
    if spread_deg <= 0.0 || dir == Vec3::ZERO {
        return dir;
    }
    let mut rng = StdRng::seed_from_u64(seed);
    spread_from_draws(dir, spread_deg, rng.random::<f32>(), rng.random::<f32>())
}

/// Feet on the storey `ground` names, or on y = 0.
fn as_feet(ground: &CreatureGround, p: Vec3) -> Vec3 {
    let y = ground.floors.first().map(|(y, _)| *y).unwrap_or(0.0);
    Vec3::new(p.x, y, p.z)
}

/// The nearest wall or shut door the line meets, if any.
fn wall_along(ground: &CreatureGround, from: Vec3, flies: Vec3, reach: f32) -> Option<f32> {
    let to = from + flies * reach;
    // As the yard gun asks: is a wall that stops a body between these feet?
    if !ground.between(as_feet(ground, from), as_feet(ground, to)) {
        return None;
    }
    let mut best: Option<f32> = None;
    for w in &ground.walls {
        if !wall_blocks(w, from, to) {
            continue;
        }
        let (e, t) = ((from.x, from.z), (to.x, to.z));
        let de = (w.b.0 - w.a.0) * (e.1 - w.a.1) - (w.b.1 - w.a.1) * (e.0 - w.a.0);
        let dt = (w.b.0 - w.a.0) * (t.1 - w.a.1) - (w.b.1 - w.a.1) * (t.0 - w.a.0);
        let far = reach * (de / (de - dt));
        if far > 0.0 && far <= reach && best.is_none_or(|b| far < b) {
            best = Some(far);
        }
    }
    best
}

#[cfg(test)]
#[path = "shot_tests.rs"]
mod tests;
