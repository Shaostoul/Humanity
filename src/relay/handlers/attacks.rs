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
//! THE ATTACKERS THEMSELVES (rungs 5b to 5d). They walk here, among the ship's own walls, doors and furniture. Where they
//! are goes to everybody near ten times a second, twelve bytes each and down each person's own connection
//! (`pictures`, humanity_systems::attack_seen), and never through the channel that carries the chat. What comes back:
//!   - `game_attack_strike`: somebody struck one. Whether they could is judged here (humanity_systems::attack_strikes);
//!   - `game_attack_aim`: somebody has their hands on a gun, or has let go of it;
//!   - `game_attack_down`: somebody has died, or is up again. Nobody goes for the dead;
//!   - `game_strike_person`: somebody struck another person, attack or no attack. Whether they could, and whether it takes
//!     anything, is judged here (humanity_systems::people_blows); whoever is near hears of it in a `game_struck`.
//! A blow on a person goes to them as `blows`: what their armour stops, and what health they have left, is their own
//! game's to count.
//!
//! One comes by itself only while `enough_on` people are on (data/attacks/schedule.ron); an owner starts one, or
//! holds a drill, whenever there is somebody (admin/attacks.rs).
//!
//! It costs nothing while nobody is on and nothing is under way, broken or hurt.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};

use glam::Vec3;
use humanity_core::ecs::components::{AIBehavior, Controllable, Dead, Health, MachineInstanceId, PowerConsumer, Transform};
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_core::ecs::systems::System;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::abilities::AbilityRegistry;
use humanity_systems::attack_guns::{self, Guns, Hand};
use humanity_systems::attack_jobs::{self, Fighting, Jobs, Target};
use humanity_systems::attack_news::News;
use humanity_systems::attack_seen::{Blow, Picture};
use humanity_systems::attack_strikes::{self, Judge, No, Strike, Striker};
use humanity_systems::attack_told::{self, Told, Worth, Yours};
use humanity_systems::attacks::{self, AttackGround, AttackSystem, Attacks, Level, Person, Runs, Ways, Who};
use humanity_systems::ai::{self, AISystem, CreatureGround, ShipGround};
use humanity_systems::equipment::EquipmentRegistry;
use humanity_systems::harm::{self, Harm};
use humanity_systems::hit_feel::{self, Hit};
use humanity_systems::combat::hold::{self, Hold, Holds};
use humanity_systems::combat::hold_live::{self, Live, Maps};
use humanity_systems::combat::places::{self, harm_by_place, Hurt, Places, Spot};
use humanity_systems::people_blows::{self, People, Rules, Stands};
use humanity_systems::{combat, livestock::CreatureRegistry, time::EARTH_DAY_S};
use humanity_ship::at_home::Homes;
use humanity_ship::floor::Floor;
use humanity_ship::home_cells::RingMap;
use humanity_ship::crowd_nav::CrowdParams;
use humanity_ship::machines::MachineHome;
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::station;
use humanity_ship::wall_collision::EYE_HEIGHT_M;
use serde::Deserialize;
use serde_json::{json, Value};

use super::game_interest::send_all;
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
/// How near a gun's cabinet somebody has to stand to have their hands on it, metres, and how long after their last
/// word they have let go, seconds.
const HANDS_M: f32 = 2.7;
const LET_GO_S: f32 = 1.0;
/// How often how things stand is saved, seconds, and the row they are saved in, beside the world's.
const SAVED_EVERY_S: f32 = 30.0;
const SAVED_AS: &str = "ship_attacks";
/// Hold of ring 2, saved beside the attacks.
const HOLD_SAVED_AS: &str = "ship_hold";
/// How long it takes a door to be all the way open or shut, seconds, and more.
const SETTLED_S: f32 = 5.0;
/// How often the owner's settings are read, seconds.
const RULES_EVERY_S: f32 = 2.0;
/// A person's health in this server's own small world, where it only says how many attackers they are worth.
const HEALTH: f32 = 100.0;

/// Somebody in the shared world: their key, the number of their body, where their eye is, in the ship's metres, and
/// whether their line has dropped, so that their body only stands there until they are back.
#[derive(Debug, Clone, PartialEq)]
pub struct Here {
    pub key: Arc<str>,
    pub who: Who,
    pub eye: Vec3,
    pub away: bool,
}

/// Somebody's word of how they want the gun they are at.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Aim {
    pub gun: String,
    pub yaw: f32,
    pub pitch: f32,
    #[serde(default)]
    pub fire: bool,
}

/// Where somebody's feet are, under their eye.
fn feet(eye: Vec3) -> Vec3 {
    eye - Vec3::Y * EYE_HEIGHT_M
}

/// Something to send: to everybody in the world, or to one of them.
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub to: Option<Arc<str>>,
    pub message: Value,
}

