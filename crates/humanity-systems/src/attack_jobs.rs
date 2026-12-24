//! THE JOBS OF AN ATTACK (alien invasions rungs 3a and 3b, 2026-12-22; docs/design/alien-invasions.md,
//! sections 3.5 and 10): what a person can do about one without striking a blow. Brace the door before
//! it gives; mend it once it has; treat the crew who were hurt when it gave. Which jobs there are, how long
//! each takes, what it does, teaches and pays are data: `data/attacks/jobs.ron`.
//!
//! WHAT ALWAYS HOLDS
//!   - One press starts a job and it goes on by itself. Nobody has to hold a key down.
//!   - Whoever did anything about an attack is thanked and paid the same, for a job or for a blow
//!     (`thank`). Going home costs nothing and pays nothing.
//!   - A broken door is mended either way: the crew's own clock (`attacks::Broken`) goes on.
//!   - Nobody dies of waiting. The ship's medics come to the hurt one after another, the worst first.
//!
//! The engine says where the person stands and that the key was pressed (src/engine/attack_jobs.rs, by
//! `start` and `stop`); `attacks::AttackSystem` calls `step` each step of the world.

use std::collections::BTreeMap;

use glam::Vec3;
use humanity_core::ecs::components::{Controllable, Wallet};
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::attack_controls::{self, Cabinets};
use crate::attack_guns::Guns;
use crate::attack_news::News;
use crate::attack_gifts::{self, Gifts};
use crate::attack_growth::{self, Growths};
use crate::drill_fire::{self, By, Fires, Site};
use crate::attack_held::OPEN_S;
use crate::attack_scares::{self, Scares};
use crate::attacks::{Attack, AttackGround, Attacks, Schedule, Sound, Stage, Way, Ways, Who, SCHEDULE_KEY};
use crate::{attack_guns, notices, words};

/// data/attacks/jobs.ron and its key in the data store.
pub const FILE: &str = "attacks/jobs.ron";
pub const KEY: &str = "attack_jobs";
/// Who the crew are, by name: data/npc/crew.ron (`crew_names`), and its key in the data store.
pub const CREW_FILE: &str = "npc/crew.ron";
pub const CREW_KEY: &str = "attack_crew";
/// Seconds between two sounds of the work.
const HEARD_EVERY_S: f32 = 1.1;
/// How long somebody who has been seen to stays sitting, seconds, and how far off the person has to be
/// before they are gone, metres, so nobody vanishes in front of anybody.
const RESTS_S: f32 = 60.0;
const UNSEEN_M: f32 = 25.0;
/// How near the inside of a door, one of the hurt, a gun's cabinet or a nest somebody has to stand to work there, metres.
const DOOR_M: f32 = 2.2;
const PATIENT_M: f32 = 1.9;
const CABINET_M: f32 = 1.6;
const NEST_M: f32 = 2.0;
/// How far off the next patch of what grows is still the next one, once one is wiped away, metres.
const NEXT_PATCH_M: f32 = 1.2;
/// How far past the middle of a door is still in its doorway, and so inside, metres.
const DOORWAY_M: f32 = 0.3;

/// Settings > Gameplay > Fighting (data/gameplay/levels.json, `fighting`). So far it decides how a
/// broken door is mended, how the hurt are treated and whether a guard gun has to be looked after.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fighting {
    #[default]
    Forgiving,
    Realistic,
}

impl Fighting {
    pub fn from_level(id: &str) -> Option<Fighting> {
        match id {
            "forgiving" => Some(Fighting::Forgiving),
            "realistic" => Some(Fighting::Realistic),
            _ => None,
        }
    }
}

/// data/attacks/jobs.ron; its own words say what each number is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Jobs {
    pub helped_pays: i64,
    pub hurt_most: u32,
    pub medic_min: f64,
    pub hurts: Vec<HurtKind>,
    pub jobs: Vec<Job>,
}

/// One way somebody can be hurt.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HurtKind {
    pub id: String,
    /// Words: what is wrong, and who can wait.
    pub says: String,
    /// The higher, the sooner they need somebody.
    pub worst: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub id: String,
    pub does: Does,
    pub work_s: f32,
    pub what: String,
    pub why: String,
    #[serde(default)]
    pub did: String,
    pub practice: String,
    #[serde(default)]
    pub pays: i64,
    pub sound: Heard,
    #[serde(default)]
    pub sparks: bool,
    /// Does it put a plate on the torn frame?
    #[serde(default)]
    pub plate: bool,
    /// Is nothing of the nest or the patch left to see once it is done? Or, of a cabinet, is it the step that starts it clean?
    #[serde(default)]
    pub clears: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Does {
    Brace { adds: f32, most: u32 },
    Mend(Fighting),
    /// A step of cleaning a nest away.
    Clean(Fighting),
    /// Open a door of a section that is theirs, for a moment.
    LetIn,
    /// A step of treating somebody hurt in one of these ways.
    Treat(Fighting, Vec<String>),
    /// Switch a guard gun on, for as long as the attack lasts.
    SwitchOn,
    /// Fill it with rounds again, and a step of clearing a jam in it (with Fighting on Realistic).
    Load,
    Clear,
    /// Switch on what drives attackers off, by its id in data/attacks/scares.ron.
    Scare(String),
    /// Put something out for them, by its id in data/attacks/gifts.ron.
    Give(String),
    /// Pull the cable of a cabinet that something is in, a step of starting it again from its clean copy, and put the cable back
    /// (`attack_controls`).
    Unplug,
    Restart(Fighting),
    Plug,
    /// A step of wiping away a patch of what grows, stop the water that runs where it started, and put on what is worn against it, before
    /// the first patch (both with Fighting on Realistic; `attack_growth`).
    Wipe(Fighting),
    StopWater,
    Dress,
    /// Take the fire extinguisher from the wall, and a step of putting out a pretended fire with it (`drill_fire`).
    TakeBottle,
    Douse(Fighting),
}

