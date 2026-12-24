//! A SERVER'S WORD OF ITS ATTACKS (alien invasions rung 5a, 2026-12-23; docs/design/alien-invasions.md,
//! section 10). A server decides everything about an attack on its ship; every game there is told how it stands
//! (`Told`) and each person their own part (`Yours`). A game takes that word whole (`take`), shows it with
//! the same screens as its own, and between two words lets the clocks run on and makes the sounds (`Play`).
//!
//! WHAT ALWAYS HOLDS
//!   - A word is all of it, never a change to the last one: somebody who has just come in, and somebody who
//!     missed one, have the same after the next. All but the species they are of, a kilobyte that never changes: a word
//!     that only says how the numbers stand leaves it out (`Told::light`), and the game keeps the one it has.
//!   - Nothing is sent for a clock that only runs down (`Told::worth`): every game can do that by itself.
//!   - Where the attackers are is not in it, only how many: `attack_seen` has that, and which way the guns point.

use std::sync::Mutex;

use glam::Vec3;
use humanity_core::ecs::components::{Controllable, Health, Name, Transform};
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::attack_growth::{self, Growths};
use crate::drill_fire::{self, Mine};
use crate::attack_guns::{self, GunNow, Guns};
use crate::attack_held::Nest;
use crate::attack_jobs::{self, Hurt, Target, Work};
use crate::attack_scares::{self, Scares};
use crate::attack_watch::{Away, Guard};
use crate::attacks::{Attack, AttackGround, Attacks, Body, BodyIs, Broken, Schedule, Sound, Stage, Way, Ways, Who, ME, RATTLE_EVERY_S};
use crate::combat::damage::{DamageEvent, DamageType};
use crate::harm::Harm;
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
    pub nests: Vec<Nest>,
    /// The crew who stand watch behind the ways in.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub watch: Vec<Guard>,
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
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub dressed: bool,
    /// How they stand in a fire drill.
    #[serde(skip_serializing_if = "Mine::is_none")]
    pub fire: Mine,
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
        let now = a.now.as_ref().map(|n| Attack { bodies: Vec::new(), row: n.row.clone(), way: n.way.clone(), kind: n.kind.clone(), open: n.open.clone(), guns: n.guns.clone(), scares: n.scares.clone(), gifts: n.gifts.clone(), known: n.known.clone(), controls: n.controls.clone(), growth: n.growth.as_ref().map(|g| g.told()), fire: n.fire.clone(), ..*n });
        Told { now, about: a.now.as_ref().map_or(0, |n| n.here() as u32), broken: a.broken.clone(), nests: a.nests.clone(), watch: a.watch.iter().map(|g| Guard { entity: None, ..g.clone() }).collect(), hurt: a.hurt.clone(), busy }
    }

    /// It without the species they are of.
    pub fn light(&self) -> Told {
        let mut t = self.clone();
        if let Some(n) = &mut t.now {
            n.kind = None;
        }
        t
    }

    /// What of it no clock says.
    fn numbers(&self) -> Told {
        let mut t = self.clone();
        if let Some(n) = &mut t.now {
            (n.left_s, n.out_s, n.nest_s) = (0.0, 0.0, 0.0);
            n.open.values_mut().for_each(|left_s| *left_s = 0.0);
            n.controls.iter_mut().for_each(|c| c.no_clocks());
            n.fire.iter_mut().for_each(|f| f.no_clock());
            for g in n.guns.values_mut() {
                (g.yaw, g.pitch, g.on_s, g.next_s, g.since_s, g.heat) = Default::default();
                g.held_s = if g.held_s > 0.0 { 1.0 } else { 0.0 };
            }
            n.scares.rest.values_mut().for_each(|left_s| *left_s = 0.0);
            if let Some((_, left_s)) = &mut n.scares.on {
                *left_s = 0.0;
            }
        }
        t.broken.iter_mut().for_each(|b| b.mended_in_s = 0.0);
        t.nests.iter_mut().for_each(|n| n.cleaned_in_s = 0.0);
        for g in &mut t.watch {
            g.health = 0.0;
            match &mut g.away {
                Away::Going(left_s) => *left_s = 0.0,
                Away::For(left_s) => *left_s = 0.0,
                Away::No | Away::Hurt => {}
            }
        }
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
            n.growth.iter_mut().for_each(|g| g.no_sizes());
            for g in n.guns.values_mut() {
                *g = GunNow { left: g.left.min(1), resting: g.resting, jammed: g.jammed, steps: g.steps, low: g.low, powered: g.powered, held_s: g.held_s, manned: g.manned, ..GunNow::default() };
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
        Yours { out_s: p.out_s, dressed: p.dressed, fire: p.fire, work: p.work.clone() }
    }

    /// Is it something else than `last`, and not only later?
    pub fn is_new(&self, last: &Yours) -> bool {
        // A job begun again is a new one: its clock went back.
        let job = |y: &Yours| y.work.as_ref().map(|w| (w.at.clone(), w.job.clone()));
        let again = matches!((&self.work, &last.work), (Some(a), Some(b)) if a.done_s < b.done_s);
        job(self) != job(last) || again || self.out_s > last.out_s || (self.dressed, self.fire) != (last.dressed, last.fire)
    }
}

