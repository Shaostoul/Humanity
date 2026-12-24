//! SOMETHING IN THE CONTROLS OF A PART OF THE SHIP (alien invasions rung 8a, 2026-12-23; docs/design/alien-invasions.md, section
//! 10): an attack with nobody in it. The doors and the lamps of one section behind a way in hang on one cabinet, and it plays with
//! them until a person has unplugged the cabinet, started it again from its clean copy, and plugged it in again. That is the order in
//! life. Which cabinet, where it stands and what is done with what hangs on it are data: `data/attacks/cabinets.ron`.
//!
//! WHAT ALWAYS HOLDS
//!   - It hurts nobody and locks nobody in: a door it shuts gives way to whoever stands at it, after a moment (`gives_s`), and it shuts
//!     none with somebody near.
//!   - It has no hand on a gun. What it can do is the list of `Does` here, and nothing on it can fire.
//!   - No lamp flashes: each change takes `fade_s`, and a file with less than half a second is refused.
//!   - Unplugged, it can do nothing more. Plugged in before it is clean, it is in there again.
//!   - It ends by itself. When its time is up the crew unplug it, and after `crew_h` they have it clean.
//!
//! IT CAN ALSO HELP (rung 8c). An attack that somebody comes in can have a cabinet too (`Row::opened_by`): then all it does is hold the
//! way in's own door open for them (`Attacks::opened`). A brace holds that door whatever its controls say, and with the cable out it is
//! shut and has to be broken. Once they are gone, what is left in the cabinet is an attack with nobody in it (`left_in_it`).
//!
//! It is a step of an attack like any other (`attacks::Attack::controls`): in the warning it tries one thing, from `Stage::Inside` on
//! all of them, and in `Stage::Retreat` it is unplugged. So it is saved, sent and drilled as every attack is.

use std::collections::BTreeMap;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::attack_held::Section;
use crate::attack_jobs::{self, Fighting, Job, Jobs};
use crate::attacks::{Attack, AttackGround, Outcome, Stage, Way};

/// data/attacks/cabinets.ron and its key in the data store.
pub const FILE: &str = "attacks/cabinets.ron";
pub const KEY: &str = "attack_cabinets";

/// How near a door somebody stands who wants through it, and how near is too near for one to be shut, metres.
const AT_DOOR_M: f32 = 1.8;
const NEAR_DOOR_M: f32 = 3.0;
/// The quickest a lamp may change, seconds.
const NO_FLASH_S: f32 = 0.5;
/// The first of each thing comes in this share of its usual wait.
const FIRST: f32 = 0.3;
/// Long since: nothing fades any more.
const LONG_S: f32 = 3600.0;

/// data/attacks/cabinets.ron; its own words say what each line is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cabinets {
    pub cabinets: Vec<Cabinet>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cabinet {
    pub id: String,
    pub place: String,
    pub way: String,
    pub cable: (f32, f32, f32),
    pub copy: (f32, f32, f32),
    pub stand: (f32, f32),
    pub start_s: f32,
    pub crew_h: f32,
    pub gives_s: f32,
    pub low: f32,
    pub fade_s: f32,
    pub tricks: Vec<Trick>,
}

/// Something it does with what hangs on the cabinet.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trick {
    pub id: String,
    pub does: Does,
    pub every_s: (f32, f32),
    pub lasts_s: (f32, f32),
    #[serde(default)]
    pub early: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Does {
    /// One of the section's doors, or the way in's own, opens and stays open.
    Opens,
    /// Or shuts, and stays shut to whoever is not standing at it.
    Shuts,
    /// The section's lamps go down, and come up again.
    Dims,
    /// This one of data/attacks/scares.ron runs.
    Runs(String),
}

impl Cabinets {
    pub fn from_ron(bytes: &[u8]) -> Result<Cabinets, String> {
        let all: Cabinets = crate::species::parse(bytes)?;
        match all.cabinets.iter().find_map(|c| c.wrong().map(|what| (c, what))) {
            Some((c, what)) => Err(format!("the cabinet {}: {what}", c.id)),
            None => Ok(all),
        }
    }

    pub fn get(&self, id: &str) -> Option<&Cabinet> {
        self.cabinets.iter().find(|c| c.id == id)
    }

    /// The one that the attack `now` is in.
    pub fn of(&self, now: &Attack) -> Option<&Cabinet> {
        self.get(&now.controls.as_ref()?.cabinet)
    }
}