/// What the work sounds like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Heard {
    Hammer,
    Plate,
    None,
}

impl Jobs {
    /// The jobs from their file's bytes. A number no work could be done with is refused with its row,
    /// and so is a mode with no way to mend a door.
    pub fn from_ron(bytes: &[u8]) -> Result<Jobs, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        let all: Jobs = ron::from_str(text).map_err(|e| e.to_string())?;
        for j in &all.jobs {
            let adds = match j.does {
                Does::Brace { adds, .. } => adds,
                _ => 1.0,
            };
            if !(j.work_s.is_finite() && j.work_s > 0.0 && adds.is_finite() && adds > 0.0 && j.pays >= 0) {
                return Err(format!("the job {} has a number that is not one: {j:?}", j.id));
            }
        }
        for mode in [Fighting::Forgiving, Fighting::Realistic] {
            if all.mending(mode).next().is_none() {
                return Err(format!("no job mends a door in {mode:?}"));
            }
            if !all.cleaning(mode).any(|j| j.clears) {
                return Err(format!("no job clears a nest away in {mode:?}"));
            }
            if let Some(why) = attack_controls::wrong(&all, mode).or_else(|| attack_growth::wrong(&all, mode)).or_else(|| drill_fire::wrong(&all, mode)) {
                return Err(why);
            }
            if let Some(h) = all.hurts.iter().find(|h| all.treating(&h.id, mode).next().is_none()) {
                return Err(format!("no job treats {} in {mode:?}", h.id));
            }
        }
        // A gun nobody could load or clear would be of no use after its first jam.
        if all.at_a_gun(Does::SwitchOn).next().is_some() && [Does::Load, Does::Clear].into_iter().any(|d| all.at_a_gun(d).next().is_none()) {
            return Err("a gun can be switched on, and nothing loads it or clears it".to_string());
        }
        if !(all.medic_min.is_finite() && all.medic_min > 0.0) {
            return Err(format!("medic_min is {}", all.medic_min));
        }
        Ok(all)
    }

    pub fn get(&self, id: &str) -> Option<&Job> {
        self.jobs.iter().find(|j| j.id == id)
    }

    /// The steps of mending a door, in order.
    pub fn mending(&self, mode: Fighting) -> impl Iterator<Item = &Job> {
        self.jobs.iter().filter(move |j| j.does == Does::Mend(mode))
    }

    /// The steps of cleaning a nest away, in order.
    pub fn cleaning(&self, mode: Fighting) -> impl Iterator<Item = &Job> {
        self.jobs.iter().filter(move |j| j.does == Does::Clean(mode))
    }

    /// The steps of starting a cabinet again from its clean copy, in order.
    pub fn restarting(&self, mode: Fighting) -> impl Iterator<Item = &Job> {
        self.jobs.iter().filter(move |j| j.does == Does::Restart(mode))
    }

    /// The steps of wiping away a patch of what grows, in order.
    pub fn wiping(&self, mode: Fighting) -> impl Iterator<Item = &Job> {
        self.jobs.iter().filter(move |j| j.does == Does::Wipe(mode))
    }

    /// The steps of putting out a pretended fire, in order.
    pub fn dousing(&self, mode: Fighting) -> impl Iterator<Item = &Job> {
        self.jobs.iter().filter(move |j| j.does == Does::Douse(mode))
    }

    /// The jobs at a guard gun's cabinet that do `does`, in order.
    pub(crate) fn at_a_gun(&self, does: Does) -> impl Iterator<Item = &Job> {
        self.jobs.iter().filter(move |j| j.does == does)
    }

    /// The steps of treating somebody hurt like `hurt`, in order.
    pub fn treating<'a, 'h>(&'a self, hurt: &'h str, mode: Fighting) -> impl Iterator<Item = &'a Job> + use<'a, 'h> {
        self.jobs.iter().filter(move |j| matches!(&j.does, Does::Treat(m, hurts) if *m == mode && hurts.iter().any(|h| h == hurt)))
    }
}

/// The names in data/npc/crew.ron of the crew who can be hurt: everybody who eats, which a robot
/// does not.
pub fn crew_names(bytes: &[u8]) -> Result<Vec<String>, String> {
    #[derive(Deserialize)]
    struct Row {
        name: String,
        #[serde(default = "yes")]
        eats: bool,
    }
    fn yes() -> bool {
        true
    }
    let rows: Vec<Row> = humanity_core::data_parse::parse_ron(bytes)?;
    Ok(rows.into_iter().filter(|r| r.eats).map(|r| r.name).collect())
}

