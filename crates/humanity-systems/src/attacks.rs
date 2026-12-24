//! AN ATTACK, FROM ITS WARNING TO ITS END (alien invasions rung 2, 2026-12-22;
//! docs/design/alien-invasions.md, sections 3, 5, 8 and 10): one small attack at one gate.
//!
//! Something is noticed (the warning), it comes out and crosses to a door (the approach), breaks it
//! (the breach), goes for what it wants if the door gives (inside), and leaves (the retreat). When it
//! comes, how strong, who and how long are data: `data/attacks/schedule.ron` and `ways_in.ron`.
//!
//! WHAT ALWAYS HOLDS
//!   - It always ends. Every step has a longest length, whatever anybody does.
//!   - Only in played time: every clock here counts the time the world moved on by, which is none
//!     while the game is closed or held. An attack under way is saved and goes on where it was.
//!   - Off gives none, and ends one under way at once.
//!   - A home is never a way in. Nothing here can name a door of one.
//!   - In a shared world the server runs them, with this same system, for everybody on it. The games there
//!     only show what it tells them (`Runs`, `attack_told`).
//!   - With nobody aboard, the crew deal with it. Nobody has to stay for an attack.
//!
//! What a person can do about one without fighting is `attack_jobs`.
//!
//! This system decides; the behaviour system (`ai`) walks the bodies, each sent on an `ai::Errand`;
//! the engine (src/engine/attacks.rs) shuts the doors, sounds the alarm, lights the lamp and says on
//! the screen what is happening.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use glam::{Vec2, Vec3};
use humanity_core::ecs::components::{AIBehavior, Controllable, Dead, Health, Name, Outfit, Transform};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_ship::door_panels::PanelPlacement;
use rand::RngExt;
use serde::{Deserialize, Serialize};

use crate::ai::{self, Errand};
use crate::attack_guns::{self, GunNow, Guns};
use crate::attack_jobs::{self, Fighting, Hurt, Hurts, Target, Work};
use crate::attack_news::{self, News};
use crate::attack_gifts::{self, Drawn, Gifts};
use crate::attack_growth::{self, Around, Growth, Growths};
use crate::drill_fire::{self, Fire, Fires, Mine, Site};
use crate::attack_held::{self, Nest, Section};
use crate::attack_notes;
use crate::attack_scares::{self, Scares, ScaresNow};
use crate::attack_told;
use crate::attack_controls::{self, Cabinets, Controls};
use crate::attack_watch::{self, Guard, Watch};
use crate::door_anim::ease_open;
use crate::harm::{self, Harm};
use crate::hit_feel::{self, Hit, What};
use crate::combat::damage::With;
use crate::livestock::{CreatureDef, CreatureRegistry};
use crate::species::{self, Met, Parts, Sheet};
use crate::{sim_seed, words};

/// data/attacks/schedule.ron and ways_in.ron, and their keys in the data store.
pub const SCHEDULE_FILE: &str = "attacks/schedule.ron";
pub const SCHEDULE_KEY: &str = "attack_schedule";
pub const WAYS_FILE: &str = "attacks/ways_in.ron";
pub const WAYS_KEY: &str = "attack_ways";
/// How things stand, `Mutex<Attacks>`.
pub const STATE_KEY: &str = "attacks";

/// How far apart the bodies come out, metres.
const APART_M: f32 = 0.9;
/// How near its errand's spot a body has to be to work there, metres. They stand round it, and round
/// each other.
const AT_SPOT_M: f32 = 1.0;
/// Seconds between two sounds of the door being struck, and of something moving in the warning.
pub(crate) const BLOW_EVERY_S: f32 = 0.9;
/// And one of those that eat it: that goes on without a stop.
const BITE_EVERY_S: f32 = 1.6;
pub(crate) const RATTLE_EVERY_S: f32 = 5.0;
/// When no attack can start (no row fits this ship), look again after this long, seconds played.
const LOOK_AGAIN_S: f64 = 3600.0;

/// Settings > Gameplay > Attacks (data/gameplay/levels.json, `attacks`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Off,
    /// Only the drill of one, when it is its turn (`Practice::Attack`).
    Drills,
    #[default]
    Few,
    Normal,
}

impl Level {
    pub fn from_level(id: &str) -> Option<Level> {
        match id {
            "off" => Some(Level::Off),
            "drills" => Some(Level::Drills),
            "few" => Some(Level::Few),
            "normal" => Some(Level::Normal),
            _ => None,
        }
    }
}

/// Settings > Gameplay > Drills: how often the ship holds one by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Drills {
    #[default]
    Off,
    NowAndThen,
    Often,
}

impl Drills {
    pub fn from_level(id: &str) -> Option<Drills> {
        match id {
            "off" => Some(Drills::Off),
            "now_and_then" => Some(Drills::NowAndThen),
            "often" => Some(Drills::Often),
            _ => None,
        }
    }
}

/// What the ship practises (docs/design/drills.md). They take turns: next is the one held least often, and of those the first here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Practice {
    /// A fire is pretended (`drill_fire`).
    Fire,
    /// Crew play the attackers. None where Attacks are off.
    Attack,
}

impl Practice {
    pub const ALL: [Practice; 2] = [Practice::Fire, Practice::Attack];

    /// Its id, as an admin action and the rigs name it.
    pub fn id(self) -> &'static str {
        match self {
            Practice::Fire => "fire",
            Practice::Attack => "attack",
        }
    }

    pub fn from_id(id: &str) -> Option<Practice> {
        Practice::ALL.into_iter().find(|p| p.id() == id)
    }
}

// ── The data ────────────────────────────────────────────────────────────

/// data/attacks/schedule.ron; its own words say what each number is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    pub first_after_h: f64,
    /// How many people have to be on a server before one can come there. None ever comes by itself at 0.
    pub enough_on: usize,
    pub drill: Drill,
    pub peaceful: Rest,
    pub levels: BTreeMap<Level, HowOften>,
    pub attacks: Vec<Row>,
}

/// When the ship holds a drill, and what is a drill's own; the rest of it is a row of the attacks.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drill {
    pub first_after_h: f64,
    pub every_h: (f64, f64),
    pub often_h: (f64, f64),
    pub share: f32,
    pub warning_s: f32,
    pub out_s: f32,
}

impl Drill {
    /// The hours from one to the next with the setting on `how`. None: the ship holds none by itself.
    fn every(&self, how: Drills) -> Option<(f64, f64)> {
        match how {
            Drills::Off => None,
            Drills::NowAndThen => Some(self.every_h),
            Drills::Often => Some(self.often_h),
        }
    }
}

/// Whoever has taken as many blows in Peaceful as would have killed them rests: how long, and how long it takes until
/// as many are forgotten, seconds.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rest {
    pub out_s: f32,
    pub forgotten_s: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HowOften {
    pub share: f32,
    pub every_h: (f64, f64),
}

/// One attack that can come.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub id: String,
    pub comes: Comes,
    pub way: String,
    pub weight: f32,
    #[serde(default)]
    pub most: u32,
    pub sign: String,
    #[serde(default)]
    pub wants: String,
    pub warning_s: f32,
    #[serde(default)]
    pub approach_s: f32,
    #[serde(default)]
    pub breach_s: f32,
    pub inside_s: f32,
    #[serde(default)]
    pub take_s: f32,
    #[serde(default)]
    pub retreat_s: f32,
    #[serde(default)]
    pub notice_m: f32,
    /// Something in this cabinet of data/attacks/cabinets.ron opens the door for them (`attack_controls`).
    #[serde(default)]
    pub opened_by: Option<String>,
}

/// Who comes.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Comes {
    /// Always the same kind: an id in data/creatures.csv.
    Kind(String),
    /// Each time another species of this family (species.rs).
    Family(String),
    /// Nobody: something gets into the controls of a part of the ship, at this cabinet of data/attacks/cabinets.ron (`attack_controls`).
    Controls(String),
    /// Nobody: something grows, where this row of data/attacks/growths.ron says (`attack_growth`), each time another species.
    Growth(String),
    /// Nobody, and it is never real: a fire is pretended, where this row of data/drills/fires.ron says (`drill_fire`).
    Fire(String),
}

impl Comes {
    /// Which of the drills one of these is.
    fn practice(&self) -> Practice {
        if matches!(self, Comes::Fire(_)) { Practice::Fire } else { Practice::Attack }
    }
}

/// data/attacks/ways_in.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ways {
    pub ways: Vec<Way>,
}

/// One place they try to get in. Points are (x, z) in the place's own metres.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Way {
    pub id: String,
    pub zone: String,
    pub place: String,
    pub door: (f32, f32),
    #[serde(default)]
    pub also_shut: Vec<(f32, f32)>,
    pub outside: (f32, f32),
    pub inside: (f32, f32),
    pub from: (f32, f32),
    pub goal: (f32, f32),
    pub strength: f32,
    pub mend_min: f32,
    /// Where the crew hurt there are taken: the seats they sit on, and words for the place.
    #[serde(default)]
    pub seats: Vec<(f32, f32)>,
    #[serde(default)]
    pub hurt_place: String,
    /// What is behind it, where a kind that stays can take that (`attack_held`).
    #[serde(default)]
    pub section: Option<Section>,
    /// The crew who stand behind it (`attack_watch`).
    #[serde(default)]
    pub watch: Option<Watch>,
}

impl Schedule {
    /// The schedule from its file's bytes. A number an attack could not be run with (a length that
    /// never ends, a share below nothing) is refused with the row that has it.
    pub fn from_ron(bytes: &[u8]) -> Result<Schedule, String> {
        let s: Schedule = species::parse(bytes)?;
        let time = |v: f32| v.is_finite() && v >= 0.0;
        if !(s.first_after_h.is_finite() && s.first_after_h >= 0.0) {
            return Err(format!("first_after_h is {}", s.first_after_h));
        }
        let d = &s.drill;
        let hours = |every: (f64, f64)| every.0 > 0.0 && every.1 >= every.0 && every.1.is_finite();
        let share = |v: f32| v.is_finite() && v > 0.0;
        if !(d.first_after_h.is_finite() && d.first_after_h >= 0.0 && hours(d.every_h) && hours(d.often_h) && share(d.share) && time(d.warning_s) && time(d.out_s)) {
            return Err(format!("drill: {d:?}"));
        }
        if !(time(s.peaceful.out_s) && time(s.peaceful.forgotten_s) && s.peaceful.forgotten_s > 0.0) {
            return Err(format!("peaceful: {:?}", s.peaceful));
        }
        for level in [Level::Few, Level::Normal] {
            let l = s.levels.get(&level).ok_or_else(|| format!("levels has no {level:?}"))?;
            if !(share(l.share) && hours(l.every_h)) {
                return Err(format!("levels {level:?}: {l:?}"));
            }
        }
        for r in &s.attacks {
            let lengths = [r.warning_s, r.approach_s, r.breach_s, r.inside_s, r.take_s, r.retreat_s, r.notice_m, r.weight];
            // Only one with nobody in it can leave out what the others do on the way in and out.
            let nobody = matches!(r.comes, Comes::Controls(_) | Comes::Growth(_) | Comes::Fire(_));
            if !lengths.iter().all(|v| time(*v)) || !nobody && (r.most == 0 || r.approach_s <= 0.0 || r.breach_s <= 0.0 || r.retreat_s <= 0.0) {
                return Err(format!("the attack {} has a number that is not one: {r:?}", r.id));
            }
        }
        Ok(s)
    }
}