impl Cabinet {
    fn wrong(&self) -> Option<String> {
        let time = |v: f32| v.is_finite() && v > 0.0;
        if ![self.start_s, self.crew_h, self.gives_s].into_iter().all(time) || !(0.0..=1.0).contains(&self.low) {
            return Some("start_s, crew_h, gives_s or low is not a number to go by".to_string());
        }
        if !(self.fade_s.is_finite() && self.fade_s >= NO_FLASH_S) {
            return Some(format!("a lamp that changes in fade_s {} flashes", self.fade_s));
        }
        let bad = |t: &&Trick| {
            let spans = [t.every_s, t.lasts_s].into_iter().all(|(a, b)| time(a) && b.is_finite() && b >= a);
            // A lamp that has not come down yet when it goes up again would flicker.
            !spans || t.does == Does::Dims && (t.lasts_s.0 < 2.0 * self.fade_s || t.every_s.0 < 2.0 * self.fade_s)
        };
        self.tricks.iter().find(bad).map(|t| format!("{} has times it cannot keep: {t:?}", t.id))
    }
}

/// How a cabinet with something in it stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Controls {
    pub cabinet: String,
    /// Is it still in there?
    pub within: bool,
    /// Is the cable out? And was it the crew who pulled it?
    pub out: bool,
    pub by_crew: bool,
    /// How many of the steps at the clean copy are done since then.
    pub steps: u32,
    /// Seconds until it has started again.
    pub up_s: f32,
    /// Seconds since the cable was last pulled out or put in.
    pub since_s: f32,
    /// What it is doing, by the trick's id.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub tricks: BTreeMap<String, Going>,
    /// Seconds until each of the others. A saved game draws them again.
    #[serde(skip)]
    pub next_s: BTreeMap<String, f32>,
}

/// One of its tricks while it lasts: which door it has and whether it holds that open, how long in all, and how much longer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Going {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub door: Option<(usize, bool)>,
    pub for_s: f32,
    pub left_s: f32,
    /// How long somebody has stood at a door that it holds shut.
    #[serde(skip)]
    pub pushed_s: f32,
}

/// Every door that hangs on the cabinet of `way`, by the number a trick knows it by: the way in's own, and the section's.
pub fn doors(way: &Way) -> impl Iterator<Item = (f32, f32)> + '_ {
    std::iter::once(way.door).chain(way.section.iter().flat_map(|s| s.doors.iter().copied()))
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Controls {
    /// Something has just got into `cabinet`.
    pub(crate) fn new(cabinet: &str) -> Controls {
        Controls { cabinet: cabinet.to_string(), within: true, since_s: LONG_S, ..Controls::default() }
    }

    /// Is there nothing left to do about it, and is every lamp up again?
    fn over(&self) -> bool {
        !self.within && !self.out && self.tricks.is_empty()
    }

    /// Everything it does stops at once, but for a lamp on its way down: that comes up by itself.
    fn lets_go(&mut self, c: &Cabinet) {
        self.tricks.retain(|id, _| c.tricks.iter().any(|t| t.id == *id && t.does == Does::Dims));
    }

    /// How brightly a lamp burns, 0 to 1, that hangs `along` of the way through the section, 0 to 1. Low while it is unplugged, and
    /// one after another as it starts again.
    pub fn lamp(&self, c: &Cabinet, along: f32) -> f32 {
        let step = self.since_s / c.fade_s;
        let steady = match (self.out, self.within) {
            (true, true) => 1.0 - (1.0 - c.low) * smooth(step),
            (false, true) => c.low + (1.0 - c.low) * smooth(step),
            _ => {
                let fade = (c.fade_s / c.start_s).min(1.0);
                let up = 1.0 - self.up_s / c.start_s;
                c.low + (1.0 - c.low) * smooth((up - along.clamp(0.0, 1.0) * (1.0 - fade)) / fade)
            }
        };
        let dims = c.tricks.iter().filter(|t| t.does == Does::Dims).filter_map(|t| self.tricks.get(&t.id));
        dims.map(|g| 1.0 - (1.0 - c.low) * smooth((g.for_s - g.left_s).min(g.left_s) / c.fade_s)).fold(steady, f32::min)
    }

    /// `dt` seconds later, for whoever decides nothing about it.
    pub(crate) fn run_on(&mut self, dt: f32) {
        self.since_s = (self.since_s + dt).min(LONG_S);
        if self.out && !self.within {
            self.up_s = (self.up_s - dt).max(0.0);
        }
        self.tricks.retain(|_, g| {
            g.left_s -= dt;
            g.left_s > 0.0
        });
    }

    /// The same without its clocks, for `attack_told`.
    pub(crate) fn no_clocks(&mut self) {
        // Whether it is still starting is not a clock: there is something else to do once it is up.
        (self.since_s, self.up_s) = (0.0, if self.up_s > 0.0 { 1.0 } else { 0.0 });
        self.tricks.values_mut().for_each(|g| (g.for_s, g.left_s, g.pushed_s) = (0.0, 0.0, 0.0));
        self.next_s.clear();
    }

    /// The next step at the clean copy, if there is one to do now.
    pub(crate) fn at_the_copy<'a>(&self, jobs: &'a Jobs, mode: Fighting) -> Option<&'a Job> {
        if !self.out || self.up_s > 0.0 {
            return None;
        }
        let steps = || jobs.restarting(mode);
        // The mode was changed half way: what matters is that it was started clean.
        steps().nth(self.steps as usize).or_else(|| steps().find(|j| self.within && j.clears))
    }

    /// Is it started clean, with nothing left to do before the cable goes back?
    pub(crate) fn clean(&self, jobs: &Jobs, mode: Fighting) -> bool {
        self.out && !self.within && self.up_s <= 0.0 && self.at_the_copy(jobs, mode).is_none()
    }
}

