//! WHAT THE SHIP HAS TO DRIVE THEM OFF WITH (alien invasions rung 6c, 2026-12-23; docs/design/alien-invasions.md, section
//! 10): a horn, a floodlight and a spray of water over a way in, each with its switch on the wall inside. Which there are,
//! where they hang and how far they reach are data: `data/attacks/scares.ron`.
//!
//! WHAT ALWAYS HOLDS
//!   - They share one supply, so one of them runs at a time. It runs for a while, and then that one has to rest.
//!   - It is a machine of the ship's (`machine`, a row of data/machines/ship.ron). Without power it does nothing, and its
//!     time stands still.
//!   - It drives off only a kind that dreads it (`Sheet::dreads`), and only those with no wall between: they go back to where
//!     they came from, and come again when it stops. After a few times they have had enough and leave.
//!   - A kind that follows it (`Sheet::follows`) does the opposite: it goes to where the thing is turned to and lies down there for
//!     as long as it is on, and leaves the door alone.
//!   - It hurts nobody. In a drill, whoever plays a kind minds what that kind does.
//!
//! `attacks::AttackSystem` calls `step` each step of an attack; a person switches one on through `attack_jobs`
//! (`Does::Scare`).

use std::collections::BTreeMap;

use glam::{Vec2, Vec3};
use humanity_core::ecs::components::AIBehavior;
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::ai::CreatureGround;
use crate::attack_guns::power;
use crate::attacks::{Attack, Body, BodyIs, Stage};
use crate::species::Sheet;

/// data/attacks/scares.ron and its key in the data store.
pub const FILE: &str = "attacks/scares.ron";
pub const KEY: &str = "attack_scares";

/// data/attacks/scares.ron; its own words say what each number is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scares {
    pub runs_s: f32,
    pub rests_s: f32,
    pub enough: u32,
    pub scares: Vec<Scare>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scare {
    pub id: String,
    pub name: String,
    pub machine: String,
    pub way: String,
    #[serde(default)]
    pub inside: bool,
    pub at: (f32, f32, f32),
    pub switch: (f32, f32),
    pub stand: (f32, f32),
    pub reach_m: f32,
    #[serde(default)]
    pub drowns_steps: bool,
    pub toward: (f32, f32, f32),
    pub sound: String,
    pub every_s: f32,
    #[serde(default)]
    pub light: Option<String>,
    #[serde(default)]
    pub water: Option<String>,
    pub rests_w: f32,
    pub works_w: f32,
    #[serde(default)]
    pub damp: f32,
    /// How long this one runs and rests, where that is not as long as the others.
    #[serde(default)]
    pub runs_s: Option<f32>,
    #[serde(default)]
    pub rests_s: Option<f32>,
}

impl Scares {
    /// They from their file's bytes. A number none could run with is refused with its row.
    pub fn from_ron(bytes: &[u8]) -> Result<Scares, String> {
        let all: Scares = crate::species::parse(bytes)?;
        let time = |v: f32| v.is_finite() && v > 0.0;
        if !(time(all.runs_s) && all.rests_s.is_finite() && all.rests_s >= 0.0 && all.enough > 0) {
            return Err(format!("runs_s, rests_s or enough is not a number to go by: {}, {}, {}", all.runs_s, all.rests_s, all.enough));
        }
        let own = |s: &Scare| s.damp.is_finite() && s.runs_s.is_none_or(time) && s.rests_s.is_none_or(|v| v.is_finite() && v >= 0.0);
        match all.scares.iter().find(|s| !(time(s.reach_m) && time(s.every_s) && s.rests_w >= 0.0 && s.works_w >= 0.0 && own(s))) {
            Some(s) => Err(format!("{} has a number that is not one: {s:?}", s.id)),
            None => Ok(all),
        }
    }

    /// Those against the attack `now` where it is: over the way it comes by or, once that is theirs, in the section behind it.
    pub fn over<'a>(&'a self, now: &'a Attack) -> impl Iterator<Item = &'a Scare> {
        self.scares.iter().filter(move |s| s.is_over(now))
    }

    /// How long `id` runs once it is on, and how long it rests after that.
    pub fn runs_s(&self, id: &str) -> f32 {
        self.scares.iter().find(|s| s.id == id).and_then(|s| s.runs_s).unwrap_or(self.runs_s)
    }

    fn rests_s(&self, id: &str) -> f32 {
        self.scares.iter().find(|s| s.id == id).and_then(|s| s.rests_s).unwrap_or(self.rests_s)
    }

    /// And of those the one called `id`.
    pub fn here<'a>(&'a self, now: &Attack, id: &str) -> Option<&'a Scare> {
        self.scares.iter().find(|s| s.id == id && s.is_over(now))
    }
}