/// The attacks on this server's ship.
pub struct ShipAttacks {
    data: DataStore,
    world: hecs::World,
    systems: Vec<Box<dyn System>>,
    /// Everybody who is on, by their number: a key is some 3,900 letters, and this is gone through ten times a second.
    people: HashMap<Who, Aboard>,
    places: BTreeMap<String, Vec3>,
    /// What the attackers walk on, and the walls and doors in their way.
    ship: ShipGround,
    /// Where the homes are, whoever lives there.
    homes: Homes,
    /// Where guns fire and a person may be hurt (data/combat/places.ron).
    combat_places: Places,
    /// The first ring's floor, for naming the ring, town and street of a pair of feet.
    floor: Option<Floor>,
    /// Each ring's map, for the towns.
    rings: Vec<RingMap>,
    /// Who holds each ring 2 street (data/combat/hold.ron).
    hold_rules: Hold,
    hold: Live,
    /// Ring 2's ship x minus the same row on ring 1. None: hold is not counted.
    ring2_shift: Option<f64>,
    /// Ring 2's two ends, ship x.
    ring2_x: Option<(f64, f64)>,
    /// Ring 1's fore end, ship x.
    ring1_x0: f64,
    /// Hold last sent, as whole percents, and who held each town.
    hold_sent: Vec<Vec<u8>>,
    towns_sent: Vec<&'static str>,
    /// Seconds gathered for hold's own clock, and whether hold is counted on this ship.
    hold_clock_s: f32,
    hold_on: bool,
    /// How fast somebody can run at each walking pace (data/game.csv), m/s.
    runs: BTreeMap<String, f32>,
    pub level: Level,
    pub fighting: Fighting,
    /// What everybody was last told, how long ago, and what each was last told of their own part.
    sent: Told,
    since_s: f32,
    yours: HashMap<Who, Yours>,
    /// Whoever asked for something, and has to be answered whatever came of it.
    asked: HashSet<Who>,
    /// The attackers' own clock, seconds, and how many steps they have been about: what everybody's pictures of them go by.
    clock_s: f64,
    steps: u32,
    judge: Judge,
    /// Everybody, as people's blows on each other are judged by; the blows since the last step; and whether the doors have been
    /// brought to where people stand since then.
    folk: People,
    rules: Rules,
    struck: Vec<people_blows::Blow>,
    doors_now: bool,
    /// What each person near is sent of them after this step, with their key.
    pictures: Vec<(Arc<str>, Vec<u8>)>,
}

/// Somebody who is on: their key and number, their body in the attack's world, their eye, whether they have died (their own
/// game says so) or their line has dropped, and what they have their hands on, if that is a gun.
struct Aboard {
    key: Arc<str>,
    who: Who,
    body: hecs::Entity,
    eye: Vec3,
    down: bool,
    away: bool,
    hand: Option<AtGun>,
}

/// Somebody's hands on a gun: which, how they want it, and how long ago they said so, seconds.
struct AtGun {
    gun: String,
    hand: Hand,
    said_s: f32,
}

impl Aboard {
    /// Nobody goes for them, and no blow is theirs or lands on them.
    fn out(&self) -> bool {
        self.down || self.away
    }
}

