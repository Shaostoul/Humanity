//! THE SHIP'S GUARD GUNS (alien invasions rung 4a, 2026-12-23; docs/design/alien-invasions.md, section 10):
//! a gun on a mount that turns two ways, over one way in. Which there are, where they hang, how fast they
//! turn and what a round does are data: `data/attacks/guns.ron`.
//!
//! WHAT ALWAYS HOLDS
//!   - It is off until a person switches it on at its cabinet, once there is a warning (`attack_jobs`,
//!     `Does::SwitchOn`), and off again when the attack is over: what it is doing is part of the attack.
//!   - It is a machine of the ship's (`machine`, a row of data/machines/ship.ron) on the ship's supply. Without
//!     power it stops where it is and fires nothing.
//!   - By itself it fires only at the bodies of the attack under way, so never at a person, a crew member or an
//!     animal. In a drill its rounds are paint: they mark a raider out and hurt nobody.
//!   - A wall or a shut door between it and somebody stops its fire (`ai::CreatureGround::between`).
//!   - By itself it does not fire while one of ours is in its line.
//!   - Somebody at its controls (`Hand`, rung 4b) turns it and fires it instead, and is quicker at it. Then nothing checks
//!     whom it points at (docs/design/game-modes.md, section 7): a round lands on whoever is in its way, and what it does
//!     to one of ours is Peaceful's or Combat's to say (harm.rs).
//!
//! LOOKED AFTER (rung 4c), with Settings > Gameplay > Fighting on Realistic: its rounds run out until somebody
//! loads it, it gets hot and rests, and it jams until somebody clears it (`GunNow::stuck`; the work is
//! `attack_jobs`' `Does::Load` and `Does::Clear`). On Forgiving none of that happens.
//!
//! `attacks::AttackSystem` calls `step` each step of an attack. The engine draws the gun where `GunNow` has it
//! turned to (src/engine/attack_guns.rs).

use std::sync::Mutex;

use glam::Vec3;
use humanity_core::ecs::components::{Creature, Health, MachineInstanceId, PowerConsumer, Transform};
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::ai;
use crate::attack_jobs::Fighting;
use crate::attacks::{who_is, Attack, Attacker, Body, BodyIs, Sound, Who};
use crate::combat::damage::{DamageEvent, DamageType};
use crate::harm::Harm;
use crate::hit_feel::{self, Hit, What};
use crate::people_blows::{self, Blow};
use crate::species::Shape;
use crate::{det_math, words};

/// data/attacks/guns.ron and its key in the data store.
pub const FILE: &str = "attacks/guns.ron";
pub const KEY: &str = "attack_guns";
/// It is on somebody when it points this near them, degrees.
const ON_THEM_DEG: f32 = 1.0;
/// How far up and down somebody at its controls can tip it, degrees.
const TIP_DEG: f32 = 80.0;
/// How far past one of ours its line has to go, metres, and how long it says that it held its fire, seconds.
const CLEAR_OF_OURS_M: f32 = 0.5;
const HELD_S: f32 = 1.5;
/// How tall and how wide a person is to a round, metres.
const PERSON_M: (f32, f32) = (1.8, 0.5);
/// Too hot, it rests until it is this much of it. And it can be loaded once this much of what it holds is left.
const COOL_ENOUGH: f32 = 0.5;
const LOW: f32 = 0.34;
/// What hitting somebody with it by hand teaches (data/skills/practice.json).
pub const HIT_PRACTICE: &str = "gun.hit";

/// data/attacks/guns.ron; its own words say what each number is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guns {
    pub guns: Vec<Gun>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gun {
    pub id: String,
    pub name: String,
    pub machine: String,
    pub way: String,
    /// (x, up, z): what it turns about, in the way's place.
    pub at: (f32, f32, f32),
    /// (x, up, z): what it looks at when it has nobody to look at.
    pub rests_on: (f32, f32, f32),
    /// (x, z): its cabinet on the wall, and where a person stands to work it.
    pub cabinet: (f32, f32),
    pub stand: (f32, f32),
    pub reach_m: f32,
    pub arc_deg: f32,
    pub turn_deg_s: f32,
    pub settle_s: f32,
    pub rounds: u32,
    pub apart_s: f32,
    pub every_s: f32,
    pub hand_every_s: f32,
    pub lens_deg: f32,
    pub damage: f32,
    pub spread_deg: f32,
    pub holds: u32,
    pub hot_after: u32,
    pub cools_s: f32,
    pub jams_after: u32,
    pub rests_w: f32,
    pub works_w: f32,
}

