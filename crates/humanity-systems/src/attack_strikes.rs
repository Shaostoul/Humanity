//! A STRIKE IS ASKED FOR, AND JUDGED (alien invasions rung 5d, 2026-12-23; docs/design/alien-invasions.md,
//! section 10). On a server's ship a person's game says whom they struck, with what, and which moment of the
//! server's they were looking at (`Strike`). The server looks for itself (`Judge::strike`): could they, from where they
//! stood, at what was there then? What a blow does comes from the server's own data, never from what was said.
//!
//! WHAT ALWAYS HOLDS
//!   - Nobody strikes faster than their arm goes (`combat::SWING_S`), uses two abilities at once, or one before it comes back,
//!     whatever is asked (`Ready`): a message that was held up on the way is let through early, and the next one then waits
//!     that much longer.
//!   - Somebody is judged by what they saw, at most `BACK_MS` ago. Their screen is behind by the 150 ms it draws late
//!     and by their own line, both ways.
//!   - No blow goes through a wall or a shut door.
//!
//! WHAT IT TAKES ON TRUST, for now: that they hold what they say they do, and have the strength for it. What a person
//! carries is kept on their own computer (docs/design/loadouts.md, section 11).

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use glam::Vec3;
use humanity_core::ecs::components::{Dead, Transform};
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::abilities::{combat_damage_type, AbilityRegistry};
use crate::ai::CreatureGround;
use crate::attacks::{Attack, BodyIs, Who};
use crate::combat::damage::{DamageEvent, DamageType, With};
use crate::combat::{Weapon, SWING_S, TARGET_BODY_M};
use crate::equipment::EquipmentRegistry;

/// The data store's names for what a blow is worked out from.
pub const GEAR_KEY: &str = "equipment_registry";
pub const ABILITIES_KEY: &str = "ability_registry";
/// How far back somebody can have seen what they struck, milliseconds, and how much sooner than it could come a blow
/// is still let through.
const BACK_MS: u32 = 400;
const EARLY_MS: u64 = 200;
/// How much further off than they can reach somebody may seem to be, metres: they run up to 9.5 m/s, and say where they
/// are fifteen times a second.
pub(crate) const SLACK_M: f32 = 0.65;

/// Somebody's word that they struck one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Strike {
    /// Its place among the attack's bodies.
    pub body: u16,
    /// None: with bare hands.
    #[serde(default)]
    pub with: Option<With>,
    /// The moment of the server's clock their screen showed, milliseconds.
    pub at_ms: u32,
}

/// Why one did nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum No {
    /// There is no such attacker about, or nothing is known by that name that strikes.
    Nobody,
    Nothing,
    TooSoon,
    TooFar,
    Walled,
}

/// Whoever strikes: their number, their body in the server's world, and their feet.
#[derive(Debug, Clone, Copy)]
pub struct Striker {
    pub who: Who,
    pub body: hecs::Entity,
    pub feet: Vec3,
}

/// What a blow is worth by this computer's own data, whatever was said of it.
pub(crate) struct Does {
    pub kind: DamageType,
    pub damage: f32,
    pub reach: f32,
    /// How long until the same can come again.
    every_s: f32,
    /// The ability it is. None: an arm's.
    pub ability: Option<String>,
    /// Is it struck with something held, and not a bare hand?
    pub thing: bool,
}

/// What a blow `with` that does. None: nothing is known by that name that strikes.
pub(crate) fn does(with: Option<&With>, data: &DataStore) -> Option<Does> {
    if let Some(With::Ability(id)) = with {
        let a = data.get::<AbilityRegistry>(ABILITIES_KEY)?.get(id).filter(|a| a.damage_base > 0.0)?;
        return Some(Does { kind: combat_damage_type(&a.damage_type), damage: a.damage_base, reach: a.range_m, every_s: a.cooldown_s.max(SWING_S), ability: Some(id.clone()), thing: false });
    }
    let id = with.map(|w| match w {
        With::Item(id) | With::Ability(id) => id.as_str(),
    });
    let w = Weapon::held(data.get::<EquipmentRegistry>(GEAR_KEY), id);
    Some(Does { kind: DamageType::Kinetic, damage: w.damage, reach: w.range, every_s: SWING_S, ability: None, thing: w.id.is_some() })
}

/// When somebody can strike again: with their arm, with any ability, and with each of those by itself. In milliseconds of the
/// server's clock.
#[derive(Debug, Default)]
pub(crate) struct Ready {
    arm: u64,
    cast: u64,
    each: HashMap<String, u64>,
}