/// One of the crew who was hurt when the door gave, sitting where the hurt are taken.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hurt {
    pub name: String,
    /// How: an id in `hurts`.
    pub hurt: String,
    /// The way in they were at, and which of its `seats` they sit on.
    pub way: String,
    pub seat: usize,
    /// How many steps of their treatment a person has done.
    pub steps: u32,
    /// Seconds until the ship's medics get to them.
    pub medic_in_s: f64,
    /// Seen to, and how much longer they sit there.
    pub well_s: Option<f32>,
    /// Only playing it, in a drill.
    #[serde(default)]
    pub acting: bool,
}

/// Where a job is done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    /// At a way in's door.
    Door(String),
    /// At one of the hurt, by name.
    Hurt(String),
    /// At a guard gun's cabinet, by the gun's id (data/attacks/guns.ron). Only while what it guards is
    /// under attack.
    Gun(String),
    /// At the switch of what drives attackers off, by its id (data/attacks/scares.ron), as long.
    Scare(String),
    /// At the mark for what can be put out for them, by its id (data/attacks/gifts.ron), until they are in.
    Gift(String),
    /// At a nest: the way in it is behind, and which of its section's it is.
    Nest(String, usize),
    /// At a door of a section that is theirs: the way in, and which of the section's doors.
    Kept(String, usize),
    /// At the cable of a cabinet that something is in, or at its clean copy: the cabinet's id (data/attacks/cabinets.ron).
    Cable(String),
    Copy(String),
    /// At a patch of what grows, by its number, or where the water runs that it started in, by the row of data/attacks/growths.ron.
    Patch(u32),
    Wet(String),
    /// At the fire extinguisher on the wall, or before a pretended fire, by the row of data/drills/fires.ron.
    Bottle(String),
    Flames(String),
}

/// The work somebody is at.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Work {
    pub at: Target,
    pub job: String,
    pub done_s: f32,
    /// Seconds until it is heard again.
    #[serde(skip)]
    heard_in_s: f32,
}

/// The next of `steps` with `done` of them done. Past the last only when the mode was changed half way:
/// the last one is left then.
fn next<'a>(steps: impl Iterator<Item = &'a Job>, done: u32) -> Option<&'a Job> {
    let all: Vec<&Job> = steps.collect();
    all.get((done as usize).min(all.len().checked_sub(1)?)).copied()
}

/// Where one of the hurt sits: the way's seat, on its floor.
pub fn seat_of(ground: &AttackGround, ways: &Ways, h: &Hurt) -> Option<Vec3> {
    let way = ways.get(&h.way)?;
    ground.at(way, *way.seats.get(h.seat)?)
}

/// Are `feet` near enough to `target` to work there? `more_m` metres further is still near enough: a server
/// hears a little late where somebody is. Which way they look is their own game's to ask.
pub fn near(a: &Attacks, data: &DataStore, ways: &Ways, ground: &AttackGround, target: &Target, feet: Vec3, more_m: f32) -> bool {
    let flat = |v: Vec3| glam::Vec2::new(v.x, v.z);
    let by = |p: Option<Vec3>, reach_m: f32| p.is_some_and(|p| (p.y - feet.y).abs() < 1.0 + more_m && flat(p - feet).length() < reach_m + more_m);
    let site = |id: &str, p: fn(&Site) -> (f32, f32)| data.get::<Fires>(drill_fire::KEY)?.get(id).and_then(|f| ground.at(ways.get(&f.way)?, p(f)));
    match target {
        Target::Door(id) => ways.get(id).is_some_and(|way| {
            // On the inside: the door stands between them and where the attackers do.
            let within = |d: Vec3, o: Vec3| flat(feet - d).dot(flat(o - d).normalize_or_zero()) < DOORWAY_M;
            by(ground.at(way, way.inside), DOOR_M) && matches!((ground.at(way, way.door), ground.at(way, way.outside)), (Some(d), Some(o)) if within(d, o))
        }),
        Target::Hurt(name) => a.hurt.iter().find(|h| h.name == *name).is_some_and(|h| by(seat_of(ground, ways, h), PATIENT_M)),
        Target::Gun(id) => data.get::<Guns>(attack_guns::KEY).and_then(|g| g.get(id)).is_some_and(|g| by(ways.get(&g.way).and_then(|w| ground.at(w, g.stand)), CABINET_M)),
        Target::Scare(id) => data.get::<Scares>(attack_scares::KEY).zip(a.now.as_ref()).and_then(|(s, now)| s.here(now, id)).is_some_and(|s| by(ways.get(&s.way).and_then(|w| ground.at(w, s.stand)), CABINET_M)),
        Target::Gift(id) => data.get::<Gifts>(attack_gifts::KEY).and_then(|g| g.get(id)).is_some_and(|g| by(ways.get(&g.way).and_then(|w| ground.at(w, g.at)), CABINET_M)),
        Target::Nest(way, spot) => by(ways.get(way).and_then(|w| ground.at(w, *w.section.as_ref()?.nests.get(*spot)?)), NEST_M),
        // From either side of it.
        Target::Kept(way, i) => by(ways.get(way).and_then(|w| ground.at(w, *w.section.as_ref()?.doors.get(*i)?)), DOOR_M),
        Target::Cable(id) | Target::Copy(id) => data.get::<Cabinets>(attack_controls::KEY).and_then(|c| c.get(id)).is_some_and(|c| by(ways.get(&c.way).and_then(|w| ground.at(w, c.stand)), CABINET_M)),
        Target::Patch(id) => by(a.now.as_ref().and_then(|n| ground.at(ways.get(&n.way)?, n.growth.as_ref()?.patch(*id)?.at.into())), NEST_M),
        Target::Wet(id) => data.get::<Growths>(attack_growth::KEY).and_then(|g| g.get(id)).is_some_and(|b| by(ways.get(&b.way).and_then(|w| ground.at(w, b.stand)), CABINET_M)),
        Target::Bottle(id) => by(site(id, |f| f.bottle), CABINET_M),
        Target::Flames(id) => by(site(id, |f| f.stand), CABINET_M),
    }
}

