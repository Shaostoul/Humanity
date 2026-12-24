//! WHAT HAPPENED IN AN ATTACK, for whoever it is for (alien invasions rung 5a, 2026-12-23;
//! docs/design/alien-invasions.md, section 10). `attacks::AttackSystem` decides, and says each thing here once
//! as it happens; a person's own game turns it into words, sounds, practice and pay (`tell`). In your own world
//! that is the same game in the same step. A server sends it instead, and every game tells its own person in
//! their own language.

use std::collections::BTreeMap;

use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::attack_jobs::{self, Does, Fighting, Jobs, Target};
use crate::attacks::{AttackGround, Attacks, Outcome, Schedule, Sound, Way, Ways, ME, SCHEDULE_KEY, WAYS_KEY};
use crate::species::{self, Parts};
use crate::{attack_gifts, notices, skills, words};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum News {
    /// One is coming: the row and the way in, and in how many seconds.
    Warned { row: String, way: String, drill: bool, in_s: f32 },
    /// The door gave, and these of the crew are hurt, each with how; in a drill they act it.
    Hurt { way: String, who: Vec<(String, String)>, acting: bool },
    /// The ship's medics have seen to somebody.
    MedicDid(String),
    /// The crew have mended a way in's door.
    Mended(String),
    /// The section behind a way in is theirs now, or it is clean again.
    Lost(String),
    Cleaned(String),
    /// It is over, and how it ended.
    Over { way: String, drill: bool, how: Outcome },
    /// You are marked out of a drill, for so many seconds.
    Out(f32),
    /// You have taken all you can in Peaceful, and rest for so many seconds.
    Rest(f32),
    /// You have done a job; was it the last step of what there was to do there, and were they only acting?
    Did { job: String, at: Target, last: bool, acting: bool },
    /// It is known now which part of this list they have (`attack_notes`).
    Learnt { of: String },
    /// So many of what you put out for them, nobody took: they are yours again.
    Back { gift: String, n: u32 },
    /// What you did about one that is over: the jobs, and how many you stopped.
    Thanks { did: BTreeMap<String, u32>, stopped: u32, drill: bool },
}