impl ShipAttacks {
    /// Those of `ship`, from the data files in `data_dir`.
    pub fn new(data_dir: &std::path::Path, ship: &ShipStructure) -> ShipAttacks {
        let mut data = DataStore::new();
        attacks::load(&mut data, data_dir);
        match load_data_or_embedded(data_dir, "creatures.csv", CreatureRegistry::from_csv) {
            Ok(all) => data.insert("creature_registry", all),
            Err(e) => tracing::error!("Attacks: no creatures, so none can come: {e}"),
        }
        data.insert("damage_events", Mutex::new(Vec::<(u64, combat::damage::DamageEvent)>::new()));
        data.insert(hit_feel::KEY_HITS, Mutex::new(Vec::<Hit>::new()));
        // What a blow of somebody's does.
        match load_data_or_embedded(data_dir, "equipment.csv", EquipmentRegistry::from_csv) {
            Ok(all) => data.insert(attack_strikes::GEAR_KEY, all),
            Err(e) => tracing::error!("Attacks: no weapons, so everybody strikes with bare hands: {e}"),
        }
        match load_data_or_embedded(data_dir, "abilities.csv", AbilityRegistry::from_csv) {
            Ok(all) => data.insert(attack_strikes::ABILITIES_KEY, all),
            Err(e) => tracing::error!("Attacks: no abilities, so none does anything to an attacker: {e}"),
        }
        attacks::register(&mut data);
        let mut world = hecs::World::new();
        // The machines its guns are, on the ship's own power.
        for gun in data.get::<Guns>(attack_guns::KEY).iter().flat_map(|g| &g.guns) {
            world.spawn((MachineInstanceId(gun.machine.clone()), PowerConsumer { draw_watts: gun.rests_w, priority: 1, enabled: true }));
        }
        let at = |id: &str| ship.zones.iter().find(|z| z.id == id).map(|z| z.origin_vec());
        let places = data.get::<Ways>(attacks::WAYS_KEY).map(|w| attack_told::places(w, at)).unwrap_or_default();
        let walk: CrowdParams = load_data_or_embedded(data_dir, "crowd/creatures.ron", ai::walk_from_ron).unwrap_or_else(|e| {
            tracing::error!("Attacks: how attackers walk was not read, so they walk as people do: {e}");
            CrowdParams::default()
        });
        let machines = MachineHome::load_ship(data_dir);
        // The home hangs where the games have it (engine/world_load.rs), so the shops shut here when they shut there.
        let home = station::home(&station::load_all(data_dir));
        let lon = station::orbit::hang_longitude_deg(&home.orbit, EARTH_DAY_S).unwrap_or(0.0);
        let ground = ShipGround::of(ship, machines.as_ref(), places.values().map(|p| p.y), walk, lon).and_in_the_open(data_dir, ship, machines.as_ref(), places.values().copied());
        let (walls, furniture, doors) = ground.counts();
        tracing::info!("Attacks: the ship has {walls} walls, {furniture} pieces of furniture and {doors} doors in their way");
        let systems: Vec<Box<dyn System>> = vec![Box::new(AttackSystem::default()), Box::new(AISystem::new()), Box::new(combat::CombatSystem::new())];
        let (hold_rules, hold_file) = match load_data_or_embedded(data_dir, hold::FILE, Hold::from_ron) {
            Ok(h) => (h, true),
            Err(e) => {
                tracing::error!("Attacks: hold.ron was not read, so hold is not counted: {e}");
                // load_data_or_embedded already tried the copy built into the exe. Without the file,
                // invent no rates: hold stays off, and the live streets stay empty.
                (
                    Hold {
                        start_ring1: 1.0,
                        start_ring2: 0.0,
                        held_at: 1.0,
                        lost_at: 0.0,
                        take_per_person_hour: 0.0,
                        most_count: 1,
                        lose_per_alien_hour: 0.0,
                        back_per_hour: 0.0,
                        floor: 0.0,
                        few: 1,
                        town_held_share: 1.0,
                        streets: 0,
                        towns: 0,
                        first_ring: 2,
                        first_town: 1,
                    },
                    false,
                )
            }
        };
        let hold = Live::start(&hold_rules);
        let hold_sent = hold.percents();
        let towns_sent: Vec<&'static str> = (1..=hold_rules.towns)
            .map(|t| match hold_live::town_who(&hold_rules, &hold, t) {
                Holds::People => "people",
                Holds::Aliens => "aliens",
                Holds::Neither => "neither",
            })
            .collect();
        let ring2_shift = hold_live::ring2_shift(ship);
        if ring2_shift.is_none() {
            tracing::error!("Attacks: ring 2's place on the ship was not found, so hold is not counted");
        }
        ShipAttacks {
            data,
            world,
            systems,
            people: HashMap::new(),
            places,
            ship: ground,
            homes: Homes::of(ship),
            combat_places: load_data_or_embedded(data_dir, places::FILE, Places::from_ron).unwrap_or_else(|e| {
                tracing::error!("Attacks: places.ron was not read, so nobody is hurt anywhere: {e}");
                Places { rows: Vec::new() }
            }),
            floor: ship.floor,
            rings: ship.rings.clone(),
            hold_rules,
            hold,
            ring2_shift,
            ring2_x: hold_live::ring2_ends(ship),
            ring1_x0: ship.floor.as_ref().map(|f| f.ends_x[0]).unwrap_or(0.0),
            hold_sent,
            towns_sent,
            hold_clock_s: 0.0,
            hold_on: hold_file && ring2_shift.is_some(),
            runs: load_data_or_embedded(data_dir, "game.csv", run_speeds).unwrap_or_default(),
            level: Level::default(),
            fighting: Fighting::default(),
            sent: Told::default(),
            since_s: 0.0,
            yours: HashMap::new(),
            asked: HashSet::new(),
            clock_s: 1.0,
            steps: 0,
            judge: Judge::default(),
            folk: People::on(ship.round_m()),
            rules: load_data_or_embedded(data_dir, people_blows::FILE, Rules::from_ron).unwrap_or_else(|e| {
                tracing::error!("Attacks: the rules for people's blows on each other were not read, so the shipped ones hold: {e}");
                Rules::default()
            }),
            struck: Vec::new(),
            doors_now: false,
            pictures: Vec::new(),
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
        self.data.insert(harm::KEY, rules.harm());
        self.ship.run_mps = self.runs.get(of("walk_pace")).copied();
    }

    /// Can a drill be held now, or a real one started? Why not, in words for the owner.
    pub fn may_begin(&self, drill: bool) -> Result<(), &'static str> {
        if self.level == Level::Off {
            return Err("Attacks are off in this server's gameplay rules.");
        }
        if self.level == Level::Drills && !drill {
            return Err("This server's gameplay rules have drills only. Hold a drill, or change Attacks first.");
        }
        if self.people.is_empty() {
            return Err("Nobody is in the shared world to have it with.");
        }
        self.with(|a| match &a.now {
            Some(_) => Err("One is under way already."),
            None if drill && !a.broken.is_empty() => Err("The door is really broken. Hold one when it has been mended."),
            None => Ok(()),
        })
    }

    /// Is there nothing to do: nobody on, and nothing under way, broken or hurt?
    pub fn idle(&self) -> bool {
        self.people.is_empty() && self.with(|a| a.now.is_none() && a.broken.is_empty() && a.hurt.is_empty() && a.ask.is_none())
    }

    /// Everybody's body here is where they are now; whoever has gone has none, and no part in it.
    fn stand(&mut self, here: &[Here]) {
        let on: HashSet<Who> = here.iter().map(|h| h.who).collect();
        let gone: Vec<Who> = self.people.keys().filter(|who| !on.contains(who)).copied().collect();
        for who in gone {
            if let Some(p) = self.people.remove(&who) {
                let _ = self.world.despawn(p.body);
                self.with(|a| a.people.remove(&who));
            }
            self.yours.remove(&who);
            self.asked.remove(&who);
        }
        for h in here {
            let t = Transform { position: h.eye, ..Default::default() };
            let whole = Health { current: HEALTH, max: HEALTH };
            match self.people.get_mut(&h.who) {
                Some(p) => {
                    (p.eye, p.away) = (h.eye, h.away);
                    // Their game says it again when it is back, if they are still dead by then.
                    p.down &= !h.away;
                    // Nobody goes for somebody who has died or is away; and whatever hurt them here is their own game's to count.
                    let health = if p.out() { Health { current: 0.0, max: HEALTH } } else { whole };
                    let _ = self.world.insert(p.body, (t, health));
                    let _ = self.world.remove_one::<Dead>(p.body);
                }
                None => {
                    let body = self.world.spawn((Controllable, Person(h.who), t, whole));
                    self.people.insert(h.who, Aboard { key: h.key.clone(), who: h.who, body, eye: h.eye, down: false, away: h.away, hand: None });
                }
            }
        }
    }

    /// Whose `key` is, of those who are on.
    fn by_key(&self, key: &str) -> Option<&Aboard> {
        self.people.values().find(|p| *p.key == *key)
    }

