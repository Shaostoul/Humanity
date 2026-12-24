//! A PART OF THE SHIP LOST AND TAKEN BACK (alien invasions rung 7a, 2026-12-23; docs/design/alien-invasions.md, sections
//! 3.4 and 10). A kind that came for somewhere to nest does not leave by itself. Where nobody of ours is in the section behind
//! the door when their time inside is up, it is theirs: its doors shut, its lamps are out and they build their nests in it.
//! Which section, its doors, where they nest and how long are data: `section` of a way in, `data/attacks/ways_in.ron`.
//!
//! WHAT ALWAYS HOLDS
//!   - While one of ours stands in a section it is not lost. In a drill nothing is.
//!   - It can be taken back whenever anybody likes, and nobody has to: the crew do it after a while (`Section::crew_h`).
//!   - It is a part of the ship's own, never a home, and never the only way to anywhere.
//!   - They stay in there. One that sees somebody through an open door does not come out after them.
//!   - What they leave is cleaned either way, by whoever likes or by the crew. Until then its lamps are out.
//!
//! It is one more step of an attack (`attacks::Stage::Held`), so they notice, dread and are fought in there as anywhere
//! else, and it is saved and sent as the rest of an attack is.

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::attack_news::News;
use crate::attacks::{Attack, AttackGround, Attacks, BodyIs, Way, Ways};

/// How long a door somebody has opened stays open, seconds.
pub(crate) const OPEN_S: f32 = 8.0;
/// How far past its walls they still go for somebody: whoever stands in one of its doorways, metres.
const DOORWAY_M: f32 = 1.0;
/// How far above or below its floor is still in it, metres.
const STOREY_M: f32 = 2.0;

/// The section behind a way in; the file says what each line is. Points are (x, z) in the way's own place.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub place: String,
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub doors: Vec<(f32, f32)>,
    pub middle: (f32, f32),
    pub nests: Vec<(f32, f32)>,
    pub nest_s: f32,
    pub crew_h: f32,
    pub clean_min: f32,
}

impl Section {
    /// What is wrong with it, if anything is: a number that is not one, or a place that is not in it.
    pub(crate) fn wrong(&self) -> bool {
        let within = |p: &(f32, f32)| p.0 > self.from.0 && p.0 < self.to.0 && p.1 > self.from.1 && p.1 < self.to.1;
        !([self.nest_s, self.crew_h, self.clean_min].iter().all(|v| v.is_finite() && *v > 0.0) && within(&self.middle) && self.nests.iter().all(within))
    }

    /// Its two corners, where its place stands at `origin`.
    pub fn corners(&self, origin: Vec3) -> (Vec2, Vec2) {
        let at = |p: (f32, f32)| Vec2::new(origin.x + p.0, origin.z + p.1);
        (at(self.from), at(self.to))
    }

    /// Is `at`, a point on its floor in its place's own metres, in it?
    pub(crate) fn has(&self, at: Vec2) -> bool {
        at.cmpgt(self.from.into()).all() && at.cmplt(self.to.into()).all()
    }

    /// Is the point `at` in it, on its floor or over it?
    pub fn holds(&self, origin: Vec3, at: Vec3) -> bool {
        let ((a, b), p) = (self.corners(origin), Vec2::new(at.x, at.z));
        p.cmpgt(a).all() && p.cmplt(b).all() && (at.y - origin.y).abs() < STOREY_M
    }

    /// Where they keep to, corner to corner: it and its doorways.
    pub(crate) fn kept_to(&self, origin: Vec3) -> (Vec2, Vec2) {
        let (a, b) = self.corners(origin);
        (a - DOORWAY_M, b + DOORWAY_M)
    }
}

/// A nest they built, until it has been cleaned away.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nest {
    pub way: String,
    /// Which of the section's `nests` it is.
    pub spot: usize,
    /// How many steps of cleaning it a person has done.
    pub steps: u32,
    /// Seconds until the crew have done it, once the section is ours again.
    pub cleaned_in_s: f64,
}

/// The section `now` would keep: the one behind its way in, when it is a real one and their kind stays.
pub fn kept<'a>(now: &Attack, way: &'a Way) -> Option<&'a Section> {
    way.section.as_ref().filter(|_| !now.drill && now.kind.as_ref().is_some_and(|k| k.stays))
}

/// Is nobody in it but them? `watch` is where the feet of the crew on watch are.
pub(crate) fn is_theirs(now: &Attack, way: &Way, s: &Section, ground: &AttackGround, watch: &[Vec3]) -> bool {
    let Some(origin) = ground.places.get(&way.zone) else { return false };
    now.bodies.iter().any(|b| b.is == BodyIs::Here && s.holds(*origin, Vec3::from_array(b.at))) && !ground.people.iter().map(|(_, feet)| feet).chain(watch).any(|feet| s.holds(*origin, *feet))
}

/// `dt` seconds more of them in there, `at_it` if one of them is at work: a nest each `nest_s` seconds, one after another,
/// and `all` of them once their time is up.
pub(crate) fn nest(now: &mut Attack, nests: &mut Vec<Nest>, s: &Section, at_it: bool, all: bool, dt: f32) {
    if at_it {
        now.nest_s += dt;
    }
    let built = if all { s.nests.len() } else { ((now.nest_s / s.nest_s) as usize).min(s.nests.len()) };
    for spot in 0..built {
        if !nests.iter().any(|n| n.way == now.way && n.spot == spot) {
            // The crew clean them one after another too.
            nests.push(Nest { way: now.way.clone(), spot, steps: 0, cleaned_in_s: f64::from(s.clean_min) * 60.0 * (spot + 1) as f64 });
        }
    }
}

impl Attack {
    /// The doors somebody opened, `dt` seconds later.
    pub(crate) fn doors_shut_again(&mut self, dt: f32) {
        self.open.retain(|_, left_s| {
            *left_s -= dt;
            *left_s > 0.0
        });
    }
}

impl Attacks {
    /// Is the section behind the way in `way` theirs now?
    pub fn is_lost(&self, way: &str) -> bool {
        self.now.as_ref().is_some_and(|n| n.lost && n.way == way)
    }

    /// The sections out of use: those that are theirs, and those with a nest left in them.
    pub fn out_of_use<'a>(&'a self, ways: &'a Ways) -> impl Iterator<Item = (&'a Way, &'a Section)> {
        let out = move |w: &&Way| self.is_lost(&w.id) || self.nests.iter().any(|n| n.way == w.id);
        ways.ways.iter().filter(out).filter_map(|w| Some((w, w.section.as_ref()?)))
    }

    /// `dt` seconds more of the crew's own clock for each nest in a section that is ours again.
    pub(crate) fn nests_wait(&mut self, dt: f64) {
        let lost = self.now.as_ref().filter(|n| n.lost).map(|n| n.way.clone());
        self.nests.iter_mut().filter(|n| Some(&n.way) != lost.as_ref()).for_each(|n| n.cleaned_in_s -= dt);
    }

    /// One nest is gone. With the last one of its section that is in use again.
    pub(crate) fn cleaned(&mut self, way: &str, spot: usize) {
        self.nests.retain(|n| !(n.way == way && n.spot == spot));
        if !self.nests.iter().any(|n| n.way == way) {
            self.news.push((None, News::Cleaned(way.to_string())));
        }
    }

    /// The crew have got round to those whose time is up.
    pub(crate) fn crew_clean(&mut self) {
        while let Some((way, spot)) = self.nests.iter().find(|n| n.cleaned_in_s <= 0.0 && !self.is_lost(&n.way)).map(|n| (n.way.clone(), n.spot)) {
            self.cleaned(&way, spot);
        }
    }
}
