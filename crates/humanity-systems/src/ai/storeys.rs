//! FROM ONE STOREY TO ANOTHER (crowd navigation rung 3a, 2026-12-23; docs/design/crowd-navigation.md, sections 3.3 and 10):
//! one that is after somebody on another storey goes to them by the stairs and the ramps, and never through a floor.
//!
//! THE WAY is the quickest over the ends of the flights near it (`humanity_ship::crowd_nav::Climb`): walking across a floor
//! costs its metres, climbing costs more (`CLIMB_SHARE`), and every walk is measured over that floor's own mesh, so a flight
//! with a cupboard on it, or behind a shut door, is no way. A mesh costs milliseconds, so a walk is measured only once the straight line
//! says it may be the best.
//!
//! ON A FLIGHT they go one behind another, all of them one way: who wants the other way waits until it is empty.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use glam::{Vec2, Vec3};
use humanity_ship::crowd_nav::Climb;

use super::angle;
use super::hunt::{Chase, CreatureGround, Packs, Step, SAME_STOREY_M};

/// How fast a body gets on along a stair or a ramp, across the floor, as a share of how fast it goes there: Weidmann's mean of 58
/// studies of people going up stairs is 0.61 m/s, a little under half of an ordinary walk (docs/design/crowd-navigation.md, section 7).
const CLIMB_SHARE: f32 = 0.5;
/// How near a flight's end one steps onto it, metres, across the floor.
const BOARD_M: f32 = 0.7;
/// How often one looks for the way again, seconds, and how far whom it is after goes before it does so at once, metres.
const AGAIN_S: f32 = 1.0;
const MOVED_M: f32 = 3.0;
/// One that is this far from where it was left on a flight, metres, has been put somewhere else.
const ELSEWHERE_M: f32 = 0.5;

/// Where somebody stands, to whoever wants to get to them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Place {
    /// On the storey whose floor is at this height.
    Floor(f32),
    /// On this flight, so many metres along it.
    Climb(Climb, f32),
}

impl Place {
    /// Is this the same storey, or the same flight?
    fn is_as(&self, other: &Place) -> bool {
        match (self, other) {
            (Place::Floor(a), Place::Floor(b)) => (a - b).abs() <= SAME_STOREY_M,
            (Place::Climb(a, _), Place::Climb(b, _)) => a == b,
            _ => false,
        }
    }
}

/// The way one has chosen: the flight it goes to next, and whether it goes up it. None: there is no way.
#[derive(Clone, Copy, Debug)]
struct Chosen {
    leg: Option<(Climb, bool)>,
    from: f32,
    to: Place,
    target: Vec3,
    left_s: f32,
}

/// One on a flight.
#[derive(Clone, Copy, Debug)]
struct Climber {
    climb: Climb,
    /// How far along it, metres from its low end: below 0 it is still on the floor before it.
    s: f32,
    up: bool,
    /// How far it is beside the middle of it, which it goes to.
    aside: Vec2,
    /// Where whom it is after was when it chose this way.
    after: Option<Place>,
    /// How fast it went when last it went, m/s: one whom it is after has gone from in front of it goes on like that.
    could: f32,
    turns: f32,
    radius: f32,
    facing: f32,
    at: Vec3,
}

/// Everybody on their way to another storey.
#[derive(Debug, Default)]
pub(super) struct Climbing {
    chosen: HashMap<u64, Chosen>,
    climbers: HashMap<u64, Climber>,
}

