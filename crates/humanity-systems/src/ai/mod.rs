//! AI system — behavior state machine for NPCs and creatures.
//!
//! Queries entities with `AIBehavior + Transform + Health` and runs a simple
//! state machine driven by `behavior_type`.
//!
//! Since 2026-12-22 (alien invasions rung 1, docs/design/alien-invasions.md section 10) a creature
//! after something walks the crowd's paths to it (`hunt`), cannot pass a wall or a shut door, bites
//! only what it can reach with nothing between, and moves at its own species' speed, never faster
//! than the player can run. `aggressive` and `guard` creatures fight whoever is on another SIDE
//! (`Faction`): the player and the crew are the ship's (`SHIP_SIDE`), and an attacker is one
//! because it was put on the attackers' side (`make_attacker`), never because of its species.
//!
//! Registered live in v0.761 (combat arc increment 2). Predators now count
//! the PLAYER as prey, the `attacking` state lands real bites through the
//! `damage_events` channel (CombatSystem resolves mitigation/death/loot),
//! and the system integrates its own movement (position += velocity * dt)
//! so hostiles actually close distance.
//!
//! The behaviour-tree and flow-field stubs that used to sit beside this file (types with no
//! evaluator, no caller and data files that never existed) were removed by the 2026-11-29 Keep It
//! Stupid Simple pass (docs/design/kiss-pass.md); crowd walking lives in `humanity_ship::crowd_nav`.

use glam::Vec3;
use rand::RngExt;

mod hunt;
mod senses;
mod ship_ground;
mod storeys;
#[cfg(test)]
mod attacker_tests;
#[cfg(test)]
mod storeys_tests;

pub use hunt::{near, CreatureGround, NEAR_M};
pub use senses::Sense;
pub use ship_ground::{walk_from_ron, ShipGround};

use humanity_core::ecs::components::{AIBehavior, Controllable, Faction, Health, Transform, Velocity};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_ship::wall_collision::EYE_HEIGHT_M;
use serde::{Deserialize, Serialize};

use crate::hit_feel::{self, Hit, What};
use crate::species::Shape;

/// The side the player and the ship's crew are on (`Faction::id`). The player has it without
/// carrying the component.
pub const SHIP_SIDE: &str = "ship";
/// Where the player's feet are, a `Vec3` in the home's metres, put in the `DataStore` every frame by
/// the engine (src/engine/creature_ground.rs). The player entity's own `Transform` cannot say: it is
/// their EYE, and only spawning, a teleport and driving write it, so while they walk it stays where
/// they last appeared (BUG-664).
pub const PLAYER_FEET_KEY: &str = "player_feet";
/// The side of whoever is attacking the ship or a base.
pub const ATTACKER_SIDE: &str = "attackers";

/// How far a creature's bite reaches past its own body, metres: a neck's or an arm's length and
/// the body it bites. (Until 2026-12-22 every bite reached 5 m.)
const REACH_M: f32 = 1.2;
/// One that is further over or under the spot it was sent to than this, metres, is not there: it is on another storey.
const OVER_IT_M: f32 = 1.5;
/// A blow lands no further to the side of where it looks than this, radians.
const STRIKES_WITHIN: f32 = 0.8;
/// A walking creature's radius stays between these, metres: the smallest is the crowd's own body,
/// the largest still fits a wide door.
const RADIUS_M: (f32, f32) = (humanity_ship::crowd_nav::BODY_RADIUS_M, 0.8);
/// Detection radius for finding targets (meters).
const DETECT_RANGE: f32 = 30.0;
/// Wander radius from the entity's idle origin (meters).
const WANDER_RADIUS: f32 = 10.0;
/// Health fraction below which passive/herd entities flee.
const FLEE_THRESHOLD: f32 = 0.3;
/// Herd cohesion radius — how close herd members try to stay to each other.
const HERD_RADIUS: f32 = 15.0;
/// Movement speed multiplier for normal movement (units/s).
const MOVE_SPEED: f32 = 4.0;
/// Speed fleeing and chasing (m/s) of a creature whose species gives no speed of its own.
const FLEE_SPEED: f32 = 6.0;
const CHASE_SPEED: f32 = 5.2;
/// Rest duration after a predator makes a kill (seconds).
const REST_DURATION: f32 = 5.0;
/// Seconds between bites while in the attacking state. (v0.761)
const BITE_COOLDOWN_S: f32 = 1.5;
/// Bite damage = max health * this (a 65 hp wolf bites for ~10), capped.
const BITE_DAMAGE_FRACTION: f32 = 0.15;
const BITE_DAMAGE_CAP: f32 = 25.0;

/// What a creature on an errand is doing once it is there (`AIBehavior::state`).
pub const WORKING: &str = "working";

