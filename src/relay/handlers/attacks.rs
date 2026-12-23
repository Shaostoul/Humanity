//! ONE ATTACK FOR EVERYBODY ON THIS SERVER (alien invasions rung 5a, 2026-12-23;
//! docs/design/alien-invasions.md, section 10). In the shared world the server decides everything about an
//! attack on the ship: when one comes, how strong it is, when the door gives, how it ends. It runs the very system a
//! person's own game runs (`humanity_systems::attacks`), in a small world of its own that holds the attackers
//! and a body for everybody who is on ([`ShipAttacks`]), and tells the games how it stands.
//!
//! WHAT IS SENT, all of it `game_attack` messages (read by src/engine/attack_events.rs):
//!   - to everybody in the world, `told`: how it stands, whole, about a quarter of a kilobyte. At once when it goes into
//!     another step, once a second while a number in it moves, and never for a clock that only runs down;
//!   - to one person, `you`: what they are at, and how long they are marked out of a drill;
//!   - `news`: what happened, said once, which each game puts into its person's language.
//! What comes back is `game_attack_work`: somebody wants to be at work somewhere, or has stopped. Whether they
//! stand there is asked here, of where this server has them, then and in every step until it is done.
//!
//! Nothing comes by itself while data/attacks/schedule.ron has `enough_on` at 0; an owner holds a drill
//! (`attack.drill`, admin/attacks.rs). Everybody's health is their own game's: here nobody is hurt
//! (rung 5d judges the blows).
//!
//! It costs nothing while nobody is on and nothing is under way, broken or hurt.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};

use glam::Vec3;
use humanity_core::ecs::components::{Controllable, Health, MachineInstanceId, PowerConsumer, Transform};
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::attack_guns::{self, Guns};
use humanity_systems::attack_jobs::{self, Fighting, Jobs, Target};
use humanity_systems::attack_news::News;
use humanity_systems::attack_told::{self, Told, Worth, Yours};
use humanity_systems::attacks::{self, AttackGround, AttackSystem, Attacks, Level, Person, Runs, Ways, Who};
use humanity_systems::{ai::AISystem, combat, livestock::CreatureRegistry};
use humanity_ship::wall_collision::EYE_HEIGHT_M;
use serde_json::{json, Value};

use super::game_interest::send_to;
use super::game_state::GameWorld;
use crate::relay::relay::RelayState;
use crate::relay::storage::{GameplayRules, Storage};

/// How long one step is, seconds.
const STEP_S: f32 = 0.1;
/// Numbers that moved are sent this often, seconds.
const NUMBERS_EVERY_S: f32 = 1.0;
/// How much further off than their own game asks somebody may be and still be at their work, metres: where the
/// server has them is a little late.
const SLACK_M: f32 = 0.8;
/// How often how things stand is saved, seconds, and the row they are saved in, beside the world's.
const SAVED_EVERY_S: f32 = 30.0;
const SAVED_AS: &str = "ship_attacks";
/// How often the owner's settings are read, seconds.
const RULES_EVERY_S: f32 = 2.0;
/// A person's health in this server's own small world, where it only says how many attackers they are worth.
const HEALTH: f32 = 100.0;

/// Somebody in the shared world: their key, the number of their body, and where their eye is, in the
/// ship's metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Here {
    pub key: String,
    pub who: Who,
    pub eye: Vec3,
}

/// Something to send: to everybody in the world, or to one of them.
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub to: Option<String>,
    pub message: Value,
}

/// The attacks on this server's ship.
pub struct ShipAttacks {
    data: DataStore,
    world: hecs::World,
    systems: Vec<Box<dyn System>>,
    /// Everybody who is on, by key: who they are, and their body in `world`.
    people: HashMap<String, (Who, hecs::Entity, Vec3)>,
    places: BTreeMap<String, Vec3>,
    pub level: Level,
    pub fighting: Fighting,
    /// What everybody was last told, how long ago, and what each was last told of their own part.
    sent: Told,
    since_s: f32,
    yours: HashMap<String, Yours>,
    /// Whoever asked for something, and has to be answered whatever came of it.
    asked: HashSet<String>,
}