/// A walk still to be measured, or one that has been (`sure`), in the search for the way.
#[derive(Clone, Copy, PartialEq)]
struct Open {
    s: f32,
    node: usize,
    from: usize,
    sure: bool,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, o: &Self) -> Ordering {
        o.s.total_cmp(&self.s).then_with(|| (o.node, o.from).cmp(&(self.node, self.from)))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// The search's nodes: where it starts, where it is going, then the low end and the high end of each flight.
const START: usize = 0;
const GOAL: usize = 1;

fn node(climb: usize, high: bool) -> usize {
    2 + climb * 2 + usize::from(high)
}

/// The first flight of the quickest way from `c`, on the storey at `mine`, to `to`: the flight, and whether it goes up it.
fn way(packs: &mut Packs, ground: &CreatureGround, c: &Chase, mine: f32, to: Place) -> Option<(Climb, bool)> {
    let climbs: Vec<Climb> = ground.climbs.iter().filter(|k| k.takes(c.radius, c.step_m) && k.open(c.radius, &ground.walls, &ground.furniture)).copied().collect();
    let count = 2 + climbs.len() * 2;
    let at = |n: usize| match n {
        START => c.from,
        GOAL => c.target,
        _ => climbs[(n - 2) / 2].end(n % 2 == 1, c.radius),
    };
    let floor = |n: usize| match (n, to) {
        (START, _) => Some(mine),
        (GOAL, Place::Floor(y)) => Some(y),
        (GOAL, Place::Climb(..)) => None,
        _ => Some(at(n).y),
    };
    let mut came = vec![usize::MAX; count];
    let mut best = vec![f32::INFINITY; count];
    let mut open = BinaryHeap::from([Open { s: 0.0, node: START, from: START, sure: true }]);
    while let Some(o) = open.pop() {
        if came[o.node] != usize::MAX {
            continue;
        }
        if !o.sure {
            // It may be the best: how far is it really?
            let y = floor(o.from)?;
            if let Some(m) = packs.walk(ground, c, y, at(o.from), at(o.node), o.node == GOAL) {
                open.push(Open { s: best[o.from] + m, sure: true, ..o });
            }
            continue;
        }
        came[o.node] = o.from;
        best[o.node] = o.s;
        if o.node == GOAL {
            break;
        }
        // Along the flight it stands at the end of, as far as whom it is after if they are on it.
        if o.node > GOAL {
            let (i, high) = ((o.node - 2) / 2, o.node % 2 == 1);
            let k = &climbs[i];
            open.push(Open { s: o.s + k.run() / CLIMB_SHARE, node: node(i, !high), from: o.node, sure: true });
            if let Place::Climb(on, s) = to {
                if on == *k {
                    let left = if high { k.run() - s } else { s };
                    open.push(Open { s: o.s + left / CLIMB_SHARE, node: GOAL, from: o.node, sure: true });
                }
            }
        }
        // And over the floor.
        let Some(y) = floor(o.node) else { continue };
        for n in 1..count {
            if came[n] == usize::MAX && n != o.node && floor(n).is_some_and(|other| (other - y).abs() <= SAME_STOREY_M) {
                let (a, b) = (at(o.node), at(n));
                open.push(Open { s: o.s + Vec2::new(b.x - a.x, b.z - a.z).length(), node: n, from: o.node, sure: false });
            }
        }
    }
    // Back from where it is going to the first flight's far end.
    let mut n = GOAL;
    let mut first = None;
    while n != START {
        let from = *came.get(n).filter(|f| **f != usize::MAX)?;
        if from > GOAL && (n == GOAL || n == from ^ 1) {
            first = Some(from);
        }
        n = from;
    }
    first.map(|from| (climbs[(from - 2) / 2], from % 2 == 0))
}

impl Climbing {
    /// Is this one on a flight?
    pub(super) fn is_on(&self, id: u64) -> bool {
        self.climbers.contains_key(&id)
    }

    /// Forget those who are gone, dead, or somewhere else than where they were left: `at` says where each that lives is.
    pub(super) fn forget(&mut self, at: impl Fn(u64) -> Option<Vec3>) {
        self.climbers.retain(|id, k| at(*id).is_some_and(|p| p.distance(k.at) <= ELSEWHERE_M));
        self.chosen.retain(|id, _| at(*id).is_some());
    }

    /// The flight `c` goes to next, and whether it goes up it, when whom it is after is on another storey and there is a way.
    pub(super) fn leg(&mut self, packs: &mut Packs, ground: &CreatureGround, c: &Chase, dt: f32) -> Option<(Climb, bool)> {
        let (Some(Place::Floor(mine)), Some(to)) = (ground.place_of(c.from), ground.place_of(c.target)) else {
            self.chosen.remove(&c.id);
            return None;
        };
        if ground.climbs.is_empty() || Place::Floor(mine).is_as(&to) {
            self.chosen.remove(&c.id);
            return None;
        }
        if let Some(had) = self.chosen.get_mut(&c.id) {
            had.left_s -= dt;
            if had.left_s > 0.0 && (had.from - mine).abs() <= SAME_STOREY_M && had.to.is_as(&to) && had.target.distance(c.target) < MOVED_M {
                return had.leg;
            }
        }
        let leg = way(packs, ground, c, mine, to);
        self.chosen.insert(c.id, Chosen { leg, from: mine, to, target: c.target, left_s: AGAIN_S });
        leg
    }

    /// One that was put on a flight goes on along it.
    pub(super) fn found_on_one(&mut self, ground: &CreatureGround, c: &Chase) -> bool {
        let Some(Place::Climb(climb, s)) = ground.place_of(c.from) else { return false };
        let on = climb.feet_at(s);
        let aside = Vec2::new(c.from.x - on.x, c.from.z - on.z);
        self.climbers.insert(c.id, Climber { climb, s, up: c.target.y > c.from.y, aside, after: ground.place_of(c.target), could: c.speed, turns: c.turns, radius: c.radius, facing: c.facing, at: c.from });
        true
    }

    /// `c` stands at `at`, by the end of the flight it goes to. It steps onto it if there is room.
    pub(super) fn board(&mut self, ground: &CreatureGround, c: &Chase, at: Vec3, (climb, up): (Climb, bool)) {
        let end = climb.end(!up, c.radius);
        if Vec2::new(at.x - end.x, at.z - end.z).length() > BOARD_M {
            return;
        }
        let (d, run) = (Vec2::new(at.x - climb.low.x, at.z - climb.low.z).dot(climb.along()), climb.run());
        let s = if up { d.min(0.0) } else { d.max(run) };
        if self.climbers.values().any(|k| k.climb == climb && (k.up != up || (k.s - s).abs() < k.radius + c.radius)) {
            return;
        }
        let on = climb.feet_at(s);
        let aside = Vec2::new(at.x - on.x, at.z - on.z);
        self.climbers.insert(c.id, Climber { climb, s, up, aside, after: ground.place_of(c.target), could: c.speed, turns: c.turns, radius: c.radius, facing: c.facing, at });
    }

    /// Everybody on a flight, `dt` seconds on. One that is after nobody any more goes on to the end of it.
    pub(super) fn step(&mut self, ground: &CreatureGround, chases: &[Chase], dt: f32, out: &mut HashMap<u64, Step>) {
        let mut ids: Vec<u64> = self.climbers.keys().copied().collect();
        // Whoever is furthest along goes first, so the next one sees where they are now.
        ids.sort_by(|a, b| {
            let ahead = |id: &u64| self.climbers.get(id).map_or(0.0, |k| if k.up { -k.s } else { k.s });
            ahead(a).total_cmp(&ahead(b)).then(a.cmp(b))
        });
        for id in ids {
            let Some(mut k) = self.climbers.get(&id).copied() else { continue };
            let (run, was) = (k.climb.run(), k.at);
            let mut most = f32::INFINITY;
            let mut wants = k.could;
            if let Some(c) = chases.iter().find(|c| c.id == id) {
                let to = ground.place_of(c.target);
                match to {
                    Some(Place::Climb(on, s)) if on == k.climb => {
                        k.up = s >= k.s;
                        most = (s - k.s).abs();
                    }
                    // They went somewhere else since: it goes up to whoever is over it, and down to whoever is under it.
                    Some(to) if !k.after.is_some_and(|a| a.is_as(&to)) => k.up = c.target.y > k.at.y,
                    _ => {}
                }
                k.after = to;
                (k.facing, k.turns) = (c.facing, c.turns);
                if c.speed > 0.0 {
                    k.could = c.speed;
                }
                wants = c.speed;
            }
            if k.s > 0.0 && k.s < run {
                wants *= CLIMB_SHARE;
            }
            // Behind the one ahead of it.
            for (_, o) in self.climbers.iter().filter(|(other, o)| **other != id && o.climb == k.climb && o.up == k.up) {
                let gap = if k.up { o.s - k.s } else { k.s - o.s };
                if gap >= 0.0 {
                    most = most.min((gap - o.radius - k.radius).max(0.0));
                }
            }
            let along = k.climb.along() * if k.up { 1.0 } else { -1.0 };
            let gone = (wants * dt).min(most);
            k.s += if k.up { gone } else { -gone };
            k.aside -= k.aside.clamp_length_max(gone);
            let clear = k.radius + humanity_ship::crowd_nav::CELL_M;
            let off = if k.up { k.s >= run + clear } else { k.s <= -clear };
            let on = if off { k.climb.end(k.up, k.radius) } else { k.climb.feet_at(k.s) };
            k.at = on + Vec3::new(k.aside.x, 0.0, k.aside.y);
            let velocity = (k.at - was) / dt.max(1e-6);
            let turn = angle(humanity_core::det_math::atan2(along.x, along.y) - k.facing);
            k.facing += turn.clamp(-k.turns * dt, k.turns * dt);
            out.insert(id, Step { at: k.at, velocity, facing: k.facing });
            if off {
                self.climbers.remove(&id);
            } else {
                self.climbers.insert(id, k);
            }
        }
    }
}