/// WHERE A CREATURE HAS BEEN SENT (alien invasions rung 2, 2026-12-22; `crate::attacks`): an attacker
/// goes there and works, and turns on somebody only when they come near. One with no errand goes for
/// whoever it notices, as before.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Errand {
    /// The spot it goes to, and what it faces while it works there.
    pub to: Vec3,
    pub facing: Vec3,
    /// How near the spot is near enough, metres.
    pub near_m: f32,
    /// How near somebody comes before it turns on them, metres: what its `Sense` goes by. 0: never.
    pub notice_m: f32,
    /// Does it go for somebody it notices through a wall? Not while the only way to them is the door it is at.
    pub past_walls: bool,
    /// Is it so loud where it is that nobody's steps are heard?
    pub deafened: bool,
    /// Is it on its way home?
    pub leaves: bool,
    /// Whom it goes for only while they are between these two corners (x, z). None: anywhere.
    pub within: Option<(glam::Vec2, glam::Vec2)>,
}

impl Errand {
    fn is_for(&self, p: Vec3) -> bool {
        let p = glam::Vec2::new(p.x, p.z);
        self.within.is_none_or(|(a, b)| p.cmpge(a).all() && p.cmple(b).all())
    }
}

/// What a creature made from parts is about to do, for whoever sees or hears it: its call (engine/creature_voices.rs), and how it
/// holds itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AboutTo {
    #[default]
    Nothing,
    /// Go for somebody it has noticed.
    Hunt,
    /// Strike them, in `WINDS_UP_S` at the most.
    Strike,
    /// Go home.
    Leave,
}

/// How long one that is made from parts draws back before a blow, seconds: long enough to step out of its reach for somebody who
/// hears it or sees it (a person answers a sound in about 0.2 s, judged; a step takes 0.25 more).
pub const WINDS_UP_S: f32 = 0.45;

/// How a creature strikes: what a blow takes from somebody and from a door, how often, and what it leaves.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Strikes {
    pub blow: f32,
    pub door: f32,
    pub every_s: f32,
    pub leaves: Leaves,
}

/// What a blow leaves in a body, besides the health it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Leaves {
    Bite,
    Cut,
    Nothing,
}

impl Strikes {
    /// The bite of a creature of this health: how every one strikes that has no `Fights` of its own.
    pub fn bite(max_health: f32) -> Strikes {
        let blow = (max_health * BITE_DAMAGE_FRACTION).min(BITE_DAMAGE_CAP);
        Strikes { blow, door: blow, every_s: BITE_COOLDOWN_S, leaves: Leaves::Bite }
    }

    /// The damage it does in a second, blow after blow.
    pub fn per_s(&self) -> f32 {
        self.blow / self.every_s
    }

    /// And to a door.
    pub fn door_per_s(&self) -> f32 {
        self.door / self.every_s
    }
}

/// How a creature made from parts moves and strikes (species.rs). One of data/creatures.csv has its speed there, and
/// bites.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fights {
    pub speed_mps: f32,
    /// How fast it gathers speed, m/s a second, and turns round, radians a second.
    pub gathers: f32,
    pub turns: f32,
    pub strikes: Strikes,
    pub sense: Sense,
}

/// How `e` strikes; None for whatever is not alive.
pub fn strikes(world: &hecs::World, e: hecs::Entity) -> Option<Strikes> {
    if let Ok(f) = world.get::<&Fights>(e) {
        return Some(f.strikes);
    }
    world.get::<&Health>(e).ok().map(|h| Strikes::bite(h.max))
}

/// Behavior state machine runner for all AI-controlled entities.
pub struct AISystem {
    /// Per-entity timers keyed by entity id bits. Used for wander cooldowns,
    /// rest timers, etc. Cleaned up lazily when entities despawn.
    timers: std::collections::HashMap<u64, f32>,
    /// Per-entity wander targets.
    wander_targets: std::collections::HashMap<u64, Vec3>,
    /// Per-entity seconds until the next bite lands. (v0.761)
    bite_timers: std::collections::HashMap<u64, f32>,
    /// Those that have drawn back for the first blow at whoever they stand before.
    drew_back: std::collections::HashSet<u64>,
    /// Where a creature wanders next and for how long, drawn from the run's seed when it set one
    /// (BUG-333, `sim_seed::Stream`; primed at the top of each tick, drawn in `wander`).
    draws: crate::sim_seed::Stream,
    /// The creatures on their way to something, and the path meshes they share.
    hunts: hunt::Hunts,
    /// Whom those who were sent somewhere have noticed on the way.
    noticed: senses::Noticed,
}

/// How a blow in a drill feels, as a share of full health: an ordinary one, though it takes nothing.
pub const PRACTICE_SHARE: f32 = 0.1;

/// One of the crew playing an attacker in a drill (attacks.rs). A blow does no harm either way: each is
/// noted here, and the drill reads it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Raider {
    /// Somebody's blow landed on them.
    pub struck: bool,
    /// Whom theirs landed on.
    pub landed: Option<hecs::Entity>,
}

/// The mark of a person who is out of it for now, in a drill or in Peaceful (attacks.rs): nobody goes for them, and
/// their blows do nothing.
pub struct OutOfIt;