impl Gun {
    /// Seconds from the last round of a burst to the first of the next, when bursts come `every_s` apart.
    fn pause_s(&self, every_s: f32) -> f32 {
        every_s - self.apart_s * (self.rounds - 1) as f32
    }

    /// The way it looks at rest.
    fn ahead(&self) -> (f32, f32) {
        let v = |p: (f32, f32, f32)| Vec3::new(p.0, p.1, p.2);
        toward(v(self.at), v(self.rests_on))
    }

    /// (yaw, pitch), or the nearest to it that its mount can turn to.
    pub fn within(&self, (yaw, pitch): (f32, f32)) -> (f32, f32) {
        let (ahead, arc, tip) = (self.ahead().0, self.arc_deg.to_radians(), TIP_DEG.to_radians());
        (ahead + round(ahead, yaw).clamp(-arc, arc), pitch.clamp(-tip, tip))
    }
}

impl Guns {
    /// The guns from their file's bytes. One that could never fire, or would never stop, is refused.
    pub fn from_ron(bytes: &[u8]) -> Result<Guns, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        let all: Guns = ron::from_str(text).map_err(|e| e.to_string())?;
        for g in &all.guns {
            let over_0 = [g.reach_m, g.turn_deg_s, g.apart_s, g.every_s, g.hand_every_s, g.damage, g.cools_s].into_iter().all(|n| n > 0.0 && n.is_finite());
            let at_least_0 = [g.settle_s, g.spread_deg, g.rests_w, g.works_w].into_iter().all(|n| n >= 0.0 && n.is_finite());
            let some = g.holds > 0 && g.hot_after > 0 && g.jams_after > 0;
            if !(over_0 && at_least_0 && some && (1..=20).contains(&g.rounds) && g.arc_deg > 0.0 && g.arc_deg <= 180.0 && g.spread_deg < 45.0 && (5.0..=120.0).contains(&g.lens_deg)) {
                return Err(format!("{}: a number no gun could work with", g.id));
            }
            if g.apart_s * g.rounds as f32 > g.every_s.min(g.hand_every_s) {
                return Err(format!("{}: its rounds take longer than the time between two bursts", g.id));
            }
        }
        Ok(all)
    }

    pub fn get(&self, id: &str) -> Option<&Gun> {
        self.guns.iter().find(|g| g.id == id)
    }

    /// The guns over `way`.
    pub fn over<'a>(&'a self, way: &'a str) -> impl Iterator<Item = &'a Gun> {
        self.guns.iter().filter(move |g| g.way == way)
    }
}

/// Somebody at a gun's controls: the way they want it to point, as `GunNow` has it, and whether they ask for a burst.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Hand {
    pub who: Who,
    pub yaw: f32,
    pub pitch: f32,
    pub fire: bool,
}

/// How one gun stands in the attack under way; there from when it is switched on.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GunNow {
    /// The way it points, radians: turned about the upright from +z towards +x, and up from level.
    pub yaw: f32,
    pub pitch: f32,
    /// Seconds it has been on the one it follows, and until it can fire again.
    pub on_s: f32,
    pub next_s: f32,
    /// Rounds of this burst still to come.
    pub to_come: u32,
    /// Seconds since it last fired a round.
    pub since_s: f32,
    pub fired: u32,
    pub hits: u32,
    /// Rounds left in it; how hot it is, 1 too hot; is it resting until it is cooler; and does it jam.
    pub left: u32,
    pub heat: f32,
    pub resting: bool,
    pub jammed: bool,
    /// Rounds until it jams next, once that is drawn, and how many steps of clearing it are done.
    pub jams_in: Option<u32>,
    pub steps: u32,
    /// Is there room for more rounds than are left in it?
    pub low: bool,
    /// Has it power? Asked every step.
    pub powered: bool,
    /// The one it follows, by its place among the attack's bodies.
    #[serde(skip)]
    pub follows: Option<usize>,
    /// Whoever is at its controls, said anew for each step by what reads their hands; else it guards by itself.
    #[serde(skip)]
    pub hand: Option<Hand>,
    /// And who was in the last step: one person at a time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manned: Option<Who>,
    /// Seconds left to say that it did not fire because one of ours was in its line.
    pub held_s: f32,
    /// Where a server's points, by its last picture (`attack_seen::guns`): a person's own game turns it there.
    #[serde(skip)]
    pub toward: Option<(f32, f32)>,
}