    /// Whether a person may be hurt at these feet: game-modes.md 7.5 asks combat/places.rs.
    fn hurt_here(&self, feet: glam::Vec3) -> bool {
        let spot = Spot::on(self.floor.as_ref(), &self.rings, &self.homes, feet);
        harm_by_place(&self.combat_places, spot).hurt == Hurt::Yes
    }

    fn by_key_mut(&mut self, key: &str) -> Option<&mut Aboard> {
        self.people.values_mut().find(|p| *p.key == *key)
    }

    /// Where attacks can happen now, and with whom.
    fn places(&self) -> AttackGround {
        AttackGround {
            runs: Runs::ForAll,
            level: self.level,
            fighting: self.fighting,
            people: self.people.values().map(|p| (p.who, feet(p.eye))).collect(),
            places: self.places.clone(),
        }
    }

    /// `dt` seconds more, with `here` the people who are on, and what there is to tell of it.
    pub fn step(&mut self, here: &[Here], dt: f32) -> Vec<Word> {
        self.stand(here);
        let homes = &self.homes;
        let stands: Vec<Stands> = self.people.values().map(|p| {
            let at = feet(p.eye);
            Stands { who: p.who, feet: at, out: p.out(), home: homes.hold(at), hurt_here: self.hurt_here(at) }
        }).collect();
        self.folk.step(stands.into_iter(), &self.rules, dt);
        let ground = self.places();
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
        // The walls and doors round the attackers, while there are any, and between a gun in somebody's hands and people.
        let attackers: Vec<Vec3> = self.world.query::<(&AIBehavior, &Transform)>().iter().map(|(_, t)| t.position).collect();
        let aimed = self.before_the_guns(&ground);
        self.doors_now = !attackers.is_empty() || !aimed.is_empty();
        if !self.doors_now {
            self.data.remove(CreatureGround::KEY);
        } else {
            self.move_doors(&ground, dt);
            let feet: Vec<Vec3> = ground.people.iter().map(|(_, at)| *at).collect();
            let sent_to: Vec<Vec3> = self.world.query::<&ai::Errand>().iter().map(|e| e.to).collect();
            let after = feet.iter().filter(|f| attackers.iter().any(|a| a.distance(**f) < ai::NEAR_M));
            let round: Vec<Vec3> = attackers.iter().chain(&sent_to).chain(after).chain(&aimed).copied().collect();
            self.data.insert(CreatureGround::KEY, self.ship.round(&round));
        }
        self.data.insert(AttackGround::KEY, ground);
        self.at_the_guns(dt);
        for system in &mut self.systems {
            system.tick(&mut self.world, dt, &self.data);
        }
        // Whom of ours a gun hit that somebody aimed.
        let harm = Harm::from_store(&self.data);
        for b in self.with(|a| std::mem::take(&mut a.on_ours)) {
            let hurts = b.hurts && self.folk.hurts(b.by, b.on, harm);
            self.struck.push(people_blows::Blow { hurts, ..b });
        }
        let blows = self.look(dt);
        self.step_hold(dt);
        self.words(dt, &blows)
    }

    /// Count who stands on each ring 2 street and update hold. Ring 1 stays held.
    /// Hold has its own clock: seconds are added up, and the count and the step run every few seconds.
    fn step_hold(&mut self, dt: f32) {
        if !self.hold_on {
            return;
        }
        self.hold_clock_s += dt;
        if self.hold_clock_s < hold_live::EVERY_S && dt < hold_live::EVERY_S {
            return;
        }
        let gathered = self.hold_clock_s;
        self.hold_clock_s = 0.0;
        let people: Vec<(Vec3, bool)> = self.people.values().map(|p| (feet(p.eye), p.out())).collect();
        let bodies = hold_live::bodies_of(&self.world, &people);
        let maps = Maps {
            floor: self.floor.as_ref(),
            rings: &self.rings,
            homes: &self.homes,
            ring2_shift: self.ring2_shift.unwrap_or(0.0),
            ring1_x0: self.ring1_x0,
            ring2_x: self.ring2_x,
        };
        let crowds = hold_live::crowds(&self.hold_rules, &maps, &bodies);
        hold_live::step(&self.hold_rules, &mut self.hold, &crowds, gathered);
    }

    /// Hold while the rest of the attack step is idle: the clock still runs.
    pub fn hold_while_idle(&mut self, dt: f32) -> Option<Value> {
        self.step_hold(dt);
        self.take_hold_word(false)
    }

