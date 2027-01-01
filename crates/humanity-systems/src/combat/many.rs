//! MANY ATTACKERS (2027-01-01; docs/design/combat-on-two-rings.md, piece B1): a measured answer
//! to how many attackers one server step can bear. Six an attack is the most measured so far.
//! The counts and the step are `data/combat/many.ron`.
//!
//! One step here is the fight work a server does ten times a second: the doors, the walls round
//! the attackers, `AttackSystem`, `AISystem` and `CombatSystem`. Picture packing stays on the
//! server's own handler.

use std::sync::Mutex;
use std::time::Instant;

use glam::Vec3;
use serde::Deserialize;

use humanity_core::ecs::components::{AIBehavior, Controllable, Dead, Health, Transform};
use humanity_core::ecs::systems::System;
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_ship::crowd_nav::CrowdParams;
use humanity_ship::machines::MachineHome;
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::station;
use humanity_ship::wall_collision::EYE_HEIGHT_M;

use crate::ai::{self, AISystem, CreatureGround, ShipGround};
use crate::attacks::{self, AttackGround, AttackSystem, Level, Person, Runs, Ways, Who, WAYS_KEY};
use crate::combat::damage::DamageEvent;
use crate::combat::CombatSystem;
use crate::harm::Harm;
use crate::hit_feel::{Hit, KEY_HITS};
use crate::livestock::CreatureRegistry;
use crate::time::EARTH_DAY_S;

/// data/combat/many.ron
pub const FILE: &str = "combat/many.ron";

/// The parts of a step, in the order they run.
const PARTS: [&str; 5] = ["doors", "ground", "attack", "ai", "combat"];

/// The rows of many.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Many {
    pub counts: Vec<u32>,
    pub step_s: f32,
    pub warmup: u32,
    pub measure: u32,
    pub species: String,
    pub apart_m: f32,
}

/// One named part of a step, and how long it took.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub name: &'static str,
    pub ms: f64,
}

/// The time of one count of attackers.
#[derive(Debug, Clone, PartialEq)]
pub struct Counted {
    pub n: u32,
    /// The first step, which builds the path mesh.
    pub first_ms: f64,
    /// The median of the timed steps after the warmup.
    pub step_ms: f64,
    pub parts: Vec<Part>,
    pub costliest: String,
    /// Living attackers still in the world after the timed steps.
    pub alive: u32,
}

impl Many {
    pub fn from_ron(bytes: &[u8]) -> Result<Many, String> {
        let m: Many = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        m.check()?;
        Ok(m)
    }

    pub fn load(data_dir: &std::path::Path) -> Result<Many, String> {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, Many::from_ron)
    }

    fn check(&self) -> Result<(), String> {
        if self.counts.is_empty() {
            return Err("many.ron has no counts".into());
        }
        if !(self.step_s.is_finite() && self.step_s > 0.0) {
            return Err("many.ron: step_s is a length of time".into());
        }
        if self.measure == 0 {
            return Err("many.ron: measure is at least one step".into());
        }
        if self.species.is_empty() {
            return Err("many.ron: species is empty".into());
        }
        if !(self.apart_m.is_finite() && self.apart_m > 0.0) {
            return Err("many.ron: apart_m is a length".into());
        }
        Ok(())
    }
}

/// Time one server step for each count in many.ron.
pub fn measure_all() -> Result<Vec<Counted>, String> {
    let dir = humanity_core::storage::data_dir();
    let many = Many::load(&dir)?;
    let mut out = Vec::with_capacity(many.counts.len());
    for n in &many.counts {
        out.push(measure_one(&dir, &many, *n)?);
    }
    Ok(out)
}

fn measure_one(dir: &std::path::Path, many: &Many, n: u32) -> Result<Counted, String> {
    let mut fight = Fight::open(dir, many, n)?;
    let first = fight.step(many.step_s);
    for _ in 0..many.warmup {
        fight.step(many.step_s);
    }
    let mut steps = Vec::with_capacity(many.measure as usize);
    let mut parts: Vec<Vec<f64>> = PARTS.iter().map(|_| Vec::new()).collect();
    for _ in 0..many.measure {
        let timed = fight.step(many.step_s);
        steps.push(timed.total_ms);
        for (i, ms) in timed.parts.iter().enumerate() {
            parts[i].push(*ms);
        }
    }
    let part_ms: Vec<Part> = PARTS.iter().zip(parts.iter()).map(|(name, ms)| Part { name, ms: median(ms) }).collect();
    let costliest = part_ms.iter().max_by(|a, b| a.ms.partial_cmp(&b.ms).unwrap_or(std::cmp::Ordering::Equal)).map(|p| p.name.to_string()).unwrap_or_default();
    Ok(Counted {
        n,
        first_ms: first.total_ms,
        step_ms: median(&steps),
        parts: part_ms,
        costliest,
        alive: fight.alive(),
    })
}

struct Timed {
    total_ms: f64,
    parts: [f64; 5],
}

struct Fight {
    data: DataStore,
    world: hecs::World,
    ship: ShipGround,
    attack: AttackSystem,
    ai: AISystem,
    combat: CombatSystem,
    person_feet: Vec3,
    who: Who,
}