impl Scare {
    fn is_over(&self, now: &Attack) -> bool {
        // One that dries the air drives nobody off: it is only for what grows.
        self.way == now.way && self.inside == now.lost && (self.damp >= 0.0 || now.growth.is_some())
    }
}

/// How they stand in the attack under way.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScaresNow {
    /// The one that is on, and for how many seconds more.
    pub on: Option<(String, f32)>,
    pub powered: bool,
    /// Those that rest, and for how many seconds more.
    pub rest: BTreeMap<String, f32>,
    /// Has the one that is on driven any of them off? And how many times has that happened?
    pub drove: bool,
    pub driven: u32,
}

impl ScaresNow {
    /// The one that is on and has power.
    pub fn runs(&self) -> Option<&str> {
        self.on.as_ref().filter(|_| self.powered).map(|(id, _)| id.as_str())
    }

    /// Can `id` be switched on now?
    pub fn free(&self, id: &str) -> bool {
        self.on.is_none() && !self.rest.contains_key(id)
    }

    /// Its clocks run on by `dt`. The one that has just stopped, if one has.
    pub fn run_on(&mut self, all: &Scares, dt: f32) -> Option<String> {
        self.rest.retain(|_, left_s| {
            *left_s -= dt;
            *left_s > 0.0
        });
        let powered = self.powered;
        let (id, left_s) = self.on.as_mut()?;
        if powered {
            *left_s -= dt;
        }
        if *left_s > 0.0 {
            return None;
        }
        let id = std::mem::take(id);
        self.rest.insert(id.clone(), all.rests_s(&id));
        (self.on, self.powered, self.drove) = (None, false, false);
        Some(id)
    }
}

/// One step of what runs over the way `now` comes by, and of whom it keeps off. `place` turns a point (x, up, z) of the way's
/// place into the home's metres.
pub(crate) fn step(now: &mut Attack, all: &Scares, place: impl Fn((f32, f32, f32)) -> Option<Vec3>, world: &hecs::World, data: &DataStore, dt: f32) {
    if let Some(s) = now.scares.on.as_ref().and_then(|(id, _)| all.here(now, id)) {
        now.scares.powered = power(world, &s.machine, s.works_w);
    }
    let stopped = now.scares.run_on(all, dt);
    if let Some(s) = stopped.and_then(|id| all.here(now, &id)) {
        power(world, &s.machine, s.rests_w);
    }
    let on = now.scares.runs().and_then(|id| all.here(now, id)).filter(|_| now.stage != Stage::Retreat);
    let on = on.and_then(|s| Some((s, place(s.at)?)));
    let kind = now.kind.as_ref();
    let minds = |what: fn(&Sheet) -> Option<&String>| on.filter(|(s, _)| kind.and_then(what) == Some(&s.id));
    let (dreaded, followed) = (minds(|k| k.dreads.as_ref()), minds(|k| k.follows.as_ref()));
    if dreaded.is_none() {
        now.bodies.iter_mut().for_each(|b| b.off = false);
    }
    let ground = data.get::<CreatureGround>(CreatureGround::KEY);
    let reaches = |(s, at): (&Scare, Vec3), b: &Body| {
        let feet = Vec3::from_array(b.at);
        let near = Vec2::new(feet.x - at.x, feet.z - at.z).length() <= s.reach_m;
        // Under it, on the floor they stand on: what is asked is whether a wall is between.
        near && !ground.is_some_and(|g| g.between(Vec3::new(at.x, feet.y, at.z), feet))
    };
    for b in &mut now.bodies {
        let was = b.lured;
        b.lured = b.is == BodyIs::Here && !b.out && followed.is_some_and(|it| was || reaches(it, b));
        // Lying in the light is not lying at the door: it has to get there first.
        if let Some(mut ai) = b.entity.filter(|_| was && !b.lured).and_then(|e| world.get::<&mut AIBehavior>(e).ok()) {
            ai.state.clear();
        }
    }
    let Some((s, at)) = dreaded else { return };
    for b in now.bodies.iter_mut().filter(|b| b.is == BodyIs::Here && !b.out && !b.off) {
        b.off = reaches((s, at), b);
        if b.off && !now.scares.drove {
            now.scares.drove = true;
            now.scares.driven += 1;
            log::info!("Attack {}: driven off by the {}, for the time number {}", now.row, s.id, now.scares.driven);
        }
    }
}

/// Each of them draws no more than its standby again: nothing is under way.
pub(crate) fn rest(world: &hecs::World, data: &DataStore) {
    for s in data.get::<Scares>(KEY).iter().flat_map(|a| &a.scares) {
        power(world, &s.machine, s.rests_w);
    }
}
