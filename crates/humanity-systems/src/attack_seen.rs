//! WHERE A SERVER'S ATTACKERS ARE, twelve bytes each (alien invasions rung 5c, 2026-12-23;
//! docs/design/alien-invasions.md, section 10). The server makes one `Picture` of them at every step
//! (src/relay/handlers/attacks.rs) and sends each person near what they can see of it (`Picture::to`), as bytes, straight
//! down that person's own connection. Their game reads it (`Seen::read`) and draws the attackers a moment late,
//! by the server's clock (src/engine/attackers.rs), as it draws other people.
//!
//! WHAT ALWAYS HOLDS
//!   - One that is late is of no use to anybody: a person who falls behind is sent the newest, never the ones between.
//!     So nothing goes this way that has to arrive. That is `attack_told`'s and the news'.
//!   - Everything is counted from the attacked place's own corner, to the centimetre: every game has its home
//!     somewhere else, and two bytes reach 327 m.
//!   - What a computer sends is not trusted to be right: bytes that are not whole are no picture (`Seen::read`).

use std::collections::BTreeMap;

use glam::Vec3;
use humanity_core::ecs::components::{Dead, Health, Transform, Velocity};

use crate::ai::AboutTo;
use crate::attack_guns::GunNow;
use crate::attack_watch::Guard;
use crate::attacks::{Attack, BodyIs, Stage, Who};
use crate::hit_feel::{Hit, What};

/// The first byte of every message, so another kind can come this way later.
const KIND: u8 = 1;
/// Who is sent one: people this near it, metres. The nearest of them go at every step, and the rest at every
/// `REST_EVERY`th.
pub const SEEN_M: f32 = 250.0;
pub const NEAREST: usize = 30;
pub const REST_EVERY: u32 = 5;
/// Bytes: of what comes before the bodies, of a gun and of a body.
const HEAD: usize = 7;
const GUN: usize = 5;
const BODY: usize = 12;

/// What one is doing, as bits.
pub mod doing {
    /// Struck the door in this step.
    pub const AT_DOOR: u8 = 1;
    /// Struck somebody else than whoever this is sent to, who is told of theirs for sure (`News` and blows).
    pub const STRIKES: u8 = 2;
    /// Was struck, by the gun or by somebody else than whoever this is sent to.
    pub const STRUCK: u8 = 4;
    /// Lies dead.
    pub const DOWN: u8 = 8;
    /// And it was the one this is sent to who brought it down.
    pub const BY_YOU: u8 = 16;
    /// What it is about to do (`ai::AboutTo`): go for somebody, strike them, go home.
    pub const HUNTS: u8 = 32;
    pub const DRAWS_BACK: u8 = 64;
    pub const LEAVES: u8 = 128;
}

/// What it is about to do, and the same out of what was sent.
fn about(about: AboutTo) -> u8 {
    match about {
        AboutTo::Nothing => 0,
        AboutTo::Hunt => doing::HUNTS,
        AboutTo::Strike => doing::DRAWS_BACK,
        AboutTo::Leave => doing::LEAVES,
    }
}

pub fn about_to(sent: u8) -> AboutTo {
    let all = [AboutTo::Hunt, AboutTo::Strike, AboutTo::Leave];
    all.into_iter().find(|a| sent & about(*a) != 0).unwrap_or_default()
}

/// The places from this one on are the ship's watch's, by theirs among `Attacks::watch`.
pub const WATCH_FROM: u16 = 1000;

/// One attacker, or one of the watch, as one person sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeenBody {
    /// Its place among the attack's bodies.
    pub index: u16,
    /// Its feet, from the attacked place's corner; the way it faces, radians from +z towards +x; and how fast it goes that way.
    pub at: Vec3,
    pub facing: f32,
    pub speed: f32,
    /// How much of its health it has left, 0 to 1.
    pub health: f32,
    pub doing: u8,
}

/// A guard gun: the way it points (`GunNow`), and the last byte of how many rounds it has fired.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeenGun {
    pub yaw: f32,
    pub pitch: f32,
    pub fired: u8,
}

/// What one person is sent.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    /// Is every one of them in it that this person can see? Then any other is gone.
    pub whole: bool,
    /// The server's clock, milliseconds.
    pub at_ms: u32,
    /// Those that are switched on, in the order of their ids.
    pub guns: Vec<SeenGun>,
    pub bodies: Vec<SeenBody>,
}