/// A new word of how they all stand, in place of what this game had, but for the attackers this game has seen and the
/// way it has the guns pointing. What is heard and felt of what changed.
pub fn take(a: &mut Attacks, told: Told, data: &DataStore) {
    let before = a.now.take();
    a.told = true;
    // Those this game has standing there go on standing there.
    let mut watch = told.watch;
    for g in &mut watch {
        g.entity = a.watch.iter().find(|had| (&had.way, had.post) == (&g.way, g.post)).and_then(|had| had.entity);
    }
    a.watch = watch;
    a.now = told.now;
    (a.about, a.broken, a.nests, a.hurt, a.busy) = (told.about, told.broken, told.nests, told.hurt, told.busy);
    let Some(now) = &mut a.now else { return };
    // Nobody knows yet where each of them is.
    now.bodies = vec![Body::new(BodyIs::Gone); now.count as usize];
    // Only of the same one: somebody who comes in half way hears nothing of what was before.
    let Some(mut before) = before.filter(|b| (&now.row, &now.way) == (&b.row, &b.way)) else { return };
    if before.bodies.len() == now.bodies.len() {
        now.bodies = std::mem::take(&mut before.bodies);
    }
    if now.kind.is_none() {
        now.kind = before.kind.take();
    }
    if let (Some(g), Some(had)) = (&mut now.growth, &before.growth) {
        g.go_on_from(had);
    }
    for (id, g) in &mut now.guns {
        if let Some(had) = before.guns.get(id).filter(|had| had.toward.is_some()) {
            (g.yaw, g.pitch, g.toward, g.since_s, g.fired) = (had.yaw, had.pitch, had.toward, had.since_s, had.fired);
        }
    }
    let at = |p: fn(&Way) -> (f32, f32)| {
        let way = data.get::<Ways>(crate::attacks::WAYS_KEY)?.get(&now.way)?;
        data.get::<AttackGround>(AttackGround::KEY)?.at(way, p(way))
    };
    if before.stage == Stage::Warning && now.stage != Stage::Warning && now.stage != Stage::Retreat && !now.nobody() {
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
    if yours.out_s > p.out_s {
        p.taken = 0.0;
    }
    (p.out_s, p.dressed, p.fire, p.work) = (yours.out_s, yours.dressed, yours.fire, yours.work);
}

/// The blows the server says landed on the person at this computer. What their armour stops is worked out here, with
/// everything else that hurts them; one in a drill, or in Peaceful, is only felt.
pub(crate) fn land(a: &mut Attacks, world: &hecs::World, data: &DataStore) {
    let blows = std::mem::take(&mut a.blows);
    let (Some(now), false) = (&a.now, blows.is_empty()) else { return };
    let Some((me, whole)) = world.query::<(hecs::Entity, &Health, &Controllable)>().iter().next().map(|(e, h, _)| (e, h.max)) else { return };
    let harmless = now.drill || Harm::from_store(data) == Harm::Peaceful;
    let mut taken = 0.0;
    for (i, share) in blows {
        let by = now.bodies.get(i).and_then(|b| b.entity);
        let from = by.and_then(|e| world.get::<&Transform>(e).ok().map(|t| t.position));
        if harmless {
            taken += share;
            hit_feel::push(data, Hit { from, share, struck: Some(me), by, ..Hit::new(What::Taken, hit_feel::player_at(world, data, me)) });
            continue;
        }
        let source_name = by.and_then(|e| world.get::<&Name>(e).ok().map(|n| n.0.clone()));
        if let Some(Ok(mut all)) = data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").map(|m| m.lock()) {
            all.push((me.to_bits().into(), DamageEvent { damage_type: DamageType::Kinetic, amount: share * whole, source_name, source_is_player: false, by: by.map(|e| e.to_bits().into()), with: None }));
        }
    }
    if taken > 0.0 && !now.drill {
        a.part_mut(ME).taken += taken;
    }
}