/// How long a gun takes to come back from the kick of a round, seconds.
const KICK_S: f32 = 0.09;

impl GunNow {
    /// How far it is still kicked back by the last round it fired, 1 as it fires down to 0.
    pub fn kick(&self) -> f32 {
        if self.fired == 0 { 0.0 } else { (1.0 - self.since_s / KICK_S).clamp(0.0, 1.0) }
    }

    /// Turn towards (yaw, pitch), `most` radians at the most; what was left of the way before.
    fn turn(&mut self, (yaw, pitch): (f32, f32), most: f32) -> f32 {
        let (dy, dp) = (round(self.yaw, yaw), pitch - self.pitch);
        self.yaw += dy.clamp(-most, most);
        self.pitch += dp.clamp(-most, most);
        dy.abs().max(dp.abs())
    }

    /// `dt` seconds in a person's own game, for one that is a server's: it turns to where that has it, a little faster
    /// than it can, so it is never left behind. Under this person's own hand it turns to where they want it at once, as
    /// the server's will.
    pub(crate) fn play(&mut self, gun: Option<&Gun>, dt: f32) {
        self.since_s += dt;
        self.held_s = (self.held_s - dt).max(0.0);
        let hand = self.hand.take();
        let Some(gun) = gun else { return };
        let most = gun.turn_deg_s.to_radians() * dt;
        if let Some(h) = hand.filter(|_| self.powered) {
            self.turn(gun.within((h.yaw, h.pitch)), most);
        } else if let Some(to) = self.toward {
            self.turn(to, most * 1.5);
        }
    }

    /// Can it not fire for want of somebody looking after it?
    fn stuck(&self) -> bool {
        self.left == 0 || self.resting || self.jammed
    }

    /// `dt` seconds of cooling. On Forgiving it needs nobody, whatever it needed before.
    fn cool(&mut self, gun: &Gun, mode: Fighting, dt: f32) {
        self.heat = (self.heat - dt / gun.cools_s).max(0.0);
        self.resting &= self.heat > COOL_ENOUGH;
        if mode == Fighting::Forgiving {
            (self.left, self.resting, self.jammed, self.steps) = (gun.holds, false, false, 0);
        }
        self.low = self.left as f32 <= gun.holds as f32 * LOW;
        if self.stuck() {
            self.to_come = 0;
        }
    }

    /// A round has left it, and somebody has to look after it: one fewer, warmer, and perhaps jammed.
    fn wear(&mut self, gun: &Gun, mut roll: impl FnMut() -> f32) {
        self.left = self.left.saturating_sub(1);
        self.heat += 1.0 / gun.hot_after as f32;
        self.resting |= self.heat >= 1.0;
        // Somewhere between half and one and a half times as many as it does on the whole.
        let left = self.jams_in.unwrap_or_else(|| (gun.jams_after as f32 * (0.5 + roll())).round().max(1.0) as u32) - 1;
        self.jams_in = (left > 0).then_some(left);
        self.jammed |= left == 0;
        if self.stuck() {
            self.to_come = 0;
        }
    }

    /// Somebody has loaded it, or cleared the jam in it.
    pub(crate) fn load(&mut self, gun: &Gun) {
        (self.left, self.low) = (gun.holds, false);
    }
    pub(crate) fn clear(&mut self) {
        (self.jammed, self.steps) = (false, 0);
    }

    /// One round leaves it, and the next is due after what `every_s` leaves.
    fn fire(&mut self, gun: &Gun, every_s: f32) {
        self.to_come -= 1;
        self.fired += 1;
        self.since_s = -self.next_s;
        self.next_s += if self.to_come > 0 { gun.apart_s } else { gun.pause_s(every_s) };
    }
}

/// How a guard gun is, for whoever looks at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GunIs {
    Off,
    On,
    /// Switched on, but nothing feeds it.
    NoPower,
    /// It has no rounds left, it is too hot, or it is jammed.
    Empty,
    Hot,
    Jammed,
}

impl GunIs {
    /// The words that say so, with {{gun}} for its name; none for one that is off, which each place says its own way.
    pub fn says(self) -> Option<&'static str> {
        match self {
            GunIs::Off => None,
            GunIs::On => Some("attack.gun_on"),
            GunIs::NoPower => Some("attack.gun_no_power"),
            GunIs::Empty => Some("attack.gun_empty"),
            GunIs::Hot => Some("attack.gun_hot"),
            GunIs::Jammed => Some("attack.gun_jammed"),
        }
    }

    pub fn of(now: Option<&GunNow>) -> GunIs {
        match now {
            None => GunIs::Off,
            Some(g) if !g.powered => GunIs::NoPower,
            Some(g) if g.jammed => GunIs::Jammed,
            Some(g) if g.left == 0 => GunIs::Empty,
            Some(g) if g.resting => GunIs::Hot,
            Some(_) => GunIs::On,
        }
    }
}

