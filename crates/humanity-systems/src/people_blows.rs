//! ONE PERSON STRIKES ANOTHER (2026-12-23; docs/design/game-modes.md, section 7, rung M3). The operator, that day: "Players
//! can't kill players while in peaceful mode. Combat mode will be more like Helldivers 2 where accidents and friendly fire
//! happens. Technically we could even allow players to shoot, just make everything immortal in peaceful mode."
//!
//! A person's game says whom they struck and with what (`Strike`). The server looks for itself (`People::strike`), as it
//! does for a blow on an attacker (attack_strikes.rs), and tells whoever is near (`near`). What it takes from the
//! one struck is worked out in their own game, where their health and what they wear are kept.
//!
//! WHAT ALWAYS HOLDS
//!   - In Peaceful no blow of a person's takes anything from anybody. In Combat it does, whoever's side they are on.
//!   - Nobody can be hurt for a while after they come in, come back or wake up again (`Rules::safe_s`), nor at a home, whosever it is: a
//!     server does not know what is built there, so it could not tell a wall from an open door.
//!   - The place says whether a person may be hurt there (`Stands::hurt_here`, combat/places.rs; game-modes.md 7.5).
//!   - Whoever cannot be hurt hurts nobody either.
//!   - Nobody is struck who has died, or whose line has dropped.
//!   - Nobody strikes faster than their arm goes, further than they reach, through a wall or a shut door, or from one storey to another.
//!   - Whoever is struck and not hurt has nothing happen to them on their own screen, so nobody can be pestered with it: it is
//!     drawn on their body for everybody else (src/engine/people_blows.rs).

use std::collections::{HashMap, VecDeque};

use glam::Vec3;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_core::round_the_ring::{apart, counted_near};
use serde::{Deserialize, Serialize};

use crate::attack_strikes::{self, No, Ready, SLACK_M};
use crate::attacks::Who;
use crate::combat::damage::{DamageType, With};
use crate::combat::TARGET_BODY_M;
use crate::harm::Harm;

/// data/combat/people.ron, which only a server reads.
pub const FILE: &str = "combat/people.ron";
/// How many of a server's steps somebody is still where they were seen: 0.4 s of them, as for an attacker.
const SEEN_STEPS: usize = 5;
/// Two people whose feet are further apart in height than this may have a floor between them, metres, and a server does not
/// know every floor.
const STOREY_M: f32 = 2.2;
/// The health a blow is measured against: a whole person's.
pub const WHOLE: f32 = 100.0;

/// data/combat/people.ron; its own words say what each number is.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub safe_s: f32,
    pub seen_m: f32,
    pub most: usize,
}

/// For a server whose file cannot be read: its shipped numbers.
impl Default for Rules {
    fn default() -> Rules {
        Rules { safe_s: 10.0, seen_m: 40.0, most: 8 }
    }
}

impl Rules {
    pub fn from_ron(bytes: &[u8]) -> Result<Rules, String> {
        let r: Rules = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        if !(0.0..=600.0).contains(&r.safe_s) || !(1.0..=250.0).contains(&r.seen_m) || !(1..=50).contains(&r.most) {
            return Err("safe_s is 0 to 600 seconds, seen_m 1 to 250 metres and most 1 to 50".to_string());
        }
        Ok(r)
    }
}

/// Somebody's word that they struck another person.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Strike {
    pub whom: Who,
    /// None: with bare hands.
    #[serde(default)]
    pub with: Option<With>,
}

/// A person's blow that landed on another.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Blow {
    pub on: Who,
    pub by: Who,
    /// The share of a whole person's health it is worth, before what they wear.
    pub share: f32,
    pub kind: DamageType,
    /// Does it leave an open wound: was it struck with a thing, or shot?
    pub cuts: bool,
    /// Does it take anything? If not it is only drawn.
    pub hurts: bool,
}

/// Somebody who is there now.
#[derive(Debug, Clone, Copy)]
pub struct Stands {
    pub who: Who,
    pub feet: Vec3,
    /// They have died, or their line has dropped and their body only stands there.
    pub out: bool,
    /// They are at a home, their own or another's.
    pub home: bool,
    /// The place lets a person be hurt here (combat/places.rs). A home is already `home`.
    pub hurt_here: bool,
}

/// What a server has to remember of one person to judge a blow by them or on them.
#[derive(Debug, Default)]
struct One {
    /// Where their feet were at the last steps, the newest last.
    were: VecDeque<Vec3>,
    out: bool,
    home: bool,
    hurt_here: bool,
    /// Seconds until somebody can hurt them.
    safe_s: f32,
    ready: Ready,
}

