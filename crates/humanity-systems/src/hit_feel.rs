//! HOW A HIT FEELS (alien invasions, 2026-12-23; docs/design/alien-invasions.md, section 14): what a
//! blow does to the picture, to the bodies and to the ear, worked out from the hits the game already
//! knows of. How much, how long and which sound are data: `data/combat/hit_feel.ron`.
//!
//! WHO SAYS THERE WAS A HIT. [`push`] puts one in the data store's [`KEY_HITS`] channel: the damage
//! pipeline (combat/mod.rs) for a hit given, taken or fatal, a swing that meets nothing, an attack's
//! blows on a door (attacks.rs), a drill's marks (ai/mod.rs). The engine takes them once a frame
//! (src/engine/hit_feel.rs) into a [`Feel`]. A server takes them after every step of an attack, to say who struck whom
//! (attack_seen.rs), and what of that this person's game is told comes back in here (src/engine/attackers.rs).
//!
//! ONLY THE PICTURE MOVES. [`Feel::shift`] is where the picture is drawn from, a few millimetres to a few
//! centimetres off the eye. Nothing here is told to the walk, the aim or the reach, and nothing here
//! turns the view.
//!
//! It is all for the person at this computer, and it runs on real seconds, whatever
//! speed the game's clock goes at.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use glam::Vec3;
use hecs::Entity;
use humanity_core::ecs::components::{AIBehavior, Creature, Dead, Transform};
use humanity_core::hot_reload::data_store::DataStore;
use serde::Deserialize;

use crate::det_math;

/// data/combat/hit_feel.ron and its key in the data store.
pub const FILE: &str = "combat/hit_feel.ron";
pub const KEY: &str = "hit_feel";
/// The hits since the engine last took them.
pub const KEY_HITS: &str = "hits";

/// More hits than this waiting means nobody is taking them.
const MOST_WAITING: usize = 64;
/// How many times a second the picture swings while it settles, along the blow and across it.
const SWINGS_HZ: (f32, f32) = (9.0, 13.0);
/// How far a heavy creature goes between two steps, for each metre of its body's side.
const STRIDE: f32 = 1.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    Small,
    Medium,
    Large,
}

/// What happened; data/combat/hit_feel.ron says each in words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Taken,
    Given,
    Missed,
    Died,
    /// A round of a guard gun lands on somebody.
    Shot,
    /// A blow between others: on a server's ship, or one of the ship's watch's.
    Others,
    DoorHit,
    /// Something eats at a door, which is hardly heard.
    DoorEaten,
    DoorGave,
    Step,
}

impl What {
    pub const ALL: [What; 10] = [What::Taken, What::Given, What::Missed, What::Died, What::Shot, What::Others, What::DoorHit, What::DoorEaten, What::DoorGave, What::Step];

