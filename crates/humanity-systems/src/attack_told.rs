//! A SERVER'S WORD OF ITS ATTACKS (alien invasions rung 5a, 2026-12-23; docs/design/alien-invasions.md,
//! section 10). A server decides everything about an attack on its ship; every game there is told how it stands
//! (`Told`) and each person their own part (`Yours`). A game takes that word whole (`take`), shows it with
//! the same screens as its own, and between two words lets the clocks run on and makes the sounds (`Play`).
//!
//! WHAT ALWAYS HOLDS
//!   - A word is all of it, never a change to the last one: somebody who has just come in, and somebody who
//!     missed one, have the same after the next.
//!   - Nothing is sent for a clock that only runs down (`Told::worth`): every game can do that by itself.
//!   - Where the attackers are is not in it, only how many (rung 5c sends that another way).

use glam::Vec3;
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::attack_guns::GunNow;
use crate::attack_jobs::{self, Hurt, Target, Work};
use crate::attacks::{Attack, AttackGround, Attacks, Body, BodyIs, Broken, Sound, Stage, Way, Ways, Who, BLOW_EVERY_S, ME, RATTLE_EVERY_S};
use crate::hit_feel::{self, Hit, What};

/// How the attacks on a server's ship stand, for everybody there.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Told {
    /// The one under way, without its bodies, and how many of them are about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub now: Option<Attack>,
    pub about: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub broken: Vec<Broken>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hurt: Vec<Hurt>,
    /// Where somebody is at work, whoever it is.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub busy: Vec<Target>,
}

/// One person's own part, for them alone.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Yours {
    pub out_s: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work: Option<Work>,
}

/// When a new word has to go out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Worth {
    /// Never: only clocks have run.
    Nothing,
    /// With the next second's: a number moved.
    Soon,
    /// At once: it is in another step, or there is something else to do.
    Now,
}

impl Told {
    pub fn of(a: &Attacks) -> Told {
        let mut busy: Vec<Target> = Vec::new();
        for (_, w) in a.at_work() {
            if !busy.contains(&w.at) {
                busy.push(w.at.clone());
            }
        }
        let now = a.now.as_ref().map(|n| Attack { bodies: Vec::new(), row: n.row.clone(), way: n.way.clone(), guns: n.guns.clone(), ..*n });
        Told { now, about: a.now.as_ref().map_or(0, |n| n.here() as u32), broken: a.broken.clone(), hurt: a.hurt.clone(), busy }
    }

    /// What of it no clock says.
    fn numbers(&self) -> Told {
        let mut t = self.clone();
        if let Some(n) = &mut t.now {
            n.left_s = 0.0;
            for g in n.guns.values_mut() {
                (g.on_s, g.next_s, g.since_s, g.heat) = (0.0, 0.0, 0.0, 0.0);
            }
        }
        t.broken.iter_mut().for_each(|b| b.mended_in_s = 0.0);
        for h in &mut t.hurt {
            (h.medic_in_s, h.well_s) = (0.0, h.well_s.map(|_| 0.0));
        }
        t
    }

    /// And of that, what somebody has to know at once.
    fn step(&self) -> Told {
        let mut t = self.numbers();
        t.about = 0;
        if let Some(n) = &mut t.now {
            (n.door, n.braced) = (0.0, 0.0);
            for g in n.guns.values_mut() {
                *g = GunNow { left: g.left.min(1), resting: g.resting, jammed: g.jammed, steps: g.steps, low: g.low, powered: g.powered, ..GunNow::default() };
            }
        }
        t
    }

    /// Is this worth sending to whoever was last sent `last`?
    pub fn worth(&self, last: &Told) -> Worth {
        // Whoever has just set a brace sees it stand at once.
        let braced = |t: &Told| t.now.as_ref().map_or(0.0, |n| n.braced);
        if self.step() != last.step() || braced(self) > braced(last) {
            Worth::Now
        } else if self.numbers() != last.numbers() {
            Worth::Soon
        } else {
            Worth::Nothing
        }
    }
}

impl Yours {
    pub fn of(a: &Attacks, who: Who) -> Yours {
        let p = a.part(who);
        Yours { out_s: p.out_s, work: p.work.clone() }
    }

