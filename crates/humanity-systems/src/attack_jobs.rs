//! THE JOBS OF AN ATTACK (alien invasions rung 3a, 2026-12-22; docs/design/alien-invasions.md,
//! sections 3.5 and 10): what a person can do about one without striking a blow. Brace the door before
//! it gives; mend it once it has. Which jobs there are, how long each takes, what it does, teaches and
//! pays are data: `data/attacks/jobs.ron`.
//!
//! WHAT ALWAYS HOLDS
//!   - One press starts a job and it goes on by itself. Nobody has to hold a key down.
//!   - Whoever did anything about an attack is thanked and paid the same, for a job or for a blow
//!     (`thank`). Going home costs nothing and pays nothing.
//!   - A broken door is mended either way: the crew's own clock (`attacks::Broken`) goes on.
//!
//! The engine says where the person stands and that the key was pressed (src/engine/attack_jobs.rs, by
//! `start` and `stop`); `attacks::AttackSystem` calls `step` each step of the world.

use std::collections::BTreeMap;

use humanity_core::ecs::components::{Controllable, Wallet};
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::attacks::{Attack, Attacks, Sound, Stage, Way, Ways};
use crate::{notices, skills, words};

/// data/attacks/jobs.ron and its key in the data store.
pub const FILE: &str = "attacks/jobs.ron";
pub const KEY: &str = "attack_jobs";
/// Seconds between two sounds of the work.
const HEARD_EVERY_S: f32 = 1.1;

/// Settings > Gameplay > Fighting (data/gameplay/levels.json, `fighting`). So far it decides how a
/// broken door is mended.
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
    pub jobs: Vec<Job>,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Does {
    Brace { adds: f32, most: u32 },
    Mend(Fighting),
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
                Does::Mend(_) => 1.0,
            };
            if !(j.work_s.is_finite() && j.work_s > 0.0 && adds.is_finite() && adds > 0.0 && j.pays >= 0) {
                return Err(format!("the job {} has a number that is not one: {j:?}", j.id));
            }
        }
        for mode in [Fighting::Forgiving, Fighting::Realistic] {
            if all.mending(mode).next().is_none() {
                return Err(format!("no job mends a door in {mode:?}"));
            }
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
}

/// The work the person is at.
#[derive(Debug, Clone, PartialEq)]
pub struct Work {
    pub way: String,
    pub job: String,
    pub done_s: f32,
    /// Seconds until it is heard again.
    heard_in_s: f32,
}

/// What can be done at `way` now, if anything: brace its door while they are coming for it, or the
/// next step of mending it.
pub fn offer<'a>(a: &Attacks, jobs: &'a Jobs, way: &Way, mode: Fighting) -> Option<&'a Job> {
    if let Some(b) = a.broken.iter().find(|b| b.way == way.id) {
        // Past the last step only when the mode was changed half way: the last one is left then.
        let last = jobs.mending(mode).count().checked_sub(1)?;
        return jobs.mending(mode).nth((b.steps as usize).min(last));
    }
    let now = a.now.as_ref().filter(|n| n.way == way.id && !n.forced)?;
    if !matches!(now.stage, Stage::Warning | Stage::Approach | Stage::Breach) {
        return None;
    }
    // Room for half a brace at least, so one that is worn can be renewed and a sound one is not.
    jobs.jobs.iter().find(|j| matches!(j.does, Does::Brace { adds, most } if now.door + adds * 0.5 <= way.strength + adds * most as f32))
}

/// How many braces hold `way`'s door in the attack `now`, the last of them perhaps worn.
pub fn braces(now: &Attack, jobs: &Jobs, way: &Way) -> u32 {
    let adds = jobs.jobs.iter().find_map(|j| match j.does {
        Does::Brace { adds, .. } => Some(adds),
        Does::Mend(_) => None,
    });
    adds.map_or(0, |adds| ((now.door - way.strength) / adds).ceil().max(0.0) as u32)
}

/// The Use key at the door: start what can be done there. False when there is nothing.
pub fn start(a: &mut Attacks, jobs: &Jobs, way: &Way, mode: Fighting) -> bool {
    let Some(job) = offer(a, jobs, way, mode) else { return false };
    a.work = Some(Work { way: way.id.clone(), job: job.id.clone(), done_s: 0.0, heard_in_s: 0.0 });
    true
}

/// Pressed again, or stepped away.
pub fn stop(a: &mut Attacks) {
    a.work = None;
}

/// A step of the work under way, `dt` seconds of it.
pub(crate) fn step(a: &mut Attacks, ways: &Ways, at: impl Fn(&Way) -> Option<glam::Vec3>, mode: Fighting, world: &mut hecs::World, data: &DataStore, dt: f32) {
    let Some(mut w) = a.work.take() else { return };
    let (Some(jobs), Some(way)) = (data.get::<Jobs>(KEY), ways.get(&w.way)) else { return };
    // The door gave, it was mended, or the step is done: this is no longer what there is to do.
    let Some(job) = offer(a, jobs, way, mode).filter(|j| j.id == w.job) else { return };
    w.done_s += dt;
    w.heard_in_s -= dt;
    if w.heard_in_s <= 0.0 {
        w.heard_in_s = HEARD_EVERY_S;
        a.sounds.extend(at(way).map(|at| (Sound::Work(job.sound), at)));
    }
    if w.done_s < job.work_s {
        a.work = Some(w);
        return;
    }

    log::info!("Attack job {}: done at {}", job.id, way.id);
    skills::practice(data, &job.practice, None);
    match job.does {
        Does::Brace { adds, most } => {
            if let Some(now) = a.now.as_mut() {
                now.door = (now.door + adds).min(way.strength + adds * most as f32);
                *now.did.entry(job.id.clone()).or_default() += 1;
            }
            pay(world, job.pays);
            // On with the next one, while there is room for it.
            if offer(a, jobs, way, mode).is_some_and(|j| j.id == job.id) {
                a.work = Some(Work { done_s: 0.0, ..w });
            }
        }
        Does::Mend(_) => {
            let last = jobs.mending(mode).last().is_some_and(|j| j.id == job.id);
            if last {
                a.broken.retain(|b| b.way != way.id);
                notices::world(data, words::tf("attack.you_mended", &[("place", &words::t_dyn(&way.place)), ("credits", &job.pays)]));
            } else if let Some(b) = a.broken.iter_mut().find(|b| b.way == way.id) {
                b.steps += 1;
            }
            pay(world, job.pays);
        }
    }
}

/// An attack is over: thank the person for what they did about it, `did` jobs and `stopped`
/// attackers, and pay them. Somebody who did nothing hears nothing of it.
pub(crate) fn thank(did: &BTreeMap<String, u32>, stopped: usize, world: &mut hecs::World, data: &DataStore) {
    let Some(jobs) = data.get::<Jobs>(KEY) else { return };
    let mut said: Vec<String> = jobs.jobs.iter().filter(|j| !j.did.is_empty()).filter_map(|j| Some(words::t_dyn(&j.did).replace("{{n}}", &did.get(&j.id)?.to_string()))).collect();
    if stopped > 0 {
        said.push(words::tf("attack.did_stopped", &[("n", &stopped)]));
    }
    if said.is_empty() {
        return;
    }
    pay(world, jobs.helped_pays);
    notices::world(data, words::tf("attack.thanks", &[("did", &words::list_and(&said)), ("credits", &jobs.helped_pays)]));
}

fn pay(world: &mut hecs::World, credits: i64) {
    for (w, _) in world.query_mut::<(&mut Wallet, &Controllable)>() {
        w.credits += credits;
    }
}