    /// Is it a blow or a round on the body of somebody else, who may be made of something hard?
    pub fn on_a_body(self) -> bool {
        matches!(self, What::Given | What::Others | What::Shot)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SizeRow {
    pub id: Size,
    pub from_share: f32,
    pub shift_m: f32,
    pub lean_deg: f32,
    pub lighter: f32,
    pub seconds: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventRow {
    pub what: What,
    pub size: Option<Size>,
    pub shift: f32,
    /// Its own lean, whatever its size's.
    #[serde(default)]
    pub lean_deg: Option<f32>,
    pub after_s: f32,
    pub full_m: f32,
    pub gone_m: f32,
    pub heard: Option<String>,
    #[serde(default)]
    pub heard_with: Option<String>,
    pub mark_s: f32,
    pub says: Option<String>,
}

/// data/combat/hit_feel.ron; its own words say what each number is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HitFeel {
    pub most_shift_m: f32,
    pub most_cues: usize,
    pub heavy_kg: f32,
    pub sizes: Vec<SizeRow>,
    pub events: Vec<EventRow>,
    /// What a blow or a round on one of a species made from parts is heard as, by its family, instead of the event's own.
    #[serde(default)]
    pub heard_on: BTreeMap<String, String>,
}

impl HitFeel {
    /// From the file's bytes. A size or an event that is missing or there twice is refused, and so is an
    /// event with no second form beside its sound, which somebody who cannot hear would miss.
    pub fn from_ron(bytes: &[u8]) -> Result<HitFeel, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        let all: HitFeel = ron::from_str(text).map_err(|e| e.to_string())?;
        for id in [Size::Small, Size::Medium, Size::Large] {
            if all.sizes.iter().filter(|s| s.id == id).count() != 1 {
                return Err(format!("sizes: {id:?} must be there once"));
            }
        }
        for s in &all.sizes {
            if !(s.seconds > 0.0 && s.seconds <= 3.0 && s.shift_m >= 0.0 && (0.0..=45.0).contains(&s.lean_deg) && (0.0..=1.0).contains(&s.lighter)) {
                return Err(format!("{:?}: it must last up to 3 seconds, lean up to 45 degrees and lighten from 0 to 1", s.id));
            }
        }
        if !all.sizes.iter().any(|s| s.from_share <= 0.0) {
            return Err("sizes: one must start from 0, or a graze has none".to_string());
        }
        for what in What::ALL {
            if all.events.iter().filter(|e| e.what == what).count() != 1 {
                return Err(format!("events: {what:?} must be there once"));
            }
        }
        for e in &all.events {
            if e.says.is_none() && e.mark_s <= 0.0 {
                return Err(format!("{:?}: it needs a mark or words beside its sound, for somebody who cannot hear it", e.what));
            }
            if !(e.full_m >= 0.0 && e.gone_m > e.full_m && e.after_s >= 0.0 && e.after_s <= 2.0 && e.shift >= 0.0) {
                return Err(format!("{:?}: gone_m must be further than full_m, and after_s from 0 to 2", e.what));
            }
        }
        if !(all.most_shift_m >= 0.0 && all.most_shift_m <= 0.2) {
            return Err("most_shift_m: from 0 to 0.2 metres".to_string());
        }
        Ok(all)
    }

    pub fn event(&self, what: What) -> &EventRow {
        self.events.iter().find(|e| e.what == what).expect("from_ron has every event")
    }

    fn size(&self, e: &EventRow, share: f32) -> SizeRow {
        let by = |id| *self.sizes.iter().find(|s| s.id == id).expect("from_ron has every size");
        match e.size {
            Some(id) => by(id),
            None => *self.sizes.iter().filter(|s| s.from_share <= share).max_by(|a, b| a.from_share.total_cmp(&b.from_share)).unwrap_or(&self.sizes[0]),
        }
    }
}

/// One thing that happened, where the player's feet are measured (the home's metres).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub what: What,
    /// Where it landed.
    pub at: Vec3,
    /// Where it came from, when somebody or something struck it.
    pub from: Option<Vec3>,
    /// The share of full health it took, 0 to 1.
    pub share: f32,
    pub struck: Option<Entity>,
    pub by: Option<Entity>,
}

impl Hit {
    pub fn new(what: What, at: Vec3) -> Self {
        Self { what, at, from: None, share: 0.0, struck: None, by: None }
    }
}

/// Say that something was hit. Where nobody listens (a server) it does nothing.
pub fn push(data: &DataStore, hit: Hit) {
    if let Some(mut all) = data.get::<Mutex<Vec<Hit>>>(KEY_HITS).and_then(|m| m.lock().ok()) {
        if all.len() < MOST_WAITING {
            all.push(hit);
        }
    }
}

/// Where the player's feet are, else where `player` stands (walking does not move the entity, BUG-664).
pub fn player_at(world: &hecs::World, data: &DataStore, player: Entity) -> Vec3 {
    let feet = data.get::<Vec3>(crate::ai::PLAYER_FEET_KEY).copied();
    feet.or_else(|| world.get::<&Transform>(player).ok().map(|t| t.position)).unwrap_or_default()
}

/// A hit while it can be felt.
#[derive(Debug, Clone)]
struct Cue {
    hit: Hit,
    size: SizeRow,
    /// How strongly it reaches the player from where it is, 0 to 1.
    near: f32,
    shift_m: f32,
    lighter: f32,
    after_s: f32,
    mark_s: f32,
    /// Seconds since it was dealt; it lands at `after_s`.
    t: f32,
    /// Has it landed, and been heard?
    begun: bool,
    /// The way the blow goes, along the ground; and the way it moves the picture.
    way: Vec3,
    push: Vec3,
}

impl Cue {
    /// Seconds since it landed; under 0 while the arm is on its way.
    fn landed(&self) -> f32 {
        self.t - self.after_s
    }

    fn over(&self) -> bool {
        self.landed() >= self.size.seconds.max(self.mark_s)
    }

    /// What is left of it, 1 as it lands to 0.
    fn left(&self) -> f32 {
        if self.landed() < 0.0 { 0.0 } else { (1.0 - self.landed() / self.size.seconds).max(0.0) }
    }