impl Ways {
    pub fn from_ron(bytes: &[u8]) -> Result<Ways, String> {
        let w: Ways = species::parse(bytes)?;
        for way in &w.ways {
            if !(way.strength.is_finite() && way.strength > 0.0 && way.mend_min.is_finite() && way.mend_min >= 0.0) || way.section.as_ref().is_some_and(Section::wrong) || way.watch.as_ref().is_some_and(Watch::wrong) {
                return Err(format!("the way in {} has a number that is not one: {way:?}", way.id));
            }
        }
        Ok(w)
    }

    pub fn get(&self, id: &str) -> Option<&Way> {
        self.ways.iter().find(|w| w.id == id)
    }
}

// ── How things stand ────────────────────────────────────────────────────

/// A person, as the computer that runs the attacks knows them: [`ME`] in your own world, and in what your own
/// game keeps of a server's; on a server, the number of their body in its world.
pub type Who = u64;
pub const ME: Who = 0;

/// Whose attacks these are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Runs {
    /// This game's own, for one person.
    #[default]
    Alone,
    /// A server's, for everybody on it.
    ForAll,
    /// A server's, which tells this game how they stand (`attack_told`). It decides nothing about them.
    Told,
}

/// Where attacks can happen now, put in the data store before each step: by the engine in a person's own
/// game, by the relay on a server.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AttackGround {
    pub runs: Runs,
    pub level: Level,
    /// Settings > Gameplay > Drills. And is the person dead or badly hurt now, so that the ship waits with the next one? A server does not
    /// know the second.
    pub drills: Drills,
    pub unwell: bool,
    /// Settings > Gameplay > Fighting.
    pub fighting: Fighting,
    /// Everybody aboard the ship, and where their feet are, in the metres `places` are in.
    pub people: Vec<(Who, Vec3)>,
    /// Where each place named by a way in stands: its body's origin, in the home's metres in a game and in
    /// the ship's on a server.
    pub places: BTreeMap<String, Vec3>,
}

impl AttackGround {
    pub const KEY: &'static str = "attack_ground";

    /// Is this one of the drills there are here? One of an attack only where Attacks are not off.
    pub fn may(&self, practice: Practice) -> bool {
        practice != Practice::Attack || self.level != Level::Off
    }

    /// The point `p` of `way`'s place, on its floor.
    pub fn at(&self, way: &Way, p: (f32, f32)) -> Option<Vec3> {
        self.places.get(&way.zone).map(|o| *o + Vec3::new(p.0, 0.0, p.1))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Warning,
    Approach,
    Breach,
    Inside,
    /// The section behind the door is theirs (`attack_held`).
    Held,
    Retreat,
}

/// How an attack ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The door held.
    Held,
    /// They got in and took nothing.
    Stopped,
    /// They got in and had what they came for.
    Took,
    /// They kept the section behind the door, and it was taken back.
    TakenBack,
    /// The person was off the ship; the crew dealt with it.
    Crew,
    /// What was in the controls of a part of the ship is out of them, or what grew there is gone; or the crew saw to it.
    Cleared,
    CrewCleared,
}

/// Every attack so far, the one under way, and what is broken. Saved with the world.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Attacks {
    /// Seconds played in this world.
    pub played_s: f64,
    /// Seconds to play until the next one; None until it is drawn, and while the setting is Off.
    pub next_in_s: Option<f64>,
    /// How many there have been, and how the last one ended.
    pub fought: u32,
    pub last: Option<Outcome>,
    /// Seconds to play until the next drill, while they are on; and how many of each there have been.
    pub next_drill_in_s: Option<f64>,
    pub drills: BTreeMap<Practice, u32>,
    pub now: Option<Attack>,
    /// The kinds that were here, the newest last, with what is known of each (`attack_notes`). A new one is not like the last few.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub met: Vec<Met>,
    /// Everybody's own part in it.
    pub people: BTreeMap<Who, Part>,
    pub broken: Vec<Broken>,
    /// What they built, until it has been cleaned away (`attack_held`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub nests: Vec<Nest>,
    /// The crew who stand watch behind the ways in (`attack_watch`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub watch: Vec<Guard>,
    /// The crew who were hurt, until they are well.
    pub hurt: Vec<Hurt>,
    /// Are these a server's, by its last word? Then how many are about, and where somebody is at work there.
    #[serde(skip)]
    pub told: bool,
    #[serde(skip)]
    pub about: u32,
    #[serde(skip)]
    pub busy: Vec<Target>,
    /// What happened in this step, and for whom: None is everybody.
    #[serde(skip)]
    pub news: Vec<(Option<Who>, News)>,
    /// Blows the server says landed on the person at this computer: whose, by its place among the bodies, and the
    /// share of a whole person's health.
    #[serde(skip)]
    pub blows: Vec<(usize, f32)>,
    /// And theirs, to be asked of the server: whom, and with what.
    #[serde(skip)]
    pub strikes: Vec<(usize, Option<With>)>,
    /// And whom of the other people there they struck, by the server's number.
    #[serde(skip)]
    pub at_people: Vec<(Who, Option<With>)>,
    /// The rounds of a gun aimed by hand that hit one of ours, for whoever runs the attack to tell.
    #[serde(skip)]
    pub on_ours: Vec<crate::people_blows::Blow>,
    /// Asked for from the Cheats page or by a rig. And which row of the schedule, when only that one is to come.
    #[serde(skip)]
    pub ask: Option<Ask>,
    #[serde(skip)]
    pub only: Option<String>,
    /// What was heard since the engine last took them, and where.
    #[serde(skip)]
    pub sounds: Vec<(Sound, Vec3)>,
}

/// One person's own part in it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    /// Seconds they are still marked out of a drill, or rest in Peaceful.
    pub out_s: f32,
    /// The blows they have taken in Peaceful, as a share of what would have killed them.
    #[serde(skip)]
    pub taken: f32,
    /// The jobs they have done about the one under way, and how many times each (`attack_jobs`).
    pub did: BTreeMap<String, u32>,
    /// How many of each thing they have put out for the ones under way (`attack_gifts`), and which of their own things
    /// those were, each with its age: only their own game knows that.
    pub put: BTreeMap<String, u32>,
    pub gave: BTreeMap<String, Vec<(String, f64)>>,
    /// Have they put on what is worn against what grows (`attack_growth`)?
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub dressed: bool,
    /// How they stand in a fire drill (`drill_fire`).
    #[serde(skip_serializing_if = "Mine::is_none")]
    pub fire: Mine,
    /// What they are at, if they are at one of its jobs. Not saved: they start it again.
    #[serde(skip)]
    pub work: Option<Work>,
}

/// Somebody who has had no part in it yet.
static NO_PART: Part = Part { out_s: 0.0, taken: 0.0, did: BTreeMap::new(), put: BTreeMap::new(), gave: BTreeMap::new(), dressed: false, fire: Mine::NONE, work: None };

/// The attack under way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attack {
    pub row: String,
    pub way: String,
    /// Practice, with crew as the attackers: it harms nobody, and leaves everything as it was.
    #[serde(default)]
    pub drill: bool,
    pub stage: Stage,
    /// Seconds this step can still last.
    pub left_s: f32,
    /// How long they have been out, seconds: what a machine runs on is empty after a while (`Sheet::charge`).
    #[serde(default)]
    pub out_s: f32,
    /// How many come, settled when the warning starts.
    pub count: u32,
    /// The species they are, when it is one made from parts. A server leaves it out of a word that only says
    /// how the numbers stand (`attack_told`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Sheet>,
    /// What the door still stands, and what the braces across it do: they take the blows first.
    pub door: f32,
    #[serde(default)]
    pub braced: f32,
    /// Has it been forced?
    pub forced: bool,
    /// Did they get the section behind it? Then it is theirs until this attack is over: how long they have been at their
    /// nests, seconds, and which of its doors somebody has open, by their places in the list, each for how many seconds more.
    #[serde(default)]
    pub lost: bool,
    #[serde(default)]
    pub nest_s: f32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub open: BTreeMap<usize, f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bodies: Vec<Body>,
    /// The guard guns that are switched on, by their ids, and where each points.
    #[serde(default)]
    pub guns: BTreeMap<String, GunNow>,
    /// What there is over the door to drive them off with.
    #[serde(default)]
    pub scares: ScaresNow,
    /// Did they walk in by a door that was opened for them? It stays open until they are gone, and is not broken.
    #[serde(default)]
    pub let_in: bool,
    /// How the cabinet stands that something got into, in an attack that has nobody in it or that it opens the door for (`attack_controls`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controls: Option<Controls>,
    /// How it stands that something grows, in an attack that has nobody in it (`attack_growth`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub growth: Option<Growth>,
    /// How it stands that a fire is pretended, in a drill (`drill_fire`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fire: Option<Fire>,
    /// What lies on the marks for them, by its id in data/attacks/gifts.ron.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub gifts: BTreeMap<String, u32>,
    /// What is known of their kind: the lists whose part of theirs somebody has seen (`attack_notes`).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub known: BTreeSet<String>,
}

/// One attacker of it. The first of them leads, where their kind is led.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Body {
    pub is: BodyIs,
    /// Its feet, in the home's metres, and its health.
    pub at: [f32; 3],
    pub health: f32,
    /// What its health was when it came.
    pub whole: f32,
    /// Seconds it has spent with what it came for.
    pub took_s: f32,
    /// Marked out of a drill, or had enough in Peaceful, and walking back.
    #[serde(default)]
    pub out: bool,
    /// Kept off by what it dreads, for as long as that is on.
    #[serde(default)]
    pub off: bool,
    /// Drawn away from the door by what it follows, for as long as that is on.
    #[serde(skip)]
    pub lured: bool,
    /// What it has to do with what was put out for it.
    #[serde(default)]
    pub drawn: Drawn,
    /// Everybody who struck it, the last one last, and whether one of the watch did.
    #[serde(skip)]
    pub by: Vec<Who>,
    #[serde(skip)]
    pub crew: bool,
    #[serde(skip)]
    pub entity: Option<hecs::Entity>,
}

