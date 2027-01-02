//! MANY ATTACKERS (2027-01-01; docs/design/combat-on-two-rings.md, piece B1): a measured answer
//! to how many attackers one server step can bear. Six an attack is the most measured so far.
//! The counts and the step are `data/combat/many.ron`. Test-only: nothing in the app or the
//! server reads this.
//!
//! One step here is the fight work a server does ten times a second: the doors, the walls round
//! the attackers, `AttackSystem`, `AISystem` and `CombatSystem`. Picture packing stays on the
//! server's own handler. People stand outside the mall's goods door, so the door opens for them
//! and the attackers can reach them. Two moments are timed: on the way, and at the people once
//! the fight has run.

use std::sync::Mutex;
use std::time::Instant;

use glam::Vec3;
use serde::Deserialize;

use humanity_core::ecs::components::{AIBehavior, Controllable, Creature, Dead, Health, Transform};
use humanity_core::ecs::systems::System;
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_ship::crowd_nav::CrowdParams;
use humanity_ship::machines::MachineHome;
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::station;
use humanity_ship::wall_collision::EYE_HEIGHT_M;

use crate::ai::{self, AISystem, CreatureGround, ShipGround};
use crate::attacks::{self, AttackGround, AttackSystem, Level, Person, Runs, Ways, WAYS_KEY};
use crate::combat::damage::DamageEvent;
use crate::combat::CombatSystem;
use crate::harm::Harm;
use crate::hit_feel::{Hit, KEY_HITS};
use crate::livestock::CreatureRegistry;
use crate::time::EARTH_DAY_S;

/// data/combat/many.ron, read from the repository by the test.
pub const FILE: &str = "combat/many.ron";

/// The parts of a step, in the order they run.
const PARTS: [&str; 5] = ["doors", "ground", "attack", "ai", "combat"];
/// How far a creature's bite reaches past its own body, metres (`ai::REACH_M`).
const REACH_M: f32 = 1.2;
/// How far toward where they come out the attackers start, metres: on the way, and inside how
/// far they notice somebody (30 m).
const ON_THE_WAY_M: f32 = 20.0;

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
    pub people: Vec<u32>,
    pub people_apart_m: f32,
    pub fight_s: f32,
    pub least_hits: u32,
}

/// One named part of a step, and how long it took.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub name: &'static str,
    pub ms: f64,
}

/// The time of one count of attackers, with so many people, at one moment of the fight.
#[derive(Debug, Clone, PartialEq)]
pub struct Counted {
    pub n: u32,
    pub people: u32,
    /// "on the way" or "at the people".
    pub moment: &'static str,
    /// The first step, which builds the path mesh.
    pub first_ms: f64,
    /// The median of the timed steps of this moment.
    pub step_ms: f64,
    pub parts: Vec<Part>,
    pub costliest: String,
    /// Living attackers still in the world after the timed steps.
    pub alive: u32,
    /// Hits that landed on people by the end of this moment.
    pub hits: u32,
    /// Attackers within biting range of somebody at the end of this moment.
    pub in_reach: u32,
}

impl Many {
    pub fn from_ron(bytes: &[u8]) -> Result<Many, String> {
        let m: Many = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        m.check()?;
        Ok(m)
    }

    /// The file in the repository, not a built-in copy: this is test data.
    pub fn load_from_repo() -> Result<Many, String> {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Many::from_ron(&bytes)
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
        if self.people.is_empty() {
            return Err("many.ron has no people counts".into());
        }
        if !(self.people_apart_m.is_finite() && self.people_apart_m > 0.0) {
            return Err("many.ron: people_apart_m is a length".into());
        }
        if !(self.fight_s.is_finite() && self.fight_s > 0.0) {
            return Err("many.ron: fight_s is a length of time".into());
        }
        Ok(())
    }
}

/// Time one server step for each count, each crowd, and two moments of the fight.
pub fn measure_all() -> Result<Vec<Counted>, String> {
    let dir = humanity_core::storage::data_dir();
    let many = Many::load_from_repo()?;
    let mut out = Vec::new();
    for n in &many.counts {
        for people in &many.people {
            out.extend(measure_fight(&dir, &many, *n, *people)?);
        }
    }
    Ok(out)
}

fn measure_fight(dir: &std::path::Path, many: &Many, n: u32, people: u32) -> Result<Vec<Counted>, String> {
    let mut fight = Fight::open(dir, many, n, people)?;
    let first = fight.step(many.step_s);
    for _ in 0..many.warmup {
        fight.step(many.step_s);
    }
    let on_the_way = time_moment(&mut fight, many, first.total_ms, "on the way")?;
    let steps = (many.fight_s / many.step_s).ceil() as u32;
    for _ in 0..steps {
        fight.step(many.step_s);
    }
    let at_the_people = time_moment(&mut fight, many, first.total_ms, "at the people")?;
    Ok(vec![on_the_way, at_the_people])
}