impl Seen {
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEAD + self.guns.len() * GUN + self.bodies.len() * BODY);
        out.extend([KIND, self.whole as u8]);
        out.extend(self.at_ms.to_le_bytes());
        out.push(self.guns.len() as u8);
        // A turn is 62,832 ten-thousandths of a radian, half of it either way.
        let angle = |a: f32| ((wrapped(a) * 10_000.0).round() as i16).to_le_bytes();
        for g in &self.guns {
            out.extend(angle(g.yaw));
            out.extend(angle(g.pitch));
            out.push(g.fired);
        }
        for b in &self.bodies {
            out.extend(b.index.to_le_bytes());
            for v in b.at.to_array() {
                out.extend(((v * 100.0).round() as i16).to_le_bytes());
            }
            // 256 ways to face, so the last is next to the first.
            out.push((b.facing / std::f32::consts::TAU * 256.0).round().rem_euclid(256.0) as u8);
            // Only the dead have none.
            out.push(if b.health > 0.0 { (b.health * 255.0).ceil() as u8 } else { 0 });
            out.push((b.speed * 10.0).round() as u8);
            out.push(b.doing);
        }
        out
    }

    /// None when it is not one of these, or not a whole one.
    pub fn read(bytes: &[u8]) -> Option<Seen> {
        let (head, rest) = bytes.split_at_checked(HEAD)?;
        let guns = head[6] as usize * GUN;
        if head[0] != KIND || rest.len() < guns || (rest.len() - guns) % BODY != 0 {
            return None;
        }
        let (guns, bodies) = rest.split_at(guns);
        let two = |b: &[u8], i: usize| i16::from_le_bytes([b[i], b[i + 1]]) as f32;
        Some(Seen {
            whole: head[1] == 1,
            at_ms: u32::from_le_bytes([head[2], head[3], head[4], head[5]]),
            guns: guns.chunks_exact(GUN).map(|g| SeenGun { yaw: two(g, 0) / 10_000.0, pitch: two(g, 2) / 10_000.0, fired: g[4] }).collect(),
            bodies: bodies
                .chunks_exact(BODY)
                .map(|b| SeenBody {
                    index: u16::from_le_bytes([b[0], b[1]]),
                    at: Vec3::new(two(b, 2), two(b, 4), two(b, 6)) / 100.0,
                    facing: b[8] as f32 / 256.0 * std::f32::consts::TAU,
                    health: b[9] as f32 / 255.0,
                    speed: b[10] as f32 / 10.0,
                    doing: b[11],
                })
                .collect(),
        })
    }
}

/// The same way round, within half a turn either side of 0.
fn wrapped(a: f32) -> f32 {
    let turn = std::f32::consts::TAU;
    let a = a.rem_euclid(turn);
    if a > turn * 0.5 { a - turn } else { a }
}

/// Whom one struck in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum On {
    Door,
    Person(Who),
    /// One of the watch, or by one of them.
    Other,
}

/// One attacker, as it is.
#[derive(Debug, Clone, PartialEq)]
struct Whole {
    seen: SeenBody,
    struck: Vec<On>,
    /// Who struck it in this step: None is the gun.
    by: Vec<Option<Who>>,
    /// Who brought it down.
    felled: Option<Who>,
}

/// A blow of one of them on a person: whose, whom, and the share of a whole person's health.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blow {
    pub by: usize,
    pub on: Who,
    pub share: f32,
}

/// All of them at one step.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Picture {
    at_ms: u32,
    origin: Vec3,
    guns: Vec<SeenGun>,
    bodies: Vec<Whole>,
    pub blows: Vec<Blow>,
}

impl Picture {
    /// `now` as it is in `world`, with what was hit in this step. `origin` is the attacked place's corner, and `who`
    /// says whose body somebody's is.
    pub fn of(now: &Attack, world: &hecs::World, origin: Vec3, at_ms: u32, hits: &[Hit], who: impl Fn(hecs::Entity) -> Option<Who>) -> Picture {
        let index = |e: Option<hecs::Entity>| e.and_then(|e| now.bodies.iter().position(|b| b.entity == Some(e)));
        let mut p = Picture { at_ms, origin, guns: now.guns.values().map(|g| SeenGun { yaw: g.yaw, pitch: g.pitch, fired: g.fired as u8 }).collect(), ..Picture::default() };
        let mut at: BTreeMap<usize, usize> = BTreeMap::new();
        for (i, b) in now.bodies.iter().enumerate() {
            let Some(e) = b.entity.filter(|_| b.is != BodyIs::Gone) else { continue };
            let (Ok(t), Ok(h)) = (world.get::<&Transform>(e), world.get::<&Health>(e)) else { continue };
            let down = world.get::<&Dead>(e).is_ok();
            let ahead = t.rotation * Vec3::Z;
            let speed = world.get::<&Velocity>(e).map_or(0.0, |v| v.linear.length());
            at.insert(i, p.bodies.len());
            p.bodies.push(Whole {
                seen: SeenBody {
                    index: i as u16,
                    at: t.position - origin,
                    facing: crate::det_math::atan2(ahead.x, ahead.z),
                    speed: if down { 0.0 } else { speed },
                    health: if down { 0.0 } else { h.current / h.max.max(1.0) },
                    doing: if down { doing::DOWN } else { world.get::<&AboutTo>(e).map_or(0, |a| about(*a)) },
                },
                struck: Vec::new(),
                by: Vec::new(),
                felled: b.by.last().copied(),
            });
        }
        for h in hits {
            let (from, onto) = (index(h.by), index(h.struck));
            match h.what {
                What::DoorHit | What::DoorEaten => {
                    if let Some(w) = from.and_then(|i| at.get(&i)) {
                        p.bodies[*w].struck.push(On::Door);
                    }
                }
                What::Taken => {
                    if let (Some(i), Some(on)) = (from, h.struck.and_then(&who)) {
                        if let Some(w) = at.get(&i) {
                            p.bodies[*w].struck.push(On::Person(on));
                        }
                        p.blows.push(Blow { by: i, on, share: h.share });
                    }
                }
                What::Others => {
                    if let Some(w) = from.and_then(|i| at.get(&i)) {
                        p.bodies[*w].struck.push(On::Other);
                    }
                    if let Some(w) = onto.and_then(|i| at.get(&i)) {
                        p.bodies[*w].by.push(None);
                    }
                }
                What::Given | What::Shot => {
                    if let Some(w) = onto.and_then(|i| at.get(&i)) {
                        p.bodies[*w].by.push(h.by.and_then(&who));
                    }
                }
                _ => {}
            }
        }
        p
    }