impl Body {
    pub fn new(is: BodyIs) -> Body {
        Body { is, at: [0.0; 3], health: 1.0, whole: 1.0, took_s: 0.0, out: false, off: false, lured: false, drawn: Drawn::Not, by: Vec::new(), crew: false, entity: None }
    }

    /// `who` struck it. The one who struck it last is the one who brings it down.
    pub(crate) fn struck_by(&mut self, who: Who) {
        self.by.retain(|w| *w != who);
        self.by.push(who);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyIs {
    Here,
    Down,
    Gone,
}

/// A door that was forced, until the crew have mended it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Broken {
    pub way: String,
    pub mended_in_s: f64,
    /// How many of the steps of mending it a person has done.
    #[serde(default)]
    pub steps: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Start one now, whatever the clock says (never while the setting is Off; a drill where there are
    /// only drills).
    Start,
    /// Hold a drill now: this one, or the one whose turn it is.
    Drill(Option<Practice>),
    /// End this step of it as if its time were up; at the door, as if it had given.
    Next,
    /// End it, with nothing broken.
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    Alarm,
    Rattle,
    Out,
    AllClear,
    /// A guard gun fires a round.
    Shot,
    /// Somebody at a job.
    Work(attack_jobs::Heard),
}

/// What the alarm or an attack does to a door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorHold {
    /// Shut, and held shut.
    Shut,
    /// Shut, and being struck.
    Struck,
    /// Forced along its track, and stuck open.
    Forced,
    /// Opened by somebody, for a moment.
    Open,
}

/// How near a way in's door point a door's middle has to be to be that door, metres.
const THE_DOOR_M: f32 = 0.6;
/// How far a struck door gives, as a share of its way open: about 3 cm of a goods door. Under 0.02,
/// where a door is taken to be opening.
const GIVE: f32 = 0.013;

/// Which of `doors` stands at `at`, by its place among them.
pub fn door_at<'a>(doors: impl Iterator<Item = &'a PanelPlacement>, at: Vec3) -> Option<usize> {
    doors
        .enumerate()
        .filter(|(_, p)| !p.is_window && (p.center.y - at.y).abs() < 1.0)
        .map(|(i, p)| (i, Vec2::new(p.center.x - at.x, p.center.z - at.z).length()))
        .filter(|(_, d)| *d < THE_DOOR_M)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// How far open a door that is held stands after this step, from `open`.
pub fn held_open(hold: DoorHold, open: f32, now_s: f32, dt: f32) -> f32 {
    match hold {
        DoorHold::Shut => ease_open(open, 0.0, dt),
        DoorHold::Forced | DoorHold::Open => ease_open(open, 1.0, dt),
        // It gives a little at each blow and springs back.
        DoorHold::Struck if open > GIVE => ease_open(open, 0.0, dt),
        DoorHold::Struck => GIVE * crate::det_math::sin(now_s * 9.0).max(0.0),
    }
}

impl Attacks {
    /// `who`'s own part in it.
    pub fn part(&self, who: Who) -> &Part {
        self.people.get(&who).unwrap_or(&NO_PART)
    }

    pub fn part_mut(&mut self, who: Who) -> &mut Part {
        self.people.entry(who).or_default()
    }

    /// Attacks are off now, or there are only drills of one: nothing of a real one is left. A fire drill has nothing to do with that.
    fn no_more(&mut self, level: Level) {
        if self.now.take_if(|n| n.fire.is_none()).is_some() {
            log::info!("Attack: ended, Attacks are {level:?}");
            self.people.clear();
        }
        self.broken.clear();
        self.nests.clear();
        self.watch.clear();
        self.hurt.clear();
        self.next_in_s = None;
    }

    /// How often this drill has been held.
    pub fn held(&self, practice: Practice) -> u32 {
        self.drills.get(&practice).copied().unwrap_or(0)
    }

    /// The drill whose turn it is here.
    pub fn next_drill(&self, ground: &AttackGround) -> Practice {
        Practice::ALL.into_iter().filter(|p| ground.may(*p)).min_by_key(|p| self.held(*p)).unwrap_or(Practice::Fire)
    }

    /// What starts now, if anything: this drill, or None for a real one. `anybody_there` says whether there is somebody to have this drill with.
    fn whose_turn(&self, ground: &AttackGround, ask: Option<Ask>, anybody_there: impl Fn(Practice) -> bool) -> Option<Option<Practice>> {
        let due = |s: Option<f64>| s.is_some_and(|s| s <= 0.0);
        // Nobody who has drills meets a real one before the drill of one.
        let first = ground.drills != Drills::Off && self.fought == 0 && self.held(Practice::Attack) == 0;
        match ask {
            Some(Ask::Drill(kind)) => Some(Some(kind.unwrap_or_else(|| self.next_drill(ground)))).filter(|p| p.is_none_or(|p| ground.may(p))),
            Some(Ask::Start) if ground.level == Level::Off => None,
            Some(Ask::Start) => Some((ground.level == Level::Drills).then_some(Practice::Attack)),
            _ if ground.people.is_empty() => None,
            _ if due(self.next_in_s) && !first => Some(None),
            _ if ground.unwell => None,
            _ if due(self.next_in_s) => Some(Some(Practice::Attack)),
            _ => {
                let over_s = -self.next_drill_in_s.filter(|s| *s <= 0.0)?;
                let turn = self.next_drill(ground);
                // One waits until somebody is where it is held; after a while the next one has its turn.
                let other = || Practice::ALL.into_iter().find(|p| over_s > LOOK_AGAIN_S && ground.may(*p) && anybody_there(*p));
                if anybody_there(turn) { Some(Some(turn)) } else { other().map(Some) }
            }
        }
    }

    /// How many attackers are still about.
    pub fn about(&self) -> usize {
        if self.told { self.about as usize } else { self.now.as_ref().map_or(0, Attack::here) }
    }

    /// `way`'s door is broken, until somebody or the crew have mended it.
    fn break_door(&mut self, way: &Way) {
        self.broken.retain(|b| b.way != way.id);
        self.broken.push(Broken { way: way.id.clone(), mended_in_s: way.mend_min as f64 * 60.0, steps: 0 });
    }

    /// Everybody at work, and what they are at.
    pub fn at_work(&self) -> impl Iterator<Item = (Who, &Work)> {
        self.people.iter().filter_map(|(who, p)| Some((*who, p.work.as_ref()?)))
    }

    /// The doors held one way or the other now: which way in, which door of it (its own point in the
    /// place's metres), how.
    pub fn doors<'a>(&self, ways: &'a Ways) -> Vec<(&'a Way, (f32, f32), DoorHold)> {
        let mut out: Vec<_> = self.broken.iter().filter_map(|b| ways.get(&b.way)).map(|w| (w, w.door, DoorHold::Forced)).collect();
        // Nothing holds a door against what grows: it is shut to it while nobody stands there. And in a fire drill they are all as ever.
        if self.now.as_ref().is_some_and(|n| n.growth.is_some() || n.fire.is_some()) {
            return out;
        }
        if let Some((it, way)) = self.now.as_ref().filter(|n| n.nobody()).and_then(|n| Some((n.controls.as_ref()?, ways.get(&n.way)?))) {
            // One that is broken hangs on nothing.
            let broken = self.broken.iter().any(|b| b.way == way.id);
            out.extend(attack_controls::held(it, way).filter(|(d, _)| !broken || *d != way.door).map(|(d, open)| (way, d, if open { DoorHold::Open } else { DoorHold::Shut })));
        } else if let Some((now, way)) = self.now.as_ref().and_then(|n| Some((n, ways.get(&n.way)?))) {
            let hold = match now.stage {
                _ if now.forced => Some(DoorHold::Forced),
                _ if now.let_in => Some(DoorHold::Open),
                Stage::Warning | Stage::Approach | Stage::Breach if now.is_opened() && !self.held_shut(now) => Some(DoorHold::Open),
                // What is eaten does not shake.
                Stage::Breach => Some(if now.eats() { DoorHold::Shut } else { DoorHold::Struck }),
                Stage::Approach | Stage::Retreat => Some(DoorHold::Shut),
                // Braced before they are out: a braced door is a shut one.
                Stage::Warning if self.held_shut(now) => Some(DoorHold::Shut),
                Stage::Warning | Stage::Inside | Stage::Held => None,
            };
            if let Some(hold) = hold.filter(|_| !self.broken.iter().any(|b| b.way == way.id)) {
                out.push((way, way.door, hold));
            }
            if now.stage != Stage::Warning {
                out.extend(way.also_shut.iter().map(|d| (way, *d, DoorHold::Shut)));
            }
            if let Some(s) = way.section.as_ref().filter(|_| now.lost) {
                out.extend(s.doors.iter().enumerate().map(|(i, d)| (way, *d, if now.open.contains_key(&i) { DoorHold::Open } else { DoorHold::Shut })));
            }
        }
        out
    }
}

impl Attacks {
    /// Do braces hold the door of `now`, or is somebody putting one up?
    fn held_shut(&self, now: &Attack) -> bool {
        let door = Target::Door(now.way.clone());
        now.braced > 0.0 || self.at_work().any(|(_, w)| w.at == door) || self.busy.contains(&door)
    }
}

impl Attack {
    /// The warning of one at `way`, with nobody in it yet.
    pub(crate) fn new(row: &str, way: &Way, drill: bool) -> Attack {
        Attack {
            row: row.to_string(),
            way: way.id.clone(),
            drill,
            stage: Stage::Warning,
            left_s: 0.0,
            out_s: 0.0,
            count: 0,
            kind: None,
            door: way.strength,
            braced: 0.0,
            forced: false,
            let_in: false,
            lost: false,
            nest_s: 0.0,
            open: BTreeMap::new(),
            bodies: Vec::new(),
            guns: BTreeMap::new(),
            scares: ScaresNow::default(),
            controls: None,
            growth: None,
            fire: None,
            gifts: BTreeMap::new(),
            known: Default::default(),
        }
    }

    /// Has it nobody in it, only something in the controls (`attack_controls`) or something that grows (`attack_growth`), or is it a fire drill?
    pub fn nobody(&self) -> bool {
        self.count == 0 && (self.controls.is_some() || self.growth.is_some() || self.fire.is_some())
    }