/// Somebody pulls the cable, the crew when `by_crew`: from now on it can do nothing more. A drill goes on for `inside_s`, for whoever
/// is at it. While there are others to deal with, that goes on as it was.
pub(crate) fn pull(now: &mut Attack, c: &Cabinet, inside_s: f32, by_crew: bool) {
    let nobody = now.nobody();
    let Some(it) = now.controls.as_mut() else { return };
    it.lets_go(c);
    (it.out, it.by_crew, it.steps, it.since_s) = (true, by_crew, 0, 0.0);
    if nobody {
        (now.stage, now.left_s) = (Stage::Retreat, if now.drill { inside_s } else { c.crew_h * 3600.0 });
        now.scares.on = None;
    }
    log::info!("Attack {}: {} is unplugged{}", now.row, c.id, if by_crew { " by the crew" } else { "" });
}

/// A step at the clean copy is done; with the one that starts it, whatever was in there is gone.
pub(crate) fn restarted(now: &mut Attack, c: &Cabinet, job: &Job) {
    let Some(it) = now.controls.as_mut() else { return };
    it.steps += 1;
    if job.clears {
        (it.within, it.up_s) = (false, c.start_s);
    }
}

/// The cable goes in again. Was it clean? If not, it is in there again, and has `inside_s` more.
pub(crate) fn plug(now: &mut Attack, clean: bool, inside_s: f32) {
    let nobody = now.nobody();
    let Some(it) = now.controls.as_mut() else { return };
    // Its lamps come up from where they were: low, or up already.
    (it.out, it.by_crew, it.since_s) = (false, false, if it.within { 0.0 } else { LONG_S });
    if !clean {
        (it.within, it.steps, it.up_s) = (true, 0, 0.0);
        it.next_s.clear();
        if nobody {
            (now.stage, now.left_s) = (Stage::Inside, inside_s);
        }
        log::info!("Attack {}: plugged in before it was clean", now.row);
    }
}

