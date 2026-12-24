//! SOMETHING THAT GROWS (alien invasions rung 8d, 2026-12-23; docs/design/alien-invasions.md, section 10): an attack with nobody in it
//! that spreads over the floor, patch by patch, as mould does. How damp the place is decides everything: where it is damp enough for its kind a
//! patch grows and makes others beside it, and where it is not it shrinks away. Where one can start, and how fast it goes there, are
//! data: `data/attacks/growths.ron`. How it spreads, how much damp it needs and what it dreads are its species' (`species::Grow`).
//!
//! WHAT ALWAYS HOLDS
//!   - It hurts nobody, and comes through no wall and no shut door. What it takes is the floor it lies on.
//!   - There are never more than `most` patches, and it stays on the floor of the place it started in and of the section behind its way in.
//!   - Wiped away where it is still damp enough for it, it comes back. Wiped away where it is dry, it is gone.
//!   - It ends by itself. When its time is up the crew dry the place and clean it, and with nobody aboard they do so at once.
//!
//! It is a step of an attack like any other (`attacks::Attack::growth`): in the warning there is one patch, which grows but does not
//! spread; it spreads in `Stage::Inside`; and in `Stage::Retreat` the crew are at it. So it is saved, sent and drilled as every attack is.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::ai::CreatureGround;
use crate::attack_held::Section;
use crate::attack_jobs::{Does, Fighting, Jobs};
use crate::attack_scares::Scares;
use crate::attacks::{Attack, Outcome, Stage, Way};
use crate::det_math;
use crate::species::Grow;

/// data/attacks/growths.ron and its key in the data store.
pub const FILE: &str = "attacks/growths.ron";
pub const KEY: &str = "attack_growths";

/// How large one is, 1 being full-grown, when it makes others, when it can be seen well enough to be wiped away, and at first.
const RIPE: f32 = 0.75;
pub const SEEN: f32 = 0.25;
const TRACE: f32 = 0.1;
/// How much room one needs to whatever stands there, and to the next one, metres.
const ROOM_M: f32 = 0.25;
const APART_M: f32 = 0.5;
/// One that found no place for another looks again so soon, seconds.
const AGAIN_S: f32 = 2.0;
/// How near a point of its way in it has to be to go on to the next one, metres.
const THERE_M: f32 = 0.8;
/// How much faster the place dries once the crew are at it, and how much faster it shrinks in dry air it dreads.
const CREW_DRY: f32 = 3.0;
const DREADS: f32 = 2.0;

/// data/attacks/growths.ron; its own words say what each line is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growths {
    pub growths: Vec<Bed>,
}

/// A place where something can start to grow, and how it goes there.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bed {
    pub id: String,
    pub place: String,
    pub way: String,
    pub family: String,
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub first: (f32, f32),
    pub wet: (f32, f32, f32),
    pub stand: (f32, f32),
    pub most: usize,
    pub soaked: f32,
    pub wet_least: f32,
    pub air: f32,
    pub dry: f32,
    pub settles_s: f32,
    pub full_s: f32,
    pub fades_s: f32,
    pub crew_min: f32,
}

impl Growths {
    pub fn from_ron(bytes: &[u8]) -> Result<Growths, String> {
        let all: Growths = crate::species::parse(bytes)?;
        match all.growths.iter().find_map(|b| b.wrong().map(|what| (b, what))) {
            Some((b, what)) => Err(format!("the growth {}: {what}", b.id)),
            None => Ok(all),
        }
    }

    pub fn get(&self, id: &str) -> Option<&Bed> {
        self.growths.iter().find(|b| b.id == id)
    }

    /// The one that the attack `now` is.
    pub fn of(&self, now: &Attack) -> Option<&Bed> {
        self.get(&now.growth.as_ref()?.bed)
    }
}

impl Bed {
    fn wrong(&self) -> Option<&'static str> {
        let time = |v: f32| v.is_finite() && v > 0.0;
        if ![self.settles_s, self.full_s, self.fades_s, self.crew_min].into_iter().all(time) || self.most == 0 {
            return Some("settles_s, full_s, fades_s, crew_min or most is not above 0");
        }
        let up = [0.0, self.dry, self.air, self.wet_least, self.soaked, 1.0];
        if !up.windows(2).all(|w| w[0] <= w[1]) {
            return Some("how damp it is has to go up from dry to air, wet_least and soaked, between 0 and 1");
        }
        (!self.has(Vec2::from(self.first))).then_some("first is not on its own floor")
    }

    /// Is `at` on the floor it started on?
    fn has(&self, at: Vec2) -> bool {
        at.cmpge(self.from.into()).all() && at.cmple(self.to.into()).all()
    }

    /// How long the crew need for each patch, seconds.
    fn each_s(&self) -> f32 {
        self.crew_min * 60.0 / self.most as f32
    }
}