    /// Which of the drills it is; None for a real one.
    pub fn practice(&self) -> Option<Practice> {
        self.drill.then_some(if self.fire.is_some() { Practice::Fire } else { Practice::Attack })
    }

    /// Does something in the controls open the door for them now?
    pub fn is_opened(&self) -> bool {
        self.count > 0 && self.controls.as_ref().is_some_and(|it| it.within && !it.out)
    }

    /// How many of them are still about.
    pub fn here(&self) -> usize {
        self.bodies.iter().filter(|b| b.is == BodyIs::Here).count()
    }

    /// How much is left in what they run on: 1 is all of it, and that is what everything that is no machine always has.
    pub fn charge(&self) -> f32 {
        self.kind.as_ref().map_or(1.0, |s| s.charge(self.out_s))
    }

    /// Do they eat a door, and not strike it?
    pub fn eats(&self) -> bool {
        self.kind.as_ref().is_some_and(|s| s.eats)
    }

    /// What its species changes, as a number to multiply by; 1 for a kind of data/creatures.csv.
    fn times(&self, of: fn(&Sheet) -> f32) -> f32 {
        self.kind.as_ref().map_or(1.0, of)
    }
}

/// The marker on every body an attack put in the world, so none outlives it.
pub(crate) struct Attacker;

/// One of them comes into the world, its feet at `at`: a creature of its kind, or one of the crew who plays it.
/// None when nobody here knows the kind.
pub fn enter(world: &mut hecs::World, data: &DataStore, now: &Attack, i: usize, at: Vec3) -> Option<hecs::Entity> {
    let e = match &now.kind {
        Some(species) => leads(now, i).as_ref().unwrap_or(species).enter(world, data, at),
        None => crate::livestock::spawn_creature_at(world, kind_of(data, now)?, data.get("item_registry"), at, [0.7, 0.6, 0.5]),
    };
    ai::make_attacker(world, e);
    let _ = world.insert_one(e, Attacker);
    if now.drill {
        let _ = world.insert(e, (ai::Raider::default(), Name(words::t("attack.raider").to_string())));
    }
    Some(e)
}

/// For tests that rest on one kind's numbers, the engine's too: every attack is of this creature of data/creatures.csv.
#[doc(hidden)]
pub fn always(data: &mut DataStore, kind: &str) {
    let mut all = data.get::<Schedule>(SCHEDULE_KEY).cloned().unwrap_or_else(|| panic!("no attacks are read"));
    all.attacks.retain(|r| !matches!(r.comes, Comes::Controls(_) | Comes::Growth(_)));
    all.attacks.iter_mut().for_each(|r| r.comes = Comes::Kind(kind.into()));
    data.insert(SCHEDULE_KEY, all);
}

/// For tests of what else happens in an attack, the engine's too: nobody stands watch.
#[doc(hidden)]
pub fn unwatched(data: &mut DataStore) {
    let mut all = data.get::<Ways>(WAYS_KEY).cloned().unwrap_or_else(|| panic!("no ways in are read"));
    all.ways.iter_mut().for_each(|w| w.watch = None);
    data.insert(WAYS_KEY, all);
}

/// The sheet of body `i` of them, when it is the one that leads the others: the first, where their kind is led and there are others.
fn leads(now: &Attack, i: usize) -> Option<Sheet> {
    now.kind.as_ref().filter(|_| i == 0 && now.count > 1)?.led_by()
}

/// The kind of data/creatures.csv that `now` is of, when its row names one.
fn kind_of<'a>(data: &'a DataStore, now: &Attack) -> Option<&'a CreatureDef> {
    let row = data.get::<Schedule>(SCHEDULE_KEY)?.attacks.iter().find(|r| r.id == now.row)?;
    let Comes::Kind(id) = &row.comes else { return None };
    data.get::<CreatureRegistry>("creature_registry")?.get(id)
}

/// What they are called.
pub fn who(data: &DataStore, now: &Attack) -> Option<String> {
    match &now.kind {
        Some(species) => Some(species.name(data.get(species::KEY))),
        None => kind_of(data, now).map(|d| d.name.clone()),
    }
}

/// Whose body it is, on a server, where there are many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Person(pub Who);

pub fn register(data: &mut DataStore) {
    data.insert(STATE_KEY, Mutex::new(Attacks::default()));
}

/// Every file an attack is run from, into the store: the one in `data_dir`, else the copy in the program.
pub fn load(store: &mut DataStore, data_dir: &std::path::Path) {
    fn put<T: Send + Sync + 'static>(store: &mut DataStore, data_dir: &std::path::Path, (rel, key): (&str, &str), parse: fn(&[u8]) -> Result<T, String>) {
        match humanity_core::embedded_data::load_data_or_embedded(data_dir, rel, parse) {
            Ok(read) => {
                store.insert(key, read);
                log::info!("Loaded {key} (data/{rel})");
            }
            Err(e) => log::warn!("{e}; {key} unavailable, so no attack comes"),
        }
    }
    put(store, data_dir, (SCHEDULE_FILE, SCHEDULE_KEY), Schedule::from_ron);
    put(store, data_dir, (WAYS_FILE, WAYS_KEY), Ways::from_ron);
    put(store, data_dir, (attack_jobs::FILE, attack_jobs::KEY), attack_jobs::Jobs::from_ron);
    put(store, data_dir, (attack_jobs::CREW_FILE, attack_jobs::CREW_KEY), attack_jobs::crew_names);
    put(store, data_dir, (attack_guns::FILE, attack_guns::KEY), Guns::from_ron);
    put(store, data_dir, (attack_scares::FILE, attack_scares::KEY), Scares::from_ron);
    put(store, data_dir, (attack_gifts::FILE, attack_gifts::KEY), Gifts::from_ron);
    put(store, data_dir, (attack_controls::FILE, attack_controls::KEY), Cabinets::from_ron);
    put(store, data_dir, (attack_growth::FILE, attack_growth::KEY), Growths::from_ron);
    put(store, data_dir, (drill_fire::FILE, drill_fire::KEY), Fires::from_ron);
    species::load(store, data_dir);
}

/// What is left of them once a server has stopped: one that was under way ended as they left, with the door
/// as it was then.
pub fn after_a_stop(mut a: Attacks, ways: Option<&Ways>) -> Attacks {
    a.people.clear();
    a.hurt.retain(|h| !h.acting);
    let Some(now) = a.now.take().filter(|n| !n.drill) else { return a };
    attack_notes::keep(&mut a.met, &now);
    a.fought += 1;
    a.last = Some(if now.nobody() { Outcome::CrewCleared } else if now.lost { Outcome::TakenBack } else if now.forced || now.let_in { Outcome::Stopped } else { Outcome::Held });
    a.next_in_s = None;
    if let Some(way) = ways.and_then(|w| w.get(&now.way)).filter(|_| now.forced) {
        a.break_door(way);
    }
    a
}

/// Read or change how things stand; None where nothing registered it.
pub fn with<R>(data: &DataStore, f: impl FnOnce(&mut Attacks) -> R) -> Option<R> {
    data.get::<Mutex<Attacks>>(STATE_KEY).and_then(|m| m.lock().ok().map(|mut a| f(&mut a)))
}

/// This world's own, for its save: a server keeps its own.
pub fn for_save(data: &DataStore) -> Attacks {
    with(data, |a| if a.told { Attacks::default() } else { a.clone() }).unwrap_or_default()
}

/// A saved world's, put back. Its bodies come into the world at the next step.
pub fn restore(data: &DataStore, saved: &Attacks) {
    let mut saved = saved.clone();
    if let Some(now) = &mut saved.now {
        now.bodies.iter_mut().for_each(|b| b.entity = None);
    }
    saved.watch.iter_mut().for_each(|g| g.entity = None);
    with(data, |a| *a = saved);
}

// ── How strong ──────────────────────────────────────────────────────────

/// One body's worth in a fight: the square root of its health times the damage it does in a second
/// (Lanchester's square law for groups where everyone can reach everyone).
pub fn points(health: f32, damage_per_s: f32) -> f32 {
    (health * damage_per_s).max(0.0).sqrt()
}

/// How many come: `share` of the defenders' own points, in bodies of `one` point each. Always one at
/// least, and never more than `most`.
pub fn how_many(share: f32, defenders: f32, one: f32, most: u32) -> u32 {
    if one <= 0.0 {
        return 1;
    }
    ((share * defenders / one).round() as u32).clamp(1, most.max(1))
}

/// The points of the people who are on, each with what is in their hand. The watch at a way in counts besides
/// (`attack_watch::worth`).
fn defenders(world: &hecs::World, data: &DataStore) -> f32 {
    let gear = data.get::<crate::economy::EquipmentRegistry>("equipment_registry");
    let mut q = world.query::<(&Health, Option<&Outfit>, &Controllable)>();
    q.iter()
        .map(|(h, outfit, _)| {
            let held = outfit.and_then(|o| o.equipped.get("grip_r")).and_then(|id| gear?.get(id)).map(|d| d.damage).filter(|d| *d > 0.0);
            points(h.max, held.unwrap_or(crate::combat::UNARMED_DAMAGE) / crate::combat::SWING_S)
        })
        .sum()
}

// ── The system ──────────────────────────────────────────────────────────

/// Runs the attacks. Registered before the behaviour system, which walks what this one sends.
pub struct AttackSystem {
    draws: sim_seed::Stream,
    /// Seconds until the door, or the warning's crate, is heard again.
    heard_in_s: f32,
    /// How many blows have been struck, so they take turns.
    blows: u32,
    /// Was one of the ship's machines on at the last step, a guard gun or what drives them off?
    machines_on: bool,
    /// What there is to hear of a server's, between two of its words.
    told: attack_told::Play,
}

impl Default for AttackSystem {
    fn default() -> Self {
        AttackSystem { draws: sim_seed::Stream::new(sim_seed::ATTACKS), heard_in_s: 0.0, blows: 0, machines_on: false, told: attack_told::Play::default() }
    }
}

/// What a step of the attack reads.
struct Reads<'a> {
    schedule: &'a Schedule,
    ways: &'a Ways,
    ground: &'a AttackGround,
    data: &'a DataStore,
    dt: f32,
}

impl Reads<'_> {
    /// Every place a fire can be pretended on this ship, and where that place stands.
    fn fires(&self) -> impl Iterator<Item = (&Site, Vec3)> {
        self.data.get::<Fires>(drill_fire::KEY).into_iter().flat_map(|all| &all.fires).filter_map(|f| Some((f, *self.ground.places.get(&self.ways.get(&f.way)?.zone)?)))
    }

    fn somebody_in(&self, site: &Site, origin: Vec3) -> bool {
        self.ground.people.iter().any(|(_, feet)| site.holds(origin, *feet))
    }
}