impl Fight {
    fn open(dir: &std::path::Path, many: &Many, n: u32) -> Result<Fight, String> {
        let ship = ShipStructure::ship_for_relay(dir).map_err(|e| format!("the ship: {e}"))?;
        let mut data = DataStore::new();
        attacks::load(&mut data, dir);
        let creatures = load_data_or_embedded(dir, "creatures.csv", CreatureRegistry::from_csv)?;
        let def = creatures.get(&many.species).ok_or_else(|| format!("{} is not in creatures.csv", many.species))?.clone();
        data.insert("creature_registry", creatures);
        data.insert("damage_events", Mutex::new(Vec::<(u64, DamageEvent)>::new()));
        data.insert("loot_drops", Mutex::new(Vec::<(String, u32)>::new()));
        data.insert("player_death", Mutex::new(Option::<String>::None));
        data.insert(KEY_HITS, Mutex::new(Vec::<Hit>::new()));
        data.insert(crate::harm::KEY, Harm::Combat);
        attacks::register(&mut data);

        let ways = data.get::<Ways>(WAYS_KEY).ok_or("ways_in.ron was not read")?.clone();
        let way = ways.ways.first().ok_or("ways_in.ron has no way in")?;
        let zone = ship.zones.iter().find(|z| z.id == way.zone).ok_or_else(|| format!("the ship has no {}", way.zone))?;
        let origin = zone.origin_vec();
        let at = |p: (f32, f32)| origin + Vec3::new(p.0, 0.0, p.1);
        let places = crate::attack_told::places(&ways, |id| ship.zones.iter().find(|z| z.id == id).map(|z| z.origin_vec()));
        data.insert(AttackGround::KEY, AttackGround {
            runs: Runs::ForAll,
            level: Level::Few,
            fighting: Default::default(),
            people: vec![(1, at(way.inside))],
            places: places.clone(),
        });

        let walk: CrowdParams = load_data_or_embedded(dir, "crowd/creatures.ron", ai::walk_from_ron).unwrap_or_default();
        let machines = MachineHome::load_ship(dir);
        let home = station::home(&station::load_all(dir));
        let lon = station::orbit::hang_longitude_deg(&home.orbit, EARTH_DAY_S).unwrap_or(0.0);
        let ship_ground = ShipGround::of(&ship, machines.as_ref(), places.values().map(|p| p.y), walk, lon);

        let mut world = hecs::World::new();
        let feet = at(way.inside);
        world.spawn((
            Controllable,
            Person(1),
            Transform { position: feet + Vec3::Y * EYE_HEIGHT_M, ..Default::default() },
            Health { current: 100.0, max: 100.0 },
        ));

        let cols = ((n as f32).sqrt().ceil() as u32).max(1);
        let start = at(way.outside);
        for i in 0..n {
            let col = i % cols;
            let row = i / cols;
            let pos = start + Vec3::new(col as f32 * many.apart_m, 0.0, row as f32 * many.apart_m);
            // `attacks::enter` marks a body as one of an attack under way, and AttackSystem takes
            // away every such body that is not. This measurement stands N attackers on the
            // attackers' side, which is what a server step has to bear.
            let e = crate::livestock::spawn_creature_at(&mut world, &def, data.get("item_registry"), pos, [0.7, 0.6, 0.5]);
            ai::make_attacker(&mut world, e);
        }

        Ok(Fight {
            data,
            world,
            ship: ship_ground,
            attack: AttackSystem::default(),
            ai: AISystem::new(),
            combat: CombatSystem::new(),
            person_feet: feet,
            who: 1,
        })
    }

    fn step(&mut self, dt: f32) -> Timed {
        let t0 = Instant::now();

        let t = Instant::now();
        self.ship.step(&[self.person_feet], &[], dt);
        let doors = ms(t);

        let t = Instant::now();
        let attackers: Vec<Vec3> = self.world.query::<(&AIBehavior, &Transform)>().iter().map(|(_, tf)| tf.position).collect();
        self.data.insert(CreatureGround::KEY, self.ship.round(&attackers));
        if let Some(mut ground) = self.data.get::<AttackGround>(AttackGround::KEY).cloned() {
            ground.people = vec![(self.who, self.person_feet)];
            self.data.insert(AttackGround::KEY, ground);
        }
        let ground = ms(t);

        let t = Instant::now();
        self.attack.tick(&mut self.world, dt, &self.data);
        let attack = ms(t);

        let t = Instant::now();
        self.ai.tick(&mut self.world, dt, &self.data);
        let ai = ms(t);

        let t = Instant::now();
        self.combat.tick(&mut self.world, dt, &self.data);
        let combat = ms(t);

        Timed { total_ms: ms(t0), parts: [doors, ground, attack, ai, combat] }
    }

    fn alive(&self) -> u32 {
        self.world
            .query::<(&AIBehavior, &Health, Option<&Dead>)>()
            .iter()
            .filter(|(_, hp, dead)| dead.is_none() && hp.current > 0.0)
            .count() as u32
    }
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    v[v.len() / 2]
}

#[cfg(test)]
#[path = "many_tests.rs"]
mod tests;