/// How it stands. Places are (x, z) in the metres of its way in's own place.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Growth {
    pub bed: String,
    /// How damp the place is, the share of all the water its air can hold: 0 to 1.
    pub damp: f32,
    /// Does water still run where it started?
    pub wet: bool,
    /// Has it been through the way in?
    pub got_in: bool,
    pub patches: Vec<Patch>,
    /// How many there have been, so that each has a number of its own.
    pub so_far: u32,
}

/// One patch of it. Saved and sent as five whole numbers: its own, its place in tenths of a metre, its size in hundredths, and the steps.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "(u32, i32, i32, u8, u32)", into = "(u32, i32, i32, u8, u32)")]
pub struct Patch {
    pub id: u32,
    pub at: Vec2,
    /// 1 is full-grown.
    pub size: f32,
    /// How many steps of wiping it away are done.
    pub steps: u32,
    /// Seconds until it makes another, once it is ripe.
    next_s: f32,
}

impl From<(u32, i32, i32, u8, u32)> for Patch {
    fn from((id, x, z, size, steps): (u32, i32, i32, u8, u32)) -> Patch {
        Patch { id, at: Vec2::new(x as f32, z as f32) / 10.0, size: f32::from(size) / 100.0, steps, next_s: 0.0 }
    }
}

impl From<Patch> for (u32, i32, i32, u8, u32) {
    fn from(p: Patch) -> Self {
        let [x, z] = (p.at * 10.0).round().to_array();
        (p.id, x as i32, z as i32, (p.size * 100.0).round() as u8, p.steps)
    }
}

/// A size as it is told: a trace, or so many whole quarters.
fn told_size(size: f32) -> f32 {
    if size < SEEN { TRACE } else { (size * 4.0 + 1e-3).floor() / 4.0 }
}

/// `v` on its way to `to`, by no more than `by`.
fn towards(v: f32, to: f32, by: f32) -> f32 {
    if v < to { (v + by).min(to) } else { (v - by).max(to) }
}

impl Growth {
    /// Something has started to grow in `bed`.
    pub(crate) fn new(bed: &Bed) -> Growth {
        let mut g = Growth { bed: bed.id.clone(), damp: bed.soaked, wet: true, ..Growth::default() };
        g.add(bed.first.into(), 0.0);
        g
    }

    fn add(&mut self, at: Vec2, next_s: f32) {
        self.so_far += 1;
        self.patches.push(Patch { id: self.so_far, at: (at * 10.0).round() / 10.0, size: TRACE, steps: 0, next_s });
    }

    pub fn patch(&self, id: u32) -> Option<&Patch> {
        self.patches.iter().find(|p| p.id == id)
    }

    /// Is any of it in the section `s` behind the way in?
    pub fn is_in(&self, s: &Section) -> bool {
        self.patches.iter().any(|p| s.has(p.at))
    }

    /// Is it damp enough here for its kind? Then it grows, and one that is wiped away comes back.
    pub fn thrives(&self, grow: &Grow) -> bool {
        self.damp >= grow.damp
    }

    /// As a server tells it: how damp in steps of 5 in 100, and each patch's size in quarters.
    pub(crate) fn told(&self) -> Growth {
        let patches = self.patches.iter().map(|p| Patch { size: told_size(p.size), next_s: 0.0, ..*p }).collect();
        Growth { damp: (self.damp * 20.0 + 1e-3).floor() / 20.0, patches, ..self.clone() }
    }

    /// Of what is told, what somebody has to know at once: how far they are with it, and not how it grows.
    pub(crate) fn no_sizes(&mut self) {
        self.damp = 0.0;
        self.so_far = 0;
        self.patches.retain(|p| p.steps > 0);
        self.patches.iter_mut().for_each(|p| p.size = 0.0);
    }

    /// A new word of it from a server: what this game has seen grow a little since goes on from there.
    pub(crate) fn go_on_from(&mut self, had: &Growth) {
        for p in &mut self.patches {
            if let Some(was) = had.patch(p.id).filter(|was| told_size(was.size) == p.size) {
                p.size = was.size;
            }
        }
    }