/// What `who` can do at `target` now, if anything. Somebody marked out of a drill can do nothing at the
/// door, or its gun, until their time is up. They can help the hurt. Any number of people can brace one door;
/// anything else is one person's at a time.
pub fn offer<'a>(a: &Attacks, who: Who, jobs: &'a Jobs, ways: &Ways, target: &Target, mode: Fighting) -> Option<&'a Job> {
    let job = there(a, who, jobs, ways, target, mode)?;
    let taken = || a.at_work().any(|(w, work)| w != who && work.at == *target) || a.part(who).work.is_none() && a.busy.contains(target);
    (matches!(job.does, Does::Brace { .. } | Does::TakeBottle) || !taken()).then_some(job)
}

/// What there is to do at `target` now, whoever else is at it.
fn there<'a>(a: &Attacks, who: Who, jobs: &'a Jobs, ways: &Ways, target: &Target, mode: Fighting) -> Option<&'a Job> {
    match target {
        Target::Door(_) | Target::Gun(_) | Target::Scare(_) | Target::Gift(_) if a.part(who).out_s > 0.0 => None,
        // There is nobody to stop at the door. What runs there can still do something about what grows.
        Target::Gun(_) | Target::Gift(_) if a.now.as_ref().is_some_and(|n| n.nobody()) => None,
        Target::Scare(_) if a.now.as_ref().is_some_and(|n| n.nobody() && n.growth.is_none()) => None,
        Target::Cable(id) => {
            let it = a.now.as_ref()?.controls.as_ref().filter(|c| c.cabinet == *id)?;
            // On Realistic it can go back too soon, and what was in there is in there again.
            let does = if !it.out { Does::Unplug } else if it.clean(jobs, mode) || mode == Fighting::Realistic && it.up_s <= 0.0 { Does::Plug } else { return None };
            jobs.jobs.iter().find(|j| j.does == does)
        }
        Target::Copy(id) => a.now.as_ref()?.controls.as_ref().filter(|c| c.cabinet == *id)?.at_the_copy(jobs, mode),
        // Nobody is left in the yard for it once they have the section.
        Target::Gun(id) => match a.now.as_ref().filter(|n| !n.lost)?.guns.get(id) {
            None => jobs.at_a_gun(Does::SwitchOn).next(),
            Some(g) if mode == Fighting::Realistic && g.jammed => next(jobs.at_a_gun(Does::Clear), g.steps),
            Some(g) if mode == Fighting::Realistic && g.low => jobs.at_a_gun(Does::Load).next(),
            Some(_) => None,
        },
        Target::Scare(id) => {
            let now = a.now.as_ref().filter(|n| n.stage != Stage::Retreat && n.scares.free(id));
            now.and_then(|_| jobs.jobs.iter().find(|j| matches!(&j.does, Does::Scare(s) if s == id)))
        }
        Target::Gift(id) => {
            let now = a.now.as_ref()?;
            let coming = match now.stage {
                Stage::Warning => now.count,
                Stage::Approach | Stage::Breach => a.about() as u32,
                Stage::Inside | Stage::Held | Stage::Retreat => 0,
            };
            // One for each of them, and no more.
            let room = now.gifts.get(id).copied().unwrap_or(0) < coming;
            jobs.jobs.iter().find(|j| room && matches!(&j.does, Does::Give(g) if g == id))
        }
        Target::Door(way) => at_the_door(a, jobs, ways.get(way)?, mode),
        Target::Nest(way, spot) => {
            let n = a.nests.iter().find(|n| n.way == *way && n.spot == *spot && !a.is_lost(way))?;
            next(jobs.cleaning(mode), n.steps)
        }
        Target::Kept(way, i) => {
            let shut = a.now.as_ref().is_some_and(|n| n.lost && n.way == *way && !n.open.contains_key(i));
            jobs.jobs.iter().find(|j| shut && j.does == Does::LetIn)
        }
        Target::Patch(id) => {
            let p = a.now.as_ref()?.growth.as_ref()?.patch(*id).filter(|p| p.size >= attack_growth::SEEN || p.steps > 0)?;
            if mode == Fighting::Realistic && !a.part(who).dressed {
                return jobs.jobs.iter().find(|j| j.does == Does::Dress);
            }
            next(jobs.wiping(mode), p.steps)
        }
        Target::Wet(id) => {
            let runs = a.now.as_ref()?.growth.as_ref().is_some_and(|g| g.bed == *id && g.wet);
            jobs.jobs.iter().find(|j| runs && mode == Fighting::Realistic && j.does == Does::StopWater)
        }
        // There is one for everybody who comes for it.
        Target::Bottle(id) => {
            let burns = burning(a, id).is_some() && !a.part(who).fire.bottle;
            jobs.jobs.iter().find(|j| burns && j.does == Does::TakeBottle)
        }
        Target::Flames(id) => next(jobs.dousing(mode), burning(a, id).filter(|_| a.part(who).fire.bottle)?.steps),
        Target::Hurt(name) => {
            let h = a.hurt.iter().find(|h| h.name == *name && h.well_s.is_none())?;
            next(jobs.treating(&h.hurt, mode), h.steps)
        }
    }
}