impl System for AttackSystem {
    fn name(&self) -> &str {
        "AttackSystem"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        let (Some(schedule), Some(ways)) = (data.get::<Schedule>(SCHEDULE_KEY), data.get::<Ways>(WAYS_KEY)) else { return };
        self.draws.prime(data);
        with(data, |a| {
            let ask = a.ask.take();
            match data.get::<AttackGround>(AttackGround::KEY) {
                // No ship to attack.
                None => a.watch.iter_mut().for_each(|g| g.entity = None),
                Some(ground) if ground.runs == Runs::Told => {
                    self.told.play(a, ways, ground, data, dt);
                    attack_watch::step(a, ways, ground, world, data, dt, |_| 0);
                    attack_told::land(a, world, data);
                }
                Some(ground) => {
                    // Off, or a real one where there are only drills now.
                    if ground.level == Level::Off || (ground.level == Level::Drills && a.now.as_ref().is_some_and(|n| !n.drill)) {
                        a.no_more(ground.level);
                    }
                    let r = Reads { schedule, ways, ground, data, dt };
                    self.step(a, &r, world, ask);
                }
            }
            for (whom, news) in std::mem::take(&mut a.news) {
                // A server sends it to whoever it is for; there is nobody at its own screen.
                if data.get::<AttackGround>(AttackGround::KEY).is_some_and(|g| g.runs == Runs::ForAll) {
                    a.news.push((whom, news));
                } else if whom.is_none_or(|w| w == ME) {
                    attack_news::tell(a, &news, world, data);
                }
            }
            mark_out(world, a);
            take_away_strays(world, a.now.as_ref());
            attack_watch::take_away_strays(world, &a.watch);
            let on = a.now.as_ref().is_some_and(|n| !n.guns.is_empty() || n.scares.on.is_some());
            if self.machines_on && !on {
                attack_guns::rest(world, data);
                attack_scares::rest(world, data);
            }
            self.machines_on = on;
        });
    }
}