    /// Is it something else than `last`, and not only later?
    pub fn is_new(&self, last: &Yours) -> bool {
        // A job begun again is a new one: its clock went back.
        let job = |y: &Yours| y.work.as_ref().map(|w| (w.at.clone(), w.job.clone()));
        let again = matches!((&self.work, &last.work), (Some(a), Some(b)) if a.done_s < b.done_s);
        job(self) != job(last) || again || self.out_s > last.out_s
    }
}

/// A new word of how they all stand, in place of what this game had. What is heard and felt of what changed.
pub fn take(a: &mut Attacks, told: Told, data: &DataStore) {
    let before = a.now.take();
    (a.told, a.struck) = (true, false);
    a.now = told.now.map(|mut now| {
        // Nobody knows yet where each of them is.
        now.bodies = vec![Body { is: BodyIs::Here, at: [0.0; 3], health: 1.0, took_s: 0.0, out: false, entity: None }; told.about as usize];
        now
    });
    (a.broken, a.hurt, a.busy) = (told.broken, told.hurt, told.busy);
    // Only of the same one: somebody who comes in half way hears nothing of what was before.
    let (Some(now), Some(before)) = (&a.now, before.filter(|b| a.now.as_ref().is_some_and(|n| (&n.row, &n.way) == (&b.row, &b.way)))) else { return };
    a.struck = now.stage == Stage::Breach && now.door + now.braced < before.door + before.braced;
    let at = |p: fn(&Way) -> (f32, f32)| {
        let way = data.get::<Ways>(crate::attacks::WAYS_KEY)?.get(&now.way)?;
        data.get::<AttackGround>(AttackGround::KEY)?.at(way, p(way))
    };
    if before.stage == Stage::Warning && now.stage != Stage::Warning && now.stage != Stage::Retreat {
        a.sounds.extend(at(|w| w.from).map(|p| (Sound::Out, p)));
    }
    if now.forced && !before.forced {
        if let Some(door) = at(|w| w.door) {
            hit_feel::push(data, Hit::new(What::DoorGave, door));
        }
    }
}

/// Out of the server's world: nothing of its is kept. (A save put back since is no server's, and stays.)
pub fn forget(a: &mut Attacks) {
    if a.told {
        *a = Attacks::default();
    }
}

/// A new word of the part of the person at this computer.
pub fn take_yours(a: &mut Attacks, yours: Yours) {
    let p = a.part_mut(ME);
    (p.out_s, p.work) = (yours.out_s, yours.work);
}

/// What a game does by itself between two words.
#[derive(Debug, Default)]
pub(crate) struct Play {
    /// Seconds until the door, or the warning's crate, is heard again.
    heard_in_s: f32,
}

impl Play {
    pub(crate) fn play(&mut self, a: &mut Attacks, ways: &Ways, ground: &AttackGround, data: &DataStore, dt: f32) {
        a.people.values_mut().for_each(|p| p.out_s = (p.out_s - dt).max(0.0));
        a.broken.iter_mut().for_each(|b| b.mended_in_s = (b.mended_in_s - dt as f64).max(0.0));
        for h in &mut a.hurt {
            match &mut h.well_s {
                Some(s) => *s = (*s - dt).max(0.0),
                None => h.medic_in_s = (h.medic_in_s - dt as f64).max(0.0),
            }
        }
        attack_jobs::play(a, ME, ways, |way| ground.at(way, way.door), ground.fighting, data, dt);
        let Some(now) = &mut a.now else { return };
        now.left_s = (now.left_s - dt).max(0.0);
        now.guns.values_mut().for_each(|g| g.since_s += dt);
        self.heard_in_s -= dt;
        let Some(way) = ways.get(&now.way).filter(|_| self.heard_in_s <= 0.0) else { return };
        let at = |p| ground.at(way, p);
        if now.stage == Stage::Warning {
            a.sounds.extend(at(way.from).map(|p| (Sound::Rattle, p)));
            self.heard_in_s = RATTLE_EVERY_S;
        } else if let (true, Some(door), Some(outside)) = (a.struck, at(way.door), at(way.outside)) {
            hit_feel::push(data, Hit { from: Some(outside), ..Hit::new(What::DoorHit, door) });
            self.heard_in_s = BLOW_EVERY_S;
        }
    }
}

/// Where each place that has a way in stands, as `at` knows the places of a ship by their ids.
pub fn places(ways: &Ways, at: impl Fn(&str) -> Option<Vec3>) -> std::collections::BTreeMap<String, Vec3> {
    ways.ways.iter().filter_map(|w| Some((w.zone.clone(), at(&w.zone)?))).collect()
}