fn time_moment(fight: &mut Fight, many: &Many, first_ms: f64, moment: &'static str) -> Result<Counted, String> {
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
        n: fight.n,
        people: fight.people_n,
        moment,
        first_ms,
        step_ms: median(&steps),
        parts: part_ms,
        costliest,
        alive: fight.alive(),
        hits: fight.hits,
        in_reach: fight.in_reach(),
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
    feet: Vec<Vec3>,
    n: u32,
    people_n: u32,
    hits: u32,
}

impl Fight {
    fn open(dir: &std::path::Path, many: &Many, n: u32, people_n: u32) -> Result<Fight, String> {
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

        let stand = at(way.outside);
        let mut feet = Vec::with_capacity(people_n as usize);
        let cols = ((people_n as f32).sqrt().ceil() as u32).max(1);
        for i in 0..people_n {
            let col = i % cols;
            let row = i / cols;
            feet.push(stand + Vec3::new(col as f32 * many.people_apart_m, 0.0, row as f32 * many.people_apart_m));
        }
        data.insert(AttackGround::KEY, AttackGround {
            runs: Runs::ForAll,
            level: Level::Few,
            fighting: Default::default(),
            people: feet.iter().enumerate().map(|(i, f)| ((i as u64) + 1, *f)).collect(),
            places: places.clone(),
        });

        let walk: CrowdParams = load_data_or_embedded(dir, "crowd/creatures.ron", ai::walk_from_ron).unwrap_or_default();
        let machines = MachineHome::load_ship(dir);
        let home = station::home(&station::load_all(dir));
        let lon = station::orbit::hang_longitude_deg(&home.orbit, EARTH_DAY_S).unwrap_or(0.0);
        let mut ship_ground = ShipGround::of(&ship, machines.as_ref(), places.values().map(|p| p.y), walk, lon).and_in_the_open(dir, &ship, machines.as_ref(), places.values().copied());
        // People stand at the door, so it opens for them before the attackers come.
        ship_ground.step(&feet, &[], 5.0);

        let mut world = hecs::World::new();
        for (i, f) in feet.iter().enumerate() {
            world.spawn((
                Controllable,
                Person((i as u64) + 1),
                Transform { position: *f + Vec3::Y * EYE_HEIGHT_M, ..Default::default() },
                Health { current: 100.0, max: 100.0 },
            ));
        }

        let from = at(way.from);
        let toward = (from - stand).normalize_or_zero();
        let start = stand + toward * ON_THE_WAY_M;
        let cols = ((n as f32).sqrt().ceil() as u32).max(1);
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
            feet,
            n,
            people_n,
            hits: 0,
        })
    }

    fn step(&mut self, dt: f32) -> Timed {
        let t0 = Instant::now();
        self.keep_people_up();

        let t = Instant::now();
        self.ship.step(&self.feet, &[], dt);
        let doors = ms(t);

        let t = Instant::now();
        let attackers: Vec<Vec3> = self.world.query::<(&AIBehavior, &Transform)>().iter().map(|(_, tf)| tf.position).collect();
        self.data.insert(CreatureGround::KEY, self.ship.round(&attackers));
        if let Some(mut ground) = self.data.get::<AttackGround>(AttackGround::KEY).cloned() {
            ground.people = self.feet.iter().enumerate().map(|(i, f)| ((i as u64) + 1, *f)).collect();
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

        self.hits += self.take_hits();
        Timed { total_ms: ms(t0), parts: [doors, ground, attack, ai, combat] }
    }

    /// The server keeps a person's health whole: what a blow takes is their own game's to count.
    fn keep_people_up(&mut self) {
        let people: Vec<hecs::Entity> = self.world.query::<(hecs::Entity, &Controllable)>().iter().map(|(e, _)| e).collect();
        for e in people {
            if let Ok(mut hp) = self.world.get::<&mut Health>(e) {
                hp.current = hp.max;
            }
            let _ = self.world.remove_one::<Dead>(e);
        }
    }

    fn take_hits(&self) -> u32 {
        self.data.get::<Mutex<Vec<Hit>>>(KEY_HITS).and_then(|m| m.lock().ok().map(|mut h| {
            let n = h.len() as u32;
            h.clear();
            n
        })).unwrap_or(0)
    }

    fn alive(&self) -> u32 {
        self.world
            .query::<(&AIBehavior, &Health, Option<&Dead>)>()
            .iter()
            .filter(|(_, hp, dead)| dead.is_none() && hp.current > 0.0)
            .count() as u32
    }

    fn in_reach(&self) -> u32 {
        let people: Vec<Vec3> = self.feet.clone();
        self.world
            .query::<(&AIBehavior, &Transform, Option<&Creature>, Option<&Dead>)>()
            .iter()
            .filter(|(_, tf, creature, dead)| {
                if dead.is_some() {
                    return false;
                }
                let reach = creature.map(|c| c.body_side * 0.5).unwrap_or(0.0) + REACH_M;
                people.iter().any(|p| tf.position.distance(*p) <= reach)
            })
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