impl AttackSystem {
    fn step(&mut self, a: &mut Attacks, r: &Reads, world: &mut hecs::World, ask: Option<Ask>) {
        // On a server its clocks run while there are enough people on.
        let enough = r.ground.runs != Runs::ForAll || (r.schedule.enough_on > 0 && r.ground.people.len() >= r.schedule.enough_on);
        if enough {
            a.played_s += r.dt as f64;
        }
        self.heard_in_s -= r.dt;
        for p in a.people.values_mut() {
            p.out_s = (p.out_s - r.dt).max(0.0);
        }
        for b in &mut a.broken {
            b.mended_in_s -= r.dt as f64;
        }
        a.broken.retain(|b| {
            let mended = b.mended_in_s <= 0.0;
            if mended && r.ways.get(&b.way).is_some() {
                a.news.push((None, News::Mended(b.way.clone())));
            }
            !mended
        });
        a.nests_wait(r.dt as f64);
        a.crew_clean();
        attack_jobs::wait(a, |h| attack_jobs::seat_of(r.ground, r.ways, h), &r.ground.people, r.dt);
        attack_jobs::step(a, r.ways, |way| r.ground.at(way, way.door), r.ground.fighting, r.data, r.dt);
        if r.ground.level != Level::Off {
            attack_watch::step(a, r.ways, r.ground, world, r.data, r.dt, |n| self.draws.primed().random_range(0..n));
        }

        if a.now.is_none() {
            if !enough && ask.is_none() {
                return;
            }
            // The real ones, and the drills, each by a clock of its own.
            let real = r.schedule.levels.get(&r.ground.level).map(|l| l.every_h);
            a.next_in_s = real.map(|every_h| self.clock(a.next_in_s, a.fought == 0, r.schedule.first_after_h * 3600.0 - a.played_s, every_h, r.dt));
            let d = &r.schedule.drill;
            a.next_drill_in_s = d.every(r.ground.drills).map(|every_h| self.clock(a.next_drill_in_s, a.drills.is_empty(), d.first_after_h * 3600.0 - a.played_s, every_h, r.dt));
            let there = |p: Practice| p != Practice::Fire || r.fires().any(|(site, origin)| r.somebody_in(site, origin));
            if let Some(drill) = a.whose_turn(r.ground, ask, there) {
                let new = self.begin(r, world, drill, a);
                // One that could not be held counts, or it would be called again every step; but not one
                // that was only asked for.
                if let Some(kind) = drill.filter(|_| new.is_some() || ask.is_none()) {
                    *a.drills.entry(kind).or_default() += 1;
                }
                match new {
                    Some(mut new) => {
                        self.heard_in_s = 0.0;
                        // A fire drill where somebody is begins at once: with the alarm.
                        if new.left_s > 0.0 || new.fire.is_none() {
                            a.news.push((None, News::Warned { row: new.row.clone(), way: new.way.clone(), drill: new.drill, in_s: new.left_s }));
                        }
                        // What was done about the one before it has had its thanks.
                        a.people.retain(|_, p| {
                            p.did.clear();
                            p.put.clear();
                            p.dressed = false;
                            p.fire = Mine::NONE;
                            p.work.is_some() || p.out_s > 0.0
                        });
                        if let Some(species) = new.kind.clone().filter(|_| !new.drill) {
                            let kept = r.data.get::<Parts>(species::KEY).map_or(0, |p| p.rules.notes.keep);
                            new.known = attack_notes::meet(&mut a.met, &species, kept);
                        }
                        a.now = Some(new);
                    }
                    // Nothing of the kind can be here now. Whoever asked for it does not change when the next one comes by itself.
                    None if ask.is_some() => {}
                    None if drill.is_none() => a.next_in_s = Some(LOOK_AGAIN_S),
                    None => a.next_drill_in_s = a.next_drill_in_s.map(|s| if s <= 0.0 { LOOK_AGAIN_S } else { s }),
                }
            }
            return;
        }

        let Some(mut now) = a.now.take() else { return };
        // A row or a way in that is no longer in the data: there is nothing left to run.
        let (Some(row), Some(way)) = (r.schedule.attacks.iter().find(|x| x.id == now.row), r.ways.get(&now.way)) else {
            log::warn!("Attack: {} at {} is no longer in the data; it is over", now.row, now.way);
            return;
        };
        let points = [way.from, way.outside, way.door, way.goal].map(|p| r.ground.at(way, p));
        let [Some(from), Some(outside), Some(door), Some(goal)] = points else {
            log::warn!("Attack: this ship has no {}; the attack is over", way.zone);
            return;
        };
        if ask == Some(Ask::Stop) {
            now.forced = false;
            if now.fire.is_none() {
                a.nests.retain(|n| n.way != way.id);
            }
            self.over(a, r, now, way, None);
            return;
        }
        // On a server a section of theirs waits for somebody to be aboard.
        if now.lost && r.ground.runs == Runs::ForAll && r.ground.people.is_empty() {
            a.now = Some(now);
            return;
        }
        if now.fire.is_some() {
            let site = r.data.get::<Fires>(drill_fire::KEY).and_then(|all| all.of(&now)).cloned();
            let how = match site {
                Some(site) => {
                    let origin = r.ground.places.get(&way.zone).copied().unwrap_or_default();
                    let how = drill_fire::step(a, &mut now, &site, origin, &r.ground.people, row.inside_s, ask == Some(Ask::Next), r.dt);
                    if how.is_none() {
                        a.now = Some(now);
                        return;
                    }
                    how
                }
                // The file no longer has it.
                None => None,
            };
            self.over(a, r, now, way, how);
            return;
        }
        now.doors_shut_again(r.dt);
        let place = |p: (f32, f32, f32)| r.ground.at(way, (p.0, p.2)).map(|at| at + Vec3::Y * p.1);
        let scares = r.data.get::<Scares>(attack_scares::KEY);
        if let Some(all) = scares {
            attack_scares::step(&mut now, all, place, world, r.data, r.dt);
        }
        if let Some(guns) = r.data.get::<Guns>(attack_guns::KEY) {
            let draws = &mut self.draws;
            attack_guns::step(&mut now, guns, door, place, world, r.data, r.ground.fighting, r.dt, &mut a.sounds, &mut a.on_ours, || draws.primed().random_range(0.0..1.0));
        }
        if now.growth.is_some() {
            let bed = r.data.get::<Growths>(attack_growth::KEY).and_then(|all| all.of(&now));
            // The files no longer have it, or its kind no longer grows.
            let (Some(bed), true) = (bed, now.kind.as_ref().is_some_and(|k| k.grows.is_some())) else {
                self.over(a, r, now, way, None);
                return;
            };
            let around = Around { origin: r.ground.places.get(&way.zone).copied().unwrap_or_default(), ground: r.data.get(ai::CreatureGround::KEY), scares, mode: r.ground.fighting, nobody: r.ground.people.is_empty() };
            let (draws, was) = (&mut self.draws, now.stage);
            let how = attack_growth::step(&mut now, bed, way, row.inside_s, &around, ask == Some(Ask::Next), r.dt, |from, to| draws.primed().random_range(from..to));
            if let Some(g) = now.growth.as_mut().filter(|g| !g.got_in && way.section.as_ref().is_some_and(|s| g.is_in(s))) {
                g.got_in = true;
                a.news.push((None, News::GotIn(way.id.clone())));
            }
            if was != Stage::Retreat && now.stage == Stage::Retreat {
                a.news.push((None, News::CrewDry(way.id.clone())));
            }
            if let Some(parts) = r.data.get::<Parts>(species::KEY) {
                a.news.extend(attack_notes::step(&mut now, parts, world).into_iter().map(|of| (None, News::Learnt { of })));
            }
            match how {
                Some(how) => self.over(a, r, now, way, Some(how)),
                None => a.now = Some(now),
            }
            return;
        }
        if !now.nobody() {
            now.controls.iter_mut().for_each(|it| it.run_on(r.dt));
        } else {
            let Some(c) = r.data.get::<Cabinets>(attack_controls::KEY).and_then(|all| all.of(&now)) else {
                self.over(a, r, now, way, None);
                return;
            };
            let (draws, was) = (&mut self.draws, now.stage);
            let how = attack_controls::step(&mut now, c, way, row.inside_s, r.ground, ask == Some(Ask::Next), r.dt, |from, to| if to > from { draws.primed().random_range(from..to) } else { from });
            if was != Stage::Retreat && now.stage == Stage::Retreat {
                a.news.push((None, News::CrewUnplugged(way.id.clone())));
            }
            match how {
                Some(how) => self.over(a, r, now, way, Some(how)),
                None => a.now = Some(now),
            }
            return;
        }
        let mut skip = ask == Some(Ask::Next);
        now.left_s -= r.dt;
        if now.stage != Stage::Warning {
            now.out_s += r.dt;
        }
        let mut up = skip || now.left_s <= 0.0;

        if now.stage == Stage::Warning {
            if self.heard_in_s <= 0.0 {
                a.sounds.push((Sound::Rattle, from));
                self.heard_in_s = RATTLE_EVERY_S;
            }
            if !up {
                a.now = Some(now);
                return;
            }
        }
        // Off the ship when they come out, or while they are about: the crew deal with it.
        if r.ground.people.is_empty() && !now.lost {
            self.over(a, r, now, way, Some(Outcome::Crew));
            return;
        }
        if now.stage == Stage::Warning {
            let Some(health) = (0..now.count).map(|i| whole_health(r.data, &now, i as usize)).collect::<Option<Vec<f32>>>() else {
                self.over(a, r, now, way, None);
                return;
            };
            // In a row along the way they go, so none starts on the far side of a wall.
            let ahead = (outside - from).normalize_or_zero() * APART_M;
            now.bodies = (0..now.count)
                .map(|i| {
                    let at = from + ahead * i as f32;
                    Body { at: at.to_array(), health: health[i as usize], whole: health[i as usize], ..Body::new(BodyIs::Here) }
                })
                .collect();
            if let Some(jobs) = r.data.get::<attack_jobs::Jobs>(attack_jobs::KEY).filter(|_| !now.drill) {
                attack_jobs::brace(&mut now, jobs, attack_watch::braces(&a.watch, way));
            }
            a.sounds.push((Sound::Out, from));
            turn(&mut now, Stage::Approach, row.approach_s);
            // That was the warning's time, not the approach's.
            (skip, up) = (false, false);
        }

        let peaceful = Harm::from_store(r.data) == Harm::Peaceful;
        // Where each of them is, and how it is. One not in the world yet (just out, or a loaded
        // world) comes into it.
        for i in 0..now.bodies.len() {
            let mut b = now.bodies[i].clone();
            match b.entity {
                _ if b.is != BodyIs::Here => continue,
                Some(e) => match (world.get::<&Transform>(e), world.get::<&Health>(e)) {
                    (Ok(t), Ok(h)) if h.current > 0.0 && world.get::<&Dead>(e).is_err() => {
                        b.at = t.position.to_array();
                        b.health = h.current;
                        b.out |= peaceful && h.current <= harm::SPENT;
                    }
                    _ => b.is = BodyIs::Down,
                },
                None => match enter(world, r.data, &now, i, Vec3::from_array(b.at)) {
                    Some(e) => {
                        if let Ok(mut h) = world.get::<&mut Health>(e) {
                            h.current = b.health.min(h.max);
                        }
                        b.entity = Some(e);
                    }
                    None => b.is = BodyIs::Gone,
                },
            }
            now.bodies[i] = b;
        }
        let stood_at = now.stage;
        // Some kinds have had enough before the last of them is down, and any that was driven off often enough.
        let driven_off = scares.is_some_and(|s| now.scares.driven >= s.enough);
        // And a machine goes while it still can: what it runs on is all but empty.
        let left = now.charge();
        if now.stage != Stage::Retreat && now.here() > 0 && (driven_off || left <= 0.0 || lost_its_leader(&now) || !now.drill && gives_up(&now)) {
            turn(&mut now, Stage::Retreat, row.retreat_s);
            (skip, up) = (false, false);
        }

        if now.drill {
            for b in now.bodies.iter_mut().filter(|b| b.is == BodyIs::Here) {
                let blows = b.entity.and_then(|e| world.get::<&mut ai::Raider>(e).ok().map(|mut r| std::mem::take(&mut *r))).unwrap_or_default();
                b.out |= blows.struck;
                let whom = blows.landed.and_then(|e| who_is(world, e)).filter(|w| !b.out && a.part(*w).out_s <= 0.0);
                if let Some(who) = whom {
                    let out_s = r.schedule.drill.out_s;
                    a.part_mut(who).out_s = out_s;
                    a.news.push((Some(who), News::Out(out_s)));
                }
            }
        } else if peaceful {
            let rest = r.schedule.peaceful;
            for (who, p) in &mut a.people {
                if p.taken >= 1.0 {
                    (p.taken, p.out_s) = (0.0, rest.out_s);
                    a.news.push((Some(*who), News::Rest(rest.out_s)));
                } else {
                    p.taken = (p.taken - r.dt / rest.forgotten_s).max(0.0);
                }
            }
        }
        if now.drill || peaceful {
            for b in now.bodies.iter_mut().filter(|b| b.is == BodyIs::Here) {
                let back = Vec3::from_array(b.at) - from;
                if b.out && Vec3::new(back.x, 0.0, back.z).length() < AT_SPOT_M + APART_M {
                    b.is = BodyIs::Down;
                }
            }
            if now.here() > 0 && now.stage != Stage::Retreat && now.bodies.iter().all(|b| b.is != BodyIs::Here || b.out) {
                turn(&mut now, Stage::Retreat, row.retreat_s);
                (skip, up) = (false, false);
            }
        }

        let arrived = |b: &Body| b.entity.is_some_and(|e| world.get::<&AIBehavior>(e).is_ok_and(|ai| ai.state == ai::WORKING));
        let gifts = r.data.get::<Gifts>(attack_gifts::KEY);
        if gifts.is_some_and(|all| attack_gifts::step(&mut now, all, arrived, r.dt)) && now.stage != Stage::Retreat {
            turn(&mut now, Stage::Retreat, row.retreat_s);
            (skip, up) = (false, false);
        }
        let working = |b: &Body| b.is == BodyIs::Here && !b.out && !b.off && !b.lured && b.drawn == Drawn::Not && arrived(b);
        if let Some(parts) = r.data.get::<Parts>(species::KEY) {
            a.news.extend(attack_notes::step(&mut now, parts, world).into_iter().map(|of| (None, News::Learnt { of })));
        }
        let stays = attack_held::kept(&now, way);
        match now.stage {
            Stage::Warning => {}
            Stage::Approach => {
                if up || now.bodies.iter().any(working) {
                    let lasts_s = row.breach_s * now.times(|s| s.patience);
                    turn(&mut now, Stage::Breach, lasts_s);
                }
            }
            // It is open: they walk in, and nobody stood behind it.
            Stage::Breach if now.is_opened() && !a.held_shut(&now) => {
                now.let_in = true;
                let lasts_s = row.inside_s * now.times(|s| s.patience);
                turn(&mut now, Stage::Inside, lasts_s);
            }
            Stage::Breach => {
                let blows: f32 = now.bodies.iter().filter(|b| working(b)).filter_map(|b| ai::strikes(world, b.entity?)).map(|s| s.door_per_s()).sum();
                let hit = blows * r.dt;
                let on_braces = hit.min(now.braced);
                now.braced -= on_braces;
                now.door -= hit - on_braces;
                if blows > 0.0 && self.heard_in_s <= 0.0 {
                    // They take turns at it.
                    let at_it: Vec<&Body> = now.bodies.iter().filter(|b| working(b)).collect();
                    let who = at_it[self.blows as usize % at_it.len()];
                    let (what, every_s) = if now.eats() { (What::DoorEaten, BITE_EVERY_S) } else { (What::DoorHit, BLOW_EVERY_S) };
                    hit_feel::push(r.data, Hit { from: Some(Vec3::from_array(who.at)), by: who.entity, ..Hit::new(what, door) });
                    self.blows = self.blows.wrapping_add(1);
                    self.heard_in_s = every_s;
                }
                if now.door <= 0.0 || skip {
                    (now.door, now.braced, now.forced) = (0.0, 0.0, true);
                    hit_feel::push(r.data, Hit::new(What::DoorGave, door));
                    // The crew who were at it. Where a watch stands they are hurt in the fight, if they are.
                    let hurts = now.kind.as_ref().map_or(&[][..], |s| &s.hurts);
                    let n = if attack_watch::minds(&a.watch, &now) { 0 } else { now.here() as u32 };
                    attack_jobs::hurt_some(a, way, Hurts::Some(n), hurts, now.drill, r.data, |n| self.draws.primed().random_range(0..n));
                    let lasts_s = row.inside_s * now.times(|s| s.patience);
                    turn(&mut now, Stage::Inside, lasts_s);
                } else if up {
                    turn(&mut now, Stage::Retreat, row.retreat_s);
                }
            }
            Stage::Inside => {
                // Each leaves when it has had enough, and makes room for the next. One of a kind that stays does not.
                let take_s = row.take_s * now.times(|s| s.takes);
                let busy: Vec<bool> = now.bodies.iter().map(working).collect();
                for (b, _) in now.bodies.iter_mut().zip(busy).filter(|(_, busy)| *busy) {
                    if b.took_s < take_s {
                        b.took_s += r.dt;
                    } else if stays.is_none() {
                        b.is = BodyIs::Gone;
                    }
                }
                let done = now.bodies.iter().filter(|b| b.is == BodyIs::Here).all(|b| b.out || b.took_s >= take_s);
                match stays {
                    Some(s) if (up || done) && attack_held::is_theirs(&now, way, s, r.ground, &attack_watch::feet(&a.watch, world)) => {
                        log::info!("Attack {}: {} is lost", now.row, way.id);
                        now.lost = true;
                        // What hangs in the yard is no use against them in there, and the gun has nobody to shoot at.
                        now.guns.clear();
                        now.scares = ScaresNow::default();
                        attack_guns::rest(world, r.data);
                        attack_scares::rest(world, r.data);
                        a.news.push((None, News::Lost(way.id.clone())));
                        turn(&mut now, Stage::Held, s.crew_h * 3600.0);
                    }
                    // Somebody of ours stands in it: they have found no place for themselves when their time is up.
                    Some(_) if !up => {}
                    _ if up || done => turn(&mut now, Stage::Retreat, row.retreat_s),
                    _ => {}
                }
            }
            Stage::Held => {
                if let Some(s) = &way.section {
                    let at_it = now.bodies.iter().any(working);
                    attack_held::nest(&mut now, &mut a.nests, s, at_it, up, r.dt);
                }
                // The crew have come for it.
                if up {
                    turn(&mut now, Stage::Retreat, row.retreat_s);
                }
            }
            // Sent home in this very step: whoever is at work is still at the door, not back where they came out.
            Stage::Retreat if stood_at != Stage::Retreat => {}
            Stage::Retreat => {
                let back: Vec<bool> = now.bodies.iter().map(working).collect();
                for (b, _) in now.bodies.iter_mut().zip(back).filter(|(b, back)| b.is == BodyIs::Here && (*back || up)) {
                    b.is = if b.out { BodyIs::Down } else { BodyIs::Gone };
                }
            }
        }

        let take_s = row.take_s * now.times(|s| s.takes);
        if now.here() == 0 {
            let took = stays.is_none() && now.bodies.iter().any(|b| b.took_s >= take_s);
            let how = match (now.forced || now.let_in, took) {
                _ if now.lost => Outcome::TakenBack,
                (false, _) => Outcome::Held,
                (true, false) => Outcome::Stopped,
                (true, true) => Outcome::Took,
            };
            // What opened the door for them may still be in the controls.
            let mut alone = r.schedule.attacks.iter().filter(|x| now.controls.as_ref().is_some_and(|it| matches!(&x.comes, Comes::Controls(id) if *id == it.cabinet)));
            let cabinet = r.data.get::<Cabinets>(attack_controls::KEY).and_then(|all| all.of(&now));
            let left = cabinet.zip(alone.next()).and_then(|(c, x)| attack_controls::left_in_it(&now, c, way, (&x.id, x.inside_s)));
            self.over(a, r, now, way, Some(how));
            if let Some(left) = left {
                a.news.push((None, News::StillIn { way: way.id.clone(), out: left.stage == Stage::Retreat }));
                a.now = Some(left);
            }
            return;
        }

        // Each on its way to what this step is about. One that is leaving turns on nobody.
        // Where nobody has said where the walls are they would go for people through them: for nobody, then.
        let notice_m = if r.data.get::<ai::CreatureGround>(ai::CreatureGround::KEY).is_some() { row.notice_m * now.times(|s| s.notice) } else { 0.0 };
        let leave = Errand { to: from, facing: from, near_m: AT_SPOT_M, notice_m: 0.0, past_walls: false, deafened: false, leaves: true, within: None };
        let deafened = scares.zip(now.scares.runs()).and_then(|(all, id)| all.here(&now, id)).is_some_and(|s| s.drowns_steps);
        let gift = gifts.and_then(|all| all.wanted(&now)).and_then(|g| r.ground.at(way, g.at));
        // Where the one that runs is turned to: whoever follows it lies there.
        let light = scares.zip(now.scares.runs()).and_then(|(all, id)| all.here(&now, id)).and_then(|s| r.ground.at(way, (s.toward.0, s.toward.2)));
        for b in now.bodies.iter().filter(|b| b.is == BodyIs::Here) {
            let errand = match now.stage {
                _ if b.out || b.off || b.drawn == Drawn::Had => leave,
                _ if matches!(b.drawn, Drawn::To(_)) && gift.is_some() => {
                    let to = gift.unwrap_or(outside);
                    Errand { to, facing: to, near_m: AT_SPOT_M, notice_m, past_walls: false, deafened, leaves: false, within: None }
                }
                _ if b.lured && light.is_some() => {
                    let to = light.unwrap_or(outside);
                    Errand { to, facing: to, near_m: AT_SPOT_M, notice_m, past_walls: false, deafened, leaves: false, within: None }
                }
                Stage::Warning | Stage::Approach | Stage::Breach => Errand { to: outside, facing: door, near_m: AT_SPOT_M, notice_m, past_walls: false, deafened, leaves: false, within: None },
                Stage::Inside if b.took_s < take_s || stays.is_some() => Errand { to: goal, facing: goal, near_m: AT_SPOT_M, notice_m, past_walls: true, deafened, leaves: false, within: None },
                Stage::Held => match way.section.as_ref().and_then(|s| Some((r.ground.at(way, s.middle)?, s.kept_to(*r.ground.places.get(&way.zone)?)))) {
                    Some((to, within)) => Errand { to, facing: to, near_m: AT_SPOT_M, notice_m, past_walls: false, deafened, leaves: false, within: Some(within) },
                    None => leave,
                },
                Stage::Inside | Stage::Retreat => leave,
            };
            if let Some(e) = b.entity {
                let _ = world.insert_one(e, errand);
                if let (Some(s), Ok(mut f)) = (now.kind.as_ref().filter(|s| s.runs_s.is_some()), world.get::<&mut ai::Fights>(e)) {
                    f.speed_mps = s.speed_mps * tired(left);
                }
            }
        }
        a.now = Some(now);
    }