    fn town_words(&self) -> Vec<&'static str> {
        (1..=self.hold_rules.towns)
            .map(|t| match hold_live::town_who(&self.hold_rules, &self.hold, t) {
                Holds::People => "people",
                Holds::Aliens => "aliens",
                Holds::Neither => "neither",
            })
            .collect()
    }

    fn hold_told(&self) -> Value {
        json!({ "streets": self.hold.percents(), "towns": self.town_words() })
    }

    /// Hold to send: all of it when `whole`, else only streets whose percent changed.
    fn take_hold_word(&mut self, whole: bool) -> Option<Value> {
        let now = self.hold.percents();
        let towns = self.town_words();
        if self.hold_sent.is_empty() {
            self.hold_sent = now.clone();
            self.towns_sent = towns.clone();
            return whole.then(|| json!({ "streets": now, "towns": towns }));
        }
        let changed = hold_live::changed_percents(&self.hold_sent, &now);
        let towns_moved = towns != self.towns_sent;
        if changed.is_empty() && !towns_moved {
            return None;
        }
        self.hold_sent = now;
        self.towns_sent = towns.clone();
        if whole {
            return Some(self.hold_told());
        }
        let mut word = json!({ "changed": changed });
        if towns_moved {
            word["towns"] = json!(towns);
        }
        Some(word)
    }

    /// Where each gun hangs that somebody has their hands on, and the feet of everybody it could reach. How far is asked
    /// straight here and wherever attackers are: every gun and every way in is by Main Street, half a ring from the line where the
    /// metres round it start again.
    fn before_the_guns(&self, ground: &AttackGround) -> Vec<Vec3> {
        let (Some(guns), Some(ways)) = (self.data.get::<Guns>(attack_guns::KEY), self.data.get::<Ways>(attacks::WAYS_KEY)) else { return Vec::new() };
        let in_hand = self.people.values().filter_map(|p| guns.get(&p.hand.as_ref()?.gun));
        let hangs = in_hand.filter_map(|g| Some((*self.places.get(&ways.get(&g.way)?.zone)? + Vec3::new(g.at.0, 0.0, g.at.2), g.reach_m)));
        hangs.flat_map(|(at, reach)| ground.people.iter().map(|(_, feet)| *feet).filter(move |f| f.distance(at) < reach).chain([at])).collect()
    }

    /// The ship's doors, `dt` seconds on: open where somebody stands, and as an attack holds them.
    fn move_doors(&mut self, ground: &AttackGround, dt: f32) {
        let feet: Vec<Vec3> = ground.people.iter().map(|(_, at)| *at).collect();
        let held: Vec<_> = match self.data.get::<Ways>(attacks::WAYS_KEY) {
            Some(ways) => self.with(|a| a.doors(ways)).into_iter().filter_map(|(way, door, hold)| Some((ground.at(way, door)?, hold))).collect(),
            None => Vec::new(),
        };
        self.ship.step(&feet, &held, dt);
    }

    /// `key` says they struck another person.
    pub fn strike_person(&mut self, key: &str, asked: &people_blows::Strike) -> Result<(), No> {
        let by = self.by_key(key).filter(|p| !p.down).ok_or(No::Nobody)?.who;
        // Nobody keeps the doors while there are no attackers: they are where people have stood long enough to open them.
        if !self.doors_now {
            let ground = self.places();
            self.move_doors(&ground, SETTLED_S);
            self.doors_now = true;
        }
        let ship = &self.ship;
        let blow = self.folk.strike(by, asked, Harm::from_store(&self.data), &self.data, |a, b| ship.round(&[a, b]).between(a, b))?;
        self.struck.push(blow);
        Ok(())
    }

    /// Whoever has their hands on a gun has them there for this step, if they stand at it.
    fn at_the_guns(&mut self, dt: f32) {
        let (Some(guns), Some(ways)) = (self.data.get::<Guns>(attack_guns::KEY), self.data.get::<Ways>(attacks::WAYS_KEY)) else { return };
        let places = &self.places;
        for p in self.people.values_mut() {
            let Some(at) = &mut p.hand else { continue };
            at.said_s += dt;
            let stand = guns.get(&at.gun).and_then(|g| {
                let zone = places.get(&ways.get(&g.way)?.zone)?;
                Some(*zone + Vec3::new(g.stand.0, 0.0, g.stand.1))
            });
            let there = stand.is_some_and(|s| s.distance(feet(p.eye)) < HANDS_M);
            if !there || p.down || at.said_s > LET_GO_S {
                p.hand = None;
                continue;
            }
            let taken = attacks::with(&self.data, |a| {
                let g = a.now.as_mut()?.guns.get_mut(&at.gun)?;
                // One person at a time: whoever had it in the last step, else whoever comes first in this one.
                if g.hand.is_none() && g.manned.is_none_or(|w| w == p.who) {
                    g.hand = Some(at.hand);
                }
                Some(())
            });
            at.hand.fire = false;
            if taken.flatten().is_none() {
                p.hand = None;
            }
        }
    }

    /// Everybody's own picture of the attackers after a step, and the blows that landed on people in it.
    fn look(&mut self, dt: f32) -> Vec<Blow> {
        self.pictures.clear();
        let hits = self.data.get::<Mutex<Vec<Hit>>>(hit_feel::KEY_HITS).and_then(|m| m.lock().ok().map(|mut h| std::mem::take(&mut *h))).unwrap_or_default();
        self.clock_s += f64::from(dt);
        let at_ms = (self.clock_s * 1000.0) as u64 as u32;
        let (world, ways, places) = (&self.world, self.data.get::<Ways>(attacks::WAYS_KEY), &self.places);
        let judge = &mut self.judge;
        let all = attacks::with(&self.data, |a| {
            judge.remember(a.now.as_ref(), world, at_ms);
            let now = a.now.as_ref()?;
            let origin = places.get(&ways?.get(&now.way)?.zone)?;
            Some(Picture::of(now, world, *origin, at_ms, &hits, |e| attacks::who_is(world, e)))
        });
        let Some(all) = all.flatten().filter(|p| !p.is_empty()) else { return Vec::new() };
        self.steps = self.steps.wrapping_add(1);
        for p in self.people.values() {
            if let Some(seen) = all.to(p.who, p.eye, self.steps) {
                self.pictures.push((p.key.clone(), seen.bytes()));
            }
        }
        all.blows
    }

    /// What each person near is sent of the attackers after the last step, with their key (`attack_seen::Seen`).
    pub fn pictures(&self) -> &[(Arc<str>, Vec<u8>)] {
        &self.pictures
    }

    /// `key` says they struck one.
    pub fn strike(&mut self, key: &str, asked: &Strike) -> Result<(), No> {
        let p = self.people.values().find(|p| *p.key == *key && !p.down).ok_or(No::Nobody)?;
        let striker = Striker { who: p.who, body: p.body, feet: feet(p.eye) };
        let (world, data, judge) = (&self.world, &self.data, &mut self.judge);
        attacks::with(data, |a| {
            // Whoever is marked out of a drill marks nobody.
            if a.part(p.who).out_s > 0.0 {
                return Err(No::Nobody);
            }
            judge.strike(a.now.as_mut().ok_or(No::Nobody)?, striker, asked, world, data)
        })
        .unwrap_or(Err(No::Nobody))
    }

    /// `key` has their hands on a gun, and wants it so; or has let go of it.
    pub fn aim(&mut self, key: &str, asked: Option<Aim>) {
        let Some(p) = self.by_key_mut(key) else { return };
        p.hand = asked.filter(|a| a.yaw.is_finite() && a.pitch.is_finite()).map(|a| {
            // A burst that was asked for between two steps is not lost to the next word.
            let fire = a.fire || p.hand.as_ref().is_some_and(|h| h.gun == a.gun && h.hand.fire);
            AtGun { gun: a.gun, hand: Hand { who: p.who, yaw: a.yaw, pitch: a.pitch, fire }, said_s: 0.0 }
        });
    }

    /// Is an attack under way?
    pub fn under_way(&self) -> bool {
        self.with(|a| a.now.is_some())
    }

    /// `key` has died, or is up again.
    pub fn down(&mut self, key: &str, down: bool) {
        let Some(p) = self.by_key_mut(key) else { return };
        p.down = down;
        let who = p.who;
        if down {
            self.with(|a| attack_jobs::stop(a, who));
        }
    }

    /// `key` wants to be at work at `at`, or has stopped. Told again either way in the next step.
    pub fn work(&mut self, key: &str, at: Option<&Target>) {
        let Some(p) = self.by_key(key) else { return };
        let (who, at) = (p.who, at.filter(|_| !p.down));
        self.asked.insert(who);
        let ground = self.places();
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
    fn words(&mut self, dt: f32, blows: &[Blow]) -> Vec<Word> {
        self.since_s += dt;
        let (told, news) = self.with(|a| {
            a.sounds.clear();
            (Told::of(a), std::mem::take(&mut a.news))
        });
        let mut words = Vec::new();
        let mut say = |to: Option<Arc<str>>, what: (&str, Option<Value>), news: Vec<&News>, blows: Vec<(usize, f32)>| {
            let mut message = json!({ "type": "game_attack" });
            if let Some(v) = &what.1 {
                message[what.0] = v.clone();
            }
            if !news.is_empty() {
                message["news"] = json!(news);
            }
            if !blows.is_empty() {
                message["blows"] = json!(blows);
            }
            if what.1.is_some() || !news.is_empty() || !blows.is_empty() {
                words.push(Word { to, message });
            }
        };
        let send = match told.worth(&self.sent) {
            Worth::Now => true,
            Worth::Soon => self.since_s >= NUMBERS_EVERY_S,
            Worth::Nothing => false,
        };
        say(None, ("told", send.then(|| json!(told))), news.iter().filter(|(whom, _)| whom.is_none()).map(|(_, n)| n).collect(), Vec::new());
        if send {
            (self.sent, self.since_s) = (told, 0.0);
        }
        for (who, Aboard { key, .. }) in &self.people {
            let yours = self.with(|a| Yours::of(a, *who));
            let new = yours.is_new(self.yours.get(who).unwrap_or(&Yours::default())) || self.asked.remove(who);
            say(Some(key.clone()), ("you", new.then(|| json!(yours))), news.iter().filter(|(whom, _)| *whom == Some(*who)).map(|(_, n)| n).collect(), blows.iter().filter(|b| b.on == *who).map(|b| (b.by, b.share)).collect());
            self.yours.insert(*who, yours);
        }
        // Then people's blows on each other, to whoever is near.
        let struck = std::mem::take(&mut self.struck);
        for p in self.people.values().filter(|_| !struck.is_empty()) {
            let near = self.folk.near(p.who, &struck, &self.rules);
            if !near.is_empty() {
                words.push(Word { to: Some(p.key.clone()), message: json!({ "type": "game_struck", "blows": near }) });
            }
        }
        if let Some(hold) = self.take_hold_word(false) {
            if let Some(first) = words.iter_mut().find(|w| w.to.is_none()) {
                first.message["hold"] = hold;
            } else {
                words.insert(0, Word { to: None, message: json!({ "type": "game_attack", "hold": hold }) });
            }
        }
        words
    }

    /// Where each attacker is that is up, by its place among them.
    #[cfg(all(test, feature = "native"))]
    pub(crate) fn up(&self) -> Vec<(usize, Vec3)> {
        let at = |b: &attacks::Body| self.world.get::<&Transform>(b.entity.filter(|_| b.is == attacks::BodyIs::Here)?).ok().map(|t| t.position);
        self.with(|a| a.now.iter().flat_map(|n| n.bodies.iter().enumerate()).filter_map(|(i, b)| Some((i, at(b)?))).collect())
    }

    /// What stands in the attackers' way now, while there are any.
    #[cfg(all(test, feature = "native"))]
    pub(crate) fn ground(&self) -> Option<&CreatureGround> {
        self.data.get(CreatureGround::KEY)
    }

    /// How it stands, for somebody who has just come in.
    pub fn welcome(&self) -> Value {
        json!({ "told": self.with(|a| Told::of(a)), "hold": self.hold_told() })
    }

    /// Hold of a ring 2 street, for tests.
    #[cfg(test)]
    pub(crate) fn hold_street(&self, town: u8, street: u16) -> f64 {
        self.hold.street(town, street)
    }

    /// Every ring 2 street's hold, for tests.
    #[cfg(test)]
    pub(crate) fn hold_all(&self) -> humanity_systems::combat::hold_live::Live {
        self.hold.clone()
    }

    /// An alien standing at `feet`, for tests of who counts on a street.
    #[cfg(test)]
    pub(crate) fn put_alien(&mut self, feet: Vec3) {
        let def = self.data.get::<CreatureRegistry>("creature_registry").and_then(|r| r.get("hive_drone").cloned());
        if let Some(def) = def {
            attacks::enter(&mut self.world, &self.data, &def, false, feet);
        }
    }

    pub fn save_to_db(&self, db: &Storage) -> Result<(), String> {
        let mut now = self.with(|a| a.clone());
        // Nobody's part in it outlives them being here, and a body's number means nothing after a restart.
        now.people.clear();
        let json = serde_json::to_string(&now).map_err(|e| format!("serialize: {e}"))?;
        db.save_game_world(SAVED_AS, &json, 0.0, 0).map_err(|e| format!("save: {e}"))?;
        let hold = serde_json::to_string(&self.hold).map_err(|e| format!("hold: {e}"))?;
        db.save_game_world(HOLD_SAVED_AS, &hold, 0.0, 0).map_err(|e| format!("hold save: {e}"))
    }

    /// As it was when the server stopped, with one that was under way over (`attacks::after_a_stop`).
    pub fn restore_from_db(&mut self, db: &Storage) {
        match db.load_game_world(SAVED_AS) {
            Ok(Some(s)) => match serde_json::from_str::<Attacks>(&s.snapshot_json) {
                Ok(saved) => attacks::restore(&self.data, &attacks::after_a_stop(saved, self.data.get::<Ways>(attacks::WAYS_KEY))),
                Err(e) => tracing::warn!("Attacks: how they stood could not be read: {e}"),
            },
            Ok(None) => {}
            Err(e) => tracing::warn!("Attacks: how they stood could not be read: {e}"),
        }
        let saved_hold = match db.load_game_world(HOLD_SAVED_AS) {
            Ok(Some(s)) => s.snapshot_json,
            Ok(None) => return,
            Err(e) => return tracing::warn!("Attacks: hold could not be read: {e}"),
        };
        match serde_json::from_str::<Live>(&saved_hold) {
            Ok(hold) if hold.fits(&self.hold_rules) => self.hold = hold,
            Ok(_) => tracing::warn!("Attacks: saved hold is not this ship's towns and streets"),
            Err(e) => tracing::warn!("Attacks: hold could not be read: {e}"),
        }
    }
}