    /// `dt` seconds later in a game that is only told of it: each patch grows or shrinks, but not into the next quarter.
    pub(crate) fn run_on(&mut self, bed: &Bed, grow: &Grow, dt: f32) {
        let thrives = self.thrives(grow);
        for p in &mut self.patches {
            let size = if thrives { (p.size + dt / bed.full_s).min(1.0) } else { (p.size - dt / bed.fades_s).max(0.0) };
            if told_size(size) == told_size(p.size) {
                p.size = size;
            }
        }
    }

    /// The damp of the place after `dt` seconds: on its way to what the air has, or what the water makes of it, and changed by what runs there
    /// (`per_s`).
    fn dries(&mut self, bed: &Bed, per_s: f32, mode: Fighting, crew: bool, dt: f32) {
        let (to, faster) = if crew { (bed.dry, CREW_DRY) } else { (if self.wet { bed.soaked } else { bed.air }, 1.0) };
        self.damp = towards(self.damp, to, dt * faster / bed.settles_s);
        // Fighting on Realistic no drier gets the better of water that still runs.
        let least = if self.wet && mode == Fighting::Realistic && !crew { bed.wet_least } else { bed.dry };
        let after = self.damp + per_s * dt;
        self.damp = if per_s < 0.0 { after.max(least.min(self.damp)) } else { after.min(bed.soaked.max(self.damp)) };
    }

    /// Where another can lie that `from` sends to `to`; None where a wall or a shut door is between, or there is no room for it.
    fn room(&self, bed: &Bed, section: Option<&Section>, (origin, ground): (Vec3, Option<&CreatureGround>), from: Vec2, to: Vec2) -> Option<Vec2> {
        let home = |p: Vec2| origin + Vec3::new(p.x, 0.0, p.y);
        let at = match ground {
            Some(g) => {
                let held = g.held(home(from), home(to), ROOM_M);
                if g.between(home(from), held) {
                    return None;
                }
                Vec2::new(held.x - origin.x, held.z - origin.z)
            }
            None => to,
        };
        // Where nobody has said where the walls are it stays where it started.
        let floor = bed.has(at) || ground.is_some() && section.is_some_and(|s| s.has(at));
        (floor && self.patches.iter().all(|p| p.at.distance(at) >= APART_M)).then_some(at)
    }
}

/// The next point for one at `at` that is after what lies behind `way`: outside its door, inside it, and then where the goods are.
fn after_the_goods(bed: &Bed, way: &Way, at: Vec2) -> Vec2 {
    let outside = Vec2::from(way.outside);
    if !bed.has(at) {
        way.goal.into()
    } else if at.distance(outside) > THERE_M {
        outside
    } else {
        way.inside.into()
    }
}

/// What there is round it in this step: where its way in's place stands, and the walls; what runs there; how people fight; and whether nobody
/// is aboard.
pub(crate) struct Around<'a> {
    pub origin: Vec3,
    pub ground: Option<&'a CreatureGround>,
    pub scares: Option<&'a Scares>,
    pub mode: Fighting,
    pub nobody: bool,
}