    /// Seconds played until the next one, somewhere between so many hours.
    fn draw_next(&mut self, every_h: (f64, f64)) -> f64 {
        self.draws.primed().random_range(every_h.0..=every_h.1) * 3600.0
    }

    /// `dt` seconds more of a clock that says when the next one is due: `now` it says this, and nothing before its first.
    fn clock(&mut self, now: Option<f64>, never_yet: bool, first_s: f64, every_h: (f64, f64), dt: f32) -> f64 {
        match now {
            // Never longer than the level in play makes it, so turning it up is felt.
            Some(s) => (s - dt as f64).min(first_s.max(every_h.1 * 3600.0)),
            // The first one waits for the first hours; one after the setting was Off, as long as any other.
            None if never_yet && first_s > 0.0 => first_s,
            None => self.draw_next(every_h),
        }
    }

    /// The warning of a new one, this drill or a real one: a row drawn from those this ship can have, sized once, now.
    fn begin(&mut self, r: &Reads, world: &hecs::World, practice: Option<Practice>, a: &Attacks) -> Option<Attack> {
        let (met, drill) = (&a.met, practice.is_some());
        let share = r.schedule.levels.get(&r.ground.level).map_or(r.schedule.drill.share, |l| l.share);
        let mut can = can_come(r.schedule, r.ways, r.data, r.ground, practice, a);
        can.retain(|(row, _)| a.only.as_ref().is_none_or(|id| row.id == *id));
        // A fire drill where somebody is, if anybody is where one can be.
        let peopled: Vec<&str> = r.fires().filter(|(site, origin)| r.somebody_in(site, *origin)).map(|(site, _)| site.id.as_str()).collect();
        let here = |row: &Row| matches!(&row.comes, Comes::Fire(id) if peopled.contains(&id.as_str()));
        if can.iter().any(|(row, _)| here(row)) {
            can.retain(|(row, _)| here(row));
        }
        let all: f32 = can.iter().map(|(row, _)| row.weight).sum();
        if can.is_empty() {
            log::warn!("Attack: nothing in data/attacks can come to this ship now ({practice:?})");
            return None;
        }
        let mut pick = self.draws.primed().random_range(0.0..all);
        let (row, way) = can
            .iter()
            .find(|(row, _)| {
                pick -= row.weight;
                pick < 0.0
            })
            .or(can.last())?;
        // A drill is for the people alone.
        let defenders = defenders(world, r.data) + if drill { 0.0 } else { attack_watch::worth(&a.watch, way) };
        // One of this family: one that was here before, but never the one that came last, or a new one.
        let mut of_family = |id: &str, at_most: f32, suits: &dyn Fn(&Sheet, &Parts) -> bool| {
            let parts = r.data.get::<Parts>(species::KEY)?;
            let suits = |s: &Sheet| s.points() <= at_most && suits(s, parts);
            let draws = self.draws.primed();
            let before: Vec<&Sheet> = met.split_last().map_or(&[][..], |(_, rest)| rest).iter().map(|m| &m.kind).filter(|k| k.family == *id && suits(k)).collect();
            let again = !before.is_empty() && draws.random_range(0.0..1.0_f32) < parts.rules.notes.again;
            if again { Some(before[draws.random_range(0..before.len())].clone()) } else { parts.next(id, met, at_most, suits, || draws.random()) }
        };
        let bed = match &row.comes {
            Comes::Growth(id) => Some(r.data.get::<Growths>(attack_growth::KEY)?.get(id)?),
            _ => None,
        };
        let site = match &row.comes {
            Comes::Fire(id) => Some(r.data.get::<Fires>(drill_fire::KEY)?.get(id)?),
            _ => None,
        };
        let (kind, one) = match &row.comes {
            Comes::Kind(id) => (None, one_of(r.data.get::<CreatureRegistry>("creature_registry")?.get(id)?)),
            Comes::Controls(_) | Comes::Fire(_) => (None, 0.0),
            Comes::Growth(_) => (Some(of_family(&bed?.family, f32::MAX, &|_, _| true)?), 0.0),
            Comes::Family(id) => {
                let at_most = share * defenders * r.data.get::<Parts>(species::KEY)?.rules.one_at_most;
                let species = of_family(id, at_most, &|s, parts| gets_in(row, way, s, how_many(share, defenders, s.points(), row.most), parts.rules.in_by))?;
                let one = species.points();
                (Some(species), one)
            }
        };
        let (cabinet, count) = match &row.comes {
            Comes::Controls(id) => (Some(id), 0),
            Comes::Growth(_) | Comes::Fire(_) => (None, 0),
            _ => (row.opened_by.as_ref(), how_many(share, defenders, one, row.most)),
        };
        let warning_s = if here(row) { 0.0 } else if drill { row.warning_s.min(r.schedule.drill.warning_s) } else { row.warning_s };
        let what = kind.as_ref().map_or_else(|| format!("{:?}", row.comes), |s| format!("{} ({}, {} kg)", s.name(None), s.code, s.mass_kg));
        log::info!("Attack {}: {}warning, {count} {what} at {} in {warning_s:.0} s", row.id, if drill { "a drill, " } else { "" }, way.id);
        Some(Attack {
            left_s: warning_s,
            count,
            controls: cabinet.map(|id| Controls::new(id)),
            growth: bed.map(Growth::new),
            fire: site.map(Fire::new),
            // Whoever plays them knows whom they play.
            known: kind.as_ref().filter(|_| drill).map(attack_notes::all_of).unwrap_or_default(),
            kind,
            ..Attack::new(&row.id, way, drill)
        })
    }