/// How fast somebody can run at each walking pace, from game.csv's `run_speed_<pace>_mps` rows.
fn run_speeds(csv: &[u8]) -> Result<BTreeMap<String, f32>, String> {
    let text = std::str::from_utf8(csv).map_err(|e| e.to_string())?;
    let row = |line: &str| {
        let (setting, rest) = line.split_once(',')?;
        let pace = setting.strip_prefix("run_speed_")?.strip_suffix("_mps")?;
        Some((pace.to_string(), rest.split(',').next()?.trim().parse().ok()?))
    };
    Ok(text.lines().filter_map(row).collect())
}

/// Everybody in the shared world, and whether their line has dropped (`away` holds those by key). `keys` keeps everybody's key from
/// one step to the next, so that it is copied when they come in and not ten times a second.
fn everybody<T>(world: &GameWorld, away: &HashMap<String, T>, keys: &mut HashMap<Who, Arc<str>>) -> Vec<Here> {
    let people = world.entities.people().iter();
    let here: Vec<Here> = people
        .filter_map(|(id, e)| {
            let owner = e.owner.as_ref()?;
            let key = keys.entry(*id).or_insert_with(|| owner.as_str().into()).clone();
            // (Two keys differ in their first letters: comparing is quicker than hashing a whole one.)
            Some(Here { away: away.keys().any(|a| a == owner), key, who: *id, eye: Vec3::from_array(e.position) })
        })
        .collect();
    if keys.len() > here.len() {
        let on: HashSet<Who> = here.iter().map(|h| h.who).collect();
        keys.retain(|who, _| on.contains(who));
    }
    here
}