/// Turned to look from `from` at `to`: (yaw, pitch), radians.
pub fn toward(from: Vec3, to: Vec3) -> (f32, f32) {
    let d = to - from;
    (det_math::atan2(d.x, d.z), det_math::atan2(d.y, Vec3::new(d.x, 0.0, d.z).length()))
}

/// The way (yaw, pitch) points.
pub fn way_of((yaw, pitch): (f32, f32)) -> Vec3 {
    let flat = det_math::cos(pitch);
    Vec3::new(det_math::sin(yaw) * flat, det_math::sin(pitch), det_math::cos(yaw) * flat)
}

/// How far along the line from `from` the way `dir` points it meets a ball of `half` metres about `to`.
fn met(from: Vec3, dir: Vec3, to: Vec3, half: f32) -> Option<f32> {
    let along = (to - from).dot(dir);
    (along > 0.0 && (to - from - dir * along).length() <= half).then_some(along)
}

/// The same for a body that stands with its feet at `feet`, `tall` and `wide` metres.
fn meets(from: Vec3, dir: Vec3, feet: Vec3, tall: f32, wide: f32) -> Option<f32> {
    let half = wide * 0.5;
    let balls = ((tall - wide) / half).ceil().max(0.0) as usize;
    let up = |i: usize| half + (tall - wide).max(0.0) * i as f32 / balls.max(1) as f32;
    (0..=balls).filter_map(|i| met(from, dir, feet + Vec3::Y * up(i), half)).min_by(f32::total_cmp)
}

/// The shortest way round from one direction to another, radians.
fn round(from: f32, to: f32) -> f32 {
    let turn = std::f32::consts::TAU;
    let d = (to - from).rem_euclid(turn);
    if d > turn * 0.5 { d - turn } else { d }
}

/// The share of its rounds that hit something `side` metres across, `far` metres off, when they spread
/// by `spread_deg` either way: how much of the spread the body fills.
pub fn hit_share(side: f32, far: f32, spread_deg: f32) -> f32 {
    let spread = far * det_math::tan(spread_deg.to_radians());
    let half = side * 0.5;
    if spread <= half { 1.0 } else { det_math::powi(half / spread, 2) }
}

/// A machine of the ship's that somebody works in an attack: does it have power, and what does it draw from now on? One that is not in the
/// world (a household whose file leaves the ship's machines out) has none.
pub(crate) fn power(world: &hecs::World, machine: &str, draws_w: f32) -> bool {
    let mut q = world.query::<(&MachineInstanceId, &mut PowerConsumer)>();
    let found = q.iter().find(|(id, _)| id.0 == machine);
    found.is_some_and(|(_, c)| {
        c.draw_watts = draws_w;
        c.enabled
    })
}