/// Where everybody's feet are who is a person and not one of the crew: the one player of a person's own
/// game, and everybody on a server. In a game that is what the engine publishes (`PLAYER_FEET_KEY`); where
/// nothing is published (a server, the web build) they are under their eye, their `Transform`.
pub fn people(world: &hecs::World, data: &DataStore) -> Vec<(hecs::Entity, Vec3)> {
    let published = data.get::<Vec3>(PLAYER_FEET_KEY).copied();
    let feet = |t: &Transform| published.unwrap_or(t.position - Vec3::Y * EYE_HEIGHT_M);
    world.query::<(hecs::Entity, &Transform, &Controllable)>().iter().map(|(e, t, _)| (e, feet(t))).collect()
}

/// Put creature `e` on the attackers' side: it goes for the ship's people. Being an attacker is
/// what a creature is doing, not what it is, so this is said of one creature, never of a species.
pub fn make_attacker(world: &mut hecs::World, e: hecs::Entity) {
    let ai = AIBehavior { behavior_type: "aggressive".to_string(), state: "idle".to_string(), target: None };
    if world.insert(e, (Faction { id: ATTACKER_SIDE.to_string() }, ai)).is_err() {
        log::warn!("make_attacker: {e:?} is gone");
    }
}

/// True of a creature that goes for others: a predator, an attacker or a guard. The home's automatic
/// doors do not open for one (src/engine/doors.rs).
pub fn hostile(ai: &AIBehavior) -> bool {
    matches!(ai.behavior_type.as_str(), "predator" | "aggressive" | "guard")
}

impl AISystem {
    pub fn new() -> Self {
        Self {
            timers: std::collections::HashMap::new(),
            wander_targets: std::collections::HashMap::new(),
            bite_timers: std::collections::HashMap::new(),
            drew_back: std::collections::HashSet::new(),
            draws: crate::sim_seed::Stream::new(crate::sim_seed::CREATURES),
            hunts: hunt::Hunts::default(),
            noticed: senses::Noticed::default(),
        }
    }
}