/// `dt` seconds more of it. `skip` goes on to what comes next at once. How it ended, when it is over. `roll` draws a number between two.
pub(crate) fn step(now: &mut Attack, bed: &Bed, way: &Way, inside_s: f32, around: &Around, skip: bool, dt: f32, mut roll: impl FnMut(f32, f32) -> f32) -> Option<Outcome> {
    now.left_s -= dt;
    let up = skip || now.left_s <= 0.0;
    let runs = now.scares.runs().and_then(|id| around.scares?.here(now, id));
    let kind = now.kind.as_ref()?;
    let grow = kind.grows?;
    let dreaded = runs.filter(|s| kind.dreads.as_deref() == Some(s.id.as_str()));
    let crew = now.stage == Stage::Retreat;
    let g = now.growth.as_mut()?;
    g.dries(bed, runs.map_or(0.0, |s| s.damp), around.mode, crew, dt);
    if crew {
        // One after another, the last to come first.
        g.patches.truncate((now.left_s / bed.each_s()).ceil().max(0.0) as usize);
        return (up || g.patches.is_empty()).then_some(Outcome::CrewCleared);
    }

    let thrives = g.thrives(&grow);
    // Dry air it dreads makes it shrink sooner. A light it dreads does so where it falls, however damp it is there.
    let fades_s = bed.fades_s / if dreaded.is_some_and(|s| s.damp < 0.0) { DREADS } else { 1.0 };
    let light = dreaded.filter(|s| s.damp >= 0.0);
    let (origin, ground) = (around.origin, around.ground);
    let lit = |p: Vec2| {
        light.is_some_and(|s| {
            let hangs = Vec2::new(s.at.0, s.at.2);
            let home = |p: Vec2| origin + Vec3::new(p.x, 0.0, p.y);
            hangs.distance(p) <= s.reach_m && !ground.is_some_and(|g| g.between(home(hangs), home(p)))
        })
    };
    let mut ripe = Vec::new();
    for p in &mut g.patches {
        if !thrives || lit(p.at) {
            p.size -= dt / fades_s;
            now.scares.drove = true;
            continue;
        }
        p.size = (p.size + dt / bed.full_s).min(1.0);
        if p.size >= RIPE && now.stage == Stage::Inside {
            p.next_s -= dt;
            if p.next_s <= 0.0 {
                ripe.push((p.id, p.at));
            }
        }
    }
    g.patches.retain(|p| p.size > 0.0);
    if g.patches.is_empty() {
        return Some(Outcome::Cleared);
    }
    // Off the ship once it spreads: the crew deal with it.
    if around.nobody && (up || now.stage != Stage::Warning) {
        return Some(Outcome::Crew);
    }
    for (id, from) in ripe {
        if g.patches.len() >= bed.most {
            break;
        }
        let far = grow.reach_m * roll(0.6, 1.0);
        let along = if roll(0.0, 1.0) < grow.seeks {
            (after_the_goods(bed, way, from) - from).normalize_or_zero()
        } else {
            let turn = roll(0.0, TAU);
            Vec2::new(det_math::cos(turn), det_math::sin(turn))
        };
        let found = g.room(bed, way.section.as_ref(), (origin, ground), from, from + along * far);
        let next_s = if found.is_some() { grow.every_s } else { AGAIN_S.min(grow.every_s) };
        g.patches.iter_mut().filter(|p| p.id == id).for_each(|p| p.next_s = next_s);
        if let Some(at) = found {
            g.add(at, grow.every_s);
        }
    }
    if up {
        match now.stage {
            Stage::Warning => (now.stage, now.left_s) = (Stage::Inside, inside_s),
            // A drill is over then, and nobody has to clean up after one.
            _ if now.drill => return Some(Outcome::CrewCleared),
            _ => {
                (now.stage, now.left_s) = (Stage::Retreat, bed.each_s() * g.patches.len() as f32);
                now.scares.on = None;
            }
        }
        log::info!("Attack {}: {:?}, {} patches, {:.0} in 100 damp", now.row, now.stage, g.patches.len(), g.damp * 100.0);
    }
    None
}

/// Somebody has done the last step of wiping patch `id` away. Where it is still damp enough for its kind, a trace of it is left and grows
/// again.
pub(crate) fn wiped(now: &mut Attack, id: u32) {
    let thrives = thrives(now);
    let Some(g) = now.growth.as_mut() else { return };
    if thrives {
        g.patches.iter_mut().filter(|p| p.id == id).for_each(|p| (p.size, p.steps) = (TRACE, 0));
    } else {
        g.patches.retain(|p| p.id != id);
    }
}

/// Is it damp enough for what grows in the attack `now`?
pub fn thrives(now: &Attack) -> bool {
    let grow = now.kind.as_ref().and_then(|k| k.grows);
    now.growth.as_ref().zip(grow).is_some_and(|(g, grow)| g.thrives(&grow))
}

/// The nearest other patch to `id` that can be wiped away, within `reach_m` of it.
pub(crate) fn next_to(g: &Growth, id: u32, at: Vec2, reach_m: f32) -> Option<u32> {
    let near = g.patches.iter().filter(|p| p.id != id && p.size >= SEEN).map(|p| (p.id, p.at.distance(at))).filter(|(_, d)| *d <= reach_m);
    near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id)
}

/// Can what `mode` asks be done at all? Asked of data/attacks/jobs.ron when it is read.
pub(crate) fn wrong(jobs: &Jobs, mode: Fighting) -> Option<String> {
    let one = |d: Does| jobs.jobs.iter().any(|j| j.does == d);
    let whole = jobs.wiping(mode).any(|j| j.clears) && (mode == Fighting::Forgiving || one(Does::Dress) && one(Does::StopWater));
    (!whole).then(|| format!("no job wipes a patch of what grows away in {mode:?}, stops its water or puts on what is worn for it"))
}