impl ShipAttacks {
    /// Those of a ship whose places stand where `at` says, from the data files in `data_dir`.
    pub fn new(data_dir: &std::path::Path, at: impl Fn(&str) -> Option<Vec3>) -> ShipAttacks {
        let mut data = DataStore::new();
        attacks::load(&mut data, data_dir);
        match humanity_core::embedded_data::load_data_or_embedded(data_dir, "creatures.csv", CreatureRegistry::from_csv) {
            Ok(all) => data.insert("creature_registry", all),
            Err(e) => tracing::error!("Attacks: no creatures, so none can come: {e}"),
        }
        data.insert("damage_events", Mutex::new(Vec::<(u64, combat::damage::DamageEvent)>::new()));
        attacks::register(&mut data);
        let mut world = hecs::World::new();
        // The machines its guns are, on the ship's own power.
        for gun in data.get::<Guns>(attack_guns::KEY).iter().flat_map(|g| &g.guns) {
            world.spawn((MachineInstanceId(gun.machine.clone()), PowerConsumer { draw_watts: gun.rests_w, priority: 1, enabled: true }));
        }
        let places = data.get::<Ways>(attacks::WAYS_KEY).map(|w| attack_told::places(w, at)).unwrap_or_default();
        let systems: Vec<Box<dyn System>> = vec![Box::new(AttackSystem::default()), Box::new(AISystem::new()), Box::new(combat::CombatSystem::new())];
        ShipAttacks {
            data,
            world,
            systems,
            people: HashMap::new(),
            places,
            level: Level::default(),
            fighting: Fighting::default(),
            sent: Told::default(),
            since_s: 0.0,
            yours: HashMap::new(),
            asked: HashSet::new(),
        }
    }

    /// Read or change how things stand.
    pub fn with<R>(&self, f: impl FnOnce(&mut Attacks) -> R) -> R {
        attacks::with(&self.data, f).expect("registered in `new`")
    }

    /// The owner's rules, as far as an attack goes by them.
    pub fn play_by(&mut self, rules: &GameplayRules) {
        let levels = rules.levels_in_play();
        let of = |setting: &str| levels.get(setting).map_or("", String::as_str);
        self.level = Level::from_level(of("attacks")).unwrap_or_default();
        self.fighting = Fighting::from_level(of("fighting")).unwrap_or_default();
    }