    /// It is over: `how` it ended, or None when it was called off with nothing broken.
    fn over(&mut self, a: &mut Attacks, r: &Reads, now: Attack, way: &Way, how: Option<Outcome>) {
        attack_notes::keep(&mut a.met, &now);
        let down = now.bodies.iter().filter(|b| b.is == BodyIs::Down).count();
        let mut did: Vec<(Who, BTreeMap<String, u32>)> = a.people.iter_mut().map(|(who, p)| (*who, std::mem::take(&mut p.did))).collect();
        log::info!("Attack {}: over, {how:?}, {down} of {} down, done about it: {did:?}", now.row, now.count);
        a.people.values_mut().for_each(|p| (p.out_s, p.taken, p.fire) = (0.0, 0.0, Mine::NONE));
        // After a drill everything is as it was: the door, everybody's health, and the clock to the next real one, but where that
        // one waited until a drill had been held. Whoever played the hurt gets up (`attack_jobs::wait`).
        if !now.drill || a.next_in_s.is_some_and(|s| s <= 0.0) {
            a.next_in_s = r.schedule.levels.get(&r.ground.level).map(|l| self.draw_next(l.every_h));
        }
        if let Some(every_h) = r.schedule.drill.every(r.ground.drills).filter(|_| now.drill) {
            a.next_drill_in_s = Some(self.draw_next(every_h));
        }
        // What nobody took goes back to whoever put it there. In a drill it never left them.
        let mut left = now.gifts.clone();
        for (who, p) in &mut a.people {
            for (id, put) in std::mem::take(&mut p.put) {
                let lies = left.entry(id.clone()).or_default();
                let n = put.min(*lies);
                *lies -= n;
                if n > 0 && !now.drill {
                    a.news.push((Some(*who), News::Back { gift: id, n }));
                }
            }
        }
        let Some(how) = how else {
            if now.fire.is_none() {
                a.hurt.retain(|h| h.way != way.id);
            }
            return;
        };
        a.news.push((None, if let Some(f) = &now.fire { f.over() } else { News::Over { way: way.id.clone(), drill: now.drill, how, grew: now.growth.is_some() } }));
        // In your own world whoever was stopped, you stopped, but those that the watch did without you. On a server, everybody who
        // struck one that went down.
        let stopped = |who: Who| match r.ground.runs {
            Runs::Alone => now.bodies.iter().filter(|b| b.is == BodyIs::Down && (!b.crew || b.by.contains(&ME))).count() as u32,
            _ => now.bodies.iter().filter(|b| b.is == BodyIs::Down && b.by.contains(&who)).count() as u32,
        };
        let struck: BTreeSet<Who> = if r.ground.runs == Runs::Alone { [ME].into() } else { now.bodies.iter().flat_map(|b| b.by.iter().copied()).collect() };
        for who in struck {
            if stopped(who) > 0 && !did.iter().any(|(w, _)| *w == who) {
                did.push((who, BTreeMap::new()));
            }
        }
        a.news.extend(did.into_iter().map(|(who, did)| (who, stopped(who), did)).filter(|(_, stopped, did)| *stopped > 0 || !did.is_empty()).map(|(who, stopped, did)| (Some(who), News::Thanks { did, stopped, drill: now.drill })));
        if now.drill {
            return;
        }
        a.fought += 1;
        a.last = Some(how);
        if now.forced {
            a.break_door(way);
        }
    }
}

/// One attacker's points, of a kind of data/creatures.csv.
fn one_of(def: &CreatureDef) -> f32 {
    let health = def.health_base.max(1.0);
    points(health, ai::Strikes::bite(health).per_s())
}

/// Would `count` of this species, left alone, have the door down and what they came for by the share `by` of the time they
/// have? A kind that would not is only a noise at the door, so it does not come: a claw does little to steel, and
/// one that cannot be out of its own air for long has no time to build a nest.
/// What it runs on has to last until it is at the goods, too.
fn gets_in(row: &Row, way: &Way, s: &Sheet, count: u32, by: f32) -> bool {
    let walk_s = |from: (f32, f32), to: (f32, f32)| Vec2::from(from).distance(Vec2::from(to)) * ROUND_THINGS / s.speed_mps.max(0.01);
    let late_s = (walk_s(way.from, way.outside) - row.approach_s).max(0.0);
    let per_s = count as f32 * s.strikes.door_per_s();
    let within_s = walk_s(way.outside, way.inside) + walk_s(way.inside, way.goal) + row.take_s * s.takes;
    let runs = s.runs_s.is_none_or(|runs_s| walk_s(way.from, way.outside) + way.strength / per_s.max(1e-3) + within_s <= runs_s * by);
    runs && per_s * (row.breach_s * s.patience * by - late_s) >= way.strength && within_s <= row.inside_s * s.patience * by
}

/// The share of its speed one still has with so much of its charge left: the last quarter of it slows it down, to a half.
fn tired(charge: f32) -> f32 {
    (0.5 + 2.0 * charge).min(1.0)
}

/// How much longer the way is than a straight line, round what stands in it.
const ROUND_THINGS: f32 = 1.2;

/// The health body `i` of them comes with.
fn whole_health(data: &DataStore, now: &Attack, i: usize) -> Option<f32> {
    match &now.kind {
        Some(species) => Some(leads(now, i).map_or(species.health, |l| l.health)),
        None => kind_of(data, now).map(|d| d.health_base.max(1.0)),
    }
}

/// Have they lost as much as their kind goes on with? One that has left by itself took its health with it.
fn gives_up(now: &Attack) -> bool {
    let Some(at) = now.kind.as_ref().and_then(|s| s.gives_up) else { return false };
    let lost: f32 = now.bodies.iter().map(|b| if b.is == BodyIs::Down { b.whole } else { b.whole - b.health }).sum();
    lost >= at * now.bodies.iter().map(|b| b.whole).sum::<f32>()
}

/// Is the one that led them down, or gone, or marked out of a drill?
fn lost_its_leader(now: &Attack) -> bool {
    leads(now, 0).is_some() && now.bodies.first().is_some_and(|b| b.is != BodyIs::Here || b.out)
}

/// The rows this ship can have, for this drill or for a real one, each with its way in. No drill is held where a door is really broken, or
/// where something of theirs is still about.
fn can_come<'a>(schedule: &'a Schedule, ways: &'a Ways, data: &DataStore, ground: &AttackGround, practice: Option<Practice>, a: &Attacks) -> Vec<(&'a Row, &'a Way)> {
    let trouble = |way: &Way| a.broken.iter().any(|b| b.way == way.id) || a.nests.iter().any(|n| n.way == way.id);
    let fire = |way: &Way, id: &str| data.get::<Fires>(drill_fire::KEY).and_then(|all| all.get(id)).is_some_and(|f| f.way == way.id);
    let grows = |way: &Way, id: &str| data.get::<Growths>(attack_growth::KEY).and_then(|all| all.get(id)).zip(data.get::<Parts>(species::KEY)).is_some_and(|(b, parts)| b.way == way.id && parts.family(&b.family).is_some());
    let cabinet = |way: &Way, id: &str| way.section.is_some() && data.get::<Cabinets>(attack_controls::KEY).and_then(|all| all.get(id)).is_some_and(|c| c.way == way.id);
    schedule
        .attacks
        .iter()
        .filter(|row| row.comes.practice() == practice.unwrap_or(Practice::Attack))
        .filter_map(|row| {
            let way = ways.get(&row.way).filter(|w| ground.places.contains_key(&w.zone) && !(practice.is_some() && trouble(w)))?;
            let known = match &row.comes {
                Comes::Kind(id) => data.get::<CreatureRegistry>("creature_registry").is_some_and(|c| c.get(id).is_some()),
                Comes::Family(id) => data.get::<Parts>(species::KEY).is_some_and(|p| p.family(id).is_some()),
                Comes::Controls(id) => cabinet(way, id),
                Comes::Growth(id) => grows(way, id),
                Comes::Fire(id) => fire(way, id),
            };
            (known && row.opened_by.as_ref().is_none_or(|id| cabinet(way, id)) && row.weight > 0.0).then_some((row, way))
        })
        .collect()
}

/// The drills that could be held if one asked for it now. The settings page greys its button for the others.
pub fn drills_that_can(data: &DataStore) -> Vec<Practice> {
    let (Some(schedule), Some(ways), Some(ground)) = (data.get::<Schedule>(SCHEDULE_KEY), data.get::<Ways>(WAYS_KEY), data.get::<AttackGround>(AttackGround::KEY)) else {
        return Vec::new();
    };
    if ground.runs != Runs::Alone || ground.people.is_empty() {
        return Vec::new();
    }
    let can = |a: &mut Attacks| Practice::ALL.into_iter().filter(|p| a.now.is_none() && ground.may(*p) && !can_come(schedule, ways, data, ground, Some(*p), a).is_empty()).collect();
    with(data, can).unwrap_or_default()
}

fn turn(now: &mut Attack, to: Stage, lasts_s: f32) {
    log::info!("Attack {}: {:?} -> {to:?}, {} about, the door at {:.0}", now.row, now.stage, now.here(), now.door);
    now.stage = to;
    now.left_s = lasts_s;
}

/// Who `e` is, if it is a person's own body.
pub fn who_is(world: &hecs::World, e: hecs::Entity) -> Option<Who> {
    world.get::<&Controllable>(e).ok()?;
    Some(world.get::<&Person>(e).map_or(ME, |p| p.0))
}

/// Nobody goes for somebody who is out of it, and their blows do nothing (`ai::OutOfIt`).
fn mark_out(world: &mut hecs::World, a: &Attacks) {
    let people: Vec<(hecs::Entity, bool)> = world.query::<(hecs::Entity, &Controllable, Option<&Person>, Option<&ai::OutOfIt>)>().iter().map(|(e, _, p, out)| (e, a.part(p.map_or(ME, |p| p.0)).out_s > 0.0, out.is_some())).filter(|(_, out, was)| out != was).map(|(e, out, _)| (e, out)).collect();
    for (e, out) in people {
        if out {
            let _ = world.insert_one(e, ai::OutOfIt);
        } else {
            let _ = world.remove_one::<ai::OutOfIt>(e);
        }
    }
}

/// Take away every body an attack put in the world that is not one of this one's still about. The
/// dead are the combat system's: they lie where they fell for a while, and are looted.
fn take_away_strays(world: &mut hecs::World, now: Option<&Attack>) {
    let here: Vec<hecs::Entity> = now.map(|n| n.bodies.iter().filter(|b| b.is == BodyIs::Here).filter_map(|b| b.entity).collect()).unwrap_or_default();
    // Whoever has no health left lies where they fell, though the combat system has yet to say so.
    let lies = |h: &Health, dead: Option<&Dead>| dead.is_some() || h.current <= 0.0;
    let strays: Vec<hecs::Entity> = world.query::<(hecs::Entity, &Attacker, &Health, Option<&Dead>)>().iter().filter(|(e, _, h, dead)| !lies(h, *dead) && !here.contains(e)).map(|(e, ..)| e).collect();
    for e in strays {
        let _ = world.despawn(e);
    }
}

#[cfg(test)]
#[path = "attacks_tests.rs"]
mod tests;