/// Tell the person at this computer.
pub fn tell(a: &mut Attacks, news: &News, world: &mut hecs::World, data: &DataStore) {
    let way = |id: &str| data.get::<Ways>(WAYS_KEY).and_then(|w| w.get(id));
    let place = |id: &str| way(id).map(|w| words::t_dyn(&w.place).to_string()).unwrap_or_default();
    let section = |id: &str| way(id).and_then(|w| w.section.as_ref()).map(|s| words::t_dyn(&s.place).to_string()).unwrap_or_default();
    let door = |w: &Way| data.get::<AttackGround>(AttackGround::KEY)?.at(w, w.door);
    let jobs = data.get::<Jobs>(attack_jobs::KEY);
    match news {
        News::Warned { row, way: id, drill, in_s } => {
            a.part_mut(ME).gave.clear();
            let sign = data.get::<Schedule>(SCHEDULE_KEY).and_then(|s| s.attacks.iter().find(|r| r.id == *row)).map(|r| words::t_dyn(&r.sign).to_string());
            notices::world(data, if *drill {
                words::tf("attack.drill_called", &[("place", &place(id)), ("n", &(in_s.round() as u32))])
            } else {
                words::tf("attack.warned", &[("sign", &sign.unwrap_or_default()), ("place", &place(id))])
            });
            a.sounds.extend(way(id).and_then(door).map(|at| (Sound::Alarm, at)));
        }
        News::Hurt { way: id, who, acting } => {
            let Some(jobs) = jobs else { return };
            let who: Vec<String> = who.iter().map(|(name, hurt)| words::aside(name, words::t_dyn(attack_jobs::says(jobs, hurt)))).collect();
            let at = way(id).map(|w| words::t_dyn(&w.hurt_place).to_string()).unwrap_or_default();
            let key = if *acting { "attack.drill_hurt" } else { "attack.hurt_some" };
            notices::world(data, words::tf(key, &[("who", &words::list_and(&who)), ("place", &at)]));
        }
        News::MedicDid(who) => notices::world(data, words::tf("attack.medic_did", &[("who", who)])),
        News::Mended(id) => notices::world(data, words::tf("attack.mended", &[("place", &place(id))])),
        News::Lost(id) => {
            a.sounds.extend(way(id).and_then(door).map(|at| (Sound::Alarm, at)));
            notices::world(data, words::tf("attack.lost", &[("place", &section(id))]));
        }
        News::Cleaned(id) => {
            a.sounds.extend(way(id).and_then(door).map(|at| (Sound::AllClear, at)));
            notices::world(data, words::tf("attack.cleaned", &[("place", &section(id))]));
        }
        News::Over { way: id, drill, how } => {
            a.sounds.extend(way(id).and_then(door).map(|at| (Sound::AllClear, at)));
            let key = match (drill, how) {
                (true, Outcome::Held) => "attack.drill_held",
                (true, Outcome::Stopped) => "attack.drill_stopped",
                (true, Outcome::Took | Outcome::TakenBack) => "attack.drill_took",
                (true, Outcome::Crew) => "attack.drill_crew",
                (false, Outcome::Held) => "attack.over_held",
                (false, Outcome::Stopped) => "attack.over_stopped",
                (false, Outcome::Took) => "attack.over_took",
                (false, Outcome::TakenBack) => "attack.over_taken_back",
                (false, Outcome::Crew) => "attack.over_crew",
            };
            let place = if *how == Outcome::TakenBack { section(id) } else { place(id) };
            notices::world(data, words::tf(key, &[("place", &place)]));
        }
        News::Out(s) => notices::world(data, words::tf("attack.you_are_out", &[("n", &(s.round() as u32))])),
        News::Rest(s) => notices::world(data, words::tf("attack.you_rest", &[("n", &(s.round() as u32))])),
        News::Did { job, at, last, acting } => {
            let Some(job) = jobs.and_then(|j| j.get(job)) else { return };
            skills::practice(data, &job.practice, None);
            if !acting {
                attack_jobs::pay(world, job.pays);
            }
            match (&job.does, at) {
                (Does::Give(id), _) if !acting => attack_gifts::out_of_the_pack(a, id, world, data),
                (Does::Mend(_), Target::Door(id)) if *last => notices::world(data, words::tf("attack.you_mended", &[("place", &place(id)), ("credits", &job.pays)])),
                (Does::Clean(_), _) if *last => notices::world(data, words::tf("attack.you_cleaned", &[("credits", &job.pays)])),
                (Does::Treat(..), Target::Hurt(who)) if *last => {
                    let key = if *acting { "attack.drill_treated" } else { "attack.you_treated" };
                    notices::world(data, words::tf(key, &[("who", who), ("credits", &job.pays)]));
                }
                _ => {}
            }
        }
        News::Learnt { of } => {
            // Whoever fights on Forgiving has had it on their card from the start.
            let told = data.get::<AttackGround>(AttackGround::KEY).is_some_and(|g| g.fighting == Fighting::Forgiving);
            let kind = a.now.as_ref().filter(|_| !told).and_then(|n| n.kind.as_ref());
            let Some((kind, had)) = kind.and_then(|k| Some((k, k.parts.iter().find(|h| h.slot == *of)?))) else { return };
            let parts = data.get::<Parts>(species::KEY);
            let mut says = parts.map_or(had.says.as_str(), |p| p.says(had)).to_string();
            for answer in parts.map_or(had.answers.as_slice(), |p| p.answers(had)) {
                words::add_sentence(&mut says, &answer.says);
            }
            if !says.is_empty() {
                notices::world(data, words::tf("attack.learnt", &[("who", &kind.name(parts)), ("says", &says)]));
            }
        }
        News::Back { gift, n } => attack_gifts::back_into_the_pack(a, gift, *n, world, data),
        News::Thanks { did, stopped, drill } => attack_jobs::thank(did, *stopped, *drill, world, data),
    }
}