/// The pretended fire at `id`, while it burns and is small enough for anybody.
fn burning<'a>(a: &'a Attacks, id: &str) -> Option<&'a drill_fire::Fire> {
    a.now.as_ref().filter(|n| n.stage != Stage::Warning)?.fire.as_ref().filter(|f| f.site == id && f.small())
}

/// At `way`'s door: brace it while they are coming for it, or the next step of mending it.
fn at_the_door<'a>(a: &Attacks, jobs: &'a Jobs, way: &Way, mode: Fighting) -> Option<&'a Job> {
    if let Some(b) = a.broken.iter().find(|b| b.way == way.id) {
        return next(jobs.mending(mode), b.steps);
    }
    let now = a.now.as_ref().filter(|n| n.way == way.id && !(n.forced || n.let_in || n.nobody()))?;
    if !matches!(now.stage, Stage::Warning | Stage::Approach | Stage::Breach) {
        return None;
    }
    // Room for half a brace at least, so one that is worn can be renewed and a sound one is not.
    jobs.jobs.iter().find(|j| matches!(j.does, Does::Brace { adds, most } if now.braced + adds * 0.5 <= adds * most as f32))
}

/// `n` more braces hold the door of `now`, as far as there is room for them.
pub(crate) fn brace(now: &mut Attack, jobs: &Jobs, n: u32) {
    let one = jobs.jobs.iter().find_map(|j| match j.does {
        Does::Brace { adds, most } => Some((adds, most)),
        _ => None,
    });
    if let Some((adds, most)) = one {
        now.braced = (now.braced + adds * n as f32).min(adds * most as f32).max(now.braced);
    }
}

/// How many braces hold the door in the attack `now`, the last of them perhaps worn.
pub fn braces(now: &Attack, jobs: &Jobs) -> u32 {
    let adds = jobs.jobs.iter().find_map(|j| match j.does {
        Does::Brace { adds, .. } => Some(adds),
        _ => None,
    });
    adds.map_or(0, |adds| (now.braced / adds).ceil().max(0.0) as u32)
}

/// Is there a plate on the frame of `way`'s broken door: from the step that puts one there until it is mended.
pub fn plated(a: &Attacks, jobs: &Jobs, way: &str, mode: Fighting) -> bool {
    let Some(b) = a.broken.iter().find(|b| b.way == way) else { return false };
    let door = Target::Door(way.to_string());
    // Whoever is at it in a server's world, it is the next step they are at.
    let doing = |i: usize, j: &Job| a.at_work().any(|(_, w)| w.at == door && w.job == j.id) || a.busy.contains(&door) && i as u32 == b.steps;
    jobs.mending(mode).enumerate().any(|(i, j)| j.plate && ((i as u32) < b.steps || doing(i, j)))
}

/// The Use key at `target`: `who` starts what can be done there. False when there is nothing.
pub fn start(a: &mut Attacks, who: Who, jobs: &Jobs, ways: &Ways, target: &Target, mode: Fighting) -> bool {
    let Some(job) = offer(a, who, jobs, ways, target, mode) else { return false };
    a.part_mut(who).work = Some(Work { at: target.clone(), job: job.id.clone(), done_s: 0.0, heard_in_s: 0.0 });
    true
}

/// Pressed again, or stepped away.
pub fn stop(a: &mut Attacks, who: Who) {
    if let Some(p) = a.people.get_mut(&who) {
        p.work = None;
    }
}

/// Which of the crew are hurt: so many of them, or this one.
pub(crate) enum Hurts<'a> {
    Some(u32),
    One(&'a str),
}

