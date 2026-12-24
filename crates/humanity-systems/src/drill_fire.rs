//! A FIRE DRILL (drills rung D1, 2026-12-23; docs/design/drills.md). The operator, that day: "We could add drills as like a test but,
//! make it lore appropriate. Nothing actually damaged but, it's simulated. Like drills on a real submarine."
//!
//! The captain says that a fire is pretended somewhere, and which door the smoke has shut. Whoever is in there goes out by another one and to
//! the meeting place, where they are counted. Whoever likes puts it out: with the extinguisher from the wall, while it is small, and with the
//! way out behind them. Where one can be is data: `data/drills/fires.ron`.
//!
//! WHAT ALWAYS HOLDS
//!   - Nothing burns, nothing breaks and nobody is hurt. A door the smoke has "shut" opens as ever, and whoever goes through it is told.
//!   - It is only ever a drill (`attacks::Practice::Fire`), and it ends by itself: the crew put it out, and count until the time is up.
//!   - One that comes by itself waits until somebody is in there, so there is always something for them to do.
//!   - Nobody has to take part, and nobody is any worse off for carrying on.
//!
//! It is a step of the ship's attacks (`attacks::Attack::fire`), as what grows and what is in the controls are, though nobody attacks: one
//! clock, one card and one pair of hands at a time, saved with the world and the same for everybody on a server.

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::attack_jobs::{Does, Fighting, Jobs, Target};
use crate::attack_news::News;
use crate::attacks::{Attack, Attacks, Outcome, Stage, Who};

/// data/drills/fires.ron and its key in the data store.
pub const FILE: &str = "drills/fires.ron";
pub const KEY: &str = "drill_fires";

/// How far over or under the floor of it somebody is not in there, metres: the deck under it, or the roof.
const FLOOR_M: f32 = 1.5;
/// How near the middle of the meeting place whoever got out is counted, metres.
const MEET_M: f32 = 3.0;

/// data/drills/fires.ron; its own words say what each line is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fires {
    pub fires: Vec<Site>,
}

/// A place where a fire can be pretended. Points are (x, z) in the metres of its way in's own place.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub id: String,
    pub way: String,
    pub place: String,
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub burns: (f32, f32),
    pub stand: (f32, f32),
    pub smoke: Vec<(f32, f32)>,
    pub smoke_says: String,
    pub outs: Vec<(f32, f32)>,
    pub bottle: (f32, f32),
    pub meet: (f32, f32),
    pub meet_says: String,
    pub small_s: f32,
    pub crew_s: f32,
}

impl Fires {
    pub fn from_ron(bytes: &[u8]) -> Result<Fires, String> {
        let all: Fires = crate::species::parse(bytes)?;
        match all.fires.iter().find_map(|f| f.wrong().map(|what| (f, what))) {
            Some((f, what)) => Err(format!("the fire {}: {what}", f.id)),
            None => Ok(all),
        }
    }

    pub fn get(&self, id: &str) -> Option<&Site> {
        self.fires.iter().find(|f| f.id == id)
    }

    /// The one that the drill `now` is.
    pub fn of(&self, now: &Attack) -> Option<&Site> {
        self.get(&now.fire.as_ref()?.site)
    }
}

impl Site {
    fn wrong(&self) -> Option<&'static str> {
        let within = |p: (f32, f32)| self.has(p.into());
        if !(self.small_s.is_finite() && self.crew_s.is_finite() && self.small_s > 0.0 && self.crew_s >= self.small_s) {
            return Some("small_s has to be above 0, and crew_s no less than that");
        }
        if self.outs.is_empty() || self.smoke.is_empty() {
            return Some("it needs a door the smoke has shut, and one that is a way out");
        }
        if !within(self.burns) || !within(self.stand) || !within(self.bottle) {
            return Some("burns, stand and bottle have to be on its own floor");
        }
        within(self.meet).then_some("the meeting place is on the floor everybody has to leave")
    }

    /// Is `at` on the floor that has to be left?
    fn has(&self, at: Vec2) -> bool {
        at.cmpge(self.from.into()).all() && at.cmple(self.to.into()).all()
    }

    /// Is somebody with their feet at `feet` in there, its place standing at `origin`?
    pub fn holds(&self, origin: Vec3, feet: Vec3) -> bool {
        let d = feet - origin;
        d.y.abs() < FLOOR_M && self.has(Vec2::new(d.x, d.z))
    }

    /// Do they stand at the meeting place?
    fn meets(&self, origin: Vec3, feet: Vec3) -> bool {
        let d = feet - origin;
        d.y.abs() < FLOOR_M && Vec2::new(d.x, d.z).distance(self.meet.into()) < MEET_M
    }

    /// Of the doors, did somebody who has just gone out and stands at `feet` take one the smoke has shut?
    fn by_the_smoke(&self, origin: Vec3, feet: Vec3) -> bool {
        let at = Vec2::new(feet.x - origin.x, feet.z - origin.z);
        let nearest = |doors: &[(f32, f32)]| doors.iter().map(|d| at.distance((*d).into())).fold(f32::INFINITY, f32::min);
        nearest(&self.smoke) < nearest(&self.outs)
    }
}