/// What a game does by itself between two words.
#[derive(Debug, Default)]
pub(crate) struct Play {
    /// Seconds until the warning's crate is heard again.
    heard_in_s: f32,
}

impl Play {
    pub(crate) fn play(&mut self, a: &mut Attacks, ways: &Ways, ground: &AttackGround, data: &DataStore, dt: f32) {
        let forgotten_s = data.get::<Schedule>(crate::attacks::SCHEDULE_KEY).map_or(f32::INFINITY, |s| s.peaceful.forgotten_s);
        for p in a.people.values_mut() {
            p.out_s = (p.out_s - dt).max(0.0);
            // Until the server says they rest, or it is over.
            p.taken = if a.now.is_some() { (p.taken - dt / forgotten_s).clamp(0.0, 1.0) } else { 0.0 };
        }
        a.broken.iter_mut().for_each(|b| b.mended_in_s = (b.mended_in_s - dt as f64).max(0.0));
        a.nests_wait(dt as f64);
        for h in &mut a.hurt {
            match &mut h.well_s {
                Some(s) => *s = (*s - dt).max(0.0),
                None => h.medic_in_s = (h.medic_in_s - dt as f64).max(0.0),
            }
        }
        attack_jobs::play(a, ME, ways, |way| ground.at(way, way.door), ground.fighting, data, dt);
        let at_it = drill_fire::at_it(a);
        let Some(now) = &mut a.now else { return };
        now.left_s = (now.left_s - dt).max(0.0);
        if now.stage != Stage::Warning {
            now.out_s += dt;
        }
        now.doors_shut_again(dt);
        now.controls.iter_mut().for_each(|c| c.run_on(dt));
        now.fire.iter_mut().filter(|_| !at_it).for_each(|f| f.small_s = (f.small_s - dt).max(0.0));
        let bed = data.get::<Growths>(attack_growth::KEY).and_then(|all| all.of(now));
        if let (Some(g), Some(bed), Some(grow)) = (&mut now.growth, bed, now.kind.as_ref().and_then(|k| k.grows)) {
            g.run_on(bed, &grow, dt);
        }
        let guns = data.get::<Guns>(attack_guns::KEY);
        now.guns.iter_mut().for_each(|(id, g)| g.play(guns.and_then(|all| all.get(id)), dt));
        if let Some(all) = data.get::<Scares>(attack_scares::KEY) {
            now.scares.run_on(all, dt);
        }
        self.heard_in_s -= dt;
        if now.stage == Stage::Warning && !now.nobody() && self.heard_in_s <= 0.0 {
            a.sounds.extend(ways.get(&now.way).and_then(|w| ground.at(w, w.from)).map(|p| (Sound::Rattle, p)));
            self.heard_in_s = RATTLE_EVERY_S;
        }
    }
}

/// Where each place that has a way in stands, as `at` knows the places of a ship by their ids.
pub fn places(ways: &Ways, at: impl Fn(&str) -> Option<Vec3>) -> std::collections::BTreeMap<String, Vec3> {
    ways.ways.iter().filter_map(|w| Some((w.zone.clone(), at(&w.zone)?))).collect()
}