    /// How much would be missed without it: a blow still on its way all of it, one that has faded to its
    /// mark nearly nothing.
    fn worth(&self) -> f32 {
        if self.begun { self.shift_m * self.left() } else { self.shift_m }
    }
}

/// A sound to play, how near its cause is, 0 to 1, and how fast it is played: 1 as it was made, less for a deeper one.
#[derive(Debug, Clone, PartialEq)]
pub struct Heard {
    pub id: String,
    pub near: f32,
    pub rate: f32,
}

impl Heard {
    /// As it was made.
    pub fn new(id: impl Into<String>, near: f32) -> Heard {
        Heard { id: id.into(), near, rate: 1.0 }
    }
}

/// Where something came from, for the mark at the edge of the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// The way to it from the player, along the ground.
    pub toward: Vec3,
    /// 1 as it lands, down to 0.
    pub strength: f32,
    pub what: What,
}

/// Every hit that can still be felt.
#[derive(Debug, Default)]
pub struct Feel {
    cues: Vec<Cue>,
    /// How far each heavy creature has come since its last step, and where it was.
    steps: HashMap<Entity, (Vec3, f32)>,
    /// What landed in the last step, for what is seen of it (engine/effects.rs).
    landed: Vec<Hit>,
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z).normalize_or_zero()
}

impl Feel {
    /// Is there nothing to feel?
    pub fn is_still(&self) -> bool {
        self.cues.is_empty()
    }

    /// What landed in the last [`Feel::step`].
    pub fn landed(&self) -> &[Hit] {
        &self.landed
    }

    /// Take the hits since the last frame, felt from `feet`.
    pub fn take(&mut self, hits: Vec<Hit>, data: &HitFeel, feet: Vec3) {
        for hit in hits {
            let row = data.event(hit.what);
            let mut size = data.size(row, hit.share);
            size.lean_deg = row.lean_deg.unwrap_or(size.lean_deg);
            let d = if hit.what == What::Taken { 0.0 } else { hit.at.distance(feet) };
            if d >= row.gone_m {
                continue;
            }
            let near = 1.0 - ((d - row.full_m) / (row.gone_m - row.full_m)).max(0.0);
            let way = flat(hit.at - hit.from.unwrap_or(hit.at));
            // Only what the player hits gets lighter: they do not see themselves.
            let lighter = if hit.what == What::Given { size.lighter } else { 0.0 };
            let push = if matches!(hit.what, What::Taken | What::Given | What::Died | What::Shot | What::Others) { way } else { flat(feet - hit.at) };
            self.cues.push(Cue { hit, size, near, shift_m: size.shift_m * row.shift * near, lighter, after_s: row.after_s, mark_s: row.mark_s, t: 0.0, begun: false, way, push });
            if self.cues.len() > data.most_cues {
                // The one that would be missed least, then the furthest off.
                let least = self.cues.iter().enumerate().min_by(|a, b| (a.1.worth(), a.1.near).partial_cmp(&(b.1.worth(), b.1.near)).unwrap_or(std::cmp::Ordering::Equal));
                if let Some((i, _)) = least {
                    self.cues.remove(i);
                }
            }
        }
    }

    /// `dt` real seconds on; `with` is whether the player has something in their hand, and `family` that of whoever was struck, if
    /// they are of a species made from parts. What is heard now.
    /// `may_flash` is asked before anybody gets lighter, once for all who do so together: the whole screen
    /// shares three flashes a second (src/renderer/flash_guard.rs), and after a no only the lightening is left out.
    pub fn step(&mut self, dt: f32, data: &HitFeel, with: bool, family: impl Fn(Entity) -> Option<String>, mut may_flash: impl FnMut() -> bool) -> Vec<Heard> {
        let mut heard = Vec::new();
        let mut answer = None;
        self.landed.clear();
        for c in &mut self.cues {
            c.t += dt;
            if c.begun || c.landed() < 0.0 {
                continue;
            }
            c.begun = true;
            self.landed.push(c.hit);
            let row = data.event(c.hit.what);
            let own = if with { row.heard_with.as_ref().or(row.heard.as_ref()) } else { row.heard.as_ref() };
            let hard = c.hit.struck.filter(|_| row.what.on_a_body() && !data.heard_on.is_empty()).and_then(&family).and_then(|f| data.heard_on.get(&f));
            heard.extend(hard.or(own).map(|id| Heard::new(id.clone(), c.near)));
            if c.lighter > 0.0 && c.hit.struck.is_some() && !*answer.get_or_insert_with(&mut may_flash) {
                c.lighter = 0.0;
            }
        }
        self.cues.retain(|c| !c.over());
        heard
    }