/// Every gun over the way `now` comes by, one step on. `goal` is the door it keeps; `place` turns a point
/// (x, up, z) of the way's place into the home's metres; `roll` draws a number from 0 to 1. What is heard
/// goes to `sounds`, and whom of ours a round hit that somebody aimed, to `on_ours`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step(now: &mut Attack, guns: &Guns, goal: Vec3, place: impl Fn((f32, f32, f32)) -> Option<Vec3>, world: &hecs::World, data: &DataStore, mode: Fighting, dt: f32, sounds: &mut Vec<(Sound, Vec3)>, on_ours: &mut Vec<Blow>, mut roll: impl FnMut() -> f32) {
    let ground = data.get::<ai::CreatureGround>(ai::CreatureGround::KEY);
    for gun in guns.guns.iter().filter(|g| g.way == now.way) {
        let (Some(at), Some(rest)) = (place(gun.at), place(gun.rests_on)) else { continue };
        let Some(mut g) = now.guns.remove(&gun.id) else { continue };
        g.powered = power(world, &gun.machine, gun.works_w);
        g.next_s -= dt;
        g.since_s += dt;
        g.held_s = (g.held_s - dt).max(0.0);
        let hand = g.hand.take();
        g.manned = hand.map(|h| h.who);
        g.cool(gun, mode, dt);
        let cared_for = mode == Fighting::Realistic;
        if g.powered {
            let most = gun.turn_deg_s.to_radians() * dt;
            let middle = |b: &Body| {
                let side = b.entity.and_then(|e| world.get::<&Creature>(e).ok().map(|c| c.body_side)).unwrap_or(0.5);
                let up = b.entity.and_then(|e| world.get::<&Shape>(e).ok().map(|s| s.middle())).unwrap_or(Shape::ANIMAL.middle());
                (Vec3::from_array(b.at) + Vec3::Y * side * up, side)
            };
            // Under the gun, on the floor they stand on: what is asked is whether a wall is between.
            let walled = |p: Vec3| ground.is_some_and(|w| w.between(Vec3::new(at.x, p.y, at.z), p));
            let sees = |b: &Body| {
                let (to, _) = middle(b);
                b.is == BodyIs::Here
                    && !b.out
                    && b.entity.is_some()
                    && at.distance(to) <= gun.reach_m
                    && round(toward(at, rest).0, toward(at, to).0).abs() <= gun.arc_deg.to_radians()
                    && !walled(Vec3::from_array(b.at))
            };
            // Everybody of ours, the people and every animal: who, where their feet are, how tall and how wide.
            let ours = || {
                let people = ai::people(world, data).into_iter().map(|(e, feet)| (e, feet, PERSON_M.0, PERSON_M.1));
                let mut q = world.query::<(hecs::Entity, &Transform, &Creature)>().without::<&Attacker>();
                let animals = q.iter().map(|(e, t, c)| (e, t.position, c.body_side, c.body_side));
                people.chain(animals).collect::<Vec<_>>()
            };
            // Does the badge of one of them say that it could hit them, nearer than `far` the way `dir` points?
            let ours_in = |dir: Vec3, far: f32| {
                let hit = |(_, p, tall, _): (hecs::Entity, Vec3, f32, f32)| met(at, dir, p + Vec3::Y * tall * 0.5, tall * 0.5 + CLEAR_OF_OURS_M).is_some_and(|m| m < far) && !walled(p);
                ours().into_iter().any(hit)
            };
            if let Some(h) = hand {
                if g.follows.take().is_some() {
                    (g.on_s, g.to_come) = (0.0, 0);
                }
                g.turn(gun.within((h.yaw, h.pitch)), most);
                if h.fire && g.to_come == 0 && g.next_s <= 0.0 && !g.stuck() {
                    g.to_come = gun.rounds;
                }
                while g.to_come > 0 && g.next_s <= 0.0 {
                    let dir = way_of((g.yaw, g.pitch));
                    g.fire(gun, gun.hand_every_s);
                    if cared_for {
                        g.wear(gun, &mut roll);
                    }
                    sounds.push((Sound::Shot, at));
                    // Anywhere in the round spot its rounds spread over.
                    let off = det_math::tan(gun.spread_deg.to_radians()) * roll().sqrt();
                    let turn = std::f32::consts::TAU * roll();
                    let side = dir.cross(Vec3::Y).normalize_or_zero();
                    let flies = (dir + side * off * det_math::cos(turn) + side.cross(dir) * off * det_math::sin(turn)).normalize();
                    let struck = now.bodies.iter().enumerate().filter(|(_, b)| sees(b)).filter_map(|(i, b)| {
                        let (to, side) = middle(b);
                        met(at, flies, to, side * 0.5).map(|far| (far, i))
                    });
                    let struck = struck.min_by(|a, b| a.0.total_cmp(&b.0));
                    // One of ours who stands nearer is hit instead, where the walls are known.
                    let far = struck.map_or(gun.reach_m, |s| s.0);
                    let nearer = |(e, p, tall, wide): (hecs::Entity, Vec3, f32, f32)| {
                        let who = who_is(world, e);
                        let m = meets(at, flies, p, tall, wide).filter(|m| *m < far && who != Some(h.who) && ground.is_some() && !walled(p))?;
                        Some((m, e, p, who))
                    };
                    if let Some((_, e, p, on)) = ours().into_iter().filter_map(nearer).min_by(|a, b| a.0.total_cmp(&b.0)) {
                        match on {
                            Some(on) => on_ours.push(Blow { on, by: h.who, share: gun.damage / people_blows::WHOLE, kind: DamageType::Kinetic, cuts: true, hurts: !now.drill }),
                            None => strike_animal(e, p, gun, at, !now.drill && Harm::from_store(data) == Harm::Combat, data),
                        }
                    } else if let Some((_, i)) = struck {
                        g.hits += 1;
                        strike(&now.bodies[i], now.drill, gun, at, world, data);
                        now.bodies[i].struck_by(h.who);
                        crate::skills::practice(data, HIT_PRACTICE, None);
                    }
                }
                g.next_s = g.next_s.max(0.0);
                now.guns.insert(gun.id.clone(), g);
                continue;
            }
            let kept = g.follows.filter(|i| now.bodies.get(*i).is_some_and(sees));
            let follows = kept.or_else(|| {
                let far = |b: &Body| Vec3::from_array(b.at).distance(goal);
                now.bodies.iter().enumerate().filter(|(_, b)| sees(b)).min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(i, _)| i)
            });
            if follows != g.follows {
                (g.follows, g.on_s, g.to_come) = (follows, 0.0, 0);
            }
            let aim = follows.map(|i| middle(&now.bodies[i]));
            let on = g.turn(toward(at, aim.map_or(rest, |a| a.0)), most) - most <= ON_THEM_DEG.to_radians();
            if let (Some(i), Some((to, side)), true) = (follows, aim, on) {
                g.on_s += dt;
                // Every round that is due by now, so it fires as fast in long steps as in short ones.
                while g.on_s >= gun.settle_s && g.next_s <= 0.0 && !g.stuck() {
                    if ours_in((to - at).normalize_or_zero(), at.distance(to)) {
                        (g.to_come, g.held_s) = (0, HELD_S);
                        break;
                    }
                    if g.to_come == 0 {
                        g.to_come = gun.rounds;
                    }
                    g.fire(gun, gun.every_s);
                    if cared_for {
                        g.wear(gun, &mut roll);
                    }
                    sounds.push((Sound::Shot, at));
                    if roll() < hit_share(side, at.distance(to), gun.spread_deg) {
                        g.hits += 1;
                        strike(&now.bodies[i], now.drill, gun, at, world, data);
                    }
                }
            } else {
                g.on_s = 0.0;
            }
        }
        // Rounds it could not fire are not saved up.
        g.next_s = g.next_s.max(0.0);
        now.guns.insert(gun.id.clone(), g);
    }
}