    /// Can a drill be held now? Why not, in words for the owner.
    pub fn may_drill(&self) -> Result<(), &'static str> {
        if self.level == Level::Off {
            return Err("Attacks are off in this server's gameplay rules.");
        }
        if self.people.is_empty() {
            return Err("Nobody is in the shared world to hold it with.");
        }
        self.with(|a| match (&a.now, a.broken.is_empty()) {
            (Some(_), _) => Err("One is under way already."),
            (None, false) => Err("The door is really broken. Hold one when it has been mended."),
            (None, true) => Ok(()),
        })
    }

    /// Is there nothing to do: nobody on, and nothing under way, broken or hurt?
    pub fn idle(&self) -> bool {
        self.people.is_empty() && self.with(|a| a.now.is_none() && a.broken.is_empty() && a.hurt.is_empty() && a.ask.is_none())
    }

    /// Everybody's body here is where they are now; whoever has gone has none, and no part in it.
    fn stand(&mut self, here: &[Here]) {
        let gone: Vec<String> = self.people.iter().filter(|(key, (who, ..))| !here.iter().any(|h| h.key == **key && h.who == *who)).map(|(key, _)| key.clone()).collect();
        for key in gone {
            if let Some((who, body, _)) = self.people.remove(&key) {
                let _ = self.world.despawn(body);
                self.with(|a| a.people.remove(&who));
            }
            self.yours.remove(&key);
            self.asked.remove(&key);
        }
        for h in here {
            let t = Transform { position: h.eye, ..Default::default() };
            let whole = Health { current: HEALTH, max: HEALTH };
            match self.people.get_mut(&h.key) {
                Some((_, body, eye)) => {
                    *eye = h.eye;
                    let _ = self.world.insert(*body, (t, whole));
                }
                None => {
                    let body = self.world.spawn((Controllable, Person(h.who), t, whole));
                    self.people.insert(h.key.clone(), (h.who, body, h.eye));
                }
            }
        }
    }

    /// Where attacks can happen now, and with whom.
    fn ground(&self) -> AttackGround {
        let feet = |eye: Vec3| eye - Vec3::Y * EYE_HEIGHT_M;
        AttackGround {
            runs: Runs::ForAll,
            level: self.level,
            fighting: self.fighting,
            people: self.people.values().map(|(who, _, eye)| (*who, feet(*eye))).collect(),
            places: self.places.clone(),
        }
    }

    /// `dt` seconds more, with `here` the people who are on, and what there is to tell of it.
    pub fn step(&mut self, here: &[Here], dt: f32) -> Vec<Word> {
        self.stand(here);
        let ground = self.ground();
        // Whoever walked away from their work has stopped.
        if let Some(ways) = self.data.get::<Ways>(attacks::WAYS_KEY) {
            let guns = self.data.get::<Guns>(attack_guns::KEY);
            self.with(|a| {
                let at_work: Vec<(Who, Target)> = a.at_work().map(|(who, w)| (who, w.at.clone())).collect();
                for (who, at) in at_work {
                    let there = ground.people.iter().find(|(w, _)| *w == who).is_some_and(|(_, feet)| attack_jobs::near(a, ways, guns, &ground, &at, *feet, SLACK_M));
                    if !there {
                        attack_jobs::stop(a, who);
                    }
                }
            });
        }
        self.data.insert(AttackGround::KEY, ground);
        for system in &mut self.systems {
            system.tick(&mut self.world, dt, &self.data);
        }
        self.words(dt)
    }

    /// `key` wants to be at work at `at`, or has stopped. Told again either way in the next step.
    pub fn work(&mut self, key: &str, at: Option<&Target>) {
        let Some((who, ..)) = self.people.get(key) else { return };
        let who = *who;
        self.asked.insert(key.to_string());
        let ground = self.ground();
        let (Some(ways), Some(jobs)) = (self.data.get::<Ways>(attacks::WAYS_KEY), self.data.get::<Jobs>(attack_jobs::KEY)) else { return };
        let guns = self.data.get::<Guns>(attack_guns::KEY);
        let feet = ground.people.iter().find(|(w, _)| *w == who).map(|(_, f)| *f);
        self.with(|a| match (at, feet) {
            (Some(at), Some(feet)) if attack_jobs::near(a, ways, guns, &ground, at, feet, SLACK_M) => {
                attack_jobs::start(a, who, jobs, ways, at, ground.fighting);
            }
            _ => attack_jobs::stop(a, who),
        });
    }

    /// What there is to tell after a step: how it stands and what happened to everybody, then to each their own.
    fn words(&mut self, dt: f32) -> Vec<Word> {
        self.since_s += dt;
        let (told, news) = self.with(|a| {
            a.sounds.clear();
            (Told::of(a), std::mem::take(&mut a.news))
        });
        let mut words = Vec::new();
        let mut say = |to: Option<String>, what: (&str, Option<Value>), news: Vec<&News>| {
            let mut message = json!({ "type": "game_attack" });
            if let Some(v) = &what.1 {
                message[what.0] = v.clone();
            }
            if !news.is_empty() {
                message["news"] = json!(news);
            }
            if what.1.is_some() || !news.is_empty() {
                words.push(Word { to, message });
            }
        };
        let send = match told.worth(&self.sent) {
            Worth::Now => true,
            Worth::Soon => self.since_s >= NUMBERS_EVERY_S,
            Worth::Nothing => false,
        };
        say(None, ("told", send.then(|| json!(told))), news.iter().filter(|(whom, _)| whom.is_none()).map(|(_, n)| n).collect());
        if send {
            (self.sent, self.since_s) = (told, 0.0);
        }
        for (key, (who, ..)) in &self.people {
            let yours = self.with(|a| Yours::of(a, *who));
            let new = yours.is_new(self.yours.get(key).unwrap_or(&Yours::default())) || self.asked.remove(key);
            say(Some(key.clone()), ("you", new.then(|| json!(yours))), news.iter().filter(|(whom, _)| *whom == Some(*who)).map(|(_, n)| n).collect());
            self.yours.insert(key.clone(), yours);
        }
        words
    }

    /// How it stands, for somebody who has just come in.
    pub fn welcome(&self) -> Value {
        json!({ "told": self.with(|a| Told::of(a)) })
    }

    pub fn save_to_db(&self, db: &Storage) -> Result<(), String> {
        let mut now = self.with(|a| a.clone());
        // Nobody's part in it outlives them being here, and a body's number means nothing after a restart.
        now.people.clear();
        let json = serde_json::to_string(&now).map_err(|e| format!("serialize: {e}"))?;
        db.save_game_world(SAVED_AS, &json, 0.0, 0).map_err(|e| format!("save: {e}"))
    }

    /// As it was when the server stopped, with one that was under way over (`attacks::after_a_stop`).
    pub fn restore_from_db(&mut self, db: &Storage) {
        let saved = match db.load_game_world(SAVED_AS) {
            Ok(Some(s)) => s.snapshot_json,
            Ok(None) => return,
            Err(e) => return tracing::warn!("Attacks: how they stood could not be read: {e}"),
        };
        match serde_json::from_str::<Attacks>(&saved) {
            Ok(saved) => attacks::restore(&self.data, &attacks::after_a_stop(saved, self.data.get::<Ways>(attacks::WAYS_KEY))),
            Err(e) => tracing::warn!("Attacks: how they stood could not be read: {e}"),
        }
    }
}