/// `who` of the crew at the door are hurt, and taken to the way's seats, as many as are free. Is there one more at least? In a
/// drill they act it. `roll` draws a number below the one it is given.
pub(crate) fn hurt_some(a: &mut Attacks, way: &Way, who: Hurts, ways: &[String], acting: bool, data: &DataStore, mut roll: impl FnMut(usize) -> usize) -> bool {
    let (Some(jobs), Some(crew)) = (data.get::<Jobs>(KEY), data.get::<Vec<String>>(CREW_KEY)) else { return false };
    // Those on watch are hurt in their own fight, if they are.
    let (count, one) = match who {
        Hurts::Some(n) => (n, None),
        Hurts::One(name) => (1, Some(name)),
    };
    let may = |n: &str| one.map_or_else(|| !a.watch.iter().any(|g| g.name == n), |name| name == n) && !a.hurt.iter().any(|h| h.name == n);
    let mut crew: Vec<&String> = crew.iter().filter(|n| may(n)).collect();
    let mut seats: Vec<usize> = (0..way.seats.len()).filter(|s| !a.hurt.iter().any(|h| h.way == way.id && h.seat == *s)).collect();
    // In the ways their kind hurts, or in any.
    let mut hurts: Vec<&str> = jobs.hurts.iter().map(|h| h.id.as_str()).filter(|h| ways.iter().any(|w| w == h)).collect();
    if hurts.is_empty() {
        hurts = jobs.hurts.iter().map(|h| h.id.as_str()).collect();
    }
    if hurts.is_empty() {
        return false;
    }
    let mut new: Vec<Hurt> = Vec::new();
    for _ in 0..count.min(jobs.hurt_most) {
        if crew.is_empty() || seats.is_empty() {
            break;
        }
        let name = crew.swap_remove(roll(crew.len())).clone();
        let hurt = hurts[roll(hurts.len())].to_string();
        new.push(Hurt { name, hurt, way: way.id.clone(), seat: seats.remove(0), steps: 0, medic_in_s: 0.0, well_s: None, acting });
    }
    if new.is_empty() {
        return false;
    }
    // The medics take the worst first, and then one after another.
    new.sort_by_key(|h| std::cmp::Reverse(worst(jobs, &h.hurt)));
    let before = a.hurt.iter().filter(|h| h.well_s.is_none()).count();
    for (i, h) in new.iter_mut().enumerate() {
        h.medic_in_s = (before + i + 1) as f64 * jobs.medic_min * 60.0;
    }
    a.news.push((None, News::Hurt { way: way.id.clone(), who: new.iter().map(|h| (h.name.clone(), h.hurt.clone())).collect(), acting }));
    a.hurt.extend(new);
    true
}

fn worst(jobs: &Jobs, hurt: &str) -> u32 {
    jobs.hurts.iter().find(|k| k.id == hurt).map_or(0, |k| k.worst)
}

/// The words for how somebody is hurt (a key).
pub fn says<'a>(jobs: &'a Jobs, hurt: &str) -> &'a str {
    jobs.hurts.iter().find(|k| k.id == hurt).map_or("", |k| k.says.as_str())
}

/// The hurt wait, are seen to by the medics in their turn, rest and are gone. `people` are everybody aboard.
/// Whoever only plays the hurt gets up when the drill is over, all but somebody a person has begun to
/// treat and is still near: that goes on to its end.
pub(crate) fn wait(a: &mut Attacks, seat: impl Fn(&Hurt) -> Option<Vec3>, people: &[(Who, Vec3)], dt: f32) {
    let drill = a.now.as_ref().is_some_and(|n| n.drill);
    let near = |h: &Hurt| seat(h).is_some_and(|s| people.iter().any(|(_, f)| f.distance(s) < UNSEEN_M));
    let treated: Vec<Target> = a.at_work().map(|(_, w)| w.at.clone()).collect();
    for h in &mut a.hurt {
        if h.acting && !drill {
            let begun = h.steps > 0 || treated.contains(&Target::Hurt(h.name.clone()));
            if !(h.well_s.is_none() && begun && near(h)) {
                h.well_s = Some(0.0);
            }
        }
        match &mut h.well_s {
            Some(s) => *s -= dt,
            None => {
                h.medic_in_s -= dt as f64;
                if h.medic_in_s <= 0.0 {
                    h.well_s = Some(RESTS_S);
                    a.news.push((None, News::MedicDid(h.name.clone())));
                }
            }
        }
    }
    a.hurt.retain(|h| h.well_s.is_none_or(|s| s > 0.0) || near(h));
}

/// `dt` seconds more of `w`, and the sound of it. The job, while it is still what there is to do there.
fn go_on<'a>(a: &mut Attacks, who: Who, w: &mut Work, jobs: &'a Jobs, ways: &Ways, at: impl Fn(&Way) -> Option<Vec3>, mode: Fighting, dt: f32) -> Option<&'a Job> {
    // The door gave, it was mended, the medics came or the step is done: there is something else to do now.
    let job = offer(a, who, jobs, ways, &w.at, mode).filter(|j| j.id == w.job)?;
    w.done_s += dt;
    w.heard_in_s -= dt;
    if w.heard_in_s <= 0.0 {
        w.heard_in_s = HEARD_EVERY_S;
        // A gun's cabinet is by the door it keeps, and so is a switch.
        let way = match &w.at {
            Target::Door(way) | Target::Nest(way, _) | Target::Kept(way, _) => Some(way),
            Target::Gun(_) | Target::Scare(_) | Target::Gift(_) => a.now.as_ref().map(|n| &n.way),
            Target::Hurt(_) | Target::Cable(_) | Target::Copy(_) | Target::Patch(_) | Target::Wet(_) | Target::Bottle(_) | Target::Flames(_) => None,
        };
        a.sounds.extend(way.and_then(|w| ways.get(w)).and_then(&at).map(|at| (Sound::Work(job.sound), at)));
    }
    Some(job)
}

/// What `who` is at goes on, `dt` seconds of it, for as long as the server that decides says so: it is done
/// when that says it is.
pub(crate) fn play(a: &mut Attacks, who: Who, ways: &Ways, at: impl Fn(&Way) -> Option<Vec3>, mode: Fighting, data: &DataStore, dt: f32) {
    let (Some(jobs), Some(mut w)) = (data.get::<Jobs>(KEY), a.part_mut(who).work.take()) else { return };
    if let Some(job) = go_on(a, who, &mut w, jobs, ways, at, mode, dt) {
        w.done_s = w.done_s.min(job.work_s);
        a.part_mut(who).work = Some(w);
    }
}