impl System for AISystem {
    fn name(&self) -> &str {
        "AISystem"
    }

    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore) {
        self.draws.prime(data);
        let ground = data.get::<CreatureGround>(CreatureGround::KEY);
        let species = data.get::<crate::livestock::CreatureRegistry>("creature_registry");
        let run_cap = ground.and_then(|g| g.player_run_mps).unwrap_or(f32::INFINITY);
        let player_feet = data.get::<Vec3>(PLAYER_FEET_KEY).copied();
        // ── 1. Snapshot all positions, factions, health, and AI state ────
        // We need to read other entities' data while deciding what to do,
        // so collect everything up front to avoid borrow conflicts.
        let mut snapshots: Vec<EntitySnapshot> = world
            .query::<(hecs::Entity, (
                &Transform,
                &Health,
                Option<&Faction>,
                Option<&AIBehavior>,
                Option<&Controllable>,
                Option<&humanity_core::ecs::components::Name>,
                Option<&humanity_core::ecs::components::Creature>,
                Option<&Errand>,
                Option<&OutOfIt>,
                Option<&Fights>,
                Option<&Shape>,
            ))>()
            // A server moves its own, and they go for nobody here.
            .without::<&crate::attack_seen::Theirs>()
            .iter()
            .map(|(entity, (tf, hp, faction, ai, player, name, creature, errand, out, fights, shape))| EntitySnapshot {
                id: entity.to_bits().into(),
                // Everyone by their feet. With nothing published (the web build), the player's are
                // under where their eye last was.
                position: match player {
                    Some(_) => player_feet.unwrap_or(tf.position - Vec3::Y * EYE_HEIGHT_M),
                    None => tf.position,
                },
                health_frac: if hp.max > 0.0 { hp.current / hp.max } else { 0.0 },
                strikes: fights.map_or_else(|| Strikes::bite(hp.max), |f| f.strikes),
                facing: yaw_of(tf.rotation * Vec3::Z),
                nimble: fights.map(|f| (f.gathers, f.turns)),
                sense: fights.map(|f| f.sense).unwrap_or_default(),
                faction: faction.map(|f| f.id.clone()).or_else(|| player.map(|_| SHIP_SIDE.to_string())),
                behavior_type: ai.map(|a| a.behavior_type.clone()),
                state: ai.map(|a| a.state.clone()),
                // Somebody who is out of a drill is as good as not there.
                alive: hp.current > 0.0 && out.is_none(),
                is_player: player.is_some(),
                name: name.map(|n| n.0.clone()),
                half_body: creature.map_or(0.0, |c| c.body_side * 0.5),
                step_m: creature.map_or(0.0, |c| c.body_side) * shape.unwrap_or(&Shape::ANIMAL).step(),
                top_speed: fights
                    .map(|f| f.speed_mps)
                    .or_else(|| creature.and_then(|c| species?.get(&c.def_id)).map(|d| d.movement_speed))
                    .filter(|v| v.is_finite() && *v > 0.0)
                    .map(|v| v.min(run_cap)),
                errand: errand.copied(),
            })
            .collect();
        // A query's order is not stable (docs/ai/code-patterns.md): the same tick from the same
        // world must come out the same.
        snapshots.sort_by_key(|s| s.id);
        self.noticed.step(&snapshots, dt);

        // ── 2. Decide new state + velocity for each AI entity ───────────
        let mut decisions: Vec<(u64, String, Option<u64>, Vec3)> = Vec::new();

        for snap in &snapshots {
            let Some(ref btype) = snap.behavior_type else { continue };
            if !snap.alive { continue; }

            let (new_state, target, desired_vel) = match btype.as_str() {
                "passive" => self.tick_passive(snap, &snapshots, dt),
                "aggressive" => self.tick_aggressive(snap, &snapshots, ground, dt),
                "herd" => self.tick_herd(snap, &snapshots, dt),
                "predator" => self.tick_predator(snap, &snapshots, ground, dt),
                "guard" => self.tick_guard(snap, &snapshots, ground),
                _ => ("idle".to_string(), None, Vec3::ZERO),
            };

            decisions.push((snap.id, new_state, target, desired_vel));
        }

        // Everyone on their way to something walks there on the crowd's paths, where the ground is
        // known. Sorted by id, so a target is found by a binary search.
        let of = |id: u64| snapshots.binary_search_by_key(&id, |s| s.id).ok().map(|i| &snapshots[i]);
        // One that has stopped to bite is among them, standing, so the next does not walk into it.
        let chases: Vec<hunt::Chase> = decisions
            .iter()
            .filter(|(_, state, _, _)| matches!(state.as_str(), "patrolling" | "hunting" | "attacking" | WORKING))
            .filter_map(|(id, state, target, vel)| {
                let me = of(*id)?;
                // Right under or over whom it is after there is no straight way, and there may be one by the stairs.
                let goes = matches!(state.as_str(), "patrolling" | "hunting");
                let speed = if goes && *vel == Vec3::ZERO { me.chase_speed() } else { vel.length() };
                let (target_id, target, reach) = match target {
                    Some(t) => of(*t).map(|them| (them.id, them.position, me.reach()))?,
                    None => me.errand.map(|e| (errand_id(e.to), e.to, e.near_m))?,
                };
                let (gathers, turns) = me.nimble(ground);
                Some(hunt::Chase { id: *id, target_id, from: me.position, target, radius: me.radius(), facing: me.facing, speed, reach, gathers, turns, step_m: me.step_m, passes: false })
            })
            .collect();
        let steps = ground.map(|g| self.hunts.step(g, &chases, |id| of(id).filter(|s| s.alive).map(|s| s.position), dt)).unwrap_or_default();

        // ── 3. Apply decisions back to components ───────────────────────
        // Bite bookkeeping: cooldowns tick down for everyone. (v0.761)
        for t in self.bite_timers.values_mut() {
            *t -= dt;
        }
        self.bite_timers.retain(|_, t| *t > 0.0);
        self.drew_back.retain(|id| of(*id).is_some_and(|m| m.alive));

        for (id, new_state, target, desired_vel) in decisions {
            let entity = hecs::Entity::from_bits(id).expect("valid entity bits");

            let attacking = new_state == "attacking";
            let me = of(id);
            if !attacking {
                self.drew_back.remove(&id);
            }
            if let Ok(mut about) = world.get::<&mut AboutTo>(entity) {
                *about = match self.bite_timers.get(&id) {
                    _ if me.and_then(|m| m.errand).is_some_and(|e| e.leaves) => AboutTo::Leave,
                    Some(left) if attacking && *left <= WINDS_UP_S => AboutTo::Strike,
                    _ if target.is_some() => AboutTo::Hunt,
                    _ => AboutTo::Nothing,
                };
            }
            // What it stands and faces: whom it bites, or what it works at.
            let faces = match target.and_then(of) {
                Some(them) => attacking.then_some(them.position),
                None => me.and_then(|m| m.errand).filter(|_| new_state == WORKING).map(|e| e.facing),
            };
            if let Ok(mut ai) = world.get::<&mut AIBehavior>(entity) {
                // An attacker's change of mind is said in the log: what a rig and a bug report read.
                if ai.state != new_state && me.is_some_and(|m| m.faction.as_deref() == Some(ATTACKER_SIDE)) {
                    let at = me.map(|m| m.position).unwrap_or_default();
                    log::info!("Attacker {id:x}: {} -> {new_state} at ({:.1}, {:.1}, {:.1})", ai.state, at.x, at.y, at.z);
                }
                ai.state = new_state;
                ai.target = target;
            }

            let step = steps.get(&id).copied();
            if let Ok(mut vel) = world.get::<&mut Velocity>(entity) {
                vel.linear = step.map_or(desired_vel, |s| s.velocity);
            }

            // Integrate movement + face travel direction: nothing else moves
            // AI entities, so the system owns its own locomotion. (v0.761)
            if let Some(step) = step {
                if let Ok(mut tf) = world.get::<&mut Transform>(entity) {
                    tf.position = step.at;
                    if faces.is_none() {
                        tf.rotation = glam::Quat::from_rotation_y(step.facing);
                    }
                }
            } else if desired_vel.length_squared() > 0.001 {
                if let Ok(mut tf) = world.get::<&mut Transform>(entity) {
                    let to = tf.position + desired_vel * dt;
                    // Straight there, held by the walls and the furniture where they are known.
                    tf.position = match (ground, me) {
                        (Some(g), Some(m)) => g.held(tf.position, to, m.radius()),
                        _ => to,
                    };
                    tf.rotation =
                        glam::Quat::from_rotation_y(crate::det_math::atan2(desired_vel.x, desired_vel.z));
                }
            }
            // It turns to that no faster than it can, and its blow lands only where it is looking: whoever steps
            // round behind a heavy one is out of its way for a moment.
            let mut ready = true;
            if let (Some(m), Some(at)) = (me, faces) {
                let d = at - m.position;
                if d.x * d.x + d.z * d.z > 1e-4 {
                    let most = m.nimble(ground).1 * dt;
                    let left = angle(yaw_of(d) - m.facing);
                    ready = left.abs() - most <= STRIKES_WITHIN;
                    // Whoever steps round it has it draw back again once it has turned to them.
                    if !ready && !self.bite_timers.contains_key(&id) {
                        self.drew_back.remove(&id);
                    }
                    if let Ok(mut tf) = world.get::<&mut Transform>(entity) {
                        tf.rotation = glam::Quat::from_rotation_y(m.facing + left.clamp(-most, most));
                    }
                }
            }

            // A landed attack BITES through the one damage pipeline. (v0.761)
            if attacking && ready {
                if let Some(target_id) = target {
                    let cooling = self.bite_timers.contains_key(&id);
                    // It draws back before its first blow as it does before each after that, so none comes without a warning.
                    if !cooling && me.is_some_and(|m| m.nimble.is_some()) && self.drew_back.insert(id) {
                        self.bite_timers.insert(id, WINDS_UP_S);
                        continue;
                    }
                    if !cooling {
                        self.bite_timers.insert(id, me.map_or(BITE_COOLDOWN_S, |m| m.strikes.every_s));
                        if let Ok(mut r) = world.get::<&mut Raider>(entity) {
                            r.landed = hecs::Entity::from_bits(target_id);
                            // Felt like the real thing, and it takes nothing.
                            let from = me.map(|m| m.position);
                            let at = of(target_id).map_or(Vec3::ZERO, |t| t.position);
                            hit_feel::push(data, Hit { from, share: PRACTICE_SHARE, struck: hecs::Entity::from_bits(target_id), by: Some(entity), ..Hit::new(What::Taken, at) });
                            continue;
                        }
                        let (damage, my_name) = me.map_or((5.0, None), |s| (s.strikes.blow, s.name.clone()));
                        if let Some(chan) = data.get::<std::sync::Mutex<
                            Vec<(u64, crate::combat::damage::DamageEvent)>,
                        >>("damage_events")
                        {
                            if let Ok(mut q) = chan.lock() {
                                q.push((
                                    target_id,
                                    crate::combat::damage::DamageEvent {
                                        damage_type:
                                            crate::combat::damage::DamageType::Kinetic,
                                        amount: damage,
                                        source_name: my_name,
                                        source_is_player: false,
                                        by: Some(id),
                                        with: None,
                                    },
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
}

// ── Internal helpers ────────────────────────────────────────────────────

/// The turn about +Y that faces a body's front (+Z) along `d`.
fn yaw_of(d: Vec3) -> f32 {
    crate::det_math::atan2(d.x, d.z)
}

/// An angle as the shorter way round.
fn angle(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

/// Read-only snapshot of an entity used for target selection.
struct EntitySnapshot {
    id: u64,
    position: Vec3,
    health_frac: f32,
    strikes: Strikes,
    /// Which way it faces, about +Y, and how fast it gathers speed and turns; None for one of data/creatures.csv.
    facing: f32,
    nimble: Option<(f32, f32)>,
    /// What it notices people by.
    sense: Sense,
    faction: Option<String>,
    behavior_type: Option<String>,
    state: Option<String>,
    alive: bool,
    /// The player (Controllable) - predators count them as prey. (v0.761)
    is_player: bool,
    name: Option<String>,
    /// Half its body's width, metres; 0 for whatever is no creature.
    half_body: f32,
    /// How high a step its legs take, metres (`Shape::step`).
    step_m: f32,
    /// Its species' speed, never faster than the player can run; None where nothing gives one.
    top_speed: Option<f32>,
    /// Where it has been sent, if anywhere.
    errand: Option<Errand>,
}

impl EntitySnapshot {
    /// The radius it walks with.
    fn radius(&self) -> f32 {
        self.half_body.clamp(RADIUS_M.0, RADIUS_M.1)
    }

    /// How fast it gathers speed (m/s a second) and turns round (radians a second).
    fn nimble(&self, ground: Option<&CreatureGround>) -> (f32, f32) {
        let all = || ground.map(|g| g.params).unwrap_or_default();
        self.nimble.unwrap_or_else(|| (all().accel, all().turn_rate))
    }

    /// How near somebody's feet it bites from, metres.
    fn reach(&self) -> f32 {
        self.half_body + REACH_M
    }

    /// Its speed after something, and running from something.
    fn chase_speed(&self) -> f32 {
        self.top_speed.unwrap_or(CHASE_SPEED)
    }

    fn flee_speed(&self) -> f32 {
        self.top_speed.unwrap_or(FLEE_SPEED)
    }

    /// Its unhurried pace.
    fn amble(&self) -> f32 {
        self.top_speed.map_or(MOVE_SPEED, |v| v.min(MOVE_SPEED))
    }

    /// True when it can bite `target` from where it stands: near enough, and no wall, shut door or
    /// built piece between them.
    fn can_bite(&self, target: &EntitySnapshot, ground: Option<&CreatureGround>) -> bool {
        self.position.distance(target.position) <= self.reach() && !ground.is_some_and(|g| g.between(self.position, target.position))
    }
}

/// The way to `target` over the floor (a creature does not fly up at somebody on a table), a unit
/// vector; zero right under or over it, where there is no way to go.
fn toward(me: &EntitySnapshot, target: Vec3) -> Vec3 {
    let d = target - me.position;
    Vec3::new(d.x, 0.0, d.z).normalize_or_zero()
}

/// One number for all who are sent to the same spot, so they share one path mesh, as those after the
/// same person do. The top bit is set, which no entity's id has.
fn errand_id(to: Vec3) -> u64 {
    (1 << 63) | (((to.x.to_bits() as u64) << 32 | to.z.to_bits() as u64) >> 1)
}

impl AISystem {
    // ── Passive: wander, flee when hurt ──────────────────────────────

    fn tick_passive(
        &mut self,
        me: &EntitySnapshot,
        others: &[EntitySnapshot],
        dt: f32,
    ) -> (String, Option<u64>, Vec3) {
        // Flee if health is low and an aggressor is nearby
        if me.health_frac < FLEE_THRESHOLD {
            if let Some(threat) = nearest_hostile(me, others, DETECT_RANGE) {
                let away = flee_direction(me.position, threat.position);
                return ("fleeing".to_string(), Some(threat.id), away * me.flee_speed());
            }
        }

        // Wander randomly
        self.wander(me, dt)
    }

    // ── Aggressive: patrol, attack different-faction entities ────────

    fn tick_aggressive(
        &mut self,
        me: &EntitySnapshot,
        others: &[EntitySnapshot],
        ground: Option<&CreatureGround>,
        dt: f32,
    ) -> (String, Option<u64>, Vec3) {
        // Look for nearest different-faction entity. One on an errand goes only for whom it notices on the way.
        let target = match me.errand {
            Some(_) => self.noticed.whom(me, others, ground, dt),
            None => nearest_different_faction(me, others, DETECT_RANGE),
        };
        if let Some(target) = target {
            if me.can_bite(target, ground) {
                // Close enough — attack (face target, zero velocity)
                return ("attacking".to_string(), Some(target.id), Vec3::ZERO);
            }
            // Move toward target
            return ("patrolling".to_string(), Some(target.id), toward(me, target.position) * me.chase_speed());
        }
        if let Some(e) = me.errand {
            let d = e.to - me.position;
            if glam::Vec2::new(d.x, d.z).length() <= e.near_m && d.y.abs() <= OVER_IT_M {
                return (WORKING.to_string(), None, Vec3::ZERO);
            }
            return ("patrolling".to_string(), None, toward(me, e.to) * me.chase_speed());
        }

        // No targets — wander/patrol
        self.wander(me, dt)
    }

    // ── Herd: stay near same-type entities, flee from aggressors ────

    fn tick_herd(
        &mut self,
        me: &EntitySnapshot,
        others: &[EntitySnapshot],
        dt: f32,
    ) -> (String, Option<u64>, Vec3) {
        // Flee from nearby aggressive entities
        if let Some(threat) = nearest_with_behavior(me, others, "aggressive", DETECT_RANGE) {
            let away = flee_direction(me.position, threat.position);
            return ("fleeing".to_string(), Some(threat.id), away * me.flee_speed());
        }
        if let Some(threat) = nearest_with_behavior(me, others, "predator", DETECT_RANGE) {
            let away = flee_direction(me.position, threat.position);
            return ("fleeing".to_string(), Some(threat.id), away * me.flee_speed());
        }

        // Move toward herd center if too far
        let herd_center = compute_herd_center(me, others);
        if let Some(center) = herd_center {
            let to_center = center - me.position;
            if to_center.length() > HERD_RADIUS {
                let dir = to_center.normalize_or_zero();
                return ("wandering".to_string(), None, dir * me.amble() * 0.6);
            }
        }

        // Gentle wander
        self.wander(me, dt)
    }

    // ── Predator: hunt passive/herd, rest after kill ────────────────

    fn tick_predator(
        &mut self,
        me: &EntitySnapshot,
        others: &[EntitySnapshot],
        ground: Option<&CreatureGround>,
        dt: f32,
    ) -> (String, Option<u64>, Vec3) {
        let timer = self.timers.entry(me.id).or_insert(0.0);

        // If resting, count down
        if me.state.as_deref() == Some("resting") {
            *timer -= dt;
            if *timer > 0.0 {
                return ("resting".to_string(), None, Vec3::ZERO);
            }
            // Done resting
        }

        // Hunt the nearest prey: passive/herd animals or the PLAYER (v0.761).
        let prey = others
            .iter()
            .filter(|o| {
                o.id != me.id
                    && o.alive
                    && (o.is_player
                        || matches!(o.behavior_type.as_deref(), Some("passive") | Some("herd")))
            })
            .min_by(|a, b| {
                let da = me.position.distance_squared(a.position);
                let db = me.position.distance_squared(b.position);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            });

        if let Some(target) = prey {
            let dist = me.position.distance(target.position);
            if dist > DETECT_RANGE {
                // Too far, idle
                return self.wander(me, dt);
            }
            if me.can_bite(target, ground) {
                // Check if prey is dead — if so, rest
                if !target.alive {
                    *timer = REST_DURATION;
                    return ("resting".to_string(), None, Vec3::ZERO);
                }
                return ("attacking".to_string(), Some(target.id), Vec3::ZERO);
            }
            // Chase
            return ("hunting".to_string(), Some(target.id), toward(me, target.position) * me.chase_speed());
        }

        self.wander(me, dt)
    }

    // ── Guard: stand ground, attack hostile faction in range ─────────

    fn tick_guard(
        &mut self,
        me: &EntitySnapshot,
        others: &[EntitySnapshot],
        ground: Option<&CreatureGround>,
    ) -> (String, Option<u64>, Vec3) {
        // Attack nearest hostile-faction entity within detect range
        if let Some(target) = nearest_different_faction(me, others, DETECT_RANGE) {
            if me.can_bite(target, ground) {
                return ("attacking".to_string(), Some(target.id), Vec3::ZERO);
            }
            // Move toward threat but stay close to guard position
            return ("patrolling".to_string(), Some(target.id), toward(me, target.position) * me.chase_speed() * 0.8);
        }

        // Stand ground
        ("idle".to_string(), None, Vec3::ZERO)
    }

    // ── Shared wander logic ─────────────────────────────────────────

    fn wander(
        &mut self,
        me: &EntitySnapshot,
        dt: f32,
    ) -> (String, Option<u64>, Vec3) {
        let timer = self.timers.entry(me.id).or_insert(0.0);
        *timer -= dt;

        if *timer <= 0.0 {
            // Pick a new wander target (from the run's seed when it set one, BUG-333)
            let rng = self.draws.primed();
            let angle: f32 = rng.random_range(0.0..std::f32::consts::TAU);
            let dist: f32 = rng.random_range(2.0..WANDER_RADIUS);
            let target_pos = me.position + Vec3::new(crate::det_math::cos(angle) * dist, 0.0, crate::det_math::sin(angle) * dist);
            self.wander_targets.insert(me.id, target_pos);
            *timer = rng.random_range(3.0..8.0); // wander for 3-8 seconds
        }

        if let Some(&target_pos) = self.wander_targets.get(&me.id) {
            // Over the floor: one that has come up the stairs since it chose the spot does not sink towards it.
            let d = target_pos - me.position;
            if glam::Vec2::new(d.x, d.z).length() > 0.5 {
                return ("wandering".to_string(), None, toward(me, target_pos) * me.amble() * 0.4);
            }
        }

        ("idle".to_string(), None, Vec3::ZERO)
    }
}

// ── Free functions for target selection ─────────────────────────────────

/// Find nearest entity with a different faction (and alive).
fn nearest_different_faction<'a>(
    me: &EntitySnapshot,
    others: &'a [EntitySnapshot],
    range: f32,
) -> Option<&'a EntitySnapshot> {
    let my_faction = me.faction.as_deref()?;
    let range_sq = range * range;

    others
        .iter()
        .filter(|o| {
            o.id != me.id
                && o.alive
                && o.faction.as_deref().map_or(false, |f| f != my_faction)
                && me.position.distance_squared(o.position) <= range_sq
        })
        .min_by(|a, b| {
            let da = me.position.distance_squared(a.position);
            let db = me.position.distance_squared(b.position);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
}

/// Find nearest entity that could be a threat (aggressive/predator with different faction or no faction).
fn nearest_hostile<'a>(
    me: &EntitySnapshot,
    others: &'a [EntitySnapshot],
    range: f32,
) -> Option<&'a EntitySnapshot> {
    let range_sq = range * range;

    others
        .iter()
        .filter(|o| {
            o.id != me.id
                && o.alive
                && matches!(
                    o.behavior_type.as_deref(),
                    Some("aggressive") | Some("predator")
                )
                && me.position.distance_squared(o.position) <= range_sq
        })
        .min_by(|a, b| {
            let da = me.position.distance_squared(a.position);
            let db = me.position.distance_squared(b.position);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
}

/// Find nearest entity with a specific behavior_type.
fn nearest_with_behavior<'a>(
    me: &EntitySnapshot,
    others: &'a [EntitySnapshot],
    behavior: &str,
    range: f32,
) -> Option<&'a EntitySnapshot> {
    let range_sq = range * range;

    others
        .iter()
        .filter(|o| {
            o.id != me.id
                && o.alive
                && o.behavior_type.as_deref() == Some(behavior)
                && me.position.distance_squared(o.position) <= range_sq
        })
        .min_by(|a, b| {
            let da = me.position.distance_squared(a.position);
            let db = me.position.distance_squared(b.position);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
}

/// Compute average position of all same-behavior_type entities (herd center).
fn compute_herd_center(me: &EntitySnapshot, others: &[EntitySnapshot]) -> Option<Vec3> {
    let my_btype = me.behavior_type.as_deref()?;
    let mut sum = Vec3::ZERO;
    let mut count = 0u32;

    for o in others {
        if o.id != me.id && o.alive && o.behavior_type.as_deref() == Some(my_btype) {
            sum += o.position;
            count += 1;
        }
    }

    if count > 0 {
        Some(sum / count as f32)
    } else {
        None
    }
}

/// Direction vector pointing away from a threat.
fn flee_direction(my_pos: Vec3, threat_pos: Vec3) -> Vec3 {
    (my_pos - threat_pos).normalize_or_zero()
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::ecs::components::Name;

    /// THE hostile loop (v0.761): a predator wolf sees the player as prey,
    /// closes the distance under its own locomotion, and once in range its
    /// bites land on the damage_events channel with its name attached and
    /// respect the bite cooldown.
    #[test]
    fn predator_hunts_the_player_and_bites() {
        let mut world = hecs::World::new();
        let mut data = DataStore::new();
        data.insert(
            "damage_events",
            std::sync::Mutex::new(
                Vec::<(u64, crate::combat::damage::DamageEvent)>::new(),
            ),
        );

        let player = world.spawn((
            Controllable,
            Transform {
                position: Vec3::Y * EYE_HEIGHT_M, // the player's Transform is their eye
                ..Default::default()
            },
            Health { current: 100.0, max: 100.0 },
        ));
        let wolf = world.spawn((
            Name("Wolf".to_string()),
            AIBehavior {
                behavior_type: "predator".to_string(),
                state: "idle".to_string(),
                target: None,
            },
            Transform {
                position: Vec3::new(15.0, 0.0, 0.0),
                ..Default::default()
            },
            Health { current: 65.0, max: 65.0 },
            Velocity::default(),
        ));

        let mut sys = AISystem::new();
        // First tick: the wolf spots the player and starts hunting.
        sys.tick(&mut world, 0.1, &data);
        {
            let ai = world.get::<&AIBehavior>(wolf).unwrap();
            assert_eq!(ai.state, "hunting", "wolf hunts the player");
            assert_eq!(ai.target, Some(player.to_bits().into()));
        }
        let d0 = world.get::<&Transform>(wolf).unwrap().position.length();
        assert!(d0 < 15.0, "the wolf moved closer under its own locomotion");

        // Run until it closes to attack range and bites.
        for _ in 0..600 {
            sys.tick(&mut world, 0.1, &data);
        }
        {
            let ai = world.get::<&AIBehavior>(wolf).unwrap();
            assert_eq!(ai.state, "attacking", "wolf reached attack range");
        }
        let bites = data
            .get::<std::sync::Mutex<Vec<(u64, crate::combat::damage::DamageEvent)>>>(
                "damage_events",
            )
            .unwrap()
            .lock()
            .unwrap()
            .clone();
        assert!(!bites.is_empty(), "bites landed");
        let (target_bits, bite) = &bites[0];
        assert_eq!(*target_bits, u64::from(player.to_bits()));
        assert_eq!(bite.source_name.as_deref(), Some("Wolf"));
        assert!(!bite.source_is_player);
        assert!((bite.amount - 65.0 * BITE_DAMAGE_FRACTION).abs() < 0.01);
        // Cooldown: 60 seconds of ticks can land at most ~60/1.5 = 40 bites.
        assert!(
            bites.len() <= 1 + (60.0 / BITE_COOLDOWN_S) as usize,
            "bite cooldown respected ({} bites)",
            bites.len()
        );
    }
}