    /// How far off the eye the picture is drawn from, in the home's metres. `strength` is the person's
    /// Camera shake, 0 to 1; 0 with Reduce motion.
    pub fn shift(&self, data: &HitFeel, strength: f32) -> Vec3 {
        let mut all = Vec3::ZERO;
        for c in self.cues.iter().filter(|c| c.landed() >= 0.0 && c.shift_m > 0.0) {
            let along = if c.push == Vec3::ZERO { Vec3::Y } else { c.push };
            let across = if along == Vec3::Y { Vec3::X } else { Vec3::Y };
            let swing = |hz: f32| det_math::sin(c.landed() * hz * std::f32::consts::TAU);
            // Together never longer than 1: 0.9 squared and 0.4 squared are 0.97.
            all += (along * (0.9 * swing(SWINGS_HZ.0)) + across * (0.4 * swing(SWINGS_HZ.1))) * (c.shift_m * c.left() * c.left());
        }
        all.clamp_length_max(data.most_shift_m) * strength.clamp(0.0, 1.0)
    }

    /// Which way `who` leans and how far, radians: into a blow of their own, away from one they take.
    pub fn lean(&self, who: Entity) -> Option<(Vec3, f32)> {
        let arc = |x: f32| det_math::sin(x.clamp(0.0, 1.0) * std::f32::consts::PI);
        let all = self.cues.iter().filter_map(|c| {
            let share = if c.hit.by == Some(who) {
                // Furthest in as it lands.
                arc(c.t / (2.0 * c.after_s.max(0.05)))
            } else if c.hit.struck == Some(who) && c.landed() >= 0.0 {
                arc(c.landed() / c.size.seconds)
            } else {
                return None;
            };
            (c.way != Vec3::ZERO && share > 0.0).then_some((c.way, c.size.lean_deg.to_radians() * share))
        });
        all.max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// How much lighter `who` is, 0 to 1.
    pub fn lighter(&self, who: Entity) -> f32 {
        self.cues.iter().filter(|c| c.hit.struck == Some(who)).map(|c| c.lighter * c.left()).fold(0.0, f32::max)
    }

    /// The marks at the edge of the screen, seen from `feet`.
    pub fn marks(&self, feet: Vec3) -> Vec<Mark> {
        let shown = self.cues.iter().filter(|c| c.mark_s > 0.0 && c.landed() >= 0.0 && c.landed() < c.mark_s);
        shown
            .filter_map(|c| {
                let from = if c.hit.what == What::Taken { c.hit.from? } else { c.hit.at };
                let toward = flat(from - feet);
                (toward != Vec3::ZERO).then_some(Mark { toward, strength: 1.0 - c.landed() / c.mark_s, what: c.hit.what })
            })
            .collect()
    }

    /// The steps of everything heavy that is after somebody within hearing of `feet`.
    pub fn steps(&mut self, world: &hecs::World, data: &HitFeel, feet: Vec3) -> Vec<Hit> {
        let row = data.event(What::Step);
        let heavy = side_of(data.heavy_kg);
        let mut walking = HashMap::new();
        let mut hits = Vec::new();
        for (e, t, c, ai, dead, attacker) in world.query::<(Entity, &Transform, &Creature, &AIBehavior, Option<&Dead>, Option<&crate::attacks::Attacker>)>().iter() {
            let coming = attacker.is_some() || matches!(ai.state.as_str(), "hunting" | "attacking");
            if dead.is_some() || !coming || c.body_side < heavy || t.position.distance(feet) >= row.gone_m {
                continue;
            }
            let (was, gone) = self.steps.get(&e).copied().unwrap_or((t.position, 0.0));
            let mut gone = gone + was.distance(t.position);
            if gone >= STRIDE * c.body_side {
                gone = 0.0;
                hits.push(Hit::new(What::Step, t.position));
            }
            walking.insert(e, (t.position, gone));
        }
        self.steps = walking;
        hits
    }
}

/// The side of the body a creature this heavy is drawn with, metres (livestock.rs `body_side`).
fn side_of(kg: f32) -> f32 {
    det_math::cbrt(kg.max(0.1) / 1000.0)
}

#[cfg(test)]
#[path = "hit_feel_tests.rs"]
mod tests;