/// Run them for as long as the server runs: a step ten times a second, in a task of its own, so an attack never
/// keeps the world waiting.
pub async fn run(state: Arc<RelayState>) {
    // The ship is read off the server's own threads: it takes a while.
    let read = tokio::task::spawn_blocking(|| {
        let data_dir = humanity_core::storage::data_dir();
        ShipStructure::ship_for_relay(&data_dir).map(|ship| ShipAttacks::new(&data_dir, &ship))
    });
    let mut ship = match read.await {
        Ok(Ok(ship)) => ship,
        Ok(Err(e)) => return tracing::error!("Attacks: the ship did not load, so there are none: {e}"),
        Err(e) => return tracing::error!("Attacks: not started: {e}"),
    };
    ship.restore_from_db(&state.db);
    let rules = || state.db.get_server_settings().unwrap_or_default().gameplay_rules;
    ship.play_by(&rules());
    *state.attacks.lock().await = Some(ship);

    let mut every = tokio::time::interval(std::time::Duration::from_secs_f32(STEP_S));
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let (mut rules_in_s, mut save_in_s) = (RULES_EVERY_S, SAVED_EVERY_S);
    let mut keys = HashMap::new();
    loop {
        every.tick().await;
        let away = state.link_dead.read().await.clone();
        let (here, world_s) = {
            let world = state.game_world.read().await;
            (everybody(&world, &away, &mut keys), world.game_time)
        };
        let mut attacks = state.attacks.lock().await;
        let Some(ship) = attacks.as_mut() else { return };
        // Read with nobody on too: an owner who asks for a drill then is told that nobody is there, not that attacks are off.
        rules_in_s -= STEP_S;
        if rules_in_s <= 0.0 {
            rules_in_s = RULES_EVERY_S;
            ship.play_by(&rules());
        }
        if here.is_empty() && ship.idle() {
            if let Some(hold) = ship.hold_while_idle(STEP_S) {
                tell(&state, &here, vec![Word { to: None, message: json!({ "type": "game_attack", "hold": hold }) }]);
            }
            save_in_s -= STEP_S;
            if save_in_s <= 0.0 {
                save_in_s = SAVED_EVERY_S;
                if let Err(e) = ship.save_to_db(&state.db) {
                    tracing::warn!("Attacks: not saved: {e}");
                }
            }
            continue;
        }
        save_in_s -= STEP_S;
        ship.ship.keep_time(world_s);
        let words = ship.step(&here, STEP_S);
        if save_in_s <= 0.0 {
            save_in_s = SAVED_EVERY_S;
            if let Err(e) = ship.save_to_db(&state.db) {
                tracing::warn!("Attacks: not saved: {e}");
            }
        }
        let pictures = ship.pictures().to_vec();
        drop(attacks);
        if !pictures.is_empty() {
            // To the one connection of each person that is in the world, whatever else they have open.
            let conns = state.live_conns.read().await;
            let all = pictures.into_iter().filter_map(|(key, bytes)| Some((*conns.game_seat.get(&*key)?, bytes))).collect();
            drop(conns);
            state.attack_pictures.send_replace(Arc::new(all));
        }
        tell(&state, &here, words);
    }
}