/// `dt` seconds more of it. `skip` goes on to what comes next at once. How it ended, when it is over. `roll` draws a number between
/// two.
pub(crate) fn step(now: &mut Attack, c: &Cabinet, way: &Way, inside_s: f32, ground: &AttackGround, skip: bool, dt: f32, mut roll: impl FnMut(f32, f32) -> f32) -> Option<Outcome> {
    now.left_s -= dt;
    let up = skip || now.left_s <= 0.0;
    let it = now.controls.as_mut()?;
    it.run_on(dt);
    if it.over() {
        return Some(if it.by_crew { Outcome::CrewCleared } else { Outcome::Cleared });
    }
    if it.out {
        if up && it.within {
            // The crew do what is left to do.
            (it.within, it.by_crew, it.up_s, now.left_s) = (false, true, c.start_s, 0.0);
            return None;
        }
        return (up && it.up_s <= 0.0).then_some(Outcome::CrewCleared);
    }
    // Off the ship once it is all through it: the crew deal with it.
    if ground.people.is_empty() && (up || now.stage != Stage::Warning) {
        return Some(Outcome::Crew);
    }
    if up {
        if now.stage != Stage::Warning {
            // A drill is over then, and nobody has to clean up after one.
            if now.drill {
                it.lets_go(c);
                (it.within, it.by_crew) = (false, true);
                return None;
            }
            pull(now, c, inside_s, true);
            return None;
        }
        log::info!("Attack {}: it is all through {}", now.row, c.id);
        (now.stage, now.left_s) = (Stage::Inside, inside_s);
    }

    let points: Vec<Option<Vec3>> = doors(way).map(|d| ground.at(way, d)).collect();
    let somebody = |which: usize, within_m: f32| {
        let at = points.get(which).copied().flatten();
        at.is_some_and(|at| ground.people.iter().any(|(_, feet)| (feet.y - at.y).abs() < 2.0 && glam::Vec2::new(feet.x - at.x, feet.z - at.z).length() < within_m))
    };
    let it = now.controls.as_mut()?;
    for t in c.tricks.iter().filter(|t| t.early || now.stage != Stage::Warning) {
        if let Some(g) = it.tricks.get_mut(&t.id) {
            if let Some((which, false)) = g.door {
                g.pushed_s = if somebody(which, AT_DOOR_M) { g.pushed_s + dt } else { 0.0 };
                if g.pushed_s >= c.gives_s {
                    it.tricks.remove(&t.id);
                }
            }
            continue;
        }
        let wait = it.next_s.entry(t.id.clone()).or_insert_with(|| roll(t.every_s.0, t.every_s.1) * FIRST);
        *wait -= dt;
        if *wait > 0.0 {
            continue;
        }
        *wait = roll(t.every_s.0, t.every_s.1);
        let lasts_s = roll(t.lasts_s.0, t.lasts_s.1);
        let which = (roll(0.0, points.len() as f32) as usize).min(points.len().saturating_sub(1));
        let door = match t.does {
            Does::Opens => Some((which, true)),
            Does::Shuts => Some((which, false)),
            Does::Dims | Does::Runs(_) => None,
        };
        let held = door.is_some() && it.tricks.values().any(|g| g.door.is_some_and(|(other, _)| other == which));
        if held || t.does == Does::Shuts && somebody(which, NEAR_DOOR_M) {
            continue;
        }
        if let Does::Runs(id) = &t.does {
            if !now.scares.free(id) {
                continue;
            }
            now.scares.on = Some((id.clone(), lasts_s));
        }
        it.tricks.insert(t.id.clone(), Going { door, for_s: lasts_s, left_s: lasts_s, pushed_s: 0.0 });
    }
    None
}

/// Those it helped are gone. What is still in the cabinet, or still to be done at it, as the attack with nobody in it that it is from now on:
/// one of the row `(id, inside_s)`. None when there is nothing left.
pub(crate) fn left_in_it(now: &Attack, c: &Cabinet, way: &Way, (id, inside_s): (&str, f32)) -> Option<Attack> {
    let it = now.controls.as_ref().filter(|it| !it.over())?;
    let (stage, left_s) = match (it.out, now.drill) {
        (true, false) => (Stage::Retreat, c.crew_h * 3600.0),
        (true, true) => (Stage::Retreat, inside_s),
        (false, _) => (Stage::Inside, inside_s),
    };
    Some(Attack { stage, left_s, controls: Some(it.clone()), ..Attack::new(id, way, now.drill) })
}

/// The doors it holds now, each with whether it holds it open.
pub(crate) fn held<'a>(it: &'a Controls, way: &'a Way) -> impl Iterator<Item = ((f32, f32), bool)> + 'a {
    it.tricks.values().filter_map(move |g| {
        let (which, opens) = g.door?;
        Some((doors(way).nth(which)?, opens))
    })
}

/// How far through section `s` the point `at` is, 0 to 1, along the longer of its two sides, where its place stands at `origin`.
pub fn along(s: &Section, origin: Vec3, at: Vec3) -> f32 {
    let (a, b) = s.corners(origin);
    let whole = b - a;
    if whole.x > whole.y { (at.x - a.x) / whole.x } else { (at.z - a.y) / whole.y }
}

/// Can what `mode` asks be done at all? Asked of data/attacks/jobs.ron when it is read.
pub(crate) fn wrong(jobs: &Jobs, mode: Fighting) -> Option<String> {
    let one = |d: attack_jobs::Does| jobs.jobs.iter().any(|j| j.does == d);
    (!jobs.restarting(mode).any(|j| j.clears) || !one(attack_jobs::Does::Unplug) || !one(attack_jobs::Does::Plug)).then(|| format!("no job unplugs a cabinet, starts it clean or plugs it in again in {mode:?}"))
}