/// A step of all the work under way, `dt` seconds of it.
pub(crate) fn step(a: &mut Attacks, ways: &Ways, at: impl Fn(&Way) -> Option<Vec3>, mode: Fighting, data: &DataStore, dt: f32) {
    let all: Vec<Who> = a.at_work().map(|(who, _)| who).collect();
    for who in all {
        work(a, who, ways, &at, mode, data, dt);
    }
}

fn work(a: &mut Attacks, who: Who, ways: &Ways, at: impl Fn(&Way) -> Option<Vec3>, mode: Fighting, data: &DataStore, dt: f32) {
    let (Some(jobs), Some(mut w)) = (data.get::<Jobs>(KEY), a.part_mut(who).work.take()) else { return };
    let Some(job) = go_on(a, who, &mut w, jobs, ways, at, mode, dt) else { return };
    if w.done_s < job.work_s {
        a.part_mut(who).work = Some(w);
        return;
    }

    log::info!("Attack job {}: done at {:?}", job.id, w.at);
    let acting = match &w.at {
        Target::Hurt(name) => a.hurt.iter().any(|h| h.name == *name && h.acting),
        // What is put out in a drill stays the person's own.
        Target::Gift(_) | Target::Cable(_) | Target::Copy(_) | Target::Patch(_) | Target::Wet(_) | Target::Bottle(_) | Target::Flames(_) => a.now.as_ref().is_some_and(|n| n.drill),
        _ => false,
    };
    let last = match (&job.does, &w.at) {
        (Does::Mend(_), _) => jobs.mending(mode).last().is_some_and(|j| j.id == job.id),
        (Does::Clean(_), _) => jobs.cleaning(mode).last().is_some_and(|j| j.id == job.id),
        (Does::Wipe(_), _) => jobs.wiping(mode).last().is_some_and(|j| j.id == job.id),
        (Does::Douse(_), _) => jobs.dousing(mode).last().is_some_and(|j| j.id == job.id),
        (Does::Treat(..), Target::Hurt(name)) => a.hurt.iter().find(|h| h.name == *name).is_some_and(|h| jobs.treating(&h.hurt, mode).last().is_some_and(|j| j.id == job.id)),
        _ => false,
    };
    // The cable goes back before the cabinet is clean, or it is wiped away where it is still damp enough for it: both have to be done again.
    let too_soon = match job.does {
        Does::Plug => !a.now.as_ref().and_then(|n| n.controls.as_ref()).is_some_and(|it| it.clean(jobs, mode)),
        Does::Wipe(_) => last && a.now.as_ref().is_some_and(attack_growth::thrives),
        _ => false,
    };
    if !too_soon {
        a.news.push((Some(who), News::Did { job: job.id.clone(), at: w.at.clone(), last, acting }));
    }
    match (&job.does, &w.at) {
        (Does::Brace { adds, most }, Target::Door(way)) => {
            if let Some(now) = a.now.as_mut().filter(|n| n.way == *way) {
                now.braced = (now.braced + adds).min(adds * *most as f32);
                *a.part_mut(who).did.entry(job.id.clone()).or_default() += 1;
            }
            // On with the next one, while there is room for it.
            if offer(a, who, jobs, ways, &w.at, mode).is_some_and(|j| j.id == job.id) {
                a.part_mut(who).work = Some(Work { done_s: 0.0, ..w });
            }
        }
        (Does::Mend(_), Target::Door(way)) => {
            if last {
                a.broken.retain(|b| b.way != *way);
            } else if let Some(b) = a.broken.iter_mut().find(|b| b.way == *way) {
                b.steps += 1;
            }
        }
        (Does::Clean(_), Target::Nest(way, spot)) => {
            if last {
                a.cleaned(way, *spot);
            } else if let Some(n) = a.nests.iter_mut().find(|n| n.way == *way && n.spot == *spot) {
                n.steps += 1;
            }
        }
        (Does::LetIn, Target::Kept(_, i)) => {
            if let Some(now) = a.now.as_mut() {
                now.open.insert(*i, OPEN_S);
            }
        }
        (Does::Treat(..), Target::Hurt(name)) => {
            let Some(h) = a.hurt.iter_mut().find(|h| h.name == *name) else { return };
            if last {
                h.well_s = Some(RESTS_S);
                if a.now.is_some() {
                    *a.part_mut(who).did.entry(TREATED.to_string()).or_default() += 1;
                }
            } else {
                h.steps += 1;
            }
        }
        (Does::SwitchOn | Does::Load | Does::Clear, Target::Gun(id)) => {
            let gun = data.get::<attack_guns::Guns>(attack_guns::KEY).and_then(|g| g.get(id));
            let (Some(now), Some(gun)) = (a.now.as_mut(), gun) else { return };
            match (now.guns.get_mut(id), &job.does) {
                (Some(g), Does::Load) => g.load(gun),
                (Some(g), _) if jobs.at_a_gun(Does::Clear).last().is_some_and(|j| j.id != job.id) => {
                    g.steps += 1;
                    return;
                }
                (Some(g), _) => g.clear(),
                (None, _) => {
                    now.guns.insert(id.clone(), attack_guns::switched_on(gun));
                }
            }
            *a.part_mut(who).did.entry(job.id.clone()).or_default() += 1;
        }
        (Does::Unplug | Does::Restart(_) | Does::Plug, Target::Cable(id) | Target::Copy(id)) => {
            let (Some(now), Some(c)) = (a.now.as_mut(), data.get::<Cabinets>(attack_controls::KEY).and_then(|all| all.get(id))) else { return };
            let inside_s = data.get::<Schedule>(SCHEDULE_KEY).and_then(|s| s.attacks.iter().find(|r| r.id == now.row)).map_or(0.0, |r| r.inside_s);
            match &job.does {
                Does::Unplug => attack_controls::pull(now, c, inside_s, false),
                Does::Restart(_) => attack_controls::restarted(now, c, job),
                _ => attack_controls::plug(now, !too_soon, inside_s),
            }
            if too_soon {
                a.news.push((None, News::BackIn(c.way.clone())));
            } else {
                *a.part_mut(who).did.entry(job.id.clone()).or_default() += 1;
            }
        }
        (Does::StopWater, _) => {
            let Some(g) = a.now.as_mut().and_then(|n| n.growth.as_mut()) else { return };
            g.wet = false;
            *a.part_mut(who).did.entry(job.id.clone()).or_default() += 1;
        }
        (Does::Dress | Does::Wipe(_), Target::Patch(id)) => {
            let Some(now) = a.now.as_mut() else { return };
            let Some((g, at)) = now.growth.as_mut().and_then(|g| g.patch(*id).map(|p| p.at).map(|at| (g, at))) else { return };
            let mut on = Some(w.at.clone());
            if job.does == Does::Dress {
                a.part_mut(who).dressed = true;
            } else if last {
                on = attack_growth::next_to(g, *id, at, NEXT_PATCH_M).map(Target::Patch);
                attack_growth::wiped(now, *id);
                if !too_soon {
                    *a.part_mut(who).did.entry(job.id.clone()).or_default() += 1;
                }
            } else {
                g.patches.iter_mut().filter(|p| p.id == *id).for_each(|p| p.steps += 1);
            }
            // On with what comes next at it, or with the next one beside it.
            if let Some(at) = on {
                start(a, who, jobs, ways, &at, mode);
            }
        }
        (Does::TakeBottle, _) => a.part_mut(who).fire.bottle = true,
        (Does::Douse(_), Target::Flames(_)) => {
            let Some(f) = a.now.as_mut().and_then(|n| n.fire.as_mut()) else { return };
            if last {
                f.out = Some(By::Somebody);
                a.news.push((None, News::Doused(By::Somebody)));
                *a.part_mut(who).did.entry(job.id.clone()).or_default() += 1;
            } else {
                f.steps += 1;
                // On with the next step of it.
                start(a, who, jobs, ways, &w.at, mode);
            }
        }
        (Does::Scare(id), _) => {
            let (Some(now), Some(all)) = (a.now.as_mut(), data.get::<Scares>(attack_scares::KEY)) else { return };
            // Somebody at another switch was a moment sooner.
            if now.scares.free(id) {
                now.scares.on = Some((id.clone(), all.runs_s(id)));
                *a.part_mut(who).did.entry(job.id.clone()).or_default() += 1;
            }
        }
        (Does::Give(id), _) => {
            let Some(now) = a.now.as_mut() else { return };
            *now.gifts.entry(id.clone()).or_default() += 1;
            let p = a.part_mut(who);
            *p.did.entry(job.id.clone()).or_default() += 1;
            *p.put.entry(id.clone()).or_default() += 1;
            // On with the next one, while there are more of them.
            if offer(a, who, jobs, ways, &w.at, mode).is_some_and(|j| j.id == job.id) {
                a.part_mut(who).work = Some(Work { done_s: 0.0, ..w });
            }
        }
        _ => {}
    }
}