    /// And the ship's watch, once the attackers are out: until then they stand where every game puts them by itself.
    pub fn and_the_watch(mut self, all: &[Guard], now: &Attack, world: &hecs::World, hits: &[Hit]) -> Picture {
        for (i, g) in all.iter().enumerate().filter(|(_, g)| g.way == now.way && now.stage != Stage::Warning && !now.drill) {
            let Some(e) = g.entity else { continue };
            let Ok(t) = world.get::<&Transform>(e) else { continue };
            let ahead = t.rotation * Vec3::Z;
            self.bodies.push(Whole {
                seen: SeenBody {
                    index: WATCH_FROM + i as u16,
                    at: t.position - self.origin,
                    facing: crate::det_math::atan2(ahead.x, ahead.z),
                    speed: world.get::<&Velocity>(e).map_or(0.0, |v| v.linear.length()),
                    health: 1.0,
                    doing: 0,
                },
                struck: hits.iter().filter(|h| h.what == What::Others && h.by == Some(e)).map(|_| On::Other).collect(),
                by: hits.iter().filter(|h| h.what == What::Others && h.struck == Some(e)).map(|_| None).collect(),
                felled: None,
            });
        }
        self
    }

    /// Is there nothing to see?
    pub fn is_empty(&self) -> bool {
        self.bodies.is_empty() && self.guns.is_empty()
    }

    /// What `who` is sent of it with their eye at `eye`, at the step of that number. None: nothing this time.
    pub fn to(&self, who: Who, eye: Vec3, step: u32) -> Option<Seen> {
        let whole = step % REST_EVERY == 0;
        let eye = eye - self.origin;
        let mut near: Vec<(f32, &Whole)> = self.bodies.iter().map(|b| (b.seen.at.distance(eye), b)).filter(|(d, _)| *d <= SEEN_M).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        if near.is_empty() && !whole {
            return None;
        }
        let all = near.len() <= NEAREST;
        if !(whole || all) {
            near.truncate(NEAREST);
        }
        let mine = |b: &&Whole| {
            let mut doing = b.seen.doing;
            for s in &b.struck {
                match s {
                    On::Door => doing |= doing::AT_DOOR,
                    On::Other => doing |= doing::STRIKES,
                    On::Person(p) if *p != who => doing |= doing::STRIKES,
                    On::Person(_) => {}
                }
            }
            if b.by.iter().any(|by| *by != Some(who)) {
                doing |= doing::STRUCK;
            }
            if b.seen.doing & doing::DOWN != 0 && b.felled == Some(who) {
                doing |= doing::BY_YOU;
            }
            SeenBody { doing, ..b.seen }
        };
        Some(Seen { whole: whole || all, at_ms: self.at_ms, guns: self.guns.clone(), bodies: near.iter().map(|(_, b)| mine(b)).collect() })
    }
}

/// The guns of a person's own game as the server's were at this picture: they turn there (`GunNow::toward`), and
/// `heard` is told of every one that has fired since.
pub fn guns(on: &mut BTreeMap<String, GunNow>, seen: &[SeenGun], mut heard: impl FnMut(&str)) {
    if on.len() != seen.len() {
        return; // One has just been switched on or off, and the word of it is still on its way.
    }
    for ((id, g), s) in on.iter_mut().zip(seen) {
        g.toward = Some((s.yaw, s.pitch));
        let new = s.fired.wrapping_sub(g.fired as u8);
        // Half of a byte back is an older word than what this game has.
        if new > 0 && new < 128 {
            g.fired += new as u32;
            g.since_s = 0.0;
            heard(id);
        }
    }
}

/// ONE OF A SERVER'S ATTACKERS in a person's own game, and its place among the attack's bodies. The server moves it
/// and judges what hurts it: here the behaviour system leaves it alone, and a blow is only felt, and asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theirs(pub usize);

#[cfg(test)]
#[path = "attack_seen_tests.rs"]
mod tests;