/// Everybody in the shared world.
fn everybody(world: &GameWorld) -> Vec<Here> {
    let people = world.entities.iter().filter(|(_, e)| e.entity_type == "player");
    people.filter_map(|(id, e)| Some(Here { key: e.owner.clone()?, who: *id, eye: Vec3::from_array(e.position) })).collect()
}

/// Run them for as long as the server runs: a step ten times a second, in a task of its own, so an attack never
/// keeps the world waiting.
pub async fn run(state: Arc<RelayState>) {
    let mut ship = {
        let world = state.game_world.read().await;
        ShipAttacks::new(&humanity_core::storage::data_dir(), |id| world.rooms.iter().find(|r| r.id == id).map(|r| Vec3::from_array(r.position)))
    };
    ship.restore_from_db(&state.db);
    *state.attacks.lock().await = Some(ship);

    let mut every = tokio::time::interval(std::time::Duration::from_secs_f32(STEP_S));
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let (mut rules_in_s, mut save_in_s) = (0.0, SAVED_EVERY_S);
    loop {
        every.tick().await;
        let here = everybody(&*state.game_world.read().await);
        let mut attacks = state.attacks.lock().await;
        let Some(ship) = attacks.as_mut() else { return };
        if here.is_empty() && ship.idle() {
            continue;
        }
        (rules_in_s, save_in_s) = (rules_in_s - STEP_S, save_in_s - STEP_S);
        if rules_in_s <= 0.0 {
            rules_in_s = RULES_EVERY_S;
            ship.play_by(&state.db.get_server_settings().unwrap_or_default().gameplay_rules);
        }
        let words = ship.step(&here, STEP_S);
        if save_in_s <= 0.0 {
            save_in_s = SAVED_EVERY_S;
            if let Err(e) = ship.save_to_db(&state.db) {
                tracing::warn!("Attacks: not saved: {e}");
            }
        }
        drop(attacks);
        for w in words {
            let to = w.to.map_or_else(|| here.iter().map(|h| h.key.clone()).collect(), |key| HashSet::from([key]));
            send_to(&state, to, &w.message);
        }
    }
}

/// The welcome's `attack`: how it stands, null on a server that has none.
pub async fn welcome_field(state: &RelayState) -> Value {
    state.attacks.lock().await.as_ref().map_or(Value::Null, ShipAttacks::welcome)
}

/// A `game_attack_work`.
pub async fn handle_work(state: &RelayState, key: &str, raw: &Value) {
    let at = raw.get("at").and_then(|at| serde_json::from_value::<Target>(at.clone()).ok());
    if let Some(ship) = state.attacks.lock().await.as_mut() {
        ship.work(key, at.as_ref());
    }
}

#[cfg(test)]
#[path = "attacks_tests.rs"]
mod tests;