/// One round lands: it hurts an attacker, and marks a raider.
fn strike(who: &Body, drill: bool, gun: &Gun, from: Vec3, world: &hecs::World, data: &DataStore) {
    let Some(e) = who.entity else { return };
    let whole = world.get::<&Health>(e).map_or(gun.damage, |h| h.max);
    let share = if drill { ai::PRACTICE_SHARE } else { gun.damage / whole.max(1.0) };
    hit_feel::push(data, Hit { from: Some(from), share, struck: Some(e), ..Hit::new(What::Shot, Vec3::from_array(who.at)) });
    if drill {
        if let Ok(mut r) = world.get::<&mut ai::Raider>(e) {
            r.struck = true;
        }
        return;
    }
    if let Some(Ok(mut all)) = data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").map(|m| m.lock()) {
        let source_name = Some(words::t_dyn(&gun.name).to_string());
        all.push((e.to_bits().into(), DamageEvent { damage_type: DamageType::Kinetic, amount: gun.damage, source_name, source_is_player: false, by: None, with: None }));
    }
}

/// One round lands on an animal of ours, and takes something from it if it `hurts`.
fn strike_animal(e: hecs::Entity, at: Vec3, gun: &Gun, from: Vec3, hurts: bool, data: &DataStore) {
    hit_feel::push(data, Hit { from: Some(from), share: ai::PRACTICE_SHARE, struck: Some(e), ..Hit::new(What::Shot, at) });
    if let Some(Ok(mut all)) = data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").filter(|_| hurts).map(|m| m.lock()) {
        all.push((e.to_bits().into(), DamageEvent { damage_type: DamageType::Kinetic, amount: gun.damage, source_name: None, source_is_player: false, by: None, with: None }));
    }
}

/// Every gun draws no more than its standby again: nothing is under way.
pub(crate) fn rest(world: &hecs::World, data: &DataStore) {
    for gun in data.get::<Guns>(KEY).iter().flat_map(|g| &g.guns) {
        power(world, &gun.machine, gun.rests_w);
    }
}

/// How `gun` is as somebody switches it on: at rest, looking down the way it guards, and as the crew keep it, full,
/// cold and clean.
pub fn switched_on(gun: &Gun) -> GunNow {
    let (yaw, pitch) = gun.ahead();
    GunNow { yaw, pitch, left: gun.holds, ..GunNow::default() }
}

#[cfg(test)]
#[path = "attack_guns_tests.rs"]
mod tests;