/// Send a step's words, all of them as one message in the relay's queue: in a wave everybody may have one of their
/// own, and a message a person is more than the queue holds once 256 are on (game_interest.rs `send_all`, 2026-12-23).
fn tell(state: &RelayState, here: &[Here], words: Vec<Word>) {
    let all = || -> HashSet<String> { here.iter().map(|h| h.key.to_string()).collect() };
    send_all(state, words.into_iter().map(|w| (w.to.map_or_else(all, |key| HashSet::from([key.to_string()])), w.message)).collect());
}

/// The welcome's `attack`: how it stands, null on a server that has none.
pub async fn welcome_field(state: &RelayState) -> Value {
    state.attacks.lock().await.as_ref().map_or(Value::Null, ShipAttacks::welcome)
}

/// What somebody says of an attack.
pub async fn handle(state: &Arc<RelayState>, key: &str, kind: &str, raw: &Value) {
    match kind {
        "game_attack_work" => handle_work(state, key, raw).await,
        "game_attack_strike" => handle_strike(state, key, raw).await,
        "game_attack_aim" => handle_aim(state, key, raw).await,
        "game_strike_person" => handle_strike_person(state, key, raw).await,
        _ => handle_down(state, key, raw).await,
    }
}

/// A `game_attack_work`.
async fn handle_work(state: &RelayState, key: &str, raw: &Value) {
    let at = raw.get("at").and_then(|at| serde_json::from_value::<Target>(at.clone()).ok());
    if let Some(ship) = state.attacks.lock().await.as_mut() {
        ship.work(key, at.as_ref());
    }
}

/// A `game_attack_strike`.
async fn handle_strike(state: &RelayState, key: &str, raw: &Value) {
    let Ok(asked) = serde_json::from_value::<Strike>(raw.clone()) else { return };
    if let Some(ship) = state.attacks.lock().await.as_mut() {
        if let Err(no) = ship.strike(key, &asked) {
            tracing::debug!("Attacks: a strike did nothing: {no:?}");
        }
    }
}

/// A `game_strike_person`.
async fn handle_strike_person(state: &RelayState, key: &str, raw: &Value) {
    let Ok(asked) = serde_json::from_value::<people_blows::Strike>(raw.clone()) else { return };
    if let Some(ship) = state.attacks.lock().await.as_mut() {
        if let Err(no) = ship.strike_person(key, &asked) {
            tracing::debug!("Attacks: a person's blow on another did nothing: {no:?}");
        }
    }
}

/// A `game_attack_aim`: somebody's hands on a gun, or off it.
async fn handle_aim(state: &RelayState, key: &str, raw: &Value) {
    if let Some(ship) = state.attacks.lock().await.as_mut() {
        ship.aim(key, serde_json::from_value::<Aim>(raw.clone()).ok());
    }
}

/// A `game_attack_down`: somebody has died, or is up again. What they had in their hands can be borrowed meanwhile, where people
/// can be hurt.
async fn handle_down(state: &Arc<RelayState>, key: &str, raw: &Value) {
    let down = raw["down"] == true;
    let mut harm = Harm::default();
    if let Some(ship) = state.attacks.lock().await.as_mut() {
        ship.down(key, down);
        harm = Harm::from_store(&ship.data);
    }
    super::lending::on_down(state, key, (down && harm == Harm::Combat).then(|| &raw["hands"])).await;
}

/// The shipped ship, read once for every test about attacks on it, and where a point of its mall is.
#[cfg(test)]
pub(crate) fn shipped() -> &'static ShipStructure {
    static SHIP: std::sync::OnceLock<ShipStructure> = std::sync::OnceLock::new();
    SHIP.get_or_init(|| ShipStructure::ship_for_relay(&humanity_core::storage::data_dir()).expect("the shipped ship"))
}

#[cfg(test)]
pub(crate) fn in_the_mall(p: (f32, f32)) -> Vec3 {
    let mall = shipped().zones.iter().find(|z| z.id == "mall").expect("the ship has a mall");
    mall.origin_vec() + Vec3::new(p.0, 0.0, p.1)
}

#[cfg(test)]
#[path = "attacks_tests.rs"]
mod tests;