impl Ready {
    /// Is it too soon for that, at `now`? One message that was held up on its way is not.
    pub fn too_soon(&self, does: &Does, now: u64) -> bool {
        let ready = match &does.ability {
            None => self.arm,
            Some(id) => self.cast.max(self.each.get(id).copied().unwrap_or(0)),
        };
        now + EARLY_MS < ready
    }

    /// They did it at `now`. In whole milliseconds, so one that comes exactly as early as it may is let through.
    pub fn did(&mut self, does: &Does, now: u64) {
        let after = |ready: u64, s: f32| ready.max(now) + (s * 1000.0).round() as u64;
        match &does.ability {
            None => self.arm = after(self.arm, does.every_s),
            Some(id) => {
                self.cast = after(self.cast, SWING_S);
                let each = self.each.entry(id.clone()).or_insert(0);
                *each = after(*each, does.every_s);
            }
        }
    }
}

/// What a server has to remember to judge them.
#[derive(Debug, Default)]
pub struct Judge {
    /// Where every attacker was at each of the last steps, the oldest first.
    past: VecDeque<(u32, Vec<Option<Vec3>>)>,
    ready: HashMap<Who, Ready>,
}

impl Judge {
    /// The step at `at_ms` is over: `now` as it stands.
    pub fn remember(&mut self, now: Option<&Attack>, world: &hecs::World, at_ms: u32) {
        let Some(now) = now else {
            self.past.clear();
            self.ready.clear();
            return;
        };
        let at = |b: &crate::attacks::Body| world.get::<&Transform>(b.entity?).ok().map(|t| t.position);
        self.past.push_back((at_ms, now.bodies.iter().map(at).collect()));
        while self.past.front().is_some_and(|(t, _)| t.saturating_add(BACK_MS + 200) < at_ms) {
            self.past.pop_front();
        }
    }

    /// Where attacker `i` was at `at_ms`, between the two steps round it; no longer ago than anybody can have seen it.
    fn was(&self, i: usize, at_ms: u32) -> Option<Vec3> {
        let newest = self.past.back()?.0;
        let t = at_ms.clamp(newest.saturating_sub(BACK_MS), newest);
        let of = |(_, all): &(u32, Vec<Option<Vec3>>)| all.get(i).copied().flatten();
        let after = self.past.iter().position(|(s, _)| *s >= t)?;
        let to = of(&self.past[after])?;
        // It came in at this step: it was nowhere before.
        let Some((from, s)) = after.checked_sub(1).and_then(|b| Some((of(&self.past[b])?, self.past[b].0))) else { return Some(to) };
        let span = (self.past[after].0 - s).max(1) as f32;
        Some(from.lerp(to, (t.max(s) - s) as f32 / span))
    }

    /// `s` strikes: a blow in `world` when it could have landed, and whoever it is for in `now` has their name on it.
    pub fn strike(&mut self, now: &mut Attack, s: Striker, asked: &Strike, world: &hecs::World, data: &DataStore) -> Result<(), No> {
        let i = asked.body as usize;
        let body = now.bodies.get_mut(i).filter(|b| b.is == BodyIs::Here && !b.out).ok_or(No::Nobody)?;
        let e = body.entity.filter(|e| world.get::<&Dead>(*e).is_err()).ok_or(No::Nobody)?;
        let does = does(asked.with.as_ref(), data).ok_or(No::Nothing)?;
        let was = self.was(i, asked.at_ms).ok_or(No::Nobody)?;
        if was.distance(s.feet) > does.reach + TARGET_BODY_M + SLACK_M {
            return Err(No::TooFar);
        }
        if data.get::<CreatureGround>(CreatureGround::KEY).is_some_and(|g| g.between(s.feet, was)) {
            return Err(No::Walled);
        }
        let clock = self.past.back().map_or(0, |(t, _)| u64::from(*t));
        let ready = self.ready.entry(s.who).or_default();
        if ready.too_soon(&does, clock) {
            return Err(No::TooSoon);
        }
        ready.did(&does, clock);
        body.struck_by(s.who);
        if let Some(Ok(mut all)) = data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").map(|m| m.lock()) {
            all.push((e.to_bits().into(), DamageEvent { damage_type: does.kind, amount: does.damage, source_name: None, source_is_player: true, by: Some(s.body.to_bits().into()), with: asked.with.clone() }));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "attack_strikes_tests.rs"]
mod tests;
