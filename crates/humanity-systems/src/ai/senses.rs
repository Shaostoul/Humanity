//! WHAT A CREATURE NOTICES PEOPLE BY (alien invasions rung 6c, 2026-12-23; docs/design/alien-invasions.md, section 10).
//! One has eyes and sees what is in front of it; one hears steps, so it notices somebody who runs from far off and somebody who
//! stands still hardly at all; one feels steps through the floor, even behind a wall. Which it is, is a part of its species
//! (data/species/parts/senses.ron), and is only these five numbers: a new sense is a few lines in Notepad.
//!
//! WHAT ALWAYS HOLDS
//!   - How fast a person moves is worked out here from where they are, so a server needs nothing else sent, and it is
//!     measured against how fast a person can run there: a crouch, a walk and a run mean the same at every walking pace.
//!   - Whoever strikes one is noticed, whatever it notices people by.
//!   - It does not forget at once whom it has noticed, or people could flicker in and out of its notice.

use std::collections::HashMap;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::{angle, yaw_of, CreatureGround, EntitySnapshot};

/// The numbers of one sense; what each means is in data/species/parts/origin.ron.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Sense {
    pub wide_deg: f32,
    pub through_walls: bool,
    pub by_ear: bool,
    pub still: f32,
    pub walking: f32,
    pub running: f32,
}

/// All round, but for walls, and whatever somebody does: how every creature notices that is not made from parts.
impl Default for Sense {
    fn default() -> Self {
        Sense { wide_deg: 360.0, through_walls: false, by_ear: false, still: 1.0, walking: 1.0, running: 1.0 }
    }
}

/// A walk, as a share of how fast one can run. (The game's three paces walk at 0.33, 0.35 and 0.53 of their run, and creep at
/// 0.17 to 0.2.)
const WALK: f32 = 0.4;
/// How fast somebody runs where nothing says how fast they can, m/s.
const RUN_MPS: f32 = 4.0;
/// For how long one goes on after somebody it no longer notices, seconds.
const KEPT_S: f32 = 4.0;
/// How near whoever struck it can be, metres.
const STRUCK_FROM_M: f32 = 3.5;
/// Over how long a person's speed is taken, seconds; and one faster than this was not walking, m/s (a lift, a way gate).
const SPEED_OVER_S: f32 = 0.4;
const NOT_WALKING_MPS: f32 = 15.0;

impl Sense {
    /// Is there anything in it that is not a number to notice by?
    pub fn wrong(&self) -> bool {
        let times = [self.still, self.walking, self.running];
        !(self.wide_deg > 0.0 && self.wide_deg <= 360.0 && times.iter().all(|t| t.is_finite() && *t >= 0.0))
    }

    /// How many times as far as usual it notices somebody who moves at this share of a run.
    fn times(&self, share: f32) -> f32 {
        if share <= WALK {
            // Steps get louder faster than they get quicker: somebody who creeps is nearer to standing than to walking.
            return self.still + (self.walking - self.still) * (share / WALK) * (share / WALK);
        }
        self.walking + (self.running - self.walking) * ((share - WALK) / (1.0 - WALK)).min(1.0)
    }
}

/// What the creatures know of everybody, from one step to the next.
#[derive(Default)]
pub(super) struct Noticed {
    /// Where everybody was at the last step, and how fast they go, m/s.
    people: HashMap<u64, (Vec3, f32)>,
    /// How well each of those who were sent somewhere was then.
    health: HashMap<u64, f32>,
    /// Whom each is after, and for how much longer without noticing them again, seconds.
    after: HashMap<u64, (u64, f32)>,
}

impl Noticed {
    /// Where everybody is now, and who was struck since the last step.
    pub fn step(&mut self, all: &[EntitySnapshot], dt: f32) {
        let was = std::mem::take(&mut self.people);
        self.people.extend(all.iter().filter(|p| p.alive && p.faction.is_some()).map(|p| {
            let (at, speed) = was.get(&p.id).copied().unwrap_or((p.position, 0.0));
            let gone = p.position - at;
            let now = Vec3::new(gone.x, 0.0, gone.z).length() / dt.max(1e-6);
            let speed = if now > NOT_WALKING_MPS { speed } else { speed + (now - speed) * (dt / SPEED_OVER_S).min(1.0) };
            (p.id, (p.position, speed))
        }));
        let had = std::mem::take(&mut self.health);
        self.health.extend(all.iter().filter(|c| c.alive && c.errand.is_some()).map(|c| (c.id, c.health_frac)));
        self.after.retain(|id, _| self.health.contains_key(id));
        for c in all.iter().filter(|c| c.alive && had.get(&c.id).is_some_and(|h| c.health_frac < *h)) {
            if let Some(by) = nearest(c, all, |p| c.position.distance(p.position) <= STRUCK_FROM_M) {
                self.after.insert(c.id, (by.id, KEPT_S));
            }
        }
    }

    /// Whom `me` goes for on its errand: the nearest it notices now, or whoever it noticed a moment ago.
    pub fn whom<'a>(&mut self, me: &EntitySnapshot, all: &'a [EntitySnapshot], ground: Option<&CreatureGround>, dt: f32) -> Option<&'a EntitySnapshot> {
        let errand = me.errand?;
        if errand.notice_m <= 0.0 {
            self.after.remove(&me.id);
            return None;
        }
        let run = ground.and_then(|g| g.player_run_mps).unwrap_or(RUN_MPS).max(0.1);
        let notices = |p: &EntitySnapshot| {
            let d = p.position - me.position;
            let heard = !(errand.deafened && me.sense.by_ear);
            let share = self.people.get(&p.id).filter(|_| heard).map_or(0.0, |(_, speed)| speed / run);
            errand.is_for(p.position)
                && d.length() <= errand.notice_m * me.sense.times(share)
                && angle(yaw_of(d) - me.facing).abs().to_degrees() <= me.sense.wide_deg * 0.5
                && (me.sense.through_walls && errand.past_walls || !ground.is_some_and(|g| g.between(me.position, p.position)))
        };
        if let Some(p) = nearest(me, all, notices) {
            self.after.insert(me.id, (p.id, KEPT_S));
            return Some(p);
        }
        let (id, left_s) = self.after.get_mut(&me.id)?;
        let them = all.iter().find(|p| p.id == *id && p.alive && errand.is_for(p.position));
        // Whoever it has hold of, it does not lose.
        let held = them.is_some_and(|p| me.can_bite(p, ground));
        *left_s = if held { KEPT_S } else { *left_s - dt };
        if *left_s <= 0.0 || them.is_none() {
            self.after.remove(&me.id);
            return None;
        }
        them
    }
}

/// The nearest to `me` of those on another side who are alive and `fit`.
fn nearest<'a>(me: &EntitySnapshot, all: &'a [EntitySnapshot], fit: impl Fn(&EntitySnapshot) -> bool) -> Option<&'a EntitySnapshot> {
    let side = me.faction.as_deref()?;
    let others = all.iter().filter(|o| o.id != me.id && o.alive && o.faction.as_deref().is_some_and(|f| f != side) && fit(o));
    others.min_by(|a, b| me.position.distance_squared(a.position).total_cmp(&me.position.distance_squared(b.position)))
}

#[cfg(test)]
#[path = "senses_tests.rs"]
mod tests;
