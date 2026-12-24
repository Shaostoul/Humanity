//! WHAT HAPPENED IN AN ATTACK, for whoever it is for (alien invasions rung 5a, 2026-12-23;
//! docs/design/alien-invasions.md, section 10). `attacks::AttackSystem` decides, and says each thing here once
//! as it happens; a person's own game turns it into words, sounds, practice and pay (`tell`). In your own world
//! that is the same game in the same step. A server sends it instead, and every game tells its own person in
//! their own language.

use std::collections::BTreeMap;

use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::attack_controls::{self, Cabinets};
use crate::attack_growth::{self, Growths};
use crate::attack_jobs::{self, Does, Fighting, Jobs, Target};
use crate::attacks::{AttackGround, Attacks, Comes, Outcome, Schedule, Sound, Way, Ways, ME, SCHEDULE_KEY, WAYS_KEY};
use crate::drill_fire::{self, By, Fires, Site};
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
    /// The crew have unplugged the cabinet that something was in, of the section behind a way in. Or somebody plugged this cabinet in
    /// before it was clean, and it is in there again: the way in its section is behind.
    CrewUnplugged(String),
    BackIn(String),
    /// Those it opened the door for are gone, and it is still in the controls behind that way in. `out`: with its cable out.
    StillIn { way: String, out: bool },
    /// What grows has come through a way in, into the section behind it. Or its time is up, and the crew dry the place and clean it.
    GotIn(String),
    CrewDry(String),
    /// A fire is pretended at this row of data/drills/fires.ron: out, all of you. And who has put it out.
    Burns(String),
    Doused(By),
    /// You went out where the smoke is. You are at the meeting place, so many seconds after the alarm.
    Smoke,
    Counted(f32),
    /// The fire drill is over: how many were in there, how many of them were counted, and who put it out.
    FireOver { inside: u32, counted: u32, out: Option<By> },
    /// It is over, and how it ended. `grew`: it was something that grows.
    Over {
        way: String,
        drill: bool,
        how: Outcome,
        #[serde(default)]
        grew: bool,
    },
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
    // Words for where the cabinet of a way in's section stands.
    let cabinet = |w: Option<&Way>| data.get::<Cabinets>(attack_controls::KEY).and_then(|all| all.cabinets.iter().find(|c| w.is_some_and(|w| c.way == w.id))).map(|c| words::t_dyn(&c.place).to_string());
    // Words for where something grows that started before a way in.
    let bed = |id: &str| data.get::<Growths>(attack_growth::KEY).and_then(|all| all.growths.iter().find(|b| b.way == id)).map(|b| words::t_dyn(&b.place).to_string()).unwrap_or_default();
    // Words of the fire drill here.
    let fire = |id: &str| data.get::<Fires>(drill_fire::KEY).and_then(|all| all.get(id));
    let words_of = |f: &Site| [&f.place, &f.smoke_says, &f.meet_says].map(|key| words::t_dyn(key).to_string());
    let door = |w: &Way| data.get::<AttackGround>(AttackGround::KEY)?.at(w, w.door);
    let jobs = data.get::<Jobs>(attack_jobs::KEY);
    match news {
        News::Warned { row, way: id, drill, in_s } => {
            a.part_mut(ME).gave.clear();
            let sign = data.get::<Schedule>(SCHEDULE_KEY).and_then(|s| s.attacks.iter().find(|r| r.id == *row)).map(|r| words::t_dyn(&r.sign).to_string());
            let comes = |what: fn(&Comes) -> bool| data.get::<Schedule>(SCHEDULE_KEY).is_some_and(|s| s.attacks.iter().any(|r| r.id == *row && what(&r.comes)));
            notices::world(data, if comes(|c| matches!(c, Comes::Fire(_))) {
                let at = data.get::<Fires>(drill_fire::KEY).and_then(|all| all.fires.iter().find(|f| f.way == *id)).map(|f| words::t_dyn(&f.place).to_string()).unwrap_or_default();
                words::tf("drill.fire.called", &[("place", &at), ("n", &(in_s.round() as u32))])
            } else if comes(|c| matches!(c, Comes::Growth(_))) {
                words::tf(if *drill { "attack.growth.drill_called" } else { "attack.growth.warned" }, &[("sign", &sign.unwrap_or_default()), ("place", &bed(id)), ("market", &section(id))])
            } else if comes(|c| matches!(c, Comes::Controls(_))) {
                let cabinet = cabinet(way(id)).unwrap_or_default();
                words::tf(if *drill { "attack.controls.drill_called" } else { "attack.controls.warned" }, &[("sign", &sign.unwrap_or_default()), ("place", &section(id)), ("cabinet", &cabinet)])
            } else if *drill {
                words::tf("attack.drill_called", &[("place", &place(id)), ("n", &(in_s.round() as u32))])
            } else {
                words::tf("attack.warned", &[("sign", &sign.unwrap_or_default()), ("place", &place(id))])
            });
            // The alarm of a fire drill goes when it begins.
            if !comes(|c| matches!(c, Comes::Fire(_))) {
                a.sounds.extend(way(id).and_then(door).map(|at| (Sound::Alarm, at)));
            }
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
        News::CrewUnplugged(id) => notices::world(data, words::tf("attack.controls.crew_unplugged", &[("place", &section(id)), ("cabinet", &cabinet(way(id)).unwrap_or_default())])),
        News::BackIn(id) => {
            a.sounds.extend(way(id).and_then(door).map(|at| (Sound::Alarm, at)));
            notices::world(data, words::tf("attack.controls.back_in", &[("place", &section(id))]));
        }
        News::StillIn { way: id, out } => {
            let key = if *out { "attack.controls.still_out" } else { "attack.controls.still_in" };
            notices::world(data, words::tf(key, &[("place", &section(id)), ("cabinet", &cabinet(way(id)).unwrap_or_default())]));
        }
        News::GotIn(id) => {
            a.sounds.extend(way(id).and_then(door).map(|at| (Sound::Alarm, at)));
            notices::world(data, words::tf("attack.growth.got_in", &[("place", &section(id))]));
        }
        News::CrewDry(id) => notices::world(data, words::tf("attack.growth.crew_dry", &[("place", &bed(id))])),
        News::Burns(id) => {
            let Some(site) = fire(id) else { return };
            a.sounds.extend(way(&site.way).and_then(door).map(|at| (Sound::Alarm, at)));
            let [place, smoke, meet] = words_of(site);
            notices::world(data, words::tf("drill.fire.burns", &[("place", &place), ("smoke", &smoke), ("meet", &meet)]));
        }
        News::Doused(by) => notices::world(data, words::t_dyn(if *by == By::Crew { "drill.fire.crew_doused" } else { "drill.fire.doused" })),
        News::Smoke => notices::world(data, words::t_dyn("drill.fire.by_the_smoke")),
        News::Counted(s) => {
            skills::practice(data, "fire_work.out", None);
            notices::world(data, words::tf("drill.fire.counted", &[("n", &(s.round() as u32))]));
        }
        News::FireOver { inside, counted, out } => {
            a.sounds.push((Sound::AllClear, Default::default()));
            let mut says = words::t("drill.over").to_string();
            let how = match (*inside, inside == counted) {
                (0, _) => "drill.fire.over_nobody",
                (_, true) => "drill.fire.over_all",
                (_, false) => "drill.fire.over_some",
            };
            words::add_sentence(&mut says, &words::tf(how, &[("n", counted), ("of", inside)]));
            if *out == Some(By::Somebody) {
                words::add_sentence(&mut says, words::t("drill.fire.over_doused"));
            }
            words::add_sentence(&mut says, words::t("drill.fire.at_home"));
            notices::world(data, says);
        }
        News::Over { way: id, drill, how, grew: true } => {
            a.sounds.extend(way(id).and_then(door).map(|at| (Sound::AllClear, at)));
            let key = match (drill, how) {
                (true, Outcome::Cleared) => "attack.growth.drill_cleared",
                (true, _) => "attack.growth.drill_not_cleared",
                (false, Outcome::Cleared) => "attack.growth.cleared",
                (false, _) => "attack.growth.crew_cleared",
            };
            notices::world(data, words::tf(key, &[("place", &bed(id))]));
        }
        News::Over { way: id, drill, how, .. } => {
            a.sounds.extend(way(id).and_then(door).map(|at| (Sound::AllClear, at)));
            let key = match (drill, how) {
                (true, Outcome::Held) => "attack.drill_held",
                (true, Outcome::Stopped) => "attack.drill_stopped",
                (true, Outcome::Took | Outcome::TakenBack) => "attack.drill_took",
                (true, Outcome::Crew) => "attack.drill_crew",
                (true, Outcome::Cleared) => "attack.controls.drill_cleared",
                (true, Outcome::CrewCleared) => "attack.controls.drill_not_cleared",
                (false, Outcome::Cleared) => "attack.controls.cleared",
                (false, Outcome::CrewCleared) => "attack.controls.crew_cleared",
                (false, Outcome::Held) => "attack.over_held",
                (false, Outcome::Stopped) => "attack.over_stopped",
                (false, Outcome::Took) => "attack.over_took",
                (false, Outcome::TakenBack) => "attack.over_taken_back",
                (false, Outcome::Crew) => "attack.over_crew",
            };
            let place = if matches!(how, Outcome::TakenBack | Outcome::Cleared | Outcome::CrewCleared) { section(id) } else { place(id) };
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