/// The count of people treated, among what somebody did about an attack (`Part::did`).
const TREATED: &str = "treated";

/// An attack is over: thank the person at this computer for what they did about it, `did` jobs and `stopped`
/// attackers, and pay them (a drill pays nobody). Somebody who did nothing hears nothing of it.
pub(crate) fn thank(did: &BTreeMap<String, u32>, stopped: u32, drill: bool, world: &mut hecs::World, data: &DataStore) {
    let Some(jobs) = data.get::<Jobs>(KEY) else { return };
    let mut said: Vec<String> = jobs.jobs.iter().filter(|j| !j.did.is_empty()).filter_map(|j| Some(words::t_dyn(&j.did).replace("{{n}}", &did.get(&j.id)?.to_string()))).collect();
    if let Some(n) = did.get(TREATED) {
        said.push(words::tf("attack.did_treated", &[("n", n)]));
    }
    if stopped > 0 {
        said.push(words::tf("attack.did_stopped", &[("n", &stopped)]));
    }
    if said.is_empty() {
        return;
    }
    if drill {
        notices::world(data, words::tf("attack.drill_thanks", &[("did", &words::list_and(&said))]));
        return;
    }
    pay(world, jobs.helped_pays);
    notices::world(data, words::tf("attack.thanks", &[("did", &words::list_and(&said)), ("credits", &jobs.helped_pays)]));
}

pub(crate) fn pay(world: &mut hecs::World, credits: i64) {
    for (w, _) in world.query_mut::<(&mut Wallet, &Controllable)>() {
        w.credits += credits;
    }
}