/// Everybody on a server.
#[derive(Debug, Default)]
pub struct People {
    known: HashMap<Who, One>,
    clock_s: f64,
    /// How far it is right round the ship's floor, metres (`ShipStructure::round_m`), whose numbers start again half way round.
    round_m: Option<f32>,
}

impl People {
    /// Nobody yet, on a ship `round_m` right round its floor (None: one whose floor does not close on itself).
    pub fn on(round_m: Option<f32>) -> People {
        People { round_m, ..People::default() }
    }

    /// `dt` seconds on, with everybody who is there now.
    pub fn step(&mut self, here: impl Iterator<Item = Stands>, rules: &Rules, dt: f32) {
        self.clock_s += f64::from(dt);
        let mut before = std::mem::take(&mut self.known);
        for s in here {
            let mut one = before.remove(&s.who).unwrap_or_else(|| One { safe_s: rules.safe_s, ..One::default() });
            one.safe_s = if s.out { rules.safe_s } else { (one.safe_s - dt).max(0.0) };
            (one.out, one.home, one.hurt_here) = (s.out, s.home, s.hurt_here);
            one.were.push_back(s.feet);
            if one.were.len() > SEEN_STEPS {
                one.were.pop_front();
            }
            self.known.insert(s.who, one);
        }
    }

    /// Would a blow of `by`'s take anything from `on` now?
    pub fn hurts(&self, by: Who, on: Who, harm: Harm) -> bool {
        let fights = |who| self.known.get(&who).is_some_and(|o| !o.out && !o.home && o.hurt_here && o.safe_s <= 0.0);
        harm == Harm::Combat && fights(on) && fights(by)
    }

    /// `by` says they struck somebody: the blow, when it could have landed. `between` says whether a wall or a shut door stands
    /// between two people's feet.
    pub fn strike(&mut self, by: Who, asked: &Strike, harm: Harm, data: &DataStore, between: impl Fn(Vec3, Vec3) -> bool) -> Result<Blow, No> {
        let up = |who: &Who| self.known.get(who).filter(|o| !o.out).ok_or(No::Nobody);
        let from = *up(&by)?.were.back().ok_or(No::Nobody)?;
        let whom = up(&asked.whom).ok().filter(|_| asked.whom != by).ok_or(No::Nobody)?;
        let does = attack_strikes::does(asked.with.as_ref(), data).ok_or(No::Nothing)?;
        // Whoever struck them saw them a moment ago, and past half way round the ring as near as they are.
        let near = |p: &Vec3| counted_near(*p, from, self.round_m);
        let at = whom.were.iter().map(near).min_by(|a, b| a.distance(from).total_cmp(&b.distance(from))).ok_or(No::Nobody)?;
        if at.distance(from) > does.reach + TARGET_BODY_M + SLACK_M {
            return Err(No::TooFar);
        }
        // The walls are asked last: whoever asks too often costs no more than a look at the clock.
        let now = (self.clock_s * 1000.0).round() as u64;
        if up(&by)?.ready.too_soon(&does, now) {
            return Err(No::TooSoon);
        }
        // A wall past the line where the ring's numbers start again is written down in the numbers over there.
        let there = counted_near(at, whom.were[0], self.round_m);
        let over = (there != at).then(|| (from + (there - at), there));
        if (from.y - at.y).abs() > STOREY_M || between(from, at) || over.is_some_and(|(a, b)| between(a, b)) {
            return Err(No::Walled);
        }
        let hurts = self.hurts(by, asked.whom, harm);
        if let Some(one) = self.known.get_mut(&by) {
            one.ready.did(&does, now);
        }
        Ok(Blow { on: asked.whom, by, share: does.damage / WHOLE, kind: does.kind, cuts: does.thing, hurts })
    }

    /// What `who` is told of `blows`: those on themselves, then the nearest they can see. Their own they have felt already.
    pub fn near(&self, who: Who, blows: &[Blow], rules: &Rules) -> Vec<Blow> {
        let feet = |w: Who| self.known.get(&w).and_then(|o| o.were.back().copied());
        let Some(at) = feet(who) else { return Vec::new() };
        let mut seen: Vec<(f32, Blow)> = blows.iter().filter(|b| b.by != who && b.on != who).filter_map(|b| Some((apart(feet(b.on)?, at, self.round_m).length(), *b))).filter(|(d, _)| *d <= rules.seen_m).collect();
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        blows.iter().filter(|b| b.on == who).copied().chain(seen.into_iter().take(rules.most).map(|(_, b)| b)).collect()
    }
}

#[cfg(test)]
#[path = "people_blows_tests.rs"]
mod tests;