/// How it stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fire {
    pub site: String,
    /// How much longer it is small enough for anybody, seconds.
    pub small_s: f32,
    /// How many steps of putting it out are done, and who has put it out, once it is.
    pub steps: u32,
    pub out: Option<By>,
    /// How many people were in there when the alarm went, and how many of them have been counted since.
    pub inside: u32,
    pub counted: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum By {
    Somebody,
    Crew,
}

/// One person's own part in it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mine {
    pub leaving: Leaving,
    /// Do they have the extinguisher in their hands?
    pub bottle: bool,
}

impl Mine {
    pub const NONE: Mine = Mine { leaving: Leaving::No, bottle: false };

    pub fn is_none(&self) -> bool {
        *self == Mine::NONE
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Leaving {
    /// They were not in there when the alarm went.
    #[default]
    No,
    Inside,
    /// Out of there, and not yet counted.
    Out,
    Counted,
}

impl Fire {
    pub(crate) fn new(site: &Site) -> Fire {
        Fire { site: site.id.clone(), small_s: site.small_s, ..Default::default() }
    }

    /// Can anybody put it out now? Whoever has begun goes on.
    pub fn small(&self) -> bool {
        self.out.is_none() && (self.small_s > 0.0 || self.steps > 0)
    }

    /// Its clock put aside, for whoever asks whether anything else changed.
    pub(crate) fn no_clock(&mut self) {
        self.small_s = if self.small_s > 0.0 { 1.0 } else { 0.0 };
    }

    /// What there is to say once it is over.
    pub(crate) fn over(&self) -> News {
        News::FireOver { inside: self.inside, counted: self.counted, out: self.out }
    }
}

/// Is somebody just putting it out? While they are it does not grow, or a job begun in time would be taken from them halfway.
pub(crate) fn at_it(a: &Attacks) -> bool {
    let flames = |at: &Target| matches!(at, Target::Flames(_));
    a.at_work().any(|(_, w)| flames(&w.at)) || a.busy.iter().any(flames)
}

/// `dt` seconds more of it, its place standing at `origin`. `skip` goes on to what comes next at once. How it ended, when it is over.
pub(crate) fn step(a: &mut Attacks, now: &mut Attack, site: &Site, origin: Vec3, people: &[(Who, Vec3)], inside_s: f32, skip: bool, dt: f32) -> Option<Outcome> {
    now.left_s -= dt;
    let up = skip || now.left_s <= 0.0;
    let began = now.stage == Stage::Warning;
    match (began, up) {
        (true, false) => return None,
        (true, true) => {
            (now.stage, now.left_s) = (Stage::Inside, inside_s);
            a.news.push((None, News::Burns(site.id.clone())));
        }
        _ => now.out_s += dt,
    }
    for (who, feet) in people {
        let within = site.holds(origin, *feet);
        let mine = &mut a.part_mut(*who).fire;
        let (is, news) = match mine.leaving {
            Leaving::No if began && within => (Leaving::Inside, None),
            Leaving::Inside if !within => (Leaving::Out, site.by_the_smoke(origin, *feet).then_some(News::Smoke)),
            Leaving::Out if site.meets(origin, *feet) => (Leaving::Counted, Some(News::Counted(now.out_s))),
            is => (is, None),
        };
        mine.leaving = is;
        a.news.extend(news.map(|n| (Some(*who), n)));
    }
    let how_many = |is: fn(Leaving) -> bool| a.people.values().filter(|p| is(p.fire.leaving)).count() as u32;
    let (inside, counted) = (how_many(|l| l != Leaving::No), how_many(|l| l == Leaving::Counted));
    let at_it = at_it(a);
    let f = now.fire.as_mut()?;
    (f.inside, f.counted) = (inside, counted);
    if !at_it {
        f.small_s = (f.small_s - dt).max(0.0);
    }
    // Nobody is sent away who is just putting it out.
    if f.out.is_none() && now.out_s >= site.crew_s && !at_it {
        f.out = Some(By::Crew);
        a.news.push((None, News::Doused(By::Crew)));
    }
    match f.out {
        // With nobody left aboard the crew hold it by themselves.
        _ if people.is_empty() => Some(Outcome::Crew),
        Some(_) if counted == inside => Some(Outcome::Cleared),
        _ if up && !began => Some(Outcome::CrewCleared),
        _ => None,
    }
}

/// Can what `mode` asks be done at all? Asked of data/attacks/jobs.ron when it is read.
pub(crate) fn wrong(jobs: &Jobs, mode: Fighting) -> Option<String> {
    let whole = jobs.dousing(mode).next().is_some() && jobs.jobs.iter().any(|j| j.does == Does::TakeBottle);
    (!whole).then(|| format!("no job takes the extinguisher, or puts out a pretended fire in {mode:?}"))
}
